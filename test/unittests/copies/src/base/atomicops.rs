// Copyright 2010 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/atomicops.h

use crate::lib::atomic::{MEMORY_ORDER_RELAXED, atomic_ref};

#[inline(always)]
pub unsafe fn release_compare_and_swap(ptr: *mut i8, old_value: i8, new_value: i8) -> i8 {
    rt::atomic_compare_and_swap(ptr, old_value, new_value, rt::RELEASE, rt::RELAXED)
}

#[inline]
pub unsafe fn relaxed_atomic_exchange_i32(ptr: *mut i32, new_value: i32) -> i32 {
    atomic_ref::<i32>::new::<4>(ptr).base.exchange(new_value, MEMORY_ORDER_RELAXED)
}

#[inline]
pub unsafe fn relaxed_atomic_exchange_isize(ptr: *mut isize, new_value: isize) -> isize {
    atomic_ref::<isize>::new::<8>(ptr).base.exchange(new_value, MEMORY_ORDER_RELAXED)
}
