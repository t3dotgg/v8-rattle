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

use crate::experimental::redline::base::json_parser::JsonValue;
use crate::experimental::redline::commands::selftest_selection::FakeComponent;
use crate::experimental::redline::copies::lib::__iterator::move_iterator::{
    move_iterator_Binding_ptr_ptr, move_iterator_Expression_ptr_ptr, move_iterator_Node_ptr_ptr,
    move_iterator_Scope_ptr_ptr, move_iterator_Statement_ptr_ptr, move_iterator_SwitchCase_ptr_ptr,
    move_iterator_Variable_ptr, move_iterator_usize_ptr, move_iterator_vector_ArgSpec_ptr_ptr, op_sub_1cc4,
    op_sub_4baa, op_sub_5923, op_sub_Binding_ptr_ptr_Binding_ptr_ptr, op_sub_Node_ptr_ptr_Node_ptr_ptr,
    op_sub_Scope_ptr_ptr_Scope_ptr_ptr, op_sub_Variable_ptr_Variable_ptr, op_sub_b1b4,
    op_sub_string_ptr_ptr_string_ptr_ptr, op_sub_usize_ptr_usize_ptr,
};
use crate::experimental::redline::copies::lib::__iterator::wrap_iter::{
    __wrap_iter_Expression_ptr_ptr, __wrap_iter_JsType_ptr, __wrap_iter_Node_ptr_ptr, __wrap_iter_Statement_ptr_ptr,
    __wrap_iter_SwitchCase_ptr_ptr, __wrap_iter_VariableDeclarator_ptr_ptr, __wrap_iter_WasmType_ptr,
    __wrap_iter_const_Binding_ptr_ptr, __wrap_iter_const_Statement_ptr_ptr, __wrap_iter_const_Tunable_ptr_ptr,
    __wrap_iter_pair_Slot_Statement_ptr_ptr, op_sub_Expression_ptr_ptr, op_sub_JsType_ptr, op_sub_Node_ptr_ptr,
    op_sub_Statement_ptr_ptr, op_sub_SwitchCase_ptr_ptr, op_sub_VariableDeclarator_ptr_ptr, op_sub_WasmType_ptr,
    op_sub_const_Binding_ptr_ptr, op_sub_const_Statement_ptr_ptr, op_sub_const_Tunable_ptr_ptr,
    op_sub_pair_Slot_Statement_ptr_ptr,
};
use crate::experimental::redline::copies::lib::__utility::pair::{pair_string_JsonValue, pair_string_view_i32};
use crate::experimental::redline::copies::lib::deque::op_sub;
use crate::experimental::redline::copies::third_party::abseil_cpp::absl::container::internal::raw_hash_set::{
    container_internal_op_ne_const_iterator_ref_const_iterator_ref_d283e,
    raw_hash_set_FlatHashSetPolicy_string_view_const_iterator,
};
use crate::experimental::redline::core_::builder::{JsType, PrivateName, Variable};
use crate::experimental::redline::core_::environment::{BuiltinFunction, BuiltinGlobal, BuiltinType, NativeFunction};
use crate::experimental::redline::engine::stages::CaptureTrigger;
use crate::experimental::redline::fast::ast::Expression;
use crate::experimental::redline::generators::generator::Generator;
use crate::experimental::redline::mutators::mutator::Mutator;
use crate::lib::__iterator::move_iterator::move_iterator_string_ptr_ptr;
use crate::lib::__utility::pair::pair_string_string;
use crate::lib::deque::__deque_iterator_string_8526;
use crate::lib::string_view::string_view;
use crate::src::copies::lib::__iterator::wrap_iter::{__wrap_iter_u32_ptr, op_sub_u32_ptr};
use crate::src::copies::lib::__utility::pair::{pair_string_view_string_view, pair_u32_u32};

#[inline]
pub unsafe fn __distance_const_BuiltinFunction_ptr_0(
    __first: *const BuiltinFunction,
    __last: *const BuiltinFunction,
) -> isize {
    rt::ptr_diff(__last, __first)
}

#[inline]
pub unsafe fn __distance_const_BuiltinGlobal_ptr_0(
    __first: *const BuiltinGlobal,
    __last: *const BuiltinGlobal,
) -> isize {
    rt::ptr_diff(__last, __first)
}

#[inline]
pub unsafe fn __distance_const_BuiltinType_ptr_0(__first: *const BuiltinType, __last: *const BuiltinType) -> isize {
    rt::ptr_diff(__last, __first)
}

#[inline]
pub unsafe fn __distance_const_CaptureTrigger_ptr_0(
    __first: *const CaptureTrigger,
    __last: *const CaptureTrigger,
) -> isize {
    rt::ptr_diff(__last, __first)
}

#[inline]
pub unsafe fn __distance_const_JsType_ptr_0(__first: *const JsType, __last: *const JsType) -> isize {
    rt::ptr_diff(__last, __first)
}

#[inline]
pub unsafe fn __distance_const_JsonValue_ptr_0(__first: *const JsonValue, __last: *const JsonValue) -> isize {
    rt::ptr_diff(__last, __first)
}

#[inline]
pub unsafe fn __distance_const_NativeFunction_ptr_0(
    __first: *const NativeFunction,
    __last: *const NativeFunction,
) -> isize {
    rt::ptr_diff(__last, __first)
}

#[inline]
pub unsafe fn __distance_const_PrivateName_ptr_0(__first: *const PrivateName, __last: *const PrivateName) -> isize {
    rt::ptr_diff(__last, __first)
}

#[inline]
pub unsafe fn __distance_const_Variable_ptr_0(__first: *const Variable, __last: *const Variable) -> isize {
    rt::ptr_diff(__last, __first)
}

#[inline]
pub unsafe fn __distance_e308(__first: *const pair_string_JsonValue, __last: *const pair_string_JsonValue) -> isize {
    rt::ptr_diff(__last, __first)
}

#[inline]
pub unsafe fn __distance_const_pair_string_string_ptr_0(
    __first: *const pair_string_string,
    __last: *const pair_string_string,
) -> isize {
    rt::ptr_diff(__last, __first)
}

#[inline]
pub unsafe fn __distance_const_pair_string_view_i32_ptr_0(
    __first: *const pair_string_view_i32,
    __last: *const pair_string_view_i32,
) -> isize {
    rt::ptr_diff(__last, __first)
}

#[inline]
pub unsafe fn __distance_d9c2(
    __first: *const pair_string_view_string_view,
    __last: *const pair_string_view_string_view,
) -> isize {
    rt::ptr_diff(__last, __first)
}

#[inline]
pub unsafe fn __distance_const_pair_u32_u32_ptr_0(__first: *const pair_u32_u32, __last: *const pair_u32_u32) -> isize {
    rt::ptr_diff(__last, __first)
}

#[inline]
pub unsafe fn __distance_const_string_view_ptr_0(__first: *const string_view, __last: *const string_view) -> isize {
    rt::ptr_diff(__last, __first)
}

#[inline]
pub unsafe fn __distance_const_FakeComponent_ptr_ptr_0(
    __first: *const *mut FakeComponent,
    __last: *const *mut FakeComponent,
) -> isize {
    rt::ptr_diff(__last, __first)
}

#[inline]
pub unsafe fn __distance_const_Generator_ptr_ptr_0(
    __first: *const *mut Generator,
    __last: *const *mut Generator,
) -> isize {
    rt::ptr_diff(__last, __first)
}

#[inline]
pub unsafe fn __distance_const_Mutator_ptr_ptr_0(__first: *const *mut Mutator, __last: *const *mut Mutator) -> isize {
    rt::ptr_diff(__last, __first)
}

#[inline]
pub unsafe fn __distance_const_Expression_ptr_ptr_0(
    __first: *const *mut Expression,
    __last: *const *mut Expression,
) -> isize {
    rt::ptr_diff(__last, __first)
}

#[inline]
pub unsafe fn __distance_d187(__first: __deque_iterator_string_8526, __last: __deque_iterator_string_8526) -> isize {
    op_sub(__last, __first)
}

#[inline]
pub unsafe fn __distance___wrap_iter_JsType_ptr_0(
    __first: __wrap_iter_JsType_ptr,
    __last: __wrap_iter_JsType_ptr,
) -> isize {
    op_sub_JsType_ptr(__last, __first)
}

#[inline]
pub unsafe fn __distance_1e97(
    __first: __wrap_iter_const_Tunable_ptr_ptr,
    __last: __wrap_iter_const_Tunable_ptr_ptr,
) -> isize {
    op_sub_const_Tunable_ptr_ptr(__last, __first)
}

#[inline]
pub unsafe fn __distance___wrap_iter_WasmType_ptr_0(
    __first: __wrap_iter_WasmType_ptr,
    __last: __wrap_iter_WasmType_ptr,
) -> isize {
    op_sub_WasmType_ptr(__last, __first)
}

#[inline]
pub unsafe fn __distance_4a36(
    __first: __wrap_iter_const_Binding_ptr_ptr,
    __last: __wrap_iter_const_Binding_ptr_ptr,
) -> isize {
    op_sub_const_Binding_ptr_ptr(__last, __first)
}

#[inline]
pub unsafe fn __distance___wrap_iter_Expression_ptr_ptr_0(
    __first: __wrap_iter_Expression_ptr_ptr,
    __last: __wrap_iter_Expression_ptr_ptr,
) -> isize {
    op_sub_Expression_ptr_ptr(__last, __first)
}

#[inline]
pub unsafe fn __distance___wrap_iter_Node_ptr_ptr_0(
    __first: __wrap_iter_Node_ptr_ptr,
    __last: __wrap_iter_Node_ptr_ptr,
) -> isize {
    op_sub_Node_ptr_ptr(__last, __first)
}

#[inline]
pub unsafe fn __distance___wrap_iter_Statement_ptr_ptr_0(
    __first: __wrap_iter_Statement_ptr_ptr,
    __last: __wrap_iter_Statement_ptr_ptr,
) -> isize {
    op_sub_Statement_ptr_ptr(__last, __first)
}

#[inline]
pub unsafe fn __distance_2efa(
    __first: __wrap_iter_const_Statement_ptr_ptr,
    __last: __wrap_iter_const_Statement_ptr_ptr,
) -> isize {
    op_sub_const_Statement_ptr_ptr(__last, __first)
}

#[inline]
pub unsafe fn __distance___wrap_iter_SwitchCase_ptr_ptr_0(
    __first: __wrap_iter_SwitchCase_ptr_ptr,
    __last: __wrap_iter_SwitchCase_ptr_ptr,
) -> isize {
    op_sub_SwitchCase_ptr_ptr(__last, __first)
}

#[inline]
pub unsafe fn __distance_8ec3(
    __first: __wrap_iter_VariableDeclarator_ptr_ptr,
    __last: __wrap_iter_VariableDeclarator_ptr_ptr,
) -> isize {
    op_sub_VariableDeclarator_ptr_ptr(__last, __first)
}

#[inline]
pub unsafe fn __distance_77b1(
    __first: __wrap_iter_pair_Slot_Statement_ptr_ptr,
    __last: __wrap_iter_pair_Slot_Statement_ptr_ptr,
) -> isize {
    op_sub_pair_Slot_Statement_ptr_ptr(__last, __first)
}

#[inline]
pub unsafe fn __distance___wrap_iter_u32_ptr_0(__first: __wrap_iter_u32_ptr, __last: __wrap_iter_u32_ptr) -> isize {
    op_sub_u32_ptr(__last, __first)
}

#[inline]
pub unsafe fn __distance_move_iterator_Variable_ptr_0(
    __first: move_iterator_Variable_ptr,
    __last: move_iterator_Variable_ptr,
) -> isize {
    op_sub_Variable_ptr_Variable_ptr(&raw const __last, &raw const __first)
}

#[inline]
pub unsafe fn __distance_move_iterator_Binding_ptr_ptr_0(
    __first: move_iterator_Binding_ptr_ptr,
    __last: move_iterator_Binding_ptr_ptr,
) -> isize {
    op_sub_Binding_ptr_ptr_Binding_ptr_ptr(&raw const __last, &raw const __first)
}

#[inline]
pub unsafe fn __distance_a47f(
    __first: move_iterator_Expression_ptr_ptr,
    __last: move_iterator_Expression_ptr_ptr,
) -> isize {
    op_sub_4baa(&raw const __last, &raw const __first)
}

#[inline]
pub unsafe fn __distance_move_iterator_Node_ptr_ptr_0(
    __first: move_iterator_Node_ptr_ptr,
    __last: move_iterator_Node_ptr_ptr,
) -> isize {
    op_sub_Node_ptr_ptr_Node_ptr_ptr(&raw const __last, &raw const __first)
}

#[inline]
pub unsafe fn __distance_move_iterator_Scope_ptr_ptr_0(
    __first: move_iterator_Scope_ptr_ptr,
    __last: move_iterator_Scope_ptr_ptr,
) -> isize {
    op_sub_Scope_ptr_ptr_Scope_ptr_ptr(&raw const __last, &raw const __first)
}

#[inline]
pub unsafe fn __distance_3033(
    __first: move_iterator_Statement_ptr_ptr,
    __last: move_iterator_Statement_ptr_ptr,
) -> isize {
    op_sub_1cc4(&raw const __last, &raw const __first)
}

#[inline]
pub unsafe fn __distance_fc20(
    __first: move_iterator_SwitchCase_ptr_ptr,
    __last: move_iterator_SwitchCase_ptr_ptr,
) -> isize {
    op_sub_5923(&raw const __last, &raw const __first)
}

#[inline]
pub unsafe fn __distance_move_iterator_string_ptr_ptr_0(
    __first: move_iterator_string_ptr_ptr,
    __last: move_iterator_string_ptr_ptr,
) -> isize {
    op_sub_string_ptr_ptr_string_ptr_ptr(&raw const __last, &raw const __first)
}

#[inline]
pub unsafe fn __distance_0bc1(
    __first: move_iterator_vector_ArgSpec_ptr_ptr,
    __last: move_iterator_vector_ArgSpec_ptr_ptr,
) -> isize {
    op_sub_b1b4(&raw const __last, &raw const __first)
}

#[inline]
pub unsafe fn __distance_move_iterator_usize_ptr_0(
    __first: move_iterator_usize_ptr,
    __last: move_iterator_usize_ptr,
) -> isize {
    op_sub_usize_ptr_usize_ptr(&raw const __last, &raw const __first)
}

#[inline]
pub unsafe fn __distance_const_iterator_const_iterator(
    mut __first: raw_hash_set_FlatHashSetPolicy_string_view_const_iterator,
    __last: raw_hash_set_FlatHashSetPolicy_string_view_const_iterator,
) -> isize {
    let mut r: isize = 0;
    while container_internal_op_ne_const_iterator_ref_const_iterator_ref_d283e(&raw const __first, &raw const __last) {
        r = r.wrapping_add(1);
        raw_hash_set_FlatHashSetPolicy_string_view_const_iterator::op_inc(&raw mut __first);
    }
    r
}

#[inline]
pub unsafe fn distance_const_iterator(
    __first: raw_hash_set_FlatHashSetPolicy_string_view_const_iterator,
    __last: raw_hash_set_FlatHashSetPolicy_string_view_const_iterator,
) -> isize {
    __distance_const_iterator_const_iterator(__first, __last)
}

#[inline]
pub unsafe fn distance_const_BuiltinFunction_ptr(
    __first: *const BuiltinFunction,
    __last: *const BuiltinFunction,
) -> isize {
    __distance_const_BuiltinFunction_ptr_0(__first, __last)
}

#[inline]
pub unsafe fn distance_const_BuiltinGlobal_ptr(__first: *const BuiltinGlobal, __last: *const BuiltinGlobal) -> isize {
    __distance_const_BuiltinGlobal_ptr_0(__first, __last)
}

#[inline]
pub unsafe fn distance_const_BuiltinType_ptr(__first: *const BuiltinType, __last: *const BuiltinType) -> isize {
    __distance_const_BuiltinType_ptr_0(__first, __last)
}

#[inline]
pub unsafe fn distance_const_CaptureTrigger_ptr(
    __first: *const CaptureTrigger,
    __last: *const CaptureTrigger,
) -> isize {
    __distance_const_CaptureTrigger_ptr_0(__first, __last)
}

#[inline]
pub unsafe fn distance_const_JsType_ptr(__first: *const JsType, __last: *const JsType) -> isize {
    __distance_const_JsType_ptr_0(__first, __last)
}

#[inline]
pub unsafe fn distance_const_JsonValue_ptr(__first: *const JsonValue, __last: *const JsonValue) -> isize {
    __distance_const_JsonValue_ptr_0(__first, __last)
}

#[inline]
pub unsafe fn distance_const_NativeFunction_ptr(
    __first: *const NativeFunction,
    __last: *const NativeFunction,
) -> isize {
    __distance_const_NativeFunction_ptr_0(__first, __last)
}

#[inline]
pub unsafe fn distance_const_PrivateName_ptr(__first: *const PrivateName, __last: *const PrivateName) -> isize {
    __distance_const_PrivateName_ptr_0(__first, __last)
}

#[inline]
pub unsafe fn distance_const_Variable_ptr(__first: *const Variable, __last: *const Variable) -> isize {
    __distance_const_Variable_ptr_0(__first, __last)
}

#[inline]
pub unsafe fn distance_const_pair_string_JsonValue_ptr(
    __first: *const pair_string_JsonValue,
    __last: *const pair_string_JsonValue,
) -> isize {
    __distance_e308(__first, __last)
}

#[inline]
pub unsafe fn distance_const_pair_string_string_ptr(
    __first: *const pair_string_string,
    __last: *const pair_string_string,
) -> isize {
    __distance_const_pair_string_string_ptr_0(__first, __last)
}

#[inline]
pub unsafe fn distance_const_pair_string_view_i32_ptr(
    __first: *const pair_string_view_i32,
    __last: *const pair_string_view_i32,
) -> isize {
    __distance_const_pair_string_view_i32_ptr_0(__first, __last)
}

#[inline]
pub unsafe fn distance_eb73(
    __first: *const pair_string_view_string_view,
    __last: *const pair_string_view_string_view,
) -> isize {
    __distance_d9c2(__first, __last)
}

#[inline]
pub unsafe fn distance_const_pair_u32_u32_ptr(__first: *const pair_u32_u32, __last: *const pair_u32_u32) -> isize {
    __distance_const_pair_u32_u32_ptr_0(__first, __last)
}

#[inline]
pub unsafe fn distance_const_string_view_ptr(__first: *const string_view, __last: *const string_view) -> isize {
    __distance_const_string_view_ptr_0(__first, __last)
}

#[inline]
pub unsafe fn distance_const_FakeComponent_ptr_ptr(
    __first: *const *mut FakeComponent,
    __last: *const *mut FakeComponent,
) -> isize {
    __distance_const_FakeComponent_ptr_ptr_0(__first, __last)
}

#[inline]
pub unsafe fn distance_const_Generator_ptr_ptr(__first: *const *mut Generator, __last: *const *mut Generator) -> isize {
    __distance_const_Generator_ptr_ptr_0(__first, __last)
}

#[inline]
pub unsafe fn distance_const_Mutator_ptr_ptr(__first: *const *mut Mutator, __last: *const *mut Mutator) -> isize {
    __distance_const_Mutator_ptr_ptr_0(__first, __last)
}

#[inline]
pub unsafe fn distance_const_Expression_ptr_ptr(
    __first: *const *mut Expression,
    __last: *const *mut Expression,
) -> isize {
    __distance_const_Expression_ptr_ptr_0(__first, __last)
}

#[inline]
pub unsafe fn distance_af76(__first: __deque_iterator_string_8526, __last: __deque_iterator_string_8526) -> isize {
    __distance_d187(__first, __last)
}

#[inline]
pub unsafe fn distance___wrap_iter_JsType_ptr(
    __first: __wrap_iter_JsType_ptr,
    __last: __wrap_iter_JsType_ptr,
) -> isize {
    __distance___wrap_iter_JsType_ptr_0(__first, __last)
}

#[inline]
pub unsafe fn distance_032e(
    __first: __wrap_iter_const_Tunable_ptr_ptr,
    __last: __wrap_iter_const_Tunable_ptr_ptr,
) -> isize {
    __distance_1e97(__first, __last)
}

#[inline]
pub unsafe fn distance___wrap_iter_WasmType_ptr(
    __first: __wrap_iter_WasmType_ptr,
    __last: __wrap_iter_WasmType_ptr,
) -> isize {
    __distance___wrap_iter_WasmType_ptr_0(__first, __last)
}

#[inline]
pub unsafe fn distance_14fa(
    __first: __wrap_iter_const_Binding_ptr_ptr,
    __last: __wrap_iter_const_Binding_ptr_ptr,
) -> isize {
    __distance_4a36(__first, __last)
}

#[inline]
pub unsafe fn distance___wrap_iter_Expression_ptr_ptr(
    __first: __wrap_iter_Expression_ptr_ptr,
    __last: __wrap_iter_Expression_ptr_ptr,
) -> isize {
    __distance___wrap_iter_Expression_ptr_ptr_0(__first, __last)
}

#[inline]
pub unsafe fn distance___wrap_iter_Node_ptr_ptr(
    __first: __wrap_iter_Node_ptr_ptr,
    __last: __wrap_iter_Node_ptr_ptr,
) -> isize {
    __distance___wrap_iter_Node_ptr_ptr_0(__first, __last)
}

#[inline]
pub unsafe fn distance___wrap_iter_Statement_ptr_ptr(
    __first: __wrap_iter_Statement_ptr_ptr,
    __last: __wrap_iter_Statement_ptr_ptr,
) -> isize {
    __distance___wrap_iter_Statement_ptr_ptr_0(__first, __last)
}

#[inline]
pub unsafe fn distance_7d16(
    __first: __wrap_iter_const_Statement_ptr_ptr,
    __last: __wrap_iter_const_Statement_ptr_ptr,
) -> isize {
    __distance_2efa(__first, __last)
}

#[inline]
pub unsafe fn distance___wrap_iter_SwitchCase_ptr_ptr(
    __first: __wrap_iter_SwitchCase_ptr_ptr,
    __last: __wrap_iter_SwitchCase_ptr_ptr,
) -> isize {
    __distance___wrap_iter_SwitchCase_ptr_ptr_0(__first, __last)
}

#[inline]
pub unsafe fn distance_7f7c(
    __first: __wrap_iter_VariableDeclarator_ptr_ptr,
    __last: __wrap_iter_VariableDeclarator_ptr_ptr,
) -> isize {
    __distance_8ec3(__first, __last)
}

#[inline]
pub unsafe fn distance_2eb0(
    __first: __wrap_iter_pair_Slot_Statement_ptr_ptr,
    __last: __wrap_iter_pair_Slot_Statement_ptr_ptr,
) -> isize {
    __distance_77b1(__first, __last)
}

#[inline]
pub unsafe fn distance___wrap_iter_u32_ptr(__first: __wrap_iter_u32_ptr, __last: __wrap_iter_u32_ptr) -> isize {
    __distance___wrap_iter_u32_ptr_0(__first, __last)
}

#[inline]
pub unsafe fn distance_move_iterator_Variable_ptr(
    __first: move_iterator_Variable_ptr,
    __last: move_iterator_Variable_ptr,
) -> isize {
    __distance_move_iterator_Variable_ptr_0(__first, __last)
}

#[inline]
pub unsafe fn distance_move_iterator_Binding_ptr_ptr(
    __first: move_iterator_Binding_ptr_ptr,
    __last: move_iterator_Binding_ptr_ptr,
) -> isize {
    __distance_move_iterator_Binding_ptr_ptr_0(__first, __last)
}

#[inline]
pub unsafe fn distance_move_iterator_Expression_ptr_ptr(
    __first: move_iterator_Expression_ptr_ptr,
    __last: move_iterator_Expression_ptr_ptr,
) -> isize {
    __distance_a47f(__first, __last)
}

#[inline]
pub unsafe fn distance_move_iterator_Node_ptr_ptr(
    __first: move_iterator_Node_ptr_ptr,
    __last: move_iterator_Node_ptr_ptr,
) -> isize {
    __distance_move_iterator_Node_ptr_ptr_0(__first, __last)
}

#[inline]
pub unsafe fn distance_move_iterator_Scope_ptr_ptr(
    __first: move_iterator_Scope_ptr_ptr,
    __last: move_iterator_Scope_ptr_ptr,
) -> isize {
    __distance_move_iterator_Scope_ptr_ptr_0(__first, __last)
}

#[inline]
pub unsafe fn distance_move_iterator_Statement_ptr_ptr(
    __first: move_iterator_Statement_ptr_ptr,
    __last: move_iterator_Statement_ptr_ptr,
) -> isize {
    __distance_3033(__first, __last)
}

#[inline]
pub unsafe fn distance_move_iterator_SwitchCase_ptr_ptr(
    __first: move_iterator_SwitchCase_ptr_ptr,
    __last: move_iterator_SwitchCase_ptr_ptr,
) -> isize {
    __distance_fc20(__first, __last)
}

#[inline]
pub unsafe fn distance_move_iterator_string_ptr_ptr(
    __first: move_iterator_string_ptr_ptr,
    __last: move_iterator_string_ptr_ptr,
) -> isize {
    __distance_move_iterator_string_ptr_ptr_0(__first, __last)
}

#[inline]
pub unsafe fn distance_9c2b(
    __first: move_iterator_vector_ArgSpec_ptr_ptr,
    __last: move_iterator_vector_ArgSpec_ptr_ptr,
) -> isize {
    __distance_0bc1(__first, __last)
}

#[inline]
pub unsafe fn distance_move_iterator_usize_ptr(
    __first: move_iterator_usize_ptr,
    __last: move_iterator_usize_ptr,
) -> isize {
    __distance_move_iterator_usize_ptr_0(__first, __last)
}
