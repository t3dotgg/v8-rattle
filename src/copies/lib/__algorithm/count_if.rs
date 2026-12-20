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
use crate::src::copies::lib::__iterator::wrap_iter::{
    __wrap_iter_MaybeLocal_Value_ptr, op_eq___wrap_iter_MaybeLocal_Value_ptr_ref,
};
use crate::src::copies::lib::__type_traits::invoke::{
    __invoke_Lambda_ref_MaybeLocal_Value_ref, __invoke___identity_ref_a2c2,
};
use crate::src::objects::templates::DictionaryTemplateInfo_NewInstance_Lambda;

#[inline]
pub unsafe fn __count_if_ec85(
    mut __first: __wrap_iter_MaybeLocal_Value_ptr,
    __last: __wrap_iter_MaybeLocal_Value_ptr,
    __pred: *mut DictionaryTemplateInfo_NewInstance_Lambda,
    __proj: __identity,
) -> isize {
    let mut counter: isize = 0;
    while !op_eq___wrap_iter_MaybeLocal_Value_ptr_ref(__first, __last) {
        if __invoke_Lambda_ref_MaybeLocal_Value_ref(__pred, *__invoke___identity_ref_a2c2(__proj, __first.op_deref())) {
            counter = counter.wrapping_add(1);
        }
        __wrap_iter_MaybeLocal_Value_ptr::op_inc(&raw mut __first);
    }
    counter
}

#[inline]
pub unsafe fn count_if_0785(
    __first: __wrap_iter_MaybeLocal_Value_ptr,
    __last: __wrap_iter_MaybeLocal_Value_ptr,
    mut __pred: DictionaryTemplateInfo_NewInstance_Lambda,
) -> isize {
    let proj = rt::room!(__identity);
    __count_if_ec85(__first, __last, &raw mut __pred, proj)
}
