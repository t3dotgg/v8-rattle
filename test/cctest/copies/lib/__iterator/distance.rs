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

use crate::include::v8_debug::StackTrace_ScriptIdAndContext;
use crate::src::copies::lib::__iterator::wrap_iter::__Cr___wrap_iter_Node_ptr_ptr_5c006;
use crate::src::profiler::profile_generator::{CodeEntry, CodeEntryAndPosition};
use crate::test_::cctest::copies::lib::__iterator::wrap_iter::op_sub_Node_ptr_ptr;

#[inline]
pub unsafe fn __distance_const_ScriptIdAndContext_ptr_0(
    __first: *const StackTrace_ScriptIdAndContext,
    __last: *const StackTrace_ScriptIdAndContext,
) -> isize {
    rt::ptr_diff(__last, __first)
}

#[inline]
pub unsafe fn __distance_const_CodeEntryAndPosition_ptr_0(
    __first: *const CodeEntryAndPosition,
    __last: *const CodeEntryAndPosition,
) -> isize {
    rt::ptr_diff(__last, __first)
}

#[inline]
pub unsafe fn __distance___wrap_iter_Node_ptr_ptr_0(
    __first: __Cr___wrap_iter_Node_ptr_ptr_5c006,
    __last: __Cr___wrap_iter_Node_ptr_ptr_5c006,
) -> isize {
    op_sub_Node_ptr_ptr(__last, __first)
}

#[inline]
pub unsafe fn __distance_CodeEntry_ptr_ptr_0(__first: *mut *mut CodeEntry, __last: *mut *mut CodeEntry) -> isize {
    rt::ptr_diff(__last, __first)
}

#[inline]
pub unsafe fn distance_const_ScriptIdAndContext_ptr(
    __first: *const StackTrace_ScriptIdAndContext,
    __last: *const StackTrace_ScriptIdAndContext,
) -> isize {
    __distance_const_ScriptIdAndContext_ptr_0(__first, __last)
}

#[inline]
pub unsafe fn distance_const_CodeEntryAndPosition_ptr(
    __first: *const CodeEntryAndPosition,
    __last: *const CodeEntryAndPosition,
) -> isize {
    __distance_const_CodeEntryAndPosition_ptr_0(__first, __last)
}

#[inline]
pub unsafe fn distance___wrap_iter_Node_ptr_ptr(
    __first: __Cr___wrap_iter_Node_ptr_ptr_5c006,
    __last: __Cr___wrap_iter_Node_ptr_ptr_5c006,
) -> isize {
    __distance___wrap_iter_Node_ptr_ptr_0(__first, __last)
}

#[inline]
pub unsafe fn distance_CodeEntry_ptr_ptr(__first: *mut *mut CodeEntry, __last: *mut *mut CodeEntry) -> isize {
    __distance_CodeEntry_ptr_ptr_0(__first, __last)
}
