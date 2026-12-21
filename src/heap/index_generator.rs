// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/index-generator.cc, src/heap/index-generator.h

use crate::lib::optional::{NULLOPT, optional_2};
use crate::lib::queue::QueueUsize;
use crate::src::base::platform::mutex::{Mutex, MutexGuard};
use rt::{Place as _, Ptr, Text as _};

/// A thread-safe data structure that generates heuristic starting points in a
/// range to process items in parallel.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct IndexGenerator {
    pub lock: Mutex,
    pub first_use: bool,
    /// Pending [start, end) ranges to split and hand out indices from.
    pub ranges_to_split: QueueUsize,
}

impl IndexGenerator {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.ranges_to_split.destroy_2::<32, 32>();
        self.lock.destroy();
    }
}

impl rt::Destroy for IndexGenerator {
    #[inline(always)]
    unsafe fn destroy(this: *mut IndexGenerator) { IndexGenerator::destroy(&*this) }
}

impl IndexGenerator {
    pub unsafe fn construct(&self, mut size: usize) {
        self.lock.construct();
        self.m().first_use = size > 0;
        self.m().ranges_to_split = QueueUsize::new();
        if size == 0 {
            return;
        }
        let _guard = rt::scoped(MutexGuard::new(self.lock.p()));
        self.ranges_to_split.emplace::<i32, i32>(Ptr::to(&mut 0), size.p());
    }

    pub unsafe fn get_next(&self) -> optional_2<usize> {
        let _guard = rt::scoped(MutexGuard::new(self.lock.p()));
        if self.first_use {
            self.m().first_use = false;
            return optional_2::<usize>::from_value_i32(0);
        }
        if self.ranges_to_split.empty() {
            return optional_2::from_nullopt_t(NULLOPT);
        }
        // Split the oldest running range in 2 and return the middle index as
        // starting point.
        let mut range = *self.ranges_to_split.front::<32>();
        self.ranges_to_split.pop_2::<32>();
        let size = range.second.wrapping_sub(range.first);
        let mut mid = range.first.wrapping_add(size / 2);
        // Both sides of the range are added to |ranges_to_split| so they may be
        // further split if possible.
        if mid.wrapping_sub(range.first) > 1 {
            self.ranges_to_split.emplace::<Ptr<usize>, _>(range.first.p(), mid.p());
        }
        if range.second.wrapping_sub(mid) > 1 {
            self.ranges_to_split.emplace::<Ptr<usize>, _>(mid.p(), range.second.p());
        }
        optional_2::from_value(mid)
    }
}
