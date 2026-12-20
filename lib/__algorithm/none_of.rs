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

use crate::experimental::redline::copies::lib::__algorithm::any_of::{__any_of_4052, __any_of_54e7, __any_of_b625};
use crate::experimental::redline::core_::builder::{KnownKey, PrivateName};
use crate::experimental::redline::core_::selection::ParamSpec;
use crate::experimental::redline::engine::amplifier::FlagsStrategy_Read_Lambda;
use crate::experimental::redline::generators::members::{
    FreePrivateName_Lambda, RecordClassKeys_Lambda, ScopedPrivateNames_ctor_Lambda,
};
use crate::lib::__algorithm::any_of::__any_of___wrap_iter_const_PrivateName_ptr;
use crate::lib::__functional::identity::__identity;
use crate::lib::__iterator::wrap_iter::__wrap_iter;

#[inline]
pub unsafe fn none_of_82ff(
    __first: __wrap_iter<*const ParamSpec>,
    __last: __wrap_iter<*const ParamSpec>,
    mut __pred: FlagsStrategy_Read_Lambda,
) -> bool {
    let proj = rt::room!(__identity);
    !__any_of_b625(__first, __last, &raw mut __pred, proj)
}

#[inline]
pub unsafe fn none_of<const N: usize>(
    __first: __wrap_iter<*const PrivateName>,
    __last: __wrap_iter<*const PrivateName>,
    mut __pred: FreePrivateName_Lambda<N>,
) -> bool {
    let proj = rt::room!(__identity);
    !__any_of___wrap_iter_const_PrivateName_ptr::<N>(__first, __last, &raw mut __pred, proj)
}

#[inline]
pub unsafe fn none_of_563e(
    __first: __wrap_iter<*const PrivateName>,
    __last: __wrap_iter<*const PrivateName>,
    mut __pred: ScopedPrivateNames_ctor_Lambda,
) -> bool {
    let proj = rt::room!(__identity);
    !__any_of_4052(__first, __last, &raw mut __pred, proj)
}

#[inline]
pub unsafe fn none_of___wrap_iter_KnownKey_ptr_Lambda(
    __first: __wrap_iter<*mut KnownKey>,
    __last: __wrap_iter<*mut KnownKey>,
    mut __pred: RecordClassKeys_Lambda,
) -> bool {
    let proj = rt::room!(__identity);
    !__any_of_54e7(__first, __last, &raw mut __pred, proj)
}
