// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/base/worklist.h

use crate::lib::atomic::{AtomicBaseTrue, MEMORY_ORDER_RELAXED};
use crate::src::base::platform::mutex::MutexGuard;
use crate::src::heap::base::worklist::{SegmentBase, TestWorklist, WorklistLocal, WorklistSegment};
use crate::test_::unittests::heap::base::worklist_unittest::SomeObject;

impl TestWorklist {
    pub const MIN_SEGMENT_SIZE: i32 = 64;

    /// Invokes `callback` on each item. Callback is of type `bool(EntryType&)` and
    /// should return true if the entry should be kept and false if the entry
    /// should be removed.
    pub unsafe fn update(this: *mut Self, callback: impl Fn(*mut SomeObject, *mut *mut SomeObject) -> bool + Copy) {
        let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).lock));
        let mut prev: *mut WorklistSegment<*mut SomeObject, 64> =
            std::ptr::null_mut::<WorklistSegment<*mut SomeObject, 64>>();
        let mut current = (*this).top;
        let mut num_deleted: usize = 0;
        while !current.is_null() {
            WorklistSegment::<*mut SomeObject, 64>::update(current, callback);
            if (*current).base.is_empty() {
                num_deleted = num_deleted.wrapping_add(1);
                if prev.is_null() {
                    (*this).top = (*current).next();
                } else {
                    WorklistSegment::<*mut SomeObject, 64>::set_next(prev, (*current).next());
                }
                let tmp = current;
                current = (*current).next();
                WorklistSegment::<*mut SomeObject, 64>::delete(tmp);
            } else {
                prev = current;
                current = (*current).next();
            }
        }
        AtomicBaseTrue::<usize>::fetch_sub(&raw mut (*this).size.base, num_deleted, MEMORY_ORDER_RELAXED);
    }

    pub unsafe fn update_2(this: *mut Self, callback: impl Fn(*mut SomeObject, *mut *mut SomeObject) -> bool + Copy) {
        let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).lock));
        let mut prev: *mut WorklistSegment<*mut SomeObject, 64> =
            std::ptr::null_mut::<WorklistSegment<*mut SomeObject, 64>>();
        let mut current = (*this).top;
        let mut num_deleted: usize = 0;
        while !current.is_null() {
            WorklistSegment::<*mut SomeObject, 64>::update_2(current, callback);
            if (*current).base.is_empty() {
                num_deleted = num_deleted.wrapping_add(1);
                if prev.is_null() {
                    (*this).top = (*current).next();
                } else {
                    WorklistSegment::<*mut SomeObject, 64>::set_next(prev, (*current).next());
                }
                let tmp = current;
                current = (*current).next();
                WorklistSegment::<*mut SomeObject, 64>::delete(tmp);
            } else {
                prev = current;
                current = (*current).next();
            }
        }
        AtomicBaseTrue::<usize>::fetch_sub(&raw mut (*this).size.base, num_deleted, MEMORY_ORDER_RELAXED);
    }
}

impl WorklistLocal<*mut SomeObject, 64> {
    pub unsafe fn clear(this: *mut Self) {
        SegmentBase::clear((*this).push_segment);
        SegmentBase::clear((*this).pop_segment);
    }
}
