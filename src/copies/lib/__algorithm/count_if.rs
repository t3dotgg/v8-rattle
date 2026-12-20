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

use crate::include::v8_local_handle::MaybeLocal;
use crate::include::v8_value::Value;
use crate::lib::__functional::identity::__identity;
use crate::lib::__iterator::wrap_iter::{__Cr_op_eq_T_T_bc68b, __wrap_iter};
use crate::lib::__type_traits::invoke::__invoke___identity_ref;
use crate::src::copies::lib::__type_traits::invoke::__invoke_Lambda_ref_MaybeLocal_Value_ref;
use crate::src::objects::templates::DictionaryTemplateInfo_NewInstance_Lambda;

#[inline]
pub unsafe fn __count_if_ec85(
    mut __first: __wrap_iter<*mut MaybeLocal<Value>>,
    __last: __wrap_iter<*mut MaybeLocal<Value>>,
    __pred: *mut DictionaryTemplateInfo_NewInstance_Lambda,
    __proj: __identity,
) -> isize {
    let mut counter: isize = 0;
    while !__Cr_op_eq_T_T_bc68b::<MaybeLocal<Value>>(__first, __last) {
        if __invoke_Lambda_ref_MaybeLocal_Value_ref(
            __pred,
            *__invoke___identity_ref::<*mut MaybeLocal<Value>>(__proj, __first.op_deref()),
        ) {
            counter = counter.wrapping_add(1);
        }
        __wrap_iter::<*mut MaybeLocal<Value>>::__Cr_op_inc_0be8d(&raw mut __first);
    }
    counter
}

#[inline]
pub unsafe fn count_if_0785(
    __first: __wrap_iter<*mut MaybeLocal<Value>>,
    __last: __wrap_iter<*mut MaybeLocal<Value>>,
    mut __pred: DictionaryTemplateInfo_NewInstance_Lambda,
) -> isize {
    let proj = rt::room!(__identity);
    __count_if_ec85(__first, __last, &raw mut __pred, proj)
}
