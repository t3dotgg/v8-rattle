//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__utility/exchange.h

use crate::experimental::redline::base::json_parser::JsonValue;
use crate::experimental::redline::copies::lib::__utility::pair::pair_string_JsonValue;
use crate::experimental::redline::core_::builder::{JsType, KnownKey, PrivateName, Variable};
use crate::experimental::redline::core_::environment::{ArgSpec, BuiltinFunction, DiscoveredMember, OptionKey};
use crate::experimental::redline::core_::selection::ParamSpec;
use crate::experimental::redline::engine::amplifier::Rule;
use crate::experimental::redline::engine::stages::CaptureTrigger;
use crate::experimental::redline::fast::ast::{Expression, Node, Statement, SwitchCase};
use crate::experimental::redline::generators::wasm_module::WasmType;
use crate::experimental::redline::mutators::explore::ExploreArg;
use crate::lib::__utility::pair::pair_string_string;
use crate::lib::string_view::string_view;
use crate::src::copies::lib::__utility::pair::pair_string_f64;

#[inline(always)]
pub unsafe fn __exchange_Rule_ptr_mutrtcvoid(__obj: *mut *mut Rule, __new_value: *mut *mut rt::c_void) -> *mut Rule {
    let old_value = *__obj;
    *__obj = std::ptr::null_mut::<Rule>();
    old_value
}

#[inline(always)]
pub unsafe fn __exchange_ArgSpec_ptr_mutrtcvoid(
    __obj: *mut *mut ArgSpec,
    __new_value: *mut *mut rt::c_void,
) -> *mut ArgSpec {
    let old_value = *__obj;
    *__obj = std::ptr::null_mut::<ArgSpec>();
    old_value
}

#[inline(always)]
pub unsafe fn __exchange_BuiltinFunction_ptr_mutrtcvoid(
    __obj: *mut *mut BuiltinFunction,
    __new_value: *mut *mut rt::c_void,
) -> *mut BuiltinFunction {
    let old_value = *__obj;
    *__obj = std::ptr::null_mut::<BuiltinFunction>();
    old_value
}

#[inline(always)]
pub unsafe fn __exchange_CaptureTrigger_ptr_mutrtcvoid(
    __obj: *mut *mut CaptureTrigger,
    __new_value: *mut *mut rt::c_void,
) -> *mut CaptureTrigger {
    let old_value = *__obj;
    *__obj = std::ptr::null_mut::<CaptureTrigger>();
    old_value
}

#[inline(always)]
pub unsafe fn __exchange_DiscoveredMember_ptr_mutrtcvoid(
    __obj: *mut *mut DiscoveredMember,
    __new_value: *mut *mut rt::c_void,
) -> *mut DiscoveredMember {
    let old_value = *__obj;
    *__obj = std::ptr::null_mut::<DiscoveredMember>();
    old_value
}

#[inline(always)]
pub unsafe fn __exchange_ExploreArg_ptr_mutrtcvoid(
    __obj: *mut *mut ExploreArg,
    __new_value: *mut *mut rt::c_void,
) -> *mut ExploreArg {
    let old_value = *__obj;
    *__obj = std::ptr::null_mut::<ExploreArg>();
    old_value
}

#[inline(always)]
pub unsafe fn __exchange_JsType_ptr_mutrtcvoid(
    __obj: *mut *mut JsType,
    __new_value: *mut *mut rt::c_void,
) -> *mut JsType {
    let old_value = *__obj;
    *__obj = std::ptr::null_mut::<JsType>();
    old_value
}

#[inline(always)]
pub unsafe fn __exchange_JsonValue_ptr_mutrtcvoid(
    __obj: *mut *mut JsonValue,
    __new_value: *mut *mut rt::c_void,
) -> *mut JsonValue {
    let old_value = *__obj;
    *__obj = std::ptr::null_mut::<JsonValue>();
    old_value
}

#[inline(always)]
pub unsafe fn __exchange_KnownKey_ptr_mutrtcvoid(
    __obj: *mut *mut KnownKey,
    __new_value: *mut *mut rt::c_void,
) -> *mut KnownKey {
    let old_value = *__obj;
    *__obj = std::ptr::null_mut::<KnownKey>();
    old_value
}

#[inline(always)]
pub unsafe fn __exchange_OptionKey_ptr_mutrtcvoid(
    __obj: *mut *mut OptionKey,
    __new_value: *mut *mut rt::c_void,
) -> *mut OptionKey {
    let old_value = *__obj;
    *__obj = std::ptr::null_mut::<OptionKey>();
    old_value
}

#[inline(always)]
pub unsafe fn __exchange_ParamSpec_ptr_mutrtcvoid(
    __obj: *mut *mut ParamSpec,
    __new_value: *mut *mut rt::c_void,
) -> *mut ParamSpec {
    let old_value = *__obj;
    *__obj = std::ptr::null_mut::<ParamSpec>();
    old_value
}

#[inline(always)]
pub unsafe fn __exchange_PrivateName_ptr_mutrtcvoid(
    __obj: *mut *mut PrivateName,
    __new_value: *mut *mut rt::c_void,
) -> *mut PrivateName {
    let old_value = *__obj;
    *__obj = std::ptr::null_mut::<PrivateName>();
    old_value
}

#[inline(always)]
pub unsafe fn __exchange_Variable_ptr_mutrtcvoid(
    __obj: *mut *mut Variable,
    __new_value: *mut *mut rt::c_void,
) -> *mut Variable {
    let old_value = *__obj;
    *__obj = std::ptr::null_mut::<Variable>();
    old_value
}

#[inline(always)]
pub unsafe fn __exchange_WasmType_ptr_mutrtcvoid(
    __obj: *mut *mut WasmType,
    __new_value: *mut *mut rt::c_void,
) -> *mut WasmType {
    let old_value = *__obj;
    *__obj = std::ptr::null_mut::<WasmType>();
    old_value
}

#[inline(always)]
pub unsafe fn __exchange_Expression_ptr_ptr_mutrtcvoid(
    __obj: *mut *mut *mut Expression,
    __new_value: *mut *mut rt::c_void,
) -> *mut *mut Expression {
    let old_value = *__obj;
    *__obj = std::ptr::null_mut::<*mut Expression>();
    old_value
}

#[inline(always)]
pub unsafe fn __exchange_Node_ptr_ptr_mutrtcvoid(
    __obj: *mut *mut *mut Node,
    __new_value: *mut *mut rt::c_void,
) -> *mut *mut Node {
    let old_value = *__obj;
    *__obj = std::ptr::null_mut::<*mut Node>();
    old_value
}

#[inline(always)]
pub unsafe fn __exchange_Statement_ptr_ptr_mutrtcvoid(
    __obj: *mut *mut *mut Statement,
    __new_value: *mut *mut rt::c_void,
) -> *mut *mut Statement {
    let old_value = *__obj;
    *__obj = std::ptr::null_mut::<*mut Statement>();
    old_value
}

#[inline(always)]
pub unsafe fn __exchange_SwitchCase_ptr_ptr_mutrtcvoid(
    __obj: *mut *mut *mut SwitchCase,
    __new_value: *mut *mut rt::c_void,
) -> *mut *mut SwitchCase {
    let old_value = *__obj;
    *__obj = std::ptr::null_mut::<*mut SwitchCase>();
    old_value
}

#[inline(always)]
pub unsafe fn __exchange_pair_string_f64_ptr_mutrtcvoid(
    __obj: *mut *mut pair_string_f64,
    __new_value: *mut *mut rt::c_void,
) -> *mut pair_string_f64 {
    let old_value = *__obj;
    *__obj = std::ptr::null_mut::<pair_string_f64>();
    old_value
}

#[inline(always)]
pub unsafe fn __exchange_c6a6(
    __obj: *mut *mut pair_string_JsonValue,
    __new_value: *mut *mut rt::c_void,
) -> *mut pair_string_JsonValue {
    let old_value = *__obj;
    *__obj = std::ptr::null_mut::<pair_string_JsonValue>();
    old_value
}

#[inline(always)]
pub unsafe fn __exchange_0828(
    __obj: *mut *mut pair_string_string,
    __new_value: *mut *mut rt::c_void,
) -> *mut pair_string_string {
    let old_value = *__obj;
    *__obj = std::ptr::null_mut::<pair_string_string>();
    old_value
}

#[inline(always)]
pub unsafe fn __exchange_string_view_ptr_mutrtcvoid(
    __obj: *mut *mut string_view,
    __new_value: *mut *mut rt::c_void,
) -> *mut string_view {
    let old_value = *__obj;
    *__obj = std::ptr::null_mut::<string_view>();
    old_value
}
