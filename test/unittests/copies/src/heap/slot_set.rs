// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/slot-set.h

use crate::lib::__vector::vector::vector_TypedSlot;
use crate::src::base::bit_field::{
    BitField_SlotType_29_3, BitField_i32_0_29, base_kMask_06b60, base_kShift_185f4, base_kShift_445f6,
};
use crate::src::heap::base::basic_slot_set::{BasicSlotSet, BasicSlotSet_EmptyBucketMode, KEEP_SLOT, SlotCallbackResult};
use crate::src::heap::slot_set::{
    SlotSet, SlotSet_Iterate_Lambda_158, SlotSet_Iterate_Lambda_159, TypedSlotSet, TypedSlotSet_IterationMode,
    TypedSlots_Chunk, slot_type,
};
use crate::src::objects::compressed_slots::CompressedMaybeObjectSlot;
use crate::test_::unittests::heap::heap_unittest::{
    HeapTest_RememberedSetRemoveRange_Test_TestBody_Lambda_3690,
    HeapTest_RememberedSetRemoveRange_Test_TestBody_Lambda_3701,
    HeapTest_RememberedSetRemoveRange_Test_TestBody_Lambda_3714,
    HeapTest_RememberedSetRemoveRange_Test_TestBody_Lambda_3726,
    HeapTest_RememberedSetRemoveRange_Test_TestBody_Lambda_3738,
};
use crate::test_::unittests::heap::slot_set_unittest::{
    TypedSlotSet_ClearInvalidSlots_Test_TestBody_Lambda, TypedSlotSet_Iterate_Test_TestBody_Lambda_77,
    TypedSlotSet_Iterate_Test_TestBody_Lambda_89, TypedSlotSet_Merge_Test_TestBody_Lambda_139,
    TypedSlotSet_Merge_Test_TestBody_Lambda_151,
};

impl SlotSet {
    /// Similar to BasicSlotSet::Iterate() but Callback takes the parameter of type
    /// MaybeObjectSlot.
    #[inline]
    pub unsafe fn internal_Iterate_0_Lambda_usize_usize_usize_Lambda_EmptyBucketMode_154_2cfa2(
        this: *mut Self,
        chunk_start: usize,
        start_bucket: usize,
        end_bucket: usize,
        mut callback: HeapTest_RememberedSetRemoveRange_Test_TestBody_Lambda_3690,
        mode: BasicSlotSet_EmptyBucketMode,
    ) -> usize {
        BasicSlotSet::<4>::base_Iterate_0_Lambda_Lambda_usize_usize_usize_Lambda_Lambda_347_33b19(
            this as *mut BasicSlotSet<4>,
            chunk_start,
            start_bucket,
            end_bucket,
            SlotSet_Iterate_Lambda_158::<0, HeapTest_RememberedSetRemoveRange_Test_TestBody_Lambda_3690> {
                callback: &raw mut callback,
            },
            SlotSet_Iterate_Lambda_159::<0, HeapTest_RememberedSetRemoveRange_Test_TestBody_Lambda_3690> {
                this_: this,
                mode,
                _of: std::marker::PhantomData,
            },
        )
    }

    #[inline]
    pub unsafe fn internal_Iterate_0_Lambda_usize_usize_usize_Lambda_EmptyBucketMode_154_f910a(
        this: *mut Self,
        chunk_start: usize,
        start_bucket: usize,
        end_bucket: usize,
        mut callback: HeapTest_RememberedSetRemoveRange_Test_TestBody_Lambda_3701,
        mode: BasicSlotSet_EmptyBucketMode,
    ) -> usize {
        BasicSlotSet::<4>::base_Iterate_0_Lambda_Lambda_usize_usize_usize_Lambda_Lambda_347_654d7(
            this as *mut BasicSlotSet<4>,
            chunk_start,
            start_bucket,
            end_bucket,
            SlotSet_Iterate_Lambda_158::<0, HeapTest_RememberedSetRemoveRange_Test_TestBody_Lambda_3701> {
                callback: &raw mut callback,
            },
            SlotSet_Iterate_Lambda_159::<0, HeapTest_RememberedSetRemoveRange_Test_TestBody_Lambda_3701> {
                this_: this,
                mode,
                _of: std::marker::PhantomData,
            },
        )
    }

    #[inline]
    pub unsafe fn internal_Iterate_0_Lambda_usize_usize_usize_Lambda_EmptyBucketMode_154_8b97f(
        this: *mut Self,
        chunk_start: usize,
        start_bucket: usize,
        end_bucket: usize,
        mut callback: HeapTest_RememberedSetRemoveRange_Test_TestBody_Lambda_3714,
        mode: BasicSlotSet_EmptyBucketMode,
    ) -> usize {
        BasicSlotSet::<4>::base_Iterate_0_Lambda_Lambda_usize_usize_usize_Lambda_Lambda_347_b115b(
            this as *mut BasicSlotSet<4>,
            chunk_start,
            start_bucket,
            end_bucket,
            SlotSet_Iterate_Lambda_158::<0, HeapTest_RememberedSetRemoveRange_Test_TestBody_Lambda_3714> {
                callback: &raw mut callback,
            },
            SlotSet_Iterate_Lambda_159::<0, HeapTest_RememberedSetRemoveRange_Test_TestBody_Lambda_3714> {
                this_: this,
                mode,
                _of: std::marker::PhantomData,
            },
        )
    }

    #[inline]
    pub unsafe fn internal_Iterate_0_Lambda_usize_usize_usize_Lambda_EmptyBucketMode_154_38042(
        this: *mut Self,
        chunk_start: usize,
        start_bucket: usize,
        end_bucket: usize,
        mut callback: HeapTest_RememberedSetRemoveRange_Test_TestBody_Lambda_3726,
        mode: BasicSlotSet_EmptyBucketMode,
    ) -> usize {
        BasicSlotSet::<4>::base_Iterate_0_Lambda_Lambda_usize_usize_usize_Lambda_Lambda_347_64406(
            this as *mut BasicSlotSet<4>,
            chunk_start,
            start_bucket,
            end_bucket,
            SlotSet_Iterate_Lambda_158::<0, HeapTest_RememberedSetRemoveRange_Test_TestBody_Lambda_3726> {
                callback: &raw mut callback,
            },
            SlotSet_Iterate_Lambda_159::<0, HeapTest_RememberedSetRemoveRange_Test_TestBody_Lambda_3726> {
                this_: this,
                mode,
                _of: std::marker::PhantomData,
            },
        )
    }

    #[inline]
    pub unsafe fn internal_Iterate_0_Lambda_usize_usize_usize_Lambda_EmptyBucketMode_154_c039f(
        this: *mut Self,
        chunk_start: usize,
        start_bucket: usize,
        end_bucket: usize,
        mut callback: HeapTest_RememberedSetRemoveRange_Test_TestBody_Lambda_3738,
        mode: BasicSlotSet_EmptyBucketMode,
    ) -> usize {
        BasicSlotSet::<4>::base_Iterate_0_Lambda_Lambda_usize_usize_usize_Lambda_Lambda_347_0def6(
            this as *mut BasicSlotSet<4>,
            chunk_start,
            start_bucket,
            end_bucket,
            SlotSet_Iterate_Lambda_158::<0, HeapTest_RememberedSetRemoveRange_Test_TestBody_Lambda_3738> {
                callback: &raw mut callback,
            },
            SlotSet_Iterate_Lambda_159::<0, HeapTest_RememberedSetRemoveRange_Test_TestBody_Lambda_3738> {
                this_: this,
                mode,
                _of: std::marker::PhantomData,
            },
        )
    }
}

impl SlotSet_Iterate_Lambda_158<0, HeapTest_RememberedSetRemoveRange_Test_TestBody_Lambda_3690> {
    #[inline]
    pub unsafe fn internal_call_usize_const_7a9cd(this: *const Self, slot: usize) -> SlotCallbackResult {
        HeapTest_RememberedSetRemoveRange_Test_TestBody_Lambda_3690::call(
            (*this).callback,
            CompressedMaybeObjectSlot::new(slot),
        )
    }
}

impl SlotSet_Iterate_Lambda_158<0, HeapTest_RememberedSetRemoveRange_Test_TestBody_Lambda_3701> {
    #[inline]
    pub unsafe fn internal_call_usize_const_5f0e6(this: *const Self, slot: usize) -> SlotCallbackResult {
        HeapTest_RememberedSetRemoveRange_Test_TestBody_Lambda_3701::call(
            (*this).callback,
            CompressedMaybeObjectSlot::new(slot),
        )
    }
}

impl SlotSet_Iterate_Lambda_158<0, HeapTest_RememberedSetRemoveRange_Test_TestBody_Lambda_3714> {
    #[inline]
    pub unsafe fn internal_call_usize_const_61f5b(this: *const Self, slot: usize) -> SlotCallbackResult {
        HeapTest_RememberedSetRemoveRange_Test_TestBody_Lambda_3714::call(
            (*this).callback,
            CompressedMaybeObjectSlot::new(slot),
        )
    }
}

impl SlotSet_Iterate_Lambda_158<0, HeapTest_RememberedSetRemoveRange_Test_TestBody_Lambda_3726> {
    #[inline]
    pub unsafe fn internal_call_usize_const_7120e(this: *const Self, slot: usize) -> SlotCallbackResult {
        HeapTest_RememberedSetRemoveRange_Test_TestBody_Lambda_3726::call(
            (*this).callback,
            CompressedMaybeObjectSlot::new(slot),
        )
    }
}

impl SlotSet_Iterate_Lambda_158<0, HeapTest_RememberedSetRemoveRange_Test_TestBody_Lambda_3738> {
    #[inline]
    pub unsafe fn internal_call_usize_const_08962(this: *const Self, slot: usize) -> SlotCallbackResult {
        HeapTest_RememberedSetRemoveRange_Test_TestBody_Lambda_3738::call(
            (*this).callback,
            CompressedMaybeObjectSlot::new(slot),
        )
    }
}

impl TypedSlotSet {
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
    pub unsafe fn internal_Iterate_Lambda_Lambda_IterationMode_325_50d97(
        this: *mut Self,
        callback: TypedSlotSet_ClearInvalidSlots_Test_TestBody_Lambda,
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
                    if TypedSlotSet_ClearInvalidSlots_Test_TestBody_Lambda::call(&raw const callback, type_, addr)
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
    pub unsafe fn internal_Iterate_Lambda_Lambda_IterationMode_325_d83db(
        this: *mut Self,
        callback: TypedSlotSet_Merge_Test_TestBody_Lambda_139,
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
                    if TypedSlotSet_Merge_Test_TestBody_Lambda_139::call(&raw const callback, type_, addr) == KEEP_SLOT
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
    pub unsafe fn internal_Iterate_Lambda_Lambda_IterationMode_325_22843(
        this: *mut Self,
        callback: TypedSlotSet_Merge_Test_TestBody_Lambda_151,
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
                    if TypedSlotSet_Merge_Test_TestBody_Lambda_151::call(&raw const callback, type_, addr) == KEEP_SLOT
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
    pub unsafe fn internal_Iterate_Lambda_Lambda_IterationMode_325_047e3(
        this: *mut Self,
        callback: TypedSlotSet_Iterate_Test_TestBody_Lambda_77,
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
                    if TypedSlotSet_Iterate_Test_TestBody_Lambda_77::call(&raw const callback, type_, addr) == KEEP_SLOT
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
    pub unsafe fn internal_Iterate_Lambda_Lambda_IterationMode_325_613ef(
        this: *mut Self,
        callback: TypedSlotSet_Iterate_Test_TestBody_Lambda_89,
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
                    if TypedSlotSet_Iterate_Test_TestBody_Lambda_89::call(&raw const callback, type_, addr) == KEEP_SLOT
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
}
