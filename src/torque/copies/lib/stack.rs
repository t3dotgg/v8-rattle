// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/stack

use crate::lib::deque::__Cr_deque_04573;
use crate::lib::stack::stack_string;
use crate::lib::string::basic_string;

impl rt::Destroy for stack_string {
    #[inline(always)]
    unsafe fn destroy(this: *mut stack_string) { stack_string::__Cr_dtor_b1999(this) }
}

impl stack_string {
    #[inline]
    pub unsafe fn __Cr_dtor_b1999(this: *mut Self) {
        __Cr_deque_04573::<basic_string<i8>>::__Cr_dtor_4743a(&raw mut (*this).c);
    }

    #[inline]
    pub unsafe fn __Cr_top_e26cd(this: *mut Self) -> *mut basic_string<i8> {
        __Cr_deque_04573::<basic_string<i8>>::__Cr_back_1598a(&raw mut (*this).c)
    }

    #[inline]
    pub unsafe fn push_string_ref(this: *mut Self, __v: *mut basic_string<i8>) {
        __Cr_deque_04573::<basic_string<i8>>::__Cr_push_back_string_ref_e2408(&raw mut (*this).c, __v);
    }

    #[inline]
    pub unsafe fn __Cr_pop_a2c83(this: *mut Self) {
        __Cr_deque_04573::<basic_string<i8>>::__Cr_pop_back_5fee4(&raw mut (*this).c);
    }
}
