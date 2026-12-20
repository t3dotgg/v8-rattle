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
use crate::lib::__iterator::wrap_iter::{__wrap_iter_const_i8_ptr, op_eq___wrap_iter_const_i8_ptr_ref};
use crate::lib::__memory::valid_range::__assume_valid_range_750e;
use crate::lib::__type_traits::invoke::{
    __Cr___invoke_Lambda_ref_i8_ref_Lambda_ref_i8_ref_88_35787,
    __Cr___invoke___identity_ref_i8_ref___identity_ref_i8_ref_88_11bf2,
};

#[inline]
pub unsafe fn __find_if_20f0(
    mut __first: __wrap_iter_const_i8_ptr,
    mut __last: __wrap_iter_const_i8_ptr,
    __pred: *mut __all_of_b2a9_Lambda,
    __proj: *mut __identity,
) -> __wrap_iter_const_i8_ptr {
    __assume_valid_range_750e(&raw mut __first, &raw mut __last);
    while !op_eq___wrap_iter_const_i8_ptr_ref(__first, __last) {
        if __Cr___invoke_Lambda_ref_i8_ref_Lambda_ref_i8_ref_88_35787(
            __pred,
            *__Cr___invoke___identity_ref_i8_ref___identity_ref_i8_ref_88_11bf2(
                *__proj,
                __first.__Cr_op_deref_const_ec9da(),
            ),
        ) {
            break;
        }
        __wrap_iter_const_i8_ptr::__Cr_op_inc_3af31(&raw mut __first);
    }
    __first
}
