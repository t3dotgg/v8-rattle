//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__utility/swap.h

use crate::include::v8_inspector::{V8InspectorSession, V8URLBreakpoint};
use crate::include::v8_persistent_handle::Global_Context;
use crate::lib::__filesystem::path::path;
use crate::test_::common::copies::lib::__memory::shared_ptr::shared_ptr_ExpectationBase;
use crate::test_::common::copies::lib::__memory::unique_ptr::{default_delete_string, unique_ptr_SetupGlobalTask};
use crate::test_::common::copies::lib::__utility::pair::pair_WasmValue_WasmValue;
use crate::test_::common::copies::lib::variant::{variant_WasmValue_PrintSymbol, variant_i32_string};
use crate::test_::inspector::frontend_channel::FrontendChannelImpl;
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_cardinalities::CardinalityInterface;
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_spec_builders::ExpectationBase;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Environment, TestEventListener, TestInfo, TestProperty, TestSuite,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResult;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::EditType;
use crate::third_party::googletest::src::googletest::src::gtest_internal::TraceInfo;
use crate::tools::wasm::module_inspector::InstructionStatistics_Entry;

#[inline]
pub unsafe fn swap_const_CardinalityInterface_ptr(
    __x: *mut *const CardinalityInterface,
    __y: *mut *const CardinalityInterface,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn __Cr_swap_ExpectationBase_ptr_ptr_ExpectationBase_ptr_ptr_ref_ExpectationBase_ptr_a7227(
    __x: *mut *mut *const ExpectationBase,
    __y: *mut *mut *const ExpectationBase,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_default_delete_string(__x: *mut default_delete_string, __y: *mut default_delete_string) {}

#[inline]
pub unsafe fn swap_path_ptr(__x: *mut *mut path, __y: *mut *mut path) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_pair_WasmValue_WasmValue_ptr(
    __x: *mut *mut pair_WasmValue_WasmValue,
    __y: *mut *mut pair_WasmValue_WasmValue,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_shared_ptr_ExpectationBase_ptr(
    __x: *mut *mut shared_ptr_ExpectationBase,
    __y: *mut *mut shared_ptr_ExpectationBase,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_unique_ptr_SetupGlobalTask_ptr(
    __x: *mut *mut unique_ptr_SetupGlobalTask,
    __y: *mut *mut unique_ptr_SetupGlobalTask,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_variant_i32_string_ptr(__x: *mut *mut variant_i32_string, __y: *mut *mut variant_i32_string) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_044d(__x: *mut *mut variant_WasmValue_PrintSymbol, __y: *mut *mut variant_WasmValue_PrintSymbol) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_Environment_ptr_ptr(__x: *mut *mut *mut Environment, __y: *mut *mut *mut Environment) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_TestEventListener_ptr_ptr(
    __x: *mut *mut *mut TestEventListener,
    __y: *mut *mut *mut TestEventListener,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_TestInfo_ptr_ptr(__x: *mut *mut *mut TestInfo, __y: *mut *mut *mut TestInfo) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_TestInfo_ptr(__x: *mut *mut TestInfo, __y: *mut *mut TestInfo) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_TestPartResult_ptr(__x: *mut *mut TestPartResult, __y: *mut *mut TestPartResult) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_TestProperty_ptr(__x: *mut *mut TestProperty, __y: *mut *mut TestProperty) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_TestSuite_ptr_ptr(__x: *mut *mut *mut TestSuite, __y: *mut *mut *mut TestSuite) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn __Cr_swap_ExpectationBase_ptr_ptr_ExpectationBase_ptr_ptr_ref_ExpectationBase_ptr_169b2(
    __x: *mut *mut *mut ExpectationBase,
    __y: *mut *mut *mut ExpectationBase,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_ExpectationBase_ptr(__x: *mut *mut ExpectationBase, __y: *mut *mut ExpectationBase) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_TraceInfo_ptr(__x: *mut *mut TraceInfo, __y: *mut *mut TraceInfo) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_EditType_ptr(__x: *mut *mut EditType, __y: *mut *mut EditType) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_EditType(__x: *mut EditType, __y: *mut EditType) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_Global_Context_ptr(__x: *mut *mut Global_Context, __y: *mut *mut Global_Context) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_FrontendChannelImpl_ptr(__x: *mut *mut FrontendChannelImpl, __y: *mut *mut FrontendChannelImpl) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_Entry_ptr(__x: *mut *mut InstructionStatistics_Entry, __y: *mut *mut InstructionStatistics_Entry) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_Entry(__x: *mut InstructionStatistics_Entry, __y: *mut InstructionStatistics_Entry) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_V8InspectorSession_ptr(__x: *mut *mut V8InspectorSession, __y: *mut *mut V8InspectorSession) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_V8URLBreakpoint_ptr(__x: *mut *mut V8URLBreakpoint, __y: *mut *mut V8URLBreakpoint) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}
