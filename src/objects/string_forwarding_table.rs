// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/string-forwarding-table-inl.h, src/objects/string-forwarding-table.cc, src/objects/string-forwarding-table.h

use crate::experimental::fuzztests::modules_fuzztest::Destroy;
use crate::include::v8_internal::{HEAP_OBJECT_TAG, NULL_ADDRESS, NULL_EXTERNAL_POINTER};
use crate::include::v8_primitive::{ExternalStringResourceBase, ExternalStringResourceBaseVtable};
use crate::lib::atomic::{
    AtomicBaseBlockVector, AtomicBaseI32, AtomicBaseTrue, AtomicBaseUsize, AtomicI32, AtomicPtr, AtomicUsize,
    MEMORY_ORDER_ACQUIRE, MEMORY_ORDER_RELAXED, MEMORY_ORDER_RELEASE,
};
use crate::lib::memory::{UniquePtrBlockVector, UniquePtrStringForwardingTableBlock, allocator};
use crate::lib::unordered_set::UnorderedSetUsize;
use crate::lib::vector::VectorBlockVector;
use crate::src::base::atomic_utils::{AsAtomicImpl, AsAtomicImplCastHelper, AsAtomicImplCastHelperPtr};
use crate::src::base::logging::check_lt;
use crate::src::base::platform::mutex::{LockGuard, Mutex};
use crate::src::baseline::baseline_batch_compiler::Construct;
use crate::src::common::globals::{
    ACQUIRE_LOAD, AcquireLoadTag, BITS_PER_INT, PtrComprCageBase, RELAXED_LOAD, SYSTEM_POINTER_SIZE, TAGGED_SIZE,
};
use crate::src::common::ptr_compr::{MainCage, V8HeapCompressionSchemeImpl};
use crate::src::copies::base::bits::count_leading_zeros_u32;
use crate::src::copies::lib::algorithm::fill_n_usize;
use crate::src::copies::lib::memory::make_unique_block_vector;
use crate::src::execution::isolate::Isolate;
use crate::src::heap::heap::Heap;
use crate::src::objects::casting::cast;
use crate::src::objects::compressed_slots::OffHeapCompressedObjectSlot;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::name::Name;
use crate::src::objects::object_predicates::is_heap_object;
use crate::src::objects::objects::Object;
use crate::src::objects::smi::Smi;
use crate::src::objects::string::{InternalizedString, String};
use crate::src::objects::tagged::{Tagged, TaggedHeapObject, TaggedObject, TaggedSmi};
use crate::src::utils::allocation::{aligned_alloc_with_retry, aligned_free};
use rt::offset_of;

// Has to be the last include (doesn't have include guards):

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
    pub isolate: *mut Isolate,
    pub blocks: AtomicPtr<*mut BlockVector>,
    /// We need a vector of BlockVectors to keep old BlockVectors alive when we
    /// grow the table, due to concurrent reads that may still hold a pointer to
    /// them. |block_vector_sotrage_| is only accessed while we grow with the mutex
    /// held. All regular access go through |block_|, which holds a pointer to the
    /// current BlockVector.
    pub block_vector_storage: VectorBlockVector,
    pub next_free_index: AtomicI32,
    pub grow_mutex: Mutex,
}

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
    pub unsafe fn forward_string(this: *const Self, cage_base: PtrComprCageBase) -> Tagged<InternalizedString> {
        cast::<TaggedObject, Tagged<InternalizedString>, InternalizedString, Object>(
            Self::forward_string_object_or_hash(this, cage_base),
        )
    }

    #[inline]
    pub unsafe fn original_string_object(this: *const Self, cage_base: PtrComprCageBase) -> TaggedObject {
        Self::original_string_slot(this).base.acquire_load_with_cage_base(cage_base)
    }

    #[inline]
    pub unsafe fn forward_string_object_or_hash(this: *const Self, cage_base: PtrComprCageBase) -> TaggedObject {
        Self::forward_string_or_hash_slot(this).base.acquire_load_with_cage_base(cage_base)
    }

    #[inline]
    pub unsafe fn external_resource_address(this: *const Self) -> usize {
        AsAtomicImpl::<isize>::acquire_load_const::<usize>(&raw const (*this).external_resource)
    }

    #[inline]
    pub unsafe fn set_original_string(this: *mut Self, object: TaggedObject) {
        Self::original_string_slot(this).base.release_store(object);
    }

    #[inline]
    pub unsafe fn set_forward_string(this: *mut Self, object: Tagged<InternalizedString>) {
        Self::forward_string_or_hash_slot(this).base.release_store(TaggedObject::from_tagged_impl(object.base.base));
    }

    #[inline]
    pub unsafe fn set_external_resource(this: *mut Self, address: usize) {
        AsAtomicImpl::<isize>::release_store::<usize, AsAtomicImplCastHelper<isize, usize>>(
            &raw mut (*this).external_resource,
            address,
        );
    }

    #[inline]
    pub unsafe fn original_string_slot(
        this: *const Self,
    ) -> OffHeapCompressedObjectSlot<V8HeapCompressionSchemeImpl<MainCage>> {
        OffHeapCompressedObjectSlot::<V8HeapCompressionSchemeImpl<MainCage>>::from_u32(
            &raw const (*this).original_string,
        )
    }

    #[inline]
    pub unsafe fn forward_string_or_hash_slot(
        this: *const Self,
    ) -> OffHeapCompressedObjectSlot<V8HeapCompressionSchemeImpl<MainCage>> {
        OffHeapCompressedObjectSlot::<V8HeapCompressionSchemeImpl<MainCage>>::from_u32(
            &raw const (*this).forward_string_or_hash,
        )
    }

    pub const EXTERNAL_RESOURCE_IS_ONE_BYTE_TAG: isize = 1;

    pub const EXTERNAL_RESOURCE_ENCODING_MASK: isize = 1;

    pub const EXTERNAL_RESOURCE_ADDRESS_MASK: isize = !Self::EXTERNAL_RESOURCE_ENCODING_MASK;

    #[inline]
    pub unsafe fn raw_hash(this: *const Self, cage_base: PtrComprCageBase) -> u32 {
        let hash_or_string = Self::forward_string_object_or_hash(this, cage_base);
        let raw_hash: u32 = if is_heap_object(hash_or_string) {
            Name::raw_hash(cast::<TaggedObject, Tagged<String>, String, Object>(hash_or_string).arrow() as *mut Name)
        } else {
            hash_or_string.base.ptr() as u32
        };
        raw_hash
    }

    #[inline]
    pub unsafe fn external_resource(this: *const Self, is_one_byte: *mut bool) -> *mut ExternalStringResourceBase {
        let mut address = Self::external_resource_address(this);
        *is_one_byte = (address & Self::EXTERNAL_RESOURCE_ENCODING_MASK as usize)
            == Self::EXTERNAL_RESOURCE_IS_ONE_BYTE_TAG as usize;
        address &= Self::EXTERNAL_RESOURCE_ADDRESS_MASK as usize;
        address as *mut ExternalStringResourceBase
    }

    #[inline]
    pub unsafe fn set_raw_hash_if_empty(this: *mut Self, raw_hash: u32) {
        // Assert that computed hash values don't overlap with heap object tag.
        const { assert!((HEAP_OBJECT_TAG & Name::HASH_NOT_COMPUTED_MASK) != 0) };
        AsAtomicImpl::<i32>::release_compare_and_swap::<u32, AsAtomicImplCastHelper<i32, u32>>(
            &raw mut (*this).forward_string_or_hash,
            StringForwardingTable::unused_element().value() as u32,
            raw_hash,
        );
    }

    #[inline]
    pub unsafe fn set_external_resource_external_string_resource_base(
        this: *mut Self,
        resource: *mut ExternalStringResourceBase,
        is_one_byte: bool,
    ) {
        let mut address = resource as usize;
        if is_one_byte && address != NULL_ADDRESS {
            address |= Self::EXTERNAL_RESOURCE_IS_ONE_BYTE_TAG as usize;
        }
        Self::set_external_resource(this, address);
    }

    #[inline]
    pub unsafe fn set_internalized(this: *mut Self, string: Tagged<String>, forward_to: Tagged<InternalizedString>) {
        Self::set_original_string(this, TaggedObject::from_tagged_impl(string.base.base));
        Self::set_forward_string(this, forward_to);
        Self::set_external_resource(this, NULL_EXTERNAL_POINTER as usize);
    }

    #[inline]
    pub unsafe fn set_external(
        this: *mut Self,
        string: Tagged<String>,
        resource: *mut ExternalStringResourceBase,
        is_one_byte: bool,
        raw_hash: u32,
    ) {
        Self::set_original_string(this, TaggedObject::from_tagged_impl(string.base.base));
        Self::set_raw_hash_if_empty(this, raw_hash);
        Self::set_external_resource_external_string_resource_base(this, resource, is_one_byte);
    }

    #[inline]
    pub unsafe fn try_update_external_resource_external_string_resource_base(
        this: *mut Self,
        resource: *mut ExternalStringResourceBase,
        is_one_byte: bool,
    ) -> bool {
        let mut address = resource as usize;
        if is_one_byte && address != NULL_ADDRESS {
            address |= Self::EXTERNAL_RESOURCE_IS_ONE_BYTE_TAG as usize;
        }
        Self::try_update_external_resource(this, address)
    }

    #[inline]
    pub unsafe fn try_update_external_resource(this: *mut Self, address: usize) -> bool {
        const { assert!(NULL_ADDRESS == NULL_EXTERNAL_POINTER as usize) };
        // Don't set the external resource if another one is already stored. If we
        // would simply overwrite the resource, the previously stored one would be
        // leaked.
        AsAtomicImpl::<isize>::acquire_release_compare_and_swap::<usize, AsAtomicImplCastHelper<isize, usize>>(
            &raw mut (*this).external_resource,
            NULL_ADDRESS,
            address,
        ) == NULL_ADDRESS
    }

    #[inline]
    pub unsafe fn dispose_external_resource(this: *mut Self) {
        let mut is_one_byte = false;
        let resource = Self::external_resource(this, &raw mut is_one_byte);
        ((**(resource as *const *const ExternalStringResourceBaseVtable)).dispose)(resource);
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
    pub unsafe fn capacity(this: *const Self) -> i32 { (*this).capacity }

    #[inline]
    pub unsafe fn record(this: *mut Self, index: i32) -> *mut StringForwardingTableRecord {
        (&raw mut (*this).elements as *mut StringForwardingTableRecord).offset(index as isize)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BlockVector {
    pub capacity: usize,
    pub size: AtomicUsize,
    pub begin: *mut *mut StringForwardingTableBlock,
}

impl BlockVector {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize { (*this).capacity }

    #[inline]
    pub unsafe fn load_block_with_acquire_load_tag(
        this: *mut Self,
        index: usize,
        p2: AcquireLoadTag,
    ) -> *mut StringForwardingTableBlock {
        AsAtomicImpl::<isize>::acquire_load::<
            *mut StringForwardingTableBlock,
            AsAtomicImplCastHelperPtr<*mut StringForwardingTableBlock>,
        >((*this).begin.add(index))
    }

    #[inline]
    pub unsafe fn load_block(this: *mut Self, index: usize) -> *mut StringForwardingTableBlock {
        *(*this).begin.add(index)
    }

    #[inline]
    pub unsafe fn add_block(this: *mut Self, mut block: UniquePtrStringForwardingTableBlock) {
        let _block = rt::guard(&raw mut block);
        AsAtomicImpl::<isize>::release_store::<
            *mut StringForwardingTableBlock,
            AsAtomicImplCastHelperPtr<*mut StringForwardingTableBlock>,
        >(
            (*this).begin.add(AtomicBaseUsize::to_usize(&raw const (*this).size.base.base)),
            UniquePtrStringForwardingTableBlock::release(&raw mut block),
        );
        AtomicBaseTrue::<usize>::post_inc(&raw mut (*this).size.base, 0);
    }

    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { AtomicBaseUsize::to_usize(&raw const (*this).size.base.base) }
}

impl StringForwardingTable {
    #[inline]
    pub unsafe fn size(this: *const Self) -> i32 { AtomicBaseI32::to_i32(&raw const (*this).next_free_index.base.base) }

    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { Self::size(this) == 0 }

    /// Returns the block for a given index and sets the index within this block
    /// as out parameter.
    #[inline]
    pub unsafe fn block_for_index(index: i32, index_in_block: *mut u32) -> u32 {
        // The block is the leftmost set bit of the index, corrected by the size
        // of the first block.
        let block_index = (BITS_PER_INT as u32)
            .wrapping_sub(count_leading_zeros_u32(index.wrapping_add(Self::INITIAL_BLOCK_SIZE) as u32))
            .wrapping_sub(Self::INITIAL_BLOCK_SIZE_HIGHEST_BIT as u32)
            .wrapping_sub(1);
        *index_in_block = Self::index_in_block(index, block_index);
        block_index
    }

    #[inline]
    pub unsafe fn index_in_block(index: i32, block_index: u32) -> u32 {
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
    pub unsafe fn iterate_elements(this: *mut Self, callback: *mut TearDownClosure) {
        if Self::empty(this) {
            return;
        }
        let blocks = AtomicBaseBlockVector::load(&raw const (*this).blocks.base, MEMORY_ORDER_RELAXED);
        let last_block_index = BlockVector::size(blocks).wrapping_sub(1) as u32;
        for block_index in 0..last_block_index {
            let block = BlockVector::load_block(blocks, block_index as usize);
            let mut index: i32 = 0;
            while index < StringForwardingTableBlock::capacity(block) {
                let rec = StringForwardingTableBlock::record(block, index);
                TearDownClosure::call(callback, rec);
                index += 1;
            }
        }
        // Handle last block separately, as it is not filled to capacity.
        let max_index = Self::index_in_block(Self::size(this).wrapping_sub(1), last_block_index).wrapping_add(1);
        let block = BlockVector::load_block(blocks, last_block_index as usize);
        for index in 0..max_index {
            let rec = StringForwardingTableBlock::record(block, index as i32);
            TearDownClosure::call(callback, rec);
        }
    }
}

impl StringForwardingTableBlock {
    pub unsafe fn construct(this: *mut Self, capacity: i32) {
        (*this).capacity = capacity;
        const { assert!(NULL_ADDRESS == 0) };
        const { assert!(size_of::<StringForwardingTableRecord>() % size_of::<usize>() == 0) };
        const { assert!(offset_of!(StringForwardingTableRecord, original_string) == 0) };
        let record_pointer_size = (size_of::<StringForwardingTableRecord>() / size_of::<usize>()) as i32;
        fill_n_usize(
            &raw mut (*this).elements[0] as *mut usize,
            (*this).capacity.wrapping_mul(record_pointer_size),
            &0,
        );
    }

    pub unsafe fn operator_new(size: usize, capacity: i32) -> *mut rt::c_void {
        // Make sure the size given is the size of the Block structure.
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
        aligned_alloc_with_retry(new_size, SYSTEM_POINTER_SIZE as usize)
    }
}

pub trait OperatorDelete: Sized {
    unsafe fn operator_delete(ptr: *mut rt::c_void);
}

impl StringForwardingTableBlock {
    pub unsafe fn operator_delete(block: *mut rt::c_void) { aligned_free(block); }
}

impl OperatorDelete for StringForwardingTableBlock {
    #[inline(always)]
    unsafe fn operator_delete(block: *mut rt::c_void) { StringForwardingTableBlock::operator_delete(block) }
}

impl StringForwardingTableBlock {
    pub unsafe fn make(capacity: i32) -> UniquePtrStringForwardingTableBlock {
        let p = Self::operator_new(size_of::<Self>(), capacity) as *mut Self;
        Self::construct(p, capacity);
        UniquePtrStringForwardingTableBlock::with_p(p)
    }

    pub unsafe fn update_after_young_evacuation(this: *mut Self, cage_base: PtrComprCageBase) {
        Self::update_after_young_evacuation_with_up_to_index(this, cage_base, (*this).capacity);
    }

    pub unsafe fn update_after_full_evacuation(this: *mut Self, cage_base: PtrComprCageBase) {
        Self::update_after_full_evacuation_with_up_to_index(this, cage_base, (*this).capacity);
    }
}

pub unsafe fn update_forwarded_slot(
    object: TaggedHeapObject,
    slot: OffHeapCompressedObjectSlot<V8HeapCompressionSchemeImpl<MainCage>>,
) -> bool {
    let map_word = HeapObject::map_word(object.arrow(), RELAXED_LOAD);
    if map_word.is_forwarding_address() {
        let forwarded_object = map_word.to_forwarding_address(object);
        slot.base.release_store(TaggedObject::from_tagged_impl(forwarded_object.base));
        return true;
    }
    false
}

pub unsafe fn update_forwarded_slot_object(
    object: TaggedObject,
    slot: OffHeapCompressedObjectSlot<V8HeapCompressionSchemeImpl<MainCage>>,
) -> bool {
    if !is_heap_object(object) {
        return false;
    }
    update_forwarded_slot(cast::<TaggedObject, TaggedHeapObject, HeapObject, Object>(object), slot)
}

impl StringForwardingTableBlock {
    pub unsafe fn update_after_young_evacuation_with_up_to_index(
        this: *mut Self,
        cage_base: PtrComprCageBase,
        up_to_index: i32,
    ) {
        for index in 0..up_to_index {
            let slot = StringForwardingTableRecord::original_string_slot(Self::record(this, index));
            let original = slot.base.acquire_load_with_cage_base(cage_base);
            if !is_heap_object(original) {
                continue;
            }
            let object = cast::<TaggedObject, TaggedHeapObject, HeapObject, Object>(original);
            if Heap::in_from_page_heap_object(object) {
                let was_forwarded = update_forwarded_slot(object, slot);
                if !was_forwarded {
                    // The object died in young space.
                    slot.base
                        .release_store(TaggedObject::from_tagged_impl(StringForwardingTable::deleted_element().base));
                }
            }
        }
    }

    pub unsafe fn update_after_full_evacuation_with_up_to_index(
        this: *mut Self,
        cage_base: PtrComprCageBase,
        up_to_index: i32,
    ) {
        for index in 0..up_to_index {
            let original_slot = StringForwardingTableRecord::original_string_slot(Self::record(this, index));
            let original = original_slot.base.acquire_load_with_cage_base(cage_base);
            if !is_heap_object(original) {
                continue;
            }
            update_forwarded_slot(cast::<TaggedObject, TaggedHeapObject, HeapObject, Object>(original), original_slot);
            // During mark compact the forwarded (internalized) string may have been
            // evacuated.
            let forward_slot = StringForwardingTableRecord::forward_string_or_hash_slot(Self::record(this, index));
            let forward = forward_slot.base.acquire_load_with_cage_base(cage_base);
            update_forwarded_slot_object(forward, forward_slot);
        }
    }
}

impl BlockVector {
    pub unsafe fn construct(this: *mut Self, capacity: usize) {
        (*this).capacity = capacity;
        (*this).size = AtomicUsize::from_d(0);
        (*this).begin = allocator::<*mut StringForwardingTableBlock>::allocate(
            &raw mut (*this).capacity as *mut allocator<*mut StringForwardingTableBlock>,
            capacity,
        );
    }

    pub unsafe fn destroy(this: *mut Self) {
        allocator::<*mut StringForwardingTableBlock>::deallocate(
            &raw mut (*this).capacity as *mut allocator<*mut StringForwardingTableBlock>,
            (*this).begin,
            Self::capacity(this),
        );
    }
}

impl Destroy<(), (), (), 0, 0, 0> for BlockVector {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { BlockVector::destroy(this) }
}

impl BlockVector {
    pub unsafe fn grow(data: *mut Self, capacity: usize, mutex: *const Mutex) -> UniquePtrBlockVector {
        let mut new_data = make_unique_block_vector(capacity);
        let _new_data = rt::guard(&raw mut new_data);
        // Copy pointers to blocks from the old to the new vector.
        let mut i: usize = 0;
        while i < Self::size(data) {
            *(*new_data.arrow()).begin.add(i) = Self::load_block(data, i);
            i += 1;
        }
        let a = Self::size(data);
        AtomicUsize::assign(&raw mut (*new_data.arrow()).size, a);
        core::mem::forget(_new_data);
        new_data
    }
}

impl StringForwardingTable {
    pub unsafe fn construct(this: *mut Self, isolate: *mut Isolate) {
        (*this).isolate = isolate;
        (*this).blocks = AtomicPtr::<*mut BlockVector>::new();
        (*this).block_vector_storage = VectorBlockVector::new();
        (*this).next_free_index = AtomicI32::from_d(0);
        Mutex::construct(&raw mut (*this).grow_mutex);
        Self::initialize_block_vector(this);
    }
}

impl Construct<Isolate> for StringForwardingTable {
    #[inline(always)]
    unsafe fn construct(this: *mut Self, isolate: *mut Isolate) { StringForwardingTable::construct(this, isolate) }
}

impl StringForwardingTable {
    pub unsafe fn destroy(this: *mut Self) {
        let blocks = AtomicBaseBlockVector::load(&raw const (*this).blocks.base, MEMORY_ORDER_RELAXED);
        let mut block_index: u32 = 0;
        while (block_index as usize) < BlockVector::size(blocks) {
            let p = BlockVector::load_block(blocks, block_index as usize);
            if !p.is_null() {
                StringForwardingTableBlock::operator_delete(p as *mut rt::c_void);
            }
            block_index = block_index.wrapping_add(1);
        }
        Mutex::destroy(&raw mut (*this).grow_mutex);
        VectorBlockVector::destroy_12(&raw mut (*this).block_vector_storage);
    }
}

impl Destroy<(), (), (), 0, 0, 0> for StringForwardingTable {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { StringForwardingTable::destroy(this) }
}

impl StringForwardingTable {
    pub unsafe fn initialize_block_vector(this: *mut Self) {
        let blocks = (*VectorBlockVector::emplace_back_13::<*mut UniquePtrBlockVector>(
            &raw mut (*this).block_vector_storage,
            &mut rt::scoped(make_unique_block_vector(Self::INITIAL_BLOCK_VECTOR_CAPACITY as usize)).0,
        ))
        .get();
        BlockVector::add_block(blocks, StringForwardingTableBlock::make(Self::INITIAL_BLOCK_SIZE));
        AtomicBaseBlockVector::store(&raw mut (*this).blocks.base, blocks, MEMORY_ORDER_RELAXED);
    }

    /// Ensure that |block| exists in the BlockVector already. If not, a new block
    /// is created (with capacity double the capacity of the last block) and
    /// inserted into the BlockVector. The BlockVector itself might grow (to double
    /// the capacity).
    pub unsafe fn ensure_capacity(this: *mut Self, block_index: u32) -> *mut BlockVector {
        let mut blocks = AtomicBaseBlockVector::load(&raw const (*this).blocks.base, MEMORY_ORDER_ACQUIRE);
        if block_index as usize >= BlockVector::size(blocks) {
            let _table_grow_guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).grow_mutex));
            // Reload the vector, as another thread could have grown it.
            blocks = AtomicBaseBlockVector::load(&raw const (*this).blocks.base, MEMORY_ORDER_RELAXED);
            // Check again if we need to grow under lock.
            if block_index as usize >= BlockVector::size(blocks) {
                // Grow the vector if the block to insert is greater than the vectors
                // capacity.
                if block_index as usize >= BlockVector::capacity(blocks) {
                    rt::scoped!(
                        UniquePtrBlockVector,
                        new_blocks = BlockVector::grow(
                            blocks,
                            BlockVector::capacity(blocks).wrapping_mul(2),
                            &raw const (*this).grow_mutex
                        )
                    );
                    VectorBlockVector::push_back_move(&raw mut (*this).block_vector_storage, &raw mut new_blocks);
                    blocks = (*VectorBlockVector::back(&raw mut (*this).block_vector_storage)).get();
                    AtomicBaseBlockVector::store(&raw mut (*this).blocks.base, blocks, MEMORY_ORDER_RELEASE);
                }
                let capacity = Self::capacity_for_block(block_index);
                rt::scoped!(
                    UniquePtrStringForwardingTableBlock,
                    new_block = StringForwardingTableBlock::make(capacity as i32)
                );
                BlockVector::add_block(blocks, UniquePtrStringForwardingTableBlock::new_move(&raw mut new_block));
            }
        }
        blocks
    }

    /// Returns the index of the added record.
    pub unsafe fn add_forward_string(
        this: *mut Self,
        string: Tagged<String>,
        forward_to: Tagged<InternalizedString>,
    ) -> i32 {
        let index = AtomicBaseTrue::<i32>::post_inc(&raw mut (*this).next_free_index.base, 0);
        let mut index_in_block: u32 = 0;
        let block_index = Self::block_for_index(index, &raw mut index_in_block);
        let blocks = Self::ensure_capacity(this, block_index);
        let block = BlockVector::load_block_with_acquire_load_tag(blocks, block_index as usize, ACQUIRE_LOAD);
        StringForwardingTableRecord::set_internalized(
            StringForwardingTableBlock::record(block, index_in_block as i32),
            string,
            forward_to,
        );
        index
    }

    pub unsafe fn update_forward_string(this: *mut Self, index: i32, forward_to: Tagged<InternalizedString>) {
        check_lt!(index, Self::size(this), c"index < size()");
        let mut index_in_block: u32 = 0;
        let block_index = Self::block_for_index(index, &raw mut index_in_block);
        let block = BlockVector::load_block_with_acquire_load_tag(
            AtomicBaseBlockVector::load(&raw const (*this).blocks.base, MEMORY_ORDER_ACQUIRE),
            block_index as usize,
            ACQUIRE_LOAD,
        );
        StringForwardingTableRecord::set_forward_string(
            StringForwardingTableBlock::record(block, index_in_block as i32),
            forward_to,
        );
    }

    pub unsafe fn add_external_resource_and_hash<T: Copy, const N: bool>(
        this: *mut Self,
        string: Tagged<String>,
        resource: *mut T,
        raw_hash: u32,
    ) -> i32 {
        let is_one_byte = N;
        let index = AtomicBaseTrue::<i32>::post_inc(&raw mut (*this).next_free_index.base, 0);
        let mut index_in_block: u32 = 0;
        let block_index = Self::block_for_index(index, &raw mut index_in_block);
        let blocks = Self::ensure_capacity(this, block_index);
        let block = BlockVector::load_block_with_acquire_load_tag(blocks, block_index as usize, ACQUIRE_LOAD);
        StringForwardingTableRecord::set_external(
            StringForwardingTableBlock::record(block, index_in_block as i32),
            string,
            resource as *mut ExternalStringResourceBase,
            is_one_byte,
            raw_hash,
        );
        index
    }

    /// Returns true when the resource was set. When an external resource is
    /// already set for the record, false is returned and the resource not stored.
    /// The caller is responsible for disposing the resource.
    pub unsafe fn try_update_external_resource<T: Copy, const N: bool>(
        this: *mut Self,
        index: i32,
        resource: *mut T,
    ) -> bool {
        let is_one_byte = N;
        check_lt!(index, Self::size(this), c"index < size()");
        let mut index_in_block: u32 = 0;
        let block_index = Self::block_for_index(index, &raw mut index_in_block);
        let block = BlockVector::load_block_with_acquire_load_tag(
            AtomicBaseBlockVector::load(&raw const (*this).blocks.base, MEMORY_ORDER_ACQUIRE),
            block_index as usize,
            ACQUIRE_LOAD,
        );
        StringForwardingTableRecord::try_update_external_resource_external_string_resource_base(
            StringForwardingTableBlock::record(block, index_in_block as i32),
            resource as *mut ExternalStringResourceBase,
            is_one_byte,
        )
    }

    pub unsafe fn get_forward_string(
        this: *const Self,
        cage_base: PtrComprCageBase,
        index: i32,
    ) -> Tagged<InternalizedString> {
        check_lt!(index, Self::size(this), c"index < size()");
        let mut index_in_block: u32 = 0;
        let block_index = Self::block_for_index(index, &raw mut index_in_block);
        let block = BlockVector::load_block_with_acquire_load_tag(
            AtomicBaseBlockVector::load(&raw const (*this).blocks.base, MEMORY_ORDER_ACQUIRE),
            block_index as usize,
            ACQUIRE_LOAD,
        );
        StringForwardingTableRecord::forward_string(
            StringForwardingTableBlock::record(block, index_in_block as i32),
            cage_base,
        )
    }

    pub unsafe fn get_forward_string_address(isolate: *mut Isolate, index: i32) -> usize {
        Self::get_forward_string(
            Isolate::string_forwarding_table(isolate),
            PtrComprCageBase::from_isolate(isolate),
            index,
        )
        .base
        .base
        .ptr()
    }

    pub unsafe fn get_raw_hash(this: *const Self, cage_base: PtrComprCageBase, index: i32) -> u32 {
        check_lt!(index, Self::size(this), c"index < size()");
        let mut index_in_block: u32 = 0;
        let block_index = Self::block_for_index(index, &raw mut index_in_block);
        let block = BlockVector::load_block_with_acquire_load_tag(
            AtomicBaseBlockVector::load(&raw const (*this).blocks.base, MEMORY_ORDER_ACQUIRE),
            block_index as usize,
            ACQUIRE_LOAD,
        );
        StringForwardingTableRecord::raw_hash(
            StringForwardingTableBlock::record(block, index_in_block as i32),
            cage_base,
        )
    }

    pub unsafe fn get_raw_hash_static(isolate: *mut Isolate, index: i32) -> u32 {
        Self::get_raw_hash(Isolate::string_forwarding_table(isolate), PtrComprCageBase::from_isolate(isolate), index)
    }

    pub unsafe fn get_external_resource(
        this: *const Self,
        index: i32,
        is_one_byte: *mut bool,
    ) -> *mut ExternalStringResourceBase {
        check_lt!(index, Self::size(this), c"index < size()");
        let mut index_in_block: u32 = 0;
        let block_index = Self::block_for_index(index, &raw mut index_in_block);
        let block = BlockVector::load_block_with_acquire_load_tag(
            AtomicBaseBlockVector::load(&raw const (*this).blocks.base, MEMORY_ORDER_ACQUIRE),
            block_index as usize,
            ACQUIRE_LOAD,
        );
        StringForwardingTableRecord::external_resource(
            StringForwardingTableBlock::record(block, index_in_block as i32),
            is_one_byte,
        )
    }

    /// Dispose all external resources stored in the table.
    pub unsafe fn tear_down(this: *mut Self) {
        rt::scoped!(UnorderedSetUsize, disposed_resources = UnorderedSetUsize::new());
        Self::iterate_elements(
            this,
            &mut TearDownClosure { this_: this, disposed_resources: &raw mut disposed_resources },
        );
        Self::reset(this);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TearDownClosure {
    pub this_: *mut StringForwardingTable,
    pub disposed_resources: *mut UnorderedSetUsize,
}

impl TearDownClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, record: *mut StringForwardingTableRecord) {
        if StringForwardingTableRecord::original_string_object(
            record,
            PtrComprCageBase::from_isolate((*(*this).this_).isolate),
        )
        .base
        .ne(StringForwardingTable::deleted_element().base)
        {
            let resource = StringForwardingTableRecord::external_resource_address(record);
            if resource != NULL_ADDRESS
                && UnorderedSetUsize::count((*this).disposed_resources, &raw const resource) == 0
            {
                StringForwardingTableRecord::dispose_external_resource(record);
                UnorderedSetUsize::insert_x((*this).disposed_resources, &raw const resource);
            }
        }
    }
}

impl StringForwardingTable {
    pub unsafe fn reset(this: *mut Self) {
        let blocks = AtomicBaseBlockVector::load(&raw const (*this).blocks.base, MEMORY_ORDER_RELAXED);
        let mut block_index: u32 = 0;
        while (block_index as usize) < BlockVector::size(blocks) {
            let p = BlockVector::load_block(blocks, block_index as usize);
            if !p.is_null() {
                StringForwardingTableBlock::operator_delete(p as *mut rt::c_void);
            }
            block_index = block_index.wrapping_add(1);
        }
        VectorBlockVector::clear_11(&raw mut (*this).block_vector_storage);
        Self::initialize_block_vector(this);
        AtomicI32::assign(&raw mut (*this).next_free_index, 0);
    }

    pub unsafe fn update_after_young_evacuation(this: *mut Self) {
        // This is only used for the Scavenger.
        if Self::empty(this) {
            return;
        }
        let blocks = AtomicBaseBlockVector::load(&raw const (*this).blocks.base, MEMORY_ORDER_RELAXED);
        let last_block_index = BlockVector::size(blocks).wrapping_sub(1) as u32;
        for block_index in 0..last_block_index {
            let block = BlockVector::load_block_with_acquire_load_tag(blocks, block_index as usize, ACQUIRE_LOAD);
            StringForwardingTableBlock::update_after_young_evacuation(
                block,
                PtrComprCageBase::from_isolate((*this).isolate),
            );
        }
        // Handle last block separately, as it is not filled to capacity.
        let max_index = Self::index_in_block(Self::size(this).wrapping_sub(1), last_block_index).wrapping_add(1) as i32;
        StringForwardingTableBlock::update_after_young_evacuation_with_up_to_index(
            BlockVector::load_block_with_acquire_load_tag(blocks, last_block_index as usize, ACQUIRE_LOAD),
            PtrComprCageBase::from_isolate((*this).isolate),
            max_index,
        );
    }

    pub unsafe fn update_after_full_evacuation(this: *mut Self) {
        if Self::empty(this) {
            return;
        }
        let blocks = AtomicBaseBlockVector::load(&raw const (*this).blocks.base, MEMORY_ORDER_RELAXED);
        let last_block_index = BlockVector::size(blocks).wrapping_sub(1) as u32;
        for block_index in 0..last_block_index {
            let block = BlockVector::load_block_with_acquire_load_tag(blocks, block_index as usize, ACQUIRE_LOAD);
            StringForwardingTableBlock::update_after_full_evacuation(
                block,
                PtrComprCageBase::from_isolate((*this).isolate),
            );
        }
        // Handle last block separately, as it is not filled to capacity.
        let max_index = Self::index_in_block(Self::size(this).wrapping_sub(1), last_block_index).wrapping_add(1) as i32;
        StringForwardingTableBlock::update_after_full_evacuation_with_up_to_index(
            BlockVector::load_block_with_acquire_load_tag(blocks, last_block_index as usize, ACQUIRE_LOAD),
            PtrComprCageBase::from_isolate((*this).isolate),
            max_index,
        );
    }
}
