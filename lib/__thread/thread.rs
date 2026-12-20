// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__thread/thread.h

use crate::imports::{__Cr_dtor_c8e9a, terminate};
use crate::lib::__thread::support::pthread::{__libcpp_thread_isnull, __libcpp_tls_set};
use crate::lib::__utility::exchange::__Cr___exchange_T_T_32_b3635;
use crate::opaque::__thread_struct_imp;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __thread_struct {
    pub __p_: *mut __thread_struct_imp,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __thread_specific_ptr___thread_struct {
    pub __key_: u32,
}

impl __thread_specific_ptr___thread_struct {
    pub unsafe fn set_pointer(this: *mut Self, __p: *mut __thread_struct) {
        __libcpp_tls_set((*this).__key_, __p as *mut rt::c_void);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct thread {
    pub __t_: usize,
}

impl rt::Destroy for thread {
    #[inline(always)]
    unsafe fn destroy(this: *mut thread) { __Cr_dtor_c8e9a(this) }
}

impl thread {
    #[inline]
    pub unsafe fn new() -> Self { Self { __t_: 0 } }

    #[inline]
    pub unsafe fn new_thread_ref(__t: *mut Self) -> Self {
        Self { __t_: __Cr___exchange_T_T_32_b3635::<usize>(&raw mut (*__t).__t_, 0) }
    }

    #[inline]
    pub unsafe fn op_assign(this: *mut Self, __t: *mut Self) -> *mut Self {
        if !__libcpp_thread_isnull(&raw const (*this).__t_) {
            terminate();
        }
        (*this).__t_ = __Cr___exchange_T_T_32_b3635::<usize>(&raw mut (*__t).__t_, 0);
        this
    }

    #[inline]
    pub unsafe fn joinable(this: *const Self) -> bool { !__libcpp_thread_isnull(&raw const (*this).__t_) }
}
