// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__iterator/distance.h

use crate::src::compiler::node::Node;

#[inline]
pub unsafe fn __distance_const_Node_ptr_ptr_0(__first: *const *mut Node, __last: *const *mut Node) -> isize {
    rt::ptr_diff(__last, __first)
}

#[inline]
pub unsafe fn distance_const_Node_ptr_ptr(__first: *const *mut Node, __last: *const *mut Node) -> isize {
    __distance_const_Node_ptr_ptr_0(__first, __last)
}
