// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/string-forwarding-table-inl.h, src/objects/string-forwarding-table.cc, src/objects/string-forwarding-table.h

use crate::include::v8_internal::{kHeapObjectTag, kNullAddress, kNullExternalPointer};
use crate::include::v8_primitive::{String__ExternalStringResourceBase, String__ExternalStringResourceBase_vtable};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__atomic::atomic::{
    __Cr___atomic_base_65f19, __Cr___atomic_base_b8bb1, __Cr_atomic_d8969, __atomic_base_BlockVector_ptr_0, atomic_i32,
    atomic_usize,
};
use crate::lib::__atomic::memory_order::{memory_order_acquire, memory_order_relaxed, memory_order_release};
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{__Cr_unique_ptr_Block_7c98d, unique_ptr_BlockVector};
use crate::lib::__vector::vector::vector_unique_ptr_BlockVector;
use crate::lib::unordered_set::unordered_set_usize;
use crate::src::base::atomic_utils::AsAtomicImpl;
use crate::src::base::logging::{CmpLTImpl_i32_i32, V8_Fatal};
use crate::src::base::platform::mutex::{LockGuard, Mutex};
use crate::src::common::globals::{
    AcquireLoadTag, PtrComprCageBase, kAcquireLoad, kBitsPerInt, kRelaxedLoad, kSystemPointerSize, kTaggedSize,
};
use crate::src::common::ptr_compr::{MainCage, V8HeapCompressionSchemeImpl};
use crate::src::copies::base::bits::CountLeadingZeros_u32_32;
use crate::src::copies::lib::__algorithm::fill_n::fill_n_usize_ptr_i32_i32;
use crate::src::copies::lib::__memory::unique_ptr::make_unique_BlockVector_0;
use crate::src::execution::isolate::Isolate;
use crate::src::heap::heap::Heap;
use crate::src::objects::casting::{Cast_HeapObject_Object_Tagged, internal_Cast_Tagged_Object_SourceLocation_520_19179};
use crate::src::objects::compressed_slots::OffHeapCompressedObjectSlot;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::name::Name;
use crate::src::objects::object_predicates::IsHeapObject;
use crate::src::objects::smi::Smi;
use crate::src::objects::string::{InternalizedString, String_};
use crate::src::objects::tagged::{Tagged_HeapObject, Tagged_Object, Tagged_Smi, internal_Tagged_c3d49};
use crate::src::utils::allocation::{AlignedAllocWithRetry, AlignedFree};
use rt::offset_of;

// Include the non-inl header before the rest of the headers.

// Has to be the last include (doesn't have include guards):

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringForwardingTable_Record {
    /// Always a pointer to the string that needs to be transitioned.
    pub original_string_: u32,
    /// The field either stores the forward string object, or a raw hash.
    /// For strings forwarded to an internalized string (to be converted to a
    /// ThinString during GC), this field always contrains the internalized string
    /// object.
    /// It is guaranteed that only computed hash values (LSB = 0) are stored,
    /// therefore a raw hash is distinguishable from a string object by the
    /// heap object tag.
    /// Raw hashes can be overwritten by forward string objects, whereas
    /// forward string objects will never be overwritten once set.
    pub forward_string_or_hash_: u32,
    /// Although this is an external pointer, we are using Address instead of
    /// ExternalPointer_t to not have to deal with the ExternalPointerTable.
    /// This is OK, as the StringForwardingTable is outside of the V8 sandbox.
    /// The LSB is used to indicate whether the external resource is a one-byte
    /// (LSB = 1) or two-byte (LSB = 0) external string resource.
    pub external_resource_: usize,
}

impl StringForwardingTable_Record {
    #[inline]
    pub unsafe fn forward_string(
        this: *const Self,
        cage_base: PtrComprCageBase,
    ) -> internal_Tagged_c3d49<InternalizedString> {
        internal_Cast_Tagged_Object_SourceLocation_520_19179::<InternalizedString>(
            Self::ForwardStringObjectOrHash(this, cage_base),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn OriginalStringObject(this: *const Self, cage_base: PtrComprCageBase) -> Tagged_Object {
        Self::OriginalStringSlot(this).base.Acquire_Load_PtrComprCageBase(cage_base)
    }

    #[inline]
    pub unsafe fn ForwardStringObjectOrHash(this: *const Self, cage_base: PtrComprCageBase) -> Tagged_Object {
        Self::ForwardStringOrHashSlot(this).base.Acquire_Load_PtrComprCageBase(cage_base)
    }

    #[inline]
    pub unsafe fn ExternalResourceAddress(this: *const Self) -> usize {
        AsAtomicImpl::<isize>::Acquire_Load_const_usize(&raw const (*this).external_resource_)
    }

    #[inline]
    pub unsafe fn set_original_string(this: *mut Self, object: Tagged_Object) {
        Self::OriginalStringSlot(this).base.Release_Store(object);
    }

    #[inline]
    pub unsafe fn set_forward_string(this: *mut Self, object: internal_Tagged_c3d49<InternalizedString>) {
        Self::ForwardStringOrHashSlot(this).base.Release_Store(Tagged_Object::new_TaggedImpl_1_usize(object.base.base));
    }

    #[inline]
    pub unsafe fn set_external_resource(this: *mut Self, address: usize) {
        AsAtomicImpl::<isize>::Release_Store_usize(&raw mut (*this).external_resource_, address);
    }

    #[inline]
    pub unsafe fn OriginalStringSlot(
        this: *const Self,
    ) -> OffHeapCompressedObjectSlot<V8HeapCompressionSchemeImpl<MainCage>> {
        OffHeapCompressedObjectSlot::<V8HeapCompressionSchemeImpl<MainCage>>::new_u32_ptr(
            &raw const (*this).original_string_,
        )
    }

    #[inline]
    pub unsafe fn ForwardStringOrHashSlot(
        this: *const Self,
    ) -> OffHeapCompressedObjectSlot<V8HeapCompressionSchemeImpl<MainCage>> {
        OffHeapCompressedObjectSlot::<V8HeapCompressionSchemeImpl<MainCage>>::new_u32_ptr(
            &raw const (*this).forward_string_or_hash_,
        )
    }

    pub const kExternalResourceIsOneByteTag: isize = 1;

    pub const kExternalResourceEncodingMask: isize = 1;

    pub const kExternalResourceAddressMask: isize = !Self::kExternalResourceEncodingMask;

    #[inline]
    pub unsafe fn raw_hash(this: *const Self, cage_base: PtrComprCageBase) -> u32 {
        let hash_or_string = Self::ForwardStringObjectOrHash(this, cage_base);
        let raw_hash: u32 = if IsHeapObject(hash_or_string) {
            Name::RawHash(
                internal_Cast_Tagged_Object_SourceLocation_520_19179::<String_>(
                    hash_or_string,
                    SourceLocation::CurrentIfDebug(),
                )
                .op_arrow() as *mut Name,
            )
        } else {
            hash_or_string.base.ptr() as u32
        };
        raw_hash
    }

    #[inline]
    pub unsafe fn external_resource(
        this: *const Self,
        is_one_byte: *mut bool,
    ) -> *mut String__ExternalStringResourceBase {
        let mut address = Self::ExternalResourceAddress(this);
        *is_one_byte =
            (address & Self::kExternalResourceEncodingMask as usize) == Self::kExternalResourceIsOneByteTag as usize;
        address &= Self::kExternalResourceAddressMask as usize;
        address as *mut String__ExternalStringResourceBase
    }

    #[inline]
    pub unsafe fn set_raw_hash_if_empty(this: *mut Self, raw_hash: u32) {
        // Assert that computed hash values don't overlap with heap object tag.
        const { assert!((kHeapObjectTag & Name::kHashNotComputedMask) != 0) };
        AsAtomicImpl::<i32>::Release_CompareAndSwap_u32(
            &raw mut (*this).forward_string_or_hash_,
            StringForwardingTable::unused_element().value() as u32,
            raw_hash,
        );
    }

    #[inline]
    pub unsafe fn set_external_resource_ExternalStringResourceBase_ptr(
        this: *mut Self,
        resource: *mut String__ExternalStringResourceBase,
        is_one_byte: bool,
    ) {
        let mut address = resource as usize;
        if is_one_byte && address != kNullAddress {
            address |= Self::kExternalResourceIsOneByteTag as usize;
        }
        Self::set_external_resource(this, address);
    }

    #[inline]
    pub unsafe fn SetInternalized(
        this: *mut Self,
        string: internal_Tagged_c3d49<String_>,
        forward_to: internal_Tagged_c3d49<InternalizedString>,
    ) {
        Self::set_original_string(this, Tagged_Object::new_TaggedImpl_1_usize(string.base.base));
        Self::set_forward_string(this, forward_to);
        Self::set_external_resource(this, kNullExternalPointer as usize);
    }

    #[inline]
    pub unsafe fn SetExternal(
        this: *mut Self,
        string: internal_Tagged_c3d49<String_>,
        resource: *mut String__ExternalStringResourceBase,
        is_one_byte: bool,
        raw_hash: u32,
    ) {
        Self::set_original_string(this, Tagged_Object::new_TaggedImpl_1_usize(string.base.base));
        Self::set_raw_hash_if_empty(this, raw_hash);
        Self::set_external_resource_ExternalStringResourceBase_ptr(this, resource, is_one_byte);
    }

    #[inline]
    pub unsafe fn TryUpdateExternalResource_ExternalStringResourceBase_ptr(
        this: *mut Self,
        resource: *mut String__ExternalStringResourceBase,
        is_one_byte: bool,
    ) -> bool {
        let mut address = resource as usize;
        if is_one_byte && address != kNullAddress {
            address |= Self::kExternalResourceIsOneByteTag as usize;
        }
        Self::TryUpdateExternalResource(this, address)
    }

    #[inline]
    pub unsafe fn TryUpdateExternalResource(this: *mut Self, address: usize) -> bool {
        const { assert!(kNullAddress == kNullExternalPointer as usize) };
        // Don't set the external resource if another one is already stored. If we
        // would simply overwrite the resource, the previously stored one would be
        // leaked.
        AsAtomicImpl::<isize>::AcquireRelease_CompareAndSwap_usize(
            &raw mut (*this).external_resource_,
            kNullAddress,
            address,
        ) == kNullAddress
    }

    #[inline]
    pub unsafe fn DisposeExternalResource(this: *mut Self) {
        let mut is_one_byte = false;
        let resource = Self::external_resource(this, &raw mut is_one_byte);
        ((**(resource as *const *const String__ExternalStringResourceBase_vtable)).Dispose)(resource);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringForwardingTable_Block {
    pub capacity_: i32,
    pub elements_: [StringForwardingTable_Record; 1],
}

impl StringForwardingTable_Block {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> i32 { (*this).capacity_ }

    #[inline]
    pub unsafe fn record(this: *mut Self, index: i32) -> *mut StringForwardingTable_Record {
        (&raw mut (*this).elements_ as *mut StringForwardingTable_Record).offset(index as isize)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringForwardingTable_BlockVector {
    pub capacity_: usize,
    pub size_: atomic_usize,
    pub begin_: *mut *mut StringForwardingTable_Block,
}

impl StringForwardingTable_BlockVector {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize { (*this).capacity_ }

    #[inline]
    pub unsafe fn LoadBlock_AcquireLoadTag(
        this: *mut Self,
        index: usize,
        p2: AcquireLoadTag,
    ) -> *mut StringForwardingTable_Block {
        AsAtomicImpl::<isize>::Acquire_Load::<StringForwardingTable_Block>((*this).begin_.add(index))
    }

    #[inline]
    pub unsafe fn LoadBlock(this: *mut Self, index: usize) -> *mut StringForwardingTable_Block {
        *(*this).begin_.add(index)
    }

    #[inline]
    pub unsafe fn AddBlock(this: *mut Self, mut block: __Cr_unique_ptr_Block_7c98d) {
        let _block = rt::guard(&raw mut block);
        AsAtomicImpl::<isize>::Release_Store::<StringForwardingTable_Block>(
            (*this).begin_.add(<__Cr___atomic_base_65f19<usize>>::to_usize(&raw const (*this).size_.base.base)),
            __Cr_unique_ptr_Block_7c98d::release(&raw mut block),
        );
        __Cr___atomic_base_b8bb1::<usize>::__Cr_op_post_inc_i32_120d6(&raw mut (*this).size_.base, 0);
    }

    #[inline]
    pub unsafe fn size(this: *const Self) -> usize {
        <__Cr___atomic_base_65f19<usize>>::to_usize(&raw const (*this).size_.base.base)
    }
}

impl StringForwardingTable {
    #[inline]
    pub unsafe fn size(this: *const Self) -> i32 {
        <__Cr___atomic_base_65f19<i32>>::to_i32(&raw const (*this).next_free_index_.base.base)
    }

    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { Self::size(this) == 0 }

    /// Returns the block for a given index and sets the index within this block
    /// as out parameter.
    #[inline]
    pub unsafe fn BlockForIndex(index: i32, index_in_block: *mut u32) -> u32 {
        // The block is the leftmost set bit of the index, corrected by the size
        // of the first block.
        let block_index = (kBitsPerInt as u32)
            .wrapping_sub(CountLeadingZeros_u32_32(index.wrapping_add(Self::kInitialBlockSize) as u32))
            .wrapping_sub(Self::kInitialBlockSizeHighestBit as u32)
            .wrapping_sub(1);
        *index_in_block = Self::IndexInBlock(index, block_index);
        block_index
    }

    #[inline]
    pub unsafe fn IndexInBlock(index: i32, block_index: u32) -> u32 {
        // Clear out the leftmost set bit (the block index) to get the index within
        // the block.
        index.wrapping_add(Self::kInitialBlockSize) as u32
            & !1u32.wrapping_shl(block_index.wrapping_add(Self::kInitialBlockSizeHighestBit as u32))
    }

    #[inline]
    pub unsafe fn CapacityForBlock(block_index: u32) -> u32 {
        1u32.wrapping_shl(block_index.wrapping_add(Self::kInitialBlockSizeHighestBit as u32))
    }

    #[inline(always)]
    pub unsafe fn IterateElements_Lambda(this: *mut Self, callback: *mut StringForwardingTable_TearDown_Lambda) {
        if Self::empty(this) {
            return;
        }
        let blocks = __atomic_base_BlockVector_ptr_0::__Cr_load_memory_order_const_a0a8f(
            &raw const (*this).blocks_.base,
            memory_order_relaxed,
        );
        let last_block_index = StringForwardingTable_BlockVector::size(blocks).wrapping_sub(1) as u32;
        for block_index in 0..last_block_index {
            let block = StringForwardingTable_BlockVector::LoadBlock(blocks, block_index as usize);
            let mut index: i32 = 0;
            while index < StringForwardingTable_Block::capacity(block) {
                let rec = StringForwardingTable_Block::record(block, index);
                StringForwardingTable_TearDown_Lambda::call(callback, rec);
                index += 1;
            }
        }
        // Handle last block separately, as it is not filled to capacity.
        let max_index = Self::IndexInBlock(Self::size(this).wrapping_sub(1), last_block_index).wrapping_add(1);
        let block = StringForwardingTable_BlockVector::LoadBlock(blocks, last_block_index as usize);
        for index in 0..max_index {
            let rec = StringForwardingTable_Block::record(block, index as i32);
            StringForwardingTable_TearDown_Lambda::call(callback, rec);
        }
    }
}

impl StringForwardingTable_Block {
    pub unsafe fn ctor(this: *mut Self, capacity: i32) {
        (*this).capacity_ = capacity;
        const { assert!(kNullAddress == 0) };
        const { assert!(size_of::<StringForwardingTable_Record>() % size_of::<usize>() == 0) };
        const { assert!(offset_of!(StringForwardingTable_Record, original_string_) == 0) };
        let kRecordPointerSize = (size_of::<StringForwardingTable_Record>() / size_of::<usize>()) as i32;
        fill_n_usize_ptr_i32_i32(
            &raw mut (*this).elements_[0] as *mut usize,
            (*this).capacity_.wrapping_mul(kRecordPointerSize),
            &0,
        );
    }

    pub unsafe fn op_new(size: usize, capacity: i32) -> *mut rt::c_void {
        // Make sure the size given is the size of the Block structure.
        // Make sure the Record class is trivial and has standard layout.
        // Make sure that the elements_ array is at the end of Block, with no padding,
        // so that subsequent elements can be accessed as offsets from elements_.
        const { assert!(offset_of!(Self, elements_) == size_of::<Self>() - size_of::<StringForwardingTable_Record>()) };
        // Make sure that elements_ is aligned when StringTable::Block is aligned.
        const { assert!((align_of::<Self>() + offset_of!(Self, elements_)) % kTaggedSize as usize == 0) };
        let elements_size = (capacity as usize).wrapping_mul(size_of::<StringForwardingTable_Record>());
        // Storage for the first element is already supplied by elements_, so subtract
        // sizeof(Record).
        let new_size = size.wrapping_add(elements_size).wrapping_sub(size_of::<StringForwardingTable_Record>());
        AlignedAllocWithRetry(new_size, kSystemPointerSize as usize)
    }

    pub unsafe fn op_delete(block: *mut rt::c_void) { AlignedFree(block); }

    pub unsafe fn New(capacity: i32) -> __Cr_unique_ptr_Block_7c98d {
        let p_1 = Self::op_new(size_of::<Self>(), capacity) as *mut Self;
        Self::ctor(p_1, capacity);
        __Cr_unique_ptr_Block_7c98d::new_165(p_1)
    }

    pub unsafe fn UpdateAfterYoungEvacuation(this: *mut Self, cage_base: PtrComprCageBase) {
        Self::UpdateAfterYoungEvacuation_i32(this, cage_base, (*this).capacity_);
    }

    pub unsafe fn UpdateAfterFullEvacuation(this: *mut Self, cage_base: PtrComprCageBase) {
        Self::UpdateAfterFullEvacuation_i32(this, cage_base, (*this).capacity_);
    }
}

pub unsafe fn UpdateForwardedSlot_Tagged_HeapObject(
    object: Tagged_HeapObject,
    slot: OffHeapCompressedObjectSlot<V8HeapCompressionSchemeImpl<MainCage>>,
) -> bool {
    let map_word = HeapObject::map_word_RelaxedLoadTag(object.op_arrow(), kRelaxedLoad);
    if map_word.IsForwardingAddress() {
        let forwarded_object = map_word.ToForwardingAddress(object);
        slot.base.Release_Store(Tagged_Object::new_TaggedImpl_1_usize(forwarded_object.base));
        return true;
    }
    false
}

pub unsafe fn UpdateForwardedSlot(
    object: Tagged_Object,
    slot: OffHeapCompressedObjectSlot<V8HeapCompressionSchemeImpl<MainCage>>,
) -> bool {
    if !IsHeapObject(object) {
        return false;
    }
    UpdateForwardedSlot_Tagged_HeapObject(Cast_HeapObject_Object_Tagged(object, SourceLocation::CurrentIfDebug()), slot)
}

impl StringForwardingTable_Block {
    pub unsafe fn UpdateAfterYoungEvacuation_i32(this: *mut Self, cage_base: PtrComprCageBase, up_to_index: i32) {
        for index in 0..up_to_index {
            let slot = StringForwardingTable_Record::OriginalStringSlot(Self::record(this, index));
            let original = slot.base.Acquire_Load_PtrComprCageBase(cage_base);
            if !IsHeapObject(original) {
                continue;
            }
            let object = Cast_HeapObject_Object_Tagged(original, SourceLocation::CurrentIfDebug());
            if Heap::InFromPage_Tagged_HeapObject(object) {
                let was_forwarded = UpdateForwardedSlot_Tagged_HeapObject(object, slot);
                if !was_forwarded {
                    // The object died in young space.
                    slot.base.Release_Store(Tagged_Object::new_TaggedImpl_1_usize(
                        StringForwardingTable::deleted_element().base,
                    ));
                }
            }
        }
    }

    pub unsafe fn UpdateAfterFullEvacuation_i32(this: *mut Self, cage_base: PtrComprCageBase, up_to_index: i32) {
        for index in 0..up_to_index {
            let original_slot = StringForwardingTable_Record::OriginalStringSlot(Self::record(this, index));
            let original = original_slot.base.Acquire_Load_PtrComprCageBase(cage_base);
            if !IsHeapObject(original) {
                continue;
            }
            UpdateForwardedSlot_Tagged_HeapObject(
                Cast_HeapObject_Object_Tagged(original, SourceLocation::CurrentIfDebug()),
                original_slot,
            );
            // During mark compact the forwarded (internalized) string may have been
            // evacuated.
            let forward_slot = StringForwardingTable_Record::ForwardStringOrHashSlot(Self::record(this, index));
            let forward = forward_slot.base.Acquire_Load_PtrComprCageBase(cage_base);
            UpdateForwardedSlot(forward, forward_slot);
        }
    }
}

impl StringForwardingTable_BlockVector {
    pub unsafe fn ctor(this: *mut Self, capacity: usize) {
        (*this).capacity_ = capacity;
        (*this).size_ = atomic_usize::__Cr_new_T_c444d(0);
        (*this).begin_ = allocator::<*mut StringForwardingTable_Block>::__Cr_allocate_usize_4c8a3(
            &raw mut (*this).capacity_ as *mut allocator<*mut StringForwardingTable_Block>,
            capacity,
        );
    }

    pub unsafe fn dtor(this: *mut Self) {
        allocator::<*mut StringForwardingTable_Block>::__Cr_deallocate_T_usize_9d1a1(
            &raw mut (*this).capacity_ as *mut allocator<*mut StringForwardingTable_Block>,
            (*this).begin_,
            Self::capacity(this),
        );
    }

    pub unsafe fn Grow(data: *mut Self, capacity: usize, mutex: *const Mutex) -> unique_ptr_BlockVector {
        let mut new_data = make_unique_BlockVector_0(capacity);
        let _new_data = rt::guard(&raw mut new_data);
        // Copy pointers to blocks from the old to the new vector.
        let mut i: usize = 0;
        while i < Self::size(data) {
            *(*new_data.op_arrow()).begin_.add(i) = Self::LoadBlock(data, i);
            i += 1;
        }
        let a_1 = Self::size(data);
        atomic_usize::op_assign(&raw mut (*new_data.op_arrow()).size_, a_1);
        core::mem::forget(_new_data);
        new_data
    }
}

impl StringForwardingTable {
    pub unsafe fn ctor(this: *mut Self, isolate: *mut Isolate) {
        (*this).isolate_ = isolate;
        (*this).blocks_ = __Cr_atomic_d8969::<*mut StringForwardingTable_BlockVector>::__Cr_new_4d469();
        (*this).block_vector_storage_ = vector_unique_ptr_BlockVector::new();
        (*this).next_free_index_ = atomic_i32::__Cr_new_T_c444d(0);
        Mutex::ctor(&raw mut (*this).grow_mutex_);
        Self::InitializeBlockVector(this);
    }

    pub unsafe fn dtor(this: *mut Self) {
        let blocks = __atomic_base_BlockVector_ptr_0::__Cr_load_memory_order_const_a0a8f(
            &raw const (*this).blocks_.base,
            memory_order_relaxed,
        );
        let mut block_index: u32 = 0;
        while (block_index as usize) < StringForwardingTable_BlockVector::size(blocks) {
            let p_1 = StringForwardingTable_BlockVector::LoadBlock(blocks, block_index as usize);
            if !p_1.is_null() {
                StringForwardingTable_Block::op_delete(p_1 as *mut rt::c_void);
            }
            block_index = block_index.wrapping_add(1);
        }
        Mutex::dtor(&raw mut (*this).grow_mutex_);
        vector_unique_ptr_BlockVector::__Cr_dtor_0aa35(&raw mut (*this).block_vector_storage_);
    }

    pub unsafe fn InitializeBlockVector(this: *mut Self) {
        let blocks = (*vector_unique_ptr_BlockVector::__Cr_emplace_back_T_1091_e9251(
            &raw mut (*this).block_vector_storage_,
            &mut rt::scoped(make_unique_BlockVector_0(Self::kInitialBlockVectorCapacity as usize)).0,
        ))
        .get();
        StringForwardingTable_BlockVector::AddBlock(blocks, StringForwardingTable_Block::New(Self::kInitialBlockSize));
        __atomic_base_BlockVector_ptr_0::store(&raw mut (*this).blocks_.base, blocks, memory_order_relaxed);
    }

    /// Ensure that |block| exists in the BlockVector already. If not, a new block
    /// is created (with capacity double the capacity of the last block) and
    /// inserted into the BlockVector. The BlockVector itself might grow (to double
    /// the capacity).
    pub unsafe fn EnsureCapacity(this: *mut Self, block_index: u32) -> *mut StringForwardingTable_BlockVector {
        let mut blocks = __atomic_base_BlockVector_ptr_0::__Cr_load_memory_order_const_a0a8f(
            &raw const (*this).blocks_.base,
            memory_order_acquire,
        );
        if block_index as usize >= StringForwardingTable_BlockVector::size(blocks) {
            let _table_grow_guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).grow_mutex_));
            // Reload the vector, as another thread could have grown it.
            blocks = __atomic_base_BlockVector_ptr_0::__Cr_load_memory_order_const_a0a8f(
                &raw const (*this).blocks_.base,
                memory_order_relaxed,
            );
            // Check again if we need to grow under lock.
            if block_index as usize >= StringForwardingTable_BlockVector::size(blocks) {
                // Grow the vector if the block to insert is greater than the vectors
                // capacity.
                if block_index as usize >= StringForwardingTable_BlockVector::capacity(blocks) {
                    let mut new_blocks = StringForwardingTable_BlockVector::Grow(
                        blocks,
                        StringForwardingTable_BlockVector::capacity(blocks).wrapping_mul(2),
                        &raw const (*this).grow_mutex_,
                    );
                    let _new_blocks = rt::guard(&raw mut new_blocks);
                    vector_unique_ptr_BlockVector::__Cr_push_back_T_73067(
                        &raw mut (*this).block_vector_storage_,
                        &raw mut new_blocks,
                    );
                    blocks = (*vector_unique_ptr_BlockVector::back(&raw mut (*this).block_vector_storage_)).get();
                    __atomic_base_BlockVector_ptr_0::store(&raw mut (*this).blocks_.base, blocks, memory_order_release);
                }
                let capacity = Self::CapacityForBlock(block_index);
                let mut new_block = StringForwardingTable_Block::New(capacity as i32);
                let _new_block = rt::guard(&raw mut new_block);
                StringForwardingTable_BlockVector::AddBlock(
                    blocks,
                    __Cr_unique_ptr_Block_7c98d::new(&raw mut new_block),
                );
            }
        }
        blocks
    }

    /// Returns the index of the added record.
    pub unsafe fn AddForwardString(
        this: *mut Self,
        string: internal_Tagged_c3d49<String_>,
        forward_to: internal_Tagged_c3d49<InternalizedString>,
    ) -> i32 {
        let index =
            __Cr___atomic_base_b8bb1::<i32>::__Cr_op_post_inc_i32_e96f3(&raw mut (*this).next_free_index_.base, 0);
        let mut index_in_block: u32 = 0;
        let block_index = Self::BlockForIndex(index, &raw mut index_in_block);
        let blocks = Self::EnsureCapacity(this, block_index);
        let block =
            StringForwardingTable_BlockVector::LoadBlock_AcquireLoadTag(blocks, block_index as usize, kAcquireLoad);
        StringForwardingTable_Record::SetInternalized(
            StringForwardingTable_Block::record(block, index_in_block as i32),
            string,
            forward_to,
        );
        index
    }

    pub unsafe fn UpdateForwardString(
        this: *mut Self,
        index: i32,
        forward_to: internal_Tagged_c3d49<InternalizedString>,
    ) {
        let _cmp = CmpLTImpl_i32_i32(index, Self::size(this));
        rt::check!(_cmp, V8_Fatal, c"index < size()");
        let mut index_in_block: u32 = 0;
        let block_index = Self::BlockForIndex(index, &raw mut index_in_block);
        let block = StringForwardingTable_BlockVector::LoadBlock_AcquireLoadTag(
            __atomic_base_BlockVector_ptr_0::__Cr_load_memory_order_const_a0a8f(
                &raw const (*this).blocks_.base,
                memory_order_acquire,
            ),
            block_index as usize,
            kAcquireLoad,
        );
        StringForwardingTable_Record::set_forward_string(
            StringForwardingTable_Block::record(block, index_in_block as i32),
            forward_to,
        );
    }

    pub unsafe fn AddExternalResourceAndHash<T: Copy, const N: bool>(
        this: *mut Self,
        string: internal_Tagged_c3d49<String_>,
        resource: *mut T,
        raw_hash: u32,
    ) -> i32 {
        let is_one_byte = N;
        let index =
            __Cr___atomic_base_b8bb1::<i32>::__Cr_op_post_inc_i32_e96f3(&raw mut (*this).next_free_index_.base, 0);
        let mut index_in_block: u32 = 0;
        let block_index = Self::BlockForIndex(index, &raw mut index_in_block);
        let blocks = Self::EnsureCapacity(this, block_index);
        let block =
            StringForwardingTable_BlockVector::LoadBlock_AcquireLoadTag(blocks, block_index as usize, kAcquireLoad);
        StringForwardingTable_Record::SetExternal(
            StringForwardingTable_Block::record(block, index_in_block as i32),
            string,
            resource as *mut String__ExternalStringResourceBase,
            is_one_byte,
            raw_hash,
        );
        index
    }

    /// Returns true when the resource was set. When an external resource is
    /// already set for the record, false is returned and the resource not stored.
    /// The caller is responsible for disposing the resource.
    pub unsafe fn TryUpdateExternalResource<T: Copy, const N: bool>(
        this: *mut Self,
        index: i32,
        resource: *mut T,
    ) -> bool {
        let is_one_byte = N;
        let _cmp = CmpLTImpl_i32_i32(index, Self::size(this));
        rt::check!(_cmp, V8_Fatal, c"index < size()");
        let mut index_in_block: u32 = 0;
        let block_index = Self::BlockForIndex(index, &raw mut index_in_block);
        let block = StringForwardingTable_BlockVector::LoadBlock_AcquireLoadTag(
            __atomic_base_BlockVector_ptr_0::__Cr_load_memory_order_const_a0a8f(
                &raw const (*this).blocks_.base,
                memory_order_acquire,
            ),
            block_index as usize,
            kAcquireLoad,
        );
        StringForwardingTable_Record::TryUpdateExternalResource_ExternalStringResourceBase_ptr(
            StringForwardingTable_Block::record(block, index_in_block as i32),
            resource as *mut String__ExternalStringResourceBase,
            is_one_byte,
        )
    }

    pub unsafe fn GetForwardString(
        this: *const Self,
        cage_base: PtrComprCageBase,
        index: i32,
    ) -> internal_Tagged_c3d49<InternalizedString> {
        let _cmp = CmpLTImpl_i32_i32(index, Self::size(this));
        rt::check!(_cmp, V8_Fatal, c"index < size()");
        let mut index_in_block: u32 = 0;
        let block_index = Self::BlockForIndex(index, &raw mut index_in_block);
        let block = StringForwardingTable_BlockVector::LoadBlock_AcquireLoadTag(
            __atomic_base_BlockVector_ptr_0::__Cr_load_memory_order_const_a0a8f(
                &raw const (*this).blocks_.base,
                memory_order_acquire,
            ),
            block_index as usize,
            kAcquireLoad,
        );
        StringForwardingTable_Record::forward_string(
            StringForwardingTable_Block::record(block, index_in_block as i32),
            cage_base,
        )
    }

    pub unsafe fn GetForwardStringAddress(isolate: *mut Isolate, index: i32) -> usize {
        Self::GetForwardString(
            Isolate::string_forwarding_table(isolate),
            PtrComprCageBase::new_Isolate_ptr(isolate),
            index,
        )
        .base
        .base
        .ptr()
    }

    pub unsafe fn GetRawHash(this: *const Self, cage_base: PtrComprCageBase, index: i32) -> u32 {
        let _cmp = CmpLTImpl_i32_i32(index, Self::size(this));
        rt::check!(_cmp, V8_Fatal, c"index < size()");
        let mut index_in_block: u32 = 0;
        let block_index = Self::BlockForIndex(index, &raw mut index_in_block);
        let block = StringForwardingTable_BlockVector::LoadBlock_AcquireLoadTag(
            __atomic_base_BlockVector_ptr_0::__Cr_load_memory_order_const_a0a8f(
                &raw const (*this).blocks_.base,
                memory_order_acquire,
            ),
            block_index as usize,
            kAcquireLoad,
        );
        StringForwardingTable_Record::raw_hash(
            StringForwardingTable_Block::record(block, index_in_block as i32),
            cage_base,
        )
    }

    pub unsafe fn GetRawHashStatic(isolate: *mut Isolate, index: i32) -> u32 {
        Self::GetRawHash(Isolate::string_forwarding_table(isolate), PtrComprCageBase::new_Isolate_ptr(isolate), index)
    }

    pub unsafe fn GetExternalResource(
        this: *const Self,
        index: i32,
        is_one_byte: *mut bool,
    ) -> *mut String__ExternalStringResourceBase {
        let _cmp = CmpLTImpl_i32_i32(index, Self::size(this));
        rt::check!(_cmp, V8_Fatal, c"index < size()");
        let mut index_in_block: u32 = 0;
        let block_index = Self::BlockForIndex(index, &raw mut index_in_block);
        let block = StringForwardingTable_BlockVector::LoadBlock_AcquireLoadTag(
            __atomic_base_BlockVector_ptr_0::__Cr_load_memory_order_const_a0a8f(
                &raw const (*this).blocks_.base,
                memory_order_acquire,
            ),
            block_index as usize,
            kAcquireLoad,
        );
        StringForwardingTable_Record::external_resource(
            StringForwardingTable_Block::record(block, index_in_block as i32),
            is_one_byte,
        )
    }

    /// Dispose all external resources stored in the table.
    pub unsafe fn TearDown(this: *mut Self) {
        let mut disposed_resources = unordered_set_usize::new();
        let _disposed_resources = rt::guard(&raw mut disposed_resources);
        Self::IterateElements_Lambda(
            this,
            &mut StringForwardingTable_TearDown_Lambda { this_: this, disposed_resources: &raw mut disposed_resources },
        );
        Self::Reset(this);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringForwardingTable_TearDown_Lambda {
    pub this_: *mut StringForwardingTable,
    pub disposed_resources: *mut unordered_set_usize,
}

impl StringForwardingTable_TearDown_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, record: *mut StringForwardingTable_Record) {
        if StringForwardingTable_Record::OriginalStringObject(
            record,
            PtrComprCageBase::new_Isolate_ptr((*(*this).this_).isolate_),
        )
        .base
        .op_ne::<1>(StringForwardingTable::deleted_element().base)
        {
            let resource = StringForwardingTable_Record::ExternalResourceAddress(record);
            if resource != kNullAddress
                && unordered_set_usize::count_usize_ref((*this).disposed_resources, &raw const resource) == 0
            {
                StringForwardingTable_Record::DisposeExternalResource(record);
                unordered_set_usize::__Cr_insert_usize_ref_a9a43((*this).disposed_resources, &raw const resource);
            }
        }
    }
}

impl StringForwardingTable {
    pub unsafe fn Reset(this: *mut Self) {
        let blocks = __atomic_base_BlockVector_ptr_0::__Cr_load_memory_order_const_a0a8f(
            &raw const (*this).blocks_.base,
            memory_order_relaxed,
        );
        let mut block_index: u32 = 0;
        while (block_index as usize) < StringForwardingTable_BlockVector::size(blocks) {
            let p_1 = StringForwardingTable_BlockVector::LoadBlock(blocks, block_index as usize);
            if !p_1.is_null() {
                StringForwardingTable_Block::op_delete(p_1 as *mut rt::c_void);
            }
            block_index = block_index.wrapping_add(1);
        }
        vector_unique_ptr_BlockVector::__Cr_clear_392fa(&raw mut (*this).block_vector_storage_);
        Self::InitializeBlockVector(this);
        atomic_i32::op_assign(&raw mut (*this).next_free_index_, 0);
    }

    pub unsafe fn UpdateAfterYoungEvacuation(this: *mut Self) {
        // This is only used for the Scavenger.
        if Self::empty(this) {
            return;
        }
        let blocks = __atomic_base_BlockVector_ptr_0::__Cr_load_memory_order_const_a0a8f(
            &raw const (*this).blocks_.base,
            memory_order_relaxed,
        );
        let last_block_index = StringForwardingTable_BlockVector::size(blocks).wrapping_sub(1) as u32;
        for block_index in 0..last_block_index {
            let block =
                StringForwardingTable_BlockVector::LoadBlock_AcquireLoadTag(blocks, block_index as usize, kAcquireLoad);
            StringForwardingTable_Block::UpdateAfterYoungEvacuation(
                block,
                PtrComprCageBase::new_Isolate_ptr((*this).isolate_),
            );
        }
        // Handle last block separately, as it is not filled to capacity.
        let max_index = Self::IndexInBlock(Self::size(this).wrapping_sub(1), last_block_index).wrapping_add(1) as i32;
        StringForwardingTable_Block::UpdateAfterYoungEvacuation_i32(
            StringForwardingTable_BlockVector::LoadBlock_AcquireLoadTag(
                blocks,
                last_block_index as usize,
                kAcquireLoad,
            ),
            PtrComprCageBase::new_Isolate_ptr((*this).isolate_),
            max_index,
        );
    }

    pub unsafe fn UpdateAfterFullEvacuation(this: *mut Self) {
        if Self::empty(this) {
            return;
        }
        let blocks = __atomic_base_BlockVector_ptr_0::__Cr_load_memory_order_const_a0a8f(
            &raw const (*this).blocks_.base,
            memory_order_relaxed,
        );
        let last_block_index = StringForwardingTable_BlockVector::size(blocks).wrapping_sub(1) as u32;
        for block_index in 0..last_block_index {
            let block =
                StringForwardingTable_BlockVector::LoadBlock_AcquireLoadTag(blocks, block_index as usize, kAcquireLoad);
            StringForwardingTable_Block::UpdateAfterFullEvacuation(
                block,
                PtrComprCageBase::new_Isolate_ptr((*this).isolate_),
            );
        }
        // Handle last block separately, as it is not filled to capacity.
        let max_index = Self::IndexInBlock(Self::size(this).wrapping_sub(1), last_block_index).wrapping_add(1) as i32;
        StringForwardingTable_Block::UpdateAfterFullEvacuation_i32(
            StringForwardingTable_BlockVector::LoadBlock_AcquireLoadTag(
                blocks,
                last_block_index as usize,
                kAcquireLoad,
            ),
            PtrComprCageBase::new_Isolate_ptr((*this).isolate_),
            max_index,
        );
    }
}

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
    pub isolate_: *mut Isolate,
    pub blocks_: __Cr_atomic_d8969<*mut StringForwardingTable_BlockVector>,
    /// We need a vector of BlockVectors to keep old BlockVectors alive when we
    /// grow the table, due to concurrent reads that may still hold a pointer to
    /// them. |block_vector_sotrage_| is only accessed while we grow with the mutex
    /// held. All regular access go through |block_|, which holds a pointer to the
    /// current BlockVector.
    pub block_vector_storage_: vector_unique_ptr_BlockVector,
    pub next_free_index_: atomic_i32,
    pub grow_mutex_: Mutex,
}

impl StringForwardingTable {
    /// Capacity for the first block.
    pub const kInitialBlockSize: i32 = 16;

    pub const kInitialBlockSizeHighestBit: i32 = 4;

    /// Initial capacity in the block vector.
    pub const kInitialBlockVectorCapacity: i32 = 4;

    #[inline]
    pub unsafe fn unused_element() -> Tagged_Smi { Smi::FromInt(0) }

    #[inline]
    pub unsafe fn deleted_element() -> Tagged_Smi { Smi::FromInt(1) }
}
