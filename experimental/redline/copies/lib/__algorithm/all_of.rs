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
use crate::lib::__functional::identity::__identity;
use crate::lib::__iterator::wrap_iter::__wrap_iter_const_i8_ptr;

#[inline]
pub unsafe fn __all_of_4965(
    __first: __wrap_iter_const_i8_ptr,
    __last: __wrap_iter_const_i8_ptr,
    __pred: *mut IsIndexName_Lambda,
    __proj: *mut __identity,
) -> bool {
    let mut negated_pred = __all_of_4965_Lambda { __pred };
    !__any_of_fa85(__first, __last, &raw mut negated_pred, __proj)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __all_of_4965_Lambda {
    pub __pred: *mut IsIndexName_Lambda,
}

impl __all_of_4965_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, __arg: i8) -> bool {
        !__Cr___invoke_Lambda_ref_i8_ref_Lambda_ref_i8_ref_88_521a6((*this).__pred, __arg)
    }
}

#[inline]
pub unsafe fn all_of___wrap_iter_const_i8_ptr_Lambda(
    __first: __wrap_iter_const_i8_ptr,
    __last: __wrap_iter_const_i8_ptr,
    mut __pred: IsIndexName_Lambda,
) -> bool {
    let mut proj = rt::room!(__identity);
    __all_of_4965(__first, __last, &raw mut __pred, &raw mut proj)
}
