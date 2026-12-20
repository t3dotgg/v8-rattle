// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/slot-set.h

use crate::src::base::bit_field::{BitField_SlotType_29_3, BitField_i32_0_29};
use crate::src::copies::lib::__vector::vector::vector_TypedSlot;
use crate::src::heap::base::basic_slot_set::{
    BasicSlotSet_4, BasicSlotSet_4_EmptyBucketMode, KEEP_SLOT, SlotCallbackResult,
};
use crate::src::heap::slot_set::{SlotSet, TypedSlotSet, TypedSlotSet_IterationMode, TypedSlots_Chunk, slot_type};
use crate::src::objects::compressed_slots::CompressedMaybeObjectSlot;
use crate::test_::unittests::heap::heap_unittest::{
    GetRememberedSetSize_0_Lambda, GetRememberedSetSize_1_Lambda,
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
    // Similar to BasicSlotSet::Iterate() but Callback takes the parameter of type
    // MaybeObjectSlot.
    #[inline]
    pub unsafe fn internal_Iterate_0_Lambda_usize_usize_usize_Lambda_EmptyBucketMode_154_2cfa2(
        this: *mut Self,
        chunk_start: usize,
        start_bucket: usize,
        end_bucket: usize,
        mut callback: HeapTest_RememberedSetRemoveRange_Test_TestBody_Lambda_3690,
        mode: BasicSlotSet_4_EmptyBucketMode,
    ) -> usize {
        BasicSlotSet_4::base_Iterate_0_Lambda_Lambda_usize_usize_usize_Lambda_Lambda_347_33b19(
            this as *mut BasicSlotSet_4,
            chunk_start,
            start_bucket,
            end_bucket,
            internal_SlotSet_Iterate_0_Lambda_Lambda_158_62e78 { callback: &raw mut callback },
            internal_SlotSet_Iterate_0_Lambda_Lambda_159_ab997 { this_: this, mode },
        )
    }

    #[inline]
    pub unsafe fn internal_Iterate_0_Lambda_usize_usize_usize_Lambda_EmptyBucketMode_154_f910a(
        this: *mut Self,
        chunk_start: usize,
        start_bucket: usize,
        end_bucket: usize,
        mut callback: HeapTest_RememberedSetRemoveRange_Test_TestBody_Lambda_3701,
        mode: BasicSlotSet_4_EmptyBucketMode,
    ) -> usize {
        BasicSlotSet_4::base_Iterate_0_Lambda_Lambda_usize_usize_usize_Lambda_Lambda_347_654d7(
            this as *mut BasicSlotSet_4,
            chunk_start,
            start_bucket,
            end_bucket,
            internal_SlotSet_Iterate_0_Lambda_Lambda_158_94f3a { callback: &raw mut callback },
            internal_SlotSet_Iterate_0_Lambda_Lambda_159_9acab { this_: this, mode },
        )
    }

    #[inline]
    pub unsafe fn internal_Iterate_0_Lambda_usize_usize_usize_Lambda_EmptyBucketMode_154_8b97f(
        this: *mut Self,
        chunk_start: usize,
        start_bucket: usize,
        end_bucket: usize,
        mut callback: HeapTest_RememberedSetRemoveRange_Test_TestBody_Lambda_3714,
        mode: BasicSlotSet_4_EmptyBucketMode,
    ) -> usize {
        BasicSlotSet_4::base_Iterate_0_Lambda_Lambda_usize_usize_usize_Lambda_Lambda_347_b115b(
            this as *mut BasicSlotSet_4,
            chunk_start,
            start_bucket,
            end_bucket,
            internal_SlotSet_Iterate_0_Lambda_Lambda_158_896b8 { callback: &raw mut callback },
            internal_SlotSet_Iterate_0_Lambda_Lambda_159_f3e11 { this_: this, mode },
        )
    }

    #[inline]
    pub unsafe fn internal_Iterate_0_Lambda_usize_usize_usize_Lambda_EmptyBucketMode_154_38042(
        this: *mut Self,
        chunk_start: usize,
        start_bucket: usize,
        end_bucket: usize,
        mut callback: HeapTest_RememberedSetRemoveRange_Test_TestBody_Lambda_3726,
        mode: BasicSlotSet_4_EmptyBucketMode,
    ) -> usize {
        BasicSlotSet_4::base_Iterate_0_Lambda_Lambda_usize_usize_usize_Lambda_Lambda_347_64406(
            this as *mut BasicSlotSet_4,
            chunk_start,
            start_bucket,
            end_bucket,
            internal_SlotSet_Iterate_0_Lambda_Lambda_158_9158c { callback: &raw mut callback },
            internal_SlotSet_Iterate_0_Lambda_Lambda_159_72b81 { this_: this, mode },
        )
    }

    #[inline]
    pub unsafe fn internal_Iterate_0_Lambda_usize_usize_usize_Lambda_EmptyBucketMode_154_c039f(
        this: *mut Self,
        chunk_start: usize,
        start_bucket: usize,
        end_bucket: usize,
        mut callback: HeapTest_RememberedSetRemoveRange_Test_TestBody_Lambda_3738,
        mode: BasicSlotSet_4_EmptyBucketMode,
    ) -> usize {
        BasicSlotSet_4::base_Iterate_0_Lambda_Lambda_usize_usize_usize_Lambda_Lambda_347_0def6(
            this as *mut BasicSlotSet_4,
            chunk_start,
            start_bucket,
            end_bucket,
            internal_SlotSet_Iterate_0_Lambda_Lambda_158_ca07d { callback: &raw mut callback },
            internal_SlotSet_Iterate_0_Lambda_Lambda_159_7be3e { this_: this, mode },
        )
    }

    #[inline]
    pub unsafe fn internal_Iterate_0_Lambda_usize_usize_usize_Lambda_EmptyBucketMode_154_47278(
        this: *mut Self,
        chunk_start: usize,
        start_bucket: usize,
        end_bucket: usize,
        mut callback: GetRememberedSetSize_1_Lambda,
        mode: BasicSlotSet_4_EmptyBucketMode,
    ) -> usize {
        BasicSlotSet_4::base_Iterate_0_Lambda_Lambda_usize_usize_usize_Lambda_Lambda_347_b21e0(
            this as *mut BasicSlotSet_4,
            chunk_start,
            start_bucket,
            end_bucket,
            internal_SlotSet_Iterate_0_Lambda_Lambda_158_e4a76 { callback: &raw mut callback },
            internal_SlotSet_Iterate_0_Lambda_Lambda_159_c9da3 { this_: this, mode },
        )
    }

    #[inline]
    pub unsafe fn internal_Iterate_0_Lambda_usize_usize_usize_Lambda_EmptyBucketMode_154_35018(
        this: *mut Self,
        chunk_start: usize,
        start_bucket: usize,
        end_bucket: usize,
        mut callback: GetRememberedSetSize_0_Lambda,
        mode: BasicSlotSet_4_EmptyBucketMode,
    ) -> usize {
        BasicSlotSet_4::base_Iterate_0_Lambda_Lambda_usize_usize_usize_Lambda_Lambda_347_1931a(
            this as *mut BasicSlotSet_4,
            chunk_start,
            start_bucket,
            end_bucket,
            internal_SlotSet_Iterate_0_Lambda_Lambda_158_9cf0c { callback: &raw mut callback },
            internal_SlotSet_Iterate_0_Lambda_Lambda_159_c90e2 { this_: this, mode },
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_SlotSet_Iterate_0_Lambda_Lambda_158_ca07d {
    pub callback: *mut HeapTest_RememberedSetRemoveRange_Test_TestBody_Lambda_3738,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_SlotSet_Iterate_0_Lambda_Lambda_158_e4a76 {
    pub callback: *mut GetRememberedSetSize_1_Lambda,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_SlotSet_Iterate_0_Lambda_Lambda_158_9cf0c {
    pub callback: *mut GetRememberedSetSize_0_Lambda,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_SlotSet_Iterate_0_Lambda_Lambda_158_94f3a {
    pub callback: *mut HeapTest_RememberedSetRemoveRange_Test_TestBody_Lambda_3701,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_SlotSet_Iterate_0_Lambda_Lambda_158_896b8 {
    pub callback: *mut HeapTest_RememberedSetRemoveRange_Test_TestBody_Lambda_3714,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_SlotSet_Iterate_0_Lambda_Lambda_158_9158c {
    pub callback: *mut HeapTest_RememberedSetRemoveRange_Test_TestBody_Lambda_3726,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_SlotSet_Iterate_0_Lambda_Lambda_158_62e78 {
    pub callback: *mut HeapTest_RememberedSetRemoveRange_Test_TestBody_Lambda_3690,
}

impl internal_SlotSet_Iterate_0_Lambda_Lambda_158_62e78 {
    #[inline]
    pub unsafe fn call(this: *const Self, slot: usize) -> SlotCallbackResult {
        HeapTest_RememberedSetRemoveRange_Test_TestBody_Lambda_3690::call(
            (*this).callback,
            CompressedMaybeObjectSlot::new(slot),
        )
    }
}

impl internal_SlotSet_Iterate_0_Lambda_Lambda_158_94f3a {
    #[inline]
    pub unsafe fn call(this: *const Self, slot: usize) -> SlotCallbackResult {
        HeapTest_RememberedSetRemoveRange_Test_TestBody_Lambda_3701::call(
            (*this).callback,
            CompressedMaybeObjectSlot::new(slot),
        )
    }
}

impl internal_SlotSet_Iterate_0_Lambda_Lambda_158_896b8 {
    #[inline]
    pub unsafe fn call(this: *const Self, slot: usize) -> SlotCallbackResult {
        HeapTest_RememberedSetRemoveRange_Test_TestBody_Lambda_3714::call(
            (*this).callback,
            CompressedMaybeObjectSlot::new(slot),
        )
    }
}

impl internal_SlotSet_Iterate_0_Lambda_Lambda_158_9158c {
    #[inline]
    pub unsafe fn call(this: *const Self, slot: usize) -> SlotCallbackResult {
        HeapTest_RememberedSetRemoveRange_Test_TestBody_Lambda_3726::call(
            (*this).callback,
            CompressedMaybeObjectSlot::new(slot),
        )
    }
}

impl internal_SlotSet_Iterate_0_Lambda_Lambda_158_ca07d {
    #[inline]
    pub unsafe fn call(this: *const Self, slot: usize) -> SlotCallbackResult {
        HeapTest_RememberedSetRemoveRange_Test_TestBody_Lambda_3738::call(
            (*this).callback,
            CompressedMaybeObjectSlot::new(slot),
        )
    }
}

impl internal_SlotSet_Iterate_0_Lambda_Lambda_158_e4a76 {
    #[inline]
    pub unsafe fn call(this: *const Self, slot: usize) -> SlotCallbackResult {
        GetRememberedSetSize_1_Lambda::call((*this).callback, CompressedMaybeObjectSlot::new(slot))
    }
}

impl internal_SlotSet_Iterate_0_Lambda_Lambda_158_9cf0c {
    #[inline]
    pub unsafe fn call(this: *const Self, slot: usize) -> SlotCallbackResult {
        GetRememberedSetSize_0_Lambda::call((*this).callback, CompressedMaybeObjectSlot::new(slot))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_SlotSet_Iterate_0_Lambda_Lambda_159_72b81 {
    pub this_: *mut SlotSet,
    pub mode: BasicSlotSet_4_EmptyBucketMode,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_SlotSet_Iterate_0_Lambda_Lambda_159_ab997 {
    pub this_: *mut SlotSet,
    pub mode: BasicSlotSet_4_EmptyBucketMode,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_SlotSet_Iterate_0_Lambda_Lambda_159_c9da3 {
    pub this_: *mut SlotSet,
    pub mode: BasicSlotSet_4_EmptyBucketMode,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_SlotSet_Iterate_0_Lambda_Lambda_159_c90e2 {
    pub this_: *mut SlotSet,
    pub mode: BasicSlotSet_4_EmptyBucketMode,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_SlotSet_Iterate_0_Lambda_Lambda_159_9acab {
    pub this_: *mut SlotSet,
    pub mode: BasicSlotSet_4_EmptyBucketMode,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_SlotSet_Iterate_0_Lambda_Lambda_159_f3e11 {
    pub this_: *mut SlotSet,
    pub mode: BasicSlotSet_4_EmptyBucketMode,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_SlotSet_Iterate_0_Lambda_Lambda_159_7be3e {
    pub this_: *mut SlotSet,
    pub mode: BasicSlotSet_4_EmptyBucketMode,
}

impl internal_SlotSet_Iterate_0_Lambda_Lambda_159_ab997 {
    #[inline]
    pub unsafe fn call(this: *const Self, bucket_index: usize) {
        if (*this).mode as i32 == BasicSlotSet_4::FREE_EMPTY_BUCKETS as i32 {
            BasicSlotSet_4::ReleaseBucket_0((*this).this_ as *mut BasicSlotSet_4, bucket_index);
        }
    }
}

impl internal_SlotSet_Iterate_0_Lambda_Lambda_159_9acab {
    #[inline]
    pub unsafe fn call(this: *const Self, bucket_index: usize) {
        if (*this).mode as i32 == BasicSlotSet_4::FREE_EMPTY_BUCKETS as i32 {
            BasicSlotSet_4::ReleaseBucket_0((*this).this_ as *mut BasicSlotSet_4, bucket_index);
        }
    }
}

impl internal_SlotSet_Iterate_0_Lambda_Lambda_159_f3e11 {
    #[inline]
    pub unsafe fn call(this: *const Self, bucket_index: usize) {
        if (*this).mode as i32 == BasicSlotSet_4::FREE_EMPTY_BUCKETS as i32 {
            BasicSlotSet_4::ReleaseBucket_0((*this).this_ as *mut BasicSlotSet_4, bucket_index);
        }
    }
}

impl internal_SlotSet_Iterate_0_Lambda_Lambda_159_72b81 {
    #[inline]
    pub unsafe fn call(this: *const Self, bucket_index: usize) {
        if (*this).mode as i32 == BasicSlotSet_4::FREE_EMPTY_BUCKETS as i32 {
            BasicSlotSet_4::ReleaseBucket_0((*this).this_ as *mut BasicSlotSet_4, bucket_index);
        }
    }
}

impl internal_SlotSet_Iterate_0_Lambda_Lambda_159_7be3e {
    #[inline]
    pub unsafe fn call(this: *const Self, bucket_index: usize) {
        if (*this).mode as i32 == BasicSlotSet_4::FREE_EMPTY_BUCKETS as i32 {
            BasicSlotSet_4::ReleaseBucket_0((*this).this_ as *mut BasicSlotSet_4, bucket_index);
        }
    }
}

impl internal_SlotSet_Iterate_0_Lambda_Lambda_159_c9da3 {
    #[inline]
    pub unsafe fn call(this: *const Self, bucket_index: usize) {
        if (*this).mode as i32 == BasicSlotSet_4::FREE_EMPTY_BUCKETS as i32 {
            BasicSlotSet_4::ReleaseBucket_0((*this).this_ as *mut BasicSlotSet_4, bucket_index);
        }
    }
}

impl internal_SlotSet_Iterate_0_Lambda_Lambda_159_c90e2 {
    #[inline]
    pub unsafe fn call(this: *const Self, bucket_index: usize) {
        if (*this).mode as i32 == BasicSlotSet_4::FREE_EMPTY_BUCKETS as i32 {
            BasicSlotSet_4::ReleaseBucket_0((*this).this_ as *mut BasicSlotSet_4, bucket_index);
        }
    }
}

impl TypedSlotSet {
    // Iterate over all slots in the set and for each slot invoke the callback.
    // If the callback returns REMOVE_SLOT then the slot is removed from the set.
    // Returns the new number of slots.
    //
    // Sample usage:
    // Iterate([](SlotType slot_type, Address slot_address) {
    //    if (good(slot_type, slot_address)) return KEEP_SLOT;
    //    else return REMOVE_SLOT;
    // });
    // This can run concurrently to ClearInvalidSlots().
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
            let mut empty: bool = true;
            let range_1: *mut vector_TypedSlot = &raw mut (*chunk).buffer;
            for slot in rt::each(vector_TypedSlot::begin(range_1).__i_, vector_TypedSlot::end(range_1).__i_) {
                let type_ = BitField_SlotType_29_3::decode((*slot).type_and_offset);
                if type_ != slot_type::kCleared {
                    let offset = BitField_i32_0_29::decode((*slot).type_and_offset) as u32;
                    let addr: usize = (*this).page_start_.wrapping_add(offset as usize);
                    if TypedSlotSet_ClearInvalidSlots_Test_TestBody_Lambda::call(&raw const callback, type_, addr)
                        as i32
                        == KEEP_SLOT as i32
                    {
                        new_count = new_count.wrapping_add(1);
                        empty = false;
                    } else {
                        *slot = Self::ClearedTypedSlot();
                    }
                }
            }
            let next = (*chunk).next;
            if mode as i32 == Self::FREE_EMPTY_CHUNKS as i32 && empty {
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
            let mut empty: bool = true;
            let range_1: *mut vector_TypedSlot = &raw mut (*chunk).buffer;
            for slot in rt::each(vector_TypedSlot::begin(range_1).__i_, vector_TypedSlot::end(range_1).__i_) {
                let type_ = BitField_SlotType_29_3::decode((*slot).type_and_offset);
                if type_ != slot_type::kCleared {
                    let offset = BitField_i32_0_29::decode((*slot).type_and_offset) as u32;
                    let addr: usize = (*this).page_start_.wrapping_add(offset as usize);
                    if TypedSlotSet_Merge_Test_TestBody_Lambda_139::call(&raw const callback, type_, addr) as i32
                        == KEEP_SLOT as i32
                    {
                        new_count = new_count.wrapping_add(1);
                        empty = false;
                    } else {
                        *slot = Self::ClearedTypedSlot();
                    }
                }
            }
            let next = (*chunk).next;
            if mode as i32 == Self::FREE_EMPTY_CHUNKS as i32 && empty {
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
            let mut empty: bool = true;
            let range_1: *mut vector_TypedSlot = &raw mut (*chunk).buffer;
            for slot in rt::each(vector_TypedSlot::begin(range_1).__i_, vector_TypedSlot::end(range_1).__i_) {
                let type_ = BitField_SlotType_29_3::decode((*slot).type_and_offset);
                if type_ != slot_type::kCleared {
                    let offset = BitField_i32_0_29::decode((*slot).type_and_offset) as u32;
                    let addr: usize = (*this).page_start_.wrapping_add(offset as usize);
                    if TypedSlotSet_Merge_Test_TestBody_Lambda_151::call(&raw const callback, type_, addr) as i32
                        == KEEP_SLOT as i32
                    {
                        new_count = new_count.wrapping_add(1);
                        empty = false;
                    } else {
                        *slot = Self::ClearedTypedSlot();
                    }
                }
            }
            let next = (*chunk).next;
            if mode as i32 == Self::FREE_EMPTY_CHUNKS as i32 && empty {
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
            let mut empty: bool = true;
            let range_1: *mut vector_TypedSlot = &raw mut (*chunk).buffer;
            for slot in rt::each(vector_TypedSlot::begin(range_1).__i_, vector_TypedSlot::end(range_1).__i_) {
                let type_ = BitField_SlotType_29_3::decode((*slot).type_and_offset);
                if type_ != slot_type::kCleared {
                    let offset = BitField_i32_0_29::decode((*slot).type_and_offset) as u32;
                    let addr: usize = (*this).page_start_.wrapping_add(offset as usize);
                    if TypedSlotSet_Iterate_Test_TestBody_Lambda_77::call(&raw const callback, type_, addr) as i32
                        == KEEP_SLOT as i32
                    {
                        new_count = new_count.wrapping_add(1);
                        empty = false;
                    } else {
                        *slot = Self::ClearedTypedSlot();
                    }
                }
            }
            let next = (*chunk).next;
            if mode as i32 == Self::FREE_EMPTY_CHUNKS as i32 && empty {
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
            let mut empty: bool = true;
            let range_1: *mut vector_TypedSlot = &raw mut (*chunk).buffer;
            for slot in rt::each(vector_TypedSlot::begin(range_1).__i_, vector_TypedSlot::end(range_1).__i_) {
                let type_ = BitField_SlotType_29_3::decode((*slot).type_and_offset);
                if type_ != slot_type::kCleared {
                    let offset = BitField_i32_0_29::decode((*slot).type_and_offset) as u32;
                    let addr: usize = (*this).page_start_.wrapping_add(offset as usize);
                    if TypedSlotSet_Iterate_Test_TestBody_Lambda_89::call(&raw const callback, type_, addr) as i32
                        == KEEP_SLOT as i32
                    {
                        new_count = new_count.wrapping_add(1);
                        empty = false;
                    } else {
                        *slot = Self::ClearedTypedSlot();
                    }
                }
            }
            let next = (*chunk).next;
            if mode as i32 == Self::FREE_EMPTY_CHUNKS as i32 && empty {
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
