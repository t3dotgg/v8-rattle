// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__optional/swap.h

use crate::lib::__optional::optional::__Cr_optional_15d95;
use crate::src::torque::implementation_visitor::Binding;

#[inline]
pub unsafe fn swap<T: Copy>(
    __x: *mut __Cr_optional_15d95<*mut Binding<T>>,
    __y: *mut __Cr_optional_15d95<*mut Binding<T>>,
) {
    __Cr_optional_15d95::<*mut Binding<T>>::swap(__x, __y);
}
