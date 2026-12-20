//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__utility/swap.h

use crate::include::v8_array_buffer::BackingStore;
use crate::include::v8_local_handle::LocalUnchecked_Object;
use crate::include::v8_metrics::Recorder_ContextId;
use crate::lib::__functional::operations::{less_i32, less_string};
use crate::test_::cctest::cctest::RegisterThreadedTest;
use crate::test_::cctest::copies::lib::__memory::unique_ptr::{unique_ptr_ApiTestFuzzer, unique_ptr_MockTraceObject};
use crate::test_::cctest::copies::src::handles::handles::DirectHandleUnchecked_FixedArray;
use crate::test_::cctest::test_api_array_buffer::{DummyAllocator, NullptrAllocator};
use crate::test_::cctest::test_api_stack_traces::{DynamicScriptCompiledEvent, PersistentScriptData};
use crate::test_::cctest::test_disasm_regex_helper::RegexParser_SymbolVectorElem;
use crate::test_::cctest::test_lockers::JoinableThread;

#[inline]
pub unsafe fn swap_DummyAllocator_ptr(__x: *mut *mut DummyAllocator, __y: *mut *mut DummyAllocator) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_DynamicScriptCompiledEvent_ptr(
    __x: *mut *mut DynamicScriptCompiledEvent,
    __y: *mut *mut DynamicScriptCompiledEvent,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_NullptrAllocator_ptr(__x: *mut *mut NullptrAllocator, __y: *mut *mut NullptrAllocator) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_PersistentScriptData_ptr(__x: *mut *mut PersistentScriptData, __y: *mut *mut PersistentScriptData) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_RegisterThreadedTest_ptr_ptr(
    __x: *mut *mut *const RegisterThreadedTest,
    __y: *mut *mut *const RegisterThreadedTest,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_less_i32(__x: *mut less_i32, __y: *mut less_i32) {
    let t = *__x;
    less_i32::__Cr_op_assign_less_i32_ref_49eb9(__x, *__y);
    less_i32::__Cr_op_assign_less_i32_ref_49eb9(__y, t);
}

#[inline]
pub unsafe fn swap_less_string(__x: *mut less_string, __y: *mut less_string) {
    let t = *__x;
    less_string::__Cr_op_assign_less_string_ref_d7e1e(__x, *__y);
    less_string::__Cr_op_assign_less_string_ref_d7e1e(__y, t);
}

#[inline]
pub unsafe fn swap_unique_ptr_MockTraceObject_ptr(
    __x: *mut *mut unique_ptr_MockTraceObject,
    __y: *mut *mut unique_ptr_MockTraceObject,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_unique_ptr_ApiTestFuzzer_ptr(
    __x: *mut *mut unique_ptr_ApiTestFuzzer,
    __y: *mut *mut unique_ptr_ApiTestFuzzer,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_BackingStore_ptr(__x: *mut *mut BackingStore, __y: *mut *mut BackingStore) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_a679(
    __x: *mut *mut DirectHandleUnchecked_FixedArray,
    __y: *mut *mut DirectHandleUnchecked_FixedArray,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_LocalUnchecked_Object_ptr(
    __x: *mut *mut LocalUnchecked_Object,
    __y: *mut *mut LocalUnchecked_Object,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_SymbolVectorElem_ptr(
    __x: *mut *mut RegexParser_SymbolVectorElem,
    __y: *mut *mut RegexParser_SymbolVectorElem,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_JoinableThread_ptr_ptr(__x: *mut *mut *mut JoinableThread, __y: *mut *mut *mut JoinableThread) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_ContextId_ptr(__x: *mut *mut Recorder_ContextId, __y: *mut *mut Recorder_ContextId) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}
