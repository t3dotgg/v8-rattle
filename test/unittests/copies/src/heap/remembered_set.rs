// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/remembered-set.h

use crate::src::heap::base::basic_slot_set::{BasicSlotSet_4, BasicSlotSet_4_EmptyBucketMode};
use crate::src::heap::base_page::BasePage;
use crate::src::heap::mutable_page::MutablePage;
use crate::src::heap::remembered_set::{RememberedSetOperations, RememberedSet_0, RememberedSet_1, RememberedSet_3};
use crate::src::heap::slot_set::SlotSet;
use crate::test_::unittests::heap::heap_unittest::{
    GetRememberedSetSize_0_Lambda, GetRememberedSetSize_1_Lambda,
    HeapTest_RememberedSetRemoveRange_Test_TestBody_Lambda_3690,
    HeapTest_RememberedSetRemoveRange_Test_TestBody_Lambda_3701,
    HeapTest_RememberedSetRemoveRange_Test_TestBody_Lambda_3714,
    HeapTest_RememberedSetRemoveRange_Test_TestBody_Lambda_3726,
    HeapTest_RememberedSetRemoveRange_Test_TestBody_Lambda_3738,
};

impl RememberedSetOperations {
    #[inline]
    pub unsafe fn internal_Iterate_0_Lambda_SlotSet_ptr_MutablePage_ptr_Lambda_EmptyBucketM_17c3d(
        slot_set: *mut SlotSet,
        chunk: *const MutablePage,
        callback: HeapTest_RememberedSetRemoveRange_Test_TestBody_Lambda_3690,
        mode: BasicSlotSet_4_EmptyBucketMode,
    ) -> i32 {
        let mut slots: i32 = 0;
        if !slot_set.is_null() {
            slots = slots.wrapping_add(
                SlotSet::internal_Iterate_0_Lambda_usize_usize_usize_Lambda_EmptyBucketMode_154_2cfa2(
                    slot_set,
                    BasePage::ChunkAddress(chunk as *const BasePage),
                    0,
                    MutablePage::BucketsInSlotSet(chunk),
                    callback,
                    mode,
                ) as i32,
            );
        }
        slots
    }

    #[inline]
    pub unsafe fn internal_Iterate_0_Lambda_SlotSet_ptr_MutablePage_ptr_Lambda_EmptyBucketM_a46ad(
        slot_set: *mut SlotSet,
        chunk: *const MutablePage,
        callback: HeapTest_RememberedSetRemoveRange_Test_TestBody_Lambda_3701,
        mode: BasicSlotSet_4_EmptyBucketMode,
    ) -> i32 {
        let mut slots: i32 = 0;
        if !slot_set.is_null() {
            slots = slots.wrapping_add(
                SlotSet::internal_Iterate_0_Lambda_usize_usize_usize_Lambda_EmptyBucketMode_154_f910a(
                    slot_set,
                    BasePage::ChunkAddress(chunk as *const BasePage),
                    0,
                    MutablePage::BucketsInSlotSet(chunk),
                    callback,
                    mode,
                ) as i32,
            );
        }
        slots
    }

    #[inline]
    pub unsafe fn internal_Iterate_0_Lambda_SlotSet_ptr_MutablePage_ptr_Lambda_EmptyBucketM_756a3(
        slot_set: *mut SlotSet,
        chunk: *const MutablePage,
        callback: HeapTest_RememberedSetRemoveRange_Test_TestBody_Lambda_3714,
        mode: BasicSlotSet_4_EmptyBucketMode,
    ) -> i32 {
        let mut slots: i32 = 0;
        if !slot_set.is_null() {
            slots = slots.wrapping_add(
                SlotSet::internal_Iterate_0_Lambda_usize_usize_usize_Lambda_EmptyBucketMode_154_8b97f(
                    slot_set,
                    BasePage::ChunkAddress(chunk as *const BasePage),
                    0,
                    MutablePage::BucketsInSlotSet(chunk),
                    callback,
                    mode,
                ) as i32,
            );
        }
        slots
    }

    #[inline]
    pub unsafe fn internal_Iterate_0_Lambda_SlotSet_ptr_MutablePage_ptr_Lambda_EmptyBucketM_25bf7(
        slot_set: *mut SlotSet,
        chunk: *const MutablePage,
        callback: HeapTest_RememberedSetRemoveRange_Test_TestBody_Lambda_3726,
        mode: BasicSlotSet_4_EmptyBucketMode,
    ) -> i32 {
        let mut slots: i32 = 0;
        if !slot_set.is_null() {
            slots = slots.wrapping_add(
                SlotSet::internal_Iterate_0_Lambda_usize_usize_usize_Lambda_EmptyBucketMode_154_38042(
                    slot_set,
                    BasePage::ChunkAddress(chunk as *const BasePage),
                    0,
                    MutablePage::BucketsInSlotSet(chunk),
                    callback,
                    mode,
                ) as i32,
            );
        }
        slots
    }

    #[inline]
    pub unsafe fn internal_Iterate_0_Lambda_SlotSet_ptr_MutablePage_ptr_Lambda_EmptyBucketM_1dc73(
        slot_set: *mut SlotSet,
        chunk: *const MutablePage,
        callback: HeapTest_RememberedSetRemoveRange_Test_TestBody_Lambda_3738,
        mode: BasicSlotSet_4_EmptyBucketMode,
    ) -> i32 {
        let mut slots: i32 = 0;
        if !slot_set.is_null() {
            slots = slots.wrapping_add(
                SlotSet::internal_Iterate_0_Lambda_usize_usize_usize_Lambda_EmptyBucketMode_154_c039f(
                    slot_set,
                    BasePage::ChunkAddress(chunk as *const BasePage),
                    0,
                    MutablePage::BucketsInSlotSet(chunk),
                    callback,
                    mode,
                ) as i32,
            );
        }
        slots
    }

    #[inline]
    pub unsafe fn internal_Iterate_0_Lambda_SlotSet_ptr_MutablePage_ptr_Lambda_EmptyBucketM_c81ab(
        slot_set: *mut SlotSet,
        chunk: *const MutablePage,
        callback: GetRememberedSetSize_1_Lambda,
        mode: BasicSlotSet_4_EmptyBucketMode,
    ) -> i32 {
        let mut slots: i32 = 0;
        if !slot_set.is_null() {
            slots = slots.wrapping_add(
                SlotSet::internal_Iterate_0_Lambda_usize_usize_usize_Lambda_EmptyBucketMode_154_47278(
                    slot_set,
                    BasePage::ChunkAddress(chunk as *const BasePage),
                    0,
                    MutablePage::BucketsInSlotSet(chunk),
                    callback,
                    mode,
                ) as i32,
            );
        }
        slots
    }

    #[inline]
    pub unsafe fn internal_Iterate_0_Lambda_SlotSet_ptr_MutablePage_ptr_Lambda_EmptyBucketM_08349(
        slot_set: *mut SlotSet,
        chunk: *const MutablePage,
        callback: GetRememberedSetSize_0_Lambda,
        mode: BasicSlotSet_4_EmptyBucketMode,
    ) -> i32 {
        let mut slots: i32 = 0;
        if !slot_set.is_null() {
            slots = slots.wrapping_add(
                SlotSet::internal_Iterate_0_Lambda_usize_usize_usize_Lambda_EmptyBucketMode_154_35018(
                    slot_set,
                    BasePage::ChunkAddress(chunk as *const BasePage),
                    0,
                    MutablePage::BucketsInSlotSet(chunk),
                    callback,
                    mode,
                ) as i32,
            );
        }
        slots
    }
}

impl RememberedSet_3 {
    // Given a page and a slot in that page, this function returns true if
    // the remembered set contains the slot.
    #[inline]
    pub unsafe fn Contains(chunk: *mut MutablePage, slot_addr: usize) -> bool {
        let slot_set = MutablePage::slot_set_3_0(chunk);
        if slot_set.is_null() {
            return false;
        }
        let offset = BasePage::Offset(chunk as *const BasePage, slot_addr);
        BasicSlotSet_4::Contains(slot_set as *mut BasicSlotSet_4, offset)
    }
}

impl RememberedSet_0 {
    // Iterates and filters the remembered set in the given memory chunk with
    // the given callback. The callback should take (Address slot) and return
    // SlotCallbackResult.
    //
    // Notice that |mode| can only be of FREE* or PREFREE* if there are no other
    // threads concurrently inserting slots.
    #[inline]
    pub unsafe fn internal_Iterate_0_Lambda_MutablePage_ptr_Lambda_EmptyBucketMode_194_8a289(
        chunk: *mut MutablePage,
        callback: HeapTest_RememberedSetRemoveRange_Test_TestBody_Lambda_3690,
        mode: BasicSlotSet_4_EmptyBucketMode,
    ) -> i32 {
        let slot_set = MutablePage::slot_set_0_0(chunk);
        Self::internal_Iterate_0_Lambda_SlotSet_ptr_MutablePage_ptr_Lambda_EmptyBucketM_9eb8b(
            slot_set, chunk, callback, mode,
        )
    }

    #[inline]
    pub unsafe fn internal_Iterate_0_Lambda_MutablePage_ptr_Lambda_EmptyBucketMode_194_3241c(
        chunk: *mut MutablePage,
        callback: HeapTest_RememberedSetRemoveRange_Test_TestBody_Lambda_3701,
        mode: BasicSlotSet_4_EmptyBucketMode,
    ) -> i32 {
        let slot_set = MutablePage::slot_set_0_0(chunk);
        Self::internal_Iterate_0_Lambda_SlotSet_ptr_MutablePage_ptr_Lambda_EmptyBucketM_7131f(
            slot_set, chunk, callback, mode,
        )
    }

    #[inline]
    pub unsafe fn internal_Iterate_0_Lambda_MutablePage_ptr_Lambda_EmptyBucketMode_194_2dead(
        chunk: *mut MutablePage,
        callback: HeapTest_RememberedSetRemoveRange_Test_TestBody_Lambda_3714,
        mode: BasicSlotSet_4_EmptyBucketMode,
    ) -> i32 {
        let slot_set = MutablePage::slot_set_0_0(chunk);
        Self::internal_Iterate_0_Lambda_SlotSet_ptr_MutablePage_ptr_Lambda_EmptyBucketM_d0214(
            slot_set, chunk, callback, mode,
        )
    }

    #[inline]
    pub unsafe fn internal_Iterate_0_Lambda_MutablePage_ptr_Lambda_EmptyBucketMode_194_d664d(
        chunk: *mut MutablePage,
        callback: HeapTest_RememberedSetRemoveRange_Test_TestBody_Lambda_3726,
        mode: BasicSlotSet_4_EmptyBucketMode,
    ) -> i32 {
        let slot_set = MutablePage::slot_set_0_0(chunk);
        Self::internal_Iterate_0_Lambda_SlotSet_ptr_MutablePage_ptr_Lambda_EmptyBucketM_0f489(
            slot_set, chunk, callback, mode,
        )
    }

    #[inline]
    pub unsafe fn internal_Iterate_0_Lambda_MutablePage_ptr_Lambda_EmptyBucketMode_194_86b10(
        chunk: *mut MutablePage,
        callback: HeapTest_RememberedSetRemoveRange_Test_TestBody_Lambda_3738,
        mode: BasicSlotSet_4_EmptyBucketMode,
    ) -> i32 {
        let slot_set = MutablePage::slot_set_0_0(chunk);
        Self::internal_Iterate_0_Lambda_SlotSet_ptr_MutablePage_ptr_Lambda_EmptyBucketM_0997e(
            slot_set, chunk, callback, mode,
        )
    }

    #[inline]
    pub unsafe fn internal_Iterate_0_Lambda_MutablePage_ptr_Lambda_EmptyBucketMode_194_0b861(
        chunk: *mut MutablePage,
        callback: GetRememberedSetSize_0_Lambda,
        mode: BasicSlotSet_4_EmptyBucketMode,
    ) -> i32 {
        let slot_set = MutablePage::slot_set_0_0(chunk);
        Self::internal_Iterate_0_Lambda_SlotSet_ptr_MutablePage_ptr_Lambda_EmptyBucketM_2ca72(
            slot_set, chunk, callback, mode,
        )
    }
}

impl RememberedSet_1 {
    #[inline]
    pub unsafe fn internal_Iterate_0_Lambda_MutablePage_ptr_Lambda_EmptyBucketMode_194_de4b4(
        chunk: *mut MutablePage,
        callback: GetRememberedSetSize_1_Lambda,
        mode: BasicSlotSet_4_EmptyBucketMode,
    ) -> i32 {
        let slot_set = MutablePage::slot_set_1_0(chunk);
        Self::internal_Iterate_0_Lambda_SlotSet_ptr_MutablePage_ptr_Lambda_EmptyBucketM_bac88(
            slot_set, chunk, callback, mode,
        )
    }
}

impl RememberedSet_0 {
    #[inline]
    pub unsafe fn internal_Iterate_0_Lambda_SlotSet_ptr_MutablePage_ptr_Lambda_EmptyBucketM_9eb8b(
        slot_set: *mut SlotSet,
        chunk: *const MutablePage,
        callback: HeapTest_RememberedSetRemoveRange_Test_TestBody_Lambda_3690,
        mode: BasicSlotSet_4_EmptyBucketMode,
    ) -> i32 {
        RememberedSetOperations::internal_Iterate_0_Lambda_SlotSet_ptr_MutablePage_ptr_Lambda_EmptyBucketM_17c3d(
            slot_set, chunk, callback, mode,
        )
    }

    #[inline]
    pub unsafe fn internal_Iterate_0_Lambda_SlotSet_ptr_MutablePage_ptr_Lambda_EmptyBucketM_7131f(
        slot_set: *mut SlotSet,
        chunk: *const MutablePage,
        callback: HeapTest_RememberedSetRemoveRange_Test_TestBody_Lambda_3701,
        mode: BasicSlotSet_4_EmptyBucketMode,
    ) -> i32 {
        RememberedSetOperations::internal_Iterate_0_Lambda_SlotSet_ptr_MutablePage_ptr_Lambda_EmptyBucketM_a46ad(
            slot_set, chunk, callback, mode,
        )
    }

    #[inline]
    pub unsafe fn internal_Iterate_0_Lambda_SlotSet_ptr_MutablePage_ptr_Lambda_EmptyBucketM_d0214(
        slot_set: *mut SlotSet,
        chunk: *const MutablePage,
        callback: HeapTest_RememberedSetRemoveRange_Test_TestBody_Lambda_3714,
        mode: BasicSlotSet_4_EmptyBucketMode,
    ) -> i32 {
        RememberedSetOperations::internal_Iterate_0_Lambda_SlotSet_ptr_MutablePage_ptr_Lambda_EmptyBucketM_756a3(
            slot_set, chunk, callback, mode,
        )
    }

    #[inline]
    pub unsafe fn internal_Iterate_0_Lambda_SlotSet_ptr_MutablePage_ptr_Lambda_EmptyBucketM_0f489(
        slot_set: *mut SlotSet,
        chunk: *const MutablePage,
        callback: HeapTest_RememberedSetRemoveRange_Test_TestBody_Lambda_3726,
        mode: BasicSlotSet_4_EmptyBucketMode,
    ) -> i32 {
        RememberedSetOperations::internal_Iterate_0_Lambda_SlotSet_ptr_MutablePage_ptr_Lambda_EmptyBucketM_25bf7(
            slot_set, chunk, callback, mode,
        )
    }

    #[inline]
    pub unsafe fn internal_Iterate_0_Lambda_SlotSet_ptr_MutablePage_ptr_Lambda_EmptyBucketM_0997e(
        slot_set: *mut SlotSet,
        chunk: *const MutablePage,
        callback: HeapTest_RememberedSetRemoveRange_Test_TestBody_Lambda_3738,
        mode: BasicSlotSet_4_EmptyBucketMode,
    ) -> i32 {
        RememberedSetOperations::internal_Iterate_0_Lambda_SlotSet_ptr_MutablePage_ptr_Lambda_EmptyBucketM_1dc73(
            slot_set, chunk, callback, mode,
        )
    }

    #[inline]
    pub unsafe fn internal_Iterate_0_Lambda_SlotSet_ptr_MutablePage_ptr_Lambda_EmptyBucketM_2ca72(
        slot_set: *mut SlotSet,
        chunk: *const MutablePage,
        callback: GetRememberedSetSize_0_Lambda,
        mode: BasicSlotSet_4_EmptyBucketMode,
    ) -> i32 {
        RememberedSetOperations::internal_Iterate_0_Lambda_SlotSet_ptr_MutablePage_ptr_Lambda_EmptyBucketM_08349(
            slot_set, chunk, callback, mode,
        )
    }
}

impl RememberedSet_1 {
    #[inline]
    pub unsafe fn internal_Iterate_0_Lambda_SlotSet_ptr_MutablePage_ptr_Lambda_EmptyBucketM_bac88(
        slot_set: *mut SlotSet,
        chunk: *const MutablePage,
        callback: GetRememberedSetSize_1_Lambda,
        mode: BasicSlotSet_4_EmptyBucketMode,
    ) -> i32 {
        RememberedSetOperations::internal_Iterate_0_Lambda_SlotSet_ptr_MutablePage_ptr_Lambda_EmptyBucketM_c81ab(
            slot_set, chunk, callback, mode,
        )
    }
}
