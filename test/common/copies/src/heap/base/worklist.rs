// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/base/worklist.h

use crate::lib::atomic::MEMORY_ORDER_RELAXED;
use crate::lib::utility::swap_mut;
use crate::src::base::platform::mutex::MutexGuard;
use crate::src::heap::base::worklist::{TestWorklist, WorklistLocal, WorklistSegment};
use crate::test_::unittests::heap::base::worklist_unittest::SomeObject;
use rt::{Place as _, Ptr, Text as _};

impl TestWorklist {
    pub const MIN_SEGMENT_SIZE: i32 = 64;

    /// Invokes `callback` on each item. Callback is of type `bool(EntryType&)` and
    /// should return true if the entry should be kept and false if the entry
    /// should be removed.
    pub unsafe fn update(&self, callback: impl Fn(Ptr<SomeObject>, Ptr<Ptr<SomeObject>>) -> bool + Copy) {
        let _guard = rt::scoped(MutexGuard::new(self.lock.p()));
        let mut prev: Ptr<WorklistSegment<Ptr<SomeObject>, 64>> = Ptr::null();
        let mut current = self.top;
        let mut num_deleted: usize = 0;
        while !current.is_null() {
            current.update(callback);
            if current.is_empty() {
                // DCHECK_LT(0U, size);
                num_deleted = num_deleted.wrapping_add(1);
                if prev.is_null() {
                    self.m().top = current.next();
                } else {
                    prev.set_next(current.next());
                }
                let tmp = current;
                current = current.next();
                WorklistSegment::delete(tmp);
            } else {
                prev = current;
                current = current.next();
            }
        }
        self.size.fetch_sub(num_deleted, MEMORY_ORDER_RELAXED);
    }

    pub unsafe fn update_2(&self, callback: impl Fn(Ptr<SomeObject>, Ptr<Ptr<SomeObject>>) -> bool + Copy) {
        let _guard = rt::scoped(MutexGuard::new(self.lock.p()));
        let mut prev: Ptr<WorklistSegment<Ptr<SomeObject>, 64>> = Ptr::null();
        let mut current = self.top;
        let mut num_deleted: usize = 0;
        while !current.is_null() {
            current.update_2(callback);
            if current.is_empty() {
                // DCHECK_LT(0U, size);
                num_deleted = num_deleted.wrapping_add(1);
                if prev.is_null() {
                    self.m().top = current.next();
                } else {
                    prev.set_next(current.next());
                }
                let tmp = current;
                current = current.next();
                WorklistSegment::delete(tmp);
            } else {
                prev = current;
                current = current.next();
            }
        }
        self.size.fetch_sub(num_deleted, MEMORY_ORDER_RELAXED);
    }
}

impl WorklistLocal<Ptr<SomeObject>, 64> {
    /// Only considers local entries.
    #[inline(always)]
    pub unsafe fn pop_newest(&self, entry: Ptr<Ptr<SomeObject>>) -> bool {
        if self.push_segment.is_empty() {
            if self.pop_segment.is_empty() {
                return false;
            }
            swap_mut(self.push_segment.p(), self.pop_segment.p());
        }
        self.push_segment().pop(entry);
        true
    }

    pub unsafe fn clear(&self) {
        self.push_segment.clear();
        self.pop_segment.clear();
    }
}
