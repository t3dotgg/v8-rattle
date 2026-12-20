// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/index-generator.cc, src/heap/index-generator.h

use crate::lib::__optional::nullopt_t::nullopt;
use crate::lib::__optional::optional::optional_usize;
use crate::src::base::platform::mutex::{Mutex, MutexGuard};
use crate::src::copies::lib::queue::queue_pair_usize_usize;

impl IndexGenerator {
    pub unsafe fn ctor(this: *mut Self, mut size: usize) {
        Mutex::ctor(&raw mut (*this).lock_);
        (*this).first_use_ = size > 0;
        (*this).ranges_to_split_ = queue_pair_usize_usize::new();
        if size == 0 {
            return;
        }
        let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).lock_));
        queue_pair_usize_usize::emplace_i32_usize_ref(&raw mut (*this).ranges_to_split_, &mut 0, &raw mut size);
    }

    pub unsafe fn GetNext(this: *mut Self) -> optional_usize {
        let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).lock_));
        if (*this).first_use_ {
            (*this).first_use_ = false;
            return optional_usize::new_i32_0(0);
        }
        if queue_pair_usize_usize::empty(&raw const (*this).ranges_to_split_) {
            return optional_usize::__Cr_new_nullopt_t_5a8fc(nullopt);
        }
        // Split the oldest running range in 2 and return the middle index as
        // starting point.
        let mut range = *queue_pair_usize_usize::front(&raw mut (*this).ranges_to_split_);
        queue_pair_usize_usize::pop(&raw mut (*this).ranges_to_split_);
        let size: usize = range.second.wrapping_sub(range.first);
        let mut mid: usize = range.first.wrapping_add(size / 2);
        // Both sides of the range are added to |ranges_to_split_| so they may be
        // further split if possible.
        if mid.wrapping_sub(range.first) > 1 {
            queue_pair_usize_usize::emplace_usize_ref_usize_ref(
                &raw mut (*this).ranges_to_split_,
                &raw mut range.first,
                &raw mut mid,
            );
        }
        if range.second.wrapping_sub(mid) > 1 {
            queue_pair_usize_usize::emplace_usize_ref_usize_ref(
                &raw mut (*this).ranges_to_split_,
                &raw mut mid,
                &raw mut range.second,
            );
        }
        optional_usize::__Cr_new_usize_0_usize_ref_389_5c79b(mid)
    }
}

// A thread-safe data structure that generates heuristic starting points in a
// range to process items in parallel.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct IndexGenerator {
    pub lock_: Mutex,
    pub first_use_: bool,
    // Pending [start, end) ranges to split and hand out indices from.
    pub ranges_to_split_: queue_pair_usize_usize,
}

impl rt::Destroy for IndexGenerator {
    #[inline(always)]
    unsafe fn destroy(this: *mut IndexGenerator) { IndexGenerator::dtor(this) }
}

impl IndexGenerator {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        queue_pair_usize_usize::dtor(&raw mut (*this).ranges_to_split_);
        Mutex::dtor(&raw mut (*this).lock_);
    }
}
