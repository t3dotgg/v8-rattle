// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__split_buffer

use crate::copies::lib::__memory::uninitialized_algorithms::__uninitialized_allocator_relocate_allocator_usize_usize_ptr;
use crate::experimental::redline::base::json_parser::JsonValue;
use crate::experimental::redline::copies::lib::__algorithm::move_::{
    move__3591, move__9f11, move__Binding_ptr_ptr_Binding_ptr_ptr, move__Node_ptr_ptr_Node_ptr_ptr,
    move__Scope_ptr_ptr_Scope_ptr_ptr, move__Variable_ptr_Variable_ptr, move__d813, move__f672,
    move__string_ptr_ptr_string_ptr_ptr,
};
use crate::experimental::redline::copies::lib::__algorithm::move_backward::{
    move_backward_Binding_ptr_ptr_Binding_ptr_ptr, move_backward_Scope_ptr_ptr_Scope_ptr_ptr, move_backward_f833,
    move_backward_string_ptr_ptr_string_ptr_ptr,
};
use crate::experimental::redline::copies::lib::__iterator::distance::{
    distance_9c2b, distance_move_iterator_Binding_ptr_ptr, distance_move_iterator_Expression_ptr_ptr,
    distance_move_iterator_Node_ptr_ptr, distance_move_iterator_Scope_ptr_ptr,
    distance_move_iterator_Statement_ptr_ptr, distance_move_iterator_SwitchCase_ptr_ptr,
    distance_move_iterator_Variable_ptr, distance_move_iterator_string_ptr_ptr, distance_move_iterator_usize_ptr,
};
use crate::experimental::redline::copies::lib::__iterator::move_iterator::{
    move_iterator_Binding_ptr_ptr, move_iterator_Expression_ptr_ptr, move_iterator_Node_ptr_ptr,
    move_iterator_Scope_ptr_ptr, move_iterator_Statement_ptr_ptr, move_iterator_SwitchCase_ptr_ptr,
    move_iterator_Variable_ptr, move_iterator_usize_ptr, move_iterator_vector_ArgSpec_ptr_ptr,
};
use crate::experimental::redline::copies::lib::__iterator::wrap_iter::{
    __wrap_iter_Expression_ptr_ptr, __wrap_iter_JsType_ptr, __wrap_iter_Node_ptr_ptr, __wrap_iter_Statement_ptr_ptr,
    __wrap_iter_SwitchCase_ptr_ptr, __wrap_iter_VariableDeclarator_ptr_ptr, __wrap_iter_WasmType_ptr,
    __wrap_iter_const_Statement_ptr_ptr,
};
use crate::experimental::redline::copies::lib::__memory::allocate_at_least::{
    __allocate_at_least_0034, __allocate_at_least_017b, __allocate_at_least_077f, __allocate_at_least_0a9a,
    __allocate_at_least_0b4a, __allocate_at_least_0cfc, __allocate_at_least_0e99, __allocate_at_least_0f9f,
    __allocate_at_least_1932, __allocate_at_least_1ae3, __allocate_at_least_1c06, __allocate_at_least_1f4d,
    __allocate_at_least_251b, __allocate_at_least_29cb, __allocate_at_least_2ac1, __allocate_at_least_3642,
    __allocate_at_least_3772, __allocate_at_least_401b, __allocate_at_least_453a, __allocate_at_least_47cd,
    __allocate_at_least_4e87, __allocate_at_least_509a, __allocate_at_least_582c, __allocate_at_least_5e7d,
    __allocate_at_least_651a, __allocate_at_least_6544, __allocate_at_least_6b4c, __allocate_at_least_7676,
    __allocate_at_least_787d, __allocate_at_least_7c43, __allocate_at_least_7faf, __allocate_at_least_9108,
    __allocate_at_least_9241, __allocate_at_least_95a3, __allocate_at_least_9657, __allocate_at_least_9707,
    __allocate_at_least_9f8e, __allocate_at_least_a6d2, __allocate_at_least_a827, __allocate_at_least_acf9,
    __allocate_at_least_ad38, __allocate_at_least_allocator_Entry_6a71, __allocate_at_least_allocator_Global_4994,
    __allocate_at_least_allocator_Hit_dab2, __allocate_at_least_allocator_JsType_8206,
    __allocate_at_least_allocator_Member_8514, __allocate_at_least_allocator_Param_1d56,
    __allocate_at_least_allocator_Region_9199, __allocate_at_least_allocator_Rule_6e8e,
    __allocate_at_least_allocator_Slot_7bde, __allocate_at_least_allocator_Slot_d762, __allocate_at_least_b215,
    __allocate_at_least_b477, __allocate_at_least_b6b4, __allocate_at_least_b8f4, __allocate_at_least_b99e,
    __allocate_at_least_b9b3, __allocate_at_least_c1a2, __allocate_at_least_c53e, __allocate_at_least_c6cb,
    __allocate_at_least_c778, __allocate_at_least_c95e, __allocate_at_least_c9fc, __allocate_at_least_ca6c,
    __allocate_at_least_ccb9, __allocate_at_least_d0e5, __allocate_at_least_d42d, __allocate_at_least_d8da,
    __allocate_at_least_d92e, __allocate_at_least_dbd8, __allocate_at_least_e130, __allocate_at_least_e208,
    __allocate_at_least_e268, __allocate_at_least_e522, __allocate_at_least_e9d9, __allocate_at_least_eb84,
    __allocate_at_least_ec1d, __allocate_at_least_f0af, __allocate_at_least_f14d, __allocate_at_least_f3bd,
};
use crate::experimental::redline::copies::lib::__memory::allocator::{
    __Cr_allocator_Slot_906d2, __Cr_allocator_Slot_d3b06, allocator_Accessor, allocator_AnnexBFunction,
    allocator_Binding_ptr, allocator_BuiltinFunction, allocator_BuiltinGlobal, allocator_BuiltinType,
    allocator_Candidate, allocator_CaptureTrigger, allocator_Destructor, allocator_DiscoveredApi,
    allocator_DiscoveredMember, allocator_DiscoveredSignatureEntry, allocator_Entry, allocator_EnumList,
    allocator_ExploreArg, allocator_ExploreProbe, allocator_Expression_ptr, allocator_FunctionState,
    allocator_GenContext, allocator_Generator_ptr, allocator_Global, allocator_Hit, allocator_HostObject,
    allocator_Identifier_ptr, allocator_JsType, allocator_JsonValue, allocator_KnownKey, allocator_Member,
    allocator_MemberSlot, allocator_Mutator_ptr, allocator_NodeSpan, allocator_Node_ptr, allocator_OptionsBag,
    allocator_Param, allocator_PendingReference, allocator_PrivateName, allocator_ProgramPtr, allocator_Receiver,
    allocator_Reducer_ptr, allocator_Region, allocator_Rule, allocator_Scope_ptr, allocator_Segment,
    allocator_Statement_ptr, allocator_SwitchCase_ptr, allocator_TargetFlagEntry, allocator_TemplateElement_ptr,
    allocator_Tunable_ptr, allocator_Variable, allocator_VariableDeclarator_ptr, allocator_ViewInfo,
    allocator_WasmSignature, allocator_WasmType, allocator_WatchRun, allocator_ab0e, allocator_const_BuiltinGlobal_ptr,
    allocator_const_Component_ptr, allocator_const_KnownKey_ptr, allocator_const_PrivateName_ptr,
    allocator_const_Program_ptr, allocator_const_Variable_ptr, allocator_const_ViewInfo_ptr,
    allocator_pair_Slot_Statement_ptr, allocator_pair_string_JsonValue, allocator_pair_string_view_Expression_ptr,
    allocator_pair_string_view_bool, allocator_pair_string_view_i32, allocator_pair_u32_f64,
    allocator_unique_ptr_Generator, allocator_unique_ptr_Mutator, allocator_unique_ptr_Reducer,
    allocator_unique_ptr_Worker, allocator_vector_ArgSpec_ptr, allocator_vector_Expression_ptr,
    allocator_vector_Statement_ptr, allocator_vector_Statement_ptr_ptr, allocator_vector_usize,
};
use crate::experimental::redline::copies::lib::__memory::allocator_traits::{
    __Cr_allocator_traits_allocator_Slot_6f8a1, __Cr_allocator_traits_allocator_Slot_7cb2d, allocator_traits_48cb,
    allocator_traits_573f, allocator_traits_58e9, allocator_traits_772d, allocator_traits_a587,
    allocator_traits_allocator_Accessor, allocator_traits_allocator_AnnexBFunction,
    allocator_traits_allocator_Binding_ptr, allocator_traits_allocator_BuiltinFunction,
    allocator_traits_allocator_BuiltinGlobal, allocator_traits_allocator_BuiltinType,
    allocator_traits_allocator_Candidate, allocator_traits_allocator_CaptureTrigger,
    allocator_traits_allocator_Destructor, allocator_traits_allocator_DiscoveredApi,
    allocator_traits_allocator_DiscoveredMember, allocator_traits_allocator_Entry, allocator_traits_allocator_EnumList,
    allocator_traits_allocator_ExploreArg, allocator_traits_allocator_ExploreProbe,
    allocator_traits_allocator_Expression_ptr, allocator_traits_allocator_FunctionState,
    allocator_traits_allocator_GenContext, allocator_traits_allocator_Generator_ptr, allocator_traits_allocator_Global,
    allocator_traits_allocator_Hit, allocator_traits_allocator_HostObject, allocator_traits_allocator_Identifier_ptr,
    allocator_traits_allocator_JsType, allocator_traits_allocator_JsonValue, allocator_traits_allocator_KnownKey,
    allocator_traits_allocator_Member, allocator_traits_allocator_MemberSlot, allocator_traits_allocator_Mutator_ptr,
    allocator_traits_allocator_NodeSpan, allocator_traits_allocator_Node_ptr, allocator_traits_allocator_OptionsBag,
    allocator_traits_allocator_Param, allocator_traits_allocator_PendingReference,
    allocator_traits_allocator_PrivateName, allocator_traits_allocator_ProgramPtr, allocator_traits_allocator_Receiver,
    allocator_traits_allocator_Reducer_ptr, allocator_traits_allocator_Region, allocator_traits_allocator_Rule,
    allocator_traits_allocator_Scope_ptr, allocator_traits_allocator_Segment, allocator_traits_allocator_Statement_ptr,
    allocator_traits_allocator_SwitchCase_ptr, allocator_traits_allocator_TargetFlagEntry,
    allocator_traits_allocator_TemplateElement_ptr, allocator_traits_allocator_Tunable_ptr,
    allocator_traits_allocator_Variable, allocator_traits_allocator_VariableDeclarator_ptr,
    allocator_traits_allocator_ViewInfo, allocator_traits_allocator_WasmSignature, allocator_traits_allocator_WasmType,
    allocator_traits_allocator_WatchRun, allocator_traits_allocator_const_Component_ptr,
    allocator_traits_allocator_const_KnownKey_ptr, allocator_traits_allocator_const_PrivateName_ptr,
    allocator_traits_allocator_const_Program_ptr, allocator_traits_allocator_const_Variable_ptr,
    allocator_traits_allocator_const_ViewInfo_ptr, allocator_traits_allocator_pair_string_JsonValue,
    allocator_traits_allocator_pair_string_view_bool, allocator_traits_allocator_pair_string_view_i32,
    allocator_traits_allocator_pair_u32_f64, allocator_traits_allocator_unique_ptr_Generator,
    allocator_traits_allocator_unique_ptr_Mutator, allocator_traits_allocator_unique_ptr_Reducer,
    allocator_traits_allocator_unique_ptr_Worker, allocator_traits_allocator_vector_ArgSpec_ptr,
    allocator_traits_allocator_vector_Expression_ptr, allocator_traits_allocator_vector_Statement_ptr,
    allocator_traits_allocator_vector_usize, allocator_traits_e592,
};
use crate::experimental::redline::copies::lib::__memory::pointer_traits::{
    __Cr___to_address_Slot_Slot_ptr_141_c55a6, __Cr___to_address_Slot_Slot_ptr_141_ca306,
    __Cr___to_address_const_Component_ptr_Component_ptr_ptr_141_1e8b9, __to_address_Accessor,
    __to_address_AnnexBFunction, __to_address_Binding_ptr, __to_address_BuiltinFunction, __to_address_BuiltinGlobal,
    __to_address_BuiltinType, __to_address_Candidate, __to_address_CaptureTrigger, __to_address_Destructor,
    __to_address_DiscoveredApi, __to_address_DiscoveredMember, __to_address_DiscoveredSignatureEntry,
    __to_address_Entry, __to_address_EnumList, __to_address_ExploreArg, __to_address_ExploreProbe,
    __to_address_Expression_ptr, __to_address_FunctionState, __to_address_GenContext, __to_address_Generator_ptr,
    __to_address_Global, __to_address_Hit, __to_address_HostObject, __to_address_Identifier_ptr, __to_address_JsType,
    __to_address_JsonValue, __to_address_KnownKey, __to_address_Member, __to_address_MemberSlot,
    __to_address_Mutator_ptr, __to_address_NodeSpan, __to_address_Node_ptr, __to_address_OptionsBag,
    __to_address_Param, __to_address_PendingReference, __to_address_PrivateName, __to_address_ProgramPtr,
    __to_address_Receiver, __to_address_Reducer_ptr, __to_address_Region, __to_address_Rule, __to_address_Scope_ptr,
    __to_address_Segment, __to_address_Statement_ptr, __to_address_SwitchCase_ptr, __to_address_TargetFlagEntry,
    __to_address_TemplateElement_ptr, __to_address_Tunable_ptr, __to_address_Variable,
    __to_address_VariableDeclarator_ptr, __to_address_ViewInfo, __to_address_WasmSignature, __to_address_WasmType,
    __to_address_WatchRun, __to_address_a7ba, __to_address_const_BuiltinGlobal_ptr, __to_address_const_KnownKey_ptr,
    __to_address_const_PrivateName_ptr, __to_address_const_Program_ptr, __to_address_const_Variable_ptr,
    __to_address_const_ViewInfo_ptr, __to_address_pair_Slot_Statement_ptr, __to_address_pair_string_JsonValue,
    __to_address_pair_string_view_Expression_ptr, __to_address_pair_string_view_bool,
    __to_address_pair_string_view_i32, __to_address_pair_u32_f64, __to_address_string_ptr,
    __to_address_unique_ptr_Generator, __to_address_unique_ptr_Mutator, __to_address_unique_ptr_Reducer,
    __to_address_unique_ptr_Worker, __to_address_vector_ArgSpec_ptr, __to_address_vector_Expression_ptr,
    __to_address_vector_Statement_ptr, __to_address_vector_Statement_ptr_ptr, __to_address_vector_usize,
};
use crate::experimental::redline::copies::lib::__memory::shared_ptr::ProgramPtr;
use crate::experimental::redline::copies::lib::__memory::uninitialized_algorithms::{
    __Cr___uninitialized_allocator_relocate_allocator_Slot_Slot_ptr_allocator_Slot_ref_Slot_ptr_Slot_ptr_Slot_ptr_4_707d7,
    __Cr___uninitialized_allocator_relocate_allocator_Slot_Slot_ptr_allocator_Slot_ref_Slot_ptr_Slot_ptr_Slot_ptr_4_b9ee6,
    __uninitialized_allocator_relocate_0648, __uninitialized_allocator_relocate_0b42,
    __uninitialized_allocator_relocate_0d8d, __uninitialized_allocator_relocate_14c8,
    __uninitialized_allocator_relocate_16cc, __uninitialized_allocator_relocate_1797,
    __uninitialized_allocator_relocate_1b2d, __uninitialized_allocator_relocate_1cc0,
    __uninitialized_allocator_relocate_1d68, __uninitialized_allocator_relocate_213b,
    __uninitialized_allocator_relocate_28d1, __uninitialized_allocator_relocate_2de2,
    __uninitialized_allocator_relocate_3085, __uninitialized_allocator_relocate_30df,
    __uninitialized_allocator_relocate_3185, __uninitialized_allocator_relocate_3c60,
    __uninitialized_allocator_relocate_3e34, __uninitialized_allocator_relocate_4306,
    __uninitialized_allocator_relocate_43d4, __uninitialized_allocator_relocate_4406,
    __uninitialized_allocator_relocate_615f, __uninitialized_allocator_relocate_6eef,
    __uninitialized_allocator_relocate_708f, __uninitialized_allocator_relocate_7851,
    __uninitialized_allocator_relocate_78e6, __uninitialized_allocator_relocate_7a01,
    __uninitialized_allocator_relocate_8043, __uninitialized_allocator_relocate_83d2,
    __uninitialized_allocator_relocate_87b5, __uninitialized_allocator_relocate_8c1d,
    __uninitialized_allocator_relocate_8f2f, __uninitialized_allocator_relocate_954e,
    __uninitialized_allocator_relocate_9946, __uninitialized_allocator_relocate_9d62,
    __uninitialized_allocator_relocate_9f6f, __uninitialized_allocator_relocate_a3ae,
    __uninitialized_allocator_relocate_a757, __uninitialized_allocator_relocate_a895,
    __uninitialized_allocator_relocate_aa67, __uninitialized_allocator_relocate_adb7,
    __uninitialized_allocator_relocate_allocator_Accessor_Accessor_ptr,
    __uninitialized_allocator_relocate_allocator_Entry_Entry_ptr,
    __uninitialized_allocator_relocate_allocator_EnumList_EnumList_ptr,
    __uninitialized_allocator_relocate_allocator_Global_Global_ptr,
    __uninitialized_allocator_relocate_allocator_Hit_Hit_ptr,
    __uninitialized_allocator_relocate_allocator_JsType_JsType_ptr,
    __uninitialized_allocator_relocate_allocator_KnownKey_KnownKey_ptr,
    __uninitialized_allocator_relocate_allocator_Member_Member_ptr,
    __uninitialized_allocator_relocate_allocator_NodeSpan_NodeSpan_ptr,
    __uninitialized_allocator_relocate_allocator_Node_ptr_Node_ptr_ptr,
    __uninitialized_allocator_relocate_allocator_Param_Param_ptr,
    __uninitialized_allocator_relocate_allocator_Receiver_Receiver_ptr,
    __uninitialized_allocator_relocate_allocator_Region_Region_ptr,
    __uninitialized_allocator_relocate_allocator_Rule_Rule_ptr,
    __uninitialized_allocator_relocate_allocator_Segment_Segment_ptr,
    __uninitialized_allocator_relocate_allocator_Variable_Variable_ptr,
    __uninitialized_allocator_relocate_allocator_ViewInfo_ViewInfo_ptr,
    __uninitialized_allocator_relocate_allocator_WasmType_WasmType_ptr,
    __uninitialized_allocator_relocate_allocator_WatchRun_WatchRun_ptr,
    __uninitialized_allocator_relocate_allocator_thread_thread_ptr, __uninitialized_allocator_relocate_b723,
    __uninitialized_allocator_relocate_b83d, __uninitialized_allocator_relocate_bbef,
    __uninitialized_allocator_relocate_c819, __uninitialized_allocator_relocate_cc84,
    __uninitialized_allocator_relocate_d5f3, __uninitialized_allocator_relocate_d71a,
    __uninitialized_allocator_relocate_d8a6, __uninitialized_allocator_relocate_d985,
    __uninitialized_allocator_relocate_de40, __uninitialized_allocator_relocate_dead,
    __uninitialized_allocator_relocate_e06e, __uninitialized_allocator_relocate_e66c,
    __uninitialized_allocator_relocate_eceb, __uninitialized_allocator_relocate_ef36,
    __uninitialized_allocator_relocate_ef60, __uninitialized_allocator_relocate_fdab,
};
use crate::experimental::redline::copies::lib::__memory::unique_ptr::{
    unique_ptr_Generator, unique_ptr_Mutator, unique_ptr_Reducer, unique_ptr_Worker,
};
use crate::experimental::redline::copies::lib::__type_traits::is_trivially_destructible::{
    is_trivially_destructible_Binding_ptr, is_trivially_destructible_Scope_ptr,
    is_trivially_destructible_vector_ArgSpec_ptr,
};
use crate::experimental::redline::copies::lib::__utility::pair::{
    pair_Slot_Statement_ptr, pair_d135, pair_string_JsonValue, pair_string_view_Expression_ptr, pair_string_view_bool,
    pair_string_view_i32, pair_u32_f64,
};
use crate::experimental::redline::copies::lib::__utility::swap::{
    __Cr_swap_Slot_ptr_Slot_ptr_ref_Slot_ptr_ref_41_63027, __Cr_swap_Slot_ptr_Slot_ptr_ref_Slot_ptr_ref_41_684ae,
    swap_1470, swap_189d, swap_Accessor_ptr, swap_AnnexBFunction_ptr, swap_Binding_ptr_ptr, swap_BuiltinFunction_ptr,
    swap_BuiltinGlobal_ptr, swap_BuiltinGlobal_ptr_ptr, swap_BuiltinType_ptr, swap_Candidate_ptr,
    swap_CaptureTrigger_ptr, swap_Component_ptr_ptr, swap_Destructor_ptr, swap_DiscoveredApi_ptr,
    swap_DiscoveredMember_ptr, swap_DiscoveredSignatureEntry_ptr, swap_Entry_ptr, swap_EnumList_ptr,
    swap_ExploreArg_ptr, swap_ExploreProbe_ptr, swap_Expression_ptr_ptr, swap_FunctionState_ptr, swap_GenContext_ptr,
    swap_Generator_ptr_ptr, swap_Global_ptr, swap_Hit_ptr, swap_HostObject_ptr, swap_Identifier_ptr_ptr,
    swap_JsType_ptr, swap_JsonValue_ptr, swap_KnownKey_ptr, swap_KnownKey_ptr_ptr, swap_MemberSlot_ptr,
    swap_Member_ptr, swap_Mutator_ptr_ptr, swap_NodeSpan_ptr, swap_Node_ptr_ptr, swap_OptionsBag_ptr, swap_Param_ptr,
    swap_PendingReference_ptr, swap_PrivateName_ptr, swap_PrivateName_ptr_ptr, swap_ProgramPtr_ptr,
    swap_Program_ptr_ptr, swap_Receiver_ptr, swap_Reducer_ptr_ptr, swap_Region_ptr, swap_Rule_ptr, swap_Scope_ptr_ptr,
    swap_Segment_ptr, swap_Statement_ptr_ptr, swap_SwitchCase_ptr_ptr, swap_TargetFlagEntry_ptr,
    swap_TemplateElement_ptr_ptr, swap_Tunable_ptr_ptr, swap_VariableDeclarator_ptr_ptr, swap_Variable_ptr,
    swap_Variable_ptr_ptr, swap_ViewInfo_ptr, swap_ViewInfo_ptr_ptr, swap_WasmSignature_ptr, swap_WasmType_ptr,
    swap_WatchRun_ptr, swap_pair_Slot_Statement_ptr_ptr, swap_pair_string_JsonValue_ptr,
    swap_pair_string_view_bool_ptr, swap_pair_string_view_i32_ptr, swap_pair_u32_f64_ptr, swap_string_ptr_ptr,
    swap_thread_ptr, swap_unique_ptr_Generator_ptr, swap_unique_ptr_Mutator_ptr, swap_unique_ptr_Reducer_ptr,
    swap_unique_ptr_Worker_ptr, swap_vector_ArgSpec_ptr_ptr, swap_vector_Expression_ptr_ptr,
    swap_vector_Statement_ptr_ptr, swap_vector_Statement_ptr_ptr_ptr, swap_vector_usize_ptr,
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
use crate::experimental::redline::corpus::corpus::RarityState_Entry;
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
use crate::lib::__iterator::move_iterator::move_iterator_string_ptr_ptr;
use crate::lib::__iterator::wrap_iter::{__wrap_iter_const_string_ptr, __wrap_iter_string_ptr};
use crate::lib::__memory::allocator::{allocator_string_ptr, allocator_usize};
use crate::lib::__memory::allocator_traits::{
    allocator_traits_allocator_string, allocator_traits_allocator_string_ptr, allocator_traits_allocator_usize,
};
use crate::lib::__memory::pointer_traits::__to_address_usize;
use crate::lib::__memory::uninitialized_algorithms::__uninitialized_allocator_relocate_allocator_u32_u32_ptr;
use crate::lib::__split_buffer::{
    __split_buffer_pointer_layout_1e63, __split_buffer_size_layout_9e88, __split_buffer_size_layout_fe78,
    __split_buffer_string_a8b6, __split_buffer_string_a8b6__ConstructTransaction, __split_buffer_string_ptr_3201,
    __split_buffer_string_ptr_3201__ConstructTransaction, __split_buffer_usize_3b9e,
};
use crate::lib::__thread::thread::thread;
use crate::lib::__type_traits::integral_constant::{false_type, true_type};
use crate::lib::__type_traits::is_trivially_destructible::is_trivially_destructible_string_ptr;
use crate::lib::__utility::swap::{swap_usize, swap_usize_ptr};
use crate::lib::__vector::vector::vector_usize;
use crate::lib::string::string;
use crate::src::copies::lib::__algorithm::move_::move__usize_ptr_usize_ptr;
use crate::src::copies::lib::__iterator::wrap_iter::__wrap_iter_u32_ptr;
use crate::src::copies::lib::__memory::allocate_at_least::__allocate_at_least_allocator_thread_d177;
use crate::src::copies::lib::__memory::allocator::{allocator_thread, allocator_u32};
use crate::src::copies::lib::__memory::allocator_traits::{
    __Cr_allocator_traits_allocator_u16_78224, allocator_traits_allocator_thread, allocator_traits_allocator_u32,
};
use crate::src::copies::lib::__memory::pointer_traits::{
    __Cr___to_address_u16_u16_ptr_141_82f08, __to_address_string, __to_address_thread, __to_address_u32,
};
use crate::src::copies::lib::__split_buffer::{
    __split_buffer_size_layout_9521, __split_buffer_size_layout_f5d6, __split_buffer_u16_4e0e,
    __split_buffer_u16_4e0e__ConstructTransaction, __split_buffer_u32_a8d9,
    __split_buffer_u32_a8d9__ConstructTransaction,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_pointer_layout_7672 {
    pub __front_cap_: *mut *mut Binding,
    pub __begin_: *mut *mut Binding,
    pub __end_: *mut *mut Binding,
    pub __back_cap_: *mut *mut Binding,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_pointer_layout_2e45 {
    pub __front_cap_: *mut *mut Scope,
    pub __begin_: *mut *mut Scope,
    pub __end_: *mut *mut Scope,
    pub __back_cap_: *mut *mut Scope,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_pointer_layout_6586 {
    pub __front_cap_: *mut *mut vector_ArgSpec,
    pub __begin_: *mut *mut vector_ArgSpec,
    pub __end_: *mut *mut vector_ArgSpec,
    pub __back_cap_: *mut *mut vector_ArgSpec,
}

impl __split_buffer_pointer_layout_7672 {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            __front_cap_: std::ptr::null_mut::<*mut Binding>(),
            __begin_: std::ptr::null_mut::<*mut Binding>(),
            __end_: std::ptr::null_mut::<*mut Binding>(),
            __back_cap_: std::ptr::null_mut::<*mut Binding>(),
        }
    }
}

impl __split_buffer_pointer_layout_2e45 {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            __front_cap_: std::ptr::null_mut::<*mut Scope>(),
            __begin_: std::ptr::null_mut::<*mut Scope>(),
            __end_: std::ptr::null_mut::<*mut Scope>(),
            __back_cap_: std::ptr::null_mut::<*mut Scope>(),
        }
    }
}

impl __split_buffer_pointer_layout_1e63 {
    #[inline]
    pub unsafe fn __Cr_new_25426() -> Self {
        Self {
            __front_cap_: std::ptr::null_mut::<*mut string>(),
            __begin_: std::ptr::null_mut::<*mut string>(),
            __end_: std::ptr::null_mut::<*mut string>(),
            __back_cap_: std::ptr::null_mut::<*mut string>(),
        }
    }
}

impl __split_buffer_pointer_layout_6586 {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            __front_cap_: std::ptr::null_mut::<*mut vector_ArgSpec>(),
            __begin_: std::ptr::null_mut::<*mut vector_ArgSpec>(),
            __end_: std::ptr::null_mut::<*mut vector_ArgSpec>(),
            __back_cap_: std::ptr::null_mut::<*mut vector_ArgSpec>(),
        }
    }
}

impl __split_buffer_pointer_layout_7672 {
    #[inline]
    pub unsafe fn new_allocator_Binding_ptr_ref(__alloc: allocator_Binding_ptr) -> Self {
        Self {
            __front_cap_: std::ptr::null_mut::<*mut Binding>(),
            __begin_: std::ptr::null_mut::<*mut Binding>(),
            __end_: std::ptr::null_mut::<*mut Binding>(),
            __back_cap_: std::ptr::null_mut::<*mut Binding>(),
        }
    }
}

impl __split_buffer_pointer_layout_2e45 {
    #[inline]
    pub unsafe fn new_allocator_Scope_ptr_ref(__alloc: allocator_Scope_ptr) -> Self {
        Self {
            __front_cap_: std::ptr::null_mut::<*mut Scope>(),
            __begin_: std::ptr::null_mut::<*mut Scope>(),
            __end_: std::ptr::null_mut::<*mut Scope>(),
            __back_cap_: std::ptr::null_mut::<*mut Scope>(),
        }
    }
}

impl __split_buffer_pointer_layout_1e63 {
    #[inline]
    pub unsafe fn __Cr_new_allocator_string_ptr_ref_b83e2(__alloc: allocator_string_ptr) -> Self {
        Self {
            __front_cap_: std::ptr::null_mut::<*mut string>(),
            __begin_: std::ptr::null_mut::<*mut string>(),
            __end_: std::ptr::null_mut::<*mut string>(),
            __back_cap_: std::ptr::null_mut::<*mut string>(),
        }
    }
}

impl __split_buffer_pointer_layout_6586 {
    #[inline]
    pub unsafe fn new_allocator_vector_ArgSpec_ptr_ref(__alloc: allocator_vector_ArgSpec_ptr) -> Self {
        Self {
            __front_cap_: std::ptr::null_mut::<*mut vector_ArgSpec>(),
            __begin_: std::ptr::null_mut::<*mut vector_ArgSpec>(),
            __end_: std::ptr::null_mut::<*mut vector_ArgSpec>(),
            __back_cap_: std::ptr::null_mut::<*mut vector_ArgSpec>(),
        }
    }
}

impl __split_buffer_pointer_layout_7672 {
    #[inline]
    pub unsafe fn __front_cap(this: *mut Self) -> *mut *mut Binding { (*this).__front_cap_ }
}

impl __split_buffer_pointer_layout_2e45 {
    #[inline]
    pub unsafe fn __front_cap(this: *mut Self) -> *mut *mut Scope { (*this).__front_cap_ }
}

impl __split_buffer_pointer_layout_1e63 {
    #[inline]
    pub unsafe fn __Cr___front_cap_1433f(this: *mut Self) -> *mut *mut string { (*this).__front_cap_ }
}

impl __split_buffer_pointer_layout_6586 {
    #[inline]
    pub unsafe fn __front_cap(this: *mut Self) -> *mut *mut vector_ArgSpec { (*this).__front_cap_ }
}

impl __split_buffer_pointer_layout_7672 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut *mut Binding { (*this).__begin_ }
}

impl __split_buffer_pointer_layout_2e45 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut *mut Scope { (*this).__begin_ }
}

impl __split_buffer_pointer_layout_1e63 {
    #[inline]
    pub unsafe fn __Cr_begin_14301(this: *mut Self) -> *mut *mut string { (*this).__begin_ }
}

impl __split_buffer_pointer_layout_6586 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut *mut vector_ArgSpec { (*this).__begin_ }
}

impl __split_buffer_pointer_layout_7672 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut *mut Binding { (*this).__end_ }
}

impl __split_buffer_pointer_layout_2e45 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut *mut Scope { (*this).__end_ }
}

impl __split_buffer_pointer_layout_1e63 {
    #[inline]
    pub unsafe fn __Cr_end_b888b(this: *mut Self) -> *mut *mut string { (*this).__end_ }
}

impl __split_buffer_pointer_layout_6586 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut *mut vector_ArgSpec { (*this).__end_ }
}

impl __split_buffer_pointer_layout_7672 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { rt::ptr_diff((*this).__end_, (*this).__begin_) as usize }
}

impl __split_buffer_pointer_layout_2e45 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { rt::ptr_diff((*this).__end_, (*this).__begin_) as usize }
}

impl __split_buffer_pointer_layout_1e63 {
    #[inline]
    pub unsafe fn __Cr_size_const_74c09(this: *const Self) -> usize {
        rt::ptr_diff((*this).__end_, (*this).__begin_) as usize
    }
}

impl __split_buffer_pointer_layout_6586 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { rt::ptr_diff((*this).__end_, (*this).__begin_) as usize }
}

impl __split_buffer_pointer_layout_7672 {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { (*this).__begin_ == (*this).__end_ }
}

impl __split_buffer_pointer_layout_2e45 {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { (*this).__begin_ == (*this).__end_ }
}

impl __split_buffer_pointer_layout_1e63 {
    #[inline]
    pub unsafe fn __Cr_empty_const_e3530(this: *const Self) -> bool { (*this).__begin_ == (*this).__end_ }
}

impl __split_buffer_pointer_layout_6586 {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { (*this).__begin_ == (*this).__end_ }
}

impl __split_buffer_pointer_layout_7672 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize {
        rt::ptr_diff((*this).__back_cap_, (*this).__front_cap_) as usize
    }
}

impl __split_buffer_pointer_layout_2e45 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize {
        rt::ptr_diff((*this).__back_cap_, (*this).__front_cap_) as usize
    }
}

impl __split_buffer_pointer_layout_1e63 {
    #[inline]
    pub unsafe fn __Cr_capacity_const_a20d7(this: *const Self) -> usize {
        rt::ptr_diff((*this).__back_cap_, (*this).__front_cap_) as usize
    }
}

impl __split_buffer_pointer_layout_6586 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize {
        rt::ptr_diff((*this).__back_cap_, (*this).__front_cap_) as usize
    }
}

impl __split_buffer_pointer_layout_7672 {
    #[inline]
    pub unsafe fn __get_allocator(this: *mut Self) -> *mut allocator_Binding_ptr { this as *mut allocator_Binding_ptr }
}

impl __split_buffer_pointer_layout_2e45 {
    #[inline]
    pub unsafe fn __get_allocator(this: *mut Self) -> *mut allocator_Scope_ptr { this as *mut allocator_Scope_ptr }
}

impl __split_buffer_pointer_layout_1e63 {
    #[inline]
    pub unsafe fn __Cr___get_allocator_0a5ac(this: *mut Self) -> *mut allocator_string_ptr {
        this as *mut allocator_string_ptr
    }
}

impl __split_buffer_pointer_layout_6586 {
    #[inline]
    pub unsafe fn __get_allocator(this: *mut Self) -> *mut allocator_vector_ArgSpec_ptr {
        this as *mut allocator_vector_ArgSpec_ptr
    }
}

impl __split_buffer_pointer_layout_7672 {
    #[inline]
    pub unsafe fn __set_data(this: *mut Self, __new_first: *mut *mut Binding) { (*this).__front_cap_ = __new_first; }
}

impl __split_buffer_pointer_layout_2e45 {
    #[inline]
    pub unsafe fn __set_data(this: *mut Self, __new_first: *mut *mut Scope) { (*this).__front_cap_ = __new_first; }
}

impl __split_buffer_pointer_layout_1e63 {
    #[inline]
    pub unsafe fn __Cr___set_data_string_ptr_ptr_b8971(this: *mut Self, __new_first: *mut *mut string) {
        (*this).__front_cap_ = __new_first;
    }
}

impl __split_buffer_pointer_layout_6586 {
    #[inline]
    pub unsafe fn __set_data(this: *mut Self, __new_first: *mut *mut vector_ArgSpec) {
        (*this).__front_cap_ = __new_first;
    }
}

impl __split_buffer_pointer_layout_7672 {
    #[inline]
    pub unsafe fn __set_valid_range_Binding_ptr_ptr(
        this: *mut Self,
        __new_begin: *mut *mut Binding,
        __new_end: *mut *mut Binding,
    ) {
        (*this).__begin_ = __new_begin;
        (*this).__end_ = __new_end;
    }
}

impl __split_buffer_pointer_layout_2e45 {
    #[inline]
    pub unsafe fn __set_valid_range_Scope_ptr_ptr(
        this: *mut Self,
        __new_begin: *mut *mut Scope,
        __new_end: *mut *mut Scope,
    ) {
        (*this).__begin_ = __new_begin;
        (*this).__end_ = __new_end;
    }
}

impl __split_buffer_pointer_layout_1e63 {
    #[inline]
    pub unsafe fn __Cr___set_valid_range_string_ptr_ptr_string_ptr_ptr_2b6fa(
        this: *mut Self,
        __new_begin: *mut *mut string,
        __new_end: *mut *mut string,
    ) {
        (*this).__begin_ = __new_begin;
        (*this).__end_ = __new_end;
    }
}

impl __split_buffer_pointer_layout_6586 {
    #[inline]
    pub unsafe fn __set_valid_range_vector_ArgSpec_ptr_ptr(
        this: *mut Self,
        __new_begin: *mut *mut vector_ArgSpec,
        __new_end: *mut *mut vector_ArgSpec,
    ) {
        (*this).__begin_ = __new_begin;
        (*this).__end_ = __new_end;
    }
}

impl __split_buffer_pointer_layout_7672 {
    #[inline]
    pub unsafe fn __set_valid_range(this: *mut Self, __new_begin: *mut *mut Binding, __new_size: usize) {
        (*this).__begin_ = __new_begin;
        (*this).__end_ = (*this).__begin_.add(__new_size);
    }
}

impl __split_buffer_pointer_layout_2e45 {
    #[inline]
    pub unsafe fn __set_valid_range(this: *mut Self, __new_begin: *mut *mut Scope, __new_size: usize) {
        (*this).__begin_ = __new_begin;
        (*this).__end_ = (*this).__begin_.add(__new_size);
    }
}

impl __split_buffer_pointer_layout_1e63 {
    #[inline]
    pub unsafe fn __Cr___set_valid_range_string_ptr_ptr_usize_bf3af(
        this: *mut Self,
        __new_begin: *mut *mut string,
        __new_size: usize,
    ) {
        (*this).__begin_ = __new_begin;
        (*this).__end_ = (*this).__begin_.add(__new_size);
    }
}

impl __split_buffer_pointer_layout_6586 {
    #[inline]
    pub unsafe fn __set_valid_range(this: *mut Self, __new_begin: *mut *mut vector_ArgSpec, __new_size: usize) {
        (*this).__begin_ = __new_begin;
        (*this).__end_ = (*this).__begin_.add(__new_size);
    }
}

impl __split_buffer_pointer_layout_7672 {
    #[inline]
    pub unsafe fn __set_sentinel(this: *mut Self, __new_end: *mut *mut Binding) { (*this).__end_ = __new_end; }
}

impl __split_buffer_pointer_layout_2e45 {
    #[inline]
    pub unsafe fn __set_sentinel(this: *mut Self, __new_end: *mut *mut Scope) { (*this).__end_ = __new_end; }
}

impl __split_buffer_pointer_layout_1e63 {
    #[inline]
    pub unsafe fn __Cr___set_sentinel_string_ptr_ptr_effcc(this: *mut Self, __new_end: *mut *mut string) {
        (*this).__end_ = __new_end;
    }
}

impl __split_buffer_pointer_layout_6586 {
    #[inline]
    pub unsafe fn __set_sentinel(this: *mut Self, __new_end: *mut *mut vector_ArgSpec) { (*this).__end_ = __new_end; }
}

impl __split_buffer_pointer_layout_7672 {
    #[inline]
    pub unsafe fn __set_capacity(this: *mut Self, __new_capacity: usize) {
        (*this).__back_cap_ = (*this).__front_cap_.add(__new_capacity);
    }
}

impl __split_buffer_pointer_layout_2e45 {
    #[inline]
    pub unsafe fn __set_capacity(this: *mut Self, __new_capacity: usize) {
        (*this).__back_cap_ = (*this).__front_cap_.add(__new_capacity);
    }
}

impl __split_buffer_pointer_layout_1e63 {
    #[inline]
    pub unsafe fn __Cr___set_capacity_usize_78ba4(this: *mut Self, __new_capacity: usize) {
        (*this).__back_cap_ = (*this).__front_cap_.add(__new_capacity);
    }
}

impl __split_buffer_pointer_layout_6586 {
    #[inline]
    pub unsafe fn __set_capacity(this: *mut Self, __new_capacity: usize) {
        (*this).__back_cap_ = (*this).__front_cap_.add(__new_capacity);
    }
}

impl __split_buffer_pointer_layout_7672 {
    #[inline]
    pub unsafe fn __front_spare(this: *const Self) -> usize {
        rt::ptr_diff((*this).__begin_, (*this).__front_cap_) as usize
    }
}

impl __split_buffer_pointer_layout_2e45 {
    #[inline]
    pub unsafe fn __front_spare(this: *const Self) -> usize {
        rt::ptr_diff((*this).__begin_, (*this).__front_cap_) as usize
    }
}

impl __split_buffer_pointer_layout_1e63 {
    #[inline]
    pub unsafe fn __Cr___front_spare_const_e6849(this: *const Self) -> usize {
        rt::ptr_diff((*this).__begin_, (*this).__front_cap_) as usize
    }
}

impl __split_buffer_pointer_layout_6586 {
    #[inline]
    pub unsafe fn __front_spare(this: *const Self) -> usize {
        rt::ptr_diff((*this).__begin_, (*this).__front_cap_) as usize
    }
}

impl __split_buffer_pointer_layout_7672 {
    #[inline]
    pub unsafe fn __back_spare(this: *const Self) -> usize {
        rt::ptr_diff((*this).__back_cap_, (*this).__end_) as usize
    }
}

impl __split_buffer_pointer_layout_2e45 {
    #[inline]
    pub unsafe fn __back_spare(this: *const Self) -> usize {
        rt::ptr_diff((*this).__back_cap_, (*this).__end_) as usize
    }
}

impl __split_buffer_pointer_layout_1e63 {
    #[inline]
    pub unsafe fn __Cr___back_spare_const_cbd9f(this: *const Self) -> usize {
        rt::ptr_diff((*this).__back_cap_, (*this).__end_) as usize
    }
}

impl __split_buffer_pointer_layout_6586 {
    #[inline]
    pub unsafe fn __back_spare(this: *const Self) -> usize {
        rt::ptr_diff((*this).__back_cap_, (*this).__end_) as usize
    }
}

impl __split_buffer_pointer_layout_7672 {
    #[inline]
    pub unsafe fn __swap_without_allocator(this: *mut Self, __other: *mut Self) {
        swap_Binding_ptr_ptr(&raw mut (*this).__front_cap_, &raw mut (*__other).__front_cap_);
        swap_Binding_ptr_ptr(&raw mut (*this).__begin_, &raw mut (*__other).__begin_);
        swap_Binding_ptr_ptr(&raw mut (*this).__back_cap_, &raw mut (*__other).__back_cap_);
        swap_Binding_ptr_ptr(&raw mut (*this).__end_, &raw mut (*__other).__end_);
    }
}

impl __split_buffer_pointer_layout_2e45 {
    #[inline]
    pub unsafe fn __swap_without_allocator(this: *mut Self, __other: *mut Self) {
        swap_Scope_ptr_ptr(&raw mut (*this).__front_cap_, &raw mut (*__other).__front_cap_);
        swap_Scope_ptr_ptr(&raw mut (*this).__begin_, &raw mut (*__other).__begin_);
        swap_Scope_ptr_ptr(&raw mut (*this).__back_cap_, &raw mut (*__other).__back_cap_);
        swap_Scope_ptr_ptr(&raw mut (*this).__end_, &raw mut (*__other).__end_);
    }
}

impl __split_buffer_pointer_layout_1e63 {
    #[inline]
    pub unsafe fn __Cr___swap_without_allocator___split_buffer_pointer_layout_1e63_ref_75ea2(
        this: *mut Self,
        __other: *mut Self,
    ) {
        swap_string_ptr_ptr(&raw mut (*this).__front_cap_, &raw mut (*__other).__front_cap_);
        swap_string_ptr_ptr(&raw mut (*this).__begin_, &raw mut (*__other).__begin_);
        swap_string_ptr_ptr(&raw mut (*this).__back_cap_, &raw mut (*__other).__back_cap_);
        swap_string_ptr_ptr(&raw mut (*this).__end_, &raw mut (*__other).__end_);
    }
}

impl __split_buffer_pointer_layout_6586 {
    #[inline]
    pub unsafe fn __swap_without_allocator(this: *mut Self, __other: *mut Self) {
        swap_vector_ArgSpec_ptr_ptr(&raw mut (*this).__front_cap_, &raw mut (*__other).__front_cap_);
        swap_vector_ArgSpec_ptr_ptr(&raw mut (*this).__begin_, &raw mut (*__other).__begin_);
        swap_vector_ArgSpec_ptr_ptr(&raw mut (*this).__back_cap_, &raw mut (*__other).__back_cap_);
        swap_vector_ArgSpec_ptr_ptr(&raw mut (*this).__end_, &raw mut (*__other).__end_);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_size_layout_0531 {
    pub __front_cap_: *mut GenReturnOverride_Accessor,
    pub __begin_: *mut GenReturnOverride_Accessor,
    pub __size_: usize,
    pub __cap_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_size_layout_d14b {
    pub __front_cap_: *mut CodeGen_BooleanMethodCall_Candidate,
    pub __begin_: *mut CodeGen_BooleanMethodCall_Candidate,
    pub __size_: usize,
    pub __cap_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_size_layout_88dc {
    pub __front_cap_: *mut GenReturnOverride_Receiver,
    pub __begin_: *mut GenReturnOverride_Receiver,
    pub __size_: usize,
    pub __cap_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_size_layout_cc84 {
    pub __front_cap_: *mut *const ViewInfo,
    pub __begin_: *mut *const ViewInfo,
    pub __size_: usize,
    pub __cap_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_size_layout_010d {
    pub __front_cap_: *mut *const BuiltinGlobal,
    pub __begin_: *mut *const BuiltinGlobal,
    pub __size_: usize,
    pub __cap_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_size_layout_9627 {
    pub __front_cap_: *mut *const Component,
    pub __begin_: *mut *const Component,
    pub __size_: usize,
    pub __cap_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_size_layout_9da5 {
    pub __front_cap_: *mut *const KnownKey,
    pub __begin_: *mut *const KnownKey,
    pub __size_: usize,
    pub __cap_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_size_layout_1db3 {
    pub __front_cap_: *mut *const PrivateName,
    pub __begin_: *mut *const PrivateName,
    pub __size_: usize,
    pub __cap_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_size_layout_285a {
    pub __front_cap_: *mut *const Program,
    pub __begin_: *mut *const Program,
    pub __size_: usize,
    pub __cap_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_size_layout_66ed {
    pub __front_cap_: *mut *const Variable,
    pub __begin_: *mut *const Variable,
    pub __size_: usize,
    pub __cap_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_size_layout_5c62 {
    pub __front_cap_: *mut ExpressionSimplifier_Slot,
    pub __begin_: *mut ExpressionSimplifier_Slot,
    pub __size_: usize,
    pub __cap_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_size_layout_54be {
    pub __front_cap_: *mut Hit,
    pub __begin_: *mut Hit,
    pub __size_: usize,
    pub __cap_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_size_layout_9cc0 {
    pub __front_cap_: *mut HostObject,
    pub __begin_: *mut HostObject,
    pub __size_: usize,
    pub __cap_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_size_layout_d8f2 {
    pub __front_cap_: *mut Param,
    pub __begin_: *mut Param,
    pub __size_: usize,
    pub __cap_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_size_layout_916b {
    pub __front_cap_: *mut RarityState_Entry,
    pub __begin_: *mut RarityState_Entry,
    pub __size_: usize,
    pub __cap_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_size_layout_adc0 {
    pub __front_cap_: *mut Rule,
    pub __begin_: *mut Rule,
    pub __size_: usize,
    pub __cap_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_size_layout_a088 {
    pub __front_cap_: *mut ViewInfo,
    pub __begin_: *mut ViewInfo,
    pub __size_: usize,
    pub __cap_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_size_layout_c23a {
    pub __front_cap_: *mut WasmBuilder_Global,
    pub __begin_: *mut WasmBuilder_Global,
    pub __size_: usize,
    pub __cap_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_size_layout_74ff {
    pub __front_cap_: *mut Builder_MemberSlot,
    pub __begin_: *mut Builder_MemberSlot,
    pub __size_: usize,
    pub __cap_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_size_layout_2d31 {
    pub __front_cap_: *mut Builder_Slot,
    pub __begin_: *mut Builder_Slot,
    pub __size_: usize,
    pub __cap_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_size_layout_ece6 {
    pub __front_cap_: *mut BuiltinFunction,
    pub __begin_: *mut BuiltinFunction,
    pub __size_: usize,
    pub __cap_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_size_layout_ac33 {
    pub __front_cap_: *mut BuiltinGlobal,
    pub __begin_: *mut BuiltinGlobal,
    pub __size_: usize,
    pub __cap_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_size_layout_7f9a {
    pub __front_cap_: *mut BuiltinType,
    pub __begin_: *mut BuiltinType,
    pub __size_: usize,
    pub __cap_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_size_layout_8342 {
    pub __front_cap_: *mut CaptureTrigger,
    pub __begin_: *mut CaptureTrigger,
    pub __size_: usize,
    pub __cap_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_size_layout_e214 {
    pub __front_cap_: *mut ClassMemberPlan_Member,
    pub __begin_: *mut ClassMemberPlan_Member,
    pub __size_: usize,
    pub __cap_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_size_layout_8802 {
    pub __front_cap_: *mut CoverageMap_Region,
    pub __begin_: *mut CoverageMap_Region,
    pub __size_: usize,
    pub __cap_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_size_layout_14d6 {
    pub __front_cap_: *mut CoverageMap_WatchRun,
    pub __begin_: *mut CoverageMap_WatchRun,
    pub __size_: usize,
    pub __cap_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_size_layout_5f45 {
    pub __front_cap_: *mut DiscoveredApi,
    pub __begin_: *mut DiscoveredApi,
    pub __size_: usize,
    pub __cap_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_size_layout_eda0 {
    pub __front_cap_: *mut DiscoveredMember,
    pub __begin_: *mut DiscoveredMember,
    pub __size_: usize,
    pub __cap_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_size_layout_fee3 {
    pub __front_cap_: *mut EnumList,
    pub __begin_: *mut EnumList,
    pub __size_: usize,
    pub __cap_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_size_layout_4d7e {
    pub __front_cap_: *mut Environment_DiscoveredSignatureEntry,
    pub __begin_: *mut Environment_DiscoveredSignatureEntry,
    pub __size_: usize,
    pub __cap_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_size_layout_6685 {
    pub __front_cap_: *mut ExploreArg,
    pub __begin_: *mut ExploreArg,
    pub __size_: usize,
    pub __cap_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_size_layout_42d0 {
    pub __front_cap_: *mut ExploreProbe,
    pub __begin_: *mut ExploreProbe,
    pub __size_: usize,
    pub __cap_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_size_layout_750e {
    pub __front_cap_: *mut Fuzzer_TargetFlagEntry,
    pub __begin_: *mut Fuzzer_TargetFlagEntry,
    pub __size_: usize,
    pub __cap_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_size_layout_4347 {
    pub __front_cap_: *mut GenContext,
    pub __begin_: *mut GenContext,
    pub __size_: usize,
    pub __cap_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_size_layout_0377 {
    pub __front_cap_: *mut *mut Generator,
    pub __begin_: *mut *mut Generator,
    pub __size_: usize,
    pub __cap_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_size_layout_344a {
    pub __front_cap_: *mut JsType,
    pub __begin_: *mut JsType,
    pub __size_: usize,
    pub __cap_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_size_layout_9c88 {
    pub __front_cap_: *mut JsonValue,
    pub __begin_: *mut JsonValue,
    pub __size_: usize,
    pub __cap_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_size_layout_a836 {
    pub __front_cap_: *mut KnownKey,
    pub __begin_: *mut KnownKey,
    pub __size_: usize,
    pub __cap_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_size_layout_f287 {
    pub __front_cap_: *mut *mut Mutator,
    pub __begin_: *mut *mut Mutator,
    pub __size_: usize,
    pub __cap_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_size_layout_dd37 {
    pub __front_cap_: *mut OptionsBag,
    pub __begin_: *mut OptionsBag,
    pub __size_: usize,
    pub __cap_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_size_layout_d69d {
    pub __front_cap_: *mut PrivateName,
    pub __begin_: *mut PrivateName,
    pub __size_: usize,
    pub __cap_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_size_layout_f472 {
    pub __front_cap_: *mut *mut Reducer,
    pub __begin_: *mut *mut Reducer,
    pub __size_: usize,
    pub __cap_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_size_layout_993c {
    pub __front_cap_: *mut *mut Tunable,
    pub __begin_: *mut *mut Tunable,
    pub __size_: usize,
    pub __cap_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_size_layout_87be {
    pub __front_cap_: *mut Variable,
    pub __begin_: *mut Variable,
    pub __size_: usize,
    pub __cap_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_size_layout_66af {
    pub __front_cap_: *mut WasmSignature,
    pub __begin_: *mut WasmSignature,
    pub __size_: usize,
    pub __cap_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_size_layout_ae06 {
    pub __front_cap_: *mut WasmType,
    pub __begin_: *mut WasmType,
    pub __size_: usize,
    pub __cap_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_size_layout_8a17 {
    pub __front_cap_: *mut Arena_Destructor,
    pub __begin_: *mut Arena_Destructor,
    pub __size_: usize,
    pub __cap_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_size_layout_c989 {
    pub __front_cap_: *mut Arena_Segment,
    pub __begin_: *mut Arena_Segment,
    pub __size_: usize,
    pub __cap_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_size_layout_ad73 {
    pub __front_cap_: *mut *mut Binding,
    pub __begin_: *mut *mut Binding,
    pub __size_: usize,
    pub __cap_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_size_layout_5f25 {
    pub __front_cap_: *mut *mut Expression,
    pub __begin_: *mut *mut Expression,
    pub __size_: usize,
    pub __cap_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_size_layout_d97b {
    pub __front_cap_: *mut *mut Identifier,
    pub __begin_: *mut *mut Identifier,
    pub __size_: usize,
    pub __cap_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_size_layout_bb28 {
    pub __front_cap_: *mut *mut Node,
    pub __begin_: *mut *mut Node,
    pub __size_: usize,
    pub __cap_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_size_layout_82e6 {
    pub __front_cap_: *mut NodeSpan,
    pub __begin_: *mut NodeSpan,
    pub __size_: usize,
    pub __cap_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_size_layout_0d99 {
    pub __front_cap_: *mut Parser_FunctionState,
    pub __begin_: *mut Parser_FunctionState,
    pub __size_: usize,
    pub __cap_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_size_layout_4457 {
    pub __front_cap_: *mut *mut Scope,
    pub __begin_: *mut *mut Scope,
    pub __size_: usize,
    pub __cap_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_size_layout_4b4a {
    pub __front_cap_: *mut ScopeBuilder_AnnexBFunction,
    pub __begin_: *mut ScopeBuilder_AnnexBFunction,
    pub __size_: usize,
    pub __cap_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_size_layout_8968 {
    pub __front_cap_: *mut ScopeBuilder_PendingReference,
    pub __begin_: *mut ScopeBuilder_PendingReference,
    pub __size_: usize,
    pub __cap_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_size_layout_7e84 {
    pub __front_cap_: *mut *mut Statement,
    pub __begin_: *mut *mut Statement,
    pub __size_: usize,
    pub __cap_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_size_layout_cb09 {
    pub __front_cap_: *mut *mut SwitchCase,
    pub __begin_: *mut *mut SwitchCase,
    pub __size_: usize,
    pub __cap_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_size_layout_ebe3 {
    pub __front_cap_: *mut *mut TemplateElement,
    pub __begin_: *mut *mut TemplateElement,
    pub __size_: usize,
    pub __cap_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_size_layout_cfdf {
    pub __front_cap_: *mut *mut VariableDeclarator,
    pub __begin_: *mut *mut VariableDeclarator,
    pub __size_: usize,
    pub __cap_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_size_layout_331a {
    pub __front_cap_: *mut pair_d135,
    pub __begin_: *mut pair_d135,
    pub __size_: usize,
    pub __cap_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_size_layout_7087 {
    pub __front_cap_: *mut pair_Slot_Statement_ptr,
    pub __begin_: *mut pair_Slot_Statement_ptr,
    pub __size_: usize,
    pub __cap_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_size_layout_b612 {
    pub __front_cap_: *mut pair_string_JsonValue,
    pub __begin_: *mut pair_string_JsonValue,
    pub __size_: usize,
    pub __cap_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_size_layout_982e {
    pub __front_cap_: *mut pair_string_view_bool,
    pub __begin_: *mut pair_string_view_bool,
    pub __size_: usize,
    pub __cap_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_size_layout_5696 {
    pub __front_cap_: *mut pair_string_view_i32,
    pub __begin_: *mut pair_string_view_i32,
    pub __size_: usize,
    pub __cap_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_size_layout_7290 {
    pub __front_cap_: *mut pair_string_view_Expression_ptr,
    pub __begin_: *mut pair_string_view_Expression_ptr,
    pub __size_: usize,
    pub __cap_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_size_layout_0165 {
    pub __front_cap_: *mut pair_u32_f64,
    pub __begin_: *mut pair_u32_f64,
    pub __size_: usize,
    pub __cap_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_size_layout_8845 {
    pub __front_cap_: *mut ProgramPtr,
    pub __begin_: *mut ProgramPtr,
    pub __size_: usize,
    pub __cap_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_size_layout_b7b8 {
    pub __front_cap_: *mut thread,
    pub __begin_: *mut thread,
    pub __size_: usize,
    pub __cap_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_size_layout_29ac {
    pub __front_cap_: *mut unique_ptr_Generator,
    pub __begin_: *mut unique_ptr_Generator,
    pub __size_: usize,
    pub __cap_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_size_layout_e771 {
    pub __front_cap_: *mut unique_ptr_Mutator,
    pub __begin_: *mut unique_ptr_Mutator,
    pub __size_: usize,
    pub __cap_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_size_layout_2a23 {
    pub __front_cap_: *mut unique_ptr_Reducer,
    pub __begin_: *mut unique_ptr_Reducer,
    pub __size_: usize,
    pub __cap_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_size_layout_c8be {
    pub __front_cap_: *mut unique_ptr_Worker,
    pub __begin_: *mut unique_ptr_Worker,
    pub __size_: usize,
    pub __cap_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_size_layout_7b72 {
    pub __front_cap_: *mut vector_Expression_ptr,
    pub __begin_: *mut vector_Expression_ptr,
    pub __size_: usize,
    pub __cap_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_size_layout_114d {
    pub __front_cap_: *mut *mut vector_Statement_ptr,
    pub __begin_: *mut *mut vector_Statement_ptr,
    pub __size_: usize,
    pub __cap_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_size_layout_5900 {
    pub __front_cap_: *mut vector_Statement_ptr,
    pub __begin_: *mut vector_Statement_ptr,
    pub __size_: usize,
    pub __cap_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_size_layout_41bc {
    pub __front_cap_: *mut vector_usize,
    pub __begin_: *mut vector_usize,
    pub __size_: usize,
    pub __cap_: usize,
}

impl __split_buffer_size_layout_0531 {
    #[inline]
    pub unsafe fn new(__alloc: allocator_Accessor) -> Self {
        Self {
            __front_cap_: std::ptr::null_mut::<GenReturnOverride_Accessor>(),
            __begin_: std::ptr::null_mut::<GenReturnOverride_Accessor>(),
            __size_: 0,
            __cap_: 0,
        }
    }
}

impl __split_buffer_size_layout_d14b {
    #[inline]
    pub unsafe fn new(__alloc: allocator_Candidate) -> Self {
        Self {
            __front_cap_: std::ptr::null_mut::<CodeGen_BooleanMethodCall_Candidate>(),
            __begin_: std::ptr::null_mut::<CodeGen_BooleanMethodCall_Candidate>(),
            __size_: 0,
            __cap_: 0,
        }
    }
}

impl __split_buffer_size_layout_88dc {
    #[inline]
    pub unsafe fn new(__alloc: allocator_Receiver) -> Self {
        Self {
            __front_cap_: std::ptr::null_mut::<GenReturnOverride_Receiver>(),
            __begin_: std::ptr::null_mut::<GenReturnOverride_Receiver>(),
            __size_: 0,
            __cap_: 0,
        }
    }
}

impl __split_buffer_size_layout_cc84 {
    #[inline]
    pub unsafe fn new(__alloc: allocator_const_ViewInfo_ptr) -> Self {
        Self {
            __front_cap_: std::ptr::null_mut::<*const ViewInfo>(),
            __begin_: std::ptr::null_mut::<*const ViewInfo>(),
            __size_: 0,
            __cap_: 0,
        }
    }
}

impl __split_buffer_size_layout_010d {
    #[inline]
    pub unsafe fn new(__alloc: allocator_const_BuiltinGlobal_ptr) -> Self {
        Self {
            __front_cap_: std::ptr::null_mut::<*const BuiltinGlobal>(),
            __begin_: std::ptr::null_mut::<*const BuiltinGlobal>(),
            __size_: 0,
            __cap_: 0,
        }
    }
}

impl __split_buffer_size_layout_9627 {
    #[inline]
    pub unsafe fn new(__alloc: allocator_const_Component_ptr) -> Self {
        Self {
            __front_cap_: std::ptr::null_mut::<*const Component>(),
            __begin_: std::ptr::null_mut::<*const Component>(),
            __size_: 0,
            __cap_: 0,
        }
    }
}

impl __split_buffer_size_layout_9da5 {
    #[inline]
    pub unsafe fn new(__alloc: allocator_const_KnownKey_ptr) -> Self {
        Self {
            __front_cap_: std::ptr::null_mut::<*const KnownKey>(),
            __begin_: std::ptr::null_mut::<*const KnownKey>(),
            __size_: 0,
            __cap_: 0,
        }
    }
}

impl __split_buffer_size_layout_1db3 {
    #[inline]
    pub unsafe fn new(__alloc: allocator_const_PrivateName_ptr) -> Self {
        Self {
            __front_cap_: std::ptr::null_mut::<*const PrivateName>(),
            __begin_: std::ptr::null_mut::<*const PrivateName>(),
            __size_: 0,
            __cap_: 0,
        }
    }
}

impl __split_buffer_size_layout_285a {
    #[inline]
    pub unsafe fn new(__alloc: allocator_const_Program_ptr) -> Self {
        Self {
            __front_cap_: std::ptr::null_mut::<*const Program>(),
            __begin_: std::ptr::null_mut::<*const Program>(),
            __size_: 0,
            __cap_: 0,
        }
    }
}

impl __split_buffer_size_layout_66ed {
    #[inline]
    pub unsafe fn new(__alloc: allocator_const_Variable_ptr) -> Self {
        Self {
            __front_cap_: std::ptr::null_mut::<*const Variable>(),
            __begin_: std::ptr::null_mut::<*const Variable>(),
            __size_: 0,
            __cap_: 0,
        }
    }
}

impl __split_buffer_size_layout_5c62 {
    #[inline]
    pub unsafe fn new(__alloc: __Cr_allocator_Slot_906d2) -> Self {
        Self {
            __front_cap_: std::ptr::null_mut::<ExpressionSimplifier_Slot>(),
            __begin_: std::ptr::null_mut::<ExpressionSimplifier_Slot>(),
            __size_: 0,
            __cap_: 0,
        }
    }
}

impl __split_buffer_size_layout_54be {
    #[inline]
    pub unsafe fn new(__alloc: allocator_Hit) -> Self {
        Self { __front_cap_: std::ptr::null_mut::<Hit>(), __begin_: std::ptr::null_mut::<Hit>(), __size_: 0, __cap_: 0 }
    }
}

impl __split_buffer_size_layout_9cc0 {
    #[inline]
    pub unsafe fn new(__alloc: allocator_HostObject) -> Self {
        Self {
            __front_cap_: std::ptr::null_mut::<HostObject>(),
            __begin_: std::ptr::null_mut::<HostObject>(),
            __size_: 0,
            __cap_: 0,
        }
    }
}

impl __split_buffer_size_layout_d8f2 {
    #[inline]
    pub unsafe fn new(__alloc: allocator_Param) -> Self {
        Self {
            __front_cap_: std::ptr::null_mut::<Param>(),
            __begin_: std::ptr::null_mut::<Param>(),
            __size_: 0,
            __cap_: 0,
        }
    }
}

impl __split_buffer_size_layout_916b {
    #[inline]
    pub unsafe fn new(__alloc: allocator_Entry) -> Self {
        Self {
            __front_cap_: std::ptr::null_mut::<RarityState_Entry>(),
            __begin_: std::ptr::null_mut::<RarityState_Entry>(),
            __size_: 0,
            __cap_: 0,
        }
    }
}

impl __split_buffer_size_layout_adc0 {
    #[inline]
    pub unsafe fn new(__alloc: allocator_Rule) -> Self {
        Self {
            __front_cap_: std::ptr::null_mut::<Rule>(),
            __begin_: std::ptr::null_mut::<Rule>(),
            __size_: 0,
            __cap_: 0,
        }
    }
}

impl __split_buffer_size_layout_a088 {
    #[inline]
    pub unsafe fn new(__alloc: allocator_ViewInfo) -> Self {
        Self {
            __front_cap_: std::ptr::null_mut::<ViewInfo>(),
            __begin_: std::ptr::null_mut::<ViewInfo>(),
            __size_: 0,
            __cap_: 0,
        }
    }
}

impl __split_buffer_size_layout_c23a {
    #[inline]
    pub unsafe fn new(__alloc: allocator_Global) -> Self {
        Self {
            __front_cap_: std::ptr::null_mut::<WasmBuilder_Global>(),
            __begin_: std::ptr::null_mut::<WasmBuilder_Global>(),
            __size_: 0,
            __cap_: 0,
        }
    }
}

impl __split_buffer_size_layout_74ff {
    #[inline]
    pub unsafe fn new(__alloc: allocator_MemberSlot) -> Self {
        Self {
            __front_cap_: std::ptr::null_mut::<Builder_MemberSlot>(),
            __begin_: std::ptr::null_mut::<Builder_MemberSlot>(),
            __size_: 0,
            __cap_: 0,
        }
    }
}

impl __split_buffer_size_layout_2d31 {
    #[inline]
    pub unsafe fn new(__alloc: __Cr_allocator_Slot_d3b06) -> Self {
        Self {
            __front_cap_: std::ptr::null_mut::<Builder_Slot>(),
            __begin_: std::ptr::null_mut::<Builder_Slot>(),
            __size_: 0,
            __cap_: 0,
        }
    }
}

impl __split_buffer_size_layout_ece6 {
    #[inline]
    pub unsafe fn new(__alloc: allocator_BuiltinFunction) -> Self {
        Self {
            __front_cap_: std::ptr::null_mut::<BuiltinFunction>(),
            __begin_: std::ptr::null_mut::<BuiltinFunction>(),
            __size_: 0,
            __cap_: 0,
        }
    }
}

impl __split_buffer_size_layout_ac33 {
    #[inline]
    pub unsafe fn new(__alloc: allocator_BuiltinGlobal) -> Self {
        Self {
            __front_cap_: std::ptr::null_mut::<BuiltinGlobal>(),
            __begin_: std::ptr::null_mut::<BuiltinGlobal>(),
            __size_: 0,
            __cap_: 0,
        }
    }
}

impl __split_buffer_size_layout_7f9a {
    #[inline]
    pub unsafe fn new(__alloc: allocator_BuiltinType) -> Self {
        Self {
            __front_cap_: std::ptr::null_mut::<BuiltinType>(),
            __begin_: std::ptr::null_mut::<BuiltinType>(),
            __size_: 0,
            __cap_: 0,
        }
    }
}

impl __split_buffer_size_layout_8342 {
    #[inline]
    pub unsafe fn new(__alloc: allocator_CaptureTrigger) -> Self {
        Self {
            __front_cap_: std::ptr::null_mut::<CaptureTrigger>(),
            __begin_: std::ptr::null_mut::<CaptureTrigger>(),
            __size_: 0,
            __cap_: 0,
        }
    }
}

impl __split_buffer_size_layout_e214 {
    #[inline]
    pub unsafe fn new(__alloc: allocator_Member) -> Self {
        Self {
            __front_cap_: std::ptr::null_mut::<ClassMemberPlan_Member>(),
            __begin_: std::ptr::null_mut::<ClassMemberPlan_Member>(),
            __size_: 0,
            __cap_: 0,
        }
    }
}

impl __split_buffer_size_layout_8802 {
    #[inline]
    pub unsafe fn new(__alloc: allocator_Region) -> Self {
        Self {
            __front_cap_: std::ptr::null_mut::<CoverageMap_Region>(),
            __begin_: std::ptr::null_mut::<CoverageMap_Region>(),
            __size_: 0,
            __cap_: 0,
        }
    }
}

impl __split_buffer_size_layout_14d6 {
    #[inline]
    pub unsafe fn new(__alloc: allocator_WatchRun) -> Self {
        Self {
            __front_cap_: std::ptr::null_mut::<CoverageMap_WatchRun>(),
            __begin_: std::ptr::null_mut::<CoverageMap_WatchRun>(),
            __size_: 0,
            __cap_: 0,
        }
    }
}

impl __split_buffer_size_layout_5f45 {
    #[inline]
    pub unsafe fn new(__alloc: allocator_DiscoveredApi) -> Self {
        Self {
            __front_cap_: std::ptr::null_mut::<DiscoveredApi>(),
            __begin_: std::ptr::null_mut::<DiscoveredApi>(),
            __size_: 0,
            __cap_: 0,
        }
    }
}

impl __split_buffer_size_layout_eda0 {
    #[inline]
    pub unsafe fn new(__alloc: allocator_DiscoveredMember) -> Self {
        Self {
            __front_cap_: std::ptr::null_mut::<DiscoveredMember>(),
            __begin_: std::ptr::null_mut::<DiscoveredMember>(),
            __size_: 0,
            __cap_: 0,
        }
    }
}

impl __split_buffer_size_layout_fee3 {
    #[inline]
    pub unsafe fn new(__alloc: allocator_EnumList) -> Self {
        Self {
            __front_cap_: std::ptr::null_mut::<EnumList>(),
            __begin_: std::ptr::null_mut::<EnumList>(),
            __size_: 0,
            __cap_: 0,
        }
    }
}

impl __split_buffer_size_layout_4d7e {
    #[inline]
    pub unsafe fn new(__alloc: allocator_DiscoveredSignatureEntry) -> Self {
        Self {
            __front_cap_: std::ptr::null_mut::<Environment_DiscoveredSignatureEntry>(),
            __begin_: std::ptr::null_mut::<Environment_DiscoveredSignatureEntry>(),
            __size_: 0,
            __cap_: 0,
        }
    }
}

impl __split_buffer_size_layout_6685 {
    #[inline]
    pub unsafe fn new(__alloc: allocator_ExploreArg) -> Self {
        Self {
            __front_cap_: std::ptr::null_mut::<ExploreArg>(),
            __begin_: std::ptr::null_mut::<ExploreArg>(),
            __size_: 0,
            __cap_: 0,
        }
    }
}

impl __split_buffer_size_layout_42d0 {
    #[inline]
    pub unsafe fn new(__alloc: allocator_ExploreProbe) -> Self {
        Self {
            __front_cap_: std::ptr::null_mut::<ExploreProbe>(),
            __begin_: std::ptr::null_mut::<ExploreProbe>(),
            __size_: 0,
            __cap_: 0,
        }
    }
}

impl __split_buffer_size_layout_750e {
    #[inline]
    pub unsafe fn new(__alloc: allocator_TargetFlagEntry) -> Self {
        Self {
            __front_cap_: std::ptr::null_mut::<Fuzzer_TargetFlagEntry>(),
            __begin_: std::ptr::null_mut::<Fuzzer_TargetFlagEntry>(),
            __size_: 0,
            __cap_: 0,
        }
    }
}

impl __split_buffer_size_layout_4347 {
    #[inline]
    pub unsafe fn new(__alloc: allocator_GenContext) -> Self {
        Self {
            __front_cap_: std::ptr::null_mut::<GenContext>(),
            __begin_: std::ptr::null_mut::<GenContext>(),
            __size_: 0,
            __cap_: 0,
        }
    }
}

impl __split_buffer_size_layout_0377 {
    #[inline]
    pub unsafe fn new(__alloc: allocator_Generator_ptr) -> Self {
        Self {
            __front_cap_: std::ptr::null_mut::<*mut Generator>(),
            __begin_: std::ptr::null_mut::<*mut Generator>(),
            __size_: 0,
            __cap_: 0,
        }
    }
}

impl __split_buffer_size_layout_344a {
    #[inline]
    pub unsafe fn new(__alloc: allocator_JsType) -> Self {
        Self {
            __front_cap_: std::ptr::null_mut::<JsType>(),
            __begin_: std::ptr::null_mut::<JsType>(),
            __size_: 0,
            __cap_: 0,
        }
    }
}

impl __split_buffer_size_layout_9c88 {
    #[inline]
    pub unsafe fn new(__alloc: allocator_JsonValue) -> Self {
        Self {
            __front_cap_: std::ptr::null_mut::<JsonValue>(),
            __begin_: std::ptr::null_mut::<JsonValue>(),
            __size_: 0,
            __cap_: 0,
        }
    }
}

impl __split_buffer_size_layout_a836 {
    #[inline]
    pub unsafe fn new(__alloc: allocator_KnownKey) -> Self {
        Self {
            __front_cap_: std::ptr::null_mut::<KnownKey>(),
            __begin_: std::ptr::null_mut::<KnownKey>(),
            __size_: 0,
            __cap_: 0,
        }
    }
}

impl __split_buffer_size_layout_f287 {
    #[inline]
    pub unsafe fn new(__alloc: allocator_Mutator_ptr) -> Self {
        Self {
            __front_cap_: std::ptr::null_mut::<*mut Mutator>(),
            __begin_: std::ptr::null_mut::<*mut Mutator>(),
            __size_: 0,
            __cap_: 0,
        }
    }
}

impl __split_buffer_size_layout_dd37 {
    #[inline]
    pub unsafe fn new(__alloc: allocator_OptionsBag) -> Self {
        Self {
            __front_cap_: std::ptr::null_mut::<OptionsBag>(),
            __begin_: std::ptr::null_mut::<OptionsBag>(),
            __size_: 0,
            __cap_: 0,
        }
    }
}

impl __split_buffer_size_layout_d69d {
    #[inline]
    pub unsafe fn new(__alloc: allocator_PrivateName) -> Self {
        Self {
            __front_cap_: std::ptr::null_mut::<PrivateName>(),
            __begin_: std::ptr::null_mut::<PrivateName>(),
            __size_: 0,
            __cap_: 0,
        }
    }
}

impl __split_buffer_size_layout_f472 {
    #[inline]
    pub unsafe fn new(__alloc: allocator_Reducer_ptr) -> Self {
        Self {
            __front_cap_: std::ptr::null_mut::<*mut Reducer>(),
            __begin_: std::ptr::null_mut::<*mut Reducer>(),
            __size_: 0,
            __cap_: 0,
        }
    }
}

impl __split_buffer_size_layout_993c {
    #[inline]
    pub unsafe fn new(__alloc: allocator_Tunable_ptr) -> Self {
        Self {
            __front_cap_: std::ptr::null_mut::<*mut Tunable>(),
            __begin_: std::ptr::null_mut::<*mut Tunable>(),
            __size_: 0,
            __cap_: 0,
        }
    }
}

impl __split_buffer_size_layout_87be {
    #[inline]
    pub unsafe fn new(__alloc: allocator_Variable) -> Self {
        Self {
            __front_cap_: std::ptr::null_mut::<Variable>(),
            __begin_: std::ptr::null_mut::<Variable>(),
            __size_: 0,
            __cap_: 0,
        }
    }
}

impl __split_buffer_size_layout_66af {
    #[inline]
    pub unsafe fn new(__alloc: allocator_WasmSignature) -> Self {
        Self {
            __front_cap_: std::ptr::null_mut::<WasmSignature>(),
            __begin_: std::ptr::null_mut::<WasmSignature>(),
            __size_: 0,
            __cap_: 0,
        }
    }
}

impl __split_buffer_size_layout_ae06 {
    #[inline]
    pub unsafe fn new(__alloc: allocator_WasmType) -> Self {
        Self {
            __front_cap_: std::ptr::null_mut::<WasmType>(),
            __begin_: std::ptr::null_mut::<WasmType>(),
            __size_: 0,
            __cap_: 0,
        }
    }
}

impl __split_buffer_size_layout_8a17 {
    #[inline]
    pub unsafe fn new(__alloc: allocator_Destructor) -> Self {
        Self {
            __front_cap_: std::ptr::null_mut::<Arena_Destructor>(),
            __begin_: std::ptr::null_mut::<Arena_Destructor>(),
            __size_: 0,
            __cap_: 0,
        }
    }
}

impl __split_buffer_size_layout_c989 {
    #[inline]
    pub unsafe fn new(__alloc: allocator_Segment) -> Self {
        Self {
            __front_cap_: std::ptr::null_mut::<Arena_Segment>(),
            __begin_: std::ptr::null_mut::<Arena_Segment>(),
            __size_: 0,
            __cap_: 0,
        }
    }
}

impl __split_buffer_size_layout_ad73 {
    #[inline]
    pub unsafe fn new(__alloc: allocator_Binding_ptr) -> Self {
        Self {
            __front_cap_: std::ptr::null_mut::<*mut Binding>(),
            __begin_: std::ptr::null_mut::<*mut Binding>(),
            __size_: 0,
            __cap_: 0,
        }
    }
}

impl __split_buffer_size_layout_5f25 {
    #[inline]
    pub unsafe fn new(__alloc: allocator_Expression_ptr) -> Self {
        Self {
            __front_cap_: std::ptr::null_mut::<*mut Expression>(),
            __begin_: std::ptr::null_mut::<*mut Expression>(),
            __size_: 0,
            __cap_: 0,
        }
    }
}

impl __split_buffer_size_layout_d97b {
    #[inline]
    pub unsafe fn new(__alloc: allocator_Identifier_ptr) -> Self {
        Self {
            __front_cap_: std::ptr::null_mut::<*mut Identifier>(),
            __begin_: std::ptr::null_mut::<*mut Identifier>(),
            __size_: 0,
            __cap_: 0,
        }
    }
}

impl __split_buffer_size_layout_bb28 {
    #[inline]
    pub unsafe fn new(__alloc: allocator_Node_ptr) -> Self {
        Self {
            __front_cap_: std::ptr::null_mut::<*mut Node>(),
            __begin_: std::ptr::null_mut::<*mut Node>(),
            __size_: 0,
            __cap_: 0,
        }
    }
}

impl __split_buffer_size_layout_82e6 {
    #[inline]
    pub unsafe fn new(__alloc: allocator_NodeSpan) -> Self {
        Self {
            __front_cap_: std::ptr::null_mut::<NodeSpan>(),
            __begin_: std::ptr::null_mut::<NodeSpan>(),
            __size_: 0,
            __cap_: 0,
        }
    }
}

impl __split_buffer_size_layout_0d99 {
    #[inline]
    pub unsafe fn new(__alloc: allocator_FunctionState) -> Self {
        Self {
            __front_cap_: std::ptr::null_mut::<Parser_FunctionState>(),
            __begin_: std::ptr::null_mut::<Parser_FunctionState>(),
            __size_: 0,
            __cap_: 0,
        }
    }
}

impl __split_buffer_size_layout_4457 {
    #[inline]
    pub unsafe fn new(__alloc: allocator_Scope_ptr) -> Self {
        Self {
            __front_cap_: std::ptr::null_mut::<*mut Scope>(),
            __begin_: std::ptr::null_mut::<*mut Scope>(),
            __size_: 0,
            __cap_: 0,
        }
    }
}

impl __split_buffer_size_layout_4b4a {
    #[inline]
    pub unsafe fn new(__alloc: allocator_AnnexBFunction) -> Self {
        Self {
            __front_cap_: std::ptr::null_mut::<ScopeBuilder_AnnexBFunction>(),
            __begin_: std::ptr::null_mut::<ScopeBuilder_AnnexBFunction>(),
            __size_: 0,
            __cap_: 0,
        }
    }
}

impl __split_buffer_size_layout_8968 {
    #[inline]
    pub unsafe fn new(__alloc: allocator_PendingReference) -> Self {
        Self {
            __front_cap_: std::ptr::null_mut::<ScopeBuilder_PendingReference>(),
            __begin_: std::ptr::null_mut::<ScopeBuilder_PendingReference>(),
            __size_: 0,
            __cap_: 0,
        }
    }
}

impl __split_buffer_size_layout_7e84 {
    #[inline]
    pub unsafe fn new(__alloc: allocator_Statement_ptr) -> Self {
        Self {
            __front_cap_: std::ptr::null_mut::<*mut Statement>(),
            __begin_: std::ptr::null_mut::<*mut Statement>(),
            __size_: 0,
            __cap_: 0,
        }
    }
}

impl __split_buffer_size_layout_cb09 {
    #[inline]
    pub unsafe fn new(__alloc: allocator_SwitchCase_ptr) -> Self {
        Self {
            __front_cap_: std::ptr::null_mut::<*mut SwitchCase>(),
            __begin_: std::ptr::null_mut::<*mut SwitchCase>(),
            __size_: 0,
            __cap_: 0,
        }
    }
}

impl __split_buffer_size_layout_ebe3 {
    #[inline]
    pub unsafe fn new(__alloc: allocator_TemplateElement_ptr) -> Self {
        Self {
            __front_cap_: std::ptr::null_mut::<*mut TemplateElement>(),
            __begin_: std::ptr::null_mut::<*mut TemplateElement>(),
            __size_: 0,
            __cap_: 0,
        }
    }
}

impl __split_buffer_size_layout_cfdf {
    #[inline]
    pub unsafe fn new(__alloc: allocator_VariableDeclarator_ptr) -> Self {
        Self {
            __front_cap_: std::ptr::null_mut::<*mut VariableDeclarator>(),
            __begin_: std::ptr::null_mut::<*mut VariableDeclarator>(),
            __size_: 0,
            __cap_: 0,
        }
    }
}

impl __split_buffer_size_layout_331a {
    #[inline]
    pub unsafe fn new(__alloc: allocator_ab0e) -> Self {
        Self {
            __front_cap_: std::ptr::null_mut::<pair_d135>(),
            __begin_: std::ptr::null_mut::<pair_d135>(),
            __size_: 0,
            __cap_: 0,
        }
    }
}

impl __split_buffer_size_layout_7087 {
    #[inline]
    pub unsafe fn new(__alloc: allocator_pair_Slot_Statement_ptr) -> Self {
        Self {
            __front_cap_: std::ptr::null_mut::<pair_Slot_Statement_ptr>(),
            __begin_: std::ptr::null_mut::<pair_Slot_Statement_ptr>(),
            __size_: 0,
            __cap_: 0,
        }
    }
}

impl __split_buffer_size_layout_b612 {
    #[inline]
    pub unsafe fn new(__alloc: allocator_pair_string_JsonValue) -> Self {
        Self {
            __front_cap_: std::ptr::null_mut::<pair_string_JsonValue>(),
            __begin_: std::ptr::null_mut::<pair_string_JsonValue>(),
            __size_: 0,
            __cap_: 0,
        }
    }
}

impl __split_buffer_size_layout_982e {
    #[inline]
    pub unsafe fn new(__alloc: allocator_pair_string_view_bool) -> Self {
        Self {
            __front_cap_: std::ptr::null_mut::<pair_string_view_bool>(),
            __begin_: std::ptr::null_mut::<pair_string_view_bool>(),
            __size_: 0,
            __cap_: 0,
        }
    }
}

impl __split_buffer_size_layout_5696 {
    #[inline]
    pub unsafe fn new(__alloc: allocator_pair_string_view_i32) -> Self {
        Self {
            __front_cap_: std::ptr::null_mut::<pair_string_view_i32>(),
            __begin_: std::ptr::null_mut::<pair_string_view_i32>(),
            __size_: 0,
            __cap_: 0,
        }
    }
}

impl __split_buffer_size_layout_7290 {
    #[inline]
    pub unsafe fn new(__alloc: allocator_pair_string_view_Expression_ptr) -> Self {
        Self {
            __front_cap_: std::ptr::null_mut::<pair_string_view_Expression_ptr>(),
            __begin_: std::ptr::null_mut::<pair_string_view_Expression_ptr>(),
            __size_: 0,
            __cap_: 0,
        }
    }
}

impl __split_buffer_size_layout_0165 {
    #[inline]
    pub unsafe fn new(__alloc: allocator_pair_u32_f64) -> Self {
        Self {
            __front_cap_: std::ptr::null_mut::<pair_u32_f64>(),
            __begin_: std::ptr::null_mut::<pair_u32_f64>(),
            __size_: 0,
            __cap_: 0,
        }
    }
}

impl __split_buffer_size_layout_8845 {
    #[inline]
    pub unsafe fn new(__alloc: allocator_ProgramPtr) -> Self {
        Self {
            __front_cap_: std::ptr::null_mut::<ProgramPtr>(),
            __begin_: std::ptr::null_mut::<ProgramPtr>(),
            __size_: 0,
            __cap_: 0,
        }
    }
}

impl __split_buffer_size_layout_b7b8 {
    #[inline]
    pub unsafe fn new(__alloc: allocator_thread) -> Self {
        Self {
            __front_cap_: std::ptr::null_mut::<thread>(),
            __begin_: std::ptr::null_mut::<thread>(),
            __size_: 0,
            __cap_: 0,
        }
    }
}

impl __split_buffer_size_layout_29ac {
    #[inline]
    pub unsafe fn new(__alloc: allocator_unique_ptr_Generator) -> Self {
        Self {
            __front_cap_: std::ptr::null_mut::<unique_ptr_Generator>(),
            __begin_: std::ptr::null_mut::<unique_ptr_Generator>(),
            __size_: 0,
            __cap_: 0,
        }
    }
}

impl __split_buffer_size_layout_e771 {
    #[inline]
    pub unsafe fn new(__alloc: allocator_unique_ptr_Mutator) -> Self {
        Self {
            __front_cap_: std::ptr::null_mut::<unique_ptr_Mutator>(),
            __begin_: std::ptr::null_mut::<unique_ptr_Mutator>(),
            __size_: 0,
            __cap_: 0,
        }
    }
}

impl __split_buffer_size_layout_2a23 {
    #[inline]
    pub unsafe fn new(__alloc: allocator_unique_ptr_Reducer) -> Self {
        Self {
            __front_cap_: std::ptr::null_mut::<unique_ptr_Reducer>(),
            __begin_: std::ptr::null_mut::<unique_ptr_Reducer>(),
            __size_: 0,
            __cap_: 0,
        }
    }
}

impl __split_buffer_size_layout_c8be {
    #[inline]
    pub unsafe fn new(__alloc: allocator_unique_ptr_Worker) -> Self {
        Self {
            __front_cap_: std::ptr::null_mut::<unique_ptr_Worker>(),
            __begin_: std::ptr::null_mut::<unique_ptr_Worker>(),
            __size_: 0,
            __cap_: 0,
        }
    }
}

impl __split_buffer_size_layout_7b72 {
    #[inline]
    pub unsafe fn new(__alloc: allocator_vector_Expression_ptr) -> Self {
        Self {
            __front_cap_: std::ptr::null_mut::<vector_Expression_ptr>(),
            __begin_: std::ptr::null_mut::<vector_Expression_ptr>(),
            __size_: 0,
            __cap_: 0,
        }
    }
}

impl __split_buffer_size_layout_114d {
    #[inline]
    pub unsafe fn new(__alloc: allocator_vector_Statement_ptr_ptr) -> Self {
        Self {
            __front_cap_: std::ptr::null_mut::<*mut vector_Statement_ptr>(),
            __begin_: std::ptr::null_mut::<*mut vector_Statement_ptr>(),
            __size_: 0,
            __cap_: 0,
        }
    }
}

impl __split_buffer_size_layout_5900 {
    #[inline]
    pub unsafe fn new(__alloc: allocator_vector_Statement_ptr) -> Self {
        Self {
            __front_cap_: std::ptr::null_mut::<vector_Statement_ptr>(),
            __begin_: std::ptr::null_mut::<vector_Statement_ptr>(),
            __size_: 0,
            __cap_: 0,
        }
    }
}

impl __split_buffer_size_layout_41bc {
    #[inline]
    pub unsafe fn new(__alloc: allocator_vector_usize) -> Self {
        Self {
            __front_cap_: std::ptr::null_mut::<vector_usize>(),
            __begin_: std::ptr::null_mut::<vector_usize>(),
            __size_: 0,
            __cap_: 0,
        }
    }
}

impl __split_buffer_size_layout_0531 {
    #[inline]
    pub unsafe fn __front_cap(this: *mut Self) -> *mut GenReturnOverride_Accessor { (*this).__front_cap_ }
}

impl __split_buffer_size_layout_d14b {
    #[inline]
    pub unsafe fn __front_cap(this: *mut Self) -> *mut CodeGen_BooleanMethodCall_Candidate { (*this).__front_cap_ }
}

impl __split_buffer_size_layout_88dc {
    #[inline]
    pub unsafe fn __front_cap(this: *mut Self) -> *mut GenReturnOverride_Receiver { (*this).__front_cap_ }
}

impl __split_buffer_size_layout_cc84 {
    #[inline]
    pub unsafe fn __front_cap(this: *mut Self) -> *mut *const ViewInfo { (*this).__front_cap_ }
}

impl __split_buffer_size_layout_010d {
    #[inline]
    pub unsafe fn __front_cap(this: *mut Self) -> *mut *const BuiltinGlobal { (*this).__front_cap_ }
}

impl __split_buffer_size_layout_9627 {
    #[inline]
    pub unsafe fn __front_cap(this: *mut Self) -> *mut *const Component { (*this).__front_cap_ }
}

impl __split_buffer_size_layout_9da5 {
    #[inline]
    pub unsafe fn __front_cap(this: *mut Self) -> *mut *const KnownKey { (*this).__front_cap_ }
}

impl __split_buffer_size_layout_1db3 {
    #[inline]
    pub unsafe fn __front_cap(this: *mut Self) -> *mut *const PrivateName { (*this).__front_cap_ }
}

impl __split_buffer_size_layout_285a {
    #[inline]
    pub unsafe fn __front_cap(this: *mut Self) -> *mut *const Program { (*this).__front_cap_ }
}

impl __split_buffer_size_layout_66ed {
    #[inline]
    pub unsafe fn __front_cap(this: *mut Self) -> *mut *const Variable { (*this).__front_cap_ }
}

impl __split_buffer_size_layout_5c62 {
    #[inline]
    pub unsafe fn __front_cap(this: *mut Self) -> *mut ExpressionSimplifier_Slot { (*this).__front_cap_ }
}

impl __split_buffer_size_layout_54be {
    #[inline]
    pub unsafe fn __front_cap(this: *mut Self) -> *mut Hit { (*this).__front_cap_ }
}

impl __split_buffer_size_layout_9cc0 {
    #[inline]
    pub unsafe fn __front_cap(this: *mut Self) -> *mut HostObject { (*this).__front_cap_ }
}

impl __split_buffer_size_layout_d8f2 {
    #[inline]
    pub unsafe fn __front_cap(this: *mut Self) -> *mut Param { (*this).__front_cap_ }
}

impl __split_buffer_size_layout_916b {
    #[inline]
    pub unsafe fn __front_cap(this: *mut Self) -> *mut RarityState_Entry { (*this).__front_cap_ }
}

impl __split_buffer_size_layout_adc0 {
    #[inline]
    pub unsafe fn __front_cap(this: *mut Self) -> *mut Rule { (*this).__front_cap_ }
}

impl __split_buffer_size_layout_a088 {
    #[inline]
    pub unsafe fn __front_cap(this: *mut Self) -> *mut ViewInfo { (*this).__front_cap_ }
}

impl __split_buffer_size_layout_c23a {
    #[inline]
    pub unsafe fn __front_cap(this: *mut Self) -> *mut WasmBuilder_Global { (*this).__front_cap_ }
}

impl __split_buffer_size_layout_74ff {
    #[inline]
    pub unsafe fn __front_cap(this: *mut Self) -> *mut Builder_MemberSlot { (*this).__front_cap_ }
}

impl __split_buffer_size_layout_2d31 {
    #[inline]
    pub unsafe fn __front_cap(this: *mut Self) -> *mut Builder_Slot { (*this).__front_cap_ }
}

impl __split_buffer_size_layout_ece6 {
    #[inline]
    pub unsafe fn __front_cap(this: *mut Self) -> *mut BuiltinFunction { (*this).__front_cap_ }
}

impl __split_buffer_size_layout_ac33 {
    #[inline]
    pub unsafe fn __front_cap(this: *mut Self) -> *mut BuiltinGlobal { (*this).__front_cap_ }
}

impl __split_buffer_size_layout_7f9a {
    #[inline]
    pub unsafe fn __front_cap(this: *mut Self) -> *mut BuiltinType { (*this).__front_cap_ }
}

impl __split_buffer_size_layout_8342 {
    #[inline]
    pub unsafe fn __front_cap(this: *mut Self) -> *mut CaptureTrigger { (*this).__front_cap_ }
}

impl __split_buffer_size_layout_e214 {
    #[inline]
    pub unsafe fn __front_cap(this: *mut Self) -> *mut ClassMemberPlan_Member { (*this).__front_cap_ }
}

impl __split_buffer_size_layout_8802 {
    #[inline]
    pub unsafe fn __front_cap(this: *mut Self) -> *mut CoverageMap_Region { (*this).__front_cap_ }
}

impl __split_buffer_size_layout_14d6 {
    #[inline]
    pub unsafe fn __front_cap(this: *mut Self) -> *mut CoverageMap_WatchRun { (*this).__front_cap_ }
}

impl __split_buffer_size_layout_5f45 {
    #[inline]
    pub unsafe fn __front_cap(this: *mut Self) -> *mut DiscoveredApi { (*this).__front_cap_ }
}

impl __split_buffer_size_layout_eda0 {
    #[inline]
    pub unsafe fn __front_cap(this: *mut Self) -> *mut DiscoveredMember { (*this).__front_cap_ }
}

impl __split_buffer_size_layout_fee3 {
    #[inline]
    pub unsafe fn __front_cap(this: *mut Self) -> *mut EnumList { (*this).__front_cap_ }
}

impl __split_buffer_size_layout_4d7e {
    #[inline]
    pub unsafe fn __front_cap(this: *mut Self) -> *mut Environment_DiscoveredSignatureEntry { (*this).__front_cap_ }
}

impl __split_buffer_size_layout_6685 {
    #[inline]
    pub unsafe fn __front_cap(this: *mut Self) -> *mut ExploreArg { (*this).__front_cap_ }
}

impl __split_buffer_size_layout_42d0 {
    #[inline]
    pub unsafe fn __front_cap(this: *mut Self) -> *mut ExploreProbe { (*this).__front_cap_ }
}

impl __split_buffer_size_layout_750e {
    #[inline]
    pub unsafe fn __front_cap(this: *mut Self) -> *mut Fuzzer_TargetFlagEntry { (*this).__front_cap_ }
}

impl __split_buffer_size_layout_4347 {
    #[inline]
    pub unsafe fn __front_cap(this: *mut Self) -> *mut GenContext { (*this).__front_cap_ }
}

impl __split_buffer_size_layout_0377 {
    #[inline]
    pub unsafe fn __front_cap(this: *mut Self) -> *mut *mut Generator { (*this).__front_cap_ }
}

impl __split_buffer_size_layout_344a {
    #[inline]
    pub unsafe fn __front_cap(this: *mut Self) -> *mut JsType { (*this).__front_cap_ }
}

impl __split_buffer_size_layout_9c88 {
    #[inline]
    pub unsafe fn __front_cap(this: *mut Self) -> *mut JsonValue { (*this).__front_cap_ }
}

impl __split_buffer_size_layout_a836 {
    #[inline]
    pub unsafe fn __front_cap(this: *mut Self) -> *mut KnownKey { (*this).__front_cap_ }
}

impl __split_buffer_size_layout_f287 {
    #[inline]
    pub unsafe fn __front_cap(this: *mut Self) -> *mut *mut Mutator { (*this).__front_cap_ }
}

impl __split_buffer_size_layout_dd37 {
    #[inline]
    pub unsafe fn __front_cap(this: *mut Self) -> *mut OptionsBag { (*this).__front_cap_ }
}

impl __split_buffer_size_layout_d69d {
    #[inline]
    pub unsafe fn __front_cap(this: *mut Self) -> *mut PrivateName { (*this).__front_cap_ }
}

impl __split_buffer_size_layout_f472 {
    #[inline]
    pub unsafe fn __front_cap(this: *mut Self) -> *mut *mut Reducer { (*this).__front_cap_ }
}

impl __split_buffer_size_layout_993c {
    #[inline]
    pub unsafe fn __front_cap(this: *mut Self) -> *mut *mut Tunable { (*this).__front_cap_ }
}

impl __split_buffer_size_layout_87be {
    #[inline]
    pub unsafe fn __front_cap(this: *mut Self) -> *mut Variable { (*this).__front_cap_ }
}

impl __split_buffer_size_layout_66af {
    #[inline]
    pub unsafe fn __front_cap(this: *mut Self) -> *mut WasmSignature { (*this).__front_cap_ }
}

impl __split_buffer_size_layout_ae06 {
    #[inline]
    pub unsafe fn __front_cap(this: *mut Self) -> *mut WasmType { (*this).__front_cap_ }
}

impl __split_buffer_size_layout_8a17 {
    #[inline]
    pub unsafe fn __front_cap(this: *mut Self) -> *mut Arena_Destructor { (*this).__front_cap_ }
}

impl __split_buffer_size_layout_c989 {
    #[inline]
    pub unsafe fn __front_cap(this: *mut Self) -> *mut Arena_Segment { (*this).__front_cap_ }
}

impl __split_buffer_size_layout_ad73 {
    #[inline]
    pub unsafe fn __front_cap(this: *mut Self) -> *mut *mut Binding { (*this).__front_cap_ }
}

impl __split_buffer_size_layout_5f25 {
    #[inline]
    pub unsafe fn __front_cap(this: *mut Self) -> *mut *mut Expression { (*this).__front_cap_ }
}

impl __split_buffer_size_layout_d97b {
    #[inline]
    pub unsafe fn __front_cap(this: *mut Self) -> *mut *mut Identifier { (*this).__front_cap_ }
}

impl __split_buffer_size_layout_bb28 {
    #[inline]
    pub unsafe fn __front_cap(this: *mut Self) -> *mut *mut Node { (*this).__front_cap_ }
}

impl __split_buffer_size_layout_82e6 {
    #[inline]
    pub unsafe fn __front_cap(this: *mut Self) -> *mut NodeSpan { (*this).__front_cap_ }
}

impl __split_buffer_size_layout_0d99 {
    #[inline]
    pub unsafe fn __front_cap(this: *mut Self) -> *mut Parser_FunctionState { (*this).__front_cap_ }
}

impl __split_buffer_size_layout_4457 {
    #[inline]
    pub unsafe fn __front_cap(this: *mut Self) -> *mut *mut Scope { (*this).__front_cap_ }
}

impl __split_buffer_size_layout_4b4a {
    #[inline]
    pub unsafe fn __front_cap(this: *mut Self) -> *mut ScopeBuilder_AnnexBFunction { (*this).__front_cap_ }
}

impl __split_buffer_size_layout_8968 {
    #[inline]
    pub unsafe fn __front_cap(this: *mut Self) -> *mut ScopeBuilder_PendingReference { (*this).__front_cap_ }
}

impl __split_buffer_size_layout_7e84 {
    #[inline]
    pub unsafe fn __front_cap(this: *mut Self) -> *mut *mut Statement { (*this).__front_cap_ }
}

impl __split_buffer_size_layout_cb09 {
    #[inline]
    pub unsafe fn __front_cap(this: *mut Self) -> *mut *mut SwitchCase { (*this).__front_cap_ }
}

impl __split_buffer_size_layout_ebe3 {
    #[inline]
    pub unsafe fn __front_cap(this: *mut Self) -> *mut *mut TemplateElement { (*this).__front_cap_ }
}

impl __split_buffer_size_layout_cfdf {
    #[inline]
    pub unsafe fn __front_cap(this: *mut Self) -> *mut *mut VariableDeclarator { (*this).__front_cap_ }
}

impl __split_buffer_size_layout_331a {
    #[inline]
    pub unsafe fn __front_cap(this: *mut Self) -> *mut pair_d135 { (*this).__front_cap_ }
}

impl __split_buffer_size_layout_7087 {
    #[inline]
    pub unsafe fn __front_cap(this: *mut Self) -> *mut pair_Slot_Statement_ptr { (*this).__front_cap_ }
}

impl __split_buffer_size_layout_b612 {
    #[inline]
    pub unsafe fn __front_cap(this: *mut Self) -> *mut pair_string_JsonValue { (*this).__front_cap_ }
}

impl __split_buffer_size_layout_982e {
    #[inline]
    pub unsafe fn __front_cap(this: *mut Self) -> *mut pair_string_view_bool { (*this).__front_cap_ }
}

impl __split_buffer_size_layout_5696 {
    #[inline]
    pub unsafe fn __front_cap(this: *mut Self) -> *mut pair_string_view_i32 { (*this).__front_cap_ }
}

impl __split_buffer_size_layout_7290 {
    #[inline]
    pub unsafe fn __front_cap(this: *mut Self) -> *mut pair_string_view_Expression_ptr { (*this).__front_cap_ }
}

impl __split_buffer_size_layout_0165 {
    #[inline]
    pub unsafe fn __front_cap(this: *mut Self) -> *mut pair_u32_f64 { (*this).__front_cap_ }
}

impl __split_buffer_size_layout_8845 {
    #[inline]
    pub unsafe fn __front_cap(this: *mut Self) -> *mut ProgramPtr { (*this).__front_cap_ }
}

impl __split_buffer_size_layout_b7b8 {
    #[inline]
    pub unsafe fn __front_cap(this: *mut Self) -> *mut thread { (*this).__front_cap_ }
}

impl __split_buffer_size_layout_29ac {
    #[inline]
    pub unsafe fn __front_cap(this: *mut Self) -> *mut unique_ptr_Generator { (*this).__front_cap_ }
}

impl __split_buffer_size_layout_e771 {
    #[inline]
    pub unsafe fn __front_cap(this: *mut Self) -> *mut unique_ptr_Mutator { (*this).__front_cap_ }
}

impl __split_buffer_size_layout_2a23 {
    #[inline]
    pub unsafe fn __front_cap(this: *mut Self) -> *mut unique_ptr_Reducer { (*this).__front_cap_ }
}

impl __split_buffer_size_layout_c8be {
    #[inline]
    pub unsafe fn __front_cap(this: *mut Self) -> *mut unique_ptr_Worker { (*this).__front_cap_ }
}

impl __split_buffer_size_layout_7b72 {
    #[inline]
    pub unsafe fn __front_cap(this: *mut Self) -> *mut vector_Expression_ptr { (*this).__front_cap_ }
}

impl __split_buffer_size_layout_114d {
    #[inline]
    pub unsafe fn __front_cap(this: *mut Self) -> *mut *mut vector_Statement_ptr { (*this).__front_cap_ }
}

impl __split_buffer_size_layout_5900 {
    #[inline]
    pub unsafe fn __front_cap(this: *mut Self) -> *mut vector_Statement_ptr { (*this).__front_cap_ }
}

impl __split_buffer_size_layout_41bc {
    #[inline]
    pub unsafe fn __front_cap(this: *mut Self) -> *mut vector_usize { (*this).__front_cap_ }
}

impl __split_buffer_size_layout_0531 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut GenReturnOverride_Accessor { (*this).__begin_ }
}

impl __split_buffer_size_layout_d14b {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut CodeGen_BooleanMethodCall_Candidate { (*this).__begin_ }
}

impl __split_buffer_size_layout_88dc {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut GenReturnOverride_Receiver { (*this).__begin_ }
}

impl __split_buffer_size_layout_cc84 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut *const ViewInfo { (*this).__begin_ }
}

impl __split_buffer_size_layout_010d {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut *const BuiltinGlobal { (*this).__begin_ }
}

impl __split_buffer_size_layout_9627 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut *const Component { (*this).__begin_ }
}

impl __split_buffer_size_layout_9da5 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut *const KnownKey { (*this).__begin_ }
}

impl __split_buffer_size_layout_1db3 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut *const PrivateName { (*this).__begin_ }
}

impl __split_buffer_size_layout_285a {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut *const Program { (*this).__begin_ }
}

impl __split_buffer_size_layout_66ed {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut *const Variable { (*this).__begin_ }
}

impl __split_buffer_size_layout_5c62 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut ExpressionSimplifier_Slot { (*this).__begin_ }
}

impl __split_buffer_size_layout_54be {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut Hit { (*this).__begin_ }
}

impl __split_buffer_size_layout_9cc0 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut HostObject { (*this).__begin_ }
}

impl __split_buffer_size_layout_d8f2 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut Param { (*this).__begin_ }
}

impl __split_buffer_size_layout_916b {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut RarityState_Entry { (*this).__begin_ }
}

impl __split_buffer_size_layout_adc0 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut Rule { (*this).__begin_ }
}

impl __split_buffer_size_layout_a088 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut ViewInfo { (*this).__begin_ }
}

impl __split_buffer_size_layout_c23a {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut WasmBuilder_Global { (*this).__begin_ }
}

impl __split_buffer_size_layout_74ff {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut Builder_MemberSlot { (*this).__begin_ }
}

impl __split_buffer_size_layout_2d31 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut Builder_Slot { (*this).__begin_ }
}

impl __split_buffer_size_layout_ece6 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut BuiltinFunction { (*this).__begin_ }
}

impl __split_buffer_size_layout_ac33 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut BuiltinGlobal { (*this).__begin_ }
}

impl __split_buffer_size_layout_7f9a {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut BuiltinType { (*this).__begin_ }
}

impl __split_buffer_size_layout_8342 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut CaptureTrigger { (*this).__begin_ }
}

impl __split_buffer_size_layout_e214 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut ClassMemberPlan_Member { (*this).__begin_ }
}

impl __split_buffer_size_layout_8802 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut CoverageMap_Region { (*this).__begin_ }
}

impl __split_buffer_size_layout_14d6 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut CoverageMap_WatchRun { (*this).__begin_ }
}

impl __split_buffer_size_layout_5f45 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut DiscoveredApi { (*this).__begin_ }
}

impl __split_buffer_size_layout_eda0 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut DiscoveredMember { (*this).__begin_ }
}

impl __split_buffer_size_layout_fee3 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut EnumList { (*this).__begin_ }
}

impl __split_buffer_size_layout_4d7e {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut Environment_DiscoveredSignatureEntry { (*this).__begin_ }
}

impl __split_buffer_size_layout_6685 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut ExploreArg { (*this).__begin_ }
}

impl __split_buffer_size_layout_42d0 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut ExploreProbe { (*this).__begin_ }
}

impl __split_buffer_size_layout_750e {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut Fuzzer_TargetFlagEntry { (*this).__begin_ }
}

impl __split_buffer_size_layout_4347 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut GenContext { (*this).__begin_ }
}

impl __split_buffer_size_layout_0377 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut *mut Generator { (*this).__begin_ }
}

impl __split_buffer_size_layout_344a {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut JsType { (*this).__begin_ }
}

impl __split_buffer_size_layout_9c88 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut JsonValue { (*this).__begin_ }
}

impl __split_buffer_size_layout_a836 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut KnownKey { (*this).__begin_ }
}

impl __split_buffer_size_layout_f287 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut *mut Mutator { (*this).__begin_ }
}

impl __split_buffer_size_layout_dd37 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut OptionsBag { (*this).__begin_ }
}

impl __split_buffer_size_layout_d69d {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut PrivateName { (*this).__begin_ }
}

impl __split_buffer_size_layout_f472 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut *mut Reducer { (*this).__begin_ }
}

impl __split_buffer_size_layout_993c {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut *mut Tunable { (*this).__begin_ }
}

impl __split_buffer_size_layout_87be {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut Variable { (*this).__begin_ }
}

impl __split_buffer_size_layout_66af {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut WasmSignature { (*this).__begin_ }
}

impl __split_buffer_size_layout_ae06 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut WasmType { (*this).__begin_ }
}

impl __split_buffer_size_layout_8a17 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut Arena_Destructor { (*this).__begin_ }
}

impl __split_buffer_size_layout_c989 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut Arena_Segment { (*this).__begin_ }
}

impl __split_buffer_size_layout_ad73 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut *mut Binding { (*this).__begin_ }
}

impl __split_buffer_size_layout_5f25 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut *mut Expression { (*this).__begin_ }
}

impl __split_buffer_size_layout_d97b {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut *mut Identifier { (*this).__begin_ }
}

impl __split_buffer_size_layout_bb28 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut *mut Node { (*this).__begin_ }
}

impl __split_buffer_size_layout_82e6 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut NodeSpan { (*this).__begin_ }
}

impl __split_buffer_size_layout_0d99 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut Parser_FunctionState { (*this).__begin_ }
}

impl __split_buffer_size_layout_4457 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut *mut Scope { (*this).__begin_ }
}

impl __split_buffer_size_layout_4b4a {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut ScopeBuilder_AnnexBFunction { (*this).__begin_ }
}

impl __split_buffer_size_layout_8968 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut ScopeBuilder_PendingReference { (*this).__begin_ }
}

impl __split_buffer_size_layout_7e84 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut *mut Statement { (*this).__begin_ }
}

impl __split_buffer_size_layout_cb09 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut *mut SwitchCase { (*this).__begin_ }
}

impl __split_buffer_size_layout_ebe3 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut *mut TemplateElement { (*this).__begin_ }
}

impl __split_buffer_size_layout_cfdf {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut *mut VariableDeclarator { (*this).__begin_ }
}

impl __split_buffer_size_layout_331a {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut pair_d135 { (*this).__begin_ }
}

impl __split_buffer_size_layout_7087 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut pair_Slot_Statement_ptr { (*this).__begin_ }
}

impl __split_buffer_size_layout_b612 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut pair_string_JsonValue { (*this).__begin_ }
}

impl __split_buffer_size_layout_982e {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut pair_string_view_bool { (*this).__begin_ }
}

impl __split_buffer_size_layout_5696 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut pair_string_view_i32 { (*this).__begin_ }
}

impl __split_buffer_size_layout_7290 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut pair_string_view_Expression_ptr { (*this).__begin_ }
}

impl __split_buffer_size_layout_0165 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut pair_u32_f64 { (*this).__begin_ }
}

impl __split_buffer_size_layout_8845 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut ProgramPtr { (*this).__begin_ }
}

impl __split_buffer_size_layout_b7b8 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut thread { (*this).__begin_ }
}

impl __split_buffer_size_layout_29ac {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut unique_ptr_Generator { (*this).__begin_ }
}

impl __split_buffer_size_layout_e771 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut unique_ptr_Mutator { (*this).__begin_ }
}

impl __split_buffer_size_layout_2a23 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut unique_ptr_Reducer { (*this).__begin_ }
}

impl __split_buffer_size_layout_c8be {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut unique_ptr_Worker { (*this).__begin_ }
}

impl __split_buffer_size_layout_7b72 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut vector_Expression_ptr { (*this).__begin_ }
}

impl __split_buffer_size_layout_114d {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut *mut vector_Statement_ptr { (*this).__begin_ }
}

impl __split_buffer_size_layout_5900 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut vector_Statement_ptr { (*this).__begin_ }
}

impl __split_buffer_size_layout_41bc {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut vector_usize { (*this).__begin_ }
}

impl __split_buffer_size_layout_9e88 {
    #[inline]
    pub unsafe fn __Cr_begin_a9c53(this: *mut Self) -> *mut usize { (*this).__begin_ }
}

impl __split_buffer_size_layout_0531 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut GenReturnOverride_Accessor { (*this).__begin_.add((*this).__size_) }
}

impl __split_buffer_size_layout_d14b {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut CodeGen_BooleanMethodCall_Candidate {
        (*this).__begin_.add((*this).__size_)
    }
}

impl __split_buffer_size_layout_88dc {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut GenReturnOverride_Receiver { (*this).__begin_.add((*this).__size_) }
}

impl __split_buffer_size_layout_cc84 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut *const ViewInfo { (*this).__begin_.add((*this).__size_) }
}

impl __split_buffer_size_layout_010d {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut *const BuiltinGlobal { (*this).__begin_.add((*this).__size_) }
}

impl __split_buffer_size_layout_9627 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut *const Component { (*this).__begin_.add((*this).__size_) }
}

impl __split_buffer_size_layout_9da5 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut *const KnownKey { (*this).__begin_.add((*this).__size_) }
}

impl __split_buffer_size_layout_1db3 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut *const PrivateName { (*this).__begin_.add((*this).__size_) }
}

impl __split_buffer_size_layout_285a {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut *const Program { (*this).__begin_.add((*this).__size_) }
}

impl __split_buffer_size_layout_66ed {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut *const Variable { (*this).__begin_.add((*this).__size_) }
}

impl __split_buffer_size_layout_5c62 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut ExpressionSimplifier_Slot { (*this).__begin_.add((*this).__size_) }
}

impl __split_buffer_size_layout_54be {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut Hit { (*this).__begin_.add((*this).__size_) }
}

impl __split_buffer_size_layout_9cc0 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut HostObject { (*this).__begin_.add((*this).__size_) }
}

impl __split_buffer_size_layout_d8f2 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut Param { (*this).__begin_.add((*this).__size_) }
}

impl __split_buffer_size_layout_916b {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut RarityState_Entry { (*this).__begin_.add((*this).__size_) }
}

impl __split_buffer_size_layout_adc0 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut Rule { (*this).__begin_.add((*this).__size_) }
}

impl __split_buffer_size_layout_a088 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut ViewInfo { (*this).__begin_.add((*this).__size_) }
}

impl __split_buffer_size_layout_c23a {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut WasmBuilder_Global { (*this).__begin_.add((*this).__size_) }
}

impl __split_buffer_size_layout_74ff {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut Builder_MemberSlot { (*this).__begin_.add((*this).__size_) }
}

impl __split_buffer_size_layout_2d31 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut Builder_Slot { (*this).__begin_.add((*this).__size_) }
}

impl __split_buffer_size_layout_ece6 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut BuiltinFunction { (*this).__begin_.add((*this).__size_) }
}

impl __split_buffer_size_layout_ac33 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut BuiltinGlobal { (*this).__begin_.add((*this).__size_) }
}

impl __split_buffer_size_layout_7f9a {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut BuiltinType { (*this).__begin_.add((*this).__size_) }
}

impl __split_buffer_size_layout_8342 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut CaptureTrigger { (*this).__begin_.add((*this).__size_) }
}

impl __split_buffer_size_layout_e214 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut ClassMemberPlan_Member { (*this).__begin_.add((*this).__size_) }
}

impl __split_buffer_size_layout_8802 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut CoverageMap_Region { (*this).__begin_.add((*this).__size_) }
}

impl __split_buffer_size_layout_14d6 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut CoverageMap_WatchRun { (*this).__begin_.add((*this).__size_) }
}

impl __split_buffer_size_layout_5f45 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut DiscoveredApi { (*this).__begin_.add((*this).__size_) }
}

impl __split_buffer_size_layout_eda0 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut DiscoveredMember { (*this).__begin_.add((*this).__size_) }
}

impl __split_buffer_size_layout_fee3 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut EnumList { (*this).__begin_.add((*this).__size_) }
}

impl __split_buffer_size_layout_4d7e {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut Environment_DiscoveredSignatureEntry {
        (*this).__begin_.add((*this).__size_)
    }
}

impl __split_buffer_size_layout_6685 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut ExploreArg { (*this).__begin_.add((*this).__size_) }
}

impl __split_buffer_size_layout_42d0 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut ExploreProbe { (*this).__begin_.add((*this).__size_) }
}

impl __split_buffer_size_layout_750e {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut Fuzzer_TargetFlagEntry { (*this).__begin_.add((*this).__size_) }
}

impl __split_buffer_size_layout_4347 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut GenContext { (*this).__begin_.add((*this).__size_) }
}

impl __split_buffer_size_layout_0377 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut *mut Generator { (*this).__begin_.add((*this).__size_) }
}

impl __split_buffer_size_layout_344a {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut JsType { (*this).__begin_.add((*this).__size_) }
}

impl __split_buffer_size_layout_9c88 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut JsonValue { (*this).__begin_.add((*this).__size_) }
}

impl __split_buffer_size_layout_a836 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut KnownKey { (*this).__begin_.add((*this).__size_) }
}

impl __split_buffer_size_layout_f287 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut *mut Mutator { (*this).__begin_.add((*this).__size_) }
}

impl __split_buffer_size_layout_dd37 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut OptionsBag { (*this).__begin_.add((*this).__size_) }
}

impl __split_buffer_size_layout_d69d {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut PrivateName { (*this).__begin_.add((*this).__size_) }
}

impl __split_buffer_size_layout_f472 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut *mut Reducer { (*this).__begin_.add((*this).__size_) }
}

impl __split_buffer_size_layout_993c {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut *mut Tunable { (*this).__begin_.add((*this).__size_) }
}

impl __split_buffer_size_layout_87be {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut Variable { (*this).__begin_.add((*this).__size_) }
}

impl __split_buffer_size_layout_66af {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut WasmSignature { (*this).__begin_.add((*this).__size_) }
}

impl __split_buffer_size_layout_ae06 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut WasmType { (*this).__begin_.add((*this).__size_) }
}

impl __split_buffer_size_layout_8a17 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut Arena_Destructor { (*this).__begin_.add((*this).__size_) }
}

impl __split_buffer_size_layout_c989 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut Arena_Segment { (*this).__begin_.add((*this).__size_) }
}

impl __split_buffer_size_layout_ad73 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut *mut Binding { (*this).__begin_.add((*this).__size_) }
}

impl __split_buffer_size_layout_5f25 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut *mut Expression { (*this).__begin_.add((*this).__size_) }
}

impl __split_buffer_size_layout_d97b {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut *mut Identifier { (*this).__begin_.add((*this).__size_) }
}

impl __split_buffer_size_layout_bb28 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut *mut Node { (*this).__begin_.add((*this).__size_) }
}

impl __split_buffer_size_layout_82e6 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut NodeSpan { (*this).__begin_.add((*this).__size_) }
}

impl __split_buffer_size_layout_0d99 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut Parser_FunctionState { (*this).__begin_.add((*this).__size_) }
}

impl __split_buffer_size_layout_4457 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut *mut Scope { (*this).__begin_.add((*this).__size_) }
}

impl __split_buffer_size_layout_4b4a {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut ScopeBuilder_AnnexBFunction { (*this).__begin_.add((*this).__size_) }
}

impl __split_buffer_size_layout_8968 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut ScopeBuilder_PendingReference { (*this).__begin_.add((*this).__size_) }
}

impl __split_buffer_size_layout_7e84 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut *mut Statement { (*this).__begin_.add((*this).__size_) }
}

impl __split_buffer_size_layout_cb09 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut *mut SwitchCase { (*this).__begin_.add((*this).__size_) }
}

impl __split_buffer_size_layout_ebe3 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut *mut TemplateElement { (*this).__begin_.add((*this).__size_) }
}

impl __split_buffer_size_layout_cfdf {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut *mut VariableDeclarator { (*this).__begin_.add((*this).__size_) }
}

impl __split_buffer_size_layout_331a {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut pair_d135 { (*this).__begin_.add((*this).__size_) }
}

impl __split_buffer_size_layout_7087 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut pair_Slot_Statement_ptr { (*this).__begin_.add((*this).__size_) }
}

impl __split_buffer_size_layout_b612 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut pair_string_JsonValue { (*this).__begin_.add((*this).__size_) }
}

impl __split_buffer_size_layout_982e {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut pair_string_view_bool { (*this).__begin_.add((*this).__size_) }
}

impl __split_buffer_size_layout_5696 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut pair_string_view_i32 { (*this).__begin_.add((*this).__size_) }
}

impl __split_buffer_size_layout_7290 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut pair_string_view_Expression_ptr { (*this).__begin_.add((*this).__size_) }
}

impl __split_buffer_size_layout_0165 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut pair_u32_f64 { (*this).__begin_.add((*this).__size_) }
}

impl __split_buffer_size_layout_8845 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut ProgramPtr { (*this).__begin_.add((*this).__size_) }
}

impl __split_buffer_size_layout_b7b8 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut thread { (*this).__begin_.add((*this).__size_) }
}

impl __split_buffer_size_layout_29ac {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut unique_ptr_Generator { (*this).__begin_.add((*this).__size_) }
}

impl __split_buffer_size_layout_e771 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut unique_ptr_Mutator { (*this).__begin_.add((*this).__size_) }
}

impl __split_buffer_size_layout_2a23 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut unique_ptr_Reducer { (*this).__begin_.add((*this).__size_) }
}

impl __split_buffer_size_layout_c8be {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut unique_ptr_Worker { (*this).__begin_.add((*this).__size_) }
}

impl __split_buffer_size_layout_7b72 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut vector_Expression_ptr { (*this).__begin_.add((*this).__size_) }
}

impl __split_buffer_size_layout_114d {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut *mut vector_Statement_ptr { (*this).__begin_.add((*this).__size_) }
}

impl __split_buffer_size_layout_5900 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut vector_Statement_ptr { (*this).__begin_.add((*this).__size_) }
}

impl __split_buffer_size_layout_41bc {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut vector_usize { (*this).__begin_.add((*this).__size_) }
}

impl __split_buffer_size_layout_0531 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize { (*this).__cap_ }
}

impl __split_buffer_size_layout_d14b {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize { (*this).__cap_ }
}

impl __split_buffer_size_layout_88dc {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize { (*this).__cap_ }
}

impl __split_buffer_size_layout_cc84 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize { (*this).__cap_ }
}

impl __split_buffer_size_layout_010d {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize { (*this).__cap_ }
}

impl __split_buffer_size_layout_9627 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize { (*this).__cap_ }
}

impl __split_buffer_size_layout_9da5 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize { (*this).__cap_ }
}

impl __split_buffer_size_layout_1db3 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize { (*this).__cap_ }
}

impl __split_buffer_size_layout_285a {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize { (*this).__cap_ }
}

impl __split_buffer_size_layout_66ed {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize { (*this).__cap_ }
}

impl __split_buffer_size_layout_5c62 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize { (*this).__cap_ }
}

impl __split_buffer_size_layout_54be {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize { (*this).__cap_ }
}

impl __split_buffer_size_layout_9cc0 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize { (*this).__cap_ }
}

impl __split_buffer_size_layout_d8f2 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize { (*this).__cap_ }
}

impl __split_buffer_size_layout_916b {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize { (*this).__cap_ }
}

impl __split_buffer_size_layout_adc0 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize { (*this).__cap_ }
}

impl __split_buffer_size_layout_a088 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize { (*this).__cap_ }
}

impl __split_buffer_size_layout_c23a {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize { (*this).__cap_ }
}

impl __split_buffer_size_layout_74ff {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize { (*this).__cap_ }
}

impl __split_buffer_size_layout_2d31 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize { (*this).__cap_ }
}

impl __split_buffer_size_layout_ece6 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize { (*this).__cap_ }
}

impl __split_buffer_size_layout_ac33 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize { (*this).__cap_ }
}

impl __split_buffer_size_layout_7f9a {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize { (*this).__cap_ }
}

impl __split_buffer_size_layout_8342 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize { (*this).__cap_ }
}

impl __split_buffer_size_layout_e214 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize { (*this).__cap_ }
}

impl __split_buffer_size_layout_8802 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize { (*this).__cap_ }
}

impl __split_buffer_size_layout_14d6 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize { (*this).__cap_ }
}

impl __split_buffer_size_layout_5f45 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize { (*this).__cap_ }
}

impl __split_buffer_size_layout_eda0 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize { (*this).__cap_ }
}

impl __split_buffer_size_layout_fee3 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize { (*this).__cap_ }
}

impl __split_buffer_size_layout_4d7e {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize { (*this).__cap_ }
}

impl __split_buffer_size_layout_6685 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize { (*this).__cap_ }
}

impl __split_buffer_size_layout_42d0 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize { (*this).__cap_ }
}

impl __split_buffer_size_layout_750e {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize { (*this).__cap_ }
}

impl __split_buffer_size_layout_4347 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize { (*this).__cap_ }
}

impl __split_buffer_size_layout_0377 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize { (*this).__cap_ }
}

impl __split_buffer_size_layout_344a {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize { (*this).__cap_ }
}

impl __split_buffer_size_layout_9c88 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize { (*this).__cap_ }
}

impl __split_buffer_size_layout_a836 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize { (*this).__cap_ }
}

impl __split_buffer_size_layout_f287 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize { (*this).__cap_ }
}

impl __split_buffer_size_layout_dd37 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize { (*this).__cap_ }
}

impl __split_buffer_size_layout_d69d {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize { (*this).__cap_ }
}

impl __split_buffer_size_layout_f472 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize { (*this).__cap_ }
}

impl __split_buffer_size_layout_993c {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize { (*this).__cap_ }
}

impl __split_buffer_size_layout_87be {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize { (*this).__cap_ }
}

impl __split_buffer_size_layout_66af {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize { (*this).__cap_ }
}

impl __split_buffer_size_layout_ae06 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize { (*this).__cap_ }
}

impl __split_buffer_size_layout_8a17 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize { (*this).__cap_ }
}

impl __split_buffer_size_layout_c989 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize { (*this).__cap_ }
}

impl __split_buffer_size_layout_ad73 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize { (*this).__cap_ }
}

impl __split_buffer_size_layout_5f25 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize { (*this).__cap_ }
}

impl __split_buffer_size_layout_d97b {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize { (*this).__cap_ }
}

impl __split_buffer_size_layout_bb28 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize { (*this).__cap_ }
}

impl __split_buffer_size_layout_82e6 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize { (*this).__cap_ }
}

impl __split_buffer_size_layout_0d99 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize { (*this).__cap_ }
}

impl __split_buffer_size_layout_4457 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize { (*this).__cap_ }
}

impl __split_buffer_size_layout_4b4a {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize { (*this).__cap_ }
}

impl __split_buffer_size_layout_8968 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize { (*this).__cap_ }
}

impl __split_buffer_size_layout_7e84 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize { (*this).__cap_ }
}

impl __split_buffer_size_layout_cb09 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize { (*this).__cap_ }
}

impl __split_buffer_size_layout_ebe3 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize { (*this).__cap_ }
}

impl __split_buffer_size_layout_cfdf {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize { (*this).__cap_ }
}

impl __split_buffer_size_layout_331a {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize { (*this).__cap_ }
}

impl __split_buffer_size_layout_7087 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize { (*this).__cap_ }
}

impl __split_buffer_size_layout_b612 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize { (*this).__cap_ }
}

impl __split_buffer_size_layout_982e {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize { (*this).__cap_ }
}

impl __split_buffer_size_layout_5696 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize { (*this).__cap_ }
}

impl __split_buffer_size_layout_7290 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize { (*this).__cap_ }
}

impl __split_buffer_size_layout_0165 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize { (*this).__cap_ }
}

impl __split_buffer_size_layout_8845 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize { (*this).__cap_ }
}

impl __split_buffer_size_layout_b7b8 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize { (*this).__cap_ }
}

impl __split_buffer_size_layout_29ac {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize { (*this).__cap_ }
}

impl __split_buffer_size_layout_e771 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize { (*this).__cap_ }
}

impl __split_buffer_size_layout_2a23 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize { (*this).__cap_ }
}

impl __split_buffer_size_layout_c8be {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize { (*this).__cap_ }
}

impl __split_buffer_size_layout_7b72 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize { (*this).__cap_ }
}

impl __split_buffer_size_layout_114d {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize { (*this).__cap_ }
}

impl __split_buffer_size_layout_5900 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize { (*this).__cap_ }
}

impl __split_buffer_size_layout_41bc {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize { (*this).__cap_ }
}

impl __split_buffer_size_layout_9e88 {
    #[inline]
    pub unsafe fn __Cr_capacity_const_40aa9(this: *const Self) -> usize { (*this).__cap_ }
}

impl __split_buffer_size_layout_0531 {
    #[inline]
    pub unsafe fn __get_allocator(this: *mut Self) -> *mut allocator_Accessor { this as *mut allocator_Accessor }
}

impl __split_buffer_size_layout_d14b {
    #[inline]
    pub unsafe fn __get_allocator(this: *mut Self) -> *mut allocator_Candidate { this as *mut allocator_Candidate }
}

impl __split_buffer_size_layout_88dc {
    #[inline]
    pub unsafe fn __get_allocator(this: *mut Self) -> *mut allocator_Receiver { this as *mut allocator_Receiver }
}

impl __split_buffer_size_layout_cc84 {
    #[inline]
    pub unsafe fn __get_allocator(this: *mut Self) -> *mut allocator_const_ViewInfo_ptr {
        this as *mut allocator_const_ViewInfo_ptr
    }
}

impl __split_buffer_size_layout_010d {
    #[inline]
    pub unsafe fn __get_allocator(this: *mut Self) -> *mut allocator_const_BuiltinGlobal_ptr {
        this as *mut allocator_const_BuiltinGlobal_ptr
    }
}

impl __split_buffer_size_layout_9627 {
    #[inline]
    pub unsafe fn __get_allocator(this: *mut Self) -> *mut allocator_const_Component_ptr {
        this as *mut allocator_const_Component_ptr
    }
}

impl __split_buffer_size_layout_9da5 {
    #[inline]
    pub unsafe fn __get_allocator(this: *mut Self) -> *mut allocator_const_KnownKey_ptr {
        this as *mut allocator_const_KnownKey_ptr
    }
}

impl __split_buffer_size_layout_1db3 {
    #[inline]
    pub unsafe fn __get_allocator(this: *mut Self) -> *mut allocator_const_PrivateName_ptr {
        this as *mut allocator_const_PrivateName_ptr
    }
}

impl __split_buffer_size_layout_285a {
    #[inline]
    pub unsafe fn __get_allocator(this: *mut Self) -> *mut allocator_const_Program_ptr {
        this as *mut allocator_const_Program_ptr
    }
}

impl __split_buffer_size_layout_66ed {
    #[inline]
    pub unsafe fn __get_allocator(this: *mut Self) -> *mut allocator_const_Variable_ptr {
        this as *mut allocator_const_Variable_ptr
    }
}

impl __split_buffer_size_layout_5c62 {
    #[inline]
    pub unsafe fn __get_allocator(this: *mut Self) -> *mut __Cr_allocator_Slot_906d2 {
        this as *mut __Cr_allocator_Slot_906d2
    }
}

impl __split_buffer_size_layout_54be {
    #[inline]
    pub unsafe fn __get_allocator(this: *mut Self) -> *mut allocator_Hit { this as *mut allocator_Hit }
}

impl __split_buffer_size_layout_9cc0 {
    #[inline]
    pub unsafe fn __get_allocator(this: *mut Self) -> *mut allocator_HostObject { this as *mut allocator_HostObject }
}

impl __split_buffer_size_layout_d8f2 {
    #[inline]
    pub unsafe fn __get_allocator(this: *mut Self) -> *mut allocator_Param { this as *mut allocator_Param }
}

impl __split_buffer_size_layout_916b {
    #[inline]
    pub unsafe fn __get_allocator(this: *mut Self) -> *mut allocator_Entry { this as *mut allocator_Entry }
}

impl __split_buffer_size_layout_adc0 {
    #[inline]
    pub unsafe fn __get_allocator(this: *mut Self) -> *mut allocator_Rule { this as *mut allocator_Rule }
}

impl __split_buffer_size_layout_a088 {
    #[inline]
    pub unsafe fn __get_allocator(this: *mut Self) -> *mut allocator_ViewInfo { this as *mut allocator_ViewInfo }
}

impl __split_buffer_size_layout_c23a {
    #[inline]
    pub unsafe fn __get_allocator(this: *mut Self) -> *mut allocator_Global { this as *mut allocator_Global }
}

impl __split_buffer_size_layout_74ff {
    #[inline]
    pub unsafe fn __get_allocator(this: *mut Self) -> *mut allocator_MemberSlot { this as *mut allocator_MemberSlot }
}

impl __split_buffer_size_layout_2d31 {
    #[inline]
    pub unsafe fn __get_allocator(this: *mut Self) -> *mut __Cr_allocator_Slot_d3b06 {
        this as *mut __Cr_allocator_Slot_d3b06
    }
}

impl __split_buffer_size_layout_ece6 {
    #[inline]
    pub unsafe fn __get_allocator(this: *mut Self) -> *mut allocator_BuiltinFunction {
        this as *mut allocator_BuiltinFunction
    }
}

impl __split_buffer_size_layout_ac33 {
    #[inline]
    pub unsafe fn __get_allocator(this: *mut Self) -> *mut allocator_BuiltinGlobal {
        this as *mut allocator_BuiltinGlobal
    }
}

impl __split_buffer_size_layout_7f9a {
    #[inline]
    pub unsafe fn __get_allocator(this: *mut Self) -> *mut allocator_BuiltinType { this as *mut allocator_BuiltinType }
}

impl __split_buffer_size_layout_8342 {
    #[inline]
    pub unsafe fn __get_allocator(this: *mut Self) -> *mut allocator_CaptureTrigger {
        this as *mut allocator_CaptureTrigger
    }
}

impl __split_buffer_size_layout_e214 {
    #[inline]
    pub unsafe fn __get_allocator(this: *mut Self) -> *mut allocator_Member { this as *mut allocator_Member }
}

impl __split_buffer_size_layout_8802 {
    #[inline]
    pub unsafe fn __get_allocator(this: *mut Self) -> *mut allocator_Region { this as *mut allocator_Region }
}

impl __split_buffer_size_layout_14d6 {
    #[inline]
    pub unsafe fn __get_allocator(this: *mut Self) -> *mut allocator_WatchRun { this as *mut allocator_WatchRun }
}

impl __split_buffer_size_layout_5f45 {
    #[inline]
    pub unsafe fn __get_allocator(this: *mut Self) -> *mut allocator_DiscoveredApi {
        this as *mut allocator_DiscoveredApi
    }
}

impl __split_buffer_size_layout_eda0 {
    #[inline]
    pub unsafe fn __get_allocator(this: *mut Self) -> *mut allocator_DiscoveredMember {
        this as *mut allocator_DiscoveredMember
    }
}

impl __split_buffer_size_layout_fee3 {
    #[inline]
    pub unsafe fn __get_allocator(this: *mut Self) -> *mut allocator_EnumList { this as *mut allocator_EnumList }
}

impl __split_buffer_size_layout_4d7e {
    #[inline]
    pub unsafe fn __get_allocator(this: *mut Self) -> *mut allocator_DiscoveredSignatureEntry {
        this as *mut allocator_DiscoveredSignatureEntry
    }
}

impl __split_buffer_size_layout_6685 {
    #[inline]
    pub unsafe fn __get_allocator(this: *mut Self) -> *mut allocator_ExploreArg { this as *mut allocator_ExploreArg }
}

impl __split_buffer_size_layout_42d0 {
    #[inline]
    pub unsafe fn __get_allocator(this: *mut Self) -> *mut allocator_ExploreProbe {
        this as *mut allocator_ExploreProbe
    }
}

impl __split_buffer_size_layout_750e {
    #[inline]
    pub unsafe fn __get_allocator(this: *mut Self) -> *mut allocator_TargetFlagEntry {
        this as *mut allocator_TargetFlagEntry
    }
}

impl __split_buffer_size_layout_4347 {
    #[inline]
    pub unsafe fn __get_allocator(this: *mut Self) -> *mut allocator_GenContext { this as *mut allocator_GenContext }
}

impl __split_buffer_size_layout_0377 {
    #[inline]
    pub unsafe fn __get_allocator(this: *mut Self) -> *mut allocator_Generator_ptr {
        this as *mut allocator_Generator_ptr
    }
}

impl __split_buffer_size_layout_344a {
    #[inline]
    pub unsafe fn __get_allocator(this: *mut Self) -> *mut allocator_JsType { this as *mut allocator_JsType }
}

impl __split_buffer_size_layout_9c88 {
    #[inline]
    pub unsafe fn __get_allocator(this: *mut Self) -> *mut allocator_JsonValue { this as *mut allocator_JsonValue }
}

impl __split_buffer_size_layout_a836 {
    #[inline]
    pub unsafe fn __get_allocator(this: *mut Self) -> *mut allocator_KnownKey { this as *mut allocator_KnownKey }
}

impl __split_buffer_size_layout_f287 {
    #[inline]
    pub unsafe fn __get_allocator(this: *mut Self) -> *mut allocator_Mutator_ptr { this as *mut allocator_Mutator_ptr }
}

impl __split_buffer_size_layout_dd37 {
    #[inline]
    pub unsafe fn __get_allocator(this: *mut Self) -> *mut allocator_OptionsBag { this as *mut allocator_OptionsBag }
}

impl __split_buffer_size_layout_d69d {
    #[inline]
    pub unsafe fn __get_allocator(this: *mut Self) -> *mut allocator_PrivateName { this as *mut allocator_PrivateName }
}

impl __split_buffer_size_layout_f472 {
    #[inline]
    pub unsafe fn __get_allocator(this: *mut Self) -> *mut allocator_Reducer_ptr { this as *mut allocator_Reducer_ptr }
}

impl __split_buffer_size_layout_993c {
    #[inline]
    pub unsafe fn __get_allocator(this: *mut Self) -> *mut allocator_Tunable_ptr { this as *mut allocator_Tunable_ptr }
}

impl __split_buffer_size_layout_87be {
    #[inline]
    pub unsafe fn __get_allocator(this: *mut Self) -> *mut allocator_Variable { this as *mut allocator_Variable }
}

impl __split_buffer_size_layout_66af {
    #[inline]
    pub unsafe fn __get_allocator(this: *mut Self) -> *mut allocator_WasmSignature {
        this as *mut allocator_WasmSignature
    }
}

impl __split_buffer_size_layout_ae06 {
    #[inline]
    pub unsafe fn __get_allocator(this: *mut Self) -> *mut allocator_WasmType { this as *mut allocator_WasmType }
}

impl __split_buffer_size_layout_8a17 {
    #[inline]
    pub unsafe fn __get_allocator(this: *mut Self) -> *mut allocator_Destructor { this as *mut allocator_Destructor }
}

impl __split_buffer_size_layout_c989 {
    #[inline]
    pub unsafe fn __get_allocator(this: *mut Self) -> *mut allocator_Segment { this as *mut allocator_Segment }
}

impl __split_buffer_size_layout_ad73 {
    #[inline]
    pub unsafe fn __get_allocator(this: *mut Self) -> *mut allocator_Binding_ptr { this as *mut allocator_Binding_ptr }
}

impl __split_buffer_size_layout_5f25 {
    #[inline]
    pub unsafe fn __get_allocator(this: *mut Self) -> *mut allocator_Expression_ptr {
        this as *mut allocator_Expression_ptr
    }
}

impl __split_buffer_size_layout_d97b {
    #[inline]
    pub unsafe fn __get_allocator(this: *mut Self) -> *mut allocator_Identifier_ptr {
        this as *mut allocator_Identifier_ptr
    }
}

impl __split_buffer_size_layout_bb28 {
    #[inline]
    pub unsafe fn __get_allocator(this: *mut Self) -> *mut allocator_Node_ptr { this as *mut allocator_Node_ptr }
}

impl __split_buffer_size_layout_82e6 {
    #[inline]
    pub unsafe fn __get_allocator(this: *mut Self) -> *mut allocator_NodeSpan { this as *mut allocator_NodeSpan }
}

impl __split_buffer_size_layout_0d99 {
    #[inline]
    pub unsafe fn __get_allocator(this: *mut Self) -> *mut allocator_FunctionState {
        this as *mut allocator_FunctionState
    }
}

impl __split_buffer_size_layout_4457 {
    #[inline]
    pub unsafe fn __get_allocator(this: *mut Self) -> *mut allocator_Scope_ptr { this as *mut allocator_Scope_ptr }
}

impl __split_buffer_size_layout_4b4a {
    #[inline]
    pub unsafe fn __get_allocator(this: *mut Self) -> *mut allocator_AnnexBFunction {
        this as *mut allocator_AnnexBFunction
    }
}

impl __split_buffer_size_layout_8968 {
    #[inline]
    pub unsafe fn __get_allocator(this: *mut Self) -> *mut allocator_PendingReference {
        this as *mut allocator_PendingReference
    }
}

impl __split_buffer_size_layout_7e84 {
    #[inline]
    pub unsafe fn __get_allocator(this: *mut Self) -> *mut allocator_Statement_ptr {
        this as *mut allocator_Statement_ptr
    }
}

impl __split_buffer_size_layout_cb09 {
    #[inline]
    pub unsafe fn __get_allocator(this: *mut Self) -> *mut allocator_SwitchCase_ptr {
        this as *mut allocator_SwitchCase_ptr
    }
}

impl __split_buffer_size_layout_ebe3 {
    #[inline]
    pub unsafe fn __get_allocator(this: *mut Self) -> *mut allocator_TemplateElement_ptr {
        this as *mut allocator_TemplateElement_ptr
    }
}

impl __split_buffer_size_layout_cfdf {
    #[inline]
    pub unsafe fn __get_allocator(this: *mut Self) -> *mut allocator_VariableDeclarator_ptr {
        this as *mut allocator_VariableDeclarator_ptr
    }
}

impl __split_buffer_size_layout_331a {
    #[inline]
    pub unsafe fn __get_allocator(this: *mut Self) -> *mut allocator_ab0e { this as *mut allocator_ab0e }
}

impl __split_buffer_size_layout_7087 {
    #[inline]
    pub unsafe fn __get_allocator(this: *mut Self) -> *mut allocator_pair_Slot_Statement_ptr {
        this as *mut allocator_pair_Slot_Statement_ptr
    }
}

impl __split_buffer_size_layout_b612 {
    #[inline]
    pub unsafe fn __get_allocator(this: *mut Self) -> *mut allocator_pair_string_JsonValue {
        this as *mut allocator_pair_string_JsonValue
    }
}

impl __split_buffer_size_layout_982e {
    #[inline]
    pub unsafe fn __get_allocator(this: *mut Self) -> *mut allocator_pair_string_view_bool {
        this as *mut allocator_pair_string_view_bool
    }
}

impl __split_buffer_size_layout_5696 {
    #[inline]
    pub unsafe fn __get_allocator(this: *mut Self) -> *mut allocator_pair_string_view_i32 {
        this as *mut allocator_pair_string_view_i32
    }
}

impl __split_buffer_size_layout_7290 {
    #[inline]
    pub unsafe fn __get_allocator(this: *mut Self) -> *mut allocator_pair_string_view_Expression_ptr {
        this as *mut allocator_pair_string_view_Expression_ptr
    }
}

impl __split_buffer_size_layout_0165 {
    #[inline]
    pub unsafe fn __get_allocator(this: *mut Self) -> *mut allocator_pair_u32_f64 {
        this as *mut allocator_pair_u32_f64
    }
}

impl __split_buffer_size_layout_8845 {
    #[inline]
    pub unsafe fn __get_allocator(this: *mut Self) -> *mut allocator_ProgramPtr { this as *mut allocator_ProgramPtr }
}

impl __split_buffer_size_layout_b7b8 {
    #[inline]
    pub unsafe fn __get_allocator(this: *mut Self) -> *mut allocator_thread { this as *mut allocator_thread }
}

impl __split_buffer_size_layout_29ac {
    #[inline]
    pub unsafe fn __get_allocator(this: *mut Self) -> *mut allocator_unique_ptr_Generator {
        this as *mut allocator_unique_ptr_Generator
    }
}

impl __split_buffer_size_layout_e771 {
    #[inline]
    pub unsafe fn __get_allocator(this: *mut Self) -> *mut allocator_unique_ptr_Mutator {
        this as *mut allocator_unique_ptr_Mutator
    }
}

impl __split_buffer_size_layout_2a23 {
    #[inline]
    pub unsafe fn __get_allocator(this: *mut Self) -> *mut allocator_unique_ptr_Reducer {
        this as *mut allocator_unique_ptr_Reducer
    }
}

impl __split_buffer_size_layout_c8be {
    #[inline]
    pub unsafe fn __get_allocator(this: *mut Self) -> *mut allocator_unique_ptr_Worker {
        this as *mut allocator_unique_ptr_Worker
    }
}

impl __split_buffer_size_layout_7b72 {
    #[inline]
    pub unsafe fn __get_allocator(this: *mut Self) -> *mut allocator_vector_Expression_ptr {
        this as *mut allocator_vector_Expression_ptr
    }
}

impl __split_buffer_size_layout_114d {
    #[inline]
    pub unsafe fn __get_allocator(this: *mut Self) -> *mut allocator_vector_Statement_ptr_ptr {
        this as *mut allocator_vector_Statement_ptr_ptr
    }
}

impl __split_buffer_size_layout_5900 {
    #[inline]
    pub unsafe fn __get_allocator(this: *mut Self) -> *mut allocator_vector_Statement_ptr {
        this as *mut allocator_vector_Statement_ptr
    }
}

impl __split_buffer_size_layout_41bc {
    #[inline]
    pub unsafe fn __get_allocator(this: *mut Self) -> *mut allocator_vector_usize {
        this as *mut allocator_vector_usize
    }
}

impl __split_buffer_size_layout_0531 {
    #[inline]
    pub unsafe fn __set_data(this: *mut Self, __new_first: *mut GenReturnOverride_Accessor) {
        (*this).__front_cap_ = __new_first;
    }
}

impl __split_buffer_size_layout_d14b {
    #[inline]
    pub unsafe fn __set_data(this: *mut Self, __new_first: *mut CodeGen_BooleanMethodCall_Candidate) {
        (*this).__front_cap_ = __new_first;
    }
}

impl __split_buffer_size_layout_88dc {
    #[inline]
    pub unsafe fn __set_data(this: *mut Self, __new_first: *mut GenReturnOverride_Receiver) {
        (*this).__front_cap_ = __new_first;
    }
}

impl __split_buffer_size_layout_cc84 {
    #[inline]
    pub unsafe fn __set_data(this: *mut Self, __new_first: *mut *const ViewInfo) { (*this).__front_cap_ = __new_first; }
}

impl __split_buffer_size_layout_010d {
    #[inline]
    pub unsafe fn __set_data(this: *mut Self, __new_first: *mut *const BuiltinGlobal) {
        (*this).__front_cap_ = __new_first;
    }
}

impl __split_buffer_size_layout_9627 {
    #[inline]
    pub unsafe fn __set_data(this: *mut Self, __new_first: *mut *const Component) {
        (*this).__front_cap_ = __new_first;
    }
}

impl __split_buffer_size_layout_9da5 {
    #[inline]
    pub unsafe fn __set_data(this: *mut Self, __new_first: *mut *const KnownKey) { (*this).__front_cap_ = __new_first; }
}

impl __split_buffer_size_layout_1db3 {
    #[inline]
    pub unsafe fn __set_data(this: *mut Self, __new_first: *mut *const PrivateName) {
        (*this).__front_cap_ = __new_first;
    }
}

impl __split_buffer_size_layout_285a {
    #[inline]
    pub unsafe fn __set_data(this: *mut Self, __new_first: *mut *const Program) { (*this).__front_cap_ = __new_first; }
}

impl __split_buffer_size_layout_66ed {
    #[inline]
    pub unsafe fn __set_data(this: *mut Self, __new_first: *mut *const Variable) { (*this).__front_cap_ = __new_first; }
}

impl __split_buffer_size_layout_5c62 {
    #[inline]
    pub unsafe fn __set_data(this: *mut Self, __new_first: *mut ExpressionSimplifier_Slot) {
        (*this).__front_cap_ = __new_first;
    }
}

impl __split_buffer_size_layout_54be {
    #[inline]
    pub unsafe fn __set_data(this: *mut Self, __new_first: *mut Hit) { (*this).__front_cap_ = __new_first; }
}

impl __split_buffer_size_layout_9cc0 {
    #[inline]
    pub unsafe fn __set_data(this: *mut Self, __new_first: *mut HostObject) { (*this).__front_cap_ = __new_first; }
}

impl __split_buffer_size_layout_d8f2 {
    #[inline]
    pub unsafe fn __set_data(this: *mut Self, __new_first: *mut Param) { (*this).__front_cap_ = __new_first; }
}

impl __split_buffer_size_layout_916b {
    #[inline]
    pub unsafe fn __set_data(this: *mut Self, __new_first: *mut RarityState_Entry) {
        (*this).__front_cap_ = __new_first;
    }
}

impl __split_buffer_size_layout_adc0 {
    #[inline]
    pub unsafe fn __set_data(this: *mut Self, __new_first: *mut Rule) { (*this).__front_cap_ = __new_first; }
}

impl __split_buffer_size_layout_a088 {
    #[inline]
    pub unsafe fn __set_data(this: *mut Self, __new_first: *mut ViewInfo) { (*this).__front_cap_ = __new_first; }
}

impl __split_buffer_size_layout_c23a {
    #[inline]
    pub unsafe fn __set_data(this: *mut Self, __new_first: *mut WasmBuilder_Global) {
        (*this).__front_cap_ = __new_first;
    }
}

impl __split_buffer_size_layout_74ff {
    #[inline]
    pub unsafe fn __set_data(this: *mut Self, __new_first: *mut Builder_MemberSlot) {
        (*this).__front_cap_ = __new_first;
    }
}

impl __split_buffer_size_layout_2d31 {
    #[inline]
    pub unsafe fn __set_data(this: *mut Self, __new_first: *mut Builder_Slot) { (*this).__front_cap_ = __new_first; }
}

impl __split_buffer_size_layout_ece6 {
    #[inline]
    pub unsafe fn __set_data(this: *mut Self, __new_first: *mut BuiltinFunction) { (*this).__front_cap_ = __new_first; }
}

impl __split_buffer_size_layout_ac33 {
    #[inline]
    pub unsafe fn __set_data(this: *mut Self, __new_first: *mut BuiltinGlobal) { (*this).__front_cap_ = __new_first; }
}

impl __split_buffer_size_layout_7f9a {
    #[inline]
    pub unsafe fn __set_data(this: *mut Self, __new_first: *mut BuiltinType) { (*this).__front_cap_ = __new_first; }
}

impl __split_buffer_size_layout_8342 {
    #[inline]
    pub unsafe fn __set_data(this: *mut Self, __new_first: *mut CaptureTrigger) { (*this).__front_cap_ = __new_first; }
}

impl __split_buffer_size_layout_e214 {
    #[inline]
    pub unsafe fn __set_data(this: *mut Self, __new_first: *mut ClassMemberPlan_Member) {
        (*this).__front_cap_ = __new_first;
    }
}

impl __split_buffer_size_layout_8802 {
    #[inline]
    pub unsafe fn __set_data(this: *mut Self, __new_first: *mut CoverageMap_Region) {
        (*this).__front_cap_ = __new_first;
    }
}

impl __split_buffer_size_layout_14d6 {
    #[inline]
    pub unsafe fn __set_data(this: *mut Self, __new_first: *mut CoverageMap_WatchRun) {
        (*this).__front_cap_ = __new_first;
    }
}

impl __split_buffer_size_layout_5f45 {
    #[inline]
    pub unsafe fn __set_data(this: *mut Self, __new_first: *mut DiscoveredApi) { (*this).__front_cap_ = __new_first; }
}

impl __split_buffer_size_layout_eda0 {
    #[inline]
    pub unsafe fn __set_data(this: *mut Self, __new_first: *mut DiscoveredMember) {
        (*this).__front_cap_ = __new_first;
    }
}

impl __split_buffer_size_layout_fee3 {
    #[inline]
    pub unsafe fn __set_data(this: *mut Self, __new_first: *mut EnumList) { (*this).__front_cap_ = __new_first; }
}

impl __split_buffer_size_layout_4d7e {
    #[inline]
    pub unsafe fn __set_data(this: *mut Self, __new_first: *mut Environment_DiscoveredSignatureEntry) {
        (*this).__front_cap_ = __new_first;
    }
}

impl __split_buffer_size_layout_6685 {
    #[inline]
    pub unsafe fn __set_data(this: *mut Self, __new_first: *mut ExploreArg) { (*this).__front_cap_ = __new_first; }
}

impl __split_buffer_size_layout_42d0 {
    #[inline]
    pub unsafe fn __set_data(this: *mut Self, __new_first: *mut ExploreProbe) { (*this).__front_cap_ = __new_first; }
}

impl __split_buffer_size_layout_750e {
    #[inline]
    pub unsafe fn __set_data(this: *mut Self, __new_first: *mut Fuzzer_TargetFlagEntry) {
        (*this).__front_cap_ = __new_first;
    }
}

impl __split_buffer_size_layout_4347 {
    #[inline]
    pub unsafe fn __set_data(this: *mut Self, __new_first: *mut GenContext) { (*this).__front_cap_ = __new_first; }
}

impl __split_buffer_size_layout_0377 {
    #[inline]
    pub unsafe fn __set_data(this: *mut Self, __new_first: *mut *mut Generator) { (*this).__front_cap_ = __new_first; }
}

impl __split_buffer_size_layout_344a {
    #[inline]
    pub unsafe fn __set_data(this: *mut Self, __new_first: *mut JsType) { (*this).__front_cap_ = __new_first; }
}

impl __split_buffer_size_layout_9c88 {
    #[inline]
    pub unsafe fn __set_data(this: *mut Self, __new_first: *mut JsonValue) { (*this).__front_cap_ = __new_first; }
}

impl __split_buffer_size_layout_a836 {
    #[inline]
    pub unsafe fn __set_data(this: *mut Self, __new_first: *mut KnownKey) { (*this).__front_cap_ = __new_first; }
}

impl __split_buffer_size_layout_f287 {
    #[inline]
    pub unsafe fn __set_data(this: *mut Self, __new_first: *mut *mut Mutator) { (*this).__front_cap_ = __new_first; }
}

impl __split_buffer_size_layout_dd37 {
    #[inline]
    pub unsafe fn __set_data(this: *mut Self, __new_first: *mut OptionsBag) { (*this).__front_cap_ = __new_first; }
}

impl __split_buffer_size_layout_d69d {
    #[inline]
    pub unsafe fn __set_data(this: *mut Self, __new_first: *mut PrivateName) { (*this).__front_cap_ = __new_first; }
}

impl __split_buffer_size_layout_f472 {
    #[inline]
    pub unsafe fn __set_data(this: *mut Self, __new_first: *mut *mut Reducer) { (*this).__front_cap_ = __new_first; }
}

impl __split_buffer_size_layout_993c {
    #[inline]
    pub unsafe fn __set_data(this: *mut Self, __new_first: *mut *mut Tunable) { (*this).__front_cap_ = __new_first; }
}

impl __split_buffer_size_layout_87be {
    #[inline]
    pub unsafe fn __set_data(this: *mut Self, __new_first: *mut Variable) { (*this).__front_cap_ = __new_first; }
}

impl __split_buffer_size_layout_66af {
    #[inline]
    pub unsafe fn __set_data(this: *mut Self, __new_first: *mut WasmSignature) { (*this).__front_cap_ = __new_first; }
}

impl __split_buffer_size_layout_ae06 {
    #[inline]
    pub unsafe fn __set_data(this: *mut Self, __new_first: *mut WasmType) { (*this).__front_cap_ = __new_first; }
}

impl __split_buffer_size_layout_8a17 {
    #[inline]
    pub unsafe fn __set_data(this: *mut Self, __new_first: *mut Arena_Destructor) {
        (*this).__front_cap_ = __new_first;
    }
}

impl __split_buffer_size_layout_c989 {
    #[inline]
    pub unsafe fn __set_data(this: *mut Self, __new_first: *mut Arena_Segment) { (*this).__front_cap_ = __new_first; }
}

impl __split_buffer_size_layout_ad73 {
    #[inline]
    pub unsafe fn __set_data(this: *mut Self, __new_first: *mut *mut Binding) { (*this).__front_cap_ = __new_first; }
}

impl __split_buffer_size_layout_5f25 {
    #[inline]
    pub unsafe fn __set_data(this: *mut Self, __new_first: *mut *mut Expression) { (*this).__front_cap_ = __new_first; }
}

impl __split_buffer_size_layout_d97b {
    #[inline]
    pub unsafe fn __set_data(this: *mut Self, __new_first: *mut *mut Identifier) { (*this).__front_cap_ = __new_first; }
}

impl __split_buffer_size_layout_bb28 {
    #[inline]
    pub unsafe fn __set_data(this: *mut Self, __new_first: *mut *mut Node) { (*this).__front_cap_ = __new_first; }
}

impl __split_buffer_size_layout_82e6 {
    #[inline]
    pub unsafe fn __set_data(this: *mut Self, __new_first: *mut NodeSpan) { (*this).__front_cap_ = __new_first; }
}

impl __split_buffer_size_layout_0d99 {
    #[inline]
    pub unsafe fn __set_data(this: *mut Self, __new_first: *mut Parser_FunctionState) {
        (*this).__front_cap_ = __new_first;
    }
}

impl __split_buffer_size_layout_4457 {
    #[inline]
    pub unsafe fn __set_data(this: *mut Self, __new_first: *mut *mut Scope) { (*this).__front_cap_ = __new_first; }
}

impl __split_buffer_size_layout_4b4a {
    #[inline]
    pub unsafe fn __set_data(this: *mut Self, __new_first: *mut ScopeBuilder_AnnexBFunction) {
        (*this).__front_cap_ = __new_first;
    }
}

impl __split_buffer_size_layout_8968 {
    #[inline]
    pub unsafe fn __set_data(this: *mut Self, __new_first: *mut ScopeBuilder_PendingReference) {
        (*this).__front_cap_ = __new_first;
    }
}

impl __split_buffer_size_layout_7e84 {
    #[inline]
    pub unsafe fn __set_data(this: *mut Self, __new_first: *mut *mut Statement) { (*this).__front_cap_ = __new_first; }
}

impl __split_buffer_size_layout_cb09 {
    #[inline]
    pub unsafe fn __set_data(this: *mut Self, __new_first: *mut *mut SwitchCase) { (*this).__front_cap_ = __new_first; }
}

impl __split_buffer_size_layout_ebe3 {
    #[inline]
    pub unsafe fn __set_data(this: *mut Self, __new_first: *mut *mut TemplateElement) {
        (*this).__front_cap_ = __new_first;
    }
}

impl __split_buffer_size_layout_cfdf {
    #[inline]
    pub unsafe fn __set_data(this: *mut Self, __new_first: *mut *mut VariableDeclarator) {
        (*this).__front_cap_ = __new_first;
    }
}

impl __split_buffer_size_layout_331a {
    #[inline]
    pub unsafe fn __set_data(this: *mut Self, __new_first: *mut pair_d135) { (*this).__front_cap_ = __new_first; }
}

impl __split_buffer_size_layout_7087 {
    #[inline]
    pub unsafe fn __set_data(this: *mut Self, __new_first: *mut pair_Slot_Statement_ptr) {
        (*this).__front_cap_ = __new_first;
    }
}

impl __split_buffer_size_layout_b612 {
    #[inline]
    pub unsafe fn __set_data(this: *mut Self, __new_first: *mut pair_string_JsonValue) {
        (*this).__front_cap_ = __new_first;
    }
}

impl __split_buffer_size_layout_982e {
    #[inline]
    pub unsafe fn __set_data(this: *mut Self, __new_first: *mut pair_string_view_bool) {
        (*this).__front_cap_ = __new_first;
    }
}

impl __split_buffer_size_layout_5696 {
    #[inline]
    pub unsafe fn __set_data(this: *mut Self, __new_first: *mut pair_string_view_i32) {
        (*this).__front_cap_ = __new_first;
    }
}

impl __split_buffer_size_layout_7290 {
    #[inline]
    pub unsafe fn __set_data(this: *mut Self, __new_first: *mut pair_string_view_Expression_ptr) {
        (*this).__front_cap_ = __new_first;
    }
}

impl __split_buffer_size_layout_0165 {
    #[inline]
    pub unsafe fn __set_data(this: *mut Self, __new_first: *mut pair_u32_f64) { (*this).__front_cap_ = __new_first; }
}

impl __split_buffer_size_layout_8845 {
    #[inline]
    pub unsafe fn __set_data(this: *mut Self, __new_first: *mut ProgramPtr) { (*this).__front_cap_ = __new_first; }
}

impl __split_buffer_size_layout_b7b8 {
    #[inline]
    pub unsafe fn __set_data(this: *mut Self, __new_first: *mut thread) { (*this).__front_cap_ = __new_first; }
}

impl __split_buffer_size_layout_29ac {
    #[inline]
    pub unsafe fn __set_data(this: *mut Self, __new_first: *mut unique_ptr_Generator) {
        (*this).__front_cap_ = __new_first;
    }
}

impl __split_buffer_size_layout_e771 {
    #[inline]
    pub unsafe fn __set_data(this: *mut Self, __new_first: *mut unique_ptr_Mutator) {
        (*this).__front_cap_ = __new_first;
    }
}

impl __split_buffer_size_layout_2a23 {
    #[inline]
    pub unsafe fn __set_data(this: *mut Self, __new_first: *mut unique_ptr_Reducer) {
        (*this).__front_cap_ = __new_first;
    }
}

impl __split_buffer_size_layout_c8be {
    #[inline]
    pub unsafe fn __set_data(this: *mut Self, __new_first: *mut unique_ptr_Worker) {
        (*this).__front_cap_ = __new_first;
    }
}

impl __split_buffer_size_layout_7b72 {
    #[inline]
    pub unsafe fn __set_data(this: *mut Self, __new_first: *mut vector_Expression_ptr) {
        (*this).__front_cap_ = __new_first;
    }
}

impl __split_buffer_size_layout_114d {
    #[inline]
    pub unsafe fn __set_data(this: *mut Self, __new_first: *mut *mut vector_Statement_ptr) {
        (*this).__front_cap_ = __new_first;
    }
}

impl __split_buffer_size_layout_5900 {
    #[inline]
    pub unsafe fn __set_data(this: *mut Self, __new_first: *mut vector_Statement_ptr) {
        (*this).__front_cap_ = __new_first;
    }
}

impl __split_buffer_size_layout_41bc {
    #[inline]
    pub unsafe fn __set_data(this: *mut Self, __new_first: *mut vector_usize) { (*this).__front_cap_ = __new_first; }
}

impl __split_buffer_size_layout_0531 {
    #[inline]
    pub unsafe fn __set_valid_range(
        this: *mut Self,
        __new_begin: *mut GenReturnOverride_Accessor,
        __new_end: *mut GenReturnOverride_Accessor,
    ) {
        (*this).__begin_ = __new_begin;
        Self::__set_sentinel(this, __new_end);
    }
}

impl __split_buffer_size_layout_d14b {
    #[inline]
    pub unsafe fn __set_valid_range(
        this: *mut Self,
        __new_begin: *mut CodeGen_BooleanMethodCall_Candidate,
        __new_end: *mut CodeGen_BooleanMethodCall_Candidate,
    ) {
        (*this).__begin_ = __new_begin;
        Self::__set_sentinel(this, __new_end);
    }
}

impl __split_buffer_size_layout_88dc {
    #[inline]
    pub unsafe fn __set_valid_range(
        this: *mut Self,
        __new_begin: *mut GenReturnOverride_Receiver,
        __new_end: *mut GenReturnOverride_Receiver,
    ) {
        (*this).__begin_ = __new_begin;
        Self::__set_sentinel(this, __new_end);
    }
}

impl __split_buffer_size_layout_cc84 {
    #[inline]
    pub unsafe fn __set_valid_range(
        this: *mut Self,
        __new_begin: *mut *const ViewInfo,
        __new_end: *mut *const ViewInfo,
    ) {
        (*this).__begin_ = __new_begin;
        Self::__set_sentinel(this, __new_end);
    }
}

impl __split_buffer_size_layout_010d {
    #[inline]
    pub unsafe fn __set_valid_range(
        this: *mut Self,
        __new_begin: *mut *const BuiltinGlobal,
        __new_end: *mut *const BuiltinGlobal,
    ) {
        (*this).__begin_ = __new_begin;
        Self::__set_sentinel(this, __new_end);
    }
}

impl __split_buffer_size_layout_9627 {
    #[inline]
    pub unsafe fn __set_valid_range(
        this: *mut Self,
        __new_begin: *mut *const Component,
        __new_end: *mut *const Component,
    ) {
        (*this).__begin_ = __new_begin;
        Self::__set_sentinel(this, __new_end);
    }
}

impl __split_buffer_size_layout_9da5 {
    #[inline]
    pub unsafe fn __set_valid_range(
        this: *mut Self,
        __new_begin: *mut *const KnownKey,
        __new_end: *mut *const KnownKey,
    ) {
        (*this).__begin_ = __new_begin;
        Self::__set_sentinel(this, __new_end);
    }
}

impl __split_buffer_size_layout_1db3 {
    #[inline]
    pub unsafe fn __set_valid_range(
        this: *mut Self,
        __new_begin: *mut *const PrivateName,
        __new_end: *mut *const PrivateName,
    ) {
        (*this).__begin_ = __new_begin;
        Self::__set_sentinel(this, __new_end);
    }
}

impl __split_buffer_size_layout_285a {
    #[inline]
    pub unsafe fn __set_valid_range(this: *mut Self, __new_begin: *mut *const Program, __new_end: *mut *const Program) {
        (*this).__begin_ = __new_begin;
        Self::__set_sentinel(this, __new_end);
    }
}

impl __split_buffer_size_layout_66ed {
    #[inline]
    pub unsafe fn __set_valid_range(
        this: *mut Self,
        __new_begin: *mut *const Variable,
        __new_end: *mut *const Variable,
    ) {
        (*this).__begin_ = __new_begin;
        Self::__set_sentinel(this, __new_end);
    }
}

impl __split_buffer_size_layout_5c62 {
    #[inline]
    pub unsafe fn __set_valid_range(
        this: *mut Self,
        __new_begin: *mut ExpressionSimplifier_Slot,
        __new_end: *mut ExpressionSimplifier_Slot,
    ) {
        (*this).__begin_ = __new_begin;
        Self::__set_sentinel(this, __new_end);
    }
}

impl __split_buffer_size_layout_54be {
    #[inline]
    pub unsafe fn __set_valid_range(this: *mut Self, __new_begin: *mut Hit, __new_end: *mut Hit) {
        (*this).__begin_ = __new_begin;
        Self::__set_sentinel(this, __new_end);
    }
}

impl __split_buffer_size_layout_9cc0 {
    #[inline]
    pub unsafe fn __set_valid_range(this: *mut Self, __new_begin: *mut HostObject, __new_end: *mut HostObject) {
        (*this).__begin_ = __new_begin;
        Self::__set_sentinel(this, __new_end);
    }
}

impl __split_buffer_size_layout_d8f2 {
    #[inline]
    pub unsafe fn __set_valid_range(this: *mut Self, __new_begin: *mut Param, __new_end: *mut Param) {
        (*this).__begin_ = __new_begin;
        Self::__set_sentinel(this, __new_end);
    }
}

impl __split_buffer_size_layout_916b {
    #[inline]
    pub unsafe fn __set_valid_range(
        this: *mut Self,
        __new_begin: *mut RarityState_Entry,
        __new_end: *mut RarityState_Entry,
    ) {
        (*this).__begin_ = __new_begin;
        Self::__set_sentinel(this, __new_end);
    }
}

impl __split_buffer_size_layout_adc0 {
    #[inline]
    pub unsafe fn __set_valid_range(this: *mut Self, __new_begin: *mut Rule, __new_end: *mut Rule) {
        (*this).__begin_ = __new_begin;
        Self::__set_sentinel(this, __new_end);
    }
}

impl __split_buffer_size_layout_a088 {
    #[inline]
    pub unsafe fn __set_valid_range(this: *mut Self, __new_begin: *mut ViewInfo, __new_end: *mut ViewInfo) {
        (*this).__begin_ = __new_begin;
        Self::__set_sentinel(this, __new_end);
    }
}

impl __split_buffer_size_layout_c23a {
    #[inline]
    pub unsafe fn __set_valid_range(
        this: *mut Self,
        __new_begin: *mut WasmBuilder_Global,
        __new_end: *mut WasmBuilder_Global,
    ) {
        (*this).__begin_ = __new_begin;
        Self::__set_sentinel(this, __new_end);
    }
}

impl __split_buffer_size_layout_74ff {
    #[inline]
    pub unsafe fn __set_valid_range(
        this: *mut Self,
        __new_begin: *mut Builder_MemberSlot,
        __new_end: *mut Builder_MemberSlot,
    ) {
        (*this).__begin_ = __new_begin;
        Self::__set_sentinel(this, __new_end);
    }
}

impl __split_buffer_size_layout_2d31 {
    #[inline]
    pub unsafe fn __set_valid_range(this: *mut Self, __new_begin: *mut Builder_Slot, __new_end: *mut Builder_Slot) {
        (*this).__begin_ = __new_begin;
        Self::__set_sentinel(this, __new_end);
    }
}

impl __split_buffer_size_layout_ece6 {
    #[inline]
    pub unsafe fn __set_valid_range(
        this: *mut Self,
        __new_begin: *mut BuiltinFunction,
        __new_end: *mut BuiltinFunction,
    ) {
        (*this).__begin_ = __new_begin;
        Self::__set_sentinel(this, __new_end);
    }
}

impl __split_buffer_size_layout_ac33 {
    #[inline]
    pub unsafe fn __set_valid_range(this: *mut Self, __new_begin: *mut BuiltinGlobal, __new_end: *mut BuiltinGlobal) {
        (*this).__begin_ = __new_begin;
        Self::__set_sentinel(this, __new_end);
    }
}

impl __split_buffer_size_layout_7f9a {
    #[inline]
    pub unsafe fn __set_valid_range(this: *mut Self, __new_begin: *mut BuiltinType, __new_end: *mut BuiltinType) {
        (*this).__begin_ = __new_begin;
        Self::__set_sentinel(this, __new_end);
    }
}

impl __split_buffer_size_layout_8342 {
    #[inline]
    pub unsafe fn __set_valid_range(this: *mut Self, __new_begin: *mut CaptureTrigger, __new_end: *mut CaptureTrigger) {
        (*this).__begin_ = __new_begin;
        Self::__set_sentinel(this, __new_end);
    }
}

impl __split_buffer_size_layout_e214 {
    #[inline]
    pub unsafe fn __set_valid_range(
        this: *mut Self,
        __new_begin: *mut ClassMemberPlan_Member,
        __new_end: *mut ClassMemberPlan_Member,
    ) {
        (*this).__begin_ = __new_begin;
        Self::__set_sentinel(this, __new_end);
    }
}

impl __split_buffer_size_layout_8802 {
    #[inline]
    pub unsafe fn __set_valid_range(
        this: *mut Self,
        __new_begin: *mut CoverageMap_Region,
        __new_end: *mut CoverageMap_Region,
    ) {
        (*this).__begin_ = __new_begin;
        Self::__set_sentinel(this, __new_end);
    }
}

impl __split_buffer_size_layout_14d6 {
    #[inline]
    pub unsafe fn __set_valid_range(
        this: *mut Self,
        __new_begin: *mut CoverageMap_WatchRun,
        __new_end: *mut CoverageMap_WatchRun,
    ) {
        (*this).__begin_ = __new_begin;
        Self::__set_sentinel(this, __new_end);
    }
}

impl __split_buffer_size_layout_5f45 {
    #[inline]
    pub unsafe fn __set_valid_range(this: *mut Self, __new_begin: *mut DiscoveredApi, __new_end: *mut DiscoveredApi) {
        (*this).__begin_ = __new_begin;
        Self::__set_sentinel(this, __new_end);
    }
}

impl __split_buffer_size_layout_eda0 {
    #[inline]
    pub unsafe fn __set_valid_range(
        this: *mut Self,
        __new_begin: *mut DiscoveredMember,
        __new_end: *mut DiscoveredMember,
    ) {
        (*this).__begin_ = __new_begin;
        Self::__set_sentinel(this, __new_end);
    }
}

impl __split_buffer_size_layout_fee3 {
    #[inline]
    pub unsafe fn __set_valid_range(this: *mut Self, __new_begin: *mut EnumList, __new_end: *mut EnumList) {
        (*this).__begin_ = __new_begin;
        Self::__set_sentinel(this, __new_end);
    }
}

impl __split_buffer_size_layout_4d7e {
    #[inline]
    pub unsafe fn __set_valid_range(
        this: *mut Self,
        __new_begin: *mut Environment_DiscoveredSignatureEntry,
        __new_end: *mut Environment_DiscoveredSignatureEntry,
    ) {
        (*this).__begin_ = __new_begin;
        Self::__set_sentinel(this, __new_end);
    }
}

impl __split_buffer_size_layout_6685 {
    #[inline]
    pub unsafe fn __set_valid_range(this: *mut Self, __new_begin: *mut ExploreArg, __new_end: *mut ExploreArg) {
        (*this).__begin_ = __new_begin;
        Self::__set_sentinel(this, __new_end);
    }
}

impl __split_buffer_size_layout_42d0 {
    #[inline]
    pub unsafe fn __set_valid_range(this: *mut Self, __new_begin: *mut ExploreProbe, __new_end: *mut ExploreProbe) {
        (*this).__begin_ = __new_begin;
        Self::__set_sentinel(this, __new_end);
    }
}

impl __split_buffer_size_layout_750e {
    #[inline]
    pub unsafe fn __set_valid_range(
        this: *mut Self,
        __new_begin: *mut Fuzzer_TargetFlagEntry,
        __new_end: *mut Fuzzer_TargetFlagEntry,
    ) {
        (*this).__begin_ = __new_begin;
        Self::__set_sentinel(this, __new_end);
    }
}

impl __split_buffer_size_layout_4347 {
    #[inline]
    pub unsafe fn __set_valid_range(this: *mut Self, __new_begin: *mut GenContext, __new_end: *mut GenContext) {
        (*this).__begin_ = __new_begin;
        Self::__set_sentinel(this, __new_end);
    }
}

impl __split_buffer_size_layout_0377 {
    #[inline]
    pub unsafe fn __set_valid_range(this: *mut Self, __new_begin: *mut *mut Generator, __new_end: *mut *mut Generator) {
        (*this).__begin_ = __new_begin;
        Self::__set_sentinel(this, __new_end);
    }
}

impl __split_buffer_size_layout_344a {
    #[inline]
    pub unsafe fn __set_valid_range(this: *mut Self, __new_begin: *mut JsType, __new_end: *mut JsType) {
        (*this).__begin_ = __new_begin;
        Self::__set_sentinel(this, __new_end);
    }
}

impl __split_buffer_size_layout_9c88 {
    #[inline]
    pub unsafe fn __set_valid_range(this: *mut Self, __new_begin: *mut JsonValue, __new_end: *mut JsonValue) {
        (*this).__begin_ = __new_begin;
        Self::__set_sentinel(this, __new_end);
    }
}

impl __split_buffer_size_layout_a836 {
    #[inline]
    pub unsafe fn __set_valid_range(this: *mut Self, __new_begin: *mut KnownKey, __new_end: *mut KnownKey) {
        (*this).__begin_ = __new_begin;
        Self::__set_sentinel(this, __new_end);
    }
}

impl __split_buffer_size_layout_f287 {
    #[inline]
    pub unsafe fn __set_valid_range(this: *mut Self, __new_begin: *mut *mut Mutator, __new_end: *mut *mut Mutator) {
        (*this).__begin_ = __new_begin;
        Self::__set_sentinel(this, __new_end);
    }
}

impl __split_buffer_size_layout_dd37 {
    #[inline]
    pub unsafe fn __set_valid_range(this: *mut Self, __new_begin: *mut OptionsBag, __new_end: *mut OptionsBag) {
        (*this).__begin_ = __new_begin;
        Self::__set_sentinel(this, __new_end);
    }
}

impl __split_buffer_size_layout_d69d {
    #[inline]
    pub unsafe fn __set_valid_range(this: *mut Self, __new_begin: *mut PrivateName, __new_end: *mut PrivateName) {
        (*this).__begin_ = __new_begin;
        Self::__set_sentinel(this, __new_end);
    }
}

impl __split_buffer_size_layout_f472 {
    #[inline]
    pub unsafe fn __set_valid_range(this: *mut Self, __new_begin: *mut *mut Reducer, __new_end: *mut *mut Reducer) {
        (*this).__begin_ = __new_begin;
        Self::__set_sentinel(this, __new_end);
    }
}

impl __split_buffer_size_layout_993c {
    #[inline]
    pub unsafe fn __set_valid_range(this: *mut Self, __new_begin: *mut *mut Tunable, __new_end: *mut *mut Tunable) {
        (*this).__begin_ = __new_begin;
        Self::__set_sentinel(this, __new_end);
    }
}

impl __split_buffer_size_layout_87be {
    #[inline]
    pub unsafe fn __set_valid_range(this: *mut Self, __new_begin: *mut Variable, __new_end: *mut Variable) {
        (*this).__begin_ = __new_begin;
        Self::__set_sentinel(this, __new_end);
    }
}

impl __split_buffer_size_layout_66af {
    #[inline]
    pub unsafe fn __set_valid_range(this: *mut Self, __new_begin: *mut WasmSignature, __new_end: *mut WasmSignature) {
        (*this).__begin_ = __new_begin;
        Self::__set_sentinel(this, __new_end);
    }
}

impl __split_buffer_size_layout_ae06 {
    #[inline]
    pub unsafe fn __set_valid_range(this: *mut Self, __new_begin: *mut WasmType, __new_end: *mut WasmType) {
        (*this).__begin_ = __new_begin;
        Self::__set_sentinel(this, __new_end);
    }
}

impl __split_buffer_size_layout_8a17 {
    #[inline]
    pub unsafe fn __set_valid_range(
        this: *mut Self,
        __new_begin: *mut Arena_Destructor,
        __new_end: *mut Arena_Destructor,
    ) {
        (*this).__begin_ = __new_begin;
        Self::__set_sentinel(this, __new_end);
    }
}

impl __split_buffer_size_layout_c989 {
    #[inline]
    pub unsafe fn __set_valid_range(this: *mut Self, __new_begin: *mut Arena_Segment, __new_end: *mut Arena_Segment) {
        (*this).__begin_ = __new_begin;
        Self::__set_sentinel(this, __new_end);
    }
}

impl __split_buffer_size_layout_ad73 {
    #[inline]
    pub unsafe fn __set_valid_range(this: *mut Self, __new_begin: *mut *mut Binding, __new_end: *mut *mut Binding) {
        (*this).__begin_ = __new_begin;
        Self::__set_sentinel(this, __new_end);
    }
}

impl __split_buffer_size_layout_5f25 {
    #[inline]
    pub unsafe fn __set_valid_range(
        this: *mut Self,
        __new_begin: *mut *mut Expression,
        __new_end: *mut *mut Expression,
    ) {
        (*this).__begin_ = __new_begin;
        Self::__set_sentinel(this, __new_end);
    }
}

impl __split_buffer_size_layout_d97b {
    #[inline]
    pub unsafe fn __set_valid_range(
        this: *mut Self,
        __new_begin: *mut *mut Identifier,
        __new_end: *mut *mut Identifier,
    ) {
        (*this).__begin_ = __new_begin;
        Self::__set_sentinel(this, __new_end);
    }
}

impl __split_buffer_size_layout_bb28 {
    #[inline]
    pub unsafe fn __set_valid_range(this: *mut Self, __new_begin: *mut *mut Node, __new_end: *mut *mut Node) {
        (*this).__begin_ = __new_begin;
        Self::__set_sentinel(this, __new_end);
    }
}

impl __split_buffer_size_layout_82e6 {
    #[inline]
    pub unsafe fn __set_valid_range(this: *mut Self, __new_begin: *mut NodeSpan, __new_end: *mut NodeSpan) {
        (*this).__begin_ = __new_begin;
        Self::__set_sentinel(this, __new_end);
    }
}

impl __split_buffer_size_layout_0d99 {
    #[inline]
    pub unsafe fn __set_valid_range(
        this: *mut Self,
        __new_begin: *mut Parser_FunctionState,
        __new_end: *mut Parser_FunctionState,
    ) {
        (*this).__begin_ = __new_begin;
        Self::__set_sentinel(this, __new_end);
    }
}

impl __split_buffer_size_layout_4457 {
    #[inline]
    pub unsafe fn __set_valid_range(this: *mut Self, __new_begin: *mut *mut Scope, __new_end: *mut *mut Scope) {
        (*this).__begin_ = __new_begin;
        Self::__set_sentinel(this, __new_end);
    }
}

impl __split_buffer_size_layout_4b4a {
    #[inline]
    pub unsafe fn __set_valid_range(
        this: *mut Self,
        __new_begin: *mut ScopeBuilder_AnnexBFunction,
        __new_end: *mut ScopeBuilder_AnnexBFunction,
    ) {
        (*this).__begin_ = __new_begin;
        Self::__set_sentinel(this, __new_end);
    }
}

impl __split_buffer_size_layout_8968 {
    #[inline]
    pub unsafe fn __set_valid_range(
        this: *mut Self,
        __new_begin: *mut ScopeBuilder_PendingReference,
        __new_end: *mut ScopeBuilder_PendingReference,
    ) {
        (*this).__begin_ = __new_begin;
        Self::__set_sentinel(this, __new_end);
    }
}

impl __split_buffer_size_layout_7e84 {
    #[inline]
    pub unsafe fn __set_valid_range(this: *mut Self, __new_begin: *mut *mut Statement, __new_end: *mut *mut Statement) {
        (*this).__begin_ = __new_begin;
        Self::__set_sentinel(this, __new_end);
    }
}

impl __split_buffer_size_layout_cb09 {
    #[inline]
    pub unsafe fn __set_valid_range(
        this: *mut Self,
        __new_begin: *mut *mut SwitchCase,
        __new_end: *mut *mut SwitchCase,
    ) {
        (*this).__begin_ = __new_begin;
        Self::__set_sentinel(this, __new_end);
    }
}

impl __split_buffer_size_layout_ebe3 {
    #[inline]
    pub unsafe fn __set_valid_range(
        this: *mut Self,
        __new_begin: *mut *mut TemplateElement,
        __new_end: *mut *mut TemplateElement,
    ) {
        (*this).__begin_ = __new_begin;
        Self::__set_sentinel(this, __new_end);
    }
}

impl __split_buffer_size_layout_cfdf {
    #[inline]
    pub unsafe fn __set_valid_range(
        this: *mut Self,
        __new_begin: *mut *mut VariableDeclarator,
        __new_end: *mut *mut VariableDeclarator,
    ) {
        (*this).__begin_ = __new_begin;
        Self::__set_sentinel(this, __new_end);
    }
}

impl __split_buffer_size_layout_331a {
    #[inline]
    pub unsafe fn __set_valid_range(this: *mut Self, __new_begin: *mut pair_d135, __new_end: *mut pair_d135) {
        (*this).__begin_ = __new_begin;
        Self::__set_sentinel(this, __new_end);
    }
}

impl __split_buffer_size_layout_7087 {
    #[inline]
    pub unsafe fn __set_valid_range(
        this: *mut Self,
        __new_begin: *mut pair_Slot_Statement_ptr,
        __new_end: *mut pair_Slot_Statement_ptr,
    ) {
        (*this).__begin_ = __new_begin;
        Self::__set_sentinel(this, __new_end);
    }
}

impl __split_buffer_size_layout_b612 {
    #[inline]
    pub unsafe fn __set_valid_range(
        this: *mut Self,
        __new_begin: *mut pair_string_JsonValue,
        __new_end: *mut pair_string_JsonValue,
    ) {
        (*this).__begin_ = __new_begin;
        Self::__set_sentinel(this, __new_end);
    }
}

impl __split_buffer_size_layout_982e {
    #[inline]
    pub unsafe fn __set_valid_range(
        this: *mut Self,
        __new_begin: *mut pair_string_view_bool,
        __new_end: *mut pair_string_view_bool,
    ) {
        (*this).__begin_ = __new_begin;
        Self::__set_sentinel(this, __new_end);
    }
}

impl __split_buffer_size_layout_5696 {
    #[inline]
    pub unsafe fn __set_valid_range(
        this: *mut Self,
        __new_begin: *mut pair_string_view_i32,
        __new_end: *mut pair_string_view_i32,
    ) {
        (*this).__begin_ = __new_begin;
        Self::__set_sentinel(this, __new_end);
    }
}

impl __split_buffer_size_layout_7290 {
    #[inline]
    pub unsafe fn __set_valid_range(
        this: *mut Self,
        __new_begin: *mut pair_string_view_Expression_ptr,
        __new_end: *mut pair_string_view_Expression_ptr,
    ) {
        (*this).__begin_ = __new_begin;
        Self::__set_sentinel(this, __new_end);
    }
}

impl __split_buffer_size_layout_0165 {
    #[inline]
    pub unsafe fn __set_valid_range(this: *mut Self, __new_begin: *mut pair_u32_f64, __new_end: *mut pair_u32_f64) {
        (*this).__begin_ = __new_begin;
        Self::__set_sentinel(this, __new_end);
    }
}

impl __split_buffer_size_layout_8845 {
    #[inline]
    pub unsafe fn __set_valid_range(this: *mut Self, __new_begin: *mut ProgramPtr, __new_end: *mut ProgramPtr) {
        (*this).__begin_ = __new_begin;
        Self::__set_sentinel(this, __new_end);
    }
}

impl __split_buffer_size_layout_b7b8 {
    #[inline]
    pub unsafe fn __set_valid_range(this: *mut Self, __new_begin: *mut thread, __new_end: *mut thread) {
        (*this).__begin_ = __new_begin;
        Self::__set_sentinel(this, __new_end);
    }
}

impl __split_buffer_size_layout_29ac {
    #[inline]
    pub unsafe fn __set_valid_range(
        this: *mut Self,
        __new_begin: *mut unique_ptr_Generator,
        __new_end: *mut unique_ptr_Generator,
    ) {
        (*this).__begin_ = __new_begin;
        Self::__set_sentinel(this, __new_end);
    }
}

impl __split_buffer_size_layout_e771 {
    #[inline]
    pub unsafe fn __set_valid_range(
        this: *mut Self,
        __new_begin: *mut unique_ptr_Mutator,
        __new_end: *mut unique_ptr_Mutator,
    ) {
        (*this).__begin_ = __new_begin;
        Self::__set_sentinel(this, __new_end);
    }
}

impl __split_buffer_size_layout_2a23 {
    #[inline]
    pub unsafe fn __set_valid_range(
        this: *mut Self,
        __new_begin: *mut unique_ptr_Reducer,
        __new_end: *mut unique_ptr_Reducer,
    ) {
        (*this).__begin_ = __new_begin;
        Self::__set_sentinel(this, __new_end);
    }
}

impl __split_buffer_size_layout_c8be {
    #[inline]
    pub unsafe fn __set_valid_range(
        this: *mut Self,
        __new_begin: *mut unique_ptr_Worker,
        __new_end: *mut unique_ptr_Worker,
    ) {
        (*this).__begin_ = __new_begin;
        Self::__set_sentinel(this, __new_end);
    }
}

impl __split_buffer_size_layout_7b72 {
    #[inline]
    pub unsafe fn __set_valid_range(
        this: *mut Self,
        __new_begin: *mut vector_Expression_ptr,
        __new_end: *mut vector_Expression_ptr,
    ) {
        (*this).__begin_ = __new_begin;
        Self::__set_sentinel(this, __new_end);
    }
}

impl __split_buffer_size_layout_114d {
    #[inline]
    pub unsafe fn __set_valid_range(
        this: *mut Self,
        __new_begin: *mut *mut vector_Statement_ptr,
        __new_end: *mut *mut vector_Statement_ptr,
    ) {
        (*this).__begin_ = __new_begin;
        Self::__set_sentinel(this, __new_end);
    }
}

impl __split_buffer_size_layout_5900 {
    #[inline]
    pub unsafe fn __set_valid_range(
        this: *mut Self,
        __new_begin: *mut vector_Statement_ptr,
        __new_end: *mut vector_Statement_ptr,
    ) {
        (*this).__begin_ = __new_begin;
        Self::__set_sentinel(this, __new_end);
    }
}

impl __split_buffer_size_layout_41bc {
    #[inline]
    pub unsafe fn __set_valid_range(this: *mut Self, __new_begin: *mut vector_usize, __new_end: *mut vector_usize) {
        (*this).__begin_ = __new_begin;
        Self::__set_sentinel(this, __new_end);
    }
}

impl __split_buffer_size_layout_0531 {
    #[inline]
    pub unsafe fn __set_sentinel(this: *mut Self, __new_end: *mut GenReturnOverride_Accessor) {
        (*this).__size_ = rt::ptr_diff(__new_end, (*this).__begin_) as usize;
    }
}

impl __split_buffer_size_layout_d14b {
    #[inline]
    pub unsafe fn __set_sentinel(this: *mut Self, __new_end: *mut CodeGen_BooleanMethodCall_Candidate) {
        (*this).__size_ = rt::ptr_diff(__new_end, (*this).__begin_) as usize;
    }
}

impl __split_buffer_size_layout_88dc {
    #[inline]
    pub unsafe fn __set_sentinel(this: *mut Self, __new_end: *mut GenReturnOverride_Receiver) {
        (*this).__size_ = rt::ptr_diff(__new_end, (*this).__begin_) as usize;
    }
}

impl __split_buffer_size_layout_cc84 {
    #[inline]
    pub unsafe fn __set_sentinel(this: *mut Self, __new_end: *mut *const ViewInfo) {
        (*this).__size_ = rt::ptr_diff(__new_end, (*this).__begin_) as usize;
    }
}

impl __split_buffer_size_layout_010d {
    #[inline]
    pub unsafe fn __set_sentinel(this: *mut Self, __new_end: *mut *const BuiltinGlobal) {
        (*this).__size_ = rt::ptr_diff(__new_end, (*this).__begin_) as usize;
    }
}

impl __split_buffer_size_layout_9627 {
    #[inline]
    pub unsafe fn __set_sentinel(this: *mut Self, __new_end: *mut *const Component) {
        (*this).__size_ = rt::ptr_diff(__new_end, (*this).__begin_) as usize;
    }
}

impl __split_buffer_size_layout_9da5 {
    #[inline]
    pub unsafe fn __set_sentinel(this: *mut Self, __new_end: *mut *const KnownKey) {
        (*this).__size_ = rt::ptr_diff(__new_end, (*this).__begin_) as usize;
    }
}

impl __split_buffer_size_layout_1db3 {
    #[inline]
    pub unsafe fn __set_sentinel(this: *mut Self, __new_end: *mut *const PrivateName) {
        (*this).__size_ = rt::ptr_diff(__new_end, (*this).__begin_) as usize;
    }
}

impl __split_buffer_size_layout_285a {
    #[inline]
    pub unsafe fn __set_sentinel(this: *mut Self, __new_end: *mut *const Program) {
        (*this).__size_ = rt::ptr_diff(__new_end, (*this).__begin_) as usize;
    }
}

impl __split_buffer_size_layout_66ed {
    #[inline]
    pub unsafe fn __set_sentinel(this: *mut Self, __new_end: *mut *const Variable) {
        (*this).__size_ = rt::ptr_diff(__new_end, (*this).__begin_) as usize;
    }
}

impl __split_buffer_size_layout_5c62 {
    #[inline]
    pub unsafe fn __set_sentinel(this: *mut Self, __new_end: *mut ExpressionSimplifier_Slot) {
        (*this).__size_ = rt::ptr_diff(__new_end, (*this).__begin_) as usize;
    }
}

impl __split_buffer_size_layout_54be {
    #[inline]
    pub unsafe fn __set_sentinel(this: *mut Self, __new_end: *mut Hit) {
        (*this).__size_ = rt::ptr_diff(__new_end, (*this).__begin_) as usize;
    }
}

impl __split_buffer_size_layout_9cc0 {
    #[inline]
    pub unsafe fn __set_sentinel(this: *mut Self, __new_end: *mut HostObject) {
        (*this).__size_ = rt::ptr_diff(__new_end, (*this).__begin_) as usize;
    }
}

impl __split_buffer_size_layout_d8f2 {
    #[inline]
    pub unsafe fn __set_sentinel(this: *mut Self, __new_end: *mut Param) {
        (*this).__size_ = rt::ptr_diff(__new_end, (*this).__begin_) as usize;
    }
}

impl __split_buffer_size_layout_916b {
    #[inline]
    pub unsafe fn __set_sentinel(this: *mut Self, __new_end: *mut RarityState_Entry) {
        (*this).__size_ = rt::ptr_diff(__new_end, (*this).__begin_) as usize;
    }
}

impl __split_buffer_size_layout_adc0 {
    #[inline]
    pub unsafe fn __set_sentinel(this: *mut Self, __new_end: *mut Rule) {
        (*this).__size_ = rt::ptr_diff(__new_end, (*this).__begin_) as usize;
    }
}

impl __split_buffer_size_layout_a088 {
    #[inline]
    pub unsafe fn __set_sentinel(this: *mut Self, __new_end: *mut ViewInfo) {
        (*this).__size_ = rt::ptr_diff(__new_end, (*this).__begin_) as usize;
    }
}

impl __split_buffer_size_layout_c23a {
    #[inline]
    pub unsafe fn __set_sentinel(this: *mut Self, __new_end: *mut WasmBuilder_Global) {
        (*this).__size_ = rt::ptr_diff(__new_end, (*this).__begin_) as usize;
    }
}

impl __split_buffer_size_layout_74ff {
    #[inline]
    pub unsafe fn __set_sentinel(this: *mut Self, __new_end: *mut Builder_MemberSlot) {
        (*this).__size_ = rt::ptr_diff(__new_end, (*this).__begin_) as usize;
    }
}

impl __split_buffer_size_layout_2d31 {
    #[inline]
    pub unsafe fn __set_sentinel(this: *mut Self, __new_end: *mut Builder_Slot) {
        (*this).__size_ = rt::ptr_diff(__new_end, (*this).__begin_) as usize;
    }
}

impl __split_buffer_size_layout_ece6 {
    #[inline]
    pub unsafe fn __set_sentinel(this: *mut Self, __new_end: *mut BuiltinFunction) {
        (*this).__size_ = rt::ptr_diff(__new_end, (*this).__begin_) as usize;
    }
}

impl __split_buffer_size_layout_ac33 {
    #[inline]
    pub unsafe fn __set_sentinel(this: *mut Self, __new_end: *mut BuiltinGlobal) {
        (*this).__size_ = rt::ptr_diff(__new_end, (*this).__begin_) as usize;
    }
}

impl __split_buffer_size_layout_7f9a {
    #[inline]
    pub unsafe fn __set_sentinel(this: *mut Self, __new_end: *mut BuiltinType) {
        (*this).__size_ = rt::ptr_diff(__new_end, (*this).__begin_) as usize;
    }
}

impl __split_buffer_size_layout_8342 {
    #[inline]
    pub unsafe fn __set_sentinel(this: *mut Self, __new_end: *mut CaptureTrigger) {
        (*this).__size_ = rt::ptr_diff(__new_end, (*this).__begin_) as usize;
    }
}

impl __split_buffer_size_layout_e214 {
    #[inline]
    pub unsafe fn __set_sentinel(this: *mut Self, __new_end: *mut ClassMemberPlan_Member) {
        (*this).__size_ = rt::ptr_diff(__new_end, (*this).__begin_) as usize;
    }
}

impl __split_buffer_size_layout_8802 {
    #[inline]
    pub unsafe fn __set_sentinel(this: *mut Self, __new_end: *mut CoverageMap_Region) {
        (*this).__size_ = rt::ptr_diff(__new_end, (*this).__begin_) as usize;
    }
}

impl __split_buffer_size_layout_14d6 {
    #[inline]
    pub unsafe fn __set_sentinel(this: *mut Self, __new_end: *mut CoverageMap_WatchRun) {
        (*this).__size_ = rt::ptr_diff(__new_end, (*this).__begin_) as usize;
    }
}

impl __split_buffer_size_layout_5f45 {
    #[inline]
    pub unsafe fn __set_sentinel(this: *mut Self, __new_end: *mut DiscoveredApi) {
        (*this).__size_ = rt::ptr_diff(__new_end, (*this).__begin_) as usize;
    }
}

impl __split_buffer_size_layout_eda0 {
    #[inline]
    pub unsafe fn __set_sentinel(this: *mut Self, __new_end: *mut DiscoveredMember) {
        (*this).__size_ = rt::ptr_diff(__new_end, (*this).__begin_) as usize;
    }
}

impl __split_buffer_size_layout_fee3 {
    #[inline]
    pub unsafe fn __set_sentinel(this: *mut Self, __new_end: *mut EnumList) {
        (*this).__size_ = rt::ptr_diff(__new_end, (*this).__begin_) as usize;
    }
}

impl __split_buffer_size_layout_4d7e {
    #[inline]
    pub unsafe fn __set_sentinel(this: *mut Self, __new_end: *mut Environment_DiscoveredSignatureEntry) {
        (*this).__size_ = rt::ptr_diff(__new_end, (*this).__begin_) as usize;
    }
}

impl __split_buffer_size_layout_6685 {
    #[inline]
    pub unsafe fn __set_sentinel(this: *mut Self, __new_end: *mut ExploreArg) {
        (*this).__size_ = rt::ptr_diff(__new_end, (*this).__begin_) as usize;
    }
}

impl __split_buffer_size_layout_42d0 {
    #[inline]
    pub unsafe fn __set_sentinel(this: *mut Self, __new_end: *mut ExploreProbe) {
        (*this).__size_ = rt::ptr_diff(__new_end, (*this).__begin_) as usize;
    }
}

impl __split_buffer_size_layout_750e {
    #[inline]
    pub unsafe fn __set_sentinel(this: *mut Self, __new_end: *mut Fuzzer_TargetFlagEntry) {
        (*this).__size_ = rt::ptr_diff(__new_end, (*this).__begin_) as usize;
    }
}

impl __split_buffer_size_layout_4347 {
    #[inline]
    pub unsafe fn __set_sentinel(this: *mut Self, __new_end: *mut GenContext) {
        (*this).__size_ = rt::ptr_diff(__new_end, (*this).__begin_) as usize;
    }
}

impl __split_buffer_size_layout_0377 {
    #[inline]
    pub unsafe fn __set_sentinel(this: *mut Self, __new_end: *mut *mut Generator) {
        (*this).__size_ = rt::ptr_diff(__new_end, (*this).__begin_) as usize;
    }
}

impl __split_buffer_size_layout_344a {
    #[inline]
    pub unsafe fn __set_sentinel(this: *mut Self, __new_end: *mut JsType) {
        (*this).__size_ = rt::ptr_diff(__new_end, (*this).__begin_) as usize;
    }
}

impl __split_buffer_size_layout_9c88 {
    #[inline]
    pub unsafe fn __set_sentinel(this: *mut Self, __new_end: *mut JsonValue) {
        (*this).__size_ = rt::ptr_diff(__new_end, (*this).__begin_) as usize;
    }
}

impl __split_buffer_size_layout_a836 {
    #[inline]
    pub unsafe fn __set_sentinel(this: *mut Self, __new_end: *mut KnownKey) {
        (*this).__size_ = rt::ptr_diff(__new_end, (*this).__begin_) as usize;
    }
}

impl __split_buffer_size_layout_f287 {
    #[inline]
    pub unsafe fn __set_sentinel(this: *mut Self, __new_end: *mut *mut Mutator) {
        (*this).__size_ = rt::ptr_diff(__new_end, (*this).__begin_) as usize;
    }
}

impl __split_buffer_size_layout_dd37 {
    #[inline]
    pub unsafe fn __set_sentinel(this: *mut Self, __new_end: *mut OptionsBag) {
        (*this).__size_ = rt::ptr_diff(__new_end, (*this).__begin_) as usize;
    }
}

impl __split_buffer_size_layout_d69d {
    #[inline]
    pub unsafe fn __set_sentinel(this: *mut Self, __new_end: *mut PrivateName) {
        (*this).__size_ = rt::ptr_diff(__new_end, (*this).__begin_) as usize;
    }
}

impl __split_buffer_size_layout_f472 {
    #[inline]
    pub unsafe fn __set_sentinel(this: *mut Self, __new_end: *mut *mut Reducer) {
        (*this).__size_ = rt::ptr_diff(__new_end, (*this).__begin_) as usize;
    }
}

impl __split_buffer_size_layout_993c {
    #[inline]
    pub unsafe fn __set_sentinel(this: *mut Self, __new_end: *mut *mut Tunable) {
        (*this).__size_ = rt::ptr_diff(__new_end, (*this).__begin_) as usize;
    }
}

impl __split_buffer_size_layout_87be {
    #[inline]
    pub unsafe fn __set_sentinel(this: *mut Self, __new_end: *mut Variable) {
        (*this).__size_ = rt::ptr_diff(__new_end, (*this).__begin_) as usize;
    }
}

impl __split_buffer_size_layout_66af {
    #[inline]
    pub unsafe fn __set_sentinel(this: *mut Self, __new_end: *mut WasmSignature) {
        (*this).__size_ = rt::ptr_diff(__new_end, (*this).__begin_) as usize;
    }
}

impl __split_buffer_size_layout_ae06 {
    #[inline]
    pub unsafe fn __set_sentinel(this: *mut Self, __new_end: *mut WasmType) {
        (*this).__size_ = rt::ptr_diff(__new_end, (*this).__begin_) as usize;
    }
}

impl __split_buffer_size_layout_8a17 {
    #[inline]
    pub unsafe fn __set_sentinel(this: *mut Self, __new_end: *mut Arena_Destructor) {
        (*this).__size_ = rt::ptr_diff(__new_end, (*this).__begin_) as usize;
    }
}

impl __split_buffer_size_layout_c989 {
    #[inline]
    pub unsafe fn __set_sentinel(this: *mut Self, __new_end: *mut Arena_Segment) {
        (*this).__size_ = rt::ptr_diff(__new_end, (*this).__begin_) as usize;
    }
}

impl __split_buffer_size_layout_ad73 {
    #[inline]
    pub unsafe fn __set_sentinel(this: *mut Self, __new_end: *mut *mut Binding) {
        (*this).__size_ = rt::ptr_diff(__new_end, (*this).__begin_) as usize;
    }
}

impl __split_buffer_size_layout_5f25 {
    #[inline]
    pub unsafe fn __set_sentinel(this: *mut Self, __new_end: *mut *mut Expression) {
        (*this).__size_ = rt::ptr_diff(__new_end, (*this).__begin_) as usize;
    }
}

impl __split_buffer_size_layout_d97b {
    #[inline]
    pub unsafe fn __set_sentinel(this: *mut Self, __new_end: *mut *mut Identifier) {
        (*this).__size_ = rt::ptr_diff(__new_end, (*this).__begin_) as usize;
    }
}

impl __split_buffer_size_layout_bb28 {
    #[inline]
    pub unsafe fn __set_sentinel(this: *mut Self, __new_end: *mut *mut Node) {
        (*this).__size_ = rt::ptr_diff(__new_end, (*this).__begin_) as usize;
    }
}

impl __split_buffer_size_layout_82e6 {
    #[inline]
    pub unsafe fn __set_sentinel(this: *mut Self, __new_end: *mut NodeSpan) {
        (*this).__size_ = rt::ptr_diff(__new_end, (*this).__begin_) as usize;
    }
}

impl __split_buffer_size_layout_0d99 {
    #[inline]
    pub unsafe fn __set_sentinel(this: *mut Self, __new_end: *mut Parser_FunctionState) {
        (*this).__size_ = rt::ptr_diff(__new_end, (*this).__begin_) as usize;
    }
}

impl __split_buffer_size_layout_4457 {
    #[inline]
    pub unsafe fn __set_sentinel(this: *mut Self, __new_end: *mut *mut Scope) {
        (*this).__size_ = rt::ptr_diff(__new_end, (*this).__begin_) as usize;
    }
}

impl __split_buffer_size_layout_4b4a {
    #[inline]
    pub unsafe fn __set_sentinel(this: *mut Self, __new_end: *mut ScopeBuilder_AnnexBFunction) {
        (*this).__size_ = rt::ptr_diff(__new_end, (*this).__begin_) as usize;
    }
}

impl __split_buffer_size_layout_8968 {
    #[inline]
    pub unsafe fn __set_sentinel(this: *mut Self, __new_end: *mut ScopeBuilder_PendingReference) {
        (*this).__size_ = rt::ptr_diff(__new_end, (*this).__begin_) as usize;
    }
}

impl __split_buffer_size_layout_7e84 {
    #[inline]
    pub unsafe fn __set_sentinel(this: *mut Self, __new_end: *mut *mut Statement) {
        (*this).__size_ = rt::ptr_diff(__new_end, (*this).__begin_) as usize;
    }
}

impl __split_buffer_size_layout_cb09 {
    #[inline]
    pub unsafe fn __set_sentinel(this: *mut Self, __new_end: *mut *mut SwitchCase) {
        (*this).__size_ = rt::ptr_diff(__new_end, (*this).__begin_) as usize;
    }
}

impl __split_buffer_size_layout_ebe3 {
    #[inline]
    pub unsafe fn __set_sentinel(this: *mut Self, __new_end: *mut *mut TemplateElement) {
        (*this).__size_ = rt::ptr_diff(__new_end, (*this).__begin_) as usize;
    }
}

impl __split_buffer_size_layout_cfdf {
    #[inline]
    pub unsafe fn __set_sentinel(this: *mut Self, __new_end: *mut *mut VariableDeclarator) {
        (*this).__size_ = rt::ptr_diff(__new_end, (*this).__begin_) as usize;
    }
}

impl __split_buffer_size_layout_331a {
    #[inline]
    pub unsafe fn __set_sentinel(this: *mut Self, __new_end: *mut pair_d135) {
        (*this).__size_ = rt::ptr_diff(__new_end, (*this).__begin_) as usize;
    }
}

impl __split_buffer_size_layout_7087 {
    #[inline]
    pub unsafe fn __set_sentinel(this: *mut Self, __new_end: *mut pair_Slot_Statement_ptr) {
        (*this).__size_ = rt::ptr_diff(__new_end, (*this).__begin_) as usize;
    }
}

impl __split_buffer_size_layout_b612 {
    #[inline]
    pub unsafe fn __set_sentinel(this: *mut Self, __new_end: *mut pair_string_JsonValue) {
        (*this).__size_ = rt::ptr_diff(__new_end, (*this).__begin_) as usize;
    }
}

impl __split_buffer_size_layout_982e {
    #[inline]
    pub unsafe fn __set_sentinel(this: *mut Self, __new_end: *mut pair_string_view_bool) {
        (*this).__size_ = rt::ptr_diff(__new_end, (*this).__begin_) as usize;
    }
}

impl __split_buffer_size_layout_5696 {
    #[inline]
    pub unsafe fn __set_sentinel(this: *mut Self, __new_end: *mut pair_string_view_i32) {
        (*this).__size_ = rt::ptr_diff(__new_end, (*this).__begin_) as usize;
    }
}

impl __split_buffer_size_layout_7290 {
    #[inline]
    pub unsafe fn __set_sentinel(this: *mut Self, __new_end: *mut pair_string_view_Expression_ptr) {
        (*this).__size_ = rt::ptr_diff(__new_end, (*this).__begin_) as usize;
    }
}

impl __split_buffer_size_layout_0165 {
    #[inline]
    pub unsafe fn __set_sentinel(this: *mut Self, __new_end: *mut pair_u32_f64) {
        (*this).__size_ = rt::ptr_diff(__new_end, (*this).__begin_) as usize;
    }
}

impl __split_buffer_size_layout_8845 {
    #[inline]
    pub unsafe fn __set_sentinel(this: *mut Self, __new_end: *mut ProgramPtr) {
        (*this).__size_ = rt::ptr_diff(__new_end, (*this).__begin_) as usize;
    }
}

impl __split_buffer_size_layout_b7b8 {
    #[inline]
    pub unsafe fn __set_sentinel(this: *mut Self, __new_end: *mut thread) {
        (*this).__size_ = rt::ptr_diff(__new_end, (*this).__begin_) as usize;
    }
}

impl __split_buffer_size_layout_29ac {
    #[inline]
    pub unsafe fn __set_sentinel(this: *mut Self, __new_end: *mut unique_ptr_Generator) {
        (*this).__size_ = rt::ptr_diff(__new_end, (*this).__begin_) as usize;
    }
}

impl __split_buffer_size_layout_e771 {
    #[inline]
    pub unsafe fn __set_sentinel(this: *mut Self, __new_end: *mut unique_ptr_Mutator) {
        (*this).__size_ = rt::ptr_diff(__new_end, (*this).__begin_) as usize;
    }
}

impl __split_buffer_size_layout_2a23 {
    #[inline]
    pub unsafe fn __set_sentinel(this: *mut Self, __new_end: *mut unique_ptr_Reducer) {
        (*this).__size_ = rt::ptr_diff(__new_end, (*this).__begin_) as usize;
    }
}

impl __split_buffer_size_layout_c8be {
    #[inline]
    pub unsafe fn __set_sentinel(this: *mut Self, __new_end: *mut unique_ptr_Worker) {
        (*this).__size_ = rt::ptr_diff(__new_end, (*this).__begin_) as usize;
    }
}

impl __split_buffer_size_layout_7b72 {
    #[inline]
    pub unsafe fn __set_sentinel(this: *mut Self, __new_end: *mut vector_Expression_ptr) {
        (*this).__size_ = rt::ptr_diff(__new_end, (*this).__begin_) as usize;
    }
}

impl __split_buffer_size_layout_114d {
    #[inline]
    pub unsafe fn __set_sentinel(this: *mut Self, __new_end: *mut *mut vector_Statement_ptr) {
        (*this).__size_ = rt::ptr_diff(__new_end, (*this).__begin_) as usize;
    }
}

impl __split_buffer_size_layout_5900 {
    #[inline]
    pub unsafe fn __set_sentinel(this: *mut Self, __new_end: *mut vector_Statement_ptr) {
        (*this).__size_ = rt::ptr_diff(__new_end, (*this).__begin_) as usize;
    }
}

impl __split_buffer_size_layout_41bc {
    #[inline]
    pub unsafe fn __set_sentinel(this: *mut Self, __new_end: *mut vector_usize) {
        (*this).__size_ = rt::ptr_diff(__new_end, (*this).__begin_) as usize;
    }
}

impl __split_buffer_size_layout_0531 {
    #[inline]
    pub unsafe fn __set_capacity(this: *mut Self, __new_capacity: usize) { (*this).__cap_ = __new_capacity; }
}

impl __split_buffer_size_layout_d14b {
    #[inline]
    pub unsafe fn __set_capacity(this: *mut Self, __new_capacity: usize) { (*this).__cap_ = __new_capacity; }
}

impl __split_buffer_size_layout_88dc {
    #[inline]
    pub unsafe fn __set_capacity(this: *mut Self, __new_capacity: usize) { (*this).__cap_ = __new_capacity; }
}

impl __split_buffer_size_layout_cc84 {
    #[inline]
    pub unsafe fn __set_capacity(this: *mut Self, __new_capacity: usize) { (*this).__cap_ = __new_capacity; }
}

impl __split_buffer_size_layout_010d {
    #[inline]
    pub unsafe fn __set_capacity(this: *mut Self, __new_capacity: usize) { (*this).__cap_ = __new_capacity; }
}

impl __split_buffer_size_layout_9627 {
    #[inline]
    pub unsafe fn __set_capacity(this: *mut Self, __new_capacity: usize) { (*this).__cap_ = __new_capacity; }
}

impl __split_buffer_size_layout_9da5 {
    #[inline]
    pub unsafe fn __set_capacity(this: *mut Self, __new_capacity: usize) { (*this).__cap_ = __new_capacity; }
}

impl __split_buffer_size_layout_1db3 {
    #[inline]
    pub unsafe fn __set_capacity(this: *mut Self, __new_capacity: usize) { (*this).__cap_ = __new_capacity; }
}

impl __split_buffer_size_layout_285a {
    #[inline]
    pub unsafe fn __set_capacity(this: *mut Self, __new_capacity: usize) { (*this).__cap_ = __new_capacity; }
}

impl __split_buffer_size_layout_66ed {
    #[inline]
    pub unsafe fn __set_capacity(this: *mut Self, __new_capacity: usize) { (*this).__cap_ = __new_capacity; }
}

impl __split_buffer_size_layout_5c62 {
    #[inline]
    pub unsafe fn __set_capacity(this: *mut Self, __new_capacity: usize) { (*this).__cap_ = __new_capacity; }
}

impl __split_buffer_size_layout_54be {
    #[inline]
    pub unsafe fn __set_capacity(this: *mut Self, __new_capacity: usize) { (*this).__cap_ = __new_capacity; }
}

impl __split_buffer_size_layout_9cc0 {
    #[inline]
    pub unsafe fn __set_capacity(this: *mut Self, __new_capacity: usize) { (*this).__cap_ = __new_capacity; }
}

impl __split_buffer_size_layout_d8f2 {
    #[inline]
    pub unsafe fn __set_capacity(this: *mut Self, __new_capacity: usize) { (*this).__cap_ = __new_capacity; }
}

impl __split_buffer_size_layout_916b {
    #[inline]
    pub unsafe fn __set_capacity(this: *mut Self, __new_capacity: usize) { (*this).__cap_ = __new_capacity; }
}

impl __split_buffer_size_layout_adc0 {
    #[inline]
    pub unsafe fn __set_capacity(this: *mut Self, __new_capacity: usize) { (*this).__cap_ = __new_capacity; }
}

impl __split_buffer_size_layout_a088 {
    #[inline]
    pub unsafe fn __set_capacity(this: *mut Self, __new_capacity: usize) { (*this).__cap_ = __new_capacity; }
}

impl __split_buffer_size_layout_c23a {
    #[inline]
    pub unsafe fn __set_capacity(this: *mut Self, __new_capacity: usize) { (*this).__cap_ = __new_capacity; }
}

impl __split_buffer_size_layout_74ff {
    #[inline]
    pub unsafe fn __set_capacity(this: *mut Self, __new_capacity: usize) { (*this).__cap_ = __new_capacity; }
}

impl __split_buffer_size_layout_2d31 {
    #[inline]
    pub unsafe fn __set_capacity(this: *mut Self, __new_capacity: usize) { (*this).__cap_ = __new_capacity; }
}

impl __split_buffer_size_layout_ece6 {
    #[inline]
    pub unsafe fn __set_capacity(this: *mut Self, __new_capacity: usize) { (*this).__cap_ = __new_capacity; }
}

impl __split_buffer_size_layout_ac33 {
    #[inline]
    pub unsafe fn __set_capacity(this: *mut Self, __new_capacity: usize) { (*this).__cap_ = __new_capacity; }
}

impl __split_buffer_size_layout_7f9a {
    #[inline]
    pub unsafe fn __set_capacity(this: *mut Self, __new_capacity: usize) { (*this).__cap_ = __new_capacity; }
}

impl __split_buffer_size_layout_8342 {
    #[inline]
    pub unsafe fn __set_capacity(this: *mut Self, __new_capacity: usize) { (*this).__cap_ = __new_capacity; }
}

impl __split_buffer_size_layout_e214 {
    #[inline]
    pub unsafe fn __set_capacity(this: *mut Self, __new_capacity: usize) { (*this).__cap_ = __new_capacity; }
}

impl __split_buffer_size_layout_8802 {
    #[inline]
    pub unsafe fn __set_capacity(this: *mut Self, __new_capacity: usize) { (*this).__cap_ = __new_capacity; }
}

impl __split_buffer_size_layout_14d6 {
    #[inline]
    pub unsafe fn __set_capacity(this: *mut Self, __new_capacity: usize) { (*this).__cap_ = __new_capacity; }
}

impl __split_buffer_size_layout_5f45 {
    #[inline]
    pub unsafe fn __set_capacity(this: *mut Self, __new_capacity: usize) { (*this).__cap_ = __new_capacity; }
}

impl __split_buffer_size_layout_eda0 {
    #[inline]
    pub unsafe fn __set_capacity(this: *mut Self, __new_capacity: usize) { (*this).__cap_ = __new_capacity; }
}

impl __split_buffer_size_layout_fee3 {
    #[inline]
    pub unsafe fn __set_capacity(this: *mut Self, __new_capacity: usize) { (*this).__cap_ = __new_capacity; }
}

impl __split_buffer_size_layout_4d7e {
    #[inline]
    pub unsafe fn __set_capacity(this: *mut Self, __new_capacity: usize) { (*this).__cap_ = __new_capacity; }
}

impl __split_buffer_size_layout_6685 {
    #[inline]
    pub unsafe fn __set_capacity(this: *mut Self, __new_capacity: usize) { (*this).__cap_ = __new_capacity; }
}

impl __split_buffer_size_layout_42d0 {
    #[inline]
    pub unsafe fn __set_capacity(this: *mut Self, __new_capacity: usize) { (*this).__cap_ = __new_capacity; }
}

impl __split_buffer_size_layout_750e {
    #[inline]
    pub unsafe fn __set_capacity(this: *mut Self, __new_capacity: usize) { (*this).__cap_ = __new_capacity; }
}

impl __split_buffer_size_layout_4347 {
    #[inline]
    pub unsafe fn __set_capacity(this: *mut Self, __new_capacity: usize) { (*this).__cap_ = __new_capacity; }
}

impl __split_buffer_size_layout_0377 {
    #[inline]
    pub unsafe fn __set_capacity(this: *mut Self, __new_capacity: usize) { (*this).__cap_ = __new_capacity; }
}

impl __split_buffer_size_layout_344a {
    #[inline]
    pub unsafe fn __set_capacity(this: *mut Self, __new_capacity: usize) { (*this).__cap_ = __new_capacity; }
}

impl __split_buffer_size_layout_9c88 {
    #[inline]
    pub unsafe fn __set_capacity(this: *mut Self, __new_capacity: usize) { (*this).__cap_ = __new_capacity; }
}

impl __split_buffer_size_layout_a836 {
    #[inline]
    pub unsafe fn __set_capacity(this: *mut Self, __new_capacity: usize) { (*this).__cap_ = __new_capacity; }
}

impl __split_buffer_size_layout_f287 {
    #[inline]
    pub unsafe fn __set_capacity(this: *mut Self, __new_capacity: usize) { (*this).__cap_ = __new_capacity; }
}

impl __split_buffer_size_layout_dd37 {
    #[inline]
    pub unsafe fn __set_capacity(this: *mut Self, __new_capacity: usize) { (*this).__cap_ = __new_capacity; }
}

impl __split_buffer_size_layout_d69d {
    #[inline]
    pub unsafe fn __set_capacity(this: *mut Self, __new_capacity: usize) { (*this).__cap_ = __new_capacity; }
}

impl __split_buffer_size_layout_f472 {
    #[inline]
    pub unsafe fn __set_capacity(this: *mut Self, __new_capacity: usize) { (*this).__cap_ = __new_capacity; }
}

impl __split_buffer_size_layout_993c {
    #[inline]
    pub unsafe fn __set_capacity(this: *mut Self, __new_capacity: usize) { (*this).__cap_ = __new_capacity; }
}

impl __split_buffer_size_layout_87be {
    #[inline]
    pub unsafe fn __set_capacity(this: *mut Self, __new_capacity: usize) { (*this).__cap_ = __new_capacity; }
}

impl __split_buffer_size_layout_66af {
    #[inline]
    pub unsafe fn __set_capacity(this: *mut Self, __new_capacity: usize) { (*this).__cap_ = __new_capacity; }
}

impl __split_buffer_size_layout_ae06 {
    #[inline]
    pub unsafe fn __set_capacity(this: *mut Self, __new_capacity: usize) { (*this).__cap_ = __new_capacity; }
}

impl __split_buffer_size_layout_8a17 {
    #[inline]
    pub unsafe fn __set_capacity(this: *mut Self, __new_capacity: usize) { (*this).__cap_ = __new_capacity; }
}

impl __split_buffer_size_layout_c989 {
    #[inline]
    pub unsafe fn __set_capacity(this: *mut Self, __new_capacity: usize) { (*this).__cap_ = __new_capacity; }
}

impl __split_buffer_size_layout_ad73 {
    #[inline]
    pub unsafe fn __set_capacity(this: *mut Self, __new_capacity: usize) { (*this).__cap_ = __new_capacity; }
}

impl __split_buffer_size_layout_5f25 {
    #[inline]
    pub unsafe fn __set_capacity(this: *mut Self, __new_capacity: usize) { (*this).__cap_ = __new_capacity; }
}

impl __split_buffer_size_layout_d97b {
    #[inline]
    pub unsafe fn __set_capacity(this: *mut Self, __new_capacity: usize) { (*this).__cap_ = __new_capacity; }
}

impl __split_buffer_size_layout_bb28 {
    #[inline]
    pub unsafe fn __set_capacity(this: *mut Self, __new_capacity: usize) { (*this).__cap_ = __new_capacity; }
}

impl __split_buffer_size_layout_82e6 {
    #[inline]
    pub unsafe fn __set_capacity(this: *mut Self, __new_capacity: usize) { (*this).__cap_ = __new_capacity; }
}

impl __split_buffer_size_layout_0d99 {
    #[inline]
    pub unsafe fn __set_capacity(this: *mut Self, __new_capacity: usize) { (*this).__cap_ = __new_capacity; }
}

impl __split_buffer_size_layout_4457 {
    #[inline]
    pub unsafe fn __set_capacity(this: *mut Self, __new_capacity: usize) { (*this).__cap_ = __new_capacity; }
}

impl __split_buffer_size_layout_4b4a {
    #[inline]
    pub unsafe fn __set_capacity(this: *mut Self, __new_capacity: usize) { (*this).__cap_ = __new_capacity; }
}

impl __split_buffer_size_layout_8968 {
    #[inline]
    pub unsafe fn __set_capacity(this: *mut Self, __new_capacity: usize) { (*this).__cap_ = __new_capacity; }
}

impl __split_buffer_size_layout_7e84 {
    #[inline]
    pub unsafe fn __set_capacity(this: *mut Self, __new_capacity: usize) { (*this).__cap_ = __new_capacity; }
}

impl __split_buffer_size_layout_cb09 {
    #[inline]
    pub unsafe fn __set_capacity(this: *mut Self, __new_capacity: usize) { (*this).__cap_ = __new_capacity; }
}

impl __split_buffer_size_layout_ebe3 {
    #[inline]
    pub unsafe fn __set_capacity(this: *mut Self, __new_capacity: usize) { (*this).__cap_ = __new_capacity; }
}

impl __split_buffer_size_layout_cfdf {
    #[inline]
    pub unsafe fn __set_capacity(this: *mut Self, __new_capacity: usize) { (*this).__cap_ = __new_capacity; }
}

impl __split_buffer_size_layout_331a {
    #[inline]
    pub unsafe fn __set_capacity(this: *mut Self, __new_capacity: usize) { (*this).__cap_ = __new_capacity; }
}

impl __split_buffer_size_layout_7087 {
    #[inline]
    pub unsafe fn __set_capacity(this: *mut Self, __new_capacity: usize) { (*this).__cap_ = __new_capacity; }
}

impl __split_buffer_size_layout_b612 {
    #[inline]
    pub unsafe fn __set_capacity(this: *mut Self, __new_capacity: usize) { (*this).__cap_ = __new_capacity; }
}

impl __split_buffer_size_layout_982e {
    #[inline]
    pub unsafe fn __set_capacity(this: *mut Self, __new_capacity: usize) { (*this).__cap_ = __new_capacity; }
}

impl __split_buffer_size_layout_5696 {
    #[inline]
    pub unsafe fn __set_capacity(this: *mut Self, __new_capacity: usize) { (*this).__cap_ = __new_capacity; }
}

impl __split_buffer_size_layout_7290 {
    #[inline]
    pub unsafe fn __set_capacity(this: *mut Self, __new_capacity: usize) { (*this).__cap_ = __new_capacity; }
}

impl __split_buffer_size_layout_0165 {
    #[inline]
    pub unsafe fn __set_capacity(this: *mut Self, __new_capacity: usize) { (*this).__cap_ = __new_capacity; }
}

impl __split_buffer_size_layout_8845 {
    #[inline]
    pub unsafe fn __set_capacity(this: *mut Self, __new_capacity: usize) { (*this).__cap_ = __new_capacity; }
}

impl __split_buffer_size_layout_b7b8 {
    #[inline]
    pub unsafe fn __set_capacity(this: *mut Self, __new_capacity: usize) { (*this).__cap_ = __new_capacity; }
}

impl __split_buffer_size_layout_29ac {
    #[inline]
    pub unsafe fn __set_capacity(this: *mut Self, __new_capacity: usize) { (*this).__cap_ = __new_capacity; }
}

impl __split_buffer_size_layout_e771 {
    #[inline]
    pub unsafe fn __set_capacity(this: *mut Self, __new_capacity: usize) { (*this).__cap_ = __new_capacity; }
}

impl __split_buffer_size_layout_2a23 {
    #[inline]
    pub unsafe fn __set_capacity(this: *mut Self, __new_capacity: usize) { (*this).__cap_ = __new_capacity; }
}

impl __split_buffer_size_layout_c8be {
    #[inline]
    pub unsafe fn __set_capacity(this: *mut Self, __new_capacity: usize) { (*this).__cap_ = __new_capacity; }
}

impl __split_buffer_size_layout_7b72 {
    #[inline]
    pub unsafe fn __set_capacity(this: *mut Self, __new_capacity: usize) { (*this).__cap_ = __new_capacity; }
}

impl __split_buffer_size_layout_114d {
    #[inline]
    pub unsafe fn __set_capacity(this: *mut Self, __new_capacity: usize) { (*this).__cap_ = __new_capacity; }
}

impl __split_buffer_size_layout_5900 {
    #[inline]
    pub unsafe fn __set_capacity(this: *mut Self, __new_capacity: usize) { (*this).__cap_ = __new_capacity; }
}

impl __split_buffer_size_layout_41bc {
    #[inline]
    pub unsafe fn __set_capacity(this: *mut Self, __new_capacity: usize) { (*this).__cap_ = __new_capacity; }
}

impl __split_buffer_size_layout_87be {
    #[inline]
    pub unsafe fn __front_spare(this: *const Self) -> usize {
        rt::ptr_diff((*this).__begin_, (*this).__front_cap_) as usize
    }
}

impl __split_buffer_size_layout_5f25 {
    #[inline]
    pub unsafe fn __front_spare(this: *const Self) -> usize {
        rt::ptr_diff((*this).__begin_, (*this).__front_cap_) as usize
    }
}

impl __split_buffer_size_layout_bb28 {
    #[inline]
    pub unsafe fn __front_spare(this: *const Self) -> usize {
        rt::ptr_diff((*this).__begin_, (*this).__front_cap_) as usize
    }
}

impl __split_buffer_size_layout_7e84 {
    #[inline]
    pub unsafe fn __front_spare(this: *const Self) -> usize {
        rt::ptr_diff((*this).__begin_, (*this).__front_cap_) as usize
    }
}

impl __split_buffer_size_layout_cb09 {
    #[inline]
    pub unsafe fn __front_spare(this: *const Self) -> usize {
        rt::ptr_diff((*this).__begin_, (*this).__front_cap_) as usize
    }
}

impl __split_buffer_size_layout_9e88 {
    #[inline]
    pub unsafe fn __front_spare(this: *const Self) -> usize {
        rt::ptr_diff((*this).__begin_, (*this).__front_cap_) as usize
    }
}

impl __split_buffer_size_layout_87be {
    #[inline]
    pub unsafe fn __back_spare(this: *const Self) -> usize {
        // `__cap_ - __end_` tells us the total number of spares when in size-mode. We need to remove
        // the __front_spare from the count.
        (*this).__cap_.wrapping_sub((*this).__size_).wrapping_sub(Self::__front_spare(this))
    }
}

impl __split_buffer_size_layout_5f25 {
    #[inline]
    pub unsafe fn __back_spare(this: *const Self) -> usize {
        // `__cap_ - __end_` tells us the total number of spares when in size-mode. We need to remove
        // the __front_spare from the count.
        (*this).__cap_.wrapping_sub((*this).__size_).wrapping_sub(Self::__front_spare(this))
    }
}

impl __split_buffer_size_layout_bb28 {
    #[inline]
    pub unsafe fn __back_spare(this: *const Self) -> usize {
        // `__cap_ - __end_` tells us the total number of spares when in size-mode. We need to remove
        // the __front_spare from the count.
        (*this).__cap_.wrapping_sub((*this).__size_).wrapping_sub(Self::__front_spare(this))
    }
}

impl __split_buffer_size_layout_7e84 {
    #[inline]
    pub unsafe fn __back_spare(this: *const Self) -> usize {
        // `__cap_ - __end_` tells us the total number of spares when in size-mode. We need to remove
        // the __front_spare from the count.
        (*this).__cap_.wrapping_sub((*this).__size_).wrapping_sub(Self::__front_spare(this))
    }
}

impl __split_buffer_size_layout_cb09 {
    #[inline]
    pub unsafe fn __back_spare(this: *const Self) -> usize {
        // `__cap_ - __end_` tells us the total number of spares when in size-mode. We need to remove
        // the __front_spare from the count.
        (*this).__cap_.wrapping_sub((*this).__size_).wrapping_sub(Self::__front_spare(this))
    }
}

impl __split_buffer_size_layout_9e88 {
    #[inline]
    pub unsafe fn __back_spare(this: *const Self) -> usize {
        // `__cap_ - __end_` tells us the total number of spares when in size-mode. We need to remove
        // the __front_spare from the count.
        (*this).__cap_.wrapping_sub((*this).__size_).wrapping_sub(Self::__front_spare(this))
    }
}

impl __split_buffer_size_layout_87be {
    #[inline]
    pub unsafe fn __swap_without_allocator(this: *mut Self, __other: *mut Self) {
        swap_Variable_ptr(&raw mut (*this).__front_cap_, &raw mut (*__other).__front_cap_);
        swap_Variable_ptr(&raw mut (*this).__begin_, &raw mut (*__other).__begin_);
        swap_usize(&raw mut (*this).__cap_, &raw mut (*__other).__cap_);
        swap_usize(&raw mut (*this).__size_, &raw mut (*__other).__size_);
    }
}

impl __split_buffer_size_layout_5f25 {
    #[inline]
    pub unsafe fn __swap_without_allocator(this: *mut Self, __other: *mut Self) {
        swap_Expression_ptr_ptr(&raw mut (*this).__front_cap_, &raw mut (*__other).__front_cap_);
        swap_Expression_ptr_ptr(&raw mut (*this).__begin_, &raw mut (*__other).__begin_);
        swap_usize(&raw mut (*this).__cap_, &raw mut (*__other).__cap_);
        swap_usize(&raw mut (*this).__size_, &raw mut (*__other).__size_);
    }
}

impl __split_buffer_size_layout_bb28 {
    #[inline]
    pub unsafe fn __swap_without_allocator(this: *mut Self, __other: *mut Self) {
        swap_Node_ptr_ptr(&raw mut (*this).__front_cap_, &raw mut (*__other).__front_cap_);
        swap_Node_ptr_ptr(&raw mut (*this).__begin_, &raw mut (*__other).__begin_);
        swap_usize(&raw mut (*this).__cap_, &raw mut (*__other).__cap_);
        swap_usize(&raw mut (*this).__size_, &raw mut (*__other).__size_);
    }
}

impl __split_buffer_size_layout_7e84 {
    #[inline]
    pub unsafe fn __swap_without_allocator(this: *mut Self, __other: *mut Self) {
        swap_Statement_ptr_ptr(&raw mut (*this).__front_cap_, &raw mut (*__other).__front_cap_);
        swap_Statement_ptr_ptr(&raw mut (*this).__begin_, &raw mut (*__other).__begin_);
        swap_usize(&raw mut (*this).__cap_, &raw mut (*__other).__cap_);
        swap_usize(&raw mut (*this).__size_, &raw mut (*__other).__size_);
    }
}

impl __split_buffer_size_layout_cb09 {
    #[inline]
    pub unsafe fn __swap_without_allocator(this: *mut Self, __other: *mut Self) {
        swap_SwitchCase_ptr_ptr(&raw mut (*this).__front_cap_, &raw mut (*__other).__front_cap_);
        swap_SwitchCase_ptr_ptr(&raw mut (*this).__begin_, &raw mut (*__other).__begin_);
        swap_usize(&raw mut (*this).__cap_, &raw mut (*__other).__cap_);
        swap_usize(&raw mut (*this).__size_, &raw mut (*__other).__size_);
    }
}

impl __split_buffer_size_layout_9e88 {
    #[inline]
    pub unsafe fn __swap_without_allocator(this: *mut Self, __other: *mut Self) {
        swap_usize_ptr(&raw mut (*this).__front_cap_, &raw mut (*__other).__front_cap_);
        swap_usize_ptr(&raw mut (*this).__begin_, &raw mut (*__other).__begin_);
        swap_usize(&raw mut (*this).__cap_, &raw mut (*__other).__cap_);
        swap_usize(&raw mut (*this).__size_, &raw mut (*__other).__size_);
    }
}

impl __split_buffer_size_layout_0531 {
    #[inline]
    pub unsafe fn __swap_layouts(
        this: *mut Self,
        __begin: *mut *mut GenReturnOverride_Accessor,
        __size: *mut usize,
        __capacity: *mut usize,
    ) {
        swap_Accessor_ptr(&raw mut (*this).__begin_, __begin);
        swap_usize(&raw mut (*this).__size_, __size);
        swap_usize(&raw mut (*this).__cap_, __capacity);
    }
}

impl __split_buffer_size_layout_d14b {
    #[inline]
    pub unsafe fn __swap_layouts(
        this: *mut Self,
        __begin: *mut *mut CodeGen_BooleanMethodCall_Candidate,
        __size: *mut usize,
        __capacity: *mut usize,
    ) {
        swap_Candidate_ptr(&raw mut (*this).__begin_, __begin);
        swap_usize(&raw mut (*this).__size_, __size);
        swap_usize(&raw mut (*this).__cap_, __capacity);
    }
}

impl __split_buffer_size_layout_88dc {
    #[inline]
    pub unsafe fn __swap_layouts(
        this: *mut Self,
        __begin: *mut *mut GenReturnOverride_Receiver,
        __size: *mut usize,
        __capacity: *mut usize,
    ) {
        swap_Receiver_ptr(&raw mut (*this).__begin_, __begin);
        swap_usize(&raw mut (*this).__size_, __size);
        swap_usize(&raw mut (*this).__cap_, __capacity);
    }
}

impl __split_buffer_size_layout_cc84 {
    #[inline]
    pub unsafe fn __swap_layouts(
        this: *mut Self,
        __begin: *mut *mut *const ViewInfo,
        __size: *mut usize,
        __capacity: *mut usize,
    ) {
        swap_ViewInfo_ptr_ptr(&raw mut (*this).__begin_, __begin);
        swap_usize(&raw mut (*this).__size_, __size);
        swap_usize(&raw mut (*this).__cap_, __capacity);
    }
}

impl __split_buffer_size_layout_010d {
    #[inline]
    pub unsafe fn __swap_layouts(
        this: *mut Self,
        __begin: *mut *mut *const BuiltinGlobal,
        __size: *mut usize,
        __capacity: *mut usize,
    ) {
        swap_BuiltinGlobal_ptr_ptr(&raw mut (*this).__begin_, __begin);
        swap_usize(&raw mut (*this).__size_, __size);
        swap_usize(&raw mut (*this).__cap_, __capacity);
    }
}

impl __split_buffer_size_layout_9627 {
    #[inline]
    pub unsafe fn __swap_layouts(
        this: *mut Self,
        __begin: *mut *mut *const Component,
        __size: *mut usize,
        __capacity: *mut usize,
    ) {
        swap_Component_ptr_ptr(&raw mut (*this).__begin_, __begin);
        swap_usize(&raw mut (*this).__size_, __size);
        swap_usize(&raw mut (*this).__cap_, __capacity);
    }
}

impl __split_buffer_size_layout_9da5 {
    #[inline]
    pub unsafe fn __swap_layouts(
        this: *mut Self,
        __begin: *mut *mut *const KnownKey,
        __size: *mut usize,
        __capacity: *mut usize,
    ) {
        swap_KnownKey_ptr_ptr(&raw mut (*this).__begin_, __begin);
        swap_usize(&raw mut (*this).__size_, __size);
        swap_usize(&raw mut (*this).__cap_, __capacity);
    }
}

impl __split_buffer_size_layout_1db3 {
    #[inline]
    pub unsafe fn __swap_layouts(
        this: *mut Self,
        __begin: *mut *mut *const PrivateName,
        __size: *mut usize,
        __capacity: *mut usize,
    ) {
        swap_PrivateName_ptr_ptr(&raw mut (*this).__begin_, __begin);
        swap_usize(&raw mut (*this).__size_, __size);
        swap_usize(&raw mut (*this).__cap_, __capacity);
    }
}

impl __split_buffer_size_layout_285a {
    #[inline]
    pub unsafe fn __swap_layouts(
        this: *mut Self,
        __begin: *mut *mut *const Program,
        __size: *mut usize,
        __capacity: *mut usize,
    ) {
        swap_Program_ptr_ptr(&raw mut (*this).__begin_, __begin);
        swap_usize(&raw mut (*this).__size_, __size);
        swap_usize(&raw mut (*this).__cap_, __capacity);
    }
}

impl __split_buffer_size_layout_66ed {
    #[inline]
    pub unsafe fn __swap_layouts(
        this: *mut Self,
        __begin: *mut *mut *const Variable,
        __size: *mut usize,
        __capacity: *mut usize,
    ) {
        swap_Variable_ptr_ptr(&raw mut (*this).__begin_, __begin);
        swap_usize(&raw mut (*this).__size_, __size);
        swap_usize(&raw mut (*this).__cap_, __capacity);
    }
}

impl __split_buffer_size_layout_5c62 {
    #[inline]
    pub unsafe fn __swap_layouts(
        this: *mut Self,
        __begin: *mut *mut ExpressionSimplifier_Slot,
        __size: *mut usize,
        __capacity: *mut usize,
    ) {
        __Cr_swap_Slot_ptr_Slot_ptr_ref_Slot_ptr_ref_41_63027(&raw mut (*this).__begin_, __begin);
        swap_usize(&raw mut (*this).__size_, __size);
        swap_usize(&raw mut (*this).__cap_, __capacity);
    }
}

impl __split_buffer_size_layout_54be {
    #[inline]
    pub unsafe fn __swap_layouts(this: *mut Self, __begin: *mut *mut Hit, __size: *mut usize, __capacity: *mut usize) {
        swap_Hit_ptr(&raw mut (*this).__begin_, __begin);
        swap_usize(&raw mut (*this).__size_, __size);
        swap_usize(&raw mut (*this).__cap_, __capacity);
    }
}

impl __split_buffer_size_layout_9cc0 {
    #[inline]
    pub unsafe fn __swap_layouts(
        this: *mut Self,
        __begin: *mut *mut HostObject,
        __size: *mut usize,
        __capacity: *mut usize,
    ) {
        swap_HostObject_ptr(&raw mut (*this).__begin_, __begin);
        swap_usize(&raw mut (*this).__size_, __size);
        swap_usize(&raw mut (*this).__cap_, __capacity);
    }
}

impl __split_buffer_size_layout_d8f2 {
    #[inline]
    pub unsafe fn __swap_layouts(
        this: *mut Self,
        __begin: *mut *mut Param,
        __size: *mut usize,
        __capacity: *mut usize,
    ) {
        swap_Param_ptr(&raw mut (*this).__begin_, __begin);
        swap_usize(&raw mut (*this).__size_, __size);
        swap_usize(&raw mut (*this).__cap_, __capacity);
    }
}

impl __split_buffer_size_layout_916b {
    #[inline]
    pub unsafe fn __swap_layouts(
        this: *mut Self,
        __begin: *mut *mut RarityState_Entry,
        __size: *mut usize,
        __capacity: *mut usize,
    ) {
        swap_Entry_ptr(&raw mut (*this).__begin_, __begin);
        swap_usize(&raw mut (*this).__size_, __size);
        swap_usize(&raw mut (*this).__cap_, __capacity);
    }
}

impl __split_buffer_size_layout_adc0 {
    #[inline]
    pub unsafe fn __swap_layouts(this: *mut Self, __begin: *mut *mut Rule, __size: *mut usize, __capacity: *mut usize) {
        swap_Rule_ptr(&raw mut (*this).__begin_, __begin);
        swap_usize(&raw mut (*this).__size_, __size);
        swap_usize(&raw mut (*this).__cap_, __capacity);
    }
}

impl __split_buffer_size_layout_a088 {
    #[inline]
    pub unsafe fn __swap_layouts(
        this: *mut Self,
        __begin: *mut *mut ViewInfo,
        __size: *mut usize,
        __capacity: *mut usize,
    ) {
        swap_ViewInfo_ptr(&raw mut (*this).__begin_, __begin);
        swap_usize(&raw mut (*this).__size_, __size);
        swap_usize(&raw mut (*this).__cap_, __capacity);
    }
}

impl __split_buffer_size_layout_c23a {
    #[inline]
    pub unsafe fn __swap_layouts(
        this: *mut Self,
        __begin: *mut *mut WasmBuilder_Global,
        __size: *mut usize,
        __capacity: *mut usize,
    ) {
        swap_Global_ptr(&raw mut (*this).__begin_, __begin);
        swap_usize(&raw mut (*this).__size_, __size);
        swap_usize(&raw mut (*this).__cap_, __capacity);
    }
}

impl __split_buffer_size_layout_74ff {
    #[inline]
    pub unsafe fn __swap_layouts(
        this: *mut Self,
        __begin: *mut *mut Builder_MemberSlot,
        __size: *mut usize,
        __capacity: *mut usize,
    ) {
        swap_MemberSlot_ptr(&raw mut (*this).__begin_, __begin);
        swap_usize(&raw mut (*this).__size_, __size);
        swap_usize(&raw mut (*this).__cap_, __capacity);
    }
}

impl __split_buffer_size_layout_2d31 {
    #[inline]
    pub unsafe fn __swap_layouts(
        this: *mut Self,
        __begin: *mut *mut Builder_Slot,
        __size: *mut usize,
        __capacity: *mut usize,
    ) {
        __Cr_swap_Slot_ptr_Slot_ptr_ref_Slot_ptr_ref_41_684ae(&raw mut (*this).__begin_, __begin);
        swap_usize(&raw mut (*this).__size_, __size);
        swap_usize(&raw mut (*this).__cap_, __capacity);
    }
}

impl __split_buffer_size_layout_ece6 {
    #[inline]
    pub unsafe fn __swap_layouts(
        this: *mut Self,
        __begin: *mut *mut BuiltinFunction,
        __size: *mut usize,
        __capacity: *mut usize,
    ) {
        swap_BuiltinFunction_ptr(&raw mut (*this).__begin_, __begin);
        swap_usize(&raw mut (*this).__size_, __size);
        swap_usize(&raw mut (*this).__cap_, __capacity);
    }
}

impl __split_buffer_size_layout_ac33 {
    #[inline]
    pub unsafe fn __swap_layouts(
        this: *mut Self,
        __begin: *mut *mut BuiltinGlobal,
        __size: *mut usize,
        __capacity: *mut usize,
    ) {
        swap_BuiltinGlobal_ptr(&raw mut (*this).__begin_, __begin);
        swap_usize(&raw mut (*this).__size_, __size);
        swap_usize(&raw mut (*this).__cap_, __capacity);
    }
}

impl __split_buffer_size_layout_7f9a {
    #[inline]
    pub unsafe fn __swap_layouts(
        this: *mut Self,
        __begin: *mut *mut BuiltinType,
        __size: *mut usize,
        __capacity: *mut usize,
    ) {
        swap_BuiltinType_ptr(&raw mut (*this).__begin_, __begin);
        swap_usize(&raw mut (*this).__size_, __size);
        swap_usize(&raw mut (*this).__cap_, __capacity);
    }
}

impl __split_buffer_size_layout_8342 {
    #[inline]
    pub unsafe fn __swap_layouts(
        this: *mut Self,
        __begin: *mut *mut CaptureTrigger,
        __size: *mut usize,
        __capacity: *mut usize,
    ) {
        swap_CaptureTrigger_ptr(&raw mut (*this).__begin_, __begin);
        swap_usize(&raw mut (*this).__size_, __size);
        swap_usize(&raw mut (*this).__cap_, __capacity);
    }
}

impl __split_buffer_size_layout_e214 {
    #[inline]
    pub unsafe fn __swap_layouts(
        this: *mut Self,
        __begin: *mut *mut ClassMemberPlan_Member,
        __size: *mut usize,
        __capacity: *mut usize,
    ) {
        swap_Member_ptr(&raw mut (*this).__begin_, __begin);
        swap_usize(&raw mut (*this).__size_, __size);
        swap_usize(&raw mut (*this).__cap_, __capacity);
    }
}

impl __split_buffer_size_layout_8802 {
    #[inline]
    pub unsafe fn __swap_layouts(
        this: *mut Self,
        __begin: *mut *mut CoverageMap_Region,
        __size: *mut usize,
        __capacity: *mut usize,
    ) {
        swap_Region_ptr(&raw mut (*this).__begin_, __begin);
        swap_usize(&raw mut (*this).__size_, __size);
        swap_usize(&raw mut (*this).__cap_, __capacity);
    }
}

impl __split_buffer_size_layout_14d6 {
    #[inline]
    pub unsafe fn __swap_layouts(
        this: *mut Self,
        __begin: *mut *mut CoverageMap_WatchRun,
        __size: *mut usize,
        __capacity: *mut usize,
    ) {
        swap_WatchRun_ptr(&raw mut (*this).__begin_, __begin);
        swap_usize(&raw mut (*this).__size_, __size);
        swap_usize(&raw mut (*this).__cap_, __capacity);
    }
}

impl __split_buffer_size_layout_5f45 {
    #[inline]
    pub unsafe fn __swap_layouts(
        this: *mut Self,
        __begin: *mut *mut DiscoveredApi,
        __size: *mut usize,
        __capacity: *mut usize,
    ) {
        swap_DiscoveredApi_ptr(&raw mut (*this).__begin_, __begin);
        swap_usize(&raw mut (*this).__size_, __size);
        swap_usize(&raw mut (*this).__cap_, __capacity);
    }
}

impl __split_buffer_size_layout_eda0 {
    #[inline]
    pub unsafe fn __swap_layouts(
        this: *mut Self,
        __begin: *mut *mut DiscoveredMember,
        __size: *mut usize,
        __capacity: *mut usize,
    ) {
        swap_DiscoveredMember_ptr(&raw mut (*this).__begin_, __begin);
        swap_usize(&raw mut (*this).__size_, __size);
        swap_usize(&raw mut (*this).__cap_, __capacity);
    }
}

impl __split_buffer_size_layout_fee3 {
    #[inline]
    pub unsafe fn __swap_layouts(
        this: *mut Self,
        __begin: *mut *mut EnumList,
        __size: *mut usize,
        __capacity: *mut usize,
    ) {
        swap_EnumList_ptr(&raw mut (*this).__begin_, __begin);
        swap_usize(&raw mut (*this).__size_, __size);
        swap_usize(&raw mut (*this).__cap_, __capacity);
    }
}

impl __split_buffer_size_layout_4d7e {
    #[inline]
    pub unsafe fn __swap_layouts(
        this: *mut Self,
        __begin: *mut *mut Environment_DiscoveredSignatureEntry,
        __size: *mut usize,
        __capacity: *mut usize,
    ) {
        swap_DiscoveredSignatureEntry_ptr(&raw mut (*this).__begin_, __begin);
        swap_usize(&raw mut (*this).__size_, __size);
        swap_usize(&raw mut (*this).__cap_, __capacity);
    }
}

impl __split_buffer_size_layout_6685 {
    #[inline]
    pub unsafe fn __swap_layouts(
        this: *mut Self,
        __begin: *mut *mut ExploreArg,
        __size: *mut usize,
        __capacity: *mut usize,
    ) {
        swap_ExploreArg_ptr(&raw mut (*this).__begin_, __begin);
        swap_usize(&raw mut (*this).__size_, __size);
        swap_usize(&raw mut (*this).__cap_, __capacity);
    }
}

impl __split_buffer_size_layout_42d0 {
    #[inline]
    pub unsafe fn __swap_layouts(
        this: *mut Self,
        __begin: *mut *mut ExploreProbe,
        __size: *mut usize,
        __capacity: *mut usize,
    ) {
        swap_ExploreProbe_ptr(&raw mut (*this).__begin_, __begin);
        swap_usize(&raw mut (*this).__size_, __size);
        swap_usize(&raw mut (*this).__cap_, __capacity);
    }
}

impl __split_buffer_size_layout_750e {
    #[inline]
    pub unsafe fn __swap_layouts(
        this: *mut Self,
        __begin: *mut *mut Fuzzer_TargetFlagEntry,
        __size: *mut usize,
        __capacity: *mut usize,
    ) {
        swap_TargetFlagEntry_ptr(&raw mut (*this).__begin_, __begin);
        swap_usize(&raw mut (*this).__size_, __size);
        swap_usize(&raw mut (*this).__cap_, __capacity);
    }
}

impl __split_buffer_size_layout_4347 {
    #[inline]
    pub unsafe fn __swap_layouts(
        this: *mut Self,
        __begin: *mut *mut GenContext,
        __size: *mut usize,
        __capacity: *mut usize,
    ) {
        swap_GenContext_ptr(&raw mut (*this).__begin_, __begin);
        swap_usize(&raw mut (*this).__size_, __size);
        swap_usize(&raw mut (*this).__cap_, __capacity);
    }
}

impl __split_buffer_size_layout_0377 {
    #[inline]
    pub unsafe fn __swap_layouts(
        this: *mut Self,
        __begin: *mut *mut *mut Generator,
        __size: *mut usize,
        __capacity: *mut usize,
    ) {
        swap_Generator_ptr_ptr(&raw mut (*this).__begin_, __begin);
        swap_usize(&raw mut (*this).__size_, __size);
        swap_usize(&raw mut (*this).__cap_, __capacity);
    }
}

impl __split_buffer_size_layout_344a {
    #[inline]
    pub unsafe fn __swap_layouts(
        this: *mut Self,
        __begin: *mut *mut JsType,
        __size: *mut usize,
        __capacity: *mut usize,
    ) {
        swap_JsType_ptr(&raw mut (*this).__begin_, __begin);
        swap_usize(&raw mut (*this).__size_, __size);
        swap_usize(&raw mut (*this).__cap_, __capacity);
    }
}

impl __split_buffer_size_layout_9c88 {
    #[inline]
    pub unsafe fn __swap_layouts(
        this: *mut Self,
        __begin: *mut *mut JsonValue,
        __size: *mut usize,
        __capacity: *mut usize,
    ) {
        swap_JsonValue_ptr(&raw mut (*this).__begin_, __begin);
        swap_usize(&raw mut (*this).__size_, __size);
        swap_usize(&raw mut (*this).__cap_, __capacity);
    }
}

impl __split_buffer_size_layout_a836 {
    #[inline]
    pub unsafe fn __swap_layouts(
        this: *mut Self,
        __begin: *mut *mut KnownKey,
        __size: *mut usize,
        __capacity: *mut usize,
    ) {
        swap_KnownKey_ptr(&raw mut (*this).__begin_, __begin);
        swap_usize(&raw mut (*this).__size_, __size);
        swap_usize(&raw mut (*this).__cap_, __capacity);
    }
}

impl __split_buffer_size_layout_f287 {
    #[inline]
    pub unsafe fn __swap_layouts(
        this: *mut Self,
        __begin: *mut *mut *mut Mutator,
        __size: *mut usize,
        __capacity: *mut usize,
    ) {
        swap_Mutator_ptr_ptr(&raw mut (*this).__begin_, __begin);
        swap_usize(&raw mut (*this).__size_, __size);
        swap_usize(&raw mut (*this).__cap_, __capacity);
    }
}

impl __split_buffer_size_layout_dd37 {
    #[inline]
    pub unsafe fn __swap_layouts(
        this: *mut Self,
        __begin: *mut *mut OptionsBag,
        __size: *mut usize,
        __capacity: *mut usize,
    ) {
        swap_OptionsBag_ptr(&raw mut (*this).__begin_, __begin);
        swap_usize(&raw mut (*this).__size_, __size);
        swap_usize(&raw mut (*this).__cap_, __capacity);
    }
}

impl __split_buffer_size_layout_d69d {
    #[inline]
    pub unsafe fn __swap_layouts(
        this: *mut Self,
        __begin: *mut *mut PrivateName,
        __size: *mut usize,
        __capacity: *mut usize,
    ) {
        swap_PrivateName_ptr(&raw mut (*this).__begin_, __begin);
        swap_usize(&raw mut (*this).__size_, __size);
        swap_usize(&raw mut (*this).__cap_, __capacity);
    }
}

impl __split_buffer_size_layout_f472 {
    #[inline]
    pub unsafe fn __swap_layouts(
        this: *mut Self,
        __begin: *mut *mut *mut Reducer,
        __size: *mut usize,
        __capacity: *mut usize,
    ) {
        swap_Reducer_ptr_ptr(&raw mut (*this).__begin_, __begin);
        swap_usize(&raw mut (*this).__size_, __size);
        swap_usize(&raw mut (*this).__cap_, __capacity);
    }
}

impl __split_buffer_size_layout_993c {
    #[inline]
    pub unsafe fn __swap_layouts(
        this: *mut Self,
        __begin: *mut *mut *mut Tunable,
        __size: *mut usize,
        __capacity: *mut usize,
    ) {
        swap_Tunable_ptr_ptr(&raw mut (*this).__begin_, __begin);
        swap_usize(&raw mut (*this).__size_, __size);
        swap_usize(&raw mut (*this).__cap_, __capacity);
    }
}

impl __split_buffer_size_layout_87be {
    #[inline]
    pub unsafe fn __swap_layouts(
        this: *mut Self,
        __begin: *mut *mut Variable,
        __size: *mut usize,
        __capacity: *mut usize,
    ) {
        swap_Variable_ptr(&raw mut (*this).__begin_, __begin);
        swap_usize(&raw mut (*this).__size_, __size);
        swap_usize(&raw mut (*this).__cap_, __capacity);
    }
}

impl __split_buffer_size_layout_66af {
    #[inline]
    pub unsafe fn __swap_layouts(
        this: *mut Self,
        __begin: *mut *mut WasmSignature,
        __size: *mut usize,
        __capacity: *mut usize,
    ) {
        swap_WasmSignature_ptr(&raw mut (*this).__begin_, __begin);
        swap_usize(&raw mut (*this).__size_, __size);
        swap_usize(&raw mut (*this).__cap_, __capacity);
    }
}

impl __split_buffer_size_layout_ae06 {
    #[inline]
    pub unsafe fn __swap_layouts(
        this: *mut Self,
        __begin: *mut *mut WasmType,
        __size: *mut usize,
        __capacity: *mut usize,
    ) {
        swap_WasmType_ptr(&raw mut (*this).__begin_, __begin);
        swap_usize(&raw mut (*this).__size_, __size);
        swap_usize(&raw mut (*this).__cap_, __capacity);
    }
}

impl __split_buffer_size_layout_8a17 {
    #[inline]
    pub unsafe fn __swap_layouts(
        this: *mut Self,
        __begin: *mut *mut Arena_Destructor,
        __size: *mut usize,
        __capacity: *mut usize,
    ) {
        swap_Destructor_ptr(&raw mut (*this).__begin_, __begin);
        swap_usize(&raw mut (*this).__size_, __size);
        swap_usize(&raw mut (*this).__cap_, __capacity);
    }
}

impl __split_buffer_size_layout_c989 {
    #[inline]
    pub unsafe fn __swap_layouts(
        this: *mut Self,
        __begin: *mut *mut Arena_Segment,
        __size: *mut usize,
        __capacity: *mut usize,
    ) {
        swap_Segment_ptr(&raw mut (*this).__begin_, __begin);
        swap_usize(&raw mut (*this).__size_, __size);
        swap_usize(&raw mut (*this).__cap_, __capacity);
    }
}

impl __split_buffer_size_layout_ad73 {
    #[inline]
    pub unsafe fn __swap_layouts(
        this: *mut Self,
        __begin: *mut *mut *mut Binding,
        __size: *mut usize,
        __capacity: *mut usize,
    ) {
        swap_Binding_ptr_ptr(&raw mut (*this).__begin_, __begin);
        swap_usize(&raw mut (*this).__size_, __size);
        swap_usize(&raw mut (*this).__cap_, __capacity);
    }
}

impl __split_buffer_size_layout_5f25 {
    #[inline]
    pub unsafe fn __swap_layouts(
        this: *mut Self,
        __begin: *mut *mut *mut Expression,
        __size: *mut usize,
        __capacity: *mut usize,
    ) {
        swap_Expression_ptr_ptr(&raw mut (*this).__begin_, __begin);
        swap_usize(&raw mut (*this).__size_, __size);
        swap_usize(&raw mut (*this).__cap_, __capacity);
    }
}

impl __split_buffer_size_layout_d97b {
    #[inline]
    pub unsafe fn __swap_layouts(
        this: *mut Self,
        __begin: *mut *mut *mut Identifier,
        __size: *mut usize,
        __capacity: *mut usize,
    ) {
        swap_Identifier_ptr_ptr(&raw mut (*this).__begin_, __begin);
        swap_usize(&raw mut (*this).__size_, __size);
        swap_usize(&raw mut (*this).__cap_, __capacity);
    }
}

impl __split_buffer_size_layout_bb28 {
    #[inline]
    pub unsafe fn __swap_layouts(
        this: *mut Self,
        __begin: *mut *mut *mut Node,
        __size: *mut usize,
        __capacity: *mut usize,
    ) {
        swap_Node_ptr_ptr(&raw mut (*this).__begin_, __begin);
        swap_usize(&raw mut (*this).__size_, __size);
        swap_usize(&raw mut (*this).__cap_, __capacity);
    }
}

impl __split_buffer_size_layout_82e6 {
    #[inline]
    pub unsafe fn __swap_layouts(
        this: *mut Self,
        __begin: *mut *mut NodeSpan,
        __size: *mut usize,
        __capacity: *mut usize,
    ) {
        swap_NodeSpan_ptr(&raw mut (*this).__begin_, __begin);
        swap_usize(&raw mut (*this).__size_, __size);
        swap_usize(&raw mut (*this).__cap_, __capacity);
    }
}

impl __split_buffer_size_layout_0d99 {
    #[inline]
    pub unsafe fn __swap_layouts(
        this: *mut Self,
        __begin: *mut *mut Parser_FunctionState,
        __size: *mut usize,
        __capacity: *mut usize,
    ) {
        swap_FunctionState_ptr(&raw mut (*this).__begin_, __begin);
        swap_usize(&raw mut (*this).__size_, __size);
        swap_usize(&raw mut (*this).__cap_, __capacity);
    }
}

impl __split_buffer_size_layout_4457 {
    #[inline]
    pub unsafe fn __swap_layouts(
        this: *mut Self,
        __begin: *mut *mut *mut Scope,
        __size: *mut usize,
        __capacity: *mut usize,
    ) {
        swap_Scope_ptr_ptr(&raw mut (*this).__begin_, __begin);
        swap_usize(&raw mut (*this).__size_, __size);
        swap_usize(&raw mut (*this).__cap_, __capacity);
    }
}

impl __split_buffer_size_layout_4b4a {
    #[inline]
    pub unsafe fn __swap_layouts(
        this: *mut Self,
        __begin: *mut *mut ScopeBuilder_AnnexBFunction,
        __size: *mut usize,
        __capacity: *mut usize,
    ) {
        swap_AnnexBFunction_ptr(&raw mut (*this).__begin_, __begin);
        swap_usize(&raw mut (*this).__size_, __size);
        swap_usize(&raw mut (*this).__cap_, __capacity);
    }
}

impl __split_buffer_size_layout_8968 {
    #[inline]
    pub unsafe fn __swap_layouts(
        this: *mut Self,
        __begin: *mut *mut ScopeBuilder_PendingReference,
        __size: *mut usize,
        __capacity: *mut usize,
    ) {
        swap_PendingReference_ptr(&raw mut (*this).__begin_, __begin);
        swap_usize(&raw mut (*this).__size_, __size);
        swap_usize(&raw mut (*this).__cap_, __capacity);
    }
}

impl __split_buffer_size_layout_7e84 {
    #[inline]
    pub unsafe fn __swap_layouts(
        this: *mut Self,
        __begin: *mut *mut *mut Statement,
        __size: *mut usize,
        __capacity: *mut usize,
    ) {
        swap_Statement_ptr_ptr(&raw mut (*this).__begin_, __begin);
        swap_usize(&raw mut (*this).__size_, __size);
        swap_usize(&raw mut (*this).__cap_, __capacity);
    }
}

impl __split_buffer_size_layout_cb09 {
    #[inline]
    pub unsafe fn __swap_layouts(
        this: *mut Self,
        __begin: *mut *mut *mut SwitchCase,
        __size: *mut usize,
        __capacity: *mut usize,
    ) {
        swap_SwitchCase_ptr_ptr(&raw mut (*this).__begin_, __begin);
        swap_usize(&raw mut (*this).__size_, __size);
        swap_usize(&raw mut (*this).__cap_, __capacity);
    }
}

impl __split_buffer_size_layout_ebe3 {
    #[inline]
    pub unsafe fn __swap_layouts(
        this: *mut Self,
        __begin: *mut *mut *mut TemplateElement,
        __size: *mut usize,
        __capacity: *mut usize,
    ) {
        swap_TemplateElement_ptr_ptr(&raw mut (*this).__begin_, __begin);
        swap_usize(&raw mut (*this).__size_, __size);
        swap_usize(&raw mut (*this).__cap_, __capacity);
    }
}

impl __split_buffer_size_layout_cfdf {
    #[inline]
    pub unsafe fn __swap_layouts(
        this: *mut Self,
        __begin: *mut *mut *mut VariableDeclarator,
        __size: *mut usize,
        __capacity: *mut usize,
    ) {
        swap_VariableDeclarator_ptr_ptr(&raw mut (*this).__begin_, __begin);
        swap_usize(&raw mut (*this).__size_, __size);
        swap_usize(&raw mut (*this).__cap_, __capacity);
    }
}

impl __split_buffer_size_layout_331a {
    #[inline]
    pub unsafe fn __swap_layouts(
        this: *mut Self,
        __begin: *mut *mut pair_d135,
        __size: *mut usize,
        __capacity: *mut usize,
    ) {
        swap_1470(&raw mut (*this).__begin_, __begin);
        swap_usize(&raw mut (*this).__size_, __size);
        swap_usize(&raw mut (*this).__cap_, __capacity);
    }
}

impl __split_buffer_size_layout_7087 {
    #[inline]
    pub unsafe fn __swap_layouts(
        this: *mut Self,
        __begin: *mut *mut pair_Slot_Statement_ptr,
        __size: *mut usize,
        __capacity: *mut usize,
    ) {
        swap_pair_Slot_Statement_ptr_ptr(&raw mut (*this).__begin_, __begin);
        swap_usize(&raw mut (*this).__size_, __size);
        swap_usize(&raw mut (*this).__cap_, __capacity);
    }
}

impl __split_buffer_size_layout_b612 {
    #[inline]
    pub unsafe fn __swap_layouts(
        this: *mut Self,
        __begin: *mut *mut pair_string_JsonValue,
        __size: *mut usize,
        __capacity: *mut usize,
    ) {
        swap_pair_string_JsonValue_ptr(&raw mut (*this).__begin_, __begin);
        swap_usize(&raw mut (*this).__size_, __size);
        swap_usize(&raw mut (*this).__cap_, __capacity);
    }
}

impl __split_buffer_size_layout_982e {
    #[inline]
    pub unsafe fn __swap_layouts(
        this: *mut Self,
        __begin: *mut *mut pair_string_view_bool,
        __size: *mut usize,
        __capacity: *mut usize,
    ) {
        swap_pair_string_view_bool_ptr(&raw mut (*this).__begin_, __begin);
        swap_usize(&raw mut (*this).__size_, __size);
        swap_usize(&raw mut (*this).__cap_, __capacity);
    }
}

impl __split_buffer_size_layout_5696 {
    #[inline]
    pub unsafe fn __swap_layouts(
        this: *mut Self,
        __begin: *mut *mut pair_string_view_i32,
        __size: *mut usize,
        __capacity: *mut usize,
    ) {
        swap_pair_string_view_i32_ptr(&raw mut (*this).__begin_, __begin);
        swap_usize(&raw mut (*this).__size_, __size);
        swap_usize(&raw mut (*this).__cap_, __capacity);
    }
}

impl __split_buffer_size_layout_7290 {
    #[inline]
    pub unsafe fn __swap_layouts(
        this: *mut Self,
        __begin: *mut *mut pair_string_view_Expression_ptr,
        __size: *mut usize,
        __capacity: *mut usize,
    ) {
        swap_189d(&raw mut (*this).__begin_, __begin);
        swap_usize(&raw mut (*this).__size_, __size);
        swap_usize(&raw mut (*this).__cap_, __capacity);
    }
}

impl __split_buffer_size_layout_0165 {
    #[inline]
    pub unsafe fn __swap_layouts(
        this: *mut Self,
        __begin: *mut *mut pair_u32_f64,
        __size: *mut usize,
        __capacity: *mut usize,
    ) {
        swap_pair_u32_f64_ptr(&raw mut (*this).__begin_, __begin);
        swap_usize(&raw mut (*this).__size_, __size);
        swap_usize(&raw mut (*this).__cap_, __capacity);
    }
}

impl __split_buffer_size_layout_8845 {
    #[inline]
    pub unsafe fn __swap_layouts(
        this: *mut Self,
        __begin: *mut *mut ProgramPtr,
        __size: *mut usize,
        __capacity: *mut usize,
    ) {
        swap_ProgramPtr_ptr(&raw mut (*this).__begin_, __begin);
        swap_usize(&raw mut (*this).__size_, __size);
        swap_usize(&raw mut (*this).__cap_, __capacity);
    }
}

impl __split_buffer_size_layout_b7b8 {
    #[inline]
    pub unsafe fn __swap_layouts(
        this: *mut Self,
        __begin: *mut *mut thread,
        __size: *mut usize,
        __capacity: *mut usize,
    ) {
        swap_thread_ptr(&raw mut (*this).__begin_, __begin);
        swap_usize(&raw mut (*this).__size_, __size);
        swap_usize(&raw mut (*this).__cap_, __capacity);
    }
}

impl __split_buffer_size_layout_29ac {
    #[inline]
    pub unsafe fn __swap_layouts(
        this: *mut Self,
        __begin: *mut *mut unique_ptr_Generator,
        __size: *mut usize,
        __capacity: *mut usize,
    ) {
        swap_unique_ptr_Generator_ptr(&raw mut (*this).__begin_, __begin);
        swap_usize(&raw mut (*this).__size_, __size);
        swap_usize(&raw mut (*this).__cap_, __capacity);
    }
}

impl __split_buffer_size_layout_e771 {
    #[inline]
    pub unsafe fn __swap_layouts(
        this: *mut Self,
        __begin: *mut *mut unique_ptr_Mutator,
        __size: *mut usize,
        __capacity: *mut usize,
    ) {
        swap_unique_ptr_Mutator_ptr(&raw mut (*this).__begin_, __begin);
        swap_usize(&raw mut (*this).__size_, __size);
        swap_usize(&raw mut (*this).__cap_, __capacity);
    }
}

impl __split_buffer_size_layout_2a23 {
    #[inline]
    pub unsafe fn __swap_layouts(
        this: *mut Self,
        __begin: *mut *mut unique_ptr_Reducer,
        __size: *mut usize,
        __capacity: *mut usize,
    ) {
        swap_unique_ptr_Reducer_ptr(&raw mut (*this).__begin_, __begin);
        swap_usize(&raw mut (*this).__size_, __size);
        swap_usize(&raw mut (*this).__cap_, __capacity);
    }
}

impl __split_buffer_size_layout_c8be {
    #[inline]
    pub unsafe fn __swap_layouts(
        this: *mut Self,
        __begin: *mut *mut unique_ptr_Worker,
        __size: *mut usize,
        __capacity: *mut usize,
    ) {
        swap_unique_ptr_Worker_ptr(&raw mut (*this).__begin_, __begin);
        swap_usize(&raw mut (*this).__size_, __size);
        swap_usize(&raw mut (*this).__cap_, __capacity);
    }
}

impl __split_buffer_size_layout_7b72 {
    #[inline]
    pub unsafe fn __swap_layouts(
        this: *mut Self,
        __begin: *mut *mut vector_Expression_ptr,
        __size: *mut usize,
        __capacity: *mut usize,
    ) {
        swap_vector_Expression_ptr_ptr(&raw mut (*this).__begin_, __begin);
        swap_usize(&raw mut (*this).__size_, __size);
        swap_usize(&raw mut (*this).__cap_, __capacity);
    }
}

impl __split_buffer_size_layout_114d {
    #[inline]
    pub unsafe fn __swap_layouts(
        this: *mut Self,
        __begin: *mut *mut *mut vector_Statement_ptr,
        __size: *mut usize,
        __capacity: *mut usize,
    ) {
        swap_vector_Statement_ptr_ptr_ptr(&raw mut (*this).__begin_, __begin);
        swap_usize(&raw mut (*this).__size_, __size);
        swap_usize(&raw mut (*this).__cap_, __capacity);
    }
}

impl __split_buffer_size_layout_5900 {
    #[inline]
    pub unsafe fn __swap_layouts(
        this: *mut Self,
        __begin: *mut *mut vector_Statement_ptr,
        __size: *mut usize,
        __capacity: *mut usize,
    ) {
        swap_vector_Statement_ptr_ptr(&raw mut (*this).__begin_, __begin);
        swap_usize(&raw mut (*this).__size_, __size);
        swap_usize(&raw mut (*this).__cap_, __capacity);
    }
}

impl __split_buffer_size_layout_41bc {
    #[inline]
    pub unsafe fn __swap_layouts(
        this: *mut Self,
        __begin: *mut *mut vector_usize,
        __size: *mut usize,
        __capacity: *mut usize,
    ) {
        swap_vector_usize_ptr(&raw mut (*this).__begin_, __begin);
        swap_usize(&raw mut (*this).__size_, __size);
        swap_usize(&raw mut (*this).__cap_, __capacity);
    }
}

impl __split_buffer_size_layout_0531 {
    #[inline]
    pub unsafe fn __relocate(
        this: *mut Self,
        __first: *mut *mut GenReturnOverride_Accessor,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin: *mut GenReturnOverride_Accessor = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last: *mut GenReturnOverride_Accessor = (*__first).add(*__n);
        __uninitialized_allocator_relocate_allocator_Accessor_Accessor_ptr(
            this as *mut allocator_Accessor,
            __to_address_Accessor(*__first),
            __to_address_Accessor(last),
            __to_address_Accessor(new_begin),
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

impl __split_buffer_size_layout_d14b {
    #[inline]
    pub unsafe fn __relocate(
        this: *mut Self,
        __first: *mut *mut CodeGen_BooleanMethodCall_Candidate,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin: *mut CodeGen_BooleanMethodCall_Candidate =
            (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last: *mut CodeGen_BooleanMethodCall_Candidate = (*__first).add(*__n);
        __uninitialized_allocator_relocate_1797(
            this as *mut allocator_Candidate,
            __to_address_Candidate(*__first),
            __to_address_Candidate(last),
            __to_address_Candidate(new_begin),
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

impl __split_buffer_size_layout_88dc {
    #[inline]
    pub unsafe fn __relocate(
        this: *mut Self,
        __first: *mut *mut GenReturnOverride_Receiver,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin: *mut GenReturnOverride_Receiver = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last: *mut GenReturnOverride_Receiver = (*__first).add(*__n);
        __uninitialized_allocator_relocate_allocator_Receiver_Receiver_ptr(
            this as *mut allocator_Receiver,
            __to_address_Receiver(*__first),
            __to_address_Receiver(last),
            __to_address_Receiver(new_begin),
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

impl __split_buffer_size_layout_cc84 {
    #[inline]
    pub unsafe fn __relocate(
        this: *mut Self,
        __first: *mut *mut *const ViewInfo,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin: *mut *const ViewInfo = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last: *mut *const ViewInfo = (*__first).add(*__n);
        __uninitialized_allocator_relocate_ef36(
            this as *mut allocator_const_ViewInfo_ptr,
            __to_address_const_ViewInfo_ptr(*__first),
            __to_address_const_ViewInfo_ptr(last),
            __to_address_const_ViewInfo_ptr(new_begin),
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

impl __split_buffer_size_layout_010d {
    #[inline]
    pub unsafe fn __relocate(
        this: *mut Self,
        __first: *mut *mut *const BuiltinGlobal,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin: *mut *const BuiltinGlobal = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last: *mut *const BuiltinGlobal = (*__first).add(*__n);
        __uninitialized_allocator_relocate_615f(
            this as *mut allocator_const_BuiltinGlobal_ptr,
            __to_address_const_BuiltinGlobal_ptr(*__first),
            __to_address_const_BuiltinGlobal_ptr(last),
            __to_address_const_BuiltinGlobal_ptr(new_begin),
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

impl __split_buffer_size_layout_9627 {
    #[inline]
    pub unsafe fn __relocate(
        this: *mut Self,
        __first: *mut *mut *const Component,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin: *mut *const Component = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last: *mut *const Component = (*__first).add(*__n);
        __uninitialized_allocator_relocate_a895(
            this as *mut allocator_const_Component_ptr,
            __Cr___to_address_const_Component_ptr_Component_ptr_ptr_141_1e8b9(*__first),
            __Cr___to_address_const_Component_ptr_Component_ptr_ptr_141_1e8b9(last),
            __Cr___to_address_const_Component_ptr_Component_ptr_ptr_141_1e8b9(new_begin),
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

impl __split_buffer_size_layout_9da5 {
    #[inline]
    pub unsafe fn __relocate(
        this: *mut Self,
        __first: *mut *mut *const KnownKey,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin: *mut *const KnownKey = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last: *mut *const KnownKey = (*__first).add(*__n);
        __uninitialized_allocator_relocate_d985(
            this as *mut allocator_const_KnownKey_ptr,
            __to_address_const_KnownKey_ptr(*__first),
            __to_address_const_KnownKey_ptr(last),
            __to_address_const_KnownKey_ptr(new_begin),
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

impl __split_buffer_size_layout_1db3 {
    #[inline]
    pub unsafe fn __relocate(
        this: *mut Self,
        __first: *mut *mut *const PrivateName,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin: *mut *const PrivateName = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last: *mut *const PrivateName = (*__first).add(*__n);
        __uninitialized_allocator_relocate_dead(
            this as *mut allocator_const_PrivateName_ptr,
            __to_address_const_PrivateName_ptr(*__first),
            __to_address_const_PrivateName_ptr(last),
            __to_address_const_PrivateName_ptr(new_begin),
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

impl __split_buffer_size_layout_285a {
    #[inline]
    pub unsafe fn __relocate(
        this: *mut Self,
        __first: *mut *mut *const Program,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin: *mut *const Program = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last: *mut *const Program = (*__first).add(*__n);
        __uninitialized_allocator_relocate_aa67(
            this as *mut allocator_const_Program_ptr,
            __to_address_const_Program_ptr(*__first),
            __to_address_const_Program_ptr(last),
            __to_address_const_Program_ptr(new_begin),
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

impl __split_buffer_size_layout_66ed {
    #[inline]
    pub unsafe fn __relocate(
        this: *mut Self,
        __first: *mut *mut *const Variable,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin: *mut *const Variable = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last: *mut *const Variable = (*__first).add(*__n);
        __uninitialized_allocator_relocate_d71a(
            this as *mut allocator_const_Variable_ptr,
            __to_address_const_Variable_ptr(*__first),
            __to_address_const_Variable_ptr(last),
            __to_address_const_Variable_ptr(new_begin),
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

impl __split_buffer_size_layout_5c62 {
    #[inline]
    pub unsafe fn __relocate(
        this: *mut Self,
        __first: *mut *mut ExpressionSimplifier_Slot,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin: *mut ExpressionSimplifier_Slot = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last: *mut ExpressionSimplifier_Slot = (*__first).add(*__n);
        __Cr___uninitialized_allocator_relocate_allocator_Slot_Slot_ptr_allocator_Slot_ref_Slot_ptr_Slot_ptr_Slot_ptr_4_707d7(this as *mut __Cr_allocator_Slot_906d2, __Cr___to_address_Slot_Slot_ptr_141_c55a6(*__first), __Cr___to_address_Slot_Slot_ptr_141_c55a6(last), __Cr___to_address_Slot_Slot_ptr_141_c55a6(new_begin));
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

impl __split_buffer_size_layout_54be {
    #[inline]
    pub unsafe fn __relocate(this: *mut Self, __first: *mut *mut Hit, __n: *mut usize, __capacity: *mut usize) {
        let new_begin: *mut Hit = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last: *mut Hit = (*__first).add(*__n);
        __uninitialized_allocator_relocate_allocator_Hit_Hit_ptr(
            this as *mut allocator_Hit,
            __to_address_Hit(*__first),
            __to_address_Hit(last),
            __to_address_Hit(new_begin),
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

impl __split_buffer_size_layout_9cc0 {
    #[inline]
    pub unsafe fn __relocate(this: *mut Self, __first: *mut *mut HostObject, __n: *mut usize, __capacity: *mut usize) {
        let new_begin: *mut HostObject = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last: *mut HostObject = (*__first).add(*__n);
        __uninitialized_allocator_relocate_1d68(
            this as *mut allocator_HostObject,
            __to_address_HostObject(*__first),
            __to_address_HostObject(last),
            __to_address_HostObject(new_begin),
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

impl __split_buffer_size_layout_d8f2 {
    #[inline]
    pub unsafe fn __relocate(this: *mut Self, __first: *mut *mut Param, __n: *mut usize, __capacity: *mut usize) {
        let new_begin: *mut Param = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last: *mut Param = (*__first).add(*__n);
        __uninitialized_allocator_relocate_allocator_Param_Param_ptr(
            this as *mut allocator_Param,
            __to_address_Param(*__first),
            __to_address_Param(last),
            __to_address_Param(new_begin),
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

impl __split_buffer_size_layout_916b {
    #[inline]
    pub unsafe fn __relocate(
        this: *mut Self,
        __first: *mut *mut RarityState_Entry,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin: *mut RarityState_Entry = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last: *mut RarityState_Entry = (*__first).add(*__n);
        __uninitialized_allocator_relocate_allocator_Entry_Entry_ptr(
            this as *mut allocator_Entry,
            __to_address_Entry(*__first),
            __to_address_Entry(last),
            __to_address_Entry(new_begin),
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

impl __split_buffer_size_layout_adc0 {
    #[inline]
    pub unsafe fn __relocate(this: *mut Self, __first: *mut *mut Rule, __n: *mut usize, __capacity: *mut usize) {
        let new_begin: *mut Rule = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last: *mut Rule = (*__first).add(*__n);
        __uninitialized_allocator_relocate_allocator_Rule_Rule_ptr(
            this as *mut allocator_Rule,
            __to_address_Rule(*__first),
            __to_address_Rule(last),
            __to_address_Rule(new_begin),
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

impl __split_buffer_size_layout_a088 {
    #[inline]
    pub unsafe fn __relocate(this: *mut Self, __first: *mut *mut ViewInfo, __n: *mut usize, __capacity: *mut usize) {
        let new_begin: *mut ViewInfo = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last: *mut ViewInfo = (*__first).add(*__n);
        __uninitialized_allocator_relocate_allocator_ViewInfo_ViewInfo_ptr(
            this as *mut allocator_ViewInfo,
            __to_address_ViewInfo(*__first),
            __to_address_ViewInfo(last),
            __to_address_ViewInfo(new_begin),
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

impl __split_buffer_size_layout_c23a {
    #[inline]
    pub unsafe fn __relocate(
        this: *mut Self,
        __first: *mut *mut WasmBuilder_Global,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin: *mut WasmBuilder_Global = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last: *mut WasmBuilder_Global = (*__first).add(*__n);
        __uninitialized_allocator_relocate_allocator_Global_Global_ptr(
            this as *mut allocator_Global,
            __to_address_Global(*__first),
            __to_address_Global(last),
            __to_address_Global(new_begin),
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

impl __split_buffer_size_layout_74ff {
    #[inline]
    pub unsafe fn __relocate(
        this: *mut Self,
        __first: *mut *mut Builder_MemberSlot,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin: *mut Builder_MemberSlot = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last: *mut Builder_MemberSlot = (*__first).add(*__n);
        __uninitialized_allocator_relocate_16cc(
            this as *mut allocator_MemberSlot,
            __to_address_MemberSlot(*__first),
            __to_address_MemberSlot(last),
            __to_address_MemberSlot(new_begin),
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

impl __split_buffer_size_layout_2d31 {
    #[inline]
    pub unsafe fn __relocate(
        this: *mut Self,
        __first: *mut *mut Builder_Slot,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin: *mut Builder_Slot = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last: *mut Builder_Slot = (*__first).add(*__n);
        __Cr___uninitialized_allocator_relocate_allocator_Slot_Slot_ptr_allocator_Slot_ref_Slot_ptr_Slot_ptr_Slot_ptr_4_b9ee6(this as *mut __Cr_allocator_Slot_d3b06, __Cr___to_address_Slot_Slot_ptr_141_ca306(*__first), __Cr___to_address_Slot_Slot_ptr_141_ca306(last), __Cr___to_address_Slot_Slot_ptr_141_ca306(new_begin));
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

impl __split_buffer_size_layout_ece6 {
    #[inline]
    pub unsafe fn __relocate(
        this: *mut Self,
        __first: *mut *mut BuiltinFunction,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin: *mut BuiltinFunction = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last: *mut BuiltinFunction = (*__first).add(*__n);
        __uninitialized_allocator_relocate_c819(
            this as *mut allocator_BuiltinFunction,
            __to_address_BuiltinFunction(*__first),
            __to_address_BuiltinFunction(last),
            __to_address_BuiltinFunction(new_begin),
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

impl __split_buffer_size_layout_ac33 {
    #[inline]
    pub unsafe fn __relocate(
        this: *mut Self,
        __first: *mut *mut BuiltinGlobal,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin: *mut BuiltinGlobal = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last: *mut BuiltinGlobal = (*__first).add(*__n);
        __uninitialized_allocator_relocate_6eef(
            this as *mut allocator_BuiltinGlobal,
            __to_address_BuiltinGlobal(*__first),
            __to_address_BuiltinGlobal(last),
            __to_address_BuiltinGlobal(new_begin),
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

impl __split_buffer_size_layout_7f9a {
    #[inline]
    pub unsafe fn __relocate(this: *mut Self, __first: *mut *mut BuiltinType, __n: *mut usize, __capacity: *mut usize) {
        let new_begin: *mut BuiltinType = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last: *mut BuiltinType = (*__first).add(*__n);
        __uninitialized_allocator_relocate_8f2f(
            this as *mut allocator_BuiltinType,
            __to_address_BuiltinType(*__first),
            __to_address_BuiltinType(last),
            __to_address_BuiltinType(new_begin),
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

impl __split_buffer_size_layout_8342 {
    #[inline]
    pub unsafe fn __relocate(
        this: *mut Self,
        __first: *mut *mut CaptureTrigger,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin: *mut CaptureTrigger = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last: *mut CaptureTrigger = (*__first).add(*__n);
        __uninitialized_allocator_relocate_28d1(
            this as *mut allocator_CaptureTrigger,
            __to_address_CaptureTrigger(*__first),
            __to_address_CaptureTrigger(last),
            __to_address_CaptureTrigger(new_begin),
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

impl __split_buffer_size_layout_e214 {
    #[inline]
    pub unsafe fn __relocate(
        this: *mut Self,
        __first: *mut *mut ClassMemberPlan_Member,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin: *mut ClassMemberPlan_Member = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last: *mut ClassMemberPlan_Member = (*__first).add(*__n);
        __uninitialized_allocator_relocate_allocator_Member_Member_ptr(
            this as *mut allocator_Member,
            __to_address_Member(*__first),
            __to_address_Member(last),
            __to_address_Member(new_begin),
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

impl __split_buffer_size_layout_8802 {
    #[inline]
    pub unsafe fn __relocate(
        this: *mut Self,
        __first: *mut *mut CoverageMap_Region,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin: *mut CoverageMap_Region = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last: *mut CoverageMap_Region = (*__first).add(*__n);
        __uninitialized_allocator_relocate_allocator_Region_Region_ptr(
            this as *mut allocator_Region,
            __to_address_Region(*__first),
            __to_address_Region(last),
            __to_address_Region(new_begin),
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

impl __split_buffer_size_layout_14d6 {
    #[inline]
    pub unsafe fn __relocate(
        this: *mut Self,
        __first: *mut *mut CoverageMap_WatchRun,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin: *mut CoverageMap_WatchRun = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last: *mut CoverageMap_WatchRun = (*__first).add(*__n);
        __uninitialized_allocator_relocate_allocator_WatchRun_WatchRun_ptr(
            this as *mut allocator_WatchRun,
            __to_address_WatchRun(*__first),
            __to_address_WatchRun(last),
            __to_address_WatchRun(new_begin),
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

impl __split_buffer_size_layout_5f45 {
    #[inline]
    pub unsafe fn __relocate(
        this: *mut Self,
        __first: *mut *mut DiscoveredApi,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin: *mut DiscoveredApi = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last: *mut DiscoveredApi = (*__first).add(*__n);
        __uninitialized_allocator_relocate_adb7(
            this as *mut allocator_DiscoveredApi,
            __to_address_DiscoveredApi(*__first),
            __to_address_DiscoveredApi(last),
            __to_address_DiscoveredApi(new_begin),
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

impl __split_buffer_size_layout_eda0 {
    #[inline]
    pub unsafe fn __relocate(
        this: *mut Self,
        __first: *mut *mut DiscoveredMember,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin: *mut DiscoveredMember = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last: *mut DiscoveredMember = (*__first).add(*__n);
        __uninitialized_allocator_relocate_87b5(
            this as *mut allocator_DiscoveredMember,
            __to_address_DiscoveredMember(*__first),
            __to_address_DiscoveredMember(last),
            __to_address_DiscoveredMember(new_begin),
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

impl __split_buffer_size_layout_fee3 {
    #[inline]
    pub unsafe fn __relocate(this: *mut Self, __first: *mut *mut EnumList, __n: *mut usize, __capacity: *mut usize) {
        let new_begin: *mut EnumList = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last: *mut EnumList = (*__first).add(*__n);
        __uninitialized_allocator_relocate_allocator_EnumList_EnumList_ptr(
            this as *mut allocator_EnumList,
            __to_address_EnumList(*__first),
            __to_address_EnumList(last),
            __to_address_EnumList(new_begin),
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

impl __split_buffer_size_layout_4d7e {
    #[inline]
    pub unsafe fn __relocate(
        this: *mut Self,
        __first: *mut *mut Environment_DiscoveredSignatureEntry,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin: *mut Environment_DiscoveredSignatureEntry =
            (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last: *mut Environment_DiscoveredSignatureEntry = (*__first).add(*__n);
        __uninitialized_allocator_relocate_d5f3(
            this as *mut allocator_DiscoveredSignatureEntry,
            __to_address_DiscoveredSignatureEntry(*__first),
            __to_address_DiscoveredSignatureEntry(last),
            __to_address_DiscoveredSignatureEntry(new_begin),
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

impl __split_buffer_size_layout_6685 {
    #[inline]
    pub unsafe fn __relocate(this: *mut Self, __first: *mut *mut ExploreArg, __n: *mut usize, __capacity: *mut usize) {
        let new_begin: *mut ExploreArg = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last: *mut ExploreArg = (*__first).add(*__n);
        __uninitialized_allocator_relocate_0d8d(
            this as *mut allocator_ExploreArg,
            __to_address_ExploreArg(*__first),
            __to_address_ExploreArg(last),
            __to_address_ExploreArg(new_begin),
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

impl __split_buffer_size_layout_42d0 {
    #[inline]
    pub unsafe fn __relocate(
        this: *mut Self,
        __first: *mut *mut ExploreProbe,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin: *mut ExploreProbe = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last: *mut ExploreProbe = (*__first).add(*__n);
        __uninitialized_allocator_relocate_0b42(
            this as *mut allocator_ExploreProbe,
            __to_address_ExploreProbe(*__first),
            __to_address_ExploreProbe(last),
            __to_address_ExploreProbe(new_begin),
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

impl __split_buffer_size_layout_750e {
    #[inline]
    pub unsafe fn __relocate(
        this: *mut Self,
        __first: *mut *mut Fuzzer_TargetFlagEntry,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin: *mut Fuzzer_TargetFlagEntry = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last: *mut Fuzzer_TargetFlagEntry = (*__first).add(*__n);
        __uninitialized_allocator_relocate_4306(
            this as *mut allocator_TargetFlagEntry,
            __to_address_TargetFlagEntry(*__first),
            __to_address_TargetFlagEntry(last),
            __to_address_TargetFlagEntry(new_begin),
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

impl __split_buffer_size_layout_4347 {
    #[inline]
    pub unsafe fn __relocate(this: *mut Self, __first: *mut *mut GenContext, __n: *mut usize, __capacity: *mut usize) {
        let new_begin: *mut GenContext = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last: *mut GenContext = (*__first).add(*__n);
        __uninitialized_allocator_relocate_9f6f(
            this as *mut allocator_GenContext,
            __to_address_GenContext(*__first),
            __to_address_GenContext(last),
            __to_address_GenContext(new_begin),
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

impl __split_buffer_size_layout_0377 {
    #[inline]
    pub unsafe fn __relocate(
        this: *mut Self,
        __first: *mut *mut *mut Generator,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin: *mut *mut Generator = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last: *mut *mut Generator = (*__first).add(*__n);
        __uninitialized_allocator_relocate_3e34(
            this as *mut allocator_Generator_ptr,
            __to_address_Generator_ptr(*__first),
            __to_address_Generator_ptr(last),
            __to_address_Generator_ptr(new_begin),
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

impl __split_buffer_size_layout_344a {
    #[inline]
    pub unsafe fn __relocate(this: *mut Self, __first: *mut *mut JsType, __n: *mut usize, __capacity: *mut usize) {
        let new_begin: *mut JsType = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last: *mut JsType = (*__first).add(*__n);
        __uninitialized_allocator_relocate_allocator_JsType_JsType_ptr(
            this as *mut allocator_JsType,
            __to_address_JsType(*__first),
            __to_address_JsType(last),
            __to_address_JsType(new_begin),
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

impl __split_buffer_size_layout_9c88 {
    #[inline]
    pub unsafe fn __relocate(this: *mut Self, __first: *mut *mut JsonValue, __n: *mut usize, __capacity: *mut usize) {
        let new_begin: *mut JsonValue = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last: *mut JsonValue = (*__first).add(*__n);
        __uninitialized_allocator_relocate_78e6(
            this as *mut allocator_JsonValue,
            __to_address_JsonValue(*__first),
            __to_address_JsonValue(last),
            __to_address_JsonValue(new_begin),
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

impl __split_buffer_size_layout_a836 {
    #[inline]
    pub unsafe fn __relocate(this: *mut Self, __first: *mut *mut KnownKey, __n: *mut usize, __capacity: *mut usize) {
        let new_begin: *mut KnownKey = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last: *mut KnownKey = (*__first).add(*__n);
        __uninitialized_allocator_relocate_allocator_KnownKey_KnownKey_ptr(
            this as *mut allocator_KnownKey,
            __to_address_KnownKey(*__first),
            __to_address_KnownKey(last),
            __to_address_KnownKey(new_begin),
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

impl __split_buffer_size_layout_f287 {
    #[inline]
    pub unsafe fn __relocate(
        this: *mut Self,
        __first: *mut *mut *mut Mutator,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin: *mut *mut Mutator = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last: *mut *mut Mutator = (*__first).add(*__n);
        __uninitialized_allocator_relocate_b723(
            this as *mut allocator_Mutator_ptr,
            __to_address_Mutator_ptr(*__first),
            __to_address_Mutator_ptr(last),
            __to_address_Mutator_ptr(new_begin),
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

impl __split_buffer_size_layout_dd37 {
    #[inline]
    pub unsafe fn __relocate(this: *mut Self, __first: *mut *mut OptionsBag, __n: *mut usize, __capacity: *mut usize) {
        let new_begin: *mut OptionsBag = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last: *mut OptionsBag = (*__first).add(*__n);
        __uninitialized_allocator_relocate_a757(
            this as *mut allocator_OptionsBag,
            __to_address_OptionsBag(*__first),
            __to_address_OptionsBag(last),
            __to_address_OptionsBag(new_begin),
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

impl __split_buffer_size_layout_d69d {
    #[inline]
    pub unsafe fn __relocate(this: *mut Self, __first: *mut *mut PrivateName, __n: *mut usize, __capacity: *mut usize) {
        let new_begin: *mut PrivateName = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last: *mut PrivateName = (*__first).add(*__n);
        __uninitialized_allocator_relocate_4406(
            this as *mut allocator_PrivateName,
            __to_address_PrivateName(*__first),
            __to_address_PrivateName(last),
            __to_address_PrivateName(new_begin),
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

impl __split_buffer_size_layout_f472 {
    #[inline]
    pub unsafe fn __relocate(
        this: *mut Self,
        __first: *mut *mut *mut Reducer,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin: *mut *mut Reducer = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last: *mut *mut Reducer = (*__first).add(*__n);
        __uninitialized_allocator_relocate_83d2(
            this as *mut allocator_Reducer_ptr,
            __to_address_Reducer_ptr(*__first),
            __to_address_Reducer_ptr(last),
            __to_address_Reducer_ptr(new_begin),
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

impl __split_buffer_size_layout_993c {
    #[inline]
    pub unsafe fn __relocate(
        this: *mut Self,
        __first: *mut *mut *mut Tunable,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin: *mut *mut Tunable = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last: *mut *mut Tunable = (*__first).add(*__n);
        __uninitialized_allocator_relocate_708f(
            this as *mut allocator_Tunable_ptr,
            __to_address_Tunable_ptr(*__first),
            __to_address_Tunable_ptr(last),
            __to_address_Tunable_ptr(new_begin),
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

impl __split_buffer_size_layout_87be {
    #[inline]
    pub unsafe fn __relocate(this: *mut Self, __first: *mut *mut Variable, __n: *mut usize, __capacity: *mut usize) {
        let new_begin: *mut Variable = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last: *mut Variable = (*__first).add(*__n);
        __uninitialized_allocator_relocate_allocator_Variable_Variable_ptr(
            this as *mut allocator_Variable,
            __to_address_Variable(*__first),
            __to_address_Variable(last),
            __to_address_Variable(new_begin),
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

impl __split_buffer_size_layout_66af {
    #[inline]
    pub unsafe fn __relocate(
        this: *mut Self,
        __first: *mut *mut WasmSignature,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin: *mut WasmSignature = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last: *mut WasmSignature = (*__first).add(*__n);
        __uninitialized_allocator_relocate_30df(
            this as *mut allocator_WasmSignature,
            __to_address_WasmSignature(*__first),
            __to_address_WasmSignature(last),
            __to_address_WasmSignature(new_begin),
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

impl __split_buffer_size_layout_ae06 {
    #[inline]
    pub unsafe fn __relocate(this: *mut Self, __first: *mut *mut WasmType, __n: *mut usize, __capacity: *mut usize) {
        let new_begin: *mut WasmType = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last: *mut WasmType = (*__first).add(*__n);
        __uninitialized_allocator_relocate_allocator_WasmType_WasmType_ptr(
            this as *mut allocator_WasmType,
            __to_address_WasmType(*__first),
            __to_address_WasmType(last),
            __to_address_WasmType(new_begin),
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

impl __split_buffer_size_layout_8a17 {
    #[inline]
    pub unsafe fn __relocate(
        this: *mut Self,
        __first: *mut *mut Arena_Destructor,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin: *mut Arena_Destructor = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last: *mut Arena_Destructor = (*__first).add(*__n);
        __uninitialized_allocator_relocate_3185(
            this as *mut allocator_Destructor,
            __to_address_Destructor(*__first),
            __to_address_Destructor(last),
            __to_address_Destructor(new_begin),
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

impl __split_buffer_size_layout_c989 {
    #[inline]
    pub unsafe fn __relocate(
        this: *mut Self,
        __first: *mut *mut Arena_Segment,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin: *mut Arena_Segment = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last: *mut Arena_Segment = (*__first).add(*__n);
        __uninitialized_allocator_relocate_allocator_Segment_Segment_ptr(
            this as *mut allocator_Segment,
            __to_address_Segment(*__first),
            __to_address_Segment(last),
            __to_address_Segment(new_begin),
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

impl __split_buffer_size_layout_ad73 {
    #[inline]
    pub unsafe fn __relocate(
        this: *mut Self,
        __first: *mut *mut *mut Binding,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin: *mut *mut Binding = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last: *mut *mut Binding = (*__first).add(*__n);
        __uninitialized_allocator_relocate_e66c(
            this as *mut allocator_Binding_ptr,
            __to_address_Binding_ptr(*__first),
            __to_address_Binding_ptr(last),
            __to_address_Binding_ptr(new_begin),
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

impl __split_buffer_size_layout_5f25 {
    #[inline]
    pub unsafe fn __relocate(
        this: *mut Self,
        __first: *mut *mut *mut Expression,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin: *mut *mut Expression = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last: *mut *mut Expression = (*__first).add(*__n);
        __uninitialized_allocator_relocate_213b(
            this as *mut allocator_Expression_ptr,
            __to_address_Expression_ptr(*__first),
            __to_address_Expression_ptr(last),
            __to_address_Expression_ptr(new_begin),
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

impl __split_buffer_size_layout_d97b {
    #[inline]
    pub unsafe fn __relocate(
        this: *mut Self,
        __first: *mut *mut *mut Identifier,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin: *mut *mut Identifier = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last: *mut *mut Identifier = (*__first).add(*__n);
        __uninitialized_allocator_relocate_9d62(
            this as *mut allocator_Identifier_ptr,
            __to_address_Identifier_ptr(*__first),
            __to_address_Identifier_ptr(last),
            __to_address_Identifier_ptr(new_begin),
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

impl __split_buffer_size_layout_bb28 {
    #[inline]
    pub unsafe fn __relocate(this: *mut Self, __first: *mut *mut *mut Node, __n: *mut usize, __capacity: *mut usize) {
        let new_begin: *mut *mut Node = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last: *mut *mut Node = (*__first).add(*__n);
        __uninitialized_allocator_relocate_allocator_Node_ptr_Node_ptr_ptr(
            this as *mut allocator_Node_ptr,
            __to_address_Node_ptr(*__first),
            __to_address_Node_ptr(last),
            __to_address_Node_ptr(new_begin),
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

impl __split_buffer_size_layout_82e6 {
    #[inline]
    pub unsafe fn __relocate(this: *mut Self, __first: *mut *mut NodeSpan, __n: *mut usize, __capacity: *mut usize) {
        let new_begin: *mut NodeSpan = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last: *mut NodeSpan = (*__first).add(*__n);
        __uninitialized_allocator_relocate_allocator_NodeSpan_NodeSpan_ptr(
            this as *mut allocator_NodeSpan,
            __to_address_NodeSpan(*__first),
            __to_address_NodeSpan(last),
            __to_address_NodeSpan(new_begin),
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

impl __split_buffer_size_layout_0d99 {
    #[inline]
    pub unsafe fn __relocate(
        this: *mut Self,
        __first: *mut *mut Parser_FunctionState,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin: *mut Parser_FunctionState = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last: *mut Parser_FunctionState = (*__first).add(*__n);
        __uninitialized_allocator_relocate_cc84(
            this as *mut allocator_FunctionState,
            __to_address_FunctionState(*__first),
            __to_address_FunctionState(last),
            __to_address_FunctionState(new_begin),
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

impl __split_buffer_size_layout_4457 {
    #[inline]
    pub unsafe fn __relocate(this: *mut Self, __first: *mut *mut *mut Scope, __n: *mut usize, __capacity: *mut usize) {
        let new_begin: *mut *mut Scope = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last: *mut *mut Scope = (*__first).add(*__n);
        __uninitialized_allocator_relocate_43d4(
            this as *mut allocator_Scope_ptr,
            __to_address_Scope_ptr(*__first),
            __to_address_Scope_ptr(last),
            __to_address_Scope_ptr(new_begin),
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

impl __split_buffer_size_layout_4b4a {
    #[inline]
    pub unsafe fn __relocate(
        this: *mut Self,
        __first: *mut *mut ScopeBuilder_AnnexBFunction,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin: *mut ScopeBuilder_AnnexBFunction = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last: *mut ScopeBuilder_AnnexBFunction = (*__first).add(*__n);
        __uninitialized_allocator_relocate_ef60(
            this as *mut allocator_AnnexBFunction,
            __to_address_AnnexBFunction(*__first),
            __to_address_AnnexBFunction(last),
            __to_address_AnnexBFunction(new_begin),
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

impl __split_buffer_size_layout_8968 {
    #[inline]
    pub unsafe fn __relocate(
        this: *mut Self,
        __first: *mut *mut ScopeBuilder_PendingReference,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin: *mut ScopeBuilder_PendingReference = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last: *mut ScopeBuilder_PendingReference = (*__first).add(*__n);
        __uninitialized_allocator_relocate_2de2(
            this as *mut allocator_PendingReference,
            __to_address_PendingReference(*__first),
            __to_address_PendingReference(last),
            __to_address_PendingReference(new_begin),
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

impl __split_buffer_size_layout_7e84 {
    #[inline]
    pub unsafe fn __relocate(
        this: *mut Self,
        __first: *mut *mut *mut Statement,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin: *mut *mut Statement = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last: *mut *mut Statement = (*__first).add(*__n);
        __uninitialized_allocator_relocate_a3ae(
            this as *mut allocator_Statement_ptr,
            __to_address_Statement_ptr(*__first),
            __to_address_Statement_ptr(last),
            __to_address_Statement_ptr(new_begin),
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

impl __split_buffer_size_layout_cb09 {
    #[inline]
    pub unsafe fn __relocate(
        this: *mut Self,
        __first: *mut *mut *mut SwitchCase,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin: *mut *mut SwitchCase = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last: *mut *mut SwitchCase = (*__first).add(*__n);
        __uninitialized_allocator_relocate_d8a6(
            this as *mut allocator_SwitchCase_ptr,
            __to_address_SwitchCase_ptr(*__first),
            __to_address_SwitchCase_ptr(last),
            __to_address_SwitchCase_ptr(new_begin),
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

impl __split_buffer_size_layout_ebe3 {
    #[inline]
    pub unsafe fn __relocate(
        this: *mut Self,
        __first: *mut *mut *mut TemplateElement,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin: *mut *mut TemplateElement = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last: *mut *mut TemplateElement = (*__first).add(*__n);
        __uninitialized_allocator_relocate_7a01(
            this as *mut allocator_TemplateElement_ptr,
            __to_address_TemplateElement_ptr(*__first),
            __to_address_TemplateElement_ptr(last),
            __to_address_TemplateElement_ptr(new_begin),
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

impl __split_buffer_size_layout_cfdf {
    #[inline]
    pub unsafe fn __relocate(
        this: *mut Self,
        __first: *mut *mut *mut VariableDeclarator,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin: *mut *mut VariableDeclarator = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last: *mut *mut VariableDeclarator = (*__first).add(*__n);
        __uninitialized_allocator_relocate_3085(
            this as *mut allocator_VariableDeclarator_ptr,
            __to_address_VariableDeclarator_ptr(*__first),
            __to_address_VariableDeclarator_ptr(last),
            __to_address_VariableDeclarator_ptr(new_begin),
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

impl __split_buffer_size_layout_331a {
    #[inline]
    pub unsafe fn __relocate(this: *mut Self, __first: *mut *mut pair_d135, __n: *mut usize, __capacity: *mut usize) {
        let new_begin: *mut pair_d135 = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last: *mut pair_d135 = (*__first).add(*__n);
        __uninitialized_allocator_relocate_14c8(
            this as *mut allocator_ab0e,
            __to_address_a7ba(*__first),
            __to_address_a7ba(last),
            __to_address_a7ba(new_begin),
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

impl __split_buffer_size_layout_7087 {
    #[inline]
    pub unsafe fn __relocate(
        this: *mut Self,
        __first: *mut *mut pair_Slot_Statement_ptr,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin: *mut pair_Slot_Statement_ptr = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last: *mut pair_Slot_Statement_ptr = (*__first).add(*__n);
        __uninitialized_allocator_relocate_eceb(
            this as *mut allocator_pair_Slot_Statement_ptr,
            __to_address_pair_Slot_Statement_ptr(*__first),
            __to_address_pair_Slot_Statement_ptr(last),
            __to_address_pair_Slot_Statement_ptr(new_begin),
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

impl __split_buffer_size_layout_b612 {
    #[inline]
    pub unsafe fn __relocate(
        this: *mut Self,
        __first: *mut *mut pair_string_JsonValue,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin: *mut pair_string_JsonValue = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last: *mut pair_string_JsonValue = (*__first).add(*__n);
        __uninitialized_allocator_relocate_3c60(
            this as *mut allocator_pair_string_JsonValue,
            __to_address_pair_string_JsonValue(*__first),
            __to_address_pair_string_JsonValue(last),
            __to_address_pair_string_JsonValue(new_begin),
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

impl __split_buffer_size_layout_982e {
    #[inline]
    pub unsafe fn __relocate(
        this: *mut Self,
        __first: *mut *mut pair_string_view_bool,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin: *mut pair_string_view_bool = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last: *mut pair_string_view_bool = (*__first).add(*__n);
        __uninitialized_allocator_relocate_fdab(
            this as *mut allocator_pair_string_view_bool,
            __to_address_pair_string_view_bool(*__first),
            __to_address_pair_string_view_bool(last),
            __to_address_pair_string_view_bool(new_begin),
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

impl __split_buffer_size_layout_5696 {
    #[inline]
    pub unsafe fn __relocate(
        this: *mut Self,
        __first: *mut *mut pair_string_view_i32,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin: *mut pair_string_view_i32 = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last: *mut pair_string_view_i32 = (*__first).add(*__n);
        __uninitialized_allocator_relocate_7851(
            this as *mut allocator_pair_string_view_i32,
            __to_address_pair_string_view_i32(*__first),
            __to_address_pair_string_view_i32(last),
            __to_address_pair_string_view_i32(new_begin),
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

impl __split_buffer_size_layout_7290 {
    #[inline]
    pub unsafe fn __relocate(
        this: *mut Self,
        __first: *mut *mut pair_string_view_Expression_ptr,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin: *mut pair_string_view_Expression_ptr = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last: *mut pair_string_view_Expression_ptr = (*__first).add(*__n);
        __uninitialized_allocator_relocate_de40(
            this as *mut allocator_pair_string_view_Expression_ptr,
            __to_address_pair_string_view_Expression_ptr(*__first),
            __to_address_pair_string_view_Expression_ptr(last),
            __to_address_pair_string_view_Expression_ptr(new_begin),
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

impl __split_buffer_size_layout_0165 {
    #[inline]
    pub unsafe fn __relocate(
        this: *mut Self,
        __first: *mut *mut pair_u32_f64,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin: *mut pair_u32_f64 = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last: *mut pair_u32_f64 = (*__first).add(*__n);
        __uninitialized_allocator_relocate_1cc0(
            this as *mut allocator_pair_u32_f64,
            __to_address_pair_u32_f64(*__first),
            __to_address_pair_u32_f64(last),
            __to_address_pair_u32_f64(new_begin),
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

impl __split_buffer_size_layout_8845 {
    #[inline]
    pub unsafe fn __relocate(this: *mut Self, __first: *mut *mut ProgramPtr, __n: *mut usize, __capacity: *mut usize) {
        let new_begin: *mut ProgramPtr = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last: *mut ProgramPtr = (*__first).add(*__n);
        __uninitialized_allocator_relocate_954e(
            this as *mut allocator_ProgramPtr,
            __to_address_ProgramPtr(*__first),
            __to_address_ProgramPtr(last),
            __to_address_ProgramPtr(new_begin),
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

impl __split_buffer_size_layout_b7b8 {
    #[inline]
    pub unsafe fn __relocate(this: *mut Self, __first: *mut *mut thread, __n: *mut usize, __capacity: *mut usize) {
        let new_begin: *mut thread = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last: *mut thread = (*__first).add(*__n);
        __uninitialized_allocator_relocate_allocator_thread_thread_ptr(
            this as *mut allocator_thread,
            __to_address_thread(*__first),
            __to_address_thread(last),
            __to_address_thread(new_begin),
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

impl __split_buffer_size_layout_29ac {
    #[inline]
    pub unsafe fn __relocate(
        this: *mut Self,
        __first: *mut *mut unique_ptr_Generator,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin: *mut unique_ptr_Generator = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last: *mut unique_ptr_Generator = (*__first).add(*__n);
        __uninitialized_allocator_relocate_1b2d(
            this as *mut allocator_unique_ptr_Generator,
            __to_address_unique_ptr_Generator(*__first),
            __to_address_unique_ptr_Generator(last),
            __to_address_unique_ptr_Generator(new_begin),
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

impl __split_buffer_size_layout_e771 {
    #[inline]
    pub unsafe fn __relocate(
        this: *mut Self,
        __first: *mut *mut unique_ptr_Mutator,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin: *mut unique_ptr_Mutator = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last: *mut unique_ptr_Mutator = (*__first).add(*__n);
        __uninitialized_allocator_relocate_0648(
            this as *mut allocator_unique_ptr_Mutator,
            __to_address_unique_ptr_Mutator(*__first),
            __to_address_unique_ptr_Mutator(last),
            __to_address_unique_ptr_Mutator(new_begin),
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

impl __split_buffer_size_layout_2a23 {
    #[inline]
    pub unsafe fn __relocate(
        this: *mut Self,
        __first: *mut *mut unique_ptr_Reducer,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin: *mut unique_ptr_Reducer = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last: *mut unique_ptr_Reducer = (*__first).add(*__n);
        __uninitialized_allocator_relocate_9946(
            this as *mut allocator_unique_ptr_Reducer,
            __to_address_unique_ptr_Reducer(*__first),
            __to_address_unique_ptr_Reducer(last),
            __to_address_unique_ptr_Reducer(new_begin),
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

impl __split_buffer_size_layout_c8be {
    #[inline]
    pub unsafe fn __relocate(
        this: *mut Self,
        __first: *mut *mut unique_ptr_Worker,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin: *mut unique_ptr_Worker = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last: *mut unique_ptr_Worker = (*__first).add(*__n);
        __uninitialized_allocator_relocate_e06e(
            this as *mut allocator_unique_ptr_Worker,
            __to_address_unique_ptr_Worker(*__first),
            __to_address_unique_ptr_Worker(last),
            __to_address_unique_ptr_Worker(new_begin),
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

impl __split_buffer_size_layout_7b72 {
    #[inline]
    pub unsafe fn __relocate(
        this: *mut Self,
        __first: *mut *mut vector_Expression_ptr,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin: *mut vector_Expression_ptr = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last: *mut vector_Expression_ptr = (*__first).add(*__n);
        __uninitialized_allocator_relocate_bbef(
            this as *mut allocator_vector_Expression_ptr,
            __to_address_vector_Expression_ptr(*__first),
            __to_address_vector_Expression_ptr(last),
            __to_address_vector_Expression_ptr(new_begin),
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

impl __split_buffer_size_layout_114d {
    #[inline]
    pub unsafe fn __relocate(
        this: *mut Self,
        __first: *mut *mut *mut vector_Statement_ptr,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin: *mut *mut vector_Statement_ptr = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last: *mut *mut vector_Statement_ptr = (*__first).add(*__n);
        __uninitialized_allocator_relocate_b83d(
            this as *mut allocator_vector_Statement_ptr_ptr,
            __to_address_vector_Statement_ptr_ptr(*__first),
            __to_address_vector_Statement_ptr_ptr(last),
            __to_address_vector_Statement_ptr_ptr(new_begin),
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

impl __split_buffer_size_layout_5900 {
    #[inline]
    pub unsafe fn __relocate(
        this: *mut Self,
        __first: *mut *mut vector_Statement_ptr,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin: *mut vector_Statement_ptr = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last: *mut vector_Statement_ptr = (*__first).add(*__n);
        __uninitialized_allocator_relocate_8043(
            this as *mut allocator_vector_Statement_ptr,
            __to_address_vector_Statement_ptr(*__first),
            __to_address_vector_Statement_ptr(last),
            __to_address_vector_Statement_ptr(new_begin),
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

impl __split_buffer_size_layout_41bc {
    #[inline]
    pub unsafe fn __relocate(
        this: *mut Self,
        __first: *mut *mut vector_usize,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin: *mut vector_usize = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last: *mut vector_usize = (*__first).add(*__n);
        __uninitialized_allocator_relocate_8c1d(
            this as *mut allocator_vector_usize,
            __to_address_vector_usize(*__first),
            __to_address_vector_usize(last),
            __to_address_vector_usize(new_begin),
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

impl __split_buffer_size_layout_344a {
    #[inline]
    pub unsafe fn __relocate_with_pivot(
        this: *mut Self,
        __pivot: *mut JsType,
        __first: *mut *mut JsType,
        __n: *mut usize,
        __capacity: *mut usize,
    ) -> *mut JsType {
        let result = (*this).__begin_;
        let last: *mut JsType = (*__first).add(*__n);
        // We relocate elements in reverse order to ensure that a throwing relocation operation leaves the
        // buffer in a valid state.
        __uninitialized_allocator_relocate_allocator_JsType_JsType_ptr(
            this as *mut allocator_JsType,
            __to_address_JsType(__pivot),
            __to_address_JsType(last),
            __to_address_JsType(Self::end(this)),
        );
        let relocated_so_far: isize = rt::ptr_diff(last, __pivot);
        (*this).__size_ = (*this).__size_.wrapping_add(relocated_so_far as usize);
        *__n = (*__n).wrapping_sub(relocated_so_far as usize);
        let new_begin: *mut JsType = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        __uninitialized_allocator_relocate_allocator_JsType_JsType_ptr(
            this as *mut allocator_JsType,
            __to_address_JsType(*__first),
            __to_address_JsType(__pivot),
            __to_address_JsType(new_begin),
        );
        (*this).__begin_ = new_begin;
        (*this).__size_ = (*this).__size_.wrapping_add(*__n);
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
        result
    }
}

impl __split_buffer_size_layout_87be {
    #[inline]
    pub unsafe fn __relocate_with_pivot(
        this: *mut Self,
        __pivot: *mut Variable,
        __first: *mut *mut Variable,
        __n: *mut usize,
        __capacity: *mut usize,
    ) -> *mut Variable {
        let result = (*this).__begin_;
        let last: *mut Variable = (*__first).add(*__n);
        // We relocate elements in reverse order to ensure that a throwing relocation operation leaves the
        // buffer in a valid state.
        __uninitialized_allocator_relocate_allocator_Variable_Variable_ptr(
            this as *mut allocator_Variable,
            __to_address_Variable(__pivot),
            __to_address_Variable(last),
            __to_address_Variable(Self::end(this)),
        );
        let relocated_so_far: isize = rt::ptr_diff(last, __pivot);
        (*this).__size_ = (*this).__size_.wrapping_add(relocated_so_far as usize);
        *__n = (*__n).wrapping_sub(relocated_so_far as usize);
        let new_begin: *mut Variable = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        __uninitialized_allocator_relocate_allocator_Variable_Variable_ptr(
            this as *mut allocator_Variable,
            __to_address_Variable(*__first),
            __to_address_Variable(__pivot),
            __to_address_Variable(new_begin),
        );
        (*this).__begin_ = new_begin;
        (*this).__size_ = (*this).__size_.wrapping_add(*__n);
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
        result
    }
}

impl __split_buffer_size_layout_ae06 {
    #[inline]
    pub unsafe fn __relocate_with_pivot(
        this: *mut Self,
        __pivot: *mut WasmType,
        __first: *mut *mut WasmType,
        __n: *mut usize,
        __capacity: *mut usize,
    ) -> *mut WasmType {
        let result = (*this).__begin_;
        let last: *mut WasmType = (*__first).add(*__n);
        // We relocate elements in reverse order to ensure that a throwing relocation operation leaves the
        // buffer in a valid state.
        __uninitialized_allocator_relocate_allocator_WasmType_WasmType_ptr(
            this as *mut allocator_WasmType,
            __to_address_WasmType(__pivot),
            __to_address_WasmType(last),
            __to_address_WasmType(Self::end(this)),
        );
        let relocated_so_far: isize = rt::ptr_diff(last, __pivot);
        (*this).__size_ = (*this).__size_.wrapping_add(relocated_so_far as usize);
        *__n = (*__n).wrapping_sub(relocated_so_far as usize);
        let new_begin: *mut WasmType = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        __uninitialized_allocator_relocate_allocator_WasmType_WasmType_ptr(
            this as *mut allocator_WasmType,
            __to_address_WasmType(*__first),
            __to_address_WasmType(__pivot),
            __to_address_WasmType(new_begin),
        );
        (*this).__begin_ = new_begin;
        (*this).__size_ = (*this).__size_.wrapping_add(*__n);
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
        result
    }
}

impl __split_buffer_size_layout_5f25 {
    #[inline]
    pub unsafe fn __relocate_with_pivot(
        this: *mut Self,
        __pivot: *mut *mut Expression,
        __first: *mut *mut *mut Expression,
        __n: *mut usize,
        __capacity: *mut usize,
    ) -> *mut *mut Expression {
        let result = (*this).__begin_;
        let last: *mut *mut Expression = (*__first).add(*__n);
        // We relocate elements in reverse order to ensure that a throwing relocation operation leaves the
        // buffer in a valid state.
        __uninitialized_allocator_relocate_213b(
            this as *mut allocator_Expression_ptr,
            __to_address_Expression_ptr(__pivot),
            __to_address_Expression_ptr(last),
            __to_address_Expression_ptr(Self::end(this)),
        );
        let relocated_so_far: isize = rt::ptr_diff(last, __pivot);
        (*this).__size_ = (*this).__size_.wrapping_add(relocated_so_far as usize);
        *__n = (*__n).wrapping_sub(relocated_so_far as usize);
        let new_begin: *mut *mut Expression = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        __uninitialized_allocator_relocate_213b(
            this as *mut allocator_Expression_ptr,
            __to_address_Expression_ptr(*__first),
            __to_address_Expression_ptr(__pivot),
            __to_address_Expression_ptr(new_begin),
        );
        (*this).__begin_ = new_begin;
        (*this).__size_ = (*this).__size_.wrapping_add(*__n);
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
        result
    }
}

impl __split_buffer_size_layout_bb28 {
    #[inline]
    pub unsafe fn __relocate_with_pivot(
        this: *mut Self,
        __pivot: *mut *mut Node,
        __first: *mut *mut *mut Node,
        __n: *mut usize,
        __capacity: *mut usize,
    ) -> *mut *mut Node {
        let result = (*this).__begin_;
        let last: *mut *mut Node = (*__first).add(*__n);
        // We relocate elements in reverse order to ensure that a throwing relocation operation leaves the
        // buffer in a valid state.
        __uninitialized_allocator_relocate_allocator_Node_ptr_Node_ptr_ptr(
            this as *mut allocator_Node_ptr,
            __to_address_Node_ptr(__pivot),
            __to_address_Node_ptr(last),
            __to_address_Node_ptr(Self::end(this)),
        );
        let relocated_so_far: isize = rt::ptr_diff(last, __pivot);
        (*this).__size_ = (*this).__size_.wrapping_add(relocated_so_far as usize);
        *__n = (*__n).wrapping_sub(relocated_so_far as usize);
        let new_begin: *mut *mut Node = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        __uninitialized_allocator_relocate_allocator_Node_ptr_Node_ptr_ptr(
            this as *mut allocator_Node_ptr,
            __to_address_Node_ptr(*__first),
            __to_address_Node_ptr(__pivot),
            __to_address_Node_ptr(new_begin),
        );
        (*this).__begin_ = new_begin;
        (*this).__size_ = (*this).__size_.wrapping_add(*__n);
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
        result
    }
}

impl __split_buffer_size_layout_7e84 {
    #[inline]
    pub unsafe fn __relocate_with_pivot(
        this: *mut Self,
        __pivot: *mut *mut Statement,
        __first: *mut *mut *mut Statement,
        __n: *mut usize,
        __capacity: *mut usize,
    ) -> *mut *mut Statement {
        let result = (*this).__begin_;
        let last: *mut *mut Statement = (*__first).add(*__n);
        // We relocate elements in reverse order to ensure that a throwing relocation operation leaves the
        // buffer in a valid state.
        __uninitialized_allocator_relocate_a3ae(
            this as *mut allocator_Statement_ptr,
            __to_address_Statement_ptr(__pivot),
            __to_address_Statement_ptr(last),
            __to_address_Statement_ptr(Self::end(this)),
        );
        let relocated_so_far: isize = rt::ptr_diff(last, __pivot);
        (*this).__size_ = (*this).__size_.wrapping_add(relocated_so_far as usize);
        *__n = (*__n).wrapping_sub(relocated_so_far as usize);
        let new_begin: *mut *mut Statement = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        __uninitialized_allocator_relocate_a3ae(
            this as *mut allocator_Statement_ptr,
            __to_address_Statement_ptr(*__first),
            __to_address_Statement_ptr(__pivot),
            __to_address_Statement_ptr(new_begin),
        );
        (*this).__begin_ = new_begin;
        (*this).__size_ = (*this).__size_.wrapping_add(*__n);
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
        result
    }
}

impl __split_buffer_size_layout_cb09 {
    #[inline]
    pub unsafe fn __relocate_with_pivot(
        this: *mut Self,
        __pivot: *mut *mut SwitchCase,
        __first: *mut *mut *mut SwitchCase,
        __n: *mut usize,
        __capacity: *mut usize,
    ) -> *mut *mut SwitchCase {
        let result = (*this).__begin_;
        let last: *mut *mut SwitchCase = (*__first).add(*__n);
        // We relocate elements in reverse order to ensure that a throwing relocation operation leaves the
        // buffer in a valid state.
        __uninitialized_allocator_relocate_d8a6(
            this as *mut allocator_SwitchCase_ptr,
            __to_address_SwitchCase_ptr(__pivot),
            __to_address_SwitchCase_ptr(last),
            __to_address_SwitchCase_ptr(Self::end(this)),
        );
        let relocated_so_far: isize = rt::ptr_diff(last, __pivot);
        (*this).__size_ = (*this).__size_.wrapping_add(relocated_so_far as usize);
        *__n = (*__n).wrapping_sub(relocated_so_far as usize);
        let new_begin: *mut *mut SwitchCase = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        __uninitialized_allocator_relocate_d8a6(
            this as *mut allocator_SwitchCase_ptr,
            __to_address_SwitchCase_ptr(*__first),
            __to_address_SwitchCase_ptr(__pivot),
            __to_address_SwitchCase_ptr(new_begin),
        );
        (*this).__begin_ = new_begin;
        (*this).__size_ = (*this).__size_.wrapping_add(*__n);
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
        result
    }
}

impl __split_buffer_size_layout_cfdf {
    #[inline]
    pub unsafe fn __relocate_with_pivot(
        this: *mut Self,
        __pivot: *mut *mut VariableDeclarator,
        __first: *mut *mut *mut VariableDeclarator,
        __n: *mut usize,
        __capacity: *mut usize,
    ) -> *mut *mut VariableDeclarator {
        let result = (*this).__begin_;
        let last: *mut *mut VariableDeclarator = (*__first).add(*__n);
        // We relocate elements in reverse order to ensure that a throwing relocation operation leaves the
        // buffer in a valid state.
        __uninitialized_allocator_relocate_3085(
            this as *mut allocator_VariableDeclarator_ptr,
            __to_address_VariableDeclarator_ptr(__pivot),
            __to_address_VariableDeclarator_ptr(last),
            __to_address_VariableDeclarator_ptr(Self::end(this)),
        );
        let relocated_so_far: isize = rt::ptr_diff(last, __pivot);
        (*this).__size_ = (*this).__size_.wrapping_add(relocated_so_far as usize);
        *__n = (*__n).wrapping_sub(relocated_so_far as usize);
        let new_begin: *mut *mut VariableDeclarator = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        __uninitialized_allocator_relocate_3085(
            this as *mut allocator_VariableDeclarator_ptr,
            __to_address_VariableDeclarator_ptr(*__first),
            __to_address_VariableDeclarator_ptr(__pivot),
            __to_address_VariableDeclarator_ptr(new_begin),
        );
        (*this).__begin_ = new_begin;
        (*this).__size_ = (*this).__size_.wrapping_add(*__n);
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
        result
    }
}

impl __split_buffer_size_layout_9521 {
    #[inline]
    pub unsafe fn __relocate_with_pivot(
        this: *mut Self,
        __pivot: *mut u32,
        __first: *mut *mut u32,
        __n: *mut usize,
        __capacity: *mut usize,
    ) -> *mut u32 {
        let result = (*this).__begin_;
        let last: *mut u32 = (*__first).add(*__n);
        // We relocate elements in reverse order to ensure that a throwing relocation operation leaves the
        // buffer in a valid state.
        __uninitialized_allocator_relocate_allocator_u32_u32_ptr(
            this as *mut allocator_u32,
            __to_address_u32(__pivot),
            __to_address_u32(last),
            __to_address_u32(Self::end(this)),
        );
        let relocated_so_far: isize = rt::ptr_diff(last, __pivot);
        (*this).__size_ = (*this).__size_.wrapping_add(relocated_so_far as usize);
        *__n = (*__n).wrapping_sub(relocated_so_far as usize);
        let new_begin: *mut u32 = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        __uninitialized_allocator_relocate_allocator_u32_u32_ptr(
            this as *mut allocator_u32,
            __to_address_u32(*__first),
            __to_address_u32(__pivot),
            __to_address_u32(new_begin),
        );
        (*this).__begin_ = new_begin;
        (*this).__size_ = (*this).__size_.wrapping_add(*__n);
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
        result
    }
}

impl __split_buffer_size_layout_9e88 {
    #[inline]
    pub unsafe fn __relocate_with_pivot(
        this: *mut Self,
        __pivot: *mut usize,
        __first: *mut *mut usize,
        __n: *mut usize,
        __capacity: *mut usize,
    ) -> *mut usize {
        let result = (*this).__begin_;
        let last: *mut usize = (*__first).add(*__n);
        // We relocate elements in reverse order to ensure that a throwing relocation operation leaves the
        // buffer in a valid state.
        __uninitialized_allocator_relocate_allocator_usize_usize_ptr(
            this as *mut allocator_usize,
            __to_address_usize(__pivot),
            __to_address_usize(last),
            __to_address_usize(Self::__Cr_end_33f47(this)),
        );
        let relocated_so_far: isize = rt::ptr_diff(last, __pivot);
        (*this).__size_ = (*this).__size_.wrapping_add(relocated_so_far as usize);
        *__n = (*__n).wrapping_sub(relocated_so_far as usize);
        let new_begin: *mut usize = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        __uninitialized_allocator_relocate_allocator_usize_usize_ptr(
            this as *mut allocator_usize,
            __to_address_usize(*__first),
            __to_address_usize(__pivot),
            __to_address_usize(new_begin),
        );
        (*this).__begin_ = new_begin;
        (*this).__size_ = (*this).__size_.wrapping_add(*__n);
        *__n = 0;
        Self::__Cr___swap_layouts_usize_ptr_ref_usize_ref_usize_ref_334c5(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
        result
    }
}

// `__split_buffer` is a contiguous array data structure. It may hold spare capacity at both ends of
// the sequence. This allows for a `__split_buffer` to grow from both the front and the back without
// relocating its contents until it runs out of room. This characteristic sets it apart from
// `std::vector`, which only holds spare capacity at its end. As such, `__split_buffer` is useful
// for implementing both `std::vector` and `std::deque`.
//
// The sequence is stored as a contiguous chunk of memory delimited by the following "pointers" (`o` denotes
// uninitialized memory and `x` denotes a valid object):
//
//     |oooooooooooooooooooxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxoooooooooooooooooooooooo|
//      ^                  ^                                    ^                       ^
//  __front_cap_        __begin_                              __end_               __back_cap_
//
// The range [__front_cap_, __begin_) contains uninitialized memory. It is referred to as the "front spare capacity".
// The range [__begin_, __end_) contains valid objects. It is referred to as the "valid range".
// The range [__end_, __back_cap_) contains uninitialized memory. It is referred to as the "back spare capacity".
//
// The layout of `__split_buffer` is determined by the `_Layout` template template parameter. This
// `_Layout` allows the above pointers to be stored as different representations, such as integer
// offsets. A layout class template must provide the following interface:
//
//    template<class _Tp, class _Allocator, class _Layout>
//    class __layout {
//    protected:
//      using value_type                     = _Tp;
//      using allocator_type                 = _Allocator;
//      using __alloc_traits                 = allocator_traits<allocator_type>;
//      using reference                      = value_type&;
//      using const_reference                = const value_type&;
//      using size_type                      = typename __alloc_traits::size_type;
//      using difference_type                = typename __alloc_traits::difference_type;
//      using pointer                        = typename __alloc_traits::pointer;
//      using const_pointer                  = typename __alloc_traits::const_pointer;
//      using iterator                       = pointer;
//      using const_iterator                 = const_pointer;
//      using __sentinel_type                = /* type that represents the layout's sentinel */;
//
//    public:
//      __layout() = default;
//      explicit __layout(const allocator_type&);
//
//      pointer __front_cap();
//      const_pointer __front_cap() const;
//
//      pointer begin();
//      const_pointer begin() const;
//
//      pointer end();
//      pointer end() const;
//
//      size_type size() const;
//      bool empty() const;
//      size_type capacity() const;
//
//      allocator_type& __get_allocator();
//      allocator_type const& __get_allocator() const;
//
//      __sentinel_type __raw_sentinel() const;
//      __sentinel_type __raw_capacity() const;
//
//      void __set_data(pointer);
//      void __set_valid_range(pointer __begin, pointer __end);
//      void __set_valid_range(pointer __begin, size_type __size);
//      void __set_sentinel(pointer __end);
//      void __set_sentinel(size_type __size);
//
//      void __set_capacity(size_type __capacity);
//      void __set_capacity(pointer __capacity);
//
//      size_type __front_spare() const;
//      size_type __back_spare() const;
//
//      reference back();
//      const_reference back() const;
//
//      template<class _OtherLayout>
//      void __swap_without_allocator(_OtherLayout&);
//      void swap(__layout&);
//
//      void __reset();
//      void __copy_without_alloc(__layout const&);
//    };
//
#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_Accessor_f0ba {
    pub base: __split_buffer_size_layout_0531,
}

impl rt::Destroy for __split_buffer_Accessor_f0ba {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_Accessor_f0ba) { __split_buffer_Accessor_f0ba::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_Candidate_73d0 {
    pub base: __split_buffer_size_layout_d14b,
}

impl rt::Destroy for __split_buffer_Candidate_73d0 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_Candidate_73d0) { __split_buffer_Candidate_73d0::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_Receiver_bfb8 {
    pub base: __split_buffer_size_layout_88dc,
}

impl rt::Destroy for __split_buffer_Receiver_bfb8 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_Receiver_bfb8) { __split_buffer_Receiver_bfb8::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_be98 {
    pub base: __split_buffer_size_layout_cc84,
}

impl rt::Destroy for __split_buffer_be98 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_be98) { __split_buffer_be98::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_d19a {
    pub base: __split_buffer_size_layout_010d,
}

impl rt::Destroy for __split_buffer_d19a {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_d19a) { __split_buffer_d19a::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_b7eb {
    pub base: __split_buffer_size_layout_9627,
}

impl rt::Destroy for __split_buffer_b7eb {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_b7eb) { __split_buffer_b7eb::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_e069 {
    pub base: __split_buffer_size_layout_9da5,
}

impl rt::Destroy for __split_buffer_e069 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_e069) { __split_buffer_e069::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_a04a {
    pub base: __split_buffer_size_layout_1db3,
}

impl rt::Destroy for __split_buffer_a04a {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_a04a) { __split_buffer_a04a::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_01ce {
    pub base: __split_buffer_size_layout_285a,
}

impl rt::Destroy for __split_buffer_01ce {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_01ce) { __split_buffer_01ce::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_9d20 {
    pub base: __split_buffer_size_layout_66ed,
}

impl rt::Destroy for __split_buffer_9d20 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_9d20) { __split_buffer_9d20::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_Slot_516e {
    pub base: __split_buffer_size_layout_5c62,
}

impl rt::Destroy for __split_buffer_Slot_516e {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_Slot_516e) { __split_buffer_Slot_516e::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_Hit_883f {
    pub base: __split_buffer_size_layout_54be,
}

impl rt::Destroy for __split_buffer_Hit_883f {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_Hit_883f) { __split_buffer_Hit_883f::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_HostObject_4fb2 {
    pub base: __split_buffer_size_layout_9cc0,
}

impl rt::Destroy for __split_buffer_HostObject_4fb2 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_HostObject_4fb2) { __split_buffer_HostObject_4fb2::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_Param_3352 {
    pub base: __split_buffer_size_layout_d8f2,
}

impl rt::Destroy for __split_buffer_Param_3352 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_Param_3352) { __split_buffer_Param_3352::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_Entry_be79 {
    pub base: __split_buffer_size_layout_916b,
}

impl rt::Destroy for __split_buffer_Entry_be79 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_Entry_be79) { __split_buffer_Entry_be79::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_Rule_a08e {
    pub base: __split_buffer_size_layout_adc0,
}

impl rt::Destroy for __split_buffer_Rule_a08e {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_Rule_a08e) { __split_buffer_Rule_a08e::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_ViewInfo_b169 {
    pub base: __split_buffer_size_layout_a088,
}

impl rt::Destroy for __split_buffer_ViewInfo_b169 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_ViewInfo_b169) { __split_buffer_ViewInfo_b169::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_Global_758d {
    pub base: __split_buffer_size_layout_c23a,
}

impl rt::Destroy for __split_buffer_Global_758d {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_Global_758d) { __split_buffer_Global_758d::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_MemberSlot_d1a3 {
    pub base: __split_buffer_size_layout_74ff,
}

impl rt::Destroy for __split_buffer_MemberSlot_d1a3 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_MemberSlot_d1a3) { __split_buffer_MemberSlot_d1a3::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_Slot_83f8 {
    pub base: __split_buffer_size_layout_2d31,
}

impl rt::Destroy for __split_buffer_Slot_83f8 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_Slot_83f8) { __split_buffer_Slot_83f8::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_BuiltinFunction_54f8 {
    pub base: __split_buffer_size_layout_ece6,
}

impl rt::Destroy for __split_buffer_BuiltinFunction_54f8 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_BuiltinFunction_54f8) {
        __split_buffer_BuiltinFunction_54f8::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_BuiltinGlobal_40b5 {
    pub base: __split_buffer_size_layout_ac33,
}

impl rt::Destroy for __split_buffer_BuiltinGlobal_40b5 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_BuiltinGlobal_40b5) { __split_buffer_BuiltinGlobal_40b5::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_BuiltinType_b7db {
    pub base: __split_buffer_size_layout_7f9a,
}

impl rt::Destroy for __split_buffer_BuiltinType_b7db {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_BuiltinType_b7db) { __split_buffer_BuiltinType_b7db::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_CaptureTrigger_69c2 {
    pub base: __split_buffer_size_layout_8342,
}

impl rt::Destroy for __split_buffer_CaptureTrigger_69c2 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_CaptureTrigger_69c2) { __split_buffer_CaptureTrigger_69c2::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_Member_ecce {
    pub base: __split_buffer_size_layout_e214,
}

impl rt::Destroy for __split_buffer_Member_ecce {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_Member_ecce) { __split_buffer_Member_ecce::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_Region_4f05 {
    pub base: __split_buffer_size_layout_8802,
}

impl rt::Destroy for __split_buffer_Region_4f05 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_Region_4f05) { __split_buffer_Region_4f05::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_WatchRun_88fc {
    pub base: __split_buffer_size_layout_14d6,
}

impl rt::Destroy for __split_buffer_WatchRun_88fc {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_WatchRun_88fc) { __split_buffer_WatchRun_88fc::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_DiscoveredApi_90db {
    pub base: __split_buffer_size_layout_5f45,
}

impl rt::Destroy for __split_buffer_DiscoveredApi_90db {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_DiscoveredApi_90db) { __split_buffer_DiscoveredApi_90db::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_DiscoveredMember_74e2 {
    pub base: __split_buffer_size_layout_eda0,
}

impl rt::Destroy for __split_buffer_DiscoveredMember_74e2 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_DiscoveredMember_74e2) {
        __split_buffer_DiscoveredMember_74e2::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_EnumList_8202 {
    pub base: __split_buffer_size_layout_fee3,
}

impl rt::Destroy for __split_buffer_EnumList_8202 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_EnumList_8202) { __split_buffer_EnumList_8202::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_484a {
    pub base: __split_buffer_size_layout_4d7e,
}

impl rt::Destroy for __split_buffer_484a {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_484a) { __split_buffer_484a::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_ExploreArg_21f7 {
    pub base: __split_buffer_size_layout_6685,
}

impl rt::Destroy for __split_buffer_ExploreArg_21f7 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_ExploreArg_21f7) { __split_buffer_ExploreArg_21f7::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_ExploreProbe_039b {
    pub base: __split_buffer_size_layout_42d0,
}

impl rt::Destroy for __split_buffer_ExploreProbe_039b {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_ExploreProbe_039b) { __split_buffer_ExploreProbe_039b::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_TargetFlagEntry_6e3e {
    pub base: __split_buffer_size_layout_750e,
}

impl rt::Destroy for __split_buffer_TargetFlagEntry_6e3e {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_TargetFlagEntry_6e3e) {
        __split_buffer_TargetFlagEntry_6e3e::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_GenContext_90cf {
    pub base: __split_buffer_size_layout_4347,
}

impl rt::Destroy for __split_buffer_GenContext_90cf {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_GenContext_90cf) { __split_buffer_GenContext_90cf::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_Generator_ptr_6cab {
    pub base: __split_buffer_size_layout_0377,
}

impl rt::Destroy for __split_buffer_Generator_ptr_6cab {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_Generator_ptr_6cab) { __split_buffer_Generator_ptr_6cab::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_JsType_b5a1 {
    pub base: __split_buffer_size_layout_344a,
}

impl rt::Destroy for __split_buffer_JsType_b5a1 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_JsType_b5a1) { __split_buffer_JsType_b5a1::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_JsonValue_8b83 {
    pub base: __split_buffer_size_layout_9c88,
}

impl rt::Destroy for __split_buffer_JsonValue_8b83 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_JsonValue_8b83) { __split_buffer_JsonValue_8b83::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_KnownKey_751b {
    pub base: __split_buffer_size_layout_a836,
}

impl rt::Destroy for __split_buffer_KnownKey_751b {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_KnownKey_751b) { __split_buffer_KnownKey_751b::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_Mutator_ptr_aa2e {
    pub base: __split_buffer_size_layout_f287,
}

impl rt::Destroy for __split_buffer_Mutator_ptr_aa2e {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_Mutator_ptr_aa2e) { __split_buffer_Mutator_ptr_aa2e::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_OptionsBag_a354 {
    pub base: __split_buffer_size_layout_dd37,
}

impl rt::Destroy for __split_buffer_OptionsBag_a354 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_OptionsBag_a354) { __split_buffer_OptionsBag_a354::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_PrivateName_161a {
    pub base: __split_buffer_size_layout_d69d,
}

impl rt::Destroy for __split_buffer_PrivateName_161a {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_PrivateName_161a) { __split_buffer_PrivateName_161a::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_Reducer_ptr_a5a6 {
    pub base: __split_buffer_size_layout_f472,
}

impl rt::Destroy for __split_buffer_Reducer_ptr_a5a6 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_Reducer_ptr_a5a6) { __split_buffer_Reducer_ptr_a5a6::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_Tunable_ptr_cfb0 {
    pub base: __split_buffer_size_layout_993c,
}

impl rt::Destroy for __split_buffer_Tunable_ptr_cfb0 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_Tunable_ptr_cfb0) { __split_buffer_Tunable_ptr_cfb0::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_Variable_e2cb {
    pub base: __split_buffer_size_layout_87be,
}

impl rt::Destroy for __split_buffer_Variable_e2cb {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_Variable_e2cb) { __split_buffer_Variable_e2cb::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_WasmSignature_24fb {
    pub base: __split_buffer_size_layout_66af,
}

impl rt::Destroy for __split_buffer_WasmSignature_24fb {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_WasmSignature_24fb) { __split_buffer_WasmSignature_24fb::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_WasmType_95fc {
    pub base: __split_buffer_size_layout_ae06,
}

impl rt::Destroy for __split_buffer_WasmType_95fc {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_WasmType_95fc) { __split_buffer_WasmType_95fc::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_Destructor_5ecb {
    pub base: __split_buffer_size_layout_8a17,
}

impl rt::Destroy for __split_buffer_Destructor_5ecb {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_Destructor_5ecb) { __split_buffer_Destructor_5ecb::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_Segment_fdfb {
    pub base: __split_buffer_size_layout_c989,
}

impl rt::Destroy for __split_buffer_Segment_fdfb {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_Segment_fdfb) { __split_buffer_Segment_fdfb::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_Binding_ptr_da25 {
    pub base: __split_buffer_pointer_layout_7672,
}

impl rt::Destroy for __split_buffer_Binding_ptr_da25 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_Binding_ptr_da25) { __split_buffer_Binding_ptr_da25::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_Binding_ptr_04d1 {
    pub base: __split_buffer_size_layout_ad73,
}

impl rt::Destroy for __split_buffer_Binding_ptr_04d1 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_Binding_ptr_04d1) { __split_buffer_Binding_ptr_04d1::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_Expression_ptr_fe4e {
    pub base: __split_buffer_size_layout_5f25,
}

impl rt::Destroy for __split_buffer_Expression_ptr_fe4e {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_Expression_ptr_fe4e) { __split_buffer_Expression_ptr_fe4e::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_Identifier_ptr_a22b {
    pub base: __split_buffer_size_layout_d97b,
}

impl rt::Destroy for __split_buffer_Identifier_ptr_a22b {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_Identifier_ptr_a22b) { __split_buffer_Identifier_ptr_a22b::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_Node_ptr_19c8 {
    pub base: __split_buffer_size_layout_bb28,
}

impl rt::Destroy for __split_buffer_Node_ptr_19c8 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_Node_ptr_19c8) { __split_buffer_Node_ptr_19c8::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_NodeSpan_7642 {
    pub base: __split_buffer_size_layout_82e6,
}

impl rt::Destroy for __split_buffer_NodeSpan_7642 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_NodeSpan_7642) { __split_buffer_NodeSpan_7642::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_FunctionState_b8b6 {
    pub base: __split_buffer_size_layout_0d99,
}

impl rt::Destroy for __split_buffer_FunctionState_b8b6 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_FunctionState_b8b6) { __split_buffer_FunctionState_b8b6::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_Scope_ptr_1b29 {
    pub base: __split_buffer_pointer_layout_2e45,
}

impl rt::Destroy for __split_buffer_Scope_ptr_1b29 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_Scope_ptr_1b29) { __split_buffer_Scope_ptr_1b29::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_Scope_ptr_f980 {
    pub base: __split_buffer_size_layout_4457,
}

impl rt::Destroy for __split_buffer_Scope_ptr_f980 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_Scope_ptr_f980) { __split_buffer_Scope_ptr_f980::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_AnnexBFunction_c509 {
    pub base: __split_buffer_size_layout_4b4a,
}

impl rt::Destroy for __split_buffer_AnnexBFunction_c509 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_AnnexBFunction_c509) { __split_buffer_AnnexBFunction_c509::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_PendingReference_0995 {
    pub base: __split_buffer_size_layout_8968,
}

impl rt::Destroy for __split_buffer_PendingReference_0995 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_PendingReference_0995) {
        __split_buffer_PendingReference_0995::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_Statement_ptr_0980 {
    pub base: __split_buffer_size_layout_7e84,
}

impl rt::Destroy for __split_buffer_Statement_ptr_0980 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_Statement_ptr_0980) { __split_buffer_Statement_ptr_0980::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_SwitchCase_ptr_0ac0 {
    pub base: __split_buffer_size_layout_cb09,
}

impl rt::Destroy for __split_buffer_SwitchCase_ptr_0ac0 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_SwitchCase_ptr_0ac0) { __split_buffer_SwitchCase_ptr_0ac0::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_359c {
    pub base: __split_buffer_size_layout_ebe3,
}

impl rt::Destroy for __split_buffer_359c {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_359c) { __split_buffer_359c::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_90fa {
    pub base: __split_buffer_size_layout_cfdf,
}

impl rt::Destroy for __split_buffer_90fa {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_90fa) { __split_buffer_90fa::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_c31a {
    pub base: __split_buffer_size_layout_331a,
}

impl rt::Destroy for __split_buffer_c31a {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_c31a) { __split_buffer_c31a::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_51ae {
    pub base: __split_buffer_size_layout_7087,
}

impl rt::Destroy for __split_buffer_51ae {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_51ae) { __split_buffer_51ae::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_c3e2 {
    pub base: __split_buffer_size_layout_b612,
}

impl rt::Destroy for __split_buffer_c3e2 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_c3e2) { __split_buffer_c3e2::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_c3fb {
    pub base: __split_buffer_size_layout_982e,
}

impl rt::Destroy for __split_buffer_c3fb {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_c3fb) { __split_buffer_c3fb::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_75cb {
    pub base: __split_buffer_size_layout_5696,
}

impl rt::Destroy for __split_buffer_75cb {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_75cb) { __split_buffer_75cb::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_8fcc {
    pub base: __split_buffer_size_layout_7290,
}

impl rt::Destroy for __split_buffer_8fcc {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_8fcc) { __split_buffer_8fcc::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_pair_u32_f64_9e20 {
    pub base: __split_buffer_size_layout_0165,
}

impl rt::Destroy for __split_buffer_pair_u32_f64_9e20 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_pair_u32_f64_9e20) { __split_buffer_pair_u32_f64_9e20::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_ProgramPtr_bd7f {
    pub base: __split_buffer_size_layout_8845,
}

impl rt::Destroy for __split_buffer_ProgramPtr_bd7f {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_ProgramPtr_bd7f) { __split_buffer_ProgramPtr_bd7f::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_thread_2c8b {
    pub base: __split_buffer_size_layout_b7b8,
}

impl rt::Destroy for __split_buffer_thread_2c8b {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_thread_2c8b) { __split_buffer_thread_2c8b::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_7e43 {
    pub base: __split_buffer_size_layout_29ac,
}

impl rt::Destroy for __split_buffer_7e43 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_7e43) { __split_buffer_7e43::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_26b7 {
    pub base: __split_buffer_size_layout_e771,
}

impl rt::Destroy for __split_buffer_26b7 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_26b7) { __split_buffer_26b7::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_65bc {
    pub base: __split_buffer_size_layout_2a23,
}

impl rt::Destroy for __split_buffer_65bc {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_65bc) { __split_buffer_65bc::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_d768 {
    pub base: __split_buffer_size_layout_c8be,
}

impl rt::Destroy for __split_buffer_d768 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_d768) { __split_buffer_d768::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_055f {
    pub base: __split_buffer_pointer_layout_6586,
}

impl rt::Destroy for __split_buffer_055f {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_055f) { __split_buffer_055f::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_44aa {
    pub base: __split_buffer_size_layout_7b72,
}

impl rt::Destroy for __split_buffer_44aa {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_44aa) { __split_buffer_44aa::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_f90e {
    pub base: __split_buffer_size_layout_114d,
}

impl rt::Destroy for __split_buffer_f90e {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_f90e) { __split_buffer_f90e::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_00c4 {
    pub base: __split_buffer_size_layout_5900,
}

impl rt::Destroy for __split_buffer_00c4 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_00c4) { __split_buffer_00c4::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_vector_usize_3f75 {
    pub base: __split_buffer_size_layout_41bc,
}

impl rt::Destroy for __split_buffer_vector_usize_3f75 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_vector_usize_3f75) { __split_buffer_vector_usize_3f75::dtor(this) }
}

impl __split_buffer_Binding_ptr_da25 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __split_buffer_pointer_layout_7672::new() } }
}

impl __split_buffer_Scope_ptr_1b29 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __split_buffer_pointer_layout_2e45::new() } }
}

impl __split_buffer_string_ptr_3201 {
    #[inline]
    pub unsafe fn __Cr_new_60851() -> Self { Self { base: __split_buffer_pointer_layout_1e63::__Cr_new_25426() } }
}

impl __split_buffer_055f {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __split_buffer_pointer_layout_6586::new() } }
}

impl __split_buffer_Accessor_f0ba {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        Self::__destruct_at_end(
            this,
            __split_buffer_size_layout_0531::begin(this as *mut __split_buffer_size_layout_0531),
        );
    }
}

impl __split_buffer_Candidate_73d0 {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        Self::__destruct_at_end(
            this,
            __split_buffer_size_layout_d14b::begin(this as *mut __split_buffer_size_layout_d14b),
        );
    }
}

impl __split_buffer_Receiver_bfb8 {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        Self::__destruct_at_end(
            this,
            __split_buffer_size_layout_88dc::begin(this as *mut __split_buffer_size_layout_88dc),
        );
    }
}

impl __split_buffer_be98 {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        Self::__destruct_at_end(
            this,
            __split_buffer_size_layout_cc84::begin(this as *mut __split_buffer_size_layout_cc84),
        );
    }
}

impl __split_buffer_d19a {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        Self::__destruct_at_end(
            this,
            __split_buffer_size_layout_010d::begin(this as *mut __split_buffer_size_layout_010d),
        );
    }
}

impl __split_buffer_b7eb {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        Self::__destruct_at_end(
            this,
            __split_buffer_size_layout_9627::begin(this as *mut __split_buffer_size_layout_9627),
        );
    }
}

impl __split_buffer_e069 {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        Self::__destruct_at_end(
            this,
            __split_buffer_size_layout_9da5::begin(this as *mut __split_buffer_size_layout_9da5),
        );
    }
}

impl __split_buffer_a04a {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        Self::__destruct_at_end(
            this,
            __split_buffer_size_layout_1db3::begin(this as *mut __split_buffer_size_layout_1db3),
        );
    }
}

impl __split_buffer_01ce {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        Self::__destruct_at_end(
            this,
            __split_buffer_size_layout_285a::begin(this as *mut __split_buffer_size_layout_285a),
        );
    }
}

impl __split_buffer_9d20 {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        Self::__destruct_at_end(
            this,
            __split_buffer_size_layout_66ed::begin(this as *mut __split_buffer_size_layout_66ed),
        );
    }
}

impl __split_buffer_Slot_516e {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        Self::__destruct_at_end(
            this,
            __split_buffer_size_layout_5c62::begin(this as *mut __split_buffer_size_layout_5c62),
        );
    }
}

impl __split_buffer_Hit_883f {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        Self::__destruct_at_end(
            this,
            __split_buffer_size_layout_54be::begin(this as *mut __split_buffer_size_layout_54be),
        );
    }
}

impl __split_buffer_HostObject_4fb2 {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        Self::__destruct_at_end(
            this,
            __split_buffer_size_layout_9cc0::begin(this as *mut __split_buffer_size_layout_9cc0),
        );
    }
}

impl __split_buffer_Param_3352 {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        Self::__destruct_at_end(
            this,
            __split_buffer_size_layout_d8f2::begin(this as *mut __split_buffer_size_layout_d8f2),
        );
    }
}

impl __split_buffer_Entry_be79 {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        Self::__destruct_at_end(
            this,
            __split_buffer_size_layout_916b::begin(this as *mut __split_buffer_size_layout_916b),
        );
    }
}

impl __split_buffer_Rule_a08e {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        Self::__destruct_at_end(
            this,
            __split_buffer_size_layout_adc0::begin(this as *mut __split_buffer_size_layout_adc0),
        );
    }
}

impl __split_buffer_ViewInfo_b169 {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        Self::__destruct_at_end(
            this,
            __split_buffer_size_layout_a088::begin(this as *mut __split_buffer_size_layout_a088),
        );
    }
}

impl __split_buffer_Global_758d {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        Self::__destruct_at_end(
            this,
            __split_buffer_size_layout_c23a::begin(this as *mut __split_buffer_size_layout_c23a),
        );
    }
}

impl __split_buffer_MemberSlot_d1a3 {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        Self::__destruct_at_end(
            this,
            __split_buffer_size_layout_74ff::begin(this as *mut __split_buffer_size_layout_74ff),
        );
    }
}

impl __split_buffer_Slot_83f8 {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        Self::__destruct_at_end(
            this,
            __split_buffer_size_layout_2d31::begin(this as *mut __split_buffer_size_layout_2d31),
        );
    }
}

impl __split_buffer_BuiltinFunction_54f8 {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        Self::__destruct_at_end(
            this,
            __split_buffer_size_layout_ece6::begin(this as *mut __split_buffer_size_layout_ece6),
        );
    }
}

impl __split_buffer_BuiltinGlobal_40b5 {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        Self::__destruct_at_end(
            this,
            __split_buffer_size_layout_ac33::begin(this as *mut __split_buffer_size_layout_ac33),
        );
    }
}

impl __split_buffer_BuiltinType_b7db {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        Self::__destruct_at_end(
            this,
            __split_buffer_size_layout_7f9a::begin(this as *mut __split_buffer_size_layout_7f9a),
        );
    }
}

impl __split_buffer_CaptureTrigger_69c2 {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        Self::__destruct_at_end(
            this,
            __split_buffer_size_layout_8342::begin(this as *mut __split_buffer_size_layout_8342),
        );
    }
}

impl __split_buffer_Member_ecce {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        Self::__destruct_at_end(
            this,
            __split_buffer_size_layout_e214::begin(this as *mut __split_buffer_size_layout_e214),
        );
    }
}

impl __split_buffer_Region_4f05 {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        Self::__destruct_at_end(
            this,
            __split_buffer_size_layout_8802::begin(this as *mut __split_buffer_size_layout_8802),
        );
    }
}

impl __split_buffer_WatchRun_88fc {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        Self::__destruct_at_end(
            this,
            __split_buffer_size_layout_14d6::begin(this as *mut __split_buffer_size_layout_14d6),
        );
    }
}

impl __split_buffer_DiscoveredApi_90db {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        Self::__destruct_at_end(
            this,
            __split_buffer_size_layout_5f45::begin(this as *mut __split_buffer_size_layout_5f45),
        );
    }
}

impl __split_buffer_DiscoveredMember_74e2 {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        Self::__destruct_at_end(
            this,
            __split_buffer_size_layout_eda0::begin(this as *mut __split_buffer_size_layout_eda0),
        );
    }
}

impl __split_buffer_EnumList_8202 {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        Self::__destruct_at_end(
            this,
            __split_buffer_size_layout_fee3::begin(this as *mut __split_buffer_size_layout_fee3),
        );
    }
}

impl __split_buffer_484a {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        Self::__destruct_at_end(
            this,
            __split_buffer_size_layout_4d7e::begin(this as *mut __split_buffer_size_layout_4d7e),
        );
    }
}

impl __split_buffer_ExploreArg_21f7 {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        Self::__destruct_at_end(
            this,
            __split_buffer_size_layout_6685::begin(this as *mut __split_buffer_size_layout_6685),
        );
    }
}

impl __split_buffer_ExploreProbe_039b {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        Self::__destruct_at_end(
            this,
            __split_buffer_size_layout_42d0::begin(this as *mut __split_buffer_size_layout_42d0),
        );
    }
}

impl __split_buffer_TargetFlagEntry_6e3e {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        Self::__destruct_at_end(
            this,
            __split_buffer_size_layout_750e::begin(this as *mut __split_buffer_size_layout_750e),
        );
    }
}

impl __split_buffer_GenContext_90cf {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        Self::__destruct_at_end(
            this,
            __split_buffer_size_layout_4347::begin(this as *mut __split_buffer_size_layout_4347),
        );
    }
}

impl __split_buffer_Generator_ptr_6cab {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        Self::__destruct_at_end(
            this,
            __split_buffer_size_layout_0377::begin(this as *mut __split_buffer_size_layout_0377),
        );
    }
}

impl __split_buffer_JsType_b5a1 {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        Self::__destruct_at_end(
            this,
            __split_buffer_size_layout_344a::begin(this as *mut __split_buffer_size_layout_344a),
        );
    }
}

impl __split_buffer_JsonValue_8b83 {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        Self::__destruct_at_end(
            this,
            __split_buffer_size_layout_9c88::begin(this as *mut __split_buffer_size_layout_9c88),
        );
    }
}

impl __split_buffer_KnownKey_751b {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        Self::__destruct_at_end(
            this,
            __split_buffer_size_layout_a836::begin(this as *mut __split_buffer_size_layout_a836),
        );
    }
}

impl __split_buffer_Mutator_ptr_aa2e {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        Self::__destruct_at_end(
            this,
            __split_buffer_size_layout_f287::begin(this as *mut __split_buffer_size_layout_f287),
        );
    }
}

impl __split_buffer_OptionsBag_a354 {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        Self::__destruct_at_end(
            this,
            __split_buffer_size_layout_dd37::begin(this as *mut __split_buffer_size_layout_dd37),
        );
    }
}

impl __split_buffer_PrivateName_161a {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        Self::__destruct_at_end(
            this,
            __split_buffer_size_layout_d69d::begin(this as *mut __split_buffer_size_layout_d69d),
        );
    }
}

impl __split_buffer_Reducer_ptr_a5a6 {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        Self::__destruct_at_end(
            this,
            __split_buffer_size_layout_f472::begin(this as *mut __split_buffer_size_layout_f472),
        );
    }
}

impl __split_buffer_Tunable_ptr_cfb0 {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        Self::__destruct_at_end(
            this,
            __split_buffer_size_layout_993c::begin(this as *mut __split_buffer_size_layout_993c),
        );
    }
}

impl __split_buffer_Variable_e2cb {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        Self::__destruct_at_end(
            this,
            __split_buffer_size_layout_87be::begin(this as *mut __split_buffer_size_layout_87be),
        );
    }
}

impl __split_buffer_WasmSignature_24fb {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        Self::__destruct_at_end(
            this,
            __split_buffer_size_layout_66af::begin(this as *mut __split_buffer_size_layout_66af),
        );
    }
}

impl __split_buffer_WasmType_95fc {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        Self::__destruct_at_end(
            this,
            __split_buffer_size_layout_ae06::begin(this as *mut __split_buffer_size_layout_ae06),
        );
    }
}

impl __split_buffer_Destructor_5ecb {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        Self::__destruct_at_end(
            this,
            __split_buffer_size_layout_8a17::begin(this as *mut __split_buffer_size_layout_8a17),
        );
    }
}

impl __split_buffer_Segment_fdfb {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        Self::__destruct_at_end(
            this,
            __split_buffer_size_layout_c989::begin(this as *mut __split_buffer_size_layout_c989),
        );
    }
}

impl __split_buffer_Binding_ptr_da25 {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        Self::__destruct_at_end(
            this,
            __split_buffer_pointer_layout_7672::begin(this as *mut __split_buffer_pointer_layout_7672),
        );
    }
}

impl __split_buffer_Binding_ptr_04d1 {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        Self::__destruct_at_end(
            this,
            __split_buffer_size_layout_ad73::begin(this as *mut __split_buffer_size_layout_ad73),
        );
    }
}

impl __split_buffer_Expression_ptr_fe4e {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        Self::__destruct_at_end(
            this,
            __split_buffer_size_layout_5f25::begin(this as *mut __split_buffer_size_layout_5f25),
        );
    }
}

impl __split_buffer_Identifier_ptr_a22b {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        Self::__destruct_at_end(
            this,
            __split_buffer_size_layout_d97b::begin(this as *mut __split_buffer_size_layout_d97b),
        );
    }
}

impl __split_buffer_Node_ptr_19c8 {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        Self::__destruct_at_end(
            this,
            __split_buffer_size_layout_bb28::begin(this as *mut __split_buffer_size_layout_bb28),
        );
    }
}

impl __split_buffer_NodeSpan_7642 {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        Self::__destruct_at_end(
            this,
            __split_buffer_size_layout_82e6::begin(this as *mut __split_buffer_size_layout_82e6),
        );
    }
}

impl __split_buffer_FunctionState_b8b6 {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        Self::__destruct_at_end(
            this,
            __split_buffer_size_layout_0d99::begin(this as *mut __split_buffer_size_layout_0d99),
        );
    }
}

impl __split_buffer_Scope_ptr_1b29 {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        Self::__destruct_at_end(
            this,
            __split_buffer_pointer_layout_2e45::begin(this as *mut __split_buffer_pointer_layout_2e45),
        );
    }
}

impl __split_buffer_Scope_ptr_f980 {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        Self::__destruct_at_end(
            this,
            __split_buffer_size_layout_4457::begin(this as *mut __split_buffer_size_layout_4457),
        );
    }
}

impl __split_buffer_AnnexBFunction_c509 {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        Self::__destruct_at_end(
            this,
            __split_buffer_size_layout_4b4a::begin(this as *mut __split_buffer_size_layout_4b4a),
        );
    }
}

impl __split_buffer_PendingReference_0995 {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        Self::__destruct_at_end(
            this,
            __split_buffer_size_layout_8968::begin(this as *mut __split_buffer_size_layout_8968),
        );
    }
}

impl __split_buffer_Statement_ptr_0980 {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        Self::__destruct_at_end(
            this,
            __split_buffer_size_layout_7e84::begin(this as *mut __split_buffer_size_layout_7e84),
        );
    }
}

impl __split_buffer_SwitchCase_ptr_0ac0 {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        Self::__destruct_at_end(
            this,
            __split_buffer_size_layout_cb09::begin(this as *mut __split_buffer_size_layout_cb09),
        );
    }
}

impl __split_buffer_359c {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        Self::__destruct_at_end(
            this,
            __split_buffer_size_layout_ebe3::begin(this as *mut __split_buffer_size_layout_ebe3),
        );
    }
}

impl __split_buffer_90fa {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        Self::__destruct_at_end(
            this,
            __split_buffer_size_layout_cfdf::begin(this as *mut __split_buffer_size_layout_cfdf),
        );
    }
}

impl __split_buffer_c31a {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        Self::__destruct_at_end(
            this,
            __split_buffer_size_layout_331a::begin(this as *mut __split_buffer_size_layout_331a),
        );
    }
}

impl __split_buffer_51ae {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        Self::__destruct_at_end(
            this,
            __split_buffer_size_layout_7087::begin(this as *mut __split_buffer_size_layout_7087),
        );
    }
}

impl __split_buffer_c3e2 {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        Self::__destruct_at_end(
            this,
            __split_buffer_size_layout_b612::begin(this as *mut __split_buffer_size_layout_b612),
        );
    }
}

impl __split_buffer_c3fb {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        Self::__destruct_at_end(
            this,
            __split_buffer_size_layout_982e::begin(this as *mut __split_buffer_size_layout_982e),
        );
    }
}

impl __split_buffer_75cb {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        Self::__destruct_at_end(
            this,
            __split_buffer_size_layout_5696::begin(this as *mut __split_buffer_size_layout_5696),
        );
    }
}

impl __split_buffer_8fcc {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        Self::__destruct_at_end(
            this,
            __split_buffer_size_layout_7290::begin(this as *mut __split_buffer_size_layout_7290),
        );
    }
}

impl __split_buffer_pair_u32_f64_9e20 {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        Self::__destruct_at_end(
            this,
            __split_buffer_size_layout_0165::begin(this as *mut __split_buffer_size_layout_0165),
        );
    }
}

impl __split_buffer_ProgramPtr_bd7f {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        Self::__destruct_at_end(
            this,
            __split_buffer_size_layout_8845::begin(this as *mut __split_buffer_size_layout_8845),
        );
    }
}

impl __split_buffer_string_ptr_3201 {
    #[inline]
    pub unsafe fn __Cr_clear_5c531(this: *mut Self) {
        Self::__Cr___destruct_at_end_string_ptr_ptr_6f253(
            this,
            __split_buffer_pointer_layout_1e63::__Cr_begin_14301(this as *mut __split_buffer_pointer_layout_1e63),
        );
    }
}

impl __split_buffer_thread_2c8b {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        Self::__destruct_at_end(
            this,
            __split_buffer_size_layout_b7b8::begin(this as *mut __split_buffer_size_layout_b7b8),
        );
    }
}

impl __split_buffer_7e43 {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        Self::__destruct_at_end(
            this,
            __split_buffer_size_layout_29ac::begin(this as *mut __split_buffer_size_layout_29ac),
        );
    }
}

impl __split_buffer_26b7 {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        Self::__destruct_at_end(
            this,
            __split_buffer_size_layout_e771::begin(this as *mut __split_buffer_size_layout_e771),
        );
    }
}

impl __split_buffer_65bc {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        Self::__destruct_at_end(
            this,
            __split_buffer_size_layout_2a23::begin(this as *mut __split_buffer_size_layout_2a23),
        );
    }
}

impl __split_buffer_d768 {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        Self::__destruct_at_end(
            this,
            __split_buffer_size_layout_c8be::begin(this as *mut __split_buffer_size_layout_c8be),
        );
    }
}

impl __split_buffer_055f {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        Self::__destruct_at_end(
            this,
            __split_buffer_pointer_layout_6586::begin(this as *mut __split_buffer_pointer_layout_6586),
        );
    }
}

impl __split_buffer_44aa {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        Self::__destruct_at_end(
            this,
            __split_buffer_size_layout_7b72::begin(this as *mut __split_buffer_size_layout_7b72),
        );
    }
}

impl __split_buffer_f90e {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        Self::__destruct_at_end(
            this,
            __split_buffer_size_layout_114d::begin(this as *mut __split_buffer_size_layout_114d),
        );
    }
}

impl __split_buffer_00c4 {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        Self::__destruct_at_end(
            this,
            __split_buffer_size_layout_5900::begin(this as *mut __split_buffer_size_layout_5900),
        );
    }
}

impl __split_buffer_vector_usize_3f75 {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        Self::__destruct_at_end(
            this,
            __split_buffer_size_layout_41bc::begin(this as *mut __split_buffer_size_layout_41bc),
        );
    }
}

impl __split_buffer_Binding_ptr_da25 {
    #[inline]
    pub unsafe fn front(this: *mut Self) -> *mut *mut Binding {
        __split_buffer_pointer_layout_7672::begin(this as *mut __split_buffer_pointer_layout_7672)
    }
}

impl __split_buffer_Scope_ptr_1b29 {
    #[inline]
    pub unsafe fn front(this: *mut Self) -> *mut *mut Scope {
        __split_buffer_pointer_layout_2e45::begin(this as *mut __split_buffer_pointer_layout_2e45)
    }
}

impl __split_buffer_string_ptr_3201 {
    #[inline]
    pub unsafe fn __Cr_front_096a5(this: *mut Self) -> *mut *mut string {
        __split_buffer_pointer_layout_1e63::__Cr_begin_14301(this as *mut __split_buffer_pointer_layout_1e63)
    }
}

impl __split_buffer_055f {
    #[inline]
    pub unsafe fn front(this: *mut Self) -> *mut *mut vector_ArgSpec {
        __split_buffer_pointer_layout_6586::begin(this as *mut __split_buffer_pointer_layout_6586)
    }
}

impl __split_buffer_Binding_ptr_da25 {
    #[inline]
    pub unsafe fn pop_front(this: *mut Self) {
        Self::__destruct_at_begin(
            this,
            __split_buffer_pointer_layout_7672::begin(this as *mut __split_buffer_pointer_layout_7672).add(1),
        );
    }
}

impl __split_buffer_Scope_ptr_1b29 {
    #[inline]
    pub unsafe fn pop_front(this: *mut Self) {
        Self::__destruct_at_begin(
            this,
            __split_buffer_pointer_layout_2e45::begin(this as *mut __split_buffer_pointer_layout_2e45).add(1),
        );
    }
}

impl __split_buffer_string_ptr_3201 {
    #[inline]
    pub unsafe fn __Cr_pop_front_6d6f1(this: *mut Self) {
        Self::__Cr___destruct_at_begin_string_ptr_ptr_43700(
            this,
            __split_buffer_pointer_layout_1e63::__Cr_begin_14301(this as *mut __split_buffer_pointer_layout_1e63)
                .add(1),
        );
    }
}

impl __split_buffer_055f {
    #[inline]
    pub unsafe fn pop_front(this: *mut Self) {
        Self::__destruct_at_begin(
            this,
            __split_buffer_pointer_layout_6586::begin(this as *mut __split_buffer_pointer_layout_6586).add(1),
        );
    }
}

impl __split_buffer_Binding_ptr_da25 {
    #[inline]
    pub unsafe fn __destruct_at_begin(this: *mut Self, __new_begin: *mut *mut Binding) {
        Self::__destruct_at_begin_true_type(
            this,
            __new_begin,
            *(&mut rt::zeroed!(is_trivially_destructible_Binding_ptr) as *mut is_trivially_destructible_Binding_ptr
                as *mut true_type),
        );
    }
}

impl __split_buffer_Scope_ptr_1b29 {
    #[inline]
    pub unsafe fn __destruct_at_begin(this: *mut Self, __new_begin: *mut *mut Scope) {
        Self::__destruct_at_begin_true_type(
            this,
            __new_begin,
            *(&mut rt::zeroed!(is_trivially_destructible_Scope_ptr) as *mut is_trivially_destructible_Scope_ptr
                as *mut true_type),
        );
    }
}

impl __split_buffer_string_ptr_3201 {
    #[inline]
    pub unsafe fn __Cr___destruct_at_begin_string_ptr_ptr_43700(this: *mut Self, __new_begin: *mut *mut string) {
        Self::__Cr___destruct_at_begin_string_ptr_ptr_true_type_f7f6f(
            this,
            __new_begin,
            *(&mut rt::zeroed!(is_trivially_destructible_string_ptr) as *mut is_trivially_destructible_string_ptr
                as *mut true_type),
        );
    }
}

impl __split_buffer_055f {
    #[inline]
    pub unsafe fn __destruct_at_begin(this: *mut Self, __new_begin: *mut *mut vector_ArgSpec) {
        Self::__destruct_at_begin_true_type(
            this,
            __new_begin,
            *(&mut rt::zeroed!(is_trivially_destructible_vector_ArgSpec_ptr)
                as *mut is_trivially_destructible_vector_ArgSpec_ptr as *mut true_type),
        );
    }
}

impl __split_buffer_Accessor_f0ba {
    #[inline]
    pub unsafe fn __destruct_at_end(this: *mut Self, __new_last: *mut GenReturnOverride_Accessor) {
        Self::__destruct_at_end_false_type(this, __new_last, rt::zeroed!(false_type));
    }
}

impl __split_buffer_Candidate_73d0 {
    #[inline]
    pub unsafe fn __destruct_at_end(this: *mut Self, __new_last: *mut CodeGen_BooleanMethodCall_Candidate) {
        Self::__destruct_at_end_false_type(this, __new_last, rt::zeroed!(false_type));
    }
}

impl __split_buffer_Receiver_bfb8 {
    #[inline]
    pub unsafe fn __destruct_at_end(this: *mut Self, __new_last: *mut GenReturnOverride_Receiver) {
        Self::__destruct_at_end_false_type(this, __new_last, rt::zeroed!(false_type));
    }
}

impl __split_buffer_be98 {
    #[inline]
    pub unsafe fn __destruct_at_end(this: *mut Self, __new_last: *mut *const ViewInfo) {
        Self::__destruct_at_end_false_type(this, __new_last, rt::zeroed!(false_type));
    }
}

impl __split_buffer_d19a {
    #[inline]
    pub unsafe fn __destruct_at_end(this: *mut Self, __new_last: *mut *const BuiltinGlobal) {
        Self::__destruct_at_end_false_type(this, __new_last, rt::zeroed!(false_type));
    }
}

impl __split_buffer_b7eb {
    #[inline]
    pub unsafe fn __destruct_at_end(this: *mut Self, __new_last: *mut *const Component) {
        Self::__destruct_at_end_false_type(this, __new_last, rt::zeroed!(false_type));
    }
}

impl __split_buffer_e069 {
    #[inline]
    pub unsafe fn __destruct_at_end(this: *mut Self, __new_last: *mut *const KnownKey) {
        Self::__destruct_at_end_false_type(this, __new_last, rt::zeroed!(false_type));
    }
}

impl __split_buffer_a04a {
    #[inline]
    pub unsafe fn __destruct_at_end(this: *mut Self, __new_last: *mut *const PrivateName) {
        Self::__destruct_at_end_false_type(this, __new_last, rt::zeroed!(false_type));
    }
}

impl __split_buffer_01ce {
    #[inline]
    pub unsafe fn __destruct_at_end(this: *mut Self, __new_last: *mut *const Program) {
        Self::__destruct_at_end_false_type(this, __new_last, rt::zeroed!(false_type));
    }
}

impl __split_buffer_9d20 {
    #[inline]
    pub unsafe fn __destruct_at_end(this: *mut Self, __new_last: *mut *const Variable) {
        Self::__destruct_at_end_false_type(this, __new_last, rt::zeroed!(false_type));
    }
}

impl __split_buffer_Slot_516e {
    #[inline]
    pub unsafe fn __destruct_at_end(this: *mut Self, __new_last: *mut ExpressionSimplifier_Slot) {
        Self::__destruct_at_end_false_type(this, __new_last, rt::zeroed!(false_type));
    }
}

impl __split_buffer_Hit_883f {
    #[inline]
    pub unsafe fn __destruct_at_end(this: *mut Self, __new_last: *mut Hit) {
        Self::__destruct_at_end_false_type(this, __new_last, rt::zeroed!(false_type));
    }
}

impl __split_buffer_HostObject_4fb2 {
    #[inline]
    pub unsafe fn __destruct_at_end(this: *mut Self, __new_last: *mut HostObject) {
        Self::__destruct_at_end_false_type(this, __new_last, rt::zeroed!(false_type));
    }
}

impl __split_buffer_Param_3352 {
    #[inline]
    pub unsafe fn __destruct_at_end(this: *mut Self, __new_last: *mut Param) {
        Self::__destruct_at_end_false_type(this, __new_last, rt::zeroed!(false_type));
    }
}

impl __split_buffer_Entry_be79 {
    #[inline]
    pub unsafe fn __destruct_at_end(this: *mut Self, __new_last: *mut RarityState_Entry) {
        Self::__destruct_at_end_false_type(this, __new_last, rt::zeroed!(false_type));
    }
}

impl __split_buffer_Rule_a08e {
    #[inline]
    pub unsafe fn __destruct_at_end(this: *mut Self, __new_last: *mut Rule) {
        Self::__destruct_at_end_false_type(this, __new_last, rt::zeroed!(false_type));
    }
}

impl __split_buffer_ViewInfo_b169 {
    #[inline]
    pub unsafe fn __destruct_at_end(this: *mut Self, __new_last: *mut ViewInfo) {
        Self::__destruct_at_end_false_type(this, __new_last, rt::zeroed!(false_type));
    }
}

impl __split_buffer_Global_758d {
    #[inline]
    pub unsafe fn __destruct_at_end(this: *mut Self, __new_last: *mut WasmBuilder_Global) {
        Self::__destruct_at_end_false_type(this, __new_last, rt::zeroed!(false_type));
    }
}

impl __split_buffer_MemberSlot_d1a3 {
    #[inline]
    pub unsafe fn __destruct_at_end(this: *mut Self, __new_last: *mut Builder_MemberSlot) {
        Self::__destruct_at_end_false_type(this, __new_last, rt::zeroed!(false_type));
    }
}

impl __split_buffer_Slot_83f8 {
    #[inline]
    pub unsafe fn __destruct_at_end(this: *mut Self, __new_last: *mut Builder_Slot) {
        Self::__destruct_at_end_false_type(this, __new_last, rt::zeroed!(false_type));
    }
}

impl __split_buffer_BuiltinFunction_54f8 {
    #[inline]
    pub unsafe fn __destruct_at_end(this: *mut Self, __new_last: *mut BuiltinFunction) {
        Self::__destruct_at_end_false_type(this, __new_last, rt::zeroed!(false_type));
    }
}

impl __split_buffer_BuiltinGlobal_40b5 {
    #[inline]
    pub unsafe fn __destruct_at_end(this: *mut Self, __new_last: *mut BuiltinGlobal) {
        Self::__destruct_at_end_false_type(this, __new_last, rt::zeroed!(false_type));
    }
}

impl __split_buffer_BuiltinType_b7db {
    #[inline]
    pub unsafe fn __destruct_at_end(this: *mut Self, __new_last: *mut BuiltinType) {
        Self::__destruct_at_end_false_type(this, __new_last, rt::zeroed!(false_type));
    }
}

impl __split_buffer_CaptureTrigger_69c2 {
    #[inline]
    pub unsafe fn __destruct_at_end(this: *mut Self, __new_last: *mut CaptureTrigger) {
        Self::__destruct_at_end_false_type(this, __new_last, rt::zeroed!(false_type));
    }
}

impl __split_buffer_Member_ecce {
    #[inline]
    pub unsafe fn __destruct_at_end(this: *mut Self, __new_last: *mut ClassMemberPlan_Member) {
        Self::__destruct_at_end_false_type(this, __new_last, rt::zeroed!(false_type));
    }
}

impl __split_buffer_Region_4f05 {
    #[inline]
    pub unsafe fn __destruct_at_end(this: *mut Self, __new_last: *mut CoverageMap_Region) {
        Self::__destruct_at_end_false_type(this, __new_last, rt::zeroed!(false_type));
    }
}

impl __split_buffer_WatchRun_88fc {
    #[inline]
    pub unsafe fn __destruct_at_end(this: *mut Self, __new_last: *mut CoverageMap_WatchRun) {
        Self::__destruct_at_end_false_type(this, __new_last, rt::zeroed!(false_type));
    }
}

impl __split_buffer_DiscoveredApi_90db {
    #[inline]
    pub unsafe fn __destruct_at_end(this: *mut Self, __new_last: *mut DiscoveredApi) {
        Self::__destruct_at_end_false_type(this, __new_last, rt::zeroed!(false_type));
    }
}

impl __split_buffer_DiscoveredMember_74e2 {
    #[inline]
    pub unsafe fn __destruct_at_end(this: *mut Self, __new_last: *mut DiscoveredMember) {
        Self::__destruct_at_end_false_type(this, __new_last, rt::zeroed!(false_type));
    }
}

impl __split_buffer_EnumList_8202 {
    #[inline]
    pub unsafe fn __destruct_at_end(this: *mut Self, __new_last: *mut EnumList) {
        Self::__destruct_at_end_false_type(this, __new_last, rt::zeroed!(false_type));
    }
}

impl __split_buffer_484a {
    #[inline]
    pub unsafe fn __destruct_at_end(this: *mut Self, __new_last: *mut Environment_DiscoveredSignatureEntry) {
        Self::__destruct_at_end_false_type(this, __new_last, rt::zeroed!(false_type));
    }
}

impl __split_buffer_ExploreArg_21f7 {
    #[inline]
    pub unsafe fn __destruct_at_end(this: *mut Self, __new_last: *mut ExploreArg) {
        Self::__destruct_at_end_false_type(this, __new_last, rt::zeroed!(false_type));
    }
}

impl __split_buffer_ExploreProbe_039b {
    #[inline]
    pub unsafe fn __destruct_at_end(this: *mut Self, __new_last: *mut ExploreProbe) {
        Self::__destruct_at_end_false_type(this, __new_last, rt::zeroed!(false_type));
    }
}

impl __split_buffer_TargetFlagEntry_6e3e {
    #[inline]
    pub unsafe fn __destruct_at_end(this: *mut Self, __new_last: *mut Fuzzer_TargetFlagEntry) {
        Self::__destruct_at_end_false_type(this, __new_last, rt::zeroed!(false_type));
    }
}

impl __split_buffer_GenContext_90cf {
    #[inline]
    pub unsafe fn __destruct_at_end(this: *mut Self, __new_last: *mut GenContext) {
        Self::__destruct_at_end_false_type(this, __new_last, rt::zeroed!(false_type));
    }
}

impl __split_buffer_Generator_ptr_6cab {
    #[inline]
    pub unsafe fn __destruct_at_end(this: *mut Self, __new_last: *mut *mut Generator) {
        Self::__destruct_at_end_false_type(this, __new_last, rt::zeroed!(false_type));
    }
}

impl __split_buffer_JsType_b5a1 {
    #[inline]
    pub unsafe fn __destruct_at_end(this: *mut Self, __new_last: *mut JsType) {
        Self::__destruct_at_end_false_type(this, __new_last, rt::zeroed!(false_type));
    }
}

impl __split_buffer_JsonValue_8b83 {
    #[inline]
    pub unsafe fn __destruct_at_end(this: *mut Self, __new_last: *mut JsonValue) {
        Self::__destruct_at_end_false_type(this, __new_last, rt::zeroed!(false_type));
    }
}

impl __split_buffer_KnownKey_751b {
    #[inline]
    pub unsafe fn __destruct_at_end(this: *mut Self, __new_last: *mut KnownKey) {
        Self::__destruct_at_end_false_type(this, __new_last, rt::zeroed!(false_type));
    }
}

impl __split_buffer_Mutator_ptr_aa2e {
    #[inline]
    pub unsafe fn __destruct_at_end(this: *mut Self, __new_last: *mut *mut Mutator) {
        Self::__destruct_at_end_false_type(this, __new_last, rt::zeroed!(false_type));
    }
}

impl __split_buffer_OptionsBag_a354 {
    #[inline]
    pub unsafe fn __destruct_at_end(this: *mut Self, __new_last: *mut OptionsBag) {
        Self::__destruct_at_end_false_type(this, __new_last, rt::zeroed!(false_type));
    }
}

impl __split_buffer_PrivateName_161a {
    #[inline]
    pub unsafe fn __destruct_at_end(this: *mut Self, __new_last: *mut PrivateName) {
        Self::__destruct_at_end_false_type(this, __new_last, rt::zeroed!(false_type));
    }
}

impl __split_buffer_Reducer_ptr_a5a6 {
    #[inline]
    pub unsafe fn __destruct_at_end(this: *mut Self, __new_last: *mut *mut Reducer) {
        Self::__destruct_at_end_false_type(this, __new_last, rt::zeroed!(false_type));
    }
}

impl __split_buffer_Tunable_ptr_cfb0 {
    #[inline]
    pub unsafe fn __destruct_at_end(this: *mut Self, __new_last: *mut *mut Tunable) {
        Self::__destruct_at_end_false_type(this, __new_last, rt::zeroed!(false_type));
    }
}

impl __split_buffer_Variable_e2cb {
    #[inline]
    pub unsafe fn __destruct_at_end(this: *mut Self, __new_last: *mut Variable) {
        Self::__destruct_at_end_false_type(this, __new_last, rt::zeroed!(false_type));
    }
}

impl __split_buffer_WasmSignature_24fb {
    #[inline]
    pub unsafe fn __destruct_at_end(this: *mut Self, __new_last: *mut WasmSignature) {
        Self::__destruct_at_end_false_type(this, __new_last, rt::zeroed!(false_type));
    }
}

impl __split_buffer_WasmType_95fc {
    #[inline]
    pub unsafe fn __destruct_at_end(this: *mut Self, __new_last: *mut WasmType) {
        Self::__destruct_at_end_false_type(this, __new_last, rt::zeroed!(false_type));
    }
}

impl __split_buffer_Destructor_5ecb {
    #[inline]
    pub unsafe fn __destruct_at_end(this: *mut Self, __new_last: *mut Arena_Destructor) {
        Self::__destruct_at_end_false_type(this, __new_last, rt::zeroed!(false_type));
    }
}

impl __split_buffer_Segment_fdfb {
    #[inline]
    pub unsafe fn __destruct_at_end(this: *mut Self, __new_last: *mut Arena_Segment) {
        Self::__destruct_at_end_false_type(this, __new_last, rt::zeroed!(false_type));
    }
}

impl __split_buffer_Binding_ptr_da25 {
    #[inline]
    pub unsafe fn __destruct_at_end(this: *mut Self, __new_last: *mut *mut Binding) {
        Self::__destruct_at_end_false_type(this, __new_last, rt::zeroed!(false_type));
    }
}

impl __split_buffer_Binding_ptr_04d1 {
    #[inline]
    pub unsafe fn __destruct_at_end(this: *mut Self, __new_last: *mut *mut Binding) {
        Self::__destruct_at_end_false_type(this, __new_last, rt::zeroed!(false_type));
    }
}

impl __split_buffer_Expression_ptr_fe4e {
    #[inline]
    pub unsafe fn __destruct_at_end(this: *mut Self, __new_last: *mut *mut Expression) {
        Self::__destruct_at_end_false_type(this, __new_last, rt::zeroed!(false_type));
    }
}

impl __split_buffer_Identifier_ptr_a22b {
    #[inline]
    pub unsafe fn __destruct_at_end(this: *mut Self, __new_last: *mut *mut Identifier) {
        Self::__destruct_at_end_false_type(this, __new_last, rt::zeroed!(false_type));
    }
}

impl __split_buffer_Node_ptr_19c8 {
    #[inline]
    pub unsafe fn __destruct_at_end(this: *mut Self, __new_last: *mut *mut Node) {
        Self::__destruct_at_end_false_type(this, __new_last, rt::zeroed!(false_type));
    }
}

impl __split_buffer_NodeSpan_7642 {
    #[inline]
    pub unsafe fn __destruct_at_end(this: *mut Self, __new_last: *mut NodeSpan) {
        Self::__destruct_at_end_false_type(this, __new_last, rt::zeroed!(false_type));
    }
}

impl __split_buffer_FunctionState_b8b6 {
    #[inline]
    pub unsafe fn __destruct_at_end(this: *mut Self, __new_last: *mut Parser_FunctionState) {
        Self::__destruct_at_end_false_type(this, __new_last, rt::zeroed!(false_type));
    }
}

impl __split_buffer_Scope_ptr_1b29 {
    #[inline]
    pub unsafe fn __destruct_at_end(this: *mut Self, __new_last: *mut *mut Scope) {
        Self::__destruct_at_end_false_type(this, __new_last, rt::zeroed!(false_type));
    }
}

impl __split_buffer_Scope_ptr_f980 {
    #[inline]
    pub unsafe fn __destruct_at_end(this: *mut Self, __new_last: *mut *mut Scope) {
        Self::__destruct_at_end_false_type(this, __new_last, rt::zeroed!(false_type));
    }
}

impl __split_buffer_AnnexBFunction_c509 {
    #[inline]
    pub unsafe fn __destruct_at_end(this: *mut Self, __new_last: *mut ScopeBuilder_AnnexBFunction) {
        Self::__destruct_at_end_false_type(this, __new_last, rt::zeroed!(false_type));
    }
}

impl __split_buffer_PendingReference_0995 {
    #[inline]
    pub unsafe fn __destruct_at_end(this: *mut Self, __new_last: *mut ScopeBuilder_PendingReference) {
        Self::__destruct_at_end_false_type(this, __new_last, rt::zeroed!(false_type));
    }
}

impl __split_buffer_Statement_ptr_0980 {
    #[inline]
    pub unsafe fn __destruct_at_end(this: *mut Self, __new_last: *mut *mut Statement) {
        Self::__destruct_at_end_false_type(this, __new_last, rt::zeroed!(false_type));
    }
}

impl __split_buffer_SwitchCase_ptr_0ac0 {
    #[inline]
    pub unsafe fn __destruct_at_end(this: *mut Self, __new_last: *mut *mut SwitchCase) {
        Self::__destruct_at_end_false_type(this, __new_last, rt::zeroed!(false_type));
    }
}

impl __split_buffer_359c {
    #[inline]
    pub unsafe fn __destruct_at_end(this: *mut Self, __new_last: *mut *mut TemplateElement) {
        Self::__destruct_at_end_false_type(this, __new_last, rt::zeroed!(false_type));
    }
}

impl __split_buffer_90fa {
    #[inline]
    pub unsafe fn __destruct_at_end(this: *mut Self, __new_last: *mut *mut VariableDeclarator) {
        Self::__destruct_at_end_false_type(this, __new_last, rt::zeroed!(false_type));
    }
}

impl __split_buffer_c31a {
    #[inline]
    pub unsafe fn __destruct_at_end(this: *mut Self, __new_last: *mut pair_d135) {
        Self::__destruct_at_end_false_type(this, __new_last, rt::zeroed!(false_type));
    }
}

impl __split_buffer_51ae {
    #[inline]
    pub unsafe fn __destruct_at_end(this: *mut Self, __new_last: *mut pair_Slot_Statement_ptr) {
        Self::__destruct_at_end_false_type(this, __new_last, rt::zeroed!(false_type));
    }
}

impl __split_buffer_c3e2 {
    #[inline]
    pub unsafe fn __destruct_at_end(this: *mut Self, __new_last: *mut pair_string_JsonValue) {
        Self::__destruct_at_end_false_type(this, __new_last, rt::zeroed!(false_type));
    }
}

impl __split_buffer_c3fb {
    #[inline]
    pub unsafe fn __destruct_at_end(this: *mut Self, __new_last: *mut pair_string_view_bool) {
        Self::__destruct_at_end_false_type(this, __new_last, rt::zeroed!(false_type));
    }
}

impl __split_buffer_75cb {
    #[inline]
    pub unsafe fn __destruct_at_end(this: *mut Self, __new_last: *mut pair_string_view_i32) {
        Self::__destruct_at_end_false_type(this, __new_last, rt::zeroed!(false_type));
    }
}

impl __split_buffer_8fcc {
    #[inline]
    pub unsafe fn __destruct_at_end(this: *mut Self, __new_last: *mut pair_string_view_Expression_ptr) {
        Self::__destruct_at_end_false_type(this, __new_last, rt::zeroed!(false_type));
    }
}

impl __split_buffer_pair_u32_f64_9e20 {
    #[inline]
    pub unsafe fn __destruct_at_end(this: *mut Self, __new_last: *mut pair_u32_f64) {
        Self::__destruct_at_end_false_type(this, __new_last, rt::zeroed!(false_type));
    }
}

impl __split_buffer_ProgramPtr_bd7f {
    #[inline]
    pub unsafe fn __destruct_at_end(this: *mut Self, __new_last: *mut ProgramPtr) {
        Self::__destruct_at_end_false_type(this, __new_last, rt::zeroed!(false_type));
    }
}

impl __split_buffer_string_ptr_3201 {
    #[inline]
    pub unsafe fn __Cr___destruct_at_end_string_ptr_ptr_6f253(this: *mut Self, __new_last: *mut *mut string) {
        Self::__Cr___destruct_at_end_string_ptr_ptr_false_type_5c465(this, __new_last, rt::zeroed!(false_type));
    }
}

impl __split_buffer_thread_2c8b {
    #[inline]
    pub unsafe fn __destruct_at_end(this: *mut Self, __new_last: *mut thread) {
        Self::__destruct_at_end_false_type(this, __new_last, rt::zeroed!(false_type));
    }
}

impl __split_buffer_7e43 {
    #[inline]
    pub unsafe fn __destruct_at_end(this: *mut Self, __new_last: *mut unique_ptr_Generator) {
        Self::__destruct_at_end_false_type(this, __new_last, rt::zeroed!(false_type));
    }
}

impl __split_buffer_26b7 {
    #[inline]
    pub unsafe fn __destruct_at_end(this: *mut Self, __new_last: *mut unique_ptr_Mutator) {
        Self::__destruct_at_end_false_type(this, __new_last, rt::zeroed!(false_type));
    }
}

impl __split_buffer_65bc {
    #[inline]
    pub unsafe fn __destruct_at_end(this: *mut Self, __new_last: *mut unique_ptr_Reducer) {
        Self::__destruct_at_end_false_type(this, __new_last, rt::zeroed!(false_type));
    }
}

impl __split_buffer_d768 {
    #[inline]
    pub unsafe fn __destruct_at_end(this: *mut Self, __new_last: *mut unique_ptr_Worker) {
        Self::__destruct_at_end_false_type(this, __new_last, rt::zeroed!(false_type));
    }
}

impl __split_buffer_055f {
    #[inline]
    pub unsafe fn __destruct_at_end(this: *mut Self, __new_last: *mut *mut vector_ArgSpec) {
        Self::__destruct_at_end_false_type(this, __new_last, rt::zeroed!(false_type));
    }
}

impl __split_buffer_44aa {
    #[inline]
    pub unsafe fn __destruct_at_end(this: *mut Self, __new_last: *mut vector_Expression_ptr) {
        Self::__destruct_at_end_false_type(this, __new_last, rt::zeroed!(false_type));
    }
}

impl __split_buffer_f90e {
    #[inline]
    pub unsafe fn __destruct_at_end(this: *mut Self, __new_last: *mut *mut vector_Statement_ptr) {
        Self::__destruct_at_end_false_type(this, __new_last, rt::zeroed!(false_type));
    }
}

impl __split_buffer_00c4 {
    #[inline]
    pub unsafe fn __destruct_at_end(this: *mut Self, __new_last: *mut vector_Statement_ptr) {
        Self::__destruct_at_end_false_type(this, __new_last, rt::zeroed!(false_type));
    }
}

impl __split_buffer_vector_usize_3f75 {
    #[inline]
    pub unsafe fn __destruct_at_end(this: *mut Self, __new_last: *mut vector_usize) {
        Self::__destruct_at_end_false_type(this, __new_last, rt::zeroed!(false_type));
    }
}

impl __split_buffer_Binding_ptr_da25 {
    #[inline]
    pub unsafe fn __swap_without_allocator(this: *mut Self, __other: *mut Self) {
        __split_buffer_pointer_layout_7672::__swap_without_allocator(
            this as *mut __split_buffer_pointer_layout_7672,
            &raw mut (*__other).base,
        );
    }
}

impl __split_buffer_Scope_ptr_1b29 {
    #[inline]
    pub unsafe fn __swap_without_allocator(this: *mut Self, __other: *mut Self) {
        __split_buffer_pointer_layout_2e45::__swap_without_allocator(
            this as *mut __split_buffer_pointer_layout_2e45,
            &raw mut (*__other).base,
        );
    }
}

impl __split_buffer_string_ptr_3201 {
    #[inline]
    pub unsafe fn __Cr___swap_without_allocator___split_buffer_string_ptr_3201_ref_bce8d(
        this: *mut Self,
        __other: *mut Self,
    ) {
        __split_buffer_pointer_layout_1e63::__Cr___swap_without_allocator___split_buffer_pointer_layout_1e63_ref_75ea2(
            this as *mut __split_buffer_pointer_layout_1e63,
            &raw mut (*__other).base,
        );
    }
}

impl __split_buffer_055f {
    #[inline]
    pub unsafe fn __swap_without_allocator(this: *mut Self, __other: *mut Self) {
        __split_buffer_pointer_layout_6586::__swap_without_allocator(
            this as *mut __split_buffer_pointer_layout_6586,
            &raw mut (*__other).base,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_JsType_b5a1__ConstructTransaction {
    pub __pos_: *mut JsType,
    pub __end_: *mut JsType,
    pub __parent_: *mut __split_buffer_JsType_b5a1,
}

impl rt::Destroy for __split_buffer_JsType_b5a1__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_JsType_b5a1__ConstructTransaction) {
        __split_buffer_JsType_b5a1__ConstructTransaction::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_Variable_e2cb__ConstructTransaction {
    pub __pos_: *mut Variable,
    pub __end_: *mut Variable,
    pub __parent_: *mut __split_buffer_Variable_e2cb,
}

impl rt::Destroy for __split_buffer_Variable_e2cb__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_Variable_e2cb__ConstructTransaction) {
        __split_buffer_Variable_e2cb__ConstructTransaction::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_WasmType_95fc__ConstructTransaction {
    pub __pos_: *mut WasmType,
    pub __end_: *mut WasmType,
    pub __parent_: *mut __split_buffer_WasmType_95fc,
}

impl rt::Destroy for __split_buffer_WasmType_95fc__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_WasmType_95fc__ConstructTransaction) {
        __split_buffer_WasmType_95fc__ConstructTransaction::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_Binding_ptr_da25__ConstructTransaction {
    pub __pos_: *mut *mut Binding,
    pub __end_: *mut *mut Binding,
    pub __parent_: *mut __split_buffer_Binding_ptr_da25,
}

impl rt::Destroy for __split_buffer_Binding_ptr_da25__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_Binding_ptr_da25__ConstructTransaction) {
        __split_buffer_Binding_ptr_da25__ConstructTransaction::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_Binding_ptr_04d1__ConstructTransaction {
    pub __pos_: *mut *mut Binding,
    pub __end_: *mut *mut Binding,
    pub __parent_: *mut __split_buffer_Binding_ptr_04d1,
}

impl rt::Destroy for __split_buffer_Binding_ptr_04d1__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_Binding_ptr_04d1__ConstructTransaction) {
        __split_buffer_Binding_ptr_04d1__ConstructTransaction::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_Expression_ptr_fe4e__ConstructTransaction {
    pub __pos_: *mut *mut Expression,
    pub __end_: *mut *mut Expression,
    pub __parent_: *mut __split_buffer_Expression_ptr_fe4e,
}

impl rt::Destroy for __split_buffer_Expression_ptr_fe4e__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_Expression_ptr_fe4e__ConstructTransaction) {
        __split_buffer_Expression_ptr_fe4e__ConstructTransaction::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_Node_ptr_19c8__ConstructTransaction {
    pub __pos_: *mut *mut Node,
    pub __end_: *mut *mut Node,
    pub __parent_: *mut __split_buffer_Node_ptr_19c8,
}

impl rt::Destroy for __split_buffer_Node_ptr_19c8__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_Node_ptr_19c8__ConstructTransaction) {
        __split_buffer_Node_ptr_19c8__ConstructTransaction::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_Scope_ptr_1b29__ConstructTransaction {
    pub __pos_: *mut *mut Scope,
    pub __end_: *mut *mut Scope,
    pub __parent_: *mut __split_buffer_Scope_ptr_1b29,
}

impl rt::Destroy for __split_buffer_Scope_ptr_1b29__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_Scope_ptr_1b29__ConstructTransaction) {
        __split_buffer_Scope_ptr_1b29__ConstructTransaction::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_Scope_ptr_f980__ConstructTransaction {
    pub __pos_: *mut *mut Scope,
    pub __end_: *mut *mut Scope,
    pub __parent_: *mut __split_buffer_Scope_ptr_f980,
}

impl rt::Destroy for __split_buffer_Scope_ptr_f980__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_Scope_ptr_f980__ConstructTransaction) {
        __split_buffer_Scope_ptr_f980__ConstructTransaction::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_Statement_ptr_0980__ConstructTransaction {
    pub __pos_: *mut *mut Statement,
    pub __end_: *mut *mut Statement,
    pub __parent_: *mut __split_buffer_Statement_ptr_0980,
}

impl rt::Destroy for __split_buffer_Statement_ptr_0980__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_Statement_ptr_0980__ConstructTransaction) {
        __split_buffer_Statement_ptr_0980__ConstructTransaction::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_SwitchCase_ptr_0ac0__ConstructTransaction {
    pub __pos_: *mut *mut SwitchCase,
    pub __end_: *mut *mut SwitchCase,
    pub __parent_: *mut __split_buffer_SwitchCase_ptr_0ac0,
}

impl rt::Destroy for __split_buffer_SwitchCase_ptr_0ac0__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_SwitchCase_ptr_0ac0__ConstructTransaction) {
        __split_buffer_SwitchCase_ptr_0ac0__ConstructTransaction::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_90fa__ConstructTransaction {
    pub __pos_: *mut *mut VariableDeclarator,
    pub __end_: *mut *mut VariableDeclarator,
    pub __parent_: *mut __split_buffer_90fa,
}

impl rt::Destroy for __split_buffer_90fa__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_90fa__ConstructTransaction) {
        __split_buffer_90fa__ConstructTransaction::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_055f__ConstructTransaction {
    pub __pos_: *mut *mut vector_ArgSpec,
    pub __end_: *mut *mut vector_ArgSpec,
    pub __parent_: *mut __split_buffer_055f,
}

impl rt::Destroy for __split_buffer_055f__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_055f__ConstructTransaction) {
        __split_buffer_055f__ConstructTransaction::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_usize_3b9e__ConstructTransaction {
    pub __pos_: *mut usize,
    pub __end_: *mut usize,
    pub __parent_: *mut __split_buffer_usize_3b9e,
}

impl rt::Destroy for __split_buffer_usize_3b9e__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_usize_3b9e__ConstructTransaction) {
        __split_buffer_usize_3b9e__ConstructTransaction::dtor(this)
    }
}

impl __split_buffer_JsType_b5a1__ConstructTransaction {
    #[inline]
    pub unsafe fn new(__parent: *mut __split_buffer_JsType_b5a1, __p: *mut JsType, __n: usize) -> Self {
        Self { __pos_: __p, __end_: __p.add(__n), __parent_: __parent }
    }
}

impl __split_buffer_Variable_e2cb__ConstructTransaction {
    #[inline]
    pub unsafe fn new(__parent: *mut __split_buffer_Variable_e2cb, __p: *mut Variable, __n: usize) -> Self {
        Self { __pos_: __p, __end_: __p.add(__n), __parent_: __parent }
    }
}

impl __split_buffer_WasmType_95fc__ConstructTransaction {
    #[inline]
    pub unsafe fn new(__parent: *mut __split_buffer_WasmType_95fc, __p: *mut WasmType, __n: usize) -> Self {
        Self { __pos_: __p, __end_: __p.add(__n), __parent_: __parent }
    }
}

impl __split_buffer_Binding_ptr_da25__ConstructTransaction {
    #[inline]
    pub unsafe fn new(__parent: *mut __split_buffer_Binding_ptr_da25, __p: *mut *mut Binding, __n: usize) -> Self {
        Self { __pos_: __p, __end_: __p.add(__n), __parent_: __parent }
    }
}

impl __split_buffer_Binding_ptr_04d1__ConstructTransaction {
    #[inline]
    pub unsafe fn new(__parent: *mut __split_buffer_Binding_ptr_04d1, __p: *mut *mut Binding, __n: usize) -> Self {
        Self { __pos_: __p, __end_: __p.add(__n), __parent_: __parent }
    }
}

impl __split_buffer_Expression_ptr_fe4e__ConstructTransaction {
    #[inline]
    pub unsafe fn new(
        __parent: *mut __split_buffer_Expression_ptr_fe4e,
        __p: *mut *mut Expression,
        __n: usize,
    ) -> Self {
        Self { __pos_: __p, __end_: __p.add(__n), __parent_: __parent }
    }
}

impl __split_buffer_Node_ptr_19c8__ConstructTransaction {
    #[inline]
    pub unsafe fn new(__parent: *mut __split_buffer_Node_ptr_19c8, __p: *mut *mut Node, __n: usize) -> Self {
        Self { __pos_: __p, __end_: __p.add(__n), __parent_: __parent }
    }
}

impl __split_buffer_Scope_ptr_1b29__ConstructTransaction {
    #[inline]
    pub unsafe fn new(__parent: *mut __split_buffer_Scope_ptr_1b29, __p: *mut *mut Scope, __n: usize) -> Self {
        Self { __pos_: __p, __end_: __p.add(__n), __parent_: __parent }
    }
}

impl __split_buffer_Scope_ptr_f980__ConstructTransaction {
    #[inline]
    pub unsafe fn new(__parent: *mut __split_buffer_Scope_ptr_f980, __p: *mut *mut Scope, __n: usize) -> Self {
        Self { __pos_: __p, __end_: __p.add(__n), __parent_: __parent }
    }
}

impl __split_buffer_Statement_ptr_0980__ConstructTransaction {
    #[inline]
    pub unsafe fn new(__parent: *mut __split_buffer_Statement_ptr_0980, __p: *mut *mut Statement, __n: usize) -> Self {
        Self { __pos_: __p, __end_: __p.add(__n), __parent_: __parent }
    }
}

impl __split_buffer_SwitchCase_ptr_0ac0__ConstructTransaction {
    #[inline]
    pub unsafe fn new(
        __parent: *mut __split_buffer_SwitchCase_ptr_0ac0,
        __p: *mut *mut SwitchCase,
        __n: usize,
    ) -> Self {
        Self { __pos_: __p, __end_: __p.add(__n), __parent_: __parent }
    }
}

impl __split_buffer_90fa__ConstructTransaction {
    #[inline]
    pub unsafe fn new(__parent: *mut __split_buffer_90fa, __p: *mut *mut VariableDeclarator, __n: usize) -> Self {
        Self { __pos_: __p, __end_: __p.add(__n), __parent_: __parent }
    }
}

impl __split_buffer_string_ptr_3201__ConstructTransaction {
    #[inline]
    pub unsafe fn __Cr_new___split_buffer_string_ptr_3201_ptr_string_ptr_p_0d0f6(
        __parent: *mut __split_buffer_string_ptr_3201,
        __p: *mut *mut string,
        __n: usize,
    ) -> Self {
        Self { __pos_: __p, __end_: __p.add(__n), __parent_: __parent }
    }
}

impl __split_buffer_055f__ConstructTransaction {
    #[inline]
    pub unsafe fn new(__parent: *mut __split_buffer_055f, __p: *mut *mut vector_ArgSpec, __n: usize) -> Self {
        Self { __pos_: __p, __end_: __p.add(__n), __parent_: __parent }
    }
}

impl __split_buffer_usize_3b9e__ConstructTransaction {
    #[inline]
    pub unsafe fn new(__parent: *mut __split_buffer_usize_3b9e, __p: *mut usize, __n: usize) -> Self {
        Self { __pos_: __p, __end_: __p.add(__n), __parent_: __parent }
    }
}

impl __split_buffer_JsType_b5a1__ConstructTransaction {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __split_buffer_size_layout_344a::__set_sentinel(
            (*this).__parent_ as *mut __split_buffer_size_layout_344a,
            (*this).__pos_,
        );
    }
}

impl __split_buffer_Variable_e2cb__ConstructTransaction {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __split_buffer_size_layout_87be::__set_sentinel(
            (*this).__parent_ as *mut __split_buffer_size_layout_87be,
            (*this).__pos_,
        );
    }
}

impl __split_buffer_WasmType_95fc__ConstructTransaction {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __split_buffer_size_layout_ae06::__set_sentinel(
            (*this).__parent_ as *mut __split_buffer_size_layout_ae06,
            (*this).__pos_,
        );
    }
}

impl __split_buffer_Binding_ptr_da25__ConstructTransaction {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __split_buffer_pointer_layout_7672::__set_sentinel(
            (*this).__parent_ as *mut __split_buffer_pointer_layout_7672,
            (*this).__pos_,
        );
    }
}

impl __split_buffer_Binding_ptr_04d1__ConstructTransaction {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __split_buffer_size_layout_ad73::__set_sentinel(
            (*this).__parent_ as *mut __split_buffer_size_layout_ad73,
            (*this).__pos_,
        );
    }
}

impl __split_buffer_Expression_ptr_fe4e__ConstructTransaction {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __split_buffer_size_layout_5f25::__set_sentinel(
            (*this).__parent_ as *mut __split_buffer_size_layout_5f25,
            (*this).__pos_,
        );
    }
}

impl __split_buffer_Node_ptr_19c8__ConstructTransaction {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __split_buffer_size_layout_bb28::__set_sentinel(
            (*this).__parent_ as *mut __split_buffer_size_layout_bb28,
            (*this).__pos_,
        );
    }
}

impl __split_buffer_Scope_ptr_1b29__ConstructTransaction {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __split_buffer_pointer_layout_2e45::__set_sentinel(
            (*this).__parent_ as *mut __split_buffer_pointer_layout_2e45,
            (*this).__pos_,
        );
    }
}

impl __split_buffer_Scope_ptr_f980__ConstructTransaction {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __split_buffer_size_layout_4457::__set_sentinel(
            (*this).__parent_ as *mut __split_buffer_size_layout_4457,
            (*this).__pos_,
        );
    }
}

impl __split_buffer_Statement_ptr_0980__ConstructTransaction {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __split_buffer_size_layout_7e84::__set_sentinel(
            (*this).__parent_ as *mut __split_buffer_size_layout_7e84,
            (*this).__pos_,
        );
    }
}

impl __split_buffer_SwitchCase_ptr_0ac0__ConstructTransaction {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __split_buffer_size_layout_cb09::__set_sentinel(
            (*this).__parent_ as *mut __split_buffer_size_layout_cb09,
            (*this).__pos_,
        );
    }
}

impl __split_buffer_90fa__ConstructTransaction {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __split_buffer_size_layout_cfdf::__set_sentinel(
            (*this).__parent_ as *mut __split_buffer_size_layout_cfdf,
            (*this).__pos_,
        );
    }
}

impl __split_buffer_055f__ConstructTransaction {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __split_buffer_pointer_layout_6586::__set_sentinel(
            (*this).__parent_ as *mut __split_buffer_pointer_layout_6586,
            (*this).__pos_,
        );
    }
}

impl __split_buffer_usize_3b9e__ConstructTransaction {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __split_buffer_size_layout_9e88::__Cr___set_sentinel_usize_ptr_9525f(
            (*this).__parent_ as *mut __split_buffer_size_layout_9e88,
            (*this).__pos_,
        );
    }
}

impl __split_buffer_Statement_ptr_0980 {
    //  Default constructs __n objects starting at `end()`
    //  throws if construction throws
    //  Precondition:  __n > 0
    //  Precondition:  size() + __n <= capacity()
    //  Postcondition:  size() == size() + __n
    #[inline]
    pub unsafe fn __construct_at_end(this: *mut Self, __n: usize) {
        let mut tx = __split_buffer_Statement_ptr_0980__ConstructTransaction::new(
            this,
            __split_buffer_size_layout_7e84::end(this as *mut __split_buffer_size_layout_7e84),
            __n,
        );
        let ___tx = rt::guard(&raw mut tx);
        while tx.__pos_ != tx.__end_ {
            allocator_traits_allocator_Statement_ptr::construct_Statement_ptr_0(
                *__split_buffer_size_layout_7e84::__get_allocator(this as *mut __split_buffer_size_layout_7e84),
                __to_address_Statement_ptr(tx.__pos_),
            );
            tx.__pos_ = tx.__pos_.add(1);
        }
    }
}

impl __split_buffer_Binding_ptr_04d1 {
    //  Copy constructs __n objects starting at `end()` from __x
    //  throws if construction throws
    //  Precondition:  __n > 0
    //  Precondition:  size() + __n <= capacity()
    //  Postcondition:  size() == old size() + __n
    //  Postcondition:  [i] == __x for all i in [size() - __n, __n)
    #[inline]
    pub unsafe fn __construct_at_end(this: *mut Self, __n: usize, __x: *const *mut Binding) {
        let mut tx = __split_buffer_Binding_ptr_04d1__ConstructTransaction::new(
            this,
            __split_buffer_size_layout_ad73::end(this as *mut __split_buffer_size_layout_ad73),
            __n,
        );
        let ___tx = rt::guard(&raw mut tx);
        while tx.__pos_ != tx.__end_ {
            allocator_traits_allocator_Binding_ptr::__Cr_construct_Binding_ptr_Binding_ptr_ref_0_allocator_Binding_ptr_ref_Binding_ptr_ptr_Bindi_e3398(*__split_buffer_size_layout_ad73::__get_allocator(this as *mut __split_buffer_size_layout_ad73), __to_address_Binding_ptr(tx.__pos_), *__x);
            tx.__pos_ = tx.__pos_.add(1);
        }
    }
}

impl __split_buffer_Node_ptr_19c8 {
    #[inline]
    pub unsafe fn __construct_at_end(this: *mut Self, __n: usize, __x: *const *mut Node) {
        let mut tx = __split_buffer_Node_ptr_19c8__ConstructTransaction::new(
            this,
            __split_buffer_size_layout_bb28::end(this as *mut __split_buffer_size_layout_bb28),
            __n,
        );
        let ___tx = rt::guard(&raw mut tx);
        while tx.__pos_ != tx.__end_ {
            allocator_traits_allocator_Node_ptr::__Cr_construct_Node_ptr_Node_ptr_ref_0_allocator_Node_ptr_ref_Node_ptr_ptr_Node_ptr_re_15d3f(*__split_buffer_size_layout_bb28::__get_allocator(this as *mut __split_buffer_size_layout_bb28), __to_address_Node_ptr(tx.__pos_), *__x);
            tx.__pos_ = tx.__pos_.add(1);
        }
    }
}

impl __split_buffer_Scope_ptr_f980 {
    #[inline]
    pub unsafe fn __construct_at_end(this: *mut Self, __n: usize, __x: *const *mut Scope) {
        let mut tx = __split_buffer_Scope_ptr_f980__ConstructTransaction::new(
            this,
            __split_buffer_size_layout_4457::end(this as *mut __split_buffer_size_layout_4457),
            __n,
        );
        let ___tx = rt::guard(&raw mut tx);
        while tx.__pos_ != tx.__end_ {
            allocator_traits_allocator_Scope_ptr::__Cr_construct_Scope_ptr_Scope_ptr_ref_0_allocator_Scope_ptr_ref_Scope_ptr_ptr_Scope_ptr_3733d(*__split_buffer_size_layout_4457::__get_allocator(this as *mut __split_buffer_size_layout_4457), __to_address_Scope_ptr(tx.__pos_), *__x);
            tx.__pos_ = tx.__pos_.add(1);
        }
    }
}

impl __split_buffer_u16_4e0e {
    #[inline]
    pub unsafe fn __construct_at_end_u16_ref(this: *mut Self, __n: usize, __x: *const u16) {
        let mut tx = __split_buffer_u16_4e0e__ConstructTransaction::new(
            this,
            __split_buffer_size_layout_f5d6::end(this as *mut __split_buffer_size_layout_f5d6),
            __n,
        );
        let ___tx = rt::guard(&raw mut tx);
        while tx.__pos_ != tx.__end_ {
            __Cr_allocator_traits_allocator_u16_78224::construct_u16_u16_ref_0(
                *__split_buffer_size_layout_f5d6::__get_allocator(this as *mut __split_buffer_size_layout_f5d6),
                __Cr___to_address_u16_u16_ptr_141_82f08(tx.__pos_),
                *__x,
            );
            tx.__pos_ = tx.__pos_.add(1);
        }
    }
}

impl __split_buffer_Variable_e2cb {
    #[inline]
    pub unsafe fn __construct_at_end_move_iterator_Variable_ptr_0(
        this: *mut Self,
        __first: move_iterator_Variable_ptr,
        __last: move_iterator_Variable_ptr,
    ) {
        Self::__construct_at_end_with_size_move_iterator_Variable_ptr(
            this,
            __first,
            distance_move_iterator_Variable_ptr(__first, __last) as usize,
        );
    }
}

impl __split_buffer_Binding_ptr_da25 {
    #[inline]
    pub unsafe fn __construct_at_end_move_iterator_Binding_ptr_ptr_0(
        this: *mut Self,
        __first: move_iterator_Binding_ptr_ptr,
        __last: move_iterator_Binding_ptr_ptr,
    ) {
        Self::__construct_at_end_with_size_move_iterator_Binding_ptr_ptr(
            this,
            __first,
            distance_move_iterator_Binding_ptr_ptr(__first, __last) as usize,
        );
    }
}

impl __split_buffer_Expression_ptr_fe4e {
    #[inline]
    pub unsafe fn __construct_at_end_955e(
        this: *mut Self,
        __first: move_iterator_Expression_ptr_ptr,
        __last: move_iterator_Expression_ptr_ptr,
    ) {
        Self::__construct_at_end_with_size_move_iterator_Expression_ptr_ptr(
            this,
            __first,
            distance_move_iterator_Expression_ptr_ptr(__first, __last) as usize,
        );
    }
}

impl __split_buffer_Node_ptr_19c8 {
    #[inline]
    pub unsafe fn __construct_at_end_move_iterator_Node_ptr_ptr_0(
        this: *mut Self,
        __first: move_iterator_Node_ptr_ptr,
        __last: move_iterator_Node_ptr_ptr,
    ) {
        Self::__construct_at_end_with_size_move_iterator_Node_ptr_ptr(
            this,
            __first,
            distance_move_iterator_Node_ptr_ptr(__first, __last) as usize,
        );
    }
}

impl __split_buffer_Scope_ptr_1b29 {
    #[inline]
    pub unsafe fn __construct_at_end_move_iterator_Scope_ptr_ptr_0(
        this: *mut Self,
        __first: move_iterator_Scope_ptr_ptr,
        __last: move_iterator_Scope_ptr_ptr,
    ) {
        Self::__construct_at_end_with_size_move_iterator_Scope_ptr_ptr(
            this,
            __first,
            distance_move_iterator_Scope_ptr_ptr(__first, __last) as usize,
        );
    }
}

impl __split_buffer_Statement_ptr_0980 {
    #[inline]
    pub unsafe fn __construct_at_end_470d(
        this: *mut Self,
        __first: move_iterator_Statement_ptr_ptr,
        __last: move_iterator_Statement_ptr_ptr,
    ) {
        Self::__construct_at_end_with_size_move_iterator_Statement_ptr_ptr(
            this,
            __first,
            distance_move_iterator_Statement_ptr_ptr(__first, __last) as usize,
        );
    }
}

impl __split_buffer_SwitchCase_ptr_0ac0 {
    #[inline]
    pub unsafe fn __construct_at_end_3efe(
        this: *mut Self,
        __first: move_iterator_SwitchCase_ptr_ptr,
        __last: move_iterator_SwitchCase_ptr_ptr,
    ) {
        Self::__construct_at_end_with_size_move_iterator_SwitchCase_ptr_ptr(
            this,
            __first,
            distance_move_iterator_SwitchCase_ptr_ptr(__first, __last) as usize,
        );
    }
}

impl __split_buffer_string_ptr_3201 {
    #[inline]
    pub unsafe fn __Cr___construct_at_end_move_iterator_string_ptr_ptr_0_move_iterator_string_ptr_ptr_move_iterator_stri_b27ff(
        this: *mut Self,
        __first: move_iterator_string_ptr_ptr,
        __last: move_iterator_string_ptr_ptr,
    ) {
        Self::__Cr___construct_at_end_with_size_move_iterator_string_ptr_ptr_move_iterator_string_ptr_ptr_usize_796_243b1(this, __first, distance_move_iterator_string_ptr_ptr(__first, __last) as usize);
    }
}

impl __split_buffer_055f {
    #[inline]
    pub unsafe fn __construct_at_end_eb6e(
        this: *mut Self,
        __first: move_iterator_vector_ArgSpec_ptr_ptr,
        __last: move_iterator_vector_ArgSpec_ptr_ptr,
    ) {
        Self::__construct_at_end_with_size_79d4(this, __first, distance_9c2b(__first, __last) as usize);
    }
}

impl __split_buffer_usize_3b9e {
    #[inline]
    pub unsafe fn __construct_at_end_move_iterator_usize_ptr_0(
        this: *mut Self,
        __first: move_iterator_usize_ptr,
        __last: move_iterator_usize_ptr,
    ) {
        Self::__construct_at_end_with_size_move_iterator_usize_ptr(
            this,
            __first,
            distance_move_iterator_usize_ptr(__first, __last) as usize,
        );
    }
}

impl __split_buffer_JsType_b5a1 {
    #[inline]
    pub unsafe fn __construct_at_end_with_size___wrap_iter_JsType_ptr(
        this: *mut Self,
        mut __first: __wrap_iter_JsType_ptr,
        __n: usize,
    ) {
        let mut tx = __split_buffer_JsType_b5a1__ConstructTransaction::new(
            this,
            __split_buffer_size_layout_344a::end(this as *mut __split_buffer_size_layout_344a),
            __n,
        );
        let ___tx = rt::guard(&raw mut tx);
        while tx.__pos_ != tx.__end_ {
            allocator_traits_allocator_JsType::__Cr_construct_JsType_JsType_ref_0_allocator_JsType_ref_JsType_ptr_JsType_ref_361_d2419(*__split_buffer_size_layout_344a::__get_allocator(this as *mut __split_buffer_size_layout_344a), __to_address_JsType(tx.__pos_), *__first.op_deref());
            tx.__pos_ = tx.__pos_.add(1);
            __wrap_iter_JsType_ptr::op_inc(&raw mut __first);
        }
    }
}

impl __split_buffer_Variable_e2cb {
    #[inline]
    pub unsafe fn __construct_at_end_with_size_move_iterator_Variable_ptr(
        this: *mut Self,
        mut __first: move_iterator_Variable_ptr,
        __n: usize,
    ) {
        let mut tx = __split_buffer_Variable_e2cb__ConstructTransaction::new(
            this,
            __split_buffer_size_layout_87be::end(this as *mut __split_buffer_size_layout_87be),
            __n,
        );
        let ___tx = rt::guard(&raw mut tx);
        while tx.__pos_ != tx.__end_ {
            allocator_traits_allocator_Variable::construct_Variable_Variable_0(
                *__split_buffer_size_layout_87be::__get_allocator(this as *mut __split_buffer_size_layout_87be),
                __to_address_Variable(tx.__pos_),
                move_iterator_Variable_ptr::op_deref(&raw const __first),
            );
            tx.__pos_ = tx.__pos_.add(1);
            move_iterator_Variable_ptr::op_inc(&raw mut __first);
        }
    }
}

impl __split_buffer_WasmType_95fc {
    #[inline]
    pub unsafe fn __construct_at_end_with_size___wrap_iter_WasmType_ptr(
        this: *mut Self,
        mut __first: __wrap_iter_WasmType_ptr,
        __n: usize,
    ) {
        let mut tx = __split_buffer_WasmType_95fc__ConstructTransaction::new(
            this,
            __split_buffer_size_layout_ae06::end(this as *mut __split_buffer_size_layout_ae06),
            __n,
        );
        let ___tx = rt::guard(&raw mut tx);
        while tx.__pos_ != tx.__end_ {
            allocator_traits_allocator_WasmType::__Cr_construct_WasmType_WasmType_ref_0_allocator_WasmType_ref_WasmType_ptr_WasmType_re_04731(*__split_buffer_size_layout_ae06::__get_allocator(this as *mut __split_buffer_size_layout_ae06), __to_address_WasmType(tx.__pos_), *__first.op_deref());
            tx.__pos_ = tx.__pos_.add(1);
            __wrap_iter_WasmType_ptr::op_inc(&raw mut __first);
        }
    }
}

impl __split_buffer_Binding_ptr_da25 {
    #[inline]
    pub unsafe fn __construct_at_end_with_size_move_iterator_Binding_ptr_ptr(
        this: *mut Self,
        mut __first: move_iterator_Binding_ptr_ptr,
        __n: usize,
    ) {
        let mut tx = __split_buffer_Binding_ptr_da25__ConstructTransaction::new(
            this,
            __split_buffer_pointer_layout_7672::end(this as *mut __split_buffer_pointer_layout_7672),
            __n,
        );
        let ___tx = rt::guard(&raw mut tx);
        while tx.__pos_ != tx.__end_ {
            allocator_traits_allocator_Binding_ptr::construct_Binding_ptr_Binding_ptr_0(
                *__split_buffer_pointer_layout_7672::__get_allocator(this as *mut __split_buffer_pointer_layout_7672),
                __to_address_Binding_ptr(tx.__pos_),
                *move_iterator_Binding_ptr_ptr::op_deref(&raw const __first),
            );
            tx.__pos_ = tx.__pos_.add(1);
            move_iterator_Binding_ptr_ptr::op_inc(&raw mut __first);
        }
    }
}

impl __split_buffer_Expression_ptr_fe4e {
    #[inline]
    pub unsafe fn __construct_at_end_with_size___wrap_iter_Expression_ptr_ptr(
        this: *mut Self,
        mut __first: __wrap_iter_Expression_ptr_ptr,
        __n: usize,
    ) {
        let mut tx = __split_buffer_Expression_ptr_fe4e__ConstructTransaction::new(
            this,
            __split_buffer_size_layout_5f25::end(this as *mut __split_buffer_size_layout_5f25),
            __n,
        );
        let ___tx = rt::guard(&raw mut tx);
        while tx.__pos_ != tx.__end_ {
            allocator_traits_allocator_Expression_ptr::construct_Expression_ptr_a39e(
                *__split_buffer_size_layout_5f25::__get_allocator(this as *mut __split_buffer_size_layout_5f25),
                __to_address_Expression_ptr(tx.__pos_),
                *__first.op_deref(),
            );
            tx.__pos_ = tx.__pos_.add(1);
            __wrap_iter_Expression_ptr_ptr::op_inc(&raw mut __first);
        }
    }

    #[inline]
    pub unsafe fn __construct_at_end_with_size_move_iterator_Expression_ptr_ptr(
        this: *mut Self,
        mut __first: move_iterator_Expression_ptr_ptr,
        __n: usize,
    ) {
        let mut tx = __split_buffer_Expression_ptr_fe4e__ConstructTransaction::new(
            this,
            __split_buffer_size_layout_5f25::end(this as *mut __split_buffer_size_layout_5f25),
            __n,
        );
        let ___tx = rt::guard(&raw mut tx);
        while tx.__pos_ != tx.__end_ {
            allocator_traits_allocator_Expression_ptr::construct_Expression_ptr_Expression_ptr_0(
                *__split_buffer_size_layout_5f25::__get_allocator(this as *mut __split_buffer_size_layout_5f25),
                __to_address_Expression_ptr(tx.__pos_),
                *move_iterator_Expression_ptr_ptr::op_deref(&raw const __first),
            );
            tx.__pos_ = tx.__pos_.add(1);
            move_iterator_Expression_ptr_ptr::op_inc(&raw mut __first);
        }
    }
}

impl __split_buffer_Node_ptr_19c8 {
    #[inline]
    pub unsafe fn __construct_at_end_with_size___wrap_iter_Node_ptr_ptr(
        this: *mut Self,
        mut __first: __wrap_iter_Node_ptr_ptr,
        __n: usize,
    ) {
        let mut tx = __split_buffer_Node_ptr_19c8__ConstructTransaction::new(
            this,
            __split_buffer_size_layout_bb28::end(this as *mut __split_buffer_size_layout_bb28),
            __n,
        );
        let ___tx = rt::guard(&raw mut tx);
        while tx.__pos_ != tx.__end_ {
            allocator_traits_allocator_Node_ptr::__Cr_construct_Node_ptr_Node_ptr_ref_0_allocator_Node_ptr_ref_Node_ptr_ptr_Node_ptr_re_3cf13(*__split_buffer_size_layout_bb28::__get_allocator(this as *mut __split_buffer_size_layout_bb28), __to_address_Node_ptr(tx.__pos_), *__first.op_deref());
            tx.__pos_ = tx.__pos_.add(1);
            __wrap_iter_Node_ptr_ptr::op_inc(&raw mut __first);
        }
    }

    #[inline]
    pub unsafe fn __construct_at_end_with_size_move_iterator_Node_ptr_ptr(
        this: *mut Self,
        mut __first: move_iterator_Node_ptr_ptr,
        __n: usize,
    ) {
        let mut tx = __split_buffer_Node_ptr_19c8__ConstructTransaction::new(
            this,
            __split_buffer_size_layout_bb28::end(this as *mut __split_buffer_size_layout_bb28),
            __n,
        );
        let ___tx = rt::guard(&raw mut tx);
        while tx.__pos_ != tx.__end_ {
            allocator_traits_allocator_Node_ptr::construct_Node_ptr_Node_ptr_0(
                *__split_buffer_size_layout_bb28::__get_allocator(this as *mut __split_buffer_size_layout_bb28),
                __to_address_Node_ptr(tx.__pos_),
                *move_iterator_Node_ptr_ptr::op_deref(&raw const __first),
            );
            tx.__pos_ = tx.__pos_.add(1);
            move_iterator_Node_ptr_ptr::op_inc(&raw mut __first);
        }
    }
}

impl __split_buffer_Scope_ptr_1b29 {
    #[inline]
    pub unsafe fn __construct_at_end_with_size_move_iterator_Scope_ptr_ptr(
        this: *mut Self,
        mut __first: move_iterator_Scope_ptr_ptr,
        __n: usize,
    ) {
        let mut tx = __split_buffer_Scope_ptr_1b29__ConstructTransaction::new(
            this,
            __split_buffer_pointer_layout_2e45::end(this as *mut __split_buffer_pointer_layout_2e45),
            __n,
        );
        let ___tx = rt::guard(&raw mut tx);
        while tx.__pos_ != tx.__end_ {
            allocator_traits_allocator_Scope_ptr::construct_Scope_ptr_Scope_ptr_0(
                *__split_buffer_pointer_layout_2e45::__get_allocator(this as *mut __split_buffer_pointer_layout_2e45),
                __to_address_Scope_ptr(tx.__pos_),
                *move_iterator_Scope_ptr_ptr::op_deref(&raw const __first),
            );
            tx.__pos_ = tx.__pos_.add(1);
            move_iterator_Scope_ptr_ptr::op_inc(&raw mut __first);
        }
    }
}

impl __split_buffer_Statement_ptr_0980 {
    #[inline]
    pub unsafe fn __construct_at_end_with_size___wrap_iter_Statement_ptr_ptr(
        this: *mut Self,
        mut __first: __wrap_iter_Statement_ptr_ptr,
        __n: usize,
    ) {
        let mut tx = __split_buffer_Statement_ptr_0980__ConstructTransaction::new(
            this,
            __split_buffer_size_layout_7e84::end(this as *mut __split_buffer_size_layout_7e84),
            __n,
        );
        let ___tx = rt::guard(&raw mut tx);
        while tx.__pos_ != tx.__end_ {
            allocator_traits_allocator_Statement_ptr::construct_Statement_ptr_8845(
                *__split_buffer_size_layout_7e84::__get_allocator(this as *mut __split_buffer_size_layout_7e84),
                __to_address_Statement_ptr(tx.__pos_),
                *__first.op_deref(),
            );
            tx.__pos_ = tx.__pos_.add(1);
            __wrap_iter_Statement_ptr_ptr::op_inc(&raw mut __first);
        }
    }

    #[inline]
    pub unsafe fn __construct_at_end_with_size_bd41(
        this: *mut Self,
        mut __first: __wrap_iter_const_Statement_ptr_ptr,
        __n: usize,
    ) {
        let mut tx = __split_buffer_Statement_ptr_0980__ConstructTransaction::new(
            this,
            __split_buffer_size_layout_7e84::end(this as *mut __split_buffer_size_layout_7e84),
            __n,
        );
        let ___tx = rt::guard(&raw mut tx);
        while tx.__pos_ != tx.__end_ {
            allocator_traits_allocator_Statement_ptr::construct_Statement_ptr_abc2(
                *__split_buffer_size_layout_7e84::__get_allocator(this as *mut __split_buffer_size_layout_7e84),
                __to_address_Statement_ptr(tx.__pos_),
                *__first.op_deref(),
            );
            tx.__pos_ = tx.__pos_.add(1);
            __wrap_iter_const_Statement_ptr_ptr::op_inc(&raw mut __first);
        }
    }

    #[inline]
    pub unsafe fn __construct_at_end_with_size_move_iterator_Statement_ptr_ptr(
        this: *mut Self,
        mut __first: move_iterator_Statement_ptr_ptr,
        __n: usize,
    ) {
        let mut tx = __split_buffer_Statement_ptr_0980__ConstructTransaction::new(
            this,
            __split_buffer_size_layout_7e84::end(this as *mut __split_buffer_size_layout_7e84),
            __n,
        );
        let ___tx = rt::guard(&raw mut tx);
        while tx.__pos_ != tx.__end_ {
            allocator_traits_allocator_Statement_ptr::construct_Statement_ptr_Statement_ptr_0(
                *__split_buffer_size_layout_7e84::__get_allocator(this as *mut __split_buffer_size_layout_7e84),
                __to_address_Statement_ptr(tx.__pos_),
                *move_iterator_Statement_ptr_ptr::op_deref(&raw const __first),
            );
            tx.__pos_ = tx.__pos_.add(1);
            move_iterator_Statement_ptr_ptr::op_inc(&raw mut __first);
        }
    }
}

impl __split_buffer_SwitchCase_ptr_0ac0 {
    #[inline]
    pub unsafe fn __construct_at_end_with_size___wrap_iter_SwitchCase_ptr_ptr(
        this: *mut Self,
        mut __first: __wrap_iter_SwitchCase_ptr_ptr,
        __n: usize,
    ) {
        let mut tx = __split_buffer_SwitchCase_ptr_0ac0__ConstructTransaction::new(
            this,
            __split_buffer_size_layout_cb09::end(this as *mut __split_buffer_size_layout_cb09),
            __n,
        );
        let ___tx = rt::guard(&raw mut tx);
        while tx.__pos_ != tx.__end_ {
            allocator_traits_allocator_SwitchCase_ptr::construct_SwitchCase_ptr_235e(
                *__split_buffer_size_layout_cb09::__get_allocator(this as *mut __split_buffer_size_layout_cb09),
                __to_address_SwitchCase_ptr(tx.__pos_),
                *__first.op_deref(),
            );
            tx.__pos_ = tx.__pos_.add(1);
            __wrap_iter_SwitchCase_ptr_ptr::op_inc(&raw mut __first);
        }
    }

    #[inline]
    pub unsafe fn __construct_at_end_with_size_move_iterator_SwitchCase_ptr_ptr(
        this: *mut Self,
        mut __first: move_iterator_SwitchCase_ptr_ptr,
        __n: usize,
    ) {
        let mut tx = __split_buffer_SwitchCase_ptr_0ac0__ConstructTransaction::new(
            this,
            __split_buffer_size_layout_cb09::end(this as *mut __split_buffer_size_layout_cb09),
            __n,
        );
        let ___tx = rt::guard(&raw mut tx);
        while tx.__pos_ != tx.__end_ {
            allocator_traits_allocator_SwitchCase_ptr::construct_SwitchCase_ptr_SwitchCase_ptr_0(
                *__split_buffer_size_layout_cb09::__get_allocator(this as *mut __split_buffer_size_layout_cb09),
                __to_address_SwitchCase_ptr(tx.__pos_),
                *move_iterator_SwitchCase_ptr_ptr::op_deref(&raw const __first),
            );
            tx.__pos_ = tx.__pos_.add(1);
            move_iterator_SwitchCase_ptr_ptr::op_inc(&raw mut __first);
        }
    }
}

impl __split_buffer_90fa {
    #[inline]
    pub unsafe fn __construct_at_end_with_size_39c0(
        this: *mut Self,
        mut __first: __wrap_iter_VariableDeclarator_ptr_ptr,
        __n: usize,
    ) {
        let mut tx = __split_buffer_90fa__ConstructTransaction::new(
            this,
            __split_buffer_size_layout_cfdf::end(this as *mut __split_buffer_size_layout_cfdf),
            __n,
        );
        let ___tx = rt::guard(&raw mut tx);
        while tx.__pos_ != tx.__end_ {
            allocator_traits_allocator_VariableDeclarator_ptr::construct_c217(
                *__split_buffer_size_layout_cfdf::__get_allocator(this as *mut __split_buffer_size_layout_cfdf),
                __to_address_VariableDeclarator_ptr(tx.__pos_),
                *__first.op_deref(),
            );
            tx.__pos_ = tx.__pos_.add(1);
            __wrap_iter_VariableDeclarator_ptr_ptr::op_inc(&raw mut __first);
        }
    }
}

impl __split_buffer_string_ptr_3201 {
    #[inline]
    pub unsafe fn __Cr___construct_at_end_with_size_move_iterator_string_ptr_ptr_move_iterator_string_ptr_ptr_usize_796_243b1(
        this: *mut Self,
        mut __first: move_iterator_string_ptr_ptr,
        __n: usize,
    ) {
        let mut tx = __split_buffer_string_ptr_3201__ConstructTransaction::__Cr_new___split_buffer_string_ptr_3201_ptr_string_ptr_p_0d0f6(this, __split_buffer_pointer_layout_1e63::__Cr_end_b888b(this as *mut __split_buffer_pointer_layout_1e63), __n);
        let ___tx = rt::guard(&raw mut tx);
        while tx.__pos_ != tx.__end_ {
            allocator_traits_allocator_string_ptr::__Cr_construct_string_ptr_string_ptr_0_allocator_string_ptr_ref_string_ptr_ptr_string__f0c32(*__split_buffer_pointer_layout_1e63::__Cr___get_allocator_0a5ac(this as *mut __split_buffer_pointer_layout_1e63), __to_address_string_ptr(tx.__pos_), *move_iterator_string_ptr_ptr::__Cr_op_deref_const_5c573(&raw const __first));
            tx.__pos_ = tx.__pos_.add(1);
            move_iterator_string_ptr_ptr::__Cr_op_inc_ee0c2(&raw mut __first);
        }
    }
}

impl __split_buffer_string_a8b6 {
    #[inline]
    pub unsafe fn __construct_at_end_with_size___wrap_iter_const_string_ptr(
        this: *mut Self,
        mut __first: __wrap_iter_const_string_ptr,
        __n: usize,
    ) {
        let mut tx = __split_buffer_string_a8b6__ConstructTransaction::__Cr_new___split_buffer_string_a8b6_ptr_string_ptr_usize_d106b(this, __split_buffer_size_layout_fe78::__Cr_end_73f61(this as *mut __split_buffer_size_layout_fe78), __n);
        let ___tx = rt::guard(&raw mut tx);
        while tx.__pos_ != tx.__end_ {
            allocator_traits_allocator_string::__Cr_construct_string_string_ref_0_allocator_string_ref_string_ptr_string_ref_361_14228(*__split_buffer_size_layout_fe78::__Cr___get_allocator_350d1(this as *mut __split_buffer_size_layout_fe78), __to_address_string(tx.__pos_), __first.__Cr_op_deref_const_9c544());
            tx.__pos_ = tx.__pos_.add(1);
            __wrap_iter_const_string_ptr::op_inc(&raw mut __first);
        }
    }

    #[inline]
    pub unsafe fn __construct_at_end_with_size___wrap_iter_string_ptr(
        this: *mut Self,
        mut __first: __wrap_iter_string_ptr,
        __n: usize,
    ) {
        let mut tx = __split_buffer_string_a8b6__ConstructTransaction::__Cr_new___split_buffer_string_a8b6_ptr_string_ptr_usize_d106b(this, __split_buffer_size_layout_fe78::__Cr_end_73f61(this as *mut __split_buffer_size_layout_fe78), __n);
        let ___tx = rt::guard(&raw mut tx);
        while tx.__pos_ != tx.__end_ {
            allocator_traits_allocator_string::__Cr_construct_string_string_ref_0_allocator_string_ref_string_ptr_string_ref_361_19ab0(*__split_buffer_size_layout_fe78::__Cr___get_allocator_350d1(this as *mut __split_buffer_size_layout_fe78), __to_address_string(tx.__pos_), __first.__Cr_op_deref_const_52dff());
            tx.__pos_ = tx.__pos_.add(1);
            __wrap_iter_string_ptr::__Cr_op_inc_949d8(&raw mut __first);
        }
    }
}

impl __split_buffer_055f {
    #[inline]
    pub unsafe fn __construct_at_end_with_size_79d4(
        this: *mut Self,
        mut __first: move_iterator_vector_ArgSpec_ptr_ptr,
        __n: usize,
    ) {
        let mut tx = __split_buffer_055f__ConstructTransaction::new(
            this,
            __split_buffer_pointer_layout_6586::end(this as *mut __split_buffer_pointer_layout_6586),
            __n,
        );
        let ___tx = rt::guard(&raw mut tx);
        while tx.__pos_ != tx.__end_ {
            allocator_traits_allocator_vector_ArgSpec_ptr::construct_0e5a(
                *__split_buffer_pointer_layout_6586::__get_allocator(this as *mut __split_buffer_pointer_layout_6586),
                __to_address_vector_ArgSpec_ptr(tx.__pos_),
                *move_iterator_vector_ArgSpec_ptr_ptr::op_deref(&raw const __first),
            );
            tx.__pos_ = tx.__pos_.add(1);
            move_iterator_vector_ArgSpec_ptr_ptr::op_inc(&raw mut __first);
        }
    }
}

impl __split_buffer_u32_a8d9 {
    #[inline]
    pub unsafe fn __construct_at_end_with_size___wrap_iter_u32_ptr(
        this: *mut Self,
        mut __first: __wrap_iter_u32_ptr,
        __n: usize,
    ) {
        let mut tx = __split_buffer_u32_a8d9__ConstructTransaction::new(
            this,
            __split_buffer_size_layout_9521::end(this as *mut __split_buffer_size_layout_9521),
            __n,
        );
        let ___tx = rt::guard(&raw mut tx);
        while tx.__pos_ != tx.__end_ {
            allocator_traits_allocator_u32::__Cr_construct_u32_u32_ref_0_allocator_u32_ref_u32_ptr_u32_ref_361_28b4d(
                *__split_buffer_size_layout_9521::__get_allocator(this as *mut __split_buffer_size_layout_9521),
                __to_address_u32(tx.__pos_),
                *__first.op_deref(),
            );
            tx.__pos_ = tx.__pos_.add(1);
            __wrap_iter_u32_ptr::op_inc(&raw mut __first);
        }
    }
}

impl __split_buffer_usize_3b9e {
    #[inline]
    pub unsafe fn __construct_at_end_with_size_move_iterator_usize_ptr(
        this: *mut Self,
        mut __first: move_iterator_usize_ptr,
        __n: usize,
    ) {
        let mut tx = __split_buffer_usize_3b9e__ConstructTransaction::new(
            this,
            __split_buffer_size_layout_9e88::__Cr_end_33f47(this as *mut __split_buffer_size_layout_9e88),
            __n,
        );
        let ___tx = rt::guard(&raw mut tx);
        while tx.__pos_ != tx.__end_ {
            allocator_traits_allocator_usize::construct_usize_usize_0(
                *__split_buffer_size_layout_9e88::__Cr___get_allocator_6bdbd(
                    this as *mut __split_buffer_size_layout_9e88,
                ),
                __to_address_usize(tx.__pos_),
                *move_iterator_usize_ptr::op_deref(&raw const __first),
            );
            tx.__pos_ = tx.__pos_.add(1);
            move_iterator_usize_ptr::op_inc(&raw mut __first);
        }
    }
}

impl __split_buffer_Binding_ptr_da25 {
    #[inline]
    pub unsafe fn __destruct_at_begin_true_type(this: *mut Self, __new_begin: *mut *mut Binding, p2: true_type) {
        __split_buffer_pointer_layout_7672::__set_valid_range_Binding_ptr_ptr(
            this as *mut __split_buffer_pointer_layout_7672,
            __new_begin,
            __split_buffer_pointer_layout_7672::end(this as *mut __split_buffer_pointer_layout_7672),
        );
    }
}

impl __split_buffer_Scope_ptr_1b29 {
    #[inline]
    pub unsafe fn __destruct_at_begin_true_type(this: *mut Self, __new_begin: *mut *mut Scope, p2: true_type) {
        __split_buffer_pointer_layout_2e45::__set_valid_range_Scope_ptr_ptr(
            this as *mut __split_buffer_pointer_layout_2e45,
            __new_begin,
            __split_buffer_pointer_layout_2e45::end(this as *mut __split_buffer_pointer_layout_2e45),
        );
    }
}

impl __split_buffer_string_ptr_3201 {
    #[inline]
    pub unsafe fn __Cr___destruct_at_begin_string_ptr_ptr_true_type_f7f6f(
        this: *mut Self,
        __new_begin: *mut *mut string,
        p2: true_type,
    ) {
        __split_buffer_pointer_layout_1e63::__Cr___set_valid_range_string_ptr_ptr_string_ptr_ptr_2b6fa(
            this as *mut __split_buffer_pointer_layout_1e63,
            __new_begin,
            __split_buffer_pointer_layout_1e63::__Cr_end_b888b(this as *mut __split_buffer_pointer_layout_1e63),
        );
    }
}

impl __split_buffer_055f {
    #[inline]
    pub unsafe fn __destruct_at_begin_true_type(this: *mut Self, __new_begin: *mut *mut vector_ArgSpec, p2: true_type) {
        __split_buffer_pointer_layout_6586::__set_valid_range_vector_ArgSpec_ptr_ptr(
            this as *mut __split_buffer_pointer_layout_6586,
            __new_begin,
            __split_buffer_pointer_layout_6586::end(this as *mut __split_buffer_pointer_layout_6586),
        );
    }
}

impl __split_buffer_Accessor_f0ba {
    #[inline]
    pub unsafe fn __destruct_at_end_false_type(
        this: *mut Self,
        __new_last: *mut GenReturnOverride_Accessor,
        p2: false_type,
    ) {
        let mut end = __split_buffer_size_layout_0531::end(this as *mut __split_buffer_size_layout_0531);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        end = __new_last;
        __split_buffer_size_layout_0531::__set_sentinel(this as *mut __split_buffer_size_layout_0531, end);
    }
}

impl __split_buffer_Candidate_73d0 {
    #[inline]
    pub unsafe fn __destruct_at_end_false_type(
        this: *mut Self,
        __new_last: *mut CodeGen_BooleanMethodCall_Candidate,
        p2: false_type,
    ) {
        let mut end = __split_buffer_size_layout_d14b::end(this as *mut __split_buffer_size_layout_d14b);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        end = __new_last;
        __split_buffer_size_layout_d14b::__set_sentinel(this as *mut __split_buffer_size_layout_d14b, end);
    }
}

impl __split_buffer_Receiver_bfb8 {
    #[inline]
    pub unsafe fn __destruct_at_end_false_type(
        this: *mut Self,
        __new_last: *mut GenReturnOverride_Receiver,
        p2: false_type,
    ) {
        let mut end = __split_buffer_size_layout_88dc::end(this as *mut __split_buffer_size_layout_88dc);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        end = __new_last;
        __split_buffer_size_layout_88dc::__set_sentinel(this as *mut __split_buffer_size_layout_88dc, end);
    }
}

impl __split_buffer_be98 {
    #[inline]
    pub unsafe fn __destruct_at_end_false_type(this: *mut Self, __new_last: *mut *const ViewInfo, p2: false_type) {
        let mut end = __split_buffer_size_layout_cc84::end(this as *mut __split_buffer_size_layout_cc84);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        end = __new_last;
        __split_buffer_size_layout_cc84::__set_sentinel(this as *mut __split_buffer_size_layout_cc84, end);
    }
}

impl __split_buffer_d19a {
    #[inline]
    pub unsafe fn __destruct_at_end_false_type(this: *mut Self, __new_last: *mut *const BuiltinGlobal, p2: false_type) {
        let mut end = __split_buffer_size_layout_010d::end(this as *mut __split_buffer_size_layout_010d);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        end = __new_last;
        __split_buffer_size_layout_010d::__set_sentinel(this as *mut __split_buffer_size_layout_010d, end);
    }
}

impl __split_buffer_b7eb {
    #[inline]
    pub unsafe fn __destruct_at_end_false_type(this: *mut Self, __new_last: *mut *const Component, p2: false_type) {
        let mut end = __split_buffer_size_layout_9627::end(this as *mut __split_buffer_size_layout_9627);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        end = __new_last;
        __split_buffer_size_layout_9627::__set_sentinel(this as *mut __split_buffer_size_layout_9627, end);
    }
}

impl __split_buffer_e069 {
    #[inline]
    pub unsafe fn __destruct_at_end_false_type(this: *mut Self, __new_last: *mut *const KnownKey, p2: false_type) {
        let mut end = __split_buffer_size_layout_9da5::end(this as *mut __split_buffer_size_layout_9da5);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        end = __new_last;
        __split_buffer_size_layout_9da5::__set_sentinel(this as *mut __split_buffer_size_layout_9da5, end);
    }
}

impl __split_buffer_a04a {
    #[inline]
    pub unsafe fn __destruct_at_end_false_type(this: *mut Self, __new_last: *mut *const PrivateName, p2: false_type) {
        let mut end = __split_buffer_size_layout_1db3::end(this as *mut __split_buffer_size_layout_1db3);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        end = __new_last;
        __split_buffer_size_layout_1db3::__set_sentinel(this as *mut __split_buffer_size_layout_1db3, end);
    }
}

impl __split_buffer_01ce {
    #[inline]
    pub unsafe fn __destruct_at_end_false_type(this: *mut Self, __new_last: *mut *const Program, p2: false_type) {
        let mut end = __split_buffer_size_layout_285a::end(this as *mut __split_buffer_size_layout_285a);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        end = __new_last;
        __split_buffer_size_layout_285a::__set_sentinel(this as *mut __split_buffer_size_layout_285a, end);
    }
}

impl __split_buffer_9d20 {
    #[inline]
    pub unsafe fn __destruct_at_end_false_type(this: *mut Self, __new_last: *mut *const Variable, p2: false_type) {
        let mut end = __split_buffer_size_layout_66ed::end(this as *mut __split_buffer_size_layout_66ed);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        end = __new_last;
        __split_buffer_size_layout_66ed::__set_sentinel(this as *mut __split_buffer_size_layout_66ed, end);
    }
}

impl __split_buffer_Slot_516e {
    #[inline]
    pub unsafe fn __destruct_at_end_false_type(
        this: *mut Self,
        __new_last: *mut ExpressionSimplifier_Slot,
        p2: false_type,
    ) {
        let mut end = __split_buffer_size_layout_5c62::end(this as *mut __split_buffer_size_layout_5c62);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        end = __new_last;
        __split_buffer_size_layout_5c62::__set_sentinel(this as *mut __split_buffer_size_layout_5c62, end);
    }
}

impl __split_buffer_Hit_883f {
    #[inline]
    pub unsafe fn __destruct_at_end_false_type(this: *mut Self, __new_last: *mut Hit, p2: false_type) {
        let mut end = __split_buffer_size_layout_54be::end(this as *mut __split_buffer_size_layout_54be);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits_allocator_Hit::destroy_Hit_0(
                *__split_buffer_size_layout_54be::__get_allocator(this as *mut __split_buffer_size_layout_54be),
                __to_address_Hit(end),
            );
        }
        __split_buffer_size_layout_54be::__set_sentinel(this as *mut __split_buffer_size_layout_54be, end);
    }
}

impl __split_buffer_HostObject_4fb2 {
    #[inline]
    pub unsafe fn __destruct_at_end_false_type(this: *mut Self, __new_last: *mut HostObject, p2: false_type) {
        let mut end = __split_buffer_size_layout_9cc0::end(this as *mut __split_buffer_size_layout_9cc0);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        end = __new_last;
        __split_buffer_size_layout_9cc0::__set_sentinel(this as *mut __split_buffer_size_layout_9cc0, end);
    }
}

impl __split_buffer_Param_3352 {
    #[inline]
    pub unsafe fn __destruct_at_end_false_type(this: *mut Self, __new_last: *mut Param, p2: false_type) {
        let mut end = __split_buffer_size_layout_d8f2::end(this as *mut __split_buffer_size_layout_d8f2);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        end = __new_last;
        __split_buffer_size_layout_d8f2::__set_sentinel(this as *mut __split_buffer_size_layout_d8f2, end);
    }
}

impl __split_buffer_Entry_be79 {
    #[inline]
    pub unsafe fn __destruct_at_end_false_type(this: *mut Self, __new_last: *mut RarityState_Entry, p2: false_type) {
        let mut end = __split_buffer_size_layout_916b::end(this as *mut __split_buffer_size_layout_916b);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        end = __new_last;
        __split_buffer_size_layout_916b::__set_sentinel(this as *mut __split_buffer_size_layout_916b, end);
    }
}

impl __split_buffer_Rule_a08e {
    #[inline]
    pub unsafe fn __destruct_at_end_false_type(this: *mut Self, __new_last: *mut Rule, p2: false_type) {
        let mut end = __split_buffer_size_layout_adc0::end(this as *mut __split_buffer_size_layout_adc0);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits_allocator_Rule::destroy_Rule_0(
                *__split_buffer_size_layout_adc0::__get_allocator(this as *mut __split_buffer_size_layout_adc0),
                __to_address_Rule(end),
            );
        }
        __split_buffer_size_layout_adc0::__set_sentinel(this as *mut __split_buffer_size_layout_adc0, end);
    }
}

impl __split_buffer_ViewInfo_b169 {
    #[inline]
    pub unsafe fn __destruct_at_end_false_type(this: *mut Self, __new_last: *mut ViewInfo, p2: false_type) {
        let mut end = __split_buffer_size_layout_a088::end(this as *mut __split_buffer_size_layout_a088);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        end = __new_last;
        __split_buffer_size_layout_a088::__set_sentinel(this as *mut __split_buffer_size_layout_a088, end);
    }
}

impl __split_buffer_Global_758d {
    #[inline]
    pub unsafe fn __destruct_at_end_false_type(this: *mut Self, __new_last: *mut WasmBuilder_Global, p2: false_type) {
        let mut end = __split_buffer_size_layout_c23a::end(this as *mut __split_buffer_size_layout_c23a);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        end = __new_last;
        __split_buffer_size_layout_c23a::__set_sentinel(this as *mut __split_buffer_size_layout_c23a, end);
    }
}

impl __split_buffer_MemberSlot_d1a3 {
    #[inline]
    pub unsafe fn __destruct_at_end_false_type(this: *mut Self, __new_last: *mut Builder_MemberSlot, p2: false_type) {
        let mut end = __split_buffer_size_layout_74ff::end(this as *mut __split_buffer_size_layout_74ff);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        end = __new_last;
        __split_buffer_size_layout_74ff::__set_sentinel(this as *mut __split_buffer_size_layout_74ff, end);
    }
}

impl __split_buffer_Slot_83f8 {
    #[inline]
    pub unsafe fn __destruct_at_end_false_type(this: *mut Self, __new_last: *mut Builder_Slot, p2: false_type) {
        let mut end = __split_buffer_size_layout_2d31::end(this as *mut __split_buffer_size_layout_2d31);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        end = __new_last;
        __split_buffer_size_layout_2d31::__set_sentinel(this as *mut __split_buffer_size_layout_2d31, end);
    }
}

impl __split_buffer_BuiltinFunction_54f8 {
    #[inline]
    pub unsafe fn __destruct_at_end_false_type(this: *mut Self, __new_last: *mut BuiltinFunction, p2: false_type) {
        let mut end = __split_buffer_size_layout_ece6::end(this as *mut __split_buffer_size_layout_ece6);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        end = __new_last;
        __split_buffer_size_layout_ece6::__set_sentinel(this as *mut __split_buffer_size_layout_ece6, end);
    }
}

impl __split_buffer_BuiltinGlobal_40b5 {
    #[inline]
    pub unsafe fn __destruct_at_end_false_type(this: *mut Self, __new_last: *mut BuiltinGlobal, p2: false_type) {
        let mut end = __split_buffer_size_layout_ac33::end(this as *mut __split_buffer_size_layout_ac33);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits_allocator_BuiltinGlobal::destroy_BuiltinGlobal_0(
                *__split_buffer_size_layout_ac33::__get_allocator(this as *mut __split_buffer_size_layout_ac33),
                __to_address_BuiltinGlobal(end),
            );
        }
        __split_buffer_size_layout_ac33::__set_sentinel(this as *mut __split_buffer_size_layout_ac33, end);
    }
}

impl __split_buffer_BuiltinType_b7db {
    #[inline]
    pub unsafe fn __destruct_at_end_false_type(this: *mut Self, __new_last: *mut BuiltinType, p2: false_type) {
        let mut end = __split_buffer_size_layout_7f9a::end(this as *mut __split_buffer_size_layout_7f9a);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits_allocator_BuiltinType::destroy_BuiltinType_0(
                *__split_buffer_size_layout_7f9a::__get_allocator(this as *mut __split_buffer_size_layout_7f9a),
                __to_address_BuiltinType(end),
            );
        }
        __split_buffer_size_layout_7f9a::__set_sentinel(this as *mut __split_buffer_size_layout_7f9a, end);
    }
}

impl __split_buffer_CaptureTrigger_69c2 {
    #[inline]
    pub unsafe fn __destruct_at_end_false_type(this: *mut Self, __new_last: *mut CaptureTrigger, p2: false_type) {
        let mut end = __split_buffer_size_layout_8342::end(this as *mut __split_buffer_size_layout_8342);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        end = __new_last;
        __split_buffer_size_layout_8342::__set_sentinel(this as *mut __split_buffer_size_layout_8342, end);
    }
}

impl __split_buffer_Member_ecce {
    #[inline]
    pub unsafe fn __destruct_at_end_false_type(
        this: *mut Self,
        __new_last: *mut ClassMemberPlan_Member,
        p2: false_type,
    ) {
        let mut end = __split_buffer_size_layout_e214::end(this as *mut __split_buffer_size_layout_e214);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        end = __new_last;
        __split_buffer_size_layout_e214::__set_sentinel(this as *mut __split_buffer_size_layout_e214, end);
    }
}

impl __split_buffer_Region_4f05 {
    #[inline]
    pub unsafe fn __destruct_at_end_false_type(this: *mut Self, __new_last: *mut CoverageMap_Region, p2: false_type) {
        let mut end = __split_buffer_size_layout_8802::end(this as *mut __split_buffer_size_layout_8802);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        end = __new_last;
        __split_buffer_size_layout_8802::__set_sentinel(this as *mut __split_buffer_size_layout_8802, end);
    }
}

impl __split_buffer_WatchRun_88fc {
    #[inline]
    pub unsafe fn __destruct_at_end_false_type(this: *mut Self, __new_last: *mut CoverageMap_WatchRun, p2: false_type) {
        let mut end = __split_buffer_size_layout_14d6::end(this as *mut __split_buffer_size_layout_14d6);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        end = __new_last;
        __split_buffer_size_layout_14d6::__set_sentinel(this as *mut __split_buffer_size_layout_14d6, end);
    }
}

impl __split_buffer_DiscoveredApi_90db {
    #[inline]
    pub unsafe fn __destruct_at_end_false_type(this: *mut Self, __new_last: *mut DiscoveredApi, p2: false_type) {
        let mut end = __split_buffer_size_layout_5f45::end(this as *mut __split_buffer_size_layout_5f45);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits_allocator_DiscoveredApi::destroy_DiscoveredApi_0(
                *__split_buffer_size_layout_5f45::__get_allocator(this as *mut __split_buffer_size_layout_5f45),
                __to_address_DiscoveredApi(end),
            );
        }
        __split_buffer_size_layout_5f45::__set_sentinel(this as *mut __split_buffer_size_layout_5f45, end);
    }
}

impl __split_buffer_DiscoveredMember_74e2 {
    #[inline]
    pub unsafe fn __destruct_at_end_false_type(this: *mut Self, __new_last: *mut DiscoveredMember, p2: false_type) {
        let mut end = __split_buffer_size_layout_eda0::end(this as *mut __split_buffer_size_layout_eda0);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        end = __new_last;
        __split_buffer_size_layout_eda0::__set_sentinel(this as *mut __split_buffer_size_layout_eda0, end);
    }
}

impl __split_buffer_EnumList_8202 {
    #[inline]
    pub unsafe fn __destruct_at_end_false_type(this: *mut Self, __new_last: *mut EnumList, p2: false_type) {
        let mut end = __split_buffer_size_layout_fee3::end(this as *mut __split_buffer_size_layout_fee3);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits_allocator_EnumList::destroy_EnumList_0(
                *__split_buffer_size_layout_fee3::__get_allocator(this as *mut __split_buffer_size_layout_fee3),
                __to_address_EnumList(end),
            );
        }
        __split_buffer_size_layout_fee3::__set_sentinel(this as *mut __split_buffer_size_layout_fee3, end);
    }
}

impl __split_buffer_484a {
    #[inline]
    pub unsafe fn __destruct_at_end_false_type(
        this: *mut Self,
        __new_last: *mut Environment_DiscoveredSignatureEntry,
        p2: false_type,
    ) {
        let mut end = __split_buffer_size_layout_4d7e::end(this as *mut __split_buffer_size_layout_4d7e);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        end = __new_last;
        __split_buffer_size_layout_4d7e::__set_sentinel(this as *mut __split_buffer_size_layout_4d7e, end);
    }
}

impl __split_buffer_ExploreArg_21f7 {
    #[inline]
    pub unsafe fn __destruct_at_end_false_type(this: *mut Self, __new_last: *mut ExploreArg, p2: false_type) {
        let mut end = __split_buffer_size_layout_6685::end(this as *mut __split_buffer_size_layout_6685);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits_allocator_ExploreArg::destroy_ExploreArg_0(
                *__split_buffer_size_layout_6685::__get_allocator(this as *mut __split_buffer_size_layout_6685),
                __to_address_ExploreArg(end),
            );
        }
        __split_buffer_size_layout_6685::__set_sentinel(this as *mut __split_buffer_size_layout_6685, end);
    }
}

impl __split_buffer_ExploreProbe_039b {
    #[inline]
    pub unsafe fn __destruct_at_end_false_type(this: *mut Self, __new_last: *mut ExploreProbe, p2: false_type) {
        let mut end = __split_buffer_size_layout_42d0::end(this as *mut __split_buffer_size_layout_42d0);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits_allocator_ExploreProbe::destroy_ExploreProbe_0(
                *__split_buffer_size_layout_42d0::__get_allocator(this as *mut __split_buffer_size_layout_42d0),
                __to_address_ExploreProbe(end),
            );
        }
        __split_buffer_size_layout_42d0::__set_sentinel(this as *mut __split_buffer_size_layout_42d0, end);
    }
}

impl __split_buffer_TargetFlagEntry_6e3e {
    #[inline]
    pub unsafe fn __destruct_at_end_false_type(
        this: *mut Self,
        __new_last: *mut Fuzzer_TargetFlagEntry,
        p2: false_type,
    ) {
        let mut end = __split_buffer_size_layout_750e::end(this as *mut __split_buffer_size_layout_750e);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits_allocator_TargetFlagEntry::destroy_TargetFlagEntry_0(
                *__split_buffer_size_layout_750e::__get_allocator(this as *mut __split_buffer_size_layout_750e),
                __to_address_TargetFlagEntry(end),
            );
        }
        __split_buffer_size_layout_750e::__set_sentinel(this as *mut __split_buffer_size_layout_750e, end);
    }
}

impl __split_buffer_GenContext_90cf {
    #[inline]
    pub unsafe fn __destruct_at_end_false_type(this: *mut Self, __new_last: *mut GenContext, p2: false_type) {
        let mut end = __split_buffer_size_layout_4347::end(this as *mut __split_buffer_size_layout_4347);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits_allocator_GenContext::destroy_GenContext_0(
                *__split_buffer_size_layout_4347::__get_allocator(this as *mut __split_buffer_size_layout_4347),
                __to_address_GenContext(end),
            );
        }
        __split_buffer_size_layout_4347::__set_sentinel(this as *mut __split_buffer_size_layout_4347, end);
    }
}

impl __split_buffer_Generator_ptr_6cab {
    #[inline]
    pub unsafe fn __destruct_at_end_false_type(this: *mut Self, __new_last: *mut *mut Generator, p2: false_type) {
        let mut end = __split_buffer_size_layout_0377::end(this as *mut __split_buffer_size_layout_0377);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        end = __new_last;
        __split_buffer_size_layout_0377::__set_sentinel(this as *mut __split_buffer_size_layout_0377, end);
    }
}

impl __split_buffer_JsType_b5a1 {
    #[inline]
    pub unsafe fn __destruct_at_end_false_type(this: *mut Self, __new_last: *mut JsType, p2: false_type) {
        let mut end = __split_buffer_size_layout_344a::end(this as *mut __split_buffer_size_layout_344a);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        end = __new_last;
        __split_buffer_size_layout_344a::__set_sentinel(this as *mut __split_buffer_size_layout_344a, end);
    }
}

impl __split_buffer_JsonValue_8b83 {
    #[inline]
    pub unsafe fn __destruct_at_end_false_type(this: *mut Self, __new_last: *mut JsonValue, p2: false_type) {
        let mut end = __split_buffer_size_layout_9c88::end(this as *mut __split_buffer_size_layout_9c88);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits_allocator_JsonValue::destroy_JsonValue_0(
                *__split_buffer_size_layout_9c88::__get_allocator(this as *mut __split_buffer_size_layout_9c88),
                __to_address_JsonValue(end),
            );
        }
        __split_buffer_size_layout_9c88::__set_sentinel(this as *mut __split_buffer_size_layout_9c88, end);
    }
}

impl __split_buffer_KnownKey_751b {
    #[inline]
    pub unsafe fn __destruct_at_end_false_type(this: *mut Self, __new_last: *mut KnownKey, p2: false_type) {
        let mut end = __split_buffer_size_layout_a836::end(this as *mut __split_buffer_size_layout_a836);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        end = __new_last;
        __split_buffer_size_layout_a836::__set_sentinel(this as *mut __split_buffer_size_layout_a836, end);
    }
}

impl __split_buffer_Mutator_ptr_aa2e {
    #[inline]
    pub unsafe fn __destruct_at_end_false_type(this: *mut Self, __new_last: *mut *mut Mutator, p2: false_type) {
        let mut end = __split_buffer_size_layout_f287::end(this as *mut __split_buffer_size_layout_f287);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        end = __new_last;
        __split_buffer_size_layout_f287::__set_sentinel(this as *mut __split_buffer_size_layout_f287, end);
    }
}

impl __split_buffer_OptionsBag_a354 {
    #[inline]
    pub unsafe fn __destruct_at_end_false_type(this: *mut Self, __new_last: *mut OptionsBag, p2: false_type) {
        let mut end = __split_buffer_size_layout_dd37::end(this as *mut __split_buffer_size_layout_dd37);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits_allocator_OptionsBag::destroy_OptionsBag_0(
                *__split_buffer_size_layout_dd37::__get_allocator(this as *mut __split_buffer_size_layout_dd37),
                __to_address_OptionsBag(end),
            );
        }
        __split_buffer_size_layout_dd37::__set_sentinel(this as *mut __split_buffer_size_layout_dd37, end);
    }
}

impl __split_buffer_PrivateName_161a {
    #[inline]
    pub unsafe fn __destruct_at_end_false_type(this: *mut Self, __new_last: *mut PrivateName, p2: false_type) {
        let mut end = __split_buffer_size_layout_d69d::end(this as *mut __split_buffer_size_layout_d69d);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        end = __new_last;
        __split_buffer_size_layout_d69d::__set_sentinel(this as *mut __split_buffer_size_layout_d69d, end);
    }
}

impl __split_buffer_Reducer_ptr_a5a6 {
    #[inline]
    pub unsafe fn __destruct_at_end_false_type(this: *mut Self, __new_last: *mut *mut Reducer, p2: false_type) {
        let mut end = __split_buffer_size_layout_f472::end(this as *mut __split_buffer_size_layout_f472);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        end = __new_last;
        __split_buffer_size_layout_f472::__set_sentinel(this as *mut __split_buffer_size_layout_f472, end);
    }
}

impl __split_buffer_Tunable_ptr_cfb0 {
    #[inline]
    pub unsafe fn __destruct_at_end_false_type(this: *mut Self, __new_last: *mut *mut Tunable, p2: false_type) {
        let mut end = __split_buffer_size_layout_993c::end(this as *mut __split_buffer_size_layout_993c);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        end = __new_last;
        __split_buffer_size_layout_993c::__set_sentinel(this as *mut __split_buffer_size_layout_993c, end);
    }
}

impl __split_buffer_Variable_e2cb {
    #[inline]
    pub unsafe fn __destruct_at_end_false_type(this: *mut Self, __new_last: *mut Variable, p2: false_type) {
        let mut end = __split_buffer_size_layout_87be::end(this as *mut __split_buffer_size_layout_87be);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        end = __new_last;
        __split_buffer_size_layout_87be::__set_sentinel(this as *mut __split_buffer_size_layout_87be, end);
    }
}

impl __split_buffer_WasmSignature_24fb {
    #[inline]
    pub unsafe fn __destruct_at_end_false_type(this: *mut Self, __new_last: *mut WasmSignature, p2: false_type) {
        let mut end = __split_buffer_size_layout_66af::end(this as *mut __split_buffer_size_layout_66af);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits_allocator_WasmSignature::destroy_WasmSignature_0(
                *__split_buffer_size_layout_66af::__get_allocator(this as *mut __split_buffer_size_layout_66af),
                __to_address_WasmSignature(end),
            );
        }
        __split_buffer_size_layout_66af::__set_sentinel(this as *mut __split_buffer_size_layout_66af, end);
    }
}

impl __split_buffer_WasmType_95fc {
    #[inline]
    pub unsafe fn __destruct_at_end_false_type(this: *mut Self, __new_last: *mut WasmType, p2: false_type) {
        let mut end = __split_buffer_size_layout_ae06::end(this as *mut __split_buffer_size_layout_ae06);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        end = __new_last;
        __split_buffer_size_layout_ae06::__set_sentinel(this as *mut __split_buffer_size_layout_ae06, end);
    }
}

impl __split_buffer_Destructor_5ecb {
    #[inline]
    pub unsafe fn __destruct_at_end_false_type(this: *mut Self, __new_last: *mut Arena_Destructor, p2: false_type) {
        let mut end = __split_buffer_size_layout_8a17::end(this as *mut __split_buffer_size_layout_8a17);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        end = __new_last;
        __split_buffer_size_layout_8a17::__set_sentinel(this as *mut __split_buffer_size_layout_8a17, end);
    }
}

impl __split_buffer_Segment_fdfb {
    #[inline]
    pub unsafe fn __destruct_at_end_false_type(this: *mut Self, __new_last: *mut Arena_Segment, p2: false_type) {
        let mut end = __split_buffer_size_layout_c989::end(this as *mut __split_buffer_size_layout_c989);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        end = __new_last;
        __split_buffer_size_layout_c989::__set_sentinel(this as *mut __split_buffer_size_layout_c989, end);
    }
}

impl __split_buffer_Binding_ptr_da25 {
    #[inline]
    pub unsafe fn __destruct_at_end_false_type(this: *mut Self, __new_last: *mut *mut Binding, p2: false_type) {
        let mut end = __split_buffer_pointer_layout_7672::end(this as *mut __split_buffer_pointer_layout_7672);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        end = __new_last;
        __split_buffer_pointer_layout_7672::__set_sentinel(this as *mut __split_buffer_pointer_layout_7672, end);
    }
}

impl __split_buffer_Binding_ptr_04d1 {
    #[inline]
    pub unsafe fn __destruct_at_end_false_type(this: *mut Self, __new_last: *mut *mut Binding, p2: false_type) {
        let mut end = __split_buffer_size_layout_ad73::end(this as *mut __split_buffer_size_layout_ad73);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        end = __new_last;
        __split_buffer_size_layout_ad73::__set_sentinel(this as *mut __split_buffer_size_layout_ad73, end);
    }
}

impl __split_buffer_Expression_ptr_fe4e {
    #[inline]
    pub unsafe fn __destruct_at_end_false_type(this: *mut Self, __new_last: *mut *mut Expression, p2: false_type) {
        let mut end = __split_buffer_size_layout_5f25::end(this as *mut __split_buffer_size_layout_5f25);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        end = __new_last;
        __split_buffer_size_layout_5f25::__set_sentinel(this as *mut __split_buffer_size_layout_5f25, end);
    }
}

impl __split_buffer_Identifier_ptr_a22b {
    #[inline]
    pub unsafe fn __destruct_at_end_false_type(this: *mut Self, __new_last: *mut *mut Identifier, p2: false_type) {
        let mut end = __split_buffer_size_layout_d97b::end(this as *mut __split_buffer_size_layout_d97b);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        end = __new_last;
        __split_buffer_size_layout_d97b::__set_sentinel(this as *mut __split_buffer_size_layout_d97b, end);
    }
}

impl __split_buffer_Node_ptr_19c8 {
    #[inline]
    pub unsafe fn __destruct_at_end_false_type(this: *mut Self, __new_last: *mut *mut Node, p2: false_type) {
        let mut end = __split_buffer_size_layout_bb28::end(this as *mut __split_buffer_size_layout_bb28);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        end = __new_last;
        __split_buffer_size_layout_bb28::__set_sentinel(this as *mut __split_buffer_size_layout_bb28, end);
    }
}

impl __split_buffer_NodeSpan_7642 {
    #[inline]
    pub unsafe fn __destruct_at_end_false_type(this: *mut Self, __new_last: *mut NodeSpan, p2: false_type) {
        let mut end = __split_buffer_size_layout_82e6::end(this as *mut __split_buffer_size_layout_82e6);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        end = __new_last;
        __split_buffer_size_layout_82e6::__set_sentinel(this as *mut __split_buffer_size_layout_82e6, end);
    }
}

impl __split_buffer_FunctionState_b8b6 {
    #[inline]
    pub unsafe fn __destruct_at_end_false_type(this: *mut Self, __new_last: *mut Parser_FunctionState, p2: false_type) {
        let mut end = __split_buffer_size_layout_0d99::end(this as *mut __split_buffer_size_layout_0d99);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        end = __new_last;
        __split_buffer_size_layout_0d99::__set_sentinel(this as *mut __split_buffer_size_layout_0d99, end);
    }
}

impl __split_buffer_Scope_ptr_1b29 {
    #[inline]
    pub unsafe fn __destruct_at_end_false_type(this: *mut Self, __new_last: *mut *mut Scope, p2: false_type) {
        let mut end = __split_buffer_pointer_layout_2e45::end(this as *mut __split_buffer_pointer_layout_2e45);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        end = __new_last;
        __split_buffer_pointer_layout_2e45::__set_sentinel(this as *mut __split_buffer_pointer_layout_2e45, end);
    }
}

impl __split_buffer_Scope_ptr_f980 {
    #[inline]
    pub unsafe fn __destruct_at_end_false_type(this: *mut Self, __new_last: *mut *mut Scope, p2: false_type) {
        let mut end = __split_buffer_size_layout_4457::end(this as *mut __split_buffer_size_layout_4457);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        end = __new_last;
        __split_buffer_size_layout_4457::__set_sentinel(this as *mut __split_buffer_size_layout_4457, end);
    }
}

impl __split_buffer_AnnexBFunction_c509 {
    #[inline]
    pub unsafe fn __destruct_at_end_false_type(
        this: *mut Self,
        __new_last: *mut ScopeBuilder_AnnexBFunction,
        p2: false_type,
    ) {
        let mut end = __split_buffer_size_layout_4b4a::end(this as *mut __split_buffer_size_layout_4b4a);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        end = __new_last;
        __split_buffer_size_layout_4b4a::__set_sentinel(this as *mut __split_buffer_size_layout_4b4a, end);
    }
}

impl __split_buffer_PendingReference_0995 {
    #[inline]
    pub unsafe fn __destruct_at_end_false_type(
        this: *mut Self,
        __new_last: *mut ScopeBuilder_PendingReference,
        p2: false_type,
    ) {
        let mut end = __split_buffer_size_layout_8968::end(this as *mut __split_buffer_size_layout_8968);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        end = __new_last;
        __split_buffer_size_layout_8968::__set_sentinel(this as *mut __split_buffer_size_layout_8968, end);
    }
}

impl __split_buffer_Statement_ptr_0980 {
    #[inline]
    pub unsafe fn __destruct_at_end_false_type(this: *mut Self, __new_last: *mut *mut Statement, p2: false_type) {
        let mut end = __split_buffer_size_layout_7e84::end(this as *mut __split_buffer_size_layout_7e84);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        end = __new_last;
        __split_buffer_size_layout_7e84::__set_sentinel(this as *mut __split_buffer_size_layout_7e84, end);
    }
}

impl __split_buffer_SwitchCase_ptr_0ac0 {
    #[inline]
    pub unsafe fn __destruct_at_end_false_type(this: *mut Self, __new_last: *mut *mut SwitchCase, p2: false_type) {
        let mut end = __split_buffer_size_layout_cb09::end(this as *mut __split_buffer_size_layout_cb09);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        end = __new_last;
        __split_buffer_size_layout_cb09::__set_sentinel(this as *mut __split_buffer_size_layout_cb09, end);
    }
}

impl __split_buffer_359c {
    #[inline]
    pub unsafe fn __destruct_at_end_false_type(this: *mut Self, __new_last: *mut *mut TemplateElement, p2: false_type) {
        let mut end = __split_buffer_size_layout_ebe3::end(this as *mut __split_buffer_size_layout_ebe3);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        end = __new_last;
        __split_buffer_size_layout_ebe3::__set_sentinel(this as *mut __split_buffer_size_layout_ebe3, end);
    }
}

impl __split_buffer_90fa {
    #[inline]
    pub unsafe fn __destruct_at_end_false_type(
        this: *mut Self,
        __new_last: *mut *mut VariableDeclarator,
        p2: false_type,
    ) {
        let mut end = __split_buffer_size_layout_cfdf::end(this as *mut __split_buffer_size_layout_cfdf);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        end = __new_last;
        __split_buffer_size_layout_cfdf::__set_sentinel(this as *mut __split_buffer_size_layout_cfdf, end);
    }
}

impl __split_buffer_c31a {
    #[inline]
    pub unsafe fn __destruct_at_end_false_type(this: *mut Self, __new_last: *mut pair_d135, p2: false_type) {
        let mut end = __split_buffer_size_layout_331a::end(this as *mut __split_buffer_size_layout_331a);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        end = __new_last;
        __split_buffer_size_layout_331a::__set_sentinel(this as *mut __split_buffer_size_layout_331a, end);
    }
}

impl __split_buffer_51ae {
    #[inline]
    pub unsafe fn __destruct_at_end_false_type(
        this: *mut Self,
        __new_last: *mut pair_Slot_Statement_ptr,
        p2: false_type,
    ) {
        let mut end = __split_buffer_size_layout_7087::end(this as *mut __split_buffer_size_layout_7087);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        end = __new_last;
        __split_buffer_size_layout_7087::__set_sentinel(this as *mut __split_buffer_size_layout_7087, end);
    }
}

impl __split_buffer_c3e2 {
    #[inline]
    pub unsafe fn __destruct_at_end_false_type(
        this: *mut Self,
        __new_last: *mut pair_string_JsonValue,
        p2: false_type,
    ) {
        let mut end = __split_buffer_size_layout_b612::end(this as *mut __split_buffer_size_layout_b612);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits_allocator_pair_string_JsonValue::destroy_pair_string_JsonValue_0(
                *__split_buffer_size_layout_b612::__get_allocator(this as *mut __split_buffer_size_layout_b612),
                __to_address_pair_string_JsonValue(end),
            );
        }
        __split_buffer_size_layout_b612::__set_sentinel(this as *mut __split_buffer_size_layout_b612, end);
    }
}

impl __split_buffer_c3fb {
    #[inline]
    pub unsafe fn __destruct_at_end_false_type(
        this: *mut Self,
        __new_last: *mut pair_string_view_bool,
        p2: false_type,
    ) {
        let mut end = __split_buffer_size_layout_982e::end(this as *mut __split_buffer_size_layout_982e);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        end = __new_last;
        __split_buffer_size_layout_982e::__set_sentinel(this as *mut __split_buffer_size_layout_982e, end);
    }
}

impl __split_buffer_75cb {
    #[inline]
    pub unsafe fn __destruct_at_end_false_type(this: *mut Self, __new_last: *mut pair_string_view_i32, p2: false_type) {
        let mut end = __split_buffer_size_layout_5696::end(this as *mut __split_buffer_size_layout_5696);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        end = __new_last;
        __split_buffer_size_layout_5696::__set_sentinel(this as *mut __split_buffer_size_layout_5696, end);
    }
}

impl __split_buffer_8fcc {
    #[inline]
    pub unsafe fn __destruct_at_end_false_type(
        this: *mut Self,
        __new_last: *mut pair_string_view_Expression_ptr,
        p2: false_type,
    ) {
        let mut end = __split_buffer_size_layout_7290::end(this as *mut __split_buffer_size_layout_7290);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        end = __new_last;
        __split_buffer_size_layout_7290::__set_sentinel(this as *mut __split_buffer_size_layout_7290, end);
    }
}

impl __split_buffer_pair_u32_f64_9e20 {
    #[inline]
    pub unsafe fn __destruct_at_end_false_type(this: *mut Self, __new_last: *mut pair_u32_f64, p2: false_type) {
        let mut end = __split_buffer_size_layout_0165::end(this as *mut __split_buffer_size_layout_0165);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        end = __new_last;
        __split_buffer_size_layout_0165::__set_sentinel(this as *mut __split_buffer_size_layout_0165, end);
    }
}

impl __split_buffer_ProgramPtr_bd7f {
    #[inline]
    pub unsafe fn __destruct_at_end_false_type(this: *mut Self, __new_last: *mut ProgramPtr, p2: false_type) {
        let mut end = __split_buffer_size_layout_8845::end(this as *mut __split_buffer_size_layout_8845);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits_allocator_ProgramPtr::destroy_ProgramPtr_0(
                *__split_buffer_size_layout_8845::__get_allocator(this as *mut __split_buffer_size_layout_8845),
                __to_address_ProgramPtr(end),
            );
        }
        __split_buffer_size_layout_8845::__set_sentinel(this as *mut __split_buffer_size_layout_8845, end);
    }
}

impl __split_buffer_string_ptr_3201 {
    #[inline]
    pub unsafe fn __Cr___destruct_at_end_string_ptr_ptr_false_type_5c465(
        this: *mut Self,
        __new_last: *mut *mut string,
        p2: false_type,
    ) {
        let mut end =
            __split_buffer_pointer_layout_1e63::__Cr_end_b888b(this as *mut __split_buffer_pointer_layout_1e63);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        end = __new_last;
        __split_buffer_pointer_layout_1e63::__Cr___set_sentinel_string_ptr_ptr_effcc(
            this as *mut __split_buffer_pointer_layout_1e63,
            end,
        );
    }
}

impl __split_buffer_thread_2c8b {
    #[inline]
    pub unsafe fn __destruct_at_end_false_type(this: *mut Self, __new_last: *mut thread, p2: false_type) {
        let mut end = __split_buffer_size_layout_b7b8::end(this as *mut __split_buffer_size_layout_b7b8);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits_allocator_thread::destroy_thread_0(
                *__split_buffer_size_layout_b7b8::__get_allocator(this as *mut __split_buffer_size_layout_b7b8),
                __to_address_thread(end),
            );
        }
        __split_buffer_size_layout_b7b8::__set_sentinel(this as *mut __split_buffer_size_layout_b7b8, end);
    }
}

impl __split_buffer_7e43 {
    #[inline]
    pub unsafe fn __destruct_at_end_false_type(this: *mut Self, __new_last: *mut unique_ptr_Generator, p2: false_type) {
        let mut end = __split_buffer_size_layout_29ac::end(this as *mut __split_buffer_size_layout_29ac);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits_allocator_unique_ptr_Generator::destroy_unique_ptr_Generator_0(
                *__split_buffer_size_layout_29ac::__get_allocator(this as *mut __split_buffer_size_layout_29ac),
                __to_address_unique_ptr_Generator(end),
            );
        }
        __split_buffer_size_layout_29ac::__set_sentinel(this as *mut __split_buffer_size_layout_29ac, end);
    }
}

impl __split_buffer_26b7 {
    #[inline]
    pub unsafe fn __destruct_at_end_false_type(this: *mut Self, __new_last: *mut unique_ptr_Mutator, p2: false_type) {
        let mut end = __split_buffer_size_layout_e771::end(this as *mut __split_buffer_size_layout_e771);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits_allocator_unique_ptr_Mutator::destroy_unique_ptr_Mutator_0(
                *__split_buffer_size_layout_e771::__get_allocator(this as *mut __split_buffer_size_layout_e771),
                __to_address_unique_ptr_Mutator(end),
            );
        }
        __split_buffer_size_layout_e771::__set_sentinel(this as *mut __split_buffer_size_layout_e771, end);
    }
}

impl __split_buffer_65bc {
    #[inline]
    pub unsafe fn __destruct_at_end_false_type(this: *mut Self, __new_last: *mut unique_ptr_Reducer, p2: false_type) {
        let mut end = __split_buffer_size_layout_2a23::end(this as *mut __split_buffer_size_layout_2a23);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits_allocator_unique_ptr_Reducer::destroy_unique_ptr_Reducer_0(
                *__split_buffer_size_layout_2a23::__get_allocator(this as *mut __split_buffer_size_layout_2a23),
                __to_address_unique_ptr_Reducer(end),
            );
        }
        __split_buffer_size_layout_2a23::__set_sentinel(this as *mut __split_buffer_size_layout_2a23, end);
    }
}

impl __split_buffer_d768 {
    #[inline]
    pub unsafe fn __destruct_at_end_false_type(this: *mut Self, __new_last: *mut unique_ptr_Worker, p2: false_type) {
        let mut end = __split_buffer_size_layout_c8be::end(this as *mut __split_buffer_size_layout_c8be);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits_allocator_unique_ptr_Worker::destroy_unique_ptr_Worker_0(
                *__split_buffer_size_layout_c8be::__get_allocator(this as *mut __split_buffer_size_layout_c8be),
                __to_address_unique_ptr_Worker(end),
            );
        }
        __split_buffer_size_layout_c8be::__set_sentinel(this as *mut __split_buffer_size_layout_c8be, end);
    }
}

impl __split_buffer_055f {
    #[inline]
    pub unsafe fn __destruct_at_end_false_type(this: *mut Self, __new_last: *mut *mut vector_ArgSpec, p2: false_type) {
        let mut end = __split_buffer_pointer_layout_6586::end(this as *mut __split_buffer_pointer_layout_6586);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        end = __new_last;
        __split_buffer_pointer_layout_6586::__set_sentinel(this as *mut __split_buffer_pointer_layout_6586, end);
    }
}

impl __split_buffer_44aa {
    #[inline]
    pub unsafe fn __destruct_at_end_false_type(
        this: *mut Self,
        __new_last: *mut vector_Expression_ptr,
        p2: false_type,
    ) {
        let mut end = __split_buffer_size_layout_7b72::end(this as *mut __split_buffer_size_layout_7b72);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits_allocator_vector_Expression_ptr::destroy_vector_Expression_ptr_0(
                *__split_buffer_size_layout_7b72::__get_allocator(this as *mut __split_buffer_size_layout_7b72),
                __to_address_vector_Expression_ptr(end),
            );
        }
        __split_buffer_size_layout_7b72::__set_sentinel(this as *mut __split_buffer_size_layout_7b72, end);
    }
}

impl __split_buffer_f90e {
    #[inline]
    pub unsafe fn __destruct_at_end_false_type(
        this: *mut Self,
        __new_last: *mut *mut vector_Statement_ptr,
        p2: false_type,
    ) {
        let mut end = __split_buffer_size_layout_114d::end(this as *mut __split_buffer_size_layout_114d);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        end = __new_last;
        __split_buffer_size_layout_114d::__set_sentinel(this as *mut __split_buffer_size_layout_114d, end);
    }
}

impl __split_buffer_00c4 {
    #[inline]
    pub unsafe fn __destruct_at_end_false_type(this: *mut Self, __new_last: *mut vector_Statement_ptr, p2: false_type) {
        let mut end = __split_buffer_size_layout_5900::end(this as *mut __split_buffer_size_layout_5900);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits_allocator_vector_Statement_ptr::destroy_vector_Statement_ptr_0(
                *__split_buffer_size_layout_5900::__get_allocator(this as *mut __split_buffer_size_layout_5900),
                __to_address_vector_Statement_ptr(end),
            );
        }
        __split_buffer_size_layout_5900::__set_sentinel(this as *mut __split_buffer_size_layout_5900, end);
    }
}

impl __split_buffer_vector_usize_3f75 {
    #[inline]
    pub unsafe fn __destruct_at_end_false_type(this: *mut Self, __new_last: *mut vector_usize, p2: false_type) {
        let mut end = __split_buffer_size_layout_41bc::end(this as *mut __split_buffer_size_layout_41bc);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits_allocator_vector_usize::destroy_vector_usize_0(
                *__split_buffer_size_layout_41bc::__get_allocator(this as *mut __split_buffer_size_layout_41bc),
                __to_address_vector_usize(end),
            );
        }
        __split_buffer_size_layout_41bc::__set_sentinel(this as *mut __split_buffer_size_layout_41bc, end);
    }
}

impl __split_buffer_Accessor_f0ba {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, mut __cap: usize, __start: usize, __a: allocator_Accessor) {
        *(this as *mut __split_buffer_size_layout_0531) = __split_buffer_size_layout_0531::new(__a);
        if __cap > 0 {
            let allocation = __allocate_at_least_dbd8(
                __split_buffer_size_layout_0531::__get_allocator(this as *mut __split_buffer_size_layout_0531),
                __cap,
            );
            __split_buffer_size_layout_0531::__set_data(this as *mut __split_buffer_size_layout_0531, allocation.ptr);
            __cap = allocation.count;
        }
        let begin: *mut GenReturnOverride_Accessor =
            __split_buffer_size_layout_0531::__front_cap(this as *mut __split_buffer_size_layout_0531).add(__start);
        __split_buffer_size_layout_0531::__set_valid_range(this as *mut __split_buffer_size_layout_0531, begin, begin);
        __split_buffer_size_layout_0531::__set_capacity(this as *mut __split_buffer_size_layout_0531, __cap);
    }
}

impl __split_buffer_Candidate_73d0 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, mut __cap: usize, __start: usize, __a: allocator_Candidate) {
        *(this as *mut __split_buffer_size_layout_d14b) = __split_buffer_size_layout_d14b::new(__a);
        if __cap > 0 {
            let allocation = __allocate_at_least_9108(
                __split_buffer_size_layout_d14b::__get_allocator(this as *mut __split_buffer_size_layout_d14b),
                __cap,
            );
            __split_buffer_size_layout_d14b::__set_data(this as *mut __split_buffer_size_layout_d14b, allocation.ptr);
            __cap = allocation.count;
        }
        let begin: *mut CodeGen_BooleanMethodCall_Candidate =
            __split_buffer_size_layout_d14b::__front_cap(this as *mut __split_buffer_size_layout_d14b).add(__start);
        __split_buffer_size_layout_d14b::__set_valid_range(this as *mut __split_buffer_size_layout_d14b, begin, begin);
        __split_buffer_size_layout_d14b::__set_capacity(this as *mut __split_buffer_size_layout_d14b, __cap);
    }
}

impl __split_buffer_Receiver_bfb8 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, mut __cap: usize, __start: usize, __a: allocator_Receiver) {
        *(this as *mut __split_buffer_size_layout_88dc) = __split_buffer_size_layout_88dc::new(__a);
        if __cap > 0 {
            let allocation = __allocate_at_least_6544(
                __split_buffer_size_layout_88dc::__get_allocator(this as *mut __split_buffer_size_layout_88dc),
                __cap,
            );
            __split_buffer_size_layout_88dc::__set_data(this as *mut __split_buffer_size_layout_88dc, allocation.ptr);
            __cap = allocation.count;
        }
        let begin: *mut GenReturnOverride_Receiver =
            __split_buffer_size_layout_88dc::__front_cap(this as *mut __split_buffer_size_layout_88dc).add(__start);
        __split_buffer_size_layout_88dc::__set_valid_range(this as *mut __split_buffer_size_layout_88dc, begin, begin);
        __split_buffer_size_layout_88dc::__set_capacity(this as *mut __split_buffer_size_layout_88dc, __cap);
    }
}

impl __split_buffer_be98 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, mut __cap: usize, __start: usize, __a: allocator_const_ViewInfo_ptr) {
        *(this as *mut __split_buffer_size_layout_cc84) = __split_buffer_size_layout_cc84::new(__a);
        if __cap > 0 {
            let allocation = __allocate_at_least_1c06(
                __split_buffer_size_layout_cc84::__get_allocator(this as *mut __split_buffer_size_layout_cc84),
                __cap,
            );
            __split_buffer_size_layout_cc84::__set_data(this as *mut __split_buffer_size_layout_cc84, allocation.ptr);
            __cap = allocation.count;
        }
        let begin: *mut *const ViewInfo =
            __split_buffer_size_layout_cc84::__front_cap(this as *mut __split_buffer_size_layout_cc84).add(__start);
        __split_buffer_size_layout_cc84::__set_valid_range(this as *mut __split_buffer_size_layout_cc84, begin, begin);
        __split_buffer_size_layout_cc84::__set_capacity(this as *mut __split_buffer_size_layout_cc84, __cap);
    }
}

impl __split_buffer_d19a {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, mut __cap: usize, __start: usize, __a: allocator_const_BuiltinGlobal_ptr) {
        *(this as *mut __split_buffer_size_layout_010d) = __split_buffer_size_layout_010d::new(__a);
        if __cap > 0 {
            let allocation = __allocate_at_least_4e87(
                __split_buffer_size_layout_010d::__get_allocator(this as *mut __split_buffer_size_layout_010d),
                __cap,
            );
            __split_buffer_size_layout_010d::__set_data(this as *mut __split_buffer_size_layout_010d, allocation.ptr);
            __cap = allocation.count;
        }
        let begin: *mut *const BuiltinGlobal =
            __split_buffer_size_layout_010d::__front_cap(this as *mut __split_buffer_size_layout_010d).add(__start);
        __split_buffer_size_layout_010d::__set_valid_range(this as *mut __split_buffer_size_layout_010d, begin, begin);
        __split_buffer_size_layout_010d::__set_capacity(this as *mut __split_buffer_size_layout_010d, __cap);
    }
}

impl __split_buffer_b7eb {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, mut __cap: usize, __start: usize, __a: allocator_const_Component_ptr) {
        *(this as *mut __split_buffer_size_layout_9627) = __split_buffer_size_layout_9627::new(__a);
        if __cap > 0 {
            let allocation = __allocate_at_least_29cb(
                __split_buffer_size_layout_9627::__get_allocator(this as *mut __split_buffer_size_layout_9627),
                __cap,
            );
            __split_buffer_size_layout_9627::__set_data(this as *mut __split_buffer_size_layout_9627, allocation.ptr);
            __cap = allocation.count;
        }
        let begin: *mut *const Component =
            __split_buffer_size_layout_9627::__front_cap(this as *mut __split_buffer_size_layout_9627).add(__start);
        __split_buffer_size_layout_9627::__set_valid_range(this as *mut __split_buffer_size_layout_9627, begin, begin);
        __split_buffer_size_layout_9627::__set_capacity(this as *mut __split_buffer_size_layout_9627, __cap);
    }
}

impl __split_buffer_e069 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, mut __cap: usize, __start: usize, __a: allocator_const_KnownKey_ptr) {
        *(this as *mut __split_buffer_size_layout_9da5) = __split_buffer_size_layout_9da5::new(__a);
        if __cap > 0 {
            let allocation = __allocate_at_least_ad38(
                __split_buffer_size_layout_9da5::__get_allocator(this as *mut __split_buffer_size_layout_9da5),
                __cap,
            );
            __split_buffer_size_layout_9da5::__set_data(this as *mut __split_buffer_size_layout_9da5, allocation.ptr);
            __cap = allocation.count;
        }
        let begin: *mut *const KnownKey =
            __split_buffer_size_layout_9da5::__front_cap(this as *mut __split_buffer_size_layout_9da5).add(__start);
        __split_buffer_size_layout_9da5::__set_valid_range(this as *mut __split_buffer_size_layout_9da5, begin, begin);
        __split_buffer_size_layout_9da5::__set_capacity(this as *mut __split_buffer_size_layout_9da5, __cap);
    }
}

impl __split_buffer_a04a {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, mut __cap: usize, __start: usize, __a: allocator_const_PrivateName_ptr) {
        *(this as *mut __split_buffer_size_layout_1db3) = __split_buffer_size_layout_1db3::new(__a);
        if __cap > 0 {
            let allocation = __allocate_at_least_1f4d(
                __split_buffer_size_layout_1db3::__get_allocator(this as *mut __split_buffer_size_layout_1db3),
                __cap,
            );
            __split_buffer_size_layout_1db3::__set_data(this as *mut __split_buffer_size_layout_1db3, allocation.ptr);
            __cap = allocation.count;
        }
        let begin: *mut *const PrivateName =
            __split_buffer_size_layout_1db3::__front_cap(this as *mut __split_buffer_size_layout_1db3).add(__start);
        __split_buffer_size_layout_1db3::__set_valid_range(this as *mut __split_buffer_size_layout_1db3, begin, begin);
        __split_buffer_size_layout_1db3::__set_capacity(this as *mut __split_buffer_size_layout_1db3, __cap);
    }
}

impl __split_buffer_01ce {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, mut __cap: usize, __start: usize, __a: allocator_const_Program_ptr) {
        *(this as *mut __split_buffer_size_layout_285a) = __split_buffer_size_layout_285a::new(__a);
        if __cap > 0 {
            let allocation = __allocate_at_least_0e99(
                __split_buffer_size_layout_285a::__get_allocator(this as *mut __split_buffer_size_layout_285a),
                __cap,
            );
            __split_buffer_size_layout_285a::__set_data(this as *mut __split_buffer_size_layout_285a, allocation.ptr);
            __cap = allocation.count;
        }
        let begin: *mut *const Program =
            __split_buffer_size_layout_285a::__front_cap(this as *mut __split_buffer_size_layout_285a).add(__start);
        __split_buffer_size_layout_285a::__set_valid_range(this as *mut __split_buffer_size_layout_285a, begin, begin);
        __split_buffer_size_layout_285a::__set_capacity(this as *mut __split_buffer_size_layout_285a, __cap);
    }
}

impl __split_buffer_9d20 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, mut __cap: usize, __start: usize, __a: allocator_const_Variable_ptr) {
        *(this as *mut __split_buffer_size_layout_66ed) = __split_buffer_size_layout_66ed::new(__a);
        if __cap > 0 {
            let allocation = __allocate_at_least_d92e(
                __split_buffer_size_layout_66ed::__get_allocator(this as *mut __split_buffer_size_layout_66ed),
                __cap,
            );
            __split_buffer_size_layout_66ed::__set_data(this as *mut __split_buffer_size_layout_66ed, allocation.ptr);
            __cap = allocation.count;
        }
        let begin: *mut *const Variable =
            __split_buffer_size_layout_66ed::__front_cap(this as *mut __split_buffer_size_layout_66ed).add(__start);
        __split_buffer_size_layout_66ed::__set_valid_range(this as *mut __split_buffer_size_layout_66ed, begin, begin);
        __split_buffer_size_layout_66ed::__set_capacity(this as *mut __split_buffer_size_layout_66ed, __cap);
    }
}

impl __split_buffer_Slot_516e {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, mut __cap: usize, __start: usize, __a: __Cr_allocator_Slot_906d2) {
        *(this as *mut __split_buffer_size_layout_5c62) = __split_buffer_size_layout_5c62::new(__a);
        if __cap > 0 {
            let allocation = __allocate_at_least_allocator_Slot_7bde(
                __split_buffer_size_layout_5c62::__get_allocator(this as *mut __split_buffer_size_layout_5c62),
                __cap,
            );
            __split_buffer_size_layout_5c62::__set_data(this as *mut __split_buffer_size_layout_5c62, allocation.ptr);
            __cap = allocation.count;
        }
        let begin: *mut ExpressionSimplifier_Slot =
            __split_buffer_size_layout_5c62::__front_cap(this as *mut __split_buffer_size_layout_5c62).add(__start);
        __split_buffer_size_layout_5c62::__set_valid_range(this as *mut __split_buffer_size_layout_5c62, begin, begin);
        __split_buffer_size_layout_5c62::__set_capacity(this as *mut __split_buffer_size_layout_5c62, __cap);
    }
}

impl __split_buffer_Hit_883f {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, mut __cap: usize, __start: usize, __a: allocator_Hit) {
        *(this as *mut __split_buffer_size_layout_54be) = __split_buffer_size_layout_54be::new(__a);
        if __cap > 0 {
            let allocation = __allocate_at_least_allocator_Hit_dab2(
                __split_buffer_size_layout_54be::__get_allocator(this as *mut __split_buffer_size_layout_54be),
                __cap,
            );
            __split_buffer_size_layout_54be::__set_data(this as *mut __split_buffer_size_layout_54be, allocation.ptr);
            __cap = allocation.count;
        }
        let begin: *mut Hit =
            __split_buffer_size_layout_54be::__front_cap(this as *mut __split_buffer_size_layout_54be).add(__start);
        __split_buffer_size_layout_54be::__set_valid_range(this as *mut __split_buffer_size_layout_54be, begin, begin);
        __split_buffer_size_layout_54be::__set_capacity(this as *mut __split_buffer_size_layout_54be, __cap);
    }
}

impl __split_buffer_HostObject_4fb2 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, mut __cap: usize, __start: usize, __a: allocator_HostObject) {
        *(this as *mut __split_buffer_size_layout_9cc0) = __split_buffer_size_layout_9cc0::new(__a);
        if __cap > 0 {
            let allocation = __allocate_at_least_1932(
                __split_buffer_size_layout_9cc0::__get_allocator(this as *mut __split_buffer_size_layout_9cc0),
                __cap,
            );
            __split_buffer_size_layout_9cc0::__set_data(this as *mut __split_buffer_size_layout_9cc0, allocation.ptr);
            __cap = allocation.count;
        }
        let begin: *mut HostObject =
            __split_buffer_size_layout_9cc0::__front_cap(this as *mut __split_buffer_size_layout_9cc0).add(__start);
        __split_buffer_size_layout_9cc0::__set_valid_range(this as *mut __split_buffer_size_layout_9cc0, begin, begin);
        __split_buffer_size_layout_9cc0::__set_capacity(this as *mut __split_buffer_size_layout_9cc0, __cap);
    }
}

impl __split_buffer_Param_3352 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, mut __cap: usize, __start: usize, __a: allocator_Param) {
        *(this as *mut __split_buffer_size_layout_d8f2) = __split_buffer_size_layout_d8f2::new(__a);
        if __cap > 0 {
            let allocation = __allocate_at_least_allocator_Param_1d56(
                __split_buffer_size_layout_d8f2::__get_allocator(this as *mut __split_buffer_size_layout_d8f2),
                __cap,
            );
            __split_buffer_size_layout_d8f2::__set_data(this as *mut __split_buffer_size_layout_d8f2, allocation.ptr);
            __cap = allocation.count;
        }
        let begin: *mut Param =
            __split_buffer_size_layout_d8f2::__front_cap(this as *mut __split_buffer_size_layout_d8f2).add(__start);
        __split_buffer_size_layout_d8f2::__set_valid_range(this as *mut __split_buffer_size_layout_d8f2, begin, begin);
        __split_buffer_size_layout_d8f2::__set_capacity(this as *mut __split_buffer_size_layout_d8f2, __cap);
    }
}

impl __split_buffer_Entry_be79 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, mut __cap: usize, __start: usize, __a: allocator_Entry) {
        *(this as *mut __split_buffer_size_layout_916b) = __split_buffer_size_layout_916b::new(__a);
        if __cap > 0 {
            let allocation = __allocate_at_least_allocator_Entry_6a71(
                __split_buffer_size_layout_916b::__get_allocator(this as *mut __split_buffer_size_layout_916b),
                __cap,
            );
            __split_buffer_size_layout_916b::__set_data(this as *mut __split_buffer_size_layout_916b, allocation.ptr);
            __cap = allocation.count;
        }
        let begin: *mut RarityState_Entry =
            __split_buffer_size_layout_916b::__front_cap(this as *mut __split_buffer_size_layout_916b).add(__start);
        __split_buffer_size_layout_916b::__set_valid_range(this as *mut __split_buffer_size_layout_916b, begin, begin);
        __split_buffer_size_layout_916b::__set_capacity(this as *mut __split_buffer_size_layout_916b, __cap);
    }
}

impl __split_buffer_Rule_a08e {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, mut __cap: usize, __start: usize, __a: allocator_Rule) {
        *(this as *mut __split_buffer_size_layout_adc0) = __split_buffer_size_layout_adc0::new(__a);
        if __cap > 0 {
            let allocation = __allocate_at_least_allocator_Rule_6e8e(
                __split_buffer_size_layout_adc0::__get_allocator(this as *mut __split_buffer_size_layout_adc0),
                __cap,
            );
            __split_buffer_size_layout_adc0::__set_data(this as *mut __split_buffer_size_layout_adc0, allocation.ptr);
            __cap = allocation.count;
        }
        let begin: *mut Rule =
            __split_buffer_size_layout_adc0::__front_cap(this as *mut __split_buffer_size_layout_adc0).add(__start);
        __split_buffer_size_layout_adc0::__set_valid_range(this as *mut __split_buffer_size_layout_adc0, begin, begin);
        __split_buffer_size_layout_adc0::__set_capacity(this as *mut __split_buffer_size_layout_adc0, __cap);
    }
}

impl __split_buffer_ViewInfo_b169 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, mut __cap: usize, __start: usize, __a: allocator_ViewInfo) {
        *(this as *mut __split_buffer_size_layout_a088) = __split_buffer_size_layout_a088::new(__a);
        if __cap > 0 {
            let allocation = __allocate_at_least_3642(
                __split_buffer_size_layout_a088::__get_allocator(this as *mut __split_buffer_size_layout_a088),
                __cap,
            );
            __split_buffer_size_layout_a088::__set_data(this as *mut __split_buffer_size_layout_a088, allocation.ptr);
            __cap = allocation.count;
        }
        let begin: *mut ViewInfo =
            __split_buffer_size_layout_a088::__front_cap(this as *mut __split_buffer_size_layout_a088).add(__start);
        __split_buffer_size_layout_a088::__set_valid_range(this as *mut __split_buffer_size_layout_a088, begin, begin);
        __split_buffer_size_layout_a088::__set_capacity(this as *mut __split_buffer_size_layout_a088, __cap);
    }
}

impl __split_buffer_Global_758d {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, mut __cap: usize, __start: usize, __a: allocator_Global) {
        *(this as *mut __split_buffer_size_layout_c23a) = __split_buffer_size_layout_c23a::new(__a);
        if __cap > 0 {
            let allocation = __allocate_at_least_allocator_Global_4994(
                __split_buffer_size_layout_c23a::__get_allocator(this as *mut __split_buffer_size_layout_c23a),
                __cap,
            );
            __split_buffer_size_layout_c23a::__set_data(this as *mut __split_buffer_size_layout_c23a, allocation.ptr);
            __cap = allocation.count;
        }
        let begin: *mut WasmBuilder_Global =
            __split_buffer_size_layout_c23a::__front_cap(this as *mut __split_buffer_size_layout_c23a).add(__start);
        __split_buffer_size_layout_c23a::__set_valid_range(this as *mut __split_buffer_size_layout_c23a, begin, begin);
        __split_buffer_size_layout_c23a::__set_capacity(this as *mut __split_buffer_size_layout_c23a, __cap);
    }
}

impl __split_buffer_MemberSlot_d1a3 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, mut __cap: usize, __start: usize, __a: allocator_MemberSlot) {
        *(this as *mut __split_buffer_size_layout_74ff) = __split_buffer_size_layout_74ff::new(__a);
        if __cap > 0 {
            let allocation = __allocate_at_least_9707(
                __split_buffer_size_layout_74ff::__get_allocator(this as *mut __split_buffer_size_layout_74ff),
                __cap,
            );
            __split_buffer_size_layout_74ff::__set_data(this as *mut __split_buffer_size_layout_74ff, allocation.ptr);
            __cap = allocation.count;
        }
        let begin: *mut Builder_MemberSlot =
            __split_buffer_size_layout_74ff::__front_cap(this as *mut __split_buffer_size_layout_74ff).add(__start);
        __split_buffer_size_layout_74ff::__set_valid_range(this as *mut __split_buffer_size_layout_74ff, begin, begin);
        __split_buffer_size_layout_74ff::__set_capacity(this as *mut __split_buffer_size_layout_74ff, __cap);
    }
}

impl __split_buffer_Slot_83f8 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, mut __cap: usize, __start: usize, __a: __Cr_allocator_Slot_d3b06) {
        *(this as *mut __split_buffer_size_layout_2d31) = __split_buffer_size_layout_2d31::new(__a);
        if __cap > 0 {
            let allocation = __allocate_at_least_allocator_Slot_d762(
                __split_buffer_size_layout_2d31::__get_allocator(this as *mut __split_buffer_size_layout_2d31),
                __cap,
            );
            __split_buffer_size_layout_2d31::__set_data(this as *mut __split_buffer_size_layout_2d31, allocation.ptr);
            __cap = allocation.count;
        }
        let begin: *mut Builder_Slot =
            __split_buffer_size_layout_2d31::__front_cap(this as *mut __split_buffer_size_layout_2d31).add(__start);
        __split_buffer_size_layout_2d31::__set_valid_range(this as *mut __split_buffer_size_layout_2d31, begin, begin);
        __split_buffer_size_layout_2d31::__set_capacity(this as *mut __split_buffer_size_layout_2d31, __cap);
    }
}

impl __split_buffer_BuiltinFunction_54f8 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, mut __cap: usize, __start: usize, __a: allocator_BuiltinFunction) {
        *(this as *mut __split_buffer_size_layout_ece6) = __split_buffer_size_layout_ece6::new(__a);
        if __cap > 0 {
            let allocation = __allocate_at_least_e208(
                __split_buffer_size_layout_ece6::__get_allocator(this as *mut __split_buffer_size_layout_ece6),
                __cap,
            );
            __split_buffer_size_layout_ece6::__set_data(this as *mut __split_buffer_size_layout_ece6, allocation.ptr);
            __cap = allocation.count;
        }
        let begin: *mut BuiltinFunction =
            __split_buffer_size_layout_ece6::__front_cap(this as *mut __split_buffer_size_layout_ece6).add(__start);
        __split_buffer_size_layout_ece6::__set_valid_range(this as *mut __split_buffer_size_layout_ece6, begin, begin);
        __split_buffer_size_layout_ece6::__set_capacity(this as *mut __split_buffer_size_layout_ece6, __cap);
    }
}

impl __split_buffer_BuiltinGlobal_40b5 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, mut __cap: usize, __start: usize, __a: allocator_BuiltinGlobal) {
        *(this as *mut __split_buffer_size_layout_ac33) = __split_buffer_size_layout_ac33::new(__a);
        if __cap > 0 {
            let allocation = __allocate_at_least_7c43(
                __split_buffer_size_layout_ac33::__get_allocator(this as *mut __split_buffer_size_layout_ac33),
                __cap,
            );
            __split_buffer_size_layout_ac33::__set_data(this as *mut __split_buffer_size_layout_ac33, allocation.ptr);
            __cap = allocation.count;
        }
        let begin: *mut BuiltinGlobal =
            __split_buffer_size_layout_ac33::__front_cap(this as *mut __split_buffer_size_layout_ac33).add(__start);
        __split_buffer_size_layout_ac33::__set_valid_range(this as *mut __split_buffer_size_layout_ac33, begin, begin);
        __split_buffer_size_layout_ac33::__set_capacity(this as *mut __split_buffer_size_layout_ac33, __cap);
    }
}

impl __split_buffer_BuiltinType_b7db {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, mut __cap: usize, __start: usize, __a: allocator_BuiltinType) {
        *(this as *mut __split_buffer_size_layout_7f9a) = __split_buffer_size_layout_7f9a::new(__a);
        if __cap > 0 {
            let allocation = __allocate_at_least_2ac1(
                __split_buffer_size_layout_7f9a::__get_allocator(this as *mut __split_buffer_size_layout_7f9a),
                __cap,
            );
            __split_buffer_size_layout_7f9a::__set_data(this as *mut __split_buffer_size_layout_7f9a, allocation.ptr);
            __cap = allocation.count;
        }
        let begin: *mut BuiltinType =
            __split_buffer_size_layout_7f9a::__front_cap(this as *mut __split_buffer_size_layout_7f9a).add(__start);
        __split_buffer_size_layout_7f9a::__set_valid_range(this as *mut __split_buffer_size_layout_7f9a, begin, begin);
        __split_buffer_size_layout_7f9a::__set_capacity(this as *mut __split_buffer_size_layout_7f9a, __cap);
    }
}

impl __split_buffer_CaptureTrigger_69c2 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, mut __cap: usize, __start: usize, __a: allocator_CaptureTrigger) {
        *(this as *mut __split_buffer_size_layout_8342) = __split_buffer_size_layout_8342::new(__a);
        if __cap > 0 {
            let allocation = __allocate_at_least_ccb9(
                __split_buffer_size_layout_8342::__get_allocator(this as *mut __split_buffer_size_layout_8342),
                __cap,
            );
            __split_buffer_size_layout_8342::__set_data(this as *mut __split_buffer_size_layout_8342, allocation.ptr);
            __cap = allocation.count;
        }
        let begin: *mut CaptureTrigger =
            __split_buffer_size_layout_8342::__front_cap(this as *mut __split_buffer_size_layout_8342).add(__start);
        __split_buffer_size_layout_8342::__set_valid_range(this as *mut __split_buffer_size_layout_8342, begin, begin);
        __split_buffer_size_layout_8342::__set_capacity(this as *mut __split_buffer_size_layout_8342, __cap);
    }
}

impl __split_buffer_Member_ecce {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, mut __cap: usize, __start: usize, __a: allocator_Member) {
        *(this as *mut __split_buffer_size_layout_e214) = __split_buffer_size_layout_e214::new(__a);
        if __cap > 0 {
            let allocation = __allocate_at_least_allocator_Member_8514(
                __split_buffer_size_layout_e214::__get_allocator(this as *mut __split_buffer_size_layout_e214),
                __cap,
            );
            __split_buffer_size_layout_e214::__set_data(this as *mut __split_buffer_size_layout_e214, allocation.ptr);
            __cap = allocation.count;
        }
        let begin: *mut ClassMemberPlan_Member =
            __split_buffer_size_layout_e214::__front_cap(this as *mut __split_buffer_size_layout_e214).add(__start);
        __split_buffer_size_layout_e214::__set_valid_range(this as *mut __split_buffer_size_layout_e214, begin, begin);
        __split_buffer_size_layout_e214::__set_capacity(this as *mut __split_buffer_size_layout_e214, __cap);
    }
}

impl __split_buffer_Region_4f05 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, mut __cap: usize, __start: usize, __a: allocator_Region) {
        *(this as *mut __split_buffer_size_layout_8802) = __split_buffer_size_layout_8802::new(__a);
        if __cap > 0 {
            let allocation = __allocate_at_least_allocator_Region_9199(
                __split_buffer_size_layout_8802::__get_allocator(this as *mut __split_buffer_size_layout_8802),
                __cap,
            );
            __split_buffer_size_layout_8802::__set_data(this as *mut __split_buffer_size_layout_8802, allocation.ptr);
            __cap = allocation.count;
        }
        let begin: *mut CoverageMap_Region =
            __split_buffer_size_layout_8802::__front_cap(this as *mut __split_buffer_size_layout_8802).add(__start);
        __split_buffer_size_layout_8802::__set_valid_range(this as *mut __split_buffer_size_layout_8802, begin, begin);
        __split_buffer_size_layout_8802::__set_capacity(this as *mut __split_buffer_size_layout_8802, __cap);
    }
}

impl __split_buffer_WatchRun_88fc {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, mut __cap: usize, __start: usize, __a: allocator_WatchRun) {
        *(this as *mut __split_buffer_size_layout_14d6) = __split_buffer_size_layout_14d6::new(__a);
        if __cap > 0 {
            let allocation = __allocate_at_least_7faf(
                __split_buffer_size_layout_14d6::__get_allocator(this as *mut __split_buffer_size_layout_14d6),
                __cap,
            );
            __split_buffer_size_layout_14d6::__set_data(this as *mut __split_buffer_size_layout_14d6, allocation.ptr);
            __cap = allocation.count;
        }
        let begin: *mut CoverageMap_WatchRun =
            __split_buffer_size_layout_14d6::__front_cap(this as *mut __split_buffer_size_layout_14d6).add(__start);
        __split_buffer_size_layout_14d6::__set_valid_range(this as *mut __split_buffer_size_layout_14d6, begin, begin);
        __split_buffer_size_layout_14d6::__set_capacity(this as *mut __split_buffer_size_layout_14d6, __cap);
    }
}

impl __split_buffer_DiscoveredApi_90db {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, mut __cap: usize, __start: usize, __a: allocator_DiscoveredApi) {
        *(this as *mut __split_buffer_size_layout_5f45) = __split_buffer_size_layout_5f45::new(__a);
        if __cap > 0 {
            let allocation = __allocate_at_least_e268(
                __split_buffer_size_layout_5f45::__get_allocator(this as *mut __split_buffer_size_layout_5f45),
                __cap,
            );
            __split_buffer_size_layout_5f45::__set_data(this as *mut __split_buffer_size_layout_5f45, allocation.ptr);
            __cap = allocation.count;
        }
        let begin: *mut DiscoveredApi =
            __split_buffer_size_layout_5f45::__front_cap(this as *mut __split_buffer_size_layout_5f45).add(__start);
        __split_buffer_size_layout_5f45::__set_valid_range(this as *mut __split_buffer_size_layout_5f45, begin, begin);
        __split_buffer_size_layout_5f45::__set_capacity(this as *mut __split_buffer_size_layout_5f45, __cap);
    }
}

impl __split_buffer_DiscoveredMember_74e2 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, mut __cap: usize, __start: usize, __a: allocator_DiscoveredMember) {
        *(this as *mut __split_buffer_size_layout_eda0) = __split_buffer_size_layout_eda0::new(__a);
        if __cap > 0 {
            let allocation = __allocate_at_least_c778(
                __split_buffer_size_layout_eda0::__get_allocator(this as *mut __split_buffer_size_layout_eda0),
                __cap,
            );
            __split_buffer_size_layout_eda0::__set_data(this as *mut __split_buffer_size_layout_eda0, allocation.ptr);
            __cap = allocation.count;
        }
        let begin: *mut DiscoveredMember =
            __split_buffer_size_layout_eda0::__front_cap(this as *mut __split_buffer_size_layout_eda0).add(__start);
        __split_buffer_size_layout_eda0::__set_valid_range(this as *mut __split_buffer_size_layout_eda0, begin, begin);
        __split_buffer_size_layout_eda0::__set_capacity(this as *mut __split_buffer_size_layout_eda0, __cap);
    }
}

impl __split_buffer_EnumList_8202 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, mut __cap: usize, __start: usize, __a: allocator_EnumList) {
        *(this as *mut __split_buffer_size_layout_fee3) = __split_buffer_size_layout_fee3::new(__a);
        if __cap > 0 {
            let allocation = __allocate_at_least_651a(
                __split_buffer_size_layout_fee3::__get_allocator(this as *mut __split_buffer_size_layout_fee3),
                __cap,
            );
            __split_buffer_size_layout_fee3::__set_data(this as *mut __split_buffer_size_layout_fee3, allocation.ptr);
            __cap = allocation.count;
        }
        let begin: *mut EnumList =
            __split_buffer_size_layout_fee3::__front_cap(this as *mut __split_buffer_size_layout_fee3).add(__start);
        __split_buffer_size_layout_fee3::__set_valid_range(this as *mut __split_buffer_size_layout_fee3, begin, begin);
        __split_buffer_size_layout_fee3::__set_capacity(this as *mut __split_buffer_size_layout_fee3, __cap);
    }
}

impl __split_buffer_484a {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, mut __cap: usize, __start: usize, __a: allocator_DiscoveredSignatureEntry) {
        *(this as *mut __split_buffer_size_layout_4d7e) = __split_buffer_size_layout_4d7e::new(__a);
        if __cap > 0 {
            let allocation = __allocate_at_least_e522(
                __split_buffer_size_layout_4d7e::__get_allocator(this as *mut __split_buffer_size_layout_4d7e),
                __cap,
            );
            __split_buffer_size_layout_4d7e::__set_data(this as *mut __split_buffer_size_layout_4d7e, allocation.ptr);
            __cap = allocation.count;
        }
        let begin: *mut Environment_DiscoveredSignatureEntry =
            __split_buffer_size_layout_4d7e::__front_cap(this as *mut __split_buffer_size_layout_4d7e).add(__start);
        __split_buffer_size_layout_4d7e::__set_valid_range(this as *mut __split_buffer_size_layout_4d7e, begin, begin);
        __split_buffer_size_layout_4d7e::__set_capacity(this as *mut __split_buffer_size_layout_4d7e, __cap);
    }
}

impl __split_buffer_ExploreArg_21f7 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, mut __cap: usize, __start: usize, __a: allocator_ExploreArg) {
        *(this as *mut __split_buffer_size_layout_6685) = __split_buffer_size_layout_6685::new(__a);
        if __cap > 0 {
            let allocation = __allocate_at_least_ec1d(
                __split_buffer_size_layout_6685::__get_allocator(this as *mut __split_buffer_size_layout_6685),
                __cap,
            );
            __split_buffer_size_layout_6685::__set_data(this as *mut __split_buffer_size_layout_6685, allocation.ptr);
            __cap = allocation.count;
        }
        let begin: *mut ExploreArg =
            __split_buffer_size_layout_6685::__front_cap(this as *mut __split_buffer_size_layout_6685).add(__start);
        __split_buffer_size_layout_6685::__set_valid_range(this as *mut __split_buffer_size_layout_6685, begin, begin);
        __split_buffer_size_layout_6685::__set_capacity(this as *mut __split_buffer_size_layout_6685, __cap);
    }
}

impl __split_buffer_ExploreProbe_039b {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, mut __cap: usize, __start: usize, __a: allocator_ExploreProbe) {
        *(this as *mut __split_buffer_size_layout_42d0) = __split_buffer_size_layout_42d0::new(__a);
        if __cap > 0 {
            let allocation = __allocate_at_least_401b(
                __split_buffer_size_layout_42d0::__get_allocator(this as *mut __split_buffer_size_layout_42d0),
                __cap,
            );
            __split_buffer_size_layout_42d0::__set_data(this as *mut __split_buffer_size_layout_42d0, allocation.ptr);
            __cap = allocation.count;
        }
        let begin: *mut ExploreProbe =
            __split_buffer_size_layout_42d0::__front_cap(this as *mut __split_buffer_size_layout_42d0).add(__start);
        __split_buffer_size_layout_42d0::__set_valid_range(this as *mut __split_buffer_size_layout_42d0, begin, begin);
        __split_buffer_size_layout_42d0::__set_capacity(this as *mut __split_buffer_size_layout_42d0, __cap);
    }
}

impl __split_buffer_TargetFlagEntry_6e3e {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, mut __cap: usize, __start: usize, __a: allocator_TargetFlagEntry) {
        *(this as *mut __split_buffer_size_layout_750e) = __split_buffer_size_layout_750e::new(__a);
        if __cap > 0 {
            let allocation = __allocate_at_least_017b(
                __split_buffer_size_layout_750e::__get_allocator(this as *mut __split_buffer_size_layout_750e),
                __cap,
            );
            __split_buffer_size_layout_750e::__set_data(this as *mut __split_buffer_size_layout_750e, allocation.ptr);
            __cap = allocation.count;
        }
        let begin: *mut Fuzzer_TargetFlagEntry =
            __split_buffer_size_layout_750e::__front_cap(this as *mut __split_buffer_size_layout_750e).add(__start);
        __split_buffer_size_layout_750e::__set_valid_range(this as *mut __split_buffer_size_layout_750e, begin, begin);
        __split_buffer_size_layout_750e::__set_capacity(this as *mut __split_buffer_size_layout_750e, __cap);
    }
}

impl __split_buffer_GenContext_90cf {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, mut __cap: usize, __start: usize, __a: allocator_GenContext) {
        *(this as *mut __split_buffer_size_layout_4347) = __split_buffer_size_layout_4347::new(__a);
        if __cap > 0 {
            let allocation = __allocate_at_least_e130(
                __split_buffer_size_layout_4347::__get_allocator(this as *mut __split_buffer_size_layout_4347),
                __cap,
            );
            __split_buffer_size_layout_4347::__set_data(this as *mut __split_buffer_size_layout_4347, allocation.ptr);
            __cap = allocation.count;
        }
        let begin: *mut GenContext =
            __split_buffer_size_layout_4347::__front_cap(this as *mut __split_buffer_size_layout_4347).add(__start);
        __split_buffer_size_layout_4347::__set_valid_range(this as *mut __split_buffer_size_layout_4347, begin, begin);
        __split_buffer_size_layout_4347::__set_capacity(this as *mut __split_buffer_size_layout_4347, __cap);
    }
}

impl __split_buffer_Generator_ptr_6cab {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, mut __cap: usize, __start: usize, __a: allocator_Generator_ptr) {
        *(this as *mut __split_buffer_size_layout_0377) = __split_buffer_size_layout_0377::new(__a);
        if __cap > 0 {
            let allocation = __allocate_at_least_ca6c(
                __split_buffer_size_layout_0377::__get_allocator(this as *mut __split_buffer_size_layout_0377),
                __cap,
            );
            __split_buffer_size_layout_0377::__set_data(this as *mut __split_buffer_size_layout_0377, allocation.ptr);
            __cap = allocation.count;
        }
        let begin: *mut *mut Generator =
            __split_buffer_size_layout_0377::__front_cap(this as *mut __split_buffer_size_layout_0377).add(__start);
        __split_buffer_size_layout_0377::__set_valid_range(this as *mut __split_buffer_size_layout_0377, begin, begin);
        __split_buffer_size_layout_0377::__set_capacity(this as *mut __split_buffer_size_layout_0377, __cap);
    }
}

impl __split_buffer_JsType_b5a1 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, mut __cap: usize, __start: usize, __a: allocator_JsType) {
        *(this as *mut __split_buffer_size_layout_344a) = __split_buffer_size_layout_344a::new(__a);
        if __cap > 0 {
            let allocation = __allocate_at_least_allocator_JsType_8206(
                __split_buffer_size_layout_344a::__get_allocator(this as *mut __split_buffer_size_layout_344a),
                __cap,
            );
            __split_buffer_size_layout_344a::__set_data(this as *mut __split_buffer_size_layout_344a, allocation.ptr);
            __cap = allocation.count;
        }
        let begin: *mut JsType =
            __split_buffer_size_layout_344a::__front_cap(this as *mut __split_buffer_size_layout_344a).add(__start);
        __split_buffer_size_layout_344a::__set_valid_range(this as *mut __split_buffer_size_layout_344a, begin, begin);
        __split_buffer_size_layout_344a::__set_capacity(this as *mut __split_buffer_size_layout_344a, __cap);
    }
}

impl __split_buffer_JsonValue_8b83 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, mut __cap: usize, __start: usize, __a: allocator_JsonValue) {
        *(this as *mut __split_buffer_size_layout_9c88) = __split_buffer_size_layout_9c88::new(__a);
        if __cap > 0 {
            let allocation = __allocate_at_least_acf9(
                __split_buffer_size_layout_9c88::__get_allocator(this as *mut __split_buffer_size_layout_9c88),
                __cap,
            );
            __split_buffer_size_layout_9c88::__set_data(this as *mut __split_buffer_size_layout_9c88, allocation.ptr);
            __cap = allocation.count;
        }
        let begin: *mut JsonValue =
            __split_buffer_size_layout_9c88::__front_cap(this as *mut __split_buffer_size_layout_9c88).add(__start);
        __split_buffer_size_layout_9c88::__set_valid_range(this as *mut __split_buffer_size_layout_9c88, begin, begin);
        __split_buffer_size_layout_9c88::__set_capacity(this as *mut __split_buffer_size_layout_9c88, __cap);
    }
}

impl __split_buffer_KnownKey_751b {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, mut __cap: usize, __start: usize, __a: allocator_KnownKey) {
        *(this as *mut __split_buffer_size_layout_a836) = __split_buffer_size_layout_a836::new(__a);
        if __cap > 0 {
            let allocation = __allocate_at_least_d0e5(
                __split_buffer_size_layout_a836::__get_allocator(this as *mut __split_buffer_size_layout_a836),
                __cap,
            );
            __split_buffer_size_layout_a836::__set_data(this as *mut __split_buffer_size_layout_a836, allocation.ptr);
            __cap = allocation.count;
        }
        let begin: *mut KnownKey =
            __split_buffer_size_layout_a836::__front_cap(this as *mut __split_buffer_size_layout_a836).add(__start);
        __split_buffer_size_layout_a836::__set_valid_range(this as *mut __split_buffer_size_layout_a836, begin, begin);
        __split_buffer_size_layout_a836::__set_capacity(this as *mut __split_buffer_size_layout_a836, __cap);
    }
}

impl __split_buffer_Mutator_ptr_aa2e {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, mut __cap: usize, __start: usize, __a: allocator_Mutator_ptr) {
        *(this as *mut __split_buffer_size_layout_f287) = __split_buffer_size_layout_f287::new(__a);
        if __cap > 0 {
            let allocation = __allocate_at_least_e9d9(
                __split_buffer_size_layout_f287::__get_allocator(this as *mut __split_buffer_size_layout_f287),
                __cap,
            );
            __split_buffer_size_layout_f287::__set_data(this as *mut __split_buffer_size_layout_f287, allocation.ptr);
            __cap = allocation.count;
        }
        let begin: *mut *mut Mutator =
            __split_buffer_size_layout_f287::__front_cap(this as *mut __split_buffer_size_layout_f287).add(__start);
        __split_buffer_size_layout_f287::__set_valid_range(this as *mut __split_buffer_size_layout_f287, begin, begin);
        __split_buffer_size_layout_f287::__set_capacity(this as *mut __split_buffer_size_layout_f287, __cap);
    }
}

impl __split_buffer_OptionsBag_a354 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, mut __cap: usize, __start: usize, __a: allocator_OptionsBag) {
        *(this as *mut __split_buffer_size_layout_dd37) = __split_buffer_size_layout_dd37::new(__a);
        if __cap > 0 {
            let allocation = __allocate_at_least_f3bd(
                __split_buffer_size_layout_dd37::__get_allocator(this as *mut __split_buffer_size_layout_dd37),
                __cap,
            );
            __split_buffer_size_layout_dd37::__set_data(this as *mut __split_buffer_size_layout_dd37, allocation.ptr);
            __cap = allocation.count;
        }
        let begin: *mut OptionsBag =
            __split_buffer_size_layout_dd37::__front_cap(this as *mut __split_buffer_size_layout_dd37).add(__start);
        __split_buffer_size_layout_dd37::__set_valid_range(this as *mut __split_buffer_size_layout_dd37, begin, begin);
        __split_buffer_size_layout_dd37::__set_capacity(this as *mut __split_buffer_size_layout_dd37, __cap);
    }
}

impl __split_buffer_PrivateName_161a {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, mut __cap: usize, __start: usize, __a: allocator_PrivateName) {
        *(this as *mut __split_buffer_size_layout_d69d) = __split_buffer_size_layout_d69d::new(__a);
        if __cap > 0 {
            let allocation = __allocate_at_least_0b4a(
                __split_buffer_size_layout_d69d::__get_allocator(this as *mut __split_buffer_size_layout_d69d),
                __cap,
            );
            __split_buffer_size_layout_d69d::__set_data(this as *mut __split_buffer_size_layout_d69d, allocation.ptr);
            __cap = allocation.count;
        }
        let begin: *mut PrivateName =
            __split_buffer_size_layout_d69d::__front_cap(this as *mut __split_buffer_size_layout_d69d).add(__start);
        __split_buffer_size_layout_d69d::__set_valid_range(this as *mut __split_buffer_size_layout_d69d, begin, begin);
        __split_buffer_size_layout_d69d::__set_capacity(this as *mut __split_buffer_size_layout_d69d, __cap);
    }
}

impl __split_buffer_Reducer_ptr_a5a6 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, mut __cap: usize, __start: usize, __a: allocator_Reducer_ptr) {
        *(this as *mut __split_buffer_size_layout_f472) = __split_buffer_size_layout_f472::new(__a);
        if __cap > 0 {
            let allocation = __allocate_at_least_f0af(
                __split_buffer_size_layout_f472::__get_allocator(this as *mut __split_buffer_size_layout_f472),
                __cap,
            );
            __split_buffer_size_layout_f472::__set_data(this as *mut __split_buffer_size_layout_f472, allocation.ptr);
            __cap = allocation.count;
        }
        let begin: *mut *mut Reducer =
            __split_buffer_size_layout_f472::__front_cap(this as *mut __split_buffer_size_layout_f472).add(__start);
        __split_buffer_size_layout_f472::__set_valid_range(this as *mut __split_buffer_size_layout_f472, begin, begin);
        __split_buffer_size_layout_f472::__set_capacity(this as *mut __split_buffer_size_layout_f472, __cap);
    }
}

impl __split_buffer_Tunable_ptr_cfb0 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, mut __cap: usize, __start: usize, __a: allocator_Tunable_ptr) {
        *(this as *mut __split_buffer_size_layout_993c) = __split_buffer_size_layout_993c::new(__a);
        if __cap > 0 {
            let allocation = __allocate_at_least_d42d(
                __split_buffer_size_layout_993c::__get_allocator(this as *mut __split_buffer_size_layout_993c),
                __cap,
            );
            __split_buffer_size_layout_993c::__set_data(this as *mut __split_buffer_size_layout_993c, allocation.ptr);
            __cap = allocation.count;
        }
        let begin: *mut *mut Tunable =
            __split_buffer_size_layout_993c::__front_cap(this as *mut __split_buffer_size_layout_993c).add(__start);
        __split_buffer_size_layout_993c::__set_valid_range(this as *mut __split_buffer_size_layout_993c, begin, begin);
        __split_buffer_size_layout_993c::__set_capacity(this as *mut __split_buffer_size_layout_993c, __cap);
    }
}

impl __split_buffer_Variable_e2cb {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, mut __cap: usize, __start: usize, __a: allocator_Variable) {
        *(this as *mut __split_buffer_size_layout_87be) = __split_buffer_size_layout_87be::new(__a);
        if __cap > 0 {
            let allocation = __allocate_at_least_c6cb(
                __split_buffer_size_layout_87be::__get_allocator(this as *mut __split_buffer_size_layout_87be),
                __cap,
            );
            __split_buffer_size_layout_87be::__set_data(this as *mut __split_buffer_size_layout_87be, allocation.ptr);
            __cap = allocation.count;
        }
        let begin: *mut Variable =
            __split_buffer_size_layout_87be::__front_cap(this as *mut __split_buffer_size_layout_87be).add(__start);
        __split_buffer_size_layout_87be::__set_valid_range(this as *mut __split_buffer_size_layout_87be, begin, begin);
        __split_buffer_size_layout_87be::__set_capacity(this as *mut __split_buffer_size_layout_87be, __cap);
    }
}

impl __split_buffer_WasmSignature_24fb {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, mut __cap: usize, __start: usize, __a: allocator_WasmSignature) {
        *(this as *mut __split_buffer_size_layout_66af) = __split_buffer_size_layout_66af::new(__a);
        if __cap > 0 {
            let allocation = __allocate_at_least_1ae3(
                __split_buffer_size_layout_66af::__get_allocator(this as *mut __split_buffer_size_layout_66af),
                __cap,
            );
            __split_buffer_size_layout_66af::__set_data(this as *mut __split_buffer_size_layout_66af, allocation.ptr);
            __cap = allocation.count;
        }
        let begin: *mut WasmSignature =
            __split_buffer_size_layout_66af::__front_cap(this as *mut __split_buffer_size_layout_66af).add(__start);
        __split_buffer_size_layout_66af::__set_valid_range(this as *mut __split_buffer_size_layout_66af, begin, begin);
        __split_buffer_size_layout_66af::__set_capacity(this as *mut __split_buffer_size_layout_66af, __cap);
    }
}

impl __split_buffer_WasmType_95fc {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, mut __cap: usize, __start: usize, __a: allocator_WasmType) {
        *(this as *mut __split_buffer_size_layout_ae06) = __split_buffer_size_layout_ae06::new(__a);
        if __cap > 0 {
            let allocation = __allocate_at_least_9241(
                __split_buffer_size_layout_ae06::__get_allocator(this as *mut __split_buffer_size_layout_ae06),
                __cap,
            );
            __split_buffer_size_layout_ae06::__set_data(this as *mut __split_buffer_size_layout_ae06, allocation.ptr);
            __cap = allocation.count;
        }
        let begin: *mut WasmType =
            __split_buffer_size_layout_ae06::__front_cap(this as *mut __split_buffer_size_layout_ae06).add(__start);
        __split_buffer_size_layout_ae06::__set_valid_range(this as *mut __split_buffer_size_layout_ae06, begin, begin);
        __split_buffer_size_layout_ae06::__set_capacity(this as *mut __split_buffer_size_layout_ae06, __cap);
    }
}

impl __split_buffer_Destructor_5ecb {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, mut __cap: usize, __start: usize, __a: allocator_Destructor) {
        *(this as *mut __split_buffer_size_layout_8a17) = __split_buffer_size_layout_8a17::new(__a);
        if __cap > 0 {
            let allocation = __allocate_at_least_eb84(
                __split_buffer_size_layout_8a17::__get_allocator(this as *mut __split_buffer_size_layout_8a17),
                __cap,
            );
            __split_buffer_size_layout_8a17::__set_data(this as *mut __split_buffer_size_layout_8a17, allocation.ptr);
            __cap = allocation.count;
        }
        let begin: *mut Arena_Destructor =
            __split_buffer_size_layout_8a17::__front_cap(this as *mut __split_buffer_size_layout_8a17).add(__start);
        __split_buffer_size_layout_8a17::__set_valid_range(this as *mut __split_buffer_size_layout_8a17, begin, begin);
        __split_buffer_size_layout_8a17::__set_capacity(this as *mut __split_buffer_size_layout_8a17, __cap);
    }
}

impl __split_buffer_Segment_fdfb {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, mut __cap: usize, __start: usize, __a: allocator_Segment) {
        *(this as *mut __split_buffer_size_layout_c989) = __split_buffer_size_layout_c989::new(__a);
        if __cap > 0 {
            let allocation = __allocate_at_least_47cd(
                __split_buffer_size_layout_c989::__get_allocator(this as *mut __split_buffer_size_layout_c989),
                __cap,
            );
            __split_buffer_size_layout_c989::__set_data(this as *mut __split_buffer_size_layout_c989, allocation.ptr);
            __cap = allocation.count;
        }
        let begin: *mut Arena_Segment =
            __split_buffer_size_layout_c989::__front_cap(this as *mut __split_buffer_size_layout_c989).add(__start);
        __split_buffer_size_layout_c989::__set_valid_range(this as *mut __split_buffer_size_layout_c989, begin, begin);
        __split_buffer_size_layout_c989::__set_capacity(this as *mut __split_buffer_size_layout_c989, __cap);
    }
}

impl __split_buffer_Binding_ptr_da25 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, mut __cap: usize, __start: usize, __a: allocator_Binding_ptr) {
        *(this as *mut __split_buffer_pointer_layout_7672) =
            __split_buffer_pointer_layout_7672::new_allocator_Binding_ptr_ref(__a);
        if __cap > 0 {
            let allocation = __allocate_at_least_b215(
                __split_buffer_pointer_layout_7672::__get_allocator(this as *mut __split_buffer_pointer_layout_7672),
                __cap,
            );
            __split_buffer_pointer_layout_7672::__set_data(
                this as *mut __split_buffer_pointer_layout_7672,
                allocation.ptr,
            );
            __cap = allocation.count;
        }
        let begin: *mut *mut Binding =
            __split_buffer_pointer_layout_7672::__front_cap(this as *mut __split_buffer_pointer_layout_7672)
                .add(__start);
        __split_buffer_pointer_layout_7672::__set_valid_range_Binding_ptr_ptr(
            this as *mut __split_buffer_pointer_layout_7672,
            begin,
            begin,
        );
        __split_buffer_pointer_layout_7672::__set_capacity(this as *mut __split_buffer_pointer_layout_7672, __cap);
    }
}

impl __split_buffer_Binding_ptr_04d1 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, mut __cap: usize, __start: usize, __a: allocator_Binding_ptr) {
        *(this as *mut __split_buffer_size_layout_ad73) = __split_buffer_size_layout_ad73::new(__a);
        if __cap > 0 {
            let allocation = __allocate_at_least_b215(
                __split_buffer_size_layout_ad73::__get_allocator(this as *mut __split_buffer_size_layout_ad73),
                __cap,
            );
            __split_buffer_size_layout_ad73::__set_data(this as *mut __split_buffer_size_layout_ad73, allocation.ptr);
            __cap = allocation.count;
        }
        let begin: *mut *mut Binding =
            __split_buffer_size_layout_ad73::__front_cap(this as *mut __split_buffer_size_layout_ad73).add(__start);
        __split_buffer_size_layout_ad73::__set_valid_range(this as *mut __split_buffer_size_layout_ad73, begin, begin);
        __split_buffer_size_layout_ad73::__set_capacity(this as *mut __split_buffer_size_layout_ad73, __cap);
    }
}

impl __split_buffer_Expression_ptr_fe4e {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, mut __cap: usize, __start: usize, __a: allocator_Expression_ptr) {
        *(this as *mut __split_buffer_size_layout_5f25) = __split_buffer_size_layout_5f25::new(__a);
        if __cap > 0 {
            let allocation = __allocate_at_least_c1a2(
                __split_buffer_size_layout_5f25::__get_allocator(this as *mut __split_buffer_size_layout_5f25),
                __cap,
            );
            __split_buffer_size_layout_5f25::__set_data(this as *mut __split_buffer_size_layout_5f25, allocation.ptr);
            __cap = allocation.count;
        }
        let begin: *mut *mut Expression =
            __split_buffer_size_layout_5f25::__front_cap(this as *mut __split_buffer_size_layout_5f25).add(__start);
        __split_buffer_size_layout_5f25::__set_valid_range(this as *mut __split_buffer_size_layout_5f25, begin, begin);
        __split_buffer_size_layout_5f25::__set_capacity(this as *mut __split_buffer_size_layout_5f25, __cap);
    }
}

impl __split_buffer_Identifier_ptr_a22b {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, mut __cap: usize, __start: usize, __a: allocator_Identifier_ptr) {
        *(this as *mut __split_buffer_size_layout_d97b) = __split_buffer_size_layout_d97b::new(__a);
        if __cap > 0 {
            let allocation = __allocate_at_least_3772(
                __split_buffer_size_layout_d97b::__get_allocator(this as *mut __split_buffer_size_layout_d97b),
                __cap,
            );
            __split_buffer_size_layout_d97b::__set_data(this as *mut __split_buffer_size_layout_d97b, allocation.ptr);
            __cap = allocation.count;
        }
        let begin: *mut *mut Identifier =
            __split_buffer_size_layout_d97b::__front_cap(this as *mut __split_buffer_size_layout_d97b).add(__start);
        __split_buffer_size_layout_d97b::__set_valid_range(this as *mut __split_buffer_size_layout_d97b, begin, begin);
        __split_buffer_size_layout_d97b::__set_capacity(this as *mut __split_buffer_size_layout_d97b, __cap);
    }
}

impl __split_buffer_Node_ptr_19c8 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, mut __cap: usize, __start: usize, __a: allocator_Node_ptr) {
        *(this as *mut __split_buffer_size_layout_bb28) = __split_buffer_size_layout_bb28::new(__a);
        if __cap > 0 {
            let allocation = __allocate_at_least_0034(
                __split_buffer_size_layout_bb28::__get_allocator(this as *mut __split_buffer_size_layout_bb28),
                __cap,
            );
            __split_buffer_size_layout_bb28::__set_data(this as *mut __split_buffer_size_layout_bb28, allocation.ptr);
            __cap = allocation.count;
        }
        let begin: *mut *mut Node =
            __split_buffer_size_layout_bb28::__front_cap(this as *mut __split_buffer_size_layout_bb28).add(__start);
        __split_buffer_size_layout_bb28::__set_valid_range(this as *mut __split_buffer_size_layout_bb28, begin, begin);
        __split_buffer_size_layout_bb28::__set_capacity(this as *mut __split_buffer_size_layout_bb28, __cap);
    }
}

impl __split_buffer_NodeSpan_7642 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, mut __cap: usize, __start: usize, __a: allocator_NodeSpan) {
        *(this as *mut __split_buffer_size_layout_82e6) = __split_buffer_size_layout_82e6::new(__a);
        if __cap > 0 {
            let allocation = __allocate_at_least_6b4c(
                __split_buffer_size_layout_82e6::__get_allocator(this as *mut __split_buffer_size_layout_82e6),
                __cap,
            );
            __split_buffer_size_layout_82e6::__set_data(this as *mut __split_buffer_size_layout_82e6, allocation.ptr);
            __cap = allocation.count;
        }
        let begin: *mut NodeSpan =
            __split_buffer_size_layout_82e6::__front_cap(this as *mut __split_buffer_size_layout_82e6).add(__start);
        __split_buffer_size_layout_82e6::__set_valid_range(this as *mut __split_buffer_size_layout_82e6, begin, begin);
        __split_buffer_size_layout_82e6::__set_capacity(this as *mut __split_buffer_size_layout_82e6, __cap);
    }
}

impl __split_buffer_FunctionState_b8b6 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, mut __cap: usize, __start: usize, __a: allocator_FunctionState) {
        *(this as *mut __split_buffer_size_layout_0d99) = __split_buffer_size_layout_0d99::new(__a);
        if __cap > 0 {
            let allocation = __allocate_at_least_95a3(
                __split_buffer_size_layout_0d99::__get_allocator(this as *mut __split_buffer_size_layout_0d99),
                __cap,
            );
            __split_buffer_size_layout_0d99::__set_data(this as *mut __split_buffer_size_layout_0d99, allocation.ptr);
            __cap = allocation.count;
        }
        let begin: *mut Parser_FunctionState =
            __split_buffer_size_layout_0d99::__front_cap(this as *mut __split_buffer_size_layout_0d99).add(__start);
        __split_buffer_size_layout_0d99::__set_valid_range(this as *mut __split_buffer_size_layout_0d99, begin, begin);
        __split_buffer_size_layout_0d99::__set_capacity(this as *mut __split_buffer_size_layout_0d99, __cap);
    }
}

impl __split_buffer_Scope_ptr_1b29 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, mut __cap: usize, __start: usize, __a: allocator_Scope_ptr) {
        *(this as *mut __split_buffer_pointer_layout_2e45) =
            __split_buffer_pointer_layout_2e45::new_allocator_Scope_ptr_ref(__a);
        if __cap > 0 {
            let allocation = __allocate_at_least_9657(
                __split_buffer_pointer_layout_2e45::__get_allocator(this as *mut __split_buffer_pointer_layout_2e45),
                __cap,
            );
            __split_buffer_pointer_layout_2e45::__set_data(
                this as *mut __split_buffer_pointer_layout_2e45,
                allocation.ptr,
            );
            __cap = allocation.count;
        }
        let begin: *mut *mut Scope =
            __split_buffer_pointer_layout_2e45::__front_cap(this as *mut __split_buffer_pointer_layout_2e45)
                .add(__start);
        __split_buffer_pointer_layout_2e45::__set_valid_range_Scope_ptr_ptr(
            this as *mut __split_buffer_pointer_layout_2e45,
            begin,
            begin,
        );
        __split_buffer_pointer_layout_2e45::__set_capacity(this as *mut __split_buffer_pointer_layout_2e45, __cap);
    }
}

impl __split_buffer_Scope_ptr_f980 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, mut __cap: usize, __start: usize, __a: allocator_Scope_ptr) {
        *(this as *mut __split_buffer_size_layout_4457) = __split_buffer_size_layout_4457::new(__a);
        if __cap > 0 {
            let allocation = __allocate_at_least_9657(
                __split_buffer_size_layout_4457::__get_allocator(this as *mut __split_buffer_size_layout_4457),
                __cap,
            );
            __split_buffer_size_layout_4457::__set_data(this as *mut __split_buffer_size_layout_4457, allocation.ptr);
            __cap = allocation.count;
        }
        let begin: *mut *mut Scope =
            __split_buffer_size_layout_4457::__front_cap(this as *mut __split_buffer_size_layout_4457).add(__start);
        __split_buffer_size_layout_4457::__set_valid_range(this as *mut __split_buffer_size_layout_4457, begin, begin);
        __split_buffer_size_layout_4457::__set_capacity(this as *mut __split_buffer_size_layout_4457, __cap);
    }
}

impl __split_buffer_AnnexBFunction_c509 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, mut __cap: usize, __start: usize, __a: allocator_AnnexBFunction) {
        *(this as *mut __split_buffer_size_layout_4b4a) = __split_buffer_size_layout_4b4a::new(__a);
        if __cap > 0 {
            let allocation = __allocate_at_least_5e7d(
                __split_buffer_size_layout_4b4a::__get_allocator(this as *mut __split_buffer_size_layout_4b4a),
                __cap,
            );
            __split_buffer_size_layout_4b4a::__set_data(this as *mut __split_buffer_size_layout_4b4a, allocation.ptr);
            __cap = allocation.count;
        }
        let begin: *mut ScopeBuilder_AnnexBFunction =
            __split_buffer_size_layout_4b4a::__front_cap(this as *mut __split_buffer_size_layout_4b4a).add(__start);
        __split_buffer_size_layout_4b4a::__set_valid_range(this as *mut __split_buffer_size_layout_4b4a, begin, begin);
        __split_buffer_size_layout_4b4a::__set_capacity(this as *mut __split_buffer_size_layout_4b4a, __cap);
    }
}

impl __split_buffer_PendingReference_0995 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, mut __cap: usize, __start: usize, __a: allocator_PendingReference) {
        *(this as *mut __split_buffer_size_layout_8968) = __split_buffer_size_layout_8968::new(__a);
        if __cap > 0 {
            let allocation = __allocate_at_least_c9fc(
                __split_buffer_size_layout_8968::__get_allocator(this as *mut __split_buffer_size_layout_8968),
                __cap,
            );
            __split_buffer_size_layout_8968::__set_data(this as *mut __split_buffer_size_layout_8968, allocation.ptr);
            __cap = allocation.count;
        }
        let begin: *mut ScopeBuilder_PendingReference =
            __split_buffer_size_layout_8968::__front_cap(this as *mut __split_buffer_size_layout_8968).add(__start);
        __split_buffer_size_layout_8968::__set_valid_range(this as *mut __split_buffer_size_layout_8968, begin, begin);
        __split_buffer_size_layout_8968::__set_capacity(this as *mut __split_buffer_size_layout_8968, __cap);
    }
}

impl __split_buffer_Statement_ptr_0980 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, mut __cap: usize, __start: usize, __a: allocator_Statement_ptr) {
        *(this as *mut __split_buffer_size_layout_7e84) = __split_buffer_size_layout_7e84::new(__a);
        if __cap > 0 {
            let allocation = __allocate_at_least_251b(
                __split_buffer_size_layout_7e84::__get_allocator(this as *mut __split_buffer_size_layout_7e84),
                __cap,
            );
            __split_buffer_size_layout_7e84::__set_data(this as *mut __split_buffer_size_layout_7e84, allocation.ptr);
            __cap = allocation.count;
        }
        let begin: *mut *mut Statement =
            __split_buffer_size_layout_7e84::__front_cap(this as *mut __split_buffer_size_layout_7e84).add(__start);
        __split_buffer_size_layout_7e84::__set_valid_range(this as *mut __split_buffer_size_layout_7e84, begin, begin);
        __split_buffer_size_layout_7e84::__set_capacity(this as *mut __split_buffer_size_layout_7e84, __cap);
    }
}

impl __split_buffer_SwitchCase_ptr_0ac0 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, mut __cap: usize, __start: usize, __a: allocator_SwitchCase_ptr) {
        *(this as *mut __split_buffer_size_layout_cb09) = __split_buffer_size_layout_cb09::new(__a);
        if __cap > 0 {
            let allocation = __allocate_at_least_b8f4(
                __split_buffer_size_layout_cb09::__get_allocator(this as *mut __split_buffer_size_layout_cb09),
                __cap,
            );
            __split_buffer_size_layout_cb09::__set_data(this as *mut __split_buffer_size_layout_cb09, allocation.ptr);
            __cap = allocation.count;
        }
        let begin: *mut *mut SwitchCase =
            __split_buffer_size_layout_cb09::__front_cap(this as *mut __split_buffer_size_layout_cb09).add(__start);
        __split_buffer_size_layout_cb09::__set_valid_range(this as *mut __split_buffer_size_layout_cb09, begin, begin);
        __split_buffer_size_layout_cb09::__set_capacity(this as *mut __split_buffer_size_layout_cb09, __cap);
    }
}

impl __split_buffer_359c {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, mut __cap: usize, __start: usize, __a: allocator_TemplateElement_ptr) {
        *(this as *mut __split_buffer_size_layout_ebe3) = __split_buffer_size_layout_ebe3::new(__a);
        if __cap > 0 {
            let allocation = __allocate_at_least_b9b3(
                __split_buffer_size_layout_ebe3::__get_allocator(this as *mut __split_buffer_size_layout_ebe3),
                __cap,
            );
            __split_buffer_size_layout_ebe3::__set_data(this as *mut __split_buffer_size_layout_ebe3, allocation.ptr);
            __cap = allocation.count;
        }
        let begin: *mut *mut TemplateElement =
            __split_buffer_size_layout_ebe3::__front_cap(this as *mut __split_buffer_size_layout_ebe3).add(__start);
        __split_buffer_size_layout_ebe3::__set_valid_range(this as *mut __split_buffer_size_layout_ebe3, begin, begin);
        __split_buffer_size_layout_ebe3::__set_capacity(this as *mut __split_buffer_size_layout_ebe3, __cap);
    }
}

impl __split_buffer_90fa {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, mut __cap: usize, __start: usize, __a: allocator_VariableDeclarator_ptr) {
        *(this as *mut __split_buffer_size_layout_cfdf) = __split_buffer_size_layout_cfdf::new(__a);
        if __cap > 0 {
            let allocation = __allocate_at_least_d8da(
                __split_buffer_size_layout_cfdf::__get_allocator(this as *mut __split_buffer_size_layout_cfdf),
                __cap,
            );
            __split_buffer_size_layout_cfdf::__set_data(this as *mut __split_buffer_size_layout_cfdf, allocation.ptr);
            __cap = allocation.count;
        }
        let begin: *mut *mut VariableDeclarator =
            __split_buffer_size_layout_cfdf::__front_cap(this as *mut __split_buffer_size_layout_cfdf).add(__start);
        __split_buffer_size_layout_cfdf::__set_valid_range(this as *mut __split_buffer_size_layout_cfdf, begin, begin);
        __split_buffer_size_layout_cfdf::__set_capacity(this as *mut __split_buffer_size_layout_cfdf, __cap);
    }
}

impl __split_buffer_c31a {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, mut __cap: usize, __start: usize, __a: allocator_ab0e) {
        *(this as *mut __split_buffer_size_layout_331a) = __split_buffer_size_layout_331a::new(__a);
        if __cap > 0 {
            let allocation = __allocate_at_least_453a(
                __split_buffer_size_layout_331a::__get_allocator(this as *mut __split_buffer_size_layout_331a),
                __cap,
            );
            __split_buffer_size_layout_331a::__set_data(this as *mut __split_buffer_size_layout_331a, allocation.ptr);
            __cap = allocation.count;
        }
        let begin: *mut pair_d135 =
            __split_buffer_size_layout_331a::__front_cap(this as *mut __split_buffer_size_layout_331a).add(__start);
        __split_buffer_size_layout_331a::__set_valid_range(this as *mut __split_buffer_size_layout_331a, begin, begin);
        __split_buffer_size_layout_331a::__set_capacity(this as *mut __split_buffer_size_layout_331a, __cap);
    }
}

impl __split_buffer_51ae {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, mut __cap: usize, __start: usize, __a: allocator_pair_Slot_Statement_ptr) {
        *(this as *mut __split_buffer_size_layout_7087) = __split_buffer_size_layout_7087::new(__a);
        if __cap > 0 {
            let allocation = __allocate_at_least_b477(
                __split_buffer_size_layout_7087::__get_allocator(this as *mut __split_buffer_size_layout_7087),
                __cap,
            );
            __split_buffer_size_layout_7087::__set_data(this as *mut __split_buffer_size_layout_7087, allocation.ptr);
            __cap = allocation.count;
        }
        let begin: *mut pair_Slot_Statement_ptr =
            __split_buffer_size_layout_7087::__front_cap(this as *mut __split_buffer_size_layout_7087).add(__start);
        __split_buffer_size_layout_7087::__set_valid_range(this as *mut __split_buffer_size_layout_7087, begin, begin);
        __split_buffer_size_layout_7087::__set_capacity(this as *mut __split_buffer_size_layout_7087, __cap);
    }
}

impl __split_buffer_c3e2 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, mut __cap: usize, __start: usize, __a: allocator_pair_string_JsonValue) {
        *(this as *mut __split_buffer_size_layout_b612) = __split_buffer_size_layout_b612::new(__a);
        if __cap > 0 {
            let allocation = __allocate_at_least_b6b4(
                __split_buffer_size_layout_b612::__get_allocator(this as *mut __split_buffer_size_layout_b612),
                __cap,
            );
            __split_buffer_size_layout_b612::__set_data(this as *mut __split_buffer_size_layout_b612, allocation.ptr);
            __cap = allocation.count;
        }
        let begin: *mut pair_string_JsonValue =
            __split_buffer_size_layout_b612::__front_cap(this as *mut __split_buffer_size_layout_b612).add(__start);
        __split_buffer_size_layout_b612::__set_valid_range(this as *mut __split_buffer_size_layout_b612, begin, begin);
        __split_buffer_size_layout_b612::__set_capacity(this as *mut __split_buffer_size_layout_b612, __cap);
    }
}

impl __split_buffer_c3fb {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, mut __cap: usize, __start: usize, __a: allocator_pair_string_view_bool) {
        *(this as *mut __split_buffer_size_layout_982e) = __split_buffer_size_layout_982e::new(__a);
        if __cap > 0 {
            let allocation = __allocate_at_least_0a9a(
                __split_buffer_size_layout_982e::__get_allocator(this as *mut __split_buffer_size_layout_982e),
                __cap,
            );
            __split_buffer_size_layout_982e::__set_data(this as *mut __split_buffer_size_layout_982e, allocation.ptr);
            __cap = allocation.count;
        }
        let begin: *mut pair_string_view_bool =
            __split_buffer_size_layout_982e::__front_cap(this as *mut __split_buffer_size_layout_982e).add(__start);
        __split_buffer_size_layout_982e::__set_valid_range(this as *mut __split_buffer_size_layout_982e, begin, begin);
        __split_buffer_size_layout_982e::__set_capacity(this as *mut __split_buffer_size_layout_982e, __cap);
    }
}

impl __split_buffer_75cb {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, mut __cap: usize, __start: usize, __a: allocator_pair_string_view_i32) {
        *(this as *mut __split_buffer_size_layout_5696) = __split_buffer_size_layout_5696::new(__a);
        if __cap > 0 {
            let allocation = __allocate_at_least_b99e(
                __split_buffer_size_layout_5696::__get_allocator(this as *mut __split_buffer_size_layout_5696),
                __cap,
            );
            __split_buffer_size_layout_5696::__set_data(this as *mut __split_buffer_size_layout_5696, allocation.ptr);
            __cap = allocation.count;
        }
        let begin: *mut pair_string_view_i32 =
            __split_buffer_size_layout_5696::__front_cap(this as *mut __split_buffer_size_layout_5696).add(__start);
        __split_buffer_size_layout_5696::__set_valid_range(this as *mut __split_buffer_size_layout_5696, begin, begin);
        __split_buffer_size_layout_5696::__set_capacity(this as *mut __split_buffer_size_layout_5696, __cap);
    }
}

impl __split_buffer_8fcc {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        mut __cap: usize,
        __start: usize,
        __a: allocator_pair_string_view_Expression_ptr,
    ) {
        *(this as *mut __split_buffer_size_layout_7290) = __split_buffer_size_layout_7290::new(__a);
        if __cap > 0 {
            let allocation = __allocate_at_least_f14d(
                __split_buffer_size_layout_7290::__get_allocator(this as *mut __split_buffer_size_layout_7290),
                __cap,
            );
            __split_buffer_size_layout_7290::__set_data(this as *mut __split_buffer_size_layout_7290, allocation.ptr);
            __cap = allocation.count;
        }
        let begin: *mut pair_string_view_Expression_ptr =
            __split_buffer_size_layout_7290::__front_cap(this as *mut __split_buffer_size_layout_7290).add(__start);
        __split_buffer_size_layout_7290::__set_valid_range(this as *mut __split_buffer_size_layout_7290, begin, begin);
        __split_buffer_size_layout_7290::__set_capacity(this as *mut __split_buffer_size_layout_7290, __cap);
    }
}

impl __split_buffer_pair_u32_f64_9e20 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, mut __cap: usize, __start: usize, __a: allocator_pair_u32_f64) {
        *(this as *mut __split_buffer_size_layout_0165) = __split_buffer_size_layout_0165::new(__a);
        if __cap > 0 {
            let allocation = __allocate_at_least_a827(
                __split_buffer_size_layout_0165::__get_allocator(this as *mut __split_buffer_size_layout_0165),
                __cap,
            );
            __split_buffer_size_layout_0165::__set_data(this as *mut __split_buffer_size_layout_0165, allocation.ptr);
            __cap = allocation.count;
        }
        let begin: *mut pair_u32_f64 =
            __split_buffer_size_layout_0165::__front_cap(this as *mut __split_buffer_size_layout_0165).add(__start);
        __split_buffer_size_layout_0165::__set_valid_range(this as *mut __split_buffer_size_layout_0165, begin, begin);
        __split_buffer_size_layout_0165::__set_capacity(this as *mut __split_buffer_size_layout_0165, __cap);
    }
}

impl __split_buffer_ProgramPtr_bd7f {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, mut __cap: usize, __start: usize, __a: allocator_ProgramPtr) {
        *(this as *mut __split_buffer_size_layout_8845) = __split_buffer_size_layout_8845::new(__a);
        if __cap > 0 {
            let allocation = __allocate_at_least_c95e(
                __split_buffer_size_layout_8845::__get_allocator(this as *mut __split_buffer_size_layout_8845),
                __cap,
            );
            __split_buffer_size_layout_8845::__set_data(this as *mut __split_buffer_size_layout_8845, allocation.ptr);
            __cap = allocation.count;
        }
        let begin: *mut ProgramPtr =
            __split_buffer_size_layout_8845::__front_cap(this as *mut __split_buffer_size_layout_8845).add(__start);
        __split_buffer_size_layout_8845::__set_valid_range(this as *mut __split_buffer_size_layout_8845, begin, begin);
        __split_buffer_size_layout_8845::__set_capacity(this as *mut __split_buffer_size_layout_8845, __cap);
    }
}

impl __split_buffer_string_ptr_3201 {
    #[inline]
    pub unsafe fn __Cr_ctor_usize_usize_allocator_string_ptr_ref_0f254(
        this: *mut Self,
        mut __cap: usize,
        __start: usize,
        __a: allocator_string_ptr,
    ) {
        *(this as *mut __split_buffer_pointer_layout_1e63) =
            __split_buffer_pointer_layout_1e63::__Cr_new_allocator_string_ptr_ref_b83e2(__a);
        if __cap > 0 {
            let allocation = __allocate_at_least_077f(
                __split_buffer_pointer_layout_1e63::__Cr___get_allocator_0a5ac(
                    this as *mut __split_buffer_pointer_layout_1e63,
                ),
                __cap,
            );
            __split_buffer_pointer_layout_1e63::__Cr___set_data_string_ptr_ptr_b8971(
                this as *mut __split_buffer_pointer_layout_1e63,
                allocation.ptr,
            );
            __cap = allocation.count;
        }
        let begin: *mut *mut string =
            __split_buffer_pointer_layout_1e63::__Cr___front_cap_1433f(this as *mut __split_buffer_pointer_layout_1e63)
                .add(__start);
        __split_buffer_pointer_layout_1e63::__Cr___set_valid_range_string_ptr_ptr_string_ptr_ptr_2b6fa(
            this as *mut __split_buffer_pointer_layout_1e63,
            begin,
            begin,
        );
        __split_buffer_pointer_layout_1e63::__Cr___set_capacity_usize_78ba4(
            this as *mut __split_buffer_pointer_layout_1e63,
            __cap,
        );
    }
}

impl __split_buffer_thread_2c8b {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, mut __cap: usize, __start: usize, __a: allocator_thread) {
        *(this as *mut __split_buffer_size_layout_b7b8) = __split_buffer_size_layout_b7b8::new(__a);
        if __cap > 0 {
            let allocation = __allocate_at_least_allocator_thread_d177(
                __split_buffer_size_layout_b7b8::__get_allocator(this as *mut __split_buffer_size_layout_b7b8),
                __cap,
            );
            __split_buffer_size_layout_b7b8::__set_data(this as *mut __split_buffer_size_layout_b7b8, allocation.ptr);
            __cap = allocation.count;
        }
        let begin: *mut thread =
            __split_buffer_size_layout_b7b8::__front_cap(this as *mut __split_buffer_size_layout_b7b8).add(__start);
        __split_buffer_size_layout_b7b8::__set_valid_range(this as *mut __split_buffer_size_layout_b7b8, begin, begin);
        __split_buffer_size_layout_b7b8::__set_capacity(this as *mut __split_buffer_size_layout_b7b8, __cap);
    }
}

impl __split_buffer_7e43 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, mut __cap: usize, __start: usize, __a: allocator_unique_ptr_Generator) {
        *(this as *mut __split_buffer_size_layout_29ac) = __split_buffer_size_layout_29ac::new(__a);
        if __cap > 0 {
            let allocation = __allocate_at_least_0f9f(
                __split_buffer_size_layout_29ac::__get_allocator(this as *mut __split_buffer_size_layout_29ac),
                __cap,
            );
            __split_buffer_size_layout_29ac::__set_data(this as *mut __split_buffer_size_layout_29ac, allocation.ptr);
            __cap = allocation.count;
        }
        let begin: *mut unique_ptr_Generator =
            __split_buffer_size_layout_29ac::__front_cap(this as *mut __split_buffer_size_layout_29ac).add(__start);
        __split_buffer_size_layout_29ac::__set_valid_range(this as *mut __split_buffer_size_layout_29ac, begin, begin);
        __split_buffer_size_layout_29ac::__set_capacity(this as *mut __split_buffer_size_layout_29ac, __cap);
    }
}

impl __split_buffer_26b7 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, mut __cap: usize, __start: usize, __a: allocator_unique_ptr_Mutator) {
        *(this as *mut __split_buffer_size_layout_e771) = __split_buffer_size_layout_e771::new(__a);
        if __cap > 0 {
            let allocation = __allocate_at_least_a6d2(
                __split_buffer_size_layout_e771::__get_allocator(this as *mut __split_buffer_size_layout_e771),
                __cap,
            );
            __split_buffer_size_layout_e771::__set_data(this as *mut __split_buffer_size_layout_e771, allocation.ptr);
            __cap = allocation.count;
        }
        let begin: *mut unique_ptr_Mutator =
            __split_buffer_size_layout_e771::__front_cap(this as *mut __split_buffer_size_layout_e771).add(__start);
        __split_buffer_size_layout_e771::__set_valid_range(this as *mut __split_buffer_size_layout_e771, begin, begin);
        __split_buffer_size_layout_e771::__set_capacity(this as *mut __split_buffer_size_layout_e771, __cap);
    }
}

impl __split_buffer_65bc {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, mut __cap: usize, __start: usize, __a: allocator_unique_ptr_Reducer) {
        *(this as *mut __split_buffer_size_layout_2a23) = __split_buffer_size_layout_2a23::new(__a);
        if __cap > 0 {
            let allocation = __allocate_at_least_7676(
                __split_buffer_size_layout_2a23::__get_allocator(this as *mut __split_buffer_size_layout_2a23),
                __cap,
            );
            __split_buffer_size_layout_2a23::__set_data(this as *mut __split_buffer_size_layout_2a23, allocation.ptr);
            __cap = allocation.count;
        }
        let begin: *mut unique_ptr_Reducer =
            __split_buffer_size_layout_2a23::__front_cap(this as *mut __split_buffer_size_layout_2a23).add(__start);
        __split_buffer_size_layout_2a23::__set_valid_range(this as *mut __split_buffer_size_layout_2a23, begin, begin);
        __split_buffer_size_layout_2a23::__set_capacity(this as *mut __split_buffer_size_layout_2a23, __cap);
    }
}

impl __split_buffer_d768 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, mut __cap: usize, __start: usize, __a: allocator_unique_ptr_Worker) {
        *(this as *mut __split_buffer_size_layout_c8be) = __split_buffer_size_layout_c8be::new(__a);
        if __cap > 0 {
            let allocation = __allocate_at_least_9f8e(
                __split_buffer_size_layout_c8be::__get_allocator(this as *mut __split_buffer_size_layout_c8be),
                __cap,
            );
            __split_buffer_size_layout_c8be::__set_data(this as *mut __split_buffer_size_layout_c8be, allocation.ptr);
            __cap = allocation.count;
        }
        let begin: *mut unique_ptr_Worker =
            __split_buffer_size_layout_c8be::__front_cap(this as *mut __split_buffer_size_layout_c8be).add(__start);
        __split_buffer_size_layout_c8be::__set_valid_range(this as *mut __split_buffer_size_layout_c8be, begin, begin);
        __split_buffer_size_layout_c8be::__set_capacity(this as *mut __split_buffer_size_layout_c8be, __cap);
    }
}

impl __split_buffer_055f {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, mut __cap: usize, __start: usize, __a: allocator_vector_ArgSpec_ptr) {
        *(this as *mut __split_buffer_pointer_layout_6586) =
            __split_buffer_pointer_layout_6586::new_allocator_vector_ArgSpec_ptr_ref(__a);
        if __cap > 0 {
            let allocation = __allocate_at_least_582c(
                __split_buffer_pointer_layout_6586::__get_allocator(this as *mut __split_buffer_pointer_layout_6586),
                __cap,
            );
            __split_buffer_pointer_layout_6586::__set_data(
                this as *mut __split_buffer_pointer_layout_6586,
                allocation.ptr,
            );
            __cap = allocation.count;
        }
        let begin: *mut *mut vector_ArgSpec =
            __split_buffer_pointer_layout_6586::__front_cap(this as *mut __split_buffer_pointer_layout_6586)
                .add(__start);
        __split_buffer_pointer_layout_6586::__set_valid_range_vector_ArgSpec_ptr_ptr(
            this as *mut __split_buffer_pointer_layout_6586,
            begin,
            begin,
        );
        __split_buffer_pointer_layout_6586::__set_capacity(this as *mut __split_buffer_pointer_layout_6586, __cap);
    }
}

impl __split_buffer_44aa {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, mut __cap: usize, __start: usize, __a: allocator_vector_Expression_ptr) {
        *(this as *mut __split_buffer_size_layout_7b72) = __split_buffer_size_layout_7b72::new(__a);
        if __cap > 0 {
            let allocation = __allocate_at_least_c53e(
                __split_buffer_size_layout_7b72::__get_allocator(this as *mut __split_buffer_size_layout_7b72),
                __cap,
            );
            __split_buffer_size_layout_7b72::__set_data(this as *mut __split_buffer_size_layout_7b72, allocation.ptr);
            __cap = allocation.count;
        }
        let begin: *mut vector_Expression_ptr =
            __split_buffer_size_layout_7b72::__front_cap(this as *mut __split_buffer_size_layout_7b72).add(__start);
        __split_buffer_size_layout_7b72::__set_valid_range(this as *mut __split_buffer_size_layout_7b72, begin, begin);
        __split_buffer_size_layout_7b72::__set_capacity(this as *mut __split_buffer_size_layout_7b72, __cap);
    }
}

impl __split_buffer_f90e {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, mut __cap: usize, __start: usize, __a: allocator_vector_Statement_ptr_ptr) {
        *(this as *mut __split_buffer_size_layout_114d) = __split_buffer_size_layout_114d::new(__a);
        if __cap > 0 {
            let allocation = __allocate_at_least_509a(
                __split_buffer_size_layout_114d::__get_allocator(this as *mut __split_buffer_size_layout_114d),
                __cap,
            );
            __split_buffer_size_layout_114d::__set_data(this as *mut __split_buffer_size_layout_114d, allocation.ptr);
            __cap = allocation.count;
        }
        let begin: *mut *mut vector_Statement_ptr =
            __split_buffer_size_layout_114d::__front_cap(this as *mut __split_buffer_size_layout_114d).add(__start);
        __split_buffer_size_layout_114d::__set_valid_range(this as *mut __split_buffer_size_layout_114d, begin, begin);
        __split_buffer_size_layout_114d::__set_capacity(this as *mut __split_buffer_size_layout_114d, __cap);
    }
}

impl __split_buffer_00c4 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, mut __cap: usize, __start: usize, __a: allocator_vector_Statement_ptr) {
        *(this as *mut __split_buffer_size_layout_5900) = __split_buffer_size_layout_5900::new(__a);
        if __cap > 0 {
            let allocation = __allocate_at_least_787d(
                __split_buffer_size_layout_5900::__get_allocator(this as *mut __split_buffer_size_layout_5900),
                __cap,
            );
            __split_buffer_size_layout_5900::__set_data(this as *mut __split_buffer_size_layout_5900, allocation.ptr);
            __cap = allocation.count;
        }
        let begin: *mut vector_Statement_ptr =
            __split_buffer_size_layout_5900::__front_cap(this as *mut __split_buffer_size_layout_5900).add(__start);
        __split_buffer_size_layout_5900::__set_valid_range(this as *mut __split_buffer_size_layout_5900, begin, begin);
        __split_buffer_size_layout_5900::__set_capacity(this as *mut __split_buffer_size_layout_5900, __cap);
    }
}

impl __split_buffer_vector_usize_3f75 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, mut __cap: usize, __start: usize, __a: allocator_vector_usize) {
        *(this as *mut __split_buffer_size_layout_41bc) = __split_buffer_size_layout_41bc::new(__a);
        if __cap > 0 {
            let allocation = __allocate_at_least_0cfc(
                __split_buffer_size_layout_41bc::__get_allocator(this as *mut __split_buffer_size_layout_41bc),
                __cap,
            );
            __split_buffer_size_layout_41bc::__set_data(this as *mut __split_buffer_size_layout_41bc, allocation.ptr);
            __cap = allocation.count;
        }
        let begin: *mut vector_usize =
            __split_buffer_size_layout_41bc::__front_cap(this as *mut __split_buffer_size_layout_41bc).add(__start);
        __split_buffer_size_layout_41bc::__set_valid_range(this as *mut __split_buffer_size_layout_41bc, begin, begin);
        __split_buffer_size_layout_41bc::__set_capacity(this as *mut __split_buffer_size_layout_41bc, __cap);
    }
}

impl __split_buffer_Accessor_f0ba {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::clear(this);
        if !__split_buffer_size_layout_0531::__front_cap(this as *mut __split_buffer_size_layout_0531).is_null() {
            allocator_traits_allocator_Accessor::deallocate(
                __split_buffer_size_layout_0531::__get_allocator(this as *mut __split_buffer_size_layout_0531),
                __split_buffer_size_layout_0531::__front_cap(this as *mut __split_buffer_size_layout_0531),
                __split_buffer_size_layout_0531::capacity(this as *const __split_buffer_size_layout_0531),
            );
        }
    }
}

impl __split_buffer_Candidate_73d0 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::clear(this);
        if !__split_buffer_size_layout_d14b::__front_cap(this as *mut __split_buffer_size_layout_d14b).is_null() {
            allocator_traits_allocator_Candidate::deallocate(
                __split_buffer_size_layout_d14b::__get_allocator(this as *mut __split_buffer_size_layout_d14b),
                __split_buffer_size_layout_d14b::__front_cap(this as *mut __split_buffer_size_layout_d14b),
                __split_buffer_size_layout_d14b::capacity(this as *const __split_buffer_size_layout_d14b),
            );
        }
    }
}

impl __split_buffer_Receiver_bfb8 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::clear(this);
        if !__split_buffer_size_layout_88dc::__front_cap(this as *mut __split_buffer_size_layout_88dc).is_null() {
            allocator_traits_allocator_Receiver::deallocate(
                __split_buffer_size_layout_88dc::__get_allocator(this as *mut __split_buffer_size_layout_88dc),
                __split_buffer_size_layout_88dc::__front_cap(this as *mut __split_buffer_size_layout_88dc),
                __split_buffer_size_layout_88dc::capacity(this as *const __split_buffer_size_layout_88dc),
            );
        }
    }
}

impl __split_buffer_be98 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::clear(this);
        if !__split_buffer_size_layout_cc84::__front_cap(this as *mut __split_buffer_size_layout_cc84).is_null() {
            allocator_traits_allocator_const_ViewInfo_ptr::deallocate(
                __split_buffer_size_layout_cc84::__get_allocator(this as *mut __split_buffer_size_layout_cc84),
                __split_buffer_size_layout_cc84::__front_cap(this as *mut __split_buffer_size_layout_cc84),
                __split_buffer_size_layout_cc84::capacity(this as *const __split_buffer_size_layout_cc84),
            );
        }
    }
}

impl __split_buffer_d19a {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::clear(this);
        if !__split_buffer_size_layout_010d::__front_cap(this as *mut __split_buffer_size_layout_010d).is_null() {
            allocator_traits_58e9::deallocate(
                __split_buffer_size_layout_010d::__get_allocator(this as *mut __split_buffer_size_layout_010d),
                __split_buffer_size_layout_010d::__front_cap(this as *mut __split_buffer_size_layout_010d),
                __split_buffer_size_layout_010d::capacity(this as *const __split_buffer_size_layout_010d),
            );
        }
    }
}

impl __split_buffer_b7eb {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::clear(this);
        if !__split_buffer_size_layout_9627::__front_cap(this as *mut __split_buffer_size_layout_9627).is_null() {
            allocator_traits_allocator_const_Component_ptr::deallocate(
                __split_buffer_size_layout_9627::__get_allocator(this as *mut __split_buffer_size_layout_9627),
                __split_buffer_size_layout_9627::__front_cap(this as *mut __split_buffer_size_layout_9627),
                __split_buffer_size_layout_9627::capacity(this as *const __split_buffer_size_layout_9627),
            );
        }
    }
}

impl __split_buffer_e069 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::clear(this);
        if !__split_buffer_size_layout_9da5::__front_cap(this as *mut __split_buffer_size_layout_9da5).is_null() {
            allocator_traits_allocator_const_KnownKey_ptr::deallocate(
                __split_buffer_size_layout_9da5::__get_allocator(this as *mut __split_buffer_size_layout_9da5),
                __split_buffer_size_layout_9da5::__front_cap(this as *mut __split_buffer_size_layout_9da5),
                __split_buffer_size_layout_9da5::capacity(this as *const __split_buffer_size_layout_9da5),
            );
        }
    }
}

impl __split_buffer_a04a {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::clear(this);
        if !__split_buffer_size_layout_1db3::__front_cap(this as *mut __split_buffer_size_layout_1db3).is_null() {
            allocator_traits_allocator_const_PrivateName_ptr::deallocate(
                __split_buffer_size_layout_1db3::__get_allocator(this as *mut __split_buffer_size_layout_1db3),
                __split_buffer_size_layout_1db3::__front_cap(this as *mut __split_buffer_size_layout_1db3),
                __split_buffer_size_layout_1db3::capacity(this as *const __split_buffer_size_layout_1db3),
            );
        }
    }
}

impl __split_buffer_01ce {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::clear(this);
        if !__split_buffer_size_layout_285a::__front_cap(this as *mut __split_buffer_size_layout_285a).is_null() {
            allocator_traits_allocator_const_Program_ptr::deallocate(
                __split_buffer_size_layout_285a::__get_allocator(this as *mut __split_buffer_size_layout_285a),
                __split_buffer_size_layout_285a::__front_cap(this as *mut __split_buffer_size_layout_285a),
                __split_buffer_size_layout_285a::capacity(this as *const __split_buffer_size_layout_285a),
            );
        }
    }
}

impl __split_buffer_9d20 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::clear(this);
        if !__split_buffer_size_layout_66ed::__front_cap(this as *mut __split_buffer_size_layout_66ed).is_null() {
            allocator_traits_allocator_const_Variable_ptr::deallocate(
                __split_buffer_size_layout_66ed::__get_allocator(this as *mut __split_buffer_size_layout_66ed),
                __split_buffer_size_layout_66ed::__front_cap(this as *mut __split_buffer_size_layout_66ed),
                __split_buffer_size_layout_66ed::capacity(this as *const __split_buffer_size_layout_66ed),
            );
        }
    }
}

impl __split_buffer_Slot_516e {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::clear(this);
        if !__split_buffer_size_layout_5c62::__front_cap(this as *mut __split_buffer_size_layout_5c62).is_null() {
            __Cr_allocator_traits_allocator_Slot_6f8a1::deallocate(
                __split_buffer_size_layout_5c62::__get_allocator(this as *mut __split_buffer_size_layout_5c62),
                __split_buffer_size_layout_5c62::__front_cap(this as *mut __split_buffer_size_layout_5c62),
                __split_buffer_size_layout_5c62::capacity(this as *const __split_buffer_size_layout_5c62),
            );
        }
    }
}

impl __split_buffer_Hit_883f {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::clear(this);
        if !__split_buffer_size_layout_54be::__front_cap(this as *mut __split_buffer_size_layout_54be).is_null() {
            allocator_traits_allocator_Hit::deallocate(
                __split_buffer_size_layout_54be::__get_allocator(this as *mut __split_buffer_size_layout_54be),
                __split_buffer_size_layout_54be::__front_cap(this as *mut __split_buffer_size_layout_54be),
                __split_buffer_size_layout_54be::capacity(this as *const __split_buffer_size_layout_54be),
            );
        }
    }
}

impl __split_buffer_HostObject_4fb2 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::clear(this);
        if !__split_buffer_size_layout_9cc0::__front_cap(this as *mut __split_buffer_size_layout_9cc0).is_null() {
            allocator_traits_allocator_HostObject::deallocate(
                __split_buffer_size_layout_9cc0::__get_allocator(this as *mut __split_buffer_size_layout_9cc0),
                __split_buffer_size_layout_9cc0::__front_cap(this as *mut __split_buffer_size_layout_9cc0),
                __split_buffer_size_layout_9cc0::capacity(this as *const __split_buffer_size_layout_9cc0),
            );
        }
    }
}

impl __split_buffer_Param_3352 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::clear(this);
        if !__split_buffer_size_layout_d8f2::__front_cap(this as *mut __split_buffer_size_layout_d8f2).is_null() {
            allocator_traits_allocator_Param::deallocate(
                __split_buffer_size_layout_d8f2::__get_allocator(this as *mut __split_buffer_size_layout_d8f2),
                __split_buffer_size_layout_d8f2::__front_cap(this as *mut __split_buffer_size_layout_d8f2),
                __split_buffer_size_layout_d8f2::capacity(this as *const __split_buffer_size_layout_d8f2),
            );
        }
    }
}

impl __split_buffer_Entry_be79 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::clear(this);
        if !__split_buffer_size_layout_916b::__front_cap(this as *mut __split_buffer_size_layout_916b).is_null() {
            allocator_traits_allocator_Entry::deallocate(
                __split_buffer_size_layout_916b::__get_allocator(this as *mut __split_buffer_size_layout_916b),
                __split_buffer_size_layout_916b::__front_cap(this as *mut __split_buffer_size_layout_916b),
                __split_buffer_size_layout_916b::capacity(this as *const __split_buffer_size_layout_916b),
            );
        }
    }
}

impl __split_buffer_Rule_a08e {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::clear(this);
        if !__split_buffer_size_layout_adc0::__front_cap(this as *mut __split_buffer_size_layout_adc0).is_null() {
            allocator_traits_allocator_Rule::deallocate(
                __split_buffer_size_layout_adc0::__get_allocator(this as *mut __split_buffer_size_layout_adc0),
                __split_buffer_size_layout_adc0::__front_cap(this as *mut __split_buffer_size_layout_adc0),
                __split_buffer_size_layout_adc0::capacity(this as *const __split_buffer_size_layout_adc0),
            );
        }
    }
}

impl __split_buffer_ViewInfo_b169 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::clear(this);
        if !__split_buffer_size_layout_a088::__front_cap(this as *mut __split_buffer_size_layout_a088).is_null() {
            allocator_traits_allocator_ViewInfo::deallocate(
                __split_buffer_size_layout_a088::__get_allocator(this as *mut __split_buffer_size_layout_a088),
                __split_buffer_size_layout_a088::__front_cap(this as *mut __split_buffer_size_layout_a088),
                __split_buffer_size_layout_a088::capacity(this as *const __split_buffer_size_layout_a088),
            );
        }
    }
}

impl __split_buffer_Global_758d {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::clear(this);
        if !__split_buffer_size_layout_c23a::__front_cap(this as *mut __split_buffer_size_layout_c23a).is_null() {
            allocator_traits_allocator_Global::deallocate(
                __split_buffer_size_layout_c23a::__get_allocator(this as *mut __split_buffer_size_layout_c23a),
                __split_buffer_size_layout_c23a::__front_cap(this as *mut __split_buffer_size_layout_c23a),
                __split_buffer_size_layout_c23a::capacity(this as *const __split_buffer_size_layout_c23a),
            );
        }
    }
}

impl __split_buffer_MemberSlot_d1a3 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::clear(this);
        if !__split_buffer_size_layout_74ff::__front_cap(this as *mut __split_buffer_size_layout_74ff).is_null() {
            allocator_traits_allocator_MemberSlot::deallocate(
                __split_buffer_size_layout_74ff::__get_allocator(this as *mut __split_buffer_size_layout_74ff),
                __split_buffer_size_layout_74ff::__front_cap(this as *mut __split_buffer_size_layout_74ff),
                __split_buffer_size_layout_74ff::capacity(this as *const __split_buffer_size_layout_74ff),
            );
        }
    }
}

impl __split_buffer_Slot_83f8 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::clear(this);
        if !__split_buffer_size_layout_2d31::__front_cap(this as *mut __split_buffer_size_layout_2d31).is_null() {
            __Cr_allocator_traits_allocator_Slot_7cb2d::deallocate(
                __split_buffer_size_layout_2d31::__get_allocator(this as *mut __split_buffer_size_layout_2d31),
                __split_buffer_size_layout_2d31::__front_cap(this as *mut __split_buffer_size_layout_2d31),
                __split_buffer_size_layout_2d31::capacity(this as *const __split_buffer_size_layout_2d31),
            );
        }
    }
}

impl __split_buffer_BuiltinFunction_54f8 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::clear(this);
        if !__split_buffer_size_layout_ece6::__front_cap(this as *mut __split_buffer_size_layout_ece6).is_null() {
            allocator_traits_allocator_BuiltinFunction::deallocate(
                __split_buffer_size_layout_ece6::__get_allocator(this as *mut __split_buffer_size_layout_ece6),
                __split_buffer_size_layout_ece6::__front_cap(this as *mut __split_buffer_size_layout_ece6),
                __split_buffer_size_layout_ece6::capacity(this as *const __split_buffer_size_layout_ece6),
            );
        }
    }
}

impl __split_buffer_BuiltinGlobal_40b5 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::clear(this);
        if !__split_buffer_size_layout_ac33::__front_cap(this as *mut __split_buffer_size_layout_ac33).is_null() {
            allocator_traits_allocator_BuiltinGlobal::deallocate(
                __split_buffer_size_layout_ac33::__get_allocator(this as *mut __split_buffer_size_layout_ac33),
                __split_buffer_size_layout_ac33::__front_cap(this as *mut __split_buffer_size_layout_ac33),
                __split_buffer_size_layout_ac33::capacity(this as *const __split_buffer_size_layout_ac33),
            );
        }
    }
}

impl __split_buffer_BuiltinType_b7db {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::clear(this);
        if !__split_buffer_size_layout_7f9a::__front_cap(this as *mut __split_buffer_size_layout_7f9a).is_null() {
            allocator_traits_allocator_BuiltinType::deallocate(
                __split_buffer_size_layout_7f9a::__get_allocator(this as *mut __split_buffer_size_layout_7f9a),
                __split_buffer_size_layout_7f9a::__front_cap(this as *mut __split_buffer_size_layout_7f9a),
                __split_buffer_size_layout_7f9a::capacity(this as *const __split_buffer_size_layout_7f9a),
            );
        }
    }
}

impl __split_buffer_CaptureTrigger_69c2 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::clear(this);
        if !__split_buffer_size_layout_8342::__front_cap(this as *mut __split_buffer_size_layout_8342).is_null() {
            allocator_traits_allocator_CaptureTrigger::deallocate(
                __split_buffer_size_layout_8342::__get_allocator(this as *mut __split_buffer_size_layout_8342),
                __split_buffer_size_layout_8342::__front_cap(this as *mut __split_buffer_size_layout_8342),
                __split_buffer_size_layout_8342::capacity(this as *const __split_buffer_size_layout_8342),
            );
        }
    }
}

impl __split_buffer_Member_ecce {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::clear(this);
        if !__split_buffer_size_layout_e214::__front_cap(this as *mut __split_buffer_size_layout_e214).is_null() {
            allocator_traits_allocator_Member::deallocate(
                __split_buffer_size_layout_e214::__get_allocator(this as *mut __split_buffer_size_layout_e214),
                __split_buffer_size_layout_e214::__front_cap(this as *mut __split_buffer_size_layout_e214),
                __split_buffer_size_layout_e214::capacity(this as *const __split_buffer_size_layout_e214),
            );
        }
    }
}

impl __split_buffer_Region_4f05 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::clear(this);
        if !__split_buffer_size_layout_8802::__front_cap(this as *mut __split_buffer_size_layout_8802).is_null() {
            allocator_traits_allocator_Region::deallocate(
                __split_buffer_size_layout_8802::__get_allocator(this as *mut __split_buffer_size_layout_8802),
                __split_buffer_size_layout_8802::__front_cap(this as *mut __split_buffer_size_layout_8802),
                __split_buffer_size_layout_8802::capacity(this as *const __split_buffer_size_layout_8802),
            );
        }
    }
}

impl __split_buffer_WatchRun_88fc {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::clear(this);
        if !__split_buffer_size_layout_14d6::__front_cap(this as *mut __split_buffer_size_layout_14d6).is_null() {
            allocator_traits_allocator_WatchRun::deallocate(
                __split_buffer_size_layout_14d6::__get_allocator(this as *mut __split_buffer_size_layout_14d6),
                __split_buffer_size_layout_14d6::__front_cap(this as *mut __split_buffer_size_layout_14d6),
                __split_buffer_size_layout_14d6::capacity(this as *const __split_buffer_size_layout_14d6),
            );
        }
    }
}

impl __split_buffer_DiscoveredApi_90db {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::clear(this);
        if !__split_buffer_size_layout_5f45::__front_cap(this as *mut __split_buffer_size_layout_5f45).is_null() {
            allocator_traits_allocator_DiscoveredApi::deallocate(
                __split_buffer_size_layout_5f45::__get_allocator(this as *mut __split_buffer_size_layout_5f45),
                __split_buffer_size_layout_5f45::__front_cap(this as *mut __split_buffer_size_layout_5f45),
                __split_buffer_size_layout_5f45::capacity(this as *const __split_buffer_size_layout_5f45),
            );
        }
    }
}

impl __split_buffer_DiscoveredMember_74e2 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::clear(this);
        if !__split_buffer_size_layout_eda0::__front_cap(this as *mut __split_buffer_size_layout_eda0).is_null() {
            allocator_traits_allocator_DiscoveredMember::deallocate(
                __split_buffer_size_layout_eda0::__get_allocator(this as *mut __split_buffer_size_layout_eda0),
                __split_buffer_size_layout_eda0::__front_cap(this as *mut __split_buffer_size_layout_eda0),
                __split_buffer_size_layout_eda0::capacity(this as *const __split_buffer_size_layout_eda0),
            );
        }
    }
}

impl __split_buffer_EnumList_8202 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::clear(this);
        if !__split_buffer_size_layout_fee3::__front_cap(this as *mut __split_buffer_size_layout_fee3).is_null() {
            allocator_traits_allocator_EnumList::deallocate(
                __split_buffer_size_layout_fee3::__get_allocator(this as *mut __split_buffer_size_layout_fee3),
                __split_buffer_size_layout_fee3::__front_cap(this as *mut __split_buffer_size_layout_fee3),
                __split_buffer_size_layout_fee3::capacity(this as *const __split_buffer_size_layout_fee3),
            );
        }
    }
}

impl __split_buffer_484a {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::clear(this);
        if !__split_buffer_size_layout_4d7e::__front_cap(this as *mut __split_buffer_size_layout_4d7e).is_null() {
            allocator_traits_772d::deallocate(
                __split_buffer_size_layout_4d7e::__get_allocator(this as *mut __split_buffer_size_layout_4d7e),
                __split_buffer_size_layout_4d7e::__front_cap(this as *mut __split_buffer_size_layout_4d7e),
                __split_buffer_size_layout_4d7e::capacity(this as *const __split_buffer_size_layout_4d7e),
            );
        }
    }
}

impl __split_buffer_ExploreArg_21f7 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::clear(this);
        if !__split_buffer_size_layout_6685::__front_cap(this as *mut __split_buffer_size_layout_6685).is_null() {
            allocator_traits_allocator_ExploreArg::deallocate(
                __split_buffer_size_layout_6685::__get_allocator(this as *mut __split_buffer_size_layout_6685),
                __split_buffer_size_layout_6685::__front_cap(this as *mut __split_buffer_size_layout_6685),
                __split_buffer_size_layout_6685::capacity(this as *const __split_buffer_size_layout_6685),
            );
        }
    }
}

impl __split_buffer_ExploreProbe_039b {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::clear(this);
        if !__split_buffer_size_layout_42d0::__front_cap(this as *mut __split_buffer_size_layout_42d0).is_null() {
            allocator_traits_allocator_ExploreProbe::deallocate(
                __split_buffer_size_layout_42d0::__get_allocator(this as *mut __split_buffer_size_layout_42d0),
                __split_buffer_size_layout_42d0::__front_cap(this as *mut __split_buffer_size_layout_42d0),
                __split_buffer_size_layout_42d0::capacity(this as *const __split_buffer_size_layout_42d0),
            );
        }
    }
}

impl __split_buffer_TargetFlagEntry_6e3e {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::clear(this);
        if !__split_buffer_size_layout_750e::__front_cap(this as *mut __split_buffer_size_layout_750e).is_null() {
            allocator_traits_allocator_TargetFlagEntry::deallocate(
                __split_buffer_size_layout_750e::__get_allocator(this as *mut __split_buffer_size_layout_750e),
                __split_buffer_size_layout_750e::__front_cap(this as *mut __split_buffer_size_layout_750e),
                __split_buffer_size_layout_750e::capacity(this as *const __split_buffer_size_layout_750e),
            );
        }
    }
}

impl __split_buffer_GenContext_90cf {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::clear(this);
        if !__split_buffer_size_layout_4347::__front_cap(this as *mut __split_buffer_size_layout_4347).is_null() {
            allocator_traits_allocator_GenContext::deallocate(
                __split_buffer_size_layout_4347::__get_allocator(this as *mut __split_buffer_size_layout_4347),
                __split_buffer_size_layout_4347::__front_cap(this as *mut __split_buffer_size_layout_4347),
                __split_buffer_size_layout_4347::capacity(this as *const __split_buffer_size_layout_4347),
            );
        }
    }
}

impl __split_buffer_Generator_ptr_6cab {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::clear(this);
        if !__split_buffer_size_layout_0377::__front_cap(this as *mut __split_buffer_size_layout_0377).is_null() {
            allocator_traits_allocator_Generator_ptr::deallocate(
                __split_buffer_size_layout_0377::__get_allocator(this as *mut __split_buffer_size_layout_0377),
                __split_buffer_size_layout_0377::__front_cap(this as *mut __split_buffer_size_layout_0377),
                __split_buffer_size_layout_0377::capacity(this as *const __split_buffer_size_layout_0377),
            );
        }
    }
}

impl __split_buffer_JsType_b5a1 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::clear(this);
        if !__split_buffer_size_layout_344a::__front_cap(this as *mut __split_buffer_size_layout_344a).is_null() {
            allocator_traits_allocator_JsType::deallocate(
                __split_buffer_size_layout_344a::__get_allocator(this as *mut __split_buffer_size_layout_344a),
                __split_buffer_size_layout_344a::__front_cap(this as *mut __split_buffer_size_layout_344a),
                __split_buffer_size_layout_344a::capacity(this as *const __split_buffer_size_layout_344a),
            );
        }
    }
}

impl __split_buffer_JsonValue_8b83 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::clear(this);
        if !__split_buffer_size_layout_9c88::__front_cap(this as *mut __split_buffer_size_layout_9c88).is_null() {
            allocator_traits_allocator_JsonValue::deallocate(
                __split_buffer_size_layout_9c88::__get_allocator(this as *mut __split_buffer_size_layout_9c88),
                __split_buffer_size_layout_9c88::__front_cap(this as *mut __split_buffer_size_layout_9c88),
                __split_buffer_size_layout_9c88::capacity(this as *const __split_buffer_size_layout_9c88),
            );
        }
    }
}

impl __split_buffer_KnownKey_751b {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::clear(this);
        if !__split_buffer_size_layout_a836::__front_cap(this as *mut __split_buffer_size_layout_a836).is_null() {
            allocator_traits_allocator_KnownKey::deallocate(
                __split_buffer_size_layout_a836::__get_allocator(this as *mut __split_buffer_size_layout_a836),
                __split_buffer_size_layout_a836::__front_cap(this as *mut __split_buffer_size_layout_a836),
                __split_buffer_size_layout_a836::capacity(this as *const __split_buffer_size_layout_a836),
            );
        }
    }
}

impl __split_buffer_Mutator_ptr_aa2e {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::clear(this);
        if !__split_buffer_size_layout_f287::__front_cap(this as *mut __split_buffer_size_layout_f287).is_null() {
            allocator_traits_allocator_Mutator_ptr::deallocate(
                __split_buffer_size_layout_f287::__get_allocator(this as *mut __split_buffer_size_layout_f287),
                __split_buffer_size_layout_f287::__front_cap(this as *mut __split_buffer_size_layout_f287),
                __split_buffer_size_layout_f287::capacity(this as *const __split_buffer_size_layout_f287),
            );
        }
    }
}

impl __split_buffer_OptionsBag_a354 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::clear(this);
        if !__split_buffer_size_layout_dd37::__front_cap(this as *mut __split_buffer_size_layout_dd37).is_null() {
            allocator_traits_allocator_OptionsBag::deallocate(
                __split_buffer_size_layout_dd37::__get_allocator(this as *mut __split_buffer_size_layout_dd37),
                __split_buffer_size_layout_dd37::__front_cap(this as *mut __split_buffer_size_layout_dd37),
                __split_buffer_size_layout_dd37::capacity(this as *const __split_buffer_size_layout_dd37),
            );
        }
    }
}

impl __split_buffer_PrivateName_161a {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::clear(this);
        if !__split_buffer_size_layout_d69d::__front_cap(this as *mut __split_buffer_size_layout_d69d).is_null() {
            allocator_traits_allocator_PrivateName::deallocate(
                __split_buffer_size_layout_d69d::__get_allocator(this as *mut __split_buffer_size_layout_d69d),
                __split_buffer_size_layout_d69d::__front_cap(this as *mut __split_buffer_size_layout_d69d),
                __split_buffer_size_layout_d69d::capacity(this as *const __split_buffer_size_layout_d69d),
            );
        }
    }
}

impl __split_buffer_Reducer_ptr_a5a6 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::clear(this);
        if !__split_buffer_size_layout_f472::__front_cap(this as *mut __split_buffer_size_layout_f472).is_null() {
            allocator_traits_allocator_Reducer_ptr::deallocate(
                __split_buffer_size_layout_f472::__get_allocator(this as *mut __split_buffer_size_layout_f472),
                __split_buffer_size_layout_f472::__front_cap(this as *mut __split_buffer_size_layout_f472),
                __split_buffer_size_layout_f472::capacity(this as *const __split_buffer_size_layout_f472),
            );
        }
    }
}

impl __split_buffer_Tunable_ptr_cfb0 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::clear(this);
        if !__split_buffer_size_layout_993c::__front_cap(this as *mut __split_buffer_size_layout_993c).is_null() {
            allocator_traits_allocator_Tunable_ptr::deallocate(
                __split_buffer_size_layout_993c::__get_allocator(this as *mut __split_buffer_size_layout_993c),
                __split_buffer_size_layout_993c::__front_cap(this as *mut __split_buffer_size_layout_993c),
                __split_buffer_size_layout_993c::capacity(this as *const __split_buffer_size_layout_993c),
            );
        }
    }
}

impl __split_buffer_Variable_e2cb {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::clear(this);
        if !__split_buffer_size_layout_87be::__front_cap(this as *mut __split_buffer_size_layout_87be).is_null() {
            allocator_traits_allocator_Variable::deallocate(
                __split_buffer_size_layout_87be::__get_allocator(this as *mut __split_buffer_size_layout_87be),
                __split_buffer_size_layout_87be::__front_cap(this as *mut __split_buffer_size_layout_87be),
                __split_buffer_size_layout_87be::capacity(this as *const __split_buffer_size_layout_87be),
            );
        }
    }
}

impl __split_buffer_WasmSignature_24fb {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::clear(this);
        if !__split_buffer_size_layout_66af::__front_cap(this as *mut __split_buffer_size_layout_66af).is_null() {
            allocator_traits_allocator_WasmSignature::deallocate(
                __split_buffer_size_layout_66af::__get_allocator(this as *mut __split_buffer_size_layout_66af),
                __split_buffer_size_layout_66af::__front_cap(this as *mut __split_buffer_size_layout_66af),
                __split_buffer_size_layout_66af::capacity(this as *const __split_buffer_size_layout_66af),
            );
        }
    }
}

impl __split_buffer_WasmType_95fc {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::clear(this);
        if !__split_buffer_size_layout_ae06::__front_cap(this as *mut __split_buffer_size_layout_ae06).is_null() {
            allocator_traits_allocator_WasmType::deallocate(
                __split_buffer_size_layout_ae06::__get_allocator(this as *mut __split_buffer_size_layout_ae06),
                __split_buffer_size_layout_ae06::__front_cap(this as *mut __split_buffer_size_layout_ae06),
                __split_buffer_size_layout_ae06::capacity(this as *const __split_buffer_size_layout_ae06),
            );
        }
    }
}

impl __split_buffer_Destructor_5ecb {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::clear(this);
        if !__split_buffer_size_layout_8a17::__front_cap(this as *mut __split_buffer_size_layout_8a17).is_null() {
            allocator_traits_allocator_Destructor::deallocate(
                __split_buffer_size_layout_8a17::__get_allocator(this as *mut __split_buffer_size_layout_8a17),
                __split_buffer_size_layout_8a17::__front_cap(this as *mut __split_buffer_size_layout_8a17),
                __split_buffer_size_layout_8a17::capacity(this as *const __split_buffer_size_layout_8a17),
            );
        }
    }
}

impl __split_buffer_Segment_fdfb {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::clear(this);
        if !__split_buffer_size_layout_c989::__front_cap(this as *mut __split_buffer_size_layout_c989).is_null() {
            allocator_traits_allocator_Segment::deallocate(
                __split_buffer_size_layout_c989::__get_allocator(this as *mut __split_buffer_size_layout_c989),
                __split_buffer_size_layout_c989::__front_cap(this as *mut __split_buffer_size_layout_c989),
                __split_buffer_size_layout_c989::capacity(this as *const __split_buffer_size_layout_c989),
            );
        }
    }
}

impl __split_buffer_Binding_ptr_da25 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::clear(this);
        if !__split_buffer_pointer_layout_7672::__front_cap(this as *mut __split_buffer_pointer_layout_7672).is_null() {
            allocator_traits_allocator_Binding_ptr::deallocate(
                __split_buffer_pointer_layout_7672::__get_allocator(this as *mut __split_buffer_pointer_layout_7672),
                __split_buffer_pointer_layout_7672::__front_cap(this as *mut __split_buffer_pointer_layout_7672),
                __split_buffer_pointer_layout_7672::capacity(this as *const __split_buffer_pointer_layout_7672),
            );
        }
    }
}

impl __split_buffer_Binding_ptr_04d1 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::clear(this);
        if !__split_buffer_size_layout_ad73::__front_cap(this as *mut __split_buffer_size_layout_ad73).is_null() {
            allocator_traits_allocator_Binding_ptr::deallocate(
                __split_buffer_size_layout_ad73::__get_allocator(this as *mut __split_buffer_size_layout_ad73),
                __split_buffer_size_layout_ad73::__front_cap(this as *mut __split_buffer_size_layout_ad73),
                __split_buffer_size_layout_ad73::capacity(this as *const __split_buffer_size_layout_ad73),
            );
        }
    }
}

impl __split_buffer_Expression_ptr_fe4e {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::clear(this);
        if !__split_buffer_size_layout_5f25::__front_cap(this as *mut __split_buffer_size_layout_5f25).is_null() {
            allocator_traits_allocator_Expression_ptr::deallocate(
                __split_buffer_size_layout_5f25::__get_allocator(this as *mut __split_buffer_size_layout_5f25),
                __split_buffer_size_layout_5f25::__front_cap(this as *mut __split_buffer_size_layout_5f25),
                __split_buffer_size_layout_5f25::capacity(this as *const __split_buffer_size_layout_5f25),
            );
        }
    }
}

impl __split_buffer_Identifier_ptr_a22b {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::clear(this);
        if !__split_buffer_size_layout_d97b::__front_cap(this as *mut __split_buffer_size_layout_d97b).is_null() {
            allocator_traits_allocator_Identifier_ptr::deallocate(
                __split_buffer_size_layout_d97b::__get_allocator(this as *mut __split_buffer_size_layout_d97b),
                __split_buffer_size_layout_d97b::__front_cap(this as *mut __split_buffer_size_layout_d97b),
                __split_buffer_size_layout_d97b::capacity(this as *const __split_buffer_size_layout_d97b),
            );
        }
    }
}

impl __split_buffer_Node_ptr_19c8 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::clear(this);
        if !__split_buffer_size_layout_bb28::__front_cap(this as *mut __split_buffer_size_layout_bb28).is_null() {
            allocator_traits_allocator_Node_ptr::deallocate(
                __split_buffer_size_layout_bb28::__get_allocator(this as *mut __split_buffer_size_layout_bb28),
                __split_buffer_size_layout_bb28::__front_cap(this as *mut __split_buffer_size_layout_bb28),
                __split_buffer_size_layout_bb28::capacity(this as *const __split_buffer_size_layout_bb28),
            );
        }
    }
}

impl __split_buffer_NodeSpan_7642 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::clear(this);
        if !__split_buffer_size_layout_82e6::__front_cap(this as *mut __split_buffer_size_layout_82e6).is_null() {
            allocator_traits_allocator_NodeSpan::deallocate(
                __split_buffer_size_layout_82e6::__get_allocator(this as *mut __split_buffer_size_layout_82e6),
                __split_buffer_size_layout_82e6::__front_cap(this as *mut __split_buffer_size_layout_82e6),
                __split_buffer_size_layout_82e6::capacity(this as *const __split_buffer_size_layout_82e6),
            );
        }
    }
}

impl __split_buffer_FunctionState_b8b6 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::clear(this);
        if !__split_buffer_size_layout_0d99::__front_cap(this as *mut __split_buffer_size_layout_0d99).is_null() {
            allocator_traits_allocator_FunctionState::deallocate(
                __split_buffer_size_layout_0d99::__get_allocator(this as *mut __split_buffer_size_layout_0d99),
                __split_buffer_size_layout_0d99::__front_cap(this as *mut __split_buffer_size_layout_0d99),
                __split_buffer_size_layout_0d99::capacity(this as *const __split_buffer_size_layout_0d99),
            );
        }
    }
}

impl __split_buffer_Scope_ptr_1b29 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::clear(this);
        if !__split_buffer_pointer_layout_2e45::__front_cap(this as *mut __split_buffer_pointer_layout_2e45).is_null() {
            allocator_traits_allocator_Scope_ptr::deallocate(
                __split_buffer_pointer_layout_2e45::__get_allocator(this as *mut __split_buffer_pointer_layout_2e45),
                __split_buffer_pointer_layout_2e45::__front_cap(this as *mut __split_buffer_pointer_layout_2e45),
                __split_buffer_pointer_layout_2e45::capacity(this as *const __split_buffer_pointer_layout_2e45),
            );
        }
    }
}

impl __split_buffer_Scope_ptr_f980 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::clear(this);
        if !__split_buffer_size_layout_4457::__front_cap(this as *mut __split_buffer_size_layout_4457).is_null() {
            allocator_traits_allocator_Scope_ptr::deallocate(
                __split_buffer_size_layout_4457::__get_allocator(this as *mut __split_buffer_size_layout_4457),
                __split_buffer_size_layout_4457::__front_cap(this as *mut __split_buffer_size_layout_4457),
                __split_buffer_size_layout_4457::capacity(this as *const __split_buffer_size_layout_4457),
            );
        }
    }
}

impl __split_buffer_AnnexBFunction_c509 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::clear(this);
        if !__split_buffer_size_layout_4b4a::__front_cap(this as *mut __split_buffer_size_layout_4b4a).is_null() {
            allocator_traits_allocator_AnnexBFunction::deallocate(
                __split_buffer_size_layout_4b4a::__get_allocator(this as *mut __split_buffer_size_layout_4b4a),
                __split_buffer_size_layout_4b4a::__front_cap(this as *mut __split_buffer_size_layout_4b4a),
                __split_buffer_size_layout_4b4a::capacity(this as *const __split_buffer_size_layout_4b4a),
            );
        }
    }
}

impl __split_buffer_PendingReference_0995 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::clear(this);
        if !__split_buffer_size_layout_8968::__front_cap(this as *mut __split_buffer_size_layout_8968).is_null() {
            allocator_traits_allocator_PendingReference::deallocate(
                __split_buffer_size_layout_8968::__get_allocator(this as *mut __split_buffer_size_layout_8968),
                __split_buffer_size_layout_8968::__front_cap(this as *mut __split_buffer_size_layout_8968),
                __split_buffer_size_layout_8968::capacity(this as *const __split_buffer_size_layout_8968),
            );
        }
    }
}

impl __split_buffer_Statement_ptr_0980 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::clear(this);
        if !__split_buffer_size_layout_7e84::__front_cap(this as *mut __split_buffer_size_layout_7e84).is_null() {
            allocator_traits_allocator_Statement_ptr::deallocate(
                __split_buffer_size_layout_7e84::__get_allocator(this as *mut __split_buffer_size_layout_7e84),
                __split_buffer_size_layout_7e84::__front_cap(this as *mut __split_buffer_size_layout_7e84),
                __split_buffer_size_layout_7e84::capacity(this as *const __split_buffer_size_layout_7e84),
            );
        }
    }
}

impl __split_buffer_SwitchCase_ptr_0ac0 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::clear(this);
        if !__split_buffer_size_layout_cb09::__front_cap(this as *mut __split_buffer_size_layout_cb09).is_null() {
            allocator_traits_allocator_SwitchCase_ptr::deallocate(
                __split_buffer_size_layout_cb09::__get_allocator(this as *mut __split_buffer_size_layout_cb09),
                __split_buffer_size_layout_cb09::__front_cap(this as *mut __split_buffer_size_layout_cb09),
                __split_buffer_size_layout_cb09::capacity(this as *const __split_buffer_size_layout_cb09),
            );
        }
    }
}

impl __split_buffer_359c {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::clear(this);
        if !__split_buffer_size_layout_ebe3::__front_cap(this as *mut __split_buffer_size_layout_ebe3).is_null() {
            allocator_traits_allocator_TemplateElement_ptr::deallocate(
                __split_buffer_size_layout_ebe3::__get_allocator(this as *mut __split_buffer_size_layout_ebe3),
                __split_buffer_size_layout_ebe3::__front_cap(this as *mut __split_buffer_size_layout_ebe3),
                __split_buffer_size_layout_ebe3::capacity(this as *const __split_buffer_size_layout_ebe3),
            );
        }
    }
}

impl __split_buffer_90fa {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::clear(this);
        if !__split_buffer_size_layout_cfdf::__front_cap(this as *mut __split_buffer_size_layout_cfdf).is_null() {
            allocator_traits_allocator_VariableDeclarator_ptr::deallocate(
                __split_buffer_size_layout_cfdf::__get_allocator(this as *mut __split_buffer_size_layout_cfdf),
                __split_buffer_size_layout_cfdf::__front_cap(this as *mut __split_buffer_size_layout_cfdf),
                __split_buffer_size_layout_cfdf::capacity(this as *const __split_buffer_size_layout_cfdf),
            );
        }
    }
}

impl __split_buffer_c31a {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::clear(this);
        if !__split_buffer_size_layout_331a::__front_cap(this as *mut __split_buffer_size_layout_331a).is_null() {
            allocator_traits_48cb::deallocate(
                __split_buffer_size_layout_331a::__get_allocator(this as *mut __split_buffer_size_layout_331a),
                __split_buffer_size_layout_331a::__front_cap(this as *mut __split_buffer_size_layout_331a),
                __split_buffer_size_layout_331a::capacity(this as *const __split_buffer_size_layout_331a),
            );
        }
    }
}

impl __split_buffer_51ae {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::clear(this);
        if !__split_buffer_size_layout_7087::__front_cap(this as *mut __split_buffer_size_layout_7087).is_null() {
            allocator_traits_573f::deallocate(
                __split_buffer_size_layout_7087::__get_allocator(this as *mut __split_buffer_size_layout_7087),
                __split_buffer_size_layout_7087::__front_cap(this as *mut __split_buffer_size_layout_7087),
                __split_buffer_size_layout_7087::capacity(this as *const __split_buffer_size_layout_7087),
            );
        }
    }
}

impl __split_buffer_c3e2 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::clear(this);
        if !__split_buffer_size_layout_b612::__front_cap(this as *mut __split_buffer_size_layout_b612).is_null() {
            allocator_traits_allocator_pair_string_JsonValue::deallocate(
                __split_buffer_size_layout_b612::__get_allocator(this as *mut __split_buffer_size_layout_b612),
                __split_buffer_size_layout_b612::__front_cap(this as *mut __split_buffer_size_layout_b612),
                __split_buffer_size_layout_b612::capacity(this as *const __split_buffer_size_layout_b612),
            );
        }
    }
}

impl __split_buffer_c3fb {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::clear(this);
        if !__split_buffer_size_layout_982e::__front_cap(this as *mut __split_buffer_size_layout_982e).is_null() {
            allocator_traits_allocator_pair_string_view_bool::deallocate(
                __split_buffer_size_layout_982e::__get_allocator(this as *mut __split_buffer_size_layout_982e),
                __split_buffer_size_layout_982e::__front_cap(this as *mut __split_buffer_size_layout_982e),
                __split_buffer_size_layout_982e::capacity(this as *const __split_buffer_size_layout_982e),
            );
        }
    }
}

impl __split_buffer_75cb {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::clear(this);
        if !__split_buffer_size_layout_5696::__front_cap(this as *mut __split_buffer_size_layout_5696).is_null() {
            allocator_traits_allocator_pair_string_view_i32::deallocate(
                __split_buffer_size_layout_5696::__get_allocator(this as *mut __split_buffer_size_layout_5696),
                __split_buffer_size_layout_5696::__front_cap(this as *mut __split_buffer_size_layout_5696),
                __split_buffer_size_layout_5696::capacity(this as *const __split_buffer_size_layout_5696),
            );
        }
    }
}

impl __split_buffer_8fcc {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::clear(this);
        if !__split_buffer_size_layout_7290::__front_cap(this as *mut __split_buffer_size_layout_7290).is_null() {
            allocator_traits_a587::deallocate(
                __split_buffer_size_layout_7290::__get_allocator(this as *mut __split_buffer_size_layout_7290),
                __split_buffer_size_layout_7290::__front_cap(this as *mut __split_buffer_size_layout_7290),
                __split_buffer_size_layout_7290::capacity(this as *const __split_buffer_size_layout_7290),
            );
        }
    }
}

impl __split_buffer_pair_u32_f64_9e20 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::clear(this);
        if !__split_buffer_size_layout_0165::__front_cap(this as *mut __split_buffer_size_layout_0165).is_null() {
            allocator_traits_allocator_pair_u32_f64::deallocate(
                __split_buffer_size_layout_0165::__get_allocator(this as *mut __split_buffer_size_layout_0165),
                __split_buffer_size_layout_0165::__front_cap(this as *mut __split_buffer_size_layout_0165),
                __split_buffer_size_layout_0165::capacity(this as *const __split_buffer_size_layout_0165),
            );
        }
    }
}

impl __split_buffer_ProgramPtr_bd7f {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::clear(this);
        if !__split_buffer_size_layout_8845::__front_cap(this as *mut __split_buffer_size_layout_8845).is_null() {
            allocator_traits_allocator_ProgramPtr::deallocate(
                __split_buffer_size_layout_8845::__get_allocator(this as *mut __split_buffer_size_layout_8845),
                __split_buffer_size_layout_8845::__front_cap(this as *mut __split_buffer_size_layout_8845),
                __split_buffer_size_layout_8845::capacity(this as *const __split_buffer_size_layout_8845),
            );
        }
    }
}

impl __split_buffer_string_ptr_3201 {
    #[inline]
    pub unsafe fn __Cr_dtor_e6752(this: *mut Self) {
        Self::__Cr_clear_5c531(this);
        if !__split_buffer_pointer_layout_1e63::__Cr___front_cap_1433f(this as *mut __split_buffer_pointer_layout_1e63)
            .is_null()
        {
            allocator_traits_allocator_string_ptr::__Cr_deallocate_allocator_string_ptr_ref_string_ptr_ptr_usize_243fb(
                __split_buffer_pointer_layout_1e63::__Cr___get_allocator_0a5ac(
                    this as *mut __split_buffer_pointer_layout_1e63,
                ),
                __split_buffer_pointer_layout_1e63::__Cr___front_cap_1433f(
                    this as *mut __split_buffer_pointer_layout_1e63,
                ),
                __split_buffer_pointer_layout_1e63::__Cr_capacity_const_a20d7(
                    this as *const __split_buffer_pointer_layout_1e63,
                ),
            );
        }
    }
}

impl __split_buffer_thread_2c8b {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::clear(this);
        if !__split_buffer_size_layout_b7b8::__front_cap(this as *mut __split_buffer_size_layout_b7b8).is_null() {
            allocator_traits_allocator_thread::deallocate(
                __split_buffer_size_layout_b7b8::__get_allocator(this as *mut __split_buffer_size_layout_b7b8),
                __split_buffer_size_layout_b7b8::__front_cap(this as *mut __split_buffer_size_layout_b7b8),
                __split_buffer_size_layout_b7b8::capacity(this as *const __split_buffer_size_layout_b7b8),
            );
        }
    }
}

impl __split_buffer_7e43 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::clear(this);
        if !__split_buffer_size_layout_29ac::__front_cap(this as *mut __split_buffer_size_layout_29ac).is_null() {
            allocator_traits_allocator_unique_ptr_Generator::deallocate(
                __split_buffer_size_layout_29ac::__get_allocator(this as *mut __split_buffer_size_layout_29ac),
                __split_buffer_size_layout_29ac::__front_cap(this as *mut __split_buffer_size_layout_29ac),
                __split_buffer_size_layout_29ac::capacity(this as *const __split_buffer_size_layout_29ac),
            );
        }
    }
}

impl __split_buffer_26b7 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::clear(this);
        if !__split_buffer_size_layout_e771::__front_cap(this as *mut __split_buffer_size_layout_e771).is_null() {
            allocator_traits_allocator_unique_ptr_Mutator::deallocate(
                __split_buffer_size_layout_e771::__get_allocator(this as *mut __split_buffer_size_layout_e771),
                __split_buffer_size_layout_e771::__front_cap(this as *mut __split_buffer_size_layout_e771),
                __split_buffer_size_layout_e771::capacity(this as *const __split_buffer_size_layout_e771),
            );
        }
    }
}

impl __split_buffer_65bc {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::clear(this);
        if !__split_buffer_size_layout_2a23::__front_cap(this as *mut __split_buffer_size_layout_2a23).is_null() {
            allocator_traits_allocator_unique_ptr_Reducer::deallocate(
                __split_buffer_size_layout_2a23::__get_allocator(this as *mut __split_buffer_size_layout_2a23),
                __split_buffer_size_layout_2a23::__front_cap(this as *mut __split_buffer_size_layout_2a23),
                __split_buffer_size_layout_2a23::capacity(this as *const __split_buffer_size_layout_2a23),
            );
        }
    }
}

impl __split_buffer_d768 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::clear(this);
        if !__split_buffer_size_layout_c8be::__front_cap(this as *mut __split_buffer_size_layout_c8be).is_null() {
            allocator_traits_allocator_unique_ptr_Worker::deallocate(
                __split_buffer_size_layout_c8be::__get_allocator(this as *mut __split_buffer_size_layout_c8be),
                __split_buffer_size_layout_c8be::__front_cap(this as *mut __split_buffer_size_layout_c8be),
                __split_buffer_size_layout_c8be::capacity(this as *const __split_buffer_size_layout_c8be),
            );
        }
    }
}

impl __split_buffer_055f {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::clear(this);
        if !__split_buffer_pointer_layout_6586::__front_cap(this as *mut __split_buffer_pointer_layout_6586).is_null() {
            allocator_traits_allocator_vector_ArgSpec_ptr::deallocate(
                __split_buffer_pointer_layout_6586::__get_allocator(this as *mut __split_buffer_pointer_layout_6586),
                __split_buffer_pointer_layout_6586::__front_cap(this as *mut __split_buffer_pointer_layout_6586),
                __split_buffer_pointer_layout_6586::capacity(this as *const __split_buffer_pointer_layout_6586),
            );
        }
    }
}

impl __split_buffer_44aa {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::clear(this);
        if !__split_buffer_size_layout_7b72::__front_cap(this as *mut __split_buffer_size_layout_7b72).is_null() {
            allocator_traits_allocator_vector_Expression_ptr::deallocate(
                __split_buffer_size_layout_7b72::__get_allocator(this as *mut __split_buffer_size_layout_7b72),
                __split_buffer_size_layout_7b72::__front_cap(this as *mut __split_buffer_size_layout_7b72),
                __split_buffer_size_layout_7b72::capacity(this as *const __split_buffer_size_layout_7b72),
            );
        }
    }
}

impl __split_buffer_f90e {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::clear(this);
        if !__split_buffer_size_layout_114d::__front_cap(this as *mut __split_buffer_size_layout_114d).is_null() {
            allocator_traits_e592::deallocate(
                __split_buffer_size_layout_114d::__get_allocator(this as *mut __split_buffer_size_layout_114d),
                __split_buffer_size_layout_114d::__front_cap(this as *mut __split_buffer_size_layout_114d),
                __split_buffer_size_layout_114d::capacity(this as *const __split_buffer_size_layout_114d),
            );
        }
    }
}

impl __split_buffer_00c4 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::clear(this);
        if !__split_buffer_size_layout_5900::__front_cap(this as *mut __split_buffer_size_layout_5900).is_null() {
            allocator_traits_allocator_vector_Statement_ptr::deallocate(
                __split_buffer_size_layout_5900::__get_allocator(this as *mut __split_buffer_size_layout_5900),
                __split_buffer_size_layout_5900::__front_cap(this as *mut __split_buffer_size_layout_5900),
                __split_buffer_size_layout_5900::capacity(this as *const __split_buffer_size_layout_5900),
            );
        }
    }
}

impl __split_buffer_vector_usize_3f75 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::clear(this);
        if !__split_buffer_size_layout_41bc::__front_cap(this as *mut __split_buffer_size_layout_41bc).is_null() {
            allocator_traits_allocator_vector_usize::deallocate(
                __split_buffer_size_layout_41bc::__get_allocator(this as *mut __split_buffer_size_layout_41bc),
                __split_buffer_size_layout_41bc::__front_cap(this as *mut __split_buffer_size_layout_41bc),
                __split_buffer_size_layout_41bc::capacity(this as *const __split_buffer_size_layout_41bc),
            );
        }
    }
}

impl __split_buffer_Binding_ptr_da25 {
    #[inline]
    pub unsafe fn emplace_front_Binding_ptr_ref(this: *mut Self, __args: *mut *mut Binding) {
        if __split_buffer_pointer_layout_7672::__front_spare(this as *const __split_buffer_pointer_layout_7672) == 0 {
            let end = __split_buffer_pointer_layout_7672::end(this as *mut __split_buffer_pointer_layout_7672);
            if __split_buffer_pointer_layout_7672::__back_spare(this as *const __split_buffer_pointer_layout_7672) > 0 {
                // The elements are pressed up against the front of the buffer: we need to move them back a
                // little bit to make `emplace_front` have amortised O(1) complexity.
                let mut d =
                    __split_buffer_pointer_layout_7672::__back_spare(this as *const __split_buffer_pointer_layout_7672)
                        as isize;
                d = d.wrapping_add(1) / 2;
                let new_end: *mut *mut Binding = end.offset(d);
                __split_buffer_pointer_layout_7672::__set_valid_range_Binding_ptr_ptr(
                    this as *mut __split_buffer_pointer_layout_7672,
                    move_backward_Binding_ptr_ptr_Binding_ptr_ptr(
                        __split_buffer_pointer_layout_7672::begin(this as *mut __split_buffer_pointer_layout_7672),
                        end,
                        new_end,
                    ),
                    new_end,
                );
            } else {
                let c: usize = 2usize
                    .wrapping_mul(__split_buffer_pointer_layout_7672::capacity(
                        this as *const __split_buffer_pointer_layout_7672,
                    ))
                    .max(1);
                let mut t = rt::room!(Self);
                Self::ctor(
                    &raw mut t,
                    c,
                    c.wrapping_add(3) / 4,
                    *__split_buffer_pointer_layout_7672::__get_allocator(
                        this as *mut __split_buffer_pointer_layout_7672,
                    ),
                );
                let ___t = rt::guard(&raw mut t);
                Self::__construct_at_end_move_iterator_Binding_ptr_ptr_0(
                    &raw mut t,
                    move_iterator_Binding_ptr_ptr::new(__split_buffer_pointer_layout_7672::begin(
                        this as *mut __split_buffer_pointer_layout_7672,
                    )),
                    move_iterator_Binding_ptr_ptr::new(end),
                );
                __split_buffer_pointer_layout_7672::__swap_without_allocator(
                    this as *mut __split_buffer_pointer_layout_7672,
                    &raw mut t.base,
                );
            }
        }
        allocator_traits_allocator_Binding_ptr::__Cr_construct_Binding_ptr_Binding_ptr_ref_0_allocator_Binding_ptr_ref_Binding_ptr_ptr_Bindi_d6dbc(*__split_buffer_pointer_layout_7672::__get_allocator(this as *mut __split_buffer_pointer_layout_7672), __to_address_Binding_ptr(__split_buffer_pointer_layout_7672::begin(this as *mut __split_buffer_pointer_layout_7672).sub(1)), *__args);
        __split_buffer_pointer_layout_7672::__set_valid_range(
            this as *mut __split_buffer_pointer_layout_7672,
            __split_buffer_pointer_layout_7672::begin(this as *mut __split_buffer_pointer_layout_7672).sub(1),
            __split_buffer_pointer_layout_7672::size(this as *const __split_buffer_pointer_layout_7672).wrapping_add(1),
        );
    }

    #[inline]
    pub unsafe fn emplace_front_Binding_ptr(this: *mut Self, __args: *mut *mut Binding) {
        if __split_buffer_pointer_layout_7672::__front_spare(this as *const __split_buffer_pointer_layout_7672) == 0 {
            let end = __split_buffer_pointer_layout_7672::end(this as *mut __split_buffer_pointer_layout_7672);
            if __split_buffer_pointer_layout_7672::__back_spare(this as *const __split_buffer_pointer_layout_7672) > 0 {
                // The elements are pressed up against the front of the buffer: we need to move them back a
                // little bit to make `emplace_front` have amortised O(1) complexity.
                let mut d =
                    __split_buffer_pointer_layout_7672::__back_spare(this as *const __split_buffer_pointer_layout_7672)
                        as isize;
                d = d.wrapping_add(1) / 2;
                let new_end: *mut *mut Binding = end.offset(d);
                __split_buffer_pointer_layout_7672::__set_valid_range_Binding_ptr_ptr(
                    this as *mut __split_buffer_pointer_layout_7672,
                    move_backward_Binding_ptr_ptr_Binding_ptr_ptr(
                        __split_buffer_pointer_layout_7672::begin(this as *mut __split_buffer_pointer_layout_7672),
                        end,
                        new_end,
                    ),
                    new_end,
                );
            } else {
                let c: usize = 2usize
                    .wrapping_mul(__split_buffer_pointer_layout_7672::capacity(
                        this as *const __split_buffer_pointer_layout_7672,
                    ))
                    .max(1);
                let mut t = rt::room!(Self);
                Self::ctor(
                    &raw mut t,
                    c,
                    c.wrapping_add(3) / 4,
                    *__split_buffer_pointer_layout_7672::__get_allocator(
                        this as *mut __split_buffer_pointer_layout_7672,
                    ),
                );
                let ___t = rt::guard(&raw mut t);
                Self::__construct_at_end_move_iterator_Binding_ptr_ptr_0(
                    &raw mut t,
                    move_iterator_Binding_ptr_ptr::new(__split_buffer_pointer_layout_7672::begin(
                        this as *mut __split_buffer_pointer_layout_7672,
                    )),
                    move_iterator_Binding_ptr_ptr::new(end),
                );
                __split_buffer_pointer_layout_7672::__swap_without_allocator(
                    this as *mut __split_buffer_pointer_layout_7672,
                    &raw mut t.base,
                );
            }
        }
        allocator_traits_allocator_Binding_ptr::construct_Binding_ptr_Binding_ptr_0(
            *__split_buffer_pointer_layout_7672::__get_allocator(this as *mut __split_buffer_pointer_layout_7672),
            __to_address_Binding_ptr(
                __split_buffer_pointer_layout_7672::begin(this as *mut __split_buffer_pointer_layout_7672).sub(1),
            ),
            *__args,
        );
        __split_buffer_pointer_layout_7672::__set_valid_range(
            this as *mut __split_buffer_pointer_layout_7672,
            __split_buffer_pointer_layout_7672::begin(this as *mut __split_buffer_pointer_layout_7672).sub(1),
            __split_buffer_pointer_layout_7672::size(this as *const __split_buffer_pointer_layout_7672).wrapping_add(1),
        );
    }
}

impl __split_buffer_Scope_ptr_1b29 {
    #[inline]
    pub unsafe fn emplace_front_Scope_ptr_ref(this: *mut Self, __args: *mut *mut Scope) {
        if __split_buffer_pointer_layout_2e45::__front_spare(this as *const __split_buffer_pointer_layout_2e45) == 0 {
            let end = __split_buffer_pointer_layout_2e45::end(this as *mut __split_buffer_pointer_layout_2e45);
            if __split_buffer_pointer_layout_2e45::__back_spare(this as *const __split_buffer_pointer_layout_2e45) > 0 {
                // The elements are pressed up against the front of the buffer: we need to move them back a
                // little bit to make `emplace_front` have amortised O(1) complexity.
                let mut d =
                    __split_buffer_pointer_layout_2e45::__back_spare(this as *const __split_buffer_pointer_layout_2e45)
                        as isize;
                d = d.wrapping_add(1) / 2;
                let new_end: *mut *mut Scope = end.offset(d);
                __split_buffer_pointer_layout_2e45::__set_valid_range_Scope_ptr_ptr(
                    this as *mut __split_buffer_pointer_layout_2e45,
                    move_backward_Scope_ptr_ptr_Scope_ptr_ptr(
                        __split_buffer_pointer_layout_2e45::begin(this as *mut __split_buffer_pointer_layout_2e45),
                        end,
                        new_end,
                    ),
                    new_end,
                );
            } else {
                let c: usize = 2usize
                    .wrapping_mul(__split_buffer_pointer_layout_2e45::capacity(
                        this as *const __split_buffer_pointer_layout_2e45,
                    ))
                    .max(1);
                let mut t = rt::room!(Self);
                Self::ctor(
                    &raw mut t,
                    c,
                    c.wrapping_add(3) / 4,
                    *__split_buffer_pointer_layout_2e45::__get_allocator(
                        this as *mut __split_buffer_pointer_layout_2e45,
                    ),
                );
                let ___t = rt::guard(&raw mut t);
                Self::__construct_at_end_move_iterator_Scope_ptr_ptr_0(
                    &raw mut t,
                    move_iterator_Scope_ptr_ptr::new(__split_buffer_pointer_layout_2e45::begin(
                        this as *mut __split_buffer_pointer_layout_2e45,
                    )),
                    move_iterator_Scope_ptr_ptr::new(end),
                );
                __split_buffer_pointer_layout_2e45::__swap_without_allocator(
                    this as *mut __split_buffer_pointer_layout_2e45,
                    &raw mut t.base,
                );
            }
        }
        allocator_traits_allocator_Scope_ptr::__Cr_construct_Scope_ptr_Scope_ptr_ref_0_allocator_Scope_ptr_ref_Scope_ptr_ptr_Scope_ptr_5187f(*__split_buffer_pointer_layout_2e45::__get_allocator(this as *mut __split_buffer_pointer_layout_2e45), __to_address_Scope_ptr(__split_buffer_pointer_layout_2e45::begin(this as *mut __split_buffer_pointer_layout_2e45).sub(1)), *__args);
        __split_buffer_pointer_layout_2e45::__set_valid_range(
            this as *mut __split_buffer_pointer_layout_2e45,
            __split_buffer_pointer_layout_2e45::begin(this as *mut __split_buffer_pointer_layout_2e45).sub(1),
            __split_buffer_pointer_layout_2e45::size(this as *const __split_buffer_pointer_layout_2e45).wrapping_add(1),
        );
    }

    #[inline]
    pub unsafe fn emplace_front_Scope_ptr(this: *mut Self, __args: *mut *mut Scope) {
        if __split_buffer_pointer_layout_2e45::__front_spare(this as *const __split_buffer_pointer_layout_2e45) == 0 {
            let end = __split_buffer_pointer_layout_2e45::end(this as *mut __split_buffer_pointer_layout_2e45);
            if __split_buffer_pointer_layout_2e45::__back_spare(this as *const __split_buffer_pointer_layout_2e45) > 0 {
                // The elements are pressed up against the front of the buffer: we need to move them back a
                // little bit to make `emplace_front` have amortised O(1) complexity.
                let mut d =
                    __split_buffer_pointer_layout_2e45::__back_spare(this as *const __split_buffer_pointer_layout_2e45)
                        as isize;
                d = d.wrapping_add(1) / 2;
                let new_end: *mut *mut Scope = end.offset(d);
                __split_buffer_pointer_layout_2e45::__set_valid_range_Scope_ptr_ptr(
                    this as *mut __split_buffer_pointer_layout_2e45,
                    move_backward_Scope_ptr_ptr_Scope_ptr_ptr(
                        __split_buffer_pointer_layout_2e45::begin(this as *mut __split_buffer_pointer_layout_2e45),
                        end,
                        new_end,
                    ),
                    new_end,
                );
            } else {
                let c: usize = 2usize
                    .wrapping_mul(__split_buffer_pointer_layout_2e45::capacity(
                        this as *const __split_buffer_pointer_layout_2e45,
                    ))
                    .max(1);
                let mut t = rt::room!(Self);
                Self::ctor(
                    &raw mut t,
                    c,
                    c.wrapping_add(3) / 4,
                    *__split_buffer_pointer_layout_2e45::__get_allocator(
                        this as *mut __split_buffer_pointer_layout_2e45,
                    ),
                );
                let ___t = rt::guard(&raw mut t);
                Self::__construct_at_end_move_iterator_Scope_ptr_ptr_0(
                    &raw mut t,
                    move_iterator_Scope_ptr_ptr::new(__split_buffer_pointer_layout_2e45::begin(
                        this as *mut __split_buffer_pointer_layout_2e45,
                    )),
                    move_iterator_Scope_ptr_ptr::new(end),
                );
                __split_buffer_pointer_layout_2e45::__swap_without_allocator(
                    this as *mut __split_buffer_pointer_layout_2e45,
                    &raw mut t.base,
                );
            }
        }
        allocator_traits_allocator_Scope_ptr::construct_Scope_ptr_Scope_ptr_0(
            *__split_buffer_pointer_layout_2e45::__get_allocator(this as *mut __split_buffer_pointer_layout_2e45),
            __to_address_Scope_ptr(
                __split_buffer_pointer_layout_2e45::begin(this as *mut __split_buffer_pointer_layout_2e45).sub(1),
            ),
            *__args,
        );
        __split_buffer_pointer_layout_2e45::__set_valid_range(
            this as *mut __split_buffer_pointer_layout_2e45,
            __split_buffer_pointer_layout_2e45::begin(this as *mut __split_buffer_pointer_layout_2e45).sub(1),
            __split_buffer_pointer_layout_2e45::size(this as *const __split_buffer_pointer_layout_2e45).wrapping_add(1),
        );
    }
}

impl __split_buffer_string_ptr_3201 {
    #[inline]
    pub unsafe fn __Cr_emplace_front_string_ptr_ref_string_ptr_ref_919_916b0(
        this: *mut Self,
        __args: *mut *mut string,
    ) {
        if __split_buffer_pointer_layout_1e63::__Cr___front_spare_const_e6849(
            this as *const __split_buffer_pointer_layout_1e63,
        ) == 0
        {
            let end =
                __split_buffer_pointer_layout_1e63::__Cr_end_b888b(this as *mut __split_buffer_pointer_layout_1e63);
            if __split_buffer_pointer_layout_1e63::__Cr___back_spare_const_cbd9f(
                this as *const __split_buffer_pointer_layout_1e63,
            ) > 0
            {
                // The elements are pressed up against the front of the buffer: we need to move them back a
                // little bit to make `emplace_front` have amortised O(1) complexity.
                let mut d = __split_buffer_pointer_layout_1e63::__Cr___back_spare_const_cbd9f(
                    this as *const __split_buffer_pointer_layout_1e63,
                ) as isize;
                d = d.wrapping_add(1) / 2;
                let new_end: *mut *mut string = end.offset(d);
                __split_buffer_pointer_layout_1e63::__Cr___set_valid_range_string_ptr_ptr_string_ptr_ptr_2b6fa(
                    this as *mut __split_buffer_pointer_layout_1e63,
                    move_backward_string_ptr_ptr_string_ptr_ptr(
                        __split_buffer_pointer_layout_1e63::__Cr_begin_14301(
                            this as *mut __split_buffer_pointer_layout_1e63,
                        ),
                        end,
                        new_end,
                    ),
                    new_end,
                );
            } else {
                let c: usize = 2usize
                    .wrapping_mul(__split_buffer_pointer_layout_1e63::__Cr_capacity_const_a20d7(
                        this as *const __split_buffer_pointer_layout_1e63,
                    ))
                    .max(1);
                let mut t = rt::room!(Self);
                Self::__Cr_ctor_usize_usize_allocator_string_ptr_ref_0f254(
                    &raw mut t,
                    c,
                    c.wrapping_add(3) / 4,
                    *__split_buffer_pointer_layout_1e63::__Cr___get_allocator_0a5ac(
                        this as *mut __split_buffer_pointer_layout_1e63,
                    ),
                );
                let ___t = rt::guard(&raw mut t);
                Self::__Cr___construct_at_end_move_iterator_string_ptr_ptr_0_move_iterator_string_ptr_ptr_move_iterator_stri_b27ff(&raw mut t, move_iterator_string_ptr_ptr::__Cr_new_string_ptr_ptr_9be13(__split_buffer_pointer_layout_1e63::__Cr_begin_14301(this as *mut __split_buffer_pointer_layout_1e63)), move_iterator_string_ptr_ptr::__Cr_new_string_ptr_ptr_9be13(end));
                __split_buffer_pointer_layout_1e63::__Cr___swap_without_allocator___split_buffer_pointer_layout_1e63_ref_75ea2(this as *mut __split_buffer_pointer_layout_1e63, &raw mut t.base);
            }
        }
        allocator_traits_allocator_string_ptr::__Cr_construct_string_ptr_string_ptr_ref_0_allocator_string_ptr_ref_string_ptr_ptr_string__07110(*__split_buffer_pointer_layout_1e63::__Cr___get_allocator_0a5ac(this as *mut __split_buffer_pointer_layout_1e63), __to_address_string_ptr(__split_buffer_pointer_layout_1e63::__Cr_begin_14301(this as *mut __split_buffer_pointer_layout_1e63).sub(1)), *__args);
        __split_buffer_pointer_layout_1e63::__Cr___set_valid_range_string_ptr_ptr_usize_bf3af(
            this as *mut __split_buffer_pointer_layout_1e63,
            __split_buffer_pointer_layout_1e63::__Cr_begin_14301(this as *mut __split_buffer_pointer_layout_1e63)
                .sub(1),
            __split_buffer_pointer_layout_1e63::__Cr_size_const_74c09(
                this as *const __split_buffer_pointer_layout_1e63,
            )
            .wrapping_add(1),
        );
    }

    #[inline]
    pub unsafe fn __Cr_emplace_front_string_ptr_string_ptr_ref_919_7be98(this: *mut Self, __args: *mut *mut string) {
        if __split_buffer_pointer_layout_1e63::__Cr___front_spare_const_e6849(
            this as *const __split_buffer_pointer_layout_1e63,
        ) == 0
        {
            let end =
                __split_buffer_pointer_layout_1e63::__Cr_end_b888b(this as *mut __split_buffer_pointer_layout_1e63);
            if __split_buffer_pointer_layout_1e63::__Cr___back_spare_const_cbd9f(
                this as *const __split_buffer_pointer_layout_1e63,
            ) > 0
            {
                // The elements are pressed up against the front of the buffer: we need to move them back a
                // little bit to make `emplace_front` have amortised O(1) complexity.
                let mut d = __split_buffer_pointer_layout_1e63::__Cr___back_spare_const_cbd9f(
                    this as *const __split_buffer_pointer_layout_1e63,
                ) as isize;
                d = d.wrapping_add(1) / 2;
                let new_end: *mut *mut string = end.offset(d);
                __split_buffer_pointer_layout_1e63::__Cr___set_valid_range_string_ptr_ptr_string_ptr_ptr_2b6fa(
                    this as *mut __split_buffer_pointer_layout_1e63,
                    move_backward_string_ptr_ptr_string_ptr_ptr(
                        __split_buffer_pointer_layout_1e63::__Cr_begin_14301(
                            this as *mut __split_buffer_pointer_layout_1e63,
                        ),
                        end,
                        new_end,
                    ),
                    new_end,
                );
            } else {
                let c: usize = 2usize
                    .wrapping_mul(__split_buffer_pointer_layout_1e63::__Cr_capacity_const_a20d7(
                        this as *const __split_buffer_pointer_layout_1e63,
                    ))
                    .max(1);
                let mut t = rt::room!(Self);
                Self::__Cr_ctor_usize_usize_allocator_string_ptr_ref_0f254(
                    &raw mut t,
                    c,
                    c.wrapping_add(3) / 4,
                    *__split_buffer_pointer_layout_1e63::__Cr___get_allocator_0a5ac(
                        this as *mut __split_buffer_pointer_layout_1e63,
                    ),
                );
                let ___t = rt::guard(&raw mut t);
                Self::__Cr___construct_at_end_move_iterator_string_ptr_ptr_0_move_iterator_string_ptr_ptr_move_iterator_stri_b27ff(&raw mut t, move_iterator_string_ptr_ptr::__Cr_new_string_ptr_ptr_9be13(__split_buffer_pointer_layout_1e63::__Cr_begin_14301(this as *mut __split_buffer_pointer_layout_1e63)), move_iterator_string_ptr_ptr::__Cr_new_string_ptr_ptr_9be13(end));
                __split_buffer_pointer_layout_1e63::__Cr___swap_without_allocator___split_buffer_pointer_layout_1e63_ref_75ea2(this as *mut __split_buffer_pointer_layout_1e63, &raw mut t.base);
            }
        }
        allocator_traits_allocator_string_ptr::__Cr_construct_string_ptr_string_ptr_0_allocator_string_ptr_ref_string_ptr_ptr_string__f0c32(*__split_buffer_pointer_layout_1e63::__Cr___get_allocator_0a5ac(this as *mut __split_buffer_pointer_layout_1e63), __to_address_string_ptr(__split_buffer_pointer_layout_1e63::__Cr_begin_14301(this as *mut __split_buffer_pointer_layout_1e63).sub(1)), *__args);
        __split_buffer_pointer_layout_1e63::__Cr___set_valid_range_string_ptr_ptr_usize_bf3af(
            this as *mut __split_buffer_pointer_layout_1e63,
            __split_buffer_pointer_layout_1e63::__Cr_begin_14301(this as *mut __split_buffer_pointer_layout_1e63)
                .sub(1),
            __split_buffer_pointer_layout_1e63::__Cr_size_const_74c09(
                this as *const __split_buffer_pointer_layout_1e63,
            )
            .wrapping_add(1),
        );
    }
}

impl __split_buffer_055f {
    #[inline]
    pub unsafe fn emplace_front_vector_ArgSpec_ptr_ref(this: *mut Self, __args: *mut *mut vector_ArgSpec) {
        if __split_buffer_pointer_layout_6586::__front_spare(this as *const __split_buffer_pointer_layout_6586) == 0 {
            let end = __split_buffer_pointer_layout_6586::end(this as *mut __split_buffer_pointer_layout_6586);
            if __split_buffer_pointer_layout_6586::__back_spare(this as *const __split_buffer_pointer_layout_6586) > 0 {
                // The elements are pressed up against the front of the buffer: we need to move them back a
                // little bit to make `emplace_front` have amortised O(1) complexity.
                let mut d =
                    __split_buffer_pointer_layout_6586::__back_spare(this as *const __split_buffer_pointer_layout_6586)
                        as isize;
                d = d.wrapping_add(1) / 2;
                let new_end: *mut *mut vector_ArgSpec = end.offset(d);
                __split_buffer_pointer_layout_6586::__set_valid_range_vector_ArgSpec_ptr_ptr(
                    this as *mut __split_buffer_pointer_layout_6586,
                    move_backward_f833(
                        __split_buffer_pointer_layout_6586::begin(this as *mut __split_buffer_pointer_layout_6586),
                        end,
                        new_end,
                    ),
                    new_end,
                );
            } else {
                let c: usize = 2usize
                    .wrapping_mul(__split_buffer_pointer_layout_6586::capacity(
                        this as *const __split_buffer_pointer_layout_6586,
                    ))
                    .max(1);
                let mut t = rt::room!(Self);
                Self::ctor(
                    &raw mut t,
                    c,
                    c.wrapping_add(3) / 4,
                    *__split_buffer_pointer_layout_6586::__get_allocator(
                        this as *mut __split_buffer_pointer_layout_6586,
                    ),
                );
                let ___t = rt::guard(&raw mut t);
                Self::__construct_at_end_eb6e(
                    &raw mut t,
                    move_iterator_vector_ArgSpec_ptr_ptr::new(__split_buffer_pointer_layout_6586::begin(
                        this as *mut __split_buffer_pointer_layout_6586,
                    )),
                    move_iterator_vector_ArgSpec_ptr_ptr::new(end),
                );
                __split_buffer_pointer_layout_6586::__swap_without_allocator(
                    this as *mut __split_buffer_pointer_layout_6586,
                    &raw mut t.base,
                );
            }
        }
        allocator_traits_allocator_vector_ArgSpec_ptr::construct_0696(
            *__split_buffer_pointer_layout_6586::__get_allocator(this as *mut __split_buffer_pointer_layout_6586),
            __to_address_vector_ArgSpec_ptr(
                __split_buffer_pointer_layout_6586::begin(this as *mut __split_buffer_pointer_layout_6586).sub(1),
            ),
            *__args,
        );
        __split_buffer_pointer_layout_6586::__set_valid_range(
            this as *mut __split_buffer_pointer_layout_6586,
            __split_buffer_pointer_layout_6586::begin(this as *mut __split_buffer_pointer_layout_6586).sub(1),
            __split_buffer_pointer_layout_6586::size(this as *const __split_buffer_pointer_layout_6586).wrapping_add(1),
        );
    }

    #[inline]
    pub unsafe fn emplace_front_vector_ArgSpec_ptr(this: *mut Self, __args: *mut *mut vector_ArgSpec) {
        if __split_buffer_pointer_layout_6586::__front_spare(this as *const __split_buffer_pointer_layout_6586) == 0 {
            let end = __split_buffer_pointer_layout_6586::end(this as *mut __split_buffer_pointer_layout_6586);
            if __split_buffer_pointer_layout_6586::__back_spare(this as *const __split_buffer_pointer_layout_6586) > 0 {
                // The elements are pressed up against the front of the buffer: we need to move them back a
                // little bit to make `emplace_front` have amortised O(1) complexity.
                let mut d =
                    __split_buffer_pointer_layout_6586::__back_spare(this as *const __split_buffer_pointer_layout_6586)
                        as isize;
                d = d.wrapping_add(1) / 2;
                let new_end: *mut *mut vector_ArgSpec = end.offset(d);
                __split_buffer_pointer_layout_6586::__set_valid_range_vector_ArgSpec_ptr_ptr(
                    this as *mut __split_buffer_pointer_layout_6586,
                    move_backward_f833(
                        __split_buffer_pointer_layout_6586::begin(this as *mut __split_buffer_pointer_layout_6586),
                        end,
                        new_end,
                    ),
                    new_end,
                );
            } else {
                let c: usize = 2usize
                    .wrapping_mul(__split_buffer_pointer_layout_6586::capacity(
                        this as *const __split_buffer_pointer_layout_6586,
                    ))
                    .max(1);
                let mut t = rt::room!(Self);
                Self::ctor(
                    &raw mut t,
                    c,
                    c.wrapping_add(3) / 4,
                    *__split_buffer_pointer_layout_6586::__get_allocator(
                        this as *mut __split_buffer_pointer_layout_6586,
                    ),
                );
                let ___t = rt::guard(&raw mut t);
                Self::__construct_at_end_eb6e(
                    &raw mut t,
                    move_iterator_vector_ArgSpec_ptr_ptr::new(__split_buffer_pointer_layout_6586::begin(
                        this as *mut __split_buffer_pointer_layout_6586,
                    )),
                    move_iterator_vector_ArgSpec_ptr_ptr::new(end),
                );
                __split_buffer_pointer_layout_6586::__swap_without_allocator(
                    this as *mut __split_buffer_pointer_layout_6586,
                    &raw mut t.base,
                );
            }
        }
        allocator_traits_allocator_vector_ArgSpec_ptr::construct_0e5a(
            *__split_buffer_pointer_layout_6586::__get_allocator(this as *mut __split_buffer_pointer_layout_6586),
            __to_address_vector_ArgSpec_ptr(
                __split_buffer_pointer_layout_6586::begin(this as *mut __split_buffer_pointer_layout_6586).sub(1),
            ),
            *__args,
        );
        __split_buffer_pointer_layout_6586::__set_valid_range(
            this as *mut __split_buffer_pointer_layout_6586,
            __split_buffer_pointer_layout_6586::begin(this as *mut __split_buffer_pointer_layout_6586).sub(1),
            __split_buffer_pointer_layout_6586::size(this as *const __split_buffer_pointer_layout_6586).wrapping_add(1),
        );
    }
}

impl __split_buffer_Variable_e2cb {
    #[inline]
    pub unsafe fn emplace_back_Variable(this: *mut Self, __args: *mut Variable) {
        let mut end = __split_buffer_size_layout_87be::end(this as *mut __split_buffer_size_layout_87be);
        if __split_buffer_size_layout_87be::__back_spare(this as *const __split_buffer_size_layout_87be) == 0 {
            if __split_buffer_size_layout_87be::__front_spare(this as *const __split_buffer_size_layout_87be) > 0 {
                let mut d =
                    __split_buffer_size_layout_87be::__front_spare(this as *const __split_buffer_size_layout_87be)
                        as isize;
                d = d.wrapping_add(1) / 2;
                end = move__Variable_ptr_Variable_ptr(
                    __split_buffer_size_layout_87be::begin(this as *mut __split_buffer_size_layout_87be),
                    end,
                    __split_buffer_size_layout_87be::begin(this as *mut __split_buffer_size_layout_87be)
                        .offset(d.wrapping_neg()),
                );
                __split_buffer_size_layout_87be::__set_valid_range(
                    this as *mut __split_buffer_size_layout_87be,
                    __split_buffer_size_layout_87be::begin(this as *mut __split_buffer_size_layout_87be)
                        .offset(d.wrapping_neg()),
                    end,
                );
            } else {
                let c: usize = 2usize
                    .wrapping_mul(__split_buffer_size_layout_87be::capacity(
                        this as *const __split_buffer_size_layout_87be,
                    ))
                    .max(1);
                let mut t = rt::room!(Self);
                Self::ctor(
                    &raw mut t,
                    c,
                    c / 4,
                    *__split_buffer_size_layout_87be::__get_allocator(this as *mut __split_buffer_size_layout_87be),
                );
                let ___t = rt::guard(&raw mut t);
                Self::__construct_at_end_move_iterator_Variable_ptr_0(
                    &raw mut t,
                    move_iterator_Variable_ptr::new(__split_buffer_size_layout_87be::begin(
                        this as *mut __split_buffer_size_layout_87be,
                    )),
                    move_iterator_Variable_ptr::new(end),
                );
                __split_buffer_size_layout_87be::__swap_without_allocator(
                    this as *mut __split_buffer_size_layout_87be,
                    &raw mut t.base,
                );
            }
        }
        allocator_traits_allocator_Variable::construct_Variable_Variable_0(
            *__split_buffer_size_layout_87be::__get_allocator(this as *mut __split_buffer_size_layout_87be),
            __to_address_Variable(end),
            __args,
        );
        end = end.add(1);
        __split_buffer_size_layout_87be::__set_sentinel(this as *mut __split_buffer_size_layout_87be, end);
    }
}

impl __split_buffer_Binding_ptr_da25 {
    #[inline]
    pub unsafe fn emplace_back_Binding_ptr_ref(this: *mut Self, __args: *mut *mut Binding) {
        let mut end = __split_buffer_pointer_layout_7672::end(this as *mut __split_buffer_pointer_layout_7672);
        if __split_buffer_pointer_layout_7672::__back_spare(this as *const __split_buffer_pointer_layout_7672) == 0 {
            if __split_buffer_pointer_layout_7672::__front_spare(this as *const __split_buffer_pointer_layout_7672) > 0
            {
                let mut d = __split_buffer_pointer_layout_7672::__front_spare(
                    this as *const __split_buffer_pointer_layout_7672,
                ) as isize;
                d = d.wrapping_add(1) / 2;
                end = move__Binding_ptr_ptr_Binding_ptr_ptr(
                    __split_buffer_pointer_layout_7672::begin(this as *mut __split_buffer_pointer_layout_7672),
                    end,
                    __split_buffer_pointer_layout_7672::begin(this as *mut __split_buffer_pointer_layout_7672)
                        .offset(d.wrapping_neg()),
                );
                __split_buffer_pointer_layout_7672::__set_valid_range_Binding_ptr_ptr(
                    this as *mut __split_buffer_pointer_layout_7672,
                    __split_buffer_pointer_layout_7672::begin(this as *mut __split_buffer_pointer_layout_7672)
                        .offset(d.wrapping_neg()),
                    end,
                );
            } else {
                let c: usize = 2usize
                    .wrapping_mul(__split_buffer_pointer_layout_7672::capacity(
                        this as *const __split_buffer_pointer_layout_7672,
                    ))
                    .max(1);
                let mut t = rt::room!(Self);
                Self::ctor(
                    &raw mut t,
                    c,
                    c / 4,
                    *__split_buffer_pointer_layout_7672::__get_allocator(
                        this as *mut __split_buffer_pointer_layout_7672,
                    ),
                );
                let ___t = rt::guard(&raw mut t);
                Self::__construct_at_end_move_iterator_Binding_ptr_ptr_0(
                    &raw mut t,
                    move_iterator_Binding_ptr_ptr::new(__split_buffer_pointer_layout_7672::begin(
                        this as *mut __split_buffer_pointer_layout_7672,
                    )),
                    move_iterator_Binding_ptr_ptr::new(end),
                );
                __split_buffer_pointer_layout_7672::__swap_without_allocator(
                    this as *mut __split_buffer_pointer_layout_7672,
                    &raw mut t.base,
                );
            }
        }
        allocator_traits_allocator_Binding_ptr::__Cr_construct_Binding_ptr_Binding_ptr_ref_0_allocator_Binding_ptr_ref_Binding_ptr_ptr_Bindi_d6dbc(*__split_buffer_pointer_layout_7672::__get_allocator(this as *mut __split_buffer_pointer_layout_7672), __to_address_Binding_ptr(end), *__args);
        end = end.add(1);
        __split_buffer_pointer_layout_7672::__set_sentinel(this as *mut __split_buffer_pointer_layout_7672, end);
    }

    #[inline]
    pub unsafe fn emplace_back_Binding_ptr(this: *mut Self, __args: *mut *mut Binding) {
        let mut end = __split_buffer_pointer_layout_7672::end(this as *mut __split_buffer_pointer_layout_7672);
        if __split_buffer_pointer_layout_7672::__back_spare(this as *const __split_buffer_pointer_layout_7672) == 0 {
            if __split_buffer_pointer_layout_7672::__front_spare(this as *const __split_buffer_pointer_layout_7672) > 0
            {
                let mut d = __split_buffer_pointer_layout_7672::__front_spare(
                    this as *const __split_buffer_pointer_layout_7672,
                ) as isize;
                d = d.wrapping_add(1) / 2;
                end = move__Binding_ptr_ptr_Binding_ptr_ptr(
                    __split_buffer_pointer_layout_7672::begin(this as *mut __split_buffer_pointer_layout_7672),
                    end,
                    __split_buffer_pointer_layout_7672::begin(this as *mut __split_buffer_pointer_layout_7672)
                        .offset(d.wrapping_neg()),
                );
                __split_buffer_pointer_layout_7672::__set_valid_range_Binding_ptr_ptr(
                    this as *mut __split_buffer_pointer_layout_7672,
                    __split_buffer_pointer_layout_7672::begin(this as *mut __split_buffer_pointer_layout_7672)
                        .offset(d.wrapping_neg()),
                    end,
                );
            } else {
                let c: usize = 2usize
                    .wrapping_mul(__split_buffer_pointer_layout_7672::capacity(
                        this as *const __split_buffer_pointer_layout_7672,
                    ))
                    .max(1);
                let mut t = rt::room!(Self);
                Self::ctor(
                    &raw mut t,
                    c,
                    c / 4,
                    *__split_buffer_pointer_layout_7672::__get_allocator(
                        this as *mut __split_buffer_pointer_layout_7672,
                    ),
                );
                let ___t = rt::guard(&raw mut t);
                Self::__construct_at_end_move_iterator_Binding_ptr_ptr_0(
                    &raw mut t,
                    move_iterator_Binding_ptr_ptr::new(__split_buffer_pointer_layout_7672::begin(
                        this as *mut __split_buffer_pointer_layout_7672,
                    )),
                    move_iterator_Binding_ptr_ptr::new(end),
                );
                __split_buffer_pointer_layout_7672::__swap_without_allocator(
                    this as *mut __split_buffer_pointer_layout_7672,
                    &raw mut t.base,
                );
            }
        }
        allocator_traits_allocator_Binding_ptr::construct_Binding_ptr_Binding_ptr_0(
            *__split_buffer_pointer_layout_7672::__get_allocator(this as *mut __split_buffer_pointer_layout_7672),
            __to_address_Binding_ptr(end),
            *__args,
        );
        end = end.add(1);
        __split_buffer_pointer_layout_7672::__set_sentinel(this as *mut __split_buffer_pointer_layout_7672, end);
    }
}

impl __split_buffer_Expression_ptr_fe4e {
    #[inline]
    pub unsafe fn emplace_back_Expression_ptr(this: *mut Self, __args: *mut *mut Expression) {
        let mut end = __split_buffer_size_layout_5f25::end(this as *mut __split_buffer_size_layout_5f25);
        if __split_buffer_size_layout_5f25::__back_spare(this as *const __split_buffer_size_layout_5f25) == 0 {
            if __split_buffer_size_layout_5f25::__front_spare(this as *const __split_buffer_size_layout_5f25) > 0 {
                let mut d =
                    __split_buffer_size_layout_5f25::__front_spare(this as *const __split_buffer_size_layout_5f25)
                        as isize;
                d = d.wrapping_add(1) / 2;
                end = move__d813(
                    __split_buffer_size_layout_5f25::begin(this as *mut __split_buffer_size_layout_5f25),
                    end,
                    __split_buffer_size_layout_5f25::begin(this as *mut __split_buffer_size_layout_5f25)
                        .offset(d.wrapping_neg()),
                );
                __split_buffer_size_layout_5f25::__set_valid_range(
                    this as *mut __split_buffer_size_layout_5f25,
                    __split_buffer_size_layout_5f25::begin(this as *mut __split_buffer_size_layout_5f25)
                        .offset(d.wrapping_neg()),
                    end,
                );
            } else {
                let c: usize = 2usize
                    .wrapping_mul(__split_buffer_size_layout_5f25::capacity(
                        this as *const __split_buffer_size_layout_5f25,
                    ))
                    .max(1);
                let mut t = rt::room!(Self);
                Self::ctor(
                    &raw mut t,
                    c,
                    c / 4,
                    *__split_buffer_size_layout_5f25::__get_allocator(this as *mut __split_buffer_size_layout_5f25),
                );
                let ___t = rt::guard(&raw mut t);
                Self::__construct_at_end_955e(
                    &raw mut t,
                    move_iterator_Expression_ptr_ptr::new(__split_buffer_size_layout_5f25::begin(
                        this as *mut __split_buffer_size_layout_5f25,
                    )),
                    move_iterator_Expression_ptr_ptr::new(end),
                );
                __split_buffer_size_layout_5f25::__swap_without_allocator(
                    this as *mut __split_buffer_size_layout_5f25,
                    &raw mut t.base,
                );
            }
        }
        allocator_traits_allocator_Expression_ptr::construct_Expression_ptr_Expression_ptr_0(
            *__split_buffer_size_layout_5f25::__get_allocator(this as *mut __split_buffer_size_layout_5f25),
            __to_address_Expression_ptr(end),
            *__args,
        );
        end = end.add(1);
        __split_buffer_size_layout_5f25::__set_sentinel(this as *mut __split_buffer_size_layout_5f25, end);
    }

    #[inline]
    pub unsafe fn emplace_back_Expression_ptr_ref(this: *mut Self, __args: *const *mut Expression) {
        let mut end = __split_buffer_size_layout_5f25::end(this as *mut __split_buffer_size_layout_5f25);
        if __split_buffer_size_layout_5f25::__back_spare(this as *const __split_buffer_size_layout_5f25) == 0 {
            if __split_buffer_size_layout_5f25::__front_spare(this as *const __split_buffer_size_layout_5f25) > 0 {
                let mut d =
                    __split_buffer_size_layout_5f25::__front_spare(this as *const __split_buffer_size_layout_5f25)
                        as isize;
                d = d.wrapping_add(1) / 2;
                end = move__d813(
                    __split_buffer_size_layout_5f25::begin(this as *mut __split_buffer_size_layout_5f25),
                    end,
                    __split_buffer_size_layout_5f25::begin(this as *mut __split_buffer_size_layout_5f25)
                        .offset(d.wrapping_neg()),
                );
                __split_buffer_size_layout_5f25::__set_valid_range(
                    this as *mut __split_buffer_size_layout_5f25,
                    __split_buffer_size_layout_5f25::begin(this as *mut __split_buffer_size_layout_5f25)
                        .offset(d.wrapping_neg()),
                    end,
                );
            } else {
                let c: usize = 2usize
                    .wrapping_mul(__split_buffer_size_layout_5f25::capacity(
                        this as *const __split_buffer_size_layout_5f25,
                    ))
                    .max(1);
                let mut t = rt::room!(Self);
                Self::ctor(
                    &raw mut t,
                    c,
                    c / 4,
                    *__split_buffer_size_layout_5f25::__get_allocator(this as *mut __split_buffer_size_layout_5f25),
                );
                let ___t = rt::guard(&raw mut t);
                Self::__construct_at_end_955e(
                    &raw mut t,
                    move_iterator_Expression_ptr_ptr::new(__split_buffer_size_layout_5f25::begin(
                        this as *mut __split_buffer_size_layout_5f25,
                    )),
                    move_iterator_Expression_ptr_ptr::new(end),
                );
                __split_buffer_size_layout_5f25::__swap_without_allocator(
                    this as *mut __split_buffer_size_layout_5f25,
                    &raw mut t.base,
                );
            }
        }
        allocator_traits_allocator_Expression_ptr::construct_Expression_ptr_3bd0(
            *__split_buffer_size_layout_5f25::__get_allocator(this as *mut __split_buffer_size_layout_5f25),
            __to_address_Expression_ptr(end),
            *__args,
        );
        end = end.add(1);
        __split_buffer_size_layout_5f25::__set_sentinel(this as *mut __split_buffer_size_layout_5f25, end);
    }
}

impl __split_buffer_Node_ptr_19c8 {
    #[inline]
    pub unsafe fn emplace_back_Node_ptr_ref(this: *mut Self, __args: *const *mut Node) {
        let mut end = __split_buffer_size_layout_bb28::end(this as *mut __split_buffer_size_layout_bb28);
        if __split_buffer_size_layout_bb28::__back_spare(this as *const __split_buffer_size_layout_bb28) == 0 {
            if __split_buffer_size_layout_bb28::__front_spare(this as *const __split_buffer_size_layout_bb28) > 0 {
                let mut d =
                    __split_buffer_size_layout_bb28::__front_spare(this as *const __split_buffer_size_layout_bb28)
                        as isize;
                d = d.wrapping_add(1) / 2;
                end = move__Node_ptr_ptr_Node_ptr_ptr(
                    __split_buffer_size_layout_bb28::begin(this as *mut __split_buffer_size_layout_bb28),
                    end,
                    __split_buffer_size_layout_bb28::begin(this as *mut __split_buffer_size_layout_bb28)
                        .offset(d.wrapping_neg()),
                );
                __split_buffer_size_layout_bb28::__set_valid_range(
                    this as *mut __split_buffer_size_layout_bb28,
                    __split_buffer_size_layout_bb28::begin(this as *mut __split_buffer_size_layout_bb28)
                        .offset(d.wrapping_neg()),
                    end,
                );
            } else {
                let c: usize = 2usize
                    .wrapping_mul(__split_buffer_size_layout_bb28::capacity(
                        this as *const __split_buffer_size_layout_bb28,
                    ))
                    .max(1);
                let mut t = rt::room!(Self);
                Self::ctor(
                    &raw mut t,
                    c,
                    c / 4,
                    *__split_buffer_size_layout_bb28::__get_allocator(this as *mut __split_buffer_size_layout_bb28),
                );
                let ___t = rt::guard(&raw mut t);
                Self::__construct_at_end_move_iterator_Node_ptr_ptr_0(
                    &raw mut t,
                    move_iterator_Node_ptr_ptr::new(__split_buffer_size_layout_bb28::begin(
                        this as *mut __split_buffer_size_layout_bb28,
                    )),
                    move_iterator_Node_ptr_ptr::new(end),
                );
                __split_buffer_size_layout_bb28::__swap_without_allocator(
                    this as *mut __split_buffer_size_layout_bb28,
                    &raw mut t.base,
                );
            }
        }
        allocator_traits_allocator_Node_ptr::__Cr_construct_Node_ptr_Node_ptr_ref_0_allocator_Node_ptr_ref_Node_ptr_ptr_Node_ptr_re_15d3f(*__split_buffer_size_layout_bb28::__get_allocator(this as *mut __split_buffer_size_layout_bb28), __to_address_Node_ptr(end), *__args);
        end = end.add(1);
        __split_buffer_size_layout_bb28::__set_sentinel(this as *mut __split_buffer_size_layout_bb28, end);
    }
}

impl __split_buffer_Scope_ptr_1b29 {
    #[inline]
    pub unsafe fn emplace_back_Scope_ptr_ref(this: *mut Self, __args: *mut *mut Scope) {
        let mut end = __split_buffer_pointer_layout_2e45::end(this as *mut __split_buffer_pointer_layout_2e45);
        if __split_buffer_pointer_layout_2e45::__back_spare(this as *const __split_buffer_pointer_layout_2e45) == 0 {
            if __split_buffer_pointer_layout_2e45::__front_spare(this as *const __split_buffer_pointer_layout_2e45) > 0
            {
                let mut d = __split_buffer_pointer_layout_2e45::__front_spare(
                    this as *const __split_buffer_pointer_layout_2e45,
                ) as isize;
                d = d.wrapping_add(1) / 2;
                end = move__Scope_ptr_ptr_Scope_ptr_ptr(
                    __split_buffer_pointer_layout_2e45::begin(this as *mut __split_buffer_pointer_layout_2e45),
                    end,
                    __split_buffer_pointer_layout_2e45::begin(this as *mut __split_buffer_pointer_layout_2e45)
                        .offset(d.wrapping_neg()),
                );
                __split_buffer_pointer_layout_2e45::__set_valid_range_Scope_ptr_ptr(
                    this as *mut __split_buffer_pointer_layout_2e45,
                    __split_buffer_pointer_layout_2e45::begin(this as *mut __split_buffer_pointer_layout_2e45)
                        .offset(d.wrapping_neg()),
                    end,
                );
            } else {
                let c: usize = 2usize
                    .wrapping_mul(__split_buffer_pointer_layout_2e45::capacity(
                        this as *const __split_buffer_pointer_layout_2e45,
                    ))
                    .max(1);
                let mut t = rt::room!(Self);
                Self::ctor(
                    &raw mut t,
                    c,
                    c / 4,
                    *__split_buffer_pointer_layout_2e45::__get_allocator(
                        this as *mut __split_buffer_pointer_layout_2e45,
                    ),
                );
                let ___t = rt::guard(&raw mut t);
                Self::__construct_at_end_move_iterator_Scope_ptr_ptr_0(
                    &raw mut t,
                    move_iterator_Scope_ptr_ptr::new(__split_buffer_pointer_layout_2e45::begin(
                        this as *mut __split_buffer_pointer_layout_2e45,
                    )),
                    move_iterator_Scope_ptr_ptr::new(end),
                );
                __split_buffer_pointer_layout_2e45::__swap_without_allocator(
                    this as *mut __split_buffer_pointer_layout_2e45,
                    &raw mut t.base,
                );
            }
        }
        allocator_traits_allocator_Scope_ptr::__Cr_construct_Scope_ptr_Scope_ptr_ref_0_allocator_Scope_ptr_ref_Scope_ptr_ptr_Scope_ptr_5187f(*__split_buffer_pointer_layout_2e45::__get_allocator(this as *mut __split_buffer_pointer_layout_2e45), __to_address_Scope_ptr(end), *__args);
        end = end.add(1);
        __split_buffer_pointer_layout_2e45::__set_sentinel(this as *mut __split_buffer_pointer_layout_2e45, end);
    }

    #[inline]
    pub unsafe fn emplace_back_Scope_ptr(this: *mut Self, __args: *mut *mut Scope) {
        let mut end = __split_buffer_pointer_layout_2e45::end(this as *mut __split_buffer_pointer_layout_2e45);
        if __split_buffer_pointer_layout_2e45::__back_spare(this as *const __split_buffer_pointer_layout_2e45) == 0 {
            if __split_buffer_pointer_layout_2e45::__front_spare(this as *const __split_buffer_pointer_layout_2e45) > 0
            {
                let mut d = __split_buffer_pointer_layout_2e45::__front_spare(
                    this as *const __split_buffer_pointer_layout_2e45,
                ) as isize;
                d = d.wrapping_add(1) / 2;
                end = move__Scope_ptr_ptr_Scope_ptr_ptr(
                    __split_buffer_pointer_layout_2e45::begin(this as *mut __split_buffer_pointer_layout_2e45),
                    end,
                    __split_buffer_pointer_layout_2e45::begin(this as *mut __split_buffer_pointer_layout_2e45)
                        .offset(d.wrapping_neg()),
                );
                __split_buffer_pointer_layout_2e45::__set_valid_range_Scope_ptr_ptr(
                    this as *mut __split_buffer_pointer_layout_2e45,
                    __split_buffer_pointer_layout_2e45::begin(this as *mut __split_buffer_pointer_layout_2e45)
                        .offset(d.wrapping_neg()),
                    end,
                );
            } else {
                let c: usize = 2usize
                    .wrapping_mul(__split_buffer_pointer_layout_2e45::capacity(
                        this as *const __split_buffer_pointer_layout_2e45,
                    ))
                    .max(1);
                let mut t = rt::room!(Self);
                Self::ctor(
                    &raw mut t,
                    c,
                    c / 4,
                    *__split_buffer_pointer_layout_2e45::__get_allocator(
                        this as *mut __split_buffer_pointer_layout_2e45,
                    ),
                );
                let ___t = rt::guard(&raw mut t);
                Self::__construct_at_end_move_iterator_Scope_ptr_ptr_0(
                    &raw mut t,
                    move_iterator_Scope_ptr_ptr::new(__split_buffer_pointer_layout_2e45::begin(
                        this as *mut __split_buffer_pointer_layout_2e45,
                    )),
                    move_iterator_Scope_ptr_ptr::new(end),
                );
                __split_buffer_pointer_layout_2e45::__swap_without_allocator(
                    this as *mut __split_buffer_pointer_layout_2e45,
                    &raw mut t.base,
                );
            }
        }
        allocator_traits_allocator_Scope_ptr::construct_Scope_ptr_Scope_ptr_0(
            *__split_buffer_pointer_layout_2e45::__get_allocator(this as *mut __split_buffer_pointer_layout_2e45),
            __to_address_Scope_ptr(end),
            *__args,
        );
        end = end.add(1);
        __split_buffer_pointer_layout_2e45::__set_sentinel(this as *mut __split_buffer_pointer_layout_2e45, end);
    }
}

impl __split_buffer_Statement_ptr_0980 {
    #[inline]
    pub unsafe fn emplace_back_Statement_ptr(this: *mut Self, __args: *mut *mut Statement) {
        let mut end = __split_buffer_size_layout_7e84::end(this as *mut __split_buffer_size_layout_7e84);
        if __split_buffer_size_layout_7e84::__back_spare(this as *const __split_buffer_size_layout_7e84) == 0 {
            if __split_buffer_size_layout_7e84::__front_spare(this as *const __split_buffer_size_layout_7e84) > 0 {
                let mut d =
                    __split_buffer_size_layout_7e84::__front_spare(this as *const __split_buffer_size_layout_7e84)
                        as isize;
                d = d.wrapping_add(1) / 2;
                end = move__3591(
                    __split_buffer_size_layout_7e84::begin(this as *mut __split_buffer_size_layout_7e84),
                    end,
                    __split_buffer_size_layout_7e84::begin(this as *mut __split_buffer_size_layout_7e84)
                        .offset(d.wrapping_neg()),
                );
                __split_buffer_size_layout_7e84::__set_valid_range(
                    this as *mut __split_buffer_size_layout_7e84,
                    __split_buffer_size_layout_7e84::begin(this as *mut __split_buffer_size_layout_7e84)
                        .offset(d.wrapping_neg()),
                    end,
                );
            } else {
                let c: usize = 2usize
                    .wrapping_mul(__split_buffer_size_layout_7e84::capacity(
                        this as *const __split_buffer_size_layout_7e84,
                    ))
                    .max(1);
                let mut t = rt::room!(Self);
                Self::ctor(
                    &raw mut t,
                    c,
                    c / 4,
                    *__split_buffer_size_layout_7e84::__get_allocator(this as *mut __split_buffer_size_layout_7e84),
                );
                let ___t = rt::guard(&raw mut t);
                Self::__construct_at_end_470d(
                    &raw mut t,
                    move_iterator_Statement_ptr_ptr::new(__split_buffer_size_layout_7e84::begin(
                        this as *mut __split_buffer_size_layout_7e84,
                    )),
                    move_iterator_Statement_ptr_ptr::new(end),
                );
                __split_buffer_size_layout_7e84::__swap_without_allocator(
                    this as *mut __split_buffer_size_layout_7e84,
                    &raw mut t.base,
                );
            }
        }
        allocator_traits_allocator_Statement_ptr::construct_Statement_ptr_Statement_ptr_0(
            *__split_buffer_size_layout_7e84::__get_allocator(this as *mut __split_buffer_size_layout_7e84),
            __to_address_Statement_ptr(end),
            *__args,
        );
        end = end.add(1);
        __split_buffer_size_layout_7e84::__set_sentinel(this as *mut __split_buffer_size_layout_7e84, end);
    }

    #[inline]
    pub unsafe fn emplace_back_Statement_ptr_ref(this: *mut Self, __args: *const *mut Statement) {
        let mut end = __split_buffer_size_layout_7e84::end(this as *mut __split_buffer_size_layout_7e84);
        if __split_buffer_size_layout_7e84::__back_spare(this as *const __split_buffer_size_layout_7e84) == 0 {
            if __split_buffer_size_layout_7e84::__front_spare(this as *const __split_buffer_size_layout_7e84) > 0 {
                let mut d =
                    __split_buffer_size_layout_7e84::__front_spare(this as *const __split_buffer_size_layout_7e84)
                        as isize;
                d = d.wrapping_add(1) / 2;
                end = move__3591(
                    __split_buffer_size_layout_7e84::begin(this as *mut __split_buffer_size_layout_7e84),
                    end,
                    __split_buffer_size_layout_7e84::begin(this as *mut __split_buffer_size_layout_7e84)
                        .offset(d.wrapping_neg()),
                );
                __split_buffer_size_layout_7e84::__set_valid_range(
                    this as *mut __split_buffer_size_layout_7e84,
                    __split_buffer_size_layout_7e84::begin(this as *mut __split_buffer_size_layout_7e84)
                        .offset(d.wrapping_neg()),
                    end,
                );
            } else {
                let c: usize = 2usize
                    .wrapping_mul(__split_buffer_size_layout_7e84::capacity(
                        this as *const __split_buffer_size_layout_7e84,
                    ))
                    .max(1);
                let mut t = rt::room!(Self);
                Self::ctor(
                    &raw mut t,
                    c,
                    c / 4,
                    *__split_buffer_size_layout_7e84::__get_allocator(this as *mut __split_buffer_size_layout_7e84),
                );
                let ___t = rt::guard(&raw mut t);
                Self::__construct_at_end_470d(
                    &raw mut t,
                    move_iterator_Statement_ptr_ptr::new(__split_buffer_size_layout_7e84::begin(
                        this as *mut __split_buffer_size_layout_7e84,
                    )),
                    move_iterator_Statement_ptr_ptr::new(end),
                );
                __split_buffer_size_layout_7e84::__swap_without_allocator(
                    this as *mut __split_buffer_size_layout_7e84,
                    &raw mut t.base,
                );
            }
        }
        allocator_traits_allocator_Statement_ptr::construct_Statement_ptr_abc2(
            *__split_buffer_size_layout_7e84::__get_allocator(this as *mut __split_buffer_size_layout_7e84),
            __to_address_Statement_ptr(end),
            *__args,
        );
        end = end.add(1);
        __split_buffer_size_layout_7e84::__set_sentinel(this as *mut __split_buffer_size_layout_7e84, end);
    }
}

impl __split_buffer_SwitchCase_ptr_0ac0 {
    #[inline]
    pub unsafe fn emplace_back_SwitchCase_ptr(this: *mut Self, __args: *mut *mut SwitchCase) {
        let mut end = __split_buffer_size_layout_cb09::end(this as *mut __split_buffer_size_layout_cb09);
        if __split_buffer_size_layout_cb09::__back_spare(this as *const __split_buffer_size_layout_cb09) == 0 {
            if __split_buffer_size_layout_cb09::__front_spare(this as *const __split_buffer_size_layout_cb09) > 0 {
                let mut d =
                    __split_buffer_size_layout_cb09::__front_spare(this as *const __split_buffer_size_layout_cb09)
                        as isize;
                d = d.wrapping_add(1) / 2;
                end = move__9f11(
                    __split_buffer_size_layout_cb09::begin(this as *mut __split_buffer_size_layout_cb09),
                    end,
                    __split_buffer_size_layout_cb09::begin(this as *mut __split_buffer_size_layout_cb09)
                        .offset(d.wrapping_neg()),
                );
                __split_buffer_size_layout_cb09::__set_valid_range(
                    this as *mut __split_buffer_size_layout_cb09,
                    __split_buffer_size_layout_cb09::begin(this as *mut __split_buffer_size_layout_cb09)
                        .offset(d.wrapping_neg()),
                    end,
                );
            } else {
                let c: usize = 2usize
                    .wrapping_mul(__split_buffer_size_layout_cb09::capacity(
                        this as *const __split_buffer_size_layout_cb09,
                    ))
                    .max(1);
                let mut t = rt::room!(Self);
                Self::ctor(
                    &raw mut t,
                    c,
                    c / 4,
                    *__split_buffer_size_layout_cb09::__get_allocator(this as *mut __split_buffer_size_layout_cb09),
                );
                let ___t = rt::guard(&raw mut t);
                Self::__construct_at_end_3efe(
                    &raw mut t,
                    move_iterator_SwitchCase_ptr_ptr::new(__split_buffer_size_layout_cb09::begin(
                        this as *mut __split_buffer_size_layout_cb09,
                    )),
                    move_iterator_SwitchCase_ptr_ptr::new(end),
                );
                __split_buffer_size_layout_cb09::__swap_without_allocator(
                    this as *mut __split_buffer_size_layout_cb09,
                    &raw mut t.base,
                );
            }
        }
        allocator_traits_allocator_SwitchCase_ptr::construct_SwitchCase_ptr_SwitchCase_ptr_0(
            *__split_buffer_size_layout_cb09::__get_allocator(this as *mut __split_buffer_size_layout_cb09),
            __to_address_SwitchCase_ptr(end),
            *__args,
        );
        end = end.add(1);
        __split_buffer_size_layout_cb09::__set_sentinel(this as *mut __split_buffer_size_layout_cb09, end);
    }
}

impl __split_buffer_string_ptr_3201 {
    #[inline]
    pub unsafe fn __Cr_emplace_back_string_ptr_ref_string_ptr_ref_943_e89df(this: *mut Self, __args: *mut *mut string) {
        let mut end =
            __split_buffer_pointer_layout_1e63::__Cr_end_b888b(this as *mut __split_buffer_pointer_layout_1e63);
        if __split_buffer_pointer_layout_1e63::__Cr___back_spare_const_cbd9f(
            this as *const __split_buffer_pointer_layout_1e63,
        ) == 0
        {
            if __split_buffer_pointer_layout_1e63::__Cr___front_spare_const_e6849(
                this as *const __split_buffer_pointer_layout_1e63,
            ) > 0
            {
                let mut d = __split_buffer_pointer_layout_1e63::__Cr___front_spare_const_e6849(
                    this as *const __split_buffer_pointer_layout_1e63,
                ) as isize;
                d = d.wrapping_add(1) / 2;
                end = move__string_ptr_ptr_string_ptr_ptr(
                    __split_buffer_pointer_layout_1e63::__Cr_begin_14301(
                        this as *mut __split_buffer_pointer_layout_1e63,
                    ),
                    end,
                    __split_buffer_pointer_layout_1e63::__Cr_begin_14301(
                        this as *mut __split_buffer_pointer_layout_1e63,
                    )
                    .offset(d.wrapping_neg()),
                );
                __split_buffer_pointer_layout_1e63::__Cr___set_valid_range_string_ptr_ptr_string_ptr_ptr_2b6fa(
                    this as *mut __split_buffer_pointer_layout_1e63,
                    __split_buffer_pointer_layout_1e63::__Cr_begin_14301(
                        this as *mut __split_buffer_pointer_layout_1e63,
                    )
                    .offset(d.wrapping_neg()),
                    end,
                );
            } else {
                let c: usize = 2usize
                    .wrapping_mul(__split_buffer_pointer_layout_1e63::__Cr_capacity_const_a20d7(
                        this as *const __split_buffer_pointer_layout_1e63,
                    ))
                    .max(1);
                let mut t = rt::room!(Self);
                Self::__Cr_ctor_usize_usize_allocator_string_ptr_ref_0f254(
                    &raw mut t,
                    c,
                    c / 4,
                    *__split_buffer_pointer_layout_1e63::__Cr___get_allocator_0a5ac(
                        this as *mut __split_buffer_pointer_layout_1e63,
                    ),
                );
                let ___t = rt::guard(&raw mut t);
                Self::__Cr___construct_at_end_move_iterator_string_ptr_ptr_0_move_iterator_string_ptr_ptr_move_iterator_stri_b27ff(&raw mut t, move_iterator_string_ptr_ptr::__Cr_new_string_ptr_ptr_9be13(__split_buffer_pointer_layout_1e63::__Cr_begin_14301(this as *mut __split_buffer_pointer_layout_1e63)), move_iterator_string_ptr_ptr::__Cr_new_string_ptr_ptr_9be13(end));
                __split_buffer_pointer_layout_1e63::__Cr___swap_without_allocator___split_buffer_pointer_layout_1e63_ref_75ea2(this as *mut __split_buffer_pointer_layout_1e63, &raw mut t.base);
            }
        }
        allocator_traits_allocator_string_ptr::__Cr_construct_string_ptr_string_ptr_ref_0_allocator_string_ptr_ref_string_ptr_ptr_string__07110(*__split_buffer_pointer_layout_1e63::__Cr___get_allocator_0a5ac(this as *mut __split_buffer_pointer_layout_1e63), __to_address_string_ptr(end), *__args);
        end = end.add(1);
        __split_buffer_pointer_layout_1e63::__Cr___set_sentinel_string_ptr_ptr_effcc(
            this as *mut __split_buffer_pointer_layout_1e63,
            end,
        );
    }

    #[inline]
    pub unsafe fn __Cr_emplace_back_string_ptr_string_ptr_ref_943_1d3ae(this: *mut Self, __args: *mut *mut string) {
        let mut end =
            __split_buffer_pointer_layout_1e63::__Cr_end_b888b(this as *mut __split_buffer_pointer_layout_1e63);
        if __split_buffer_pointer_layout_1e63::__Cr___back_spare_const_cbd9f(
            this as *const __split_buffer_pointer_layout_1e63,
        ) == 0
        {
            if __split_buffer_pointer_layout_1e63::__Cr___front_spare_const_e6849(
                this as *const __split_buffer_pointer_layout_1e63,
            ) > 0
            {
                let mut d = __split_buffer_pointer_layout_1e63::__Cr___front_spare_const_e6849(
                    this as *const __split_buffer_pointer_layout_1e63,
                ) as isize;
                d = d.wrapping_add(1) / 2;
                end = move__string_ptr_ptr_string_ptr_ptr(
                    __split_buffer_pointer_layout_1e63::__Cr_begin_14301(
                        this as *mut __split_buffer_pointer_layout_1e63,
                    ),
                    end,
                    __split_buffer_pointer_layout_1e63::__Cr_begin_14301(
                        this as *mut __split_buffer_pointer_layout_1e63,
                    )
                    .offset(d.wrapping_neg()),
                );
                __split_buffer_pointer_layout_1e63::__Cr___set_valid_range_string_ptr_ptr_string_ptr_ptr_2b6fa(
                    this as *mut __split_buffer_pointer_layout_1e63,
                    __split_buffer_pointer_layout_1e63::__Cr_begin_14301(
                        this as *mut __split_buffer_pointer_layout_1e63,
                    )
                    .offset(d.wrapping_neg()),
                    end,
                );
            } else {
                let c: usize = 2usize
                    .wrapping_mul(__split_buffer_pointer_layout_1e63::__Cr_capacity_const_a20d7(
                        this as *const __split_buffer_pointer_layout_1e63,
                    ))
                    .max(1);
                let mut t = rt::room!(Self);
                Self::__Cr_ctor_usize_usize_allocator_string_ptr_ref_0f254(
                    &raw mut t,
                    c,
                    c / 4,
                    *__split_buffer_pointer_layout_1e63::__Cr___get_allocator_0a5ac(
                        this as *mut __split_buffer_pointer_layout_1e63,
                    ),
                );
                let ___t = rt::guard(&raw mut t);
                Self::__Cr___construct_at_end_move_iterator_string_ptr_ptr_0_move_iterator_string_ptr_ptr_move_iterator_stri_b27ff(&raw mut t, move_iterator_string_ptr_ptr::__Cr_new_string_ptr_ptr_9be13(__split_buffer_pointer_layout_1e63::__Cr_begin_14301(this as *mut __split_buffer_pointer_layout_1e63)), move_iterator_string_ptr_ptr::__Cr_new_string_ptr_ptr_9be13(end));
                __split_buffer_pointer_layout_1e63::__Cr___swap_without_allocator___split_buffer_pointer_layout_1e63_ref_75ea2(this as *mut __split_buffer_pointer_layout_1e63, &raw mut t.base);
            }
        }
        allocator_traits_allocator_string_ptr::__Cr_construct_string_ptr_string_ptr_0_allocator_string_ptr_ref_string_ptr_ptr_string__f0c32(*__split_buffer_pointer_layout_1e63::__Cr___get_allocator_0a5ac(this as *mut __split_buffer_pointer_layout_1e63), __to_address_string_ptr(end), *__args);
        end = end.add(1);
        __split_buffer_pointer_layout_1e63::__Cr___set_sentinel_string_ptr_ptr_effcc(
            this as *mut __split_buffer_pointer_layout_1e63,
            end,
        );
    }
}

impl __split_buffer_055f {
    #[inline]
    pub unsafe fn emplace_back_vector_ArgSpec_ptr_ref(this: *mut Self, __args: *mut *mut vector_ArgSpec) {
        let mut end = __split_buffer_pointer_layout_6586::end(this as *mut __split_buffer_pointer_layout_6586);
        if __split_buffer_pointer_layout_6586::__back_spare(this as *const __split_buffer_pointer_layout_6586) == 0 {
            if __split_buffer_pointer_layout_6586::__front_spare(this as *const __split_buffer_pointer_layout_6586) > 0
            {
                let mut d = __split_buffer_pointer_layout_6586::__front_spare(
                    this as *const __split_buffer_pointer_layout_6586,
                ) as isize;
                d = d.wrapping_add(1) / 2;
                end = move__f672(
                    __split_buffer_pointer_layout_6586::begin(this as *mut __split_buffer_pointer_layout_6586),
                    end,
                    __split_buffer_pointer_layout_6586::begin(this as *mut __split_buffer_pointer_layout_6586)
                        .offset(d.wrapping_neg()),
                );
                __split_buffer_pointer_layout_6586::__set_valid_range_vector_ArgSpec_ptr_ptr(
                    this as *mut __split_buffer_pointer_layout_6586,
                    __split_buffer_pointer_layout_6586::begin(this as *mut __split_buffer_pointer_layout_6586)
                        .offset(d.wrapping_neg()),
                    end,
                );
            } else {
                let c: usize = 2usize
                    .wrapping_mul(__split_buffer_pointer_layout_6586::capacity(
                        this as *const __split_buffer_pointer_layout_6586,
                    ))
                    .max(1);
                let mut t = rt::room!(Self);
                Self::ctor(
                    &raw mut t,
                    c,
                    c / 4,
                    *__split_buffer_pointer_layout_6586::__get_allocator(
                        this as *mut __split_buffer_pointer_layout_6586,
                    ),
                );
                let ___t = rt::guard(&raw mut t);
                Self::__construct_at_end_eb6e(
                    &raw mut t,
                    move_iterator_vector_ArgSpec_ptr_ptr::new(__split_buffer_pointer_layout_6586::begin(
                        this as *mut __split_buffer_pointer_layout_6586,
                    )),
                    move_iterator_vector_ArgSpec_ptr_ptr::new(end),
                );
                __split_buffer_pointer_layout_6586::__swap_without_allocator(
                    this as *mut __split_buffer_pointer_layout_6586,
                    &raw mut t.base,
                );
            }
        }
        allocator_traits_allocator_vector_ArgSpec_ptr::construct_0696(
            *__split_buffer_pointer_layout_6586::__get_allocator(this as *mut __split_buffer_pointer_layout_6586),
            __to_address_vector_ArgSpec_ptr(end),
            *__args,
        );
        end = end.add(1);
        __split_buffer_pointer_layout_6586::__set_sentinel(this as *mut __split_buffer_pointer_layout_6586, end);
    }

    #[inline]
    pub unsafe fn emplace_back_vector_ArgSpec_ptr(this: *mut Self, __args: *mut *mut vector_ArgSpec) {
        let mut end = __split_buffer_pointer_layout_6586::end(this as *mut __split_buffer_pointer_layout_6586);
        if __split_buffer_pointer_layout_6586::__back_spare(this as *const __split_buffer_pointer_layout_6586) == 0 {
            if __split_buffer_pointer_layout_6586::__front_spare(this as *const __split_buffer_pointer_layout_6586) > 0
            {
                let mut d = __split_buffer_pointer_layout_6586::__front_spare(
                    this as *const __split_buffer_pointer_layout_6586,
                ) as isize;
                d = d.wrapping_add(1) / 2;
                end = move__f672(
                    __split_buffer_pointer_layout_6586::begin(this as *mut __split_buffer_pointer_layout_6586),
                    end,
                    __split_buffer_pointer_layout_6586::begin(this as *mut __split_buffer_pointer_layout_6586)
                        .offset(d.wrapping_neg()),
                );
                __split_buffer_pointer_layout_6586::__set_valid_range_vector_ArgSpec_ptr_ptr(
                    this as *mut __split_buffer_pointer_layout_6586,
                    __split_buffer_pointer_layout_6586::begin(this as *mut __split_buffer_pointer_layout_6586)
                        .offset(d.wrapping_neg()),
                    end,
                );
            } else {
                let c: usize = 2usize
                    .wrapping_mul(__split_buffer_pointer_layout_6586::capacity(
                        this as *const __split_buffer_pointer_layout_6586,
                    ))
                    .max(1);
                let mut t = rt::room!(Self);
                Self::ctor(
                    &raw mut t,
                    c,
                    c / 4,
                    *__split_buffer_pointer_layout_6586::__get_allocator(
                        this as *mut __split_buffer_pointer_layout_6586,
                    ),
                );
                let ___t = rt::guard(&raw mut t);
                Self::__construct_at_end_eb6e(
                    &raw mut t,
                    move_iterator_vector_ArgSpec_ptr_ptr::new(__split_buffer_pointer_layout_6586::begin(
                        this as *mut __split_buffer_pointer_layout_6586,
                    )),
                    move_iterator_vector_ArgSpec_ptr_ptr::new(end),
                );
                __split_buffer_pointer_layout_6586::__swap_without_allocator(
                    this as *mut __split_buffer_pointer_layout_6586,
                    &raw mut t.base,
                );
            }
        }
        allocator_traits_allocator_vector_ArgSpec_ptr::construct_0e5a(
            *__split_buffer_pointer_layout_6586::__get_allocator(this as *mut __split_buffer_pointer_layout_6586),
            __to_address_vector_ArgSpec_ptr(end),
            *__args,
        );
        end = end.add(1);
        __split_buffer_pointer_layout_6586::__set_sentinel(this as *mut __split_buffer_pointer_layout_6586, end);
    }
}

impl __split_buffer_usize_3b9e {
    #[inline]
    pub unsafe fn emplace_back_usize_ref(this: *mut Self, __args: *const usize) {
        let mut end = __split_buffer_size_layout_9e88::__Cr_end_33f47(this as *mut __split_buffer_size_layout_9e88);
        if __split_buffer_size_layout_9e88::__back_spare(this as *const __split_buffer_size_layout_9e88) == 0 {
            if __split_buffer_size_layout_9e88::__front_spare(this as *const __split_buffer_size_layout_9e88) > 0 {
                let mut d =
                    __split_buffer_size_layout_9e88::__front_spare(this as *const __split_buffer_size_layout_9e88)
                        as isize;
                d = d.wrapping_add(1) / 2;
                end = move__usize_ptr_usize_ptr(
                    __split_buffer_size_layout_9e88::__Cr_begin_a9c53(this as *mut __split_buffer_size_layout_9e88),
                    end,
                    __split_buffer_size_layout_9e88::__Cr_begin_a9c53(this as *mut __split_buffer_size_layout_9e88)
                        .offset(d.wrapping_neg()),
                );
                __split_buffer_size_layout_9e88::__Cr___set_valid_range_usize_ptr_usize_ptr_b356a(
                    this as *mut __split_buffer_size_layout_9e88,
                    __split_buffer_size_layout_9e88::__Cr_begin_a9c53(this as *mut __split_buffer_size_layout_9e88)
                        .offset(d.wrapping_neg()),
                    end,
                );
            } else {
                let c: usize = 2usize
                    .wrapping_mul(__split_buffer_size_layout_9e88::__Cr_capacity_const_40aa9(
                        this as *const __split_buffer_size_layout_9e88,
                    ))
                    .max(1);
                let mut t = rt::room!(Self);
                Self::__Cr_ctor_usize_usize_allocator_usize_ref_0f961(
                    &raw mut t,
                    c,
                    c / 4,
                    *__split_buffer_size_layout_9e88::__Cr___get_allocator_6bdbd(
                        this as *mut __split_buffer_size_layout_9e88,
                    ),
                );
                let ___t = rt::guard(&raw mut t);
                Self::__construct_at_end_move_iterator_usize_ptr_0(
                    &raw mut t,
                    move_iterator_usize_ptr::new(__split_buffer_size_layout_9e88::__Cr_begin_a9c53(
                        this as *mut __split_buffer_size_layout_9e88,
                    )),
                    move_iterator_usize_ptr::new(end),
                );
                __split_buffer_size_layout_9e88::__swap_without_allocator(
                    this as *mut __split_buffer_size_layout_9e88,
                    &raw mut t.base,
                );
            }
        }
        allocator_traits_allocator_usize::__Cr_construct_usize_usize_ref_0_allocator_usize_ref_usize_ptr_usize_ref_361_d73a9(*__split_buffer_size_layout_9e88::__Cr___get_allocator_6bdbd(this as *mut __split_buffer_size_layout_9e88), __to_address_usize(end), *__args);
        end = end.add(1);
        __split_buffer_size_layout_9e88::__Cr___set_sentinel_usize_ptr_9525f(
            this as *mut __split_buffer_size_layout_9e88,
            end,
        );
    }
}
