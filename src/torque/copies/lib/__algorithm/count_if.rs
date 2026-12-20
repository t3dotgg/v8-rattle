// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/count_if.h

use crate::lib::__functional::identity::__identity;
use crate::lib::__iterator::wrap_iter::{__Cr_op_eq_T_T_bc68b, __wrap_iter};
use crate::lib::__type_traits::invoke::__invoke___identity_ref;
use crate::src::torque::copies::lib::__type_traits::invoke::__Cr___invoke_Lambda_ref_ExternMacro_ptr_ref_Lambda_ref_ExternMacro_ptr_ref_88_ef558;
use crate::src::torque::declarable::ExternMacro;
use crate::src::torque::rust_generator::NameOverloads_Lambda_1489;

#[inline]
pub unsafe fn __count_if_479b(
    mut __first: __wrap_iter<*mut *const ExternMacro>,
    __last: __wrap_iter<*mut *const ExternMacro>,
    __pred: *mut NameOverloads_Lambda_1489,
    __proj: __identity,
) -> isize {
    let mut counter: isize = 0;
    while !__Cr_op_eq_T_T_bc68b::<*const ExternMacro>(__first, __last) {
        if __Cr___invoke_Lambda_ref_ExternMacro_ptr_ref_Lambda_ref_ExternMacro_ptr_ref_88_ef558(
            __pred,
            *__invoke___identity_ref::<*mut *const ExternMacro>(__proj, __first.op_deref()),
        ) {
            counter = counter.wrapping_add(1);
        }
        __wrap_iter::<*mut *const ExternMacro>::__Cr_op_inc_0be8d(&raw mut __first);
    }
    counter
}

#[inline]
pub unsafe fn count_if_151f(
    __first: __wrap_iter<*mut *const ExternMacro>,
    __last: __wrap_iter<*mut *const ExternMacro>,
    mut __pred: NameOverloads_Lambda_1489,
) -> isize {
    let proj = rt::room!(__identity);
    __count_if_479b(__first, __last, &raw mut __pred, proj)
}
