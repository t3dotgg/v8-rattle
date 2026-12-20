// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__thread/support/pthread.h

use crate::imports::{pthread_setspecific, sched_yield};

#[inline]
pub unsafe fn __libcpp_thread_get_id(__t: *const usize) -> usize { *__t }

#[inline]
pub unsafe fn __libcpp_thread_isnull(__t: *const usize) -> bool { __libcpp_thread_get_id(__t) == 0 }

#[inline]
pub unsafe fn __libcpp_thread_create(
    __t: *mut usize,
    __func: Option<unsafe fn(*mut rt::c_void) -> *mut rt::c_void>,
    __arg: *mut rt::c_void,
) -> i32 {
    rt::pthread_create(__t, std::ptr::null::<rt::c_void>(), __func, __arg)
}

#[inline]
pub unsafe fn __libcpp_thread_yield() { sched_yield(); }

#[inline]
pub unsafe fn __libcpp_tls_set(__key: u32, __p: *mut rt::c_void) -> i32 { pthread_setspecific(__key, __p) }
