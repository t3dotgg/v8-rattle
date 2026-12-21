// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/string-forwarding-table-inl.h, src/objects/string-forwarding-table.cc, src/objects/string-forwarding-table.h

use crate::include::v8_internal::{HEAP_OBJECT_TAG, NULL_ADDRESS, NULL_EXTERNAL_POINTER};
use crate::include::v8_primitive::ExternalStringResourceBase;
use crate::lib::atomic::{
    AtomicPtr, MEMORY_ORDER_ACQUIRE, MEMORY_ORDER_RELAXED, MEMORY_ORDER_RELEASE, __atomic_base, atomic,
};
use crate::lib::memory::{OperatorDelete, allocator, default_delete, unique_ptr};
use crate::lib::unordered_set::UnorderedSetUsize;
use crate::lib::vector::VectorBlockVector;
use crate::src::base::atomic_utils::{AsAtomic32, AsAtomicImplCastHelper, AsAtomicImplCastHelperPtr, AsAtomicWord};
use crate::src::base::logging::check_lt;
use crate::src::base::platform::mutex::{Mutex, MutexGuard};
use crate::src::common::globals::{
    ACQUIRE_LOAD, AcquireLoadTag, BITS_PER_INT, PtrComprCageBase, RELAXED_LOAD, SYSTEM_POINTER_SIZE, TAGGED_SIZE,
};
use crate::src::copies::base::bits::count_leading_zeros_u32;
use crate::src::copies::lib::algorithm::fill_n_usize;
use crate::src::copies::lib::memory::make_unique_block_vector;
use crate::src::execution::isolate::Isolate;
use crate::src::heap::heap::Heap;
use crate::src::objects::casting::cast;
use crate::src::objects::compressed_slots::OffHeapObjectSlot;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::name::Name;
use crate::src::objects::object_predicates::is_heap_object;
use crate::src::objects::objects::Object;
use crate::src::objects::smi::Smi;
use crate::src::objects::string::{InternalizedString, String};
use crate::src::objects::tagged::{Tagged, TaggedHeapObject, TaggedObject, TaggedSmi};
use crate::src::utils::allocation::{aligned_alloc_with_retry, aligned_free};
use rt::offset_of;
use rt::{Place as _, Ptr, Text as _};
#[cfg(feature = "dchecks")]
use crate::{include::v8_internal::HEAP_OBJECT_TAG_MASK, src::heap::heap::HeapState, src::heap::heap_layout::HeapLayout};

// Has to be the last include (doesn't have include guards):

#[cfg(not(feature = "libv8.so"))]
/// Mapping from forwarding indices (stored in a string's hash field) to
/// internalized strings/external resources.
/// The table is used to handle string transitions (temporarily until the next
/// full GC, during which actual string transitions happen) that overwrite the
/// string buffer. In particular these are Internalization and Externalization.
/// The table is organised in "blocks". As writes only append new entries, the
/// organisation in blocks allows lock-free writes. We need a lock only for
/// growing the table (adding more blocks). When the vector holding the blocks
/// needs to grow, we keep a copy of the old vector alive to allow concurrent
/// reads while the vector is relocated.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringForwardingTable {
    pub isolate: Ptr<Isolate>,
    pub blocks: AtomicPtr<Ptr<BlockVector>>,
    /// We need a vector of BlockVectors to keep old BlockVectors alive when we
    /// grow the table, due to concurrent reads that may still hold a pointer to
    /// them. |block_vector_sotrage_| is only accessed while we grow with the mutex
    /// held. All regular access go through |block_|, which holds a pointer to the
    /// current BlockVector.
    pub block_vector_storage: VectorBlockVector,
    pub next_free_index: atomic<i32, __atomic_base<i32>>,
    pub grow_mutex: Mutex,
}
const _: () = assert!(
    StringForwardingTable::INITIAL_BLOCK_SIZE > 0
        && (StringForwardingTable::INITIAL_BLOCK_SIZE & (StringForwardingTable::INITIAL_BLOCK_SIZE - 1)) == 0
);

impl StringForwardingTable {
    /// Capacity for the first block.
    pub const INITIAL_BLOCK_SIZE: i32 = 16;

    pub const INITIAL_BLOCK_SIZE_HIGHEST_BIT: i32 = 4;

    /// Initial capacity in the block vector.
    pub const INITIAL_BLOCK_VECTOR_CAPACITY: i32 = 4;

    #[inline]
    pub unsafe fn unused_element() -> TaggedSmi { Smi::from_int(0) }

    #[inline]
    pub unsafe fn deleted_element() -> TaggedSmi { Smi::from_int(1) }
}

// Include the non-inl header before the rest of the headers.

// Has to be the last include (doesn't have include guards):

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringForwardingTableRecord {
    /// Always a pointer to the string that needs to be transitioned.
    pub original_string: u32,
    /// The field either stores the forward string object, or a raw hash.
    /// For strings forwarded to an internalized string (to be converted to a
    /// ThinString during GC), this field always contrains the internalized string
    /// object.
    /// It is guaranteed that only computed hash values (LSB = 0) are stored,
    /// therefore a raw hash is distinguishable from a string object by the
    /// heap object tag.
    /// Raw hashes can be overwritten by forward string objects, whereas
    /// forward string objects will never be overwritten once set.
    pub forward_string_or_hash: u32,
    /// Although this is an external pointer, we are using Address instead of
    /// ExternalPointer_t to not have to deal with the ExternalPointerTable.
    /// This is OK, as the StringForwardingTable is outside of the V8 sandbox.
    /// The LSB is used to indicate whether the external resource is a one-byte
    /// (LSB = 1) or two-byte (LSB = 0) external string resource.
    pub external_resource: usize,
}

impl StringForwardingTableRecord {
    #[inline]
    pub unsafe fn forward_string(&self, cage_base: PtrComprCageBase) -> Tagged<InternalizedString> {
        cast::<InternalizedString, Object, _, _>(self.forward_string_object_or_hash(cage_base))
    }

    #[inline]
    pub unsafe fn original_string_object(&self, cage_base: PtrComprCageBase) -> TaggedObject {
        self.original_string_slot().base.acquire_load_with_cage_base(cage_base)
    }

    #[inline]
    pub unsafe fn forward_string_object_or_hash(&self, cage_base: PtrComprCageBase) -> TaggedObject {
        self.forward_string_or_hash_slot().base.acquire_load_with_cage_base(cage_base)
    }

    #[inline]
    pub unsafe fn external_resource_address(&self) -> usize {
        AsAtomicWord::acquire_load_const(self.external_resource.p())
    }

    #[inline]
    pub unsafe fn set_original_string(&self, object: TaggedObject) {
        self.original_string_slot().base.release_store(object);
    }

    #[inline]
    pub unsafe fn set_forward_string(&self, object: Tagged<InternalizedString>) {
        self.forward_string_or_hash_slot().base.release_store(TaggedObject::from_tagged_impl(object.base.base));
    }

    #[inline]
    pub unsafe fn set_external_resource(&self, address: usize) {
        AsAtomicWord::release_store::<_, AsAtomicImplCastHelper<isize, usize>>(self.external_resource.p(), address);
    }

    #[inline]
    pub unsafe fn original_string_slot(&self) -> OffHeapObjectSlot {
        OffHeapObjectSlot::from_u32(self.original_string.p())
    }

    #[inline]
    pub unsafe fn forward_string_or_hash_slot(&self) -> OffHeapObjectSlot {
        OffHeapObjectSlot::from_u32(self.forward_string_or_hash.p())
    }

    pub const EXTERNAL_RESOURCE_IS_ONE_BYTE_TAG: isize = 1;

    pub const EXTERNAL_RESOURCE_ENCODING_MASK: isize = 1;

    pub const EXTERNAL_RESOURCE_ADDRESS_MASK: isize = !Self::EXTERNAL_RESOURCE_ENCODING_MASK;

    #[inline]
    pub unsafe fn raw_hash(&self, cage_base: PtrComprCageBase) -> u32 {
        let hash_or_string = self.forward_string_object_or_hash(cage_base);
        let raw_hash: u32 = if is_heap_object(hash_or_string) {
            cast::<String, Object, _, Tagged<String>>(hash_or_string).raw_hash()
        } else {
            hash_or_string.ptr() as u32
        };
        rt::dcheck!(Name::is_hash_field_computed(raw_hash));
        raw_hash
    }

    #[inline]
    pub unsafe fn external_resource(&self, is_one_byte: Ptr<bool>) -> Ptr<ExternalStringResourceBase> {
        let mut address = self.external_resource_address();
        *is_one_byte.m() = (address & Self::EXTERNAL_RESOURCE_ENCODING_MASK as usize)
            == Self::EXTERNAL_RESOURCE_IS_ONE_BYTE_TAG as usize;
        address &= Self::EXTERNAL_RESOURCE_ADDRESS_MASK as usize;
        Ptr::new(address as *mut ExternalStringResourceBase)
    }

    #[inline]
    pub unsafe fn set_raw_hash_if_empty(&self, raw_hash: u32) {
        // Assert that computed hash values don't overlap with heap object tag.
        const { assert!((HEAP_OBJECT_TAG & Name::HASH_NOT_COMPUTED_MASK) != 0) };
        rt::dcheck!(Name::is_hash_field_computed(raw_hash));
        rt::dcheck!((raw_hash as isize & HEAP_OBJECT_TAG_MASK) != HEAP_OBJECT_TAG as isize);
        AsAtomic32::release_compare_and_swap::<_, AsAtomicImplCastHelper<i32, u32>>(
            self.forward_string_or_hash.p(),
            StringForwardingTable::unused_element().value() as u32,
            raw_hash,
        );
    }

    #[inline]
    pub unsafe fn set_external_resource_external_string_resource_base(
        &self,
        resource: Ptr<ExternalStringResourceBase>,
        is_one_byte: bool,
    ) {
        rt::dcheck!(!resource.is_null());
        let mut address = resource.raw() as usize;
        if is_one_byte && address != NULL_ADDRESS {
            address |= Self::EXTERNAL_RESOURCE_IS_ONE_BYTE_TAG as usize;
        }
        self.set_external_resource(address);
    }

    #[inline]
    pub unsafe fn set_internalized(&self, string: Tagged<String>, forward_to: Tagged<InternalizedString>) {
        self.set_original_string(TaggedObject::from_tagged_impl(string.base.base));
        self.set_forward_string(forward_to);
        self.set_external_resource(NULL_EXTERNAL_POINTER as usize);
    }

    #[inline]
    pub unsafe fn set_external(
        &self,
        string: Tagged<String>,
        resource: Ptr<ExternalStringResourceBase>,
        is_one_byte: bool,
        raw_hash: u32,
    ) {
        self.set_original_string(TaggedObject::from_tagged_impl(string.base.base));
        self.set_raw_hash_if_empty(raw_hash);
        self.set_external_resource_external_string_resource_base(resource, is_one_byte);
    }

    #[inline]
    pub unsafe fn try_update_external_resource_external_string_resource_base(
        &self,
        resource: Ptr<ExternalStringResourceBase>,
        is_one_byte: bool,
    ) -> bool {
        rt::dcheck!(!resource.is_null());
        let mut address = resource.raw() as usize;
        if is_one_byte && address != NULL_ADDRESS {
            address |= Self::EXTERNAL_RESOURCE_IS_ONE_BYTE_TAG as usize;
        }
        self.try_update_external_resource(address)
    }

    #[inline]
    pub unsafe fn try_update_external_resource(&self, address: usize) -> bool {
        const { assert!(NULL_ADDRESS == NULL_EXTERNAL_POINTER as usize) };
        // Don't set the external resource if another one is already stored. If we
        // would simply overwrite the resource, the previously stored one would be
        // leaked.
        AsAtomicWord::acquire_release_compare_and_swap::<_, AsAtomicImplCastHelper<isize, usize>>(
            self.external_resource.p(),
            NULL_ADDRESS,
            address,
        ) == NULL_ADDRESS
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn dispose_external_resource(&self) {
        let mut is_one_byte = false;
        let resource = self.external_resource(is_one_byte.p());
        rt::dcheck!(!resource.is_null());
        resource.dyn_dispose();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringForwardingTableBlock {
    pub capacity: i32,
    pub elements: [StringForwardingTableRecord; 1],
}

impl StringForwardingTableBlock {
    #[inline]
    pub unsafe fn capacity(&self) -> i32 { self.capacity }

    #[inline]
    // DCHECK_LT(index, capacity());
    pub unsafe fn record(&self, index: i32) -> Ptr<StringForwardingTableRecord> {
        self.elements.p().cast::<StringForwardingTableRecord>().offset(index as isize)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BlockVector {
    pub capacity: usize,
    pub size: atomic<usize, __atomic_base<usize>>,
    pub begin: Ptr<Ptr<StringForwardingTableBlock>>,
}

impl BlockVector {
    #[inline]
    pub unsafe fn capacity(&self) -> usize { self.capacity }

    #[inline]
    // DCHECK_LT(index, size());
    pub unsafe fn load_block_with_acquire_load_tag(
        &self,
        index: usize,
        p2: AcquireLoadTag,
    ) -> Ptr<StringForwardingTableBlock> {
        AsAtomicWord::acquire_load::<_, AsAtomicImplCastHelperPtr<Ptr<StringForwardingTableBlock>>>(
            self.begin.add(index),
        )
    }

    #[inline]
    // DCHECK_LT(index, size());
    pub unsafe fn load_block(&self, index: usize) -> Ptr<StringForwardingTableBlock> { *self.begin.add(index) }

    #[inline]
    pub unsafe fn add_block(
        &self,
        mut block: unique_ptr<StringForwardingTableBlock, default_delete<StringForwardingTableBlock>>,
    ) {
        let _block = rt::guard(block.p());
        rt::dcheck!(self.size() < self.capacity());
        AsAtomicWord::release_store::<_, AsAtomicImplCastHelperPtr<Ptr<StringForwardingTableBlock>>>(
            self.begin.add(self.size.to_value()),
            block.release(),
        );
        self.size.post_inc(0);
    }

    #[inline]
    pub unsafe fn size(&self) -> usize { self.size.to_value() }
}

impl StringForwardingTable {
    #[inline]
    pub unsafe fn size(&self) -> i32 { self.next_free_index.to_value() }

    #[inline]
    pub unsafe fn empty(&self) -> bool { self.size() == 0 }

    /// Returns the block for a given index and sets the index within this block
    /// as out parameter.
    #[inline]
    pub unsafe fn block_for_index(index: i32, index_in_block: Ptr<u32>) -> u32 {
        rt::dcheck!(index >= 0);
        rt::dcheck!(!index_in_block.is_null());
        // The block is the leftmost set bit of the index, corrected by the size
        // of the first block.
        let block_index = (BITS_PER_INT as u32)
            .wrapping_sub(count_leading_zeros_u32(index.wrapping_add(Self::INITIAL_BLOCK_SIZE) as u32))
            .wrapping_sub(Self::INITIAL_BLOCK_SIZE_HIGHEST_BIT as u32)
            .wrapping_sub(1);
        *index_in_block.m() = Self::index_in_block(index, block_index);
        block_index
    }

    #[inline]
    pub unsafe fn index_in_block(index: i32, block_index: u32) -> u32 {
        rt::dcheck!(index >= 0);
        // Clear out the leftmost set bit (the block index) to get the index within
        // the block.
        index.wrapping_add(Self::INITIAL_BLOCK_SIZE) as u32
            & !1u32.wrapping_shl(block_index.wrapping_add(Self::INITIAL_BLOCK_SIZE_HIGHEST_BIT as u32))
    }

    #[inline]
    pub unsafe fn capacity_for_block(block_index: u32) -> u32 {
        1u32.wrapping_shl(block_index.wrapping_add(Self::INITIAL_BLOCK_SIZE_HIGHEST_BIT as u32))
    }

    #[inline(always)]
    pub unsafe fn iterate_elements(&self, callback: impl Fn(Ptr<StringForwardingTableRecord>) + Copy) {
        if self.empty() {
            return;
        }
        let blocks = self.blocks.load(MEMORY_ORDER_RELAXED);
        let last_block_index = blocks.size().wrapping_sub(1) as u32;
        for block_index in 0..last_block_index {
            let block = blocks.load_block(block_index as usize);
            let mut index: i32 = 0;
            while index < block.capacity() {
                let rec = block.record(index);
                callback(rec);
                index += 1;
            }
        }
        // Handle last block separately, as it is not filled to capacity.
        let max_index = Self::index_in_block(self.size().wrapping_sub(1), last_block_index).wrapping_add(1);
        let block = blocks.load_block(last_block_index as usize);
        for index in 0..max_index {
            let rec = block.record(index as i32);
            callback(rec);
        }
    }
}

impl StringForwardingTableBlock {
    pub unsafe fn construct(&self, capacity: i32) {
        self.m().capacity = capacity;
        const { assert!(NULL_ADDRESS == 0) };
        const { assert!(size_of::<StringForwardingTableRecord>() % size_of::<usize>() == 0) };
        const { assert!(offset_of!(StringForwardingTableRecord, original_string) == 0) };
        let record_pointer_size = (size_of::<StringForwardingTableRecord>() / size_of::<usize>()) as i32;
        fill_n_usize(self.elements[0].p().cast(), self.capacity.wrapping_mul(record_pointer_size), Ptr::to(&mut 0));
    }

    pub unsafe fn operator_new(size: usize, capacity: i32) -> Ptr<rt::c_void> {
        // Make sure the size given is the size of the Block structure.
        rt::dcheck!(size == size_of::<Self>());
        // Make sure the Record class is trivial and has standard layout.
        // Make sure that the elements array is at the end of Block, with no padding,
        // so that subsequent elements can be accessed as offsets from elements.
        const { assert!(offset_of!(Self, elements) == size_of::<Self>() - size_of::<StringForwardingTableRecord>()) };
        // Make sure that elements is aligned when StringTable::Block is aligned.
        const { assert!((align_of::<Self>() + offset_of!(Self, elements)) % TAGGED_SIZE as usize == 0) };
        let elements_size = (capacity as usize).wrapping_mul(size_of::<StringForwardingTableRecord>());
        // Storage for the first element is already supplied by elements, so subtract
        // sizeof(Record).
        let new_size = size.wrapping_add(elements_size).wrapping_sub(size_of::<StringForwardingTableRecord>());
        rt::dcheck!(align_of::<Self>() <= SYSTEM_POINTER_SIZE as usize);
        aligned_alloc_with_retry(new_size, SYSTEM_POINTER_SIZE as usize)
    }

    pub unsafe fn operator_delete(block: Ptr<rt::c_void>) { aligned_free(block); }
}

rt::forward!(StringForwardingTableBlock as OperatorDelete: operator_delete(block: Ptr<rt::c_void>) = Self::operator_delete);

impl StringForwardingTableBlock {
    pub unsafe fn make(capacity: i32) -> unique_ptr<Self, default_delete<Self>> {
        let p = Self::operator_new(size_of::<Self>(), capacity).cast::<Self>();
        p.construct(capacity);
        unique_ptr::with_ptr(p)
    }

    pub unsafe fn update_after_young_evacuation(&self, cage_base: PtrComprCageBase) {
        self.update_after_young_evacuation_with_up_to_index(cage_base, self.capacity);
    }

    pub unsafe fn update_after_full_evacuation(&self, cage_base: PtrComprCageBase) {
        self.update_after_full_evacuation_with_up_to_index(cage_base, self.capacity);
    }
}

pub unsafe fn update_forwarded_slot(object: TaggedHeapObject, slot: OffHeapObjectSlot) -> bool {
    let map_word = object.map_word(RELAXED_LOAD);
    if map_word.is_forwarding_address() {
        let forwarded_object = map_word.to_forwarding_address(object);
        slot.base.release_store(TaggedObject::from_tagged_impl(forwarded_object.base));
        return true;
    }
    false
}

pub unsafe fn update_forwarded_slot_object(object: TaggedObject, slot: OffHeapObjectSlot) -> bool {
    if !is_heap_object(object) {
        return false;
    }
    update_forwarded_slot(cast::<HeapObject, Object, _, _>(object), slot)
}

impl StringForwardingTableBlock {
    pub unsafe fn update_after_young_evacuation_with_up_to_index(&self, cage_base: PtrComprCageBase, up_to_index: i32) {
        for index in 0..up_to_index {
            let slot = self.record(index).original_string_slot();
            let original = slot.base.acquire_load_with_cage_base(cage_base);
            if !is_heap_object(original) {
                continue;
            }
            let object = cast::<HeapObject, Object, _, TaggedHeapObject>(original);
            if Heap::in_from_page_heap_object(object) {
                rt::dcheck!(!HeapLayout::in_writable_shared_space(object));
                let was_forwarded = update_forwarded_slot(object, slot);
                if !was_forwarded {
                    // The object died in young space.
                    slot.base
                        .release_store(TaggedObject::from_tagged_impl(StringForwardingTable::deleted_element().base));
                }
                // DCHECK(!object->map_word(RELAXED_LOAD).is_forwarding_address());
            }
        }
    }

    pub unsafe fn update_after_full_evacuation_with_up_to_index(&self, cage_base: PtrComprCageBase, up_to_index: i32) {
        for index in 0..up_to_index {
            let original_slot = self.record(index).original_string_slot();
            let original = original_slot.base.acquire_load_with_cage_base(cage_base);
            if !is_heap_object(original) {
                continue;
            }
            update_forwarded_slot(cast::<HeapObject, Object, _, _>(original), original_slot);
            // During mark compact the forwarded (internalized) string may have been
            // evacuated.
            let forward_slot = self.record(index).forward_string_or_hash_slot();
            let forward = forward_slot.base.acquire_load_with_cage_base(cage_base);
            update_forwarded_slot_object(forward, forward_slot);
        }
    }
}

impl BlockVector {
    pub unsafe fn construct(&self, capacity: usize) {
        self.m().capacity = capacity;
        self.m().size = atomic::<usize, __atomic_base<usize>>::from_value(0);
        self.m().begin = self.capacity.p().cast::<allocator<Ptr<StringForwardingTableBlock>>>().allocate(capacity);
    }

    pub unsafe fn destroy(&self) {
        self.capacity.p().cast::<allocator<Ptr<StringForwardingTableBlock>>>().deallocate(self.begin, self.capacity());
    }

    pub unsafe fn grow(data: Ptr<Self>, capacity: usize, mutex: Ptr<Mutex>) -> unique_ptr<Self, default_delete<Self>> {
        let mut new_data = make_unique_block_vector(capacity);
        let _new_data = rt::guard(new_data.p());
        // Copy pointers to blocks from the old to the new vector.
        let mut i: usize = 0;
        while i < data.size() {
            *new_data.begin.add(i).m() = data.load_block(i);
            i += 1;
        }
        let a = data.size();
        new_data.size.assign(a);
        core::mem::forget(_new_data);
        new_data
    }
}

impl StringForwardingTable {
    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn construct(&self, isolate: Ptr<Isolate>) {
        self.m().isolate = isolate;
        self.m().blocks = AtomicPtr::<Ptr<BlockVector>>::new();
        self.m().block_vector_storage = VectorBlockVector::new();
        self.m().next_free_index = atomic::<i32, __atomic_base<i32>>::from_value(0);
        self.grow_mutex.construct();
        self.initialize_block_vector();
    }

    pub unsafe fn destroy(&self) {
        let blocks = self.blocks.load(MEMORY_ORDER_RELAXED);
        let mut block_index: u32 = 0;
        while (block_index as usize) < blocks.size() {
            let p = blocks.load_block(block_index as usize);
            if !p.is_null() {
                StringForwardingTableBlock::operator_delete(p.cast());
            }
            block_index = block_index.wrapping_add(1);
        }
        self.grow_mutex.destroy();
        self.block_vector_storage.destroy_2();
    }

    pub unsafe fn initialize_block_vector(&self) {
        let blocks = self.block_vector_storage.emplace_back_with_arg::<unique_ptr<BlockVector, default_delete<BlockVector>>, Ptr<unique_ptr<BlockVector, default_delete<BlockVector>>>>(Ptr::to(&mut rt::scoped(make_unique_block_vector(Self::INITIAL_BLOCK_VECTOR_CAPACITY as usize)).0)).get();
        blocks.add_block(StringForwardingTableBlock::make(Self::INITIAL_BLOCK_SIZE));
        self.blocks.store(blocks, MEMORY_ORDER_RELAXED);
    }

    /// Ensure that |block| exists in the BlockVector already. If not, a new block
    /// is created (with capacity double the capacity of the last block) and
    /// inserted into the BlockVector. The BlockVector itself might grow (to double
    /// the capacity).
    pub unsafe fn ensure_capacity(&self, block_index: u32) -> Ptr<BlockVector> {
        let mut blocks = self.blocks.load(MEMORY_ORDER_ACQUIRE);
        if block_index as usize >= blocks.size() {
            let _table_grow_guard = rt::scoped(MutexGuard::new(self.grow_mutex.p()));
            // Reload the vector, as another thread could have grown it.
            blocks = self.blocks.load(MEMORY_ORDER_RELAXED);
            // Check again if we need to grow under lock.
            if block_index as usize >= blocks.size() {
                // Grow the vector if the block to insert is greater than the vectors
                // capacity.
                if block_index as usize >= blocks.capacity() {
                    rt::scoped!(unique_ptr<BlockVector, default_delete<BlockVector>>, new_blocks = BlockVector::grow(blocks, blocks.capacity().wrapping_mul(2), self.grow_mutex.p()));
                    self.block_vector_storage.push_back(new_blocks.p());
                    blocks = self.block_vector_storage.back_mut().get();
                    self.blocks.store(blocks, MEMORY_ORDER_RELEASE);
                }
                let capacity = Self::capacity_for_block(block_index);
                rt::scoped!(unique_ptr<StringForwardingTableBlock, default_delete<StringForwardingTableBlock>>, new_block = StringForwardingTableBlock::make(capacity as i32));
                blocks.add_block(unique_ptr::new_move(new_block.p()));
            }
        }
        blocks
    }

    /// Returns the index of the added record.
    pub unsafe fn add_forward_string(&self, string: Tagged<String>, forward_to: Tagged<InternalizedString>) -> i32 {
        // DCHECK_IMPLIES(!v8_flags.always_use_string_forwarding_table, HeapLayout::in_any_shared_space(string));
        // DCHECK_IMPLIES(!v8_flags.always_use_string_forwarding_table, HeapLayout::in_any_shared_space(forward_to));
        let index = self.next_free_index.post_inc(0);
        let mut index_in_block: u32 = 0;
        let block_index = Self::block_for_index(index, index_in_block.p());
        let blocks = self.ensure_capacity(block_index);
        let block = blocks.load_block_with_acquire_load_tag(block_index as usize, ACQUIRE_LOAD);
        block.record(index_in_block as i32).set_internalized(string, forward_to);
        index
    }

    pub unsafe fn update_forward_string(&self, index: i32, forward_to: Tagged<InternalizedString>) {
        check_lt!(index, self.size(), c"index < size()");
        let mut index_in_block: u32 = 0;
        let block_index = Self::block_for_index(index, index_in_block.p());
        let block =
            self.blocks.load(MEMORY_ORDER_ACQUIRE).load_block_with_acquire_load_tag(block_index as usize, ACQUIRE_LOAD);
        block.record(index_in_block as i32).set_forward_string(forward_to);
    }

    pub unsafe fn add_external_resource_and_hash<T: Copy, const N: bool>(
        &self,
        string: Tagged<String>,
        resource: Ptr<T>,
        raw_hash: u32,
    ) -> i32 {
        let is_one_byte = N;
        // DCHECK_IMPLIES(!v8_flags.always_use_string_forwarding_table, HeapLayout::in_any_shared_space(string));
        let index = self.next_free_index.post_inc(0);
        let mut index_in_block: u32 = 0;
        let block_index = Self::block_for_index(index, index_in_block.p());
        let blocks = self.ensure_capacity(block_index);
        let block = blocks.load_block_with_acquire_load_tag(block_index as usize, ACQUIRE_LOAD);
        block.record(index_in_block as i32).set_external(string, resource.cast(), is_one_byte, raw_hash);
        index
    }

    /// Returns true when the resource was set. When an external resource is
    /// already set for the record, false is returned and the resource not stored.
    /// The caller is responsible for disposing the resource.
    pub unsafe fn try_update_external_resource<T: Copy, const N: bool>(&self, index: i32, resource: Ptr<T>) -> bool {
        let is_one_byte = N;
        check_lt!(index, self.size(), c"index < size()");
        let mut index_in_block: u32 = 0;
        let block_index = Self::block_for_index(index, index_in_block.p());
        let block =
            self.blocks.load(MEMORY_ORDER_ACQUIRE).load_block_with_acquire_load_tag(block_index as usize, ACQUIRE_LOAD);
        block
            .record(index_in_block as i32)
            .try_update_external_resource_external_string_resource_base(resource.cast(), is_one_byte)
    }

    pub unsafe fn get_forward_string(&self, cage_base: PtrComprCageBase, index: i32) -> Tagged<InternalizedString> {
        check_lt!(index, self.size(), c"index < size()");
        let mut index_in_block: u32 = 0;
        let block_index = Self::block_for_index(index, index_in_block.p());
        let block =
            self.blocks.load(MEMORY_ORDER_ACQUIRE).load_block_with_acquire_load_tag(block_index as usize, ACQUIRE_LOAD);
        block.record(index_in_block as i32).forward_string(cage_base)
    }

    pub unsafe fn get_forward_string_address(isolate: Ptr<Isolate>, index: i32) -> usize {
        isolate
            .string_forwarding_table()
            .get_forward_string(PtrComprCageBase::from_isolate(isolate), index)
            .base
            .base
            .ptr()
    }

    pub unsafe fn get_raw_hash(&self, cage_base: PtrComprCageBase, index: i32) -> u32 {
        check_lt!(index, self.size(), c"index < size()");
        let mut index_in_block: u32 = 0;
        let block_index = Self::block_for_index(index, index_in_block.p());
        let block =
            self.blocks.load(MEMORY_ORDER_ACQUIRE).load_block_with_acquire_load_tag(block_index as usize, ACQUIRE_LOAD);
        block.record(index_in_block as i32).raw_hash(cage_base)
    }

    pub unsafe fn get_raw_hash_static(isolate: Ptr<Isolate>, index: i32) -> u32 {
        isolate.string_forwarding_table().get_raw_hash(PtrComprCageBase::from_isolate(isolate), index)
    }

    pub unsafe fn get_external_resource(&self, index: i32, is_one_byte: Ptr<bool>) -> Ptr<ExternalStringResourceBase> {
        check_lt!(index, self.size(), c"index < size()");
        let mut index_in_block: u32 = 0;
        let block_index = Self::block_for_index(index, index_in_block.p());
        let block =
            self.blocks.load(MEMORY_ORDER_ACQUIRE).load_block_with_acquire_load_tag(block_index as usize, ACQUIRE_LOAD);
        block.record(index_in_block as i32).external_resource(is_one_byte)
    }

    /// Dispose all external resources stored in the table.
    pub unsafe fn tear_down(&self) {
        rt::scoped!(UnorderedSetUsize, disposed_resources = UnorderedSetUsize::new());
        self.iterate_elements({
            let disposed_resources = disposed_resources.p();
            move |record: Ptr<StringForwardingTableRecord>| {
                if record
                    .original_string_object(PtrComprCageBase::from_isolate(self.isolate))
                    .ne(Self::deleted_element().base)
                {
                    let resource = record.external_resource_address();
                    if resource != NULL_ADDRESS && disposed_resources.count(resource.p()) == 0 {
                        record.dispose_external_resource();
                        disposed_resources.insert_copy(resource.p());
                    }
                }
            }
        });
        self.reset();
    }

    pub unsafe fn reset(&self) {
        rt::dcheck!(!matches!(self.isolate.heap_mut().gc_state(), HeapState::NOT_IN_GC));
        let blocks = self.blocks.load(MEMORY_ORDER_RELAXED);
        let mut block_index: u32 = 0;
        while (block_index as usize) < blocks.size() {
            let p = blocks.load_block(block_index as usize);
            if !p.is_null() {
                StringForwardingTableBlock::operator_delete(p.cast());
            }
            block_index = block_index.wrapping_add(1);
        }
        self.block_vector_storage.clear_2();
        self.initialize_block_vector();
        self.next_free_index.assign(0);
    }

    pub unsafe fn update_after_young_evacuation(&self) {
        // This is only used for the Scavenger.
        // DCHECK(!v8_flags.minor_ms);
        // DCHECK(v8_flags.always_use_string_forwarding_table);
        if self.empty() {
            return;
        }
        let blocks = self.blocks.load(MEMORY_ORDER_RELAXED);
        let last_block_index = blocks.size().wrapping_sub(1) as u32;
        for block_index in 0..last_block_index {
            let block = blocks.load_block_with_acquire_load_tag(block_index as usize, ACQUIRE_LOAD);
            block.update_after_young_evacuation(PtrComprCageBase::from_isolate(self.isolate));
        }
        // Handle last block separately, as it is not filled to capacity.
        let max_index = Self::index_in_block(self.size().wrapping_sub(1), last_block_index).wrapping_add(1) as i32;
        blocks
            .load_block_with_acquire_load_tag(last_block_index as usize, ACQUIRE_LOAD)
            .update_after_young_evacuation_with_up_to_index(PtrComprCageBase::from_isolate(self.isolate), max_index);
    }

    pub unsafe fn update_after_full_evacuation(&self) {
        if self.empty() {
            return;
        }
        let blocks = self.blocks.load(MEMORY_ORDER_RELAXED);
        let last_block_index = blocks.size().wrapping_sub(1) as u32;
        for block_index in 0..last_block_index {
            let block = blocks.load_block_with_acquire_load_tag(block_index as usize, ACQUIRE_LOAD);
            block.update_after_full_evacuation(PtrComprCageBase::from_isolate(self.isolate));
        }
        // Handle last block separately, as it is not filled to capacity.
        let max_index = Self::index_in_block(self.size().wrapping_sub(1), last_block_index).wrapping_add(1) as i32;
        blocks
            .load_block_with_acquire_load_tag(last_block_index as usize, ACQUIRE_LOAD)
            .update_after_full_evacuation_with_up_to_index(PtrComprCageBase::from_isolate(self.isolate), max_index);
    }
}

#[cfg(feature = "libv8.so")]
#[path = "../../embed/src/objects/string_forwarding_table.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
