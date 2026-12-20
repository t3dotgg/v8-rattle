// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__memory/allocator_traits.h

use crate::experimental::redline::base::json_parser::JsonValue;
use crate::experimental::redline::commands::roundtrip_command::{FileResult, Harness_Run_Lambda};
use crate::experimental::redline::commands::selftest_selection::FakeComponent;
use crate::experimental::redline::copies::lib::__hash_table::{
    __hash_node_2135, __hash_node_5706, __hash_node_Statement_ptr_void_ptr, __hash_node_b13c, __hash_node_base_022f,
    __hash_node_base_04d4, __hash_node_base_7f0f, __hash_node_base_95dd, __hash_node_base_b30a, __hash_node_base_da79,
    __hash_node_bf56, __hash_node_const_Identifier_ptr_void_ptr,
};
use crate::experimental::redline::copies::lib::__memory::allocator::{
    __Cr_allocator_Slot_906d2, __Cr_allocator_Slot_d3b06, allocator_07da, allocator_2146, allocator_2a07,
    allocator_2a65, allocator_2a91, allocator_339c, allocator_437f, allocator_44b7, allocator_4725, allocator_53bf,
    allocator_5b20, allocator_62ed, allocator_66a9, allocator_6a3b, allocator_8b30, allocator_9f25, allocator_9f38,
    allocator_Accessor, allocator_AmplifyStrategyInfo, allocator_AnnexBFunction, allocator_ApiGenerator,
    allocator_ArgSpec, allocator_Binding, allocator_Binding_ptr, allocator_BuiltinFunction, allocator_BuiltinGlobal,
    allocator_BuiltinType, allocator_Candidate, allocator_CaptureTrigger, allocator_Destructor,
    allocator_DiscoveredApi, allocator_DiscoveredMember, allocator_DiscoveredSignatureEntry, allocator_Entry,
    allocator_EnumList, allocator_ExploreArg, allocator_ExploreProbe, allocator_Expression_ptr,
    allocator_FakeComponent_ptr, allocator_FileResult, allocator_FunctionState, allocator_GenContext,
    allocator_Generator_ptr, allocator_Global, allocator_Hit, allocator_HostObject, allocator_Identifier_ptr,
    allocator_JsType, allocator_JsonValue, allocator_KnownKey, allocator_Member, allocator_MemberSlot,
    allocator_Mutator_ptr, allocator_NativeFunction, allocator_NodeSpan, allocator_Node_ptr, allocator_OptionKey,
    allocator_OptionsBag, allocator_Param, allocator_ParamSpec, allocator_PendingReference, allocator_PrivateName,
    allocator_ProgramPtr, allocator_RarityState, allocator_Receiver, allocator_Reducer_ptr, allocator_Region,
    allocator_Rule, allocator_Scope, allocator_Scope_ptr, allocator_Segment, allocator_ShapesGenerator,
    allocator_Statement_ptr, allocator_SwitchCase_ptr, allocator_TargetFlagEntry, allocator_TemplateElement_ptr,
    allocator_Tunable_ptr, allocator_Variable, allocator_VariableDeclarator_ptr, allocator_ViewInfo,
    allocator_WasmSignature, allocator_WasmType, allocator_WatchRun, allocator_a261, allocator_a2b0, allocator_ab0e,
    allocator_ae49, allocator_ce58, allocator_const_Binding_ptr, allocator_const_BuiltinGlobal_ptr,
    allocator_const_Component_ptr, allocator_const_KnownKey_ptr, allocator_const_Node_ptr,
    allocator_const_PrivateName_ptr, allocator_const_Program_ptr, allocator_const_Tunable_ptr,
    allocator_const_Variable_ptr, allocator_const_ViewInfo_ptr, allocator_d109, allocator_e372, allocator_e982,
    allocator_f0e1, allocator_pair_Slot_Statement_ptr, allocator_pair_const_Node_ptr_Node_ptr,
    allocator_pair_string_JsonValue, allocator_pair_string_view_Expression_ptr, allocator_pair_string_view_bool,
    allocator_pair_string_view_i32, allocator_pair_string_view_string_view, allocator_pair_u32_f64,
    allocator_unique_ptr_Generator, allocator_unique_ptr_Mutator, allocator_unique_ptr_Reducer,
    allocator_unique_ptr_Worker, allocator_vector_ArgSpec, allocator_vector_ArgSpec_ptr,
    allocator_vector_Expression_ptr, allocator_vector_Statement_ptr, allocator_vector_Statement_ptr_ptr,
    allocator_vector_usize,
};
use crate::experimental::redline::copies::lib::__memory::construct_at::{
    __Cr___construct_at_JsType_JsType_ref_JsType_ptr_JsType_ptr_JsType_ref_42_04c10,
    __Cr___construct_at_JsType_JsType_ref_JsType_ptr_JsType_ptr_JsType_ref_42_7c132,
    __Cr___construct_at_Slot_Slot_Slot_ptr_Slot_ptr_Slot_ref_42_3c2c7,
    __Cr___construct_at_Slot_Slot_Slot_ptr_Slot_ptr_Slot_ref_42_55bea,
    __Cr___construct_at_string_i8_array_ref_string_ptr_string_ptr_i8_array_ref_42_971df,
    __Cr___construct_at_string_i8_array_ref_string_ptr_string_ptr_i8_array_ref_42_af308,
    __Cr___destroy_at_pair_const_string_Entry_pair_const_string_Entry_ptr_57_2f9e4,
    __Cr___destroy_at_pair_const_string_Entry_pair_const_string_Entry_ptr_57_358d2,
    __Cr___destroy_at_pair_const_string_Entry_pair_const_string_Entry_ptr_57_72c0a, __construct_at_0864,
    __construct_at_0913, __construct_at_0b34, __construct_at_20a5, __construct_at_2477, __construct_at_2695,
    __construct_at_2d56, __construct_at_2dac, __construct_at_2e33, __construct_at_369a, __construct_at_38dc,
    __construct_at_39cf, __construct_at_3b7b, __construct_at_432f, __construct_at_454c, __construct_at_4f03,
    __construct_at_540e, __construct_at_54e5, __construct_at_6279, __construct_at_6958, __construct_at_69cd,
    __construct_at_7057, __construct_at_7400, __construct_at_79ee, __construct_at_7baa, __construct_at_7f60,
    __construct_at_8247, __construct_at_840d, __construct_at_8af1, __construct_at_8d27, __construct_at_8e0b,
    __construct_at_9abf, __construct_at_Accessor_Accessor_Accessor_ptr, __construct_at_AnnexBFunction_4175,
    __construct_at_Binding_Binding_ptr, __construct_at_Binding_ptr_4f8a, __construct_at_Binding_ptr_d532,
    __construct_at_Binding_ptr_eece, __construct_at_BuiltinFunction_0a2c, __construct_at_BuiltinFunction_5d57,
    __construct_at_BuiltinGlobal_1a31, __construct_at_BuiltinGlobal_89ff, __construct_at_BuiltinType_171f,
    __construct_at_BuiltinType_9c4f, __construct_at_Candidate_9f7e, __construct_at_CaptureTrigger_e2c1,
    __construct_at_Destructor_0573, __construct_at_DiscoveredApi_3487, __construct_at_DiscoveredMember_442f,
    __construct_at_Entry_Entry_Entry_ptr, __construct_at_EnumList_EnumList_EnumList_ptr,
    __construct_at_ExploreArg_5367, __construct_at_ExploreArg_5cb9, __construct_at_ExploreProbe_6bef,
    __construct_at_Expression_ptr_16f1, __construct_at_Expression_ptr_8400, __construct_at_Expression_ptr_a399,
    __construct_at_FileResult_FileResult_ptr, __construct_at_FunctionState_cf84, __construct_at_GenContext_c1c1,
    __construct_at_Generator_ptr_527b, __construct_at_Generator_ptr_5bb4, __construct_at_Global_Global_Global_ptr,
    __construct_at_Hit_Hit_Hit_ptr, __construct_at_HostObject_ac79, __construct_at_Identifier_ptr_7983,
    __construct_at_Identifier_ptr_f494, __construct_at_JsType_JsType_JsType_ptr,
    __construct_at_JsonValue_JsonValue_ptr, __construct_at_JsonValue_f16f, __construct_at_JsonValue_fc48,
    __construct_at_KnownKey_84fc, __construct_at_MemberSlot_0fd8, __construct_at_MemberSlot_2452,
    __construct_at_Member_Member_ref_Member_ptr, __construct_at_Mutator_ptr_97a9, __construct_at_Mutator_ptr_d7ae,
    __construct_at_NodeSpan_NodeSpan_NodeSpan_ptr, __construct_at_Node_ptr_049d, __construct_at_Node_ptr_052c,
    __construct_at_Node_ptr_Node_ptr_Node_ptr_ptr, __construct_at_Node_ptr_e553, __construct_at_OptionsBag_f682,
    __construct_at_Param_Param_Param_ptr, __construct_at_PendingReference_5da1, __construct_at_PrivateName_cc2e,
    __construct_at_ProgramPtr_6e25, __construct_at_RarityState_eea5, __construct_at_Receiver_Receiver_Receiver_ptr,
    __construct_at_Reducer_ptr_a0d6, __construct_at_Reducer_ptr_b17e, __construct_at_Region_Region_Region_ptr,
    __construct_at_Rule_Rule_Rule_ptr, __construct_at_Rule_Rule_ref_Rule_ptr, __construct_at_Scope_Scope_ptr,
    __construct_at_Scope_ptr_80e4, __construct_at_Scope_ptr_881a, __construct_at_Scope_ptr_c0fa,
    __construct_at_Segment_Segment_ref_Segment_ptr, __construct_at_Statement_ptr_922a,
    __construct_at_Statement_ptr_96e9, __construct_at_Statement_ptr_Statement_ptr_ptr,
    __construct_at_Statement_ptr_b99e, __construct_at_SwitchCase_ptr_025e, __construct_at_SwitchCase_ptr_1566,
    __construct_at_TargetFlagEntry_47e3, __construct_at_Tunable_ptr_9db3,
    __construct_at_Variable_Variable_Variable_ptr, __construct_at_Variable_cfc7, __construct_at_ViewInfo_4e93,
    __construct_at_WasmSignature_0940, __construct_at_WasmSignature_35e7, __construct_at_WasmType_3b37,
    __construct_at_WasmType_WasmType_WasmType_ptr, __construct_at_WasmType_d263,
    __construct_at_WatchRun_WatchRun_WatchRun_ptr, __construct_at_a1b7, __construct_at_a26b, __construct_at_a593,
    __construct_at_a877, __construct_at_ab29, __construct_at_ac54, __construct_at_aecf, __construct_at_b506,
    __construct_at_b5d2, __construct_at_b7de, __construct_at_ba0d, __construct_at_bb58, __construct_at_bdf2,
    __construct_at_bdf5, __construct_at_c16e, __construct_at_c262, __construct_at_c503, __construct_at_c626,
    __construct_at_c6eb, __construct_at_c6f6, __construct_at_cc90, __construct_at_const_Node_ptr_b77c,
    __construct_at_d1d1, __construct_at_d2d2, __construct_at_d387, __construct_at_d649, __construct_at_d65b,
    __construct_at_d6b9, __construct_at_d947, __construct_at_d95c, __construct_at_daed, __construct_at_db26,
    __construct_at_db64, __construct_at_e0b5, __construct_at_e3a8, __construct_at_e4a4, __construct_at_e4e5,
    __construct_at_e636, __construct_at_ef31, __construct_at_f358, __construct_at_fdd7,
    __construct_at_pair_string_f64_729c, __construct_at_pair_string_f64_aaac, __construct_at_pair_string_f64_dae5,
    __construct_at_pair_u32_f64_36c8, __construct_at_pair_u32_f64_u32_583d, __construct_at_string_8fab,
    __construct_at_string_i8_ptr_ref_string_ptr, __construct_at_string_ptr_4ae2, __construct_at_string_ptr_97a1,
    __construct_at_string_string_view_string_ptr, __construct_at_string_view_fecf,
    __construct_at_thread_Lambda_thread_ptr, __construct_at_thread_thread_thread_ptr,
    __construct_at_vector_ArgSpec_e8c9, __construct_at_vector_usize_d04b, __destroy_at_AmplifyStrategyInfo,
    __destroy_at_Binding, __destroy_at_BuiltinGlobal, __destroy_at_BuiltinType, __destroy_at_DiscoveredApi,
    __destroy_at_EnumList, __destroy_at_ExploreArg, __destroy_at_ExploreProbe, __destroy_at_FileResult,
    __destroy_at_GenContext, __destroy_at_Hit, __destroy_at_JsonValue, __destroy_at_OptionsBag,
    __destroy_at_ProgramPtr, __destroy_at_RarityState, __destroy_at_Rule, __destroy_at_Scope,
    __destroy_at_TargetFlagEntry, __destroy_at_WasmSignature, __destroy_at_a3ec, __destroy_at_bec9, __destroy_at_c91a,
    __destroy_at_d753, __destroy_at_pair_const_string_Action, __destroy_at_pair_const_string_vector_Hit,
    __destroy_at_pair_const_u32_vector_usize, __destroy_at_pair_const_usize_SignatureInfo,
    __destroy_at_pair_string_JsonValue, __destroy_at_unique_ptr_Generator, __destroy_at_unique_ptr_Mutator,
    __destroy_at_unique_ptr_Reducer, __destroy_at_unique_ptr_Worker, __destroy_at_vector_ArgSpec,
    __destroy_at_vector_Expression_ptr, __destroy_at_vector_Statement_ptr, __destroy_at_vector_usize,
};
use crate::experimental::redline::copies::lib::__memory::shared_ptr::{ProgramPtr, __shared_ptr_emplace_RarityState_a663};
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
    ArgSpec, BuiltinFunction, BuiltinGlobal, BuiltinType, DiscoveredApi, DiscoveredMember, EnumList,
    Environment_DiscoveredSignatureEntry, NativeFunction, OptionKey, OptionsBag,
};
use crate::experimental::redline::core_::program::Program;
use crate::experimental::redline::core_::selection::{
    ParamSpec, SelectorRegistry_Generator_Entry, SelectorRegistry_Mutator_Entry, SelectorRegistry_const_Program_Entry,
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
use crate::lib::__memory::allocator::{
    allocator_3c13, allocator___tree_node_string_void_ptr, allocator_pair_string_string, allocator_string,
    allocator_string_ptr,
};
use crate::lib::__memory::allocator_traits::{
    allocator_traits_5304, allocator_traits_allocator_pair_string_string, allocator_traits_allocator_string,
    allocator_traits_allocator_string_ptr, allocator_traits_eb5f,
};
use crate::lib::__thread::thread::thread;
use crate::lib::__utility::pair::{pair_const_string_string, pair_string_string};
use crate::lib::__utility::piecewise_construct::piecewise_construct_t;
use crate::lib::__vector::vector::vector_usize;
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::lib::tuple::{__Cr_tuple_string_ref_3e9f0, __Cr_tuple_string_ref_7c4f5, tuple, tuple_usize_ref};
use crate::src::copies::lib::__hash_table::{__hash_node_425e, __hash_node_base_8948};
use crate::src::copies::lib::__memory::allocator::{
    allocator___tree_node_u32_void_ptr, allocator_be7e, allocator_pair_string_f64, allocator_pair_u32_u32,
    allocator_string_view, allocator_thread, allocator_u32,
};
use crate::src::copies::lib::__memory::allocator_traits::{
    allocator_traits_11bf, allocator_traits_allocator_pair_string_f64, allocator_traits_allocator_pair_u32_u32,
    allocator_traits_allocator_string_view, allocator_traits_allocator_thread, allocator_traits_allocator_u32,
    allocator_traits_f64e,
};
use crate::src::copies::lib::__memory::construct_at::{
    __Cr___construct_at_u32_u32_ref_u32_ptr_u32_ptr_u32_ref_42_cb0cb, __construct_at_9324,
    __construct_at_pair_u32_u32_u32_7310, __construct_at_string_view_2f9a, __destroy_at_pair_const_usize_vector_usize,
};
use crate::src::copies::lib::__utility::pair::{
    pair_const_u32_i32, pair_const_u32_u32, pair_const_usize_vector_usize, pair_string_f64,
    pair_string_view_string_view, pair_u32_u32,
};
use crate::src::copies::lib::tuple::{__Cr_tuple_u32_ref_08377, __Cr_tuple_usize_ref_70780, tuple_string_view_ref};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_Accessor {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_Candidate {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_Receiver {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_const_ViewInfo_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_58e9 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_const_Component_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_const_KnownKey_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_const_PrivateName_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_const_Program_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_const_Tunable_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_const_Variable_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_const_Binding_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_const_Node_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_traits_allocator_Slot_6f8a1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_FakeComponent_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_FileResult {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_Hit {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_HostObject {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_Param {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_Entry {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_RarityState {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_Rule {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_ViewInfo {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_Global {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_AmplifyStrategyInfo {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_ApiGenerator {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_ArgSpec {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_MemberSlot {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_traits_allocator_Slot_7cb2d {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_BuiltinFunction {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_BuiltinGlobal {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_BuiltinType {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_CaptureTrigger {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_Member {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_Region {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_WatchRun {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_DiscoveredApi {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_DiscoveredMember {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_EnumList {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_772d {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_ExploreArg {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_ExploreProbe {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_TargetFlagEntry {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_GenContext {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_Generator_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_JsType {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_JsonValue {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_KnownKey {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_Mutator_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_NativeFunction {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_OptionKey {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_OptionsBag {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_ParamSpec {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_PrivateName {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_Reducer_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_ShapesGenerator {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_Tunable_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_Variable {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_WasmSignature {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_WasmType {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_Destructor {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_Segment {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_Binding_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_Binding {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_Expression_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_Identifier_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_Node_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_NodeSpan {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_FunctionState {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_Scope_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_Scope {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_AnnexBFunction {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_PendingReference {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_Statement_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_SwitchCase_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_TemplateElement_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_VariableDeclarator_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_5bd5 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_1b6b {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_5da0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_d695 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_5772 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_4ca0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_4836 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_ebc2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_9c10 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_66f4 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_0642 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_d059 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_74c2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_6470 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_ca09 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_e724 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_d823 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_6a76 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_df7d {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_20be {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_f528 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_6ed0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_6708 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_48cb {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_1e53 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_ac9c {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_573f {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_d7cb {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_pair_string_JsonValue {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_pair_string_view_bool {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_pair_string_view_i32 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_a587 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_d00c {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_pair_u32_f64 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_ProgramPtr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_unique_ptr_Generator {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_unique_ptr_Mutator {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_unique_ptr_Reducer {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_unique_ptr_Worker {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_vector_ArgSpec_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_vector_ArgSpec {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_vector_Expression_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_e592 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_vector_Statement_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_vector_usize {
    pub _empty: u8,
}

impl allocator_traits_allocator_Binding {
    #[inline]
    pub unsafe fn allocate(__a: *mut allocator_Binding, __n: usize) -> *mut Binding {
        allocator_Binding::allocate(__a, __n)
    }
}

impl allocator_traits_allocator_Scope {
    #[inline]
    pub unsafe fn allocate(__a: *mut allocator_Scope, __n: usize) -> *mut Scope { allocator_Scope::allocate(__a, __n) }
}

impl allocator_traits_5bd5 {
    #[inline]
    pub unsafe fn allocate(__a: *mut allocator_2a07, __n: usize) -> *mut __hash_node_const_Identifier_ptr_void_ptr {
        allocator_2a07::allocate(__a, __n)
    }
}

impl allocator_traits_1b6b {
    #[inline]
    pub unsafe fn allocate(__a: *mut allocator_a2b0, __n: usize) -> *mut __hash_node_Statement_ptr_void_ptr {
        allocator_a2b0::allocate(__a, __n)
    }
}

impl allocator_traits_5da0 {
    #[inline]
    pub unsafe fn allocate(__a: *mut allocator_e982, __n: usize) -> *mut __hash_node_2135 {
        allocator_e982::allocate(__a, __n)
    }
}

impl allocator_traits_d695 {
    #[inline]
    pub unsafe fn allocate(__a: *mut allocator_5b20, __n: usize) -> *mut __hash_node_bf56 {
        allocator_5b20::allocate(__a, __n)
    }
}

impl allocator_traits_5772 {
    #[inline]
    pub unsafe fn allocate(__a: *mut allocator_a261, __n: usize) -> *mut __hash_node_425e {
        allocator_a261::allocate(__a, __n)
    }
}

impl allocator_traits_4ca0 {
    #[inline]
    pub unsafe fn allocate(__a: *mut allocator_62ed, __n: usize) -> *mut __hash_node_b13c {
        allocator_62ed::allocate(__a, __n)
    }
}

impl allocator_traits_4836 {
    #[inline]
    pub unsafe fn allocate(__a: *mut allocator_2a91, __n: usize) -> *mut __hash_node_5706 {
        allocator_2a91::allocate(__a, __n)
    }
}

impl allocator_traits_ebc2 {
    #[inline]
    pub unsafe fn allocate(__a: *mut allocator_339c, __n: usize) -> *mut *mut __hash_node_base_022f {
        allocator_339c::allocate(__a, __n)
    }
}

impl allocator_traits_9c10 {
    #[inline]
    pub unsafe fn allocate(__a: *mut allocator_ce58, __n: usize) -> *mut *mut __hash_node_base_04d4 {
        allocator_ce58::allocate(__a, __n)
    }
}

impl allocator_traits_66f4 {
    #[inline]
    pub unsafe fn allocate(__a: *mut allocator_9f25, __n: usize) -> *mut *mut __hash_node_base_7f0f {
        allocator_9f25::allocate(__a, __n)
    }
}

impl allocator_traits_0642 {
    #[inline]
    pub unsafe fn allocate(__a: *mut allocator_437f, __n: usize) -> *mut *mut __hash_node_base_95dd {
        allocator_437f::allocate(__a, __n)
    }
}

impl allocator_traits_d059 {
    #[inline]
    pub unsafe fn allocate(__a: *mut allocator_53bf, __n: usize) -> *mut *mut __hash_node_base_8948 {
        allocator_53bf::allocate(__a, __n)
    }
}

impl allocator_traits_74c2 {
    #[inline]
    pub unsafe fn allocate(__a: *mut allocator_9f38, __n: usize) -> *mut *mut __hash_node_base_da79 {
        allocator_9f38::allocate(__a, __n)
    }
}

impl allocator_traits_6470 {
    #[inline]
    pub unsafe fn allocate(__a: *mut allocator_d109, __n: usize) -> *mut *mut __hash_node_base_b30a {
        allocator_d109::allocate(__a, __n)
    }
}

impl allocator_traits_ca09 {
    #[inline]
    pub unsafe fn allocate(__a: *mut allocator_44b7, __n: usize) -> *mut __shared_ptr_emplace_RarityState_a663 {
        allocator_44b7::allocate(__a, __n)
    }
}

impl allocator_traits_e724 {
    #[inline]
    pub unsafe fn allocate(__a: *mut allocator_4725, __n: usize) -> *mut __tree_node_3dba {
        allocator_4725::allocate(__a, __n)
    }
}

impl allocator_traits_d823 {
    #[inline]
    pub unsafe fn allocate(__a: *mut allocator_6a3b, __n: usize) -> *mut __tree_node_a8e6 {
        allocator_6a3b::allocate(__a, __n)
    }
}

impl allocator_traits_6a76 {
    #[inline]
    pub unsafe fn allocate(__a: *mut allocator_2a65, __n: usize) -> *mut __tree_node_39d4 {
        allocator_2a65::allocate(__a, __n)
    }
}

impl allocator_traits_df7d {
    #[inline]
    pub unsafe fn allocate(__a: *mut allocator_2146, __n: usize) -> *mut __tree_node_baff {
        allocator_2146::allocate(__a, __n)
    }
}

impl allocator_traits_20be {
    #[inline]
    pub unsafe fn allocate(__a: *mut allocator_e372, __n: usize) -> *mut __tree_node_2050 {
        allocator_e372::allocate(__a, __n)
    }
}

impl allocator_traits_f528 {
    #[inline]
    pub unsafe fn allocate(__a: *mut allocator_ae49, __n: usize) -> *mut __tree_node_f73e {
        allocator_ae49::allocate(__a, __n)
    }
}

impl allocator_traits_6ed0 {
    #[inline]
    pub unsafe fn allocate(__a: *mut allocator_07da, __n: usize) -> *mut __tree_node_87f1 {
        allocator_07da::allocate(__a, __n)
    }
}

impl allocator_traits_6708 {
    #[inline]
    pub unsafe fn allocate(__a: *mut allocator_66a9, __n: usize) -> *mut __tree_node_2f8d {
        allocator_66a9::allocate(__a, __n)
    }
}

impl allocator_traits_allocator_string {
    #[inline]
    pub unsafe fn __Cr_allocate_allocator_string_ref_usize_fde8b(
        __a: *mut allocator_string,
        __n: usize,
    ) -> *mut string {
        allocator_string::__Cr_allocate_usize_b2246(__a, __n)
    }
}

impl allocator_traits_allocator_vector_ArgSpec {
    #[inline]
    pub unsafe fn allocate(__a: *mut allocator_vector_ArgSpec, __n: usize) -> *mut vector_ArgSpec {
        allocator_vector_ArgSpec::allocate(__a, __n)
    }
}

impl allocator_traits_allocator_Accessor {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_Accessor, __p: *mut GenReturnOverride_Accessor, __n: usize) {
        allocator_Accessor::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_Candidate {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_Candidate, __p: *mut CodeGen_BooleanMethodCall_Candidate, __n: usize) {
        allocator_Candidate::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_Receiver {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_Receiver, __p: *mut GenReturnOverride_Receiver, __n: usize) {
        allocator_Receiver::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_const_ViewInfo_ptr {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_const_ViewInfo_ptr, __p: *mut *const ViewInfo, __n: usize) {
        allocator_const_ViewInfo_ptr::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_58e9 {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_const_BuiltinGlobal_ptr, __p: *mut *const BuiltinGlobal, __n: usize) {
        allocator_const_BuiltinGlobal_ptr::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_const_Component_ptr {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_const_Component_ptr, __p: *mut *const Component, __n: usize) {
        allocator_const_Component_ptr::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_const_KnownKey_ptr {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_const_KnownKey_ptr, __p: *mut *const KnownKey, __n: usize) {
        allocator_const_KnownKey_ptr::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_const_PrivateName_ptr {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_const_PrivateName_ptr, __p: *mut *const PrivateName, __n: usize) {
        allocator_const_PrivateName_ptr::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_const_Program_ptr {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_const_Program_ptr, __p: *mut *const Program, __n: usize) {
        allocator_const_Program_ptr::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_const_Tunable_ptr {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_const_Tunable_ptr, __p: *mut *const Tunable, __n: usize) {
        allocator_const_Tunable_ptr::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_const_Variable_ptr {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_const_Variable_ptr, __p: *mut *const Variable, __n: usize) {
        allocator_const_Variable_ptr::deallocate(__a, __p, __n);
    }
}

impl __Cr_allocator_traits_allocator_Slot_6f8a1 {
    #[inline]
    pub unsafe fn deallocate(__a: *mut __Cr_allocator_Slot_906d2, __p: *mut ExpressionSimplifier_Slot, __n: usize) {
        __Cr_allocator_Slot_906d2::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_FakeComponent_ptr {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_FakeComponent_ptr, __p: *mut *mut FakeComponent, __n: usize) {
        allocator_FakeComponent_ptr::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_FileResult {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_FileResult, __p: *mut FileResult, __n: usize) {
        allocator_FileResult::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_Hit {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_Hit, __p: *mut Hit, __n: usize) {
        allocator_Hit::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_HostObject {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_HostObject, __p: *mut HostObject, __n: usize) {
        allocator_HostObject::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_Param {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_Param, __p: *mut Param, __n: usize) {
        allocator_Param::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_Entry {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_Entry, __p: *mut RarityState_Entry, __n: usize) {
        allocator_Entry::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_Rule {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_Rule, __p: *mut Rule, __n: usize) {
        allocator_Rule::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_ViewInfo {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_ViewInfo, __p: *mut ViewInfo, __n: usize) {
        allocator_ViewInfo::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_Global {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_Global, __p: *mut WasmBuilder_Global, __n: usize) {
        allocator_Global::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_AmplifyStrategyInfo {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_AmplifyStrategyInfo, __p: *mut AmplifyStrategyInfo, __n: usize) {
        allocator_AmplifyStrategyInfo::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_ApiGenerator {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_ApiGenerator, __p: *mut ApiGenerator, __n: usize) {
        allocator_ApiGenerator::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_ArgSpec {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_ArgSpec, __p: *mut ArgSpec, __n: usize) {
        allocator_ArgSpec::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_MemberSlot {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_MemberSlot, __p: *mut Builder_MemberSlot, __n: usize) {
        allocator_MemberSlot::deallocate(__a, __p, __n);
    }
}

impl __Cr_allocator_traits_allocator_Slot_7cb2d {
    #[inline]
    pub unsafe fn deallocate(__a: *mut __Cr_allocator_Slot_d3b06, __p: *mut Builder_Slot, __n: usize) {
        __Cr_allocator_Slot_d3b06::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_BuiltinFunction {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_BuiltinFunction, __p: *mut BuiltinFunction, __n: usize) {
        allocator_BuiltinFunction::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_BuiltinGlobal {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_BuiltinGlobal, __p: *mut BuiltinGlobal, __n: usize) {
        allocator_BuiltinGlobal::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_BuiltinType {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_BuiltinType, __p: *mut BuiltinType, __n: usize) {
        allocator_BuiltinType::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_CaptureTrigger {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_CaptureTrigger, __p: *mut CaptureTrigger, __n: usize) {
        allocator_CaptureTrigger::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_Member {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_Member, __p: *mut ClassMemberPlan_Member, __n: usize) {
        allocator_Member::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_Region {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_Region, __p: *mut CoverageMap_Region, __n: usize) {
        allocator_Region::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_WatchRun {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_WatchRun, __p: *mut CoverageMap_WatchRun, __n: usize) {
        allocator_WatchRun::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_DiscoveredApi {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_DiscoveredApi, __p: *mut DiscoveredApi, __n: usize) {
        allocator_DiscoveredApi::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_DiscoveredMember {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_DiscoveredMember, __p: *mut DiscoveredMember, __n: usize) {
        allocator_DiscoveredMember::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_EnumList {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_EnumList, __p: *mut EnumList, __n: usize) {
        allocator_EnumList::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_772d {
    #[inline]
    pub unsafe fn deallocate(
        __a: *mut allocator_DiscoveredSignatureEntry,
        __p: *mut Environment_DiscoveredSignatureEntry,
        __n: usize,
    ) {
        allocator_DiscoveredSignatureEntry::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_ExploreArg {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_ExploreArg, __p: *mut ExploreArg, __n: usize) {
        allocator_ExploreArg::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_ExploreProbe {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_ExploreProbe, __p: *mut ExploreProbe, __n: usize) {
        allocator_ExploreProbe::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_TargetFlagEntry {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_TargetFlagEntry, __p: *mut Fuzzer_TargetFlagEntry, __n: usize) {
        allocator_TargetFlagEntry::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_GenContext {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_GenContext, __p: *mut GenContext, __n: usize) {
        allocator_GenContext::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_Generator_ptr {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_Generator_ptr, __p: *mut *mut Generator, __n: usize) {
        allocator_Generator_ptr::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_JsType {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_JsType, __p: *mut JsType, __n: usize) {
        allocator_JsType::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_JsonValue {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_JsonValue, __p: *mut JsonValue, __n: usize) {
        allocator_JsonValue::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_KnownKey {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_KnownKey, __p: *mut KnownKey, __n: usize) {
        allocator_KnownKey::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_Mutator_ptr {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_Mutator_ptr, __p: *mut *mut Mutator, __n: usize) {
        allocator_Mutator_ptr::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_NativeFunction {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_NativeFunction, __p: *mut NativeFunction, __n: usize) {
        allocator_NativeFunction::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_OptionKey {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_OptionKey, __p: *mut OptionKey, __n: usize) {
        allocator_OptionKey::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_OptionsBag {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_OptionsBag, __p: *mut OptionsBag, __n: usize) {
        allocator_OptionsBag::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_ParamSpec {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_ParamSpec, __p: *mut ParamSpec, __n: usize) {
        allocator_ParamSpec::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_PrivateName {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_PrivateName, __p: *mut PrivateName, __n: usize) {
        allocator_PrivateName::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_Reducer_ptr {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_Reducer_ptr, __p: *mut *mut Reducer, __n: usize) {
        allocator_Reducer_ptr::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_ShapesGenerator {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_ShapesGenerator, __p: *mut ShapesGenerator, __n: usize) {
        allocator_ShapesGenerator::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_Tunable_ptr {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_Tunable_ptr, __p: *mut *mut Tunable, __n: usize) {
        allocator_Tunable_ptr::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_Variable {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_Variable, __p: *mut Variable, __n: usize) {
        allocator_Variable::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_WasmSignature {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_WasmSignature, __p: *mut WasmSignature, __n: usize) {
        allocator_WasmSignature::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_WasmType {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_WasmType, __p: *mut WasmType, __n: usize) {
        allocator_WasmType::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_Destructor {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_Destructor, __p: *mut Arena_Destructor, __n: usize) {
        allocator_Destructor::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_Segment {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_Segment, __p: *mut Arena_Segment, __n: usize) {
        allocator_Segment::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_Binding_ptr {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_Binding_ptr, __p: *mut *mut Binding, __n: usize) {
        allocator_Binding_ptr::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_Binding {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_Binding, __p: *mut Binding, __n: usize) {
        allocator_Binding::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_Expression_ptr {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_Expression_ptr, __p: *mut *mut Expression, __n: usize) {
        allocator_Expression_ptr::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_Identifier_ptr {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_Identifier_ptr, __p: *mut *mut Identifier, __n: usize) {
        allocator_Identifier_ptr::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_Node_ptr {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_Node_ptr, __p: *mut *mut Node, __n: usize) {
        allocator_Node_ptr::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_NodeSpan {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_NodeSpan, __p: *mut NodeSpan, __n: usize) {
        allocator_NodeSpan::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_FunctionState {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_FunctionState, __p: *mut Parser_FunctionState, __n: usize) {
        allocator_FunctionState::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_Scope_ptr {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_Scope_ptr, __p: *mut *mut Scope, __n: usize) {
        allocator_Scope_ptr::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_Scope {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_Scope, __p: *mut Scope, __n: usize) {
        allocator_Scope::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_AnnexBFunction {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_AnnexBFunction, __p: *mut ScopeBuilder_AnnexBFunction, __n: usize) {
        allocator_AnnexBFunction::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_PendingReference {
    #[inline]
    pub unsafe fn deallocate(
        __a: *mut allocator_PendingReference,
        __p: *mut ScopeBuilder_PendingReference,
        __n: usize,
    ) {
        allocator_PendingReference::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_Statement_ptr {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_Statement_ptr, __p: *mut *mut Statement, __n: usize) {
        allocator_Statement_ptr::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_SwitchCase_ptr {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_SwitchCase_ptr, __p: *mut *mut SwitchCase, __n: usize) {
        allocator_SwitchCase_ptr::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_TemplateElement_ptr {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_TemplateElement_ptr, __p: *mut *mut TemplateElement, __n: usize) {
        allocator_TemplateElement_ptr::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_VariableDeclarator_ptr {
    #[inline]
    pub unsafe fn deallocate(
        __a: *mut allocator_VariableDeclarator_ptr,
        __p: *mut *mut VariableDeclarator,
        __n: usize,
    ) {
        allocator_VariableDeclarator_ptr::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_5bd5 {
    #[inline]
    pub unsafe fn deallocate(
        __a: *mut allocator_2a07,
        __p: *mut __hash_node_const_Identifier_ptr_void_ptr,
        __n: usize,
    ) {
        allocator_2a07::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_1b6b {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_a2b0, __p: *mut __hash_node_Statement_ptr_void_ptr, __n: usize) {
        allocator_a2b0::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_5da0 {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_e982, __p: *mut __hash_node_2135, __n: usize) {
        allocator_e982::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_d695 {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_5b20, __p: *mut __hash_node_bf56, __n: usize) {
        allocator_5b20::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_5772 {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_a261, __p: *mut __hash_node_425e, __n: usize) {
        allocator_a261::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_4ca0 {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_62ed, __p: *mut __hash_node_b13c, __n: usize) {
        allocator_62ed::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_4836 {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_2a91, __p: *mut __hash_node_5706, __n: usize) {
        allocator_2a91::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_ebc2 {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_339c, __p: *mut *mut __hash_node_base_022f, __n: usize) {
        allocator_339c::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_9c10 {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_ce58, __p: *mut *mut __hash_node_base_04d4, __n: usize) {
        allocator_ce58::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_66f4 {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_9f25, __p: *mut *mut __hash_node_base_7f0f, __n: usize) {
        allocator_9f25::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_0642 {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_437f, __p: *mut *mut __hash_node_base_95dd, __n: usize) {
        allocator_437f::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_d059 {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_53bf, __p: *mut *mut __hash_node_base_8948, __n: usize) {
        allocator_53bf::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_74c2 {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_9f38, __p: *mut *mut __hash_node_base_da79, __n: usize) {
        allocator_9f38::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_6470 {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_d109, __p: *mut *mut __hash_node_base_b30a, __n: usize) {
        allocator_d109::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_ca09 {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_44b7, __p: *mut __shared_ptr_emplace_RarityState_a663, __n: usize) {
        allocator_44b7::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_e724 {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_4725, __p: *mut __tree_node_3dba, __n: usize) {
        allocator_4725::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_d823 {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_6a3b, __p: *mut __tree_node_a8e6, __n: usize) {
        allocator_6a3b::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_6a76 {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_2a65, __p: *mut __tree_node_39d4, __n: usize) {
        allocator_2a65::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_df7d {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_2146, __p: *mut __tree_node_baff, __n: usize) {
        allocator_2146::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_20be {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_e372, __p: *mut __tree_node_2050, __n: usize) {
        allocator_e372::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_f528 {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_ae49, __p: *mut __tree_node_f73e, __n: usize) {
        allocator_ae49::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_6ed0 {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_07da, __p: *mut __tree_node_87f1, __n: usize) {
        allocator_07da::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_6708 {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_66a9, __p: *mut __tree_node_2f8d, __n: usize) {
        allocator_66a9::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_48cb {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_ab0e, __p: *mut pair_d135, __n: usize) {
        allocator_ab0e::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_573f {
    #[inline]
    pub unsafe fn deallocate(
        __a: *mut allocator_pair_Slot_Statement_ptr,
        __p: *mut pair_Slot_Statement_ptr,
        __n: usize,
    ) {
        allocator_pair_Slot_Statement_ptr::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_pair_string_JsonValue {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_pair_string_JsonValue, __p: *mut pair_string_JsonValue, __n: usize) {
        allocator_pair_string_JsonValue::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_pair_string_view_bool {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_pair_string_view_bool, __p: *mut pair_string_view_bool, __n: usize) {
        allocator_pair_string_view_bool::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_pair_string_view_i32 {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_pair_string_view_i32, __p: *mut pair_string_view_i32, __n: usize) {
        allocator_pair_string_view_i32::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_a587 {
    #[inline]
    pub unsafe fn deallocate(
        __a: *mut allocator_pair_string_view_Expression_ptr,
        __p: *mut pair_string_view_Expression_ptr,
        __n: usize,
    ) {
        allocator_pair_string_view_Expression_ptr::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_d00c {
    #[inline]
    pub unsafe fn deallocate(
        __a: *mut allocator_pair_string_view_string_view,
        __p: *mut pair_string_view_string_view,
        __n: usize,
    ) {
        allocator_pair_string_view_string_view::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_pair_u32_f64 {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_pair_u32_f64, __p: *mut pair_u32_f64, __n: usize) {
        allocator_pair_u32_f64::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_ProgramPtr {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_ProgramPtr, __p: *mut ProgramPtr, __n: usize) {
        allocator_ProgramPtr::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_string_ptr {
    #[inline]
    pub unsafe fn __Cr_deallocate_allocator_string_ptr_ref_string_ptr_ptr_usize_243fb(
        __a: *mut allocator_string_ptr,
        __p: *mut *mut string,
        __n: usize,
    ) {
        allocator_string_ptr::__Cr_deallocate_string_ptr_ptr_usize_dbffa(__a, __p, __n);
    }
}

impl allocator_traits_allocator_unique_ptr_Generator {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_unique_ptr_Generator, __p: *mut unique_ptr_Generator, __n: usize) {
        allocator_unique_ptr_Generator::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_unique_ptr_Mutator {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_unique_ptr_Mutator, __p: *mut unique_ptr_Mutator, __n: usize) {
        allocator_unique_ptr_Mutator::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_unique_ptr_Reducer {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_unique_ptr_Reducer, __p: *mut unique_ptr_Reducer, __n: usize) {
        allocator_unique_ptr_Reducer::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_unique_ptr_Worker {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_unique_ptr_Worker, __p: *mut unique_ptr_Worker, __n: usize) {
        allocator_unique_ptr_Worker::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_vector_ArgSpec_ptr {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_vector_ArgSpec_ptr, __p: *mut *mut vector_ArgSpec, __n: usize) {
        allocator_vector_ArgSpec_ptr::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_vector_ArgSpec {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_vector_ArgSpec, __p: *mut vector_ArgSpec, __n: usize) {
        allocator_vector_ArgSpec::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_vector_Expression_ptr {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_vector_Expression_ptr, __p: *mut vector_Expression_ptr, __n: usize) {
        allocator_vector_Expression_ptr::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_e592 {
    #[inline]
    pub unsafe fn deallocate(
        __a: *mut allocator_vector_Statement_ptr_ptr,
        __p: *mut *mut vector_Statement_ptr,
        __n: usize,
    ) {
        allocator_vector_Statement_ptr_ptr::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_vector_Statement_ptr {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_vector_Statement_ptr, __p: *mut vector_Statement_ptr, __n: usize) {
        allocator_vector_Statement_ptr::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_vector_usize {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_vector_usize, __p: *mut vector_usize, __n: usize) {
        allocator_vector_usize::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_Accessor {
    #[inline]
    pub unsafe fn construct_Accessor_Accessor_0(
        p1: allocator_Accessor,
        __p: *mut GenReturnOverride_Accessor,
        __args: *mut GenReturnOverride_Accessor,
    ) {
        __construct_at_Accessor_Accessor_Accessor_ptr(__p, __args);
    }
}

impl allocator_traits_allocator_Candidate {
    #[inline]
    pub unsafe fn construct_Candidate_Candidate_0(
        p1: allocator_Candidate,
        __p: *mut CodeGen_BooleanMethodCall_Candidate,
        __args: *mut CodeGen_BooleanMethodCall_Candidate,
    ) {
        __construct_at_Candidate_9f7e(__p, __args);
    }
}

impl allocator_traits_allocator_Receiver {
    #[inline]
    pub unsafe fn construct_Receiver_Receiver_0(
        p1: allocator_Receiver,
        __p: *mut GenReturnOverride_Receiver,
        __args: GenReturnOverride_Receiver,
    ) {
        __construct_at_Receiver_Receiver_Receiver_ptr(__p, __args);
    }
}

impl allocator_traits_allocator_const_ViewInfo_ptr {
    #[inline]
    pub unsafe fn construct_7747(p1: allocator_const_ViewInfo_ptr, __p: *mut *const ViewInfo, __args: *const ViewInfo) {
        __construct_at_db26(__p, __args);
    }
}

impl allocator_traits_58e9 {
    #[inline]
    pub unsafe fn construct_dfd2(
        p1: allocator_const_BuiltinGlobal_ptr,
        __p: *mut *const BuiltinGlobal,
        __args: *const BuiltinGlobal,
    ) {
        __construct_at_3b7b(__p, __args);
    }
}

impl allocator_traits_allocator_const_Component_ptr {
    #[inline]
    pub unsafe fn construct_82c7(
        p1: allocator_const_Component_ptr,
        __p: *mut *const Component,
        __args: *const Component,
    ) {
        __construct_at_d2d2(__p, __args);
    }
}

impl allocator_traits_allocator_const_KnownKey_ptr {
    #[inline]
    pub unsafe fn construct_3a54(p1: allocator_const_KnownKey_ptr, __p: *mut *const KnownKey, __args: *const KnownKey) {
        __construct_at_aecf(__p, __args);
    }
}

impl allocator_traits_allocator_const_PrivateName_ptr {
    #[inline]
    pub unsafe fn construct_a1e9(
        p1: allocator_const_PrivateName_ptr,
        __p: *mut *const PrivateName,
        __args: *const PrivateName,
    ) {
        __construct_at_8e0b(__p, __args);
    }
}

impl allocator_traits_allocator_const_Program_ptr {
    #[inline]
    pub unsafe fn construct_9f2e(p1: allocator_const_Program_ptr, __p: *mut *const Program, __args: *const Program) {
        __construct_at_39cf(__p, __args);
    }
}

impl allocator_traits_allocator_const_Tunable_ptr {
    #[inline]
    pub unsafe fn construct_9469(p1: allocator_const_Tunable_ptr, __p: *mut *const Tunable, __args: *mut Tunable) {
        __construct_at_54e5(__p, __args);
    }
}

impl allocator_traits_allocator_const_Variable_ptr {
    #[inline]
    pub unsafe fn construct_b56f(p1: allocator_const_Variable_ptr, __p: *mut *const Variable, __args: *const Variable) {
        __construct_at_6958(__p, __args);
    }
}

impl allocator_traits_allocator_const_Binding_ptr {
    #[inline]
    pub unsafe fn construct_6304(p1: allocator_const_Binding_ptr, __p: *mut *const Binding, __args: *mut Binding) {
        __construct_at_7400(__p, __args);
    }
}

impl allocator_traits_allocator_const_Node_ptr {
    #[inline]
    pub unsafe fn construct_const_Node_ptr_Node_ptr_ref_0(
        p1: allocator_const_Node_ptr,
        __p: *mut *const Node,
        __args: *mut Node,
    ) {
        __construct_at_const_Node_ptr_b77c(__p, __args);
    }
}

impl __Cr_allocator_traits_allocator_Slot_6f8a1 {
    #[inline]
    pub unsafe fn construct_Slot_Slot_0(
        p1: __Cr_allocator_Slot_906d2,
        __p: *mut ExpressionSimplifier_Slot,
        __args: ExpressionSimplifier_Slot,
    ) {
        __Cr___construct_at_Slot_Slot_Slot_ptr_Slot_ptr_Slot_ref_42_3c2c7(__p, __args);
    }
}

impl allocator_traits_allocator_FileResult {
    #[inline]
    pub unsafe fn construct_FileResult_0(p1: allocator_FileResult, __p: *mut FileResult) {
        __construct_at_FileResult_FileResult_ptr(__p);
    }
}

impl allocator_traits_allocator_Hit {
    #[inline]
    pub unsafe fn construct_Hit_Hit_0(p1: allocator_Hit, __p: *mut Hit, __args: *mut Hit) {
        __construct_at_Hit_Hit_Hit_ptr(__p, __args);
    }
}

impl allocator_traits_allocator_HostObject {
    #[inline]
    pub unsafe fn construct_HostObject_HostObject_ref_0(
        p1: allocator_HostObject,
        __p: *mut HostObject,
        __args: *const HostObject,
    ) {
        __construct_at_HostObject_ac79(__p, __args);
    }
}

impl allocator_traits_allocator_Param {
    #[inline]
    pub unsafe fn construct_Param_Param_0(p1: allocator_Param, __p: *mut Param, __args: *mut Param) {
        __construct_at_Param_Param_Param_ptr(__p, __args);
    }
}

impl allocator_traits_allocator_Entry {
    #[inline]
    pub unsafe fn construct_Entry_Entry_0(p1: allocator_Entry, __p: *mut RarityState_Entry, __args: RarityState_Entry) {
        __construct_at_Entry_Entry_Entry_ptr(__p, __args);
    }
}

impl allocator_traits_allocator_RarityState {
    #[inline]
    pub unsafe fn construct_RarityState_Params_ref_0(
        p1: allocator_RarityState,
        __p: *mut RarityState,
        __args: *const RarityState_Params,
    ) {
        __construct_at_RarityState_eea5(__p, __args);
    }
}

impl allocator_traits_allocator_Rule {
    #[inline]
    pub unsafe fn construct_Rule_Rule_ref_0(p1: allocator_Rule, __p: *mut Rule, __args: *const Rule) {
        __construct_at_Rule_Rule_ref_Rule_ptr(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_Rule_Rule_0(p1: allocator_Rule, __p: *mut Rule, __args: *mut Rule) {
        __construct_at_Rule_Rule_Rule_ptr(__p, __args);
    }
}

impl allocator_traits_allocator_ViewInfo {
    #[inline]
    pub unsafe fn construct_ViewInfo_ViewInfo_ref_0(
        p1: allocator_ViewInfo,
        __p: *mut ViewInfo,
        __args: *const ViewInfo,
    ) {
        __construct_at_ViewInfo_4e93(__p, __args);
    }
}

impl allocator_traits_allocator_Global {
    #[inline]
    pub unsafe fn construct_Global_Global_0(
        p1: allocator_Global,
        __p: *mut WasmBuilder_Global,
        __args: WasmBuilder_Global,
    ) {
        __construct_at_Global_Global_Global_ptr(__p, __args);
    }
}

impl allocator_traits_allocator_AmplifyStrategyInfo {
    #[inline]
    pub unsafe fn construct_05dc(
        p1: allocator_AmplifyStrategyInfo,
        __p: *mut AmplifyStrategyInfo,
        __args: *const AmplifyStrategyInfo,
    ) {
        __construct_at_ac54(__p, __args);
    }
}

impl allocator_traits_allocator_MemberSlot {
    #[inline]
    pub unsafe fn construct_MemberSlot_MemberSlot_ref_0(
        p1: allocator_MemberSlot,
        __p: *mut Builder_MemberSlot,
        __args: Builder_MemberSlot,
    ) {
        __construct_at_MemberSlot_2452(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_MemberSlot_MemberSlot_0(
        p1: allocator_MemberSlot,
        __p: *mut Builder_MemberSlot,
        __args: Builder_MemberSlot,
    ) {
        __construct_at_MemberSlot_0fd8(__p, __args);
    }
}

impl __Cr_allocator_traits_allocator_Slot_7cb2d {
    #[inline]
    pub unsafe fn construct_Slot_Slot_0(
        p1: __Cr_allocator_Slot_d3b06,
        __p: *mut Builder_Slot,
        __args: *mut Builder_Slot,
    ) {
        __Cr___construct_at_Slot_Slot_Slot_ptr_Slot_ptr_Slot_ref_42_55bea(__p, __args);
    }
}

impl allocator_traits_allocator_BuiltinFunction {
    #[inline]
    pub unsafe fn construct_BuiltinFunction_9644(
        p1: allocator_BuiltinFunction,
        __p: *mut BuiltinFunction,
        __args: *const BuiltinFunction,
    ) {
        __construct_at_BuiltinFunction_5d57(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_BuiltinFunction_6cf0(
        p1: allocator_BuiltinFunction,
        __p: *mut BuiltinFunction,
        __args: *mut BuiltinFunction,
    ) {
        __construct_at_BuiltinFunction_0a2c(__p, __args);
    }
}

impl allocator_traits_allocator_BuiltinGlobal {
    #[inline]
    pub unsafe fn construct_BuiltinGlobal_a1db(
        p1: allocator_BuiltinGlobal,
        __p: *mut BuiltinGlobal,
        __args: *const BuiltinGlobal,
    ) {
        __construct_at_BuiltinGlobal_89ff(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_BuiltinGlobal_BuiltinGlobal_0(
        p1: allocator_BuiltinGlobal,
        __p: *mut BuiltinGlobal,
        __args: *mut BuiltinGlobal,
    ) {
        __construct_at_BuiltinGlobal_1a31(__p, __args);
    }
}

impl allocator_traits_allocator_BuiltinType {
    #[inline]
    pub unsafe fn construct_BuiltinType_BuiltinType_ref_0(
        p1: allocator_BuiltinType,
        __p: *mut BuiltinType,
        __args: *const BuiltinType,
    ) {
        __construct_at_BuiltinType_9c4f(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_BuiltinType_BuiltinType_0(
        p1: allocator_BuiltinType,
        __p: *mut BuiltinType,
        __args: *mut BuiltinType,
    ) {
        __construct_at_BuiltinType_171f(__p, __args);
    }
}

impl allocator_traits_allocator_CaptureTrigger {
    #[inline]
    pub unsafe fn construct_CaptureTrigger_4191(
        p1: allocator_CaptureTrigger,
        __p: *mut CaptureTrigger,
        __args: CaptureTrigger,
    ) {
        __construct_at_CaptureTrigger_e2c1(__p, __args);
    }
}

impl allocator_traits_allocator_Member {
    #[inline]
    pub unsafe fn construct_Member_Member_ref_0(
        p1: allocator_Member,
        __p: *mut ClassMemberPlan_Member,
        __args: *const ClassMemberPlan_Member,
    ) {
        __construct_at_Member_Member_ref_Member_ptr(__p, __args);
    }
}

impl allocator_traits_allocator_Region {
    #[inline]
    pub unsafe fn construct_Region_Region_0(
        p1: allocator_Region,
        __p: *mut CoverageMap_Region,
        __args: CoverageMap_Region,
    ) {
        __construct_at_Region_Region_Region_ptr(__p, __args);
    }
}

impl allocator_traits_allocator_WatchRun {
    #[inline]
    pub unsafe fn construct_WatchRun_WatchRun_0(
        p1: allocator_WatchRun,
        __p: *mut CoverageMap_WatchRun,
        __args: CoverageMap_WatchRun,
    ) {
        __construct_at_WatchRun_WatchRun_WatchRun_ptr(__p, __args);
    }
}

impl allocator_traits_allocator_DiscoveredApi {
    #[inline]
    pub unsafe fn construct_DiscoveredApi_DiscoveredApi_0(
        p1: allocator_DiscoveredApi,
        __p: *mut DiscoveredApi,
        __args: *mut DiscoveredApi,
    ) {
        __construct_at_DiscoveredApi_3487(__p, __args);
    }
}

impl allocator_traits_allocator_DiscoveredMember {
    #[inline]
    pub unsafe fn construct_DiscoveredMember_7a94(
        p1: allocator_DiscoveredMember,
        __p: *mut DiscoveredMember,
        __args: *mut DiscoveredMember,
    ) {
        __construct_at_DiscoveredMember_442f(__p, __args);
    }
}

impl allocator_traits_allocator_EnumList {
    #[inline]
    pub unsafe fn construct_EnumList_EnumList_0(p1: allocator_EnumList, __p: *mut EnumList, __args: *mut EnumList) {
        __construct_at_EnumList_EnumList_EnumList_ptr(__p, __args);
    }
}

impl allocator_traits_772d {
    #[inline]
    pub unsafe fn construct_1fc8(
        p1: allocator_DiscoveredSignatureEntry,
        __p: *mut Environment_DiscoveredSignatureEntry,
        __args: *mut Environment_DiscoveredSignatureEntry,
    ) {
        __construct_at_2695(__p, __args);
    }
}

impl allocator_traits_allocator_ExploreArg {
    #[inline]
    pub unsafe fn construct_ExploreArg_ExploreArg_ref_0(
        p1: allocator_ExploreArg,
        __p: *mut ExploreArg,
        __args: *const ExploreArg,
    ) {
        __construct_at_ExploreArg_5cb9(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_ExploreArg_ExploreArg_0(
        p1: allocator_ExploreArg,
        __p: *mut ExploreArg,
        __args: *mut ExploreArg,
    ) {
        __construct_at_ExploreArg_5367(__p, __args);
    }
}

impl allocator_traits_allocator_ExploreProbe {
    #[inline]
    pub unsafe fn construct_ExploreProbe_ExploreProbe_0(
        p1: allocator_ExploreProbe,
        __p: *mut ExploreProbe,
        __args: *mut ExploreProbe,
    ) {
        __construct_at_ExploreProbe_6bef(__p, __args);
    }
}

impl allocator_traits_allocator_TargetFlagEntry {
    #[inline]
    pub unsafe fn construct_TargetFlagEntry_e58d(
        p1: allocator_TargetFlagEntry,
        __p: *mut Fuzzer_TargetFlagEntry,
        __args: *mut Fuzzer_TargetFlagEntry,
    ) {
        __construct_at_TargetFlagEntry_47e3(__p, __args);
    }
}

impl allocator_traits_allocator_GenContext {
    #[inline]
    pub unsafe fn construct_GenContext_GenContext_0(
        p1: allocator_GenContext,
        __p: *mut GenContext,
        __args: *mut GenContext,
    ) {
        __construct_at_GenContext_c1c1(__p, __args);
    }
}

impl allocator_traits_allocator_Generator_ptr {
    #[inline]
    pub unsafe fn construct_Generator_ptr_Generator_ptr_0(
        p1: allocator_Generator_ptr,
        __p: *mut *mut Generator,
        __args: *mut Generator,
    ) {
        __construct_at_Generator_ptr_5bb4(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_Generator_ptr_87ba(
        p1: allocator_Generator_ptr,
        __p: *mut *mut Generator,
        __args: *mut Generator,
    ) {
        __construct_at_Generator_ptr_527b(__p, __args);
    }
}

impl allocator_traits_allocator_JsType {
    #[inline]
    pub unsafe fn __Cr_construct_JsType_JsType_ref_0_allocator_JsType_ref_JsType_ptr_JsType_ref_361_311b5(
        p1: allocator_JsType,
        __p: *mut JsType,
        __args: JsType,
    ) {
        __Cr___construct_at_JsType_JsType_ref_JsType_ptr_JsType_ptr_JsType_ref_42_04c10(__p, __args);
    }

    #[inline]
    pub unsafe fn __Cr_construct_JsType_JsType_ref_0_allocator_JsType_ref_JsType_ptr_JsType_ref_361_d2419(
        p1: allocator_JsType,
        __p: *mut JsType,
        __args: JsType,
    ) {
        __Cr___construct_at_JsType_JsType_ref_JsType_ptr_JsType_ptr_JsType_ref_42_7c132(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_JsType_JsType_0(p1: allocator_JsType, __p: *mut JsType, __args: JsType) {
        __construct_at_JsType_JsType_JsType_ptr(__p, __args);
    }
}

impl allocator_traits_allocator_JsonValue {
    #[inline]
    pub unsafe fn construct_JsonValue_0(p1: allocator_JsonValue, __p: *mut JsonValue) {
        __construct_at_JsonValue_JsonValue_ptr(__p);
    }

    #[inline]
    pub unsafe fn construct_JsonValue_JsonValue_ref_0(
        p1: allocator_JsonValue,
        __p: *mut JsonValue,
        __args: *const JsonValue,
    ) {
        __construct_at_JsonValue_fc48(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_JsonValue_JsonValue_0(
        p1: allocator_JsonValue,
        __p: *mut JsonValue,
        __args: *mut JsonValue,
    ) {
        __construct_at_JsonValue_f16f(__p, __args);
    }
}

impl allocator_traits_allocator_KnownKey {
    #[inline]
    pub unsafe fn construct_KnownKey_KnownKey_ref_0(
        p1: allocator_KnownKey,
        __p: *mut KnownKey,
        __args: *const KnownKey,
    ) {
        __construct_at_KnownKey_84fc(__p, __args);
    }
}

impl allocator_traits_allocator_Mutator_ptr {
    #[inline]
    pub unsafe fn construct_Mutator_ptr_Mutator_ptr_0(
        p1: allocator_Mutator_ptr,
        __p: *mut *mut Mutator,
        __args: *mut Mutator,
    ) {
        __construct_at_Mutator_ptr_d7ae(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_Mutator_ptr_Mutator_ptr_ref_0(
        p1: allocator_Mutator_ptr,
        __p: *mut *mut Mutator,
        __args: *mut Mutator,
    ) {
        __construct_at_Mutator_ptr_97a9(__p, __args);
    }
}

impl allocator_traits_allocator_OptionsBag {
    #[inline]
    pub unsafe fn construct_OptionsBag_OptionsBag_0(
        p1: allocator_OptionsBag,
        __p: *mut OptionsBag,
        __args: *mut OptionsBag,
    ) {
        __construct_at_OptionsBag_f682(__p, __args);
    }
}

impl allocator_traits_allocator_PrivateName {
    #[inline]
    pub unsafe fn construct_PrivateName_PrivateName_ref_0(
        p1: allocator_PrivateName,
        __p: *mut PrivateName,
        __args: *const PrivateName,
    ) {
        __construct_at_PrivateName_cc2e(__p, __args);
    }
}

impl allocator_traits_allocator_Reducer_ptr {
    #[inline]
    pub unsafe fn construct_Reducer_ptr_Reducer_ptr_0(
        p1: allocator_Reducer_ptr,
        __p: *mut *mut Reducer,
        __args: *mut Reducer,
    ) {
        __construct_at_Reducer_ptr_a0d6(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_Reducer_ptr_Reducer_ptr_ref_0(
        p1: allocator_Reducer_ptr,
        __p: *mut *mut Reducer,
        __args: *mut Reducer,
    ) {
        __construct_at_Reducer_ptr_b17e(__p, __args);
    }
}

impl allocator_traits_allocator_Tunable_ptr {
    #[inline]
    pub unsafe fn construct_Tunable_ptr_Tunable_ptr_ref_0(
        p1: allocator_Tunable_ptr,
        __p: *mut *mut Tunable,
        __args: *mut Tunable,
    ) {
        __construct_at_Tunable_ptr_9db3(__p, __args);
    }
}

impl allocator_traits_allocator_Variable {
    #[inline]
    pub unsafe fn construct_Variable_Variable_ref_0(
        p1: allocator_Variable,
        __p: *mut Variable,
        __args: *const Variable,
    ) {
        __construct_at_Variable_cfc7(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_Variable_Variable_0(p1: allocator_Variable, __p: *mut Variable, __args: *mut Variable) {
        __construct_at_Variable_Variable_Variable_ptr(__p, __args);
    }
}

impl allocator_traits_allocator_WasmSignature {
    #[inline]
    pub unsafe fn construct_WasmSignature_70bd(
        p1: allocator_WasmSignature,
        __p: *mut WasmSignature,
        __args: *const WasmSignature,
    ) {
        __construct_at_WasmSignature_0940(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_WasmSignature_WasmSignature_0(
        p1: allocator_WasmSignature,
        __p: *mut WasmSignature,
        __args: *mut WasmSignature,
    ) {
        __construct_at_WasmSignature_35e7(__p, __args);
    }
}

impl allocator_traits_allocator_WasmType {
    #[inline]
    pub unsafe fn __Cr_construct_WasmType_WasmType_ref_0_allocator_WasmType_ref_WasmType_ptr_WasmType_re_06c95(
        p1: allocator_WasmType,
        __p: *mut WasmType,
        __args: WasmType,
    ) {
        __construct_at_WasmType_d263(__p, __args);
    }

    #[inline]
    pub unsafe fn __Cr_construct_WasmType_WasmType_ref_0_allocator_WasmType_ref_WasmType_ptr_WasmType_re_04731(
        p1: allocator_WasmType,
        __p: *mut WasmType,
        __args: WasmType,
    ) {
        __construct_at_WasmType_3b37(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_WasmType_WasmType_0(p1: allocator_WasmType, __p: *mut WasmType, __args: WasmType) {
        __construct_at_WasmType_WasmType_WasmType_ptr(__p, __args);
    }
}

impl allocator_traits_allocator_Destructor {
    #[inline]
    pub unsafe fn construct_Destructor_Destructor_0(
        p1: allocator_Destructor,
        __p: *mut Arena_Destructor,
        __args: Arena_Destructor,
    ) {
        __construct_at_Destructor_0573(__p, __args);
    }
}

impl allocator_traits_allocator_Segment {
    #[inline]
    pub unsafe fn construct_Segment_Segment_ref_0(
        p1: allocator_Segment,
        __p: *mut Arena_Segment,
        __args: Arena_Segment,
    ) {
        __construct_at_Segment_Segment_ref_Segment_ptr(__p, __args);
    }
}

impl allocator_traits_allocator_Binding_ptr {
    #[inline]
    pub unsafe fn __Cr_construct_Binding_ptr_Binding_ptr_ref_0_allocator_Binding_ptr_ref_Binding_ptr_ptr_Bindi_d6dbc(
        p1: allocator_Binding_ptr,
        __p: *mut *mut Binding,
        __args: *mut Binding,
    ) {
        __construct_at_Binding_ptr_d532(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_Binding_ptr_Binding_ptr_0(
        p1: allocator_Binding_ptr,
        __p: *mut *mut Binding,
        __args: *mut Binding,
    ) {
        __construct_at_Binding_ptr_4f8a(__p, __args);
    }

    #[inline]
    pub unsafe fn __Cr_construct_Binding_ptr_Binding_ptr_ref_0_allocator_Binding_ptr_ref_Binding_ptr_ptr_Bindi_e3398(
        p1: allocator_Binding_ptr,
        __p: *mut *mut Binding,
        __args: *mut Binding,
    ) {
        __construct_at_Binding_ptr_eece(__p, __args);
    }
}

impl allocator_traits_allocator_Binding {
    #[inline]
    pub unsafe fn construct_Binding_0(p1: allocator_Binding, __p: *mut Binding) {
        __construct_at_Binding_Binding_ptr(__p);
    }
}

impl allocator_traits_allocator_Expression_ptr {
    #[inline]
    pub unsafe fn construct_Expression_ptr_a39e(
        p1: allocator_Expression_ptr,
        __p: *mut *mut Expression,
        __args: *mut Expression,
    ) {
        __construct_at_Expression_ptr_8400(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_Expression_ptr_Expression_ptr_0(
        p1: allocator_Expression_ptr,
        __p: *mut *mut Expression,
        __args: *mut Expression,
    ) {
        __construct_at_Expression_ptr_a399(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_Expression_ptr_3bd0(
        p1: allocator_Expression_ptr,
        __p: *mut *mut Expression,
        __args: *mut Expression,
    ) {
        __construct_at_Expression_ptr_16f1(__p, __args);
    }
}

impl allocator_traits_allocator_Identifier_ptr {
    #[inline]
    pub unsafe fn construct_Identifier_ptr_Identifier_ptr_0(
        p1: allocator_Identifier_ptr,
        __p: *mut *mut Identifier,
        __args: *mut Identifier,
    ) {
        __construct_at_Identifier_ptr_f494(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_Identifier_ptr_150e(
        p1: allocator_Identifier_ptr,
        __p: *mut *mut Identifier,
        __args: *mut Identifier,
    ) {
        __construct_at_Identifier_ptr_7983(__p, __args);
    }
}

impl allocator_traits_allocator_Node_ptr {
    #[inline]
    pub unsafe fn __Cr_construct_Node_ptr_Node_ptr_ref_0_allocator_Node_ptr_ref_Node_ptr_ptr_Node_ptr_re_3cf13(
        p1: allocator_Node_ptr,
        __p: *mut *mut Node,
        __args: *mut Node,
    ) {
        __construct_at_Node_ptr_049d(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_Node_ptr_Node_ptr_0(p1: allocator_Node_ptr, __p: *mut *mut Node, __args: *mut Node) {
        __construct_at_Node_ptr_Node_ptr_Node_ptr_ptr(__p, __args);
    }

    #[inline]
    pub unsafe fn __Cr_construct_Node_ptr_Node_ptr_ref_0_allocator_Node_ptr_ref_Node_ptr_ptr_Node_ptr_re_15d3f(
        p1: allocator_Node_ptr,
        __p: *mut *mut Node,
        __args: *mut Node,
    ) {
        __construct_at_Node_ptr_e553(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_Node_ptr_Statement_ptr_ref_0(
        p1: allocator_Node_ptr,
        __p: *mut *mut Node,
        __args: *mut Statement,
    ) {
        __construct_at_Node_ptr_052c(__p, __args);
    }
}

impl allocator_traits_allocator_NodeSpan {
    #[inline]
    pub unsafe fn construct_NodeSpan_NodeSpan_0(p1: allocator_NodeSpan, __p: *mut NodeSpan, __args: NodeSpan) {
        __construct_at_NodeSpan_NodeSpan_NodeSpan_ptr(__p, __args);
    }
}

impl allocator_traits_allocator_FunctionState {
    #[inline]
    pub unsafe fn construct_FunctionState_eef1(
        p1: allocator_FunctionState,
        __p: *mut Parser_FunctionState,
        __args: Parser_FunctionState,
    ) {
        __construct_at_FunctionState_cf84(__p, __args);
    }
}

impl allocator_traits_allocator_Scope_ptr {
    #[inline]
    pub unsafe fn __Cr_construct_Scope_ptr_Scope_ptr_ref_0_allocator_Scope_ptr_ref_Scope_ptr_ptr_Scope_ptr_5187f(
        p1: allocator_Scope_ptr,
        __p: *mut *mut Scope,
        __args: *mut Scope,
    ) {
        __construct_at_Scope_ptr_80e4(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_Scope_ptr_Scope_ptr_0(p1: allocator_Scope_ptr, __p: *mut *mut Scope, __args: *mut Scope) {
        __construct_at_Scope_ptr_881a(__p, __args);
    }

    #[inline]
    pub unsafe fn __Cr_construct_Scope_ptr_Scope_ptr_ref_0_allocator_Scope_ptr_ref_Scope_ptr_ptr_Scope_ptr_3733d(
        p1: allocator_Scope_ptr,
        __p: *mut *mut Scope,
        __args: *mut Scope,
    ) {
        __construct_at_Scope_ptr_c0fa(__p, __args);
    }
}

impl allocator_traits_allocator_Scope {
    #[inline]
    pub unsafe fn construct_Scope_0(p1: allocator_Scope, __p: *mut Scope) { __construct_at_Scope_Scope_ptr(__p); }
}

impl allocator_traits_allocator_AnnexBFunction {
    #[inline]
    pub unsafe fn construct_AnnexBFunction_AnnexBFunction_0(
        p1: allocator_AnnexBFunction,
        __p: *mut ScopeBuilder_AnnexBFunction,
        __args: *mut ScopeBuilder_AnnexBFunction,
    ) {
        __construct_at_AnnexBFunction_4175(__p, __args);
    }
}

impl allocator_traits_allocator_PendingReference {
    #[inline]
    pub unsafe fn construct_PendingReference_1d28(
        p1: allocator_PendingReference,
        __p: *mut ScopeBuilder_PendingReference,
        __args: *mut ScopeBuilder_PendingReference,
    ) {
        __construct_at_PendingReference_5da1(__p, __args);
    }
}

impl allocator_traits_allocator_Statement_ptr {
    #[inline]
    pub unsafe fn construct_Statement_ptr_0(p1: allocator_Statement_ptr, __p: *mut *mut Statement) {
        __construct_at_Statement_ptr_Statement_ptr_ptr(__p);
    }

    #[inline]
    pub unsafe fn construct_Statement_ptr_8845(
        p1: allocator_Statement_ptr,
        __p: *mut *mut Statement,
        __args: *mut Statement,
    ) {
        __construct_at_Statement_ptr_b99e(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_Statement_ptr_Statement_ptr_0(
        p1: allocator_Statement_ptr,
        __p: *mut *mut Statement,
        __args: *mut Statement,
    ) {
        __construct_at_Statement_ptr_922a(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_Statement_ptr_abc2(
        p1: allocator_Statement_ptr,
        __p: *mut *mut Statement,
        __args: *mut Statement,
    ) {
        __construct_at_Statement_ptr_96e9(__p, __args);
    }
}

impl allocator_traits_allocator_SwitchCase_ptr {
    #[inline]
    pub unsafe fn construct_SwitchCase_ptr_235e(
        p1: allocator_SwitchCase_ptr,
        __p: *mut *mut SwitchCase,
        __args: *mut SwitchCase,
    ) {
        __construct_at_SwitchCase_ptr_1566(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_SwitchCase_ptr_SwitchCase_ptr_0(
        p1: allocator_SwitchCase_ptr,
        __p: *mut *mut SwitchCase,
        __args: *mut SwitchCase,
    ) {
        __construct_at_SwitchCase_ptr_025e(__p, __args);
    }
}

impl allocator_traits_allocator_TemplateElement_ptr {
    #[inline]
    pub unsafe fn construct_23f7(
        p1: allocator_TemplateElement_ptr,
        __p: *mut *mut TemplateElement,
        __args: *mut TemplateElement,
    ) {
        __construct_at_2d56(__p, __args);
    }
}

impl allocator_traits_allocator_VariableDeclarator_ptr {
    #[inline]
    pub unsafe fn construct_c217(
        p1: allocator_VariableDeclarator_ptr,
        __p: *mut *mut VariableDeclarator,
        __args: *mut VariableDeclarator,
    ) {
        __construct_at_a877(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_d349(
        p1: allocator_VariableDeclarator_ptr,
        __p: *mut *mut VariableDeclarator,
        __args: *mut VariableDeclarator,
    ) {
        __construct_at_c16e(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_9240(
        p1: allocator_VariableDeclarator_ptr,
        __p: *mut *mut VariableDeclarator,
        __args: *mut VariableDeclarator,
    ) {
        __construct_at_d1d1(__p, __args);
    }
}

impl allocator_traits_5bd5 {
    #[inline]
    pub unsafe fn construct_ee38(p1: allocator_2a07, __p: *mut *const Identifier, __args: *const Identifier) {
        __construct_at_d95c(__p, __args);
    }
}

impl allocator_traits_1b6b {
    #[inline]
    pub unsafe fn construct_Statement_ptr_0e0d(p1: allocator_a2b0, __p: *mut *mut Statement, __args: *mut Statement) {
        __construct_at_Statement_ptr_96e9(__p, __args);
    }
}

impl allocator_traits_5da0 {
    #[inline]
    pub unsafe fn construct_ef43(
        p1: allocator_e982,
        __p: *mut pair_const_string_Action,
        __args: piecewise_construct_t,
        __args_4: __Cr_tuple_string_ref_3e9f0,
        __args_5: tuple,
    ) {
        __construct_at_c262(__p, __args, __args_4, __args_5);
    }
}

impl allocator_traits_d695 {
    #[inline]
    pub unsafe fn construct_9733(
        p1: allocator_5b20,
        __p: *mut pair_const_string_view_BindingInfo,
        __args: piecewise_construct_t,
        __args_4: tuple_string_view_ref,
        __args_5: tuple_BindingInfo_ref,
    ) {
        __construct_at_840d(__p, __args, __args_4, __args_5);
    }
}

impl allocator_traits_5772 {
    #[inline]
    pub unsafe fn construct_f97b(
        p1: allocator_a261,
        __p: *mut pair_const_u32_i32,
        __args: piecewise_construct_t,
        __args_4: __Cr_tuple_u32_ref_08377,
        __args_5: tuple,
    ) {
        __construct_at_2477(__p, __args, __args_4, __args_5);
    }
}

impl allocator_traits_4ca0 {
    #[inline]
    pub unsafe fn construct_c769(
        p1: allocator_62ed,
        __p: *mut pair_const_u32_vector_usize,
        __args: piecewise_construct_t,
        __args_4: __Cr_tuple_u32_ref_08377,
        __args_5: tuple,
    ) {
        __construct_at_fdd7(__p, __args, __args_4, __args_5);
    }
}

impl allocator_traits_11bf {
    #[inline]
    pub unsafe fn construct_103e(
        p1: allocator_be7e,
        __p: *mut pair_const_u32_u32,
        __args: piecewise_construct_t,
        __args_4: __Cr_tuple_u32_ref_08377,
        __args_5: tuple,
    ) {
        __construct_at_9324(__p, __args, __args_4, __args_5);
    }
}

impl allocator_traits_4836 {
    #[inline]
    pub unsafe fn construct_15ba(
        p1: allocator_2a91,
        __p: *mut *mut vector_Statement_ptr,
        __args: *mut vector_Statement_ptr,
    ) {
        __construct_at_79ee(__p, __args);
    }
}

impl allocator_traits_e724 {
    #[inline]
    pub unsafe fn construct_bbdb(
        p1: allocator_4725,
        __p: *mut __Cr_pair_const_string_Entry_2a43b,
        __args: *mut string,
        __args_4: *mut SelectorRegistry_const_Program_Entry,
    ) {
        __construct_at_f358(__p, __args, __args_4);
    }
}

impl allocator_traits_d823 {
    #[inline]
    pub unsafe fn construct_e90f(
        p1: allocator_6a3b,
        __p: *mut __Cr_pair_const_string_Entry_cdd78,
        __args: *mut string,
        __args_4: *mut SelectorRegistry_Generator_Entry,
    ) {
        __construct_at_e636(__p, __args, __args_4);
    }
}

impl allocator_traits_6a76 {
    #[inline]
    pub unsafe fn construct_fcc4(
        p1: allocator_2a65,
        __p: *mut __Cr_pair_const_string_Entry_90ce0,
        __args: *mut string,
        __args_4: *mut SelectorRegistry_Mutator_Entry,
    ) {
        __construct_at_c6f6(__p, __args, __args_4);
    }
}

impl allocator_traits_df7d {
    #[inline]
    pub unsafe fn construct_bc3f(
        p1: allocator_2146,
        __p: *mut pair_const_string_map_string_usize,
        __args: piecewise_construct_t,
        __args_4: __Cr_tuple_string_ref_3e9f0,
        __args_5: tuple,
    ) {
        __construct_at_bb58(__p, __args, __args_4, __args_5);
    }
}

impl allocator_traits_eb5f {
    #[inline]
    pub unsafe fn construct_5495(
        p1: allocator_3c13,
        __p: *mut pair_const_string_string,
        __args: piecewise_construct_t,
        __args_4: __Cr_tuple_string_ref_7c4f5,
        __args_5: tuple,
    ) {
        __construct_at_7f60(__p, __args, __args_4, __args_5);
    }
}

impl allocator_traits_20be {
    #[inline]
    pub unsafe fn construct_308c(
        p1: allocator_e372,
        __p: *mut pair_const_string_vector_Hit,
        __args: piecewise_construct_t,
        __args_4: __Cr_tuple_string_ref_3e9f0,
        __args_5: tuple,
    ) {
        __construct_at_b506(__p, __args, __args_4, __args_5);
    }
}

impl allocator_traits_f528 {
    #[inline]
    pub unsafe fn construct_e232(
        p1: allocator_ae49,
        __p: *mut pair_const_string_view_i32,
        __args: piecewise_construct_t,
        __args_4: crate::experimental::redline::copies::lib::tuple::tuple_string_view_ref,
        __args_5: tuple,
    ) {
        __construct_at_c503(__p, __args, __args_4, __args_5);
    }
}

impl allocator_traits_6ed0 {
    #[inline]
    pub unsafe fn construct_b06a(
        p1: allocator_07da,
        __p: *mut pair_const_usize_SignatureInfo,
        __args: piecewise_construct_t,
        __args_4: tuple_usize_ref,
        __args_5: tuple,
    ) {
        __construct_at_a593(__p, __args, __args_4, __args_5);
    }
}

impl allocator_traits_6708 {
    #[inline]
    pub unsafe fn construct_a58f(
        p1: allocator_66a9,
        __p: *mut pair_const_usize_vector_usize,
        __args: piecewise_construct_t,
        __args_4: __Cr_tuple_usize_ref_70780,
        __args_5: tuple,
    ) {
        __construct_at_ab29(__p, __args, __args_4, __args_5);
    }
}

impl allocator_traits_5304 {
    #[inline]
    pub unsafe fn construct_string_string_view_ref_0(
        p1: allocator___tree_node_string_void_ptr,
        __p: *mut string,
        __args: string_view,
    ) {
        __construct_at_string_8fab(__p, __args);
    }
}

impl allocator_traits_f64e {
    #[inline]
    pub unsafe fn __Cr_construct_u32_u32_ref_0_allocator___tree_node_u32_void_ptr_ref_u32_ptr__41ff9(
        p1: allocator___tree_node_u32_void_ptr,
        __p: *mut u32,
        __args: u32,
    ) {
        __Cr___construct_at_u32_u32_ref_u32_ptr_u32_ptr_u32_ref_42_cb0cb(__p, __args);
    }
}

impl allocator_traits_48cb {
    #[inline]
    pub unsafe fn construct_a900(p1: allocator_ab0e, __p: *mut pair_d135, __args: pair_d135) {
        __construct_at_bdf2(__p, __args);
    }
}

impl allocator_traits_1e53 {
    #[inline]
    pub unsafe fn construct_0cee(
        p1: allocator_pair_const_Node_ptr_Node_ptr,
        __p: *mut __Cr_pair_const_Node_ptr_Node_ptr_d12f7,
        __args: *mut Node,
        __args_4: *mut Node,
    ) {
        __construct_at_369a(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn construct_269f(
        p1: allocator_pair_const_Node_ptr_Node_ptr,
        __p: *mut __Cr_pair_const_Node_ptr_Node_ptr_d12f7,
        __args: __Cr_pair_const_Node_ptr_Node_ptr_d12f7,
    ) {
        __construct_at_c626(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_fb93(
        p1: allocator_pair_const_Node_ptr_Node_ptr,
        __p: *mut __Cr_pair_const_Node_ptr_Node_ptr_7c215,
        __args: *mut Node,
        __args_4: *mut Node,
    ) {
        __construct_at_0b34(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn construct_41ed(
        p1: allocator_pair_const_Node_ptr_Node_ptr,
        __p: *mut __Cr_pair_const_Node_ptr_Node_ptr_7c215,
        __args: __Cr_pair_const_Node_ptr_Node_ptr_7c215,
    ) {
        __construct_at_d649(__p, __args);
    }
}

impl allocator_traits_ac9c {
    #[inline]
    pub unsafe fn construct_16d4(
        p1: allocator_f0e1,
        __p: *mut pair_const_string_view_Binding_ptr,
        __args: string_view,
        __args_4: *mut Binding,
    ) {
        __construct_at_d947(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn construct_c811(
        p1: allocator_f0e1,
        __p: *mut pair_const_string_view_Binding_ptr,
        __args: *mut pair_const_string_view_Binding_ptr,
    ) {
        __construct_at_9abf(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_a425(
        p1: allocator_f0e1,
        __p: *mut pair_string_view_Binding_ptr,
        __args: string_view,
        __args_4: *mut Binding,
    ) {
        __construct_at_38dc(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn construct_f9a2(
        p1: allocator_f0e1,
        __p: *mut pair_string_view_Binding_ptr,
        __args: *mut pair_string_view_Binding_ptr,
    ) {
        __construct_at_e3a8(__p, __args);
    }
}

impl allocator_traits_573f {
    #[inline]
    pub unsafe fn construct_6a03(
        p1: allocator_pair_Slot_Statement_ptr,
        __p: *mut pair_Slot_Statement_ptr,
        __args: *const Builder_Slot,
        __args_4: *mut Statement,
    ) {
        __construct_at_8247(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn construct_086b(
        p1: allocator_pair_Slot_Statement_ptr,
        __p: *mut pair_Slot_Statement_ptr,
        __args: *const Builder_Slot,
        __args_4: *mut Statement,
    ) {
        __construct_at_b7de(__p, __args, __args_4);
    }
}

impl allocator_traits_d7cb {
    #[inline]
    pub unsafe fn construct_d963(
        p1: allocator_8b30,
        __p: *mut pair_Scope_ptr_2fdb,
        __args: piecewise_construct_t,
        __args_4: tuple_Scope_ptr_ref,
        __args_5: tuple,
    ) {
        __construct_at_bdf5(__p, __args, __args_4, __args_5);
    }

    #[inline]
    pub unsafe fn construct_aa08(p1: allocator_8b30, __p: *mut pair_Scope_ptr_2fdb, __args: *mut pair_Scope_ptr_2fdb) {
        __construct_at_daed(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_a498(
        p1: allocator_8b30,
        __p: *mut pair_const_Scope_ptr_e19f,
        __args: piecewise_construct_t,
        __args_4: tuple_Scope_ptr_ref,
        __args_5: tuple,
    ) {
        __construct_at_ba0d(__p, __args, __args_4, __args_5);
    }

    #[inline]
    pub unsafe fn construct_b493(
        p1: allocator_8b30,
        __p: *mut pair_const_Scope_ptr_e19f,
        __args: *mut pair_const_Scope_ptr_e19f,
    ) {
        __construct_at_d387(__p, __args);
    }
}

impl allocator_traits_allocator_pair_string_f64 {
    #[inline]
    pub unsafe fn construct_pair_string_f64_e080(
        p1: allocator_pair_string_f64,
        __p: *mut pair_string_f64,
        __args: *const string,
        __args_4: *const f64,
    ) {
        __construct_at_pair_string_f64_dae5(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn construct_pair_string_f64_string_ref_f64_0(
        p1: allocator_pair_string_f64,
        __p: *mut pair_string_f64,
        __args: *const string,
        __args_4: *mut f64,
    ) {
        __construct_at_pair_string_f64_729c(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn construct_pair_string_f64_string_f64_ref_0(
        p1: allocator_pair_string_f64,
        __p: *mut pair_string_f64,
        __args: *mut string,
        __args_4: *mut f64,
    ) {
        __construct_at_pair_string_f64_aaac(__p, __args, __args_4);
    }
}

impl allocator_traits_allocator_pair_string_JsonValue {
    #[inline]
    pub unsafe fn construct_429a(
        p1: allocator_pair_string_JsonValue,
        __p: *mut pair_string_JsonValue,
        __args: *const pair_string_JsonValue,
    ) {
        __construct_at_432f(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_4761(
        p1: allocator_pair_string_JsonValue,
        __p: *mut pair_string_JsonValue,
        __args: *mut pair_string_JsonValue,
    ) {
        __construct_at_c6eb(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_1e53(
        p1: allocator_pair_string_JsonValue,
        __p: *mut pair_string_JsonValue,
        __args: *mut string,
        __args_4: *mut JsonValue,
    ) {
        __construct_at_a26b(__p, __args, __args_4);
    }
}

impl allocator_traits_allocator_pair_string_string {
    #[inline]
    pub unsafe fn construct_98c4(
        p1: allocator_pair_string_string,
        __p: *mut pair_string_string,
        __args: *const [i8; 6],
        __args_4: *const [i8; 1],
    ) {
        __construct_at_e4a4(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn construct_478f(
        p1: allocator_pair_string_string,
        __p: *mut pair_string_string,
        __args: *const [i8; 7],
        __args_4: *const string,
    ) {
        __construct_at_d6b9(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn construct_81fb(
        p1: allocator_pair_string_string,
        __p: *mut pair_string_string,
        __args: *const [i8; 9],
        __args_4: *mut string,
    ) {
        __construct_at_d65b(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn construct_bf7b(
        p1: allocator_pair_string_string,
        __p: *mut pair_string_string,
        __args: *const i8,
        __args_4: *mut *const i8,
    ) {
        __construct_at_0864(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn construct_5d00(
        p1: allocator_pair_string_string,
        __p: *mut pair_string_string,
        __args: *const string,
        __args_4: *mut string,
    ) {
        __construct_at_b5d2(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn construct_9085(
        p1: allocator_pair_string_string,
        __p: *mut pair_string_string,
        __args: *const string,
        __args_4: *mut string,
    ) {
        __construct_at_2dac(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn construct_1c15(
        p1: allocator_pair_string_string,
        __p: *mut pair_string_string,
        __args: *mut string,
        __args_4: *mut string,
    ) {
        __construct_at_0913(__p, __args, __args_4);
    }
}

impl allocator_traits_allocator_pair_string_view_bool {
    #[inline]
    pub unsafe fn construct_4a8b(
        p1: allocator_pair_string_view_bool,
        __p: *mut pair_string_view_bool,
        __args: string_view,
        __args_4: bool,
    ) {
        __construct_at_7baa(__p, __args, __args_4);
    }
}

impl allocator_traits_allocator_pair_string_view_i32 {
    #[inline]
    pub unsafe fn construct_4952(
        p1: allocator_pair_string_view_i32,
        __p: *mut pair_string_view_i32,
        __args: *const pair_string_view_i32,
    ) {
        __construct_at_2e33(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_8478(
        p1: allocator_pair_string_view_i32,
        __p: *mut pair_string_view_i32,
        __args: string_view,
        __args_4: i32,
    ) {
        __construct_at_4f03(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn construct_19ef(
        p1: allocator_pair_string_view_i32,
        __p: *mut pair_string_view_i32,
        __args: string_view,
        __args_4: i32,
    ) {
        __construct_at_a1b7(__p, __args, __args_4);
    }
}

impl allocator_traits_a587 {
    #[inline]
    pub unsafe fn construct_8235(
        p1: allocator_pair_string_view_Expression_ptr,
        __p: *mut pair_string_view_Expression_ptr,
        __args: string_view,
        __args_4: *mut Expression,
    ) {
        __construct_at_8af1(__p, __args, __args_4);
    }
}

impl allocator_traits_d00c {
    #[inline]
    pub unsafe fn construct_c06a(
        p1: allocator_pair_string_view_string_view,
        __p: *mut pair_string_view_string_view,
        __args: *const pair_string_view_string_view,
    ) {
        __construct_at_454c(__p, __args);
    }
}

impl allocator_traits_allocator_pair_u32_f64 {
    #[inline]
    pub unsafe fn construct_pair_u32_f64_pair_u32_f64_ref_0(
        p1: allocator_pair_u32_f64,
        __p: *mut pair_u32_f64,
        __args: pair_u32_f64,
    ) {
        __construct_at_pair_u32_f64_36c8(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_pair_u32_f64_u32_f64_ref_0(
        p1: allocator_pair_u32_f64,
        __p: *mut pair_u32_f64,
        __args: u32,
        __args_4: f64,
    ) {
        __construct_at_pair_u32_f64_u32_583d(__p, __args, __args_4);
    }
}

impl allocator_traits_allocator_pair_u32_u32 {
    #[inline]
    pub unsafe fn construct_pair_u32_u32_u32_u32_0(
        p1: allocator_pair_u32_u32,
        __p: *mut pair_u32_u32,
        __args: u32,
        __args_4: u32,
    ) {
        __construct_at_pair_u32_u32_u32_7310(__p, __args, __args_4);
    }
}

impl allocator_traits_allocator_ProgramPtr {
    #[inline]
    pub unsafe fn construct_ProgramPtr_ProgramPtr_ref_0(
        p1: allocator_ProgramPtr,
        __p: *mut ProgramPtr,
        __args: ProgramPtr,
    ) {
        __construct_at_ProgramPtr_6e25(__p, __args);
    }
}

impl allocator_traits_allocator_string_ptr {
    #[inline]
    pub unsafe fn __Cr_construct_string_ptr_string_ptr_ref_0_allocator_string_ptr_ref_string_ptr_ptr_string__07110(
        p1: allocator_string_ptr,
        __p: *mut *mut string,
        __args: *mut string,
    ) {
        __construct_at_string_ptr_4ae2(__p, __args);
    }

    #[inline]
    pub unsafe fn __Cr_construct_string_ptr_string_ptr_0_allocator_string_ptr_ref_string_ptr_ptr_string__f0c32(
        p1: allocator_string_ptr,
        __p: *mut *mut string,
        __args: *mut string,
    ) {
        __construct_at_string_ptr_97a1(__p, __args);
    }
}

impl allocator_traits_allocator_string {
    #[inline]
    pub unsafe fn __Cr_construct_string_i8_array_ref_0_allocator_string_ref_string_ptr_i8_array_ref_36_f87a8(
        p1: allocator_string,
        __p: *mut string,
        __args: *const [i8; 23],
    ) {
        __Cr___construct_at_string_i8_array_ref_string_ptr_string_ptr_i8_array_ref_42_971df(__p, __args);
    }

    #[inline]
    pub unsafe fn __Cr_construct_string_i8_array_ref_0_allocator_string_ref_string_ptr_i8_array_ref_36_a7420(
        p1: allocator_string,
        __p: *mut string,
        __args: *const [i8; 24],
    ) {
        __Cr___construct_at_string_i8_array_ref_string_ptr_string_ptr_i8_array_ref_42_af308(__p, __args);
    }

    #[inline]
    pub unsafe fn __Cr_construct_string_i8_ptr_ref_0_allocator_string_ref_string_ptr_i8_ptr_ref_361_b67b0(
        p1: allocator_string,
        __p: *mut string,
        __args: *const i8,
    ) {
        __construct_at_string_i8_ptr_ref_string_ptr(__p, __args);
    }

    #[inline]
    pub unsafe fn __Cr_construct_string_string_view_ref_0_allocator_string_ref_string_ptr_string_view_ref_d2362(
        p1: allocator_string,
        __p: *mut string,
        __args: string_view,
    ) {
        __construct_at_string_8fab(__p, __args);
    }

    #[inline]
    pub unsafe fn __Cr_construct_string_string_view_0_allocator_string_ref_string_ptr_string_view_ref_2ebb0(
        p1: allocator_string,
        __p: *mut string,
        __args: string_view,
    ) {
        __construct_at_string_string_view_string_ptr(__p, __args);
    }
}

impl allocator_traits_allocator_string_view {
    #[inline]
    pub unsafe fn construct_string_view_i8_ptr_ref_0(
        p1: allocator_string_view,
        __p: *mut string_view,
        __args: *const i8,
    ) {
        __construct_at_string_view_fecf(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_string_view_string_view_ref_0(
        p1: allocator_string_view,
        __p: *mut string_view,
        __args: string_view,
    ) {
        __construct_at_string_view_2f9a(__p, __args);
    }
}

impl allocator_traits_allocator_thread {
    #[inline]
    pub unsafe fn construct_thread_Lambda_0(p1: allocator_thread, __p: *mut thread, __args: *mut Harness_Run_Lambda) {
        __construct_at_thread_Lambda_thread_ptr(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_thread_thread_0(p1: allocator_thread, __p: *mut thread, __args: *mut thread) {
        __construct_at_thread_thread_thread_ptr(__p, __args);
    }
}

impl allocator_traits_allocator_unique_ptr_Generator {
    #[inline]
    pub unsafe fn construct_9f2a(
        p1: allocator_unique_ptr_Generator,
        __p: *mut unique_ptr_Generator,
        __args: *mut unique_ptr_Generator,
    ) {
        __construct_at_7057(__p, __args);
    }
}

impl allocator_traits_allocator_unique_ptr_Mutator {
    #[inline]
    pub unsafe fn construct_64f4(
        p1: allocator_unique_ptr_Mutator,
        __p: *mut unique_ptr_Mutator,
        __args: *mut unique_ptr_Mutator,
    ) {
        __construct_at_20a5(__p, __args);
    }
}

impl allocator_traits_allocator_unique_ptr_Reducer {
    #[inline]
    pub unsafe fn construct_b74d(
        p1: allocator_unique_ptr_Reducer,
        __p: *mut unique_ptr_Reducer,
        __args: *mut unique_ptr_Reducer,
    ) {
        __construct_at_ef31(__p, __args);
    }
}

impl allocator_traits_allocator_unique_ptr_Worker {
    #[inline]
    pub unsafe fn construct_0415(
        p1: allocator_unique_ptr_Worker,
        __p: *mut unique_ptr_Worker,
        __args: *mut unique_ptr_Worker,
    ) {
        __construct_at_e4e5(__p, __args);
    }
}

impl allocator_traits_allocator_vector_ArgSpec_ptr {
    #[inline]
    pub unsafe fn construct_0696(
        p1: allocator_vector_ArgSpec_ptr,
        __p: *mut *mut vector_ArgSpec,
        __args: *mut vector_ArgSpec,
    ) {
        __construct_at_8d27(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_0e5a(
        p1: allocator_vector_ArgSpec_ptr,
        __p: *mut *mut vector_ArgSpec,
        __args: *mut vector_ArgSpec,
    ) {
        __construct_at_e0b5(__p, __args);
    }
}

impl allocator_traits_allocator_vector_ArgSpec {
    #[inline]
    pub unsafe fn construct_vector_ArgSpec_vector_ArgSpec_0(
        p1: allocator_vector_ArgSpec,
        __p: *mut vector_ArgSpec,
        __args: *mut vector_ArgSpec,
    ) {
        __construct_at_vector_ArgSpec_e8c9(__p, __args);
    }
}

impl allocator_traits_allocator_vector_Expression_ptr {
    #[inline]
    pub unsafe fn construct_75cb(
        p1: allocator_vector_Expression_ptr,
        __p: *mut vector_Expression_ptr,
        __args: *mut vector_Expression_ptr,
    ) {
        __construct_at_6279(__p, __args);
    }
}

impl allocator_traits_e592 {
    #[inline]
    pub unsafe fn construct_8388(
        p1: allocator_vector_Statement_ptr_ptr,
        __p: *mut *mut vector_Statement_ptr,
        __args: *mut vector_Statement_ptr,
    ) {
        __construct_at_79ee(__p, __args);
    }
}

impl allocator_traits_allocator_vector_Statement_ptr {
    #[inline]
    pub unsafe fn construct_vector_Statement_ptr_0(p1: allocator_vector_Statement_ptr, __p: *mut vector_Statement_ptr) {
        __construct_at_db64(__p);
    }

    #[inline]
    pub unsafe fn construct_3ceb(
        p1: allocator_vector_Statement_ptr,
        __p: *mut vector_Statement_ptr,
        __args: *const vector_Statement_ptr,
    ) {
        __construct_at_540e(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_5d48(
        p1: allocator_vector_Statement_ptr,
        __p: *mut vector_Statement_ptr,
        __args: *mut vector_Statement_ptr,
    ) {
        __construct_at_69cd(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_09f7(
        p1: allocator_vector_Statement_ptr,
        __p: *mut vector_Statement_ptr,
        __args: *mut vector_Statement_ptr,
    ) {
        __construct_at_cc90(__p, __args);
    }
}

impl allocator_traits_allocator_vector_usize {
    #[inline]
    pub unsafe fn construct_vector_usize_vector_usize_0(
        p1: allocator_vector_usize,
        __p: *mut vector_usize,
        __args: *mut vector_usize,
    ) {
        __construct_at_vector_usize_d04b(__p, __args);
    }
}

impl allocator_traits_allocator_u32 {
    #[inline]
    pub unsafe fn __Cr_construct_u32_u32_ref_0_allocator_u32_ref_u32_ptr_u32_ref_361_28b4d(
        p1: allocator_u32,
        __p: *mut u32,
        __args: u32,
    ) {
        __Cr___construct_at_u32_u32_ref_u32_ptr_u32_ptr_u32_ref_42_cb0cb(__p, __args);
    }
}

impl allocator_traits_allocator_FileResult {
    #[inline]
    pub unsafe fn destroy_FileResult_0(p1: allocator_FileResult, __p: *mut FileResult) { __destroy_at_FileResult(__p); }
}

impl allocator_traits_allocator_Hit {
    #[inline]
    pub unsafe fn destroy_Hit_0(p1: allocator_Hit, __p: *mut Hit) { __destroy_at_Hit(__p); }
}

impl allocator_traits_allocator_RarityState {
    #[inline]
    pub unsafe fn destroy_RarityState_0(p1: allocator_RarityState, __p: *mut RarityState) {
        __destroy_at_RarityState(__p);
    }
}

impl allocator_traits_allocator_Rule {
    #[inline]
    pub unsafe fn destroy_Rule_0(p1: allocator_Rule, __p: *mut Rule) { __destroy_at_Rule(__p); }
}

impl allocator_traits_allocator_AmplifyStrategyInfo {
    #[inline]
    pub unsafe fn destroy_AmplifyStrategyInfo_0(p1: allocator_AmplifyStrategyInfo, __p: *mut AmplifyStrategyInfo) {
        __destroy_at_AmplifyStrategyInfo(__p);
    }
}

impl allocator_traits_allocator_BuiltinGlobal {
    #[inline]
    pub unsafe fn destroy_BuiltinGlobal_0(p1: allocator_BuiltinGlobal, __p: *mut BuiltinGlobal) {
        __destroy_at_BuiltinGlobal(__p);
    }
}

impl allocator_traits_allocator_BuiltinType {
    #[inline]
    pub unsafe fn destroy_BuiltinType_0(p1: allocator_BuiltinType, __p: *mut BuiltinType) {
        __destroy_at_BuiltinType(__p);
    }
}

impl allocator_traits_allocator_DiscoveredApi {
    #[inline]
    pub unsafe fn destroy_DiscoveredApi_0(p1: allocator_DiscoveredApi, __p: *mut DiscoveredApi) {
        __destroy_at_DiscoveredApi(__p);
    }
}

impl allocator_traits_allocator_EnumList {
    #[inline]
    pub unsafe fn destroy_EnumList_0(p1: allocator_EnumList, __p: *mut EnumList) { __destroy_at_EnumList(__p); }
}

impl allocator_traits_allocator_ExploreArg {
    #[inline]
    pub unsafe fn destroy_ExploreArg_0(p1: allocator_ExploreArg, __p: *mut ExploreArg) { __destroy_at_ExploreArg(__p); }
}

impl allocator_traits_allocator_ExploreProbe {
    #[inline]
    pub unsafe fn destroy_ExploreProbe_0(p1: allocator_ExploreProbe, __p: *mut ExploreProbe) {
        __destroy_at_ExploreProbe(__p);
    }
}

impl allocator_traits_allocator_TargetFlagEntry {
    #[inline]
    pub unsafe fn destroy_TargetFlagEntry_0(p1: allocator_TargetFlagEntry, __p: *mut Fuzzer_TargetFlagEntry) {
        __destroy_at_TargetFlagEntry(__p);
    }
}

impl allocator_traits_allocator_GenContext {
    #[inline]
    pub unsafe fn destroy_GenContext_0(p1: allocator_GenContext, __p: *mut GenContext) { __destroy_at_GenContext(__p); }
}

impl allocator_traits_allocator_JsonValue {
    #[inline]
    pub unsafe fn destroy_JsonValue_0(p1: allocator_JsonValue, __p: *mut JsonValue) { __destroy_at_JsonValue(__p); }
}

impl allocator_traits_allocator_OptionsBag {
    #[inline]
    pub unsafe fn destroy_OptionsBag_0(p1: allocator_OptionsBag, __p: *mut OptionsBag) { __destroy_at_OptionsBag(__p); }
}

impl allocator_traits_allocator_WasmSignature {
    #[inline]
    pub unsafe fn destroy_WasmSignature_0(p1: allocator_WasmSignature, __p: *mut WasmSignature) {
        __destroy_at_WasmSignature(__p);
    }
}

impl allocator_traits_allocator_Binding {
    #[inline]
    pub unsafe fn destroy_Binding_0(p1: allocator_Binding, __p: *mut Binding) { __destroy_at_Binding(__p); }
}

impl allocator_traits_allocator_Scope {
    #[inline]
    pub unsafe fn destroy_Scope_0(p1: allocator_Scope, __p: *mut Scope) { __destroy_at_Scope(__p); }
}

impl allocator_traits_5da0 {
    #[inline]
    pub unsafe fn destroy_pair_const_string_Action_0(p1: allocator_e982, __p: *mut pair_const_string_Action) {
        __destroy_at_pair_const_string_Action(__p);
    }
}

impl allocator_traits_d695 {
    #[inline]
    pub unsafe fn destroy_82ee(p1: allocator_5b20, __p: *mut pair_const_string_view_BindingInfo) {
        __destroy_at_c91a(__p);
    }
}

impl allocator_traits_4ca0 {
    #[inline]
    pub unsafe fn destroy_pair_const_u32_vector_usize_0(p1: allocator_62ed, __p: *mut pair_const_u32_vector_usize) {
        __destroy_at_pair_const_u32_vector_usize(__p);
    }
}

impl allocator_traits_e724 {
    #[inline]
    pub unsafe fn destroy_pair_const_string_Entry_0(p1: allocator_4725, __p: *mut __Cr_pair_const_string_Entry_2a43b) {
        __Cr___destroy_at_pair_const_string_Entry_pair_const_string_Entry_ptr_57_72c0a(__p);
    }
}

impl allocator_traits_d823 {
    #[inline]
    pub unsafe fn destroy_pair_const_string_Entry_0(p1: allocator_6a3b, __p: *mut __Cr_pair_const_string_Entry_cdd78) {
        __Cr___destroy_at_pair_const_string_Entry_pair_const_string_Entry_ptr_57_358d2(__p);
    }
}

impl allocator_traits_6a76 {
    #[inline]
    pub unsafe fn destroy_pair_const_string_Entry_0(p1: allocator_2a65, __p: *mut __Cr_pair_const_string_Entry_90ce0) {
        __Cr___destroy_at_pair_const_string_Entry_pair_const_string_Entry_ptr_57_2f9e4(__p);
    }
}

impl allocator_traits_df7d {
    #[inline]
    pub unsafe fn destroy_695d(p1: allocator_2146, __p: *mut pair_const_string_map_string_usize) {
        __destroy_at_a3ec(__p);
    }
}

impl allocator_traits_20be {
    #[inline]
    pub unsafe fn destroy_pair_const_string_vector_Hit_0(p1: allocator_e372, __p: *mut pair_const_string_vector_Hit) {
        __destroy_at_pair_const_string_vector_Hit(__p);
    }
}

impl allocator_traits_6ed0 {
    #[inline]
    pub unsafe fn destroy_pair_const_usize_SignatureInfo_0(
        p1: allocator_07da,
        __p: *mut pair_const_usize_SignatureInfo,
    ) {
        __destroy_at_pair_const_usize_SignatureInfo(__p);
    }
}

impl allocator_traits_6708 {
    #[inline]
    pub unsafe fn destroy_pair_const_usize_vector_usize_0(p1: allocator_66a9, __p: *mut pair_const_usize_vector_usize) {
        __destroy_at_pair_const_usize_vector_usize(__p);
    }
}

impl allocator_traits_d7cb {
    #[inline]
    pub unsafe fn destroy_f68f(p1: allocator_8b30, __p: *mut pair_Scope_ptr_2fdb) { __destroy_at_d753(__p); }

    #[inline]
    pub unsafe fn destroy_766b(p1: allocator_8b30, __p: *mut pair_const_Scope_ptr_e19f) { __destroy_at_bec9(__p); }
}

impl allocator_traits_allocator_pair_string_JsonValue {
    #[inline]
    pub unsafe fn destroy_pair_string_JsonValue_0(
        p1: allocator_pair_string_JsonValue,
        __p: *mut pair_string_JsonValue,
    ) {
        __destroy_at_pair_string_JsonValue(__p);
    }
}

impl allocator_traits_allocator_ProgramPtr {
    #[inline]
    pub unsafe fn destroy_ProgramPtr_0(p1: allocator_ProgramPtr, __p: *mut ProgramPtr) { __destroy_at_ProgramPtr(__p); }
}

impl allocator_traits_allocator_unique_ptr_Generator {
    #[inline]
    pub unsafe fn destroy_unique_ptr_Generator_0(p1: allocator_unique_ptr_Generator, __p: *mut unique_ptr_Generator) {
        __destroy_at_unique_ptr_Generator(__p);
    }
}

impl allocator_traits_allocator_unique_ptr_Mutator {
    #[inline]
    pub unsafe fn destroy_unique_ptr_Mutator_0(p1: allocator_unique_ptr_Mutator, __p: *mut unique_ptr_Mutator) {
        __destroy_at_unique_ptr_Mutator(__p);
    }
}

impl allocator_traits_allocator_unique_ptr_Reducer {
    #[inline]
    pub unsafe fn destroy_unique_ptr_Reducer_0(p1: allocator_unique_ptr_Reducer, __p: *mut unique_ptr_Reducer) {
        __destroy_at_unique_ptr_Reducer(__p);
    }
}

impl allocator_traits_allocator_unique_ptr_Worker {
    #[inline]
    pub unsafe fn destroy_unique_ptr_Worker_0(p1: allocator_unique_ptr_Worker, __p: *mut unique_ptr_Worker) {
        __destroy_at_unique_ptr_Worker(__p);
    }
}

impl allocator_traits_allocator_vector_ArgSpec {
    #[inline]
    pub unsafe fn destroy_vector_ArgSpec_0(p1: allocator_vector_ArgSpec, __p: *mut vector_ArgSpec) {
        __destroy_at_vector_ArgSpec(__p);
    }
}

impl allocator_traits_allocator_vector_Expression_ptr {
    #[inline]
    pub unsafe fn destroy_vector_Expression_ptr_0(
        p1: allocator_vector_Expression_ptr,
        __p: *mut vector_Expression_ptr,
    ) {
        __destroy_at_vector_Expression_ptr(__p);
    }
}

impl allocator_traits_allocator_vector_Statement_ptr {
    #[inline]
    pub unsafe fn destroy_vector_Statement_ptr_0(p1: allocator_vector_Statement_ptr, __p: *mut vector_Statement_ptr) {
        __destroy_at_vector_Statement_ptr(__p);
    }
}

impl allocator_traits_allocator_vector_usize {
    #[inline]
    pub unsafe fn destroy_vector_usize_0(p1: allocator_vector_usize, __p: *mut vector_usize) {
        __destroy_at_vector_usize(__p);
    }
}

impl allocator_traits_allocator_Accessor {
    #[inline]
    pub unsafe fn max_size_allocator_Accessor_0(p1: allocator_Accessor) -> usize {
        usize::MAX / size_of::<GenReturnOverride_Accessor>()
    }
}

impl allocator_traits_allocator_Candidate {
    #[inline]
    pub unsafe fn max_size_allocator_Candidate_0(p1: allocator_Candidate) -> usize {
        usize::MAX / size_of::<CodeGen_BooleanMethodCall_Candidate>()
    }
}

impl allocator_traits_allocator_Receiver {
    #[inline]
    pub unsafe fn max_size_allocator_Receiver_0(p1: allocator_Receiver) -> usize {
        usize::MAX / size_of::<GenReturnOverride_Receiver>()
    }
}

impl allocator_traits_allocator_const_ViewInfo_ptr {
    #[inline]
    pub unsafe fn max_size_allocator_const_ViewInfo_ptr_0(p1: allocator_const_ViewInfo_ptr) -> usize {
        usize::MAX / size_of::<*const ViewInfo>()
    }
}

impl allocator_traits_58e9 {
    #[inline]
    pub unsafe fn max_size_ff84(p1: allocator_const_BuiltinGlobal_ptr) -> usize {
        usize::MAX / size_of::<*const BuiltinGlobal>()
    }
}

impl allocator_traits_allocator_const_Component_ptr {
    #[inline]
    pub unsafe fn max_size_allocator_const_Component_ptr_0(p1: allocator_const_Component_ptr) -> usize {
        usize::MAX / size_of::<*const Component>()
    }
}

impl allocator_traits_allocator_const_KnownKey_ptr {
    #[inline]
    pub unsafe fn max_size_allocator_const_KnownKey_ptr_0(p1: allocator_const_KnownKey_ptr) -> usize {
        usize::MAX / size_of::<*const KnownKey>()
    }
}

impl allocator_traits_allocator_const_PrivateName_ptr {
    #[inline]
    pub unsafe fn max_size_6d30(p1: allocator_const_PrivateName_ptr) -> usize {
        usize::MAX / size_of::<*const PrivateName>()
    }
}

impl allocator_traits_allocator_const_Program_ptr {
    #[inline]
    pub unsafe fn max_size_allocator_const_Program_ptr_0(p1: allocator_const_Program_ptr) -> usize {
        usize::MAX / size_of::<*const Program>()
    }
}

impl allocator_traits_allocator_const_Tunable_ptr {
    #[inline]
    pub unsafe fn max_size_allocator_const_Tunable_ptr_0(p1: allocator_const_Tunable_ptr) -> usize {
        usize::MAX / size_of::<*const Tunable>()
    }
}

impl allocator_traits_allocator_const_Variable_ptr {
    #[inline]
    pub unsafe fn max_size_allocator_const_Variable_ptr_0(p1: allocator_const_Variable_ptr) -> usize {
        usize::MAX / size_of::<*const Variable>()
    }
}

impl __Cr_allocator_traits_allocator_Slot_6f8a1 {
    #[inline]
    pub unsafe fn max_size_allocator_Slot_0(p1: __Cr_allocator_Slot_906d2) -> usize {
        usize::MAX / size_of::<ExpressionSimplifier_Slot>()
    }
}

impl allocator_traits_allocator_FakeComponent_ptr {
    #[inline]
    pub unsafe fn max_size_allocator_FakeComponent_ptr_0(p1: allocator_FakeComponent_ptr) -> usize {
        usize::MAX / size_of::<*mut FakeComponent>()
    }
}

impl allocator_traits_allocator_FileResult {
    #[inline]
    pub unsafe fn max_size_allocator_FileResult_0(p1: allocator_FileResult) -> usize {
        usize::MAX / size_of::<FileResult>()
    }
}

impl allocator_traits_allocator_Hit {
    #[inline]
    pub unsafe fn max_size_allocator_Hit_0(p1: allocator_Hit) -> usize { usize::MAX / size_of::<Hit>() }
}

impl allocator_traits_allocator_HostObject {
    #[inline]
    pub unsafe fn max_size_allocator_HostObject_0(p1: allocator_HostObject) -> usize {
        usize::MAX / size_of::<HostObject>()
    }
}

impl allocator_traits_allocator_Param {
    #[inline]
    pub unsafe fn max_size_allocator_Param_0(p1: allocator_Param) -> usize { usize::MAX / size_of::<Param>() }
}

impl allocator_traits_allocator_Entry {
    #[inline]
    pub unsafe fn max_size_allocator_Entry_0(p1: allocator_Entry) -> usize {
        usize::MAX / size_of::<RarityState_Entry>()
    }
}

impl allocator_traits_allocator_Rule {
    #[inline]
    pub unsafe fn max_size_allocator_Rule_0(p1: allocator_Rule) -> usize { usize::MAX / size_of::<Rule>() }
}

impl allocator_traits_allocator_ViewInfo {
    #[inline]
    pub unsafe fn max_size_allocator_ViewInfo_0(p1: allocator_ViewInfo) -> usize { usize::MAX / size_of::<ViewInfo>() }
}

impl allocator_traits_allocator_Global {
    #[inline]
    pub unsafe fn max_size_allocator_Global_0(p1: allocator_Global) -> usize {
        usize::MAX / size_of::<WasmBuilder_Global>()
    }
}

impl allocator_traits_allocator_AmplifyStrategyInfo {
    #[inline]
    pub unsafe fn max_size_allocator_AmplifyStrategyInfo_0(p1: allocator_AmplifyStrategyInfo) -> usize {
        usize::MAX / size_of::<AmplifyStrategyInfo>()
    }
}

impl allocator_traits_allocator_ApiGenerator {
    #[inline]
    pub unsafe fn max_size_allocator_ApiGenerator_0(p1: allocator_ApiGenerator) -> usize {
        usize::MAX / size_of::<ApiGenerator>()
    }
}

impl allocator_traits_allocator_ArgSpec {
    #[inline]
    pub unsafe fn max_size_allocator_ArgSpec_0(p1: allocator_ArgSpec) -> usize { usize::MAX / size_of::<ArgSpec>() }
}

impl allocator_traits_allocator_MemberSlot {
    #[inline]
    pub unsafe fn max_size_allocator_MemberSlot_0(p1: allocator_MemberSlot) -> usize {
        usize::MAX / size_of::<Builder_MemberSlot>()
    }
}

impl __Cr_allocator_traits_allocator_Slot_7cb2d {
    #[inline]
    pub unsafe fn max_size_allocator_Slot_0(p1: __Cr_allocator_Slot_d3b06) -> usize {
        usize::MAX / size_of::<Builder_Slot>()
    }
}

impl allocator_traits_allocator_BuiltinFunction {
    #[inline]
    pub unsafe fn max_size_allocator_BuiltinFunction_0(p1: allocator_BuiltinFunction) -> usize {
        usize::MAX / size_of::<BuiltinFunction>()
    }
}

impl allocator_traits_allocator_BuiltinGlobal {
    #[inline]
    pub unsafe fn max_size_allocator_BuiltinGlobal_0(p1: allocator_BuiltinGlobal) -> usize {
        usize::MAX / size_of::<BuiltinGlobal>()
    }
}

impl allocator_traits_allocator_BuiltinType {
    #[inline]
    pub unsafe fn max_size_allocator_BuiltinType_0(p1: allocator_BuiltinType) -> usize {
        usize::MAX / size_of::<BuiltinType>()
    }
}

impl allocator_traits_allocator_CaptureTrigger {
    #[inline]
    pub unsafe fn max_size_allocator_CaptureTrigger_0(p1: allocator_CaptureTrigger) -> usize {
        usize::MAX / size_of::<CaptureTrigger>()
    }
}

impl allocator_traits_allocator_Member {
    #[inline]
    pub unsafe fn max_size_allocator_Member_0(p1: allocator_Member) -> usize {
        usize::MAX / size_of::<ClassMemberPlan_Member>()
    }
}

impl allocator_traits_allocator_Region {
    #[inline]
    pub unsafe fn max_size_allocator_Region_0(p1: allocator_Region) -> usize {
        usize::MAX / size_of::<CoverageMap_Region>()
    }
}

impl allocator_traits_allocator_WatchRun {
    #[inline]
    pub unsafe fn max_size_allocator_WatchRun_0(p1: allocator_WatchRun) -> usize {
        usize::MAX / size_of::<CoverageMap_WatchRun>()
    }
}

impl allocator_traits_allocator_DiscoveredApi {
    #[inline]
    pub unsafe fn max_size_allocator_DiscoveredApi_0(p1: allocator_DiscoveredApi) -> usize {
        usize::MAX / size_of::<DiscoveredApi>()
    }
}

impl allocator_traits_allocator_DiscoveredMember {
    #[inline]
    pub unsafe fn max_size_allocator_DiscoveredMember_0(p1: allocator_DiscoveredMember) -> usize {
        usize::MAX / size_of::<DiscoveredMember>()
    }
}

impl allocator_traits_allocator_EnumList {
    #[inline]
    pub unsafe fn max_size_allocator_EnumList_0(p1: allocator_EnumList) -> usize { usize::MAX / size_of::<EnumList>() }
}

impl allocator_traits_772d {
    #[inline]
    pub unsafe fn max_size_eaec(p1: allocator_DiscoveredSignatureEntry) -> usize {
        usize::MAX / size_of::<Environment_DiscoveredSignatureEntry>()
    }
}

impl allocator_traits_allocator_ExploreArg {
    #[inline]
    pub unsafe fn max_size_allocator_ExploreArg_0(p1: allocator_ExploreArg) -> usize {
        usize::MAX / size_of::<ExploreArg>()
    }
}

impl allocator_traits_allocator_ExploreProbe {
    #[inline]
    pub unsafe fn max_size_allocator_ExploreProbe_0(p1: allocator_ExploreProbe) -> usize {
        usize::MAX / size_of::<ExploreProbe>()
    }
}

impl allocator_traits_allocator_TargetFlagEntry {
    #[inline]
    pub unsafe fn max_size_allocator_TargetFlagEntry_0(p1: allocator_TargetFlagEntry) -> usize {
        usize::MAX / size_of::<Fuzzer_TargetFlagEntry>()
    }
}

impl allocator_traits_allocator_GenContext {
    #[inline]
    pub unsafe fn max_size_allocator_GenContext_0(p1: allocator_GenContext) -> usize {
        usize::MAX / size_of::<GenContext>()
    }
}

impl allocator_traits_allocator_Generator_ptr {
    #[inline]
    pub unsafe fn max_size_allocator_Generator_ptr_0(p1: allocator_Generator_ptr) -> usize {
        usize::MAX / size_of::<*mut Generator>()
    }
}

impl allocator_traits_allocator_JsType {
    #[inline]
    pub unsafe fn max_size_allocator_JsType_0(p1: allocator_JsType) -> usize { usize::MAX / size_of::<JsType>() }
}

impl allocator_traits_allocator_JsonValue {
    #[inline]
    pub unsafe fn max_size_allocator_JsonValue_0(p1: allocator_JsonValue) -> usize {
        usize::MAX / size_of::<JsonValue>()
    }
}

impl allocator_traits_allocator_KnownKey {
    #[inline]
    pub unsafe fn max_size_allocator_KnownKey_0(p1: allocator_KnownKey) -> usize { usize::MAX / size_of::<KnownKey>() }
}

impl allocator_traits_allocator_Mutator_ptr {
    #[inline]
    pub unsafe fn max_size_allocator_Mutator_ptr_0(p1: allocator_Mutator_ptr) -> usize {
        usize::MAX / size_of::<*mut Mutator>()
    }
}

impl allocator_traits_allocator_NativeFunction {
    #[inline]
    pub unsafe fn max_size_allocator_NativeFunction_0(p1: allocator_NativeFunction) -> usize {
        usize::MAX / size_of::<NativeFunction>()
    }
}

impl allocator_traits_allocator_OptionKey {
    #[inline]
    pub unsafe fn max_size_allocator_OptionKey_0(p1: allocator_OptionKey) -> usize {
        usize::MAX / size_of::<OptionKey>()
    }
}

impl allocator_traits_allocator_OptionsBag {
    #[inline]
    pub unsafe fn max_size_allocator_OptionsBag_0(p1: allocator_OptionsBag) -> usize {
        usize::MAX / size_of::<OptionsBag>()
    }
}

impl allocator_traits_allocator_ParamSpec {
    #[inline]
    pub unsafe fn max_size_allocator_ParamSpec_0(p1: allocator_ParamSpec) -> usize {
        usize::MAX / size_of::<ParamSpec>()
    }
}

impl allocator_traits_allocator_PrivateName {
    #[inline]
    pub unsafe fn max_size_allocator_PrivateName_0(p1: allocator_PrivateName) -> usize {
        usize::MAX / size_of::<PrivateName>()
    }
}

impl allocator_traits_allocator_Reducer_ptr {
    #[inline]
    pub unsafe fn max_size_allocator_Reducer_ptr_0(p1: allocator_Reducer_ptr) -> usize {
        usize::MAX / size_of::<*mut Reducer>()
    }
}

impl allocator_traits_allocator_ShapesGenerator {
    #[inline]
    pub unsafe fn max_size_allocator_ShapesGenerator_0(p1: allocator_ShapesGenerator) -> usize {
        usize::MAX / size_of::<ShapesGenerator>()
    }
}

impl allocator_traits_allocator_Tunable_ptr {
    #[inline]
    pub unsafe fn max_size_allocator_Tunable_ptr_0(p1: allocator_Tunable_ptr) -> usize {
        usize::MAX / size_of::<*mut Tunable>()
    }
}

impl allocator_traits_allocator_Variable {
    #[inline]
    pub unsafe fn max_size_allocator_Variable_0(p1: allocator_Variable) -> usize { usize::MAX / size_of::<Variable>() }
}

impl allocator_traits_allocator_WasmSignature {
    #[inline]
    pub unsafe fn max_size_allocator_WasmSignature_0(p1: allocator_WasmSignature) -> usize {
        usize::MAX / size_of::<WasmSignature>()
    }
}

impl allocator_traits_allocator_WasmType {
    #[inline]
    pub unsafe fn max_size_allocator_WasmType_0(p1: allocator_WasmType) -> usize { usize::MAX / size_of::<WasmType>() }
}

impl allocator_traits_allocator_Destructor {
    #[inline]
    pub unsafe fn max_size_allocator_Destructor_0(p1: allocator_Destructor) -> usize {
        usize::MAX / size_of::<Arena_Destructor>()
    }
}

impl allocator_traits_allocator_Segment {
    #[inline]
    pub unsafe fn max_size_allocator_Segment_0(p1: allocator_Segment) -> usize {
        usize::MAX / size_of::<Arena_Segment>()
    }
}

impl allocator_traits_allocator_Binding_ptr {
    #[inline]
    pub unsafe fn max_size_allocator_Binding_ptr_0(p1: allocator_Binding_ptr) -> usize {
        usize::MAX / size_of::<*mut Binding>()
    }
}

impl allocator_traits_allocator_Binding {
    #[inline]
    pub unsafe fn max_size_allocator_Binding_0(p1: allocator_Binding) -> usize { usize::MAX / size_of::<Binding>() }
}

impl allocator_traits_allocator_Expression_ptr {
    #[inline]
    pub unsafe fn max_size_allocator_Expression_ptr_0(p1: allocator_Expression_ptr) -> usize {
        usize::MAX / size_of::<*mut Expression>()
    }
}

impl allocator_traits_allocator_Identifier_ptr {
    #[inline]
    pub unsafe fn max_size_allocator_Identifier_ptr_0(p1: allocator_Identifier_ptr) -> usize {
        usize::MAX / size_of::<*mut Identifier>()
    }
}

impl allocator_traits_allocator_Node_ptr {
    #[inline]
    pub unsafe fn max_size_allocator_Node_ptr_0(p1: allocator_Node_ptr) -> usize { usize::MAX / size_of::<*mut Node>() }
}

impl allocator_traits_allocator_NodeSpan {
    #[inline]
    pub unsafe fn max_size_allocator_NodeSpan_0(p1: allocator_NodeSpan) -> usize { usize::MAX / size_of::<NodeSpan>() }
}

impl allocator_traits_allocator_FunctionState {
    #[inline]
    pub unsafe fn max_size_allocator_FunctionState_0(p1: allocator_FunctionState) -> usize {
        usize::MAX / size_of::<Parser_FunctionState>()
    }
}

impl allocator_traits_allocator_Scope_ptr {
    #[inline]
    pub unsafe fn max_size_allocator_Scope_ptr_0(p1: allocator_Scope_ptr) -> usize {
        usize::MAX / size_of::<*mut Scope>()
    }
}

impl allocator_traits_allocator_Scope {
    #[inline]
    pub unsafe fn max_size_allocator_Scope_0(p1: allocator_Scope) -> usize { usize::MAX / size_of::<Scope>() }
}

impl allocator_traits_allocator_AnnexBFunction {
    #[inline]
    pub unsafe fn max_size_allocator_AnnexBFunction_0(p1: allocator_AnnexBFunction) -> usize {
        usize::MAX / size_of::<ScopeBuilder_AnnexBFunction>()
    }
}

impl allocator_traits_allocator_PendingReference {
    #[inline]
    pub unsafe fn max_size_allocator_PendingReference_0(p1: allocator_PendingReference) -> usize {
        usize::MAX / size_of::<ScopeBuilder_PendingReference>()
    }
}

impl allocator_traits_allocator_Statement_ptr {
    #[inline]
    pub unsafe fn max_size_allocator_Statement_ptr_0(p1: allocator_Statement_ptr) -> usize {
        usize::MAX / size_of::<*mut Statement>()
    }
}

impl allocator_traits_allocator_SwitchCase_ptr {
    #[inline]
    pub unsafe fn max_size_allocator_SwitchCase_ptr_0(p1: allocator_SwitchCase_ptr) -> usize {
        usize::MAX / size_of::<*mut SwitchCase>()
    }
}

impl allocator_traits_allocator_TemplateElement_ptr {
    #[inline]
    pub unsafe fn max_size_allocator_TemplateElement_ptr_0(p1: allocator_TemplateElement_ptr) -> usize {
        usize::MAX / size_of::<*mut TemplateElement>()
    }
}

impl allocator_traits_allocator_VariableDeclarator_ptr {
    #[inline]
    pub unsafe fn max_size_e3ee(p1: allocator_VariableDeclarator_ptr) -> usize {
        usize::MAX / size_of::<*mut VariableDeclarator>()
    }
}

impl allocator_traits_5bd5 {
    #[inline]
    pub unsafe fn max_size_9eba(p1: allocator_2a07) -> usize {
        usize::MAX / size_of::<__hash_node_const_Identifier_ptr_void_ptr>()
    }
}

impl allocator_traits_1b6b {
    #[inline]
    pub unsafe fn max_size_d8db(p1: allocator_a2b0) -> usize {
        usize::MAX / size_of::<__hash_node_Statement_ptr_void_ptr>()
    }
}

impl allocator_traits_5da0 {
    #[inline]
    pub unsafe fn max_size_6fe7(p1: allocator_e982) -> usize { usize::MAX / size_of::<__hash_node_2135>() }
}

impl allocator_traits_d695 {
    #[inline]
    pub unsafe fn max_size_79e3(p1: allocator_5b20) -> usize { usize::MAX / size_of::<__hash_node_bf56>() }
}

impl allocator_traits_5772 {
    #[inline]
    pub unsafe fn max_size_1df4(p1: allocator_a261) -> usize { usize::MAX / size_of::<__hash_node_425e>() }
}

impl allocator_traits_4ca0 {
    #[inline]
    pub unsafe fn max_size_5749(p1: allocator_62ed) -> usize { usize::MAX / size_of::<__hash_node_b13c>() }
}

impl allocator_traits_4836 {
    #[inline]
    pub unsafe fn max_size_0104(p1: allocator_2a91) -> usize { usize::MAX / size_of::<__hash_node_5706>() }
}

impl allocator_traits_ebc2 {
    #[inline]
    pub unsafe fn max_size_3a60(p1: allocator_339c) -> usize { usize::MAX / size_of::<*mut __hash_node_base_022f>() }
}

impl allocator_traits_9c10 {
    #[inline]
    pub unsafe fn max_size_341a(p1: allocator_ce58) -> usize { usize::MAX / size_of::<*mut __hash_node_base_04d4>() }
}

impl allocator_traits_66f4 {
    #[inline]
    pub unsafe fn max_size_04e3(p1: allocator_9f25) -> usize { usize::MAX / size_of::<*mut __hash_node_base_7f0f>() }
}

impl allocator_traits_0642 {
    #[inline]
    pub unsafe fn max_size_d9e4(p1: allocator_437f) -> usize { usize::MAX / size_of::<*mut __hash_node_base_95dd>() }
}

impl allocator_traits_d059 {
    #[inline]
    pub unsafe fn max_size_2068(p1: allocator_53bf) -> usize { usize::MAX / size_of::<*mut __hash_node_base_8948>() }
}

impl allocator_traits_74c2 {
    #[inline]
    pub unsafe fn max_size_e85f(p1: allocator_9f38) -> usize { usize::MAX / size_of::<*mut __hash_node_base_da79>() }
}

impl allocator_traits_6470 {
    #[inline]
    pub unsafe fn max_size_c04d(p1: allocator_d109) -> usize { usize::MAX / size_of::<*mut __hash_node_base_b30a>() }
}

impl allocator_traits_ca09 {
    #[inline]
    pub unsafe fn max_size_e6a0(p1: allocator_44b7) -> usize {
        usize::MAX / size_of::<__shared_ptr_emplace_RarityState_a663>()
    }
}

impl allocator_traits_e724 {
    #[inline]
    pub unsafe fn max_size_4e89(p1: allocator_4725) -> usize { usize::MAX / size_of::<__tree_node_3dba>() }
}

impl allocator_traits_d823 {
    #[inline]
    pub unsafe fn max_size_3461(p1: allocator_6a3b) -> usize { usize::MAX / size_of::<__tree_node_a8e6>() }
}

impl allocator_traits_6a76 {
    #[inline]
    pub unsafe fn max_size_f56c(p1: allocator_2a65) -> usize { usize::MAX / size_of::<__tree_node_39d4>() }
}

impl allocator_traits_df7d {
    #[inline]
    pub unsafe fn max_size_3125(p1: allocator_2146) -> usize { usize::MAX / size_of::<__tree_node_baff>() }
}

impl allocator_traits_20be {
    #[inline]
    pub unsafe fn max_size_e422(p1: allocator_e372) -> usize { usize::MAX / size_of::<__tree_node_2050>() }
}

impl allocator_traits_f528 {
    #[inline]
    pub unsafe fn max_size_8f9c(p1: allocator_ae49) -> usize { usize::MAX / size_of::<__tree_node_f73e>() }
}

impl allocator_traits_6ed0 {
    #[inline]
    pub unsafe fn max_size_fb34(p1: allocator_07da) -> usize { usize::MAX / size_of::<__tree_node_87f1>() }
}

impl allocator_traits_6708 {
    #[inline]
    pub unsafe fn max_size_31be(p1: allocator_66a9) -> usize { usize::MAX / size_of::<__tree_node_2f8d>() }
}

impl allocator_traits_48cb {
    #[inline]
    pub unsafe fn max_size_f4d7(p1: allocator_ab0e) -> usize { usize::MAX / size_of::<pair_d135>() }
}

impl allocator_traits_573f {
    #[inline]
    pub unsafe fn max_size_9aa8(p1: allocator_pair_Slot_Statement_ptr) -> usize {
        usize::MAX / size_of::<pair_Slot_Statement_ptr>()
    }
}

impl allocator_traits_allocator_pair_string_JsonValue {
    #[inline]
    pub unsafe fn max_size_2603(p1: allocator_pair_string_JsonValue) -> usize {
        usize::MAX / size_of::<pair_string_JsonValue>()
    }
}

impl allocator_traits_allocator_pair_string_view_bool {
    #[inline]
    pub unsafe fn max_size_2ee1(p1: allocator_pair_string_view_bool) -> usize {
        usize::MAX / size_of::<pair_string_view_bool>()
    }
}

impl allocator_traits_allocator_pair_string_view_i32 {
    #[inline]
    pub unsafe fn max_size_allocator_pair_string_view_i32_0(p1: allocator_pair_string_view_i32) -> usize {
        usize::MAX / size_of::<pair_string_view_i32>()
    }
}

impl allocator_traits_a587 {
    #[inline]
    pub unsafe fn max_size_e7cd(p1: allocator_pair_string_view_Expression_ptr) -> usize {
        usize::MAX / size_of::<pair_string_view_Expression_ptr>()
    }
}

impl allocator_traits_d00c {
    #[inline]
    pub unsafe fn max_size_ee71(p1: allocator_pair_string_view_string_view) -> usize {
        usize::MAX / size_of::<pair_string_view_string_view>()
    }
}

impl allocator_traits_allocator_pair_u32_f64 {
    #[inline]
    pub unsafe fn max_size_allocator_pair_u32_f64_0(p1: allocator_pair_u32_f64) -> usize {
        usize::MAX / size_of::<pair_u32_f64>()
    }
}

impl allocator_traits_allocator_ProgramPtr {
    #[inline]
    pub unsafe fn max_size_allocator_ProgramPtr_0(p1: allocator_ProgramPtr) -> usize {
        usize::MAX / size_of::<ProgramPtr>()
    }
}

impl allocator_traits_allocator_string_ptr {
    #[inline]
    pub unsafe fn __Cr_max_size_allocator_string_ptr_0_allocator_string_ptr_ref_385_7d98b(
        p1: allocator_string_ptr,
    ) -> usize {
        usize::MAX / size_of::<*mut string>()
    }
}

impl allocator_traits_allocator_unique_ptr_Generator {
    #[inline]
    pub unsafe fn max_size_allocator_unique_ptr_Generator_0(p1: allocator_unique_ptr_Generator) -> usize {
        usize::MAX / size_of::<unique_ptr_Generator>()
    }
}

impl allocator_traits_allocator_unique_ptr_Mutator {
    #[inline]
    pub unsafe fn max_size_allocator_unique_ptr_Mutator_0(p1: allocator_unique_ptr_Mutator) -> usize {
        usize::MAX / size_of::<unique_ptr_Mutator>()
    }
}

impl allocator_traits_allocator_unique_ptr_Reducer {
    #[inline]
    pub unsafe fn max_size_allocator_unique_ptr_Reducer_0(p1: allocator_unique_ptr_Reducer) -> usize {
        usize::MAX / size_of::<unique_ptr_Reducer>()
    }
}

impl allocator_traits_allocator_unique_ptr_Worker {
    #[inline]
    pub unsafe fn max_size_allocator_unique_ptr_Worker_0(p1: allocator_unique_ptr_Worker) -> usize {
        usize::MAX / size_of::<unique_ptr_Worker>()
    }
}

impl allocator_traits_allocator_vector_ArgSpec_ptr {
    #[inline]
    pub unsafe fn max_size_allocator_vector_ArgSpec_ptr_0(p1: allocator_vector_ArgSpec_ptr) -> usize {
        usize::MAX / size_of::<*mut vector_ArgSpec>()
    }
}

impl allocator_traits_allocator_vector_ArgSpec {
    #[inline]
    pub unsafe fn max_size_allocator_vector_ArgSpec_0(p1: allocator_vector_ArgSpec) -> usize {
        usize::MAX / size_of::<vector_ArgSpec>()
    }
}

impl allocator_traits_allocator_vector_Expression_ptr {
    #[inline]
    pub unsafe fn max_size_559e(p1: allocator_vector_Expression_ptr) -> usize {
        usize::MAX / size_of::<vector_Expression_ptr>()
    }
}

impl allocator_traits_e592 {
    #[inline]
    pub unsafe fn max_size_ca8d(p1: allocator_vector_Statement_ptr_ptr) -> usize {
        usize::MAX / size_of::<*mut vector_Statement_ptr>()
    }
}

impl allocator_traits_allocator_vector_Statement_ptr {
    #[inline]
    pub unsafe fn max_size_allocator_vector_Statement_ptr_0(p1: allocator_vector_Statement_ptr) -> usize {
        usize::MAX / size_of::<vector_Statement_ptr>()
    }
}

impl allocator_traits_allocator_vector_usize {
    #[inline]
    pub unsafe fn max_size_allocator_vector_usize_0(p1: allocator_vector_usize) -> usize {
        usize::MAX / size_of::<vector_usize>()
    }
}

impl allocator_traits_allocator_BuiltinFunction {
    #[inline]
    pub unsafe fn select_on_container_copy_construction_allocator_BuiltinFunction_0(
        __a: allocator_BuiltinFunction,
    ) -> allocator_BuiltinFunction {
        __a
    }
}

impl allocator_traits_allocator_CaptureTrigger {
    #[inline]
    pub unsafe fn select_on_container_copy_construction_allocator_CaptureTrigger_0(
        __a: allocator_CaptureTrigger,
    ) -> allocator_CaptureTrigger {
        __a
    }
}

impl allocator_traits_allocator_Generator_ptr {
    #[inline]
    pub unsafe fn select_on_container_copy_construction_allocator_Generator_ptr_0(
        __a: allocator_Generator_ptr,
    ) -> allocator_Generator_ptr {
        __a
    }
}

impl allocator_traits_allocator_JsonValue {
    #[inline]
    pub unsafe fn select_on_container_copy_construction_allocator_JsonValue_0(
        __a: allocator_JsonValue,
    ) -> allocator_JsonValue {
        __a
    }
}

impl allocator_traits_allocator_ParamSpec {
    #[inline]
    pub unsafe fn select_on_container_copy_construction_allocator_ParamSpec_0(
        __a: allocator_ParamSpec,
    ) -> allocator_ParamSpec {
        __a
    }
}

impl allocator_traits_allocator_PrivateName {
    #[inline]
    pub unsafe fn select_on_container_copy_construction_allocator_PrivateName_0(
        __a: allocator_PrivateName,
    ) -> allocator_PrivateName {
        __a
    }
}

impl allocator_traits_allocator_Variable {
    #[inline]
    pub unsafe fn select_on_container_copy_construction_allocator_Variable_0(
        __a: allocator_Variable,
    ) -> allocator_Variable {
        __a
    }
}

impl allocator_traits_allocator_WasmType {
    #[inline]
    pub unsafe fn select_on_container_copy_construction_allocator_WasmType_0(
        __a: allocator_WasmType,
    ) -> allocator_WasmType {
        __a
    }
}

impl allocator_traits_allocator_Expression_ptr {
    #[inline]
    pub unsafe fn select_on_container_copy_construction_allocator_Expression_ptr_0(
        __a: allocator_Expression_ptr,
    ) -> allocator_Expression_ptr {
        __a
    }
}

impl allocator_traits_allocator_Node_ptr {
    #[inline]
    pub unsafe fn select_on_container_copy_construction_allocator_Node_ptr_0(
        __a: allocator_Node_ptr,
    ) -> allocator_Node_ptr {
        __a
    }
}

impl allocator_traits_allocator_Statement_ptr {
    #[inline]
    pub unsafe fn select_on_container_copy_construction_allocator_Statement_ptr_0(
        __a: allocator_Statement_ptr,
    ) -> allocator_Statement_ptr {
        __a
    }
}

impl allocator_traits_allocator_SwitchCase_ptr {
    #[inline]
    pub unsafe fn select_on_container_copy_construction_allocator_SwitchCase_ptr_0(
        __a: allocator_SwitchCase_ptr,
    ) -> allocator_SwitchCase_ptr {
        __a
    }
}

impl allocator_traits_allocator_TemplateElement_ptr {
    #[inline]
    pub unsafe fn select_on_container_copy_construction_allocator_TemplateElement_ptr_0(
        __a: allocator_TemplateElement_ptr,
    ) -> allocator_TemplateElement_ptr {
        __a
    }
}

impl allocator_traits_allocator_VariableDeclarator_ptr {
    #[inline]
    pub unsafe fn select_on_container_copy_construction_7ae0(
        __a: allocator_VariableDeclarator_ptr,
    ) -> allocator_VariableDeclarator_ptr {
        __a
    }
}

impl allocator_traits_allocator_pair_string_JsonValue {
    #[inline]
    pub unsafe fn select_on_container_copy_construction_3c25(
        __a: allocator_pair_string_JsonValue,
    ) -> allocator_pair_string_JsonValue {
        __a
    }
}

impl allocator_traits_allocator_pair_string_string {
    #[inline]
    pub unsafe fn select_on_container_copy_construction_allocator_pair_string_string_0(
        __a: allocator_pair_string_string,
    ) -> allocator_pair_string_string {
        __a
    }
}

impl allocator_traits_allocator_ProgramPtr {
    #[inline]
    pub unsafe fn select_on_container_copy_construction_allocator_ProgramPtr_0(
        __a: allocator_ProgramPtr,
    ) -> allocator_ProgramPtr {
        __a
    }
}

impl allocator_traits_allocator_string_view {
    #[inline]
    pub unsafe fn select_on_container_copy_construction_allocator_string_view_0(
        __a: allocator_string_view,
    ) -> allocator_string_view {
        __a
    }
}
