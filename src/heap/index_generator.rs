// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/index-generator.cc, src/heap/index-generator.h

use crate::lib::__optional::nullopt_t::nullopt;
use crate::lib::__optional::optional::__Cr_optional_15d95;
use crate::lib::queue::queue_pair_usize_usize;
use crate::src::base::platform::mutex::{LockGuard, Mutex};

impl IndexGenerator {
    pub unsafe fn ctor(this: *mut Self, mut size: usize) {
        Mutex::ctor(&raw mut (*this).lock_);
        (*this).first_use_ = size > 0;
        (*this).ranges_to_split_ = queue_pair_usize_usize::new();
        if size == 0 {
            return;
        }
        let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).lock_));
        queue_pair_usize_usize::emplace_i32_usize_ref(&raw mut (*this).ranges_to_split_, &mut 0, &raw mut size);
    }

    pub unsafe fn GetNext(this: *mut Self) -> __Cr_optional_15d95<usize> {
        let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).lock_));
        if (*this).first_use_ {
            (*this).first_use_ = false;
            return __Cr_optional_15d95::<usize>::new_i32_ref(0);
        }
        if queue_pair_usize_usize::__Cr_empty_const_db18b(&raw const (*this).ranges_to_split_) {
            return __Cr_optional_15d95::<usize>::__Cr_new_nullopt_t_17fdb(nullopt);
        }
        // Split the oldest running range in 2 and return the middle index as
        // starting point.
        let mut range = *queue_pair_usize_usize::__Cr_front_b235f::<32>(&raw mut (*this).ranges_to_split_);
        queue_pair_usize_usize::__Cr_pop_14023::<32>(&raw mut (*this).ranges_to_split_);
        let size = range.second.wrapping_sub(range.first);
        let mut mid = range.first.wrapping_add(size / 2);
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
        __Cr_optional_15d95::<usize>::__Cr_new_T_389_124fd(mid)
    }
}

/// A thread-safe data structure that generates heuristic starting points in a
/// range to process items in parallel.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct IndexGenerator {
    pub lock_: Mutex,
    pub first_use_: bool,
    /// Pending [start, end) ranges to split and hand out indices from.
    pub ranges_to_split_: queue_pair_usize_usize,
}

impl rt::Destroy for IndexGenerator {
    #[inline(always)]
    unsafe fn destroy(this: *mut IndexGenerator) { IndexGenerator::dtor(this) }
}

impl IndexGenerator {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        queue_pair_usize_usize::__Cr_dtor_c3927::<32, 32>(&raw mut (*this).ranges_to_split_);
        Mutex::dtor(&raw mut (*this).lock_);
    }
}
