// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/index-generator.cc, src/heap/index-generator.h

use crate::lib::optional::{NULLOPT, optional};
use crate::lib::queue::QueueUsize;
use crate::src::base::platform::mutex::{LockGuard, Mutex};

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
    pub unsafe fn destroy(this: *mut Self) {
        QueueUsize::destroy_2::<32, 32>(&raw mut (*this).ranges_to_split);
        Mutex::destroy(&raw mut (*this).lock);
    }
}

impl rt::Destroy for IndexGenerator {
    #[inline(always)]
    unsafe fn destroy(this: *mut IndexGenerator) { IndexGenerator::destroy(this) }
}

impl IndexGenerator {
    pub unsafe fn construct(this: *mut Self, mut size: usize) {
        Mutex::construct(&raw mut (*this).lock);
        (*this).first_use = size > 0;
        (*this).ranges_to_split = QueueUsize::new();
        if size == 0 {
            return;
        }
        let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).lock));
        QueueUsize::emplace::<i32, i32>(&raw mut (*this).ranges_to_split, &mut 0, &raw mut size);
    }

    pub unsafe fn get_next(this: *mut Self) -> optional<usize> {
        let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).lock));
        if (*this).first_use {
            (*this).first_use = false;
            return optional::<usize>::from_v_i32(0);
        }
        if QueueUsize::empty(&raw const (*this).ranges_to_split) {
            return optional::<usize>::from_nullopt_t_nullopt_t(NULLOPT);
        }
        // Split the oldest running range in 2 and return the middle index as
        // starting point.
        let mut range = *QueueUsize::front::<32>(&raw mut (*this).ranges_to_split);
        QueueUsize::pop_2::<32>(&raw mut (*this).ranges_to_split);
        let size = range.second.wrapping_sub(range.first);
        let mut mid = range.first.wrapping_add(size / 2);
        // Both sides of the range are added to |ranges_to_split| so they may be
        // further split if possible.
        if mid.wrapping_sub(range.first) > 1 {
            QueueUsize::emplace::<usize, *mut usize>(
                &raw mut (*this).ranges_to_split,
                &raw mut range.first,
                &raw mut mid,
            );
        }
        if range.second.wrapping_sub(mid) > 1 {
            QueueUsize::emplace::<usize, *mut usize>(
                &raw mut (*this).ranges_to_split,
                &raw mut mid,
                &raw mut range.second,
            );
        }
        optional::from_v(mid)
    }
}
