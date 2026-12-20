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
use crate::src::torque::copies::lib::__iterator::wrap_iter::{
    __wrap_iter_ExternMacro_ptr_ptr, op_eq___wrap_iter_ExternMacro_ptr_ptr_ref,
};
use crate::src::torque::copies::lib::__type_traits::invoke::{
    __Cr___invoke_Lambda_ref_ExternMacro_ptr_ref_Lambda_ref_ExternMacro_ptr_ref_88_ef558, __invoke___identity_ref_8643,
};
use crate::src::torque::rust_generator::NameOverloads_Lambda_1489;

#[inline]
pub unsafe fn __count_if_479b(
    mut __first: __wrap_iter_ExternMacro_ptr_ptr,
    __last: __wrap_iter_ExternMacro_ptr_ptr,
    __pred: *mut NameOverloads_Lambda_1489,
    __proj: __identity,
) -> isize {
    let mut counter: isize = 0;
    while !op_eq___wrap_iter_ExternMacro_ptr_ptr_ref(__first, __last) {
        if __Cr___invoke_Lambda_ref_ExternMacro_ptr_ref_Lambda_ref_ExternMacro_ptr_ref_88_ef558(
            __pred,
            *__invoke___identity_ref_8643(__proj, __first.op_deref()),
        ) {
            counter = counter.wrapping_add(1);
        }
        __wrap_iter_ExternMacro_ptr_ptr::op_inc(&raw mut __first);
    }
    counter
}

#[inline]
pub unsafe fn count_if_151f(
    __first: __wrap_iter_ExternMacro_ptr_ptr,
    __last: __wrap_iter_ExternMacro_ptr_ptr,
    mut __pred: NameOverloads_Lambda_1489,
) -> isize {
    let proj = rt::room!(__identity);
    __count_if_479b(__first, __last, &raw mut __pred, proj)
}
