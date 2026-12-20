// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/base/worklist.h

use crate::lib::__atomic::atomic::__Cr___atomic_base_b8bb1;
use crate::lib::__atomic::memory_order::memory_order_relaxed;
use crate::src::base::platform::mutex::{LockGuard, Mutex};
use crate::src::heap::base::worklist::{SegmentBase, Worklist, Worklist_Local, Worklist_Segment};
use crate::test_::unittests::heap::base::worklist_unittest::{
    SomeObject, WorkListTest_GlobalUpdateNull_Test_TestBody_Lambda, WorkListTest_GlobalUpdate_Test_TestBody_Lambda,
    WorkListTest_SegmentUpdateFalse_Test_TestBody_Lambda, WorkListTest_SegmentUpdate_Test_TestBody_Lambda,
};

impl Worklist<*mut SomeObject, 64> {
    pub const base_kMinSegmentSize_e5a2d: i32 = 64;

    /// Invokes `callback` on each item. Callback is of type `bool(EntryType&)` and
    /// should return true if the entry should be kept and false if the entry
    /// should be removed.
    pub unsafe fn base_Update_Lambda_Lambda_153_f0fa5(
        this: *mut Self,
        callback: WorkListTest_GlobalUpdateNull_Test_TestBody_Lambda,
    ) {
        let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).lock_));
        let mut prev: *mut Worklist_Segment<*mut SomeObject, 64> =
            std::ptr::null_mut::<Worklist_Segment<*mut SomeObject, 64>>();
        let mut current = (*this).top_;
        let mut num_deleted: usize = 0;
        while !current.is_null() {
            Worklist_Segment::<*mut SomeObject, 64>::base_Update_Lambda_Lambda_283_731d5(current, callback);
            if (*current).base.IsEmpty() {
                num_deleted = num_deleted.wrapping_add(1);
                if prev.is_null() {
                    (*this).top_ = (*current).next();
                } else {
                    Worklist_Segment::<*mut SomeObject, 64>::set_next(prev, (*current).next());
                }
                let tmp = current;
                current = (*current).next();
                Worklist_Segment::<*mut SomeObject, 64>::Delete(tmp);
            } else {
                prev = current;
                current = (*current).next();
            }
        }
        __Cr___atomic_base_b8bb1::<usize>::fetch_sub_usize(
            &raw mut (*this).size_.base,
            num_deleted,
            memory_order_relaxed,
        );
    }

    pub unsafe fn base_Update_Lambda_Lambda_153_27c15(
        this: *mut Self,
        callback: WorkListTest_GlobalUpdate_Test_TestBody_Lambda,
    ) {
        let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).lock_));
        let mut prev: *mut Worklist_Segment<*mut SomeObject, 64> =
            std::ptr::null_mut::<Worklist_Segment<*mut SomeObject, 64>>();
        let mut current = (*this).top_;
        let mut num_deleted: usize = 0;
        while !current.is_null() {
            Worklist_Segment::<*mut SomeObject, 64>::base_Update_Lambda_Lambda_283_4ecc0(current, callback);
            if (*current).base.IsEmpty() {
                num_deleted = num_deleted.wrapping_add(1);
                if prev.is_null() {
                    (*this).top_ = (*current).next();
                } else {
                    Worklist_Segment::<*mut SomeObject, 64>::set_next(prev, (*current).next());
                }
                let tmp = current;
                current = (*current).next();
                Worklist_Segment::<*mut SomeObject, 64>::Delete(tmp);
            } else {
                prev = current;
                current = (*current).next();
            }
        }
        __Cr___atomic_base_b8bb1::<usize>::fetch_sub_usize(
            &raw mut (*this).size_.base,
            num_deleted,
            memory_order_relaxed,
        );
    }
}

impl Worklist_Segment<*mut SomeObject, 64> {
    pub unsafe fn base_Update_Lambda_Lambda_283_731d5(
        this: *mut Self,
        callback: WorkListTest_GlobalUpdateNull_Test_TestBody_Lambda,
    ) {
        let mut new_index: usize = 0;
        for i in 0..(*this).base.index_ as usize {
            if WorkListTest_GlobalUpdateNull_Test_TestBody_Lambda::call(
                &raw const callback,
                *Self::entry(this, i),
                Self::entry(this, new_index),
            ) {
                new_index = new_index.wrapping_add(1);
            }
        }
        (*this).base.index_ = new_index as u16;
    }

    pub unsafe fn base_Update_Lambda_Lambda_283_4ecc0(
        this: *mut Self,
        callback: WorkListTest_GlobalUpdate_Test_TestBody_Lambda,
    ) {
        let mut new_index: usize = 0;
        let mut i: usize = 0;
        while i < (*this).base.index_ as usize {
            if WorkListTest_GlobalUpdate_Test_TestBody_Lambda::call(
                &raw const callback,
                *Self::entry(this, i),
                Self::entry(this, new_index),
            ) {
                new_index = new_index.wrapping_add(1);
            }
            i = i.wrapping_add(1);
        }
        (*this).base.index_ = new_index as u16;
    }

    pub unsafe fn base_Update_Lambda_Lambda_283_cd5cc(
        this: *mut Self,
        callback: WorkListTest_SegmentUpdateFalse_Test_TestBody_Lambda,
    ) {
        let mut new_index: usize = 0;
        for i in 0..(*this).base.index_ as usize {
            if WorkListTest_SegmentUpdateFalse_Test_TestBody_Lambda::call(
                &raw const callback,
                *Self::entry(this, i),
                Self::entry(this, new_index),
            ) {
                new_index = new_index.wrapping_add(1);
            }
        }
        (*this).base.index_ = new_index as u16;
    }

    pub unsafe fn base_Update_Lambda_Lambda_283_1061c(
        this: *mut Self,
        callback: WorkListTest_SegmentUpdate_Test_TestBody_Lambda,
    ) {
        let mut new_index: usize = 0;
        let mut i: usize = 0;
        while i < (*this).base.index_ as usize {
            if WorkListTest_SegmentUpdate_Test_TestBody_Lambda::call(
                &raw const callback,
                *Self::entry(this, i),
                Self::entry(this, new_index),
            ) {
                new_index = new_index.wrapping_add(1);
            }
            i = i.wrapping_add(1);
        }
        (*this).base.index_ = new_index as u16;
    }
}

impl Worklist_Local<*mut SomeObject, 64> {
    pub unsafe fn Clear(this: *mut Self) {
        SegmentBase::Clear((*this).push_segment_);
        SegmentBase::Clear((*this).pop_segment_);
    }
}
