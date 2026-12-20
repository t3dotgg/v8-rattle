// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/in_out_result.h

use crate::include::v8_debug::StackTrace_ScriptIdAndContext;
use crate::include::v8_profiler::AllocationProfile_Node;
use crate::src::copies::lib::__iterator::wrap_iter::__Cr___wrap_iter_Node_ptr_ptr_5c006;
use crate::src::profiler::profile_generator::CodeEntry;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_08fa {
    pub __in_: *const StackTrace_ScriptIdAndContext,
    pub __out_: *mut StackTrace_ScriptIdAndContext,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_95b0 {
    pub __in_: __Cr___wrap_iter_Node_ptr_ptr_5c006,
    pub __out_: *mut *mut AllocationProfile_Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_const_Node_ptr_ptr_Node_ptr_ptr {
    pub __in_: *const *mut AllocationProfile_Node,
    pub __out_: *mut *mut AllocationProfile_Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_41ae {
    pub __in_: *mut *mut CodeEntry,
    pub __out_: *mut *mut CodeEntry,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_7a83 {
    pub __in_: *const *mut CodeEntry,
    pub __out_: *mut *mut CodeEntry,
}
