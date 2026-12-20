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

use crate::src::torque::copies::lib::__optional::optional::{
    optional_Binding_LocalLabel_ptr, optional_Binding_LocalValue_ptr,
};

#[inline]
pub unsafe fn swap_Binding_LocalLabel_ptr_0(
    __x: *mut optional_Binding_LocalLabel_ptr,
    __y: *mut optional_Binding_LocalLabel_ptr,
) {
    optional_Binding_LocalLabel_ptr::swap(__x, __y);
}

#[inline]
pub unsafe fn swap_Binding_LocalValue_ptr_0(
    __x: *mut optional_Binding_LocalValue_ptr,
    __y: *mut optional_Binding_LocalValue_ptr,
) {
    optional_Binding_LocalValue_ptr::swap(__x, __y);
}
