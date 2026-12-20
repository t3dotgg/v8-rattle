// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__memory/uninitialized_algorithms.h

use crate::copies::lib::__memory::uninitialized_algorithms::_AllocatorDestroyRangeReverse_allocator_string_string_ptr;
use crate::experimental::redline::base::json_parser::JsonValue;
use crate::experimental::redline::commands::selftest_selection::FakeComponent;
use crate::experimental::redline::copies::lib::__algorithm::copy::{
    copy_040a, copy_0c37, copy_0f96, copy_124b, copy_13c9, copy_1cd1, copy_3ff6, copy_49fb, copy_4a96, copy_53cb,
    copy_6a5b, copy_6ac2, copy_832b, copy_8876, copy_9eb4, copy_JsType_ptr_JsType_ptr, copy_Node_ptr_ptr_Node_ptr_ptr,
    copy_WasmType_ptr_WasmType_ptr, copy_b046, copy_b228, copy_const_ArgSpec_ptr_ArgSpec_ptr,
    copy_const_JsType_ptr_JsType_ptr, copy_const_KnownKey_ptr_KnownKey_ptr, copy_const_Node_ptr_ptr_Node_ptr_ptr,
    copy_const_Param_ptr_Param_ptr, copy_const_Variable_ptr_Variable_ptr, copy_const_WasmType_ptr_WasmType_ptr,
    copy_da93, copy_f068, copy_f2d1, copy_f414, copy_f584, copy_u32_ptr_u32_ptr,
};
use crate::experimental::redline::copies::lib::__algorithm::unwrap_iter::{
    __rewrap_iter_002b, __rewrap_iter_30fe, __rewrap_iter_3d4b, __rewrap_iter_3e70, __rewrap_iter_4a51,
    __rewrap_iter_5760, __rewrap_iter_58c3, __rewrap_iter_6094, __rewrap_iter_624e, __rewrap_iter_660e,
    __rewrap_iter_6c4d, __rewrap_iter_783c, __rewrap_iter_9e74, __rewrap_iter_ApiGenerator_ptr_b637,
    __rewrap_iter_ArgSpec_ptr_335f, __rewrap_iter_BuiltinType_ptr_62d9, __rewrap_iter_JsType_ptr_7477,
    __rewrap_iter_JsonValue_ptr_6d98, __rewrap_iter_KnownKey_ptr_d776, __rewrap_iter_Mutator_ptr_ptr_c608,
    __rewrap_iter_Node_ptr_ptr_abae, __rewrap_iter_OptionKey_ptr_3507, __rewrap_iter_ParamSpec_ptr_9eab,
    __rewrap_iter_Param_ptr_f467, __rewrap_iter_PrivateName_ptr_45e8, __rewrap_iter_ProgramPtr_ptr_492e,
    __rewrap_iter_Rule_ptr_fa27, __rewrap_iter_Tunable_ptr_ptr_0e0d, __rewrap_iter_Variable_ptr_3100,
    __rewrap_iter_WasmType_ptr_e9d5, __rewrap_iter_d245, __rewrap_iter_d306, __rewrap_iter_f51c, __rewrap_iter_fc53,
    __rewrap_iter_pair_u32_f64_ptr_1418, __unwrap_iter_16e6, __unwrap_iter_17bd, __unwrap_iter_2cfe,
    __unwrap_iter_321f, __unwrap_iter_339c, __unwrap_iter_5047, __unwrap_iter_5751, __unwrap_iter_7c52,
    __unwrap_iter_85f0, __unwrap_iter_9066, __unwrap_iter_9888, __unwrap_iter_ApiGenerator_ptr_20c9,
    __unwrap_iter_ArgSpec_ptr_622d, __unwrap_iter_BuiltinType_ptr_d9e3, __unwrap_iter_JsType_ptr_9738,
    __unwrap_iter_JsonValue_ptr_0d17, __unwrap_iter_KnownKey_ptr_5828, __unwrap_iter_Mutator_ptr_ptr_4a8c,
    __unwrap_iter_Node_ptr_ptr_ed9b, __unwrap_iter_OptionKey_ptr_c8ac, __unwrap_iter_ParamSpec_ptr_c3d5,
    __unwrap_iter_Param_ptr_ed30, __unwrap_iter_PrivateName_ptr_c39b, __unwrap_iter_ProgramPtr_ptr_ce46,
    __unwrap_iter_Rule_ptr_9c4a, __unwrap_iter_Tunable_ptr_ptr_7d88, __unwrap_iter_Variable_ptr_94a6,
    __unwrap_iter_WasmType_ptr_d98c, __unwrap_iter_baa2, __unwrap_iter_ce1e, __unwrap_iter_d88a, __unwrap_iter_e346,
    __unwrap_iter_e8c3, __unwrap_iter_f5b3, __unwrap_iter_pair_u32_f64_ptr_d7e7,
};
use crate::experimental::redline::copies::lib::__algorithm::unwrap_range::{
    __unwrap_range_0b78, __unwrap_range_1369, __unwrap_range_13f3, __unwrap_range_1b86, __unwrap_range_2262,
    __unwrap_range_22e9, __unwrap_range_2aad, __unwrap_range_333e, __unwrap_range_38b7, __unwrap_range_3b8c,
    __unwrap_range_3de8, __unwrap_range_456b, __unwrap_range_4d92, __unwrap_range_5390, __unwrap_range_5b56,
    __unwrap_range_5c3d, __unwrap_range_62df, __unwrap_range_6393, __unwrap_range_63e4, __unwrap_range_670e,
    __unwrap_range_7715, __unwrap_range_78b9, __unwrap_range_8161, __unwrap_range_84dd, __unwrap_range_8579,
    __unwrap_range_862b, __unwrap_range_8b82, __unwrap_range_9efb, __unwrap_range_a76a, __unwrap_range_aac3,
    __unwrap_range_ad81, __unwrap_range_c268, __unwrap_range_c9b2, __unwrap_range_cb2a,
    __unwrap_range_const_JsType_ptr_4db4, __unwrap_range_const_Param_ptr_const_Param_ptr,
    __unwrap_range_const_Rule_ptr_const_Rule_ptr, __unwrap_range_d2be, __unwrap_range_d325, __unwrap_range_d3b2,
    __unwrap_range_e013, __unwrap_range_ef93, __unwrap_range_f24c, __unwrap_range_f2f6, __unwrap_range_f354,
    __unwrap_range_f710, __unwrap_range_fd12,
};
use crate::experimental::redline::copies::lib::__iterator::wrap_iter::{
    __wrap_iter_Expression_ptr_ptr, __wrap_iter_JsType_ptr, __wrap_iter_Node_ptr_ptr, __wrap_iter_Statement_ptr_ptr,
    __wrap_iter_SwitchCase_ptr_ptr, __wrap_iter_VariableDeclarator_ptr_ptr, __wrap_iter_WasmType_ptr,
    __wrap_iter_const_Statement_ptr_ptr, __wrap_iter_const_Tunable_ptr_ptr,
};
use crate::experimental::redline::copies::lib::__memory::allocator::{
    __Cr_allocator_Slot_906d2, __Cr_allocator_Slot_d3b06, allocator_Accessor, allocator_AmplifyStrategyInfo,
    allocator_AnnexBFunction, allocator_ApiGenerator, allocator_ArgSpec, allocator_Binding_ptr,
    allocator_BuiltinFunction, allocator_BuiltinGlobal, allocator_BuiltinType, allocator_Candidate,
    allocator_CaptureTrigger, allocator_Destructor, allocator_DiscoveredApi, allocator_DiscoveredMember,
    allocator_DiscoveredSignatureEntry, allocator_Entry, allocator_EnumList, allocator_ExploreArg,
    allocator_ExploreProbe, allocator_Expression_ptr, allocator_FakeComponent_ptr, allocator_FunctionState,
    allocator_GenContext, allocator_Generator_ptr, allocator_Global, allocator_Hit, allocator_HostObject,
    allocator_Identifier_ptr, allocator_JsType, allocator_JsonValue, allocator_KnownKey, allocator_Member,
    allocator_MemberSlot, allocator_Mutator_ptr, allocator_NativeFunction, allocator_NodeSpan, allocator_Node_ptr,
    allocator_OptionKey, allocator_OptionsBag, allocator_Param, allocator_ParamSpec, allocator_PendingReference,
    allocator_PrivateName, allocator_ProgramPtr, allocator_Receiver, allocator_Reducer_ptr, allocator_Region,
    allocator_Rule, allocator_Scope_ptr, allocator_Segment, allocator_ShapesGenerator, allocator_Statement_ptr,
    allocator_SwitchCase_ptr, allocator_TargetFlagEntry, allocator_TemplateElement_ptr, allocator_Tunable_ptr,
    allocator_Variable, allocator_VariableDeclarator_ptr, allocator_ViewInfo, allocator_WasmSignature,
    allocator_WasmType, allocator_WatchRun, allocator_ab0e, allocator_const_BuiltinGlobal_ptr,
    allocator_const_Component_ptr, allocator_const_KnownKey_ptr, allocator_const_PrivateName_ptr,
    allocator_const_Program_ptr, allocator_const_Tunable_ptr, allocator_const_Variable_ptr,
    allocator_const_ViewInfo_ptr, allocator_pair_Slot_Statement_ptr, allocator_pair_string_JsonValue,
    allocator_pair_string_view_Expression_ptr, allocator_pair_string_view_bool, allocator_pair_string_view_i32,
    allocator_pair_string_view_string_view, allocator_pair_u32_f64, allocator_unique_ptr_Generator,
    allocator_unique_ptr_Mutator, allocator_unique_ptr_Reducer, allocator_unique_ptr_Worker,
    allocator_vector_Expression_ptr, allocator_vector_Statement_ptr, allocator_vector_Statement_ptr_ptr,
    allocator_vector_usize,
};
use crate::experimental::redline::copies::lib::__memory::allocator_traits::{
    allocator_traits_allocator_AmplifyStrategyInfo, allocator_traits_allocator_BuiltinGlobal,
    allocator_traits_allocator_BuiltinType, allocator_traits_allocator_DiscoveredApi,
    allocator_traits_allocator_EnumList, allocator_traits_allocator_ExploreArg,
    allocator_traits_allocator_ExploreProbe, allocator_traits_allocator_GenContext, allocator_traits_allocator_Hit,
    allocator_traits_allocator_JsonValue, allocator_traits_allocator_Node_ptr, allocator_traits_allocator_OptionsBag,
    allocator_traits_allocator_ProgramPtr, allocator_traits_allocator_Rule, allocator_traits_allocator_TargetFlagEntry,
    allocator_traits_allocator_WasmSignature, allocator_traits_allocator_const_Tunable_ptr,
    allocator_traits_allocator_pair_string_JsonValue, allocator_traits_allocator_pair_string_view_i32,
    allocator_traits_allocator_pair_u32_f64, allocator_traits_d00c,
};
use crate::experimental::redline::copies::lib::__memory::destroy::{
    __allocator_destroy_1db9, __allocator_destroy_2b26, __allocator_destroy_533d, __allocator_destroy_5c9e,
    __allocator_destroy_7ea2, __allocator_destroy_99f0, __allocator_destroy_a0e0, __allocator_destroy_a687,
    __allocator_destroy_abe3, __allocator_destroy_allocator_Hit_Hit_ptr_Hit_ptr,
    __allocator_destroy_allocator_Rule_Rule_ptr_Rule_ptr, __allocator_destroy_allocator_thread_f992,
    __allocator_destroy_e796, __allocator_destroy_f033, __allocator_destroy_f84a,
};
use crate::experimental::redline::copies::lib::__memory::pointer_traits::{
    __Cr___to_address_Slot_Slot_ptr_141_c55a6, __Cr___to_address_Slot_Slot_ptr_141_ca306,
    __Cr___to_address_const_Component_ptr_Component_ptr_ptr_141_1e8b9,
    __Cr___to_address_const_Tunable_ptr_Tunable_ptr_ptr_141_824f8, __to_address_Accessor,
    __to_address_AmplifyStrategyInfo, __to_address_AnnexBFunction, __to_address_Binding_ptr,
    __to_address_BuiltinFunction, __to_address_BuiltinGlobal, __to_address_BuiltinType, __to_address_Candidate,
    __to_address_CaptureTrigger, __to_address_Destructor, __to_address_DiscoveredApi, __to_address_DiscoveredMember,
    __to_address_DiscoveredSignatureEntry, __to_address_Entry, __to_address_EnumList, __to_address_ExploreArg,
    __to_address_ExploreProbe, __to_address_Expression_ptr, __to_address_FunctionState, __to_address_GenContext,
    __to_address_Generator_ptr, __to_address_Global, __to_address_Hit, __to_address_HostObject,
    __to_address_Identifier_ptr, __to_address_JsType, __to_address_JsonValue, __to_address_KnownKey,
    __to_address_Member, __to_address_MemberSlot, __to_address_Mutator_ptr, __to_address_NodeSpan,
    __to_address_Node_ptr, __to_address_OptionsBag, __to_address_Param, __to_address_PendingReference,
    __to_address_PrivateName, __to_address_ProgramPtr, __to_address_Receiver, __to_address_Reducer_ptr,
    __to_address_Region, __to_address_Rule, __to_address_Scope_ptr, __to_address_Segment, __to_address_Statement_ptr,
    __to_address_SwitchCase_ptr, __to_address_TargetFlagEntry, __to_address_TemplateElement_ptr,
    __to_address_Tunable_ptr, __to_address_Variable, __to_address_VariableDeclarator_ptr, __to_address_ViewInfo,
    __to_address_WasmSignature, __to_address_WasmType, __to_address_WatchRun, __to_address_a7ba,
    __to_address_const_BuiltinGlobal_ptr, __to_address_const_KnownKey_ptr, __to_address_const_PrivateName_ptr,
    __to_address_const_Program_ptr, __to_address_const_Variable_ptr, __to_address_const_ViewInfo_ptr,
    __to_address_pair_Slot_Statement_ptr, __to_address_pair_string_JsonValue,
    __to_address_pair_string_view_Expression_ptr, __to_address_pair_string_view_bool,
    __to_address_pair_string_view_i32, __to_address_pair_string_view_string_view, __to_address_pair_u32_f64,
    __to_address_unique_ptr_Generator, __to_address_unique_ptr_Mutator, __to_address_unique_ptr_Reducer,
    __to_address_unique_ptr_Worker, __to_address_vector_Expression_ptr, __to_address_vector_Statement_ptr,
    __to_address_vector_Statement_ptr_ptr, __to_address_vector_usize,
};
use crate::experimental::redline::copies::lib::__memory::shared_ptr::ProgramPtr;
use crate::experimental::redline::copies::lib::__memory::unique_ptr::{
    unique_ptr_Generator, unique_ptr_Mutator, unique_ptr_Reducer, unique_ptr_Worker,
};
use crate::experimental::redline::copies::lib::__utility::exception_guard::{
    __exception_guard_noexceptions_04b0, __exception_guard_noexceptions_1def, __exception_guard_noexceptions_1dfd,
    __exception_guard_noexceptions_1f0b, __exception_guard_noexceptions_1f7b, __exception_guard_noexceptions_22dd,
    __exception_guard_noexceptions_4b68, __exception_guard_noexceptions_63ae, __exception_guard_noexceptions_6a18,
    __exception_guard_noexceptions_86ca, __exception_guard_noexceptions_8872, __exception_guard_noexceptions_92d8,
    __exception_guard_noexceptions_980b, __exception_guard_noexceptions_9a6f, __exception_guard_noexceptions_a6c8,
    __exception_guard_noexceptions_af21, __exception_guard_noexceptions_b3c2, __exception_guard_noexceptions_be96,
    __exception_guard_noexceptions_c72c, __exception_guard_noexceptions_dab9, __exception_guard_noexceptions_e04f,
    __exception_guard_noexceptions_f114, __make_exception_guard_1525, __make_exception_guard_33d8,
    __make_exception_guard_3a15, __make_exception_guard_434f, __make_exception_guard_454a, __make_exception_guard_579e,
    __make_exception_guard_6428, __make_exception_guard_6ea0, __make_exception_guard_7c74, __make_exception_guard_838a,
    __make_exception_guard_9414, __make_exception_guard_9429, __make_exception_guard_ad88, __make_exception_guard_b702,
    __make_exception_guard_b771, __make_exception_guard_cde6, __make_exception_guard_e05f, __make_exception_guard_ee6c,
    __make_exception_guard_eeb5, __make_exception_guard_f062, __make_exception_guard_f0cf, __make_exception_guard_f9c9,
};
use crate::experimental::redline::copies::lib::__utility::pair::{
    pair_Slot_Statement_ptr, pair_d135, pair_string_JsonValue, pair_string_view_Expression_ptr, pair_string_view_bool,
    pair_string_view_i32, pair_u32_f64,
};
use crate::experimental::redline::copies::lib::__vector::vector::{vector_Expression_ptr, vector_Statement_ptr};
use crate::experimental::redline::copies::lib::deque::op_eq;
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
use crate::lib::__iterator::wrap_iter::__wrap_iter_string_ptr;
use crate::lib::__memory::allocator::allocator_string;
use crate::lib::__memory::allocator_traits::allocator_traits_allocator_string;
use crate::lib::__memory::uninitialized_algorithms::{
    _AllocatorDestroyRangeReverse_fd7b, __uninitialized_allocator_copy_impl_allocator_string_74e9,
};
use crate::lib::__thread::thread::thread;
use crate::lib::__vector::vector::vector_usize;
use crate::lib::deque::__deque_iterator_string_8526;
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::src::copies::lib::__algorithm::unwrap_iter::{
    __rewrap_iter_pair_u32_u32_ptr_61b1, __rewrap_iter_string_ptr_6f15, __rewrap_iter_string_view_ptr_4283,
    __rewrap_iter_u32_ptr_u32_ptr_7e41, __unwrap_iter_pair_u32_u32_ptr_3ad3, __unwrap_iter_string_ptr_a0a5,
    __unwrap_iter_string_view_ptr_1136, __unwrap_iter_u32_ptr_9efb,
};
use crate::src::copies::lib::__algorithm::unwrap_range::__unwrap_range_6b0a;
use crate::src::copies::lib::__iterator::wrap_iter::__wrap_iter_u32_ptr;
use crate::src::copies::lib::__memory::allocator::{
    allocator_pair_u32_u32, allocator_string_view, allocator_thread, allocator_u32,
};
use crate::src::copies::lib::__memory::allocator_traits::{
    allocator_traits_allocator_pair_u32_u32, allocator_traits_allocator_thread,
};
use crate::src::copies::lib::__memory::pointer_traits::{
    __to_address_pair_u32_u32, __to_address_string, __to_address_thread,
};
use crate::src::copies::lib::__utility::exception_guard::{
    __exception_guard_noexceptions_1131, __exception_guard_noexceptions_6ad7, __make_exception_guard_bce6,
    __make_exception_guard_c713,
};
use crate::src::copies::lib::__utility::pair::{pair_string_view_string_view, pair_u32_u32};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct _AllocatorDestroyRangeReverse_6b80 {
    pub __alloc_: *mut allocator_const_Tunable_ptr,
    pub __first_: *mut *mut *const Tunable,
    pub __last_: *mut *mut *const Tunable,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct _AllocatorDestroyRangeReverse_allocator_Hit_Hit_ptr {
    pub __alloc_: *mut allocator_Hit,
    pub __first_: *mut *mut Hit,
    pub __last_: *mut *mut Hit,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct _AllocatorDestroyRangeReverse_allocator_Rule_Rule_ptr {
    pub __alloc_: *mut allocator_Rule,
    pub __first_: *mut *mut Rule,
    pub __last_: *mut *mut Rule,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct _AllocatorDestroyRangeReverse_4647 {
    pub __alloc_: *mut allocator_AmplifyStrategyInfo,
    pub __first_: *mut *mut AmplifyStrategyInfo,
    pub __last_: *mut *mut AmplifyStrategyInfo,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct _AllocatorDestroyRangeReverse_6b5a {
    pub __alloc_: *mut allocator_BuiltinGlobal,
    pub __first_: *mut *mut BuiltinGlobal,
    pub __last_: *mut *mut BuiltinGlobal,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct _AllocatorDestroyRangeReverse_4a8e {
    pub __alloc_: *mut allocator_BuiltinType,
    pub __first_: *mut *mut BuiltinType,
    pub __last_: *mut *mut BuiltinType,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct _AllocatorDestroyRangeReverse_ea8d {
    pub __alloc_: *mut allocator_DiscoveredApi,
    pub __first_: *mut *mut DiscoveredApi,
    pub __last_: *mut *mut DiscoveredApi,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct _AllocatorDestroyRangeReverse_allocator_EnumList_EnumList_ptr {
    pub __alloc_: *mut allocator_EnumList,
    pub __first_: *mut *mut EnumList,
    pub __last_: *mut *mut EnumList,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct _AllocatorDestroyRangeReverse_c6fb {
    pub __alloc_: *mut allocator_ExploreArg,
    pub __first_: *mut *mut ExploreArg,
    pub __last_: *mut *mut ExploreArg,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct _AllocatorDestroyRangeReverse_bae3 {
    pub __alloc_: *mut allocator_ExploreProbe,
    pub __first_: *mut *mut ExploreProbe,
    pub __last_: *mut *mut ExploreProbe,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct _AllocatorDestroyRangeReverse_5dd3 {
    pub __alloc_: *mut allocator_TargetFlagEntry,
    pub __first_: *mut *mut Fuzzer_TargetFlagEntry,
    pub __last_: *mut *mut Fuzzer_TargetFlagEntry,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct _AllocatorDestroyRangeReverse_56d6 {
    pub __alloc_: *mut allocator_GenContext,
    pub __first_: *mut *mut GenContext,
    pub __last_: *mut *mut GenContext,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct _AllocatorDestroyRangeReverse_12e7 {
    pub __alloc_: *mut allocator_JsonValue,
    pub __first_: *mut *mut JsonValue,
    pub __last_: *mut *mut JsonValue,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct _AllocatorDestroyRangeReverse_7114 {
    pub __alloc_: *mut allocator_OptionsBag,
    pub __first_: *mut *mut OptionsBag,
    pub __last_: *mut *mut OptionsBag,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct _AllocatorDestroyRangeReverse_c3c1 {
    pub __alloc_: *mut allocator_WasmSignature,
    pub __first_: *mut *mut WasmSignature,
    pub __last_: *mut *mut WasmSignature,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct _AllocatorDestroyRangeReverse_allocator_Node_ptr_Node_ptr_ptr {
    pub __alloc_: *mut allocator_Node_ptr,
    pub __first_: *mut *mut *mut Node,
    pub __last_: *mut *mut *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct _AllocatorDestroyRangeReverse_e3d9 {
    pub __alloc_: *mut allocator_pair_string_JsonValue,
    pub __first_: *mut *mut pair_string_JsonValue,
    pub __last_: *mut *mut pair_string_JsonValue,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct _AllocatorDestroyRangeReverse_5fb6 {
    pub __alloc_: *mut allocator_pair_string_view_i32,
    pub __first_: *mut *mut pair_string_view_i32,
    pub __last_: *mut *mut pair_string_view_i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct _AllocatorDestroyRangeReverse_1067 {
    pub __alloc_: *mut allocator_pair_string_view_string_view,
    pub __first_: *mut *mut pair_string_view_string_view,
    pub __last_: *mut *mut pair_string_view_string_view,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct _AllocatorDestroyRangeReverse_b088 {
    pub __alloc_: *mut allocator_pair_u32_f64,
    pub __first_: *mut *mut pair_u32_f64,
    pub __last_: *mut *mut pair_u32_f64,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct _AllocatorDestroyRangeReverse_54aa {
    pub __alloc_: *mut allocator_ProgramPtr,
    pub __first_: *mut *mut ProgramPtr,
    pub __last_: *mut *mut ProgramPtr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct _AllocatorDestroyRangeReverse_allocator_thread_thread_ptr {
    pub __alloc_: *mut allocator_thread,
    pub __first_: *mut *mut thread,
    pub __last_: *mut *mut thread,
}

impl _AllocatorDestroyRangeReverse_6b80 {
    #[inline]
    pub unsafe fn new(
        __alloc: *mut allocator_const_Tunable_ptr,
        __first: *mut *mut *const Tunable,
        __last: *mut *mut *const Tunable,
    ) -> Self {
        Self { __alloc_: __alloc, __first_: __first, __last_: __last }
    }
}

impl _AllocatorDestroyRangeReverse_allocator_Hit_Hit_ptr {
    #[inline]
    pub unsafe fn new(__alloc: *mut allocator_Hit, __first: *mut *mut Hit, __last: *mut *mut Hit) -> Self {
        Self { __alloc_: __alloc, __first_: __first, __last_: __last }
    }
}

impl _AllocatorDestroyRangeReverse_allocator_Rule_Rule_ptr {
    #[inline]
    pub unsafe fn new(__alloc: *mut allocator_Rule, __first: *mut *mut Rule, __last: *mut *mut Rule) -> Self {
        Self { __alloc_: __alloc, __first_: __first, __last_: __last }
    }
}

impl _AllocatorDestroyRangeReverse_4647 {
    #[inline]
    pub unsafe fn new(
        __alloc: *mut allocator_AmplifyStrategyInfo,
        __first: *mut *mut AmplifyStrategyInfo,
        __last: *mut *mut AmplifyStrategyInfo,
    ) -> Self {
        Self { __alloc_: __alloc, __first_: __first, __last_: __last }
    }
}

impl _AllocatorDestroyRangeReverse_6b5a {
    #[inline]
    pub unsafe fn new(
        __alloc: *mut allocator_BuiltinGlobal,
        __first: *mut *mut BuiltinGlobal,
        __last: *mut *mut BuiltinGlobal,
    ) -> Self {
        Self { __alloc_: __alloc, __first_: __first, __last_: __last }
    }
}

impl _AllocatorDestroyRangeReverse_4a8e {
    #[inline]
    pub unsafe fn new(
        __alloc: *mut allocator_BuiltinType,
        __first: *mut *mut BuiltinType,
        __last: *mut *mut BuiltinType,
    ) -> Self {
        Self { __alloc_: __alloc, __first_: __first, __last_: __last }
    }
}

impl _AllocatorDestroyRangeReverse_ea8d {
    #[inline]
    pub unsafe fn new(
        __alloc: *mut allocator_DiscoveredApi,
        __first: *mut *mut DiscoveredApi,
        __last: *mut *mut DiscoveredApi,
    ) -> Self {
        Self { __alloc_: __alloc, __first_: __first, __last_: __last }
    }
}

impl _AllocatorDestroyRangeReverse_allocator_EnumList_EnumList_ptr {
    #[inline]
    pub unsafe fn new(
        __alloc: *mut allocator_EnumList,
        __first: *mut *mut EnumList,
        __last: *mut *mut EnumList,
    ) -> Self {
        Self { __alloc_: __alloc, __first_: __first, __last_: __last }
    }
}

impl _AllocatorDestroyRangeReverse_c6fb {
    #[inline]
    pub unsafe fn new(
        __alloc: *mut allocator_ExploreArg,
        __first: *mut *mut ExploreArg,
        __last: *mut *mut ExploreArg,
    ) -> Self {
        Self { __alloc_: __alloc, __first_: __first, __last_: __last }
    }
}

impl _AllocatorDestroyRangeReverse_bae3 {
    #[inline]
    pub unsafe fn new(
        __alloc: *mut allocator_ExploreProbe,
        __first: *mut *mut ExploreProbe,
        __last: *mut *mut ExploreProbe,
    ) -> Self {
        Self { __alloc_: __alloc, __first_: __first, __last_: __last }
    }
}

impl _AllocatorDestroyRangeReverse_5dd3 {
    #[inline]
    pub unsafe fn new(
        __alloc: *mut allocator_TargetFlagEntry,
        __first: *mut *mut Fuzzer_TargetFlagEntry,
        __last: *mut *mut Fuzzer_TargetFlagEntry,
    ) -> Self {
        Self { __alloc_: __alloc, __first_: __first, __last_: __last }
    }
}

impl _AllocatorDestroyRangeReverse_56d6 {
    #[inline]
    pub unsafe fn new(
        __alloc: *mut allocator_GenContext,
        __first: *mut *mut GenContext,
        __last: *mut *mut GenContext,
    ) -> Self {
        Self { __alloc_: __alloc, __first_: __first, __last_: __last }
    }
}

impl _AllocatorDestroyRangeReverse_12e7 {
    #[inline]
    pub unsafe fn new(
        __alloc: *mut allocator_JsonValue,
        __first: *mut *mut JsonValue,
        __last: *mut *mut JsonValue,
    ) -> Self {
        Self { __alloc_: __alloc, __first_: __first, __last_: __last }
    }
}

impl _AllocatorDestroyRangeReverse_7114 {
    #[inline]
    pub unsafe fn new(
        __alloc: *mut allocator_OptionsBag,
        __first: *mut *mut OptionsBag,
        __last: *mut *mut OptionsBag,
    ) -> Self {
        Self { __alloc_: __alloc, __first_: __first, __last_: __last }
    }
}

impl _AllocatorDestroyRangeReverse_c3c1 {
    #[inline]
    pub unsafe fn new(
        __alloc: *mut allocator_WasmSignature,
        __first: *mut *mut WasmSignature,
        __last: *mut *mut WasmSignature,
    ) -> Self {
        Self { __alloc_: __alloc, __first_: __first, __last_: __last }
    }
}

impl _AllocatorDestroyRangeReverse_allocator_Node_ptr_Node_ptr_ptr {
    #[inline]
    pub unsafe fn new(
        __alloc: *mut allocator_Node_ptr,
        __first: *mut *mut *mut Node,
        __last: *mut *mut *mut Node,
    ) -> Self {
        Self { __alloc_: __alloc, __first_: __first, __last_: __last }
    }
}

impl _AllocatorDestroyRangeReverse_e3d9 {
    #[inline]
    pub unsafe fn new(
        __alloc: *mut allocator_pair_string_JsonValue,
        __first: *mut *mut pair_string_JsonValue,
        __last: *mut *mut pair_string_JsonValue,
    ) -> Self {
        Self { __alloc_: __alloc, __first_: __first, __last_: __last }
    }
}

impl _AllocatorDestroyRangeReverse_5fb6 {
    #[inline]
    pub unsafe fn new(
        __alloc: *mut allocator_pair_string_view_i32,
        __first: *mut *mut pair_string_view_i32,
        __last: *mut *mut pair_string_view_i32,
    ) -> Self {
        Self { __alloc_: __alloc, __first_: __first, __last_: __last }
    }
}

impl _AllocatorDestroyRangeReverse_1067 {
    #[inline]
    pub unsafe fn new(
        __alloc: *mut allocator_pair_string_view_string_view,
        __first: *mut *mut pair_string_view_string_view,
        __last: *mut *mut pair_string_view_string_view,
    ) -> Self {
        Self { __alloc_: __alloc, __first_: __first, __last_: __last }
    }
}

impl _AllocatorDestroyRangeReverse_b088 {
    #[inline]
    pub unsafe fn new(
        __alloc: *mut allocator_pair_u32_f64,
        __first: *mut *mut pair_u32_f64,
        __last: *mut *mut pair_u32_f64,
    ) -> Self {
        Self { __alloc_: __alloc, __first_: __first, __last_: __last }
    }
}

impl _AllocatorDestroyRangeReverse_54aa {
    #[inline]
    pub unsafe fn new(
        __alloc: *mut allocator_ProgramPtr,
        __first: *mut *mut ProgramPtr,
        __last: *mut *mut ProgramPtr,
    ) -> Self {
        Self { __alloc_: __alloc, __first_: __first, __last_: __last }
    }
}

impl _AllocatorDestroyRangeReverse_allocator_thread_thread_ptr {
    #[inline]
    pub unsafe fn new(__alloc: *mut allocator_thread, __first: *mut *mut thread, __last: *mut *mut thread) -> Self {
        Self { __alloc_: __alloc, __first_: __first, __last_: __last }
    }
}

// Copy-construct [__first1, __last1) in [__first2, __first2 + N), where N is distance(__first1, __last1).
//
// The caller has to ensure that __first2 can hold at least N uninitialized elements. If an exception is thrown the
// already copied elements are destroyed in reverse order of their construction.
#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_a64f(
    __alloc: *mut allocator_const_Tunable_ptr,
    mut __first1: *const *mut Tunable,
    __last1: *const *mut Tunable,
    mut __first2: *mut *const Tunable,
) -> *mut *const Tunable {
    let mut destruct_first = __first2;
    let mut guard = rt::room!(__exception_guard_noexceptions_1dfd);
    __make_exception_guard_6ea0(
        &raw mut guard,
        _AllocatorDestroyRangeReverse_6b80::new(__alloc, &raw mut destruct_first, &raw mut __first2),
    );
    while __first1 != __last1 {
        allocator_traits_allocator_const_Tunable_ptr::construct_9469(
            *__alloc,
            __Cr___to_address_const_Tunable_ptr_Tunable_ptr_ptr_141_824f8(__first2),
            *__first1,
        );
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    __exception_guard_noexceptions_1dfd::__complete(&raw mut guard);
    __first2
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_allocator_Rule_d82e(
    __alloc: *mut allocator_Rule,
    mut __first1: *const Rule,
    __last1: *const Rule,
    mut __first2: *mut Rule,
) -> *mut Rule {
    let mut destruct_first = __first2;
    let mut guard = rt::room!(__exception_guard_noexceptions_92d8);
    __make_exception_guard_454a(
        &raw mut guard,
        _AllocatorDestroyRangeReverse_allocator_Rule_Rule_ptr::new(__alloc, &raw mut destruct_first, &raw mut __first2),
    );
    while __first1 != __last1 {
        allocator_traits_allocator_Rule::construct_Rule_Rule_ref_0(*__alloc, __to_address_Rule(__first2), __first1);
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    __exception_guard_noexceptions_92d8::__complete(&raw mut guard);
    __first2
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_92cd(
    __alloc: *mut allocator_AmplifyStrategyInfo,
    mut __first1: *const AmplifyStrategyInfo,
    __last1: *const AmplifyStrategyInfo,
    mut __first2: *mut AmplifyStrategyInfo,
) -> *mut AmplifyStrategyInfo {
    let mut destruct_first = __first2;
    let mut guard = rt::room!(__exception_guard_noexceptions_c72c);
    __make_exception_guard_9429(
        &raw mut guard,
        _AllocatorDestroyRangeReverse_4647::new(__alloc, &raw mut destruct_first, &raw mut __first2),
    );
    while __first1 != __last1 {
        allocator_traits_allocator_AmplifyStrategyInfo::construct_05dc(
            *__alloc,
            __to_address_AmplifyStrategyInfo(__first2),
            __first1,
        );
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    __exception_guard_noexceptions_c72c::__complete(&raw mut guard);
    __first2
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_b976(
    __alloc: *mut allocator_BuiltinGlobal,
    mut __first1: *const BuiltinGlobal,
    __last1: *const BuiltinGlobal,
    mut __first2: *mut BuiltinGlobal,
) -> *mut BuiltinGlobal {
    let mut destruct_first = __first2;
    let mut guard = rt::room!(__exception_guard_noexceptions_f114);
    __make_exception_guard_1525(
        &raw mut guard,
        _AllocatorDestroyRangeReverse_6b5a::new(__alloc, &raw mut destruct_first, &raw mut __first2),
    );
    while __first1 != __last1 {
        allocator_traits_allocator_BuiltinGlobal::construct_BuiltinGlobal_a1db(
            *__alloc,
            __to_address_BuiltinGlobal(__first2),
            __first1,
        );
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    __exception_guard_noexceptions_f114::__complete(&raw mut guard);
    __first2
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_9dea(
    __alloc: *mut allocator_BuiltinType,
    mut __first1: *const BuiltinType,
    __last1: *const BuiltinType,
    mut __first2: *mut BuiltinType,
) -> *mut BuiltinType {
    let mut destruct_first = __first2;
    let mut guard = rt::room!(__exception_guard_noexceptions_a6c8);
    __make_exception_guard_3a15(
        &raw mut guard,
        _AllocatorDestroyRangeReverse_4a8e::new(__alloc, &raw mut destruct_first, &raw mut __first2),
    );
    while __first1 != __last1 {
        allocator_traits_allocator_BuiltinType::construct_BuiltinType_BuiltinType_ref_0(
            *__alloc,
            __to_address_BuiltinType(__first2),
            __first1,
        );
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    __exception_guard_noexceptions_a6c8::__complete(&raw mut guard);
    __first2
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_59df(
    __alloc: *mut allocator_JsonValue,
    mut __first1: *const JsonValue,
    __last1: *const JsonValue,
    mut __first2: *mut JsonValue,
) -> *mut JsonValue {
    let mut destruct_first = __first2;
    let mut guard = rt::room!(__exception_guard_noexceptions_86ca);
    __make_exception_guard_434f(
        &raw mut guard,
        _AllocatorDestroyRangeReverse_12e7::new(__alloc, &raw mut destruct_first, &raw mut __first2),
    );
    while __first1 != __last1 {
        allocator_traits_allocator_JsonValue::construct_JsonValue_JsonValue_ref_0(
            *__alloc,
            __to_address_JsonValue(__first2),
            __first1,
        );
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    __exception_guard_noexceptions_86ca::__complete(&raw mut guard);
    __first2
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_1c0a(
    __alloc: *mut allocator_Node_ptr,
    mut __first1: *mut *mut Statement,
    __last1: *mut *mut Statement,
    mut __first2: *mut *mut Node,
) -> *mut *mut Node {
    let mut destruct_first = __first2;
    let mut guard = rt::room!(__exception_guard_noexceptions_1f0b);
    __make_exception_guard_b702(
        &raw mut guard,
        _AllocatorDestroyRangeReverse_allocator_Node_ptr_Node_ptr_ptr::new(
            __alloc,
            &raw mut destruct_first,
            &raw mut __first2,
        ),
    );
    while __first1 != __last1 {
        allocator_traits_allocator_Node_ptr::construct_Node_ptr_Statement_ptr_ref_0(
            *__alloc,
            __to_address_Node_ptr(__first2),
            *__first1,
        );
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    __exception_guard_noexceptions_1f0b::__complete(&raw mut guard);
    __first2
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_80c3(
    __alloc: *mut allocator_pair_string_JsonValue,
    mut __first1: *const pair_string_JsonValue,
    __last1: *const pair_string_JsonValue,
    mut __first2: *mut pair_string_JsonValue,
) -> *mut pair_string_JsonValue {
    let mut destruct_first = __first2;
    let mut guard = rt::room!(__exception_guard_noexceptions_dab9);
    __make_exception_guard_f062(
        &raw mut guard,
        _AllocatorDestroyRangeReverse_e3d9::new(__alloc, &raw mut destruct_first, &raw mut __first2),
    );
    while __first1 != __last1 {
        allocator_traits_allocator_pair_string_JsonValue::construct_429a(
            *__alloc,
            __to_address_pair_string_JsonValue(__first2),
            __first1,
        );
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    __exception_guard_noexceptions_dab9::__complete(&raw mut guard);
    __first2
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_d52c(
    __alloc: *mut allocator_pair_string_view_i32,
    mut __first1: *const pair_string_view_i32,
    __last1: *const pair_string_view_i32,
    mut __first2: *mut pair_string_view_i32,
) -> *mut pair_string_view_i32 {
    let mut destruct_first = __first2;
    let mut guard = rt::room!(__exception_guard_noexceptions_e04f);
    __make_exception_guard_7c74(
        &raw mut guard,
        _AllocatorDestroyRangeReverse_5fb6::new(__alloc, &raw mut destruct_first, &raw mut __first2),
    );
    while __first1 != __last1 {
        allocator_traits_allocator_pair_string_view_i32::construct_4952(
            *__alloc,
            __to_address_pair_string_view_i32(__first2),
            __first1,
        );
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    __exception_guard_noexceptions_e04f::__complete(&raw mut guard);
    __first2
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_e6ca(
    __alloc: *mut allocator_pair_string_view_string_view,
    mut __first1: *const pair_string_view_string_view,
    __last1: *const pair_string_view_string_view,
    mut __first2: *mut pair_string_view_string_view,
) -> *mut pair_string_view_string_view {
    let mut destruct_first = __first2;
    let mut guard = rt::room!(__exception_guard_noexceptions_af21);
    __make_exception_guard_9414(
        &raw mut guard,
        _AllocatorDestroyRangeReverse_1067::new(__alloc, &raw mut destruct_first, &raw mut __first2),
    );
    while __first1 != __last1 {
        allocator_traits_d00c::construct_c06a(*__alloc, __to_address_pair_string_view_string_view(__first2), __first1);
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    __exception_guard_noexceptions_af21::__complete(&raw mut guard);
    __first2
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_fc01(
    __alloc: *mut allocator_pair_u32_f64,
    mut __first1: *const pair_u32_f64,
    __last1: *const pair_u32_f64,
    mut __first2: *mut pair_u32_f64,
) -> *mut pair_u32_f64 {
    let mut destruct_first = __first2;
    let mut guard = rt::room!(__exception_guard_noexceptions_8872);
    __make_exception_guard_b771(
        &raw mut guard,
        _AllocatorDestroyRangeReverse_b088::new(__alloc, &raw mut destruct_first, &raw mut __first2),
    );
    while __first1 != __last1 {
        allocator_traits_allocator_pair_u32_f64::construct_pair_u32_f64_pair_u32_f64_ref_0(
            *__alloc,
            __to_address_pair_u32_f64(__first2),
            *__first1,
        );
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    __exception_guard_noexceptions_8872::__complete(&raw mut guard);
    __first2
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_2824(
    __alloc: *mut allocator_pair_u32_u32,
    mut __first1: *const pair_u32_u32,
    __last1: *const pair_u32_u32,
    mut __first2: *mut pair_u32_u32,
) -> *mut pair_u32_u32 {
    let mut destruct_first = __first2;
    let mut guard = rt::room!(__exception_guard_noexceptions_6ad7);
    __make_exception_guard_bce6(
        &raw mut guard,
        _AllocatorDestroyRangeReverse_fd7b::new(__alloc, &raw mut destruct_first, &raw mut __first2),
    );
    while __first1 != __last1 {
        allocator_traits_allocator_pair_u32_u32::construct_pair_u32_u32_pair_u32_u32_ref_0(
            *__alloc,
            __to_address_pair_u32_u32(__first2),
            *__first1,
        );
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    __exception_guard_noexceptions_6ad7::__complete(&raw mut guard);
    __first2
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_84e2(
    __alloc: *mut allocator_ProgramPtr,
    mut __first1: *const ProgramPtr,
    __last1: *const ProgramPtr,
    mut __first2: *mut ProgramPtr,
) -> *mut ProgramPtr {
    let mut destruct_first = __first2;
    let mut guard = rt::room!(__exception_guard_noexceptions_04b0);
    __make_exception_guard_33d8(
        &raw mut guard,
        _AllocatorDestroyRangeReverse_54aa::new(__alloc, &raw mut destruct_first, &raw mut __first2),
    );
    while __first1 != __last1 {
        allocator_traits_allocator_ProgramPtr::construct_ProgramPtr_ProgramPtr_ref_0(
            *__alloc,
            __to_address_ProgramPtr(__first2),
            *__first1,
        );
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    __exception_guard_noexceptions_04b0::__complete(&raw mut guard);
    __first2
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_allocator_string_7174(
    __alloc: *mut allocator_string,
    mut __first1: __deque_iterator_string_8526,
    __last1: __deque_iterator_string_8526,
    mut __first2: *mut string,
) -> *mut string {
    let mut destruct_first = __first2;
    let mut guard = rt::room!(__exception_guard_noexceptions_1131);
    __make_exception_guard_c713(&raw mut guard, _AllocatorDestroyRangeReverse_allocator_string_string_ptr::__Cr_new_allocator_string_ref_string_ptr_ref_string_ptr__7999a(__alloc, &raw mut destruct_first, &raw mut __first2));
    while !op_eq(__first1, __last1) {
        allocator_traits_allocator_string::__Cr_construct_string_string_ref_0_allocator_string_ref_string_ptr_string_ref_361_19ab0(*__alloc, __to_address_string(__first2), __first1.__Cr_op_deref_const_7bb83());
        __deque_iterator_string_8526::__Cr_op_inc_ee65f(&raw mut __first1);
        __first2 = __first2.add(1);
    }
    __exception_guard_noexceptions_1131::__complete(&raw mut guard);
    __first2
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_allocator_string_74df(
    __alloc: *mut allocator_string,
    mut __first1: *mut string,
    __last1: *mut string,
    mut __first2: *mut string,
) -> *mut string {
    let mut destruct_first = __first2;
    let mut guard = rt::room!(__exception_guard_noexceptions_1131);
    __make_exception_guard_c713(&raw mut guard, _AllocatorDestroyRangeReverse_allocator_string_string_ptr::__Cr_new_allocator_string_ref_string_ptr_ref_string_ptr__7999a(__alloc, &raw mut destruct_first, &raw mut __first2));
    while __first1 != __last1 {
        allocator_traits_allocator_string::__Cr_construct_string_string_ref_0_allocator_string_ref_string_ptr_string_ref_361_19ab0(*__alloc, __to_address_string(__first2), __first1);
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    __exception_guard_noexceptions_1131::__complete(&raw mut guard);
    __first2
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_d58d(
    p1: allocator_const_Component_ptr,
    __first1: *const *const Component,
    __last1: *const *const Component,
    __first2: *mut *const Component,
) -> *mut *const Component {
    copy_0f96(__first1, __last1, __first2)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_9299(
    p1: allocator_FakeComponent_ptr,
    __first1: *const *mut FakeComponent,
    __last1: *const *mut FakeComponent,
    __first2: *mut *mut FakeComponent,
) -> *mut *mut FakeComponent {
    copy_53cb(__first1, __last1, __first2)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_allocator_Param_267c(
    p1: allocator_Param,
    __first1: *const Param,
    __last1: *const Param,
    __first2: *mut Param,
) -> *mut Param {
    copy_const_Param_ptr_Param_ptr(__first1, __last1, __first2)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_2ca6(
    p1: allocator_ApiGenerator,
    __first1: *const ApiGenerator,
    __last1: *const ApiGenerator,
    __first2: *mut ApiGenerator,
) -> *mut ApiGenerator {
    copy_3ff6(__first1, __last1, __first2)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_ce21(
    p1: allocator_ArgSpec,
    __first1: *const ArgSpec,
    __last1: *const ArgSpec,
    __first2: *mut ArgSpec,
) -> *mut ArgSpec {
    copy_const_ArgSpec_ptr_ArgSpec_ptr(__first1, __last1, __first2)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_f255(
    p1: allocator_BuiltinFunction,
    __first1: *const BuiltinFunction,
    __last1: *const BuiltinFunction,
    __first2: *mut BuiltinFunction,
) -> *mut BuiltinFunction {
    copy_b046(__first1, __last1, __first2)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_3a5a(
    p1: allocator_CaptureTrigger,
    __first1: *const CaptureTrigger,
    __last1: *const CaptureTrigger,
    __first2: *mut CaptureTrigger,
) -> *mut CaptureTrigger {
    copy_124b(__first1, __last1, __first2)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_b842(
    p1: allocator_Generator_ptr,
    __first1: *const *mut Generator,
    __last1: *const *mut Generator,
    __first2: *mut *mut Generator,
) -> *mut *mut Generator {
    copy_0c37(__first1, __last1, __first2)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_allocator_JsType_9e0b(
    p1: allocator_JsType,
    __first1: *const JsType,
    __last1: *const JsType,
    __first2: *mut JsType,
) -> *mut JsType {
    copy_const_JsType_ptr_JsType_ptr(__first1, __last1, __first2)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_allocator_JsType_JsType_JsType_0(
    p1: allocator_JsType,
    __first1: *mut JsType,
    __last1: *mut JsType,
    __first2: *mut JsType,
) -> *mut JsType {
    copy_JsType_ptr_JsType_ptr(__first1, __last1, __first2)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_16f1(
    p1: allocator_KnownKey,
    __first1: *const KnownKey,
    __last1: *const KnownKey,
    __first2: *mut KnownKey,
) -> *mut KnownKey {
    copy_const_KnownKey_ptr_KnownKey_ptr(__first1, __last1, __first2)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_d0d9(
    p1: allocator_Mutator_ptr,
    __first1: *const *mut Mutator,
    __last1: *const *mut Mutator,
    __first2: *mut *mut Mutator,
) -> *mut *mut Mutator {
    copy_da93(__first1, __last1, __first2)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_14d2(
    p1: allocator_NativeFunction,
    __first1: *const NativeFunction,
    __last1: *const NativeFunction,
    __first2: *mut NativeFunction,
) -> *mut NativeFunction {
    copy_13c9(__first1, __last1, __first2)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_32ae(
    p1: allocator_OptionKey,
    __first1: *const OptionKey,
    __last1: *const OptionKey,
    __first2: *mut OptionKey,
) -> *mut OptionKey {
    copy_49fb(__first1, __last1, __first2)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_8c9e(
    p1: allocator_ParamSpec,
    __first1: *const ParamSpec,
    __last1: *const ParamSpec,
    __first2: *mut ParamSpec,
) -> *mut ParamSpec {
    copy_9eb4(__first1, __last1, __first2)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_2b81(
    p1: allocator_PrivateName,
    __first1: *const PrivateName,
    __last1: *const PrivateName,
    __first2: *mut PrivateName,
) -> *mut PrivateName {
    copy_8876(__first1, __last1, __first2)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_0e7a(
    p1: allocator_ShapesGenerator,
    __first1: *const ShapesGenerator,
    __last1: *const ShapesGenerator,
    __first2: *mut ShapesGenerator,
) -> *mut ShapesGenerator {
    copy_4a96(__first1, __last1, __first2)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_1578(
    p1: allocator_Variable,
    __first1: *const Variable,
    __last1: *const Variable,
    __first2: *mut Variable,
) -> *mut Variable {
    copy_const_Variable_ptr_Variable_ptr(__first1, __last1, __first2)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_f210(
    p1: allocator_WasmType,
    __first1: *const WasmType,
    __last1: *const WasmType,
    __first2: *mut WasmType,
) -> *mut WasmType {
    copy_const_WasmType_ptr_WasmType_ptr(__first1, __last1, __first2)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_00bd(
    p1: allocator_WasmType,
    __first1: *mut WasmType,
    __last1: *mut WasmType,
    __first2: *mut WasmType,
) -> *mut WasmType {
    copy_WasmType_ptr_WasmType_ptr(__first1, __last1, __first2)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_2990(
    p1: allocator_Expression_ptr,
    __first1: *mut *mut Expression,
    __last1: *mut *mut Expression,
    __first2: *mut *mut Expression,
) -> *mut *mut Expression {
    copy_040a(__first1, __last1, __first2)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_63dd(
    p1: allocator_Expression_ptr,
    __first1: *const *mut Expression,
    __last1: *const *mut Expression,
    __first2: *mut *mut Expression,
) -> *mut *mut Expression {
    copy_b228(__first1, __last1, __first2)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_036d(
    p1: allocator_Node_ptr,
    __first1: *mut *mut Node,
    __last1: *mut *mut Node,
    __first2: *mut *mut Node,
) -> *mut *mut Node {
    copy_Node_ptr_ptr_Node_ptr_ptr(__first1, __last1, __first2)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_e631(
    p1: allocator_Node_ptr,
    __first1: *const *mut Node,
    __last1: *const *mut Node,
    __first2: *mut *mut Node,
) -> *mut *mut Node {
    copy_const_Node_ptr_ptr_Node_ptr_ptr(__first1, __last1, __first2)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_5e3b(
    p1: allocator_Statement_ptr,
    __first1: *mut *mut Statement,
    __last1: *mut *mut Statement,
    __first2: *mut *mut Statement,
) -> *mut *mut Statement {
    copy_832b(__first1, __last1, __first2)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_5afe(
    p1: allocator_Statement_ptr,
    __first1: *const *mut Statement,
    __last1: *const *mut Statement,
    __first2: *mut *mut Statement,
) -> *mut *mut Statement {
    copy_f584(__first1, __last1, __first2)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_145e(
    p1: allocator_SwitchCase_ptr,
    __first1: *mut *mut SwitchCase,
    __last1: *mut *mut SwitchCase,
    __first2: *mut *mut SwitchCase,
) -> *mut *mut SwitchCase {
    copy_f414(__first1, __last1, __first2)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_e34c(
    p1: allocator_SwitchCase_ptr,
    __first1: *const *mut SwitchCase,
    __last1: *const *mut SwitchCase,
    __first2: *mut *mut SwitchCase,
) -> *mut *mut SwitchCase {
    copy_6a5b(__first1, __last1, __first2)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_514d(
    p1: allocator_TemplateElement_ptr,
    __first1: *const *mut TemplateElement,
    __last1: *const *mut TemplateElement,
    __first2: *mut *mut TemplateElement,
) -> *mut *mut TemplateElement {
    copy_f068(__first1, __last1, __first2)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_1032(
    p1: allocator_VariableDeclarator_ptr,
    __first1: *mut *mut VariableDeclarator,
    __last1: *mut *mut VariableDeclarator,
    __first2: *mut *mut VariableDeclarator,
) -> *mut *mut VariableDeclarator {
    copy_1cd1(__first1, __last1, __first2)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_9f8d(
    p1: allocator_VariableDeclarator_ptr,
    __first1: *const *mut VariableDeclarator,
    __last1: *const *mut VariableDeclarator,
    __first2: *mut *mut VariableDeclarator,
) -> *mut *mut VariableDeclarator {
    copy_f2d1(__first1, __last1, __first2)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_6be6(
    p1: allocator_string_view,
    __first1: *const string_view,
    __last1: *const string_view,
    __first2: *mut string_view,
) -> *mut string_view {
    copy_6ac2(__first1, __last1, __first2)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_allocator_u32_u32_u32_0(
    p1: allocator_u32,
    __first1: *mut u32,
    __last1: *mut u32,
    __first2: *mut u32,
) -> *mut u32 {
    copy_u32_ptr_u32_ptr(__first1, __last1, __first2)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_5a6b(
    __alloc: allocator_const_Component_ptr,
    __first1: *const *const Component,
    __last1: *const *const Component,
    __first2: *mut *const Component,
) -> *mut *const Component {
    let unwrapped_range = __unwrap_range_7715(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_d58d(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_5047(__first2),
    );
    __rewrap_iter_30fe(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_abe7(
    __alloc: *mut allocator_const_Tunable_ptr,
    __first1: __wrap_iter_const_Tunable_ptr_ptr,
    __last1: __wrap_iter_const_Tunable_ptr_ptr,
    __first2: *mut *const Tunable,
) -> *mut *const Tunable {
    let unwrapped_range = __unwrap_range_f2f6(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_a64f(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_Tunable_ptr_ptr_7d88(__first2),
    );
    __rewrap_iter_Tunable_ptr_ptr_0e0d(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_57ce(
    __alloc: allocator_FakeComponent_ptr,
    __first1: *const *mut FakeComponent,
    __last1: *const *mut FakeComponent,
    __first2: *mut *mut FakeComponent,
) -> *mut *mut FakeComponent {
    let unwrapped_range = __unwrap_range_0b78(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_9299(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_85f0(__first2),
    );
    __rewrap_iter_3d4b(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_allocator_Param_8140(
    __alloc: allocator_Param,
    __first1: *const Param,
    __last1: *const Param,
    __first2: *mut Param,
) -> *mut Param {
    let unwrapped_range = __unwrap_range_const_Param_ptr_const_Param_ptr(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_allocator_Param_267c(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_Param_ptr_ed30(__first2),
    );
    __rewrap_iter_Param_ptr_f467(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_allocator_Rule_67a7(
    __alloc: *mut allocator_Rule,
    __first1: *const Rule,
    __last1: *const Rule,
    __first2: *mut Rule,
) -> *mut Rule {
    let unwrapped_range = __unwrap_range_const_Rule_ptr_const_Rule_ptr(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_allocator_Rule_d82e(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_Rule_ptr_9c4a(__first2),
    );
    __rewrap_iter_Rule_ptr_fa27(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_61c7(
    __alloc: *mut allocator_AmplifyStrategyInfo,
    __first1: *const AmplifyStrategyInfo,
    __last1: *const AmplifyStrategyInfo,
    __first2: *mut AmplifyStrategyInfo,
) -> *mut AmplifyStrategyInfo {
    let unwrapped_range = __unwrap_range_670e(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_92cd(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_e346(__first2),
    );
    __rewrap_iter_fc53(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_a866(
    __alloc: allocator_ApiGenerator,
    __first1: *const ApiGenerator,
    __last1: *const ApiGenerator,
    __first2: *mut ApiGenerator,
) -> *mut ApiGenerator {
    let unwrapped_range = __unwrap_range_f24c(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_2ca6(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_ApiGenerator_ptr_20c9(__first2),
    );
    __rewrap_iter_ApiGenerator_ptr_b637(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_b663(
    __alloc: allocator_ArgSpec,
    __first1: *const ArgSpec,
    __last1: *const ArgSpec,
    __first2: *mut ArgSpec,
) -> *mut ArgSpec {
    let unwrapped_range = __unwrap_range_63e4(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_ce21(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_ArgSpec_ptr_622d(__first2),
    );
    __rewrap_iter_ArgSpec_ptr_335f(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_2e1a(
    __alloc: allocator_BuiltinFunction,
    __first1: *const BuiltinFunction,
    __last1: *const BuiltinFunction,
    __first2: *mut BuiltinFunction,
) -> *mut BuiltinFunction {
    let unwrapped_range = __unwrap_range_3b8c(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_f255(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_d88a(__first2),
    );
    __rewrap_iter_002b(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_3b3c(
    __alloc: *mut allocator_BuiltinGlobal,
    __first1: *const BuiltinGlobal,
    __last1: *const BuiltinGlobal,
    __first2: *mut BuiltinGlobal,
) -> *mut BuiltinGlobal {
    let unwrapped_range = __unwrap_range_5c3d(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_b976(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_5751(__first2),
    );
    __rewrap_iter_d306(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_796f(
    __alloc: *mut allocator_BuiltinType,
    __first1: *const BuiltinType,
    __last1: *const BuiltinType,
    __first2: *mut BuiltinType,
) -> *mut BuiltinType {
    let unwrapped_range = __unwrap_range_8579(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_9dea(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_BuiltinType_ptr_d9e3(__first2),
    );
    __rewrap_iter_BuiltinType_ptr_62d9(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_5d9f(
    __alloc: allocator_CaptureTrigger,
    __first1: *const CaptureTrigger,
    __last1: *const CaptureTrigger,
    __first2: *mut CaptureTrigger,
) -> *mut CaptureTrigger {
    let unwrapped_range = __unwrap_range_862b(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_3a5a(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_339c(__first2),
    );
    __rewrap_iter_783c(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_e887(
    __alloc: allocator_Generator_ptr,
    __first1: *const *mut Generator,
    __last1: *const *mut Generator,
    __first2: *mut *mut Generator,
) -> *mut *mut Generator {
    let unwrapped_range = __unwrap_range_aac3(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_b842(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_ce1e(__first2),
    );
    __rewrap_iter_624e(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_allocator_JsType_dc4c(
    __alloc: allocator_JsType,
    __first1: *const JsType,
    __last1: *const JsType,
    __first2: *mut JsType,
) -> *mut JsType {
    let unwrapped_range = __unwrap_range_const_JsType_ptr_4db4(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_allocator_JsType_9e0b(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_JsType_ptr_9738(__first2),
    );
    __rewrap_iter_JsType_ptr_7477(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_allocator_JsType_d92d(
    __alloc: allocator_JsType,
    __first1: __wrap_iter_JsType_ptr,
    __last1: __wrap_iter_JsType_ptr,
    __first2: *mut JsType,
) -> *mut JsType {
    let unwrapped_range = __unwrap_range_84dd(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_allocator_JsType_JsType_JsType_0(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_JsType_ptr_9738(__first2),
    );
    __rewrap_iter_JsType_ptr_7477(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_7f8e(
    __alloc: *mut allocator_JsonValue,
    __first1: *const JsonValue,
    __last1: *const JsonValue,
    __first2: *mut JsonValue,
) -> *mut JsonValue {
    let unwrapped_range = __unwrap_range_ad81(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_59df(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_JsonValue_ptr_0d17(__first2),
    );
    __rewrap_iter_JsonValue_ptr_6d98(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_0ae5(
    __alloc: allocator_KnownKey,
    __first1: *const KnownKey,
    __last1: *const KnownKey,
    __first2: *mut KnownKey,
) -> *mut KnownKey {
    let unwrapped_range = __unwrap_range_2262(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_16f1(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_KnownKey_ptr_5828(__first2),
    );
    __rewrap_iter_KnownKey_ptr_d776(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_db3f(
    __alloc: allocator_Mutator_ptr,
    __first1: *const *mut Mutator,
    __last1: *const *mut Mutator,
    __first2: *mut *mut Mutator,
) -> *mut *mut Mutator {
    let unwrapped_range = __unwrap_range_f354(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_d0d9(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_Mutator_ptr_ptr_4a8c(__first2),
    );
    __rewrap_iter_Mutator_ptr_ptr_c608(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_3463(
    __alloc: allocator_NativeFunction,
    __first1: *const NativeFunction,
    __last1: *const NativeFunction,
    __first2: *mut NativeFunction,
) -> *mut NativeFunction {
    let unwrapped_range = __unwrap_range_9efb(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_14d2(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_f5b3(__first2),
    );
    __rewrap_iter_4a51(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_6a91(
    __alloc: allocator_OptionKey,
    __first1: *const OptionKey,
    __last1: *const OptionKey,
    __first2: *mut OptionKey,
) -> *mut OptionKey {
    let unwrapped_range = __unwrap_range_fd12(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_32ae(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_OptionKey_ptr_c8ac(__first2),
    );
    __rewrap_iter_OptionKey_ptr_3507(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_89ef(
    __alloc: allocator_ParamSpec,
    __first1: *const ParamSpec,
    __last1: *const ParamSpec,
    __first2: *mut ParamSpec,
) -> *mut ParamSpec {
    let unwrapped_range = __unwrap_range_c9b2(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_8c9e(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_ParamSpec_ptr_c3d5(__first2),
    );
    __rewrap_iter_ParamSpec_ptr_9eab(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_ef62(
    __alloc: allocator_PrivateName,
    __first1: *const PrivateName,
    __last1: *const PrivateName,
    __first2: *mut PrivateName,
) -> *mut PrivateName {
    let unwrapped_range = __unwrap_range_1b86(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_2b81(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_PrivateName_ptr_c39b(__first2),
    );
    __rewrap_iter_PrivateName_ptr_45e8(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_e14a(
    __alloc: allocator_ShapesGenerator,
    __first1: *const ShapesGenerator,
    __last1: *const ShapesGenerator,
    __first2: *mut ShapesGenerator,
) -> *mut ShapesGenerator {
    let unwrapped_range = __unwrap_range_8b82(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_0e7a(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_e8c3(__first2),
    );
    __rewrap_iter_3e70(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_d66b(
    __alloc: allocator_Variable,
    __first1: *const Variable,
    __last1: *const Variable,
    __first2: *mut Variable,
) -> *mut Variable {
    let unwrapped_range = __unwrap_range_cb2a(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_1578(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_Variable_ptr_94a6(__first2),
    );
    __rewrap_iter_Variable_ptr_3100(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_4f41(
    __alloc: allocator_WasmType,
    __first1: *const WasmType,
    __last1: *const WasmType,
    __first2: *mut WasmType,
) -> *mut WasmType {
    let unwrapped_range = __unwrap_range_5b56(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_f210(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_WasmType_ptr_d98c(__first2),
    );
    __rewrap_iter_WasmType_ptr_e9d5(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_c7cf(
    __alloc: allocator_WasmType,
    __first1: __wrap_iter_WasmType_ptr,
    __last1: __wrap_iter_WasmType_ptr,
    __first2: *mut WasmType,
) -> *mut WasmType {
    let unwrapped_range = __unwrap_range_22e9(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_00bd(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_WasmType_ptr_d98c(__first2),
    );
    __rewrap_iter_WasmType_ptr_e9d5(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_502f(
    __alloc: allocator_Expression_ptr,
    __first1: *const *mut Expression,
    __last1: *const *mut Expression,
    __first2: *mut *mut Expression,
) -> *mut *mut Expression {
    let unwrapped_range = __unwrap_range_1369(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_63dd(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_9888(__first2),
    );
    __rewrap_iter_d245(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_4f37(
    __alloc: allocator_Expression_ptr,
    __first1: __wrap_iter_Expression_ptr_ptr,
    __last1: __wrap_iter_Expression_ptr_ptr,
    __first2: *mut *mut Expression,
) -> *mut *mut Expression {
    let unwrapped_range = __unwrap_range_456b(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_2990(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_9888(__first2),
    );
    __rewrap_iter_d245(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_5aa2(
    __alloc: allocator_Node_ptr,
    __first1: *const *mut Node,
    __last1: *const *mut Node,
    __first2: *mut *mut Node,
) -> *mut *mut Node {
    let unwrapped_range = __unwrap_range_d325(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_e631(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_Node_ptr_ptr_ed9b(__first2),
    );
    __rewrap_iter_Node_ptr_ptr_abae(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_569a(
    __alloc: allocator_Node_ptr,
    __first1: __wrap_iter_Node_ptr_ptr,
    __last1: __wrap_iter_Node_ptr_ptr,
    __first2: *mut *mut Node,
) -> *mut *mut Node {
    let unwrapped_range = __unwrap_range_6393(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_036d(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_Node_ptr_ptr_ed9b(__first2),
    );
    __rewrap_iter_Node_ptr_ptr_abae(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_d72d(
    __alloc: *mut allocator_Node_ptr,
    __first1: __wrap_iter_Statement_ptr_ptr,
    __last1: __wrap_iter_Statement_ptr_ptr,
    __first2: *mut *mut Node,
) -> *mut *mut Node {
    let unwrapped_range = __unwrap_range_333e(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_1c0a(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_Node_ptr_ptr_ed9b(__first2),
    );
    __rewrap_iter_Node_ptr_ptr_abae(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_f8fb(
    __alloc: allocator_Statement_ptr,
    __first1: *const *mut Statement,
    __last1: *const *mut Statement,
    __first2: *mut *mut Statement,
) -> *mut *mut Statement {
    let unwrapped_range = __unwrap_range_38b7(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_5afe(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_baa2(__first2),
    );
    __rewrap_iter_f51c(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_9cf0(
    __alloc: allocator_Statement_ptr,
    __first1: __wrap_iter_Statement_ptr_ptr,
    __last1: __wrap_iter_Statement_ptr_ptr,
    __first2: *mut *mut Statement,
) -> *mut *mut Statement {
    let unwrapped_range = __unwrap_range_333e(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_5e3b(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_baa2(__first2),
    );
    __rewrap_iter_f51c(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_5e44(
    __alloc: allocator_Statement_ptr,
    __first1: __wrap_iter_const_Statement_ptr_ptr,
    __last1: __wrap_iter_const_Statement_ptr_ptr,
    __first2: *mut *mut Statement,
) -> *mut *mut Statement {
    let unwrapped_range = __unwrap_range_e013(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_5afe(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_baa2(__first2),
    );
    __rewrap_iter_f51c(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_de35(
    __alloc: allocator_SwitchCase_ptr,
    __first1: *const *mut SwitchCase,
    __last1: *const *mut SwitchCase,
    __first2: *mut *mut SwitchCase,
) -> *mut *mut SwitchCase {
    let unwrapped_range = __unwrap_range_f710(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_e34c(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_9066(__first2),
    );
    __rewrap_iter_58c3(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_9da6(
    __alloc: allocator_SwitchCase_ptr,
    __first1: __wrap_iter_SwitchCase_ptr_ptr,
    __last1: __wrap_iter_SwitchCase_ptr_ptr,
    __first2: *mut *mut SwitchCase,
) -> *mut *mut SwitchCase {
    let unwrapped_range = __unwrap_range_ef93(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_145e(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_9066(__first2),
    );
    __rewrap_iter_58c3(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_6adc(
    __alloc: allocator_TemplateElement_ptr,
    __first1: *const *mut TemplateElement,
    __last1: *const *mut TemplateElement,
    __first2: *mut *mut TemplateElement,
) -> *mut *mut TemplateElement {
    let unwrapped_range = __unwrap_range_3de8(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_514d(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_17bd(__first2),
    );
    __rewrap_iter_660e(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_431d(
    __alloc: allocator_VariableDeclarator_ptr,
    __first1: *const *mut VariableDeclarator,
    __last1: *const *mut VariableDeclarator,
    __first2: *mut *mut VariableDeclarator,
) -> *mut *mut VariableDeclarator {
    let unwrapped_range = __unwrap_range_78b9(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_9f8d(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_7c52(__first2),
    );
    __rewrap_iter_6c4d(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_6fe2(
    __alloc: allocator_VariableDeclarator_ptr,
    __first1: __wrap_iter_VariableDeclarator_ptr_ptr,
    __last1: __wrap_iter_VariableDeclarator_ptr_ptr,
    __first2: *mut *mut VariableDeclarator,
) -> *mut *mut VariableDeclarator {
    let unwrapped_range = __unwrap_range_d2be(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_1032(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_7c52(__first2),
    );
    __rewrap_iter_6c4d(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_d9af(
    __alloc: *mut allocator_pair_string_JsonValue,
    __first1: *const pair_string_JsonValue,
    __last1: *const pair_string_JsonValue,
    __first2: *mut pair_string_JsonValue,
) -> *mut pair_string_JsonValue {
    let unwrapped_range = __unwrap_range_a76a(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_80c3(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_2cfe(__first2),
    );
    __rewrap_iter_5760(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_b16c(
    __alloc: *mut allocator_pair_string_view_i32,
    __first1: *const pair_string_view_i32,
    __last1: *const pair_string_view_i32,
    __first2: *mut pair_string_view_i32,
) -> *mut pair_string_view_i32 {
    let unwrapped_range = __unwrap_range_4d92(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_d52c(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_16e6(__first2),
    );
    __rewrap_iter_9e74(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_49f9(
    __alloc: *mut allocator_pair_string_view_string_view,
    __first1: *const pair_string_view_string_view,
    __last1: *const pair_string_view_string_view,
    __first2: *mut pair_string_view_string_view,
) -> *mut pair_string_view_string_view {
    let unwrapped_range = __unwrap_range_d3b2(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_e6ca(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_321f(__first2),
    );
    __rewrap_iter_6094(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_751a(
    __alloc: *mut allocator_pair_u32_f64,
    __first1: *const pair_u32_f64,
    __last1: *const pair_u32_f64,
    __first2: *mut pair_u32_f64,
) -> *mut pair_u32_f64 {
    let unwrapped_range = __unwrap_range_13f3(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_fc01(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_pair_u32_f64_ptr_d7e7(__first2),
    );
    __rewrap_iter_pair_u32_f64_ptr_1418(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_2856(
    __alloc: *mut allocator_pair_u32_u32,
    __first1: *const pair_u32_u32,
    __last1: *const pair_u32_u32,
    __first2: *mut pair_u32_u32,
) -> *mut pair_u32_u32 {
    let unwrapped_range = __unwrap_range_62df(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_2824(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_pair_u32_u32_ptr_3ad3(__first2),
    );
    __rewrap_iter_pair_u32_u32_ptr_61b1(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_cc41(
    __alloc: *mut allocator_ProgramPtr,
    __first1: *const ProgramPtr,
    __last1: *const ProgramPtr,
    __first2: *mut ProgramPtr,
) -> *mut ProgramPtr {
    let unwrapped_range = __unwrap_range_c268(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_84e2(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_ProgramPtr_ptr_ce46(__first2),
    );
    __rewrap_iter_ProgramPtr_ptr_492e(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_allocator_string_d88b(
    __alloc: *mut allocator_string,
    __first1: *const string_view,
    __last1: *const string_view,
    __first2: *mut string,
) -> *mut string {
    let unwrapped_range = __unwrap_range_2aad(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_allocator_string_74e9(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_string_ptr_a0a5(__first2),
    );
    __rewrap_iter_string_ptr_6f15(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_allocator_string_3df8(
    __alloc: *mut allocator_string,
    __first1: __deque_iterator_string_8526,
    __last1: __deque_iterator_string_8526,
    __first2: *mut string,
) -> *mut string {
    let unwrapped_range = __unwrap_range_8161(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_allocator_string_7174(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_string_ptr_a0a5(__first2),
    );
    __rewrap_iter_string_ptr_6f15(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_allocator_string_623a(
    __alloc: *mut allocator_string,
    __first1: __wrap_iter_string_ptr,
    __last1: __wrap_iter_string_ptr,
    __first2: *mut string,
) -> *mut string {
    let unwrapped_range = __unwrap_range_6b0a(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_allocator_string_74df(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_string_ptr_a0a5(__first2),
    );
    __rewrap_iter_string_ptr_6f15(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_2cc8(
    __alloc: allocator_string_view,
    __first1: *const string_view,
    __last1: *const string_view,
    __first2: *mut string_view,
) -> *mut string_view {
    let unwrapped_range = __unwrap_range_2aad(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_6be6(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_string_view_ptr_1136(__first2),
    );
    __rewrap_iter_string_view_ptr_4283(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_allocator_u32_e623(
    __alloc: allocator_u32,
    __first1: __wrap_iter_u32_ptr,
    __last1: __wrap_iter_u32_ptr,
    __first2: *mut u32,
) -> *mut u32 {
    let unwrapped_range = __unwrap_range_5390(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_allocator_u32_u32_u32_0(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_u32_ptr_9efb(__first2),
    );
    __rewrap_iter_u32_ptr_u32_ptr_7e41(__first2, result)
}

// __uninitialized_allocator_relocate relocates the objects in [__first, __last) into __result.
// Relocation means that the objects in [__first, __last) are placed into __result as-if by move-construct and destroy,
// except that the move constructor and destructor may never be called if they are known to be equivalent to a memcpy.
//
// Preconditions:  __result doesn't contain any objects and [__first, __last) contains objects
// Postconditions: __result contains the objects from [__first, __last) and
//                 [__first, __last) doesn't contain any objects
//
// The strong exception guarantee is provided if any of the following are true:
// - is_nothrow_move_constructible<_ValueType>
// - is_copy_constructible<_ValueType>
// - __is_trivially_relocatable_v<_ValueType>
#[inline]
pub unsafe fn __uninitialized_allocator_relocate_allocator_Accessor_Accessor_ptr(
    __alloc: *mut allocator_Accessor,
    __first: *mut GenReturnOverride_Accessor,
    __last: *mut GenReturnOverride_Accessor,
    __result: *mut GenReturnOverride_Accessor,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_Accessor(__result) as *mut rt::c_void,
        __to_address_Accessor(__first) as *const rt::c_void,
        size_of::<GenReturnOverride_Accessor>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_1797(
    __alloc: *mut allocator_Candidate,
    __first: *mut CodeGen_BooleanMethodCall_Candidate,
    __last: *mut CodeGen_BooleanMethodCall_Candidate,
    __result: *mut CodeGen_BooleanMethodCall_Candidate,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_Candidate(__result) as *mut rt::c_void,
        __to_address_Candidate(__first) as *const rt::c_void,
        size_of::<CodeGen_BooleanMethodCall_Candidate>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_allocator_Receiver_Receiver_ptr(
    __alloc: *mut allocator_Receiver,
    __first: *mut GenReturnOverride_Receiver,
    __last: *mut GenReturnOverride_Receiver,
    __result: *mut GenReturnOverride_Receiver,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_Receiver(__result) as *mut rt::c_void,
        __to_address_Receiver(__first) as *const rt::c_void,
        size_of::<GenReturnOverride_Receiver>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_ef36(
    __alloc: *mut allocator_const_ViewInfo_ptr,
    __first: *mut *const ViewInfo,
    __last: *mut *const ViewInfo,
    __result: *mut *const ViewInfo,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_const_ViewInfo_ptr(__result) as *mut rt::c_void,
        __to_address_const_ViewInfo_ptr(__first) as *const rt::c_void,
        size_of::<*const ViewInfo>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_615f(
    __alloc: *mut allocator_const_BuiltinGlobal_ptr,
    __first: *mut *const BuiltinGlobal,
    __last: *mut *const BuiltinGlobal,
    __result: *mut *const BuiltinGlobal,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_const_BuiltinGlobal_ptr(__result) as *mut rt::c_void,
        __to_address_const_BuiltinGlobal_ptr(__first) as *const rt::c_void,
        size_of::<*const BuiltinGlobal>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_a895(
    __alloc: *mut allocator_const_Component_ptr,
    __first: *mut *const Component,
    __last: *mut *const Component,
    __result: *mut *const Component,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __Cr___to_address_const_Component_ptr_Component_ptr_ptr_141_1e8b9(__result) as *mut rt::c_void,
        __Cr___to_address_const_Component_ptr_Component_ptr_ptr_141_1e8b9(__first) as *const rt::c_void,
        size_of::<*const Component>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_d985(
    __alloc: *mut allocator_const_KnownKey_ptr,
    __first: *mut *const KnownKey,
    __last: *mut *const KnownKey,
    __result: *mut *const KnownKey,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_const_KnownKey_ptr(__result) as *mut rt::c_void,
        __to_address_const_KnownKey_ptr(__first) as *const rt::c_void,
        size_of::<*const KnownKey>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_dead(
    __alloc: *mut allocator_const_PrivateName_ptr,
    __first: *mut *const PrivateName,
    __last: *mut *const PrivateName,
    __result: *mut *const PrivateName,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_const_PrivateName_ptr(__result) as *mut rt::c_void,
        __to_address_const_PrivateName_ptr(__first) as *const rt::c_void,
        size_of::<*const PrivateName>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_aa67(
    __alloc: *mut allocator_const_Program_ptr,
    __first: *mut *const Program,
    __last: *mut *const Program,
    __result: *mut *const Program,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_const_Program_ptr(__result) as *mut rt::c_void,
        __to_address_const_Program_ptr(__first) as *const rt::c_void,
        size_of::<*const Program>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_d71a(
    __alloc: *mut allocator_const_Variable_ptr,
    __first: *mut *const Variable,
    __last: *mut *const Variable,
    __result: *mut *const Variable,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_const_Variable_ptr(__result) as *mut rt::c_void,
        __to_address_const_Variable_ptr(__first) as *const rt::c_void,
        size_of::<*const Variable>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __Cr___uninitialized_allocator_relocate_allocator_Slot_Slot_ptr_allocator_Slot_ref_Slot_ptr_Slot_ptr_Slot_ptr_4_707d7(
    __alloc: *mut __Cr_allocator_Slot_906d2,
    __first: *mut ExpressionSimplifier_Slot,
    __last: *mut ExpressionSimplifier_Slot,
    __result: *mut ExpressionSimplifier_Slot,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __Cr___to_address_Slot_Slot_ptr_141_c55a6(__result) as *mut rt::c_void,
        __Cr___to_address_Slot_Slot_ptr_141_c55a6(__first) as *const rt::c_void,
        size_of::<ExpressionSimplifier_Slot>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_allocator_Hit_Hit_ptr(
    __alloc: *mut allocator_Hit,
    __first: *mut Hit,
    __last: *mut Hit,
    mut __result: *mut Hit,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions_63ae);
        __make_exception_guard_f0cf(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_allocator_Hit_Hit_ptr::new(
                __alloc,
                &raw mut destruct_first,
                &raw mut __result,
            ),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits_allocator_Hit::construct_Hit_Hit_0(*__alloc, __to_address_Hit(__result), iter);
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions_63ae::__complete(&raw mut guard);
        __allocator_destroy_allocator_Hit_Hit_ptr_Hit_ptr(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_1d68(
    __alloc: *mut allocator_HostObject,
    __first: *mut HostObject,
    __last: *mut HostObject,
    __result: *mut HostObject,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_HostObject(__result) as *mut rt::c_void,
        __to_address_HostObject(__first) as *const rt::c_void,
        size_of::<HostObject>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_allocator_Param_Param_ptr(
    __alloc: *mut allocator_Param,
    __first: *mut Param,
    __last: *mut Param,
    __result: *mut Param,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_Param(__result) as *mut rt::c_void,
        __to_address_Param(__first) as *const rt::c_void,
        size_of::<Param>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_allocator_Entry_Entry_ptr(
    __alloc: *mut allocator_Entry,
    __first: *mut RarityState_Entry,
    __last: *mut RarityState_Entry,
    __result: *mut RarityState_Entry,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_Entry(__result) as *mut rt::c_void,
        __to_address_Entry(__first) as *const rt::c_void,
        size_of::<RarityState_Entry>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_allocator_Rule_Rule_ptr(
    __alloc: *mut allocator_Rule,
    __first: *mut Rule,
    __last: *mut Rule,
    mut __result: *mut Rule,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions_92d8);
        __make_exception_guard_454a(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_allocator_Rule_Rule_ptr::new(
                __alloc,
                &raw mut destruct_first,
                &raw mut __result,
            ),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits_allocator_Rule::construct_Rule_Rule_0(*__alloc, __to_address_Rule(__result), iter);
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions_92d8::__complete(&raw mut guard);
        __allocator_destroy_allocator_Rule_Rule_ptr_Rule_ptr(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_allocator_ViewInfo_ViewInfo_ptr(
    __alloc: *mut allocator_ViewInfo,
    __first: *mut ViewInfo,
    __last: *mut ViewInfo,
    __result: *mut ViewInfo,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_ViewInfo(__result) as *mut rt::c_void,
        __to_address_ViewInfo(__first) as *const rt::c_void,
        size_of::<ViewInfo>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_allocator_Global_Global_ptr(
    __alloc: *mut allocator_Global,
    __first: *mut WasmBuilder_Global,
    __last: *mut WasmBuilder_Global,
    __result: *mut WasmBuilder_Global,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_Global(__result) as *mut rt::c_void,
        __to_address_Global(__first) as *const rt::c_void,
        size_of::<WasmBuilder_Global>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_16cc(
    __alloc: *mut allocator_MemberSlot,
    __first: *mut Builder_MemberSlot,
    __last: *mut Builder_MemberSlot,
    __result: *mut Builder_MemberSlot,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_MemberSlot(__result) as *mut rt::c_void,
        __to_address_MemberSlot(__first) as *const rt::c_void,
        size_of::<Builder_MemberSlot>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __Cr___uninitialized_allocator_relocate_allocator_Slot_Slot_ptr_allocator_Slot_ref_Slot_ptr_Slot_ptr_Slot_ptr_4_b9ee6(
    __alloc: *mut __Cr_allocator_Slot_d3b06,
    __first: *mut Builder_Slot,
    __last: *mut Builder_Slot,
    __result: *mut Builder_Slot,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __Cr___to_address_Slot_Slot_ptr_141_ca306(__result) as *mut rt::c_void,
        __Cr___to_address_Slot_Slot_ptr_141_ca306(__first) as *const rt::c_void,
        size_of::<Builder_Slot>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_c819(
    __alloc: *mut allocator_BuiltinFunction,
    __first: *mut BuiltinFunction,
    __last: *mut BuiltinFunction,
    __result: *mut BuiltinFunction,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_BuiltinFunction(__result) as *mut rt::c_void,
        __to_address_BuiltinFunction(__first) as *const rt::c_void,
        size_of::<BuiltinFunction>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_6eef(
    __alloc: *mut allocator_BuiltinGlobal,
    __first: *mut BuiltinGlobal,
    __last: *mut BuiltinGlobal,
    mut __result: *mut BuiltinGlobal,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions_f114);
        __make_exception_guard_1525(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_6b5a::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits_allocator_BuiltinGlobal::construct_BuiltinGlobal_BuiltinGlobal_0(
                *__alloc,
                __to_address_BuiltinGlobal(__result),
                iter,
            );
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions_f114::__complete(&raw mut guard);
        __allocator_destroy_abe3(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_8f2f(
    __alloc: *mut allocator_BuiltinType,
    __first: *mut BuiltinType,
    __last: *mut BuiltinType,
    mut __result: *mut BuiltinType,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions_a6c8);
        __make_exception_guard_3a15(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_4a8e::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits_allocator_BuiltinType::construct_BuiltinType_BuiltinType_0(
                *__alloc,
                __to_address_BuiltinType(__result),
                iter,
            );
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions_a6c8::__complete(&raw mut guard);
        __allocator_destroy_f84a(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_28d1(
    __alloc: *mut allocator_CaptureTrigger,
    __first: *mut CaptureTrigger,
    __last: *mut CaptureTrigger,
    __result: *mut CaptureTrigger,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_CaptureTrigger(__result) as *mut rt::c_void,
        __to_address_CaptureTrigger(__first) as *const rt::c_void,
        size_of::<CaptureTrigger>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_allocator_Member_Member_ptr(
    __alloc: *mut allocator_Member,
    __first: *mut ClassMemberPlan_Member,
    __last: *mut ClassMemberPlan_Member,
    __result: *mut ClassMemberPlan_Member,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_Member(__result) as *mut rt::c_void,
        __to_address_Member(__first) as *const rt::c_void,
        size_of::<ClassMemberPlan_Member>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_allocator_Region_Region_ptr(
    __alloc: *mut allocator_Region,
    __first: *mut CoverageMap_Region,
    __last: *mut CoverageMap_Region,
    __result: *mut CoverageMap_Region,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_Region(__result) as *mut rt::c_void,
        __to_address_Region(__first) as *const rt::c_void,
        size_of::<CoverageMap_Region>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_allocator_WatchRun_WatchRun_ptr(
    __alloc: *mut allocator_WatchRun,
    __first: *mut CoverageMap_WatchRun,
    __last: *mut CoverageMap_WatchRun,
    __result: *mut CoverageMap_WatchRun,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_WatchRun(__result) as *mut rt::c_void,
        __to_address_WatchRun(__first) as *const rt::c_void,
        size_of::<CoverageMap_WatchRun>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_adb7(
    __alloc: *mut allocator_DiscoveredApi,
    __first: *mut DiscoveredApi,
    __last: *mut DiscoveredApi,
    mut __result: *mut DiscoveredApi,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions_9a6f);
        __make_exception_guard_6428(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_ea8d::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits_allocator_DiscoveredApi::construct_DiscoveredApi_DiscoveredApi_0(
                *__alloc,
                __to_address_DiscoveredApi(__result),
                iter,
            );
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions_9a6f::__complete(&raw mut guard);
        __allocator_destroy_533d(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_87b5(
    __alloc: *mut allocator_DiscoveredMember,
    __first: *mut DiscoveredMember,
    __last: *mut DiscoveredMember,
    __result: *mut DiscoveredMember,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_DiscoveredMember(__result) as *mut rt::c_void,
        __to_address_DiscoveredMember(__first) as *const rt::c_void,
        size_of::<DiscoveredMember>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_allocator_EnumList_EnumList_ptr(
    __alloc: *mut allocator_EnumList,
    __first: *mut EnumList,
    __last: *mut EnumList,
    mut __result: *mut EnumList,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions_22dd);
        __make_exception_guard_f9c9(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_allocator_EnumList_EnumList_ptr::new(
                __alloc,
                &raw mut destruct_first,
                &raw mut __result,
            ),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits_allocator_EnumList::construct_EnumList_EnumList_0(
                *__alloc,
                __to_address_EnumList(__result),
                iter,
            );
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions_22dd::__complete(&raw mut guard);
        __allocator_destroy_99f0(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_d5f3(
    __alloc: *mut allocator_DiscoveredSignatureEntry,
    __first: *mut Environment_DiscoveredSignatureEntry,
    __last: *mut Environment_DiscoveredSignatureEntry,
    __result: *mut Environment_DiscoveredSignatureEntry,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_DiscoveredSignatureEntry(__result) as *mut rt::c_void,
        __to_address_DiscoveredSignatureEntry(__first) as *const rt::c_void,
        size_of::<Environment_DiscoveredSignatureEntry>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_0d8d(
    __alloc: *mut allocator_ExploreArg,
    __first: *mut ExploreArg,
    __last: *mut ExploreArg,
    mut __result: *mut ExploreArg,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions_b3c2);
        __make_exception_guard_ad88(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_c6fb::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits_allocator_ExploreArg::construct_ExploreArg_ExploreArg_0(
                *__alloc,
                __to_address_ExploreArg(__result),
                iter,
            );
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions_b3c2::__complete(&raw mut guard);
        __allocator_destroy_a687(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_0b42(
    __alloc: *mut allocator_ExploreProbe,
    __first: *mut ExploreProbe,
    __last: *mut ExploreProbe,
    mut __result: *mut ExploreProbe,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions_be96);
        __make_exception_guard_eeb5(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_bae3::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits_allocator_ExploreProbe::construct_ExploreProbe_ExploreProbe_0(
                *__alloc,
                __to_address_ExploreProbe(__result),
                iter,
            );
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions_be96::__complete(&raw mut guard);
        __allocator_destroy_f033(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_4306(
    __alloc: *mut allocator_TargetFlagEntry,
    __first: *mut Fuzzer_TargetFlagEntry,
    __last: *mut Fuzzer_TargetFlagEntry,
    mut __result: *mut Fuzzer_TargetFlagEntry,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions_4b68);
        __make_exception_guard_e05f(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_5dd3::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits_allocator_TargetFlagEntry::construct_TargetFlagEntry_e58d(
                *__alloc,
                __to_address_TargetFlagEntry(__result),
                iter,
            );
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions_4b68::__complete(&raw mut guard);
        __allocator_destroy_5c9e(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_9f6f(
    __alloc: *mut allocator_GenContext,
    __first: *mut GenContext,
    __last: *mut GenContext,
    mut __result: *mut GenContext,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions_1def);
        __make_exception_guard_cde6(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_56d6::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits_allocator_GenContext::construct_GenContext_GenContext_0(
                *__alloc,
                __to_address_GenContext(__result),
                iter,
            );
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions_1def::__complete(&raw mut guard);
        __allocator_destroy_e796(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_3e34(
    __alloc: *mut allocator_Generator_ptr,
    __first: *mut *mut Generator,
    __last: *mut *mut Generator,
    __result: *mut *mut Generator,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_Generator_ptr(__result) as *mut rt::c_void,
        __to_address_Generator_ptr(__first) as *const rt::c_void,
        size_of::<*mut Generator>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_allocator_JsType_JsType_ptr(
    __alloc: *mut allocator_JsType,
    __first: *mut JsType,
    __last: *mut JsType,
    __result: *mut JsType,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_JsType(__result) as *mut rt::c_void,
        __to_address_JsType(__first) as *const rt::c_void,
        size_of::<JsType>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_78e6(
    __alloc: *mut allocator_JsonValue,
    __first: *mut JsonValue,
    __last: *mut JsonValue,
    mut __result: *mut JsonValue,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions_86ca);
        __make_exception_guard_434f(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_12e7::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits_allocator_JsonValue::construct_JsonValue_JsonValue_0(
                *__alloc,
                __to_address_JsonValue(__result),
                iter,
            );
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions_86ca::__complete(&raw mut guard);
        __allocator_destroy_1db9(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_allocator_KnownKey_KnownKey_ptr(
    __alloc: *mut allocator_KnownKey,
    __first: *mut KnownKey,
    __last: *mut KnownKey,
    __result: *mut KnownKey,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_KnownKey(__result) as *mut rt::c_void,
        __to_address_KnownKey(__first) as *const rt::c_void,
        size_of::<KnownKey>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_b723(
    __alloc: *mut allocator_Mutator_ptr,
    __first: *mut *mut Mutator,
    __last: *mut *mut Mutator,
    __result: *mut *mut Mutator,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_Mutator_ptr(__result) as *mut rt::c_void,
        __to_address_Mutator_ptr(__first) as *const rt::c_void,
        size_of::<*mut Mutator>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_a757(
    __alloc: *mut allocator_OptionsBag,
    __first: *mut OptionsBag,
    __last: *mut OptionsBag,
    mut __result: *mut OptionsBag,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions_980b);
        __make_exception_guard_579e(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_7114::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits_allocator_OptionsBag::construct_OptionsBag_OptionsBag_0(
                *__alloc,
                __to_address_OptionsBag(__result),
                iter,
            );
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions_980b::__complete(&raw mut guard);
        __allocator_destroy_7ea2(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_4406(
    __alloc: *mut allocator_PrivateName,
    __first: *mut PrivateName,
    __last: *mut PrivateName,
    __result: *mut PrivateName,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_PrivateName(__result) as *mut rt::c_void,
        __to_address_PrivateName(__first) as *const rt::c_void,
        size_of::<PrivateName>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_83d2(
    __alloc: *mut allocator_Reducer_ptr,
    __first: *mut *mut Reducer,
    __last: *mut *mut Reducer,
    __result: *mut *mut Reducer,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_Reducer_ptr(__result) as *mut rt::c_void,
        __to_address_Reducer_ptr(__first) as *const rt::c_void,
        size_of::<*mut Reducer>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_708f(
    __alloc: *mut allocator_Tunable_ptr,
    __first: *mut *mut Tunable,
    __last: *mut *mut Tunable,
    __result: *mut *mut Tunable,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_Tunable_ptr(__result) as *mut rt::c_void,
        __to_address_Tunable_ptr(__first) as *const rt::c_void,
        size_of::<*mut Tunable>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_allocator_Variable_Variable_ptr(
    __alloc: *mut allocator_Variable,
    __first: *mut Variable,
    __last: *mut Variable,
    __result: *mut Variable,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_Variable(__result) as *mut rt::c_void,
        __to_address_Variable(__first) as *const rt::c_void,
        size_of::<Variable>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_30df(
    __alloc: *mut allocator_WasmSignature,
    __first: *mut WasmSignature,
    __last: *mut WasmSignature,
    mut __result: *mut WasmSignature,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions_1f7b);
        __make_exception_guard_838a(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_c3c1::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits_allocator_WasmSignature::construct_WasmSignature_WasmSignature_0(
                *__alloc,
                __to_address_WasmSignature(__result),
                iter,
            );
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions_1f7b::__complete(&raw mut guard);
        __allocator_destroy_2b26(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_allocator_WasmType_WasmType_ptr(
    __alloc: *mut allocator_WasmType,
    __first: *mut WasmType,
    __last: *mut WasmType,
    __result: *mut WasmType,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_WasmType(__result) as *mut rt::c_void,
        __to_address_WasmType(__first) as *const rt::c_void,
        size_of::<WasmType>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_3185(
    __alloc: *mut allocator_Destructor,
    __first: *mut Arena_Destructor,
    __last: *mut Arena_Destructor,
    __result: *mut Arena_Destructor,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_Destructor(__result) as *mut rt::c_void,
        __to_address_Destructor(__first) as *const rt::c_void,
        size_of::<Arena_Destructor>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_allocator_Segment_Segment_ptr(
    __alloc: *mut allocator_Segment,
    __first: *mut Arena_Segment,
    __last: *mut Arena_Segment,
    __result: *mut Arena_Segment,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_Segment(__result) as *mut rt::c_void,
        __to_address_Segment(__first) as *const rt::c_void,
        size_of::<Arena_Segment>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_e66c(
    __alloc: *mut allocator_Binding_ptr,
    __first: *mut *mut Binding,
    __last: *mut *mut Binding,
    __result: *mut *mut Binding,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_Binding_ptr(__result) as *mut rt::c_void,
        __to_address_Binding_ptr(__first) as *const rt::c_void,
        size_of::<*mut Binding>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_213b(
    __alloc: *mut allocator_Expression_ptr,
    __first: *mut *mut Expression,
    __last: *mut *mut Expression,
    __result: *mut *mut Expression,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_Expression_ptr(__result) as *mut rt::c_void,
        __to_address_Expression_ptr(__first) as *const rt::c_void,
        size_of::<*mut Expression>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_9d62(
    __alloc: *mut allocator_Identifier_ptr,
    __first: *mut *mut Identifier,
    __last: *mut *mut Identifier,
    __result: *mut *mut Identifier,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_Identifier_ptr(__result) as *mut rt::c_void,
        __to_address_Identifier_ptr(__first) as *const rt::c_void,
        size_of::<*mut Identifier>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_allocator_Node_ptr_Node_ptr_ptr(
    __alloc: *mut allocator_Node_ptr,
    __first: *mut *mut Node,
    __last: *mut *mut Node,
    __result: *mut *mut Node,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_Node_ptr(__result) as *mut rt::c_void,
        __to_address_Node_ptr(__first) as *const rt::c_void,
        size_of::<*mut Node>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_allocator_NodeSpan_NodeSpan_ptr(
    __alloc: *mut allocator_NodeSpan,
    __first: *mut NodeSpan,
    __last: *mut NodeSpan,
    __result: *mut NodeSpan,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_NodeSpan(__result) as *mut rt::c_void,
        __to_address_NodeSpan(__first) as *const rt::c_void,
        size_of::<NodeSpan>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_cc84(
    __alloc: *mut allocator_FunctionState,
    __first: *mut Parser_FunctionState,
    __last: *mut Parser_FunctionState,
    __result: *mut Parser_FunctionState,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_FunctionState(__result) as *mut rt::c_void,
        __to_address_FunctionState(__first) as *const rt::c_void,
        size_of::<Parser_FunctionState>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_43d4(
    __alloc: *mut allocator_Scope_ptr,
    __first: *mut *mut Scope,
    __last: *mut *mut Scope,
    __result: *mut *mut Scope,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_Scope_ptr(__result) as *mut rt::c_void,
        __to_address_Scope_ptr(__first) as *const rt::c_void,
        size_of::<*mut Scope>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_ef60(
    __alloc: *mut allocator_AnnexBFunction,
    __first: *mut ScopeBuilder_AnnexBFunction,
    __last: *mut ScopeBuilder_AnnexBFunction,
    __result: *mut ScopeBuilder_AnnexBFunction,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_AnnexBFunction(__result) as *mut rt::c_void,
        __to_address_AnnexBFunction(__first) as *const rt::c_void,
        size_of::<ScopeBuilder_AnnexBFunction>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_2de2(
    __alloc: *mut allocator_PendingReference,
    __first: *mut ScopeBuilder_PendingReference,
    __last: *mut ScopeBuilder_PendingReference,
    __result: *mut ScopeBuilder_PendingReference,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_PendingReference(__result) as *mut rt::c_void,
        __to_address_PendingReference(__first) as *const rt::c_void,
        size_of::<ScopeBuilder_PendingReference>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_a3ae(
    __alloc: *mut allocator_Statement_ptr,
    __first: *mut *mut Statement,
    __last: *mut *mut Statement,
    __result: *mut *mut Statement,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_Statement_ptr(__result) as *mut rt::c_void,
        __to_address_Statement_ptr(__first) as *const rt::c_void,
        size_of::<*mut Statement>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_d8a6(
    __alloc: *mut allocator_SwitchCase_ptr,
    __first: *mut *mut SwitchCase,
    __last: *mut *mut SwitchCase,
    __result: *mut *mut SwitchCase,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_SwitchCase_ptr(__result) as *mut rt::c_void,
        __to_address_SwitchCase_ptr(__first) as *const rt::c_void,
        size_of::<*mut SwitchCase>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_7a01(
    __alloc: *mut allocator_TemplateElement_ptr,
    __first: *mut *mut TemplateElement,
    __last: *mut *mut TemplateElement,
    __result: *mut *mut TemplateElement,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_TemplateElement_ptr(__result) as *mut rt::c_void,
        __to_address_TemplateElement_ptr(__first) as *const rt::c_void,
        size_of::<*mut TemplateElement>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_3085(
    __alloc: *mut allocator_VariableDeclarator_ptr,
    __first: *mut *mut VariableDeclarator,
    __last: *mut *mut VariableDeclarator,
    __result: *mut *mut VariableDeclarator,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_VariableDeclarator_ptr(__result) as *mut rt::c_void,
        __to_address_VariableDeclarator_ptr(__first) as *const rt::c_void,
        size_of::<*mut VariableDeclarator>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_14c8(
    __alloc: *mut allocator_ab0e,
    __first: *mut pair_d135,
    __last: *mut pair_d135,
    __result: *mut pair_d135,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_a7ba(__result) as *mut rt::c_void,
        __to_address_a7ba(__first) as *const rt::c_void,
        size_of::<pair_d135>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_eceb(
    __alloc: *mut allocator_pair_Slot_Statement_ptr,
    __first: *mut pair_Slot_Statement_ptr,
    __last: *mut pair_Slot_Statement_ptr,
    __result: *mut pair_Slot_Statement_ptr,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_pair_Slot_Statement_ptr(__result) as *mut rt::c_void,
        __to_address_pair_Slot_Statement_ptr(__first) as *const rt::c_void,
        size_of::<pair_Slot_Statement_ptr>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_3c60(
    __alloc: *mut allocator_pair_string_JsonValue,
    __first: *mut pair_string_JsonValue,
    __last: *mut pair_string_JsonValue,
    mut __result: *mut pair_string_JsonValue,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions_dab9);
        __make_exception_guard_f062(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_e3d9::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits_allocator_pair_string_JsonValue::construct_4761(
                *__alloc,
                __to_address_pair_string_JsonValue(__result),
                iter,
            );
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions_dab9::__complete(&raw mut guard);
        __allocator_destroy_a0e0(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_fdab(
    __alloc: *mut allocator_pair_string_view_bool,
    __first: *mut pair_string_view_bool,
    __last: *mut pair_string_view_bool,
    __result: *mut pair_string_view_bool,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_pair_string_view_bool(__result) as *mut rt::c_void,
        __to_address_pair_string_view_bool(__first) as *const rt::c_void,
        size_of::<pair_string_view_bool>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_7851(
    __alloc: *mut allocator_pair_string_view_i32,
    __first: *mut pair_string_view_i32,
    __last: *mut pair_string_view_i32,
    __result: *mut pair_string_view_i32,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_pair_string_view_i32(__result) as *mut rt::c_void,
        __to_address_pair_string_view_i32(__first) as *const rt::c_void,
        size_of::<pair_string_view_i32>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_de40(
    __alloc: *mut allocator_pair_string_view_Expression_ptr,
    __first: *mut pair_string_view_Expression_ptr,
    __last: *mut pair_string_view_Expression_ptr,
    __result: *mut pair_string_view_Expression_ptr,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_pair_string_view_Expression_ptr(__result) as *mut rt::c_void,
        __to_address_pair_string_view_Expression_ptr(__first) as *const rt::c_void,
        size_of::<pair_string_view_Expression_ptr>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_1cc0(
    __alloc: *mut allocator_pair_u32_f64,
    __first: *mut pair_u32_f64,
    __last: *mut pair_u32_f64,
    __result: *mut pair_u32_f64,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_pair_u32_f64(__result) as *mut rt::c_void,
        __to_address_pair_u32_f64(__first) as *const rt::c_void,
        size_of::<pair_u32_f64>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_954e(
    __alloc: *mut allocator_ProgramPtr,
    __first: *mut ProgramPtr,
    __last: *mut ProgramPtr,
    __result: *mut ProgramPtr,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_ProgramPtr(__result) as *mut rt::c_void,
        __to_address_ProgramPtr(__first) as *const rt::c_void,
        size_of::<ProgramPtr>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_allocator_thread_thread_ptr(
    __alloc: *mut allocator_thread,
    __first: *mut thread,
    __last: *mut thread,
    mut __result: *mut thread,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions_6a18);
        __make_exception_guard_ee6c(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_allocator_thread_thread_ptr::new(
                __alloc,
                &raw mut destruct_first,
                &raw mut __result,
            ),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits_allocator_thread::construct_thread_thread_0(*__alloc, __to_address_thread(__result), iter);
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions_6a18::__complete(&raw mut guard);
        __allocator_destroy_allocator_thread_f992(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_1b2d(
    __alloc: *mut allocator_unique_ptr_Generator,
    __first: *mut unique_ptr_Generator,
    __last: *mut unique_ptr_Generator,
    __result: *mut unique_ptr_Generator,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_unique_ptr_Generator(__result) as *mut rt::c_void,
        __to_address_unique_ptr_Generator(__first) as *const rt::c_void,
        size_of::<unique_ptr_Generator>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_0648(
    __alloc: *mut allocator_unique_ptr_Mutator,
    __first: *mut unique_ptr_Mutator,
    __last: *mut unique_ptr_Mutator,
    __result: *mut unique_ptr_Mutator,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_unique_ptr_Mutator(__result) as *mut rt::c_void,
        __to_address_unique_ptr_Mutator(__first) as *const rt::c_void,
        size_of::<unique_ptr_Mutator>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_9946(
    __alloc: *mut allocator_unique_ptr_Reducer,
    __first: *mut unique_ptr_Reducer,
    __last: *mut unique_ptr_Reducer,
    __result: *mut unique_ptr_Reducer,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_unique_ptr_Reducer(__result) as *mut rt::c_void,
        __to_address_unique_ptr_Reducer(__first) as *const rt::c_void,
        size_of::<unique_ptr_Reducer>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_e06e(
    __alloc: *mut allocator_unique_ptr_Worker,
    __first: *mut unique_ptr_Worker,
    __last: *mut unique_ptr_Worker,
    __result: *mut unique_ptr_Worker,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_unique_ptr_Worker(__result) as *mut rt::c_void,
        __to_address_unique_ptr_Worker(__first) as *const rt::c_void,
        size_of::<unique_ptr_Worker>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_bbef(
    __alloc: *mut allocator_vector_Expression_ptr,
    __first: *mut vector_Expression_ptr,
    __last: *mut vector_Expression_ptr,
    __result: *mut vector_Expression_ptr,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_vector_Expression_ptr(__result) as *mut rt::c_void,
        __to_address_vector_Expression_ptr(__first) as *const rt::c_void,
        size_of::<vector_Expression_ptr>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_b83d(
    __alloc: *mut allocator_vector_Statement_ptr_ptr,
    __first: *mut *mut vector_Statement_ptr,
    __last: *mut *mut vector_Statement_ptr,
    __result: *mut *mut vector_Statement_ptr,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_vector_Statement_ptr_ptr(__result) as *mut rt::c_void,
        __to_address_vector_Statement_ptr_ptr(__first) as *const rt::c_void,
        size_of::<*mut vector_Statement_ptr>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_8043(
    __alloc: *mut allocator_vector_Statement_ptr,
    __first: *mut vector_Statement_ptr,
    __last: *mut vector_Statement_ptr,
    __result: *mut vector_Statement_ptr,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_vector_Statement_ptr(__result) as *mut rt::c_void,
        __to_address_vector_Statement_ptr(__first) as *const rt::c_void,
        size_of::<vector_Statement_ptr>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_8c1d(
    __alloc: *mut allocator_vector_usize,
    __first: *mut vector_usize,
    __last: *mut vector_usize,
    __result: *mut vector_usize,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_vector_usize(__result) as *mut rt::c_void,
        __to_address_vector_usize(__first) as *const rt::c_void,
        size_of::<vector_usize>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}
