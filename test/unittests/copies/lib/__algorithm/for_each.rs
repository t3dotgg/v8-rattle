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
use crate::lib::__iterator::wrap_iter::{__Cr_op_eq_T_T_bc68b, __wrap_iter};
use crate::lib::__type_traits::invoke::__invoke___identity_ref;
use crate::test_::unittests::copies::lib::__type_traits::invoke::__Cr___invoke_Lambda_ref_u32_ref_Lambda_ref_u32_ref_88_740b1;

#[inline]
pub unsafe fn __for_each_aef6(
    mut __first: __wrap_iter<*mut u32>,
    __last: __wrap_iter<*mut u32>,
    __func: *mut generate___wrap_iter_u32_ptr_Lambda_Lambda,
    __proj: *mut __identity,
) -> __wrap_iter<*mut u32> {
    while !__Cr_op_eq_T_T_bc68b::<u32>(__first, __last) {
        __Cr___invoke_Lambda_ref_u32_ref_Lambda_ref_u32_ref_88_740b1(
            __func,
            __invoke___identity_ref::<*mut u32>(*__proj, __first.op_deref()),
        );
        __wrap_iter::<*mut u32>::__Cr_op_inc_0be8d(&raw mut __first);
    }
    __first
}

#[inline]
pub unsafe fn for_each___wrap_iter_u32_ptr_Lambda(
    __first: __wrap_iter<*mut u32>,
    __last: __wrap_iter<*mut u32>,
    mut __f: generate___wrap_iter_u32_ptr_Lambda_Lambda,
) -> generate___wrap_iter_u32_ptr_Lambda_Lambda {
    let mut proj = rt::room!(__identity);
    __for_each_aef6(__first, __last, &raw mut __f, &raw mut proj);
    __f
}
