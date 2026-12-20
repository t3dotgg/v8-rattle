// Copyright 2016 the V8 project authors. All rights reserved.
// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/slot-set.cc, src/heap/slot-set.h

use crate::include::v8_internal::{KB, kNullAddress};
use crate::lib::__tree::{__tree_const_iterator_6421, __tree_node___value_type_u32_u32_void_ptr};
use crate::lib::__vector::vector::vector_TypedSlot;
use crate::lib::map::{__Cr_op_eq_T_T_70eaf, __map_const_iterator, map_u32_u32};
use crate::src::base::atomic_utils::AsAtomicImpl;
use crate::src::base::bit_field::{
    BitField_SlotType_29_3, BitField_i32_0_29, base_kMask_06b60, base_kShift_185f4, base_kShift_445f6,
};
use crate::src::base::build_config::kPageSizeBits;
use crate::src::base::logging::V8_Fatal;
use crate::src::common::globals::{kBitsPerByte, kSystemPointerSize, kTaggedSize};
use crate::src::heap::base::basic_slot_set::{
    BasicSlotSet, BasicSlotSet_Bucket, BasicSlotSet_EmptyBucketMode, FREE_EMPTY_BUCKETS, KEEP_SLOT, SlotCallbackResult,
    kBitsPerCell, kCellsPerBucket,
};
use crate::src::heap::mark_compact::{
    MarkCompactCollector_MarkObjectsFromClientHeap_Lambda_2018,
    MarkCompactCollector_MarkObjectsFromClientHeap_Lambda_2044,
    MarkCompactCollector_MarkObjectsFromClientHeap_Lambda_2069,
    MarkCompactCollector_UpdatePointersInClientHeap_Lambda_5617,
    MarkCompactCollector_UpdatePointersInClientHeap_Lambda_5632,
    MarkCompactCollector_UpdatePointersInClientHeap_Lambda_5649,
    RememberedSetUpdatingItem_UpdateTypedOldToNewPointers_Lambda_5430,
    RememberedSetUpdatingItem_UpdateTypedOldToOldPointers_Lambda,
    RememberedSetUpdatingItem_UpdateUntypedOldToNewPointers_Lambda,
    RememberedSetUpdatingItem_UpdateUntypedOldToOldPointers_Lambda_5287,
    RememberedSetUpdatingItem_UpdateUntypedOldToOldPointers_Lambda_5300,
    RememberedSetUpdatingItem_UpdateUntypedTrustedToCodePointers_Lambda,
    RememberedSetUpdatingItem_UpdateUntypedTrustedToTrustedPointers_Lambda_5377,
    RememberedSetUpdatingItem_UpdateUntypedTrustedToTrustedPointers_Lambda_5391,
};
use crate::src::heap::minor_mark_sweep::{
    YoungGenerationRememberedSetsMarkingWorklist_MarkingItem_MarkTypedPointers_Lambda,
    YoungGenerationRememberedSetsMarkingWorklist_MarkingItem_MarkUntypedPointers_Lambda,
};
use crate::src::heap::remembered_set::RememberedSet_RemoveRangeTyped_Lambda;
use crate::src::heap::scavenger::{
    Scavenger_ScavengePage_Lambda_2481, Scavenger_ScavengePage_Lambda_2502, Scavenger_ScavengePage_Lambda_2550,
};
use crate::src::heap::young_generation_marking_visitor::YoungGenerationMarkingVisitor;
use crate::src::objects::compressed_slots::CompressedMaybeObjectSlot;
use crate::src::utils::allocation::{AlignedAllocWithRetry, AlignedFree};
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::heap_unittest::GetRememberedSetSize_Lambda;

impl TypedSlots {
    pub unsafe fn dtor(this: *mut Self) {
        (*this).vptr = &raw const TypedSlots_VTABLE.0.0.slots as *const rt::Table;
        let mut chunk = (*this).head_;
        while !chunk.is_null() {
            let next = (*chunk).next;
            if !chunk.is_null() {
                TypedSlots_Chunk::dtor(chunk);
                rt::operator_delete(chunk as *mut rt::c_void);
            }
            chunk = next;
        }
        (*this).head_ = std::ptr::null_mut::<TypedSlots_Chunk>();
        (*this).tail_ = std::ptr::null_mut::<TypedSlots_Chunk>();
    }

    pub unsafe fn Insert(this: *mut Self, type_: SlotType, offset: u32) {
        let slot = TypedSlots_TypedSlot {
            type_and_offset: BitField_SlotType_29_3::base_encode_T_32665::<{ base_kShift_445f6 }>(type_)
                | BitField_i32_0_29::base_encode_i32_4bdc3::<
                    { BitField_i32_0_29::base_kMax_433d7 },
                    { base_kShift_185f4 },
                >(offset as i32),
        };
        let chunk = Self::EnsureChunk(this);
        vector_TypedSlot::__Cr_push_back_T_7444b(&raw mut (*chunk).buffer, slot);
    }

    pub unsafe fn Merge(this: *mut Self, other: *mut Self) {
        if (*other).head_.is_null() {
            return;
        }
        if (*this).head_.is_null() {
            (*this).head_ = (*other).head_;
            (*this).tail_ = (*other).tail_;
        } else {
            (*(*this).tail_).next = (*other).head_;
            (*this).tail_ = (*other).tail_;
        }
        (*other).head_ = std::ptr::null_mut::<TypedSlots_Chunk>();
        (*other).tail_ = std::ptr::null_mut::<TypedSlots_Chunk>();
    }

    pub unsafe fn EnsureChunk(this: *mut Self) -> *mut TypedSlots_Chunk {
        if (*this).head_.is_null() {
            (*this).tail_ = Self::NewChunk(this, std::ptr::null_mut::<TypedSlots_Chunk>(), Self::kInitialBufferSize);
            (*this).head_ = (*this).tail_;
        }
        if vector_TypedSlot::size(&raw const (*(*this).head_).buffer)
            == vector_TypedSlot::capacity(&raw const (*(*this).head_).buffer)
        {
            (*this).head_ = Self::NewChunk(
                this,
                (*this).head_,
                Self::NextCapacity(vector_TypedSlot::capacity(&raw const (*(*this).head_).buffer)),
            );
        }
        (*this).head_
    }

    pub unsafe fn NewChunk(this: *mut Self, next: *mut TypedSlots_Chunk, capacity: usize) -> *mut TypedSlots_Chunk {
        let chunk = rt::new_at(
            rt::operator_new(size_of::<TypedSlots_Chunk>()) as *mut TypedSlots_Chunk,
            TypedSlots_Chunk::new(),
        );
        (*chunk).next = next;
        vector_TypedSlot::__Cr_reserve_usize_4df19(&raw mut (*chunk).buffer, capacity);
        chunk
    }
}

impl TypedSlotSet {
    /// Clears all slots that have the offset in the specified ranges.
    /// This can run concurrently to Iterate().
    pub unsafe fn ClearInvalidSlots(this: *mut Self, invalid_ranges: *const map_u32_u32) {
        Self::internal_IterateSlotsInRanges_Lambda_Lambda_map_u32_u32_ref_78_f91a4(
            this,
            TypedSlotSet_ClearInvalidSlots_Lambda { _empty: 0 },
            invalid_ranges,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypedSlotSet_ClearInvalidSlots_Lambda {
    pub _empty: u8,
}

impl TypedSlotSet_ClearInvalidSlots_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, slot: *mut TypedSlots_TypedSlot) { *slot = TypedSlotSet::ClearedTypedSlot(); }
}

impl TypedSlotSet {
    /// Asserts that there are no recorded slots in the specified ranges.
    pub unsafe fn AssertNoInvalidSlots(this: *mut Self, invalid_ranges: *const map_u32_u32) {
        Self::internal_IterateSlotsInRanges_Lambda_Lambda_map_u32_u32_ref_78_98a4e(
            this,
            TypedSlotSet_AssertNoInvalidSlots_Lambda { _empty: 0 },
            invalid_ranges,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypedSlotSet_AssertNoInvalidSlots_Lambda {
    pub _empty: u8,
}

impl TypedSlotSet_AssertNoInvalidSlots_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, slot: *mut TypedSlots_TypedSlot) {
        V8_Fatal(c"Check failed: %s.".as_ptr(), rt::va!(c"No slot in ranges expected.".as_ptr()))
    }
}

impl TypedSlotSet {
    pub unsafe fn internal_IterateSlotsInRanges_Lambda_Lambda_map_u32_u32_ref_78_f91a4(
        this: *mut Self,
        callback: TypedSlotSet_ClearInvalidSlots_Lambda,
        ranges: *const map_u32_u32,
    ) {
        if map_u32_u32::empty(ranges) {
            return;
        }
        let mut chunk = Self::LoadHead(this);
        while !chunk.is_null() {
            for slot in rt::each(
                vector_TypedSlot::begin(&raw mut (*chunk).buffer).__i_,
                vector_TypedSlot::end(&raw mut (*chunk).buffer).__i_,
            ) {
                let type_ = BitField_SlotType_29_3::base_decode_u32_b9b77::<{ base_kMask_06b60 }, { base_kShift_445f6 }>(
                    (*slot).type_and_offset,
                );
                if type_ == slot_type::kCleared {
                    continue;
                }
                let offset = BitField_i32_0_29::base_decode_u32_94e85::<
                    { BitField_i32_0_29::base_kMask_01f78 },
                    { base_kShift_185f4 },
                >((*slot).type_and_offset) as u32;
                let mut upper_bound = map_u32_u32::upper_bound_u32_ref_const(ranges, &raw const offset);
                if __Cr_op_eq_T_T_70eaf::<u32, u32, __tree_node___value_type_u32_u32_void_ptr>(
                    upper_bound,
                    map_u32_u32::begin_const::<__tree_node___value_type_u32_u32_void_ptr>(ranges),
                ) {
                    continue;
                }
                // upper_bounds points to the invalid range after the given slot. Hence,
                // we have to go to the previous element.
                __map_const_iterator::<__tree_const_iterator_6421>::op_post_dec(&raw mut upper_bound, 0);
                if (*__map_const_iterator::<__tree_const_iterator_6421>::__Cr_op_arrow_const_58c93(
                    &raw const upper_bound,
                ))
                .second
                    > offset
                {
                    TypedSlotSet_ClearInvalidSlots_Lambda::call(&raw const callback, slot);
                }
            }
            chunk = Self::LoadNext(this, chunk);
        }
    }

    pub unsafe fn internal_IterateSlotsInRanges_Lambda_Lambda_map_u32_u32_ref_78_98a4e(
        this: *mut Self,
        callback: TypedSlotSet_AssertNoInvalidSlots_Lambda,
        ranges: *const map_u32_u32,
    ) {
        if map_u32_u32::empty(ranges) {
            return;
        }
        let mut chunk = Self::LoadHead(this);
        while !chunk.is_null() {
            for slot in rt::each(
                vector_TypedSlot::begin(&raw mut (*chunk).buffer).__i_,
                vector_TypedSlot::end(&raw mut (*chunk).buffer).__i_,
            ) {
                let type_ = BitField_SlotType_29_3::base_decode_u32_b9b77::<{ base_kMask_06b60 }, { base_kShift_445f6 }>(
                    (*slot).type_and_offset,
                );
                if type_ == slot_type::kCleared {
                    continue;
                }
                let offset = BitField_i32_0_29::base_decode_u32_94e85::<
                    { BitField_i32_0_29::base_kMask_01f78 },
                    { base_kShift_185f4 },
                >((*slot).type_and_offset) as u32;
                let mut upper_bound = map_u32_u32::upper_bound_u32_ref_const(ranges, &raw const offset);
                if __Cr_op_eq_T_T_70eaf::<u32, u32, __tree_node___value_type_u32_u32_void_ptr>(
                    upper_bound,
                    map_u32_u32::begin_const::<__tree_node___value_type_u32_u32_void_ptr>(ranges),
                ) {
                    continue;
                }
                // upper_bounds points to the invalid range after the given slot. Hence,
                // we have to go to the previous element.
                __map_const_iterator::<__tree_const_iterator_6421>::op_post_dec(&raw mut upper_bound, 0);
                if (*__map_const_iterator::<__tree_const_iterator_6421>::__Cr_op_arrow_const_58c93(
                    &raw const upper_bound,
                ))
                .second
                    > offset
                {
                    TypedSlotSet_AssertNoInvalidSlots_Lambda::call(&raw const callback, slot);
                }
            }
            chunk = Self::LoadNext(this, chunk);
        }
    }
}

/// Possibly empty buckets (buckets that do not contain any slots) are discovered
/// by the scavenger. Buckets might become non-empty when promoting objects later
/// or in another thread, so all those buckets need to be revisited.
/// Track possibly empty buckets within a SlotSet in this data structure. The
/// class contains a word-sized bitmap, in case more bits are needed the bitmap
/// is replaced with a pointer to a malloc-allocated bitmap.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PossiblyEmptyBuckets {
    pub bitmap_: usize,
}

impl rt::Destroy for PossiblyEmptyBuckets {
    #[inline(always)]
    unsafe fn destroy(this: *mut PossiblyEmptyBuckets) { PossiblyEmptyBuckets::dtor(this) }
}

impl PossiblyEmptyBuckets {
    #[inline]
    pub unsafe fn new() -> Self { Self { bitmap_: kNullAddress } }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::Release(this); }

    #[inline]
    pub unsafe fn Release(this: *mut Self) {
        if Self::IsAllocated(this) {
            AlignedFree(Self::BitmapArray(this) as *mut rt::c_void);
        }
        (*this).bitmap_ = kNullAddress;
    }

    #[inline]
    pub unsafe fn Insert(this: *mut Self, bucket_index: usize, buckets: usize) {
        if Self::IsAllocated(this) {
            Self::InsertAllocated(this, bucket_index);
        } else if bucket_index.wrapping_add(1) < Self::kBitsPerWord as usize {
            (*this).bitmap_ |= 1usize.wrapping_shl(bucket_index.wrapping_add(1) as u32);
        } else {
            Self::Allocate(this, buckets);
            Self::InsertAllocated(this, bucket_index);
        }
    }

    #[inline]
    pub unsafe fn Contains(this: *mut Self, bucket_index: usize) -> bool {
        if Self::IsAllocated(this) {
            let word_idx = bucket_index / Self::kBitsPerWord as usize;
            let word = Self::BitmapArray(this).add(word_idx);
            (*word & (1 << (bucket_index % Self::kBitsPerWord as usize))) != 0
        } else if bucket_index.wrapping_add(1) < Self::kBitsPerWord as usize {
            ((*this).bitmap_ & 1usize.wrapping_shl(bucket_index.wrapping_add(1) as u32)) != 0
        } else {
            false
        }
    }

    #[inline]
    pub unsafe fn IsEmpty(this: *const Self) -> bool { (*this).bitmap_ == kNullAddress }

    pub const kPointerTag: usize = 1;

    pub const kWordSize: i32 = size_of::<usize>() as i32;

    pub const kBitsPerWord: i32 = Self::kWordSize * kBitsPerByte;

    #[inline]
    pub unsafe fn IsAllocated(this: *mut Self) -> bool { ((*this).bitmap_ & Self::kPointerTag) != 0 }

    #[inline]
    pub unsafe fn Allocate(this: *mut Self, buckets: usize) {
        let words = Self::WordsForBuckets(buckets);
        let ptr = AlignedAllocWithRetry(words.wrapping_mul(Self::kWordSize as usize), kSystemPointerSize as usize)
            as *mut usize;
        *ptr.add(0) = (*this).bitmap_ >> 1;
        for word_idx in 1..words {
            *ptr.add(word_idx) = 0;
        }
        (*this).bitmap_ = (ptr as usize).wrapping_add(Self::kPointerTag);
    }

    #[inline]
    pub unsafe fn InsertAllocated(this: *mut Self, bucket_index: usize) {
        let word_idx = bucket_index / Self::kBitsPerWord as usize;
        let word = Self::BitmapArray(this).add(word_idx);
        *word |= 1 << (bucket_index % Self::kBitsPerWord as usize);
    }

    #[inline]
    pub unsafe fn WordsForBuckets(buckets: usize) -> usize {
        buckets.wrapping_add(Self::kBitsPerWord as usize).wrapping_sub(1) / Self::kBitsPerWord as usize
    }

    #[inline]
    pub unsafe fn BitmapArray(this: *mut Self) -> *mut usize { ((*this).bitmap_ & !Self::kPointerTag) as *mut usize }
}

const _: () = assert!(size_of::<PossiblyEmptyBuckets>() == kSystemPointerSize as usize);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SlotSet {
    pub _empty: u8,
}

impl SlotSet {
    pub const kBucketsRegularPage: i32 = (1 << kPageSizeBits) / kTaggedSize / kCellsPerBucket / kBitsPerCell;

    #[inline]
    pub unsafe fn Allocate(buckets: usize) -> *mut Self { BasicSlotSet::<4>::Allocate(buckets) as *mut Self }

    /// Similar to BasicSlotSet::Iterate() but Callback takes the parameter of type
    /// MaybeObjectSlot.
    #[inline]
    pub unsafe fn internal_Iterate_0_Lambda_usize_usize_usize_Lambda_EmptyBucketMode_154_1b10c(
        this: *mut Self,
        chunk_start: usize,
        start_bucket: usize,
        end_bucket: usize,
        mut callback: MarkCompactCollector_MarkObjectsFromClientHeap_Lambda_2018,
        mode: BasicSlotSet_EmptyBucketMode,
    ) -> usize {
        BasicSlotSet::<4>::base_Iterate_0_Lambda_Lambda_usize_usize_usize_Lambda_Lambda_347_bf523(
            this as *mut BasicSlotSet<4>,
            chunk_start,
            start_bucket,
            end_bucket,
            SlotSet_Iterate_Lambda_158::<0, MarkCompactCollector_MarkObjectsFromClientHeap_Lambda_2018> {
                callback: &raw mut callback,
            },
            SlotSet_Iterate_Lambda_159::<0, MarkCompactCollector_MarkObjectsFromClientHeap_Lambda_2018> {
                this_: this,
                mode,
                _of: std::marker::PhantomData,
            },
        )
    }

    #[inline]
    pub unsafe fn internal_Iterate_0_Lambda_usize_usize_usize_Lambda_EmptyBucketMode_154_f2753(
        this: *mut Self,
        chunk_start: usize,
        start_bucket: usize,
        end_bucket: usize,
        mut callback: MarkCompactCollector_MarkObjectsFromClientHeap_Lambda_2069,
        mode: BasicSlotSet_EmptyBucketMode,
    ) -> usize {
        BasicSlotSet::<4>::base_Iterate_0_Lambda_Lambda_usize_usize_usize_Lambda_Lambda_347_b11e6(
            this as *mut BasicSlotSet<4>,
            chunk_start,
            start_bucket,
            end_bucket,
            SlotSet_Iterate_Lambda_158::<0, MarkCompactCollector_MarkObjectsFromClientHeap_Lambda_2069> {
                callback: &raw mut callback,
            },
            SlotSet_Iterate_Lambda_159::<0, MarkCompactCollector_MarkObjectsFromClientHeap_Lambda_2069> {
                this_: this,
                mode,
                _of: std::marker::PhantomData,
            },
        )
    }

    #[inline]
    pub unsafe fn internal_Iterate_usize_usize_usize_Lambda_EmptyBucketMode_154_ba69f<const N: u32>(
        this: *mut Self,
        chunk_start: usize,
        start_bucket: usize,
        end_bucket: usize,
        mut callback: RememberedSetUpdatingItem_UpdateUntypedOldToNewPointers_Lambda<N>,
        mode: BasicSlotSet_EmptyBucketMode,
    ) -> usize {
        BasicSlotSet::<4>::base_Iterate_usize_usize_usize_Lambda_Lambda_347_b55c3::<N>(
            this as *mut BasicSlotSet<4>,
            chunk_start,
            start_bucket,
            end_bucket,
            SlotSet_Iterate_Lambda_158::<0, RememberedSetUpdatingItem_UpdateUntypedOldToNewPointers_Lambda<N>> {
                callback: &raw mut callback,
            },
            SlotSet_Iterate_Lambda_159::<0, RememberedSetUpdatingItem_UpdateUntypedOldToNewPointers_Lambda<N>> {
                this_: this,
                mode,
                _of: std::marker::PhantomData,
            },
        )
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn internal_Iterate_usize_usize_usize_Lambda_EmptyBucketMode_154_09f0b<const N: u32>(
        this: *mut Self,
        chunk_start: usize,
        start_bucket: usize,
        end_bucket: usize,
        mut callback: GetRememberedSetSize_Lambda<N>,
        mode: BasicSlotSet_EmptyBucketMode,
    ) -> usize {
        BasicSlotSet::<4>::base_Iterate_usize_usize_usize_Lambda_Lambda_347_29651::<N>(
            this as *mut BasicSlotSet<4>,
            chunk_start,
            start_bucket,
            end_bucket,
            SlotSet_Iterate_Lambda_158::<0, GetRememberedSetSize_Lambda<N>> { callback: &raw mut callback },
            SlotSet_Iterate_Lambda_159::<0, GetRememberedSetSize_Lambda<N>> {
                this_: this,
                mode,
                _of: std::marker::PhantomData,
            },
        )
    }

    #[inline]
    pub unsafe fn internal_Iterate_0_Lambda_usize_usize_usize_Lambda_EmptyBucketMode_154_7531d(
        this: *mut Self,
        chunk_start: usize,
        start_bucket: usize,
        end_bucket: usize,
        mut callback: RememberedSetUpdatingItem_UpdateUntypedOldToOldPointers_Lambda_5287,
        mode: BasicSlotSet_EmptyBucketMode,
    ) -> usize {
        BasicSlotSet::<4>::base_Iterate_0_Lambda_Lambda_usize_usize_usize_Lambda_Lambda_347_07bb2(
            this as *mut BasicSlotSet<4>,
            chunk_start,
            start_bucket,
            end_bucket,
            SlotSet_Iterate_Lambda_158::<0, RememberedSetUpdatingItem_UpdateUntypedOldToOldPointers_Lambda_5287> {
                callback: &raw mut callback,
            },
            SlotSet_Iterate_Lambda_159::<0, RememberedSetUpdatingItem_UpdateUntypedOldToOldPointers_Lambda_5287> {
                this_: this,
                mode,
                _of: std::marker::PhantomData,
            },
        )
    }

    #[inline]
    pub unsafe fn internal_Iterate_0_Lambda_usize_usize_usize_Lambda_EmptyBucketMode_154_ec90e(
        this: *mut Self,
        chunk_start: usize,
        start_bucket: usize,
        end_bucket: usize,
        mut callback: RememberedSetUpdatingItem_UpdateUntypedOldToOldPointers_Lambda_5300,
        mode: BasicSlotSet_EmptyBucketMode,
    ) -> usize {
        BasicSlotSet::<4>::base_Iterate_0_Lambda_Lambda_usize_usize_usize_Lambda_Lambda_347_e670c(
            this as *mut BasicSlotSet<4>,
            chunk_start,
            start_bucket,
            end_bucket,
            SlotSet_Iterate_Lambda_158::<0, RememberedSetUpdatingItem_UpdateUntypedOldToOldPointers_Lambda_5300> {
                callback: &raw mut callback,
            },
            SlotSet_Iterate_Lambda_159::<0, RememberedSetUpdatingItem_UpdateUntypedOldToOldPointers_Lambda_5300> {
                this_: this,
                mode,
                _of: std::marker::PhantomData,
            },
        )
    }

    #[inline]
    pub unsafe fn internal_Iterate_0_Lambda_usize_usize_usize_Lambda_EmptyBucketMode_154_6cb54(
        this: *mut Self,
        chunk_start: usize,
        start_bucket: usize,
        end_bucket: usize,
        mut callback: RememberedSetUpdatingItem_UpdateUntypedTrustedToCodePointers_Lambda,
        mode: BasicSlotSet_EmptyBucketMode,
    ) -> usize {
        BasicSlotSet::<4>::base_Iterate_0_Lambda_Lambda_usize_usize_usize_Lambda_Lambda_347_b6c35(
            this as *mut BasicSlotSet<4>,
            chunk_start,
            start_bucket,
            end_bucket,
            SlotSet_Iterate_Lambda_158::<0, RememberedSetUpdatingItem_UpdateUntypedTrustedToCodePointers_Lambda> {
                callback: &raw mut callback,
            },
            SlotSet_Iterate_Lambda_159::<0, RememberedSetUpdatingItem_UpdateUntypedTrustedToCodePointers_Lambda> {
                this_: this,
                mode,
                _of: std::marker::PhantomData,
            },
        )
    }

    #[inline]
    pub unsafe fn internal_Iterate_0_Lambda_usize_usize_usize_Lambda_EmptyBucketMode_154_c5885(
        this: *mut Self,
        chunk_start: usize,
        start_bucket: usize,
        end_bucket: usize,
        mut callback: RememberedSetUpdatingItem_UpdateUntypedTrustedToTrustedPointers_Lambda_5377,
        mode: BasicSlotSet_EmptyBucketMode,
    ) -> usize {
        BasicSlotSet::<4>::base_Iterate_0_Lambda_Lambda_usize_usize_usize_Lambda_Lambda_347_c9b76(
            this as *mut BasicSlotSet<4>,
            chunk_start,
            start_bucket,
            end_bucket,
            SlotSet_Iterate_Lambda_158::<
                0,
                RememberedSetUpdatingItem_UpdateUntypedTrustedToTrustedPointers_Lambda_5377,
            > {
                callback: &raw mut callback,
            },
            SlotSet_Iterate_Lambda_159::<
                0,
                RememberedSetUpdatingItem_UpdateUntypedTrustedToTrustedPointers_Lambda_5377,
            > {
                this_: this,
                mode,
                _of: std::marker::PhantomData,
            },
        )
    }

    #[inline]
    pub unsafe fn internal_Iterate_0_Lambda_usize_usize_usize_Lambda_EmptyBucketMode_154_7c281(
        this: *mut Self,
        chunk_start: usize,
        start_bucket: usize,
        end_bucket: usize,
        mut callback: RememberedSetUpdatingItem_UpdateUntypedTrustedToTrustedPointers_Lambda_5391,
        mode: BasicSlotSet_EmptyBucketMode,
    ) -> usize {
        BasicSlotSet::<4>::base_Iterate_0_Lambda_Lambda_usize_usize_usize_Lambda_Lambda_347_445e3(
            this as *mut BasicSlotSet<4>,
            chunk_start,
            start_bucket,
            end_bucket,
            SlotSet_Iterate_Lambda_158::<
                0,
                RememberedSetUpdatingItem_UpdateUntypedTrustedToTrustedPointers_Lambda_5391,
            > {
                callback: &raw mut callback,
            },
            SlotSet_Iterate_Lambda_159::<
                0,
                RememberedSetUpdatingItem_UpdateUntypedTrustedToTrustedPointers_Lambda_5391,
            > {
                this_: this,
                mode,
                _of: std::marker::PhantomData,
            },
        )
    }

    #[inline]
    pub unsafe fn internal_Iterate_0_Lambda_usize_usize_usize_Lambda_EmptyBucketMode_154_7a3b0(
        this: *mut Self,
        chunk_start: usize,
        start_bucket: usize,
        end_bucket: usize,
        mut callback: MarkCompactCollector_UpdatePointersInClientHeap_Lambda_5617,
        mode: BasicSlotSet_EmptyBucketMode,
    ) -> usize {
        BasicSlotSet::<4>::base_Iterate_0_Lambda_Lambda_usize_usize_usize_Lambda_Lambda_347_ff4f9(
            this as *mut BasicSlotSet<4>,
            chunk_start,
            start_bucket,
            end_bucket,
            SlotSet_Iterate_Lambda_158::<0, MarkCompactCollector_UpdatePointersInClientHeap_Lambda_5617> {
                callback: &raw mut callback,
            },
            SlotSet_Iterate_Lambda_159::<0, MarkCompactCollector_UpdatePointersInClientHeap_Lambda_5617> {
                this_: this,
                mode,
                _of: std::marker::PhantomData,
            },
        )
    }

    #[inline]
    pub unsafe fn internal_Iterate_0_Lambda_usize_usize_usize_Lambda_EmptyBucketMode_154_cc07b(
        this: *mut Self,
        chunk_start: usize,
        start_bucket: usize,
        end_bucket: usize,
        mut callback: MarkCompactCollector_UpdatePointersInClientHeap_Lambda_5632,
        mode: BasicSlotSet_EmptyBucketMode,
    ) -> usize {
        BasicSlotSet::<4>::base_Iterate_0_Lambda_Lambda_usize_usize_usize_Lambda_Lambda_347_85225(
            this as *mut BasicSlotSet<4>,
            chunk_start,
            start_bucket,
            end_bucket,
            SlotSet_Iterate_Lambda_158::<0, MarkCompactCollector_UpdatePointersInClientHeap_Lambda_5632> {
                callback: &raw mut callback,
            },
            SlotSet_Iterate_Lambda_159::<0, MarkCompactCollector_UpdatePointersInClientHeap_Lambda_5632> {
                this_: this,
                mode,
                _of: std::marker::PhantomData,
            },
        )
    }

    #[inline]
    pub unsafe fn internal_Iterate_1_Lambda_usize_usize_usize_Lambda_EmptyBucketMode_154_d0c94(
        this: *mut Self,
        chunk_start: usize,
        start_bucket: usize,
        end_bucket: usize,
        mut callback: YoungGenerationRememberedSetsMarkingWorklist_MarkingItem_MarkUntypedPointers_Lambda<
            YoungGenerationMarkingVisitor<0>,
        >,
        mode: BasicSlotSet_EmptyBucketMode,
    ) -> usize {
        BasicSlotSet::<4>::base_Iterate_1_Lambda_Lambda_usize_usize_usize_Lambda_Lambda_347_5a0da(
            this as *mut BasicSlotSet<4>,
            chunk_start,
            start_bucket,
            end_bucket,
            internal_SlotSet_Iterate_1_Lambda_Lambda_158_d4170 { callback: &raw mut callback },
            internal_SlotSet_Iterate_1_Lambda_Lambda_159_c0771 { this_: this, mode, _of: std::marker::PhantomData },
        )
    }

    #[inline]
    pub unsafe fn internal_Iterate_1_Lambda_usize_usize_usize_Lambda_EmptyBucketMode_154_bafb7(
        this: *mut Self,
        chunk_start: usize,
        start_bucket: usize,
        end_bucket: usize,
        mut callback: YoungGenerationRememberedSetsMarkingWorklist_MarkingItem_MarkUntypedPointers_Lambda<
            YoungGenerationMarkingVisitor<1>,
        >,
        mode: BasicSlotSet_EmptyBucketMode,
    ) -> usize {
        BasicSlotSet::<4>::base_Iterate_1_Lambda_Lambda_usize_usize_usize_Lambda_Lambda_347_2ab37(
            this as *mut BasicSlotSet<4>,
            chunk_start,
            start_bucket,
            end_bucket,
            internal_SlotSet_Iterate_1_Lambda_Lambda_158_3185c { callback: &raw mut callback },
            internal_SlotSet_Iterate_1_Lambda_Lambda_159_a2c89 { this_: this, mode, _of: std::marker::PhantomData },
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SlotSet_Iterate_Lambda_158<const ACCESS_MODE: i32, Callback> {
    pub callback: *mut Callback,
}

#[cfg(feature = "unittests")]
pub type internal_SlotSet_Iterate_0_Lambda_Lambda_158_e4a76 =
    SlotSet_Iterate_Lambda_158<0, GetRememberedSetSize_Lambda<1>>;

pub type internal_SlotSet_Iterate_0_Lambda_Lambda_158_1cce0 =
    SlotSet_Iterate_Lambda_158<0, RememberedSetUpdatingItem_UpdateUntypedOldToNewPointers_Lambda<0>>;

#[cfg(feature = "unittests")]
pub type internal_SlotSet_Iterate_0_Lambda_Lambda_158_9cf0c =
    SlotSet_Iterate_Lambda_158<0, GetRememberedSetSize_Lambda<0>>;

pub type internal_SlotSet_Iterate_1_Lambda_Lambda_158_d4170 = SlotSet_Iterate_Lambda_158<
    1,
    YoungGenerationRememberedSetsMarkingWorklist_MarkingItem_MarkUntypedPointers_Lambda<
        YoungGenerationMarkingVisitor<0>,
    >,
>;

pub type internal_SlotSet_Iterate_0_Lambda_Lambda_158_50ee1 =
    SlotSet_Iterate_Lambda_158<0, RememberedSetUpdatingItem_UpdateUntypedOldToNewPointers_Lambda<1>>;

pub type internal_SlotSet_Iterate_1_Lambda_Lambda_158_3185c = SlotSet_Iterate_Lambda_158<
    1,
    YoungGenerationRememberedSetsMarkingWorklist_MarkingItem_MarkUntypedPointers_Lambda<
        YoungGenerationMarkingVisitor<1>,
    >,
>;

impl SlotSet_Iterate_Lambda_158<0, MarkCompactCollector_MarkObjectsFromClientHeap_Lambda_2018> {
    #[inline]
    pub unsafe fn internal_call_usize_const_fdaf0(this: *const Self, slot: usize) -> SlotCallbackResult {
        MarkCompactCollector_MarkObjectsFromClientHeap_Lambda_2018::call(
            (*this).callback,
            CompressedMaybeObjectSlot::new(slot),
        )
    }
}

impl SlotSet_Iterate_Lambda_158<0, MarkCompactCollector_MarkObjectsFromClientHeap_Lambda_2069> {
    #[inline]
    pub unsafe fn internal_call_usize_const_f812d(this: *const Self, slot: usize) -> SlotCallbackResult {
        MarkCompactCollector_MarkObjectsFromClientHeap_Lambda_2069::call(
            (*this).callback,
            CompressedMaybeObjectSlot::new(slot),
        )
    }
}

impl<const N: u32> SlotSet_Iterate_Lambda_158<0, RememberedSetUpdatingItem_UpdateUntypedOldToNewPointers_Lambda<N>> {
    #[inline]
    pub unsafe fn internal_call_usize_const_596a3(this: *const Self, slot: usize) -> SlotCallbackResult {
        RememberedSetUpdatingItem_UpdateUntypedOldToNewPointers_Lambda::<N>::call(
            (*this).callback,
            CompressedMaybeObjectSlot::new(slot),
        )
    }
}

impl SlotSet_Iterate_Lambda_158<0, RememberedSetUpdatingItem_UpdateUntypedOldToOldPointers_Lambda_5287> {
    #[inline]
    pub unsafe fn internal_call_usize_const_ce153(this: *const Self, slot: usize) -> SlotCallbackResult {
        RememberedSetUpdatingItem_UpdateUntypedOldToOldPointers_Lambda_5287::call(
            (*this).callback,
            CompressedMaybeObjectSlot::new(slot),
        )
    }
}

impl SlotSet_Iterate_Lambda_158<0, RememberedSetUpdatingItem_UpdateUntypedOldToOldPointers_Lambda_5300> {
    #[inline]
    pub unsafe fn internal_call_usize_const_4d7c6(this: *const Self, slot: usize) -> SlotCallbackResult {
        RememberedSetUpdatingItem_UpdateUntypedOldToOldPointers_Lambda_5300::call(
            (*this).callback,
            CompressedMaybeObjectSlot::new(slot),
        )
    }
}

impl SlotSet_Iterate_Lambda_158<0, RememberedSetUpdatingItem_UpdateUntypedTrustedToCodePointers_Lambda> {
    #[inline]
    pub unsafe fn internal_call_usize_const_149ea(this: *const Self, slot: usize) -> SlotCallbackResult {
        RememberedSetUpdatingItem_UpdateUntypedTrustedToCodePointers_Lambda::call(
            (*this).callback,
            CompressedMaybeObjectSlot::new(slot),
        )
    }
}

impl SlotSet_Iterate_Lambda_158<0, RememberedSetUpdatingItem_UpdateUntypedTrustedToTrustedPointers_Lambda_5377> {
    #[inline]
    pub unsafe fn internal_call_usize_const_6b088(this: *const Self, slot: usize) -> SlotCallbackResult {
        RememberedSetUpdatingItem_UpdateUntypedTrustedToTrustedPointers_Lambda_5377::call(
            (*this).callback,
            CompressedMaybeObjectSlot::new(slot),
        )
    }
}

impl SlotSet_Iterate_Lambda_158<0, RememberedSetUpdatingItem_UpdateUntypedTrustedToTrustedPointers_Lambda_5391> {
    #[inline]
    pub unsafe fn internal_call_usize_const_388f7(this: *const Self, slot: usize) -> SlotCallbackResult {
        RememberedSetUpdatingItem_UpdateUntypedTrustedToTrustedPointers_Lambda_5391::call(
            (*this).callback,
            CompressedMaybeObjectSlot::new(slot),
        )
    }
}

impl SlotSet_Iterate_Lambda_158<0, MarkCompactCollector_UpdatePointersInClientHeap_Lambda_5617> {
    #[inline]
    pub unsafe fn internal_call_usize_const_87cea(this: *const Self, slot: usize) -> SlotCallbackResult {
        MarkCompactCollector_UpdatePointersInClientHeap_Lambda_5617::call(
            (*this).callback,
            CompressedMaybeObjectSlot::new(slot),
        )
    }
}

impl SlotSet_Iterate_Lambda_158<0, MarkCompactCollector_UpdatePointersInClientHeap_Lambda_5632> {
    #[inline]
    pub unsafe fn internal_call_usize_const_574d4(this: *const Self, slot: usize) -> SlotCallbackResult {
        MarkCompactCollector_UpdatePointersInClientHeap_Lambda_5632::call(
            (*this).callback,
            CompressedMaybeObjectSlot::new(slot),
        )
    }
}

impl internal_SlotSet_Iterate_1_Lambda_Lambda_158_3185c {
    #[inline]
    pub unsafe fn internal_call_usize_const_be59c(this: *const Self, slot: usize) -> SlotCallbackResult {
        YoungGenerationRememberedSetsMarkingWorklist_MarkingItem_MarkUntypedPointers_Lambda::<
            YoungGenerationMarkingVisitor<1>,
        >::internal_call_CompressedMaybeObjectSlot_const_587ce(
            (*this).callback, CompressedMaybeObjectSlot::new(slot)
        )
    }
}

impl internal_SlotSet_Iterate_1_Lambda_Lambda_158_d4170 {
    #[inline]
    pub unsafe fn internal_call_usize_const_3bfa2(this: *const Self, slot: usize) -> SlotCallbackResult {
        YoungGenerationRememberedSetsMarkingWorklist_MarkingItem_MarkUntypedPointers_Lambda::<
            YoungGenerationMarkingVisitor<0>,
        >::internal_call_CompressedMaybeObjectSlot_const_da9f5(
            (*this).callback, CompressedMaybeObjectSlot::new(slot)
        )
    }
}

#[cfg(feature = "unittests")]
impl<const N: u32> SlotSet_Iterate_Lambda_158<0, GetRememberedSetSize_Lambda<N>> {
    #[inline]
    pub unsafe fn internal_call_usize_const_05b51(this: *const Self, slot: usize) -> SlotCallbackResult {
        GetRememberedSetSize_Lambda::<N>::call((*this).callback, CompressedMaybeObjectSlot::new(slot))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SlotSet_Iterate_Lambda_159<const ACCESS_MODE: i32, Callback> {
    pub this_: *mut SlotSet,
    pub mode: BasicSlotSet_EmptyBucketMode,
    pub _of: std::marker::PhantomData<Callback>,
}

pub type internal_SlotSet_Iterate_0_Lambda_Lambda_159_c7bf8 =
    SlotSet_Iterate_Lambda_159<0, RememberedSetUpdatingItem_UpdateUntypedOldToNewPointers_Lambda<1>>;

#[cfg(feature = "unittests")]
pub type internal_SlotSet_Iterate_0_Lambda_Lambda_159_c9da3 =
    SlotSet_Iterate_Lambda_159<0, GetRememberedSetSize_Lambda<1>>;

#[cfg(feature = "unittests")]
pub type internal_SlotSet_Iterate_0_Lambda_Lambda_159_c90e2 =
    SlotSet_Iterate_Lambda_159<0, GetRememberedSetSize_Lambda<0>>;

pub type internal_SlotSet_Iterate_0_Lambda_Lambda_159_440b4 =
    SlotSet_Iterate_Lambda_159<0, RememberedSetUpdatingItem_UpdateUntypedOldToNewPointers_Lambda<0>>;

pub type internal_SlotSet_Iterate_1_Lambda_Lambda_159_c0771 = SlotSet_Iterate_Lambda_159<
    1,
    YoungGenerationRememberedSetsMarkingWorklist_MarkingItem_MarkUntypedPointers_Lambda<
        YoungGenerationMarkingVisitor<0>,
    >,
>;

pub type internal_SlotSet_Iterate_1_Lambda_Lambda_159_a2c89 = SlotSet_Iterate_Lambda_159<
    1,
    YoungGenerationRememberedSetsMarkingWorklist_MarkingItem_MarkUntypedPointers_Lambda<
        YoungGenerationMarkingVisitor<1>,
    >,
>;

impl<const ACCESS_MODE: i32, Callback: Copy> SlotSet_Iterate_Lambda_159<ACCESS_MODE, Callback> {
    #[inline]
    pub unsafe fn call(this: *const Self, bucket_index: usize) {
        if (*this).mode == FREE_EMPTY_BUCKETS {
            BasicSlotSet::<4>::ReleaseBucket((*this).this_ as *mut BasicSlotSet<4>, bucket_index);
        }
    }
}

impl SlotSet {
    /// Similar to SlotSet::Iterate() but marks potentially empty buckets
    /// internally. Stores true in empty_bucket_found in case a potentially empty
    /// bucket was found. Assumes that the possibly empty-array was already cleared
    /// by CheckPossiblyEmptyBuckets.
    #[inline]
    pub unsafe fn internal_IterateAndTrackEmptyBuckets_Lambda_usize_usize_usize_Lambda_PossiblyEmptyBuckets_p_90c34(
        this: *mut Self,
        chunk_start: usize,
        start_bucket: usize,
        end_bucket: usize,
        mut callback: Scavenger_ScavengePage_Lambda_2481,
        possibly_empty_buckets: *mut PossiblyEmptyBuckets,
    ) -> usize {
        BasicSlotSet::<4>::base_Iterate_0_Lambda_Lambda_usize_usize_usize_Lambda_Lambda_347_f1b07(
            this as *mut BasicSlotSet<4>,
            chunk_start,
            start_bucket,
            end_bucket,
            SlotSet_IterateAndTrackEmptyBuckets_Lambda_176::<Scavenger_ScavengePage_Lambda_2481> {
                callback: &raw mut callback,
            },
            SlotSet_IterateAndTrackEmptyBuckets_Lambda_177::<Scavenger_ScavengePage_Lambda_2481> {
                possibly_empty_buckets,
                end_bucket,
                _of: std::marker::PhantomData,
            },
        )
    }

    #[inline]
    pub unsafe fn internal_IterateAndTrackEmptyBuckets_Lambda_usize_usize_usize_Lambda_PossiblyEmptyBuckets_p_8f02e(
        this: *mut Self,
        chunk_start: usize,
        start_bucket: usize,
        end_bucket: usize,
        mut callback: Scavenger_ScavengePage_Lambda_2550,
        possibly_empty_buckets: *mut PossiblyEmptyBuckets,
    ) -> usize {
        BasicSlotSet::<4>::base_Iterate_0_Lambda_Lambda_usize_usize_usize_Lambda_Lambda_347_c432f(
            this as *mut BasicSlotSet<4>,
            chunk_start,
            start_bucket,
            end_bucket,
            SlotSet_IterateAndTrackEmptyBuckets_Lambda_176::<Scavenger_ScavengePage_Lambda_2550> {
                callback: &raw mut callback,
            },
            SlotSet_IterateAndTrackEmptyBuckets_Lambda_177::<Scavenger_ScavengePage_Lambda_2550> {
                possibly_empty_buckets,
                end_bucket,
                _of: std::marker::PhantomData,
            },
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SlotSet_IterateAndTrackEmptyBuckets_Lambda_176<Callback> {
    pub callback: *mut Callback,
}

impl SlotSet_IterateAndTrackEmptyBuckets_Lambda_176<Scavenger_ScavengePage_Lambda_2481> {
    #[inline]
    pub unsafe fn internal_call_usize_const_43dc6(this: *const Self, slot: usize) -> SlotCallbackResult {
        Scavenger_ScavengePage_Lambda_2481::call((*this).callback, CompressedMaybeObjectSlot::new(slot))
    }
}

impl SlotSet_IterateAndTrackEmptyBuckets_Lambda_176<Scavenger_ScavengePage_Lambda_2550> {
    #[inline]
    pub unsafe fn internal_call_usize_const_c400a(this: *const Self, slot: usize) -> SlotCallbackResult {
        Scavenger_ScavengePage_Lambda_2550::call((*this).callback, CompressedMaybeObjectSlot::new(slot))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SlotSet_IterateAndTrackEmptyBuckets_Lambda_177<Callback> {
    pub possibly_empty_buckets: *mut PossiblyEmptyBuckets,
    pub end_bucket: usize,
    pub _of: std::marker::PhantomData<Callback>,
}

impl<Callback: Copy> SlotSet_IterateAndTrackEmptyBuckets_Lambda_177<Callback> {
    #[inline]
    pub unsafe fn call(this: *const Self, bucket_index: usize) {
        PossiblyEmptyBuckets::Insert((*this).possibly_empty_buckets, bucket_index, (*this).end_bucket);
    }
}

impl SlotSet {
    /// Check whether possibly empty buckets are really empty. Empty buckets are
    /// freed and the possibly empty state is cleared for all buckets.
    #[inline]
    pub unsafe fn CheckPossiblyEmptyBuckets(
        this: *mut Self,
        buckets: usize,
        possibly_empty_buckets: *mut PossiblyEmptyBuckets,
    ) -> bool {
        let mut empty = true;
        for bucket_index in 0..buckets {
            let bucket = BasicSlotSet::<4>::LoadBucket(this as *mut BasicSlotSet<4>, bucket_index);
            if !bucket.is_null() {
                if PossiblyEmptyBuckets::Contains(possibly_empty_buckets, bucket_index) {
                    if BasicSlotSet_Bucket::<4>::IsEmpty(bucket) {
                        BasicSlotSet::<4>::ReleaseBucket(this as *mut BasicSlotSet<4>, bucket_index);
                    } else {
                        empty = false;
                    }
                } else {
                    empty = false;
                }
            } else {
                // Unfortunately we cannot DCHECK here that the corresponding bit in
                // possibly_empty_buckets is not set. After scavenge, the
                // MergeOldToNewRememberedSets operation might remove a recorded bucket.
            }
        }
        PossiblyEmptyBuckets::Release(possibly_empty_buckets);
        empty
    }

    #[inline]
    pub unsafe fn Merge(this: *mut Self, other: *mut Self, buckets: usize) {
        for bucket_index in 0..buckets {
            let other_bucket = BasicSlotSet::<4>::LoadBucket(other as *mut BasicSlotSet<4>, bucket_index);
            if other_bucket.is_null() {
                continue;
            }
            let bucket = BasicSlotSet::<4>::LoadBucket(this as *mut BasicSlotSet<4>, bucket_index);
            if bucket.is_null() {
                BasicSlotSet::<4>::StoreBucket(
                    other as *mut BasicSlotSet<4>,
                    bucket_index,
                    std::ptr::null_mut::<BasicSlotSet_Bucket<4>>(),
                );
                BasicSlotSet::<4>::StoreBucket(this as *mut BasicSlotSet<4>, bucket_index, other_bucket);
            } else {
                for cell_index in 0..kCellsPerBucket {
                    BasicSlotSet_Bucket::<4>::SetCellBits_1(
                        bucket,
                        cell_index,
                        BasicSlotSet_Bucket::<4>::LoadCell_1(other_bucket, cell_index),
                    );
                }
            }
        }
    }
}

pub type SlotType = u8;
pub mod slot_type {
    /// Full pointer sized slot storing an object start address.
    /// RelocInfo::target_object/RelocInfo::set_target_object methods are used for
    /// accessing. Used when pointer is stored in the instruction stream.
    pub const kEmbeddedObjectFull: u8 = 0;
    /// Tagged sized slot storing an object start address.
    /// RelocInfo::target_object/RelocInfo::set_target_object methods are used for
    /// accessing. Used when pointer is stored in the instruction stream.
    pub const kEmbeddedObjectCompressed: u8 = 1;
    /// Full pointer sized slot storing instruction start of Code object.
    /// RelocInfo::target_address/RelocInfo::set_target_address methods are used
    /// for accessing. Used when pointer is stored in the instruction stream.
    pub const kCodeEntry: u8 = 2;
    /// Raw full pointer sized slot. Slot is accessed directly. Used when pointer
    /// is stored in constant pool.
    pub const kConstPoolEmbeddedObjectFull: u8 = 3;
    /// Raw tagged sized slot. Slot is accessed directly. Used when pointer is
    /// stored in constant pool.
    pub const kConstPoolEmbeddedObjectCompressed: u8 = 4;
    /// Raw full pointer sized slot storing instruction start of Code object. Slot
    /// is accessed directly. Used when pointer is stored in constant pool.
    pub const kConstPoolCodeEntry: u8 = 5;
    /// Slot got cleared but has not been removed from the slot set.
    pub const kCleared: u8 = 6;
    pub const kLast: u8 = kCleared;
}

/// Data structure for maintaining a list of typed slots in a page.
/// Typed slots can only appear in Code objects, so
/// the maximum possible offset is limited by the
/// LargePage::kMaxCodePageSize. The implementation is a chain of chunks,
/// where each chunk is an array of encoded (slot type, slot offset) pairs. There
/// is no duplicate detection and we do not expect many duplicates because typed
/// slots contain V8 internal pointers that are not directly exposed to JS.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypedSlots_vtable {
    pub destroy: unsafe fn(*mut TypedSlots),
    pub delete: unsafe fn(*mut TypedSlots),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypedSlots {
    pub vptr: *const rt::Table,
    pub head_: *mut TypedSlots_Chunk,
    pub tail_: *mut TypedSlots_Chunk,
}

pub static TypedSlots_VTABLE: rt::Const<(rt::VTable<TypedSlots_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TypedSlots_vtable {
        destroy: TypedSlots::dtor,
        delete: |p0| unsafe {
            TypedSlots::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
    },
},));

impl TypedSlots {
    pub const kMaxOffset: i32 = 1 << 29;

    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            vptr: &raw const TypedSlots_VTABLE.0.0.slots as *const rt::Table,
            head_: std::ptr::null_mut::<TypedSlots_Chunk>(),
            tail_: std::ptr::null_mut::<TypedSlots_Chunk>(),
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypedSlots_TypedSlot {
    pub type_and_offset: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypedSlots_Chunk {
    pub next: *mut TypedSlots_Chunk,
    pub buffer: vector_TypedSlot,
}

impl TypedSlots_Chunk {
    #[inline]
    pub unsafe fn new() -> Self { Self { next: std::ptr::null_mut::<Self>(), buffer: vector_TypedSlot::new() } }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { vector_TypedSlot::__Cr_dtor_6810b(&raw mut (*this).buffer); }
}

impl TypedSlots {
    pub const kInitialBufferSize: usize = 100;

    pub const kMaxBufferSize: usize = (16 * KB) as usize;

    #[inline]
    pub unsafe fn NextCapacity(capacity: usize) -> usize { Self::kMaxBufferSize.min(capacity.wrapping_mul(2)) }
}

/// A multiset of per-page typed slots that allows concurrent iteration
/// clearing of invalid slots.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypedSlotSet {
    pub base: TypedSlots,
    pub page_start_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypedSlotSet_vtable {
    pub destroy: unsafe fn(*mut TypedSlotSet),
    pub delete: unsafe fn(*mut TypedSlotSet),
}

impl rt::Destroy for TypedSlotSet {
    #[inline(always)]
    unsafe fn destroy(this: *mut TypedSlotSet) { TypedSlotSet::dtor(this) }
}

pub static TypedSlotSet_VTABLE: rt::Const<(rt::VTable<TypedSlotSet_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TypedSlotSet_vtable {
        destroy: TypedSlotSet::dtor,
        delete: |p0| unsafe {
            TypedSlotSet::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
    },
},));

impl TypedSlotSet {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TypedSlots::dtor(this as *mut TypedSlots); }
}

pub type TypedSlotSet_IterationMode = u32;
impl TypedSlotSet {
    pub const FREE_EMPTY_CHUNKS: TypedSlotSet_IterationMode = 0;
    pub const KEEP_EMPTY_CHUNKS: TypedSlotSet_IterationMode = 1;

    #[inline]
    pub unsafe fn new(page_start: usize) -> Self {
        let mut this = Self { base: TypedSlots::new(), page_start_: page_start };
        this.base.vptr = &raw const TypedSlotSet_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    /// Iterate over all slots in the set and for each slot invoke the callback.
    /// If the callback returns REMOVE_SLOT then the slot is removed from the set.
    /// Returns the new number of slots.
    ///
    /// Sample usage:
    /// Iterate([](SlotType slot_type, Address slot_address) {
    ///    if (good(slot_type, slot_address)) return KEEP_SLOT;
    ///    else return REMOVE_SLOT;
    /// });
    /// This can run concurrently to ClearInvalidSlots().
    #[inline]
    pub unsafe fn internal_Iterate_Lambda_Lambda_IterationMode_325_db5e0(
        this: *mut Self,
        callback: MarkCompactCollector_MarkObjectsFromClientHeap_Lambda_2044,
        mode: TypedSlotSet_IterationMode,
    ) -> i32 {
        let mut chunk = (*this).base.head_;
        let mut previous: *mut TypedSlots_Chunk = std::ptr::null_mut::<TypedSlots_Chunk>();
        let mut new_count: i32 = 0;
        while !chunk.is_null() {
            let mut empty = true;
            for slot in rt::each(
                vector_TypedSlot::begin(&raw mut (*chunk).buffer).__i_,
                vector_TypedSlot::end(&raw mut (*chunk).buffer).__i_,
            ) {
                let type_ = BitField_SlotType_29_3::base_decode_u32_b9b77::<{ base_kMask_06b60 }, { base_kShift_445f6 }>(
                    (*slot).type_and_offset,
                );
                if type_ != slot_type::kCleared {
                    let offset = BitField_i32_0_29::base_decode_u32_94e85::<
                        { BitField_i32_0_29::base_kMask_01f78 },
                        { base_kShift_185f4 },
                    >((*slot).type_and_offset) as u32;
                    let addr = (*this).page_start_.wrapping_add(offset as usize);
                    if MarkCompactCollector_MarkObjectsFromClientHeap_Lambda_2044::call(
                        &raw const callback,
                        type_,
                        addr,
                    ) == KEEP_SLOT
                    {
                        new_count = new_count.wrapping_add(1);
                        empty = false;
                    } else {
                        *slot = Self::ClearedTypedSlot();
                    }
                }
            }
            let next = (*chunk).next;
            if mode == Self::FREE_EMPTY_CHUNKS && empty {
                // We remove the chunk from the list but let it still point its next
                // chunk to allow concurrent iteration.
                if !previous.is_null() {
                    Self::StoreNext(this, previous, next);
                } else {
                    Self::StoreHead(this, next);
                }
                if !chunk.is_null() {
                    TypedSlots_Chunk::dtor(chunk);
                    rt::operator_delete(chunk as *mut rt::c_void);
                }
            } else {
                previous = chunk;
            }
            chunk = next;
        }
        new_count
    }

    #[inline]
    pub unsafe fn internal_Iterate_Lambda_Lambda_IterationMode_325_ed9d3(
        this: *mut Self,
        callback: RememberedSetUpdatingItem_UpdateTypedOldToNewPointers_Lambda_5430,
        mode: TypedSlotSet_IterationMode,
    ) -> i32 {
        let mut chunk = (*this).base.head_;
        let mut previous: *mut TypedSlots_Chunk = std::ptr::null_mut::<TypedSlots_Chunk>();
        let mut new_count: i32 = 0;
        while !chunk.is_null() {
            let mut empty = true;
            for slot in rt::each(
                vector_TypedSlot::begin(&raw mut (*chunk).buffer).__i_,
                vector_TypedSlot::end(&raw mut (*chunk).buffer).__i_,
            ) {
                let type_ = BitField_SlotType_29_3::base_decode_u32_b9b77::<{ base_kMask_06b60 }, { base_kShift_445f6 }>(
                    (*slot).type_and_offset,
                );
                if type_ != slot_type::kCleared {
                    let offset = BitField_i32_0_29::base_decode_u32_94e85::<
                        { BitField_i32_0_29::base_kMask_01f78 },
                        { base_kShift_185f4 },
                    >((*slot).type_and_offset) as u32;
                    let addr = (*this).page_start_.wrapping_add(offset as usize);
                    if RememberedSetUpdatingItem_UpdateTypedOldToNewPointers_Lambda_5430::call(
                        &raw const callback,
                        type_,
                        addr,
                    ) == KEEP_SLOT
                    {
                        new_count = new_count.wrapping_add(1);
                        empty = false;
                    } else {
                        *slot = Self::ClearedTypedSlot();
                    }
                }
            }
            let next = (*chunk).next;
            if mode == Self::FREE_EMPTY_CHUNKS && empty {
                // We remove the chunk from the list but let it still point its next
                // chunk to allow concurrent iteration.
                if !previous.is_null() {
                    Self::StoreNext(this, previous, next);
                } else {
                    Self::StoreHead(this, next);
                }
                if !chunk.is_null() {
                    TypedSlots_Chunk::dtor(chunk);
                    rt::operator_delete(chunk as *mut rt::c_void);
                }
            } else {
                previous = chunk;
            }
            chunk = next;
        }
        new_count
    }

    #[inline]
    pub unsafe fn internal_Iterate_Lambda_Lambda_IterationMode_325_2aae8(
        this: *mut Self,
        callback: RememberedSetUpdatingItem_UpdateTypedOldToOldPointers_Lambda,
        mode: TypedSlotSet_IterationMode,
    ) -> i32 {
        let mut chunk = (*this).base.head_;
        let mut previous: *mut TypedSlots_Chunk = std::ptr::null_mut::<TypedSlots_Chunk>();
        let mut new_count: i32 = 0;
        while !chunk.is_null() {
            let mut empty = true;
            for slot in rt::each(
                vector_TypedSlot::begin(&raw mut (*chunk).buffer).__i_,
                vector_TypedSlot::end(&raw mut (*chunk).buffer).__i_,
            ) {
                let type_ = BitField_SlotType_29_3::base_decode_u32_b9b77::<{ base_kMask_06b60 }, { base_kShift_445f6 }>(
                    (*slot).type_and_offset,
                );
                if type_ != slot_type::kCleared {
                    let offset = BitField_i32_0_29::base_decode_u32_94e85::<
                        { BitField_i32_0_29::base_kMask_01f78 },
                        { base_kShift_185f4 },
                    >((*slot).type_and_offset) as u32;
                    let addr = (*this).page_start_.wrapping_add(offset as usize);
                    if RememberedSetUpdatingItem_UpdateTypedOldToOldPointers_Lambda::call(
                        &raw const callback,
                        type_,
                        addr,
                    ) == KEEP_SLOT
                    {
                        new_count = new_count.wrapping_add(1);
                        empty = false;
                    } else {
                        *slot = Self::ClearedTypedSlot();
                    }
                }
            }
            let next = (*chunk).next;
            if mode == Self::FREE_EMPTY_CHUNKS && empty {
                // We remove the chunk from the list but let it still point its next
                // chunk to allow concurrent iteration.
                if !previous.is_null() {
                    Self::StoreNext(this, previous, next);
                } else {
                    Self::StoreHead(this, next);
                }
                if !chunk.is_null() {
                    TypedSlots_Chunk::dtor(chunk);
                    rt::operator_delete(chunk as *mut rt::c_void);
                }
            } else {
                previous = chunk;
            }
            chunk = next;
        }
        new_count
    }

    #[inline]
    pub unsafe fn internal_Iterate_Lambda_Lambda_IterationMode_325_a0d59(
        this: *mut Self,
        callback: MarkCompactCollector_UpdatePointersInClientHeap_Lambda_5649,
        mode: TypedSlotSet_IterationMode,
    ) -> i32 {
        let mut chunk = (*this).base.head_;
        let mut previous: *mut TypedSlots_Chunk = std::ptr::null_mut::<TypedSlots_Chunk>();
        let mut new_count: i32 = 0;
        while !chunk.is_null() {
            let mut empty = true;
            for slot in rt::each(
                vector_TypedSlot::begin(&raw mut (*chunk).buffer).__i_,
                vector_TypedSlot::end(&raw mut (*chunk).buffer).__i_,
            ) {
                let type_ = BitField_SlotType_29_3::base_decode_u32_b9b77::<{ base_kMask_06b60 }, { base_kShift_445f6 }>(
                    (*slot).type_and_offset,
                );
                if type_ != slot_type::kCleared {
                    let offset = BitField_i32_0_29::base_decode_u32_94e85::<
                        { BitField_i32_0_29::base_kMask_01f78 },
                        { base_kShift_185f4 },
                    >((*slot).type_and_offset) as u32;
                    let addr = (*this).page_start_.wrapping_add(offset as usize);
                    if MarkCompactCollector_UpdatePointersInClientHeap_Lambda_5649::call(
                        &raw const callback,
                        type_,
                        addr,
                    ) == KEEP_SLOT
                    {
                        new_count = new_count.wrapping_add(1);
                        empty = false;
                    } else {
                        *slot = Self::ClearedTypedSlot();
                    }
                }
            }
            let next = (*chunk).next;
            if mode == Self::FREE_EMPTY_CHUNKS && empty {
                // We remove the chunk from the list but let it still point its next
                // chunk to allow concurrent iteration.
                if !previous.is_null() {
                    Self::StoreNext(this, previous, next);
                } else {
                    Self::StoreHead(this, next);
                }
                if !chunk.is_null() {
                    TypedSlots_Chunk::dtor(chunk);
                    rt::operator_delete(chunk as *mut rt::c_void);
                }
            } else {
                previous = chunk;
            }
            chunk = next;
        }
        new_count
    }

    #[inline]
    pub unsafe fn internal_Iterate_Lambda_Lambda_IterationMode_325_82403(
        this: *mut Self,
        callback: YoungGenerationRememberedSetsMarkingWorklist_MarkingItem_MarkTypedPointers_Lambda<
            YoungGenerationMarkingVisitor<1>,
        >,
        mode: TypedSlotSet_IterationMode,
    ) -> i32 {
        let mut chunk = (*this).base.head_;
        let mut previous: *mut TypedSlots_Chunk = std::ptr::null_mut::<TypedSlots_Chunk>();
        let mut new_count: i32 = 0;
        while !chunk.is_null() {
            let mut empty = true;
            for slot in rt::each(
                vector_TypedSlot::begin(&raw mut (*chunk).buffer).__i_,
                vector_TypedSlot::end(&raw mut (*chunk).buffer).__i_,
            ) {
                let type_ = BitField_SlotType_29_3::base_decode_u32_b9b77::<{ base_kMask_06b60 }, { base_kShift_445f6 }>(
                    (*slot).type_and_offset,
                );
                if type_ != slot_type::kCleared {
                    let offset = BitField_i32_0_29::base_decode_u32_94e85::<
                        { BitField_i32_0_29::base_kMask_01f78 },
                        { base_kShift_185f4 },
                    >((*slot).type_and_offset) as u32;
                    let addr = (*this).page_start_.wrapping_add(offset as usize);
                    if YoungGenerationRememberedSetsMarkingWorklist_MarkingItem_MarkTypedPointers_Lambda::<
                        YoungGenerationMarkingVisitor<1>,
                    >::internal_call_SlotType_usize_const_51600(&raw const callback, type_, addr)
                        == KEEP_SLOT
                    {
                        new_count = new_count.wrapping_add(1);
                        empty = false;
                    } else {
                        *slot = Self::ClearedTypedSlot();
                    }
                }
            }
            let next = (*chunk).next;
            if mode == Self::FREE_EMPTY_CHUNKS && empty {
                // We remove the chunk from the list but let it still point its next
                // chunk to allow concurrent iteration.
                if !previous.is_null() {
                    Self::StoreNext(this, previous, next);
                } else {
                    Self::StoreHead(this, next);
                }
                if !chunk.is_null() {
                    TypedSlots_Chunk::dtor(chunk);
                    rt::operator_delete(chunk as *mut rt::c_void);
                }
            } else {
                previous = chunk;
            }
            chunk = next;
        }
        new_count
    }

    #[inline]
    pub unsafe fn internal_Iterate_Lambda_Lambda_IterationMode_325_f5463(
        this: *mut Self,
        callback: YoungGenerationRememberedSetsMarkingWorklist_MarkingItem_MarkTypedPointers_Lambda<
            YoungGenerationMarkingVisitor<0>,
        >,
        mode: TypedSlotSet_IterationMode,
    ) -> i32 {
        let mut chunk = (*this).base.head_;
        let mut previous: *mut TypedSlots_Chunk = std::ptr::null_mut::<TypedSlots_Chunk>();
        let mut new_count: i32 = 0;
        while !chunk.is_null() {
            let mut empty = true;
            for slot in rt::each(
                vector_TypedSlot::begin(&raw mut (*chunk).buffer).__i_,
                vector_TypedSlot::end(&raw mut (*chunk).buffer).__i_,
            ) {
                let type_ = BitField_SlotType_29_3::base_decode_u32_b9b77::<{ base_kMask_06b60 }, { base_kShift_445f6 }>(
                    (*slot).type_and_offset,
                );
                if type_ != slot_type::kCleared {
                    let offset = BitField_i32_0_29::base_decode_u32_94e85::<
                        { BitField_i32_0_29::base_kMask_01f78 },
                        { base_kShift_185f4 },
                    >((*slot).type_and_offset) as u32;
                    let addr = (*this).page_start_.wrapping_add(offset as usize);
                    if YoungGenerationRememberedSetsMarkingWorklist_MarkingItem_MarkTypedPointers_Lambda::<
                        YoungGenerationMarkingVisitor<0>,
                    >::internal_call_SlotType_usize_const_f954e(&raw const callback, type_, addr)
                        == KEEP_SLOT
                    {
                        new_count = new_count.wrapping_add(1);
                        empty = false;
                    } else {
                        *slot = Self::ClearedTypedSlot();
                    }
                }
            }
            let next = (*chunk).next;
            if mode == Self::FREE_EMPTY_CHUNKS && empty {
                // We remove the chunk from the list but let it still point its next
                // chunk to allow concurrent iteration.
                if !previous.is_null() {
                    Self::StoreNext(this, previous, next);
                } else {
                    Self::StoreHead(this, next);
                }
                if !chunk.is_null() {
                    TypedSlots_Chunk::dtor(chunk);
                    rt::operator_delete(chunk as *mut rt::c_void);
                }
            } else {
                previous = chunk;
            }
            chunk = next;
        }
        new_count
    }

    #[inline]
    pub unsafe fn Iterate<const N: u32>(
        this: *mut Self,
        callback: RememberedSet_RemoveRangeTyped_Lambda<N>,
        mode: TypedSlotSet_IterationMode,
    ) -> i32 {
        let mut chunk = (*this).base.head_;
        let mut previous: *mut TypedSlots_Chunk = std::ptr::null_mut::<TypedSlots_Chunk>();
        let mut new_count: i32 = 0;
        while !chunk.is_null() {
            let mut empty = true;
            for slot in rt::each(
                vector_TypedSlot::begin(&raw mut (*chunk).buffer).__i_,
                vector_TypedSlot::end(&raw mut (*chunk).buffer).__i_,
            ) {
                let type_ = BitField_SlotType_29_3::base_decode_u32_b9b77::<{ base_kMask_06b60 }, { base_kShift_445f6 }>(
                    (*slot).type_and_offset,
                );
                if type_ != slot_type::kCleared {
                    let offset = BitField_i32_0_29::base_decode_u32_94e85::<
                        { BitField_i32_0_29::base_kMask_01f78 },
                        { base_kShift_185f4 },
                    >((*slot).type_and_offset) as u32;
                    let addr = (*this).page_start_.wrapping_add(offset as usize);
                    if RememberedSet_RemoveRangeTyped_Lambda::<N>::call(&raw const callback, type_, addr) == KEEP_SLOT {
                        new_count = new_count.wrapping_add(1);
                        empty = false;
                    } else {
                        *slot = Self::ClearedTypedSlot();
                    }
                }
            }
            let next = (*chunk).next;
            if mode == Self::FREE_EMPTY_CHUNKS && empty {
                // We remove the chunk from the list but let it still point its next
                // chunk to allow concurrent iteration.
                if !previous.is_null() {
                    Self::StoreNext(this, previous, next);
                } else {
                    Self::StoreHead(this, next);
                }
                if !chunk.is_null() {
                    TypedSlots_Chunk::dtor(chunk);
                    rt::operator_delete(chunk as *mut rt::c_void);
                }
            } else {
                previous = chunk;
            }
            chunk = next;
        }
        new_count
    }

    #[inline]
    pub unsafe fn internal_Iterate_Lambda_Lambda_IterationMode_325_6b792(
        this: *mut Self,
        callback: Scavenger_ScavengePage_Lambda_2502,
        mode: TypedSlotSet_IterationMode,
    ) -> i32 {
        let mut chunk = (*this).base.head_;
        let mut previous: *mut TypedSlots_Chunk = std::ptr::null_mut::<TypedSlots_Chunk>();
        let mut new_count: i32 = 0;
        while !chunk.is_null() {
            let mut empty = true;
            for slot in rt::each(
                vector_TypedSlot::begin(&raw mut (*chunk).buffer).__i_,
                vector_TypedSlot::end(&raw mut (*chunk).buffer).__i_,
            ) {
                let type_ = BitField_SlotType_29_3::base_decode_u32_b9b77::<{ base_kMask_06b60 }, { base_kShift_445f6 }>(
                    (*slot).type_and_offset,
                );
                if type_ != slot_type::kCleared {
                    let offset = BitField_i32_0_29::base_decode_u32_94e85::<
                        { BitField_i32_0_29::base_kMask_01f78 },
                        { base_kShift_185f4 },
                    >((*slot).type_and_offset) as u32;
                    let addr = (*this).page_start_.wrapping_add(offset as usize);
                    if Scavenger_ScavengePage_Lambda_2502::call(&raw const callback, type_, addr) == KEEP_SLOT {
                        new_count = new_count.wrapping_add(1);
                        empty = false;
                    } else {
                        *slot = Self::ClearedTypedSlot();
                    }
                }
            }
            let next = (*chunk).next;
            if mode == Self::FREE_EMPTY_CHUNKS && empty {
                // We remove the chunk from the list but let it still point its next
                // chunk to allow concurrent iteration.
                if !previous.is_null() {
                    Self::StoreNext(this, previous, next);
                } else {
                    Self::StoreHead(this, next);
                }
                if !chunk.is_null() {
                    TypedSlots_Chunk::dtor(chunk);
                    rt::operator_delete(chunk as *mut rt::c_void);
                }
            } else {
                previous = chunk;
            }
            chunk = next;
        }
        new_count
    }

    /// Atomic operations used by Iterate and ClearInvalidSlots;
    #[inline]
    pub unsafe fn LoadNext(this: *mut Self, chunk: *mut TypedSlots_Chunk) -> *mut TypedSlots_Chunk {
        AsAtomicImpl::<isize>::Relaxed_Load_Chunk_ptr(&raw mut (*chunk).next)
    }

    #[inline]
    pub unsafe fn StoreNext(this: *mut Self, chunk: *mut TypedSlots_Chunk, next: *mut TypedSlots_Chunk) {
        AsAtomicImpl::<isize>::Relaxed_Store_Chunk_ptr(&raw mut (*chunk).next, next);
    }

    #[inline]
    pub unsafe fn LoadHead(this: *mut Self) -> *mut TypedSlots_Chunk {
        AsAtomicImpl::<isize>::Relaxed_Load_Chunk_ptr(&raw mut (*this).base.head_)
    }

    #[inline]
    pub unsafe fn StoreHead(this: *mut Self, chunk: *mut TypedSlots_Chunk) {
        AsAtomicImpl::<isize>::Relaxed_Store_Chunk_ptr(&raw mut (*this).base.head_, chunk);
    }

    #[inline]
    pub unsafe fn ClearedTypedSlot() -> TypedSlots_TypedSlot {
        TypedSlots_TypedSlot {
            type_and_offset: BitField_SlotType_29_3::base_encode_T_32665::<{ base_kShift_445f6 }>(slot_type::kCleared)
                | BitField_i32_0_29::base_encode_i32_4bdc3::<
                    { BitField_i32_0_29::base_kMax_433d7 },
                    { base_kShift_185f4 },
                >(0),
        }
    }
}
