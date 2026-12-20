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

use crate::include::v8_inspector::V8URLBreakpoint;
use crate::include::v8_persistent_handle::Global_Context;
use crate::lib::__iterator::wrap_iter::__wrap_iter_string_ptr;
use crate::lib::string::string;
use crate::test_::common::copies::lib::__iterator::insert_iterator::{
    insert_iterator_unordered_set_string, insert_iterator_vector_string,
};
use crate::test_::common::copies::lib::__iterator::reverse_iterator::{
    reverse_iterator_TestInfo_ptr_ptr, reverse_iterator___wrap_iter_TestInfo_ptr_ptr,
};
use crate::test_::common::copies::lib::__iterator::wrap_iter::__wrap_iter_TestInfo_ptr_ptr;
use crate::test_::common::copies::lib::variant::variant_WasmValue_PrintSymbol;
use crate::test_::inspector::task_runner::TaskRunner;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{TestEventListener, TestInfo, TestSuite};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::EditType;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_i8_ptr_ptr_i8_ptr_ptr {
    pub __in_: *mut *mut i8,
    pub __out_: *mut *mut i8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_28f4 {
    pub __in_: *const variant_WasmValue_PrintSymbol,
    pub __out_: *mut variant_WasmValue_PrintSymbol,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_const_EditType_ptr_EditType_ptr {
    pub __in_: *const EditType,
    pub __out_: *mut EditType,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_0114 {
    pub __in_: *const V8URLBreakpoint,
    pub __out_: *mut V8URLBreakpoint,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_dfa4 {
    pub __in_: __wrap_iter_string_ptr,
    pub __out_: insert_iterator_unordered_set_string,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_a81d {
    pub __in_: __wrap_iter_string_ptr,
    pub __out_: insert_iterator_vector_string,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_8069 {
    pub __in_: __wrap_iter_TestInfo_ptr_ptr,
    pub __out_: __wrap_iter_TestInfo_ptr_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_8f90 {
    pub __in_: reverse_iterator_TestInfo_ptr_ptr,
    pub __out_: reverse_iterator___wrap_iter_TestInfo_ptr_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_string_ptr_0f4e {
    pub __in_: *mut string,
    pub __out_: insert_iterator_unordered_set_string,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_string_ptr_19fd {
    pub __in_: *mut string,
    pub __out_: insert_iterator_vector_string,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_5851 {
    pub __in_: *mut *mut TestEventListener,
    pub __out_: *mut *mut TestEventListener,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_TestInfo_ptr_ptr_37c9 {
    pub __in_: *mut *mut TestInfo,
    pub __out_: __wrap_iter_TestInfo_ptr_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_TestInfo_ptr_ptr_66f3 {
    pub __in_: *mut *mut TestInfo,
    pub __out_: *mut *mut TestInfo,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_30ef {
    pub __in_: *mut *mut TestSuite,
    pub __out_: *mut *mut TestSuite,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_5461 {
    pub __in_: *mut Global_Context,
    pub __out_: *mut Global_Context,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_a607 {
    pub __in_: *mut *mut TaskRunner,
    pub __out_: *mut *mut TaskRunner,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_0ac0 {
    pub __in_: *const *mut TaskRunner,
    pub __out_: *mut *mut TaskRunner,
}
