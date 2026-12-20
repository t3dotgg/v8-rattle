// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/all_of.h

use crate::experimental::redline::copies::lib::__algorithm::any_of::__any_of_fa85;
use crate::experimental::redline::copies::lib::__type_traits::invoke::__Cr___invoke_Lambda_ref_i8_ref_Lambda_ref_i8_ref_88_521a6;
use crate::experimental::redline::generators::members::IsIndexName_Lambda;
use crate::lib::__algorithm::all_of::__all_of_4965_Lambda;
use crate::lib::__functional::identity::__identity;
use crate::lib::__iterator::wrap_iter::__wrap_iter;

#[inline]
pub unsafe fn __all_of_4965(
    __first: __wrap_iter<*const i8>,
    __last: __wrap_iter<*const i8>,
    __pred: *mut IsIndexName_Lambda,
    __proj: __identity,
) -> bool {
    let mut negated_pred = __all_of_4965_Lambda { __pred, _of: std::marker::PhantomData };
    !__any_of_fa85(__first, __last, &raw mut negated_pred, __proj)
}

impl __all_of_4965_Lambda {
    #[inline]
    pub unsafe fn __Cr_call_i8_ref_const_90f59(this: *const Self, __arg: i8) -> bool {
        !__Cr___invoke_Lambda_ref_i8_ref_Lambda_ref_i8_ref_88_521a6((*this).__pred, __arg)
    }
}

#[inline]
pub unsafe fn all_of___wrap_iter_const_i8_ptr_Lambda(
    __first: __wrap_iter<*const i8>,
    __last: __wrap_iter<*const i8>,
    mut __pred: IsIndexName_Lambda,
) -> bool {
    let proj = rt::room!(__identity);
    __all_of_4965(__first, __last, &raw mut __pred, proj)
}
