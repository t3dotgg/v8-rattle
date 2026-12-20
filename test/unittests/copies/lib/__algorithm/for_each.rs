// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/for_each.h

use crate::lib::__algorithm::generate::generate___wrap_iter_u32_ptr_Lambda_Lambda;
use crate::lib::__functional::identity::__identity;
use crate::src::copies::lib::__iterator::wrap_iter::{__wrap_iter_u32_ptr, op_eq___wrap_iter_u32_ptr_ref};
use crate::src::copies::lib::__type_traits::invoke::__Cr___invoke___identity_ref_u32_ref___identity_ref_u32_ref_88_5c1ac;
use crate::test_::unittests::copies::lib::__type_traits::invoke::__Cr___invoke_Lambda_ref_u32_ref_Lambda_ref_u32_ref_88_740b1;

#[inline]
pub unsafe fn __for_each_aef6(
    mut __first: __wrap_iter_u32_ptr,
    __last: __wrap_iter_u32_ptr,
    __func: *mut generate___wrap_iter_u32_ptr_Lambda_Lambda,
    __proj: *mut __identity,
) -> __wrap_iter_u32_ptr {
    while !op_eq___wrap_iter_u32_ptr_ref(__first, __last) {
        __Cr___invoke_Lambda_ref_u32_ref_Lambda_ref_u32_ref_88_740b1(
            __func,
            __Cr___invoke___identity_ref_u32_ref___identity_ref_u32_ref_88_5c1ac(*__proj, __first.op_deref()),
        );
        __wrap_iter_u32_ptr::op_inc(&raw mut __first);
    }
    __first
}

#[inline]
pub unsafe fn for_each___wrap_iter_u32_ptr_Lambda(
    __first: __wrap_iter_u32_ptr,
    __last: __wrap_iter_u32_ptr,
    mut __f: generate___wrap_iter_u32_ptr_Lambda_Lambda,
) -> generate___wrap_iter_u32_ptr_Lambda_Lambda {
    let mut proj = rt::room!(__identity);
    __for_each_aef6(__first, __last, &raw mut __f, &raw mut proj);
    __f
}
