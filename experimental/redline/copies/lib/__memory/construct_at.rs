// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__memory/construct_at.h

use crate::experimental::redline::base::json_parser::JsonValue;
use crate::experimental::redline::commands::roundtrip_command::{FileResult, Harness_Run_Lambda};
use crate::experimental::redline::copies::lib::__hash_table::{
    __hash_node_2135, __hash_node_5706, __hash_node_Statement_ptr_void_ptr, __hash_node_b13c, __hash_node_bf56,
    __hash_node_const_Identifier_ptr_void_ptr,
};
use crate::experimental::redline::copies::lib::__memory::allocator::{
    allocator_07da, allocator_2146, allocator_2a07, allocator_2a65, allocator_2a91, allocator_4725, allocator_5b20,
    allocator_62ed, allocator_66a9, allocator_6a3b, allocator_a261, allocator_a2b0, allocator_ae49, allocator_e372,
    allocator_e982,
};
use crate::experimental::redline::copies::lib::__memory::shared_ptr::ProgramPtr;
use crate::experimental::redline::copies::lib::__memory::unique_ptr::{
    unique_ptr_Generator, unique_ptr_Mutator, unique_ptr_Reducer, unique_ptr_Worker,
};
use crate::experimental::redline::copies::lib::__tree::{
    __tree_node_2050, __tree_node_2f8d, __tree_node_39d4, __tree_node_3dba, __tree_node_87f1, __tree_node_a8e6,
    __tree_node_baff, __tree_node_f73e,
};
use crate::experimental::redline::copies::lib::__utility::pair::{
    __Cr_pair_const_Node_ptr_Node_ptr_7c215, __Cr_pair_const_Node_ptr_Node_ptr_d12f7,
    __Cr_pair_const_string_Entry_2a43b, __Cr_pair_const_string_Entry_90ce0, __Cr_pair_const_string_Entry_cdd78,
    pair_Scope_ptr_2fdb, pair_Slot_Statement_ptr, pair_const_Scope_ptr_e19f, pair_const_string_Action,
    pair_const_string_map_string_usize, pair_const_string_vector_Hit, pair_const_string_view_BindingInfo,
    pair_const_string_view_Binding_ptr, pair_const_string_view_i32, pair_const_u32_vector_usize,
    pair_const_usize_SignatureInfo, pair_d135, pair_string_JsonValue, pair_string_view_Binding_ptr,
    pair_string_view_Expression_ptr, pair_string_view_bool, pair_string_view_i32, pair_u32_f64,
};
use crate::experimental::redline::copies::lib::__vector::vector::{
    vector_ArgSpec, vector_Expression_ptr, vector_Statement_ptr,
};
use crate::experimental::redline::copies::lib::tuple::{tuple_BindingInfo_ref, tuple_Scope_ptr_ref};
use crate::experimental::redline::core_::builder::{
    Builder_MemberSlot, Builder_Slot, JsType, KnownKey, PrivateName, Variable,
};
use crate::experimental::redline::core_::component::Component;
use crate::experimental::redline::core_::environment::{
    BuiltinFunction, BuiltinGlobal, BuiltinType, DiscoveredApi, DiscoveredMember, EnumList,
    Environment_DiscoveredSignatureEntry, OptionsBag,
};
use crate::experimental::redline::core_::program::Program;
use crate::experimental::redline::core_::selection::{
    SelectorRegistry_Generator_Entry, SelectorRegistry_Mutator_Entry, SelectorRegistry_const_Program_Entry,
};
use crate::experimental::redline::core_::tunable::Tunable;
use crate::experimental::redline::corpus::corpus::{RarityState, RarityState_Entry, RarityState_Params};
use crate::experimental::redline::engine::amplifier::{AmplifyStrategyInfo, Rule};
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
use crate::lib::__memory::allocator::{allocator_3c13, allocator___tree_node_string_void_ptr, allocator_i8};
use crate::lib::__thread::thread::thread;
use crate::lib::__tree::{__tree_node_7f6d, __tree_node_string_void_ptr};
use crate::lib::__utility::pair::{pair_const_string_string, pair_string_string};
use crate::lib::__utility::piecewise_construct::piecewise_construct_t;
use crate::lib::__vector::vector::vector_usize;
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::lib::tuple::{__Cr_tuple_string_ref_3e9f0, __Cr_tuple_string_ref_7c4f5, tuple, tuple_usize_ref};
use crate::src::copies::lib::__hash_table::{__hash_node_425e, __hash_node_6bfd};
use crate::src::copies::lib::__memory::allocator::{allocator___tree_node_u32_void_ptr, allocator_be7e};
use crate::src::copies::lib::__tree::__tree_node_u32_void_ptr;
use crate::src::copies::lib::__utility::pair::{
    pair_const_u32_i32, pair_const_usize_vector_usize, pair_string_f64, pair_string_view_string_view,
};
use crate::src::copies::lib::tuple::{__Cr_tuple_u32_ref_08377, __Cr_tuple_usize_ref_70780, tuple_string_view_ref};

#[inline]
pub unsafe fn construct_at_Accessor_Accessor_Accessor_ptr(
    __location: *mut GenReturnOverride_Accessor,
    __args: *mut GenReturnOverride_Accessor,
) -> *mut GenReturnOverride_Accessor {
    rt::new_at(__location, *__args)
}

#[inline]
pub unsafe fn construct_at_Candidate_28a8(
    __location: *mut CodeGen_BooleanMethodCall_Candidate,
    __args: *mut CodeGen_BooleanMethodCall_Candidate,
) -> *mut CodeGen_BooleanMethodCall_Candidate {
    rt::new_at(__location, *__args)
}

#[inline]
pub unsafe fn construct_at_Receiver_Receiver_Receiver_ptr(
    __location: *mut GenReturnOverride_Receiver,
    __args: GenReturnOverride_Receiver,
) -> *mut GenReturnOverride_Receiver {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn construct_at_41f8(__location: *mut *const ViewInfo, __args: *const ViewInfo) -> *mut *const ViewInfo {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn construct_at_8e57(
    __location: *mut *const BuiltinGlobal,
    __args: *const BuiltinGlobal,
) -> *mut *const BuiltinGlobal {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn construct_at_0c25(__location: *mut *const Component, __args: *const Component) -> *mut *const Component {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn construct_at_a40a(__location: *mut *const KnownKey, __args: *const KnownKey) -> *mut *const KnownKey {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn construct_at_b9a1(
    __location: *mut *const PrivateName,
    __args: *const PrivateName,
) -> *mut *const PrivateName {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn construct_at_9aa2(__location: *mut *const Program, __args: *const Program) -> *mut *const Program {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn construct_at_5aad(__location: *mut *const Tunable, __args: *mut Tunable) -> *mut *const Tunable {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn construct_at_82d1(__location: *mut *const Variable, __args: *const Variable) -> *mut *const Variable {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn construct_at_3626(__location: *mut *const Binding, __args: *mut Binding) -> *mut *const Binding {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn construct_at_22be(
    __location: *mut *const Identifier,
    __args: *const Identifier,
) -> *mut *const Identifier {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn construct_at_const_Node_ptr_9b91(__location: *mut *const Node, __args: *mut Node) -> *mut *const Node {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn __Cr_construct_at_Slot_Slot_Slot_ptr_Slot_ptr_Slot_ref_35_8d868(
    __location: *mut ExpressionSimplifier_Slot,
    __args: ExpressionSimplifier_Slot,
) -> *mut ExpressionSimplifier_Slot {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn construct_at_FileResult_FileResult_ptr(__location: *mut FileResult) -> *mut FileResult {
    FileResult::ctor(__location);
    __location
}

#[inline]
pub unsafe fn construct_at_Hit_Hit_Hit_ptr(__location: *mut Hit, __args: *mut Hit) -> *mut Hit {
    Hit::ctor(__location, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_HostObject_f7f2(__location: *mut HostObject, __args: *const HostObject) -> *mut HostObject {
    rt::new_at(__location, *__args)
}

#[inline]
pub unsafe fn construct_at_Param_Param_Param_ptr(__location: *mut Param, __args: *mut Param) -> *mut Param {
    rt::new_at(__location, *__args)
}

#[inline]
pub unsafe fn construct_at_RarityState_68d2(
    __location: *mut RarityState,
    __args: *const RarityState_Params,
) -> *mut RarityState {
    RarityState::ctor(__location, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_Entry_Entry_Entry_ptr(
    __location: *mut RarityState_Entry,
    __args: RarityState_Entry,
) -> *mut RarityState_Entry {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn construct_at_Rule_Rule_ref_Rule_ptr(__location: *mut Rule, __args: *const Rule) -> *mut Rule {
    Rule::local_ctor_Rule_ref_5b682(__location, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_Rule_Rule_Rule_ptr(__location: *mut Rule, __args: *mut Rule) -> *mut Rule {
    Rule::local_ctor_Rule_ref_79449(__location, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_ViewInfo_a8dc(__location: *mut ViewInfo, __args: *const ViewInfo) -> *mut ViewInfo {
    rt::new_at(__location, *__args)
}

#[inline]
pub unsafe fn construct_at_Global_Global_Global_ptr(
    __location: *mut WasmBuilder_Global,
    __args: WasmBuilder_Global,
) -> *mut WasmBuilder_Global {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn construct_at_05b4(
    __location: *mut AmplifyStrategyInfo,
    __args: *const AmplifyStrategyInfo,
) -> *mut AmplifyStrategyInfo {
    AmplifyStrategyInfo::ctor(__location, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_MemberSlot_f1de(
    __location: *mut Builder_MemberSlot,
    __args: Builder_MemberSlot,
) -> *mut Builder_MemberSlot {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn construct_at_MemberSlot_b256(
    __location: *mut Builder_MemberSlot,
    __args: Builder_MemberSlot,
) -> *mut Builder_MemberSlot {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn __Cr_construct_at_Slot_Slot_Slot_ptr_Slot_ptr_Slot_ref_35_ca658(
    __location: *mut Builder_Slot,
    __args: *mut Builder_Slot,
) -> *mut Builder_Slot {
    rt::new_at(__location, *__args)
}

#[inline]
pub unsafe fn construct_at_BuiltinFunction_d721(
    __location: *mut BuiltinFunction,
    __args: *const BuiltinFunction,
) -> *mut BuiltinFunction {
    rt::new_at(__location, *__args)
}

#[inline]
pub unsafe fn construct_at_BuiltinFunction_da48(
    __location: *mut BuiltinFunction,
    __args: *mut BuiltinFunction,
) -> *mut BuiltinFunction {
    rt::new_at(__location, *__args)
}

#[inline]
pub unsafe fn construct_at_BuiltinGlobal_fb4a(
    __location: *mut BuiltinGlobal,
    __args: *const BuiltinGlobal,
) -> *mut BuiltinGlobal {
    BuiltinGlobal::ctor(__location, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_BuiltinGlobal_76f1(
    __location: *mut BuiltinGlobal,
    __args: *mut BuiltinGlobal,
) -> *mut BuiltinGlobal {
    rt::new_at(__location, BuiltinGlobal::new(__args))
}

#[inline]
pub unsafe fn construct_at_BuiltinType_b0bf(
    __location: *mut BuiltinType,
    __args: *const BuiltinType,
) -> *mut BuiltinType {
    BuiltinType::ctor(__location, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_BuiltinType_7c13(
    __location: *mut BuiltinType,
    __args: *mut BuiltinType,
) -> *mut BuiltinType {
    rt::new_at(__location, BuiltinType::new(__args))
}

#[inline]
pub unsafe fn construct_at_CaptureTrigger_e34a(
    __location: *mut CaptureTrigger,
    __args: CaptureTrigger,
) -> *mut CaptureTrigger {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn construct_at_Member_Member_ref_Member_ptr(
    __location: *mut ClassMemberPlan_Member,
    __args: *const ClassMemberPlan_Member,
) -> *mut ClassMemberPlan_Member {
    rt::new_at(__location, *__args)
}

#[inline]
pub unsafe fn construct_at_Region_Region_Region_ptr(
    __location: *mut CoverageMap_Region,
    __args: CoverageMap_Region,
) -> *mut CoverageMap_Region {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn construct_at_WatchRun_WatchRun_WatchRun_ptr(
    __location: *mut CoverageMap_WatchRun,
    __args: CoverageMap_WatchRun,
) -> *mut CoverageMap_WatchRun {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn construct_at_DiscoveredApi_8354(
    __location: *mut DiscoveredApi,
    __args: *mut DiscoveredApi,
) -> *mut DiscoveredApi {
    rt::new_at(__location, DiscoveredApi::new_DiscoveredApi_ref(__args))
}

#[inline]
pub unsafe fn construct_at_DiscoveredMember_f134(
    __location: *mut DiscoveredMember,
    __args: *mut DiscoveredMember,
) -> *mut DiscoveredMember {
    rt::new_at(__location, *__args)
}

#[inline]
pub unsafe fn construct_at_EnumList_EnumList_EnumList_ptr(
    __location: *mut EnumList,
    __args: *mut EnumList,
) -> *mut EnumList {
    rt::new_at(__location, EnumList::new(__args))
}

#[inline]
pub unsafe fn construct_at_e8bc(
    __location: *mut Environment_DiscoveredSignatureEntry,
    __args: *mut Environment_DiscoveredSignatureEntry,
) -> *mut Environment_DiscoveredSignatureEntry {
    rt::new_at(__location, *__args)
}

#[inline]
pub unsafe fn construct_at_ExploreArg_86af(__location: *mut ExploreArg, __args: *const ExploreArg) -> *mut ExploreArg {
    ExploreArg::redline_ctor_ExploreArg_ref_0c687(__location, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_ExploreArg_c7b4(__location: *mut ExploreArg, __args: *mut ExploreArg) -> *mut ExploreArg {
    ExploreArg::redline_ctor_ExploreArg_ref_cf0e3(__location, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_ExploreProbe_a0aa(
    __location: *mut ExploreProbe,
    __args: *mut ExploreProbe,
) -> *mut ExploreProbe {
    ExploreProbe::ctor_ExploreProbe_ref(__location, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_TargetFlagEntry_4781(
    __location: *mut Fuzzer_TargetFlagEntry,
    __args: *mut Fuzzer_TargetFlagEntry,
) -> *mut Fuzzer_TargetFlagEntry {
    rt::new_at(__location, Fuzzer_TargetFlagEntry::new(__args))
}

#[inline]
pub unsafe fn construct_at_GenContext_8fcd(__location: *mut GenContext, __args: *mut GenContext) -> *mut GenContext {
    GenContext::redline_ctor_GenContext_ref_354b0(__location, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_Generator_ptr_9f55(
    __location: *mut *mut Generator,
    __args: *mut Generator,
) -> *mut *mut Generator {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn construct_at_Generator_ptr_db02(
    __location: *mut *mut Generator,
    __args: *mut Generator,
) -> *mut *mut Generator {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn __Cr_construct_at_JsType_JsType_ref_JsType_ptr_JsType_ptr_JsType_ref_35_47be1(
    __location: *mut JsType,
    __args: JsType,
) -> *mut JsType {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn __Cr_construct_at_JsType_JsType_ref_JsType_ptr_JsType_ptr_JsType_ref_35_95bb6(
    __location: *mut JsType,
    __args: JsType,
) -> *mut JsType {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn construct_at_JsType_JsType_JsType_ptr(__location: *mut JsType, __args: JsType) -> *mut JsType {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn construct_at_JsonValue_5a27(__location: *mut JsonValue, __args: *const JsonValue) -> *mut JsonValue {
    JsonValue::redline_ctor_JsonValue_ref_034e9(__location, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_JsonValue_JsonValue_ptr(__location: *mut JsonValue) -> *mut JsonValue {
    JsonValue::ctor(__location);
    __location
}

#[inline]
pub unsafe fn construct_at_JsonValue_2a01(__location: *mut JsonValue, __args: *mut JsonValue) -> *mut JsonValue {
    JsonValue::redline_ctor_JsonValue_ref_db0df(__location, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_KnownKey_068d(__location: *mut KnownKey, __args: *const KnownKey) -> *mut KnownKey {
    rt::new_at(__location, *__args)
}

#[inline]
pub unsafe fn construct_at_Mutator_ptr_584f(__location: *mut *mut Mutator, __args: *mut Mutator) -> *mut *mut Mutator {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn construct_at_Mutator_ptr_1ba3(__location: *mut *mut Mutator, __args: *mut Mutator) -> *mut *mut Mutator {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn construct_at_OptionsBag_5f31(__location: *mut OptionsBag, __args: *mut OptionsBag) -> *mut OptionsBag {
    rt::new_at(__location, OptionsBag::new(__args))
}

#[inline]
pub unsafe fn construct_at_PrivateName_eb79(
    __location: *mut PrivateName,
    __args: *const PrivateName,
) -> *mut PrivateName {
    rt::new_at(__location, *__args)
}

#[inline]
pub unsafe fn construct_at_Reducer_ptr_372c(__location: *mut *mut Reducer, __args: *mut Reducer) -> *mut *mut Reducer {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn construct_at_Reducer_ptr_a108(__location: *mut *mut Reducer, __args: *mut Reducer) -> *mut *mut Reducer {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn construct_at_Tunable_ptr_8561(__location: *mut *mut Tunable, __args: *mut Tunable) -> *mut *mut Tunable {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn construct_at_Variable_ec59(__location: *mut Variable, __args: *const Variable) -> *mut Variable {
    rt::new_at(__location, *__args)
}

#[inline]
pub unsafe fn construct_at_Variable_Variable_Variable_ptr(
    __location: *mut Variable,
    __args: *mut Variable,
) -> *mut Variable {
    rt::new_at(__location, *__args)
}

#[inline]
pub unsafe fn construct_at_WasmSignature_0d6e(
    __location: *mut WasmSignature,
    __args: *const WasmSignature,
) -> *mut WasmSignature {
    WasmSignature::ctor(__location, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_WasmSignature_3dff(
    __location: *mut WasmSignature,
    __args: *mut WasmSignature,
) -> *mut WasmSignature {
    rt::new_at(__location, WasmSignature::new_WasmSignature_ref(__args))
}

#[inline]
pub unsafe fn construct_at_WasmType_5e5e(__location: *mut WasmType, __args: WasmType) -> *mut WasmType {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn construct_at_WasmType_52f0(__location: *mut WasmType, __args: WasmType) -> *mut WasmType {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn construct_at_WasmType_WasmType_WasmType_ptr(
    __location: *mut WasmType,
    __args: WasmType,
) -> *mut WasmType {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn construct_at_Destructor_489e(
    __location: *mut Arena_Destructor,
    __args: Arena_Destructor,
) -> *mut Arena_Destructor {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn construct_at_Segment_Segment_ref_Segment_ptr(
    __location: *mut Arena_Segment,
    __args: Arena_Segment,
) -> *mut Arena_Segment {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn construct_at_Binding_ptr_7490(__location: *mut *mut Binding, __args: *mut Binding) -> *mut *mut Binding {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn construct_at_Binding_ptr_7b0b(__location: *mut *mut Binding, __args: *mut Binding) -> *mut *mut Binding {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn construct_at_Binding_ptr_b9b5(__location: *mut *mut Binding, __args: *mut Binding) -> *mut *mut Binding {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn construct_at_Binding_Binding_ptr(__location: *mut Binding) -> *mut Binding {
    rt::new_at(__location, Binding::new())
}

#[inline]
pub unsafe fn construct_at_Expression_ptr_1ce3(
    __location: *mut *mut Expression,
    __args: *mut Expression,
) -> *mut *mut Expression {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn construct_at_Expression_ptr_614d(
    __location: *mut *mut Expression,
    __args: *mut Expression,
) -> *mut *mut Expression {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn construct_at_Expression_ptr_a0bc(
    __location: *mut *mut Expression,
    __args: *mut Expression,
) -> *mut *mut Expression {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn construct_at_Identifier_ptr_c607(
    __location: *mut *mut Identifier,
    __args: *mut Identifier,
) -> *mut *mut Identifier {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn construct_at_Identifier_ptr_87f4(
    __location: *mut *mut Identifier,
    __args: *mut Identifier,
) -> *mut *mut Identifier {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn construct_at_Node_ptr_58d6(__location: *mut *mut Node, __args: *mut Node) -> *mut *mut Node {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn construct_at_Node_ptr_Node_ptr_Node_ptr_ptr(
    __location: *mut *mut Node,
    __args: *mut Node,
) -> *mut *mut Node {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn construct_at_Node_ptr_ff37(__location: *mut *mut Node, __args: *mut Node) -> *mut *mut Node {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn construct_at_Node_ptr_32b9(__location: *mut *mut Node, __args: *mut Statement) -> *mut *mut Node {
    rt::new_at(__location, __args as *mut Node)
}

#[inline]
pub unsafe fn construct_at_NodeSpan_NodeSpan_NodeSpan_ptr(
    __location: *mut NodeSpan,
    __args: NodeSpan,
) -> *mut NodeSpan {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn construct_at_FunctionState_f526(
    __location: *mut Parser_FunctionState,
    __args: Parser_FunctionState,
) -> *mut Parser_FunctionState {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn construct_at_Scope_ptr_1504(__location: *mut *mut Scope, __args: *mut Scope) -> *mut *mut Scope {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn construct_at_Scope_ptr_323e(__location: *mut *mut Scope, __args: *mut Scope) -> *mut *mut Scope {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn construct_at_Scope_ptr_65b6(__location: *mut *mut Scope, __args: *mut Scope) -> *mut *mut Scope {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn construct_at_Scope_Scope_ptr(__location: *mut Scope) -> *mut Scope {
    rt::new_at(__location, Scope::new())
}

#[inline]
pub unsafe fn construct_at_AnnexBFunction_e53e(
    __location: *mut ScopeBuilder_AnnexBFunction,
    __args: *mut ScopeBuilder_AnnexBFunction,
) -> *mut ScopeBuilder_AnnexBFunction {
    rt::new_at(__location, *__args)
}

#[inline]
pub unsafe fn construct_at_PendingReference_9ba4(
    __location: *mut ScopeBuilder_PendingReference,
    __args: *mut ScopeBuilder_PendingReference,
) -> *mut ScopeBuilder_PendingReference {
    rt::new_at(__location, *__args)
}

#[inline]
pub unsafe fn construct_at_Statement_ptr_6276(
    __location: *mut *mut Statement,
    __args: *mut Statement,
) -> *mut *mut Statement {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn construct_at_Statement_ptr_Statement_ptr_ptr(__location: *mut *mut Statement) -> *mut *mut Statement {
    rt::new_at(__location, std::ptr::null_mut::<Statement>())
}

#[inline]
pub unsafe fn construct_at_Statement_ptr_4489(
    __location: *mut *mut Statement,
    __args: *mut Statement,
) -> *mut *mut Statement {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn construct_at_Statement_ptr_5bb1(
    __location: *mut *mut Statement,
    __args: *mut Statement,
) -> *mut *mut Statement {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn construct_at_SwitchCase_ptr_d6e8(
    __location: *mut *mut SwitchCase,
    __args: *mut SwitchCase,
) -> *mut *mut SwitchCase {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn construct_at_SwitchCase_ptr_d41a(
    __location: *mut *mut SwitchCase,
    __args: *mut SwitchCase,
) -> *mut *mut SwitchCase {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn construct_at_eb6b(
    __location: *mut *mut TemplateElement,
    __args: *mut TemplateElement,
) -> *mut *mut TemplateElement {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn construct_at_9825(
    __location: *mut *mut VariableDeclarator,
    __args: *mut VariableDeclarator,
) -> *mut *mut VariableDeclarator {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn construct_at_5f99(
    __location: *mut *mut VariableDeclarator,
    __args: *mut VariableDeclarator,
) -> *mut *mut VariableDeclarator {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn construct_at_5dd9(
    __location: *mut *mut VariableDeclarator,
    __args: *mut VariableDeclarator,
) -> *mut *mut VariableDeclarator {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn construct_at_52ec(
    __location: *mut __hash_node_const_Identifier_ptr_void_ptr,
    __args: usize,
    __args_3: allocator_2a07,
    __args_4: *const Identifier,
) -> *mut __hash_node_const_Identifier_ptr_void_ptr {
    __hash_node_const_Identifier_ptr_void_ptr::ctor_a0c5(__location, __args, __args_3, __args_4);
    __location
}

#[inline]
pub unsafe fn construct_at_ca45(
    __location: *mut __hash_node_Statement_ptr_void_ptr,
    __args: usize,
    __args_3: allocator_a2b0,
    __args_4: *mut Statement,
) -> *mut __hash_node_Statement_ptr_void_ptr {
    __hash_node_Statement_ptr_void_ptr::ctor_5502(__location, __args, __args_3, __args_4);
    __location
}

#[inline]
pub unsafe fn construct_at_588d(
    __location: *mut __hash_node_2135,
    __args: usize,
    __args_3: allocator_e982,
    __args_4: piecewise_construct_t,
    __args_5: __Cr_tuple_string_ref_3e9f0,
    __args_6: tuple,
) -> *mut __hash_node_2135 {
    __hash_node_2135::ctor_22b3(__location, __args, __args_3, __args_4, __args_5, __args_6);
    __location
}

#[inline]
pub unsafe fn construct_at_79bd(
    __location: *mut __hash_node_bf56,
    __args: usize,
    __args_3: allocator_5b20,
    __args_4: piecewise_construct_t,
    __args_5: tuple_string_view_ref,
    __args_6: tuple_BindingInfo_ref,
) -> *mut __hash_node_bf56 {
    __hash_node_bf56::ctor_d122(__location, __args, __args_3, __args_4, __args_5, __args_6);
    __location
}

#[inline]
pub unsafe fn construct_at_f579(
    __location: *mut __hash_node_425e,
    __args: usize,
    __args_3: allocator_a261,
    __args_4: piecewise_construct_t,
    __args_5: __Cr_tuple_u32_ref_08377,
    __args_6: tuple,
) -> *mut __hash_node_425e {
    __hash_node_425e::ctor_f8bd(__location, __args, __args_3, __args_4, __args_5, __args_6);
    __location
}

#[inline]
pub unsafe fn construct_at_e8ce(
    __location: *mut __hash_node_b13c,
    __args: usize,
    __args_3: allocator_62ed,
    __args_4: piecewise_construct_t,
    __args_5: __Cr_tuple_u32_ref_08377,
    __args_6: tuple,
) -> *mut __hash_node_b13c {
    __hash_node_b13c::ctor_1a84(__location, __args, __args_3, __args_4, __args_5, __args_6);
    __location
}

#[inline]
pub unsafe fn construct_at_856e(
    __location: *mut __hash_node_6bfd,
    __args: usize,
    __args_3: allocator_be7e,
    __args_4: piecewise_construct_t,
    __args_5: __Cr_tuple_u32_ref_08377,
    __args_6: tuple,
) -> *mut __hash_node_6bfd {
    __hash_node_6bfd::ctor_6f3f(__location, __args, __args_3, __args_4, __args_5, __args_6);
    __location
}

#[inline]
pub unsafe fn construct_at_1000(
    __location: *mut __hash_node_5706,
    __args: usize,
    __args_3: allocator_2a91,
    __args_4: *mut vector_Statement_ptr,
) -> *mut __hash_node_5706 {
    __hash_node_5706::ctor_d157(__location, __args, __args_3, __args_4);
    __location
}

#[inline]
pub unsafe fn construct_at_4bd2(
    __location: *mut __tree_node_3dba,
    __args: allocator_4725,
    __args_3: *mut string,
    __args_4: *mut SelectorRegistry_const_Program_Entry,
) -> *mut __tree_node_3dba {
    __tree_node_3dba::ctor_1467(__location, __args, __args_3, __args_4);
    __location
}

#[inline]
pub unsafe fn construct_at_a0ea(
    __location: *mut __tree_node_a8e6,
    __args: allocator_6a3b,
    __args_3: *mut string,
    __args_4: *mut SelectorRegistry_Generator_Entry,
) -> *mut __tree_node_a8e6 {
    __tree_node_a8e6::ctor_25c3(__location, __args, __args_3, __args_4);
    __location
}

#[inline]
pub unsafe fn construct_at_74b5(
    __location: *mut __tree_node_39d4,
    __args: allocator_2a65,
    __args_3: *mut string,
    __args_4: *mut SelectorRegistry_Mutator_Entry,
) -> *mut __tree_node_39d4 {
    __tree_node_39d4::ctor_c37a(__location, __args, __args_3, __args_4);
    __location
}

#[inline]
pub unsafe fn construct_at_6da1(
    __location: *mut __tree_node_baff,
    __args: allocator_2146,
    __args_3: piecewise_construct_t,
    __args_4: __Cr_tuple_string_ref_3e9f0,
    __args_5: tuple,
) -> *mut __tree_node_baff {
    __tree_node_baff::ctor_4615(__location, __args, __args_3, __args_4, __args_5);
    __location
}

#[inline]
pub unsafe fn construct_at_a892(
    __location: *mut __tree_node_7f6d,
    __args: allocator_3c13,
    __args_3: piecewise_construct_t,
    __args_4: __Cr_tuple_string_ref_7c4f5,
    __args_5: tuple,
) -> *mut __tree_node_7f6d {
    __tree_node_7f6d::ctor_5143(__location, __args, __args_3, __args_4, __args_5);
    __location
}

#[inline]
pub unsafe fn construct_at_9679(
    __location: *mut __tree_node_2050,
    __args: allocator_e372,
    __args_3: piecewise_construct_t,
    __args_4: __Cr_tuple_string_ref_3e9f0,
    __args_5: tuple,
) -> *mut __tree_node_2050 {
    __tree_node_2050::ctor_6e4a(__location, __args, __args_3, __args_4, __args_5);
    __location
}

#[inline]
pub unsafe fn construct_at_1be3(
    __location: *mut __tree_node_f73e,
    __args: allocator_ae49,
    __args_3: piecewise_construct_t,
    __args_4: crate::experimental::redline::copies::lib::tuple::tuple_string_view_ref,
    __args_5: tuple,
) -> *mut __tree_node_f73e {
    __tree_node_f73e::ctor_49cc(__location, __args, __args_3, __args_4, __args_5);
    __location
}

#[inline]
pub unsafe fn construct_at_ae37(
    __location: *mut __tree_node_87f1,
    __args: allocator_07da,
    __args_3: piecewise_construct_t,
    __args_4: tuple_usize_ref,
    __args_5: tuple,
) -> *mut __tree_node_87f1 {
    __tree_node_87f1::ctor_8e0e(__location, __args, __args_3, __args_4, __args_5);
    __location
}

#[inline]
pub unsafe fn construct_at_69e0(
    __location: *mut __tree_node_2f8d,
    __args: allocator_66a9,
    __args_3: piecewise_construct_t,
    __args_4: __Cr_tuple_usize_ref_70780,
    __args_5: tuple,
) -> *mut __tree_node_2f8d {
    __tree_node_2f8d::ctor_8c3b(__location, __args, __args_3, __args_4, __args_5);
    __location
}

#[inline]
pub unsafe fn construct_at_6425(
    __location: *mut __tree_node_string_void_ptr,
    __args: allocator___tree_node_string_void_ptr,
    __args_3: string_view,
) -> *mut __tree_node_string_void_ptr {
    __tree_node_string_void_ptr::ctor_8441(__location, __args, __args_3);
    __location
}

#[inline]
pub unsafe fn construct_at_ce23(
    __location: *mut __tree_node_u32_void_ptr,
    __args: allocator___tree_node_u32_void_ptr,
    __args_3: u32,
) -> *mut __tree_node_u32_void_ptr {
    __tree_node_u32_void_ptr::ctor_4d95(__location, __args, __args_3);
    __location
}

#[inline]
pub unsafe fn construct_at_51c8(__location: *mut pair_d135, __args: pair_d135) -> *mut pair_d135 {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn construct_at_c9e3(
    __location: *mut __Cr_pair_const_Node_ptr_Node_ptr_d12f7,
    __args: *mut Node,
    __args_3: *mut Node,
) -> *mut __Cr_pair_const_Node_ptr_Node_ptr_d12f7 {
    rt::new_at(__location, __Cr_pair_const_Node_ptr_Node_ptr_d12f7::new_Node_ptr_ref_Node_ptr_0(__args, __args_3))
}

#[inline]
pub unsafe fn construct_at_3da6(
    __location: *mut __Cr_pair_const_Node_ptr_Node_ptr_d12f7,
    __args: __Cr_pair_const_Node_ptr_Node_ptr_d12f7,
) -> *mut __Cr_pair_const_Node_ptr_Node_ptr_d12f7 {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn construct_at_c448(
    __location: *mut __Cr_pair_const_Node_ptr_Node_ptr_7c215,
    __args: *mut Node,
    __args_3: *mut Node,
) -> *mut __Cr_pair_const_Node_ptr_Node_ptr_7c215 {
    rt::new_at(__location, __Cr_pair_const_Node_ptr_Node_ptr_7c215::new_Node_ptr_ref_Node_ptr_0(__args, __args_3))
}

#[inline]
pub unsafe fn construct_at_3e82(
    __location: *mut __Cr_pair_const_Node_ptr_Node_ptr_7c215,
    __args: __Cr_pair_const_Node_ptr_Node_ptr_7c215,
) -> *mut __Cr_pair_const_Node_ptr_Node_ptr_7c215 {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn construct_at_82ae(
    __location: *mut pair_const_string_Action,
    __args: piecewise_construct_t,
    __args_3: __Cr_tuple_string_ref_3e9f0,
    __args_4: tuple,
) -> *mut pair_const_string_Action {
    pair_const_string_Action::ctor_string_ref(__location, __args, __args_3, __args_4);
    __location
}

#[inline]
pub unsafe fn construct_at_bbe7(
    __location: *mut __Cr_pair_const_string_Entry_2a43b,
    __args: *mut string,
    __args_3: *mut SelectorRegistry_const_Program_Entry,
) -> *mut __Cr_pair_const_string_Entry_2a43b {
    __Cr_pair_const_string_Entry_2a43b::ctor_string_ref_Entry_0(__location, __args, __args_3);
    __location
}

#[inline]
pub unsafe fn construct_at_2f1d(
    __location: *mut __Cr_pair_const_string_Entry_cdd78,
    __args: *mut string,
    __args_3: *mut SelectorRegistry_Generator_Entry,
) -> *mut __Cr_pair_const_string_Entry_cdd78 {
    __Cr_pair_const_string_Entry_cdd78::ctor_string_ref_Entry_0(__location, __args, __args_3);
    __location
}

#[inline]
pub unsafe fn construct_at_bd46(
    __location: *mut __Cr_pair_const_string_Entry_90ce0,
    __args: *mut string,
    __args_3: *mut SelectorRegistry_Mutator_Entry,
) -> *mut __Cr_pair_const_string_Entry_90ce0 {
    __Cr_pair_const_string_Entry_90ce0::ctor_string_ref_Entry_0(__location, __args, __args_3);
    __location
}

#[inline]
pub unsafe fn construct_at_92c3(
    __location: *mut pair_const_string_map_string_usize,
    __args: piecewise_construct_t,
    __args_3: __Cr_tuple_string_ref_3e9f0,
    __args_4: tuple,
) -> *mut pair_const_string_map_string_usize {
    pair_const_string_map_string_usize::ctor_string_ref(__location, __args, __args_3, __args_4);
    __location
}

#[inline]
pub unsafe fn construct_at_33ae(
    __location: *mut pair_const_string_string,
    __args: piecewise_construct_t,
    __args_3: __Cr_tuple_string_ref_7c4f5,
    __args_4: tuple,
) -> *mut pair_const_string_string {
    pair_const_string_string::__Cr_ctor_string_ref_piecewise_construct_t_tuple_string_ref_tuple_21_ee84e(
        __location, __args, __args_3, __args_4,
    );
    __location
}

#[inline]
pub unsafe fn construct_at_41d8(
    __location: *mut pair_const_string_vector_Hit,
    __args: piecewise_construct_t,
    __args_3: __Cr_tuple_string_ref_3e9f0,
    __args_4: tuple,
) -> *mut pair_const_string_vector_Hit {
    pair_const_string_vector_Hit::ctor_string_ref(__location, __args, __args_3, __args_4);
    __location
}

#[inline]
pub unsafe fn construct_at_3d3a(
    __location: *mut pair_const_string_view_i32,
    __args: piecewise_construct_t,
    __args_3: crate::experimental::redline::copies::lib::tuple::tuple_string_view_ref,
    __args_4: tuple,
) -> *mut pair_const_string_view_i32 {
    rt::new_at(__location, pair_const_string_view_i32::new_string_view_ref(__args, __args_3, __args_4))
}

#[inline]
pub unsafe fn construct_at_27a1(
    __location: *mut pair_const_string_view_BindingInfo,
    __args: piecewise_construct_t,
    __args_3: tuple_string_view_ref,
    __args_4: tuple_BindingInfo_ref,
) -> *mut pair_const_string_view_BindingInfo {
    rt::new_at(
        __location,
        pair_const_string_view_BindingInfo::new_string_view_ref_BindingInfo_ref(__args, __args_3, __args_4),
    )
}

#[inline]
pub unsafe fn construct_at_8024(
    __location: *mut pair_const_string_view_Binding_ptr,
    __args: string_view,
    __args_3: *mut Binding,
) -> *mut pair_const_string_view_Binding_ptr {
    rt::new_at(__location, pair_const_string_view_Binding_ptr::new_string_view_ref_Binding_ptr_0(__args, __args_3))
}

#[inline]
pub unsafe fn construct_at_7bab(
    __location: *mut pair_const_string_view_Binding_ptr,
    __args: *mut pair_const_string_view_Binding_ptr,
) -> *mut pair_const_string_view_Binding_ptr {
    rt::new_at(__location, *__args)
}

#[inline]
pub unsafe fn construct_at_e87c(
    __location: *mut pair_const_u32_i32,
    __args: piecewise_construct_t,
    __args_3: __Cr_tuple_u32_ref_08377,
    __args_4: tuple,
) -> *mut pair_const_u32_i32 {
    rt::new_at(__location, pair_const_u32_i32::new_u32_ref(__args, __args_3, __args_4))
}

#[inline]
pub unsafe fn construct_at_01ec(
    __location: *mut pair_const_u32_vector_usize,
    __args: piecewise_construct_t,
    __args_3: __Cr_tuple_u32_ref_08377,
    __args_4: tuple,
) -> *mut pair_const_u32_vector_usize {
    rt::new_at(__location, pair_const_u32_vector_usize::new_u32_ref(__args, __args_3, __args_4))
}

#[inline]
pub unsafe fn construct_at_f259(
    __location: *mut pair_const_usize_SignatureInfo,
    __args: piecewise_construct_t,
    __args_3: tuple_usize_ref,
    __args_4: tuple,
) -> *mut pair_const_usize_SignatureInfo {
    pair_const_usize_SignatureInfo::ctor_usize_ref(__location, __args, __args_3, __args_4);
    __location
}

#[inline]
pub unsafe fn construct_at_c223(
    __location: *mut pair_const_usize_vector_usize,
    __args: piecewise_construct_t,
    __args_3: __Cr_tuple_usize_ref_70780,
    __args_4: tuple,
) -> *mut pair_const_usize_vector_usize {
    rt::new_at(
        __location,
        pair_const_usize_vector_usize::__Cr_new_usize_ref_piecewise_construct_t_tuple_usize_ref_tuple_213_20a4a(
            __args, __args_3, __args_4,
        ),
    )
}

#[inline]
pub unsafe fn construct_at_a601(
    __location: *mut pair_Slot_Statement_ptr,
    __args: *const Builder_Slot,
    __args_3: *mut Statement,
) -> *mut pair_Slot_Statement_ptr {
    rt::new_at(__location, pair_Slot_Statement_ptr::new_Slot_ref_Statement_ptr_ref_0(__args, __args_3))
}

#[inline]
pub unsafe fn construct_at_9b42(
    __location: *mut pair_Slot_Statement_ptr,
    __args: *const Builder_Slot,
    __args_3: *mut Statement,
) -> *mut pair_Slot_Statement_ptr {
    rt::new_at(__location, pair_Slot_Statement_ptr::new_Slot_ref_Statement_ptr_0(__args, __args_3))
}

#[inline]
pub unsafe fn construct_at_d3e1(
    __location: *mut pair_Slot_Statement_ptr,
    __args: *mut pair_Slot_Statement_ptr,
) -> *mut pair_Slot_Statement_ptr {
    rt::new_at(__location, *__args)
}

#[inline]
pub unsafe fn construct_at_2eda(
    __location: *mut pair_Scope_ptr_2fdb,
    __args: piecewise_construct_t,
    __args_3: tuple_Scope_ptr_ref,
    __args_4: tuple,
) -> *mut pair_Scope_ptr_2fdb {
    rt::new_at(__location, pair_Scope_ptr_2fdb::new_Scope_ptr_ref(__args, __args_3, __args_4))
}

#[inline]
pub unsafe fn construct_at_ea50(
    __location: *mut pair_Scope_ptr_2fdb,
    __args: *mut pair_Scope_ptr_2fdb,
) -> *mut pair_Scope_ptr_2fdb {
    rt::new_at(__location, pair_Scope_ptr_2fdb::new(__args))
}

#[inline]
pub unsafe fn construct_at_197a(
    __location: *mut pair_const_Scope_ptr_e19f,
    __args: piecewise_construct_t,
    __args_3: tuple_Scope_ptr_ref,
    __args_4: tuple,
) -> *mut pair_const_Scope_ptr_e19f {
    rt::new_at(__location, pair_const_Scope_ptr_e19f::new_Scope_ptr_ref(__args, __args_3, __args_4))
}

#[inline]
pub unsafe fn construct_at_7048(
    __location: *mut pair_const_Scope_ptr_e19f,
    __args: *mut pair_const_Scope_ptr_e19f,
) -> *mut pair_const_Scope_ptr_e19f {
    rt::new_at(__location, pair_const_Scope_ptr_e19f::new(__args))
}

#[inline]
pub unsafe fn construct_at_pair_string_f64_dff5(
    __location: *mut pair_string_f64,
    __args: *const string,
    __args_3: *const f64,
) -> *mut pair_string_f64 {
    pair_string_f64::ctor_9b43(__location, __args, __args_3);
    __location
}

#[inline]
pub unsafe fn construct_at_pair_string_f64_1039(
    __location: *mut pair_string_f64,
    __args: *const string,
    __args_3: *mut f64,
) -> *mut pair_string_f64 {
    pair_string_f64::ctor_string_ref_f64_0(__location, __args, __args_3);
    __location
}

#[inline]
pub unsafe fn construct_at_pair_string_f64_a30c(
    __location: *mut pair_string_f64,
    __args: *mut string,
    __args_3: *mut f64,
) -> *mut pair_string_f64 {
    pair_string_f64::ctor_string_f64_ref_0(__location, __args, __args_3);
    __location
}

#[inline]
pub unsafe fn construct_at_68e7(
    __location: *mut pair_string_JsonValue,
    __args: *const pair_string_JsonValue,
) -> *mut pair_string_JsonValue {
    pair_string_JsonValue::__Cr_ctor_pair_string_JsonValue_ref_9fda3(__location, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_3080(
    __location: *mut pair_string_JsonValue,
    __args: *mut pair_string_JsonValue,
) -> *mut pair_string_JsonValue {
    pair_string_JsonValue::__Cr_ctor_pair_string_JsonValue_ref_bed9e(__location, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_1d93(
    __location: *mut pair_string_JsonValue,
    __args: *mut string,
    __args_3: *mut JsonValue,
) -> *mut pair_string_JsonValue {
    pair_string_JsonValue::ctor_string_JsonValue_0(__location, __args, __args_3);
    __location
}

#[inline]
pub unsafe fn construct_at_ea00(
    __location: *mut pair_string_string,
    __args: *const [i8; 6],
    __args_3: *const [i8; 1],
) -> *mut pair_string_string {
    pair_string_string::__Cr_ctor_i8_array_ref_i8_array_ref_0_i8_array_ref_i8_array_ref_155_96477(
        __location, __args, __args_3,
    );
    __location
}

#[inline]
pub unsafe fn construct_at_046f(
    __location: *mut pair_string_string,
    __args: *const [i8; 7],
    __args_3: *const string,
) -> *mut pair_string_string {
    pair_string_string::__Cr_ctor_i8_array_ref_string_ref_0_i8_array_ref_string_ref_155_a9099(
        __location, __args, __args_3,
    );
    __location
}

#[inline]
pub unsafe fn construct_at_07e9(
    __location: *mut pair_string_string,
    __args: *const [i8; 9],
    __args_3: *mut string,
) -> *mut pair_string_string {
    pair_string_string::__Cr_ctor_i8_array_ref_string_ref_0_i8_array_ref_string_ref_155_2ddeb(
        __location, __args, __args_3,
    );
    __location
}

#[inline]
pub unsafe fn construct_at_da5f(
    __location: *mut pair_string_string,
    __args: *const i8,
    __args_3: *mut *const i8,
) -> *mut pair_string_string {
    pair_string_string::ctor_i8_ptr_ref_i8_ptr_ref_0(__location, __args, __args_3);
    __location
}

#[inline]
pub unsafe fn construct_at_394e(
    __location: *mut pair_string_string,
    __args: *const string,
    __args_3: *mut string,
) -> *mut pair_string_string {
    pair_string_string::ctor_string_ref_string_ref_0(__location, __args, __args_3);
    __location
}

#[inline]
pub unsafe fn construct_at_2c14(
    __location: *mut pair_string_string,
    __args: *const string,
    __args_3: *mut string,
) -> *mut pair_string_string {
    pair_string_string::ctor_string_ref_string_0(__location, __args, __args_3);
    __location
}

#[inline]
pub unsafe fn construct_at_4a0e(
    __location: *mut pair_string_string,
    __args: *mut string,
    __args_3: *mut string,
) -> *mut pair_string_string {
    pair_string_string::__Cr_ctor_string_string_0_string_ref_string_ref_155_ca5de(__location, __args, __args_3);
    __location
}

#[inline]
pub unsafe fn construct_at_bb40(
    __location: *mut pair_string_view_bool,
    __args: string_view,
    __args_3: bool,
) -> *mut pair_string_view_bool {
    rt::new_at(__location, pair_string_view_bool::new_string_view_ref_bool_ref_0(__args, __args_3))
}

#[inline]
pub unsafe fn construct_at_6899(
    __location: *mut pair_string_view_i32,
    __args: *const pair_string_view_i32,
) -> *mut pair_string_view_i32 {
    rt::new_at(__location, *__args)
}

#[inline]
pub unsafe fn construct_at_3f0b(
    __location: *mut pair_string_view_i32,
    __args: string_view,
    __args_3: i32,
) -> *mut pair_string_view_i32 {
    rt::new_at(
        __location,
        pair_string_view_i32::__Cr_new_string_view_ref_i32_0_string_view_ref_i32_ref_155_5f569(__args, __args_3),
    )
}

#[inline]
pub unsafe fn construct_at_3281(
    __location: *mut pair_string_view_i32,
    __args: string_view,
    __args_3: i32,
) -> *mut pair_string_view_i32 {
    rt::new_at(
        __location,
        pair_string_view_i32::__Cr_new_string_view_ref_i32_0_string_view_ref_i32_ref_155_3861e(__args, __args_3),
    )
}

#[inline]
pub unsafe fn construct_at_3af6(
    __location: *mut pair_string_view_Binding_ptr,
    __args: string_view,
    __args_3: *mut Binding,
) -> *mut pair_string_view_Binding_ptr {
    rt::new_at(__location, pair_string_view_Binding_ptr::new_string_view_ref_Binding_ptr_0(__args, __args_3))
}

#[inline]
pub unsafe fn construct_at_e2fc(
    __location: *mut pair_string_view_Binding_ptr,
    __args: *mut pair_string_view_Binding_ptr,
) -> *mut pair_string_view_Binding_ptr {
    rt::new_at(__location, *__args)
}

#[inline]
pub unsafe fn construct_at_0ec0(
    __location: *mut pair_string_view_Expression_ptr,
    __args: string_view,
    __args_3: *mut Expression,
) -> *mut pair_string_view_Expression_ptr {
    rt::new_at(__location, pair_string_view_Expression_ptr::new_string_view_ref_7102(__args, __args_3))
}

#[inline]
pub unsafe fn construct_at_825b(
    __location: *mut pair_string_view_string_view,
    __args: *const pair_string_view_string_view,
) -> *mut pair_string_view_string_view {
    rt::new_at(__location, *__args)
}

#[inline]
pub unsafe fn construct_at_pair_u32_f64_124f(__location: *mut pair_u32_f64, __args: pair_u32_f64) -> *mut pair_u32_f64 {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn construct_at_pair_u32_f64_u32_5bb1(
    __location: *mut pair_u32_f64,
    __args: u32,
    __args_3: f64,
) -> *mut pair_u32_f64 {
    rt::new_at(__location, pair_u32_f64::new_u32_f64_ref_0(__args, __args_3))
}

#[inline]
pub unsafe fn construct_at_ProgramPtr_1efb(__location: *mut ProgramPtr, __args: ProgramPtr) -> *mut ProgramPtr {
    rt::new_at(__location, ProgramPtr::__Cr_new_ProgramPtr_ref_06f42(__args))
}

#[inline]
pub unsafe fn construct_at_string_ptr_9be4(__location: *mut *mut string, __args: *mut string) -> *mut *mut string {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn construct_at_string_ptr_5af2(__location: *mut *mut string, __args: *mut string) -> *mut *mut string {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn __Cr_construct_at_string_i8_array_ref_string_ptr_string_ptr_i8_array_ref_35_b6998(
    __location: *mut string,
    __args: *const [i8; 23],
) -> *mut string {
    string::ctor_0(__location, __args as *const i8, rt::zeroed!(allocator_i8));
    __location
}

#[inline]
pub unsafe fn __Cr_construct_at_string_i8_array_ref_string_ptr_string_ptr_i8_array_ref_35_910db(
    __location: *mut string,
    __args: *const [i8; 24],
) -> *mut string {
    string::ctor_0(__location, __args as *const i8, rt::zeroed!(allocator_i8));
    __location
}

#[inline]
pub unsafe fn construct_at_string_i8_ptr_ref_string_ptr(__location: *mut string, __args: *const i8) -> *mut string {
    string::ctor_0(__location, __args, rt::zeroed!(allocator_i8));
    __location
}

#[inline]
pub unsafe fn construct_at_string_4dae(__location: *mut string, __args: string_view) -> *mut string {
    string::ctor_string_view_0(__location, __args, rt::zeroed!(allocator_i8));
    __location
}

#[inline]
pub unsafe fn construct_at_string_string_view_string_ptr(__location: *mut string, __args: string_view) -> *mut string {
    string::ctor_string_view_0(__location, __args, rt::zeroed!(allocator_i8));
    __location
}

#[inline]
pub unsafe fn construct_at_string_view_0417(__location: *mut string_view, __args: *const i8) -> *mut string_view {
    rt::new_at(__location, string_view::__Cr_new_i8_ptr_1bb49(__args))
}

#[inline]
pub unsafe fn construct_at_thread_Lambda_thread_ptr(
    __location: *mut thread,
    __args: *mut Harness_Run_Lambda,
) -> *mut thread {
    thread::__Cr_ctor_Lambda_0_Lambda_ref_218_cd37b(__location, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_thread_thread_thread_ptr(__location: *mut thread, __args: *mut thread) -> *mut thread {
    rt::new_at(__location, thread::new_thread_ref(__args))
}

#[inline]
pub unsafe fn construct_at_26fd(
    __location: *mut unique_ptr_Generator,
    __args: *mut unique_ptr_Generator,
) -> *mut unique_ptr_Generator {
    rt::new_at(__location, unique_ptr_Generator::new(__args))
}

#[inline]
pub unsafe fn construct_at_594a(
    __location: *mut unique_ptr_Mutator,
    __args: *mut unique_ptr_Mutator,
) -> *mut unique_ptr_Mutator {
    rt::new_at(__location, unique_ptr_Mutator::new(__args))
}

#[inline]
pub unsafe fn construct_at_18eb(
    __location: *mut unique_ptr_Reducer,
    __args: *mut unique_ptr_Reducer,
) -> *mut unique_ptr_Reducer {
    rt::new_at(__location, unique_ptr_Reducer::new(__args))
}

#[inline]
pub unsafe fn construct_at_c0ed(
    __location: *mut unique_ptr_Worker,
    __args: *mut unique_ptr_Worker,
) -> *mut unique_ptr_Worker {
    rt::new_at(__location, unique_ptr_Worker::new(__args))
}

#[inline]
pub unsafe fn construct_at_df28(
    __location: *mut *mut vector_ArgSpec,
    __args: *mut vector_ArgSpec,
) -> *mut *mut vector_ArgSpec {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn construct_at_b6bb(
    __location: *mut *mut vector_ArgSpec,
    __args: *mut vector_ArgSpec,
) -> *mut *mut vector_ArgSpec {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn construct_at_vector_ArgSpec_13ed(
    __location: *mut vector_ArgSpec,
    __args: *mut vector_ArgSpec,
) -> *mut vector_ArgSpec {
    rt::new_at(__location, vector_ArgSpec::new_vector_ArgSpec_ref(__args))
}

#[inline]
pub unsafe fn construct_at_77de(
    __location: *mut vector_Expression_ptr,
    __args: *mut vector_Expression_ptr,
) -> *mut vector_Expression_ptr {
    rt::new_at(__location, vector_Expression_ptr::new_vector_Expression_ptr_ref(__args))
}

#[inline]
pub unsafe fn construct_at_ee23(
    __location: *mut *mut vector_Statement_ptr,
    __args: *mut vector_Statement_ptr,
) -> *mut *mut vector_Statement_ptr {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn construct_at_c6f1(
    __location: *mut vector_Statement_ptr,
    __args: *const vector_Statement_ptr,
) -> *mut vector_Statement_ptr {
    vector_Statement_ptr::ctor(__location, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_2dcb(
    __location: *mut vector_Statement_ptr,
    __args: *mut vector_Statement_ptr,
) -> *mut vector_Statement_ptr {
    vector_Statement_ptr::ctor(__location, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_5e0c(__location: *mut vector_Statement_ptr) -> *mut vector_Statement_ptr {
    rt::new_at(__location, vector_Statement_ptr::new())
}

#[inline]
pub unsafe fn construct_at_fdae(
    __location: *mut vector_Statement_ptr,
    __args: *mut vector_Statement_ptr,
) -> *mut vector_Statement_ptr {
    rt::new_at(__location, vector_Statement_ptr::new_vector_Statement_ptr_ref(__args))
}

#[inline]
pub unsafe fn construct_at_vector_usize_4cce(
    __location: *mut vector_usize,
    __args: *mut vector_usize,
) -> *mut vector_usize {
    rt::new_at(__location, vector_usize::new_vector_usize_ref(__args))
}

#[inline]
pub unsafe fn __construct_at_Accessor_Accessor_Accessor_ptr(
    __location: *mut GenReturnOverride_Accessor,
    __args: *mut GenReturnOverride_Accessor,
) -> *mut GenReturnOverride_Accessor {
    construct_at_Accessor_Accessor_Accessor_ptr(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_Candidate_9f7e(
    __location: *mut CodeGen_BooleanMethodCall_Candidate,
    __args: *mut CodeGen_BooleanMethodCall_Candidate,
) -> *mut CodeGen_BooleanMethodCall_Candidate {
    construct_at_Candidate_28a8(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_Receiver_Receiver_Receiver_ptr(
    __location: *mut GenReturnOverride_Receiver,
    __args: GenReturnOverride_Receiver,
) -> *mut GenReturnOverride_Receiver {
    construct_at_Receiver_Receiver_Receiver_ptr(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_db26(__location: *mut *const ViewInfo, __args: *const ViewInfo) -> *mut *const ViewInfo {
    construct_at_41f8(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_3b7b(
    __location: *mut *const BuiltinGlobal,
    __args: *const BuiltinGlobal,
) -> *mut *const BuiltinGlobal {
    construct_at_8e57(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_d2d2(
    __location: *mut *const Component,
    __args: *const Component,
) -> *mut *const Component {
    construct_at_0c25(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_aecf(__location: *mut *const KnownKey, __args: *const KnownKey) -> *mut *const KnownKey {
    construct_at_a40a(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_8e0b(
    __location: *mut *const PrivateName,
    __args: *const PrivateName,
) -> *mut *const PrivateName {
    construct_at_b9a1(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_39cf(__location: *mut *const Program, __args: *const Program) -> *mut *const Program {
    construct_at_9aa2(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_54e5(__location: *mut *const Tunable, __args: *mut Tunable) -> *mut *const Tunable {
    construct_at_5aad(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_6958(__location: *mut *const Variable, __args: *const Variable) -> *mut *const Variable {
    construct_at_82d1(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_7400(__location: *mut *const Binding, __args: *mut Binding) -> *mut *const Binding {
    construct_at_3626(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_d95c(
    __location: *mut *const Identifier,
    __args: *const Identifier,
) -> *mut *const Identifier {
    construct_at_22be(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_const_Node_ptr_b77c(__location: *mut *const Node, __args: *mut Node) -> *mut *const Node {
    construct_at_const_Node_ptr_9b91(__location, __args)
}

#[inline]
pub unsafe fn __Cr___construct_at_Slot_Slot_Slot_ptr_Slot_ptr_Slot_ref_42_3c2c7(
    __location: *mut ExpressionSimplifier_Slot,
    __args: ExpressionSimplifier_Slot,
) -> *mut ExpressionSimplifier_Slot {
    __Cr_construct_at_Slot_Slot_Slot_ptr_Slot_ptr_Slot_ref_35_8d868(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_FileResult_FileResult_ptr(__location: *mut FileResult) -> *mut FileResult {
    construct_at_FileResult_FileResult_ptr(__location)
}

#[inline]
pub unsafe fn __construct_at_Hit_Hit_Hit_ptr(__location: *mut Hit, __args: *mut Hit) -> *mut Hit {
    construct_at_Hit_Hit_Hit_ptr(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_HostObject_ac79(
    __location: *mut HostObject,
    __args: *const HostObject,
) -> *mut HostObject {
    construct_at_HostObject_f7f2(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_Param_Param_Param_ptr(__location: *mut Param, __args: *mut Param) -> *mut Param {
    construct_at_Param_Param_Param_ptr(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_RarityState_eea5(
    __location: *mut RarityState,
    __args: *const RarityState_Params,
) -> *mut RarityState {
    construct_at_RarityState_68d2(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_Entry_Entry_Entry_ptr(
    __location: *mut RarityState_Entry,
    __args: RarityState_Entry,
) -> *mut RarityState_Entry {
    construct_at_Entry_Entry_Entry_ptr(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_Rule_Rule_ref_Rule_ptr(__location: *mut Rule, __args: *const Rule) -> *mut Rule {
    construct_at_Rule_Rule_ref_Rule_ptr(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_Rule_Rule_Rule_ptr(__location: *mut Rule, __args: *mut Rule) -> *mut Rule {
    construct_at_Rule_Rule_Rule_ptr(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_ViewInfo_4e93(__location: *mut ViewInfo, __args: *const ViewInfo) -> *mut ViewInfo {
    construct_at_ViewInfo_a8dc(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_Global_Global_Global_ptr(
    __location: *mut WasmBuilder_Global,
    __args: WasmBuilder_Global,
) -> *mut WasmBuilder_Global {
    construct_at_Global_Global_Global_ptr(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_ac54(
    __location: *mut AmplifyStrategyInfo,
    __args: *const AmplifyStrategyInfo,
) -> *mut AmplifyStrategyInfo {
    construct_at_05b4(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_MemberSlot_2452(
    __location: *mut Builder_MemberSlot,
    __args: Builder_MemberSlot,
) -> *mut Builder_MemberSlot {
    construct_at_MemberSlot_f1de(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_MemberSlot_0fd8(
    __location: *mut Builder_MemberSlot,
    __args: Builder_MemberSlot,
) -> *mut Builder_MemberSlot {
    construct_at_MemberSlot_b256(__location, __args)
}

#[inline]
pub unsafe fn __Cr___construct_at_Slot_Slot_Slot_ptr_Slot_ptr_Slot_ref_42_55bea(
    __location: *mut Builder_Slot,
    __args: *mut Builder_Slot,
) -> *mut Builder_Slot {
    __Cr_construct_at_Slot_Slot_Slot_ptr_Slot_ptr_Slot_ref_35_ca658(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_BuiltinFunction_5d57(
    __location: *mut BuiltinFunction,
    __args: *const BuiltinFunction,
) -> *mut BuiltinFunction {
    construct_at_BuiltinFunction_d721(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_BuiltinFunction_0a2c(
    __location: *mut BuiltinFunction,
    __args: *mut BuiltinFunction,
) -> *mut BuiltinFunction {
    construct_at_BuiltinFunction_da48(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_BuiltinGlobal_89ff(
    __location: *mut BuiltinGlobal,
    __args: *const BuiltinGlobal,
) -> *mut BuiltinGlobal {
    construct_at_BuiltinGlobal_fb4a(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_BuiltinGlobal_1a31(
    __location: *mut BuiltinGlobal,
    __args: *mut BuiltinGlobal,
) -> *mut BuiltinGlobal {
    construct_at_BuiltinGlobal_76f1(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_BuiltinType_9c4f(
    __location: *mut BuiltinType,
    __args: *const BuiltinType,
) -> *mut BuiltinType {
    construct_at_BuiltinType_b0bf(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_BuiltinType_171f(
    __location: *mut BuiltinType,
    __args: *mut BuiltinType,
) -> *mut BuiltinType {
    construct_at_BuiltinType_7c13(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_CaptureTrigger_e2c1(
    __location: *mut CaptureTrigger,
    __args: CaptureTrigger,
) -> *mut CaptureTrigger {
    construct_at_CaptureTrigger_e34a(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_Member_Member_ref_Member_ptr(
    __location: *mut ClassMemberPlan_Member,
    __args: *const ClassMemberPlan_Member,
) -> *mut ClassMemberPlan_Member {
    construct_at_Member_Member_ref_Member_ptr(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_Region_Region_Region_ptr(
    __location: *mut CoverageMap_Region,
    __args: CoverageMap_Region,
) -> *mut CoverageMap_Region {
    construct_at_Region_Region_Region_ptr(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_WatchRun_WatchRun_WatchRun_ptr(
    __location: *mut CoverageMap_WatchRun,
    __args: CoverageMap_WatchRun,
) -> *mut CoverageMap_WatchRun {
    construct_at_WatchRun_WatchRun_WatchRun_ptr(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_DiscoveredApi_3487(
    __location: *mut DiscoveredApi,
    __args: *mut DiscoveredApi,
) -> *mut DiscoveredApi {
    construct_at_DiscoveredApi_8354(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_DiscoveredMember_442f(
    __location: *mut DiscoveredMember,
    __args: *mut DiscoveredMember,
) -> *mut DiscoveredMember {
    construct_at_DiscoveredMember_f134(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_EnumList_EnumList_EnumList_ptr(
    __location: *mut EnumList,
    __args: *mut EnumList,
) -> *mut EnumList {
    construct_at_EnumList_EnumList_EnumList_ptr(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_2695(
    __location: *mut Environment_DiscoveredSignatureEntry,
    __args: *mut Environment_DiscoveredSignatureEntry,
) -> *mut Environment_DiscoveredSignatureEntry {
    construct_at_e8bc(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_ExploreArg_5cb9(
    __location: *mut ExploreArg,
    __args: *const ExploreArg,
) -> *mut ExploreArg {
    construct_at_ExploreArg_86af(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_ExploreArg_5367(__location: *mut ExploreArg, __args: *mut ExploreArg) -> *mut ExploreArg {
    construct_at_ExploreArg_c7b4(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_ExploreProbe_6bef(
    __location: *mut ExploreProbe,
    __args: *mut ExploreProbe,
) -> *mut ExploreProbe {
    construct_at_ExploreProbe_a0aa(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_TargetFlagEntry_47e3(
    __location: *mut Fuzzer_TargetFlagEntry,
    __args: *mut Fuzzer_TargetFlagEntry,
) -> *mut Fuzzer_TargetFlagEntry {
    construct_at_TargetFlagEntry_4781(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_GenContext_c1c1(__location: *mut GenContext, __args: *mut GenContext) -> *mut GenContext {
    construct_at_GenContext_8fcd(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_Generator_ptr_5bb4(
    __location: *mut *mut Generator,
    __args: *mut Generator,
) -> *mut *mut Generator {
    construct_at_Generator_ptr_9f55(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_Generator_ptr_527b(
    __location: *mut *mut Generator,
    __args: *mut Generator,
) -> *mut *mut Generator {
    construct_at_Generator_ptr_db02(__location, __args)
}

#[inline]
pub unsafe fn __Cr___construct_at_JsType_JsType_ref_JsType_ptr_JsType_ptr_JsType_ref_42_04c10(
    __location: *mut JsType,
    __args: JsType,
) -> *mut JsType {
    __Cr_construct_at_JsType_JsType_ref_JsType_ptr_JsType_ptr_JsType_ref_35_47be1(__location, __args)
}

#[inline]
pub unsafe fn __Cr___construct_at_JsType_JsType_ref_JsType_ptr_JsType_ptr_JsType_ref_42_7c132(
    __location: *mut JsType,
    __args: JsType,
) -> *mut JsType {
    __Cr_construct_at_JsType_JsType_ref_JsType_ptr_JsType_ptr_JsType_ref_35_95bb6(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_JsType_JsType_JsType_ptr(__location: *mut JsType, __args: JsType) -> *mut JsType {
    construct_at_JsType_JsType_JsType_ptr(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_JsonValue_fc48(__location: *mut JsonValue, __args: *const JsonValue) -> *mut JsonValue {
    construct_at_JsonValue_5a27(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_JsonValue_JsonValue_ptr(__location: *mut JsonValue) -> *mut JsonValue {
    construct_at_JsonValue_JsonValue_ptr(__location)
}

#[inline]
pub unsafe fn __construct_at_JsonValue_f16f(__location: *mut JsonValue, __args: *mut JsonValue) -> *mut JsonValue {
    construct_at_JsonValue_2a01(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_KnownKey_84fc(__location: *mut KnownKey, __args: *const KnownKey) -> *mut KnownKey {
    construct_at_KnownKey_068d(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_Mutator_ptr_d7ae(
    __location: *mut *mut Mutator,
    __args: *mut Mutator,
) -> *mut *mut Mutator {
    construct_at_Mutator_ptr_584f(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_Mutator_ptr_97a9(
    __location: *mut *mut Mutator,
    __args: *mut Mutator,
) -> *mut *mut Mutator {
    construct_at_Mutator_ptr_1ba3(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_OptionsBag_f682(__location: *mut OptionsBag, __args: *mut OptionsBag) -> *mut OptionsBag {
    construct_at_OptionsBag_5f31(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_PrivateName_cc2e(
    __location: *mut PrivateName,
    __args: *const PrivateName,
) -> *mut PrivateName {
    construct_at_PrivateName_eb79(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_Reducer_ptr_a0d6(
    __location: *mut *mut Reducer,
    __args: *mut Reducer,
) -> *mut *mut Reducer {
    construct_at_Reducer_ptr_372c(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_Reducer_ptr_b17e(
    __location: *mut *mut Reducer,
    __args: *mut Reducer,
) -> *mut *mut Reducer {
    construct_at_Reducer_ptr_a108(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_Tunable_ptr_9db3(
    __location: *mut *mut Tunable,
    __args: *mut Tunable,
) -> *mut *mut Tunable {
    construct_at_Tunable_ptr_8561(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_Variable_cfc7(__location: *mut Variable, __args: *const Variable) -> *mut Variable {
    construct_at_Variable_ec59(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_Variable_Variable_Variable_ptr(
    __location: *mut Variable,
    __args: *mut Variable,
) -> *mut Variable {
    construct_at_Variable_Variable_Variable_ptr(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_WasmSignature_0940(
    __location: *mut WasmSignature,
    __args: *const WasmSignature,
) -> *mut WasmSignature {
    construct_at_WasmSignature_0d6e(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_WasmSignature_35e7(
    __location: *mut WasmSignature,
    __args: *mut WasmSignature,
) -> *mut WasmSignature {
    construct_at_WasmSignature_3dff(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_WasmType_d263(__location: *mut WasmType, __args: WasmType) -> *mut WasmType {
    construct_at_WasmType_5e5e(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_WasmType_3b37(__location: *mut WasmType, __args: WasmType) -> *mut WasmType {
    construct_at_WasmType_52f0(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_WasmType_WasmType_WasmType_ptr(
    __location: *mut WasmType,
    __args: WasmType,
) -> *mut WasmType {
    construct_at_WasmType_WasmType_WasmType_ptr(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_Destructor_0573(
    __location: *mut Arena_Destructor,
    __args: Arena_Destructor,
) -> *mut Arena_Destructor {
    construct_at_Destructor_489e(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_Segment_Segment_ref_Segment_ptr(
    __location: *mut Arena_Segment,
    __args: Arena_Segment,
) -> *mut Arena_Segment {
    construct_at_Segment_Segment_ref_Segment_ptr(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_Binding_ptr_d532(
    __location: *mut *mut Binding,
    __args: *mut Binding,
) -> *mut *mut Binding {
    construct_at_Binding_ptr_7490(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_Binding_ptr_4f8a(
    __location: *mut *mut Binding,
    __args: *mut Binding,
) -> *mut *mut Binding {
    construct_at_Binding_ptr_7b0b(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_Binding_ptr_eece(
    __location: *mut *mut Binding,
    __args: *mut Binding,
) -> *mut *mut Binding {
    construct_at_Binding_ptr_b9b5(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_Binding_Binding_ptr(__location: *mut Binding) -> *mut Binding {
    construct_at_Binding_Binding_ptr(__location)
}

#[inline]
pub unsafe fn __construct_at_Expression_ptr_8400(
    __location: *mut *mut Expression,
    __args: *mut Expression,
) -> *mut *mut Expression {
    construct_at_Expression_ptr_1ce3(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_Expression_ptr_a399(
    __location: *mut *mut Expression,
    __args: *mut Expression,
) -> *mut *mut Expression {
    construct_at_Expression_ptr_614d(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_Expression_ptr_16f1(
    __location: *mut *mut Expression,
    __args: *mut Expression,
) -> *mut *mut Expression {
    construct_at_Expression_ptr_a0bc(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_Identifier_ptr_f494(
    __location: *mut *mut Identifier,
    __args: *mut Identifier,
) -> *mut *mut Identifier {
    construct_at_Identifier_ptr_c607(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_Identifier_ptr_7983(
    __location: *mut *mut Identifier,
    __args: *mut Identifier,
) -> *mut *mut Identifier {
    construct_at_Identifier_ptr_87f4(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_Node_ptr_049d(__location: *mut *mut Node, __args: *mut Node) -> *mut *mut Node {
    construct_at_Node_ptr_58d6(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_Node_ptr_Node_ptr_Node_ptr_ptr(
    __location: *mut *mut Node,
    __args: *mut Node,
) -> *mut *mut Node {
    construct_at_Node_ptr_Node_ptr_Node_ptr_ptr(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_Node_ptr_e553(__location: *mut *mut Node, __args: *mut Node) -> *mut *mut Node {
    construct_at_Node_ptr_ff37(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_Node_ptr_052c(__location: *mut *mut Node, __args: *mut Statement) -> *mut *mut Node {
    construct_at_Node_ptr_32b9(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_NodeSpan_NodeSpan_NodeSpan_ptr(
    __location: *mut NodeSpan,
    __args: NodeSpan,
) -> *mut NodeSpan {
    construct_at_NodeSpan_NodeSpan_NodeSpan_ptr(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_FunctionState_cf84(
    __location: *mut Parser_FunctionState,
    __args: Parser_FunctionState,
) -> *mut Parser_FunctionState {
    construct_at_FunctionState_f526(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_Scope_ptr_80e4(__location: *mut *mut Scope, __args: *mut Scope) -> *mut *mut Scope {
    construct_at_Scope_ptr_1504(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_Scope_ptr_881a(__location: *mut *mut Scope, __args: *mut Scope) -> *mut *mut Scope {
    construct_at_Scope_ptr_323e(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_Scope_ptr_c0fa(__location: *mut *mut Scope, __args: *mut Scope) -> *mut *mut Scope {
    construct_at_Scope_ptr_65b6(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_Scope_Scope_ptr(__location: *mut Scope) -> *mut Scope {
    construct_at_Scope_Scope_ptr(__location)
}

#[inline]
pub unsafe fn __construct_at_AnnexBFunction_4175(
    __location: *mut ScopeBuilder_AnnexBFunction,
    __args: *mut ScopeBuilder_AnnexBFunction,
) -> *mut ScopeBuilder_AnnexBFunction {
    construct_at_AnnexBFunction_e53e(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_PendingReference_5da1(
    __location: *mut ScopeBuilder_PendingReference,
    __args: *mut ScopeBuilder_PendingReference,
) -> *mut ScopeBuilder_PendingReference {
    construct_at_PendingReference_9ba4(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_Statement_ptr_b99e(
    __location: *mut *mut Statement,
    __args: *mut Statement,
) -> *mut *mut Statement {
    construct_at_Statement_ptr_6276(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_Statement_ptr_Statement_ptr_ptr(__location: *mut *mut Statement) -> *mut *mut Statement {
    construct_at_Statement_ptr_Statement_ptr_ptr(__location)
}

#[inline]
pub unsafe fn __construct_at_Statement_ptr_922a(
    __location: *mut *mut Statement,
    __args: *mut Statement,
) -> *mut *mut Statement {
    construct_at_Statement_ptr_4489(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_Statement_ptr_96e9(
    __location: *mut *mut Statement,
    __args: *mut Statement,
) -> *mut *mut Statement {
    construct_at_Statement_ptr_5bb1(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_SwitchCase_ptr_1566(
    __location: *mut *mut SwitchCase,
    __args: *mut SwitchCase,
) -> *mut *mut SwitchCase {
    construct_at_SwitchCase_ptr_d6e8(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_SwitchCase_ptr_025e(
    __location: *mut *mut SwitchCase,
    __args: *mut SwitchCase,
) -> *mut *mut SwitchCase {
    construct_at_SwitchCase_ptr_d41a(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_2d56(
    __location: *mut *mut TemplateElement,
    __args: *mut TemplateElement,
) -> *mut *mut TemplateElement {
    construct_at_eb6b(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_a877(
    __location: *mut *mut VariableDeclarator,
    __args: *mut VariableDeclarator,
) -> *mut *mut VariableDeclarator {
    construct_at_9825(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_c16e(
    __location: *mut *mut VariableDeclarator,
    __args: *mut VariableDeclarator,
) -> *mut *mut VariableDeclarator {
    construct_at_5f99(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_d1d1(
    __location: *mut *mut VariableDeclarator,
    __args: *mut VariableDeclarator,
) -> *mut *mut VariableDeclarator {
    construct_at_5dd9(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_760e(
    __location: *mut __hash_node_const_Identifier_ptr_void_ptr,
    __args: usize,
    __args_3: allocator_2a07,
    __args_4: *const Identifier,
) -> *mut __hash_node_const_Identifier_ptr_void_ptr {
    construct_at_52ec(__location, __args, __args_3, __args_4)
}

#[inline]
pub unsafe fn __construct_at_e5b1(
    __location: *mut __hash_node_Statement_ptr_void_ptr,
    __args: usize,
    __args_3: allocator_a2b0,
    __args_4: *mut Statement,
) -> *mut __hash_node_Statement_ptr_void_ptr {
    construct_at_ca45(__location, __args, __args_3, __args_4)
}

#[inline]
pub unsafe fn __construct_at_de88(
    __location: *mut __hash_node_2135,
    __args: usize,
    __args_3: allocator_e982,
    __args_4: piecewise_construct_t,
    __args_5: __Cr_tuple_string_ref_3e9f0,
    __args_6: tuple,
) -> *mut __hash_node_2135 {
    construct_at_588d(__location, __args, __args_3, __args_4, __args_5, __args_6)
}

#[inline]
pub unsafe fn __construct_at_1293(
    __location: *mut __hash_node_bf56,
    __args: usize,
    __args_3: allocator_5b20,
    __args_4: piecewise_construct_t,
    __args_5: tuple_string_view_ref,
    __args_6: tuple_BindingInfo_ref,
) -> *mut __hash_node_bf56 {
    construct_at_79bd(__location, __args, __args_3, __args_4, __args_5, __args_6)
}

#[inline]
pub unsafe fn __construct_at_9dbe(
    __location: *mut __hash_node_425e,
    __args: usize,
    __args_3: allocator_a261,
    __args_4: piecewise_construct_t,
    __args_5: __Cr_tuple_u32_ref_08377,
    __args_6: tuple,
) -> *mut __hash_node_425e {
    construct_at_f579(__location, __args, __args_3, __args_4, __args_5, __args_6)
}

#[inline]
pub unsafe fn __construct_at_db1c(
    __location: *mut __hash_node_b13c,
    __args: usize,
    __args_3: allocator_62ed,
    __args_4: piecewise_construct_t,
    __args_5: __Cr_tuple_u32_ref_08377,
    __args_6: tuple,
) -> *mut __hash_node_b13c {
    construct_at_e8ce(__location, __args, __args_3, __args_4, __args_5, __args_6)
}

#[inline]
pub unsafe fn __construct_at_c7a9(
    __location: *mut __hash_node_6bfd,
    __args: usize,
    __args_3: allocator_be7e,
    __args_4: piecewise_construct_t,
    __args_5: __Cr_tuple_u32_ref_08377,
    __args_6: tuple,
) -> *mut __hash_node_6bfd {
    construct_at_856e(__location, __args, __args_3, __args_4, __args_5, __args_6)
}

#[inline]
pub unsafe fn __construct_at_3a4b(
    __location: *mut __hash_node_5706,
    __args: usize,
    __args_3: allocator_2a91,
    __args_4: *mut vector_Statement_ptr,
) -> *mut __hash_node_5706 {
    construct_at_1000(__location, __args, __args_3, __args_4)
}

#[inline]
pub unsafe fn __construct_at_92eb(
    __location: *mut __tree_node_3dba,
    __args: allocator_4725,
    __args_3: *mut string,
    __args_4: *mut SelectorRegistry_const_Program_Entry,
) -> *mut __tree_node_3dba {
    construct_at_4bd2(__location, __args, __args_3, __args_4)
}

#[inline]
pub unsafe fn __construct_at_7555(
    __location: *mut __tree_node_a8e6,
    __args: allocator_6a3b,
    __args_3: *mut string,
    __args_4: *mut SelectorRegistry_Generator_Entry,
) -> *mut __tree_node_a8e6 {
    construct_at_a0ea(__location, __args, __args_3, __args_4)
}

#[inline]
pub unsafe fn __construct_at_c921(
    __location: *mut __tree_node_39d4,
    __args: allocator_2a65,
    __args_3: *mut string,
    __args_4: *mut SelectorRegistry_Mutator_Entry,
) -> *mut __tree_node_39d4 {
    construct_at_74b5(__location, __args, __args_3, __args_4)
}

#[inline]
pub unsafe fn __construct_at_3f03(
    __location: *mut __tree_node_baff,
    __args: allocator_2146,
    __args_3: piecewise_construct_t,
    __args_4: __Cr_tuple_string_ref_3e9f0,
    __args_5: tuple,
) -> *mut __tree_node_baff {
    construct_at_6da1(__location, __args, __args_3, __args_4, __args_5)
}

#[inline]
pub unsafe fn __construct_at_7c7e(
    __location: *mut __tree_node_7f6d,
    __args: allocator_3c13,
    __args_3: piecewise_construct_t,
    __args_4: __Cr_tuple_string_ref_7c4f5,
    __args_5: tuple,
) -> *mut __tree_node_7f6d {
    construct_at_a892(__location, __args, __args_3, __args_4, __args_5)
}

#[inline]
pub unsafe fn __construct_at_ede0(
    __location: *mut __tree_node_2050,
    __args: allocator_e372,
    __args_3: piecewise_construct_t,
    __args_4: __Cr_tuple_string_ref_3e9f0,
    __args_5: tuple,
) -> *mut __tree_node_2050 {
    construct_at_9679(__location, __args, __args_3, __args_4, __args_5)
}

#[inline]
pub unsafe fn __construct_at_6b37(
    __location: *mut __tree_node_f73e,
    __args: allocator_ae49,
    __args_3: piecewise_construct_t,
    __args_4: crate::experimental::redline::copies::lib::tuple::tuple_string_view_ref,
    __args_5: tuple,
) -> *mut __tree_node_f73e {
    construct_at_1be3(__location, __args, __args_3, __args_4, __args_5)
}

#[inline]
pub unsafe fn __construct_at_32ea(
    __location: *mut __tree_node_87f1,
    __args: allocator_07da,
    __args_3: piecewise_construct_t,
    __args_4: tuple_usize_ref,
    __args_5: tuple,
) -> *mut __tree_node_87f1 {
    construct_at_ae37(__location, __args, __args_3, __args_4, __args_5)
}

#[inline]
pub unsafe fn __construct_at_2c8e(
    __location: *mut __tree_node_2f8d,
    __args: allocator_66a9,
    __args_3: piecewise_construct_t,
    __args_4: __Cr_tuple_usize_ref_70780,
    __args_5: tuple,
) -> *mut __tree_node_2f8d {
    construct_at_69e0(__location, __args, __args_3, __args_4, __args_5)
}

#[inline]
pub unsafe fn __construct_at_ae4a(
    __location: *mut __tree_node_string_void_ptr,
    __args: allocator___tree_node_string_void_ptr,
    __args_3: string_view,
) -> *mut __tree_node_string_void_ptr {
    construct_at_6425(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_df3a(
    __location: *mut __tree_node_u32_void_ptr,
    __args: allocator___tree_node_u32_void_ptr,
    __args_3: u32,
) -> *mut __tree_node_u32_void_ptr {
    construct_at_ce23(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_bdf2(__location: *mut pair_d135, __args: pair_d135) -> *mut pair_d135 {
    construct_at_51c8(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_369a(
    __location: *mut __Cr_pair_const_Node_ptr_Node_ptr_d12f7,
    __args: *mut Node,
    __args_3: *mut Node,
) -> *mut __Cr_pair_const_Node_ptr_Node_ptr_d12f7 {
    construct_at_c9e3(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_c626(
    __location: *mut __Cr_pair_const_Node_ptr_Node_ptr_d12f7,
    __args: __Cr_pair_const_Node_ptr_Node_ptr_d12f7,
) -> *mut __Cr_pair_const_Node_ptr_Node_ptr_d12f7 {
    construct_at_3da6(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_0b34(
    __location: *mut __Cr_pair_const_Node_ptr_Node_ptr_7c215,
    __args: *mut Node,
    __args_3: *mut Node,
) -> *mut __Cr_pair_const_Node_ptr_Node_ptr_7c215 {
    construct_at_c448(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_d649(
    __location: *mut __Cr_pair_const_Node_ptr_Node_ptr_7c215,
    __args: __Cr_pair_const_Node_ptr_Node_ptr_7c215,
) -> *mut __Cr_pair_const_Node_ptr_Node_ptr_7c215 {
    construct_at_3e82(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_c262(
    __location: *mut pair_const_string_Action,
    __args: piecewise_construct_t,
    __args_3: __Cr_tuple_string_ref_3e9f0,
    __args_4: tuple,
) -> *mut pair_const_string_Action {
    construct_at_82ae(__location, __args, __args_3, __args_4)
}

#[inline]
pub unsafe fn __construct_at_f358(
    __location: *mut __Cr_pair_const_string_Entry_2a43b,
    __args: *mut string,
    __args_3: *mut SelectorRegistry_const_Program_Entry,
) -> *mut __Cr_pair_const_string_Entry_2a43b {
    construct_at_bbe7(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_e636(
    __location: *mut __Cr_pair_const_string_Entry_cdd78,
    __args: *mut string,
    __args_3: *mut SelectorRegistry_Generator_Entry,
) -> *mut __Cr_pair_const_string_Entry_cdd78 {
    construct_at_2f1d(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_c6f6(
    __location: *mut __Cr_pair_const_string_Entry_90ce0,
    __args: *mut string,
    __args_3: *mut SelectorRegistry_Mutator_Entry,
) -> *mut __Cr_pair_const_string_Entry_90ce0 {
    construct_at_bd46(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_bb58(
    __location: *mut pair_const_string_map_string_usize,
    __args: piecewise_construct_t,
    __args_3: __Cr_tuple_string_ref_3e9f0,
    __args_4: tuple,
) -> *mut pair_const_string_map_string_usize {
    construct_at_92c3(__location, __args, __args_3, __args_4)
}

#[inline]
pub unsafe fn __construct_at_7f60(
    __location: *mut pair_const_string_string,
    __args: piecewise_construct_t,
    __args_3: __Cr_tuple_string_ref_7c4f5,
    __args_4: tuple,
) -> *mut pair_const_string_string {
    construct_at_33ae(__location, __args, __args_3, __args_4)
}

#[inline]
pub unsafe fn __construct_at_b506(
    __location: *mut pair_const_string_vector_Hit,
    __args: piecewise_construct_t,
    __args_3: __Cr_tuple_string_ref_3e9f0,
    __args_4: tuple,
) -> *mut pair_const_string_vector_Hit {
    construct_at_41d8(__location, __args, __args_3, __args_4)
}

#[inline]
pub unsafe fn __construct_at_c503(
    __location: *mut pair_const_string_view_i32,
    __args: piecewise_construct_t,
    __args_3: crate::experimental::redline::copies::lib::tuple::tuple_string_view_ref,
    __args_4: tuple,
) -> *mut pair_const_string_view_i32 {
    construct_at_3d3a(__location, __args, __args_3, __args_4)
}

#[inline]
pub unsafe fn __construct_at_840d(
    __location: *mut pair_const_string_view_BindingInfo,
    __args: piecewise_construct_t,
    __args_3: tuple_string_view_ref,
    __args_4: tuple_BindingInfo_ref,
) -> *mut pair_const_string_view_BindingInfo {
    construct_at_27a1(__location, __args, __args_3, __args_4)
}

#[inline]
pub unsafe fn __construct_at_d947(
    __location: *mut pair_const_string_view_Binding_ptr,
    __args: string_view,
    __args_3: *mut Binding,
) -> *mut pair_const_string_view_Binding_ptr {
    construct_at_8024(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_9abf(
    __location: *mut pair_const_string_view_Binding_ptr,
    __args: *mut pair_const_string_view_Binding_ptr,
) -> *mut pair_const_string_view_Binding_ptr {
    construct_at_7bab(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_2477(
    __location: *mut pair_const_u32_i32,
    __args: piecewise_construct_t,
    __args_3: __Cr_tuple_u32_ref_08377,
    __args_4: tuple,
) -> *mut pair_const_u32_i32 {
    construct_at_e87c(__location, __args, __args_3, __args_4)
}

#[inline]
pub unsafe fn __construct_at_fdd7(
    __location: *mut pair_const_u32_vector_usize,
    __args: piecewise_construct_t,
    __args_3: __Cr_tuple_u32_ref_08377,
    __args_4: tuple,
) -> *mut pair_const_u32_vector_usize {
    construct_at_01ec(__location, __args, __args_3, __args_4)
}

#[inline]
pub unsafe fn __construct_at_a593(
    __location: *mut pair_const_usize_SignatureInfo,
    __args: piecewise_construct_t,
    __args_3: tuple_usize_ref,
    __args_4: tuple,
) -> *mut pair_const_usize_SignatureInfo {
    construct_at_f259(__location, __args, __args_3, __args_4)
}

#[inline]
pub unsafe fn __construct_at_ab29(
    __location: *mut pair_const_usize_vector_usize,
    __args: piecewise_construct_t,
    __args_3: __Cr_tuple_usize_ref_70780,
    __args_4: tuple,
) -> *mut pair_const_usize_vector_usize {
    construct_at_c223(__location, __args, __args_3, __args_4)
}

#[inline]
pub unsafe fn __construct_at_8247(
    __location: *mut pair_Slot_Statement_ptr,
    __args: *const Builder_Slot,
    __args_3: *mut Statement,
) -> *mut pair_Slot_Statement_ptr {
    construct_at_a601(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_b7de(
    __location: *mut pair_Slot_Statement_ptr,
    __args: *const Builder_Slot,
    __args_3: *mut Statement,
) -> *mut pair_Slot_Statement_ptr {
    construct_at_9b42(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_15db(
    __location: *mut pair_Slot_Statement_ptr,
    __args: *mut pair_Slot_Statement_ptr,
) -> *mut pair_Slot_Statement_ptr {
    construct_at_d3e1(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_bdf5(
    __location: *mut pair_Scope_ptr_2fdb,
    __args: piecewise_construct_t,
    __args_3: tuple_Scope_ptr_ref,
    __args_4: tuple,
) -> *mut pair_Scope_ptr_2fdb {
    construct_at_2eda(__location, __args, __args_3, __args_4)
}

#[inline]
pub unsafe fn __construct_at_daed(
    __location: *mut pair_Scope_ptr_2fdb,
    __args: *mut pair_Scope_ptr_2fdb,
) -> *mut pair_Scope_ptr_2fdb {
    construct_at_ea50(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_ba0d(
    __location: *mut pair_const_Scope_ptr_e19f,
    __args: piecewise_construct_t,
    __args_3: tuple_Scope_ptr_ref,
    __args_4: tuple,
) -> *mut pair_const_Scope_ptr_e19f {
    construct_at_197a(__location, __args, __args_3, __args_4)
}

#[inline]
pub unsafe fn __construct_at_d387(
    __location: *mut pair_const_Scope_ptr_e19f,
    __args: *mut pair_const_Scope_ptr_e19f,
) -> *mut pair_const_Scope_ptr_e19f {
    construct_at_7048(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_pair_string_f64_dae5(
    __location: *mut pair_string_f64,
    __args: *const string,
    __args_3: *const f64,
) -> *mut pair_string_f64 {
    construct_at_pair_string_f64_dff5(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_pair_string_f64_729c(
    __location: *mut pair_string_f64,
    __args: *const string,
    __args_3: *mut f64,
) -> *mut pair_string_f64 {
    construct_at_pair_string_f64_1039(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_pair_string_f64_aaac(
    __location: *mut pair_string_f64,
    __args: *mut string,
    __args_3: *mut f64,
) -> *mut pair_string_f64 {
    construct_at_pair_string_f64_a30c(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_432f(
    __location: *mut pair_string_JsonValue,
    __args: *const pair_string_JsonValue,
) -> *mut pair_string_JsonValue {
    construct_at_68e7(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_c6eb(
    __location: *mut pair_string_JsonValue,
    __args: *mut pair_string_JsonValue,
) -> *mut pair_string_JsonValue {
    construct_at_3080(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_a26b(
    __location: *mut pair_string_JsonValue,
    __args: *mut string,
    __args_3: *mut JsonValue,
) -> *mut pair_string_JsonValue {
    construct_at_1d93(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_e4a4(
    __location: *mut pair_string_string,
    __args: *const [i8; 6],
    __args_3: *const [i8; 1],
) -> *mut pair_string_string {
    construct_at_ea00(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_d6b9(
    __location: *mut pair_string_string,
    __args: *const [i8; 7],
    __args_3: *const string,
) -> *mut pair_string_string {
    construct_at_046f(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_d65b(
    __location: *mut pair_string_string,
    __args: *const [i8; 9],
    __args_3: *mut string,
) -> *mut pair_string_string {
    construct_at_07e9(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_0864(
    __location: *mut pair_string_string,
    __args: *const i8,
    __args_3: *mut *const i8,
) -> *mut pair_string_string {
    construct_at_da5f(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_b5d2(
    __location: *mut pair_string_string,
    __args: *const string,
    __args_3: *mut string,
) -> *mut pair_string_string {
    construct_at_394e(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_2dac(
    __location: *mut pair_string_string,
    __args: *const string,
    __args_3: *mut string,
) -> *mut pair_string_string {
    construct_at_2c14(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_0913(
    __location: *mut pair_string_string,
    __args: *mut string,
    __args_3: *mut string,
) -> *mut pair_string_string {
    construct_at_4a0e(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_7baa(
    __location: *mut pair_string_view_bool,
    __args: string_view,
    __args_3: bool,
) -> *mut pair_string_view_bool {
    construct_at_bb40(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_2e33(
    __location: *mut pair_string_view_i32,
    __args: *const pair_string_view_i32,
) -> *mut pair_string_view_i32 {
    construct_at_6899(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_4f03(
    __location: *mut pair_string_view_i32,
    __args: string_view,
    __args_3: i32,
) -> *mut pair_string_view_i32 {
    construct_at_3f0b(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_a1b7(
    __location: *mut pair_string_view_i32,
    __args: string_view,
    __args_3: i32,
) -> *mut pair_string_view_i32 {
    construct_at_3281(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_38dc(
    __location: *mut pair_string_view_Binding_ptr,
    __args: string_view,
    __args_3: *mut Binding,
) -> *mut pair_string_view_Binding_ptr {
    construct_at_3af6(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_e3a8(
    __location: *mut pair_string_view_Binding_ptr,
    __args: *mut pair_string_view_Binding_ptr,
) -> *mut pair_string_view_Binding_ptr {
    construct_at_e2fc(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_8af1(
    __location: *mut pair_string_view_Expression_ptr,
    __args: string_view,
    __args_3: *mut Expression,
) -> *mut pair_string_view_Expression_ptr {
    construct_at_0ec0(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_454c(
    __location: *mut pair_string_view_string_view,
    __args: *const pair_string_view_string_view,
) -> *mut pair_string_view_string_view {
    construct_at_825b(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_pair_u32_f64_36c8(
    __location: *mut pair_u32_f64,
    __args: pair_u32_f64,
) -> *mut pair_u32_f64 {
    construct_at_pair_u32_f64_124f(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_pair_u32_f64_u32_583d(
    __location: *mut pair_u32_f64,
    __args: u32,
    __args_3: f64,
) -> *mut pair_u32_f64 {
    construct_at_pair_u32_f64_u32_5bb1(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_ProgramPtr_6e25(__location: *mut ProgramPtr, __args: ProgramPtr) -> *mut ProgramPtr {
    construct_at_ProgramPtr_1efb(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_string_ptr_4ae2(__location: *mut *mut string, __args: *mut string) -> *mut *mut string {
    construct_at_string_ptr_9be4(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_string_ptr_97a1(__location: *mut *mut string, __args: *mut string) -> *mut *mut string {
    construct_at_string_ptr_5af2(__location, __args)
}

#[inline]
pub unsafe fn __Cr___construct_at_string_i8_array_ref_string_ptr_string_ptr_i8_array_ref_42_971df(
    __location: *mut string,
    __args: *const [i8; 23],
) -> *mut string {
    __Cr_construct_at_string_i8_array_ref_string_ptr_string_ptr_i8_array_ref_35_b6998(__location, __args)
}

#[inline]
pub unsafe fn __Cr___construct_at_string_i8_array_ref_string_ptr_string_ptr_i8_array_ref_42_af308(
    __location: *mut string,
    __args: *const [i8; 24],
) -> *mut string {
    __Cr_construct_at_string_i8_array_ref_string_ptr_string_ptr_i8_array_ref_35_910db(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_string_i8_ptr_ref_string_ptr(__location: *mut string, __args: *const i8) -> *mut string {
    construct_at_string_i8_ptr_ref_string_ptr(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_string_8fab(__location: *mut string, __args: string_view) -> *mut string {
    construct_at_string_4dae(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_string_string_view_string_ptr(
    __location: *mut string,
    __args: string_view,
) -> *mut string {
    construct_at_string_string_view_string_ptr(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_string_view_fecf(__location: *mut string_view, __args: *const i8) -> *mut string_view {
    construct_at_string_view_0417(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_thread_Lambda_thread_ptr(
    __location: *mut thread,
    __args: *mut Harness_Run_Lambda,
) -> *mut thread {
    construct_at_thread_Lambda_thread_ptr(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_thread_thread_thread_ptr(__location: *mut thread, __args: *mut thread) -> *mut thread {
    construct_at_thread_thread_thread_ptr(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_7057(
    __location: *mut unique_ptr_Generator,
    __args: *mut unique_ptr_Generator,
) -> *mut unique_ptr_Generator {
    construct_at_26fd(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_20a5(
    __location: *mut unique_ptr_Mutator,
    __args: *mut unique_ptr_Mutator,
) -> *mut unique_ptr_Mutator {
    construct_at_594a(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_ef31(
    __location: *mut unique_ptr_Reducer,
    __args: *mut unique_ptr_Reducer,
) -> *mut unique_ptr_Reducer {
    construct_at_18eb(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_e4e5(
    __location: *mut unique_ptr_Worker,
    __args: *mut unique_ptr_Worker,
) -> *mut unique_ptr_Worker {
    construct_at_c0ed(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_8d27(
    __location: *mut *mut vector_ArgSpec,
    __args: *mut vector_ArgSpec,
) -> *mut *mut vector_ArgSpec {
    construct_at_df28(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_e0b5(
    __location: *mut *mut vector_ArgSpec,
    __args: *mut vector_ArgSpec,
) -> *mut *mut vector_ArgSpec {
    construct_at_b6bb(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_vector_ArgSpec_e8c9(
    __location: *mut vector_ArgSpec,
    __args: *mut vector_ArgSpec,
) -> *mut vector_ArgSpec {
    construct_at_vector_ArgSpec_13ed(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_6279(
    __location: *mut vector_Expression_ptr,
    __args: *mut vector_Expression_ptr,
) -> *mut vector_Expression_ptr {
    construct_at_77de(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_79ee(
    __location: *mut *mut vector_Statement_ptr,
    __args: *mut vector_Statement_ptr,
) -> *mut *mut vector_Statement_ptr {
    construct_at_ee23(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_540e(
    __location: *mut vector_Statement_ptr,
    __args: *const vector_Statement_ptr,
) -> *mut vector_Statement_ptr {
    construct_at_c6f1(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_69cd(
    __location: *mut vector_Statement_ptr,
    __args: *mut vector_Statement_ptr,
) -> *mut vector_Statement_ptr {
    construct_at_2dcb(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_db64(__location: *mut vector_Statement_ptr) -> *mut vector_Statement_ptr {
    construct_at_5e0c(__location)
}

#[inline]
pub unsafe fn __construct_at_cc90(
    __location: *mut vector_Statement_ptr,
    __args: *mut vector_Statement_ptr,
) -> *mut vector_Statement_ptr {
    construct_at_fdae(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_vector_usize_d04b(
    __location: *mut vector_usize,
    __args: *mut vector_usize,
) -> *mut vector_usize {
    construct_at_vector_usize_4cce(__location, __args)
}

#[inline]
pub unsafe fn __destroy_at_FileResult(__loc: *mut FileResult) { FileResult::dtor(__loc); }

#[inline]
pub unsafe fn __destroy_at_Hit(__loc: *mut Hit) { Hit::dtor(__loc); }

#[inline]
pub unsafe fn __destroy_at_RarityState(__loc: *mut RarityState) { RarityState::dtor(__loc); }

#[inline]
pub unsafe fn __destroy_at_Rule(__loc: *mut Rule) { Rule::dtor(__loc); }

#[inline]
pub unsafe fn __destroy_at_AmplifyStrategyInfo(__loc: *mut AmplifyStrategyInfo) { AmplifyStrategyInfo::dtor(__loc); }

#[inline]
pub unsafe fn __destroy_at_BuiltinGlobal(__loc: *mut BuiltinGlobal) { BuiltinGlobal::dtor(__loc); }

#[inline]
pub unsafe fn __destroy_at_BuiltinType(__loc: *mut BuiltinType) { BuiltinType::dtor(__loc); }

#[inline]
pub unsafe fn __destroy_at_DiscoveredApi(__loc: *mut DiscoveredApi) { DiscoveredApi::dtor(__loc); }

#[inline]
pub unsafe fn __destroy_at_EnumList(__loc: *mut EnumList) { EnumList::dtor(__loc); }

#[inline]
pub unsafe fn __destroy_at_ExploreArg(__loc: *mut ExploreArg) { ExploreArg::dtor(__loc); }

#[inline]
pub unsafe fn __destroy_at_ExploreProbe(__loc: *mut ExploreProbe) { ExploreProbe::dtor(__loc); }

#[inline]
pub unsafe fn __destroy_at_TargetFlagEntry(__loc: *mut Fuzzer_TargetFlagEntry) { Fuzzer_TargetFlagEntry::dtor(__loc); }

#[inline]
pub unsafe fn __destroy_at_GenContext(__loc: *mut GenContext) { GenContext::dtor(__loc); }

#[inline]
pub unsafe fn __destroy_at_JsonValue(__loc: *mut JsonValue) { JsonValue::dtor(__loc); }

#[inline]
pub unsafe fn __destroy_at_OptionsBag(__loc: *mut OptionsBag) { OptionsBag::dtor(__loc); }

#[inline]
pub unsafe fn __destroy_at_WasmSignature(__loc: *mut WasmSignature) { WasmSignature::dtor(__loc); }

#[inline]
pub unsafe fn __destroy_at_Binding(__loc: *mut Binding) { Binding::dtor(__loc); }

#[inline]
pub unsafe fn __destroy_at_Scope(__loc: *mut Scope) { Scope::dtor(__loc); }

#[inline]
pub unsafe fn __destroy_at_1cd0(__loc: *mut __hash_node_2135) { __hash_node_2135::dtor(__loc); }

#[inline]
pub unsafe fn __destroy_at_fd00(__loc: *mut __hash_node_bf56) { __hash_node_bf56::dtor(__loc); }

#[inline]
pub unsafe fn __destroy_at_d0a1(__loc: *mut __hash_node_b13c) { __hash_node_b13c::dtor(__loc); }

#[inline]
pub unsafe fn __destroy_at_pair_const_string_Action(__loc: *mut pair_const_string_Action) {
    pair_const_string_Action::dtor(__loc);
}

#[inline]
pub unsafe fn __Cr___destroy_at_pair_const_string_Entry_pair_const_string_Entry_ptr_57_72c0a(
    __loc: *mut __Cr_pair_const_string_Entry_2a43b,
) {
    __Cr_pair_const_string_Entry_2a43b::dtor(__loc);
}

#[inline]
pub unsafe fn __Cr___destroy_at_pair_const_string_Entry_pair_const_string_Entry_ptr_57_358d2(
    __loc: *mut __Cr_pair_const_string_Entry_cdd78,
) {
    __Cr_pair_const_string_Entry_cdd78::dtor(__loc);
}

#[inline]
pub unsafe fn __Cr___destroy_at_pair_const_string_Entry_pair_const_string_Entry_ptr_57_2f9e4(
    __loc: *mut __Cr_pair_const_string_Entry_90ce0,
) {
    __Cr_pair_const_string_Entry_90ce0::dtor(__loc);
}

#[inline]
pub unsafe fn __destroy_at_a3ec(__loc: *mut pair_const_string_map_string_usize) {
    pair_const_string_map_string_usize::dtor(__loc);
}

#[inline]
pub unsafe fn __destroy_at_pair_const_string_vector_Hit(__loc: *mut pair_const_string_vector_Hit) {
    pair_const_string_vector_Hit::dtor(__loc);
}

#[inline]
pub unsafe fn __destroy_at_c91a(__loc: *mut pair_const_string_view_BindingInfo) {
    pair_const_string_view_BindingInfo::dtor(__loc);
}

#[inline]
pub unsafe fn __destroy_at_pair_const_u32_vector_usize(__loc: *mut pair_const_u32_vector_usize) {
    pair_const_u32_vector_usize::dtor(__loc);
}

#[inline]
pub unsafe fn __destroy_at_pair_const_usize_SignatureInfo(__loc: *mut pair_const_usize_SignatureInfo) {
    pair_const_usize_SignatureInfo::dtor(__loc);
}

#[inline]
pub unsafe fn __destroy_at_d753(__loc: *mut pair_Scope_ptr_2fdb) { pair_Scope_ptr_2fdb::dtor(__loc); }

#[inline]
pub unsafe fn __destroy_at_bec9(__loc: *mut pair_const_Scope_ptr_e19f) { pair_const_Scope_ptr_e19f::dtor(__loc); }

#[inline]
pub unsafe fn __destroy_at_pair_string_JsonValue(__loc: *mut pair_string_JsonValue) {
    pair_string_JsonValue::dtor(__loc);
}

#[inline]
pub unsafe fn __destroy_at_ProgramPtr(__loc: *mut ProgramPtr) { ProgramPtr::dtor(__loc); }

#[inline]
pub unsafe fn __destroy_at_unique_ptr_Generator(__loc: *mut unique_ptr_Generator) { unique_ptr_Generator::dtor(__loc); }

#[inline]
pub unsafe fn __destroy_at_unique_ptr_Mutator(__loc: *mut unique_ptr_Mutator) { unique_ptr_Mutator::dtor(__loc); }

#[inline]
pub unsafe fn __destroy_at_unique_ptr_Reducer(__loc: *mut unique_ptr_Reducer) { unique_ptr_Reducer::dtor(__loc); }

#[inline]
pub unsafe fn __destroy_at_unique_ptr_Worker(__loc: *mut unique_ptr_Worker) { unique_ptr_Worker::dtor(__loc); }

#[inline]
pub unsafe fn __destroy_at_vector_ArgSpec(__loc: *mut vector_ArgSpec) { vector_ArgSpec::dtor(__loc); }

#[inline]
pub unsafe fn __destroy_at_vector_Expression_ptr(__loc: *mut vector_Expression_ptr) {
    vector_Expression_ptr::dtor(__loc);
}

#[inline]
pub unsafe fn __destroy_at_vector_Statement_ptr(__loc: *mut vector_Statement_ptr) { vector_Statement_ptr::dtor(__loc); }

#[inline]
pub unsafe fn __destroy_at_vector_usize(__loc: *mut vector_usize) { vector_usize::__Cr_dtor_37e37(__loc); }
