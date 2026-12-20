// Copyright 2010 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/atomicops.h

use crate::lib::__atomic::atomic_ref::atomic_ref;
use crate::lib::__atomic::memory_order::memory_order_relaxed;

#[inline(always)]
pub unsafe fn Release_CompareAndSwap_i8(ptr: *mut i8, old_value: i8, new_value: i8) -> i8 {
    rt::atomic_compare_and_swap(ptr, old_value, new_value, rt::RELEASE, rt::RELAXED)
}

#[inline]
pub unsafe fn Relaxed_AtomicExchange_i32(ptr: *mut i32, new_value: i32) -> i32 {
    atomic_ref::<i32>::new_i32_ref(ptr).base.exchange(new_value, memory_order_relaxed)
}

#[inline]
pub unsafe fn Relaxed_AtomicExchange_isize(ptr: *mut isize, new_value: isize) -> isize {
    atomic_ref::<isize>::new_isize_ref(ptr).base.exchange_isize(new_value, memory_order_relaxed)
}
