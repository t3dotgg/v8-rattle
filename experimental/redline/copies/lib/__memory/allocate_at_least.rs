//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__memory/allocate_at_least.h

use crate::experimental::redline::base::json_parser::JsonValue;
use crate::experimental::redline::commands::roundtrip_command::FileResult;
use crate::experimental::redline::commands::selftest_selection::FakeComponent;
use crate::experimental::redline::copies::lib::__memory::allocator::{
    __Cr_allocator_Slot_906d2, __Cr_allocator_Slot_d3b06, allocator_Accessor, allocator_AmplifyStrategyInfo,
    allocator_AnnexBFunction, allocator_ApiGenerator, allocator_ArgSpec, allocator_Binding_ptr,
    allocator_BuiltinFunction, allocator_BuiltinGlobal, allocator_BuiltinType, allocator_Candidate,
    allocator_CaptureTrigger, allocator_Destructor, allocator_DiscoveredApi, allocator_DiscoveredMember,
    allocator_DiscoveredSignatureEntry, allocator_Entry, allocator_EnumList, allocator_ExploreArg,
    allocator_ExploreProbe, allocator_Expression_ptr, allocator_FakeComponent_ptr, allocator_FileResult,
    allocator_FunctionState, allocator_GenContext, allocator_Generator_ptr, allocator_Global, allocator_Hit,
    allocator_HostObject, allocator_Identifier_ptr, allocator_JsType, allocator_JsonValue, allocator_KnownKey,
    allocator_Member, allocator_MemberSlot, allocator_Mutator_ptr, allocator_NativeFunction, allocator_NodeSpan,
    allocator_Node_ptr, allocator_OptionKey, allocator_OptionsBag, allocator_Param, allocator_ParamSpec,
    allocator_PendingReference, allocator_PrivateName, allocator_ProgramPtr, allocator_Receiver, allocator_Reducer_ptr,
    allocator_Region, allocator_Rule, allocator_Scope_ptr, allocator_Segment, allocator_ShapesGenerator,
    allocator_Statement_ptr, allocator_SwitchCase_ptr, allocator_TargetFlagEntry, allocator_TemplateElement_ptr,
    allocator_Tunable_ptr, allocator_Variable, allocator_VariableDeclarator_ptr, allocator_ViewInfo,
    allocator_WasmSignature, allocator_WasmType, allocator_WatchRun, allocator_ab0e, allocator_const_BuiltinGlobal_ptr,
    allocator_const_Component_ptr, allocator_const_KnownKey_ptr, allocator_const_PrivateName_ptr,
    allocator_const_Program_ptr, allocator_const_Tunable_ptr, allocator_const_Variable_ptr,
    allocator_const_ViewInfo_ptr, allocator_pair_Slot_Statement_ptr, allocator_pair_string_JsonValue,
    allocator_pair_string_view_Expression_ptr, allocator_pair_string_view_bool, allocator_pair_string_view_i32,
    allocator_pair_string_view_string_view, allocator_pair_u32_f64, allocator_unique_ptr_Generator,
    allocator_unique_ptr_Mutator, allocator_unique_ptr_Reducer, allocator_unique_ptr_Worker,
    allocator_vector_ArgSpec_ptr, allocator_vector_Expression_ptr, allocator_vector_Statement_ptr,
    allocator_vector_Statement_ptr_ptr, allocator_vector_usize,
};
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
    ArgSpec, BuiltinFunction, BuiltinGlobal, BuiltinType, DiscoveredApi, DiscoveredMember, EnumList,
    Environment_DiscoveredSignatureEntry, NativeFunction, OptionKey, OptionsBag,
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
use crate::lib::__memory::allocate_at_least::__allocation_result_string_ptr_ptr;
use crate::lib::__memory::allocator::allocator_string_ptr;
use crate::lib::__vector::vector::vector_usize;
use crate::lib::string::string;
use crate::src::copies::lib::__utility::pair::pair_string_view_string_view;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_Accessor_ptr {
    pub ptr: *mut GenReturnOverride_Accessor,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_Candidate_ptr {
    pub ptr: *mut CodeGen_BooleanMethodCall_Candidate,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_Receiver_ptr {
    pub ptr: *mut GenReturnOverride_Receiver,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_ViewInfo_ptr_ptr {
    pub ptr: *mut *const ViewInfo,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_BuiltinGlobal_ptr_ptr {
    pub ptr: *mut *const BuiltinGlobal,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_Component_ptr_ptr {
    pub ptr: *mut *const Component,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_KnownKey_ptr_ptr {
    pub ptr: *mut *const KnownKey,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_PrivateName_ptr_ptr {
    pub ptr: *mut *const PrivateName,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_Program_ptr_ptr {
    pub ptr: *mut *const Program,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___allocation_result_Tunable_ptr_ptr_26290 {
    pub ptr: *mut *const Tunable,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_Variable_ptr_ptr {
    pub ptr: *mut *const Variable,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___allocation_result_Slot_ptr_9b721 {
    pub ptr: *mut ExpressionSimplifier_Slot,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_FakeComponent_ptr_ptr {
    pub ptr: *mut *mut FakeComponent,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_FileResult_ptr {
    pub ptr: *mut FileResult,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_Hit_ptr {
    pub ptr: *mut Hit,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_HostObject_ptr {
    pub ptr: *mut HostObject,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_Param_ptr {
    pub ptr: *mut Param,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_Entry_ptr {
    pub ptr: *mut RarityState_Entry,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_Rule_ptr {
    pub ptr: *mut Rule,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_ViewInfo_ptr {
    pub ptr: *mut ViewInfo,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_Global_ptr {
    pub ptr: *mut WasmBuilder_Global,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_AmplifyStrategyInfo_ptr {
    pub ptr: *mut AmplifyStrategyInfo,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_ApiGenerator_ptr {
    pub ptr: *mut ApiGenerator,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_ArgSpec_ptr {
    pub ptr: *mut ArgSpec,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_MemberSlot_ptr {
    pub ptr: *mut Builder_MemberSlot,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___allocation_result_Slot_ptr_c24ee {
    pub ptr: *mut Builder_Slot,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_BuiltinFunction_ptr {
    pub ptr: *mut BuiltinFunction,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_BuiltinGlobal_ptr {
    pub ptr: *mut BuiltinGlobal,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_BuiltinType_ptr {
    pub ptr: *mut BuiltinType,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_CaptureTrigger_ptr {
    pub ptr: *mut CaptureTrigger,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_Member_ptr {
    pub ptr: *mut ClassMemberPlan_Member,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_Region_ptr {
    pub ptr: *mut CoverageMap_Region,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_WatchRun_ptr {
    pub ptr: *mut CoverageMap_WatchRun,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_DiscoveredApi_ptr {
    pub ptr: *mut DiscoveredApi,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_DiscoveredMember_ptr {
    pub ptr: *mut DiscoveredMember,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_EnumList_ptr {
    pub ptr: *mut EnumList,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_DiscoveredSignatureEntry_ptr {
    pub ptr: *mut Environment_DiscoveredSignatureEntry,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_ExploreArg_ptr {
    pub ptr: *mut ExploreArg,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_ExploreProbe_ptr {
    pub ptr: *mut ExploreProbe,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_TargetFlagEntry_ptr {
    pub ptr: *mut Fuzzer_TargetFlagEntry,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_GenContext_ptr {
    pub ptr: *mut GenContext,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_Generator_ptr_ptr {
    pub ptr: *mut *mut Generator,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_JsType_ptr {
    pub ptr: *mut JsType,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_JsonValue_ptr {
    pub ptr: *mut JsonValue,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_KnownKey_ptr {
    pub ptr: *mut KnownKey,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_Mutator_ptr_ptr {
    pub ptr: *mut *mut Mutator,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_NativeFunction_ptr {
    pub ptr: *mut NativeFunction,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_OptionKey_ptr {
    pub ptr: *mut OptionKey,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_OptionsBag_ptr {
    pub ptr: *mut OptionsBag,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_ParamSpec_ptr {
    pub ptr: *mut ParamSpec,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_PrivateName_ptr {
    pub ptr: *mut PrivateName,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_Reducer_ptr_ptr {
    pub ptr: *mut *mut Reducer,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_ShapesGenerator_ptr {
    pub ptr: *mut ShapesGenerator,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___allocation_result_Tunable_ptr_ptr_8aada {
    pub ptr: *mut *mut Tunable,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_Variable_ptr {
    pub ptr: *mut Variable,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_WasmSignature_ptr {
    pub ptr: *mut WasmSignature,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_WasmType_ptr {
    pub ptr: *mut WasmType,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_Destructor_ptr {
    pub ptr: *mut Arena_Destructor,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_Segment_ptr {
    pub ptr: *mut Arena_Segment,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_Binding_ptr_ptr {
    pub ptr: *mut *mut Binding,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_Expression_ptr_ptr {
    pub ptr: *mut *mut Expression,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_Identifier_ptr_ptr {
    pub ptr: *mut *mut Identifier,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_Node_ptr_ptr {
    pub ptr: *mut *mut Node,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_NodeSpan_ptr {
    pub ptr: *mut NodeSpan,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_FunctionState_ptr {
    pub ptr: *mut Parser_FunctionState,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_Scope_ptr_ptr {
    pub ptr: *mut *mut Scope,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_AnnexBFunction_ptr {
    pub ptr: *mut ScopeBuilder_AnnexBFunction,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_PendingReference_ptr {
    pub ptr: *mut ScopeBuilder_PendingReference,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_Statement_ptr_ptr {
    pub ptr: *mut *mut Statement,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_SwitchCase_ptr_ptr {
    pub ptr: *mut *mut SwitchCase,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_TemplateElement_ptr_ptr {
    pub ptr: *mut *mut TemplateElement,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_VariableDeclarator_ptr_ptr {
    pub ptr: *mut *mut VariableDeclarator,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_bacb {
    pub ptr: *mut pair_d135,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_pair_Slot_Statement_ptr_ptr {
    pub ptr: *mut pair_Slot_Statement_ptr,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_pair_string_JsonValue_ptr {
    pub ptr: *mut pair_string_JsonValue,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_pair_string_view_bool_ptr {
    pub ptr: *mut pair_string_view_bool,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_pair_string_view_i32_ptr {
    pub ptr: *mut pair_string_view_i32,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_04a1 {
    pub ptr: *mut pair_string_view_Expression_ptr,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_pair_string_view_string_view_ptr {
    pub ptr: *mut pair_string_view_string_view,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_pair_u32_f64_ptr {
    pub ptr: *mut pair_u32_f64,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_ProgramPtr_ptr {
    pub ptr: *mut ProgramPtr,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_unique_ptr_Generator_ptr {
    pub ptr: *mut unique_ptr_Generator,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_unique_ptr_Mutator_ptr {
    pub ptr: *mut unique_ptr_Mutator,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_unique_ptr_Reducer_ptr {
    pub ptr: *mut unique_ptr_Reducer,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_unique_ptr_Worker_ptr {
    pub ptr: *mut unique_ptr_Worker,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_vector_ArgSpec_ptr_ptr {
    pub ptr: *mut *mut vector_ArgSpec,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_vector_Expression_ptr_ptr {
    pub ptr: *mut vector_Expression_ptr,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_vector_Statement_ptr_ptr_ptr {
    pub ptr: *mut *mut vector_Statement_ptr,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_vector_Statement_ptr_ptr {
    pub ptr: *mut vector_Statement_ptr,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_vector_usize_ptr {
    pub ptr: *mut vector_usize,
    pub count: usize,
}

impl __allocation_result_Accessor_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut GenReturnOverride_Accessor, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_Candidate_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut CodeGen_BooleanMethodCall_Candidate, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_Receiver_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut GenReturnOverride_Receiver, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_ViewInfo_ptr_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut *const ViewInfo, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_BuiltinGlobal_ptr_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut *const BuiltinGlobal, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_Component_ptr_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut *const Component, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_KnownKey_ptr_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut *const KnownKey, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_PrivateName_ptr_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut *const PrivateName, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_Program_ptr_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut *const Program, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __Cr___allocation_result_Tunable_ptr_ptr_26290 {
    #[inline]
    pub unsafe fn new(__ptr: *mut *const Tunable, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_Variable_ptr_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut *const Variable, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __Cr___allocation_result_Slot_ptr_9b721 {
    #[inline]
    pub unsafe fn new(__ptr: *mut ExpressionSimplifier_Slot, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_FakeComponent_ptr_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut *mut FakeComponent, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_FileResult_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut FileResult, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_Hit_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut Hit, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_HostObject_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut HostObject, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_Param_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut Param, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_Entry_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut RarityState_Entry, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_Rule_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut Rule, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_ViewInfo_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut ViewInfo, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_Global_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut WasmBuilder_Global, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_AmplifyStrategyInfo_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut AmplifyStrategyInfo, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_ApiGenerator_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut ApiGenerator, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_ArgSpec_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut ArgSpec, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_MemberSlot_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut Builder_MemberSlot, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __Cr___allocation_result_Slot_ptr_c24ee {
    #[inline]
    pub unsafe fn new(__ptr: *mut Builder_Slot, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_BuiltinFunction_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut BuiltinFunction, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_BuiltinGlobal_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut BuiltinGlobal, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_BuiltinType_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut BuiltinType, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_CaptureTrigger_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut CaptureTrigger, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_Member_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut ClassMemberPlan_Member, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_Region_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut CoverageMap_Region, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_WatchRun_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut CoverageMap_WatchRun, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_DiscoveredApi_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut DiscoveredApi, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_DiscoveredMember_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut DiscoveredMember, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_EnumList_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut EnumList, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_DiscoveredSignatureEntry_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut Environment_DiscoveredSignatureEntry, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_ExploreArg_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut ExploreArg, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_ExploreProbe_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut ExploreProbe, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_TargetFlagEntry_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut Fuzzer_TargetFlagEntry, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_GenContext_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut GenContext, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_Generator_ptr_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut *mut Generator, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_JsType_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut JsType, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_JsonValue_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut JsonValue, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_KnownKey_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut KnownKey, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_Mutator_ptr_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut *mut Mutator, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_NativeFunction_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut NativeFunction, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_OptionKey_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut OptionKey, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_OptionsBag_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut OptionsBag, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_ParamSpec_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut ParamSpec, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_PrivateName_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut PrivateName, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_Reducer_ptr_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut *mut Reducer, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_ShapesGenerator_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut ShapesGenerator, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __Cr___allocation_result_Tunable_ptr_ptr_8aada {
    #[inline]
    pub unsafe fn new(__ptr: *mut *mut Tunable, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_Variable_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut Variable, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_WasmSignature_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut WasmSignature, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_WasmType_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut WasmType, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_Destructor_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut Arena_Destructor, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_Segment_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut Arena_Segment, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_Binding_ptr_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut *mut Binding, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_Expression_ptr_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut *mut Expression, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_Identifier_ptr_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut *mut Identifier, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_Node_ptr_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut *mut Node, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_NodeSpan_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut NodeSpan, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_FunctionState_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut Parser_FunctionState, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_Scope_ptr_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut *mut Scope, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_AnnexBFunction_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut ScopeBuilder_AnnexBFunction, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_PendingReference_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut ScopeBuilder_PendingReference, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_Statement_ptr_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut *mut Statement, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_SwitchCase_ptr_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut *mut SwitchCase, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_TemplateElement_ptr_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut *mut TemplateElement, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_VariableDeclarator_ptr_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut *mut VariableDeclarator, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_bacb {
    #[inline]
    pub unsafe fn new(__ptr: *mut pair_d135, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_pair_Slot_Statement_ptr_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut pair_Slot_Statement_ptr, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_pair_string_JsonValue_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut pair_string_JsonValue, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_pair_string_view_bool_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut pair_string_view_bool, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_pair_string_view_i32_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut pair_string_view_i32, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_04a1 {
    #[inline]
    pub unsafe fn new(__ptr: *mut pair_string_view_Expression_ptr, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_pair_string_view_string_view_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut pair_string_view_string_view, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_pair_u32_f64_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut pair_u32_f64, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_ProgramPtr_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut ProgramPtr, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_string_ptr_ptr {
    #[inline]
    pub unsafe fn __Cr_new_string_ptr_ptr_usize_d9319(__ptr: *mut *mut string, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_unique_ptr_Generator_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut unique_ptr_Generator, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_unique_ptr_Mutator_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut unique_ptr_Mutator, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_unique_ptr_Reducer_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut unique_ptr_Reducer, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_unique_ptr_Worker_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut unique_ptr_Worker, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_vector_ArgSpec_ptr_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut *mut vector_ArgSpec, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_vector_Expression_ptr_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut vector_Expression_ptr, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_vector_Statement_ptr_ptr_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut *mut vector_Statement_ptr, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_vector_Statement_ptr_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut vector_Statement_ptr, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_vector_usize_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut vector_usize, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

#[inline]
pub unsafe fn __allocate_at_least_dbd8(
    __alloc: *mut allocator_Accessor,
    __n: usize,
) -> __allocation_result_Accessor_ptr {
    __allocation_result_Accessor_ptr::new(allocator_Accessor::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_9108(
    __alloc: *mut allocator_Candidate,
    __n: usize,
) -> __allocation_result_Candidate_ptr {
    __allocation_result_Candidate_ptr::new(allocator_Candidate::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_6544(
    __alloc: *mut allocator_Receiver,
    __n: usize,
) -> __allocation_result_Receiver_ptr {
    __allocation_result_Receiver_ptr::new(allocator_Receiver::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_1c06(
    __alloc: *mut allocator_const_ViewInfo_ptr,
    __n: usize,
) -> __allocation_result_ViewInfo_ptr_ptr {
    __allocation_result_ViewInfo_ptr_ptr::new(allocator_const_ViewInfo_ptr::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_4e87(
    __alloc: *mut allocator_const_BuiltinGlobal_ptr,
    __n: usize,
) -> __allocation_result_BuiltinGlobal_ptr_ptr {
    __allocation_result_BuiltinGlobal_ptr_ptr::new(allocator_const_BuiltinGlobal_ptr::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_29cb(
    __alloc: *mut allocator_const_Component_ptr,
    __n: usize,
) -> __allocation_result_Component_ptr_ptr {
    __allocation_result_Component_ptr_ptr::new(allocator_const_Component_ptr::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_ad38(
    __alloc: *mut allocator_const_KnownKey_ptr,
    __n: usize,
) -> __allocation_result_KnownKey_ptr_ptr {
    __allocation_result_KnownKey_ptr_ptr::new(allocator_const_KnownKey_ptr::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_1f4d(
    __alloc: *mut allocator_const_PrivateName_ptr,
    __n: usize,
) -> __allocation_result_PrivateName_ptr_ptr {
    __allocation_result_PrivateName_ptr_ptr::new(allocator_const_PrivateName_ptr::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_0e99(
    __alloc: *mut allocator_const_Program_ptr,
    __n: usize,
) -> __allocation_result_Program_ptr_ptr {
    __allocation_result_Program_ptr_ptr::new(allocator_const_Program_ptr::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_65a0(
    __alloc: *mut allocator_const_Tunable_ptr,
    __n: usize,
) -> __Cr___allocation_result_Tunable_ptr_ptr_26290 {
    __Cr___allocation_result_Tunable_ptr_ptr_26290::new(allocator_const_Tunable_ptr::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_d92e(
    __alloc: *mut allocator_const_Variable_ptr,
    __n: usize,
) -> __allocation_result_Variable_ptr_ptr {
    __allocation_result_Variable_ptr_ptr::new(allocator_const_Variable_ptr::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_allocator_Slot_7bde(
    __alloc: *mut __Cr_allocator_Slot_906d2,
    __n: usize,
) -> __Cr___allocation_result_Slot_ptr_9b721 {
    __Cr___allocation_result_Slot_ptr_9b721::new(__Cr_allocator_Slot_906d2::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_383c(
    __alloc: *mut allocator_FakeComponent_ptr,
    __n: usize,
) -> __allocation_result_FakeComponent_ptr_ptr {
    __allocation_result_FakeComponent_ptr_ptr::new(allocator_FakeComponent_ptr::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_e763(
    __alloc: *mut allocator_FileResult,
    __n: usize,
) -> __allocation_result_FileResult_ptr {
    __allocation_result_FileResult_ptr::new(allocator_FileResult::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_allocator_Hit_dab2(
    __alloc: *mut allocator_Hit,
    __n: usize,
) -> __allocation_result_Hit_ptr {
    __allocation_result_Hit_ptr::new(allocator_Hit::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_1932(
    __alloc: *mut allocator_HostObject,
    __n: usize,
) -> __allocation_result_HostObject_ptr {
    __allocation_result_HostObject_ptr::new(allocator_HostObject::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_allocator_Param_1d56(
    __alloc: *mut allocator_Param,
    __n: usize,
) -> __allocation_result_Param_ptr {
    __allocation_result_Param_ptr::new(allocator_Param::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_allocator_Entry_6a71(
    __alloc: *mut allocator_Entry,
    __n: usize,
) -> __allocation_result_Entry_ptr {
    __allocation_result_Entry_ptr::new(allocator_Entry::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_allocator_Rule_6e8e(
    __alloc: *mut allocator_Rule,
    __n: usize,
) -> __allocation_result_Rule_ptr {
    __allocation_result_Rule_ptr::new(allocator_Rule::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_3642(
    __alloc: *mut allocator_ViewInfo,
    __n: usize,
) -> __allocation_result_ViewInfo_ptr {
    __allocation_result_ViewInfo_ptr::new(allocator_ViewInfo::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_allocator_Global_4994(
    __alloc: *mut allocator_Global,
    __n: usize,
) -> __allocation_result_Global_ptr {
    __allocation_result_Global_ptr::new(allocator_Global::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_68e2(
    __alloc: *mut allocator_AmplifyStrategyInfo,
    __n: usize,
) -> __allocation_result_AmplifyStrategyInfo_ptr {
    __allocation_result_AmplifyStrategyInfo_ptr::new(allocator_AmplifyStrategyInfo::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_f18a(
    __alloc: *mut allocator_ApiGenerator,
    __n: usize,
) -> __allocation_result_ApiGenerator_ptr {
    __allocation_result_ApiGenerator_ptr::new(allocator_ApiGenerator::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_e2cf(__alloc: *mut allocator_ArgSpec, __n: usize) -> __allocation_result_ArgSpec_ptr {
    __allocation_result_ArgSpec_ptr::new(allocator_ArgSpec::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_9707(
    __alloc: *mut allocator_MemberSlot,
    __n: usize,
) -> __allocation_result_MemberSlot_ptr {
    __allocation_result_MemberSlot_ptr::new(allocator_MemberSlot::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_allocator_Slot_d762(
    __alloc: *mut __Cr_allocator_Slot_d3b06,
    __n: usize,
) -> __Cr___allocation_result_Slot_ptr_c24ee {
    __Cr___allocation_result_Slot_ptr_c24ee::new(__Cr_allocator_Slot_d3b06::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_e208(
    __alloc: *mut allocator_BuiltinFunction,
    __n: usize,
) -> __allocation_result_BuiltinFunction_ptr {
    __allocation_result_BuiltinFunction_ptr::new(allocator_BuiltinFunction::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_7c43(
    __alloc: *mut allocator_BuiltinGlobal,
    __n: usize,
) -> __allocation_result_BuiltinGlobal_ptr {
    __allocation_result_BuiltinGlobal_ptr::new(allocator_BuiltinGlobal::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_2ac1(
    __alloc: *mut allocator_BuiltinType,
    __n: usize,
) -> __allocation_result_BuiltinType_ptr {
    __allocation_result_BuiltinType_ptr::new(allocator_BuiltinType::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_ccb9(
    __alloc: *mut allocator_CaptureTrigger,
    __n: usize,
) -> __allocation_result_CaptureTrigger_ptr {
    __allocation_result_CaptureTrigger_ptr::new(allocator_CaptureTrigger::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_allocator_Member_8514(
    __alloc: *mut allocator_Member,
    __n: usize,
) -> __allocation_result_Member_ptr {
    __allocation_result_Member_ptr::new(allocator_Member::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_allocator_Region_9199(
    __alloc: *mut allocator_Region,
    __n: usize,
) -> __allocation_result_Region_ptr {
    __allocation_result_Region_ptr::new(allocator_Region::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_7faf(
    __alloc: *mut allocator_WatchRun,
    __n: usize,
) -> __allocation_result_WatchRun_ptr {
    __allocation_result_WatchRun_ptr::new(allocator_WatchRun::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_e268(
    __alloc: *mut allocator_DiscoveredApi,
    __n: usize,
) -> __allocation_result_DiscoveredApi_ptr {
    __allocation_result_DiscoveredApi_ptr::new(allocator_DiscoveredApi::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_c778(
    __alloc: *mut allocator_DiscoveredMember,
    __n: usize,
) -> __allocation_result_DiscoveredMember_ptr {
    __allocation_result_DiscoveredMember_ptr::new(allocator_DiscoveredMember::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_651a(
    __alloc: *mut allocator_EnumList,
    __n: usize,
) -> __allocation_result_EnumList_ptr {
    __allocation_result_EnumList_ptr::new(allocator_EnumList::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_e522(
    __alloc: *mut allocator_DiscoveredSignatureEntry,
    __n: usize,
) -> __allocation_result_DiscoveredSignatureEntry_ptr {
    __allocation_result_DiscoveredSignatureEntry_ptr::new(
        allocator_DiscoveredSignatureEntry::allocate(__alloc, __n),
        __n,
    )
}

#[inline]
pub unsafe fn __allocate_at_least_ec1d(
    __alloc: *mut allocator_ExploreArg,
    __n: usize,
) -> __allocation_result_ExploreArg_ptr {
    __allocation_result_ExploreArg_ptr::new(allocator_ExploreArg::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_401b(
    __alloc: *mut allocator_ExploreProbe,
    __n: usize,
) -> __allocation_result_ExploreProbe_ptr {
    __allocation_result_ExploreProbe_ptr::new(allocator_ExploreProbe::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_017b(
    __alloc: *mut allocator_TargetFlagEntry,
    __n: usize,
) -> __allocation_result_TargetFlagEntry_ptr {
    __allocation_result_TargetFlagEntry_ptr::new(allocator_TargetFlagEntry::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_e130(
    __alloc: *mut allocator_GenContext,
    __n: usize,
) -> __allocation_result_GenContext_ptr {
    __allocation_result_GenContext_ptr::new(allocator_GenContext::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_ca6c(
    __alloc: *mut allocator_Generator_ptr,
    __n: usize,
) -> __allocation_result_Generator_ptr_ptr {
    __allocation_result_Generator_ptr_ptr::new(allocator_Generator_ptr::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_allocator_JsType_8206(
    __alloc: *mut allocator_JsType,
    __n: usize,
) -> __allocation_result_JsType_ptr {
    __allocation_result_JsType_ptr::new(allocator_JsType::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_acf9(
    __alloc: *mut allocator_JsonValue,
    __n: usize,
) -> __allocation_result_JsonValue_ptr {
    __allocation_result_JsonValue_ptr::new(allocator_JsonValue::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_d0e5(
    __alloc: *mut allocator_KnownKey,
    __n: usize,
) -> __allocation_result_KnownKey_ptr {
    __allocation_result_KnownKey_ptr::new(allocator_KnownKey::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_e9d9(
    __alloc: *mut allocator_Mutator_ptr,
    __n: usize,
) -> __allocation_result_Mutator_ptr_ptr {
    __allocation_result_Mutator_ptr_ptr::new(allocator_Mutator_ptr::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_ebe8(
    __alloc: *mut allocator_NativeFunction,
    __n: usize,
) -> __allocation_result_NativeFunction_ptr {
    __allocation_result_NativeFunction_ptr::new(allocator_NativeFunction::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_5221(
    __alloc: *mut allocator_OptionKey,
    __n: usize,
) -> __allocation_result_OptionKey_ptr {
    __allocation_result_OptionKey_ptr::new(allocator_OptionKey::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_f3bd(
    __alloc: *mut allocator_OptionsBag,
    __n: usize,
) -> __allocation_result_OptionsBag_ptr {
    __allocation_result_OptionsBag_ptr::new(allocator_OptionsBag::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_14bf(
    __alloc: *mut allocator_ParamSpec,
    __n: usize,
) -> __allocation_result_ParamSpec_ptr {
    __allocation_result_ParamSpec_ptr::new(allocator_ParamSpec::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_0b4a(
    __alloc: *mut allocator_PrivateName,
    __n: usize,
) -> __allocation_result_PrivateName_ptr {
    __allocation_result_PrivateName_ptr::new(allocator_PrivateName::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_f0af(
    __alloc: *mut allocator_Reducer_ptr,
    __n: usize,
) -> __allocation_result_Reducer_ptr_ptr {
    __allocation_result_Reducer_ptr_ptr::new(allocator_Reducer_ptr::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_e41c(
    __alloc: *mut allocator_ShapesGenerator,
    __n: usize,
) -> __allocation_result_ShapesGenerator_ptr {
    __allocation_result_ShapesGenerator_ptr::new(allocator_ShapesGenerator::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_d42d(
    __alloc: *mut allocator_Tunable_ptr,
    __n: usize,
) -> __Cr___allocation_result_Tunable_ptr_ptr_8aada {
    __Cr___allocation_result_Tunable_ptr_ptr_8aada::new(allocator_Tunable_ptr::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_c6cb(
    __alloc: *mut allocator_Variable,
    __n: usize,
) -> __allocation_result_Variable_ptr {
    __allocation_result_Variable_ptr::new(allocator_Variable::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_1ae3(
    __alloc: *mut allocator_WasmSignature,
    __n: usize,
) -> __allocation_result_WasmSignature_ptr {
    __allocation_result_WasmSignature_ptr::new(allocator_WasmSignature::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_9241(
    __alloc: *mut allocator_WasmType,
    __n: usize,
) -> __allocation_result_WasmType_ptr {
    __allocation_result_WasmType_ptr::new(allocator_WasmType::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_eb84(
    __alloc: *mut allocator_Destructor,
    __n: usize,
) -> __allocation_result_Destructor_ptr {
    __allocation_result_Destructor_ptr::new(allocator_Destructor::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_47cd(__alloc: *mut allocator_Segment, __n: usize) -> __allocation_result_Segment_ptr {
    __allocation_result_Segment_ptr::new(allocator_Segment::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_b215(
    __alloc: *mut allocator_Binding_ptr,
    __n: usize,
) -> __allocation_result_Binding_ptr_ptr {
    __allocation_result_Binding_ptr_ptr::new(allocator_Binding_ptr::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_c1a2(
    __alloc: *mut allocator_Expression_ptr,
    __n: usize,
) -> __allocation_result_Expression_ptr_ptr {
    __allocation_result_Expression_ptr_ptr::new(allocator_Expression_ptr::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_3772(
    __alloc: *mut allocator_Identifier_ptr,
    __n: usize,
) -> __allocation_result_Identifier_ptr_ptr {
    __allocation_result_Identifier_ptr_ptr::new(allocator_Identifier_ptr::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_0034(
    __alloc: *mut allocator_Node_ptr,
    __n: usize,
) -> __allocation_result_Node_ptr_ptr {
    __allocation_result_Node_ptr_ptr::new(allocator_Node_ptr::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_6b4c(
    __alloc: *mut allocator_NodeSpan,
    __n: usize,
) -> __allocation_result_NodeSpan_ptr {
    __allocation_result_NodeSpan_ptr::new(allocator_NodeSpan::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_95a3(
    __alloc: *mut allocator_FunctionState,
    __n: usize,
) -> __allocation_result_FunctionState_ptr {
    __allocation_result_FunctionState_ptr::new(allocator_FunctionState::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_9657(
    __alloc: *mut allocator_Scope_ptr,
    __n: usize,
) -> __allocation_result_Scope_ptr_ptr {
    __allocation_result_Scope_ptr_ptr::new(allocator_Scope_ptr::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_5e7d(
    __alloc: *mut allocator_AnnexBFunction,
    __n: usize,
) -> __allocation_result_AnnexBFunction_ptr {
    __allocation_result_AnnexBFunction_ptr::new(allocator_AnnexBFunction::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_c9fc(
    __alloc: *mut allocator_PendingReference,
    __n: usize,
) -> __allocation_result_PendingReference_ptr {
    __allocation_result_PendingReference_ptr::new(allocator_PendingReference::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_251b(
    __alloc: *mut allocator_Statement_ptr,
    __n: usize,
) -> __allocation_result_Statement_ptr_ptr {
    __allocation_result_Statement_ptr_ptr::new(allocator_Statement_ptr::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_b8f4(
    __alloc: *mut allocator_SwitchCase_ptr,
    __n: usize,
) -> __allocation_result_SwitchCase_ptr_ptr {
    __allocation_result_SwitchCase_ptr_ptr::new(allocator_SwitchCase_ptr::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_b9b3(
    __alloc: *mut allocator_TemplateElement_ptr,
    __n: usize,
) -> __allocation_result_TemplateElement_ptr_ptr {
    __allocation_result_TemplateElement_ptr_ptr::new(allocator_TemplateElement_ptr::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_d8da(
    __alloc: *mut allocator_VariableDeclarator_ptr,
    __n: usize,
) -> __allocation_result_VariableDeclarator_ptr_ptr {
    __allocation_result_VariableDeclarator_ptr_ptr::new(allocator_VariableDeclarator_ptr::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_453a(__alloc: *mut allocator_ab0e, __n: usize) -> __allocation_result_bacb {
    __allocation_result_bacb::new(allocator_ab0e::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_b477(
    __alloc: *mut allocator_pair_Slot_Statement_ptr,
    __n: usize,
) -> __allocation_result_pair_Slot_Statement_ptr_ptr {
    __allocation_result_pair_Slot_Statement_ptr_ptr::new(allocator_pair_Slot_Statement_ptr::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_b6b4(
    __alloc: *mut allocator_pair_string_JsonValue,
    __n: usize,
) -> __allocation_result_pair_string_JsonValue_ptr {
    __allocation_result_pair_string_JsonValue_ptr::new(allocator_pair_string_JsonValue::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_0a9a(
    __alloc: *mut allocator_pair_string_view_bool,
    __n: usize,
) -> __allocation_result_pair_string_view_bool_ptr {
    __allocation_result_pair_string_view_bool_ptr::new(allocator_pair_string_view_bool::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_b99e(
    __alloc: *mut allocator_pair_string_view_i32,
    __n: usize,
) -> __allocation_result_pair_string_view_i32_ptr {
    __allocation_result_pair_string_view_i32_ptr::new(allocator_pair_string_view_i32::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_f14d(
    __alloc: *mut allocator_pair_string_view_Expression_ptr,
    __n: usize,
) -> __allocation_result_04a1 {
    __allocation_result_04a1::new(allocator_pair_string_view_Expression_ptr::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_b6fc(
    __alloc: *mut allocator_pair_string_view_string_view,
    __n: usize,
) -> __allocation_result_pair_string_view_string_view_ptr {
    __allocation_result_pair_string_view_string_view_ptr::new(
        allocator_pair_string_view_string_view::allocate(__alloc, __n),
        __n,
    )
}

#[inline]
pub unsafe fn __allocate_at_least_a827(
    __alloc: *mut allocator_pair_u32_f64,
    __n: usize,
) -> __allocation_result_pair_u32_f64_ptr {
    __allocation_result_pair_u32_f64_ptr::new(allocator_pair_u32_f64::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_c95e(
    __alloc: *mut allocator_ProgramPtr,
    __n: usize,
) -> __allocation_result_ProgramPtr_ptr {
    __allocation_result_ProgramPtr_ptr::new(allocator_ProgramPtr::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_077f(
    __alloc: *mut allocator_string_ptr,
    __n: usize,
) -> __allocation_result_string_ptr_ptr {
    __allocation_result_string_ptr_ptr::__Cr_new_string_ptr_ptr_usize_d9319(
        allocator_string_ptr::__Cr_allocate_usize_2bff1(__alloc, __n),
        __n,
    )
}

#[inline]
pub unsafe fn __allocate_at_least_0f9f(
    __alloc: *mut allocator_unique_ptr_Generator,
    __n: usize,
) -> __allocation_result_unique_ptr_Generator_ptr {
    __allocation_result_unique_ptr_Generator_ptr::new(allocator_unique_ptr_Generator::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_a6d2(
    __alloc: *mut allocator_unique_ptr_Mutator,
    __n: usize,
) -> __allocation_result_unique_ptr_Mutator_ptr {
    __allocation_result_unique_ptr_Mutator_ptr::new(allocator_unique_ptr_Mutator::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_7676(
    __alloc: *mut allocator_unique_ptr_Reducer,
    __n: usize,
) -> __allocation_result_unique_ptr_Reducer_ptr {
    __allocation_result_unique_ptr_Reducer_ptr::new(allocator_unique_ptr_Reducer::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_9f8e(
    __alloc: *mut allocator_unique_ptr_Worker,
    __n: usize,
) -> __allocation_result_unique_ptr_Worker_ptr {
    __allocation_result_unique_ptr_Worker_ptr::new(allocator_unique_ptr_Worker::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_582c(
    __alloc: *mut allocator_vector_ArgSpec_ptr,
    __n: usize,
) -> __allocation_result_vector_ArgSpec_ptr_ptr {
    __allocation_result_vector_ArgSpec_ptr_ptr::new(allocator_vector_ArgSpec_ptr::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_c53e(
    __alloc: *mut allocator_vector_Expression_ptr,
    __n: usize,
) -> __allocation_result_vector_Expression_ptr_ptr {
    __allocation_result_vector_Expression_ptr_ptr::new(allocator_vector_Expression_ptr::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_509a(
    __alloc: *mut allocator_vector_Statement_ptr_ptr,
    __n: usize,
) -> __allocation_result_vector_Statement_ptr_ptr_ptr {
    __allocation_result_vector_Statement_ptr_ptr_ptr::new(
        allocator_vector_Statement_ptr_ptr::allocate(__alloc, __n),
        __n,
    )
}

#[inline]
pub unsafe fn __allocate_at_least_787d(
    __alloc: *mut allocator_vector_Statement_ptr,
    __n: usize,
) -> __allocation_result_vector_Statement_ptr_ptr {
    __allocation_result_vector_Statement_ptr_ptr::new(allocator_vector_Statement_ptr::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_0cfc(
    __alloc: *mut allocator_vector_usize,
    __n: usize,
) -> __allocation_result_vector_usize_ptr {
    __allocation_result_vector_usize_ptr::new(allocator_vector_usize::allocate(__alloc, __n), __n)
}
