// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/find.h

use crate::lib::__functional::identity::__identity;
use crate::src::copies::lib::__algorithm::unwrap_iter::{__rewrap_iter_i8_ptr_i8_ptr_65e7, __unwrap_iter_i8_ptr_c87f};
use crate::test_::shared::copies::lib::__string::constexpr_c_functions::__constexpr_memchr_i8_i8;

// trivially equality comparable implementations
#[inline]
pub unsafe fn __find_i8_i8___identity_0(__first: *mut i8, __last: *mut i8, __value: i8, p4: __identity) -> *mut i8 {
    let ret_ = __constexpr_memchr_i8_i8(__first, __value, rt::ptr_diff(__last, __first) as usize);
    if !ret_.is_null() {
        return ret_;
    }
    __last
}

// public API
#[inline]
pub unsafe fn find_i8_ptr_i8(__first: *mut i8, __last: *mut i8, __value: i8) -> *mut i8 {
    let proj = rt::room!(__identity);
    __rewrap_iter_i8_ptr_i8_ptr_65e7(
        __first,
        __find_i8_i8___identity_0(__unwrap_iter_i8_ptr_c87f(__first), __unwrap_iter_i8_ptr_c87f(__last), __value, proj),
    )
}
