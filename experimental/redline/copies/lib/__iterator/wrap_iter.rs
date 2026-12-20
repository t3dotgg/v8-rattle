// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__iterator/wrap_iter.h

use crate::experimental::redline::base::json_parser::JsonValue;
use crate::experimental::redline::commands::roundtrip_command::FileResult;
use crate::experimental::redline::commands::selftest_selection::FakeComponent;
use crate::experimental::redline::copies::lib::__memory::pointer_traits::{
    __Cr___to_address_const_Tunable_ptr_Tunable_ptr_ptr_141_6d5f2,
    __Cr___to_address_const_Tunable_ptr_Tunable_ptr_ptr_141_824f8, __to_address_Binding_ptr,
    __to_address_BuiltinFunction, __to_address_Destructor, __to_address_Expression_ptr, __to_address_Generator_ptr,
    __to_address_Identifier_ptr, __to_address_JsType, __to_address_KnownKey, __to_address_Node_ptr,
    __to_address_PrivateName, __to_address_Statement_ptr, __to_address_SwitchCase_ptr, __to_address_TargetFlagEntry,
    __to_address_Variable, __to_address_VariableDeclarator_ptr, __to_address_WasmType, __to_address_const_Member,
    __to_address_const_ParamSpec, __to_address_const_PrivateName, __to_address_const_Statement_ptr,
    __to_address_pair_Slot_Statement_ptr, __to_address_vector_usize,
};
use crate::experimental::redline::copies::lib::__memory::shared_ptr::ProgramPtr;
use crate::experimental::redline::copies::lib::__memory::unique_ptr::{
    unique_ptr_Generator, unique_ptr_Mutator, unique_ptr_Reducer, unique_ptr_Worker,
};
use crate::experimental::redline::copies::lib::__utility::pair::{
    pair_Slot_Statement_ptr, pair_d135, pair_string_JsonValue, pair_string_view_Expression_ptr, pair_string_view_bool,
    pair_string_view_i32, pair_u32_f64,
};
use crate::experimental::redline::copies::lib::__vector::vector::{vector_Expression_ptr, vector_Statement_ptr};
use crate::experimental::redline::core_::builder::{
    Builder_MemberSlot, Builder_Slot, JsType, KnownKey, PrivateName, Variable,
};
use crate::experimental::redline::core_::component::Component;
use crate::experimental::redline::core_::environment::{
    ArgSpec, BuiltinFunction, BuiltinGlobal, BuiltinType, DiscoveredApi, DiscoveredMember, EnumList,
    Environment_DiscoveredSignatureEntry, OptionsBag,
};
use crate::experimental::redline::core_::program::Program;
use crate::experimental::redline::core_::selection::ParamSpec;
use crate::experimental::redline::core_::tunable::Tunable;
use crate::experimental::redline::corpus::corpus::RarityState_Entry;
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
use crate::experimental::redline::generators::api_generators::{ApiGenerator, HostObject, Param};
use crate::experimental::redline::generators::codegen::CodeGen_BooleanMethodCall_Candidate;
use crate::experimental::redline::generators::generator::{GenContext, Generator};
use crate::experimental::redline::generators::generators::{GenReturnOverride_Accessor, GenReturnOverride_Receiver};
use crate::experimental::redline::generators::members::ClassMemberPlan_Member;
use crate::experimental::redline::generators::shapes_generators::ShapesGenerator;
use crate::experimental::redline::generators::values_generators::ViewInfo;
use crate::experimental::redline::generators::wasm_module::{WasmBuilder_Global, WasmSignature, WasmType};
use crate::experimental::redline::minimizer::minimizer::{ExpressionSimplifier_Slot, Reducer};
use crate::experimental::redline::mutators::explore::{ExploreArg, ExploreProbe};
use crate::experimental::redline::mutators::mutator::Mutator;
use crate::experimental::redline::mutators::probing::Hit;
use crate::lib::__compare::ordering::strong_ordering;
use crate::lib::__thread::thread::thread;
use crate::lib::__vector::vector::vector_usize;
use crate::lib::string_view::string_view;
use crate::src::copies::lib::__iterator::wrap_iter::{
    __wrap_iter_const_string_view_ptr, __wrap_iter_const_usize_ptr, __wrap_iter_pair_string_f64_ptr,
    __wrap_iter_string_view_ptr, __wrap_iter_thread_ptr, __wrap_iter_u32_ptr,
};
use crate::src::copies::lib::__memory::pointer_traits::__to_address_string_view;
use crate::src::copies::lib::__utility::pair::pair_string_f64;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_Accessor_ptr {
    pub __i_: *mut GenReturnOverride_Accessor,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_Candidate_ptr {
    pub __i_: *mut CodeGen_BooleanMethodCall_Candidate,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_Receiver_ptr {
    pub __i_: *mut GenReturnOverride_Receiver,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_const_Param_ptr {
    pub __i_: *const Param,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_ViewInfo_ptr_ptr {
    pub __i_: *mut *const ViewInfo,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_const_ArgSpec_ptr {
    pub __i_: *const ArgSpec,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_const_BuiltinFunction_ptr {
    pub __i_: *const BuiltinFunction,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_BuiltinGlobal_ptr_ptr {
    pub __i_: *mut *const BuiltinGlobal,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_const_BuiltinGlobal_ptr {
    pub __i_: *const BuiltinGlobal,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_const_BuiltinType_ptr {
    pub __i_: *const BuiltinType,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_const_CaptureTrigger_ptr {
    pub __i_: *const CaptureTrigger,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_const_Member_ptr {
    pub __i_: *const ClassMemberPlan_Member,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_Component_ptr_ptr {
    pub __i_: *mut *const Component,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_const_Component_ptr_ptr {
    pub __i_: *const *const Component,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_const_Region_ptr {
    pub __i_: *const CoverageMap_Region,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_const_DiscoveredApi_ptr {
    pub __i_: *const DiscoveredApi,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_const_EnumList_ptr {
    pub __i_: *const EnumList,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_c534 {
    pub __i_: *const Environment_DiscoveredSignatureEntry,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_const_ExploreArg_ptr {
    pub __i_: *const ExploreArg,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_const_ExploreProbe_ptr {
    pub __i_: *const ExploreProbe,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_const_JsType_ptr {
    pub __i_: *const JsType,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_const_JsonValue_ptr {
    pub __i_: *const JsonValue,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_KnownKey_ptr_ptr {
    pub __i_: *mut *const KnownKey,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_const_KnownKey_ptr {
    pub __i_: *const KnownKey,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_const_OptionsBag_ptr {
    pub __i_: *const OptionsBag,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_const_ParamSpec_ptr {
    pub __i_: *const ParamSpec,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_PrivateName_ptr_ptr {
    pub __i_: *mut *const PrivateName,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_const_PrivateName_ptr {
    pub __i_: *const PrivateName,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_Program_ptr_ptr {
    pub __i_: *mut *const Program,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___wrap_iter_Tunable_ptr_ptr_cd559 {
    pub __i_: *mut *const Tunable,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_Variable_ptr_ptr {
    pub __i_: *mut *const Variable,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_const_Variable_ptr {
    pub __i_: *const Variable,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_const_Variable_ptr_ptr {
    pub __i_: *const *const Variable,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_const_WasmType_ptr {
    pub __i_: *const WasmType,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_const_pair_string_f64_ptr {
    pub __i_: *const pair_string_f64,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_const_pair_string_JsonValue_ptr {
    pub __i_: *const pair_string_JsonValue,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_const_pair_u32_f64_ptr {
    pub __i_: *const pair_u32_f64,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_const_unique_ptr_Generator_ptr {
    pub __i_: *const unique_ptr_Generator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_const_unique_ptr_Mutator_ptr {
    pub __i_: *const unique_ptr_Mutator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_const_unique_ptr_Reducer_ptr {
    pub __i_: *const unique_ptr_Reducer,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___wrap_iter_Slot_ptr_e4490 {
    pub __i_: *mut ExpressionSimplifier_Slot,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_const_FakeComponent_ptr_ptr {
    pub __i_: *const *mut FakeComponent,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_FileResult_ptr {
    pub __i_: *mut FileResult,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_Hit_ptr {
    pub __i_: *mut Hit,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_HostObject_ptr {
    pub __i_: *mut HostObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_Param_ptr {
    pub __i_: *mut Param,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_Entry_ptr {
    pub __i_: *mut RarityState_Entry,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_Rule_ptr {
    pub __i_: *mut Rule,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_ViewInfo_ptr {
    pub __i_: *mut ViewInfo,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_Global_ptr {
    pub __i_: *mut WasmBuilder_Global,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_AmplifyStrategyInfo_ptr {
    pub __i_: *mut AmplifyStrategyInfo,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_ApiGenerator_ptr {
    pub __i_: *mut ApiGenerator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_MemberSlot_ptr {
    pub __i_: *mut Builder_MemberSlot,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___wrap_iter_Slot_ptr_0e8d7 {
    pub __i_: *mut Builder_Slot,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_BuiltinFunction_ptr {
    pub __i_: *mut BuiltinFunction,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_BuiltinGlobal_ptr {
    pub __i_: *mut BuiltinGlobal,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_BuiltinType_ptr {
    pub __i_: *mut BuiltinType,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_CaptureTrigger_ptr {
    pub __i_: *mut CaptureTrigger,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_Member_ptr {
    pub __i_: *mut ClassMemberPlan_Member,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_Region_ptr {
    pub __i_: *mut CoverageMap_Region,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_WatchRun_ptr {
    pub __i_: *mut CoverageMap_WatchRun,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_DiscoveredApi_ptr {
    pub __i_: *mut DiscoveredApi,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_DiscoveredMember_ptr {
    pub __i_: *mut DiscoveredMember,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_EnumList_ptr {
    pub __i_: *mut EnumList,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_DiscoveredSignatureEntry_ptr {
    pub __i_: *mut Environment_DiscoveredSignatureEntry,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_ExploreArg_ptr {
    pub __i_: *mut ExploreArg,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_ExploreProbe_ptr {
    pub __i_: *mut ExploreProbe,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_TargetFlagEntry_ptr {
    pub __i_: *mut Fuzzer_TargetFlagEntry,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_GenContext_ptr {
    pub __i_: *mut GenContext,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_Generator_ptr_ptr {
    pub __i_: *mut *mut Generator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_const_Generator_ptr_ptr {
    pub __i_: *const *mut Generator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_JsType_ptr {
    pub __i_: *mut JsType,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_JsonValue_ptr {
    pub __i_: *mut JsonValue,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_KnownKey_ptr {
    pub __i_: *mut KnownKey,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_Mutator_ptr_ptr {
    pub __i_: *mut *mut Mutator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_const_Mutator_ptr_ptr {
    pub __i_: *const *mut Mutator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_OptionsBag_ptr {
    pub __i_: *mut OptionsBag,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_PrivateName_ptr {
    pub __i_: *mut PrivateName,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_Reducer_ptr_ptr {
    pub __i_: *mut *mut Reducer,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_ShapesGenerator_ptr {
    pub __i_: *mut ShapesGenerator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___wrap_iter_Tunable_ptr_ptr_8b4ae {
    pub __i_: *mut *mut Tunable,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_const_Tunable_ptr_ptr {
    pub __i_: *const *mut Tunable,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_Variable_ptr {
    pub __i_: *mut Variable,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_WasmSignature_ptr {
    pub __i_: *mut WasmSignature,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_WasmType_ptr {
    pub __i_: *mut WasmType,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_Destructor_ptr {
    pub __i_: *mut Arena_Destructor,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_Segment_ptr {
    pub __i_: *mut Arena_Segment,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_Binding_ptr_ptr {
    pub __i_: *mut *mut Binding,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_const_Binding_ptr_ptr {
    pub __i_: *const *mut Binding,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_Expression_ptr_ptr {
    pub __i_: *mut *mut Expression,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_const_Expression_ptr_ptr {
    pub __i_: *const *mut Expression,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_Identifier_ptr_ptr {
    pub __i_: *mut *mut Identifier,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_const_Identifier_ptr_ptr {
    pub __i_: *const *mut Identifier,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_Node_ptr_ptr {
    pub __i_: *mut *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_const_Node_ptr_ptr {
    pub __i_: *const *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_NodeSpan_ptr {
    pub __i_: *mut NodeSpan,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_FunctionState_ptr {
    pub __i_: *mut Parser_FunctionState,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_Scope_ptr_ptr {
    pub __i_: *mut *mut Scope,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_const_Scope_ptr_ptr {
    pub __i_: *const *mut Scope,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_AnnexBFunction_ptr {
    pub __i_: *mut ScopeBuilder_AnnexBFunction,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_PendingReference_ptr {
    pub __i_: *mut ScopeBuilder_PendingReference,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_Statement_ptr_ptr {
    pub __i_: *mut *mut Statement,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_const_Statement_ptr_ptr {
    pub __i_: *const *mut Statement,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_SwitchCase_ptr_ptr {
    pub __i_: *mut *mut SwitchCase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_const_SwitchCase_ptr_ptr {
    pub __i_: *const *mut SwitchCase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_TemplateElement_ptr_ptr {
    pub __i_: *mut *mut TemplateElement,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_VariableDeclarator_ptr_ptr {
    pub __i_: *mut *mut VariableDeclarator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_const_VariableDeclarator_ptr_ptr {
    pub __i_: *const *mut VariableDeclarator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_9fbc {
    pub __i_: *mut pair_d135,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_pair_Slot_Statement_ptr_ptr {
    pub __i_: *mut pair_Slot_Statement_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_pair_string_JsonValue_ptr {
    pub __i_: *mut pair_string_JsonValue,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_pair_string_view_bool_ptr {
    pub __i_: *mut pair_string_view_bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_pair_string_view_i32_ptr {
    pub __i_: *mut pair_string_view_i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_8725 {
    pub __i_: *mut pair_string_view_Expression_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_pair_u32_f64_ptr {
    pub __i_: *mut pair_u32_f64,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_ProgramPtr_ptr {
    pub __i_: *mut ProgramPtr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_unique_ptr_Generator_ptr {
    pub __i_: *mut unique_ptr_Generator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_unique_ptr_Mutator_ptr {
    pub __i_: *mut unique_ptr_Mutator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_unique_ptr_Reducer_ptr {
    pub __i_: *mut unique_ptr_Reducer,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_unique_ptr_Worker_ptr {
    pub __i_: *mut unique_ptr_Worker,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_vector_Expression_ptr_ptr {
    pub __i_: *mut vector_Expression_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_vector_Statement_ptr_ptr_ptr {
    pub __i_: *mut *mut vector_Statement_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_vector_Statement_ptr_ptr {
    pub __i_: *mut vector_Statement_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_vector_usize_ptr {
    pub __i_: *mut vector_usize,
}

impl __wrap_iter_pair_Slot_Statement_ptr_ptr {
    #[inline]
    pub unsafe fn new() -> Self { Self { __i_: std::ptr::null_mut::<pair_Slot_Statement_ptr>() } }
}

impl __wrap_iter_u32_ptr {
    #[inline]
    pub unsafe fn new() -> Self { Self { __i_: std::ptr::null_mut::<u32>() } }
}

impl __wrap_iter_const_BuiltinFunction_ptr {
    #[inline]
    pub unsafe fn new_BuiltinFunction_ptr_0(__u: __wrap_iter_BuiltinFunction_ptr) -> Self { Self { __i_: __u.__i_ } }
}

impl __wrap_iter_const_JsType_ptr {
    #[inline]
    pub unsafe fn new_JsType_ptr_0(__u: __wrap_iter_JsType_ptr) -> Self { Self { __i_: __u.__i_ } }
}

impl __wrap_iter_const_PrivateName_ptr {
    #[inline]
    pub unsafe fn new_PrivateName_ptr_0(__u: __wrap_iter_PrivateName_ptr) -> Self { Self { __i_: __u.__i_ } }
}

impl __wrap_iter_const_Variable_ptr {
    #[inline]
    pub unsafe fn new_Variable_ptr_0(__u: __wrap_iter_Variable_ptr) -> Self { Self { __i_: __u.__i_ } }
}

impl __wrap_iter_const_Variable_ptr_ptr {
    #[inline]
    pub unsafe fn new_Variable_ptr_ptr_0(__u: __wrap_iter_Variable_ptr_ptr) -> Self { Self { __i_: __u.__i_ } }
}

impl __wrap_iter_const_WasmType_ptr {
    #[inline]
    pub unsafe fn new_WasmType_ptr_0(__u: __wrap_iter_WasmType_ptr) -> Self { Self { __i_: __u.__i_ } }
}

impl __wrap_iter_const_Binding_ptr_ptr {
    #[inline]
    pub unsafe fn new_Binding_ptr_ptr_0(__u: __wrap_iter_Binding_ptr_ptr) -> Self { Self { __i_: __u.__i_ } }
}

impl __wrap_iter_const_Expression_ptr_ptr {
    #[inline]
    pub unsafe fn new_Expression_ptr_ptr_0(__u: __wrap_iter_Expression_ptr_ptr) -> Self { Self { __i_: __u.__i_ } }
}

impl __wrap_iter_const_Node_ptr_ptr {
    #[inline]
    pub unsafe fn new_Node_ptr_ptr_0(__u: __wrap_iter_Node_ptr_ptr) -> Self { Self { __i_: __u.__i_ } }
}

impl __wrap_iter_const_Statement_ptr_ptr {
    #[inline]
    pub unsafe fn new_Statement_ptr_ptr_0(__u: __wrap_iter_Statement_ptr_ptr) -> Self { Self { __i_: __u.__i_ } }
}

impl __wrap_iter_const_SwitchCase_ptr_ptr {
    #[inline]
    pub unsafe fn new_SwitchCase_ptr_ptr_0(__u: __wrap_iter_SwitchCase_ptr_ptr) -> Self { Self { __i_: __u.__i_ } }
}

impl __wrap_iter_const_VariableDeclarator_ptr_ptr {
    #[inline]
    pub unsafe fn new_VariableDeclarator_ptr_ptr_0(__u: __wrap_iter_VariableDeclarator_ptr_ptr) -> Self {
        Self { __i_: __u.__i_ }
    }
}

impl __wrap_iter_const_Member_ptr {
    #[inline]
    pub unsafe fn op_deref(self) -> *const ClassMemberPlan_Member { self.__i_ }
}

impl __wrap_iter_const_ParamSpec_ptr {
    #[inline]
    pub unsafe fn op_deref(self) -> *const ParamSpec { self.__i_ }
}

impl __wrap_iter_const_PrivateName_ptr {
    #[inline]
    pub unsafe fn op_deref(self) -> *const PrivateName { self.__i_ }
}

impl __wrap_iter_const_pair_string_f64_ptr {
    #[inline]
    pub unsafe fn op_deref(self) -> *const pair_string_f64 { self.__i_ }
}

impl __wrap_iter_const_pair_string_JsonValue_ptr {
    #[inline]
    pub unsafe fn op_deref(self) -> *const pair_string_JsonValue { self.__i_ }
}

impl __wrap_iter_const_pair_u32_f64_ptr {
    #[inline]
    pub unsafe fn op_deref(self) -> *const pair_u32_f64 { self.__i_ }
}

impl __wrap_iter_const_FakeComponent_ptr_ptr {
    #[inline]
    pub unsafe fn op_deref(self) -> *const *mut FakeComponent { self.__i_ }
}

impl __wrap_iter_Entry_ptr {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut RarityState_Entry { self.__i_ }
}

impl __wrap_iter_BuiltinFunction_ptr {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut BuiltinFunction { self.__i_ }
}

impl __wrap_iter_TargetFlagEntry_ptr {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut Fuzzer_TargetFlagEntry { self.__i_ }
}

impl __wrap_iter_const_Generator_ptr_ptr {
    #[inline]
    pub unsafe fn op_deref(self) -> *const *mut Generator { self.__i_ }
}

impl __wrap_iter_JsType_ptr {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut JsType { self.__i_ }
}

impl __wrap_iter_KnownKey_ptr {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut KnownKey { self.__i_ }
}

impl __wrap_iter_const_Mutator_ptr_ptr {
    #[inline]
    pub unsafe fn op_deref(self) -> *const *mut Mutator { self.__i_ }
}

impl __wrap_iter_PrivateName_ptr {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut PrivateName { self.__i_ }
}

impl __wrap_iter_const_Tunable_ptr_ptr {
    #[inline]
    pub unsafe fn op_deref(self) -> *const *mut Tunable { self.__i_ }
}

impl __wrap_iter_Variable_ptr {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut Variable { self.__i_ }
}

impl __wrap_iter_WasmType_ptr {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut WasmType { self.__i_ }
}

impl __wrap_iter_Binding_ptr_ptr {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut *mut Binding { self.__i_ }
}

impl __wrap_iter_const_Binding_ptr_ptr {
    #[inline]
    pub unsafe fn op_deref(self) -> *const *mut Binding { self.__i_ }
}

impl __wrap_iter_Expression_ptr_ptr {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut *mut Expression { self.__i_ }
}

impl __wrap_iter_const_Expression_ptr_ptr {
    #[inline]
    pub unsafe fn op_deref(self) -> *const *mut Expression { self.__i_ }
}

impl __wrap_iter_const_Identifier_ptr_ptr {
    #[inline]
    pub unsafe fn op_deref(self) -> *const *mut Identifier { self.__i_ }
}

impl __wrap_iter_Node_ptr_ptr {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut *mut Node { self.__i_ }
}

impl __wrap_iter_const_Node_ptr_ptr {
    #[inline]
    pub unsafe fn op_deref(self) -> *const *mut Node { self.__i_ }
}

impl __wrap_iter_const_Scope_ptr_ptr {
    #[inline]
    pub unsafe fn op_deref(self) -> *const *mut Scope { self.__i_ }
}

impl __wrap_iter_Statement_ptr_ptr {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut *mut Statement { self.__i_ }
}

impl __wrap_iter_const_Statement_ptr_ptr {
    #[inline]
    pub unsafe fn op_deref(self) -> *const *mut Statement { self.__i_ }
}

impl __wrap_iter_SwitchCase_ptr_ptr {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut *mut SwitchCase { self.__i_ }
}

impl __wrap_iter_const_SwitchCase_ptr_ptr {
    #[inline]
    pub unsafe fn op_deref(self) -> *const *mut SwitchCase { self.__i_ }
}

impl __wrap_iter_VariableDeclarator_ptr_ptr {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut *mut VariableDeclarator { self.__i_ }
}

impl __wrap_iter_const_VariableDeclarator_ptr_ptr {
    #[inline]
    pub unsafe fn op_deref(self) -> *const *mut VariableDeclarator { self.__i_ }
}

impl __wrap_iter_pair_Slot_Statement_ptr_ptr {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut pair_Slot_Statement_ptr { self.__i_ }
}

impl __wrap_iter_pair_string_f64_ptr {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut pair_string_f64 { self.__i_ }
}

impl __wrap_iter_8725 {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut pair_string_view_Expression_ptr { self.__i_ }
}

impl __wrap_iter_const_Member_ptr {
    #[inline]
    pub unsafe fn op_arrow(self) -> *const ClassMemberPlan_Member { __to_address_const_Member(self.__i_) }
}

impl __wrap_iter_const_ParamSpec_ptr {
    #[inline]
    pub unsafe fn op_arrow(self) -> *const ParamSpec { __to_address_const_ParamSpec(self.__i_) }
}

impl __wrap_iter_const_PrivateName_ptr {
    #[inline]
    pub unsafe fn op_arrow(self) -> *const PrivateName { __to_address_const_PrivateName(self.__i_) }
}

impl __Cr___wrap_iter_Tunable_ptr_ptr_cd559 {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut *const Tunable {
        __Cr___to_address_const_Tunable_ptr_Tunable_ptr_ptr_141_824f8(self.__i_)
    }
}

impl __wrap_iter_BuiltinFunction_ptr {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut BuiltinFunction { __to_address_BuiltinFunction(self.__i_) }
}

impl __wrap_iter_TargetFlagEntry_ptr {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut Fuzzer_TargetFlagEntry { __to_address_TargetFlagEntry(self.__i_) }
}

impl __wrap_iter_Generator_ptr_ptr {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut *mut Generator { __to_address_Generator_ptr(self.__i_) }
}

impl __wrap_iter_JsType_ptr {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut JsType { __to_address_JsType(self.__i_) }
}

impl __wrap_iter_KnownKey_ptr {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut KnownKey { __to_address_KnownKey(self.__i_) }
}

impl __wrap_iter_PrivateName_ptr {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut PrivateName { __to_address_PrivateName(self.__i_) }
}

impl __wrap_iter_const_Tunable_ptr_ptr {
    #[inline]
    pub unsafe fn op_arrow(self) -> *const *mut Tunable {
        __Cr___to_address_const_Tunable_ptr_Tunable_ptr_ptr_141_6d5f2(self.__i_)
    }
}

impl __wrap_iter_Variable_ptr {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut Variable { __to_address_Variable(self.__i_) }
}

impl __wrap_iter_WasmType_ptr {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut WasmType { __to_address_WasmType(self.__i_) }
}

impl __wrap_iter_Destructor_ptr {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut Arena_Destructor { __to_address_Destructor(self.__i_) }
}

impl __wrap_iter_Binding_ptr_ptr {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut *mut Binding { __to_address_Binding_ptr(self.__i_) }
}

impl __wrap_iter_Expression_ptr_ptr {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut *mut Expression { __to_address_Expression_ptr(self.__i_) }
}

impl __wrap_iter_Identifier_ptr_ptr {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut *mut Identifier { __to_address_Identifier_ptr(self.__i_) }
}

impl __wrap_iter_Node_ptr_ptr {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut *mut Node { __to_address_Node_ptr(self.__i_) }
}

impl __wrap_iter_Statement_ptr_ptr {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut *mut Statement { __to_address_Statement_ptr(self.__i_) }
}

impl __wrap_iter_const_Statement_ptr_ptr {
    #[inline]
    pub unsafe fn op_arrow(self) -> *const *mut Statement { __to_address_const_Statement_ptr(self.__i_) }
}

impl __wrap_iter_SwitchCase_ptr_ptr {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut *mut SwitchCase { __to_address_SwitchCase_ptr(self.__i_) }
}

impl __wrap_iter_VariableDeclarator_ptr_ptr {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut *mut VariableDeclarator { __to_address_VariableDeclarator_ptr(self.__i_) }
}

impl __wrap_iter_pair_Slot_Statement_ptr_ptr {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut pair_Slot_Statement_ptr { __to_address_pair_Slot_Statement_ptr(self.__i_) }
}

impl __wrap_iter_string_view_ptr {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut string_view { __to_address_string_view(self.__i_) }
}

impl __wrap_iter_vector_usize_ptr {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut vector_usize { __to_address_vector_usize(self.__i_) }
}

impl __wrap_iter_const_Member_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.add(1);
        this
    }
}

impl __wrap_iter_const_ParamSpec_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.add(1);
        this
    }
}

impl __wrap_iter_const_PrivateName_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.add(1);
        this
    }
}

impl __wrap_iter_const_pair_string_f64_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.add(1);
        this
    }
}

impl __wrap_iter_const_pair_string_JsonValue_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.add(1);
        this
    }
}

impl __wrap_iter_const_pair_u32_f64_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.add(1);
        this
    }
}

impl __wrap_iter_const_FakeComponent_ptr_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.add(1);
        this
    }
}

impl __wrap_iter_Entry_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.add(1);
        this
    }
}

impl __wrap_iter_BuiltinFunction_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.add(1);
        this
    }
}

impl __wrap_iter_TargetFlagEntry_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.add(1);
        this
    }
}

impl __wrap_iter_const_Generator_ptr_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.add(1);
        this
    }
}

impl __wrap_iter_JsType_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.add(1);
        this
    }
}

impl __wrap_iter_KnownKey_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.add(1);
        this
    }
}

impl __wrap_iter_const_Mutator_ptr_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.add(1);
        this
    }
}

impl __wrap_iter_PrivateName_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.add(1);
        this
    }
}

impl __wrap_iter_const_Tunable_ptr_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.add(1);
        this
    }
}

impl __wrap_iter_Variable_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.add(1);
        this
    }
}

impl __wrap_iter_WasmType_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.add(1);
        this
    }
}

impl __wrap_iter_Binding_ptr_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.add(1);
        this
    }
}

impl __wrap_iter_const_Binding_ptr_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.add(1);
        this
    }
}

impl __wrap_iter_Expression_ptr_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.add(1);
        this
    }
}

impl __wrap_iter_const_Expression_ptr_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.add(1);
        this
    }
}

impl __wrap_iter_const_Identifier_ptr_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.add(1);
        this
    }
}

impl __wrap_iter_Node_ptr_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.add(1);
        this
    }
}

impl __wrap_iter_const_Node_ptr_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.add(1);
        this
    }
}

impl __wrap_iter_const_Scope_ptr_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.add(1);
        this
    }
}

impl __wrap_iter_Statement_ptr_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.add(1);
        this
    }
}

impl __wrap_iter_const_Statement_ptr_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.add(1);
        this
    }
}

impl __wrap_iter_SwitchCase_ptr_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.add(1);
        this
    }
}

impl __wrap_iter_const_SwitchCase_ptr_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.add(1);
        this
    }
}

impl __wrap_iter_VariableDeclarator_ptr_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.add(1);
        this
    }
}

impl __wrap_iter_const_VariableDeclarator_ptr_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.add(1);
        this
    }
}

impl __wrap_iter_pair_Slot_Statement_ptr_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.add(1);
        this
    }
}

impl __wrap_iter_pair_string_f64_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.add(1);
        this
    }
}

impl __wrap_iter_8725 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.add(1);
        this
    }
}

impl __wrap_iter_Entry_ptr {
    #[inline]
    pub unsafe fn op_dec(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.sub(1);
        this
    }
}

impl __wrap_iter_Variable_ptr {
    #[inline]
    pub unsafe fn op_dec(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.sub(1);
        this
    }
}

impl __wrap_iter_Destructor_ptr {
    #[inline]
    pub unsafe fn op_dec(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.sub(1);
        this
    }
}

impl __wrap_iter_pair_Slot_Statement_ptr_ptr {
    #[inline]
    pub unsafe fn op_dec(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.sub(1);
        this
    }
}

impl __wrap_iter_Variable_ptr_ptr {
    #[inline]
    pub unsafe fn op_add(self, __n: isize) -> Self {
        let mut w = self;
        Self::op_add_assign(&raw mut w, __n);
        w
    }
}

impl __wrap_iter_const_string_view_ptr {
    #[inline]
    pub unsafe fn op_add(self, __n: isize) -> Self {
        let mut w = self;
        Self::op_add_assign(&raw mut w, __n);
        w
    }
}

impl __wrap_iter_Entry_ptr {
    #[inline]
    pub unsafe fn op_add(self, __n: isize) -> Self {
        let mut w = self;
        Self::op_add_assign(&raw mut w, __n);
        w
    }
}

impl __wrap_iter_Generator_ptr_ptr {
    #[inline]
    pub unsafe fn op_add(self, __n: isize) -> Self {
        let mut w = self;
        Self::op_add_assign(&raw mut w, __n);
        w
    }
}

impl __wrap_iter_JsType_ptr {
    #[inline]
    pub unsafe fn op_add(self, __n: isize) -> Self {
        let mut w = self;
        Self::op_add_assign(&raw mut w, __n);
        w
    }
}

impl __wrap_iter_Variable_ptr {
    #[inline]
    pub unsafe fn op_add(self, __n: isize) -> Self {
        let mut w = self;
        Self::op_add_assign(&raw mut w, __n);
        w
    }
}

impl __wrap_iter_WasmType_ptr {
    #[inline]
    pub unsafe fn op_add(self, __n: isize) -> Self {
        let mut w = self;
        Self::op_add_assign(&raw mut w, __n);
        w
    }
}

impl __wrap_iter_Expression_ptr_ptr {
    #[inline]
    pub unsafe fn op_add(self, __n: isize) -> Self {
        let mut w = self;
        Self::op_add_assign(&raw mut w, __n);
        w
    }
}

impl __wrap_iter_Identifier_ptr_ptr {
    #[inline]
    pub unsafe fn op_add(self, __n: isize) -> Self {
        let mut w = self;
        Self::op_add_assign(&raw mut w, __n);
        w
    }
}

impl __wrap_iter_Node_ptr_ptr {
    #[inline]
    pub unsafe fn op_add(self, __n: isize) -> Self {
        let mut w = self;
        Self::op_add_assign(&raw mut w, __n);
        w
    }
}

impl __wrap_iter_Statement_ptr_ptr {
    #[inline]
    pub unsafe fn op_add(self, __n: isize) -> Self {
        let mut w = self;
        Self::op_add_assign(&raw mut w, __n);
        w
    }
}

impl __wrap_iter_const_Statement_ptr_ptr {
    #[inline]
    pub unsafe fn op_add(self, __n: isize) -> Self {
        let mut w = self;
        Self::op_add_assign(&raw mut w, __n);
        w
    }
}

impl __wrap_iter_SwitchCase_ptr_ptr {
    #[inline]
    pub unsafe fn op_add(self, __n: isize) -> Self {
        let mut w = self;
        Self::op_add_assign(&raw mut w, __n);
        w
    }
}

impl __wrap_iter_VariableDeclarator_ptr_ptr {
    #[inline]
    pub unsafe fn op_add(self, __n: isize) -> Self {
        let mut w = self;
        Self::op_add_assign(&raw mut w, __n);
        w
    }
}

impl __wrap_iter_pair_Slot_Statement_ptr_ptr {
    #[inline]
    pub unsafe fn op_add(self, __n: isize) -> Self {
        let mut w = self;
        Self::op_add_assign(&raw mut w, __n);
        w
    }
}

impl __wrap_iter_string_view_ptr {
    #[inline]
    pub unsafe fn op_add(self, __n: isize) -> Self {
        let mut w = self;
        Self::op_add_assign(&raw mut w, __n);
        w
    }
}

impl __wrap_iter_Variable_ptr_ptr {
    #[inline]
    pub unsafe fn op_add_assign(this: *mut Self, __n: isize) -> *mut Self {
        (*this).__i_ = (*this).__i_.offset(__n);
        this
    }
}

impl __wrap_iter_const_string_view_ptr {
    #[inline]
    pub unsafe fn op_add_assign(this: *mut Self, __n: isize) -> *mut Self {
        (*this).__i_ = (*this).__i_.offset(__n);
        this
    }
}

impl __wrap_iter_Entry_ptr {
    #[inline]
    pub unsafe fn op_add_assign(this: *mut Self, __n: isize) -> *mut Self {
        (*this).__i_ = (*this).__i_.offset(__n);
        this
    }
}

impl __wrap_iter_Generator_ptr_ptr {
    #[inline]
    pub unsafe fn op_add_assign(this: *mut Self, __n: isize) -> *mut Self {
        (*this).__i_ = (*this).__i_.offset(__n);
        this
    }
}

impl __wrap_iter_JsType_ptr {
    #[inline]
    pub unsafe fn op_add_assign(this: *mut Self, __n: isize) -> *mut Self {
        (*this).__i_ = (*this).__i_.offset(__n);
        this
    }
}

impl __wrap_iter_Variable_ptr {
    #[inline]
    pub unsafe fn op_add_assign(this: *mut Self, __n: isize) -> *mut Self {
        (*this).__i_ = (*this).__i_.offset(__n);
        this
    }
}

impl __wrap_iter_WasmType_ptr {
    #[inline]
    pub unsafe fn op_add_assign(this: *mut Self, __n: isize) -> *mut Self {
        (*this).__i_ = (*this).__i_.offset(__n);
        this
    }
}

impl __wrap_iter_Expression_ptr_ptr {
    #[inline]
    pub unsafe fn op_add_assign(this: *mut Self, __n: isize) -> *mut Self {
        (*this).__i_ = (*this).__i_.offset(__n);
        this
    }
}

impl __wrap_iter_Identifier_ptr_ptr {
    #[inline]
    pub unsafe fn op_add_assign(this: *mut Self, __n: isize) -> *mut Self {
        (*this).__i_ = (*this).__i_.offset(__n);
        this
    }
}

impl __wrap_iter_Node_ptr_ptr {
    #[inline]
    pub unsafe fn op_add_assign(this: *mut Self, __n: isize) -> *mut Self {
        (*this).__i_ = (*this).__i_.offset(__n);
        this
    }
}

impl __wrap_iter_Statement_ptr_ptr {
    #[inline]
    pub unsafe fn op_add_assign(this: *mut Self, __n: isize) -> *mut Self {
        (*this).__i_ = (*this).__i_.offset(__n);
        this
    }
}

impl __wrap_iter_const_Statement_ptr_ptr {
    #[inline]
    pub unsafe fn op_add_assign(this: *mut Self, __n: isize) -> *mut Self {
        (*this).__i_ = (*this).__i_.offset(__n);
        this
    }
}

impl __wrap_iter_SwitchCase_ptr_ptr {
    #[inline]
    pub unsafe fn op_add_assign(this: *mut Self, __n: isize) -> *mut Self {
        (*this).__i_ = (*this).__i_.offset(__n);
        this
    }
}

impl __wrap_iter_VariableDeclarator_ptr_ptr {
    #[inline]
    pub unsafe fn op_add_assign(this: *mut Self, __n: isize) -> *mut Self {
        (*this).__i_ = (*this).__i_.offset(__n);
        this
    }
}

impl __wrap_iter_pair_Slot_Statement_ptr_ptr {
    #[inline]
    pub unsafe fn op_add_assign(this: *mut Self, __n: isize) -> *mut Self {
        (*this).__i_ = (*this).__i_.offset(__n);
        this
    }
}

impl __wrap_iter_string_view_ptr {
    #[inline]
    pub unsafe fn op_add_assign(this: *mut Self, __n: isize) -> *mut Self {
        (*this).__i_ = (*this).__i_.offset(__n);
        this
    }
}

impl __wrap_iter_Accessor_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut GenReturnOverride_Accessor { self.__i_.offset(__n) }
}

impl __wrap_iter_Candidate_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut CodeGen_BooleanMethodCall_Candidate { self.__i_.offset(__n) }
}

impl __wrap_iter_Receiver_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut GenReturnOverride_Receiver { self.__i_.offset(__n) }
}

impl __wrap_iter_ViewInfo_ptr_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut *const ViewInfo { self.__i_.offset(__n) }
}

impl __wrap_iter_BuiltinGlobal_ptr_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut *const BuiltinGlobal { self.__i_.offset(__n) }
}

impl __wrap_iter_Component_ptr_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut *const Component { self.__i_.offset(__n) }
}

impl __wrap_iter_KnownKey_ptr_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut *const KnownKey { self.__i_.offset(__n) }
}

impl __wrap_iter_PrivateName_ptr_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut *const PrivateName { self.__i_.offset(__n) }
}

impl __wrap_iter_Program_ptr_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut *const Program { self.__i_.offset(__n) }
}

impl __wrap_iter_Variable_ptr_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut *const Variable { self.__i_.offset(__n) }
}

impl __wrap_iter_const_usize_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *const usize { self.__i_.offset(__n) }
}

impl __Cr___wrap_iter_Slot_ptr_e4490 {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut ExpressionSimplifier_Slot { self.__i_.offset(__n) }
}

impl __wrap_iter_Hit_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut Hit { self.__i_.offset(__n) }
}

impl __wrap_iter_HostObject_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut HostObject { self.__i_.offset(__n) }
}

impl __wrap_iter_Param_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut Param { self.__i_.offset(__n) }
}

impl __wrap_iter_Entry_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut RarityState_Entry { self.__i_.offset(__n) }
}

impl __wrap_iter_Rule_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut Rule { self.__i_.offset(__n) }
}

impl __wrap_iter_ViewInfo_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut ViewInfo { self.__i_.offset(__n) }
}

impl __wrap_iter_Global_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut WasmBuilder_Global { self.__i_.offset(__n) }
}

impl __wrap_iter_MemberSlot_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut Builder_MemberSlot { self.__i_.offset(__n) }
}

impl __Cr___wrap_iter_Slot_ptr_0e8d7 {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut Builder_Slot { self.__i_.offset(__n) }
}

impl __wrap_iter_BuiltinFunction_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut BuiltinFunction { self.__i_.offset(__n) }
}

impl __wrap_iter_BuiltinGlobal_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut BuiltinGlobal { self.__i_.offset(__n) }
}

impl __wrap_iter_BuiltinType_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut BuiltinType { self.__i_.offset(__n) }
}

impl __wrap_iter_CaptureTrigger_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut CaptureTrigger { self.__i_.offset(__n) }
}

impl __wrap_iter_Member_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut ClassMemberPlan_Member { self.__i_.offset(__n) }
}

impl __wrap_iter_Region_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut CoverageMap_Region { self.__i_.offset(__n) }
}

impl __wrap_iter_WatchRun_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut CoverageMap_WatchRun { self.__i_.offset(__n) }
}

impl __wrap_iter_DiscoveredApi_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut DiscoveredApi { self.__i_.offset(__n) }
}

impl __wrap_iter_DiscoveredMember_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut DiscoveredMember { self.__i_.offset(__n) }
}

impl __wrap_iter_EnumList_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut EnumList { self.__i_.offset(__n) }
}

impl __wrap_iter_DiscoveredSignatureEntry_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut Environment_DiscoveredSignatureEntry { self.__i_.offset(__n) }
}

impl __wrap_iter_ExploreArg_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut ExploreArg { self.__i_.offset(__n) }
}

impl __wrap_iter_ExploreProbe_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut ExploreProbe { self.__i_.offset(__n) }
}

impl __wrap_iter_TargetFlagEntry_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut Fuzzer_TargetFlagEntry { self.__i_.offset(__n) }
}

impl __wrap_iter_GenContext_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut GenContext { self.__i_.offset(__n) }
}

impl __wrap_iter_Generator_ptr_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut *mut Generator { self.__i_.offset(__n) }
}

impl __wrap_iter_JsType_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut JsType { self.__i_.offset(__n) }
}

impl __wrap_iter_JsonValue_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut JsonValue { self.__i_.offset(__n) }
}

impl __wrap_iter_KnownKey_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut KnownKey { self.__i_.offset(__n) }
}

impl __wrap_iter_Mutator_ptr_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut *mut Mutator { self.__i_.offset(__n) }
}

impl __wrap_iter_OptionsBag_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut OptionsBag { self.__i_.offset(__n) }
}

impl __wrap_iter_PrivateName_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut PrivateName { self.__i_.offset(__n) }
}

impl __wrap_iter_Reducer_ptr_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut *mut Reducer { self.__i_.offset(__n) }
}

impl __Cr___wrap_iter_Tunable_ptr_ptr_8b4ae {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut *mut Tunable { self.__i_.offset(__n) }
}

impl __wrap_iter_Variable_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut Variable { self.__i_.offset(__n) }
}

impl __wrap_iter_WasmSignature_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut WasmSignature { self.__i_.offset(__n) }
}

impl __wrap_iter_WasmType_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut WasmType { self.__i_.offset(__n) }
}

impl __wrap_iter_Destructor_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut Arena_Destructor { self.__i_.offset(__n) }
}

impl __wrap_iter_Segment_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut Arena_Segment { self.__i_.offset(__n) }
}

impl __wrap_iter_Binding_ptr_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut *mut Binding { self.__i_.offset(__n) }
}

impl __wrap_iter_Expression_ptr_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut *mut Expression { self.__i_.offset(__n) }
}

impl __wrap_iter_const_Expression_ptr_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *const *mut Expression { self.__i_.offset(__n) }
}

impl __wrap_iter_Identifier_ptr_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut *mut Identifier { self.__i_.offset(__n) }
}

impl __wrap_iter_Node_ptr_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut *mut Node { self.__i_.offset(__n) }
}

impl __wrap_iter_NodeSpan_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut NodeSpan { self.__i_.offset(__n) }
}

impl __wrap_iter_FunctionState_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut Parser_FunctionState { self.__i_.offset(__n) }
}

impl __wrap_iter_Scope_ptr_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut *mut Scope { self.__i_.offset(__n) }
}

impl __wrap_iter_AnnexBFunction_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut ScopeBuilder_AnnexBFunction { self.__i_.offset(__n) }
}

impl __wrap_iter_PendingReference_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut ScopeBuilder_PendingReference { self.__i_.offset(__n) }
}

impl __wrap_iter_Statement_ptr_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut *mut Statement { self.__i_.offset(__n) }
}

impl __wrap_iter_SwitchCase_ptr_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut *mut SwitchCase { self.__i_.offset(__n) }
}

impl __wrap_iter_TemplateElement_ptr_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut *mut TemplateElement { self.__i_.offset(__n) }
}

impl __wrap_iter_VariableDeclarator_ptr_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut *mut VariableDeclarator { self.__i_.offset(__n) }
}

impl __wrap_iter_9fbc {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut pair_d135 { self.__i_.offset(__n) }
}

impl __wrap_iter_pair_Slot_Statement_ptr_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut pair_Slot_Statement_ptr { self.__i_.offset(__n) }
}

impl __wrap_iter_pair_string_JsonValue_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut pair_string_JsonValue { self.__i_.offset(__n) }
}

impl __wrap_iter_pair_string_view_bool_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut pair_string_view_bool { self.__i_.offset(__n) }
}

impl __wrap_iter_pair_string_view_i32_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut pair_string_view_i32 { self.__i_.offset(__n) }
}

impl __wrap_iter_8725 {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut pair_string_view_Expression_ptr { self.__i_.offset(__n) }
}

impl __wrap_iter_pair_u32_f64_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut pair_u32_f64 { self.__i_.offset(__n) }
}

impl __wrap_iter_ProgramPtr_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut ProgramPtr { self.__i_.offset(__n) }
}

impl __wrap_iter_thread_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut thread { self.__i_.offset(__n) }
}

impl __wrap_iter_unique_ptr_Generator_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut unique_ptr_Generator { self.__i_.offset(__n) }
}

impl __wrap_iter_unique_ptr_Mutator_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut unique_ptr_Mutator { self.__i_.offset(__n) }
}

impl __wrap_iter_unique_ptr_Reducer_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut unique_ptr_Reducer { self.__i_.offset(__n) }
}

impl __wrap_iter_unique_ptr_Worker_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut unique_ptr_Worker { self.__i_.offset(__n) }
}

impl __wrap_iter_vector_Expression_ptr_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut vector_Expression_ptr { self.__i_.offset(__n) }
}

impl __wrap_iter_vector_Statement_ptr_ptr_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut *mut vector_Statement_ptr { self.__i_.offset(__n) }
}

impl __wrap_iter_vector_Statement_ptr_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut vector_Statement_ptr { self.__i_.offset(__n) }
}

impl __wrap_iter_vector_usize_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut vector_usize { self.__i_.offset(__n) }
}

impl __wrap_iter_Accessor_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut GenReturnOverride_Accessor) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_Candidate_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut CodeGen_BooleanMethodCall_Candidate) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_Receiver_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut GenReturnOverride_Receiver) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_const_Param_ptr {
    #[inline]
    pub unsafe fn new(__x: *const Param) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_ViewInfo_ptr_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut *const ViewInfo) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_const_ArgSpec_ptr {
    #[inline]
    pub unsafe fn new(__x: *const ArgSpec) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_const_BuiltinFunction_ptr {
    #[inline]
    pub unsafe fn new(__x: *const BuiltinFunction) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_BuiltinGlobal_ptr_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut *const BuiltinGlobal) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_const_BuiltinGlobal_ptr {
    #[inline]
    pub unsafe fn new(__x: *const BuiltinGlobal) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_const_BuiltinType_ptr {
    #[inline]
    pub unsafe fn new(__x: *const BuiltinType) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_const_CaptureTrigger_ptr {
    #[inline]
    pub unsafe fn new(__x: *const CaptureTrigger) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_const_Member_ptr {
    #[inline]
    pub unsafe fn new(__x: *const ClassMemberPlan_Member) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_Component_ptr_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut *const Component) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_const_Component_ptr_ptr {
    #[inline]
    pub unsafe fn new(__x: *const *const Component) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_const_Region_ptr {
    #[inline]
    pub unsafe fn new(__x: *const CoverageMap_Region) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_const_DiscoveredApi_ptr {
    #[inline]
    pub unsafe fn new(__x: *const DiscoveredApi) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_const_EnumList_ptr {
    #[inline]
    pub unsafe fn new(__x: *const EnumList) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_c534 {
    #[inline]
    pub unsafe fn new(__x: *const Environment_DiscoveredSignatureEntry) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_const_ExploreArg_ptr {
    #[inline]
    pub unsafe fn new(__x: *const ExploreArg) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_const_ExploreProbe_ptr {
    #[inline]
    pub unsafe fn new(__x: *const ExploreProbe) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_const_JsType_ptr {
    #[inline]
    pub unsafe fn new(__x: *const JsType) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_const_JsonValue_ptr {
    #[inline]
    pub unsafe fn new(__x: *const JsonValue) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_KnownKey_ptr_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut *const KnownKey) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_const_KnownKey_ptr {
    #[inline]
    pub unsafe fn new(__x: *const KnownKey) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_const_OptionsBag_ptr {
    #[inline]
    pub unsafe fn new(__x: *const OptionsBag) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_const_ParamSpec_ptr {
    #[inline]
    pub unsafe fn new(__x: *const ParamSpec) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_PrivateName_ptr_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut *const PrivateName) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_const_PrivateName_ptr {
    #[inline]
    pub unsafe fn new(__x: *const PrivateName) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_Program_ptr_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut *const Program) -> Self { Self { __i_: __x } }
}

impl __Cr___wrap_iter_Tunable_ptr_ptr_cd559 {
    #[inline]
    pub unsafe fn new(__x: *mut *const Tunable) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_Variable_ptr_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut *const Variable) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_const_Variable_ptr {
    #[inline]
    pub unsafe fn new(__x: *const Variable) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_const_Variable_ptr_ptr {
    #[inline]
    pub unsafe fn new(__x: *const *const Variable) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_const_WasmType_ptr {
    #[inline]
    pub unsafe fn new(__x: *const WasmType) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_const_pair_string_f64_ptr {
    #[inline]
    pub unsafe fn new(__x: *const pair_string_f64) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_const_pair_string_JsonValue_ptr {
    #[inline]
    pub unsafe fn new(__x: *const pair_string_JsonValue) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_const_pair_u32_f64_ptr {
    #[inline]
    pub unsafe fn new(__x: *const pair_u32_f64) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_const_unique_ptr_Generator_ptr {
    #[inline]
    pub unsafe fn new(__x: *const unique_ptr_Generator) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_const_unique_ptr_Mutator_ptr {
    #[inline]
    pub unsafe fn new(__x: *const unique_ptr_Mutator) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_const_unique_ptr_Reducer_ptr {
    #[inline]
    pub unsafe fn new(__x: *const unique_ptr_Reducer) -> Self { Self { __i_: __x } }
}

impl __Cr___wrap_iter_Slot_ptr_e4490 {
    #[inline]
    pub unsafe fn new(__x: *mut ExpressionSimplifier_Slot) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_const_FakeComponent_ptr_ptr {
    #[inline]
    pub unsafe fn new(__x: *const *mut FakeComponent) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_FileResult_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut FileResult) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_Hit_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut Hit) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_HostObject_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut HostObject) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_Param_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut Param) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_Entry_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut RarityState_Entry) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_Rule_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut Rule) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_ViewInfo_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut ViewInfo) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_Global_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut WasmBuilder_Global) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_AmplifyStrategyInfo_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut AmplifyStrategyInfo) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_ApiGenerator_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut ApiGenerator) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_MemberSlot_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut Builder_MemberSlot) -> Self { Self { __i_: __x } }
}

impl __Cr___wrap_iter_Slot_ptr_0e8d7 {
    #[inline]
    pub unsafe fn new(__x: *mut Builder_Slot) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_BuiltinFunction_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut BuiltinFunction) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_BuiltinGlobal_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut BuiltinGlobal) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_BuiltinType_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut BuiltinType) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_CaptureTrigger_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut CaptureTrigger) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_Member_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut ClassMemberPlan_Member) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_Region_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut CoverageMap_Region) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_WatchRun_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut CoverageMap_WatchRun) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_DiscoveredApi_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut DiscoveredApi) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_DiscoveredMember_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut DiscoveredMember) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_EnumList_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut EnumList) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_DiscoveredSignatureEntry_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut Environment_DiscoveredSignatureEntry) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_ExploreArg_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut ExploreArg) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_ExploreProbe_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut ExploreProbe) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_TargetFlagEntry_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut Fuzzer_TargetFlagEntry) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_GenContext_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut GenContext) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_Generator_ptr_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut *mut Generator) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_const_Generator_ptr_ptr {
    #[inline]
    pub unsafe fn new(__x: *const *mut Generator) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_JsType_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut JsType) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_JsonValue_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut JsonValue) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_KnownKey_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut KnownKey) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_Mutator_ptr_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut *mut Mutator) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_const_Mutator_ptr_ptr {
    #[inline]
    pub unsafe fn new(__x: *const *mut Mutator) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_OptionsBag_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut OptionsBag) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_PrivateName_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut PrivateName) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_Reducer_ptr_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut *mut Reducer) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_ShapesGenerator_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut ShapesGenerator) -> Self { Self { __i_: __x } }
}

impl __Cr___wrap_iter_Tunable_ptr_ptr_8b4ae {
    #[inline]
    pub unsafe fn new(__x: *mut *mut Tunable) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_const_Tunable_ptr_ptr {
    #[inline]
    pub unsafe fn new(__x: *const *mut Tunable) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_Variable_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut Variable) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_WasmSignature_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut WasmSignature) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_WasmType_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut WasmType) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_Destructor_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut Arena_Destructor) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_Segment_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut Arena_Segment) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_Binding_ptr_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut *mut Binding) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_const_Binding_ptr_ptr {
    #[inline]
    pub unsafe fn new(__x: *const *mut Binding) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_Expression_ptr_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut *mut Expression) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_const_Expression_ptr_ptr {
    #[inline]
    pub unsafe fn new(__x: *const *mut Expression) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_Identifier_ptr_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut *mut Identifier) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_const_Identifier_ptr_ptr {
    #[inline]
    pub unsafe fn new(__x: *const *mut Identifier) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_Node_ptr_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut *mut Node) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_const_Node_ptr_ptr {
    #[inline]
    pub unsafe fn new(__x: *const *mut Node) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_NodeSpan_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut NodeSpan) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_FunctionState_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut Parser_FunctionState) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_Scope_ptr_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut *mut Scope) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_const_Scope_ptr_ptr {
    #[inline]
    pub unsafe fn new(__x: *const *mut Scope) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_AnnexBFunction_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut ScopeBuilder_AnnexBFunction) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_PendingReference_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut ScopeBuilder_PendingReference) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_Statement_ptr_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut *mut Statement) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_const_Statement_ptr_ptr {
    #[inline]
    pub unsafe fn new(__x: *const *mut Statement) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_SwitchCase_ptr_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut *mut SwitchCase) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_const_SwitchCase_ptr_ptr {
    #[inline]
    pub unsafe fn new(__x: *const *mut SwitchCase) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_TemplateElement_ptr_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut *mut TemplateElement) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_VariableDeclarator_ptr_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut *mut VariableDeclarator) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_const_VariableDeclarator_ptr_ptr {
    #[inline]
    pub unsafe fn new(__x: *const *mut VariableDeclarator) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_9fbc {
    #[inline]
    pub unsafe fn new(__x: *mut pair_d135) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_pair_Slot_Statement_ptr_ptr {
    #[inline]
    pub unsafe fn new_pair_Slot_Statement_ptr_ptr(__x: *mut pair_Slot_Statement_ptr) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_pair_string_JsonValue_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut pair_string_JsonValue) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_pair_string_view_bool_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut pair_string_view_bool) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_pair_string_view_i32_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut pair_string_view_i32) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_8725 {
    #[inline]
    pub unsafe fn new(__x: *mut pair_string_view_Expression_ptr) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_pair_u32_f64_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut pair_u32_f64) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_ProgramPtr_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut ProgramPtr) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_unique_ptr_Generator_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut unique_ptr_Generator) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_unique_ptr_Mutator_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut unique_ptr_Mutator) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_unique_ptr_Reducer_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut unique_ptr_Reducer) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_unique_ptr_Worker_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut unique_ptr_Worker) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_vector_Expression_ptr_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut vector_Expression_ptr) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_vector_Statement_ptr_ptr_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut *mut vector_Statement_ptr) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_vector_Statement_ptr_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut vector_Statement_ptr) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_vector_usize_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut vector_usize) -> Self { Self { __i_: __x } }
}

#[inline]
pub unsafe fn op_eq___wrap_iter_pair_Slot_Statement_ptr_ptr_ref(
    p1: __wrap_iter_pair_Slot_Statement_ptr_ptr,
    p2: __wrap_iter_pair_Slot_Statement_ptr_ptr,
) -> bool {
    p1.__i_ == p2.__i_
}

#[inline]
pub unsafe fn op_eq___wrap_iter_const_Expression_ptr_ptr_ref(
    p1: __wrap_iter_const_Expression_ptr_ptr,
    p2: __wrap_iter_const_Expression_ptr_ptr,
) -> bool {
    p1.__i_ == p2.__i_
}

#[inline]
pub unsafe fn op_eq___wrap_iter_const_Node_ptr_ptr_ref(
    p1: __wrap_iter_const_Node_ptr_ptr,
    p2: __wrap_iter_const_Node_ptr_ptr,
) -> bool {
    p1.__i_ == p2.__i_
}

#[inline]
pub unsafe fn op_eq___wrap_iter_const_Variable_ptr_ref(
    p1: __wrap_iter_const_Variable_ptr,
    p2: __wrap_iter_const_Variable_ptr,
) -> bool {
    p1.__i_ == p2.__i_
}

#[inline]
pub unsafe fn op_eq___wrap_iter_const_VariableDeclarator_ptr_ptr_ref(
    p1: __wrap_iter_const_VariableDeclarator_ptr_ptr,
    p2: __wrap_iter_const_VariableDeclarator_ptr_ptr,
) -> bool {
    p1.__i_ == p2.__i_
}

#[inline]
pub unsafe fn op_eq___wrap_iter_const_Tunable_ptr_ptr_ref(
    p1: __wrap_iter_const_Tunable_ptr_ptr,
    p2: __wrap_iter_const_Tunable_ptr_ptr,
) -> bool {
    p1.__i_ == p2.__i_
}

#[inline]
pub unsafe fn op_eq___wrap_iter_Generator_ptr_ptr_ref(
    p1: __wrap_iter_Generator_ptr_ptr,
    p2: __wrap_iter_Generator_ptr_ptr,
) -> bool {
    p1.__i_ == p2.__i_
}

#[inline]
pub unsafe fn op_eq___wrap_iter_const_BuiltinFunction_ptr_ref(
    p1: __wrap_iter_const_BuiltinFunction_ptr,
    p2: __wrap_iter_const_BuiltinFunction_ptr,
) -> bool {
    p1.__i_ == p2.__i_
}

#[inline]
pub unsafe fn op_eq___wrap_iter_Entry_ptr_ref(p1: __wrap_iter_Entry_ptr, p2: __wrap_iter_Entry_ptr) -> bool {
    p1.__i_ == p2.__i_
}

#[inline]
pub unsafe fn op_eq___wrap_iter_TargetFlagEntry_ptr_ref(
    p1: __wrap_iter_TargetFlagEntry_ptr,
    p2: __wrap_iter_TargetFlagEntry_ptr,
) -> bool {
    p1.__i_ == p2.__i_
}

#[inline]
pub unsafe fn op_eq___wrap_iter_const_Scope_ptr_ptr_ref(
    p1: __wrap_iter_const_Scope_ptr_ptr,
    p2: __wrap_iter_const_Scope_ptr_ptr,
) -> bool {
    p1.__i_ == p2.__i_
}

#[inline]
pub unsafe fn op_eq___wrap_iter_const_Binding_ptr_ptr_ref(
    p1: __wrap_iter_const_Binding_ptr_ptr,
    p2: __wrap_iter_const_Binding_ptr_ptr,
) -> bool {
    p1.__i_ == p2.__i_
}

#[inline]
pub unsafe fn op_eq(p1: __wrap_iter_8725, p2: __wrap_iter_8725) -> bool { p1.__i_ == p2.__i_ }

#[inline]
pub unsafe fn op_eq___wrap_iter_Variable_ptr_ref(p1: __wrap_iter_Variable_ptr, p2: __wrap_iter_Variable_ptr) -> bool {
    p1.__i_ == p2.__i_
}

#[inline]
pub unsafe fn op_eq___wrap_iter_const_Generator_ptr_ptr_ref(
    p1: __wrap_iter_const_Generator_ptr_ptr,
    p2: __wrap_iter_const_Generator_ptr_ptr,
) -> bool {
    p1.__i_ == p2.__i_
}

#[inline]
pub unsafe fn op_eq___wrap_iter_const_FakeComponent_ptr_ptr_ref(
    p1: __wrap_iter_const_FakeComponent_ptr_ptr,
    p2: __wrap_iter_const_FakeComponent_ptr_ptr,
) -> bool {
    p1.__i_ == p2.__i_
}

#[inline]
pub unsafe fn op_eq___wrap_iter_const_Member_ptr_ref(
    p1: __wrap_iter_const_Member_ptr,
    p2: __wrap_iter_const_Member_ptr,
) -> bool {
    p1.__i_ == p2.__i_
}

#[inline]
pub unsafe fn op_eq___wrap_iter_const_string_view_ptr_ref(
    p1: __wrap_iter_const_string_view_ptr,
    p2: __wrap_iter_const_string_view_ptr,
) -> bool {
    p1.__i_ == p2.__i_
}

#[inline]
pub unsafe fn op_eq___wrap_iter_Binding_ptr_ptr_ref(
    p1: __wrap_iter_Binding_ptr_ptr,
    p2: __wrap_iter_Binding_ptr_ptr,
) -> bool {
    p1.__i_ == p2.__i_
}

#[inline]
pub unsafe fn op_eq___wrap_iter_Identifier_ptr_ptr_ref(
    p1: __wrap_iter_Identifier_ptr_ptr,
    p2: __wrap_iter_Identifier_ptr_ptr,
) -> bool {
    p1.__i_ == p2.__i_
}

#[inline]
pub unsafe fn op_eq___wrap_iter_const_Statement_ptr_ptr_ref(
    p1: __wrap_iter_const_Statement_ptr_ptr,
    p2: __wrap_iter_const_Statement_ptr_ptr,
) -> bool {
    p1.__i_ == p2.__i_
}

#[inline]
pub unsafe fn op_eq___wrap_iter_const_ParamSpec_ptr_ref(
    p1: __wrap_iter_const_ParamSpec_ptr,
    p2: __wrap_iter_const_ParamSpec_ptr,
) -> bool {
    p1.__i_ == p2.__i_
}

#[inline]
pub unsafe fn op_eq___wrap_iter_KnownKey_ptr_ref(p1: __wrap_iter_KnownKey_ptr, p2: __wrap_iter_KnownKey_ptr) -> bool {
    p1.__i_ == p2.__i_
}

#[inline]
pub unsafe fn op_eq___wrap_iter_PrivateName_ptr_ref(
    p1: __wrap_iter_PrivateName_ptr,
    p2: __wrap_iter_PrivateName_ptr,
) -> bool {
    p1.__i_ == p2.__i_
}

#[inline]
pub unsafe fn op_eq___wrap_iter_string_view_ptr_ref(
    p1: __wrap_iter_string_view_ptr,
    p2: __wrap_iter_string_view_ptr,
) -> bool {
    p1.__i_ == p2.__i_
}

#[inline]
pub unsafe fn op_eq___wrap_iter_const_SwitchCase_ptr_ptr_ref(
    p1: __wrap_iter_const_SwitchCase_ptr_ptr,
    p2: __wrap_iter_const_SwitchCase_ptr_ptr,
) -> bool {
    p1.__i_ == p2.__i_
}

#[inline]
pub unsafe fn op_eq___wrap_iter_const_pair_u32_f64_ptr_ref(
    p1: __wrap_iter_const_pair_u32_f64_ptr,
    p2: __wrap_iter_const_pair_u32_f64_ptr,
) -> bool {
    p1.__i_ == p2.__i_
}

#[inline]
pub unsafe fn op_eq___wrap_iter_Expression_ptr_ptr_ref(
    p1: __wrap_iter_Expression_ptr_ptr,
    p2: __wrap_iter_Expression_ptr_ptr,
) -> bool {
    p1.__i_ == p2.__i_
}

#[inline]
pub unsafe fn op_eq___wrap_iter_const_PrivateName_ptr_ref(
    p1: __wrap_iter_const_PrivateName_ptr,
    p2: __wrap_iter_const_PrivateName_ptr,
) -> bool {
    p1.__i_ == p2.__i_
}

#[inline]
pub unsafe fn op_eq___wrap_iter_const_pair_string_f64_ptr_ref(
    p1: __wrap_iter_const_pair_string_f64_ptr,
    p2: __wrap_iter_const_pair_string_f64_ptr,
) -> bool {
    p1.__i_ == p2.__i_
}

#[inline]
pub unsafe fn op_eq___wrap_iter_BuiltinFunction_ptr_ref(
    p1: __wrap_iter_BuiltinFunction_ptr,
    p2: __wrap_iter_BuiltinFunction_ptr,
) -> bool {
    p1.__i_ == p2.__i_
}

#[inline]
pub unsafe fn op_eq___wrap_iter_const_Mutator_ptr_ptr_ref(
    p1: __wrap_iter_const_Mutator_ptr_ptr,
    p2: __wrap_iter_const_Mutator_ptr_ptr,
) -> bool {
    p1.__i_ == p2.__i_
}

#[inline]
pub unsafe fn op_eq___wrap_iter_Destructor_ptr_ref(
    p1: __wrap_iter_Destructor_ptr,
    p2: __wrap_iter_Destructor_ptr,
) -> bool {
    p1.__i_ == p2.__i_
}

#[inline]
pub unsafe fn op_eq___wrap_iter_Statement_ptr_ptr_ref(
    p1: __wrap_iter_Statement_ptr_ptr,
    p2: __wrap_iter_Statement_ptr_ptr,
) -> bool {
    p1.__i_ == p2.__i_
}

#[inline]
pub unsafe fn op_eq___wrap_iter_pair_string_f64_ptr_ref(
    p1: __wrap_iter_pair_string_f64_ptr,
    p2: __wrap_iter_pair_string_f64_ptr,
) -> bool {
    p1.__i_ == p2.__i_
}

#[inline]
pub unsafe fn op_eq___wrap_iter_Node_ptr_ptr_ref(p1: __wrap_iter_Node_ptr_ptr, p2: __wrap_iter_Node_ptr_ptr) -> bool {
    p1.__i_ == p2.__i_
}

#[inline]
pub unsafe fn op_eq___wrap_iter_const_Identifier_ptr_ptr_ref(
    p1: __wrap_iter_const_Identifier_ptr_ptr,
    p2: __wrap_iter_const_Identifier_ptr_ptr,
) -> bool {
    p1.__i_ == p2.__i_
}

#[inline]
pub unsafe fn op_eq___wrap_iter_const_pair_string_JsonValue_ptr_ref(
    p1: __wrap_iter_const_pair_string_JsonValue_ptr,
    p2: __wrap_iter_const_pair_string_JsonValue_ptr,
) -> bool {
    p1.__i_ == p2.__i_
}

#[inline]
pub unsafe fn op_eq_Variable_ptr_ptr(
    __x: __wrap_iter_const_Variable_ptr_ptr,
    __y: __wrap_iter_Variable_ptr_ptr,
) -> bool {
    __x.__i_ == __y.__i_ as *const *const Variable
}

#[inline]
pub unsafe fn op_eq_Expression_ptr_ptr(
    __x: __wrap_iter_const_Expression_ptr_ptr,
    __y: __wrap_iter_Expression_ptr_ptr,
) -> bool {
    __x.__i_ == __y.__i_ as *const *mut Expression
}

#[inline]
pub unsafe fn op_eq_Node_ptr_ptr(__x: __wrap_iter_const_Node_ptr_ptr, __y: __wrap_iter_Node_ptr_ptr) -> bool {
    __x.__i_ == __y.__i_ as *const *mut Node
}

#[inline]
pub unsafe fn op_eq_Statement_ptr_ptr(
    __x: __wrap_iter_const_Statement_ptr_ptr,
    __y: __wrap_iter_Statement_ptr_ptr,
) -> bool {
    __x.__i_ == __y.__i_ as *const *mut Statement
}

#[inline]
pub unsafe fn op_cmp_const_BuiltinFunction_ptr(
    __x: __wrap_iter_const_BuiltinFunction_ptr,
    __y: __wrap_iter_const_BuiltinFunction_ptr,
) -> strong_ordering {
    if __x.__i_ < __y.__i_ {
        strong_ordering::less
    } else if __x.__i_ > __y.__i_ {
        strong_ordering::greater
    } else {
        strong_ordering::equal
    }
}

#[inline]
pub unsafe fn op_cmp_const_PrivateName_ptr(
    __x: __wrap_iter_const_PrivateName_ptr,
    __y: __wrap_iter_const_PrivateName_ptr,
) -> strong_ordering {
    if __x.__i_ < __y.__i_ {
        strong_ordering::less
    } else if __x.__i_ > __y.__i_ {
        strong_ordering::greater
    } else {
        strong_ordering::equal
    }
}

#[inline]
pub unsafe fn op_cmp_const_Variable_ptr(
    __x: __wrap_iter_const_Variable_ptr,
    __y: __wrap_iter_const_Variable_ptr,
) -> strong_ordering {
    if __x.__i_ < __y.__i_ {
        strong_ordering::less
    } else if __x.__i_ > __y.__i_ {
        strong_ordering::greater
    } else {
        strong_ordering::equal
    }
}

#[inline]
pub unsafe fn op_cmp_Variable_ptr(__x: __wrap_iter_Variable_ptr, __y: __wrap_iter_Variable_ptr) -> strong_ordering {
    if __x.__i_ < __y.__i_ {
        strong_ordering::less
    } else if __x.__i_ > __y.__i_ {
        strong_ordering::greater
    } else {
        strong_ordering::equal
    }
}

#[inline]
pub unsafe fn op_cmp_const_Binding_ptr_ptr(
    __x: __wrap_iter_const_Binding_ptr_ptr,
    __y: __wrap_iter_const_Binding_ptr_ptr,
) -> strong_ordering {
    if __x.__i_ < __y.__i_ {
        strong_ordering::less
    } else if __x.__i_ > __y.__i_ {
        strong_ordering::greater
    } else {
        strong_ordering::equal
    }
}

#[inline]
pub unsafe fn op_cmp_const_Expression_ptr_ptr(
    __x: __wrap_iter_const_Expression_ptr_ptr,
    __y: __wrap_iter_const_Expression_ptr_ptr,
) -> strong_ordering {
    if __x.__i_ < __y.__i_ {
        strong_ordering::less
    } else if __x.__i_ > __y.__i_ {
        strong_ordering::greater
    } else {
        strong_ordering::equal
    }
}

#[inline]
pub unsafe fn op_cmp_const_Node_ptr_ptr(
    __x: __wrap_iter_const_Node_ptr_ptr,
    __y: __wrap_iter_const_Node_ptr_ptr,
) -> strong_ordering {
    if __x.__i_ < __y.__i_ {
        strong_ordering::less
    } else if __x.__i_ > __y.__i_ {
        strong_ordering::greater
    } else {
        strong_ordering::equal
    }
}

#[inline]
pub unsafe fn op_cmp_const_Statement_ptr_ptr(
    __x: __wrap_iter_const_Statement_ptr_ptr,
    __y: __wrap_iter_const_Statement_ptr_ptr,
) -> strong_ordering {
    if __x.__i_ < __y.__i_ {
        strong_ordering::less
    } else if __x.__i_ > __y.__i_ {
        strong_ordering::greater
    } else {
        strong_ordering::equal
    }
}

#[inline]
pub unsafe fn op_cmp_const_SwitchCase_ptr_ptr(
    __x: __wrap_iter_const_SwitchCase_ptr_ptr,
    __y: __wrap_iter_const_SwitchCase_ptr_ptr,
) -> strong_ordering {
    if __x.__i_ < __y.__i_ {
        strong_ordering::less
    } else if __x.__i_ > __y.__i_ {
        strong_ordering::greater
    } else {
        strong_ordering::equal
    }
}

#[inline]
pub unsafe fn op_cmp_const_VariableDeclarator_ptr_ptr(
    __x: __wrap_iter_const_VariableDeclarator_ptr_ptr,
    __y: __wrap_iter_const_VariableDeclarator_ptr_ptr,
) -> strong_ordering {
    if __x.__i_ < __y.__i_ {
        strong_ordering::less
    } else if __x.__i_ > __y.__i_ {
        strong_ordering::greater
    } else {
        strong_ordering::equal
    }
}

#[inline]
pub unsafe fn op_sub_const_BuiltinFunction_ptr(
    __x: __wrap_iter_const_BuiltinFunction_ptr,
    __y: __wrap_iter_const_BuiltinFunction_ptr,
) -> isize {
    rt::ptr_diff(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_sub_const_PrivateName_ptr(
    __x: __wrap_iter_const_PrivateName_ptr,
    __y: __wrap_iter_const_PrivateName_ptr,
) -> isize {
    rt::ptr_diff(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_sub_const_Variable_ptr(
    __x: __wrap_iter_const_Variable_ptr,
    __y: __wrap_iter_const_Variable_ptr,
) -> isize {
    rt::ptr_diff(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_sub_const_Variable_ptr_ptr(
    __x: __wrap_iter_const_Variable_ptr_ptr,
    __y: __wrap_iter_const_Variable_ptr_ptr,
) -> isize {
    rt::ptr_diff(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_sub_Entry_ptr(__x: __wrap_iter_Entry_ptr, __y: __wrap_iter_Entry_ptr) -> isize {
    rt::ptr_diff(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_sub_BuiltinFunction_ptr(
    __x: __wrap_iter_const_BuiltinFunction_ptr,
    __y: __wrap_iter_BuiltinFunction_ptr,
) -> isize {
    rt::ptr_diff(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_sub_JsType_ptr(__x: __wrap_iter_JsType_ptr, __y: __wrap_iter_JsType_ptr) -> isize {
    rt::ptr_diff(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_sub_JsType_ptr___wrap_iter_const_JsType_ptr_ref(
    __x: __wrap_iter_const_JsType_ptr,
    __y: __wrap_iter_JsType_ptr,
) -> isize {
    rt::ptr_diff(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_sub_PrivateName_ptr(__x: __wrap_iter_PrivateName_ptr, __y: __wrap_iter_PrivateName_ptr) -> isize {
    rt::ptr_diff(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_sub_PrivateName_ptr___wrap_iter_const_PrivateName_ptr_ref(
    __x: __wrap_iter_const_PrivateName_ptr,
    __y: __wrap_iter_PrivateName_ptr,
) -> isize {
    rt::ptr_diff(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_sub_const_Tunable_ptr_ptr(
    __x: __wrap_iter_const_Tunable_ptr_ptr,
    __y: __wrap_iter_const_Tunable_ptr_ptr,
) -> isize {
    rt::ptr_diff(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_sub_Variable_ptr(__x: __wrap_iter_const_Variable_ptr, __y: __wrap_iter_Variable_ptr) -> isize {
    rt::ptr_diff(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_sub_WasmType_ptr___wrap_iter_const_WasmType_ptr_ref(
    __x: __wrap_iter_const_WasmType_ptr,
    __y: __wrap_iter_WasmType_ptr,
) -> isize {
    rt::ptr_diff(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_sub_WasmType_ptr(__x: __wrap_iter_WasmType_ptr, __y: __wrap_iter_WasmType_ptr) -> isize {
    rt::ptr_diff(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_sub_Binding_ptr_ptr(
    __x: __wrap_iter_const_Binding_ptr_ptr,
    __y: __wrap_iter_Binding_ptr_ptr,
) -> isize {
    rt::ptr_diff(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_sub_const_Binding_ptr_ptr(
    __x: __wrap_iter_const_Binding_ptr_ptr,
    __y: __wrap_iter_const_Binding_ptr_ptr,
) -> isize {
    rt::ptr_diff(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_sub_Expression_ptr_ptr___wrap_iter_const_Expression_ptr_ptr_ref(
    __x: __wrap_iter_const_Expression_ptr_ptr,
    __y: __wrap_iter_Expression_ptr_ptr,
) -> isize {
    rt::ptr_diff(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_sub_Expression_ptr_ptr(
    __x: __wrap_iter_Expression_ptr_ptr,
    __y: __wrap_iter_Expression_ptr_ptr,
) -> isize {
    rt::ptr_diff(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_sub_const_Expression_ptr_ptr(
    __x: __wrap_iter_const_Expression_ptr_ptr,
    __y: __wrap_iter_const_Expression_ptr_ptr,
) -> isize {
    rt::ptr_diff(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_sub_Node_ptr_ptr___wrap_iter_const_Node_ptr_ptr_ref(
    __x: __wrap_iter_const_Node_ptr_ptr,
    __y: __wrap_iter_Node_ptr_ptr,
) -> isize {
    rt::ptr_diff(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_sub_Node_ptr_ptr(__x: __wrap_iter_Node_ptr_ptr, __y: __wrap_iter_Node_ptr_ptr) -> isize {
    rt::ptr_diff(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_sub_const_Node_ptr_ptr(
    __x: __wrap_iter_const_Node_ptr_ptr,
    __y: __wrap_iter_const_Node_ptr_ptr,
) -> isize {
    rt::ptr_diff(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_sub_Statement_ptr_ptr___wrap_iter_const_Statement_ptr_ptr_ref(
    __x: __wrap_iter_const_Statement_ptr_ptr,
    __y: __wrap_iter_Statement_ptr_ptr,
) -> isize {
    rt::ptr_diff(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_sub_Statement_ptr_ptr(
    __x: __wrap_iter_Statement_ptr_ptr,
    __y: __wrap_iter_Statement_ptr_ptr,
) -> isize {
    rt::ptr_diff(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_sub_const_Statement_ptr_ptr(
    __x: __wrap_iter_const_Statement_ptr_ptr,
    __y: __wrap_iter_const_Statement_ptr_ptr,
) -> isize {
    rt::ptr_diff(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_sub_SwitchCase_ptr_ptr(
    __x: __wrap_iter_SwitchCase_ptr_ptr,
    __y: __wrap_iter_SwitchCase_ptr_ptr,
) -> isize {
    rt::ptr_diff(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_sub_SwitchCase_ptr_ptr___wrap_iter_const_SwitchCase_ptr_ptr_ref(
    __x: __wrap_iter_const_SwitchCase_ptr_ptr,
    __y: __wrap_iter_SwitchCase_ptr_ptr,
) -> isize {
    rt::ptr_diff(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_sub_const_SwitchCase_ptr_ptr(
    __x: __wrap_iter_const_SwitchCase_ptr_ptr,
    __y: __wrap_iter_const_SwitchCase_ptr_ptr,
) -> isize {
    rt::ptr_diff(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_sub_VariableDeclarator_ptr_ptr___wrap_iter_const_VariableDeclarator_ptr_ptr_ref(
    __x: __wrap_iter_const_VariableDeclarator_ptr_ptr,
    __y: __wrap_iter_VariableDeclarator_ptr_ptr,
) -> isize {
    rt::ptr_diff(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_sub_VariableDeclarator_ptr_ptr(
    __x: __wrap_iter_VariableDeclarator_ptr_ptr,
    __y: __wrap_iter_VariableDeclarator_ptr_ptr,
) -> isize {
    rt::ptr_diff(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_sub_const_VariableDeclarator_ptr_ptr(
    __x: __wrap_iter_const_VariableDeclarator_ptr_ptr,
    __y: __wrap_iter_const_VariableDeclarator_ptr_ptr,
) -> isize {
    rt::ptr_diff(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_sub_pair_Slot_Statement_ptr_ptr(
    __x: __wrap_iter_pair_Slot_Statement_ptr_ptr,
    __y: __wrap_iter_pair_Slot_Statement_ptr_ptr,
) -> isize {
    rt::ptr_diff(__x.__i_, __y.__i_)
}
