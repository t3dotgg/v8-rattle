// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/none_of.h

use crate::experimental::redline::copies::lib::__algorithm::any_of::{
    __any_of_1dce, __any_of_4052, __any_of_54e7, __any_of_b625, __any_of_ddcf,
};
use crate::experimental::redline::copies::lib::__iterator::wrap_iter::{
    __wrap_iter_KnownKey_ptr, __wrap_iter_const_ParamSpec_ptr, __wrap_iter_const_PrivateName_ptr,
};
use crate::experimental::redline::engine::amplifier::FlagsStrategy_Read_Lambda;
use crate::experimental::redline::generators::members::{
    FreePrivateName_4_Lambda, FreePrivateName_6_Lambda, RecordClassKeys_Lambda, ScopedPrivateNames_ctor_Lambda,
};
use crate::lib::__functional::identity::__identity;

#[inline]
pub unsafe fn none_of_82ff(
    __first: __wrap_iter_const_ParamSpec_ptr,
    __last: __wrap_iter_const_ParamSpec_ptr,
    mut __pred: FlagsStrategy_Read_Lambda,
) -> bool {
    let mut proj = rt::room!(__identity);
    !__any_of_b625(__first, __last, &raw mut __pred, &raw mut proj)
}

#[inline]
pub unsafe fn none_of_10ac(
    __first: __wrap_iter_const_PrivateName_ptr,
    __last: __wrap_iter_const_PrivateName_ptr,
    mut __pred: FreePrivateName_6_Lambda,
) -> bool {
    let mut proj = rt::room!(__identity);
    !__any_of_1dce(__first, __last, &raw mut __pred, &raw mut proj)
}

#[inline]
pub unsafe fn none_of_87a1(
    __first: __wrap_iter_const_PrivateName_ptr,
    __last: __wrap_iter_const_PrivateName_ptr,
    mut __pred: FreePrivateName_4_Lambda,
) -> bool {
    let mut proj = rt::room!(__identity);
    !__any_of_ddcf(__first, __last, &raw mut __pred, &raw mut proj)
}

#[inline]
pub unsafe fn none_of_563e(
    __first: __wrap_iter_const_PrivateName_ptr,
    __last: __wrap_iter_const_PrivateName_ptr,
    mut __pred: ScopedPrivateNames_ctor_Lambda,
) -> bool {
    let mut proj = rt::room!(__identity);
    !__any_of_4052(__first, __last, &raw mut __pred, &raw mut proj)
}

#[inline]
pub unsafe fn none_of___wrap_iter_KnownKey_ptr_Lambda(
    __first: __wrap_iter_KnownKey_ptr,
    __last: __wrap_iter_KnownKey_ptr,
    mut __pred: RecordClassKeys_Lambda,
) -> bool {
    let mut proj = rt::room!(__identity);
    !__any_of_54e7(__first, __last, &raw mut __pred, &raw mut proj)
}
