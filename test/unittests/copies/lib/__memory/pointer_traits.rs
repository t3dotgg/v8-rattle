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

use crate::experimental::fuzztests::modules_fuzztest::{
    DefaultExportKind, DriverActionKind, EdgeKind, OpKind, SyntheticModuleKind, ThenSettleKind, WrapperKind,
};
use crate::lib::__filesystem::path::path;
use crate::lib::__memory::pointer_traits::{pointer_traits___tree_node_base_void_ptr_ptr, pointer_traits_ee1e};
use crate::lib::__tree::{__tree_end_node___tree_node_base_void_ptr_ptr, __tree_node_base_void_ptr};
use crate::lib::__utility::pair::pair_i32_i32;
use crate::lib::third_party::abseil_cpp::absl::strings::internal::str_split_internal::Splitter_ByChar_AllowEmpty_string_view_ConvertToContainer_vector_string_view_string_view_call_raw_view;
use crate::src::base::strong_alias::SharedFlag;
use crate::src::codegen::machine_type::MachineType;
use crate::src::compiler::backend::instruction::AllocatedOperand;
use crate::src::compiler::write_barrier_kind::WriteBarrierKind;
use crate::src::copies::lib::__iterator::wrap_iter::{
    __Cr___wrap_iter_const_Value_ptr_6149b, __Cr___wrap_iter_u16_ptr_d44c5, __wrap_iter_Tagged_Object_ptr,
    __wrap_iter_const_Entry_ptr, __wrap_iter_const_HeapBase_ptr_ptr, __wrap_iter_const_ValueType_ptr,
    __wrap_iter_const_pair_i32_i32_ptr, __wrap_iter_i32_ptr, __wrap_iter_void_ptr_ptr,
};
use crate::src::copies::lib::__memory::pointer_traits::{
    __to_address___wrap_iter_i32_ptr_0, pointer_traits___tree_node_usize_void_ptr_ptr, pointer_traits_fa3e,
    pointer_traits_fb41,
};
use crate::src::copies::lib::__tree::{__tree_node___value_type_u32_i32_void_ptr, __tree_node_usize_void_ptr};
use crate::src::copies::lib::__utility::pair::{
    pair_const_u32_BranchHintMap, pair_const_u32_CompilationPriority, pair_const_u32_i32, pair_usize_i32,
};
use crate::src::debug::debug_interface::ScopeIterator_ScopeType;
use crate::src::handles::handles::Handle_FixedArray;
use crate::src::heap::cppgc_internal::heap_base::HeapBase;
use crate::src::objects::intl_objects::NumberFormatSpan;
use crate::src::objects::tagged::Tagged_Object;
use crate::src::runtime::runtime::Runtime_FunctionId;
use crate::src::torque::copies::lib::__hash_table::__hash_node_base_5ed9;
use crate::src::torque::copies::lib::__memory::pointer_traits::{
    pointer_traits_d414, pointer_traits_de4d, pointer_traits_pair_const_string_JsonValue_ptr,
};
use crate::src::torque::copies::lib::__tree::__tree_node_c7d7;
use crate::src::torque::copies::lib::__utility::pair::pair_const_string_JsonValue;
use crate::src::wasm::value_type::{GenericKind, Nullability, ValueType};
use crate::src::wasm::wasm_debug::{DebugSideTable_Entry, DebugSideTable_Entry_Value};
use crate::src::wasm::wasm_module::AddressType;
use crate::src::wasm::wasm_opcodes::WasmOpcode;
use crate::src::wasm::wasm_value::WasmValue;
use crate::test_::common::copies::lib::__utility::pair::pair_const_i32_u32;
use crate::test_::unittests::base::logging_unittest::TestClass1;
use crate::test_::unittests::base::small_vector_unittest::NonTrivial_i32;
use crate::test_::unittests::copies::include::cppgc::member::BasicMember_GCed_50b4;
use crate::test_::unittests::copies::lib::__hash_table::{
    __hash_node_base_0efd, __hash_node_base_1b82, __hash_node_base_4205, __hash_node_base_5825, __hash_node_base_6bce,
    __hash_node_base_8d7a, __hash_node_base_a077, __hash_node_base_b491, __hash_node_base_f396, __hash_node_base_f664,
    __hash_node_base_ff68,
};
use crate::test_::unittests::copies::lib::__iterator::wrap_iter::{
    __wrap_iter_36f7, __wrap_iter_37a1, __wrap_iter_761e, __wrap_iter_85cb, __wrap_iter_Edge_ptr,
    __wrap_iter_GenericKind_ptr, __wrap_iter_Handle_FixedArray_ptr, __wrap_iter_NonTrivial_i32_ptr,
    __wrap_iter_SnapshotScopeId_ptr, __wrap_iter_StateTransition_ptr, __wrap_iter_WasmOpcode_ptr,
    __wrap_iter_WasmValue_ptr, __wrap_iter_b997, __wrap_iter_cf9f, __wrap_iter_const_AddressType_ptr,
    __wrap_iter_const_AllocatedOperand_ptr, __wrap_iter_const_CompileType_ptr, __wrap_iter_const_CopyableAny_ptr,
    __wrap_iter_const_DebugSideTableEntry_ptr, __wrap_iter_const_DefaultExportKind_ptr,
    __wrap_iter_const_DictionaryEntry_string_ptr, __wrap_iter_const_DriverActionKind_ptr,
    __wrap_iter_const_EdgeKind_ptr, __wrap_iter_const_FieldType_ptr, __wrap_iter_const_FlagAndName_ptr,
    __wrap_iter_const_FunctionId_ptr, __wrap_iter_const_GenericKind_ptr, __wrap_iter_const_MachineType_ptr,
    __wrap_iter_const_Nullability_ptr, __wrap_iter_const_NumberFormatSpan_ptr, __wrap_iter_const_OpKind_ptr,
    __wrap_iter_const_ScopeType_ptr, __wrap_iter_const_SharedFlag_ptr, __wrap_iter_const_SnapshotScopeId_ptr,
    __wrap_iter_const_SyntheticModuleKind_ptr, __wrap_iter_const_Tagged_Object_ptr, __wrap_iter_const_TestClass1_ptr,
    __wrap_iter_const_ThenSettleKind_ptr, __wrap_iter_const_TrapHandlerStyle_ptr, __wrap_iter_const_ValType_ptr,
    __wrap_iter_const_WasmOpcode_ptr, __wrap_iter_const_WrapperKind_ptr, __wrap_iter_const_WriteBarrierKind_ptr,
    __wrap_iter_const_i16_ptr, __wrap_iter_const_path_ptr, __wrap_iter_pair_string_Regexp_ptr_ptr,
    __wrap_iter_pair_usize_i32_ptr, __wrap_iter_raw_view_ptr,
};
use crate::test_::unittests::copies::lib::__memory::shared_ptr::{
    __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_092f9, __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_106fe,
    __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_3f7df, __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_455e2,
    __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_475dc, __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_494bd,
    __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_77ca7, __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_87178,
    __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_b3e3c, __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_b77b0,
    __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_b9779, __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_c877b,
    __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_d1715, __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_d4004,
    __shared_ptr_emplace_1b76, __shared_ptr_emplace_2e6a, __shared_ptr_emplace_33cf, __shared_ptr_emplace_4d27,
    __shared_ptr_emplace_5a6a, __shared_ptr_emplace_88de, __shared_ptr_emplace_8bbb, __shared_ptr_emplace_9193,
    __shared_ptr_emplace_CompileResolver_b6fb, __shared_ptr_emplace_DeleteCounter_22f4,
    __shared_ptr_emplace_DeleteNative_c9db, __shared_ptr_emplace_EmptyResolver_1b3a,
    __shared_ptr_emplace_MetricsRecorder_be78, __shared_ptr_emplace_MockTaskRunner_605d,
    __shared_ptr_emplace_MockTaskRunner_68a3, __shared_ptr_emplace_MockTaskRunner_a44e,
    __shared_ptr_emplace_MockTaskRunner_f6a6, __shared_ptr_emplace_OnceAction_fn_1cdc,
    __shared_ptr_emplace_OnceAction_fn_1e17, __shared_ptr_emplace_OnceAction_fn_3e31,
    __shared_ptr_emplace_OnceAction_fn_61c0, __shared_ptr_emplace_OnceAction_fn_6654,
    __shared_ptr_emplace_OnceAction_fn_c866, __shared_ptr_emplace_OnceAction_fn_d780,
    __shared_ptr_emplace_OnceAction_fn_e0c9, __shared_ptr_emplace_OnceImpl_usize_97bf,
    __shared_ptr_emplace_TestResolver_8383, __shared_ptr_emplace_TestResolver_86cc,
    __shared_ptr_emplace_TestResolver_e693, __shared_ptr_emplace_b5db, __shared_ptr_emplace_e102,
    __shared_ptr_emplace_f34a, __shared_ptr_emplace_tuple_bool_bool_299d, __shared_ptr_pointer_0733,
    __shared_ptr_pointer_0c07, __shared_ptr_pointer_11b2, __shared_ptr_pointer_11f5, __shared_ptr_pointer_1351,
    __shared_ptr_pointer_15a0, __shared_ptr_pointer_1716, __shared_ptr_pointer_1927, __shared_ptr_pointer_1d1f,
    __shared_ptr_pointer_209e, __shared_ptr_pointer_2e81, __shared_ptr_pointer_311e, __shared_ptr_pointer_39f7,
    __shared_ptr_pointer_4200, __shared_ptr_pointer_46fa, __shared_ptr_pointer_5204, __shared_ptr_pointer_52b6,
    __shared_ptr_pointer_56bf, __shared_ptr_pointer_582a, __shared_ptr_pointer_5973, __shared_ptr_pointer_5d3c,
    __shared_ptr_pointer_5eb3, __shared_ptr_pointer_5f8f, __shared_ptr_pointer_621a, __shared_ptr_pointer_62c3,
    __shared_ptr_pointer_6bd7, __shared_ptr_pointer_6c58, __shared_ptr_pointer_71f7, __shared_ptr_pointer_75da,
    __shared_ptr_pointer_7e9c, __shared_ptr_pointer_83c7, __shared_ptr_pointer_83f6, __shared_ptr_pointer_848e,
    __shared_ptr_pointer_85f1, __shared_ptr_pointer_9dd7, __shared_ptr_pointer_Maybe_u32_ptr_bf42,
    __shared_ptr_pointer_Reduction_ptr_d69c, __shared_ptr_pointer_State_ptr_272e, __shared_ptr_pointer_State_ptr_8c82,
    __shared_ptr_pointer_State_ptr_c821, __shared_ptr_pointer_TestInfo_ptr_1177,
    __shared_ptr_pointer_TestInfo_ptr_21db, __shared_ptr_pointer_TestInfo_ptr_2235,
    __shared_ptr_pointer_TestInfo_ptr_3cc0, __shared_ptr_pointer_TestInfo_ptr_49c9,
    __shared_ptr_pointer_TestInfo_ptr_4a59, __shared_ptr_pointer_TestInfo_ptr_4cf0,
    __shared_ptr_pointer_TestInfo_ptr_637c, __shared_ptr_pointer_TestInfo_ptr_650d,
    __shared_ptr_pointer_TestInfo_ptr_6bc2, __shared_ptr_pointer_TestInfo_ptr_6daa,
    __shared_ptr_pointer_TestInfo_ptr_7f04, __shared_ptr_pointer_TestInfo_ptr_82e9,
    __shared_ptr_pointer_TestInfo_ptr_8405, __shared_ptr_pointer_TestInfo_ptr_90b2,
    __shared_ptr_pointer_TestInfo_ptr_92c2, __shared_ptr_pointer_TestInfo_ptr_9bae,
    __shared_ptr_pointer_TestInfo_ptr_a0ef, __shared_ptr_pointer_TestInfo_ptr_a2ec,
    __shared_ptr_pointer_TestInfo_ptr_ac00, __shared_ptr_pointer_TestInfo_ptr_b0f5,
    __shared_ptr_pointer_TestInfo_ptr_ba8d, __shared_ptr_pointer_TestInfo_ptr_bd47,
    __shared_ptr_pointer_TestInfo_ptr_c025, __shared_ptr_pointer_TestInfo_ptr_cae9,
    __shared_ptr_pointer_TestInfo_ptr_d24f, __shared_ptr_pointer_TestInfo_ptr_db9a,
    __shared_ptr_pointer_TestInfo_ptr_dccc, __shared_ptr_pointer_TestInfo_ptr_e1ca,
    __shared_ptr_pointer_TestInfo_ptr_eab1, __shared_ptr_pointer_TestInfo_ptr_f0fb,
    __shared_ptr_pointer_TestInfo_ptr_f89a, __shared_ptr_pointer_TestInfo_ptr_fcda,
    __shared_ptr_pointer_WasmModule_ptr_0e93, __shared_ptr_pointer_a014, __shared_ptr_pointer_a96f,
    __shared_ptr_pointer_aade, __shared_ptr_pointer_ab88, __shared_ptr_pointer_b0ba, __shared_ptr_pointer_b49a,
    __shared_ptr_pointer_b5dd, __shared_ptr_pointer_b9f4, __shared_ptr_pointer_bd4e, __shared_ptr_pointer_cb1e,
    __shared_ptr_pointer_const_RE_ptr_636d, __shared_ptr_pointer_d9f0, __shared_ptr_pointer_ddd8,
    __shared_ptr_pointer_e410, __shared_ptr_pointer_e423, __shared_ptr_pointer_e97a, __shared_ptr_pointer_eb79,
    __shared_ptr_pointer_ef66, __shared_ptr_pointer_f210, __shared_ptr_pointer_f2a8, __shared_ptr_pointer_f51d,
    __shared_ptr_pointer_f97a, __shared_ptr_pointer_fbee, __shared_ptr_pointer_i32_ptr_5ba0,
};
use crate::test_::unittests::copies::lib::__tree::{
    __tree_node_0594, __tree_node_1750, __tree_node_1bd3, __tree_node_2327, __tree_node_24d6, __tree_node_3c58,
    __tree_node_40e4, __tree_node_4573, __tree_node_54d3, __tree_node_5996, __tree_node_7ddf, __tree_node_8d84,
    __tree_node_977d, __tree_node_BasePage_ptr_void_ptr, __tree_node_Node_ptr_void_ptr,
    __tree_node_NormalPage_ptr_void_ptr, __tree_node_PositionTableEntry_void_ptr, __tree_node_RuneRange_void_ptr,
    __tree_node_Tagged_Smi_void_ptr, __tree_node___value_type_Key_Key_void_ptr,
    __tree_node___value_type_i32_string_void_ptr, __tree_node___value_type_usize_bool_void_ptr, __tree_node_b088,
    __tree_node_caf4, __tree_node_ce73, __tree_node_const_NotAssignable_ptr_void_ptr, __tree_node_d46e,
    __tree_node_dc66, __tree_node_e372, __tree_node_e37d, __tree_node_f32_void_ptr, __tree_node_f348,
    __tree_node_f64_void_ptr, __tree_node_fee5, __tree_node_i16_void_ptr, __tree_node_i64_void_ptr,
    __tree_node_i8_void_ptr, __tree_node_isize_void_ptr, __tree_node_u16_void_ptr, __tree_node_u64_void_ptr,
    __tree_node_u8_void_ptr,
};
use crate::test_::unittests::copies::lib::__utility::pair::{
    pair_0841, pair_362a, pair_LocationOperand_LocationOperand, pair_ad1f, pair_const_Key_Key,
    pair_const_MachineRepresentation_i32, pair_const_ShuffleKey_6bb4, pair_const_Type_i32,
    pair_const_UseCounterFeature_i32, pair_const_i32_Block_ptr, pair_const_i32_MoveOnlyType_i32,
    pair_const_i32_MutablePage_ptr, pair_const_i32_string, pair_const_string_5cdf, pair_const_string_9b1d,
    pair_const_string_CachedKey, pair_const_string_CanonicalTypeIndex, pair_const_string_CapturedOperation,
    pair_const_string_ExportSnapshot, pair_const_string_Global_Module, pair_const_string_unique_ptr_Entry,
    pair_const_usize_MoveOnlyType_usize, pair_const_usize_bool, pair_const_usize_string, pair_string_Regexp_ptr,
    pair_unique_ptr_Task_TimeTicks,
};
use crate::test_::unittests::copies::lib::list::{
    __list_node_261e, __list_node_3656, __list_node_3af6, __list_node_4eab, __list_node_6b16, __list_node_6e62,
    __list_node_CopyableAny_void_ptr, __list_node_ElementOfImplCorpusType_void_ptr,
    __list_node_JumpTablePatcher_void_ptr, __list_node_JumpTableRunner_void_ptr,
    __list_node_ThreadWithNewIsolate_void_ptr, __list_node_a585, __list_node_ba5d, __list_node_base_091d,
    __list_node_base_2b2d, __list_node_base_33ac, __list_node_base_3414, __list_node_base_3c03, __list_node_base_50e2,
    __list_node_base_7ef9, __list_node_base_9588, __list_node_base_CopyableAny_void_ptr,
    __list_node_base_ElementOfImplCorpusType_void_ptr, __list_node_base_JumpTablePatcher_void_ptr,
    __list_node_base_JumpTableRunner_void_ptr, __list_node_base_ThreadWithNewIsolate_void_ptr, __list_node_base_a542,
    __list_node_base_d25b, __list_node_base_d8c2, __list_node_base_i32_void_ptr, __list_node_base_tuple_i8_void_ptr,
    __list_node_base_usize_void_ptr, __list_node_cdb3, __list_node_df83, __list_node_ff9f, __list_node_i32_void_ptr,
    __list_node_tuple_i8_void_ptr, __list_node_usize_void_ptr,
};
use crate::test_::unittests::execution::microtask_queue_unittest::MicrotaskQueueTestConfig;
use crate::test_::unittests::flags::flag_definitions_unittest::FlagAndName;
use crate::test_::unittests::profiler::heap_snapshot_scopes_unittest::SnapshotScopeId;
use crate::test_::unittests::wasm::liftoff_inspection_unittest::DebugSideTableEntry;
use crate::test_::unittests::wasm::trap_handler_native_unittest::TrapHandlerStyle;
use crate::test_::unittests::wasm::type_canonicalization_fuzztest::{FieldType, ValType};
use crate::test_::unittests::wasm::wasm_usecounters::CompileType;
use crate::third_party::fuzztest::src::fuzztest::internal::any::CopyableAny;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::regexp_dfa::{
    RegexpDFA_Edge, RegexpDFA_State_StateTransition,
};
use crate::third_party::fuzztest::src::fuzztest::internal::table_of_recent_compares::{
    DictionaryEntry_string, DictionaryEntry_vector_i32, DictionaryEntry_vector_u16, DictionaryEntry_vector_u8,
};
use crate::third_party::re2::src::re2::regexp::RuneRange;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_const_RuneRange_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_const_pair_const_i32_u32_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_f3dc {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_ebf6 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_const_pair_const_u32_i32_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_const_pair_const_Key_Key_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_92d6 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_06df {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_27e5 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_b569 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_4133 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_a2b2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_0fff {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_1c58 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_de61 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_abee {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_a4f5 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_e78b {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_ab12 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_fc7e {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits___list_node_i32_void_ptr_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_0643 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_5dfe {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_e3e5 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_a388 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_b162 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_6e0d {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_2a38 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_8f99 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_b884 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_15aa {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_0353 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_1f05 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits___list_node_usize_void_ptr_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_a5cc {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_d949 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_d489 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_e79c {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_e6b9 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_ea2a {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_8a4a {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_989d {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_8f03 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_59bb {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_0f78 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_2425 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_e2d5 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_909d {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_6a5b {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_b996 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_790c {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_e8a0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_584e {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_5e39 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_295c {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_89a6 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_b85f {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_f0a6 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_c5cd {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_ba52 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_ccdc {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_2e52 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_c0e9 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_cf9f {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_8c7e {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_61c1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_90b7 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_332e {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_bc26 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_0973 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_0335 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_0b74 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_f890 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_8180 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_85dd {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_73e9 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_5e57 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_f53a {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_5094 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_bd35 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_e256 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_514b {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_8204 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_3116 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_ef96 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_aec8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_14c2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_d1fd {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_20ed {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_992a {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_1d07 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_5d96 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_1069 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_9ede {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_297b {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_94c2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_1ddb {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_793c {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_b9dc {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_13ef {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_649c {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_46ba {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_35ad {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_b81c {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_56a4 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_ceee {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_2383 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_7d63 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_88b4 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_b049 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_7d05 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_67c4 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_9725 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_40de {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_1488 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_e61e {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_5b67 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_93ca {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_40c2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_a686 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_f361 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_4cba {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_1969 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_b40b {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_69e3 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_71e5 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_4676 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_35d5 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_deb4 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_a4c1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_e041 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_601c {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_a372 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_34f0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_3bbe {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_0fb5 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_aa41 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_2bdc {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_8c94 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_4533 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_8ab2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_fb36 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_48cf {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_19a5 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_2481 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_217e {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_fbb9 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_b229 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_0dae {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_2d31 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_68f8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_116b {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_0afc {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_6bdc {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_c2c6 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_62a1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_710a {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_1db6 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_4d20 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_0a57 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_3716 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_5c0d {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_b3d7 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_f903 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_332b {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_ca9b {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_e6aa {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_02c5 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_b135 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_037f {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_0959 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_12ad {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_733f {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_a60a {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_e3e4 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_3938 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_3f86 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_cee9 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_c1f0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_8d62 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_4776 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_c585 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_a477 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_5abc {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_4cad {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_0e28 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_5f36 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_f119 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_daf1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_fe36 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_13d3 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_2a54 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_ad5c {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_ba64 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_e642 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_515d {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_e509 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_b98d {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_808a {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_edd9 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_1611 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_e920 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_c0ca {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_ed45 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_eb97 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits___tree_node_f64_void_ptr_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits___tree_node_f32_void_ptr_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits___tree_node_i64_void_ptr_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits___tree_node_isize_void_ptr_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_b2ba {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits___tree_node_i16_void_ptr_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits___tree_node_i8_void_ptr_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_2227 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_68db {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_fdd8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_60b8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_ed31 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_ccca {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_0024 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_c75c {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_402c {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_4afa {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_4222 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_4872 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_e655 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_2afd {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_6c50 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_c9a7 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_dfb4 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_4b04 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_240c {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_50aa {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_168d {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_5573 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_660c {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits___tree_node_u8_void_ptr_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits___tree_node_u64_void_ptr_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits___tree_node_u16_void_ptr_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_9a18 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_f582 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_591f {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_87b1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_pair_const_i32_string_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_74c6 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_e6a3 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_pair_const_i32_Block_ptr_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_13d8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_be4b {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_993d {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_f1da {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_96de {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_e316 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_pair_const_string_CachedKey_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_2cc1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_pair_const_u32_BranchHintMap_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_223c {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_pair_const_usize_bool_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_pair_const_usize_string_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_8d4f {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_de55 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_4f1c {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_96b0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_f17e {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_pair_const_Type_i32_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_d092 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_pair_const_Key_Key_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_e57b {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_3b44 {
    pub _empty: u8,
}

impl pointer_traits_const_RuneRange_ptr {
    #[inline]
    pub unsafe fn pointer_to(__r: *const RuneRange) -> *const RuneRange { __r }
}

impl pointer_traits_const_pair_const_i32_u32_ptr {
    #[inline]
    pub unsafe fn pointer_to(__r: *const pair_const_i32_u32) -> *const pair_const_i32_u32 { __r }
}

impl pointer_traits_f3dc {
    #[inline]
    pub unsafe fn pointer_to(
        __r: *const pair_const_string_unique_ptr_Entry,
    ) -> *const pair_const_string_unique_ptr_Entry {
        __r
    }
}

impl pointer_traits_ebf6 {
    #[inline]
    pub unsafe fn pointer_to(
        __r: *const pair_const_string_CapturedOperation,
    ) -> *const pair_const_string_CapturedOperation {
        __r
    }
}

impl pointer_traits_const_pair_const_u32_i32_ptr {
    #[inline]
    pub unsafe fn pointer_to(__r: *const pair_const_u32_i32) -> *const pair_const_u32_i32 { __r }
}

impl pointer_traits_const_pair_const_Key_Key_ptr {
    #[inline]
    pub unsafe fn pointer_to(__r: *const pair_const_Key_Key) -> *const pair_const_Key_Key { __r }
}

impl pointer_traits_92d6 {
    #[inline]
    pub unsafe fn pointer_to(__r: *const pair_const_ShuffleKey_6bb4) -> *const pair_const_ShuffleKey_6bb4 { __r }
}

impl pointer_traits_06df {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_a077) -> *mut __hash_node_base_a077 { __r }
}

impl pointer_traits_27e5 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_f664) -> *mut __hash_node_base_f664 { __r }
}

impl pointer_traits_d414 {
    #[inline]
    pub unsafe fn __Cr_pointer_to___hash_node_base_5ed9_ref_1d5dd(
        __r: *mut __hash_node_base_5ed9,
    ) -> *mut __hash_node_base_5ed9 {
        __r
    }
}

impl pointer_traits_b569 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_ff68) -> *mut __hash_node_base_ff68 { __r }
}

impl pointer_traits_4133 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_1b82) -> *mut __hash_node_base_1b82 { __r }
}

impl pointer_traits_a2b2 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_0efd) -> *mut __hash_node_base_0efd { __r }
}

impl pointer_traits_0fff {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_6bce) -> *mut __hash_node_base_6bce { __r }
}

impl pointer_traits_1c58 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_5825) -> *mut __hash_node_base_5825 { __r }
}

impl pointer_traits_de61 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_4205) -> *mut __hash_node_base_4205 { __r }
}

impl pointer_traits_a4f5 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_b491) -> *mut __hash_node_base_b491 { __r }
}

impl pointer_traits_abee {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_8d7a) -> *mut __hash_node_base_8d7a { __r }
}

impl pointer_traits_e78b {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_f396) -> *mut __hash_node_base_f396 { __r }
}

impl pointer_traits_ab12 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __list_node_CopyableAny_void_ptr) -> *mut __list_node_CopyableAny_void_ptr {
        __r
    }
}

impl pointer_traits_fc7e {
    #[inline]
    pub unsafe fn pointer_to(
        __r: *mut __list_node_ElementOfImplCorpusType_void_ptr,
    ) -> *mut __list_node_ElementOfImplCorpusType_void_ptr {
        __r
    }
}

impl pointer_traits___list_node_i32_void_ptr_ptr {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __list_node_i32_void_ptr) -> *mut __list_node_i32_void_ptr { __r }
}

impl pointer_traits_0643 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __list_node_261e) -> *mut __list_node_261e { __r }
}

impl pointer_traits_5dfe {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __list_node_tuple_i8_void_ptr) -> *mut __list_node_tuple_i8_void_ptr { __r }
}

impl pointer_traits_e3e5 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __list_node_6b16) -> *mut __list_node_6b16 { __r }
}

impl pointer_traits_a388 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __list_node_ba5d) -> *mut __list_node_ba5d { __r }
}

impl pointer_traits_b162 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __list_node_4eab) -> *mut __list_node_4eab { __r }
}

impl pointer_traits_6e0d {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __list_node_df83) -> *mut __list_node_df83 { __r }
}

impl pointer_traits_2a38 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __list_node_3af6) -> *mut __list_node_3af6 { __r }
}

impl pointer_traits_8f99 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __list_node_3656) -> *mut __list_node_3656 { __r }
}

impl pointer_traits_b884 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __list_node_ff9f) -> *mut __list_node_ff9f { __r }
}

impl pointer_traits_15aa {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __list_node_6e62) -> *mut __list_node_6e62 { __r }
}

impl pointer_traits_0353 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __list_node_a585) -> *mut __list_node_a585 { __r }
}

impl pointer_traits_1f05 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __list_node_cdb3) -> *mut __list_node_cdb3 { __r }
}

impl pointer_traits___list_node_usize_void_ptr_ptr {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __list_node_usize_void_ptr) -> *mut __list_node_usize_void_ptr { __r }
}

impl pointer_traits_a5cc {
    #[inline]
    pub unsafe fn pointer_to(
        __r: *mut __list_node_JumpTablePatcher_void_ptr,
    ) -> *mut __list_node_JumpTablePatcher_void_ptr {
        __r
    }
}

impl pointer_traits_d949 {
    #[inline]
    pub unsafe fn pointer_to(
        __r: *mut __list_node_JumpTableRunner_void_ptr,
    ) -> *mut __list_node_JumpTableRunner_void_ptr {
        __r
    }
}

impl pointer_traits_d489 {
    #[inline]
    pub unsafe fn pointer_to(
        __r: *mut __list_node_ThreadWithNewIsolate_void_ptr,
    ) -> *mut __list_node_ThreadWithNewIsolate_void_ptr {
        __r
    }
}

impl pointer_traits_e79c {
    #[inline]
    pub unsafe fn pointer_to(
        __r: *mut __list_node_base_CopyableAny_void_ptr,
    ) -> *mut __list_node_base_CopyableAny_void_ptr {
        __r
    }
}

impl pointer_traits_e6b9 {
    #[inline]
    pub unsafe fn pointer_to(
        __r: *mut __list_node_base_ElementOfImplCorpusType_void_ptr,
    ) -> *mut __list_node_base_ElementOfImplCorpusType_void_ptr {
        __r
    }
}

impl pointer_traits_ea2a {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __list_node_base_i32_void_ptr) -> *mut __list_node_base_i32_void_ptr { __r }
}

impl pointer_traits_8a4a {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __list_node_base_d8c2) -> *mut __list_node_base_d8c2 { __r }
}

impl pointer_traits_989d {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __list_node_base_tuple_i8_void_ptr) -> *mut __list_node_base_tuple_i8_void_ptr {
        __r
    }
}

impl pointer_traits_8f03 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __list_node_base_091d) -> *mut __list_node_base_091d { __r }
}

impl pointer_traits_59bb {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __list_node_base_d25b) -> *mut __list_node_base_d25b { __r }
}

impl pointer_traits_0f78 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __list_node_base_3c03) -> *mut __list_node_base_3c03 { __r }
}

impl pointer_traits_2425 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __list_node_base_9588) -> *mut __list_node_base_9588 { __r }
}

impl pointer_traits_e2d5 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __list_node_base_2b2d) -> *mut __list_node_base_2b2d { __r }
}

impl pointer_traits_909d {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __list_node_base_33ac) -> *mut __list_node_base_33ac { __r }
}

impl pointer_traits_6a5b {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __list_node_base_7ef9) -> *mut __list_node_base_7ef9 { __r }
}

impl pointer_traits_b996 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __list_node_base_a542) -> *mut __list_node_base_a542 { __r }
}

impl pointer_traits_790c {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __list_node_base_50e2) -> *mut __list_node_base_50e2 { __r }
}

impl pointer_traits_e8a0 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __list_node_base_3414) -> *mut __list_node_base_3414 { __r }
}

impl pointer_traits_584e {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __list_node_base_usize_void_ptr) -> *mut __list_node_base_usize_void_ptr { __r }
}

impl pointer_traits_5e39 {
    #[inline]
    pub unsafe fn pointer_to(
        __r: *mut __list_node_base_JumpTablePatcher_void_ptr,
    ) -> *mut __list_node_base_JumpTablePatcher_void_ptr {
        __r
    }
}

impl pointer_traits_295c {
    #[inline]
    pub unsafe fn pointer_to(
        __r: *mut __list_node_base_JumpTableRunner_void_ptr,
    ) -> *mut __list_node_base_JumpTableRunner_void_ptr {
        __r
    }
}

impl pointer_traits_89a6 {
    #[inline]
    pub unsafe fn pointer_to(
        __r: *mut __list_node_base_ThreadWithNewIsolate_void_ptr,
    ) -> *mut __list_node_base_ThreadWithNewIsolate_void_ptr {
        __r
    }
}

impl pointer_traits_b85f {
    #[inline]
    pub unsafe fn pointer_to(
        __r: *mut __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_c877b,
    ) -> *mut __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_c877b {
        __r
    }
}

impl pointer_traits_f0a6 {
    #[inline]
    pub unsafe fn pointer_to(
        __r: *mut __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_455e2,
    ) -> *mut __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_455e2 {
        __r
    }
}

impl pointer_traits_c5cd {
    #[inline]
    pub unsafe fn pointer_to(
        __r: *mut __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_87178,
    ) -> *mut __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_87178 {
        __r
    }
}

impl pointer_traits_ba52 {
    #[inline]
    pub unsafe fn pointer_to(
        __r: *mut __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_106fe,
    ) -> *mut __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_106fe {
        __r
    }
}

impl pointer_traits_ccdc {
    #[inline]
    pub unsafe fn pointer_to(
        __r: *mut __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_475dc,
    ) -> *mut __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_475dc {
        __r
    }
}

impl pointer_traits_2e52 {
    #[inline]
    pub unsafe fn pointer_to(
        __r: *mut __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_092f9,
    ) -> *mut __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_092f9 {
        __r
    }
}

impl pointer_traits_c0e9 {
    #[inline]
    pub unsafe fn pointer_to(
        __r: *mut __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_d1715,
    ) -> *mut __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_d1715 {
        __r
    }
}

impl pointer_traits_cf9f {
    #[inline]
    pub unsafe fn pointer_to(
        __r: *mut __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_b77b0,
    ) -> *mut __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_b77b0 {
        __r
    }
}

impl pointer_traits_8c7e {
    #[inline]
    pub unsafe fn pointer_to(
        __r: *mut __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_b3e3c,
    ) -> *mut __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_b3e3c {
        __r
    }
}

impl pointer_traits_61c1 {
    #[inline]
    pub unsafe fn pointer_to(
        __r: *mut __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_b9779,
    ) -> *mut __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_b9779 {
        __r
    }
}

impl pointer_traits_90b7 {
    #[inline]
    pub unsafe fn pointer_to(
        __r: *mut __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_77ca7,
    ) -> *mut __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_77ca7 {
        __r
    }
}

impl pointer_traits_332e {
    #[inline]
    pub unsafe fn pointer_to(
        __r: *mut __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_3f7df,
    ) -> *mut __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_3f7df {
        __r
    }
}

impl pointer_traits_bc26 {
    #[inline]
    pub unsafe fn pointer_to(
        __r: *mut __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_494bd,
    ) -> *mut __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_494bd {
        __r
    }
}

impl pointer_traits_0973 {
    #[inline]
    pub unsafe fn pointer_to(
        __r: *mut __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_d4004,
    ) -> *mut __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_d4004 {
        __r
    }
}

impl pointer_traits_0335 {
    #[inline]
    pub unsafe fn pointer_to(
        __r: *mut __shared_ptr_emplace_tuple_bool_bool_299d,
    ) -> *mut __shared_ptr_emplace_tuple_bool_bool_299d {
        __r
    }
}

impl pointer_traits_0b74 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __shared_ptr_emplace_1b76) -> *mut __shared_ptr_emplace_1b76 { __r }
}

impl pointer_traits_f890 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __shared_ptr_emplace_b5db) -> *mut __shared_ptr_emplace_b5db { __r }
}

impl pointer_traits_8180 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __shared_ptr_emplace_4d27) -> *mut __shared_ptr_emplace_4d27 { __r }
}

impl pointer_traits_85dd {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __shared_ptr_emplace_8bbb) -> *mut __shared_ptr_emplace_8bbb { __r }
}

impl pointer_traits_73e9 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __shared_ptr_emplace_f34a) -> *mut __shared_ptr_emplace_f34a { __r }
}

impl pointer_traits_5e57 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __shared_ptr_emplace_33cf) -> *mut __shared_ptr_emplace_33cf { __r }
}

impl pointer_traits_f53a {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __shared_ptr_emplace_9193) -> *mut __shared_ptr_emplace_9193 { __r }
}

impl pointer_traits_5094 {
    #[inline]
    pub unsafe fn pointer_to(
        __r: *mut __shared_ptr_emplace_OnceAction_fn_61c0,
    ) -> *mut __shared_ptr_emplace_OnceAction_fn_61c0 {
        __r
    }
}

impl pointer_traits_bd35 {
    #[inline]
    pub unsafe fn pointer_to(
        __r: *mut __shared_ptr_emplace_OnceAction_fn_3e31,
    ) -> *mut __shared_ptr_emplace_OnceAction_fn_3e31 {
        __r
    }
}

impl pointer_traits_e256 {
    #[inline]
    pub unsafe fn pointer_to(
        __r: *mut __shared_ptr_emplace_OnceAction_fn_6654,
    ) -> *mut __shared_ptr_emplace_OnceAction_fn_6654 {
        __r
    }
}

impl pointer_traits_514b {
    #[inline]
    pub unsafe fn pointer_to(
        __r: *mut __shared_ptr_emplace_OnceAction_fn_e0c9,
    ) -> *mut __shared_ptr_emplace_OnceAction_fn_e0c9 {
        __r
    }
}

impl pointer_traits_8204 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __shared_ptr_emplace_88de) -> *mut __shared_ptr_emplace_88de { __r }
}

impl pointer_traits_3116 {
    #[inline]
    pub unsafe fn pointer_to(
        __r: *mut __shared_ptr_emplace_OnceAction_fn_1cdc,
    ) -> *mut __shared_ptr_emplace_OnceAction_fn_1cdc {
        __r
    }
}

impl pointer_traits_ef96 {
    #[inline]
    pub unsafe fn pointer_to(
        __r: *mut __shared_ptr_emplace_OnceAction_fn_c866,
    ) -> *mut __shared_ptr_emplace_OnceAction_fn_c866 {
        __r
    }
}

impl pointer_traits_aec8 {
    #[inline]
    pub unsafe fn pointer_to(
        __r: *mut __shared_ptr_emplace_OnceAction_fn_d780,
    ) -> *mut __shared_ptr_emplace_OnceAction_fn_d780 {
        __r
    }
}

impl pointer_traits_14c2 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __shared_ptr_emplace_5a6a) -> *mut __shared_ptr_emplace_5a6a { __r }
}

impl pointer_traits_d1fd {
    #[inline]
    pub unsafe fn pointer_to(
        __r: *mut __shared_ptr_emplace_OnceAction_fn_1e17,
    ) -> *mut __shared_ptr_emplace_OnceAction_fn_1e17 {
        __r
    }
}

impl pointer_traits_20ed {
    #[inline]
    pub unsafe fn pointer_to(
        __r: *mut __shared_ptr_emplace_OnceImpl_usize_97bf,
    ) -> *mut __shared_ptr_emplace_OnceImpl_usize_97bf {
        __r
    }
}

impl pointer_traits_992a {
    #[inline]
    pub unsafe fn pointer_to(
        __r: *mut __shared_ptr_emplace_DeleteNative_c9db,
    ) -> *mut __shared_ptr_emplace_DeleteNative_c9db {
        __r
    }
}

impl pointer_traits_1d07 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __shared_ptr_emplace_e102) -> *mut __shared_ptr_emplace_e102 { __r }
}

impl pointer_traits_5d96 {
    #[inline]
    pub unsafe fn pointer_to(
        __r: *mut __shared_ptr_emplace_MockTaskRunner_f6a6,
    ) -> *mut __shared_ptr_emplace_MockTaskRunner_f6a6 {
        __r
    }
}

impl pointer_traits_1069 {
    #[inline]
    pub unsafe fn pointer_to(
        __r: *mut __shared_ptr_emplace_DeleteCounter_22f4,
    ) -> *mut __shared_ptr_emplace_DeleteCounter_22f4 {
        __r
    }
}

impl pointer_traits_9ede {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __shared_ptr_emplace_2e6a) -> *mut __shared_ptr_emplace_2e6a { __r }
}

impl pointer_traits_297b {
    #[inline]
    pub unsafe fn pointer_to(
        __r: *mut __shared_ptr_emplace_MockTaskRunner_605d,
    ) -> *mut __shared_ptr_emplace_MockTaskRunner_605d {
        __r
    }
}

impl pointer_traits_94c2 {
    #[inline]
    pub unsafe fn pointer_to(
        __r: *mut __shared_ptr_emplace_CompileResolver_b6fb,
    ) -> *mut __shared_ptr_emplace_CompileResolver_b6fb {
        __r
    }
}

impl pointer_traits_1ddb {
    #[inline]
    pub unsafe fn pointer_to(
        __r: *mut __shared_ptr_emplace_MockTaskRunner_68a3,
    ) -> *mut __shared_ptr_emplace_MockTaskRunner_68a3 {
        __r
    }
}

impl pointer_traits_793c {
    #[inline]
    pub unsafe fn pointer_to(
        __r: *mut __shared_ptr_emplace_MockTaskRunner_a44e,
    ) -> *mut __shared_ptr_emplace_MockTaskRunner_a44e {
        __r
    }
}

impl pointer_traits_13ef {
    #[inline]
    pub unsafe fn pointer_to(
        __r: *mut __shared_ptr_emplace_TestResolver_86cc,
    ) -> *mut __shared_ptr_emplace_TestResolver_86cc {
        __r
    }
}

impl pointer_traits_b9dc {
    #[inline]
    pub unsafe fn pointer_to(
        __r: *mut __shared_ptr_emplace_TestResolver_e693,
    ) -> *mut __shared_ptr_emplace_TestResolver_e693 {
        __r
    }
}

impl pointer_traits_649c {
    #[inline]
    pub unsafe fn pointer_to(
        __r: *mut __shared_ptr_emplace_EmptyResolver_1b3a,
    ) -> *mut __shared_ptr_emplace_EmptyResolver_1b3a {
        __r
    }
}

impl pointer_traits_46ba {
    #[inline]
    pub unsafe fn pointer_to(
        __r: *mut __shared_ptr_emplace_MetricsRecorder_be78,
    ) -> *mut __shared_ptr_emplace_MetricsRecorder_be78 {
        __r
    }
}

impl pointer_traits_35ad {
    #[inline]
    pub unsafe fn pointer_to(
        __r: *mut __shared_ptr_emplace_TestResolver_8383,
    ) -> *mut __shared_ptr_emplace_TestResolver_8383 {
        __r
    }
}

impl pointer_traits_b81c {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __shared_ptr_pointer_e410) -> *mut __shared_ptr_pointer_e410 { __r }
}

impl pointer_traits_56a4 {
    #[inline]
    pub unsafe fn pointer_to(
        __r: *mut __shared_ptr_pointer_const_RE_ptr_636d,
    ) -> *mut __shared_ptr_pointer_const_RE_ptr_636d {
        __r
    }
}

impl pointer_traits_ceee {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __shared_ptr_pointer_1d1f) -> *mut __shared_ptr_pointer_1d1f { __r }
}

impl pointer_traits_2383 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __shared_ptr_pointer_i32_ptr_5ba0) -> *mut __shared_ptr_pointer_i32_ptr_5ba0 {
        __r
    }
}

impl pointer_traits_7d63 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __shared_ptr_pointer_15a0) -> *mut __shared_ptr_pointer_15a0 { __r }
}

impl pointer_traits_88b4 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __shared_ptr_pointer_2e81) -> *mut __shared_ptr_pointer_2e81 { __r }
}

impl pointer_traits_b049 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __shared_ptr_pointer_9dd7) -> *mut __shared_ptr_pointer_9dd7 { __r }
}

impl pointer_traits_7d05 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __shared_ptr_pointer_f210) -> *mut __shared_ptr_pointer_f210 { __r }
}

impl pointer_traits_67c4 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __shared_ptr_pointer_aade) -> *mut __shared_ptr_pointer_aade { __r }
}

impl pointer_traits_9725 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __shared_ptr_pointer_f51d) -> *mut __shared_ptr_pointer_f51d { __r }
}

impl pointer_traits_40de {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __shared_ptr_pointer_5f8f) -> *mut __shared_ptr_pointer_5f8f { __r }
}

impl pointer_traits_1488 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __shared_ptr_pointer_6c58) -> *mut __shared_ptr_pointer_6c58 { __r }
}

impl pointer_traits_e61e {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __shared_ptr_pointer_cb1e) -> *mut __shared_ptr_pointer_cb1e { __r }
}

impl pointer_traits_5b67 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __shared_ptr_pointer_62c3) -> *mut __shared_ptr_pointer_62c3 { __r }
}

impl pointer_traits_93ca {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __shared_ptr_pointer_56bf) -> *mut __shared_ptr_pointer_56bf { __r }
}

impl pointer_traits_40c2 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __shared_ptr_pointer_bd4e) -> *mut __shared_ptr_pointer_bd4e { __r }
}

impl pointer_traits_a686 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __shared_ptr_pointer_582a) -> *mut __shared_ptr_pointer_582a { __r }
}

impl pointer_traits_f361 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __shared_ptr_pointer_b5dd) -> *mut __shared_ptr_pointer_b5dd { __r }
}

impl pointer_traits_4cba {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __shared_ptr_pointer_11f5) -> *mut __shared_ptr_pointer_11f5 { __r }
}

impl pointer_traits_1969 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __shared_ptr_pointer_75da) -> *mut __shared_ptr_pointer_75da { __r }
}

impl pointer_traits_b40b {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __shared_ptr_pointer_b0ba) -> *mut __shared_ptr_pointer_b0ba { __r }
}

impl pointer_traits_69e3 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __shared_ptr_pointer_fbee) -> *mut __shared_ptr_pointer_fbee { __r }
}

impl pointer_traits_71e5 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __shared_ptr_pointer_1716) -> *mut __shared_ptr_pointer_1716 { __r }
}

impl pointer_traits_4676 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __shared_ptr_pointer_4200) -> *mut __shared_ptr_pointer_4200 { __r }
}

impl pointer_traits_35d5 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __shared_ptr_pointer_ab88) -> *mut __shared_ptr_pointer_ab88 { __r }
}

impl pointer_traits_deb4 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __shared_ptr_pointer_46fa) -> *mut __shared_ptr_pointer_46fa { __r }
}

impl pointer_traits_a4c1 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __shared_ptr_pointer_f97a) -> *mut __shared_ptr_pointer_f97a { __r }
}

impl pointer_traits_e041 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __shared_ptr_pointer_85f1) -> *mut __shared_ptr_pointer_85f1 { __r }
}

impl pointer_traits_601c {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __shared_ptr_pointer_0733) -> *mut __shared_ptr_pointer_0733 { __r }
}

impl pointer_traits_a372 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __shared_ptr_pointer_1351) -> *mut __shared_ptr_pointer_1351 { __r }
}

impl pointer_traits_34f0 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __shared_ptr_pointer_39f7) -> *mut __shared_ptr_pointer_39f7 { __r }
}

impl pointer_traits_3bbe {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __shared_ptr_pointer_5d3c) -> *mut __shared_ptr_pointer_5d3c { __r }
}

impl pointer_traits_0fb5 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __shared_ptr_pointer_eb79) -> *mut __shared_ptr_pointer_eb79 { __r }
}

impl pointer_traits_aa41 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __shared_ptr_pointer_a014) -> *mut __shared_ptr_pointer_a014 { __r }
}

impl pointer_traits_2bdc {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __shared_ptr_pointer_83f6) -> *mut __shared_ptr_pointer_83f6 { __r }
}

impl pointer_traits_8c94 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __shared_ptr_pointer_b49a) -> *mut __shared_ptr_pointer_b49a { __r }
}

impl pointer_traits_4533 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __shared_ptr_pointer_6bd7) -> *mut __shared_ptr_pointer_6bd7 { __r }
}

impl pointer_traits_8ab2 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __shared_ptr_pointer_0c07) -> *mut __shared_ptr_pointer_0c07 { __r }
}

impl pointer_traits_fb36 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __shared_ptr_pointer_311e) -> *mut __shared_ptr_pointer_311e { __r }
}

impl pointer_traits_48cf {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __shared_ptr_pointer_5973) -> *mut __shared_ptr_pointer_5973 { __r }
}

impl pointer_traits_19a5 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __shared_ptr_pointer_7e9c) -> *mut __shared_ptr_pointer_7e9c { __r }
}

impl pointer_traits_2481 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __shared_ptr_pointer_d9f0) -> *mut __shared_ptr_pointer_d9f0 { __r }
}

impl pointer_traits_217e {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __shared_ptr_pointer_a96f) -> *mut __shared_ptr_pointer_a96f { __r }
}

impl pointer_traits_fbb9 {
    #[inline]
    pub unsafe fn pointer_to(
        __r: *mut __shared_ptr_pointer_TestInfo_ptr_49c9,
    ) -> *mut __shared_ptr_pointer_TestInfo_ptr_49c9 {
        __r
    }
}

impl pointer_traits_b229 {
    #[inline]
    pub unsafe fn pointer_to(
        __r: *mut __shared_ptr_pointer_TestInfo_ptr_92c2,
    ) -> *mut __shared_ptr_pointer_TestInfo_ptr_92c2 {
        __r
    }
}

impl pointer_traits_0dae {
    #[inline]
    pub unsafe fn pointer_to(
        __r: *mut __shared_ptr_pointer_TestInfo_ptr_90b2,
    ) -> *mut __shared_ptr_pointer_TestInfo_ptr_90b2 {
        __r
    }
}

impl pointer_traits_2d31 {
    #[inline]
    pub unsafe fn pointer_to(
        __r: *mut __shared_ptr_pointer_TestInfo_ptr_82e9,
    ) -> *mut __shared_ptr_pointer_TestInfo_ptr_82e9 {
        __r
    }
}

impl pointer_traits_68f8 {
    #[inline]
    pub unsafe fn pointer_to(
        __r: *mut __shared_ptr_pointer_TestInfo_ptr_a2ec,
    ) -> *mut __shared_ptr_pointer_TestInfo_ptr_a2ec {
        __r
    }
}

impl pointer_traits_116b {
    #[inline]
    pub unsafe fn pointer_to(
        __r: *mut __shared_ptr_pointer_TestInfo_ptr_ac00,
    ) -> *mut __shared_ptr_pointer_TestInfo_ptr_ac00 {
        __r
    }
}

impl pointer_traits_0afc {
    #[inline]
    pub unsafe fn pointer_to(
        __r: *mut __shared_ptr_pointer_TestInfo_ptr_ba8d,
    ) -> *mut __shared_ptr_pointer_TestInfo_ptr_ba8d {
        __r
    }
}

impl pointer_traits_6bdc {
    #[inline]
    pub unsafe fn pointer_to(
        __r: *mut __shared_ptr_pointer_TestInfo_ptr_cae9,
    ) -> *mut __shared_ptr_pointer_TestInfo_ptr_cae9 {
        __r
    }
}

impl pointer_traits_c2c6 {
    #[inline]
    pub unsafe fn pointer_to(
        __r: *mut __shared_ptr_pointer_TestInfo_ptr_eab1,
    ) -> *mut __shared_ptr_pointer_TestInfo_ptr_eab1 {
        __r
    }
}

impl pointer_traits_62a1 {
    #[inline]
    pub unsafe fn pointer_to(
        __r: *mut __shared_ptr_pointer_TestInfo_ptr_637c,
    ) -> *mut __shared_ptr_pointer_TestInfo_ptr_637c {
        __r
    }
}

impl pointer_traits_710a {
    #[inline]
    pub unsafe fn pointer_to(
        __r: *mut __shared_ptr_pointer_TestInfo_ptr_9bae,
    ) -> *mut __shared_ptr_pointer_TestInfo_ptr_9bae {
        __r
    }
}

impl pointer_traits_1db6 {
    #[inline]
    pub unsafe fn pointer_to(
        __r: *mut __shared_ptr_pointer_TestInfo_ptr_f89a,
    ) -> *mut __shared_ptr_pointer_TestInfo_ptr_f89a {
        __r
    }
}

impl pointer_traits_4d20 {
    #[inline]
    pub unsafe fn pointer_to(
        __r: *mut __shared_ptr_pointer_TestInfo_ptr_21db,
    ) -> *mut __shared_ptr_pointer_TestInfo_ptr_21db {
        __r
    }
}

impl pointer_traits_0a57 {
    #[inline]
    pub unsafe fn pointer_to(
        __r: *mut __shared_ptr_pointer_TestInfo_ptr_dccc,
    ) -> *mut __shared_ptr_pointer_TestInfo_ptr_dccc {
        __r
    }
}

impl pointer_traits_3716 {
    #[inline]
    pub unsafe fn pointer_to(
        __r: *mut __shared_ptr_pointer_TestInfo_ptr_f0fb,
    ) -> *mut __shared_ptr_pointer_TestInfo_ptr_f0fb {
        __r
    }
}

impl pointer_traits_5c0d {
    #[inline]
    pub unsafe fn pointer_to(
        __r: *mut __shared_ptr_pointer_TestInfo_ptr_a0ef,
    ) -> *mut __shared_ptr_pointer_TestInfo_ptr_a0ef {
        __r
    }
}

impl pointer_traits_b3d7 {
    #[inline]
    pub unsafe fn pointer_to(
        __r: *mut __shared_ptr_pointer_TestInfo_ptr_6daa,
    ) -> *mut __shared_ptr_pointer_TestInfo_ptr_6daa {
        __r
    }
}

impl pointer_traits_f903 {
    #[inline]
    pub unsafe fn pointer_to(
        __r: *mut __shared_ptr_pointer_TestInfo_ptr_bd47,
    ) -> *mut __shared_ptr_pointer_TestInfo_ptr_bd47 {
        __r
    }
}

impl pointer_traits_332b {
    #[inline]
    pub unsafe fn pointer_to(
        __r: *mut __shared_ptr_pointer_TestInfo_ptr_8405,
    ) -> *mut __shared_ptr_pointer_TestInfo_ptr_8405 {
        __r
    }
}

impl pointer_traits_ca9b {
    #[inline]
    pub unsafe fn pointer_to(
        __r: *mut __shared_ptr_pointer_TestInfo_ptr_4a59,
    ) -> *mut __shared_ptr_pointer_TestInfo_ptr_4a59 {
        __r
    }
}

impl pointer_traits_e6aa {
    #[inline]
    pub unsafe fn pointer_to(
        __r: *mut __shared_ptr_pointer_TestInfo_ptr_4cf0,
    ) -> *mut __shared_ptr_pointer_TestInfo_ptr_4cf0 {
        __r
    }
}

impl pointer_traits_02c5 {
    #[inline]
    pub unsafe fn pointer_to(
        __r: *mut __shared_ptr_pointer_TestInfo_ptr_1177,
    ) -> *mut __shared_ptr_pointer_TestInfo_ptr_1177 {
        __r
    }
}

impl pointer_traits_b135 {
    #[inline]
    pub unsafe fn pointer_to(
        __r: *mut __shared_ptr_pointer_TestInfo_ptr_b0f5,
    ) -> *mut __shared_ptr_pointer_TestInfo_ptr_b0f5 {
        __r
    }
}

impl pointer_traits_037f {
    #[inline]
    pub unsafe fn pointer_to(
        __r: *mut __shared_ptr_pointer_TestInfo_ptr_db9a,
    ) -> *mut __shared_ptr_pointer_TestInfo_ptr_db9a {
        __r
    }
}

impl pointer_traits_0959 {
    #[inline]
    pub unsafe fn pointer_to(
        __r: *mut __shared_ptr_pointer_TestInfo_ptr_650d,
    ) -> *mut __shared_ptr_pointer_TestInfo_ptr_650d {
        __r
    }
}

impl pointer_traits_12ad {
    #[inline]
    pub unsafe fn pointer_to(
        __r: *mut __shared_ptr_pointer_TestInfo_ptr_d24f,
    ) -> *mut __shared_ptr_pointer_TestInfo_ptr_d24f {
        __r
    }
}

impl pointer_traits_733f {
    #[inline]
    pub unsafe fn pointer_to(
        __r: *mut __shared_ptr_pointer_TestInfo_ptr_e1ca,
    ) -> *mut __shared_ptr_pointer_TestInfo_ptr_e1ca {
        __r
    }
}

impl pointer_traits_a60a {
    #[inline]
    pub unsafe fn pointer_to(
        __r: *mut __shared_ptr_pointer_TestInfo_ptr_2235,
    ) -> *mut __shared_ptr_pointer_TestInfo_ptr_2235 {
        __r
    }
}

impl pointer_traits_e3e4 {
    #[inline]
    pub unsafe fn pointer_to(
        __r: *mut __shared_ptr_pointer_TestInfo_ptr_6bc2,
    ) -> *mut __shared_ptr_pointer_TestInfo_ptr_6bc2 {
        __r
    }
}

impl pointer_traits_3938 {
    #[inline]
    pub unsafe fn pointer_to(
        __r: *mut __shared_ptr_pointer_TestInfo_ptr_fcda,
    ) -> *mut __shared_ptr_pointer_TestInfo_ptr_fcda {
        __r
    }
}

impl pointer_traits_3f86 {
    #[inline]
    pub unsafe fn pointer_to(
        __r: *mut __shared_ptr_pointer_TestInfo_ptr_7f04,
    ) -> *mut __shared_ptr_pointer_TestInfo_ptr_7f04 {
        __r
    }
}

impl pointer_traits_cee9 {
    #[inline]
    pub unsafe fn pointer_to(
        __r: *mut __shared_ptr_pointer_TestInfo_ptr_3cc0,
    ) -> *mut __shared_ptr_pointer_TestInfo_ptr_3cc0 {
        __r
    }
}

impl pointer_traits_c1f0 {
    #[inline]
    pub unsafe fn pointer_to(
        __r: *mut __shared_ptr_pointer_TestInfo_ptr_c025,
    ) -> *mut __shared_ptr_pointer_TestInfo_ptr_c025 {
        __r
    }
}

impl pointer_traits_8d62 {
    #[inline]
    pub unsafe fn pointer_to(
        __r: *mut __shared_ptr_pointer_State_ptr_8c82,
    ) -> *mut __shared_ptr_pointer_State_ptr_8c82 {
        __r
    }
}

impl pointer_traits_4776 {
    #[inline]
    pub unsafe fn pointer_to(
        __r: *mut __shared_ptr_pointer_State_ptr_c821,
    ) -> *mut __shared_ptr_pointer_State_ptr_c821 {
        __r
    }
}

impl pointer_traits_c585 {
    #[inline]
    pub unsafe fn pointer_to(
        __r: *mut __shared_ptr_pointer_State_ptr_272e,
    ) -> *mut __shared_ptr_pointer_State_ptr_272e {
        __r
    }
}

impl pointer_traits_a477 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __shared_ptr_pointer_f2a8) -> *mut __shared_ptr_pointer_f2a8 { __r }
}

impl pointer_traits_5abc {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __shared_ptr_pointer_5eb3) -> *mut __shared_ptr_pointer_5eb3 { __r }
}

impl pointer_traits_4cad {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __shared_ptr_pointer_ddd8) -> *mut __shared_ptr_pointer_ddd8 { __r }
}

impl pointer_traits_0e28 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __shared_ptr_pointer_848e) -> *mut __shared_ptr_pointer_848e { __r }
}

impl pointer_traits_5f36 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __shared_ptr_pointer_b9f4) -> *mut __shared_ptr_pointer_b9f4 { __r }
}

impl pointer_traits_f119 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __shared_ptr_pointer_621a) -> *mut __shared_ptr_pointer_621a { __r }
}

impl pointer_traits_daf1 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __shared_ptr_pointer_11b2) -> *mut __shared_ptr_pointer_11b2 { __r }
}

impl pointer_traits_fe36 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __shared_ptr_pointer_1927) -> *mut __shared_ptr_pointer_1927 { __r }
}

impl pointer_traits_13d3 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __shared_ptr_pointer_209e) -> *mut __shared_ptr_pointer_209e { __r }
}

impl pointer_traits_2a54 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __shared_ptr_pointer_5204) -> *mut __shared_ptr_pointer_5204 { __r }
}

impl pointer_traits_ad5c {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __shared_ptr_pointer_71f7) -> *mut __shared_ptr_pointer_71f7 { __r }
}

impl pointer_traits_ba64 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __shared_ptr_pointer_e97a) -> *mut __shared_ptr_pointer_e97a { __r }
}

impl pointer_traits_e642 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __shared_ptr_pointer_ef66) -> *mut __shared_ptr_pointer_ef66 { __r }
}

impl pointer_traits_515d {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __shared_ptr_pointer_e423) -> *mut __shared_ptr_pointer_e423 { __r }
}

impl pointer_traits_e509 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __shared_ptr_pointer_52b6) -> *mut __shared_ptr_pointer_52b6 { __r }
}

impl pointer_traits_b98d {
    #[inline]
    pub unsafe fn pointer_to(
        __r: *mut __shared_ptr_pointer_Maybe_u32_ptr_bf42,
    ) -> *mut __shared_ptr_pointer_Maybe_u32_ptr_bf42 {
        __r
    }
}

impl pointer_traits_808a {
    #[inline]
    pub unsafe fn pointer_to(
        __r: *mut __shared_ptr_pointer_Reduction_ptr_d69c,
    ) -> *mut __shared_ptr_pointer_Reduction_ptr_d69c {
        __r
    }
}

impl pointer_traits_edd9 {
    #[inline]
    pub unsafe fn pointer_to(
        __r: *mut __shared_ptr_pointer_WasmModule_ptr_0e93,
    ) -> *mut __shared_ptr_pointer_WasmModule_ptr_0e93 {
        __r
    }
}

impl pointer_traits_1611 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __shared_ptr_pointer_83c7) -> *mut __shared_ptr_pointer_83c7 { __r }
}

impl pointer_traits_e920 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_e37d) -> *mut __tree_node_e37d { __r }
}

impl pointer_traits_c0ca {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_2327) -> *mut __tree_node_2327 { __r }
}

impl pointer_traits_ed45 {
    #[inline]
    pub unsafe fn pointer_to(
        __r: *mut __tree_node_const_NotAssignable_ptr_void_ptr,
    ) -> *mut __tree_node_const_NotAssignable_ptr_void_ptr {
        __r
    }
}

impl pointer_traits_eb97 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_BasePage_ptr_void_ptr) -> *mut __tree_node_BasePage_ptr_void_ptr {
        __r
    }
}

impl pointer_traits___tree_node_f64_void_ptr_ptr {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_f64_void_ptr) -> *mut __tree_node_f64_void_ptr { __r }
}

impl pointer_traits___tree_node_f32_void_ptr_ptr {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_f32_void_ptr) -> *mut __tree_node_f32_void_ptr { __r }
}

impl pointer_traits___tree_node_i64_void_ptr_ptr {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_i64_void_ptr) -> *mut __tree_node_i64_void_ptr { __r }
}

impl pointer_traits___tree_node_isize_void_ptr_ptr {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_isize_void_ptr) -> *mut __tree_node_isize_void_ptr { __r }
}

impl pointer_traits_b2ba {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_RuneRange_void_ptr) -> *mut __tree_node_RuneRange_void_ptr { __r }
}

impl pointer_traits___tree_node_i16_void_ptr_ptr {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_i16_void_ptr) -> *mut __tree_node_i16_void_ptr { __r }
}

impl pointer_traits___tree_node_i8_void_ptr_ptr {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_i8_void_ptr) -> *mut __tree_node_i8_void_ptr { __r }
}

impl pointer_traits_2227 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_fee5) -> *mut __tree_node_fee5 { __r }
}

impl pointer_traits_68db {
    #[inline]
    pub unsafe fn pointer_to(
        __r: *mut __tree_node___value_type_i32_string_void_ptr,
    ) -> *mut __tree_node___value_type_i32_string_void_ptr {
        __r
    }
}

impl pointer_traits_fdd8 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_d46e) -> *mut __tree_node_d46e { __r }
}

impl pointer_traits_60b8 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_24d6) -> *mut __tree_node_24d6 { __r }
}

impl pointer_traits_ed31 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_caf4) -> *mut __tree_node_caf4 { __r }
}

impl pointer_traits_ccca {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_54d3) -> *mut __tree_node_54d3 { __r }
}

impl pointer_traits_0024 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_40e4) -> *mut __tree_node_40e4 { __r }
}

impl pointer_traits_c75c {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_f348) -> *mut __tree_node_f348 { __r }
}

impl pointer_traits_402c {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_e372) -> *mut __tree_node_e372 { __r }
}

impl pointer_traits_4afa {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_7ddf) -> *mut __tree_node_7ddf { __r }
}

impl pointer_traits_4222 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_8d84) -> *mut __tree_node_8d84 { __r }
}

impl pointer_traits_4872 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_977d) -> *mut __tree_node_977d { __r }
}

impl pointer_traits_de4d {
    #[inline]
    pub unsafe fn __Cr_pointer_to___tree_node_c7d7_ref_fc939(__r: *mut __tree_node_c7d7) -> *mut __tree_node_c7d7 {
        __r
    }
}

impl pointer_traits_e655 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_ce73) -> *mut __tree_node_ce73 { __r }
}

impl pointer_traits_2afd {
    #[inline]
    pub unsafe fn pointer_to(
        __r: *mut __tree_node___value_type_usize_bool_void_ptr,
    ) -> *mut __tree_node___value_type_usize_bool_void_ptr {
        __r
    }
}

impl pointer_traits_6c50 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_1750) -> *mut __tree_node_1750 { __r }
}

impl pointer_traits_c9a7 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_b088) -> *mut __tree_node_b088 { __r }
}

impl pointer_traits_dfb4 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_dc66) -> *mut __tree_node_dc66 { __r }
}

impl pointer_traits_4b04 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_1bd3) -> *mut __tree_node_1bd3 { __r }
}

impl pointer_traits_240c {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_0594) -> *mut __tree_node_0594 { __r }
}

impl pointer_traits_50aa {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_5996) -> *mut __tree_node_5996 { __r }
}

impl pointer_traits_168d {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_4573) -> *mut __tree_node_4573 { __r }
}

impl pointer_traits_5573 {
    #[inline]
    pub unsafe fn pointer_to(
        __r: *mut __tree_node___value_type_Key_Key_void_ptr,
    ) -> *mut __tree_node___value_type_Key_Key_void_ptr {
        __r
    }
}

impl pointer_traits_660c {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_3c58) -> *mut __tree_node_3c58 { __r }
}

impl pointer_traits___tree_node_u8_void_ptr_ptr {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_u8_void_ptr) -> *mut __tree_node_u8_void_ptr { __r }
}

impl pointer_traits___tree_node_u64_void_ptr_ptr {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_u64_void_ptr) -> *mut __tree_node_u64_void_ptr { __r }
}

impl pointer_traits___tree_node_u16_void_ptr_ptr {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_u16_void_ptr) -> *mut __tree_node_u16_void_ptr { __r }
}

impl pointer_traits_9a18 {
    #[inline]
    pub unsafe fn pointer_to(
        __r: *mut __tree_node_NormalPage_ptr_void_ptr,
    ) -> *mut __tree_node_NormalPage_ptr_void_ptr {
        __r
    }
}

impl pointer_traits_f582 {
    #[inline]
    pub unsafe fn pointer_to(
        __r: *mut __tree_node_PositionTableEntry_void_ptr,
    ) -> *mut __tree_node_PositionTableEntry_void_ptr {
        __r
    }
}

impl pointer_traits_591f {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_Tagged_Smi_void_ptr) -> *mut __tree_node_Tagged_Smi_void_ptr { __r }
}

impl pointer_traits_87b1 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_Node_ptr_void_ptr) -> *mut __tree_node_Node_ptr_void_ptr { __r }
}

impl pointer_traits_pair_const_i32_string_ptr {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_i32_string) -> *mut pair_const_i32_string { __r }
}

impl pointer_traits_74c6 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_i32_MoveOnlyType_i32) -> *mut pair_const_i32_MoveOnlyType_i32 { __r }
}

impl pointer_traits_e6a3 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_i32_MutablePage_ptr) -> *mut pair_const_i32_MutablePage_ptr { __r }
}

impl pointer_traits_pair_const_i32_Block_ptr_ptr {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_i32_Block_ptr) -> *mut pair_const_i32_Block_ptr { __r }
}

impl pointer_traits_13d8 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_string_9b1d) -> *mut pair_const_string_9b1d { __r }
}

impl pointer_traits_be4b {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_string_unique_ptr_Entry) -> *mut pair_const_string_unique_ptr_Entry {
        __r
    }
}

impl pointer_traits_993d {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_string_5cdf) -> *mut pair_const_string_5cdf { __r }
}

impl pointer_traits_f1da {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_string_ExportSnapshot) -> *mut pair_const_string_ExportSnapshot {
        __r
    }
}

impl pointer_traits_96de {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_string_Global_Module) -> *mut pair_const_string_Global_Module { __r }
}

impl pointer_traits_e316 {
    #[inline]
    pub unsafe fn pointer_to(
        __r: *mut pair_const_string_CapturedOperation,
    ) -> *mut pair_const_string_CapturedOperation {
        __r
    }
}

impl pointer_traits_pair_const_string_CachedKey_ptr {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_string_CachedKey) -> *mut pair_const_string_CachedKey { __r }
}

impl pointer_traits_pair_const_string_JsonValue_ptr {
    #[inline]
    pub unsafe fn __Cr_pointer_to_pair_const_string_JsonValue_ref_69e60(
        __r: *mut pair_const_string_JsonValue,
    ) -> *mut pair_const_string_JsonValue {
        __r
    }
}

impl pointer_traits_2cc1 {
    #[inline]
    pub unsafe fn pointer_to(
        __r: *mut pair_const_string_CanonicalTypeIndex,
    ) -> *mut pair_const_string_CanonicalTypeIndex {
        __r
    }
}

impl pointer_traits_pair_const_u32_BranchHintMap_ptr {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_u32_BranchHintMap) -> *mut pair_const_u32_BranchHintMap { __r }
}

impl pointer_traits_223c {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_u32_CompilationPriority) -> *mut pair_const_u32_CompilationPriority {
        __r
    }
}

impl pointer_traits_pair_const_usize_bool_ptr {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_usize_bool) -> *mut pair_const_usize_bool { __r }
}

impl pointer_traits_pair_const_usize_string_ptr {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_usize_string) -> *mut pair_const_usize_string { __r }
}

impl pointer_traits_8d4f {
    #[inline]
    pub unsafe fn pointer_to(
        __r: *mut pair_const_usize_MoveOnlyType_usize,
    ) -> *mut pair_const_usize_MoveOnlyType_usize {
        __r
    }
}

impl pointer_traits_de55 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_UseCounterFeature_i32) -> *mut pair_const_UseCounterFeature_i32 {
        __r
    }
}

impl pointer_traits_4f1c {
    #[inline]
    pub unsafe fn pointer_to(
        __r: *mut pair_const_MachineRepresentation_i32,
    ) -> *mut pair_const_MachineRepresentation_i32 {
        __r
    }
}

impl pointer_traits_96b0 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_362a) -> *mut pair_362a { __r }
}

impl pointer_traits_f17e {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_0841) -> *mut pair_0841 { __r }
}

impl pointer_traits_pair_const_Type_i32_ptr {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_Type_i32) -> *mut pair_const_Type_i32 { __r }
}

impl pointer_traits_d092 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_ad1f) -> *mut pair_ad1f { __r }
}

impl pointer_traits_pair_const_Key_Key_ptr {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_Key_Key) -> *mut pair_const_Key_Key { __r }
}

impl pointer_traits_e57b {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_ShuffleKey_6bb4) -> *mut pair_const_ShuffleKey_6bb4 { __r }
}

impl pointer_traits_3b44 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_unique_ptr_Task_TimeTicks) -> *mut pair_unique_ptr_Task_TimeTicks { __r }
}

#[inline]
pub unsafe fn __to_address_57aa(__p: __wrap_iter_b997) -> *const BasicMember_GCed_50b4 { __p.op_arrow() }

#[inline]
pub unsafe fn __to_address_ee56(__p: __wrap_iter_const_CopyableAny_ptr) -> *const CopyableAny { __p.op_arrow() }

#[inline]
pub unsafe fn __to_address_d124(__p: __wrap_iter_const_DictionaryEntry_string_ptr) -> *const DictionaryEntry_string {
    __p.op_arrow()
}

#[inline]
pub unsafe fn __to_address_2873(__p: __wrap_iter_761e) -> *const DictionaryEntry_vector_i32 { __p.op_arrow() }

#[inline]
pub unsafe fn __to_address_2396(__p: __wrap_iter_37a1) -> *const DictionaryEntry_vector_u8 { __p.op_arrow() }

#[inline]
pub unsafe fn __to_address_7a5d(__p: __wrap_iter_85cb) -> *const DictionaryEntry_vector_u16 { __p.op_arrow() }

#[inline]
pub unsafe fn __to_address___wrap_iter_const_i16_ptr_0(__p: __wrap_iter_const_i16_ptr) -> *const i16 { __p.op_arrow() }

#[inline]
pub unsafe fn __to_address___wrap_iter_const_path_ptr_0(__p: __wrap_iter_const_path_ptr) -> *const path {
    __p.op_arrow()
}

#[inline]
pub unsafe fn __to_address_26e2(__p: __wrap_iter_const_pair_i32_i32_ptr) -> *const pair_i32_i32 { __p.op_arrow() }

#[inline]
pub unsafe fn __to_address_64a7(__p: __wrap_iter_const_DefaultExportKind_ptr) -> *const DefaultExportKind {
    __p.op_arrow()
}

#[inline]
pub unsafe fn __to_address_c4f5(__p: __wrap_iter_const_DriverActionKind_ptr) -> *const DriverActionKind {
    __p.op_arrow()
}

#[inline]
pub unsafe fn __to_address___wrap_iter_const_EdgeKind_ptr_0(__p: __wrap_iter_const_EdgeKind_ptr) -> *const EdgeKind {
    __p.op_arrow()
}

#[inline]
pub unsafe fn __to_address___wrap_iter_const_OpKind_ptr_0(__p: __wrap_iter_const_OpKind_ptr) -> *const OpKind {
    __p.op_arrow()
}

#[inline]
pub unsafe fn __to_address_ae6f(__p: __wrap_iter_const_SyntheticModuleKind_ptr) -> *const SyntheticModuleKind {
    __p.op_arrow()
}

#[inline]
pub unsafe fn __to_address_0f03(__p: __wrap_iter_const_ThenSettleKind_ptr) -> *const ThenSettleKind { __p.op_arrow() }

#[inline]
pub unsafe fn __to_address_7c77(__p: __wrap_iter_const_WrapperKind_ptr) -> *const WrapperKind { __p.op_arrow() }

#[inline]
pub unsafe fn __to_address_1df5(__p: __wrap_iter_const_SharedFlag_ptr) -> *const SharedFlag { __p.op_arrow() }

#[inline]
pub unsafe fn __to_address_eceb(__p: __wrap_iter_const_TestClass1_ptr) -> *const TestClass1 { __p.op_arrow() }

#[inline]
pub unsafe fn __to_address_f089(__p: __wrap_iter_const_ScopeType_ptr) -> *const ScopeIterator_ScopeType {
    __p.op_arrow()
}

#[inline]
pub unsafe fn __to_address_cbbf(__p: __wrap_iter_const_SnapshotScopeId_ptr) -> *const SnapshotScopeId { __p.op_arrow() }

#[inline]
pub unsafe fn __to_address_ed3f(__p: __wrap_iter_const_FlagAndName_ptr) -> *const FlagAndName { __p.op_arrow() }

#[inline]
pub unsafe fn __to_address_a1a1(__p: __wrap_iter_const_MachineType_ptr) -> *const MachineType { __p.op_arrow() }

#[inline]
pub unsafe fn __to_address_c55d(__p: __wrap_iter_36f7) -> *const MicrotaskQueueTestConfig { __p.op_arrow() }

#[inline]
pub unsafe fn __to_address_4b38(__p: __wrap_iter_const_NumberFormatSpan_ptr) -> *const NumberFormatSpan {
    __p.op_arrow()
}

#[inline]
pub unsafe fn __to_address_0285(__p: __wrap_iter_const_FunctionId_ptr) -> *const Runtime_FunctionId { __p.op_arrow() }

#[inline]
pub unsafe fn __to_address_3496(__p: __wrap_iter_const_Tagged_Object_ptr) -> *const Tagged_Object { __p.op_arrow() }

#[inline]
pub unsafe fn __to_address_42ef(__p: __wrap_iter_const_AllocatedOperand_ptr) -> *const AllocatedOperand {
    __p.op_arrow()
}

#[inline]
pub unsafe fn __to_address_f619(__p: __wrap_iter_const_WriteBarrierKind_ptr) -> *const WriteBarrierKind {
    __p.op_arrow()
}

#[inline]
pub unsafe fn __to_address_0bd9(__p: __wrap_iter_const_DebugSideTableEntry_ptr) -> *const DebugSideTableEntry {
    __p.op_arrow()
}

#[inline]
pub unsafe fn __to_address_1794(__p: __wrap_iter_const_AddressType_ptr) -> *const AddressType { __p.op_arrow() }

#[inline]
pub unsafe fn __to_address_7927(__p: __wrap_iter_const_CompileType_ptr) -> *const CompileType { __p.op_arrow() }

#[inline]
pub unsafe fn __to_address___wrap_iter_const_Entry_ptr_0(
    __p: __wrap_iter_const_Entry_ptr,
) -> *const DebugSideTable_Entry {
    __p.op_arrow()
}

#[inline]
pub unsafe fn __to_address___wrap_iter_const_Value_ptr_0(
    __p: __Cr___wrap_iter_const_Value_ptr_6149b,
) -> *const DebugSideTable_Entry_Value {
    __p.op_arrow()
}

#[inline]
pub unsafe fn __to_address_0e3b(__p: __wrap_iter_const_GenericKind_ptr) -> *const GenericKind { __p.op_arrow() }

#[inline]
pub unsafe fn __to_address_1fd2(__p: __wrap_iter_const_Nullability_ptr) -> *const Nullability { __p.op_arrow() }

#[inline]
pub unsafe fn __to_address_cf5e(__p: __wrap_iter_const_TrapHandlerStyle_ptr) -> *const TrapHandlerStyle {
    __p.op_arrow()
}

#[inline]
pub unsafe fn __to_address_435e(__p: __wrap_iter_const_ValueType_ptr) -> *const ValueType { __p.op_arrow() }

#[inline]
pub unsafe fn __to_address_5e70(__p: __wrap_iter_const_WasmOpcode_ptr) -> *const WasmOpcode { __p.op_arrow() }

#[inline]
pub unsafe fn __to_address_5c84(__p: __wrap_iter_const_FieldType_ptr) -> *const FieldType { __p.op_arrow() }

#[inline]
pub unsafe fn __to_address___wrap_iter_const_ValType_ptr_0(__p: __wrap_iter_const_ValType_ptr) -> *const ValType {
    __p.op_arrow()
}

#[inline]
pub unsafe fn __to_address_fa57(__p: __wrap_iter_const_HeapBase_ptr_ptr) -> *const *mut HeapBase { __p.op_arrow() }

#[inline]
pub unsafe fn __to_address___wrap_iter_Edge_ptr_0(__p: __wrap_iter_Edge_ptr) -> *mut RegexpDFA_Edge { __p.op_arrow() }

#[inline]
pub unsafe fn __to_address_9272(__p: __wrap_iter_StateTransition_ptr) -> *mut RegexpDFA_State_StateTransition {
    __p.op_arrow()
}

#[inline]
pub unsafe fn __to_address___wrap_iter_raw_view_ptr_0(
    __p: __wrap_iter_raw_view_ptr,
) -> *mut Splitter_ByChar_AllowEmpty_string_view_ConvertToContainer_vector_string_view_string_view_call_raw_view {
    __p.op_arrow()
}

#[inline]
pub unsafe fn __to_address_3d4d(__p: __wrap_iter_pair_string_Regexp_ptr_ptr) -> *mut pair_string_Regexp_ptr {
    __p.op_arrow()
}

#[inline]
pub unsafe fn __to_address___wrap_iter_pair_usize_i32_ptr_0(
    __p: __wrap_iter_pair_usize_i32_ptr,
) -> *mut pair_usize_i32 {
    __p.op_arrow()
}

#[inline]
pub unsafe fn __to_address_eff0(__p: __wrap_iter_cf9f) -> *mut pair_LocationOperand_LocationOperand { __p.op_arrow() }

#[inline]
pub unsafe fn __to_address___wrap_iter_u16_ptr_0(__p: __Cr___wrap_iter_u16_ptr_d44c5) -> *mut u16 { __p.op_arrow() }

#[inline]
pub unsafe fn __to_address___wrap_iter_NonTrivial_i32_ptr_0(
    __p: __wrap_iter_NonTrivial_i32_ptr,
) -> *mut NonTrivial_i32 {
    __p.op_arrow()
}

#[inline]
pub unsafe fn __to_address_1981(__p: __wrap_iter_SnapshotScopeId_ptr) -> *mut SnapshotScopeId { __p.op_arrow() }

#[inline]
pub unsafe fn __to_address_a018(__p: __wrap_iter_Handle_FixedArray_ptr) -> *mut Handle_FixedArray { __p.op_arrow() }

#[inline]
pub unsafe fn __to_address___wrap_iter_Tagged_Object_ptr_0(__p: __wrap_iter_Tagged_Object_ptr) -> *mut Tagged_Object {
    __p.op_arrow()
}

#[inline]
pub unsafe fn __to_address___wrap_iter_GenericKind_ptr_0(__p: __wrap_iter_GenericKind_ptr) -> *mut GenericKind {
    __p.op_arrow()
}

#[inline]
pub unsafe fn __to_address___wrap_iter_WasmOpcode_ptr_0(__p: __wrap_iter_WasmOpcode_ptr) -> *mut WasmOpcode {
    __p.op_arrow()
}

#[inline]
pub unsafe fn __to_address___wrap_iter_WasmValue_ptr_0(__p: __wrap_iter_WasmValue_ptr) -> *mut WasmValue {
    __p.op_arrow()
}

#[inline]
pub unsafe fn __to_address___wrap_iter_void_ptr_ptr_0(__p: __wrap_iter_void_ptr_ptr) -> *mut *mut rt::c_void {
    __p.op_arrow()
}

#[inline]
pub unsafe fn to_address___wrap_iter_i32_ptr(__p: __wrap_iter_i32_ptr) -> *mut i32 {
    __to_address___wrap_iter_i32_ptr_0(__p)
}

// This function ensures safe conversions between fancy pointers at compile-time, where we avoid casts from/to
// `__void_pointer` by obtaining the underlying raw pointer from the fancy pointer using `std::to_address`,
// then dereferencing it to retrieve the pointed-to object, and finally constructing the target fancy pointer
// to that object using the `std::pointer_traits<>::pointer_to` function.
#[inline]
pub unsafe fn __static_fancy_pointer_cast_7239(
    __p: *mut __tree_node_e37d,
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
pub unsafe fn __static_fancy_pointer_cast_c5dd(
    __p: *mut __tree_node_2327,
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
pub unsafe fn __static_fancy_pointer_cast_0154(
    __p: *mut __tree_node_const_NotAssignable_ptr_void_ptr,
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
pub unsafe fn __static_fancy_pointer_cast_c6fd(
    __p: *mut __tree_node_BasePage_ptr_void_ptr,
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
pub unsafe fn __static_fancy_pointer_cast_d28b(
    __p: *mut __tree_node_f64_void_ptr,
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
pub unsafe fn __static_fancy_pointer_cast_87d9(
    __p: *mut __tree_node_f32_void_ptr,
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
pub unsafe fn __static_fancy_pointer_cast_5101(
    __p: *mut __tree_node_i64_void_ptr,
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
pub unsafe fn __static_fancy_pointer_cast_3aad(
    __p: *mut __tree_node_isize_void_ptr,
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
pub unsafe fn __static_fancy_pointer_cast_8162(
    __p: *mut __tree_node_RuneRange_void_ptr,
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
pub unsafe fn __static_fancy_pointer_cast_cc31(
    __p: *mut __tree_node_i16_void_ptr,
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
pub unsafe fn __static_fancy_pointer_cast_c72a(
    __p: *mut __tree_node_i8_void_ptr,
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
pub unsafe fn __static_fancy_pointer_cast_a71e(
    __p: *mut __tree_node___value_type_i32_string_void_ptr,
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
pub unsafe fn __static_fancy_pointer_cast_d87a(
    __p: *mut __tree_node_d46e,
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
pub unsafe fn __static_fancy_pointer_cast_3e70(
    __p: *mut __tree_node_24d6,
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
pub unsafe fn __static_fancy_pointer_cast_45f4(
    __p: *mut __tree_node_caf4,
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
pub unsafe fn __static_fancy_pointer_cast_8cba(
    __p: *mut __tree_node_54d3,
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
pub unsafe fn __static_fancy_pointer_cast_ad2d(
    __p: *mut __tree_node_40e4,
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
pub unsafe fn __static_fancy_pointer_cast_c78f(
    __p: *mut __tree_node_f348,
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
pub unsafe fn __static_fancy_pointer_cast_4792(
    __p: *mut __tree_node_e372,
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
pub unsafe fn __static_fancy_pointer_cast_9eb7(
    __p: *mut __tree_node_7ddf,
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
pub unsafe fn __static_fancy_pointer_cast_64d8(
    __p: *mut __tree_node_8d84,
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
pub unsafe fn __static_fancy_pointer_cast_b516(
    __p: *mut __tree_node_977d,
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
pub unsafe fn __static_fancy_pointer_cast_5c1a(
    __p: *mut __tree_node_c7d7,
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
pub unsafe fn __static_fancy_pointer_cast_2f0b(
    __p: *mut __tree_node_ce73,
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
pub unsafe fn __static_fancy_pointer_cast_b85f(
    __p: *mut __tree_node___value_type_usize_bool_void_ptr,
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
pub unsafe fn __static_fancy_pointer_cast_8b2d(
    __p: *mut __tree_node_1750,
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
pub unsafe fn __static_fancy_pointer_cast_a569(
    __p: *mut __tree_node_b088,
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
pub unsafe fn __static_fancy_pointer_cast_d407(
    __p: *mut __tree_node_dc66,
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
pub unsafe fn __static_fancy_pointer_cast_592d(
    __p: *mut __tree_node_1bd3,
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
pub unsafe fn __static_fancy_pointer_cast_a8b4(
    __p: *mut __tree_node_0594,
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
pub unsafe fn __static_fancy_pointer_cast_d797(
    __p: *mut __tree_node_5996,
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
pub unsafe fn __static_fancy_pointer_cast_060b(
    __p: *mut __tree_node_4573,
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
pub unsafe fn __static_fancy_pointer_cast_532d(
    __p: *mut __tree_node___value_type_Key_Key_void_ptr,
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
pub unsafe fn __static_fancy_pointer_cast_f7fc(
    __p: *mut __tree_node_3c58,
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
pub unsafe fn __static_fancy_pointer_cast_1b63(
    __p: *mut __tree_node_u8_void_ptr,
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
pub unsafe fn __static_fancy_pointer_cast_b288(
    __p: *mut __tree_node_u64_void_ptr,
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
pub unsafe fn __static_fancy_pointer_cast_9205(
    __p: *mut __tree_node_u16_void_ptr,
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
pub unsafe fn __static_fancy_pointer_cast_1869(
    __p: *mut __tree_node_NormalPage_ptr_void_ptr,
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
pub unsafe fn __static_fancy_pointer_cast_a177(
    __p: *mut __tree_node_PositionTableEntry_void_ptr,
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
pub unsafe fn __static_fancy_pointer_cast_4698(
    __p: *mut __tree_node_Tagged_Smi_void_ptr,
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
pub unsafe fn __static_fancy_pointer_cast_ce96(
    __p: *mut __tree_node_Node_ptr_void_ptr,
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
pub unsafe fn __static_fancy_pointer_cast_d8c7(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_e37d {
    if !__p.is_null() {
        pointer_traits_e920::pointer_to(__p as *mut __tree_node_e37d)
    } else {
        std::ptr::null_mut::<__tree_node_e37d>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_b5ab(__p: *mut __tree_node_base_void_ptr) -> *mut __tree_node_e37d {
    if !__p.is_null() {
        pointer_traits_e920::pointer_to(__p as *mut __tree_node_e37d)
    } else {
        std::ptr::null_mut::<__tree_node_e37d>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_e4f6(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_2327 {
    if !__p.is_null() {
        pointer_traits_c0ca::pointer_to(__p as *mut __tree_node_2327)
    } else {
        std::ptr::null_mut::<__tree_node_2327>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_8e5e(__p: *mut __tree_node_base_void_ptr) -> *mut __tree_node_2327 {
    if !__p.is_null() {
        pointer_traits_c0ca::pointer_to(__p as *mut __tree_node_2327)
    } else {
        std::ptr::null_mut::<__tree_node_2327>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_5d2d(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_const_NotAssignable_ptr_void_ptr {
    if !__p.is_null() {
        pointer_traits_ed45::pointer_to(__p as *mut __tree_node_const_NotAssignable_ptr_void_ptr)
    } else {
        std::ptr::null_mut::<__tree_node_const_NotAssignable_ptr_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_88f8(
    __p: *mut __tree_node_base_void_ptr,
) -> *mut __tree_node_const_NotAssignable_ptr_void_ptr {
    if !__p.is_null() {
        pointer_traits_ed45::pointer_to(__p as *mut __tree_node_const_NotAssignable_ptr_void_ptr)
    } else {
        std::ptr::null_mut::<__tree_node_const_NotAssignable_ptr_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_f973(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_BasePage_ptr_void_ptr {
    if !__p.is_null() {
        pointer_traits_eb97::pointer_to(__p as *mut __tree_node_BasePage_ptr_void_ptr)
    } else {
        std::ptr::null_mut::<__tree_node_BasePage_ptr_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_ee0a(
    __p: *mut __tree_node_base_void_ptr,
) -> *mut __tree_node_BasePage_ptr_void_ptr {
    if !__p.is_null() {
        pointer_traits_eb97::pointer_to(__p as *mut __tree_node_BasePage_ptr_void_ptr)
    } else {
        std::ptr::null_mut::<__tree_node_BasePage_ptr_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_d166(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_f64_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_f64_void_ptr_ptr::pointer_to(__p as *mut __tree_node_f64_void_ptr)
    } else {
        std::ptr::null_mut::<__tree_node_f64_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_8d9f(__p: *mut __tree_node_base_void_ptr) -> *mut __tree_node_f64_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_f64_void_ptr_ptr::pointer_to(__p as *mut __tree_node_f64_void_ptr)
    } else {
        std::ptr::null_mut::<__tree_node_f64_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_f9f8(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_f32_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_f32_void_ptr_ptr::pointer_to(__p as *mut __tree_node_f32_void_ptr)
    } else {
        std::ptr::null_mut::<__tree_node_f32_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_44fe(__p: *mut __tree_node_base_void_ptr) -> *mut __tree_node_f32_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_f32_void_ptr_ptr::pointer_to(__p as *mut __tree_node_f32_void_ptr)
    } else {
        std::ptr::null_mut::<__tree_node_f32_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_7cdd(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_i64_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_i64_void_ptr_ptr::pointer_to(__p as *mut __tree_node_i64_void_ptr)
    } else {
        std::ptr::null_mut::<__tree_node_i64_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_510d(__p: *mut __tree_node_base_void_ptr) -> *mut __tree_node_i64_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_i64_void_ptr_ptr::pointer_to(__p as *mut __tree_node_i64_void_ptr)
    } else {
        std::ptr::null_mut::<__tree_node_i64_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_8088(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_isize_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_isize_void_ptr_ptr::pointer_to(__p as *mut __tree_node_isize_void_ptr)
    } else {
        std::ptr::null_mut::<__tree_node_isize_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_9403(__p: *mut __tree_node_base_void_ptr) -> *mut __tree_node_isize_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_isize_void_ptr_ptr::pointer_to(__p as *mut __tree_node_isize_void_ptr)
    } else {
        std::ptr::null_mut::<__tree_node_isize_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_a3eb(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_RuneRange_void_ptr {
    if !__p.is_null() {
        pointer_traits_b2ba::pointer_to(__p as *mut __tree_node_RuneRange_void_ptr)
    } else {
        std::ptr::null_mut::<__tree_node_RuneRange_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_1cdb(
    __p: *mut __tree_node_base_void_ptr,
) -> *mut __tree_node_RuneRange_void_ptr {
    if !__p.is_null() {
        pointer_traits_b2ba::pointer_to(__p as *mut __tree_node_RuneRange_void_ptr)
    } else {
        std::ptr::null_mut::<__tree_node_RuneRange_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_aa16(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_i16_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_i16_void_ptr_ptr::pointer_to(__p as *mut __tree_node_i16_void_ptr)
    } else {
        std::ptr::null_mut::<__tree_node_i16_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_33b7(__p: *mut __tree_node_base_void_ptr) -> *mut __tree_node_i16_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_i16_void_ptr_ptr::pointer_to(__p as *mut __tree_node_i16_void_ptr)
    } else {
        std::ptr::null_mut::<__tree_node_i16_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_8508(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_i8_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_i8_void_ptr_ptr::pointer_to(__p as *mut __tree_node_i8_void_ptr)
    } else {
        std::ptr::null_mut::<__tree_node_i8_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_6b4c(__p: *mut __tree_node_base_void_ptr) -> *mut __tree_node_i8_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_i8_void_ptr_ptr::pointer_to(__p as *mut __tree_node_i8_void_ptr)
    } else {
        std::ptr::null_mut::<__tree_node_i8_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_d6f7(__p: *mut __tree_node_base_void_ptr) -> *mut __tree_node_fee5 {
    if !__p.is_null() {
        pointer_traits_2227::pointer_to(__p as *mut __tree_node_fee5)
    } else {
        std::ptr::null_mut::<__tree_node_fee5>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_7b99(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node___value_type_i32_string_void_ptr {
    if !__p.is_null() {
        pointer_traits_68db::pointer_to(__p as *mut __tree_node___value_type_i32_string_void_ptr)
    } else {
        std::ptr::null_mut::<__tree_node___value_type_i32_string_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_1a3b(
    __p: *mut __tree_node_base_void_ptr,
) -> *mut __tree_node___value_type_i32_string_void_ptr {
    if !__p.is_null() {
        pointer_traits_68db::pointer_to(__p as *mut __tree_node___value_type_i32_string_void_ptr)
    } else {
        std::ptr::null_mut::<__tree_node___value_type_i32_string_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_5508(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_d46e {
    if !__p.is_null() {
        pointer_traits_fdd8::pointer_to(__p as *mut __tree_node_d46e)
    } else {
        std::ptr::null_mut::<__tree_node_d46e>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_8224(__p: *mut __tree_node_base_void_ptr) -> *mut __tree_node_d46e {
    if !__p.is_null() {
        pointer_traits_fdd8::pointer_to(__p as *mut __tree_node_d46e)
    } else {
        std::ptr::null_mut::<__tree_node_d46e>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_c4df(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_24d6 {
    if !__p.is_null() {
        pointer_traits_60b8::pointer_to(__p as *mut __tree_node_24d6)
    } else {
        std::ptr::null_mut::<__tree_node_24d6>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_2363(__p: *mut __tree_node_base_void_ptr) -> *mut __tree_node_24d6 {
    if !__p.is_null() {
        pointer_traits_60b8::pointer_to(__p as *mut __tree_node_24d6)
    } else {
        std::ptr::null_mut::<__tree_node_24d6>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_564c(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_caf4 {
    if !__p.is_null() {
        pointer_traits_ed31::pointer_to(__p as *mut __tree_node_caf4)
    } else {
        std::ptr::null_mut::<__tree_node_caf4>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_18a9(__p: *mut __tree_node_base_void_ptr) -> *mut __tree_node_caf4 {
    if !__p.is_null() {
        pointer_traits_ed31::pointer_to(__p as *mut __tree_node_caf4)
    } else {
        std::ptr::null_mut::<__tree_node_caf4>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_7557(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_54d3 {
    if !__p.is_null() {
        pointer_traits_ccca::pointer_to(__p as *mut __tree_node_54d3)
    } else {
        std::ptr::null_mut::<__tree_node_54d3>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_bed0(__p: *mut __tree_node_base_void_ptr) -> *mut __tree_node_54d3 {
    if !__p.is_null() {
        pointer_traits_ccca::pointer_to(__p as *mut __tree_node_54d3)
    } else {
        std::ptr::null_mut::<__tree_node_54d3>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_8fe1(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_40e4 {
    if !__p.is_null() {
        pointer_traits_0024::pointer_to(__p as *mut __tree_node_40e4)
    } else {
        std::ptr::null_mut::<__tree_node_40e4>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_48d2(__p: *mut __tree_node_base_void_ptr) -> *mut __tree_node_40e4 {
    if !__p.is_null() {
        pointer_traits_0024::pointer_to(__p as *mut __tree_node_40e4)
    } else {
        std::ptr::null_mut::<__tree_node_40e4>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_4a6c(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_f348 {
    if !__p.is_null() {
        pointer_traits_c75c::pointer_to(__p as *mut __tree_node_f348)
    } else {
        std::ptr::null_mut::<__tree_node_f348>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_62c3(__p: *mut __tree_node_base_void_ptr) -> *mut __tree_node_f348 {
    if !__p.is_null() {
        pointer_traits_c75c::pointer_to(__p as *mut __tree_node_f348)
    } else {
        std::ptr::null_mut::<__tree_node_f348>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_f6ba(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_e372 {
    if !__p.is_null() {
        pointer_traits_402c::pointer_to(__p as *mut __tree_node_e372)
    } else {
        std::ptr::null_mut::<__tree_node_e372>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_4c2b(__p: *mut __tree_node_base_void_ptr) -> *mut __tree_node_e372 {
    if !__p.is_null() {
        pointer_traits_402c::pointer_to(__p as *mut __tree_node_e372)
    } else {
        std::ptr::null_mut::<__tree_node_e372>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_6b28(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_7ddf {
    if !__p.is_null() {
        pointer_traits_4afa::pointer_to(__p as *mut __tree_node_7ddf)
    } else {
        std::ptr::null_mut::<__tree_node_7ddf>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_f65b(__p: *mut __tree_node_base_void_ptr) -> *mut __tree_node_7ddf {
    if !__p.is_null() {
        pointer_traits_4afa::pointer_to(__p as *mut __tree_node_7ddf)
    } else {
        std::ptr::null_mut::<__tree_node_7ddf>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_50f8(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_8d84 {
    if !__p.is_null() {
        pointer_traits_4222::pointer_to(__p as *mut __tree_node_8d84)
    } else {
        std::ptr::null_mut::<__tree_node_8d84>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_39e2(__p: *mut __tree_node_base_void_ptr) -> *mut __tree_node_8d84 {
    if !__p.is_null() {
        pointer_traits_4222::pointer_to(__p as *mut __tree_node_8d84)
    } else {
        std::ptr::null_mut::<__tree_node_8d84>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_222d(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_977d {
    if !__p.is_null() {
        pointer_traits_4872::pointer_to(__p as *mut __tree_node_977d)
    } else {
        std::ptr::null_mut::<__tree_node_977d>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_c427(__p: *mut __tree_node_base_void_ptr) -> *mut __tree_node_977d {
    if !__p.is_null() {
        pointer_traits_4872::pointer_to(__p as *mut __tree_node_977d)
    } else {
        std::ptr::null_mut::<__tree_node_977d>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_f7f3(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_c7d7 {
    if !__p.is_null() {
        pointer_traits_de4d::__Cr_pointer_to___tree_node_c7d7_ref_fc939(__p as *mut __tree_node_c7d7)
    } else {
        std::ptr::null_mut::<__tree_node_c7d7>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_7543(__p: *mut __tree_node_base_void_ptr) -> *mut __tree_node_c7d7 {
    if !__p.is_null() {
        pointer_traits_de4d::__Cr_pointer_to___tree_node_c7d7_ref_fc939(__p as *mut __tree_node_c7d7)
    } else {
        std::ptr::null_mut::<__tree_node_c7d7>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_51f3(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_ce73 {
    if !__p.is_null() {
        pointer_traits_e655::pointer_to(__p as *mut __tree_node_ce73)
    } else {
        std::ptr::null_mut::<__tree_node_ce73>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_8b71(__p: *mut __tree_node_base_void_ptr) -> *mut __tree_node_ce73 {
    if !__p.is_null() {
        pointer_traits_e655::pointer_to(__p as *mut __tree_node_ce73)
    } else {
        std::ptr::null_mut::<__tree_node_ce73>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_dc59(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node___value_type_u32_i32_void_ptr {
    if !__p.is_null() {
        pointer_traits_fa3e::pointer_to(__p as *mut __tree_node___value_type_u32_i32_void_ptr)
    } else {
        std::ptr::null_mut::<__tree_node___value_type_u32_i32_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_f336(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node___value_type_usize_bool_void_ptr {
    if !__p.is_null() {
        pointer_traits_2afd::pointer_to(__p as *mut __tree_node___value_type_usize_bool_void_ptr)
    } else {
        std::ptr::null_mut::<__tree_node___value_type_usize_bool_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_3483(
    __p: *mut __tree_node_base_void_ptr,
) -> *mut __tree_node___value_type_usize_bool_void_ptr {
    if !__p.is_null() {
        pointer_traits_2afd::pointer_to(__p as *mut __tree_node___value_type_usize_bool_void_ptr)
    } else {
        std::ptr::null_mut::<__tree_node___value_type_usize_bool_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_7d4c(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_1750 {
    if !__p.is_null() {
        pointer_traits_6c50::pointer_to(__p as *mut __tree_node_1750)
    } else {
        std::ptr::null_mut::<__tree_node_1750>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_cd30(__p: *mut __tree_node_base_void_ptr) -> *mut __tree_node_1750 {
    if !__p.is_null() {
        pointer_traits_6c50::pointer_to(__p as *mut __tree_node_1750)
    } else {
        std::ptr::null_mut::<__tree_node_1750>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_606d(__p: *mut __tree_node_b088) -> *mut __tree_node_b088 {
    if !__p.is_null() { pointer_traits_c9a7::pointer_to(__p) } else { std::ptr::null_mut::<__tree_node_b088>() }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_bc0f(__p: *mut __tree_node_base_void_ptr) -> *mut __tree_node_b088 {
    if !__p.is_null() {
        pointer_traits_c9a7::pointer_to(__p as *mut __tree_node_b088)
    } else {
        std::ptr::null_mut::<__tree_node_b088>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_8893(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_dc66 {
    if !__p.is_null() {
        pointer_traits_dfb4::pointer_to(__p as *mut __tree_node_dc66)
    } else {
        std::ptr::null_mut::<__tree_node_dc66>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_1189(__p: *mut __tree_node_base_void_ptr) -> *mut __tree_node_dc66 {
    if !__p.is_null() {
        pointer_traits_dfb4::pointer_to(__p as *mut __tree_node_dc66)
    } else {
        std::ptr::null_mut::<__tree_node_dc66>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_f400(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_1bd3 {
    if !__p.is_null() {
        pointer_traits_4b04::pointer_to(__p as *mut __tree_node_1bd3)
    } else {
        std::ptr::null_mut::<__tree_node_1bd3>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_0674(__p: *mut __tree_node_base_void_ptr) -> *mut __tree_node_1bd3 {
    if !__p.is_null() {
        pointer_traits_4b04::pointer_to(__p as *mut __tree_node_1bd3)
    } else {
        std::ptr::null_mut::<__tree_node_1bd3>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_adce(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_0594 {
    if !__p.is_null() {
        pointer_traits_240c::pointer_to(__p as *mut __tree_node_0594)
    } else {
        std::ptr::null_mut::<__tree_node_0594>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_5d6a(__p: *mut __tree_node_base_void_ptr) -> *mut __tree_node_0594 {
    if !__p.is_null() {
        pointer_traits_240c::pointer_to(__p as *mut __tree_node_0594)
    } else {
        std::ptr::null_mut::<__tree_node_0594>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_5157(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_5996 {
    if !__p.is_null() {
        pointer_traits_50aa::pointer_to(__p as *mut __tree_node_5996)
    } else {
        std::ptr::null_mut::<__tree_node_5996>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_8cd1(__p: *mut __tree_node_base_void_ptr) -> *mut __tree_node_5996 {
    if !__p.is_null() {
        pointer_traits_50aa::pointer_to(__p as *mut __tree_node_5996)
    } else {
        std::ptr::null_mut::<__tree_node_5996>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_817c(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_4573 {
    if !__p.is_null() {
        pointer_traits_168d::pointer_to(__p as *mut __tree_node_4573)
    } else {
        std::ptr::null_mut::<__tree_node_4573>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_c65e(__p: *mut __tree_node_base_void_ptr) -> *mut __tree_node_4573 {
    if !__p.is_null() {
        pointer_traits_168d::pointer_to(__p as *mut __tree_node_4573)
    } else {
        std::ptr::null_mut::<__tree_node_4573>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_b911(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node___value_type_Key_Key_void_ptr {
    if !__p.is_null() {
        pointer_traits_5573::pointer_to(__p as *mut __tree_node___value_type_Key_Key_void_ptr)
    } else {
        std::ptr::null_mut::<__tree_node___value_type_Key_Key_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_e489(
    __p: *mut __tree_node_base_void_ptr,
) -> *mut __tree_node___value_type_Key_Key_void_ptr {
    if !__p.is_null() {
        pointer_traits_5573::pointer_to(__p as *mut __tree_node___value_type_Key_Key_void_ptr)
    } else {
        std::ptr::null_mut::<__tree_node___value_type_Key_Key_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_a2ad(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_3c58 {
    if !__p.is_null() {
        pointer_traits_660c::pointer_to(__p as *mut __tree_node_3c58)
    } else {
        std::ptr::null_mut::<__tree_node_3c58>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_3fb7(__p: *mut __tree_node_base_void_ptr) -> *mut __tree_node_3c58 {
    if !__p.is_null() {
        pointer_traits_660c::pointer_to(__p as *mut __tree_node_3c58)
    } else {
        std::ptr::null_mut::<__tree_node_3c58>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_da52(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_u8_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_u8_void_ptr_ptr::pointer_to(__p as *mut __tree_node_u8_void_ptr)
    } else {
        std::ptr::null_mut::<__tree_node_u8_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_e205(__p: *mut __tree_node_base_void_ptr) -> *mut __tree_node_u8_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_u8_void_ptr_ptr::pointer_to(__p as *mut __tree_node_u8_void_ptr)
    } else {
        std::ptr::null_mut::<__tree_node_u8_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_b3ac(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_u64_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_u64_void_ptr_ptr::pointer_to(__p as *mut __tree_node_u64_void_ptr)
    } else {
        std::ptr::null_mut::<__tree_node_u64_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_ba79(__p: *mut __tree_node_base_void_ptr) -> *mut __tree_node_u64_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_u64_void_ptr_ptr::pointer_to(__p as *mut __tree_node_u64_void_ptr)
    } else {
        std::ptr::null_mut::<__tree_node_u64_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_21be(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_usize_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_usize_void_ptr_ptr::pointer_to(__p as *mut __tree_node_usize_void_ptr)
    } else {
        std::ptr::null_mut::<__tree_node_usize_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_0fe2(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_u16_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_u16_void_ptr_ptr::pointer_to(__p as *mut __tree_node_u16_void_ptr)
    } else {
        std::ptr::null_mut::<__tree_node_u16_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_f300(__p: *mut __tree_node_base_void_ptr) -> *mut __tree_node_u16_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_u16_void_ptr_ptr::pointer_to(__p as *mut __tree_node_u16_void_ptr)
    } else {
        std::ptr::null_mut::<__tree_node_u16_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_368a(
    __p: *mut __tree_node_base_void_ptr,
) -> *mut __tree_node_NormalPage_ptr_void_ptr {
    if !__p.is_null() {
        pointer_traits_9a18::pointer_to(__p as *mut __tree_node_NormalPage_ptr_void_ptr)
    } else {
        std::ptr::null_mut::<__tree_node_NormalPage_ptr_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_3116(
    __p: *mut __tree_node_base_void_ptr,
) -> *mut __tree_node_PositionTableEntry_void_ptr {
    if !__p.is_null() {
        pointer_traits_f582::pointer_to(__p as *mut __tree_node_PositionTableEntry_void_ptr)
    } else {
        std::ptr::null_mut::<__tree_node_PositionTableEntry_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_d984(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_Tagged_Smi_void_ptr {
    if !__p.is_null() {
        pointer_traits_591f::pointer_to(__p as *mut __tree_node_Tagged_Smi_void_ptr)
    } else {
        std::ptr::null_mut::<__tree_node_Tagged_Smi_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_319b(
    __p: *mut __tree_node_base_void_ptr,
) -> *mut __tree_node_Tagged_Smi_void_ptr {
    if !__p.is_null() {
        pointer_traits_591f::pointer_to(__p as *mut __tree_node_Tagged_Smi_void_ptr)
    } else {
        std::ptr::null_mut::<__tree_node_Tagged_Smi_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_6a17(
    __p: *mut crate::src::copies::lib::__tree::__tree_node_Node_ptr_void_ptr,
) -> *mut crate::src::copies::lib::__tree::__tree_node_Node_ptr_void_ptr {
    if !__p.is_null() {
        pointer_traits_fb41::pointer_to(__p)
    } else {
        std::ptr::null_mut::<crate::src::copies::lib::__tree::__tree_node_Node_ptr_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_a003(
    __p: *mut __tree_node_base_void_ptr,
) -> *mut __tree_node_Node_ptr_void_ptr {
    if !__p.is_null() {
        pointer_traits_87b1::pointer_to(__p as *mut __tree_node_Node_ptr_void_ptr)
    } else {
        std::ptr::null_mut::<__tree_node_Node_ptr_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_9ed6(__p: *mut __tree_node_e37d) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_b91f(__p: *mut __tree_node_2327) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_2a18(
    __p: *mut __tree_node_const_NotAssignable_ptr_void_ptr,
) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_87dd(
    __p: *mut __tree_node_BasePage_ptr_void_ptr,
) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_a1c0(__p: *mut __tree_node_f64_void_ptr) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_ee33(__p: *mut __tree_node_f32_void_ptr) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_3672(__p: *mut __tree_node_i64_void_ptr) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_14e9(__p: *mut __tree_node_isize_void_ptr) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_a299(
    __p: *mut __tree_node_RuneRange_void_ptr,
) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_4dc5(__p: *mut __tree_node_i16_void_ptr) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_6fac(__p: *mut __tree_node_i8_void_ptr) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_d6e7(
    __p: *mut __tree_node___value_type_i32_string_void_ptr,
) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_99a3(__p: *mut __tree_node_d46e) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_175c(__p: *mut __tree_node_24d6) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_5511(__p: *mut __tree_node_caf4) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_8b3f(__p: *mut __tree_node_54d3) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_1e67(__p: *mut __tree_node_40e4) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_ea9e(__p: *mut __tree_node_f348) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_7a71(__p: *mut __tree_node_e372) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_c4e2(__p: *mut __tree_node_7ddf) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_9060(__p: *mut __tree_node_8d84) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_b438(__p: *mut __tree_node_977d) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_2de3(__p: *mut __tree_node_c7d7) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_dd1a(__p: *mut __tree_node_ce73) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_c490(
    __p: *mut __tree_node___value_type_usize_bool_void_ptr,
) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_6650(__p: *mut __tree_node_1750) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_51bb(__p: *mut __tree_node_b088) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_8451(__p: *mut __tree_node_dc66) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_cde5(__p: *mut __tree_node_1bd3) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_c03d(__p: *mut __tree_node_0594) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_07d2(__p: *mut __tree_node_5996) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_5437(__p: *mut __tree_node_4573) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_ce3b(
    __p: *mut __tree_node___value_type_Key_Key_void_ptr,
) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_3617(__p: *mut __tree_node_3c58) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_95c9(__p: *mut __tree_node_u8_void_ptr) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_8c2e(__p: *mut __tree_node_u64_void_ptr) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_6a3d(__p: *mut __tree_node_u16_void_ptr) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_8288(
    __p: *mut __tree_node_NormalPage_ptr_void_ptr,
) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_1cf9(
    __p: *mut __tree_node_PositionTableEntry_void_ptr,
) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_3145(
    __p: *mut __tree_node_Tagged_Smi_void_ptr,
) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_1b34(
    __p: *mut __tree_node_Node_ptr_void_ptr,
) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}
