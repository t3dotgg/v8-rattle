//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__utility/swap.h

use crate::experimental::redline::base::json_parser::JsonValue;
use crate::experimental::redline::copies::lib::__memory::shared_ptr::ProgramPtr;
use crate::experimental::redline::copies::lib::__memory::unique_ptr::{
    unique_ptr_Generator, unique_ptr_Mutator, unique_ptr_Reducer, unique_ptr_Worker,
};
use crate::experimental::redline::copies::lib::__utility::pair::{
    pair_Slot_Statement_ptr, pair_d135, pair_string_JsonValue, pair_string_view_Expression_ptr, pair_string_view_bool,
    pair_string_view_i32, pair_u32_f64,
};
use crate::experimental::redline::copies::lib::__vector::vector::{
    vector_ArgSpec, vector_Expression_ptr, vector_Statement_ptr,
};
use crate::experimental::redline::core_::builder::{
    Builder_MemberSlot, Builder_Slot, JsType, KnownKey, PrivateName, Variable,
};
use crate::experimental::redline::core_::component::Component;
use crate::experimental::redline::core_::environment::{
    BuiltinFunction, BuiltinGlobal, BuiltinType, DiscoveredApi, DiscoveredMember, EnumList,
    Environment_DiscoveredSignatureEntry, OptionsBag,
};
use crate::experimental::redline::core_::program::Program;
use crate::experimental::redline::core_::tunable::Tunable;
use crate::experimental::redline::corpus::corpus::{RarityState, RarityState_Entry};
use crate::experimental::redline::engine::amplifier::Rule;
use crate::experimental::redline::engine::fuzzer::Fuzzer_TargetFlagEntry;
use crate::experimental::redline::engine::stages::CaptureTrigger;
use crate::experimental::redline::exec::coverage::{CoverageMap_Region, CoverageMap_WatchRun};
use crate::experimental::redline::fast::arena::{Arena_Destructor, Arena_Segment};
use crate::experimental::redline::fast::ast::{
    Expression, Identifier, Node, Statement, SwitchCase, TemplateElement, VariableDeclarator,
};
use crate::experimental::redline::fast::parser::Parser_FunctionState;
use crate::experimental::redline::fast::printer::NodeSpan;
use crate::experimental::redline::fast::scope::{
    Binding, Scope, ScopeBuilder_AnnexBFunction, ScopeBuilder_PendingReference,
};
use crate::experimental::redline::generators::api_generators::{HostObject, Param};
use crate::experimental::redline::generators::codegen::CodeGen_BooleanMethodCall_Candidate;
use crate::experimental::redline::generators::generator::{GenContext, Generator};
use crate::experimental::redline::generators::generators::{GenReturnOverride_Accessor, GenReturnOverride_Receiver};
use crate::experimental::redline::generators::members::ClassMemberPlan_Member;
use crate::experimental::redline::generators::values_generators::ViewInfo;
use crate::experimental::redline::generators::wasm_module::{WasmBuilder_Global, WasmSignature, WasmType};
use crate::experimental::redline::minimizer::minimizer::{ExpressionSimplifier_Slot, Reducer};
use crate::experimental::redline::mutators::explore::{ExploreArg, ExploreProbe};
use crate::experimental::redline::mutators::mutator::Mutator;
use crate::experimental::redline::mutators::probing::Hit;
use crate::lib::__functional::function::__policy_storage;
use crate::lib::__thread::thread::thread;
use crate::lib::__vector::vector::{vector_string, vector_usize};
use crate::lib::string::string;
use crate::src::copies::lib::__iterator::wrap_iter::__wrap_iter_u32_ptr;

#[inline]
pub unsafe fn swap_Accessor_ptr(__x: *mut *mut GenReturnOverride_Accessor, __y: *mut *mut GenReturnOverride_Accessor) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_Candidate_ptr(
    __x: *mut *mut CodeGen_BooleanMethodCall_Candidate,
    __y: *mut *mut CodeGen_BooleanMethodCall_Candidate,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_Receiver_ptr(__x: *mut *mut GenReturnOverride_Receiver, __y: *mut *mut GenReturnOverride_Receiver) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn __Cr_swap_fn_fn_ref_fn_ref_41_0a4c2(
    __x: *mut Option<unsafe fn(*const __policy_storage) -> bool>,
    __y: *mut Option<unsafe fn(*const __policy_storage) -> bool>,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn __Cr_swap_fn_fn_ref_fn_ref_41_3e8c0(
    __x: *mut Option<unsafe fn(*const __policy_storage, *const string) -> bool>,
    __y: *mut Option<unsafe fn(*const __policy_storage, *const string) -> bool>,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_ViewInfo_ptr_ptr(__x: *mut *mut *const ViewInfo, __y: *mut *mut *const ViewInfo) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_BuiltinGlobal_ptr_ptr(__x: *mut *mut *const BuiltinGlobal, __y: *mut *mut *const BuiltinGlobal) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_Component_ptr_ptr(__x: *mut *mut *const Component, __y: *mut *mut *const Component) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_KnownKey_ptr_ptr(__x: *mut *mut *const KnownKey, __y: *mut *mut *const KnownKey) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_PrivateName_ptr_ptr(__x: *mut *mut *const PrivateName, __y: *mut *mut *const PrivateName) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_Program_ptr_ptr(__x: *mut *mut *const Program, __y: *mut *mut *const Program) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_const_Program_ptr(__x: *mut *const Program, __y: *mut *const Program) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_const_Tunable_ptr(__x: *mut *const Tunable, __y: *mut *const Tunable) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_Variable_ptr_ptr(__x: *mut *mut *const Variable, __y: *mut *mut *const Variable) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn __Cr_swap_Slot_ptr_Slot_ptr_ref_Slot_ptr_ref_41_63027(
    __x: *mut *mut ExpressionSimplifier_Slot,
    __y: *mut *mut ExpressionSimplifier_Slot,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_Hit_ptr(__x: *mut *mut Hit, __y: *mut *mut Hit) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_HostObject_ptr(__x: *mut *mut HostObject, __y: *mut *mut HostObject) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_Param_ptr(__x: *mut *mut Param, __y: *mut *mut Param) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_RarityState_ptr(__x: *mut *mut RarityState, __y: *mut *mut RarityState) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_Entry_ptr(__x: *mut *mut RarityState_Entry, __y: *mut *mut RarityState_Entry) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_Rule_ptr(__x: *mut *mut Rule, __y: *mut *mut Rule) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_ViewInfo_ptr(__x: *mut *mut ViewInfo, __y: *mut *mut ViewInfo) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_Global_ptr(__x: *mut *mut WasmBuilder_Global, __y: *mut *mut WasmBuilder_Global) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_MemberSlot_ptr(__x: *mut *mut Builder_MemberSlot, __y: *mut *mut Builder_MemberSlot) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn __Cr_swap_Slot_ptr_Slot_ptr_ref_Slot_ptr_ref_41_684ae(
    __x: *mut *mut Builder_Slot,
    __y: *mut *mut Builder_Slot,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_Slot(__x: *mut Builder_Slot, __y: *mut Builder_Slot) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_BuiltinFunction_ptr(__x: *mut *mut BuiltinFunction, __y: *mut *mut BuiltinFunction) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_BuiltinGlobal_ptr(__x: *mut *mut BuiltinGlobal, __y: *mut *mut BuiltinGlobal) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_BuiltinType_ptr(__x: *mut *mut BuiltinType, __y: *mut *mut BuiltinType) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_CaptureTrigger_ptr(__x: *mut *mut CaptureTrigger, __y: *mut *mut CaptureTrigger) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_Member_ptr(__x: *mut *mut ClassMemberPlan_Member, __y: *mut *mut ClassMemberPlan_Member) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_Region_ptr(__x: *mut *mut CoverageMap_Region, __y: *mut *mut CoverageMap_Region) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_WatchRun_ptr(__x: *mut *mut CoverageMap_WatchRun, __y: *mut *mut CoverageMap_WatchRun) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_DiscoveredApi_ptr(__x: *mut *mut DiscoveredApi, __y: *mut *mut DiscoveredApi) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_DiscoveredMember_ptr(__x: *mut *mut DiscoveredMember, __y: *mut *mut DiscoveredMember) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_EnumList_ptr(__x: *mut *mut EnumList, __y: *mut *mut EnumList) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_DiscoveredSignatureEntry_ptr(
    __x: *mut *mut Environment_DiscoveredSignatureEntry,
    __y: *mut *mut Environment_DiscoveredSignatureEntry,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_ExploreArg_ptr(__x: *mut *mut ExploreArg, __y: *mut *mut ExploreArg) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_ExploreProbe_ptr(__x: *mut *mut ExploreProbe, __y: *mut *mut ExploreProbe) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_TargetFlagEntry_ptr(__x: *mut *mut Fuzzer_TargetFlagEntry, __y: *mut *mut Fuzzer_TargetFlagEntry) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_GenContext_ptr(__x: *mut *mut GenContext, __y: *mut *mut GenContext) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_Generator_ptr_ptr(__x: *mut *mut *mut Generator, __y: *mut *mut *mut Generator) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_JsType_ptr(__x: *mut *mut JsType, __y: *mut *mut JsType) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_JsonValue_ptr(__x: *mut *mut JsonValue, __y: *mut *mut JsonValue) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_KnownKey_ptr(__x: *mut *mut KnownKey, __y: *mut *mut KnownKey) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_Mutator_ptr_ptr(__x: *mut *mut *mut Mutator, __y: *mut *mut *mut Mutator) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_OptionsBag_ptr(__x: *mut *mut OptionsBag, __y: *mut *mut OptionsBag) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_PrivateName_ptr(__x: *mut *mut PrivateName, __y: *mut *mut PrivateName) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_Program_ptr(__x: *mut *mut Program, __y: *mut *mut Program) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_Reducer_ptr_ptr(__x: *mut *mut *mut Reducer, __y: *mut *mut *mut Reducer) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_Tunable_ptr_ptr(__x: *mut *mut *mut Tunable, __y: *mut *mut *mut Tunable) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_Variable_ptr(__x: *mut *mut Variable, __y: *mut *mut Variable) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_Variable(__x: *mut Variable, __y: *mut Variable) {
    let mut t = *__x;
    Variable::op_assign(__x, __y);
    Variable::op_assign(__y, &raw mut t);
}

#[inline]
pub unsafe fn swap_WasmSignature_ptr(__x: *mut *mut WasmSignature, __y: *mut *mut WasmSignature) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_WasmType_ptr(__x: *mut *mut WasmType, __y: *mut *mut WasmType) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_Destructor_ptr(__x: *mut *mut Arena_Destructor, __y: *mut *mut Arena_Destructor) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_Segment_ptr(__x: *mut *mut Arena_Segment, __y: *mut *mut Arena_Segment) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_Binding_ptr_ptr(__x: *mut *mut *mut Binding, __y: *mut *mut *mut Binding) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_Expression_ptr_ptr(__x: *mut *mut *mut Expression, __y: *mut *mut *mut Expression) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_Identifier_ptr_ptr(__x: *mut *mut *mut Identifier, __y: *mut *mut *mut Identifier) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_Node_ptr_ptr(__x: *mut *mut *mut Node, __y: *mut *mut *mut Node) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_NodeSpan_ptr(__x: *mut *mut NodeSpan, __y: *mut *mut NodeSpan) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_FunctionState_ptr(__x: *mut *mut Parser_FunctionState, __y: *mut *mut Parser_FunctionState) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_Scope_ptr_ptr(__x: *mut *mut *mut Scope, __y: *mut *mut *mut Scope) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_AnnexBFunction_ptr(
    __x: *mut *mut ScopeBuilder_AnnexBFunction,
    __y: *mut *mut ScopeBuilder_AnnexBFunction,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_PendingReference_ptr(
    __x: *mut *mut ScopeBuilder_PendingReference,
    __y: *mut *mut ScopeBuilder_PendingReference,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_Statement_ptr_ptr(__x: *mut *mut *mut Statement, __y: *mut *mut *mut Statement) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_Statement_ptr(__x: *mut *mut Statement, __y: *mut *mut Statement) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_SwitchCase_ptr_ptr(__x: *mut *mut *mut SwitchCase, __y: *mut *mut *mut SwitchCase) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_TemplateElement_ptr_ptr(__x: *mut *mut *mut TemplateElement, __y: *mut *mut *mut TemplateElement) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_VariableDeclarator_ptr_ptr(
    __x: *mut *mut *mut VariableDeclarator,
    __y: *mut *mut *mut VariableDeclarator,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap___wrap_iter_u32_ptr(__x: *mut __wrap_iter_u32_ptr, __y: *mut __wrap_iter_u32_ptr) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_1470(__x: *mut *mut pair_d135, __y: *mut *mut pair_d135) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_pair_Slot_Statement_ptr_ptr(
    __x: *mut *mut pair_Slot_Statement_ptr,
    __y: *mut *mut pair_Slot_Statement_ptr,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_pair_string_JsonValue_ptr(
    __x: *mut *mut pair_string_JsonValue,
    __y: *mut *mut pair_string_JsonValue,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_pair_string_view_bool_ptr(
    __x: *mut *mut pair_string_view_bool,
    __y: *mut *mut pair_string_view_bool,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_pair_string_view_i32_ptr(__x: *mut *mut pair_string_view_i32, __y: *mut *mut pair_string_view_i32) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_189d(
    __x: *mut *mut pair_string_view_Expression_ptr,
    __y: *mut *mut pair_string_view_Expression_ptr,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_pair_u32_f64_ptr(__x: *mut *mut pair_u32_f64, __y: *mut *mut pair_u32_f64) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_ProgramPtr_ptr(__x: *mut *mut ProgramPtr, __y: *mut *mut ProgramPtr) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_string_ptr_ptr(__x: *mut *mut *mut string, __y: *mut *mut *mut string) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_thread_ptr(__x: *mut *mut thread, __y: *mut *mut thread) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_unique_ptr_Generator_ptr(__x: *mut *mut unique_ptr_Generator, __y: *mut *mut unique_ptr_Generator) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_unique_ptr_Mutator_ptr(__x: *mut *mut unique_ptr_Mutator, __y: *mut *mut unique_ptr_Mutator) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_unique_ptr_Reducer_ptr(__x: *mut *mut unique_ptr_Reducer, __y: *mut *mut unique_ptr_Reducer) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_unique_ptr_Worker_ptr(__x: *mut *mut unique_ptr_Worker, __y: *mut *mut unique_ptr_Worker) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_vector_ArgSpec_ptr_ptr(__x: *mut *mut *mut vector_ArgSpec, __y: *mut *mut *mut vector_ArgSpec) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_vector_Expression_ptr_ptr(
    __x: *mut *mut vector_Expression_ptr,
    __y: *mut *mut vector_Expression_ptr,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_vector_Statement_ptr_ptr_ptr(
    __x: *mut *mut *mut vector_Statement_ptr,
    __y: *mut *mut *mut vector_Statement_ptr,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_vector_Statement_ptr_ptr(__x: *mut *mut vector_Statement_ptr, __y: *mut *mut vector_Statement_ptr) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn __Cr_swap_fn_fn_ref_fn_ref_41_430a9(
    __x: *mut Option<unsafe fn(*mut vector_string, *const __policy_storage)>,
    __y: *mut Option<unsafe fn(*mut vector_string, *const __policy_storage)>,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_vector_usize_ptr(__x: *mut *mut vector_usize, __y: *mut *mut vector_usize) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}
