// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/find_if.h

use crate::lib::__algorithm::all_of::__all_of_b2a9_Lambda;
use crate::lib::__functional::identity::__identity;
use crate::lib::__iterator::wrap_iter::{__Cr_op_eq_T_T_1f82b, __wrap_iter};
use crate::lib::__memory::valid_range::__Cr___assume_valid_range_T_T_56_eac0f;
use crate::lib::__type_traits::invoke::{
    __Cr___invoke_Lambda_ref_i8_ref_Lambda_ref_i8_ref_88_35787, __invoke___identity_ref,
};

#[inline]
pub unsafe fn __find_if_20f0(
    mut __first: __wrap_iter<*const i8>,
    mut __last: __wrap_iter<*const i8>,
    __pred: *mut __all_of_b2a9_Lambda,
    __proj: __identity,
) -> __wrap_iter<*const i8> {
    __Cr___assume_valid_range_T_T_56_eac0f::<*const i8>(&raw mut __first, &raw mut __last);
    while !__Cr_op_eq_T_T_1f82b::<i8>(__first, __last) {
        if __Cr___invoke_Lambda_ref_i8_ref_Lambda_ref_i8_ref_88_35787(
            __pred,
            *__invoke___identity_ref::<*const i8>(__proj, __first.op_deref()),
        ) {
            break;
        }
        __wrap_iter::<*const i8>::__Cr_op_inc_9f5ff(&raw mut __first);
    }
    __first
}
