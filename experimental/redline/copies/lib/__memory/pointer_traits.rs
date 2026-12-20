// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__memory/pointer_traits.h

use crate::experimental::redline::base::json_parser::JsonValue;
use crate::experimental::redline::commands::roundtrip_command::FileResult;
use crate::experimental::redline::commands::selftest_selection::{FakeComponent, UngeneratedKind};
use crate::experimental::redline::copies::lib::__hash_table::{
    __hash_node_2135, __hash_node_b13c, __hash_node_base_022f, __hash_node_base_04d4, __hash_node_base_7f0f,
    __hash_node_base_95dd, __hash_node_base_b30a, __hash_node_base_da79, __hash_node_bf56,
};
use crate::experimental::redline::copies::lib::__iterator::wrap_iter::{
    __Cr___wrap_iter_Tunable_ptr_ptr_cd559, __wrap_iter_Binding_ptr_ptr, __wrap_iter_BuiltinFunction_ptr,
    __wrap_iter_Expression_ptr_ptr, __wrap_iter_Generator_ptr_ptr, __wrap_iter_Identifier_ptr_ptr,
    __wrap_iter_JsType_ptr, __wrap_iter_KnownKey_ptr, __wrap_iter_Node_ptr_ptr, __wrap_iter_PrivateName_ptr,
    __wrap_iter_Statement_ptr_ptr, __wrap_iter_SwitchCase_ptr_ptr, __wrap_iter_VariableDeclarator_ptr_ptr,
    __wrap_iter_Variable_ptr, __wrap_iter_WasmType_ptr, __wrap_iter_const_Member_ptr, __wrap_iter_const_ParamSpec_ptr,
    __wrap_iter_const_PrivateName_ptr, __wrap_iter_const_Statement_ptr_ptr, __wrap_iter_const_Tunable_ptr_ptr,
    __wrap_iter_pair_Slot_Statement_ptr_ptr, __wrap_iter_vector_usize_ptr,
};
use crate::experimental::redline::copies::lib::__memory::shared_ptr::{
    ProgramPtr, __shared_ptr_emplace_RarityState_a663, __shared_ptr_pointer_Program_ptr_214f,
};
use crate::experimental::redline::copies::lib::__memory::unique_ptr::{
    unique_ptr_Generator, unique_ptr_Mutator, unique_ptr_Reducer, unique_ptr_Worker,
};
use crate::experimental::redline::copies::lib::__tree::{
    __tree_node_2050, __tree_node_2f8d, __tree_node_39d4, __tree_node_3dba, __tree_node_87f1, __tree_node_a8e6,
    __tree_node_baff, __tree_node_f73e,
};
use crate::experimental::redline::copies::lib::__utility::pair::{
    __Cr_pair_const_string_Entry_2a43b, __Cr_pair_const_string_Entry_90ce0, __Cr_pair_const_string_Entry_cdd78,
    pair_Slot_Statement_ptr, pair_const_string_Action, pair_const_string_map_string_usize,
    pair_const_string_vector_Hit, pair_const_string_view_BindingInfo, pair_const_string_view_i32,
    pair_const_u32_vector_usize, pair_const_usize_SignatureInfo, pair_d135, pair_string_JsonValue,
    pair_string_view_Expression_ptr, pair_string_view_bool, pair_string_view_i32, pair_u32_f64,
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
use crate::lib::__atomic::atomic::atomic_usize;
use crate::lib::__memory::pointer_traits::{
    pointer_traits_1a38, pointer_traits___tree_node_base_void_ptr_ptr, pointer_traits_ee1e,
};
use crate::lib::__tree::{__tree_end_node___tree_node_base_void_ptr_ptr, __tree_node_base_void_ptr};
use crate::lib::__utility::pair::{pair_const_string_string, pair_const_string_usize};
use crate::lib::__vector::vector::vector_usize;
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::src::copies::lib::__iterator::wrap_iter::__wrap_iter_string_view_ptr;
use crate::src::copies::lib::__memory::pointer_traits::__to_address_string_view;
use crate::src::copies::lib::__utility::pair::{pair_const_u32_i32, pair_string_view_string_view, pair_u32_u32};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_65e8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_beea {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_dbb2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_8bf8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_0102 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_e0a1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_fb33 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_e6ec {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_d162 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_0355 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_56c4 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_a5e7 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_24f2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_2a4d {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_f5e3 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_a7cf {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_7861 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_df28 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_c034 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_1a83 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_e6c7 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_pair_const_string_Action_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_17cc {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_pair_const_string_vector_Hit_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_pair_const_string_view_i32_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_4fdc {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_pair_const_u32_i32_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_pair_const_u32_vector_usize_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_5248 {
    pub _empty: u8,
}

impl pointer_traits_65e8 {
    #[inline]
    pub unsafe fn pointer_to(
        __r: *const __Cr_pair_const_string_Entry_2a43b,
    ) -> *const __Cr_pair_const_string_Entry_2a43b {
        __r
    }
}

impl pointer_traits_beea {
    #[inline]
    pub unsafe fn pointer_to(
        __r: *const __Cr_pair_const_string_Entry_cdd78,
    ) -> *const __Cr_pair_const_string_Entry_cdd78 {
        __r
    }
}

impl pointer_traits_dbb2 {
    #[inline]
    pub unsafe fn pointer_to(
        __r: *const __Cr_pair_const_string_Entry_90ce0,
    ) -> *const __Cr_pair_const_string_Entry_90ce0 {
        __r
    }
}

impl pointer_traits_1a38 {
    #[inline]
    pub unsafe fn __Cr_pointer_to_pair_const_string_string_ref_90b26(
        __r: *const pair_const_string_string,
    ) -> *const pair_const_string_string {
        __r
    }
}

impl pointer_traits_8bf8 {
    #[inline]
    pub unsafe fn pointer_to(__r: *const pair_const_string_usize) -> *const pair_const_string_usize { __r }
}

impl pointer_traits_0102 {
    #[inline]
    pub unsafe fn pointer_to(__r: *const pair_const_u32_vector_usize) -> *const pair_const_u32_vector_usize { __r }
}

impl pointer_traits_e0a1 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_022f) -> *mut __hash_node_base_022f { __r }
}

impl pointer_traits_fb33 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_04d4) -> *mut __hash_node_base_04d4 { __r }
}

impl pointer_traits_e6ec {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_7f0f) -> *mut __hash_node_base_7f0f { __r }
}

impl pointer_traits_d162 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_95dd) -> *mut __hash_node_base_95dd { __r }
}

impl pointer_traits_0355 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_da79) -> *mut __hash_node_base_da79 { __r }
}

impl pointer_traits_56c4 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_b30a) -> *mut __hash_node_base_b30a { __r }
}

impl pointer_traits_a5e7 {
    #[inline]
    pub unsafe fn pointer_to(
        __r: *mut __shared_ptr_emplace_RarityState_a663,
    ) -> *mut __shared_ptr_emplace_RarityState_a663 {
        __r
    }
}

impl pointer_traits_24f2 {
    #[inline]
    pub unsafe fn pointer_to(
        __r: *mut __shared_ptr_pointer_Program_ptr_214f,
    ) -> *mut __shared_ptr_pointer_Program_ptr_214f {
        __r
    }
}

impl pointer_traits_2a4d {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_3dba) -> *mut __tree_node_3dba { __r }
}

impl pointer_traits_f5e3 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_a8e6) -> *mut __tree_node_a8e6 { __r }
}

impl pointer_traits_a7cf {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_39d4) -> *mut __tree_node_39d4 { __r }
}

impl pointer_traits_7861 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_baff) -> *mut __tree_node_baff { __r }
}

impl pointer_traits_df28 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_2050) -> *mut __tree_node_2050 { __r }
}

impl pointer_traits_c034 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_f73e) -> *mut __tree_node_f73e { __r }
}

impl pointer_traits_1a83 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_87f1) -> *mut __tree_node_87f1 { __r }
}

impl pointer_traits_e6c7 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_2f8d) -> *mut __tree_node_2f8d { __r }
}

impl pointer_traits_pair_const_string_Action_ptr {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_string_Action) -> *mut pair_const_string_Action { __r }
}

impl pointer_traits_17cc {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_string_map_string_usize) -> *mut pair_const_string_map_string_usize {
        __r
    }
}

impl pointer_traits_pair_const_string_vector_Hit_ptr {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_string_vector_Hit) -> *mut pair_const_string_vector_Hit { __r }
}

impl pointer_traits_pair_const_string_view_i32_ptr {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_string_view_i32) -> *mut pair_const_string_view_i32 { __r }
}

impl pointer_traits_4fdc {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_string_view_BindingInfo) -> *mut pair_const_string_view_BindingInfo {
        __r
    }
}

impl pointer_traits_pair_const_u32_i32_ptr {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_u32_i32) -> *mut pair_const_u32_i32 { __r }
}

impl pointer_traits_pair_const_u32_vector_usize_ptr {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_u32_vector_usize) -> *mut pair_const_u32_vector_usize { __r }
}

impl pointer_traits_5248 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_usize_SignatureInfo) -> *mut pair_const_usize_SignatureInfo { __r }
}

#[inline]
pub unsafe fn __to_address_Accessor(__p: *mut GenReturnOverride_Accessor) -> *mut GenReturnOverride_Accessor { __p }

#[inline]
pub unsafe fn __to_address_Candidate(
    __p: *mut CodeGen_BooleanMethodCall_Candidate,
) -> *mut CodeGen_BooleanMethodCall_Candidate {
    __p
}

#[inline]
pub unsafe fn __to_address_Receiver(__p: *mut GenReturnOverride_Receiver) -> *mut GenReturnOverride_Receiver { __p }

#[inline]
pub unsafe fn __to_address_const_Param(__p: *const Param) -> *const Param { __p }

#[inline]
pub unsafe fn __to_address_const_Rule(__p: *const Rule) -> *const Rule { __p }

#[inline]
pub unsafe fn __to_address_const_UngeneratedKind(__p: *const UngeneratedKind) -> *const UngeneratedKind { __p }

#[inline]
pub unsafe fn __to_address_const_ViewInfo_ptr(__p: *mut *const ViewInfo) -> *mut *const ViewInfo { __p }

#[inline]
pub unsafe fn __to_address_const_AmplifyStrategyInfo(__p: *const AmplifyStrategyInfo) -> *const AmplifyStrategyInfo {
    __p
}

#[inline]
pub unsafe fn __to_address_const_ApiGenerator(__p: *const ApiGenerator) -> *const ApiGenerator { __p }

#[inline]
pub unsafe fn __to_address_const_ArgSpec(__p: *const ArgSpec) -> *const ArgSpec { __p }

#[inline]
pub unsafe fn __to_address_const_BuiltinFunction(__p: *const BuiltinFunction) -> *const BuiltinFunction { __p }

#[inline]
pub unsafe fn __to_address_const_BuiltinGlobal_ptr(__p: *mut *const BuiltinGlobal) -> *mut *const BuiltinGlobal { __p }

#[inline]
pub unsafe fn __to_address_const_BuiltinGlobal(__p: *const BuiltinGlobal) -> *const BuiltinGlobal { __p }

#[inline]
pub unsafe fn __to_address_const_BuiltinType(__p: *const BuiltinType) -> *const BuiltinType { __p }

#[inline]
pub unsafe fn __to_address_const_CaptureTrigger(__p: *const CaptureTrigger) -> *const CaptureTrigger { __p }

#[inline]
pub unsafe fn __to_address_const_Member(__p: *const ClassMemberPlan_Member) -> *const ClassMemberPlan_Member { __p }

#[inline]
pub unsafe fn __Cr___to_address_const_Component_ptr_Component_ptr_ptr_141_1e8b9(
    __p: *mut *const Component,
) -> *mut *const Component {
    __p
}

#[inline]
pub unsafe fn __Cr___to_address_const_Component_ptr_Component_ptr_ptr_141_f9a77(
    __p: *const *const Component,
) -> *const *const Component {
    __p
}

#[inline]
pub unsafe fn __to_address_const_JsType(__p: *const JsType) -> *const JsType { __p }

#[inline]
pub unsafe fn __to_address_const_JsonValue(__p: *const JsonValue) -> *const JsonValue { __p }

#[inline]
pub unsafe fn __to_address_const_KnownKey_ptr(__p: *mut *const KnownKey) -> *mut *const KnownKey { __p }

#[inline]
pub unsafe fn __to_address_const_KnownKey(__p: *const KnownKey) -> *const KnownKey { __p }

#[inline]
pub unsafe fn __to_address_const_NativeFunction(__p: *const NativeFunction) -> *const NativeFunction { __p }

#[inline]
pub unsafe fn __to_address_const_OptionKey(__p: *const OptionKey) -> *const OptionKey { __p }

#[inline]
pub unsafe fn __to_address_const_ParamSpec(__p: *const ParamSpec) -> *const ParamSpec { __p }

#[inline]
pub unsafe fn __to_address_const_PrivateName_ptr(__p: *mut *const PrivateName) -> *mut *const PrivateName { __p }

#[inline]
pub unsafe fn __to_address_const_PrivateName(__p: *const PrivateName) -> *const PrivateName { __p }

#[inline]
pub unsafe fn __to_address_const_Program_ptr(__p: *mut *const Program) -> *mut *const Program { __p }

#[inline]
pub unsafe fn __to_address_const_ShapesGenerator(__p: *const ShapesGenerator) -> *const ShapesGenerator { __p }

#[inline]
pub unsafe fn __Cr___to_address_const_Tunable_ptr_Tunable_ptr_ptr_141_824f8(
    __p: *mut *const Tunable,
) -> *mut *const Tunable {
    __p
}

#[inline]
pub unsafe fn __to_address_const_Variable_ptr(__p: *mut *const Variable) -> *mut *const Variable { __p }

#[inline]
pub unsafe fn __to_address_const_Variable(__p: *const Variable) -> *const Variable { __p }

#[inline]
pub unsafe fn __to_address_const_WasmType(__p: *const WasmType) -> *const WasmType { __p }

#[inline]
pub unsafe fn __to_address_const_pair_string_JsonValue(
    __p: *const pair_string_JsonValue,
) -> *const pair_string_JsonValue {
    __p
}

#[inline]
pub unsafe fn __to_address_const_pair_string_view_i32(__p: *const pair_string_view_i32) -> *const pair_string_view_i32 {
    __p
}

#[inline]
pub unsafe fn __to_address_563b(__p: *const pair_string_view_string_view) -> *const pair_string_view_string_view { __p }

#[inline]
pub unsafe fn __to_address_const_pair_u32_f64(__p: *const pair_u32_f64) -> *const pair_u32_f64 { __p }

#[inline]
pub unsafe fn __to_address_const_pair_u32_u32(__p: *const pair_u32_u32) -> *const pair_u32_u32 { __p }

#[inline]
pub unsafe fn __to_address_const_ProgramPtr(__p: *const ProgramPtr) -> *const ProgramPtr { __p }

#[inline]
pub unsafe fn __Cr___to_address_Slot_Slot_ptr_141_c55a6(
    __p: *mut ExpressionSimplifier_Slot,
) -> *mut ExpressionSimplifier_Slot {
    __p
}

#[inline]
pub unsafe fn __to_address_FakeComponent_ptr(__p: *mut *mut FakeComponent) -> *mut *mut FakeComponent { __p }

#[inline]
pub unsafe fn __to_address_const_FakeComponent_ptr(__p: *const *mut FakeComponent) -> *const *mut FakeComponent { __p }

#[inline]
pub unsafe fn __to_address_FileResult(__p: *mut FileResult) -> *mut FileResult { __p }

#[inline]
pub unsafe fn __to_address_Hit(__p: *mut Hit) -> *mut Hit { __p }

#[inline]
pub unsafe fn __to_address_HostObject(__p: *mut HostObject) -> *mut HostObject { __p }

#[inline]
pub unsafe fn __to_address_Param(__p: *mut Param) -> *mut Param { __p }

#[inline]
pub unsafe fn __to_address_Entry(__p: *mut RarityState_Entry) -> *mut RarityState_Entry { __p }

#[inline]
pub unsafe fn __to_address_Rule(__p: *mut Rule) -> *mut Rule { __p }

#[inline]
pub unsafe fn __to_address_ViewInfo(__p: *mut ViewInfo) -> *mut ViewInfo { __p }

#[inline]
pub unsafe fn __to_address_Global(__p: *mut WasmBuilder_Global) -> *mut WasmBuilder_Global { __p }

#[inline]
pub unsafe fn __to_address_AmplifyStrategyInfo(__p: *mut AmplifyStrategyInfo) -> *mut AmplifyStrategyInfo { __p }

#[inline]
pub unsafe fn __to_address_ApiGenerator(__p: *mut ApiGenerator) -> *mut ApiGenerator { __p }

#[inline]
pub unsafe fn __to_address_ArgSpec(__p: *mut ArgSpec) -> *mut ArgSpec { __p }

#[inline]
pub unsafe fn __to_address_MemberSlot(__p: *mut Builder_MemberSlot) -> *mut Builder_MemberSlot { __p }

#[inline]
pub unsafe fn __Cr___to_address_Slot_Slot_ptr_141_ca306(__p: *mut Builder_Slot) -> *mut Builder_Slot { __p }

#[inline]
pub unsafe fn __to_address_BuiltinFunction(__p: *mut BuiltinFunction) -> *mut BuiltinFunction { __p }

#[inline]
pub unsafe fn __to_address_BuiltinGlobal(__p: *mut BuiltinGlobal) -> *mut BuiltinGlobal { __p }

#[inline]
pub unsafe fn __to_address_BuiltinType(__p: *mut BuiltinType) -> *mut BuiltinType { __p }

#[inline]
pub unsafe fn __to_address_CaptureTrigger(__p: *mut CaptureTrigger) -> *mut CaptureTrigger { __p }

#[inline]
pub unsafe fn __to_address_Member(__p: *mut ClassMemberPlan_Member) -> *mut ClassMemberPlan_Member { __p }

#[inline]
pub unsafe fn __to_address_Region(__p: *mut CoverageMap_Region) -> *mut CoverageMap_Region { __p }

#[inline]
pub unsafe fn __to_address_WatchRun(__p: *mut CoverageMap_WatchRun) -> *mut CoverageMap_WatchRun { __p }

#[inline]
pub unsafe fn __to_address_DiscoveredApi(__p: *mut DiscoveredApi) -> *mut DiscoveredApi { __p }

#[inline]
pub unsafe fn __to_address_DiscoveredMember(__p: *mut DiscoveredMember) -> *mut DiscoveredMember { __p }

#[inline]
pub unsafe fn __to_address_EnumList(__p: *mut EnumList) -> *mut EnumList { __p }

#[inline]
pub unsafe fn __to_address_DiscoveredSignatureEntry(
    __p: *mut Environment_DiscoveredSignatureEntry,
) -> *mut Environment_DiscoveredSignatureEntry {
    __p
}

#[inline]
pub unsafe fn __to_address_ExploreArg(__p: *mut ExploreArg) -> *mut ExploreArg { __p }

#[inline]
pub unsafe fn __to_address_ExploreProbe(__p: *mut ExploreProbe) -> *mut ExploreProbe { __p }

#[inline]
pub unsafe fn __to_address_TargetFlagEntry(__p: *mut Fuzzer_TargetFlagEntry) -> *mut Fuzzer_TargetFlagEntry { __p }

#[inline]
pub unsafe fn __to_address_GenContext(__p: *mut GenContext) -> *mut GenContext { __p }

#[inline]
pub unsafe fn __to_address_Generator_ptr(__p: *mut *mut Generator) -> *mut *mut Generator { __p }

#[inline]
pub unsafe fn __to_address_const_Generator_ptr(__p: *const *mut Generator) -> *const *mut Generator { __p }

#[inline]
pub unsafe fn __to_address_JsType(__p: *mut JsType) -> *mut JsType { __p }

#[inline]
pub unsafe fn __to_address_JsonValue(__p: *mut JsonValue) -> *mut JsonValue { __p }

#[inline]
pub unsafe fn __to_address_KnownKey(__p: *mut KnownKey) -> *mut KnownKey { __p }

#[inline]
pub unsafe fn __to_address_Mutator_ptr(__p: *mut *mut Mutator) -> *mut *mut Mutator { __p }

#[inline]
pub unsafe fn __to_address_const_Mutator_ptr(__p: *const *mut Mutator) -> *const *mut Mutator { __p }

#[inline]
pub unsafe fn __to_address_NativeFunction(__p: *mut NativeFunction) -> *mut NativeFunction { __p }

#[inline]
pub unsafe fn __to_address_OptionKey(__p: *mut OptionKey) -> *mut OptionKey { __p }

#[inline]
pub unsafe fn __to_address_OptionsBag(__p: *mut OptionsBag) -> *mut OptionsBag { __p }

#[inline]
pub unsafe fn __to_address_ParamSpec(__p: *mut ParamSpec) -> *mut ParamSpec { __p }

#[inline]
pub unsafe fn __to_address_PrivateName(__p: *mut PrivateName) -> *mut PrivateName { __p }

#[inline]
pub unsafe fn __to_address_Reducer_ptr(__p: *mut *mut Reducer) -> *mut *mut Reducer { __p }

#[inline]
pub unsafe fn __to_address_ShapesGenerator(__p: *mut ShapesGenerator) -> *mut ShapesGenerator { __p }

#[inline]
pub unsafe fn __to_address_Tunable_ptr(__p: *mut *mut Tunable) -> *mut *mut Tunable { __p }

#[inline]
pub unsafe fn __Cr___to_address_const_Tunable_ptr_Tunable_ptr_ptr_141_6d5f2(
    __p: *const *mut Tunable,
) -> *const *mut Tunable {
    __p
}

#[inline]
pub unsafe fn __to_address_Variable(__p: *mut Variable) -> *mut Variable { __p }

#[inline]
pub unsafe fn __to_address_WasmSignature(__p: *mut WasmSignature) -> *mut WasmSignature { __p }

#[inline]
pub unsafe fn __to_address_WasmType(__p: *mut WasmType) -> *mut WasmType { __p }

#[inline]
pub unsafe fn __to_address_Destructor(__p: *mut Arena_Destructor) -> *mut Arena_Destructor { __p }

#[inline]
pub unsafe fn __to_address_Segment(__p: *mut Arena_Segment) -> *mut Arena_Segment { __p }

#[inline]
pub unsafe fn __to_address_Binding_ptr(__p: *mut *mut Binding) -> *mut *mut Binding { __p }

#[inline]
pub unsafe fn __to_address_Expression_ptr(__p: *mut *mut Expression) -> *mut *mut Expression { __p }

#[inline]
pub unsafe fn __to_address_const_Expression_ptr(__p: *const *mut Expression) -> *const *mut Expression { __p }

#[inline]
pub unsafe fn __to_address_Identifier_ptr(__p: *mut *mut Identifier) -> *mut *mut Identifier { __p }

#[inline]
pub unsafe fn __to_address_Node_ptr(__p: *mut *mut Node) -> *mut *mut Node { __p }

#[inline]
pub unsafe fn __to_address_const_Node_ptr(__p: *const *mut Node) -> *const *mut Node { __p }

#[inline]
pub unsafe fn __to_address_NodeSpan(__p: *mut NodeSpan) -> *mut NodeSpan { __p }

#[inline]
pub unsafe fn __to_address_FunctionState(__p: *mut Parser_FunctionState) -> *mut Parser_FunctionState { __p }

#[inline]
pub unsafe fn __to_address_Scope_ptr(__p: *mut *mut Scope) -> *mut *mut Scope { __p }

#[inline]
pub unsafe fn __to_address_AnnexBFunction(__p: *mut ScopeBuilder_AnnexBFunction) -> *mut ScopeBuilder_AnnexBFunction {
    __p
}

#[inline]
pub unsafe fn __to_address_PendingReference(
    __p: *mut ScopeBuilder_PendingReference,
) -> *mut ScopeBuilder_PendingReference {
    __p
}

#[inline]
pub unsafe fn __to_address_Statement_ptr(__p: *mut *mut Statement) -> *mut *mut Statement { __p }

#[inline]
pub unsafe fn __to_address_const_Statement_ptr(__p: *const *mut Statement) -> *const *mut Statement { __p }

#[inline]
pub unsafe fn __to_address_SwitchCase_ptr(__p: *mut *mut SwitchCase) -> *mut *mut SwitchCase { __p }

#[inline]
pub unsafe fn __to_address_const_SwitchCase_ptr(__p: *const *mut SwitchCase) -> *const *mut SwitchCase { __p }

#[inline]
pub unsafe fn __to_address_TemplateElement_ptr(__p: *mut *mut TemplateElement) -> *mut *mut TemplateElement { __p }

#[inline]
pub unsafe fn __to_address_const_TemplateElement_ptr(__p: *const *mut TemplateElement) -> *const *mut TemplateElement {
    __p
}

#[inline]
pub unsafe fn __to_address_VariableDeclarator_ptr(__p: *mut *mut VariableDeclarator) -> *mut *mut VariableDeclarator {
    __p
}

#[inline]
pub unsafe fn __to_address_const_VariableDeclarator_ptr(
    __p: *const *mut VariableDeclarator,
) -> *const *mut VariableDeclarator {
    __p
}

#[inline]
pub unsafe fn __to_address_f429(__p: *mut __hash_node_2135) -> *mut __hash_node_2135 { __p }

#[inline]
pub unsafe fn __to_address_78cb(__p: *mut __hash_node_bf56) -> *mut __hash_node_bf56 { __p }

#[inline]
pub unsafe fn __to_address_aa5f(__p: *mut __hash_node_b13c) -> *mut __hash_node_b13c { __p }

#[inline]
pub unsafe fn __to_address_3489(__p: *mut *mut __hash_node_base_022f) -> *mut *mut __hash_node_base_022f { __p }

#[inline]
pub unsafe fn __to_address_29e8(__p: *mut *mut __hash_node_base_04d4) -> *mut *mut __hash_node_base_04d4 { __p }

#[inline]
pub unsafe fn __to_address_f51d(__p: *mut *mut __hash_node_base_7f0f) -> *mut *mut __hash_node_base_7f0f { __p }

#[inline]
pub unsafe fn __to_address_329c(__p: *mut *mut __hash_node_base_95dd) -> *mut *mut __hash_node_base_95dd { __p }

#[inline]
pub unsafe fn __to_address_a510(__p: *mut *mut __hash_node_base_da79) -> *mut *mut __hash_node_base_da79 { __p }

#[inline]
pub unsafe fn __to_address_7a63(__p: *mut *mut __hash_node_base_b30a) -> *mut *mut __hash_node_base_b30a { __p }

#[inline]
pub unsafe fn __to_address_8d84(
    __p: *mut __shared_ptr_emplace_RarityState_a663,
) -> *mut __shared_ptr_emplace_RarityState_a663 {
    __p
}

#[inline]
pub unsafe fn __to_address_atomic_usize(__p: *mut atomic_usize) -> *mut atomic_usize { __p }

#[inline]
pub unsafe fn __to_address_a7ba(__p: *mut pair_d135) -> *mut pair_d135 { __p }

#[inline]
pub unsafe fn __to_address_pair_Slot_Statement_ptr(__p: *mut pair_Slot_Statement_ptr) -> *mut pair_Slot_Statement_ptr {
    __p
}

#[inline]
pub unsafe fn __to_address_pair_string_JsonValue(__p: *mut pair_string_JsonValue) -> *mut pair_string_JsonValue { __p }

#[inline]
pub unsafe fn __to_address_pair_string_view_bool(__p: *mut pair_string_view_bool) -> *mut pair_string_view_bool { __p }

#[inline]
pub unsafe fn __to_address_pair_string_view_i32(__p: *mut pair_string_view_i32) -> *mut pair_string_view_i32 { __p }

#[inline]
pub unsafe fn __to_address_pair_string_view_Expression_ptr(
    __p: *mut pair_string_view_Expression_ptr,
) -> *mut pair_string_view_Expression_ptr {
    __p
}

#[inline]
pub unsafe fn __to_address_pair_string_view_string_view(
    __p: *mut pair_string_view_string_view,
) -> *mut pair_string_view_string_view {
    __p
}

#[inline]
pub unsafe fn __to_address_pair_u32_f64(__p: *mut pair_u32_f64) -> *mut pair_u32_f64 { __p }

#[inline]
pub unsafe fn __to_address_ProgramPtr(__p: *mut ProgramPtr) -> *mut ProgramPtr { __p }

#[inline]
pub unsafe fn __to_address_string_ptr(__p: *mut *mut string) -> *mut *mut string { __p }

#[inline]
pub unsafe fn __to_address_unique_ptr_Generator(__p: *mut unique_ptr_Generator) -> *mut unique_ptr_Generator { __p }

#[inline]
pub unsafe fn __to_address_unique_ptr_Mutator(__p: *mut unique_ptr_Mutator) -> *mut unique_ptr_Mutator { __p }

#[inline]
pub unsafe fn __to_address_unique_ptr_Reducer(__p: *mut unique_ptr_Reducer) -> *mut unique_ptr_Reducer { __p }

#[inline]
pub unsafe fn __to_address_unique_ptr_Worker(__p: *mut unique_ptr_Worker) -> *mut unique_ptr_Worker { __p }

#[inline]
pub unsafe fn __to_address_vector_ArgSpec_ptr(__p: *mut *mut vector_ArgSpec) -> *mut *mut vector_ArgSpec { __p }

#[inline]
pub unsafe fn __to_address_vector_Expression_ptr(__p: *mut vector_Expression_ptr) -> *mut vector_Expression_ptr { __p }

#[inline]
pub unsafe fn __to_address_vector_Statement_ptr_ptr(
    __p: *mut *mut vector_Statement_ptr,
) -> *mut *mut vector_Statement_ptr {
    __p
}

#[inline]
pub unsafe fn __to_address_vector_Statement_ptr(__p: *mut vector_Statement_ptr) -> *mut vector_Statement_ptr { __p }

#[inline]
pub unsafe fn __to_address_vector_usize(__p: *mut vector_usize) -> *mut vector_usize { __p }

#[inline]
pub unsafe fn __to_address___wrap_iter_const_Member_ptr_0(
    __p: __wrap_iter_const_Member_ptr,
) -> *const ClassMemberPlan_Member {
    __to_address_const_Member(__p.op_arrow())
}

#[inline]
pub unsafe fn __to_address_d24b(__p: __wrap_iter_const_ParamSpec_ptr) -> *const ParamSpec {
    __to_address_const_ParamSpec(__p.op_arrow())
}

#[inline]
pub unsafe fn __to_address_9f15(__p: __wrap_iter_const_PrivateName_ptr) -> *const PrivateName {
    __to_address_const_PrivateName(__p.op_arrow())
}

#[inline]
pub unsafe fn __to_address___wrap_iter_Tunable_ptr_ptr_0(
    __p: __Cr___wrap_iter_Tunable_ptr_ptr_cd559,
) -> *mut *const Tunable {
    __Cr___to_address_const_Tunable_ptr_Tunable_ptr_ptr_141_824f8(__p.op_arrow())
}

#[inline]
pub unsafe fn __to_address_2408(__p: __wrap_iter_BuiltinFunction_ptr) -> *mut BuiltinFunction {
    __to_address_BuiltinFunction(__p.op_arrow())
}

#[inline]
pub unsafe fn __to_address___wrap_iter_Generator_ptr_ptr_0(__p: __wrap_iter_Generator_ptr_ptr) -> *mut *mut Generator {
    __to_address_Generator_ptr(__p.op_arrow())
}

#[inline]
pub unsafe fn __to_address___wrap_iter_JsType_ptr_0(__p: __wrap_iter_JsType_ptr) -> *mut JsType {
    __to_address_JsType(__p.op_arrow())
}

#[inline]
pub unsafe fn __to_address___wrap_iter_KnownKey_ptr_0(__p: __wrap_iter_KnownKey_ptr) -> *mut KnownKey {
    __to_address_KnownKey(__p.op_arrow())
}

#[inline]
pub unsafe fn __to_address___wrap_iter_PrivateName_ptr_0(__p: __wrap_iter_PrivateName_ptr) -> *mut PrivateName {
    __to_address_PrivateName(__p.op_arrow())
}

#[inline]
pub unsafe fn __to_address_faca(__p: __wrap_iter_const_Tunable_ptr_ptr) -> *const *mut Tunable {
    __Cr___to_address_const_Tunable_ptr_Tunable_ptr_ptr_141_6d5f2(__p.op_arrow())
}

#[inline]
pub unsafe fn __to_address___wrap_iter_Variable_ptr_0(__p: __wrap_iter_Variable_ptr) -> *mut Variable {
    __to_address_Variable(__p.op_arrow())
}

#[inline]
pub unsafe fn __to_address___wrap_iter_WasmType_ptr_0(__p: __wrap_iter_WasmType_ptr) -> *mut WasmType {
    __to_address_WasmType(__p.op_arrow())
}

#[inline]
pub unsafe fn __to_address___wrap_iter_Binding_ptr_ptr_0(__p: __wrap_iter_Binding_ptr_ptr) -> *mut *mut Binding {
    __to_address_Binding_ptr(__p.op_arrow())
}

#[inline]
pub unsafe fn __to_address___wrap_iter_Expression_ptr_ptr_0(
    __p: __wrap_iter_Expression_ptr_ptr,
) -> *mut *mut Expression {
    __to_address_Expression_ptr(__p.op_arrow())
}

#[inline]
pub unsafe fn __to_address___wrap_iter_Identifier_ptr_ptr_0(
    __p: __wrap_iter_Identifier_ptr_ptr,
) -> *mut *mut Identifier {
    __to_address_Identifier_ptr(__p.op_arrow())
}

#[inline]
pub unsafe fn __to_address___wrap_iter_Node_ptr_ptr_0(__p: __wrap_iter_Node_ptr_ptr) -> *mut *mut Node {
    __to_address_Node_ptr(__p.op_arrow())
}

#[inline]
pub unsafe fn __to_address___wrap_iter_Statement_ptr_ptr_0(__p: __wrap_iter_Statement_ptr_ptr) -> *mut *mut Statement {
    __to_address_Statement_ptr(__p.op_arrow())
}

#[inline]
pub unsafe fn __to_address_3742(__p: __wrap_iter_const_Statement_ptr_ptr) -> *const *mut Statement {
    __to_address_const_Statement_ptr(__p.op_arrow())
}

#[inline]
pub unsafe fn __to_address___wrap_iter_SwitchCase_ptr_ptr_0(
    __p: __wrap_iter_SwitchCase_ptr_ptr,
) -> *mut *mut SwitchCase {
    __to_address_SwitchCase_ptr(__p.op_arrow())
}

#[inline]
pub unsafe fn __to_address_c8ff(__p: __wrap_iter_VariableDeclarator_ptr_ptr) -> *mut *mut VariableDeclarator {
    __to_address_VariableDeclarator_ptr(__p.op_arrow())
}

#[inline]
pub unsafe fn __to_address_be3d(__p: __wrap_iter_pair_Slot_Statement_ptr_ptr) -> *mut pair_Slot_Statement_ptr {
    __to_address_pair_Slot_Statement_ptr(__p.op_arrow())
}

#[inline]
pub unsafe fn __to_address___wrap_iter_string_view_ptr_0(__p: __wrap_iter_string_view_ptr) -> *mut string_view {
    __to_address_string_view(__p.op_arrow())
}

#[inline]
pub unsafe fn __to_address___wrap_iter_vector_usize_ptr_0(__p: __wrap_iter_vector_usize_ptr) -> *mut vector_usize {
    __to_address_vector_usize(__p.op_arrow())
}

// This function ensures safe conversions between fancy pointers at compile-time, where we avoid casts from/to
// `__void_pointer` by obtaining the underlying raw pointer from the fancy pointer using `std::to_address`,
// then dereferencing it to retrieve the pointed-to object, and finally constructing the target fancy pointer
// to that object using the `std::pointer_traits<>::pointer_to` function.
#[inline]
pub unsafe fn __static_fancy_pointer_cast_8965(
    __p: *mut __tree_node_3dba,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            __p as *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_94b0(
    __p: *mut __tree_node_a8e6,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            __p as *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_8db5(
    __p: *mut __tree_node_39d4,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            __p as *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_5b9a(
    __p: *mut __tree_node_baff,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            __p as *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_92c5(
    __p: *mut __tree_node_2050,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            __p as *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_74b6(
    __p: *mut __tree_node_f73e,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw mut (*__p).base.base,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_d677(
    __p: *mut __tree_node_87f1,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            __p as *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_91cb(
    __p: *mut __tree_node_2f8d,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw mut (*__p).base.base,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_aa36(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_3dba {
    if !__p.is_null() {
        pointer_traits_2a4d::pointer_to(__p as *mut __tree_node_3dba)
    } else {
        std::ptr::null_mut::<__tree_node_3dba>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_474f(__p: *mut __tree_node_base_void_ptr) -> *mut __tree_node_3dba {
    if !__p.is_null() {
        pointer_traits_2a4d::pointer_to(__p as *mut __tree_node_3dba)
    } else {
        std::ptr::null_mut::<__tree_node_3dba>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_099b(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_a8e6 {
    if !__p.is_null() {
        pointer_traits_f5e3::pointer_to(__p as *mut __tree_node_a8e6)
    } else {
        std::ptr::null_mut::<__tree_node_a8e6>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_9252(__p: *mut __tree_node_base_void_ptr) -> *mut __tree_node_a8e6 {
    if !__p.is_null() {
        pointer_traits_f5e3::pointer_to(__p as *mut __tree_node_a8e6)
    } else {
        std::ptr::null_mut::<__tree_node_a8e6>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_3221(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_39d4 {
    if !__p.is_null() {
        pointer_traits_a7cf::pointer_to(__p as *mut __tree_node_39d4)
    } else {
        std::ptr::null_mut::<__tree_node_39d4>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_8985(__p: *mut __tree_node_base_void_ptr) -> *mut __tree_node_39d4 {
    if !__p.is_null() {
        pointer_traits_a7cf::pointer_to(__p as *mut __tree_node_39d4)
    } else {
        std::ptr::null_mut::<__tree_node_39d4>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_a9da(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_baff {
    if !__p.is_null() {
        pointer_traits_7861::pointer_to(__p as *mut __tree_node_baff)
    } else {
        std::ptr::null_mut::<__tree_node_baff>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_d463(__p: *mut __tree_node_base_void_ptr) -> *mut __tree_node_baff {
    if !__p.is_null() {
        pointer_traits_7861::pointer_to(__p as *mut __tree_node_baff)
    } else {
        std::ptr::null_mut::<__tree_node_baff>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_77ae(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_2050 {
    if !__p.is_null() {
        pointer_traits_df28::pointer_to(__p as *mut __tree_node_2050)
    } else {
        std::ptr::null_mut::<__tree_node_2050>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_4dd7(__p: *mut __tree_node_base_void_ptr) -> *mut __tree_node_2050 {
    if !__p.is_null() {
        pointer_traits_df28::pointer_to(__p as *mut __tree_node_2050)
    } else {
        std::ptr::null_mut::<__tree_node_2050>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_dc8b(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_f73e {
    if !__p.is_null() {
        pointer_traits_c034::pointer_to(__p as *mut __tree_node_f73e)
    } else {
        std::ptr::null_mut::<__tree_node_f73e>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_ac2b(__p: *mut __tree_node_base_void_ptr) -> *mut __tree_node_f73e {
    if !__p.is_null() {
        pointer_traits_c034::pointer_to(__p as *mut __tree_node_f73e)
    } else {
        std::ptr::null_mut::<__tree_node_f73e>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_9b84(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_87f1 {
    if !__p.is_null() {
        pointer_traits_1a83::pointer_to(__p as *mut __tree_node_87f1)
    } else {
        std::ptr::null_mut::<__tree_node_87f1>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_ed39(__p: *mut __tree_node_base_void_ptr) -> *mut __tree_node_87f1 {
    if !__p.is_null() {
        pointer_traits_1a83::pointer_to(__p as *mut __tree_node_87f1)
    } else {
        std::ptr::null_mut::<__tree_node_87f1>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_b919(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_2f8d {
    if !__p.is_null() {
        pointer_traits_e6c7::pointer_to(__p as *mut __tree_node_2f8d)
    } else {
        std::ptr::null_mut::<__tree_node_2f8d>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_fa24(__p: *mut __tree_node_base_void_ptr) -> *mut __tree_node_2f8d {
    if !__p.is_null() {
        pointer_traits_e6c7::pointer_to(__p as *mut __tree_node_2f8d)
    } else {
        std::ptr::null_mut::<__tree_node_2f8d>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_fca6(__p: *mut __tree_node_3dba) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_8e24(__p: *mut __tree_node_a8e6) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_6b6c(__p: *mut __tree_node_39d4) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_58e9(__p: *mut __tree_node_baff) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_dfcc(__p: *mut __tree_node_2050) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_1bd5(__p: *mut __tree_node_f73e) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_68f7(__p: *mut __tree_node_87f1) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_4166(__p: *mut __tree_node_2f8d) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}
