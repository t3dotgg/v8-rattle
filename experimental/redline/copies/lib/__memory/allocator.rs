// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__memory/allocator.h

use crate::experimental::redline::base::json_parser::JsonValue;
use crate::experimental::redline::commands::roundtrip_command::FileResult;
use crate::experimental::redline::commands::selftest_selection::FakeComponent;
use crate::experimental::redline::copies::lib::__hash_table::{
    __hash_node_2135, __hash_node_5706, __hash_node_Statement_ptr_void_ptr, __hash_node_b13c, __hash_node_base_022f,
    __hash_node_base_04d4, __hash_node_base_7f0f, __hash_node_base_95dd, __hash_node_base_b30a, __hash_node_base_da79,
    __hash_node_bf56, __hash_node_const_Identifier_ptr_void_ptr,
};
use crate::experimental::redline::copies::lib::__memory::allocator_traits::{
    __Cr_allocator_traits_allocator_Slot_6f8a1, __Cr_allocator_traits_allocator_Slot_7cb2d, allocator_traits_0642,
    allocator_traits_1b6b, allocator_traits_20be, allocator_traits_4836, allocator_traits_48cb, allocator_traits_4ca0,
    allocator_traits_573f, allocator_traits_5772, allocator_traits_58e9, allocator_traits_5bd5, allocator_traits_5da0,
    allocator_traits_6470, allocator_traits_66f4, allocator_traits_6708, allocator_traits_6a76, allocator_traits_6ed0,
    allocator_traits_74c2, allocator_traits_772d, allocator_traits_9c10, allocator_traits_a587,
    allocator_traits_allocator_Accessor, allocator_traits_allocator_AmplifyStrategyInfo,
    allocator_traits_allocator_AnnexBFunction, allocator_traits_allocator_ApiGenerator,
    allocator_traits_allocator_ArgSpec, allocator_traits_allocator_Binding, allocator_traits_allocator_Binding_ptr,
    allocator_traits_allocator_BuiltinFunction, allocator_traits_allocator_BuiltinGlobal,
    allocator_traits_allocator_BuiltinType, allocator_traits_allocator_Candidate,
    allocator_traits_allocator_CaptureTrigger, allocator_traits_allocator_Destructor,
    allocator_traits_allocator_DiscoveredApi, allocator_traits_allocator_DiscoveredMember,
    allocator_traits_allocator_Entry, allocator_traits_allocator_EnumList, allocator_traits_allocator_ExploreArg,
    allocator_traits_allocator_ExploreProbe, allocator_traits_allocator_Expression_ptr,
    allocator_traits_allocator_FakeComponent_ptr, allocator_traits_allocator_FileResult,
    allocator_traits_allocator_FunctionState, allocator_traits_allocator_GenContext,
    allocator_traits_allocator_Generator_ptr, allocator_traits_allocator_Global, allocator_traits_allocator_Hit,
    allocator_traits_allocator_HostObject, allocator_traits_allocator_Identifier_ptr,
    allocator_traits_allocator_JsType, allocator_traits_allocator_JsonValue, allocator_traits_allocator_KnownKey,
    allocator_traits_allocator_Member, allocator_traits_allocator_MemberSlot, allocator_traits_allocator_Mutator_ptr,
    allocator_traits_allocator_NativeFunction, allocator_traits_allocator_NodeSpan,
    allocator_traits_allocator_Node_ptr, allocator_traits_allocator_OptionKey, allocator_traits_allocator_OptionsBag,
    allocator_traits_allocator_Param, allocator_traits_allocator_ParamSpec,
    allocator_traits_allocator_PendingReference, allocator_traits_allocator_PrivateName,
    allocator_traits_allocator_ProgramPtr, allocator_traits_allocator_Receiver, allocator_traits_allocator_Reducer_ptr,
    allocator_traits_allocator_Region, allocator_traits_allocator_Rule, allocator_traits_allocator_Scope,
    allocator_traits_allocator_Scope_ptr, allocator_traits_allocator_Segment,
    allocator_traits_allocator_ShapesGenerator, allocator_traits_allocator_Statement_ptr,
    allocator_traits_allocator_SwitchCase_ptr, allocator_traits_allocator_TargetFlagEntry,
    allocator_traits_allocator_TemplateElement_ptr, allocator_traits_allocator_Tunable_ptr,
    allocator_traits_allocator_Variable, allocator_traits_allocator_VariableDeclarator_ptr,
    allocator_traits_allocator_ViewInfo, allocator_traits_allocator_WasmSignature, allocator_traits_allocator_WasmType,
    allocator_traits_allocator_WatchRun, allocator_traits_allocator_const_Component_ptr,
    allocator_traits_allocator_const_KnownKey_ptr, allocator_traits_allocator_const_PrivateName_ptr,
    allocator_traits_allocator_const_Program_ptr, allocator_traits_allocator_const_Tunable_ptr,
    allocator_traits_allocator_const_Variable_ptr, allocator_traits_allocator_const_ViewInfo_ptr,
    allocator_traits_allocator_pair_string_JsonValue, allocator_traits_allocator_pair_string_view_bool,
    allocator_traits_allocator_pair_string_view_i32, allocator_traits_allocator_pair_u32_f64,
    allocator_traits_allocator_unique_ptr_Generator, allocator_traits_allocator_unique_ptr_Mutator,
    allocator_traits_allocator_unique_ptr_Reducer, allocator_traits_allocator_unique_ptr_Worker,
    allocator_traits_allocator_vector_ArgSpec, allocator_traits_allocator_vector_ArgSpec_ptr,
    allocator_traits_allocator_vector_Expression_ptr, allocator_traits_allocator_vector_Statement_ptr,
    allocator_traits_allocator_vector_usize, allocator_traits_ca09, allocator_traits_d00c, allocator_traits_d059,
    allocator_traits_d695, allocator_traits_d823, allocator_traits_df7d, allocator_traits_e592, allocator_traits_e724,
    allocator_traits_ebc2, allocator_traits_f528,
};
use crate::experimental::redline::copies::lib::__memory::shared_ptr::{
    ProgramPtr, __shared_ptr_emplace_RarityState_a663, __shared_ptr_pointer_Program_ptr_214f,
};
use crate::experimental::redline::copies::lib::__memory::unique_ptr::{
    unique_ptr_Generator, unique_ptr_Mutator, unique_ptr_Reducer, unique_ptr_Worker,
};
use crate::experimental::redline::copies::lib::__new::allocate::{
    __Cr___libcpp_allocate_Slot___element_count_usize_35_2c083,
    __Cr___libcpp_allocate_Slot___element_count_usize_35_751dc,
    __Cr___libcpp_deallocate_Slot_Slot_ptr___element_count_usize_53_52c35,
    __Cr___libcpp_deallocate_Slot_Slot_ptr___element_count_usize_53_c28a6, __libcpp_allocate_00b7,
    __libcpp_allocate_11a9, __libcpp_allocate_1a9e, __libcpp_allocate_207c, __libcpp_allocate_2d05,
    __libcpp_allocate_3e41, __libcpp_allocate_444e, __libcpp_allocate_88e9, __libcpp_allocate_8d00,
    __libcpp_allocate_95f6, __libcpp_allocate_9aec, __libcpp_allocate_Accessor, __libcpp_allocate_AmplifyStrategyInfo,
    __libcpp_allocate_AnnexBFunction, __libcpp_allocate_ApiGenerator, __libcpp_allocate_ArgSpec,
    __libcpp_allocate_Binding, __libcpp_allocate_Binding_ptr, __libcpp_allocate_BuiltinFunction,
    __libcpp_allocate_BuiltinGlobal, __libcpp_allocate_BuiltinType, __libcpp_allocate_Candidate,
    __libcpp_allocate_CaptureTrigger, __libcpp_allocate_Destructor, __libcpp_allocate_DiscoveredApi,
    __libcpp_allocate_DiscoveredMember, __libcpp_allocate_DiscoveredSignatureEntry, __libcpp_allocate_Entry,
    __libcpp_allocate_EnumList, __libcpp_allocate_ExploreArg, __libcpp_allocate_ExploreProbe,
    __libcpp_allocate_Expression_ptr, __libcpp_allocate_FakeComponent_ptr, __libcpp_allocate_FileResult,
    __libcpp_allocate_FunctionState, __libcpp_allocate_GenContext, __libcpp_allocate_Generator_ptr,
    __libcpp_allocate_Global, __libcpp_allocate_Hit, __libcpp_allocate_HostObject, __libcpp_allocate_Identifier_ptr,
    __libcpp_allocate_JsType, __libcpp_allocate_JsonValue, __libcpp_allocate_KnownKey, __libcpp_allocate_Member,
    __libcpp_allocate_MemberSlot, __libcpp_allocate_Mutator_ptr, __libcpp_allocate_NativeFunction,
    __libcpp_allocate_NodeSpan, __libcpp_allocate_Node_ptr, __libcpp_allocate_OptionKey, __libcpp_allocate_OptionsBag,
    __libcpp_allocate_Param, __libcpp_allocate_ParamSpec, __libcpp_allocate_PendingReference,
    __libcpp_allocate_PrivateName, __libcpp_allocate_ProgramPtr, __libcpp_allocate_Receiver,
    __libcpp_allocate_Reducer_ptr, __libcpp_allocate_Region, __libcpp_allocate_Rule, __libcpp_allocate_Scope,
    __libcpp_allocate_Scope_ptr, __libcpp_allocate_Segment, __libcpp_allocate_ShapesGenerator,
    __libcpp_allocate_Statement_ptr, __libcpp_allocate_SwitchCase_ptr, __libcpp_allocate_TargetFlagEntry,
    __libcpp_allocate_TemplateElement_ptr, __libcpp_allocate_Tunable_ptr, __libcpp_allocate_Variable,
    __libcpp_allocate_VariableDeclarator_ptr, __libcpp_allocate_ViewInfo, __libcpp_allocate_WasmSignature,
    __libcpp_allocate_WasmType, __libcpp_allocate_WatchRun, __libcpp_allocate_a7de, __libcpp_allocate_a994,
    __libcpp_allocate_b29b, __libcpp_allocate_bcd1, __libcpp_allocate_c30d, __libcpp_allocate_c4fb,
    __libcpp_allocate_c56a, __libcpp_allocate_const_BuiltinGlobal_ptr, __libcpp_allocate_const_Component_ptr,
    __libcpp_allocate_const_KnownKey_ptr, __libcpp_allocate_const_PrivateName_ptr, __libcpp_allocate_const_Program_ptr,
    __libcpp_allocate_const_Tunable_ptr, __libcpp_allocate_const_Variable_ptr, __libcpp_allocate_const_ViewInfo_ptr,
    __libcpp_allocate_d342, __libcpp_allocate_d765, __libcpp_allocate_dcc9, __libcpp_allocate_ec7f,
    __libcpp_allocate_edce, __libcpp_allocate_f960, __libcpp_allocate_pair_Slot_Statement_ptr,
    __libcpp_allocate_pair_string_JsonValue, __libcpp_allocate_pair_string_view_Expression_ptr,
    __libcpp_allocate_pair_string_view_bool, __libcpp_allocate_pair_string_view_i32,
    __libcpp_allocate_pair_string_view_string_view, __libcpp_allocate_pair_u32_f64, __libcpp_allocate_string_ptr,
    __libcpp_allocate_unique_ptr_Generator, __libcpp_allocate_unique_ptr_Mutator, __libcpp_allocate_unique_ptr_Reducer,
    __libcpp_allocate_unique_ptr_Worker, __libcpp_allocate_vector_ArgSpec, __libcpp_allocate_vector_ArgSpec_ptr,
    __libcpp_allocate_vector_Expression_ptr, __libcpp_allocate_vector_Statement_ptr,
    __libcpp_allocate_vector_Statement_ptr_ptr, __libcpp_allocate_vector_usize, __libcpp_deallocate_164b,
    __libcpp_deallocate_2393, __libcpp_deallocate_332c, __libcpp_deallocate_3e10, __libcpp_deallocate_418b,
    __libcpp_deallocate_41b1, __libcpp_deallocate_452b, __libcpp_deallocate_49ba, __libcpp_deallocate_5c7b,
    __libcpp_deallocate_6882, __libcpp_deallocate_6a80, __libcpp_deallocate_7194, __libcpp_deallocate_786f,
    __libcpp_deallocate_8079, __libcpp_deallocate_8da1, __libcpp_deallocate_9973, __libcpp_deallocate_9f14,
    __libcpp_deallocate_Accessor, __libcpp_deallocate_AmplifyStrategyInfo, __libcpp_deallocate_AnnexBFunction,
    __libcpp_deallocate_ApiGenerator, __libcpp_deallocate_ArgSpec, __libcpp_deallocate_Binding,
    __libcpp_deallocate_Binding_ptr, __libcpp_deallocate_BuiltinFunction, __libcpp_deallocate_BuiltinGlobal,
    __libcpp_deallocate_BuiltinType, __libcpp_deallocate_Candidate, __libcpp_deallocate_CaptureTrigger,
    __libcpp_deallocate_Destructor, __libcpp_deallocate_DiscoveredApi, __libcpp_deallocate_DiscoveredMember,
    __libcpp_deallocate_DiscoveredSignatureEntry, __libcpp_deallocate_Entry, __libcpp_deallocate_EnumList,
    __libcpp_deallocate_ExploreArg, __libcpp_deallocate_ExploreProbe, __libcpp_deallocate_Expression_ptr,
    __libcpp_deallocate_FakeComponent_ptr, __libcpp_deallocate_FileResult, __libcpp_deallocate_FunctionState,
    __libcpp_deallocate_GenContext, __libcpp_deallocate_Generator_ptr, __libcpp_deallocate_Global,
    __libcpp_deallocate_Hit, __libcpp_deallocate_HostObject, __libcpp_deallocate_Identifier_ptr,
    __libcpp_deallocate_JsType, __libcpp_deallocate_JsonValue, __libcpp_deallocate_KnownKey,
    __libcpp_deallocate_Member, __libcpp_deallocate_MemberSlot, __libcpp_deallocate_Mutator_ptr,
    __libcpp_deallocate_NativeFunction, __libcpp_deallocate_NodeSpan, __libcpp_deallocate_Node_ptr,
    __libcpp_deallocate_OptionKey, __libcpp_deallocate_OptionsBag, __libcpp_deallocate_Param,
    __libcpp_deallocate_ParamSpec, __libcpp_deallocate_PendingReference, __libcpp_deallocate_PrivateName,
    __libcpp_deallocate_ProgramPtr, __libcpp_deallocate_Receiver, __libcpp_deallocate_Reducer_ptr,
    __libcpp_deallocate_Region, __libcpp_deallocate_Rule, __libcpp_deallocate_Scope, __libcpp_deallocate_Scope_ptr,
    __libcpp_deallocate_Segment, __libcpp_deallocate_ShapesGenerator, __libcpp_deallocate_Statement_ptr,
    __libcpp_deallocate_SwitchCase_ptr, __libcpp_deallocate_TargetFlagEntry, __libcpp_deallocate_TemplateElement_ptr,
    __libcpp_deallocate_Tunable_ptr, __libcpp_deallocate_Variable, __libcpp_deallocate_VariableDeclarator_ptr,
    __libcpp_deallocate_ViewInfo, __libcpp_deallocate_WasmSignature, __libcpp_deallocate_WasmType,
    __libcpp_deallocate_WatchRun, __libcpp_deallocate_b2fd, __libcpp_deallocate_ba7b, __libcpp_deallocate_bd04,
    __libcpp_deallocate_c1b9, __libcpp_deallocate_c1ed, __libcpp_deallocate_const_BuiltinGlobal_ptr,
    __libcpp_deallocate_const_Component_ptr, __libcpp_deallocate_const_KnownKey_ptr,
    __libcpp_deallocate_const_PrivateName_ptr, __libcpp_deallocate_const_Program_ptr,
    __libcpp_deallocate_const_Tunable_ptr, __libcpp_deallocate_const_Variable_ptr,
    __libcpp_deallocate_const_ViewInfo_ptr, __libcpp_deallocate_dabd, __libcpp_deallocate_dda3,
    __libcpp_deallocate_ee3f, __libcpp_deallocate_pair_Slot_Statement_ptr, __libcpp_deallocate_pair_string_JsonValue,
    __libcpp_deallocate_pair_string_view_Expression_ptr, __libcpp_deallocate_pair_string_view_bool,
    __libcpp_deallocate_pair_string_view_i32, __libcpp_deallocate_pair_string_view_string_view,
    __libcpp_deallocate_pair_u32_f64, __libcpp_deallocate_string_ptr, __libcpp_deallocate_unique_ptr_Generator,
    __libcpp_deallocate_unique_ptr_Mutator, __libcpp_deallocate_unique_ptr_Reducer,
    __libcpp_deallocate_unique_ptr_Worker, __libcpp_deallocate_vector_ArgSpec, __libcpp_deallocate_vector_ArgSpec_ptr,
    __libcpp_deallocate_vector_Expression_ptr, __libcpp_deallocate_vector_Statement_ptr,
    __libcpp_deallocate_vector_Statement_ptr_ptr, __libcpp_deallocate_vector_usize,
};
use crate::experimental::redline::copies::lib::__tree::{
    __tree_node_2050, __tree_node_2f8d, __tree_node_39d4, __tree_node_3dba, __tree_node_87f1, __tree_node_a8e6,
    __tree_node_baff, __tree_node_f73e,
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
use crate::lib::__memory::allocator::{allocator_i8, allocator_string_ptr, allocator_usize};
use crate::lib::__memory::allocator_traits::allocator_traits_allocator_string_ptr;
use crate::lib::__new::exceptions::__throw_bad_array_new_length;
use crate::lib::__vector::vector::vector_usize;
use crate::lib::string::string;
use crate::src::copies::lib::__hash_table::{__hash_node_425e, __hash_node_base_8948};
use crate::src::copies::lib::__memory::allocator::{allocator_string_view, allocator_u32};
use crate::src::copies::lib::__utility::pair::pair_string_view_string_view;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_Accessor {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_Candidate {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_Receiver {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_const_ViewInfo_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_const_BuiltinGlobal_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_const_Component_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_const_KnownKey_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_const_PrivateName_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_const_Program_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_const_Tunable_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_const_Variable_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_const_Binding_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_const_Node_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_Slot_906d2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_FakeComponent_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_FileResult {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_Hit {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_HostObject {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_Param {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_Entry {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_RarityState {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_Rule {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_ViewInfo {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_Global {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_AmplifyStrategyInfo {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_ApiGenerator {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_ArgSpec {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_MemberSlot {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_Slot_d3b06 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_BuiltinFunction {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_BuiltinGlobal {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_BuiltinType {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_CaptureTrigger {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_Member {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_Region {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_WatchRun {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_DiscoveredApi {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_DiscoveredMember {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_EnumList {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_DiscoveredSignatureEntry {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_ExploreArg {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_ExploreProbe {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_TargetFlagEntry {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_GenContext {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_Generator_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_JsType {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_JsonValue {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_KnownKey {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_Mutator_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_NativeFunction {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_OptionKey {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_OptionsBag {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_ParamSpec {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_PrivateName {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_Program {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_Reducer_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_ShapesGenerator {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_Tunable_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_Variable {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_WasmSignature {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_WasmType {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_Destructor {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_Segment {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_Binding_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_Binding {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_Expression_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_Identifier_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_Node_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_NodeSpan {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_FunctionState {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_Scope_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_Scope {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_AnnexBFunction {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_PendingReference {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_Statement_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_SwitchCase_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_TemplateElement_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_VariableDeclarator_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_2a07 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_a2b0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_e982 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_5b20 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_a261 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_62ed {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_2a91 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_339c {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_ce58 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_9f25 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_437f {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_53bf {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_9f38 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_d109 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_44b7 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_8d23 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_4725 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_6a3b {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_2a65 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_2146 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_e372 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_ae49 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_07da {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_66a9 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_ab0e {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_pair_const_Node_ptr_Node_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_f0e1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_pair_Slot_Statement_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_8b30 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_pair_string_JsonValue {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_pair_string_view_bool {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_pair_string_view_i32 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_pair_string_view_Expression_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_pair_string_view_string_view {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_pair_u32_f64 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_ProgramPtr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_unique_ptr_Generator {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_unique_ptr_Mutator {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_unique_ptr_Reducer {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_unique_ptr_Worker {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_vector_ArgSpec_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_vector_ArgSpec {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_vector_Expression_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_vector_Statement_ptr_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_vector_Statement_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_vector_usize {
    pub _empty: u8,
}

impl allocator_i8 {
    #[inline]
    pub unsafe fn new_const_Binding_ptr(p1: allocator_const_Binding_ptr) -> Self { Self { _empty: 0 } }

    #[inline]
    pub unsafe fn new_string_view(p1: allocator_string_view) -> Self { Self { _empty: 0 } }
}

impl allocator_const_Binding_ptr {
    #[inline]
    pub unsafe fn new_i8(p1: allocator_i8) -> Self { Self { _empty: 0 } }
}

impl allocator_const_Node_ptr {
    #[inline]
    pub unsafe fn new_i8(p1: allocator_i8) -> Self { Self { _empty: 0 } }
}

impl allocator_Binding_ptr {
    #[inline]
    pub unsafe fn new_i8(p1: allocator_i8) -> Self { Self { _empty: 0 } }
}

impl allocator_44b7 {
    #[inline]
    pub unsafe fn new_RarityState(p1: allocator_RarityState) -> Self { Self { _empty: 0 } }
}

impl allocator_8d23 {
    #[inline]
    pub unsafe fn new_Program(p1: allocator_Program) -> Self { Self { _empty: 0 } }
}

impl allocator_pair_const_Node_ptr_Node_ptr {
    #[inline]
    pub unsafe fn new_i8(p1: allocator_i8) -> Self { Self { _empty: 0 } }
}

impl allocator_f0e1 {
    #[inline]
    pub unsafe fn new_i8(p1: allocator_i8) -> Self { Self { _empty: 0 } }
}

impl allocator_8b30 {
    #[inline]
    pub unsafe fn new_i8(p1: allocator_i8) -> Self { Self { _empty: 0 } }
}

impl allocator_string_view {
    #[inline]
    pub unsafe fn new_i8(p1: allocator_i8) -> Self { Self { _empty: 0 } }
}

impl allocator_Accessor {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut GenReturnOverride_Accessor {
        if __n > allocator_traits_allocator_Accessor::max_size_allocator_Accessor_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_Accessor(__n, align_of::<GenReturnOverride_Accessor>())
    }
}

impl allocator_Candidate {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut CodeGen_BooleanMethodCall_Candidate {
        if __n > allocator_traits_allocator_Candidate::max_size_allocator_Candidate_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_Candidate(__n, align_of::<CodeGen_BooleanMethodCall_Candidate>())
    }
}

impl allocator_Receiver {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut GenReturnOverride_Receiver {
        if __n > allocator_traits_allocator_Receiver::max_size_allocator_Receiver_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_Receiver(__n, align_of::<GenReturnOverride_Receiver>())
    }
}

impl allocator_const_ViewInfo_ptr {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *const ViewInfo {
        if __n > allocator_traits_allocator_const_ViewInfo_ptr::max_size_allocator_const_ViewInfo_ptr_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_const_ViewInfo_ptr(__n, align_of::<*const ViewInfo>())
    }
}

impl allocator_const_BuiltinGlobal_ptr {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *const BuiltinGlobal {
        if __n > allocator_traits_58e9::max_size_ff84(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_const_BuiltinGlobal_ptr(__n, align_of::<*const BuiltinGlobal>())
    }
}

impl allocator_const_Component_ptr {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *const Component {
        if __n > allocator_traits_allocator_const_Component_ptr::max_size_allocator_const_Component_ptr_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_const_Component_ptr(__n, align_of::<*const Component>())
    }
}

impl allocator_const_KnownKey_ptr {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *const KnownKey {
        if __n > allocator_traits_allocator_const_KnownKey_ptr::max_size_allocator_const_KnownKey_ptr_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_const_KnownKey_ptr(__n, align_of::<*const KnownKey>())
    }
}

impl allocator_const_PrivateName_ptr {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *const PrivateName {
        if __n > allocator_traits_allocator_const_PrivateName_ptr::max_size_6d30(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_const_PrivateName_ptr(__n, align_of::<*const PrivateName>())
    }
}

impl allocator_const_Program_ptr {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *const Program {
        if __n > allocator_traits_allocator_const_Program_ptr::max_size_allocator_const_Program_ptr_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_const_Program_ptr(__n, align_of::<*const Program>())
    }
}

impl allocator_const_Tunable_ptr {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *const Tunable {
        if __n > allocator_traits_allocator_const_Tunable_ptr::max_size_allocator_const_Tunable_ptr_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_const_Tunable_ptr(__n, align_of::<*const Tunable>())
    }
}

impl allocator_const_Variable_ptr {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *const Variable {
        if __n > allocator_traits_allocator_const_Variable_ptr::max_size_allocator_const_Variable_ptr_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_const_Variable_ptr(__n, align_of::<*const Variable>())
    }
}

impl __Cr_allocator_Slot_906d2 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut ExpressionSimplifier_Slot {
        if __n > __Cr_allocator_traits_allocator_Slot_6f8a1::max_size_allocator_Slot_0(*this) {
            __throw_bad_array_new_length();
        }
        __Cr___libcpp_allocate_Slot___element_count_usize_35_751dc(__n, align_of::<ExpressionSimplifier_Slot>())
    }
}

impl allocator_FakeComponent_ptr {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut FakeComponent {
        if __n > allocator_traits_allocator_FakeComponent_ptr::max_size_allocator_FakeComponent_ptr_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_FakeComponent_ptr(__n, align_of::<*mut FakeComponent>())
    }
}

impl allocator_FileResult {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut FileResult {
        if __n > allocator_traits_allocator_FileResult::max_size_allocator_FileResult_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_FileResult(__n, align_of::<FileResult>())
    }
}

impl allocator_Hit {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut Hit {
        if __n > allocator_traits_allocator_Hit::max_size_allocator_Hit_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_Hit(__n, align_of::<Hit>())
    }
}

impl allocator_HostObject {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut HostObject {
        if __n > allocator_traits_allocator_HostObject::max_size_allocator_HostObject_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_HostObject(__n, align_of::<HostObject>())
    }
}

impl allocator_Param {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut Param {
        if __n > allocator_traits_allocator_Param::max_size_allocator_Param_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_Param(__n, align_of::<Param>())
    }
}

impl allocator_Entry {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut RarityState_Entry {
        if __n > allocator_traits_allocator_Entry::max_size_allocator_Entry_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_Entry(__n, align_of::<RarityState_Entry>())
    }
}

impl allocator_Rule {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut Rule {
        if __n > allocator_traits_allocator_Rule::max_size_allocator_Rule_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_Rule(__n, align_of::<Rule>())
    }
}

impl allocator_ViewInfo {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut ViewInfo {
        if __n > allocator_traits_allocator_ViewInfo::max_size_allocator_ViewInfo_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_ViewInfo(__n, align_of::<ViewInfo>())
    }
}

impl allocator_Global {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut WasmBuilder_Global {
        if __n > allocator_traits_allocator_Global::max_size_allocator_Global_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_Global(__n, align_of::<WasmBuilder_Global>())
    }
}

impl allocator_AmplifyStrategyInfo {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut AmplifyStrategyInfo {
        if __n > allocator_traits_allocator_AmplifyStrategyInfo::max_size_allocator_AmplifyStrategyInfo_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_AmplifyStrategyInfo(__n, align_of::<AmplifyStrategyInfo>())
    }
}

impl allocator_ApiGenerator {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut ApiGenerator {
        if __n > allocator_traits_allocator_ApiGenerator::max_size_allocator_ApiGenerator_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_ApiGenerator(__n, align_of::<ApiGenerator>())
    }
}

impl allocator_ArgSpec {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut ArgSpec {
        if __n > allocator_traits_allocator_ArgSpec::max_size_allocator_ArgSpec_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_ArgSpec(__n, align_of::<ArgSpec>())
    }
}

impl allocator_MemberSlot {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut Builder_MemberSlot {
        if __n > allocator_traits_allocator_MemberSlot::max_size_allocator_MemberSlot_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_MemberSlot(__n, align_of::<Builder_MemberSlot>())
    }
}

impl __Cr_allocator_Slot_d3b06 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut Builder_Slot {
        if __n > __Cr_allocator_traits_allocator_Slot_7cb2d::max_size_allocator_Slot_0(*this) {
            __throw_bad_array_new_length();
        }
        __Cr___libcpp_allocate_Slot___element_count_usize_35_2c083(__n, align_of::<Builder_Slot>())
    }
}

impl allocator_BuiltinFunction {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut BuiltinFunction {
        if __n > allocator_traits_allocator_BuiltinFunction::max_size_allocator_BuiltinFunction_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_BuiltinFunction(__n, align_of::<BuiltinFunction>())
    }
}

impl allocator_BuiltinGlobal {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut BuiltinGlobal {
        if __n > allocator_traits_allocator_BuiltinGlobal::max_size_allocator_BuiltinGlobal_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_BuiltinGlobal(__n, align_of::<BuiltinGlobal>())
    }
}

impl allocator_BuiltinType {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut BuiltinType {
        if __n > allocator_traits_allocator_BuiltinType::max_size_allocator_BuiltinType_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_BuiltinType(__n, align_of::<BuiltinType>())
    }
}

impl allocator_CaptureTrigger {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut CaptureTrigger {
        if __n > allocator_traits_allocator_CaptureTrigger::max_size_allocator_CaptureTrigger_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_CaptureTrigger(__n, align_of::<CaptureTrigger>())
    }
}

impl allocator_Member {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut ClassMemberPlan_Member {
        if __n > allocator_traits_allocator_Member::max_size_allocator_Member_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_Member(__n, align_of::<ClassMemberPlan_Member>())
    }
}

impl allocator_Region {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut CoverageMap_Region {
        if __n > allocator_traits_allocator_Region::max_size_allocator_Region_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_Region(__n, align_of::<CoverageMap_Region>())
    }
}

impl allocator_WatchRun {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut CoverageMap_WatchRun {
        if __n > allocator_traits_allocator_WatchRun::max_size_allocator_WatchRun_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_WatchRun(__n, align_of::<CoverageMap_WatchRun>())
    }
}

impl allocator_DiscoveredApi {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut DiscoveredApi {
        if __n > allocator_traits_allocator_DiscoveredApi::max_size_allocator_DiscoveredApi_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_DiscoveredApi(__n, align_of::<DiscoveredApi>())
    }
}

impl allocator_DiscoveredMember {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut DiscoveredMember {
        if __n > allocator_traits_allocator_DiscoveredMember::max_size_allocator_DiscoveredMember_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_DiscoveredMember(__n, align_of::<DiscoveredMember>())
    }
}

impl allocator_EnumList {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut EnumList {
        if __n > allocator_traits_allocator_EnumList::max_size_allocator_EnumList_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_EnumList(__n, align_of::<EnumList>())
    }
}

impl allocator_DiscoveredSignatureEntry {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut Environment_DiscoveredSignatureEntry {
        if __n > allocator_traits_772d::max_size_eaec(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_DiscoveredSignatureEntry(__n, align_of::<Environment_DiscoveredSignatureEntry>())
    }
}

impl allocator_ExploreArg {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut ExploreArg {
        if __n > allocator_traits_allocator_ExploreArg::max_size_allocator_ExploreArg_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_ExploreArg(__n, align_of::<ExploreArg>())
    }
}

impl allocator_ExploreProbe {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut ExploreProbe {
        if __n > allocator_traits_allocator_ExploreProbe::max_size_allocator_ExploreProbe_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_ExploreProbe(__n, align_of::<ExploreProbe>())
    }
}

impl allocator_TargetFlagEntry {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut Fuzzer_TargetFlagEntry {
        if __n > allocator_traits_allocator_TargetFlagEntry::max_size_allocator_TargetFlagEntry_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_TargetFlagEntry(__n, align_of::<Fuzzer_TargetFlagEntry>())
    }
}

impl allocator_GenContext {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut GenContext {
        if __n > allocator_traits_allocator_GenContext::max_size_allocator_GenContext_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_GenContext(__n, align_of::<GenContext>())
    }
}

impl allocator_Generator_ptr {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut Generator {
        if __n > allocator_traits_allocator_Generator_ptr::max_size_allocator_Generator_ptr_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_Generator_ptr(__n, align_of::<*mut Generator>())
    }
}

impl allocator_JsType {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut JsType {
        if __n > allocator_traits_allocator_JsType::max_size_allocator_JsType_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_JsType(__n, align_of::<JsType>())
    }
}

impl allocator_JsonValue {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut JsonValue {
        if __n > allocator_traits_allocator_JsonValue::max_size_allocator_JsonValue_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_JsonValue(__n, align_of::<JsonValue>())
    }
}

impl allocator_KnownKey {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut KnownKey {
        if __n > allocator_traits_allocator_KnownKey::max_size_allocator_KnownKey_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_KnownKey(__n, align_of::<KnownKey>())
    }
}

impl allocator_Mutator_ptr {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut Mutator {
        if __n > allocator_traits_allocator_Mutator_ptr::max_size_allocator_Mutator_ptr_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_Mutator_ptr(__n, align_of::<*mut Mutator>())
    }
}

impl allocator_NativeFunction {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut NativeFunction {
        if __n > allocator_traits_allocator_NativeFunction::max_size_allocator_NativeFunction_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_NativeFunction(__n, align_of::<NativeFunction>())
    }
}

impl allocator_OptionKey {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut OptionKey {
        if __n > allocator_traits_allocator_OptionKey::max_size_allocator_OptionKey_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_OptionKey(__n, align_of::<OptionKey>())
    }
}

impl allocator_OptionsBag {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut OptionsBag {
        if __n > allocator_traits_allocator_OptionsBag::max_size_allocator_OptionsBag_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_OptionsBag(__n, align_of::<OptionsBag>())
    }
}

impl allocator_ParamSpec {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut ParamSpec {
        if __n > allocator_traits_allocator_ParamSpec::max_size_allocator_ParamSpec_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_ParamSpec(__n, align_of::<ParamSpec>())
    }
}

impl allocator_PrivateName {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut PrivateName {
        if __n > allocator_traits_allocator_PrivateName::max_size_allocator_PrivateName_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_PrivateName(__n, align_of::<PrivateName>())
    }
}

impl allocator_Reducer_ptr {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut Reducer {
        if __n > allocator_traits_allocator_Reducer_ptr::max_size_allocator_Reducer_ptr_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_Reducer_ptr(__n, align_of::<*mut Reducer>())
    }
}

impl allocator_ShapesGenerator {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut ShapesGenerator {
        if __n > allocator_traits_allocator_ShapesGenerator::max_size_allocator_ShapesGenerator_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_ShapesGenerator(__n, align_of::<ShapesGenerator>())
    }
}

impl allocator_Tunable_ptr {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut Tunable {
        if __n > allocator_traits_allocator_Tunable_ptr::max_size_allocator_Tunable_ptr_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_Tunable_ptr(__n, align_of::<*mut Tunable>())
    }
}

impl allocator_Variable {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut Variable {
        if __n > allocator_traits_allocator_Variable::max_size_allocator_Variable_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_Variable(__n, align_of::<Variable>())
    }
}

impl allocator_WasmSignature {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut WasmSignature {
        if __n > allocator_traits_allocator_WasmSignature::max_size_allocator_WasmSignature_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_WasmSignature(__n, align_of::<WasmSignature>())
    }
}

impl allocator_WasmType {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut WasmType {
        if __n > allocator_traits_allocator_WasmType::max_size_allocator_WasmType_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_WasmType(__n, align_of::<WasmType>())
    }
}

impl allocator_Destructor {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut Arena_Destructor {
        if __n > allocator_traits_allocator_Destructor::max_size_allocator_Destructor_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_Destructor(__n, align_of::<Arena_Destructor>())
    }
}

impl allocator_Segment {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut Arena_Segment {
        if __n > allocator_traits_allocator_Segment::max_size_allocator_Segment_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_Segment(__n, align_of::<Arena_Segment>())
    }
}

impl allocator_Binding_ptr {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut Binding {
        if __n > allocator_traits_allocator_Binding_ptr::max_size_allocator_Binding_ptr_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_Binding_ptr(__n, align_of::<*mut Binding>())
    }
}

impl allocator_Binding {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut Binding {
        if __n > allocator_traits_allocator_Binding::max_size_allocator_Binding_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_Binding(__n, align_of::<Binding>())
    }
}

impl allocator_Expression_ptr {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut Expression {
        if __n > allocator_traits_allocator_Expression_ptr::max_size_allocator_Expression_ptr_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_Expression_ptr(__n, align_of::<*mut Expression>())
    }
}

impl allocator_Identifier_ptr {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut Identifier {
        if __n > allocator_traits_allocator_Identifier_ptr::max_size_allocator_Identifier_ptr_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_Identifier_ptr(__n, align_of::<*mut Identifier>())
    }
}

impl allocator_Node_ptr {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut Node {
        if __n > allocator_traits_allocator_Node_ptr::max_size_allocator_Node_ptr_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_Node_ptr(__n, align_of::<*mut Node>())
    }
}

impl allocator_NodeSpan {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut NodeSpan {
        if __n > allocator_traits_allocator_NodeSpan::max_size_allocator_NodeSpan_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_NodeSpan(__n, align_of::<NodeSpan>())
    }
}

impl allocator_FunctionState {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut Parser_FunctionState {
        if __n > allocator_traits_allocator_FunctionState::max_size_allocator_FunctionState_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_FunctionState(__n, align_of::<Parser_FunctionState>())
    }
}

impl allocator_Scope_ptr {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut Scope {
        if __n > allocator_traits_allocator_Scope_ptr::max_size_allocator_Scope_ptr_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_Scope_ptr(__n, align_of::<*mut Scope>())
    }
}

impl allocator_Scope {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut Scope {
        if __n > allocator_traits_allocator_Scope::max_size_allocator_Scope_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_Scope(__n, align_of::<Scope>())
    }
}

impl allocator_AnnexBFunction {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut ScopeBuilder_AnnexBFunction {
        if __n > allocator_traits_allocator_AnnexBFunction::max_size_allocator_AnnexBFunction_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_AnnexBFunction(__n, align_of::<ScopeBuilder_AnnexBFunction>())
    }
}

impl allocator_PendingReference {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut ScopeBuilder_PendingReference {
        if __n > allocator_traits_allocator_PendingReference::max_size_allocator_PendingReference_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_PendingReference(__n, align_of::<ScopeBuilder_PendingReference>())
    }
}

impl allocator_Statement_ptr {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut Statement {
        if __n > allocator_traits_allocator_Statement_ptr::max_size_allocator_Statement_ptr_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_Statement_ptr(__n, align_of::<*mut Statement>())
    }
}

impl allocator_SwitchCase_ptr {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut SwitchCase {
        if __n > allocator_traits_allocator_SwitchCase_ptr::max_size_allocator_SwitchCase_ptr_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_SwitchCase_ptr(__n, align_of::<*mut SwitchCase>())
    }
}

impl allocator_TemplateElement_ptr {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut TemplateElement {
        if __n > allocator_traits_allocator_TemplateElement_ptr::max_size_allocator_TemplateElement_ptr_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_TemplateElement_ptr(__n, align_of::<*mut TemplateElement>())
    }
}

impl allocator_VariableDeclarator_ptr {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut VariableDeclarator {
        if __n > allocator_traits_allocator_VariableDeclarator_ptr::max_size_e3ee(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_VariableDeclarator_ptr(__n, align_of::<*mut VariableDeclarator>())
    }
}

impl allocator_2a07 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __hash_node_const_Identifier_ptr_void_ptr {
        if __n > allocator_traits_5bd5::max_size_9eba(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_c4fb(__n, align_of::<__hash_node_const_Identifier_ptr_void_ptr>())
    }
}

impl allocator_a2b0 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __hash_node_Statement_ptr_void_ptr {
        if __n > allocator_traits_1b6b::max_size_d8db(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_c30d(__n, align_of::<__hash_node_Statement_ptr_void_ptr>())
    }
}

impl allocator_e982 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __hash_node_2135 {
        if __n > allocator_traits_5da0::max_size_6fe7(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_00b7(__n, align_of::<__hash_node_2135>())
    }
}

impl allocator_5b20 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __hash_node_bf56 {
        if __n > allocator_traits_d695::max_size_79e3(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_8d00(__n, align_of::<__hash_node_bf56>())
    }
}

impl allocator_a261 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __hash_node_425e {
        if __n > allocator_traits_5772::max_size_1df4(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_444e(__n, align_of::<__hash_node_425e>())
    }
}

impl allocator_62ed {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __hash_node_b13c {
        if __n > allocator_traits_4ca0::max_size_5749(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_edce(__n, align_of::<__hash_node_b13c>())
    }
}

impl allocator_2a91 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __hash_node_5706 {
        if __n > allocator_traits_4836::max_size_0104(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_a7de(__n, align_of::<__hash_node_5706>())
    }
}

impl allocator_339c {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut __hash_node_base_022f {
        if __n > allocator_traits_ebc2::max_size_3a60(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_c56a(__n, align_of::<*mut __hash_node_base_022f>())
    }
}

impl allocator_ce58 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut __hash_node_base_04d4 {
        if __n > allocator_traits_9c10::max_size_341a(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_f960(__n, align_of::<*mut __hash_node_base_04d4>())
    }
}

impl allocator_9f25 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut __hash_node_base_7f0f {
        if __n > allocator_traits_66f4::max_size_04e3(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_bcd1(__n, align_of::<*mut __hash_node_base_7f0f>())
    }
}

impl allocator_437f {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut __hash_node_base_95dd {
        if __n > allocator_traits_0642::max_size_d9e4(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_11a9(__n, align_of::<*mut __hash_node_base_95dd>())
    }
}

impl allocator_53bf {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut __hash_node_base_8948 {
        if __n > allocator_traits_d059::max_size_2068(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_b29b(__n, align_of::<*mut __hash_node_base_8948>())
    }
}

impl allocator_9f38 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut __hash_node_base_da79 {
        if __n > allocator_traits_74c2::max_size_e85f(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_dcc9(__n, align_of::<*mut __hash_node_base_da79>())
    }
}

impl allocator_d109 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut __hash_node_base_b30a {
        if __n > allocator_traits_6470::max_size_c04d(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_ec7f(__n, align_of::<*mut __hash_node_base_b30a>())
    }
}

impl allocator_44b7 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __shared_ptr_emplace_RarityState_a663 {
        if __n > allocator_traits_ca09::max_size_e6a0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_a994(__n, align_of::<__shared_ptr_emplace_RarityState_a663>())
    }
}

impl allocator_4725 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __tree_node_3dba {
        if __n > allocator_traits_e724::max_size_4e89(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_1a9e(__n, align_of::<__tree_node_3dba>())
    }
}

impl allocator_6a3b {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __tree_node_a8e6 {
        if __n > allocator_traits_d823::max_size_3461(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_207c(__n, align_of::<__tree_node_a8e6>())
    }
}

impl allocator_2a65 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __tree_node_39d4 {
        if __n > allocator_traits_6a76::max_size_f56c(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_9aec(__n, align_of::<__tree_node_39d4>())
    }
}

impl allocator_2146 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __tree_node_baff {
        if __n > allocator_traits_df7d::max_size_3125(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_2d05(__n, align_of::<__tree_node_baff>())
    }
}

impl allocator_e372 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __tree_node_2050 {
        if __n > allocator_traits_20be::max_size_e422(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_88e9(__n, align_of::<__tree_node_2050>())
    }
}

impl allocator_ae49 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __tree_node_f73e {
        if __n > allocator_traits_f528::max_size_8f9c(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_3e41(__n, align_of::<__tree_node_f73e>())
    }
}

impl allocator_07da {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __tree_node_87f1 {
        if __n > allocator_traits_6ed0::max_size_fb34(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_d765(__n, align_of::<__tree_node_87f1>())
    }
}

impl allocator_66a9 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __tree_node_2f8d {
        if __n > allocator_traits_6708::max_size_31be(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_d342(__n, align_of::<__tree_node_2f8d>())
    }
}

impl allocator_ab0e {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut pair_d135 {
        if __n > allocator_traits_48cb::max_size_f4d7(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_95f6(__n, align_of::<pair_d135>())
    }
}

impl allocator_pair_Slot_Statement_ptr {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut pair_Slot_Statement_ptr {
        if __n > allocator_traits_573f::max_size_9aa8(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_pair_Slot_Statement_ptr(__n, align_of::<pair_Slot_Statement_ptr>())
    }
}

impl allocator_pair_string_JsonValue {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut pair_string_JsonValue {
        if __n > allocator_traits_allocator_pair_string_JsonValue::max_size_2603(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_pair_string_JsonValue(__n, align_of::<pair_string_JsonValue>())
    }
}

impl allocator_pair_string_view_bool {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut pair_string_view_bool {
        if __n > allocator_traits_allocator_pair_string_view_bool::max_size_2ee1(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_pair_string_view_bool(__n, align_of::<pair_string_view_bool>())
    }
}

impl allocator_pair_string_view_i32 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut pair_string_view_i32 {
        if __n > allocator_traits_allocator_pair_string_view_i32::max_size_allocator_pair_string_view_i32_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_pair_string_view_i32(__n, align_of::<pair_string_view_i32>())
    }
}

impl allocator_pair_string_view_Expression_ptr {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut pair_string_view_Expression_ptr {
        if __n > allocator_traits_a587::max_size_e7cd(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_pair_string_view_Expression_ptr(__n, align_of::<pair_string_view_Expression_ptr>())
    }
}

impl allocator_pair_string_view_string_view {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut pair_string_view_string_view {
        if __n > allocator_traits_d00c::max_size_ee71(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_pair_string_view_string_view(__n, align_of::<pair_string_view_string_view>())
    }
}

impl allocator_pair_u32_f64 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut pair_u32_f64 {
        if __n > allocator_traits_allocator_pair_u32_f64::max_size_allocator_pair_u32_f64_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_pair_u32_f64(__n, align_of::<pair_u32_f64>())
    }
}

impl allocator_ProgramPtr {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut ProgramPtr {
        if __n > allocator_traits_allocator_ProgramPtr::max_size_allocator_ProgramPtr_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_ProgramPtr(__n, align_of::<ProgramPtr>())
    }
}

impl allocator_string_ptr {
    #[inline]
    pub unsafe fn __Cr_allocate_usize_2bff1(this: *mut Self, __n: usize) -> *mut *mut string {
        if __n > allocator_traits_allocator_string_ptr::__Cr_max_size_allocator_string_ptr_0_allocator_string_ptr_ref_385_7d98b(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_string_ptr(__n, align_of::<*mut string>())
    }
}

impl allocator_unique_ptr_Generator {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut unique_ptr_Generator {
        if __n > allocator_traits_allocator_unique_ptr_Generator::max_size_allocator_unique_ptr_Generator_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_unique_ptr_Generator(__n, align_of::<unique_ptr_Generator>())
    }
}

impl allocator_unique_ptr_Mutator {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut unique_ptr_Mutator {
        if __n > allocator_traits_allocator_unique_ptr_Mutator::max_size_allocator_unique_ptr_Mutator_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_unique_ptr_Mutator(__n, align_of::<unique_ptr_Mutator>())
    }
}

impl allocator_unique_ptr_Reducer {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut unique_ptr_Reducer {
        if __n > allocator_traits_allocator_unique_ptr_Reducer::max_size_allocator_unique_ptr_Reducer_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_unique_ptr_Reducer(__n, align_of::<unique_ptr_Reducer>())
    }
}

impl allocator_unique_ptr_Worker {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut unique_ptr_Worker {
        if __n > allocator_traits_allocator_unique_ptr_Worker::max_size_allocator_unique_ptr_Worker_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_unique_ptr_Worker(__n, align_of::<unique_ptr_Worker>())
    }
}

impl allocator_vector_ArgSpec_ptr {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut vector_ArgSpec {
        if __n > allocator_traits_allocator_vector_ArgSpec_ptr::max_size_allocator_vector_ArgSpec_ptr_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_vector_ArgSpec_ptr(__n, align_of::<*mut vector_ArgSpec>())
    }
}

impl allocator_vector_ArgSpec {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut vector_ArgSpec {
        if __n > allocator_traits_allocator_vector_ArgSpec::max_size_allocator_vector_ArgSpec_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_vector_ArgSpec(__n, align_of::<vector_ArgSpec>())
    }
}

impl allocator_vector_Expression_ptr {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut vector_Expression_ptr {
        if __n > allocator_traits_allocator_vector_Expression_ptr::max_size_559e(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_vector_Expression_ptr(__n, align_of::<vector_Expression_ptr>())
    }
}

impl allocator_vector_Statement_ptr_ptr {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut vector_Statement_ptr {
        if __n > allocator_traits_e592::max_size_ca8d(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_vector_Statement_ptr_ptr(__n, align_of::<*mut vector_Statement_ptr>())
    }
}

impl allocator_vector_Statement_ptr {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut vector_Statement_ptr {
        if __n > allocator_traits_allocator_vector_Statement_ptr::max_size_allocator_vector_Statement_ptr_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_vector_Statement_ptr(__n, align_of::<vector_Statement_ptr>())
    }
}

impl allocator_vector_usize {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut vector_usize {
        if __n > allocator_traits_allocator_vector_usize::max_size_allocator_vector_usize_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_vector_usize(__n, align_of::<vector_usize>())
    }
}

impl allocator_Accessor {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut GenReturnOverride_Accessor, __n: usize) {
        __libcpp_deallocate_Accessor(__p, __n, align_of::<GenReturnOverride_Accessor>());
    }
}

impl allocator_Candidate {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut CodeGen_BooleanMethodCall_Candidate, __n: usize) {
        __libcpp_deallocate_Candidate(__p, __n, align_of::<CodeGen_BooleanMethodCall_Candidate>());
    }
}

impl allocator_Receiver {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut GenReturnOverride_Receiver, __n: usize) {
        __libcpp_deallocate_Receiver(__p, __n, align_of::<GenReturnOverride_Receiver>());
    }
}

impl allocator_const_ViewInfo_ptr {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *const ViewInfo, __n: usize) {
        __libcpp_deallocate_const_ViewInfo_ptr(__p, __n, align_of::<*const ViewInfo>());
    }
}

impl allocator_const_BuiltinGlobal_ptr {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *const BuiltinGlobal, __n: usize) {
        __libcpp_deallocate_const_BuiltinGlobal_ptr(__p, __n, align_of::<*const BuiltinGlobal>());
    }
}

impl allocator_const_Component_ptr {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *const Component, __n: usize) {
        __libcpp_deallocate_const_Component_ptr(__p, __n, align_of::<*const Component>());
    }
}

impl allocator_const_KnownKey_ptr {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *const KnownKey, __n: usize) {
        __libcpp_deallocate_const_KnownKey_ptr(__p, __n, align_of::<*const KnownKey>());
    }
}

impl allocator_const_PrivateName_ptr {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *const PrivateName, __n: usize) {
        __libcpp_deallocate_const_PrivateName_ptr(__p, __n, align_of::<*const PrivateName>());
    }
}

impl allocator_const_Program_ptr {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *const Program, __n: usize) {
        __libcpp_deallocate_const_Program_ptr(__p, __n, align_of::<*const Program>());
    }
}

impl allocator_const_Tunable_ptr {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *const Tunable, __n: usize) {
        __libcpp_deallocate_const_Tunable_ptr(__p, __n, align_of::<*const Tunable>());
    }
}

impl allocator_const_Variable_ptr {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *const Variable, __n: usize) {
        __libcpp_deallocate_const_Variable_ptr(__p, __n, align_of::<*const Variable>());
    }
}

impl __Cr_allocator_Slot_906d2 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut ExpressionSimplifier_Slot, __n: usize) {
        __Cr___libcpp_deallocate_Slot_Slot_ptr___element_count_usize_53_52c35(
            __p,
            __n,
            align_of::<ExpressionSimplifier_Slot>(),
        );
    }
}

impl allocator_FakeComponent_ptr {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *mut FakeComponent, __n: usize) {
        __libcpp_deallocate_FakeComponent_ptr(__p, __n, align_of::<*mut FakeComponent>());
    }
}

impl allocator_FileResult {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut FileResult, __n: usize) {
        __libcpp_deallocate_FileResult(__p, __n, align_of::<FileResult>());
    }
}

impl allocator_Hit {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut Hit, __n: usize) {
        __libcpp_deallocate_Hit(__p, __n, align_of::<Hit>());
    }
}

impl allocator_HostObject {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut HostObject, __n: usize) {
        __libcpp_deallocate_HostObject(__p, __n, align_of::<HostObject>());
    }
}

impl allocator_Param {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut Param, __n: usize) {
        __libcpp_deallocate_Param(__p, __n, align_of::<Param>());
    }
}

impl allocator_Entry {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut RarityState_Entry, __n: usize) {
        __libcpp_deallocate_Entry(__p, __n, align_of::<RarityState_Entry>());
    }
}

impl allocator_Rule {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut Rule, __n: usize) {
        __libcpp_deallocate_Rule(__p, __n, align_of::<Rule>());
    }
}

impl allocator_ViewInfo {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut ViewInfo, __n: usize) {
        __libcpp_deallocate_ViewInfo(__p, __n, align_of::<ViewInfo>());
    }
}

impl allocator_Global {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut WasmBuilder_Global, __n: usize) {
        __libcpp_deallocate_Global(__p, __n, align_of::<WasmBuilder_Global>());
    }
}

impl allocator_AmplifyStrategyInfo {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut AmplifyStrategyInfo, __n: usize) {
        __libcpp_deallocate_AmplifyStrategyInfo(__p, __n, align_of::<AmplifyStrategyInfo>());
    }
}

impl allocator_ApiGenerator {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut ApiGenerator, __n: usize) {
        __libcpp_deallocate_ApiGenerator(__p, __n, align_of::<ApiGenerator>());
    }
}

impl allocator_ArgSpec {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut ArgSpec, __n: usize) {
        __libcpp_deallocate_ArgSpec(__p, __n, align_of::<ArgSpec>());
    }
}

impl allocator_MemberSlot {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut Builder_MemberSlot, __n: usize) {
        __libcpp_deallocate_MemberSlot(__p, __n, align_of::<Builder_MemberSlot>());
    }
}

impl __Cr_allocator_Slot_d3b06 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut Builder_Slot, __n: usize) {
        __Cr___libcpp_deallocate_Slot_Slot_ptr___element_count_usize_53_c28a6(__p, __n, align_of::<Builder_Slot>());
    }
}

impl allocator_BuiltinFunction {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut BuiltinFunction, __n: usize) {
        __libcpp_deallocate_BuiltinFunction(__p, __n, align_of::<BuiltinFunction>());
    }
}

impl allocator_BuiltinGlobal {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut BuiltinGlobal, __n: usize) {
        __libcpp_deallocate_BuiltinGlobal(__p, __n, align_of::<BuiltinGlobal>());
    }
}

impl allocator_BuiltinType {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut BuiltinType, __n: usize) {
        __libcpp_deallocate_BuiltinType(__p, __n, align_of::<BuiltinType>());
    }
}

impl allocator_CaptureTrigger {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut CaptureTrigger, __n: usize) {
        __libcpp_deallocate_CaptureTrigger(__p, __n, align_of::<CaptureTrigger>());
    }
}

impl allocator_Member {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut ClassMemberPlan_Member, __n: usize) {
        __libcpp_deallocate_Member(__p, __n, align_of::<ClassMemberPlan_Member>());
    }
}

impl allocator_Region {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut CoverageMap_Region, __n: usize) {
        __libcpp_deallocate_Region(__p, __n, align_of::<CoverageMap_Region>());
    }
}

impl allocator_WatchRun {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut CoverageMap_WatchRun, __n: usize) {
        __libcpp_deallocate_WatchRun(__p, __n, align_of::<CoverageMap_WatchRun>());
    }
}

impl allocator_DiscoveredApi {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut DiscoveredApi, __n: usize) {
        __libcpp_deallocate_DiscoveredApi(__p, __n, align_of::<DiscoveredApi>());
    }
}

impl allocator_DiscoveredMember {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut DiscoveredMember, __n: usize) {
        __libcpp_deallocate_DiscoveredMember(__p, __n, align_of::<DiscoveredMember>());
    }
}

impl allocator_EnumList {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut EnumList, __n: usize) {
        __libcpp_deallocate_EnumList(__p, __n, align_of::<EnumList>());
    }
}

impl allocator_DiscoveredSignatureEntry {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut Environment_DiscoveredSignatureEntry, __n: usize) {
        __libcpp_deallocate_DiscoveredSignatureEntry(__p, __n, align_of::<Environment_DiscoveredSignatureEntry>());
    }
}

impl allocator_ExploreArg {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut ExploreArg, __n: usize) {
        __libcpp_deallocate_ExploreArg(__p, __n, align_of::<ExploreArg>());
    }
}

impl allocator_ExploreProbe {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut ExploreProbe, __n: usize) {
        __libcpp_deallocate_ExploreProbe(__p, __n, align_of::<ExploreProbe>());
    }
}

impl allocator_TargetFlagEntry {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut Fuzzer_TargetFlagEntry, __n: usize) {
        __libcpp_deallocate_TargetFlagEntry(__p, __n, align_of::<Fuzzer_TargetFlagEntry>());
    }
}

impl allocator_GenContext {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut GenContext, __n: usize) {
        __libcpp_deallocate_GenContext(__p, __n, align_of::<GenContext>());
    }
}

impl allocator_Generator_ptr {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *mut Generator, __n: usize) {
        __libcpp_deallocate_Generator_ptr(__p, __n, align_of::<*mut Generator>());
    }
}

impl allocator_JsType {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut JsType, __n: usize) {
        __libcpp_deallocate_JsType(__p, __n, align_of::<JsType>());
    }
}

impl allocator_JsonValue {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut JsonValue, __n: usize) {
        __libcpp_deallocate_JsonValue(__p, __n, align_of::<JsonValue>());
    }
}

impl allocator_KnownKey {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut KnownKey, __n: usize) {
        __libcpp_deallocate_KnownKey(__p, __n, align_of::<KnownKey>());
    }
}

impl allocator_Mutator_ptr {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *mut Mutator, __n: usize) {
        __libcpp_deallocate_Mutator_ptr(__p, __n, align_of::<*mut Mutator>());
    }
}

impl allocator_NativeFunction {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut NativeFunction, __n: usize) {
        __libcpp_deallocate_NativeFunction(__p, __n, align_of::<NativeFunction>());
    }
}

impl allocator_OptionKey {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut OptionKey, __n: usize) {
        __libcpp_deallocate_OptionKey(__p, __n, align_of::<OptionKey>());
    }
}

impl allocator_OptionsBag {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut OptionsBag, __n: usize) {
        __libcpp_deallocate_OptionsBag(__p, __n, align_of::<OptionsBag>());
    }
}

impl allocator_ParamSpec {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut ParamSpec, __n: usize) {
        __libcpp_deallocate_ParamSpec(__p, __n, align_of::<ParamSpec>());
    }
}

impl allocator_PrivateName {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut PrivateName, __n: usize) {
        __libcpp_deallocate_PrivateName(__p, __n, align_of::<PrivateName>());
    }
}

impl allocator_Reducer_ptr {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *mut Reducer, __n: usize) {
        __libcpp_deallocate_Reducer_ptr(__p, __n, align_of::<*mut Reducer>());
    }
}

impl allocator_ShapesGenerator {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut ShapesGenerator, __n: usize) {
        __libcpp_deallocate_ShapesGenerator(__p, __n, align_of::<ShapesGenerator>());
    }
}

impl allocator_Tunable_ptr {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *mut Tunable, __n: usize) {
        __libcpp_deallocate_Tunable_ptr(__p, __n, align_of::<*mut Tunable>());
    }
}

impl allocator_Variable {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut Variable, __n: usize) {
        __libcpp_deallocate_Variable(__p, __n, align_of::<Variable>());
    }
}

impl allocator_WasmSignature {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut WasmSignature, __n: usize) {
        __libcpp_deallocate_WasmSignature(__p, __n, align_of::<WasmSignature>());
    }
}

impl allocator_WasmType {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut WasmType, __n: usize) {
        __libcpp_deallocate_WasmType(__p, __n, align_of::<WasmType>());
    }
}

impl allocator_Destructor {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut Arena_Destructor, __n: usize) {
        __libcpp_deallocate_Destructor(__p, __n, align_of::<Arena_Destructor>());
    }
}

impl allocator_Segment {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut Arena_Segment, __n: usize) {
        __libcpp_deallocate_Segment(__p, __n, align_of::<Arena_Segment>());
    }
}

impl allocator_Binding_ptr {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *mut Binding, __n: usize) {
        __libcpp_deallocate_Binding_ptr(__p, __n, align_of::<*mut Binding>());
    }
}

impl allocator_Binding {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut Binding, __n: usize) {
        __libcpp_deallocate_Binding(__p, __n, align_of::<Binding>());
    }
}

impl allocator_Expression_ptr {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *mut Expression, __n: usize) {
        __libcpp_deallocate_Expression_ptr(__p, __n, align_of::<*mut Expression>());
    }
}

impl allocator_Identifier_ptr {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *mut Identifier, __n: usize) {
        __libcpp_deallocate_Identifier_ptr(__p, __n, align_of::<*mut Identifier>());
    }
}

impl allocator_Node_ptr {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *mut Node, __n: usize) {
        __libcpp_deallocate_Node_ptr(__p, __n, align_of::<*mut Node>());
    }
}

impl allocator_NodeSpan {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut NodeSpan, __n: usize) {
        __libcpp_deallocate_NodeSpan(__p, __n, align_of::<NodeSpan>());
    }
}

impl allocator_FunctionState {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut Parser_FunctionState, __n: usize) {
        __libcpp_deallocate_FunctionState(__p, __n, align_of::<Parser_FunctionState>());
    }
}

impl allocator_Scope_ptr {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *mut Scope, __n: usize) {
        __libcpp_deallocate_Scope_ptr(__p, __n, align_of::<*mut Scope>());
    }
}

impl allocator_Scope {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut Scope, __n: usize) {
        __libcpp_deallocate_Scope(__p, __n, align_of::<Scope>());
    }
}

impl allocator_AnnexBFunction {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut ScopeBuilder_AnnexBFunction, __n: usize) {
        __libcpp_deallocate_AnnexBFunction(__p, __n, align_of::<ScopeBuilder_AnnexBFunction>());
    }
}

impl allocator_PendingReference {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut ScopeBuilder_PendingReference, __n: usize) {
        __libcpp_deallocate_PendingReference(__p, __n, align_of::<ScopeBuilder_PendingReference>());
    }
}

impl allocator_Statement_ptr {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *mut Statement, __n: usize) {
        __libcpp_deallocate_Statement_ptr(__p, __n, align_of::<*mut Statement>());
    }
}

impl allocator_SwitchCase_ptr {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *mut SwitchCase, __n: usize) {
        __libcpp_deallocate_SwitchCase_ptr(__p, __n, align_of::<*mut SwitchCase>());
    }
}

impl allocator_TemplateElement_ptr {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *mut TemplateElement, __n: usize) {
        __libcpp_deallocate_TemplateElement_ptr(__p, __n, align_of::<*mut TemplateElement>());
    }
}

impl allocator_VariableDeclarator_ptr {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *mut VariableDeclarator, __n: usize) {
        __libcpp_deallocate_VariableDeclarator_ptr(__p, __n, align_of::<*mut VariableDeclarator>());
    }
}

impl allocator_2a07 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __hash_node_const_Identifier_ptr_void_ptr, __n: usize) {
        __libcpp_deallocate_786f(__p, __n, align_of::<__hash_node_const_Identifier_ptr_void_ptr>());
    }
}

impl allocator_a2b0 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __hash_node_Statement_ptr_void_ptr, __n: usize) {
        __libcpp_deallocate_7194(__p, __n, align_of::<__hash_node_Statement_ptr_void_ptr>());
    }
}

impl allocator_e982 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __hash_node_2135, __n: usize) {
        __libcpp_deallocate_332c(__p, __n, align_of::<__hash_node_2135>());
    }
}

impl allocator_5b20 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __hash_node_bf56, __n: usize) {
        __libcpp_deallocate_bd04(__p, __n, align_of::<__hash_node_bf56>());
    }
}

impl allocator_a261 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __hash_node_425e, __n: usize) {
        __libcpp_deallocate_8da1(__p, __n, align_of::<__hash_node_425e>());
    }
}

impl allocator_62ed {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __hash_node_b13c, __n: usize) {
        __libcpp_deallocate_ee3f(__p, __n, align_of::<__hash_node_b13c>());
    }
}

impl allocator_2a91 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __hash_node_5706, __n: usize) {
        __libcpp_deallocate_6882(__p, __n, align_of::<__hash_node_5706>());
    }
}

impl allocator_339c {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *mut __hash_node_base_022f, __n: usize) {
        __libcpp_deallocate_6a80(__p, __n, align_of::<*mut __hash_node_base_022f>());
    }
}

impl allocator_ce58 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *mut __hash_node_base_04d4, __n: usize) {
        __libcpp_deallocate_c1ed(__p, __n, align_of::<*mut __hash_node_base_04d4>());
    }
}

impl allocator_9f25 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *mut __hash_node_base_7f0f, __n: usize) {
        __libcpp_deallocate_41b1(__p, __n, align_of::<*mut __hash_node_base_7f0f>());
    }
}

impl allocator_437f {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *mut __hash_node_base_95dd, __n: usize) {
        __libcpp_deallocate_dabd(__p, __n, align_of::<*mut __hash_node_base_95dd>());
    }
}

impl allocator_53bf {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *mut __hash_node_base_8948, __n: usize) {
        __libcpp_deallocate_3e10(__p, __n, align_of::<*mut __hash_node_base_8948>());
    }
}

impl allocator_9f38 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *mut __hash_node_base_da79, __n: usize) {
        __libcpp_deallocate_5c7b(__p, __n, align_of::<*mut __hash_node_base_da79>());
    }
}

impl allocator_d109 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *mut __hash_node_base_b30a, __n: usize) {
        __libcpp_deallocate_b2fd(__p, __n, align_of::<*mut __hash_node_base_b30a>());
    }
}

impl allocator_44b7 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __shared_ptr_emplace_RarityState_a663, __n: usize) {
        __libcpp_deallocate_dda3(__p, __n, align_of::<__shared_ptr_emplace_RarityState_a663>());
    }
}

impl allocator_8d23 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __shared_ptr_pointer_Program_ptr_214f, __n: usize) {
        __libcpp_deallocate_49ba(__p, __n, align_of::<__shared_ptr_pointer_Program_ptr_214f>());
    }
}

impl allocator_4725 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __tree_node_3dba, __n: usize) {
        __libcpp_deallocate_ba7b(__p, __n, align_of::<__tree_node_3dba>());
    }
}

impl allocator_6a3b {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __tree_node_a8e6, __n: usize) {
        __libcpp_deallocate_2393(__p, __n, align_of::<__tree_node_a8e6>());
    }
}

impl allocator_2a65 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __tree_node_39d4, __n: usize) {
        __libcpp_deallocate_418b(__p, __n, align_of::<__tree_node_39d4>());
    }
}

impl allocator_2146 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __tree_node_baff, __n: usize) {
        __libcpp_deallocate_452b(__p, __n, align_of::<__tree_node_baff>());
    }
}

impl allocator_e372 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __tree_node_2050, __n: usize) {
        __libcpp_deallocate_9f14(__p, __n, align_of::<__tree_node_2050>());
    }
}

impl allocator_ae49 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __tree_node_f73e, __n: usize) {
        __libcpp_deallocate_8079(__p, __n, align_of::<__tree_node_f73e>());
    }
}

impl allocator_07da {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __tree_node_87f1, __n: usize) {
        __libcpp_deallocate_c1b9(__p, __n, align_of::<__tree_node_87f1>());
    }
}

impl allocator_66a9 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __tree_node_2f8d, __n: usize) {
        __libcpp_deallocate_9973(__p, __n, align_of::<__tree_node_2f8d>());
    }
}

impl allocator_ab0e {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut pair_d135, __n: usize) {
        __libcpp_deallocate_164b(__p, __n, align_of::<pair_d135>());
    }
}

impl allocator_pair_Slot_Statement_ptr {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut pair_Slot_Statement_ptr, __n: usize) {
        __libcpp_deallocate_pair_Slot_Statement_ptr(__p, __n, align_of::<pair_Slot_Statement_ptr>());
    }
}

impl allocator_pair_string_JsonValue {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut pair_string_JsonValue, __n: usize) {
        __libcpp_deallocate_pair_string_JsonValue(__p, __n, align_of::<pair_string_JsonValue>());
    }
}

impl allocator_pair_string_view_bool {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut pair_string_view_bool, __n: usize) {
        __libcpp_deallocate_pair_string_view_bool(__p, __n, align_of::<pair_string_view_bool>());
    }
}

impl allocator_pair_string_view_i32 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut pair_string_view_i32, __n: usize) {
        __libcpp_deallocate_pair_string_view_i32(__p, __n, align_of::<pair_string_view_i32>());
    }
}

impl allocator_pair_string_view_Expression_ptr {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut pair_string_view_Expression_ptr, __n: usize) {
        __libcpp_deallocate_pair_string_view_Expression_ptr(__p, __n, align_of::<pair_string_view_Expression_ptr>());
    }
}

impl allocator_pair_string_view_string_view {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut pair_string_view_string_view, __n: usize) {
        __libcpp_deallocate_pair_string_view_string_view(__p, __n, align_of::<pair_string_view_string_view>());
    }
}

impl allocator_pair_u32_f64 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut pair_u32_f64, __n: usize) {
        __libcpp_deallocate_pair_u32_f64(__p, __n, align_of::<pair_u32_f64>());
    }
}

impl allocator_ProgramPtr {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut ProgramPtr, __n: usize) {
        __libcpp_deallocate_ProgramPtr(__p, __n, align_of::<ProgramPtr>());
    }
}

impl allocator_string_ptr {
    #[inline]
    pub unsafe fn __Cr_deallocate_string_ptr_ptr_usize_dbffa(this: *mut Self, __p: *mut *mut string, __n: usize) {
        __libcpp_deallocate_string_ptr(__p, __n, align_of::<*mut string>());
    }
}

impl allocator_unique_ptr_Generator {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut unique_ptr_Generator, __n: usize) {
        __libcpp_deallocate_unique_ptr_Generator(__p, __n, align_of::<unique_ptr_Generator>());
    }
}

impl allocator_unique_ptr_Mutator {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut unique_ptr_Mutator, __n: usize) {
        __libcpp_deallocate_unique_ptr_Mutator(__p, __n, align_of::<unique_ptr_Mutator>());
    }
}

impl allocator_unique_ptr_Reducer {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut unique_ptr_Reducer, __n: usize) {
        __libcpp_deallocate_unique_ptr_Reducer(__p, __n, align_of::<unique_ptr_Reducer>());
    }
}

impl allocator_unique_ptr_Worker {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut unique_ptr_Worker, __n: usize) {
        __libcpp_deallocate_unique_ptr_Worker(__p, __n, align_of::<unique_ptr_Worker>());
    }
}

impl allocator_vector_ArgSpec_ptr {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *mut vector_ArgSpec, __n: usize) {
        __libcpp_deallocate_vector_ArgSpec_ptr(__p, __n, align_of::<*mut vector_ArgSpec>());
    }
}

impl allocator_vector_ArgSpec {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut vector_ArgSpec, __n: usize) {
        __libcpp_deallocate_vector_ArgSpec(__p, __n, align_of::<vector_ArgSpec>());
    }
}

impl allocator_vector_Expression_ptr {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut vector_Expression_ptr, __n: usize) {
        __libcpp_deallocate_vector_Expression_ptr(__p, __n, align_of::<vector_Expression_ptr>());
    }
}

impl allocator_vector_Statement_ptr_ptr {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *mut vector_Statement_ptr, __n: usize) {
        __libcpp_deallocate_vector_Statement_ptr_ptr(__p, __n, align_of::<*mut vector_Statement_ptr>());
    }
}

impl allocator_vector_Statement_ptr {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut vector_Statement_ptr, __n: usize) {
        __libcpp_deallocate_vector_Statement_ptr(__p, __n, align_of::<vector_Statement_ptr>());
    }
}

impl allocator_vector_usize {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut vector_usize, __n: usize) {
        __libcpp_deallocate_vector_usize(__p, __n, align_of::<vector_usize>());
    }
}

#[inline]
pub unsafe fn op_eq_u32_u32(p1: allocator_u32, p2: allocator_u32) -> bool { true }

#[inline]
pub unsafe fn op_eq_usize_usize(p1: allocator_usize, p2: allocator_usize) -> bool { true }
