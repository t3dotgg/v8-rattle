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
    DefaultExportKind, DriverActionKind, DriverActionSpec, EdgeKind, EdgeSpec, ModuleGraphSpec, OpKind,
    SourceModuleSpec, StmtSpec, SyntheticModuleKind, ThenSettleKind, WrapperKind,
};
use crate::include::cppgc::custom_space::CustomSpaceIndex;
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::Local_String_;
use crate::include::v8_metrics::{WasmModuleCompiled, WasmModuleDecoded, WasmModuleInstantiated};
use crate::include::v8_persistent_handle::{Global_Function, Global_Module};
use crate::include::v8_script::ScriptCompiler_FlexibleExternalSourceStream_Chunk;
use crate::include::v8_traced_handle::TracedReference_Object;
use crate::lib::__filesystem::path::path;
use crate::lib::__hash_table::__hash_node_base_5e66;
use crate::lib::__memory::pointer_traits::{pointer_traits___tree_node_base_void_ptr_ptr, pointer_traits_ee1e};
use crate::lib::__optional::optional::optional_i32;
use crate::lib::__tree::{__tree_end_node___tree_node_base_void_ptr_ptr, __tree_node_base_void_ptr};
use crate::lib::__utility::pair::{pair_const_i8_ptr_const_i8_ptr, pair_i32_i32};
use crate::lib::__vector::vector::vector_string;
use crate::lib::__vector::vector_bool::vector_bool;
use crate::lib::array::array_i32_4;
use crate::lib::json::value::Value;
use crate::lib::string::string;
use crate::lib::third_party::abseil_cpp::absl::flags::parse::UnrecognizedFlag;
use crate::lib::third_party::abseil_cpp::absl::functional::any_invocable::absl_AnyInvocable_fn_1c00c;
use crate::lib::third_party::abseil_cpp::absl::strings::internal::str_split_internal::Splitter_ByChar_AllowEmpty_string_view_ConvertToContainer_vector_string_view_string_view_call_raw_view;
use crate::src::base::strong_alias::SharedFlag;
use crate::src::base::thread_id::ThreadId;
use crate::src::codegen::machine_type::MachineType;
use crate::src::codegen::source_position_table::PositionTableEntry;
use crate::src::codegen::x64::register_x64::{Register, XMMRegister};
use crate::src::common::simd128::Simd128;
use crate::src::compiler::backend::instruction::{
    AllocatedOperand, ConstantOperand, FrameStateDescriptor, Instruction, InstructionOperand,
};
use crate::src::compiler::feedback_source::FeedbackSource;
use crate::src::compiler::operator::Operator;
use crate::src::compiler::simplified_operator::ElementAccess;
use crate::src::compiler::turboshaft::index::V_Word32;
use crate::src::compiler::turboshaft::types::{Float32Type, Float64Type, Word32Type, Word64Type};
use crate::src::compiler::write_barrier_kind::WriteBarrierKind;
use crate::src::copies::lib::__hash_table::__hash_node_7511;
use crate::src::copies::lib::__iterator::wrap_iter::{
    __Cr___wrap_iter_const_Value_ptr_6149b, __Cr___wrap_iter_u16_ptr_d44c5, __wrap_iter_Tagged_Object_ptr,
    __wrap_iter_const_Entry_ptr, __wrap_iter_const_HeapBase_ptr_ptr, __wrap_iter_const_ValueType_ptr,
    __wrap_iter_const_pair_i32_i32_ptr, __wrap_iter_i32_ptr, __wrap_iter_void_ptr_ptr,
};
use crate::src::copies::lib::__memory::pointer_traits::{
    __Cr___to_address_const_Value_Value_ptr_141_596dc, __Cr___to_address_i8_i8_ptr_141_6f51d,
    __Cr___to_address_u16_u16_ptr_141_82f08, __to_address_Tagged_Object, __to_address_WasmValue,
    __to_address___wrap_iter_i32_ptr_0, __to_address_const_Entry, __to_address_const_MachineType,
    __to_address_const_ValueType, __to_address_const_pair_i32_i32, __to_address_f32, __to_address_f64,
    __to_address_i16, __to_address_i32_ptr, __to_address_isize, __to_address_void_ptr,
    pointer_traits___tree_node_usize_void_ptr_ptr, pointer_traits_fa3e, pointer_traits_fb41,
};
use crate::src::copies::lib::__memory::unique_ptr::{
    unique_ptr_CachedData, unique_ptr_ConsumeCodeCacheTask, unique_ptr_u8_array,
};
use crate::src::copies::lib::__tree::{__tree_node___value_type_u32_i32_void_ptr, __tree_node_usize_void_ptr};
use crate::src::copies::lib::__utility::pair::{
    pair_const_u32_BranchHintMap, pair_const_u32_CompilationPriority, pair_const_u32_i32, pair_usize_i32,
};
use crate::src::copies::lib::__vector::vector::vector_i32;
use crate::src::copies::lib::array::{array_u8_16, array_u8_32, array_usize_4};
use crate::src::copies::lib::map::map_i32_i32;
use crate::src::copies::lib::set::set_i32;
use crate::src::copies::lib::tuple::{tuple_bool, tuple_i32, tuple_u32};
use crate::src::debug::debug_interface::ScopeIterator_ScopeType;
use crate::src::debug::interface_types::Location;
use crate::src::handles::handles::{Handle_FixedArray, Handle_HeapNumber, Handle_JSArray, Handle_WasmExportedFunction};
use crate::src::heap::cppgc_internal::heap_base::HeapBase;
use crate::src::heap::cppgc_internal::heap_object_header::HeapObjectHeader;
use crate::src::objects::intl_objects::NumberFormatSpan;
use crate::src::objects::property_details::PropertyDetails;
use crate::src::objects::tagged::{Tagged_FixedArray, Tagged_Object};
use crate::src::parsing::token::Token_Value;
use crate::src::profiler::heap_snapshot_generator::{HeapEntry, HeapGraphEdge};
use crate::src::regexp::regexp_flags::Flag;
use crate::src::regexp::regexp_nodes::Node;
use crate::src::runtime::runtime::Runtime_FunctionId;
use crate::src::sandbox::segmented_table::SegmentedTableBase_SegmentBase;
use crate::src::torque::copies::lib::__hash_table::__hash_node_base_5ed9;
use crate::src::torque::copies::lib::__memory::pointer_traits::{
    pointer_traits_d414, pointer_traits_de4d, pointer_traits_pair_const_string_JsonValue_ptr,
};
use crate::src::torque::copies::lib::__tree::__tree_node_c7d7;
use crate::src::torque::copies::lib::__utility::pair::pair_const_string_JsonValue;
use crate::src::torque::earley_parser::Symbol;
use crate::src::torque::utils::TorqueMessage;
use crate::src::utils::boxed_float::Float32;
use crate::src::utils::utils::FeedbackSlot;
use crate::src::wasm::value_type::{GenericKind, Nullability, ValueType};
use crate::src::wasm::wasm_debug::{DebugSideTable_Entry, DebugSideTable_Entry_Value};
use crate::src::wasm::wasm_module::AddressType;
use crate::src::wasm::wasm_opcodes::WasmOpcode;
use crate::src::wasm::wasm_value::WasmValue;
use crate::src::zone::zone_segment::Segment;
use crate::test_::common::copies::lib::__memory::pointer_traits::{__to_address_const_isize, __to_address_const_path};
use crate::test_::common::copies::lib::__utility::pair::pair_const_i32_u32;
use crate::test_::shared::copies::lib::__utility::pair::pair_string_usize;
use crate::test_::unittests::base::hashing_unittest::Foo;
use crate::test_::unittests::base::logging_unittest::TestClass1;
use crate::test_::unittests::base::small_vector_unittest::NonTrivial_i32;
use crate::test_::unittests::compiler::backend::instruction_sequence_unittest::{
    InstructionSequenceTest_BlockCompletion, InstructionSequenceTest_LoopData,
};
use crate::test_::unittests::compiler::common_operator_unittest::SharedOperator;
use crate::test_::unittests::compiler::regalloc::register_allocator_unittest::ParameterType;
use crate::test_::unittests::compiler::simplified_operator_unittest::PureOperator;
use crate::test_::unittests::compiler::turboshaft::loop_unrolling_analyzer_unittest::{BoundedLoop, BoundedPartialLoop};
use crate::test_::unittests::compiler::x64::turboshaft_instruction_selector_x64_unittest::{
    AddOrSub128, ArchShuffle, BinaryOperation, LoadWithToInt64Extension, MachInst2, MemoryAccess, OverflowBinopOp,
    ShuffleWithZeroInput, SwizzleConstants,
};
use crate::test_::unittests::copies::include::cppgc::cross_thread_persistent::{
    BasicCrossThreadPersistent_GCed_69a7, BasicCrossThreadPersistent_GCed_e4e9,
};
use crate::test_::unittests::copies::include::cppgc::member::BasicMember_GCed_50b4;
use crate::test_::unittests::copies::include::cppgc::persistent::{
    BasicPersistent_EphemeronKey_9f7d, BasicPersistent_GCed_131072_161b,
    BasicPersistent_GCed_240_StrongPersistentPolicy, BasicPersistent_GCed_8_StrongPersistentPolicy,
    internal_BasicPersistent_GCed_StrongPersistentPolicy_cfae4,
    internal_BasicPersistent_GCed_WeakPersistentPolicy_648e9,
};
use crate::test_::unittests::copies::include::v8_local_handle::LocalUnchecked_FixedArray;
use crate::test_::unittests::copies::lib::__hash_table::{
    __hash_node_3016, __hash_node_55b8, __hash_node_base_0efd, __hash_node_base_1b82, __hash_node_base_4205,
    __hash_node_base_5825, __hash_node_base_6bce, __hash_node_base_8d7a, __hash_node_base_a077, __hash_node_base_b491,
    __hash_node_base_f396, __hash_node_base_f664, __hash_node_base_ff68, __hash_node_e83b,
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
    __Cr_shared_ptr_TestInfo_012c5, __Cr_shared_ptr_TestInfo_01db1, __Cr_shared_ptr_TestInfo_03b8b,
    __Cr_shared_ptr_TestInfo_22a01, __Cr_shared_ptr_TestInfo_26190, __Cr_shared_ptr_TestInfo_292c7,
    __Cr_shared_ptr_TestInfo_32115, __Cr_shared_ptr_TestInfo_36875, __Cr_shared_ptr_TestInfo_42626,
    __Cr_shared_ptr_TestInfo_47978, __Cr_shared_ptr_TestInfo_48e9b, __Cr_shared_ptr_TestInfo_4a05c,
    __Cr_shared_ptr_TestInfo_58c94, __Cr_shared_ptr_TestInfo_70141, __Cr_shared_ptr_TestInfo_89a4d,
    __Cr_shared_ptr_TestInfo_8fbc1, __Cr_shared_ptr_TestInfo_906d9, __Cr_shared_ptr_TestInfo_99cfa,
    __Cr_shared_ptr_TestInfo_9a36f, __Cr_shared_ptr_TestInfo_a4087, __Cr_shared_ptr_TestInfo_a4fb9,
    __Cr_shared_ptr_TestInfo_ac99e, __Cr_shared_ptr_TestInfo_ace03, __Cr_shared_ptr_TestInfo_acf37,
    __Cr_shared_ptr_TestInfo_b1149, __Cr_shared_ptr_TestInfo_b693c, __Cr_shared_ptr_TestInfo_d00de,
    __Cr_shared_ptr_TestInfo_d1edd, __Cr_shared_ptr_TestInfo_dd7a5, __Cr_shared_ptr_TestInfo_e090a,
    __Cr_shared_ptr_TestInfo_e1c50, __Cr_shared_ptr_TestInfo_e733f, __Cr_shared_ptr_TestInfo_f29e3,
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
use crate::test_::unittests::copies::lib::__memory::unique_ptr::{
    unique_ptr_6b6d, unique_ptr_9903, unique_ptr_ConcurrentAllocationThread, unique_ptr_DeserializeThread,
    unique_ptr_IdentityMapOnClientThread, unique_ptr_InfiniteLooperThread, unique_ptr_IsolateAllocatingThread,
    unique_ptr_MergeThread, unique_ptr_MutexTestThread, unique_ptr_SharedFixedArrayAllocationThread,
    unique_ptr_SharedMapSpaceAllocationThread, unique_ptr_SharedOldSpaceAllocationThread,
    unique_ptr_TestingAssemblerBuffer, unique_ptr_b3bc, unique_ptr_c1d7, unique_ptr_c5fa, unique_ptr_u32,
};
use crate::test_::unittests::copies::lib::__optional::optional::optional_ASTNode;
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
    pair_0841, pair_362a, pair_3bd7, pair_HeapObjectHeader_ptr_bool, pair_LocationOperand_LocationOperand, pair_ad1f,
    pair_const_Key_Key, pair_const_MachineRepresentation_i32, pair_const_ShuffleKey_6bb4, pair_const_Type_i32,
    pair_const_UseCounterFeature_i32, pair_const_i32_Block_ptr, pair_const_i32_MoveOnlyType_i32,
    pair_const_i32_MutablePage_ptr, pair_const_i32_string, pair_const_string_5cdf, pair_const_string_9b1d,
    pair_const_string_CachedKey, pair_const_string_CanonicalTypeIndex, pair_const_string_CapturedOperation,
    pair_const_string_ExportSnapshot, pair_const_string_Global_Module, pair_const_string_unique_ptr_Entry,
    pair_const_usize_MoveOnlyType_usize, pair_const_usize_bool, pair_const_usize_string, pair_f64_usize,
    pair_fn_const_void_ptr, pair_span_const_u8_9d38, pair_string_ByteSize, pair_string_Regexp_ptr, pair_string_Value,
    pair_u32_string, pair_unique_ptr_Task_TimeTicks, pair_vector_i32_vector_i32,
};
use crate::test_::unittests::copies::lib::__vector::vector::{
    __Cr_vector_Value_e452e, vector_DriverActionSpec, vector_Edge, vector_EdgeSpec, vector_FieldType,
    vector_FuzzBinopOp, vector_LastEdgeAndCounter, vector_Module, vector_RecursionGroup, vector_SourceModuleSpec,
    vector_StmtSpec, vector_SubType, vector_SyntheticModuleKind, vector_ValType,
};
use crate::test_::unittests::copies::lib::array::{
    array_f32_16, array_f32_8, array_f64_8, array_i16_16, array_i8_32, array_u16_16, array_usize_12, array_usize_8,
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
    __list_node_tuple_i8_void_ptr, __list_node_usize_void_ptr, list_24c3, list_6dd3, list_98dd, list_CopyableAny,
    list_ElementOfImplCorpusType, list_c7b7, list_c801, list_db77, list_ff33, list_i32,
    list_tuple_ElementOfImplCorpusType_u8, list_tuple_i8, list_tuple_string_CopyableAny,
    list_tuple_u8_ElementOfImplCorpusType,
};
use crate::test_::unittests::copies::lib::map::map_string_Value;
use crate::test_::unittests::copies::lib::tuple::{
    tuple_07ea, tuple_1705, tuple_225c, tuple_292b, tuple_44cc, tuple_4b37, tuple_59c5, tuple_59d1, tuple_5abf,
    tuple_5bd2, tuple_7018, tuple_7caf, tuple_8356, tuple_8365, tuple_8723, tuple_ASTNode_CopyableAny_CopyableAny,
    tuple_CopyableAny, tuple_CopyableAny_7dda, tuple_CopyableAny_CopyableAny, tuple_CopyableAny_aefe,
    tuple_ElementOfImplCorpusType, tuple_ElementOfImplCorpusType_u8, tuple_ModuleGraphSpec, tuple_WasmOpcode_ca5a,
    tuple_a178, tuple_array_i32_4, tuple_b38f, tuple_c20e, tuple_cefd, tuple_const_i8_ptr_i32, tuple_d73d, tuple_e895,
    tuple_f64, tuple_f893, tuple_fff1, tuple_i32_i32_tuple_i32, tuple_i32_i32_vector_u8, tuple_i32_i32_vector_u8_bool,
    tuple_i8, tuple_list_CopyableAny, tuple_list_i32_list_i32, tuple_list_tuple_string_CopyableAny,
    tuple_set_i32_set_i32, tuple_string, tuple_string_CopyableAny, tuple_string_Flags_vector_u16,
    tuple_string_Flags_vector_u8, tuple_string_string, tuple_tuple_CopyableAny, tuple_tuple_ElementOfImplCorpusType,
    tuple_u8_ElementOfImplCorpusType, tuple_variant_Flag_Flag, tuple_vector_Module, tuple_vector_i32_i32,
};
use crate::test_::unittests::copies::lib::variant::{
    variant_00fe, variant_09ab, variant_1f78, variant_37e9, variant_CopyableAny_dc04, variant_CopyableAny_f486,
    variant_ElementOfImplCorpusType_i32, variant_ElementOfImplCorpusType_u32, variant_Flag_Flag,
    variant_FunctionType_a37b, variant_d3fa, variant_e1d0, variant_ede0, variant_i8_ElementOfImplCorpusType,
};
use crate::test_::unittests::copies::src::compiler::persistent_map::PersistentMap_i32_i32;
use crate::test_::unittests::copies::src::compiler::turboshaft::layered_hash_map::{
    turboshaft_LayeredHashMap_V_Word32_KnownCondition_Entry_73d97,
    turboshaft_LayeredHashMap_V_Word32_KnownCondition_Entry_eedc8,
};
use crate::test_::unittests::copies::src::compiler::turboshaft::snapshot_table::{
    SnapshotTableEntry_bool_KeyData, SnapshotTableEntry_i32_Data, SnapshotTableEntry_i32_NoKeyData,
    SnapshotTable_bool_KeyData_LogEntry, SnapshotTable_bool_KeyData_Snapshot, SnapshotTable_bool_KeyData_SnapshotData,
    SnapshotTable_i32_Data_SnapshotData, SnapshotTable_i32_LogEntry, SnapshotTable_i32_Snapshot,
    SnapshotTable_i32_SnapshotData,
};
use crate::test_::unittests::copies::src::compiler::turboshaft::value_numbering_reducer::ValueNumberingReducer_c194_Entry;
use crate::test_::unittests::copies::src::handles::handles::{
    DirectHandleUnchecked_HeapNumber, DirectHandleUnchecked_JSObject,
};
use crate::test_::unittests::copies::src::maglev::hamt::HAMT_i32_i32_Iterator__StackEntry;
use crate::test_::unittests::copies::test_::common::collector::Collector_i32_Chunk;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest_matchers::{
    Matcher_BasicBlock_ptr_ref, Matcher_Node_ptr, Matcher_Node_ptr_ref, Matcher_TryAbortResult_ref, Matcher_f37d,
    Matcher_i32_ref, Matcher_u16_ref, Matcher_u32_ref, Matcher_u8_ref,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_param_util::{ParameterizedTestSuiteInfo_03b1_InstantiationInfo,
    ParameterizedTestSuiteInfo_1ec9_InstantiationInfo, ParameterizedTestSuiteInfo_35d5_InstantiationInfo, ParameterizedTestSuiteInfo_6818_InstantiationInfo,
    ParameterizedTestSuiteInfo_6b70_InstantiationInfo, ParameterizedTestSuiteInfo_86e2_InstantiationInfo, ParameterizedTestSuiteInfo_8d2e_InstantiationInfo,
    ParameterizedTestSuiteInfo_9090_InstantiationInfo, ParameterizedTestSuiteInfo_9591_InstantiationInfo, ParameterizedTestSuiteInfo_BytecodeGeneratorTest_InstantiationInfo,
    ParameterizedTestSuiteInfo_CommonSharedOperatorTest_InstantiationInfo, ParameterizedTestSuiteInfo_ExperimentalFlagImplicationTest_InstantiationInfo,
    ParameterizedTestSuiteInfo_FunctionBodyDecoderTestTable64_InstantiationInfo, ParameterizedTestSuiteInfo_JSSharedOperatorTest_InstantiationInfo,
    ParameterizedTestSuiteInfo_MachineLoadOperatorTest_InstantiationInfo, ParameterizedTestSuiteInfo_MachineStoreOperatorTest_InstantiationInfo,
    ParameterizedTestSuiteInfo_MicrotaskQueueTest_InstantiationInfo, ParameterizedTestSuiteInfo_RandomNumberGeneratorTest_InstantiationInfo,
    ParameterizedTestSuiteInfo_SimplifiedPureOperatorTest_InstantiationInfo, ParameterizedTestSuiteInfo_SlotConstraintTest_InstantiationInfo,
    ParameterizedTestSuiteInfo_SourcePositionTest_InstantiationInfo, ParameterizedTestSuiteInfo_TrapHandlerTest_InstantiationInfo,
    ParameterizedTestSuiteInfo_WasmUseCounterTest_InstantiationInfo, ParameterizedTestSuiteInfo_a031_InstantiationInfo, ParameterizedTestSuiteInfo_ab71_InstantiationInfo,
    ParameterizedTestSuiteInfo_b4c7_InstantiationInfo, ParameterizedTestSuiteInfo_cc61_InstantiationInfo, ParameterizedTestSuiteInfo_d072_InstantiationInfo,
    ParameterizedTestSuiteInfo_d5b8_InstantiationInfo, ParameterizedTestSuiteInfo_e22d_InstantiationInfo, ParameterizedTestSuiteInfo_e542_InstantiationInfo,
ParameterizedTestSuiteInfo_ee71_InstantiationInfo, ParameterizedTestSuiteInfo_f291_InstantiationInfo};
use crate::test_::unittests::execution::microtask_queue_unittest::MicrotaskQueueTestConfig;
use crate::test_::unittests::flags::flag_definitions_unittest::FlagAndName;
use crate::test_::unittests::gay_fixed::PrecomputedFixed;
use crate::test_::unittests::gay_precision::PrecomputedPrecision;
use crate::test_::unittests::gay_shortest::PrecomputedShortest;
use crate::test_::unittests::heap::cppgc::allocation_unittest::TestAllocationSampler_Allocation;
use crate::test_::unittests::heap::cppgc::free_list_unittest::Block;
use crate::test_::unittests::heap::global_handles_unittest::TracedReferenceWrapper;
use crate::test_::unittests::heap::heap_unittest::{
    HeapTest_ExpectedGenerationLimitsForPhysicalMemory_Test_TestBody_OldLimit,
    HeapTest_ExpectedGenerationLimitsForPhysicalMemory_Test_TestBody_YoungLimit,
    Heap_GenerationSizesFromHeapSize_Test_TestBody_GenerationLimit,
};
use crate::test_::unittests::heap::inner_pointer_resolution_unittest::InnerPointerResolutionTest_ObjectRequest;
use crate::test_::unittests::heap::safepoint_unittest::{ParkedThread, RunningThread};
use crate::test_::unittests::heap::strong_root_allocator_unittest::StrongRootAllocatorTest_VectorOfStructNotRetained_Test_TestBody_Wrapped;
use crate::test_::unittests::interpreter::bytecode_generator_unittest::GoldenCase;
use crate::test_::unittests::interpreter::bytecode_register_optimizer_unittest::BytecodeRegisterOptimizerTest_RegisterTransfer;
use crate::test_::unittests::interpreter::source_positions_unittest::TestCaseData;
use crate::test_::unittests::parser::scanner_streams_unittest::ChunkSource_Chunk;
use crate::test_::unittests::profiler::heap_snapshot_scopes_unittest::{
    SnapshotScopeId, SnapshotSourceScopeData, VariableDefinition,
};
use crate::test_::unittests::snapshot::serialize_unittest::InternalFieldData;
use crate::test_::unittests::strings::shared_strings_unittest::{OneByteResource, TwoByteResource};
use crate::test_::unittests::wasm::liftoff_inspection_unittest::DebugSideTableEntry;
use crate::test_::unittests::wasm::run_wasm_f16_unittest::FMOperation;
use crate::test_::unittests::wasm::run_wasm_relaxed_simd_unittest::{FMOperation_f32, FMOperation_f64};
use crate::test_::unittests::wasm::simd_cross_compiler_determinism_fuzztest::{FuzzBinopOp, FuzzExtMulPairwiseTree};
use crate::test_::unittests::wasm::trap_handler_native_unittest::TrapHandlerStyle;
use crate::test_::unittests::wasm::type_canonicalization_fuzztest::{
    FieldType, FunctionType, Module, RecursionGroup, StructType, SubType, ValType,
};
use crate::test_::unittests::wasm::wasm_breakpoints_unittest::{
    BreakHandler_BreakPoint, CollectValuesBreakHandler_BreakpointValues,
};
use crate::test_::unittests::wasm::wasm_usecounters::CompileType;
use crate::third_party::fuzztest::src::fuzztest::internal::any::CopyableAny;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::element_of_impl::ElementOfImplCorpusType;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::in_grammar_impl::ASTNode;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::regexp_dfa::{
    RegexpDFA_Edge, RegexpDFA_FindPathWithinLengthDFS_LastEdgeAndCounter, RegexpDFA_State,
    RegexpDFA_State_StateTransition,
};
use crate::third_party::fuzztest::src::fuzztest::internal::io::FilePathAndData;
use crate::third_party::fuzztest::src::fuzztest::internal::runtime::{FuzzTest, FuzzTestFuzzerImpl_Input, OldSignalHandler};
use crate::third_party::fuzztest::src::fuzztest::internal::serialization::IRObject;
use crate::third_party::fuzztest::src::fuzztest::internal::table_of_recent_compares::{
    DictionaryEntry_string, DictionaryEntry_vector_i32, DictionaryEntry_vector_u16, DictionaryEntry_vector_u8,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::TestInfo;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_matchers::{
    MatcherDescriberInterface, Matcher_string_ref,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_param_util::ParameterizedTestSuiteInfoBase;
use crate::third_party::inspector_protocol::crdtp::cbor_test::{
    EncodeDecodeBinaryTest_ErrorCases_Test_TestBody_TestCase,
    EncodeDecodeInt32Test_DecodeErrorCases_Test_TestBody_TestCase,
    EncodeDecodeString16Test_ErrorCases_Test_TestBody_TestCase,
    EncodeDecodeString8Test_ErrorCases_Test_TestBody_TestCase,
};
use crate::third_party::re2::src::re2::bitstate::Job;
use crate::third_party::re2::src::re2::dfa::DFA_State;
use crate::third_party::re2::src::re2::nfa::NFA_Thread;
use crate::third_party::re2::src::re2::parse::{Frame, Splice};
use crate::third_party::re2::src::re2::prefilter::Prefilter;
use crate::third_party::re2::src::re2::prefilter_tree::PrefilterTree_Entry;
use crate::third_party::re2::src::re2::prog::Prog_Inst;
use crate::third_party::re2::src::re2::re2::RE2;
use crate::third_party::re2::src::re2::regexp::{Regexp, RuneRange};
use crate::third_party::re2::src::re2::sparse_array::{SparseArray_Thread_ptr_IndexValue, SparseArray_i32_IndexValue};
use crate::third_party::re2::src::re2::walker::{
    WalkState_Frag, WalkState_Info_ptr, WalkState_Regexp_ptr, WalkState_bool, WalkState_i32,
};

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
pub unsafe fn __Cr___to_address_Chunk_Chunk_ptr_141_5e8f7(__p: *mut ChunkSource_Chunk) -> *mut ChunkSource_Chunk { __p }

#[inline]
pub unsafe fn __to_address_GenerationLimit(
    __p: *mut Heap_GenerationSizesFromHeapSize_Test_TestBody_GenerationLimit,
) -> *mut Heap_GenerationSizesFromHeapSize_Test_TestBody_GenerationLimit {
    __p
}

#[inline]
pub unsafe fn __Cr___to_address_Value_Value_ptr_141_1c6d2(__p: *mut Value) -> *mut Value { __p }

#[inline]
pub unsafe fn __to_address_LastEdgeAndCounter(
    __p: *mut RegexpDFA_FindPathWithinLengthDFS_LastEdgeAndCounter,
) -> *mut RegexpDFA_FindPathWithinLengthDFS_LastEdgeAndCounter {
    __p
}

#[inline]
pub unsafe fn __to_address_OldLimit(
    __p: *mut HeapTest_ExpectedGenerationLimitsForPhysicalMemory_Test_TestBody_OldLimit,
) -> *mut HeapTest_ExpectedGenerationLimitsForPhysicalMemory_Test_TestBody_OldLimit {
    __p
}

#[inline]
pub unsafe fn __Cr___to_address_TestCase_TestCase_ptr_141_6613e(
    __p: *mut EncodeDecodeString8Test_ErrorCases_Test_TestBody_TestCase,
) -> *mut EncodeDecodeString8Test_ErrorCases_Test_TestBody_TestCase {
    __p
}

#[inline]
pub unsafe fn __Cr___to_address_TestCase_TestCase_ptr_141_5c81b(
    __p: *mut EncodeDecodeString16Test_ErrorCases_Test_TestBody_TestCase,
) -> *mut EncodeDecodeString16Test_ErrorCases_Test_TestBody_TestCase {
    __p
}

#[inline]
pub unsafe fn __Cr___to_address_TestCase_TestCase_ptr_141_3823b(
    __p: *mut EncodeDecodeBinaryTest_ErrorCases_Test_TestBody_TestCase,
) -> *mut EncodeDecodeBinaryTest_ErrorCases_Test_TestBody_TestCase {
    __p
}

#[inline]
pub unsafe fn __Cr___to_address_TestCase_TestCase_ptr_141_661b3(
    __p: *mut EncodeDecodeInt32Test_DecodeErrorCases_Test_TestBody_TestCase,
) -> *mut EncodeDecodeInt32Test_DecodeErrorCases_Test_TestBody_TestCase {
    __p
}

#[inline]
pub unsafe fn __to_address_Wrapped(
    __p: *mut StrongRootAllocatorTest_VectorOfStructNotRetained_Test_TestBody_Wrapped,
) -> *mut StrongRootAllocatorTest_VectorOfStructNotRetained_Test_TestBody_Wrapped {
    __p
}

#[inline]
pub unsafe fn __to_address_YoungLimit(
    __p: *mut HeapTest_ExpectedGenerationLimitsForPhysicalMemory_Test_TestBody_YoungLimit,
) -> *mut HeapTest_ExpectedGenerationLimitsForPhysicalMemory_Test_TestBody_YoungLimit {
    __p
}

#[inline]
pub unsafe fn __to_address_AnyInvocable_fn(__p: *mut absl_AnyInvocable_fn_1c00c) -> *mut absl_AnyInvocable_fn_1c00c {
    __p
}

#[inline]
pub unsafe fn __to_address_UnrecognizedFlag(__p: *mut UnrecognizedFlag) -> *mut UnrecognizedFlag { __p }

#[inline]
pub unsafe fn __to_address_const_GenerationLimit(
    __p: *const Heap_GenerationSizesFromHeapSize_Test_TestBody_GenerationLimit,
) -> *const Heap_GenerationSizesFromHeapSize_Test_TestBody_GenerationLimit {
    __p
}

#[inline]
pub unsafe fn __to_address_const_Value(__p: *const Value) -> *const Value { __p }

#[inline]
pub unsafe fn __to_address_const_LastEdgeAndCounter(
    __p: *const RegexpDFA_FindPathWithinLengthDFS_LastEdgeAndCounter,
) -> *const RegexpDFA_FindPathWithinLengthDFS_LastEdgeAndCounter {
    __p
}

#[inline]
pub unsafe fn __to_address_const_OldLimit(
    __p: *const HeapTest_ExpectedGenerationLimitsForPhysicalMemory_Test_TestBody_OldLimit,
) -> *const HeapTest_ExpectedGenerationLimitsForPhysicalMemory_Test_TestBody_OldLimit {
    __p
}

#[inline]
pub unsafe fn __Cr___to_address_const_TestCase_TestCase_ptr_141_95f12(
    __p: *const EncodeDecodeString8Test_ErrorCases_Test_TestBody_TestCase,
) -> *const EncodeDecodeString8Test_ErrorCases_Test_TestBody_TestCase {
    __p
}

#[inline]
pub unsafe fn __Cr___to_address_const_TestCase_TestCase_ptr_141_63ecc(
    __p: *const EncodeDecodeString16Test_ErrorCases_Test_TestBody_TestCase,
) -> *const EncodeDecodeString16Test_ErrorCases_Test_TestBody_TestCase {
    __p
}

#[inline]
pub unsafe fn __Cr___to_address_const_TestCase_TestCase_ptr_141_1455b(
    __p: *const EncodeDecodeBinaryTest_ErrorCases_Test_TestBody_TestCase,
) -> *const EncodeDecodeBinaryTest_ErrorCases_Test_TestBody_TestCase {
    __p
}

#[inline]
pub unsafe fn __Cr___to_address_const_TestCase_TestCase_ptr_141_04168(
    __p: *const EncodeDecodeInt32Test_DecodeErrorCases_Test_TestBody_TestCase,
) -> *const EncodeDecodeInt32Test_DecodeErrorCases_Test_TestBody_TestCase {
    __p
}

#[inline]
pub unsafe fn __to_address_const_YoungLimit(
    __p: *const HeapTest_ExpectedGenerationLimitsForPhysicalMemory_Test_TestBody_YoungLimit,
) -> *const HeapTest_ExpectedGenerationLimitsForPhysicalMemory_Test_TestBody_YoungLimit {
    __p
}

#[inline]
pub unsafe fn __to_address_const_CustomSpaceIndex(__p: *const CustomSpaceIndex) -> *const CustomSpaceIndex { __p }

#[inline]
pub unsafe fn __to_address_4b08(__p: *const BasicMember_GCed_50b4) -> *const BasicMember_GCed_50b4 { __p }

#[inline]
pub unsafe fn __to_address_const_CopyableAny(__p: *const CopyableAny) -> *const CopyableAny { __p }

#[inline]
pub unsafe fn __to_address_const_DictionaryEntry_string(
    __p: *const DictionaryEntry_string,
) -> *const DictionaryEntry_string {
    __p
}

#[inline]
pub unsafe fn __to_address_const_DictionaryEntry_vector_i32(
    __p: *const DictionaryEntry_vector_i32,
) -> *const DictionaryEntry_vector_i32 {
    __p
}

#[inline]
pub unsafe fn __to_address_const_DictionaryEntry_vector_u8(
    __p: *const DictionaryEntry_vector_u8,
) -> *const DictionaryEntry_vector_u8 {
    __p
}

#[inline]
pub unsafe fn __to_address_const_DictionaryEntry_vector_u16(
    __p: *const DictionaryEntry_vector_u16,
) -> *const DictionaryEntry_vector_u16 {
    __p
}

#[inline]
pub unsafe fn __to_address_const_ElementOfImplCorpusType(
    __p: *const ElementOfImplCorpusType,
) -> *const ElementOfImplCorpusType {
    __p
}

#[inline]
pub unsafe fn __to_address_const_Edge(__p: *const RegexpDFA_Edge) -> *const RegexpDFA_Edge { __p }

#[inline]
pub unsafe fn __to_address_const_StateTransition(
    __p: *const RegexpDFA_State_StateTransition,
) -> *const RegexpDFA_State_StateTransition {
    __p
}

#[inline]
pub unsafe fn __to_address_const_State(__p: *const RegexpDFA_State) -> *const RegexpDFA_State { __p }

#[inline]
pub unsafe fn __to_address_const_ASTNode(__p: *const ASTNode) -> *const ASTNode { __p }

#[inline]
pub unsafe fn __to_address_const_IRObject(__p: *const IRObject) -> *const IRObject { __p }

#[inline]
pub unsafe fn __to_address_const_i16(__p: *const i16) -> *const i16 { __p }

#[inline]
pub unsafe fn __to_address_const_i8(__p: *const i8) -> *const i8 { __p }

#[inline]
pub unsafe fn __to_address_const_array_f64_8(__p: *const array_f64_8) -> *const array_f64_8 { __p }

#[inline]
pub unsafe fn __to_address_const_array_f32_16(__p: *const array_f32_16) -> *const array_f32_16 { __p }

#[inline]
pub unsafe fn __to_address_const_array_f32_8(__p: *const array_f32_8) -> *const array_f32_8 { __p }

#[inline]
pub unsafe fn __to_address_const_array_i32_4(__p: *const array_i32_4) -> *const array_i32_4 { __p }

#[inline]
pub unsafe fn __to_address_const_array_i16_16(__p: *const array_i16_16) -> *const array_i16_16 { __p }

#[inline]
pub unsafe fn __to_address_const_array_i8_32(__p: *const array_i8_32) -> *const array_i8_32 { __p }

#[inline]
pub unsafe fn __to_address_const_array_u8_16(__p: *const array_u8_16) -> *const array_u8_16 { __p }

#[inline]
pub unsafe fn __to_address_const_array_u8_32(__p: *const array_u8_32) -> *const array_u8_32 { __p }

#[inline]
pub unsafe fn __to_address_const_array_usize_12(__p: *const array_usize_12) -> *const array_usize_12 { __p }

#[inline]
pub unsafe fn __to_address_const_array_usize_4(__p: *const array_usize_4) -> *const array_usize_4 { __p }

#[inline]
pub unsafe fn __to_address_const_array_usize_8(__p: *const array_usize_8) -> *const array_usize_8 { __p }

#[inline]
pub unsafe fn __to_address_const_array_u16_16(__p: *const array_u16_16) -> *const array_u16_16 { __p }

#[inline]
pub unsafe fn __to_address_const_list_CopyableAny(__p: *const list_CopyableAny) -> *const list_CopyableAny { __p }

#[inline]
pub unsafe fn __to_address_544f(__p: *const list_ElementOfImplCorpusType) -> *const list_ElementOfImplCorpusType { __p }

#[inline]
pub unsafe fn __to_address_const_list_i32(__p: *const list_i32) -> *const list_i32 { __p }

#[inline]
pub unsafe fn __to_address_const_list_tuple_i8(__p: *const list_tuple_i8) -> *const list_tuple_i8 { __p }

#[inline]
pub unsafe fn __to_address_4bcc(__p: *const list_db77) -> *const list_db77 { __p }

#[inline]
pub unsafe fn __to_address_6be7(
    __p: *const list_tuple_ElementOfImplCorpusType_u8,
) -> *const list_tuple_ElementOfImplCorpusType_u8 {
    __p
}

#[inline]
pub unsafe fn __to_address_b403(__p: *const list_6dd3) -> *const list_6dd3 { __p }

#[inline]
pub unsafe fn __to_address_4d12(__p: *const list_tuple_string_CopyableAny) -> *const list_tuple_string_CopyableAny {
    __p
}

#[inline]
pub unsafe fn __to_address_c161(__p: *const list_ff33) -> *const list_ff33 { __p }

#[inline]
pub unsafe fn __to_address_1b54(__p: *const list_98dd) -> *const list_98dd { __p }

#[inline]
pub unsafe fn __to_address_0bb3(__p: *const list_c7b7) -> *const list_c7b7 { __p }

#[inline]
pub unsafe fn __to_address_aa6a(__p: *const list_c801) -> *const list_c801 { __p }

#[inline]
pub unsafe fn __to_address_f3e2(
    __p: *const list_tuple_u8_ElementOfImplCorpusType,
) -> *const list_tuple_u8_ElementOfImplCorpusType {
    __p
}

#[inline]
pub unsafe fn __to_address_c0a6(__p: *const list_24c3) -> *const list_24c3 { __p }

#[inline]
pub unsafe fn __to_address_e86d(__p: *const pair_const_i8_ptr_const_i8_ptr) -> *const pair_const_i8_ptr_const_i8_ptr {
    __p
}

#[inline]
pub unsafe fn __to_address_1f36(
    __p: *const pair_const_UseCounterFeature_i32,
) -> *const pair_const_UseCounterFeature_i32 {
    __p
}

#[inline]
pub unsafe fn __to_address_const_pair_f64_usize(__p: *const pair_f64_usize) -> *const pair_f64_usize { __p }

#[inline]
pub unsafe fn __to_address_7279(__p: *const pair_span_const_u8_9d38) -> *const pair_span_const_u8_9d38 { __p }

#[inline]
pub unsafe fn __to_address_const_pair_string_usize(__p: *const pair_string_usize) -> *const pair_string_usize { __p }

#[inline]
pub unsafe fn __to_address_const_pair_string_ByteSize(__p: *const pair_string_ByteSize) -> *const pair_string_ByteSize {
    __p
}

#[inline]
pub unsafe fn __to_address_const_pair_vector_i32_vector_i32(
    __p: *const pair_vector_i32_vector_i32,
) -> *const pair_vector_i32_vector_i32 {
    __p
}

#[inline]
pub unsafe fn __to_address_1a28(__p: *const pair_3bd7) -> *const pair_3bd7 { __p }

#[inline]
pub unsafe fn __to_address_const_string_ptr(__p: *mut *const string) -> *mut *const string { __p }

#[inline]
pub unsafe fn __to_address_const_tuple_bool(__p: *const tuple_bool) -> *const tuple_bool { __p }

#[inline]
pub unsafe fn __to_address_const_tuple_i8(__p: *const tuple_i8) -> *const tuple_i8 { __p }

#[inline]
pub unsafe fn __to_address_const_tuple_const_i8_ptr_i32(
    __p: *const tuple_const_i8_ptr_i32,
) -> *const tuple_const_i8_ptr_i32 {
    __p
}

#[inline]
pub unsafe fn __to_address_const_tuple_f64(__p: *const tuple_f64) -> *const tuple_f64 { __p }

#[inline]
pub unsafe fn __to_address_524e(__p: *const tuple_CopyableAny_7dda) -> *const tuple_CopyableAny_7dda { __p }

#[inline]
pub unsafe fn __to_address_da36(__p: *const tuple_CopyableAny_aefe) -> *const tuple_CopyableAny_aefe { __p }

#[inline]
pub unsafe fn __to_address_454a(__p: *const tuple_CopyableAny_CopyableAny) -> *const tuple_CopyableAny_CopyableAny {
    __p
}

#[inline]
pub unsafe fn __to_address_const_tuple_CopyableAny(__p: *const tuple_CopyableAny) -> *const tuple_CopyableAny { __p }

#[inline]
pub unsafe fn __to_address_f040(__p: *const tuple_b38f) -> *const tuple_b38f { __p }

#[inline]
pub unsafe fn __to_address_e6c7(__p: *const tuple_1705) -> *const tuple_1705 { __p }

#[inline]
pub unsafe fn __to_address_773c(__p: *const tuple_c20e) -> *const tuple_c20e { __p }

#[inline]
pub unsafe fn __to_address_20dd(__p: *const tuple_5abf) -> *const tuple_5abf { __p }

#[inline]
pub unsafe fn __to_address_be23(__p: *const tuple_8723) -> *const tuple_8723 { __p }

#[inline]
pub unsafe fn __to_address_c131(__p: *const tuple_59c5) -> *const tuple_59c5 { __p }

#[inline]
pub unsafe fn __to_address_f79d(__p: *const tuple_cefd) -> *const tuple_cefd { __p }

#[inline]
pub unsafe fn __to_address_2139(__p: *const tuple_225c) -> *const tuple_225c { __p }

#[inline]
pub unsafe fn __to_address_c38c(__p: *const tuple_292b) -> *const tuple_292b { __p }

#[inline]
pub unsafe fn __to_address_ccf9(
    __p: *const tuple_ElementOfImplCorpusType_u8,
) -> *const tuple_ElementOfImplCorpusType_u8 {
    __p
}

#[inline]
pub unsafe fn __to_address_d3a8(__p: *const tuple_ElementOfImplCorpusType) -> *const tuple_ElementOfImplCorpusType {
    __p
}

#[inline]
pub unsafe fn __to_address_88a8(
    __p: *const tuple_ASTNode_CopyableAny_CopyableAny,
) -> *const tuple_ASTNode_CopyableAny_CopyableAny {
    __p
}

#[inline]
pub unsafe fn __to_address_const_tuple_i32_i32_tuple_i32(
    __p: *const tuple_i32_i32_tuple_i32,
) -> *const tuple_i32_i32_tuple_i32 {
    __p
}

#[inline]
pub unsafe fn __to_address_d809(__p: *const tuple_i32_i32_vector_u8_bool) -> *const tuple_i32_i32_vector_u8_bool { __p }

#[inline]
pub unsafe fn __to_address_const_tuple_i32_i32_vector_u8(
    __p: *const tuple_i32_i32_vector_u8,
) -> *const tuple_i32_i32_vector_u8 {
    __p
}

#[inline]
pub unsafe fn __to_address_const_tuple_i32(__p: *const tuple_i32) -> *const tuple_i32 { __p }

#[inline]
pub unsafe fn __to_address_const_tuple_array_i32_4(__p: *const tuple_array_i32_4) -> *const tuple_array_i32_4 { __p }

#[inline]
pub unsafe fn __to_address_const_tuple_list_CopyableAny(
    __p: *const tuple_list_CopyableAny,
) -> *const tuple_list_CopyableAny {
    __p
}

#[inline]
pub unsafe fn __to_address_const_tuple_list_i32_list_i32(
    __p: *const tuple_list_i32_list_i32,
) -> *const tuple_list_i32_list_i32 {
    __p
}

#[inline]
pub unsafe fn __to_address_c09f(__p: *const tuple_fff1) -> *const tuple_fff1 { __p }

#[inline]
pub unsafe fn __to_address_4512(
    __p: *const tuple_list_tuple_string_CopyableAny,
) -> *const tuple_list_tuple_string_CopyableAny {
    __p
}

#[inline]
pub unsafe fn __to_address_d6f5(__p: *const tuple_4b37) -> *const tuple_4b37 { __p }

#[inline]
pub unsafe fn __to_address_44e2(__p: *const tuple_7018) -> *const tuple_7018 { __p }

#[inline]
pub unsafe fn __to_address_c63e(__p: *const tuple_a178) -> *const tuple_a178 { __p }

#[inline]
pub unsafe fn __to_address_846e(__p: *const tuple_5bd2) -> *const tuple_5bd2 { __p }

#[inline]
pub unsafe fn __to_address_8af4(__p: *const tuple_44cc) -> *const tuple_44cc { __p }

#[inline]
pub unsafe fn __to_address_const_tuple_string_CopyableAny(
    __p: *const tuple_string_CopyableAny,
) -> *const tuple_string_CopyableAny {
    __p
}

#[inline]
pub unsafe fn __to_address_const_tuple_string_string(__p: *const tuple_string_string) -> *const tuple_string_string {
    __p
}

#[inline]
pub unsafe fn __to_address_const_tuple_string(__p: *const tuple_string) -> *const tuple_string { __p }

#[inline]
pub unsafe fn __to_address_12db(__p: *const tuple_8356) -> *const tuple_8356 { __p }

#[inline]
pub unsafe fn __to_address_const_tuple_tuple_CopyableAny(
    __p: *const tuple_tuple_CopyableAny,
) -> *const tuple_tuple_CopyableAny {
    __p
}

#[inline]
pub unsafe fn __to_address_9732(
    __p: *const tuple_tuple_ElementOfImplCorpusType,
) -> *const tuple_tuple_ElementOfImplCorpusType {
    __p
}

#[inline]
pub unsafe fn __to_address_1519(__p: *const tuple_59d1) -> *const tuple_59d1 { __p }

#[inline]
pub unsafe fn __to_address_4f6e(__p: *const tuple_07ea) -> *const tuple_07ea { __p }

#[inline]
pub unsafe fn __to_address_5ac9(__p: *const tuple_e895) -> *const tuple_e895 { __p }

#[inline]
pub unsafe fn __to_address_d7cf(__p: *const tuple_7caf) -> *const tuple_7caf { __p }

#[inline]
pub unsafe fn __to_address_ab60(__p: *const tuple_8365) -> *const tuple_8365 { __p }

#[inline]
pub unsafe fn __to_address_e9da(__p: *const tuple_d73d) -> *const tuple_d73d { __p }

#[inline]
pub unsafe fn __to_address_3181(__p: *const tuple_f893) -> *const tuple_f893 { __p }

#[inline]
pub unsafe fn __to_address_const_tuple_variant_Flag_Flag(
    __p: *const tuple_variant_Flag_Flag,
) -> *const tuple_variant_Flag_Flag {
    __p
}

#[inline]
pub unsafe fn __to_address_const_tuple_vector_i32_i32(__p: *const tuple_vector_i32_i32) -> *const tuple_vector_i32_i32 {
    __p
}

#[inline]
pub unsafe fn __to_address_387a(
    __p: *const tuple_u8_ElementOfImplCorpusType,
) -> *const tuple_u8_ElementOfImplCorpusType {
    __p
}

#[inline]
pub unsafe fn __to_address_const_tuple_u32(__p: *const tuple_u32) -> *const tuple_u32 { __p }

#[inline]
pub unsafe fn __to_address_2f63(
    __p: *const variant_i8_ElementOfImplCorpusType,
) -> *const variant_i8_ElementOfImplCorpusType {
    __p
}

#[inline]
pub unsafe fn __to_address_9898(__p: *const variant_CopyableAny_dc04) -> *const variant_CopyableAny_dc04 { __p }

#[inline]
pub unsafe fn __to_address_3d91(__p: *const variant_CopyableAny_f486) -> *const variant_CopyableAny_f486 { __p }

#[inline]
pub unsafe fn __to_address_461d(__p: *const variant_ede0) -> *const variant_ede0 { __p }

#[inline]
pub unsafe fn __to_address_8cf2(
    __p: *const variant_ElementOfImplCorpusType_i32,
) -> *const variant_ElementOfImplCorpusType_i32 {
    __p
}

#[inline]
pub unsafe fn __to_address_78bd(__p: *const variant_d3fa) -> *const variant_d3fa { __p }

#[inline]
pub unsafe fn __to_address_213f(__p: *const variant_e1d0) -> *const variant_e1d0 { __p }

#[inline]
pub unsafe fn __to_address_e57f(
    __p: *const variant_ElementOfImplCorpusType_u32,
) -> *const variant_ElementOfImplCorpusType_u32 {
    __p
}

#[inline]
pub unsafe fn __to_address_bf7f(__p: *const variant_09ab) -> *const variant_09ab { __p }

#[inline]
pub unsafe fn __to_address_be17(__p: *const variant_00fe) -> *const variant_00fe { __p }

#[inline]
pub unsafe fn __to_address_1405(__p: *const variant_37e9) -> *const variant_37e9 { __p }

#[inline]
pub unsafe fn __to_address_9aef(__p: *const variant_1f78) -> *const variant_1f78 { __p }

#[inline]
pub unsafe fn __to_address_const_variant_Flag_Flag(__p: *const variant_Flag_Flag) -> *const variant_Flag_Flag { __p }

#[inline]
pub unsafe fn __to_address_const_vector_Edge(__p: *const vector_Edge) -> *const vector_Edge { __p }

#[inline]
pub unsafe fn __to_address_const_vector_i32(__p: *const vector_i32) -> *const vector_i32 { __p }

#[inline]
pub unsafe fn __to_address_const_vector_string(__p: *const vector_string) -> *const vector_string { __p }

#[inline]
pub unsafe fn __to_address_const_Matcher_Node_ptr(__p: *const Matcher_Node_ptr) -> *const Matcher_Node_ptr { __p }

#[inline]
pub unsafe fn __to_address_d6fb(__p: *mut *const MatcherDescriberInterface) -> *mut *const MatcherDescriberInterface {
    __p
}

#[inline]
pub unsafe fn __to_address_const_TestInfo_ptr(__p: *mut *const TestInfo) -> *mut *const TestInfo { __p }

#[inline]
pub unsafe fn __to_address_const_DefaultExportKind(__p: *const DefaultExportKind) -> *const DefaultExportKind { __p }

#[inline]
pub unsafe fn __to_address_const_DriverActionKind(__p: *const DriverActionKind) -> *const DriverActionKind { __p }

#[inline]
pub unsafe fn __to_address_const_EdgeKind(__p: *const EdgeKind) -> *const EdgeKind { __p }

#[inline]
pub unsafe fn __to_address_const_OpKind(__p: *const OpKind) -> *const OpKind { __p }

#[inline]
pub unsafe fn __to_address_const_SyntheticModuleKind(__p: *const SyntheticModuleKind) -> *const SyntheticModuleKind {
    __p
}

#[inline]
pub unsafe fn __to_address_const_ThenSettleKind(__p: *const ThenSettleKind) -> *const ThenSettleKind { __p }

#[inline]
pub unsafe fn __to_address_const_WrapperKind(__p: *const WrapperKind) -> *const WrapperKind { __p }

#[inline]
pub unsafe fn __to_address_const_Local_String_(__p: *const Local_String_) -> *const Local_String_ { __p }

#[inline]
pub unsafe fn __to_address_const_Chunk(
    __p: *const ScriptCompiler_FlexibleExternalSourceStream_Chunk,
) -> *const ScriptCompiler_FlexibleExternalSourceStream_Chunk {
    __p
}

#[inline]
pub unsafe fn __to_address_const_NonTrivial_i32(__p: *const NonTrivial_i32) -> *const NonTrivial_i32 { __p }

#[inline]
pub unsafe fn __to_address_const_PrecomputedFixed(__p: *const PrecomputedFixed) -> *const PrecomputedFixed { __p }

#[inline]
pub unsafe fn __to_address_const_PrecomputedPrecision(__p: *const PrecomputedPrecision) -> *const PrecomputedPrecision {
    __p
}

#[inline]
pub unsafe fn __to_address_const_PrecomputedShortest(__p: *const PrecomputedShortest) -> *const PrecomputedShortest {
    __p
}

#[inline]
pub unsafe fn __to_address_const_SharedFlag(__p: *const SharedFlag) -> *const SharedFlag { __p }

#[inline]
pub unsafe fn __to_address_const_TestClass1(__p: *const TestClass1) -> *const TestClass1 { __p }

#[inline]
pub unsafe fn __to_address_const_ScopeType(__p: *const ScopeIterator_ScopeType) -> *const ScopeIterator_ScopeType {
    __p
}

#[inline]
pub unsafe fn __to_address_const_ObjectRequest(
    __p: *const InnerPointerResolutionTest_ObjectRequest,
) -> *const InnerPointerResolutionTest_ObjectRequest {
    __p
}

#[inline]
pub unsafe fn __to_address_const_SnapshotScopeId(__p: *const SnapshotScopeId) -> *const SnapshotScopeId { __p }

#[inline]
pub unsafe fn __to_address_6c81(__p: *mut *const SnapshotSourceScopeData) -> *mut *const SnapshotSourceScopeData { __p }

#[inline]
pub unsafe fn __to_address_const_FlagAndName(__p: *const FlagAndName) -> *const FlagAndName { __p }

#[inline]
pub unsafe fn __to_address_const_Float32(__p: *const Float32) -> *const Float32 { __p }

#[inline]
pub unsafe fn __to_address_const_Handle_JSArray(__p: *const Handle_JSArray) -> *const Handle_JSArray { __p }

#[inline]
pub unsafe fn __to_address_const_HeapGraphEdge_ptr(__p: *mut *const HeapGraphEdge) -> *mut *const HeapGraphEdge { __p }

#[inline]
pub unsafe fn __to_address_const_MicrotaskQueueTestConfig(
    __p: *const MicrotaskQueueTestConfig,
) -> *const MicrotaskQueueTestConfig {
    __p
}

#[inline]
pub unsafe fn __to_address_const_NumberFormatSpan(__p: *const NumberFormatSpan) -> *const NumberFormatSpan { __p }

#[inline]
pub unsafe fn __to_address_const_FunctionId(__p: *const Runtime_FunctionId) -> *const Runtime_FunctionId { __p }

#[inline]
pub unsafe fn __to_address_const_Simd128(__p: *const Simd128) -> *const Simd128 { __p }

#[inline]
pub unsafe fn __to_address_const_Tagged_Object(__p: *const Tagged_Object) -> *const Tagged_Object { __p }

#[inline]
pub unsafe fn __to_address_const_ParameterType(__p: *const ParameterType) -> *const ParameterType { __p }

#[inline]
pub unsafe fn __to_address_const_AllocatedOperand(__p: *const AllocatedOperand) -> *const AllocatedOperand { __p }

#[inline]
pub unsafe fn __to_address_const_ConstantOperand(__p: *const ConstantOperand) -> *const ConstantOperand { __p }

#[inline]
pub unsafe fn __to_address_const_ElementAccess(__p: *const ElementAccess) -> *const ElementAccess { __p }

#[inline]
pub unsafe fn __to_address_const_InstructionOperand(__p: *const InstructionOperand) -> *const InstructionOperand { __p }

#[inline]
pub unsafe fn __to_address_const_Operator_ptr(__p: *mut *const Operator) -> *mut *const Operator { __p }

#[inline]
pub unsafe fn __to_address_const_WriteBarrierKind(__p: *const WriteBarrierKind) -> *const WriteBarrierKind { __p }

#[inline]
pub unsafe fn __Cr___to_address_const_SharedOperator_SharedOperator_ptr_141_6c04f(
    __p: *const SharedOperator,
) -> *const SharedOperator {
    __p
}

#[inline]
pub unsafe fn __Cr___to_address_const_SharedOperator_SharedOperator_ptr_141_583ba(
    __p: *const crate::test_::unittests::compiler::js_operator_unittest::SharedOperator,
) -> *const crate::test_::unittests::compiler::js_operator_unittest::SharedOperator {
    __p
}

#[inline]
pub unsafe fn __to_address_const_PureOperator(__p: *const PureOperator) -> *const PureOperator { __p }

#[inline]
pub unsafe fn __to_address_const_BinaryOperation(__p: *const BinaryOperation) -> *const BinaryOperation { __p }

#[inline]
pub unsafe fn __to_address_const_LoadWithToInt64Extension(
    __p: *const LoadWithToInt64Extension,
) -> *const LoadWithToInt64Extension {
    __p
}

#[inline]
pub unsafe fn __to_address_const_MachInst2(__p: *const MachInst2) -> *const MachInst2 { __p }

#[inline]
pub unsafe fn __to_address_const_MemoryAccess(__p: *const MemoryAccess) -> *const MemoryAccess { __p }

#[inline]
pub unsafe fn __to_address_const_AddOrSub128(__p: *const AddOrSub128) -> *const AddOrSub128 { __p }

#[inline]
pub unsafe fn __to_address_const_ArchShuffle(__p: *const ArchShuffle) -> *const ArchShuffle { __p }

#[inline]
pub unsafe fn __to_address_const_BoundedLoop(__p: *const BoundedLoop) -> *const BoundedLoop { __p }

#[inline]
pub unsafe fn __to_address_const_BoundedPartialLoop(__p: *const BoundedPartialLoop) -> *const BoundedPartialLoop { __p }

#[inline]
pub unsafe fn __to_address_const_Float32Type(__p: *const Float32Type) -> *const Float32Type { __p }

#[inline]
pub unsafe fn __to_address_const_Float64Type(__p: *const Float64Type) -> *const Float64Type { __p }

#[inline]
pub unsafe fn __to_address_const_OverflowBinopOp(__p: *const OverflowBinopOp) -> *const OverflowBinopOp { __p }

#[inline]
pub unsafe fn __to_address_const_ShuffleWithZeroInput(__p: *const ShuffleWithZeroInput) -> *const ShuffleWithZeroInput {
    __p
}

#[inline]
pub unsafe fn __Cr___to_address_const_Snapshot_Snapshot_ptr_141_c5e70(
    __p: *const SnapshotTable_bool_KeyData_Snapshot,
) -> *const SnapshotTable_bool_KeyData_Snapshot {
    __p
}

#[inline]
pub unsafe fn __Cr___to_address_const_Snapshot_Snapshot_ptr_141_f8e30(
    __p: *const SnapshotTable_i32_Snapshot,
) -> *const SnapshotTable_i32_Snapshot {
    __p
}

#[inline]
pub unsafe fn __to_address_const_SwizzleConstants(__p: *const SwizzleConstants) -> *const SwizzleConstants { __p }

#[inline]
pub unsafe fn __to_address_const_V_Word32(__p: *const V_Word32) -> *const V_Word32 { __p }

#[inline]
pub unsafe fn __to_address_const_Word32Type(__p: *const Word32Type) -> *const Word32Type { __p }

#[inline]
pub unsafe fn __to_address_const_Word64Type(__p: *const Word64Type) -> *const Word64Type { __p }

#[inline]
pub unsafe fn __to_address_const_TestCaseData(__p: *const TestCaseData) -> *const TestCaseData { __p }

#[inline]
pub unsafe fn __to_address_const_Flag(__p: *const Flag) -> *const Flag { __p }

#[inline]
pub unsafe fn __to_address_const_BreakPoint(__p: *const BreakHandler_BreakPoint) -> *const BreakHandler_BreakPoint {
    __p
}

#[inline]
pub unsafe fn __to_address_const_BreakpointValues(
    __p: *const CollectValuesBreakHandler_BreakpointValues,
) -> *const CollectValuesBreakHandler_BreakpointValues {
    __p
}

#[inline]
pub unsafe fn __to_address_const_DebugSideTableEntry(__p: *const DebugSideTableEntry) -> *const DebugSideTableEntry {
    __p
}

#[inline]
pub unsafe fn __to_address_const_AddressType(__p: *const AddressType) -> *const AddressType { __p }

#[inline]
pub unsafe fn __to_address_const_CompileType(__p: *const CompileType) -> *const CompileType { __p }

#[inline]
pub unsafe fn __to_address_const_FMOperation_f64(__p: *const FMOperation_f64) -> *const FMOperation_f64 { __p }

#[inline]
pub unsafe fn __to_address_const_FMOperation_f32(__p: *const FMOperation_f32) -> *const FMOperation_f32 { __p }

#[inline]
pub unsafe fn __to_address_const_FuzzExtMulPairwiseTree(
    __p: *const FuzzExtMulPairwiseTree,
) -> *const FuzzExtMulPairwiseTree {
    __p
}

#[inline]
pub unsafe fn __to_address_const_GenericKind(__p: *const GenericKind) -> *const GenericKind { __p }

#[inline]
pub unsafe fn __to_address_const_Nullability(__p: *const Nullability) -> *const Nullability { __p }

#[inline]
pub unsafe fn __to_address_const_TrapHandlerStyle(__p: *const TrapHandlerStyle) -> *const TrapHandlerStyle { __p }

#[inline]
pub unsafe fn __to_address_const_WasmOpcode(__p: *const WasmOpcode) -> *const WasmOpcode { __p }

#[inline]
pub unsafe fn __to_address_const_WasmValue(__p: *const WasmValue) -> *const WasmValue { __p }

#[inline]
pub unsafe fn __to_address_const_FieldType(__p: *const FieldType) -> *const FieldType { __p }

#[inline]
pub unsafe fn __to_address_const_RecursionGroup(__p: *const RecursionGroup) -> *const RecursionGroup { __p }

#[inline]
pub unsafe fn __to_address_const_SubType_ptr(__p: *mut *const SubType) -> *mut *const SubType { __p }

#[inline]
pub unsafe fn __to_address_const_SubType(__p: *const SubType) -> *const SubType { __p }

#[inline]
pub unsafe fn __to_address_const_ValType(__p: *const ValType) -> *const ValType { __p }

#[inline]
pub unsafe fn __to_address_const_FMOperation(__p: *const FMOperation) -> *const FMOperation { __p }

#[inline]
pub unsafe fn __Cr___to_address_const_void_ptr_void_ptr_ptr_141_266e5(
    __p: *mut *const rt::c_void,
) -> *mut *const rt::c_void {
    __p
}

#[inline]
pub unsafe fn __to_address_CustomSpaceIndex(__p: *mut CustomSpaceIndex) -> *mut CustomSpaceIndex { __p }

#[inline]
pub unsafe fn __to_address_Block(__p: *mut Block) -> *mut Block { __p }

#[inline]
pub unsafe fn __to_address_Allocation(
    __p: *mut TestAllocationSampler_Allocation,
) -> *mut TestAllocationSampler_Allocation {
    __p
}

#[inline]
pub unsafe fn __to_address_b720(
    __p: *mut BasicCrossThreadPersistent_GCed_69a7,
) -> *mut BasicCrossThreadPersistent_GCed_69a7 {
    __p
}

#[inline]
pub unsafe fn __to_address_8bcf(
    __p: *mut BasicCrossThreadPersistent_GCed_e4e9,
) -> *mut BasicCrossThreadPersistent_GCed_e4e9 {
    __p
}

#[inline]
pub unsafe fn __to_address_2495(__p: *mut BasicMember_GCed_50b4) -> *mut BasicMember_GCed_50b4 { __p }

#[inline]
pub unsafe fn __to_address_8f10(
    __p: *mut internal_BasicPersistent_GCed_StrongPersistentPolicy_cfae4,
) -> *mut internal_BasicPersistent_GCed_StrongPersistentPolicy_cfae4 {
    __p
}

#[inline]
pub unsafe fn __to_address_5dea(
    __p: *mut internal_BasicPersistent_GCed_WeakPersistentPolicy_648e9,
) -> *mut internal_BasicPersistent_GCed_WeakPersistentPolicy_648e9 {
    __p
}

#[inline]
pub unsafe fn __to_address_78ee(__p: *mut BasicPersistent_GCed_131072_161b) -> *mut BasicPersistent_GCed_131072_161b {
    __p
}

#[inline]
pub unsafe fn __to_address_8743(
    __p: *mut BasicPersistent_GCed_240_StrongPersistentPolicy,
) -> *mut BasicPersistent_GCed_240_StrongPersistentPolicy {
    __p
}

#[inline]
pub unsafe fn __to_address_7488(
    __p: *mut BasicPersistent_GCed_8_StrongPersistentPolicy,
) -> *mut BasicPersistent_GCed_8_StrongPersistentPolicy {
    __p
}

#[inline]
pub unsafe fn __to_address_4859(__p: *mut BasicPersistent_EphemeronKey_9f7d) -> *mut BasicPersistent_EphemeronKey_9f7d {
    __p
}

#[inline]
pub unsafe fn __to_address_const_HeapBase_ptr(__p: *const *mut HeapBase) -> *const *mut HeapBase { __p }

#[inline]
pub unsafe fn __to_address_HeapObjectHeader_ptr(__p: *mut *mut HeapObjectHeader) -> *mut *mut HeapObjectHeader { __p }

#[inline]
pub unsafe fn __to_address_CopyableAny(__p: *mut CopyableAny) -> *mut CopyableAny { __p }

#[inline]
pub unsafe fn __to_address_DictionaryEntry_string(__p: *mut DictionaryEntry_string) -> *mut DictionaryEntry_string {
    __p
}

#[inline]
pub unsafe fn __to_address_DictionaryEntry_vector_i32(
    __p: *mut DictionaryEntry_vector_i32,
) -> *mut DictionaryEntry_vector_i32 {
    __p
}

#[inline]
pub unsafe fn __to_address_DictionaryEntry_vector_u8(
    __p: *mut DictionaryEntry_vector_u8,
) -> *mut DictionaryEntry_vector_u8 {
    __p
}

#[inline]
pub unsafe fn __to_address_DictionaryEntry_vector_u16(
    __p: *mut DictionaryEntry_vector_u16,
) -> *mut DictionaryEntry_vector_u16 {
    __p
}

#[inline]
pub unsafe fn __to_address_ElementOfImplCorpusType(__p: *mut ElementOfImplCorpusType) -> *mut ElementOfImplCorpusType {
    __p
}

#[inline]
pub unsafe fn __to_address_FilePathAndData(__p: *mut FilePathAndData) -> *mut FilePathAndData { __p }

#[inline]
pub unsafe fn __to_address_FuzzTest_ptr(__p: *mut *mut FuzzTest) -> *mut *mut FuzzTest { __p }

#[inline]
pub unsafe fn __to_address_Input_ptr(__p: *mut *mut FuzzTestFuzzerImpl_Input) -> *mut *mut FuzzTestFuzzerImpl_Input {
    __p
}

#[inline]
pub unsafe fn __to_address_Input(__p: *mut FuzzTestFuzzerImpl_Input) -> *mut FuzzTestFuzzerImpl_Input { __p }

#[inline]
pub unsafe fn __to_address_OldSignalHandler(__p: *mut OldSignalHandler) -> *mut OldSignalHandler { __p }

#[inline]
pub unsafe fn __to_address_Edge(__p: *mut RegexpDFA_Edge) -> *mut RegexpDFA_Edge { __p }

#[inline]
pub unsafe fn __to_address_StateTransition(
    __p: *mut RegexpDFA_State_StateTransition,
) -> *mut RegexpDFA_State_StateTransition {
    __p
}

#[inline]
pub unsafe fn __to_address_State(__p: *mut RegexpDFA_State) -> *mut RegexpDFA_State { __p }

#[inline]
pub unsafe fn __to_address_ASTNode_ptr(__p: *mut *mut ASTNode) -> *mut *mut ASTNode { __p }

#[inline]
pub unsafe fn __to_address_ASTNode(__p: *mut ASTNode) -> *mut ASTNode { __p }

#[inline]
pub unsafe fn __to_address_IRObject(__p: *mut IRObject) -> *mut IRObject { __p }

#[inline]
pub unsafe fn __to_address_i64(__p: *mut i64) -> *mut i64 { __p }

#[inline]
pub unsafe fn __to_address_raw_view(
    __p: *mut Splitter_ByChar_AllowEmpty_string_view_ConvertToContainer_vector_string_view_string_view_call_raw_view,
) -> *mut Splitter_ByChar_AllowEmpty_string_view_ConvertToContainer_vector_string_view_string_view_call_raw_view {
    __p
}

#[inline]
pub unsafe fn __to_address_State_ptr_ptr(__p: *mut *mut *mut DFA_State) -> *mut *mut *mut DFA_State { __p }

#[inline]
pub unsafe fn __to_address_Frame(__p: *mut Frame) -> *mut Frame { __p }

#[inline]
pub unsafe fn __to_address_Job(__p: *mut Job) -> *mut Job { __p }

#[inline]
pub unsafe fn __to_address_Thread_ptr(__p: *mut *mut NFA_Thread) -> *mut *mut NFA_Thread { __p }

#[inline]
pub unsafe fn __to_address_Prefilter_ptr(__p: *mut *mut Prefilter) -> *mut *mut Prefilter { __p }

#[inline]
pub unsafe fn __Cr___to_address_Entry_Entry_ptr_141_6be86(__p: *mut PrefilterTree_Entry) -> *mut PrefilterTree_Entry {
    __p
}

#[inline]
pub unsafe fn __to_address_Inst(__p: *mut Prog_Inst) -> *mut Prog_Inst { __p }

#[inline]
pub unsafe fn __to_address_RE2_ptr(__p: *mut *mut RE2) -> *mut *mut RE2 { __p }

#[inline]
pub unsafe fn __to_address_Regexp_ptr(__p: *mut *mut Regexp) -> *mut *mut Regexp { __p }

#[inline]
pub unsafe fn __to_address_RuneRange(__p: *mut RuneRange) -> *mut RuneRange { __p }

#[inline]
pub unsafe fn __Cr___to_address_IndexValue_IndexValue_ptr_141_2cd21(
    __p: *mut SparseArray_i32_IndexValue,
) -> *mut SparseArray_i32_IndexValue {
    __p
}

#[inline]
pub unsafe fn __Cr___to_address_IndexValue_IndexValue_ptr_141_42699(
    __p: *mut SparseArray_Thread_ptr_IndexValue,
) -> *mut SparseArray_Thread_ptr_IndexValue {
    __p
}

#[inline]
pub unsafe fn __to_address_Splice(__p: *mut Splice) -> *mut Splice { __p }

#[inline]
pub unsafe fn __to_address_WalkState_bool_ptr(__p: *mut *mut WalkState_bool) -> *mut *mut WalkState_bool { __p }

#[inline]
pub unsafe fn __to_address_WalkState_i32_ptr(__p: *mut *mut WalkState_i32) -> *mut *mut WalkState_i32 { __p }

#[inline]
pub unsafe fn __to_address_WalkState_Frag_ptr(__p: *mut *mut WalkState_Frag) -> *mut *mut WalkState_Frag { __p }

#[inline]
pub unsafe fn __to_address_WalkState_Info_ptr_ptr(__p: *mut *mut WalkState_Info_ptr) -> *mut *mut WalkState_Info_ptr {
    __p
}

#[inline]
pub unsafe fn __to_address_WalkState_Regexp_ptr_ptr(
    __p: *mut *mut WalkState_Regexp_ptr,
) -> *mut *mut WalkState_Regexp_ptr {
    __p
}

#[inline]
pub unsafe fn __to_address_6a74(__p: *mut __hash_node_e83b) -> *mut __hash_node_e83b { __p }

#[inline]
pub unsafe fn __to_address_a825(__p: *mut __hash_node_55b8) -> *mut __hash_node_55b8 { __p }

#[inline]
pub unsafe fn __to_address_bde8(__p: *mut __hash_node_3016) -> *mut __hash_node_3016 { __p }

#[inline]
pub unsafe fn __to_address_e616(__p: *mut __hash_node_7511) -> *mut __hash_node_7511 { __p }

#[inline]
pub unsafe fn __to_address_9070(__p: *mut *mut __hash_node_base_a077) -> *mut *mut __hash_node_base_a077 { __p }

#[inline]
pub unsafe fn __to_address_8cee(__p: *mut *mut __hash_node_base_f664) -> *mut *mut __hash_node_base_f664 { __p }

#[inline]
pub unsafe fn __to_address_15b5(__p: *mut *mut __hash_node_base_5ed9) -> *mut *mut __hash_node_base_5ed9 { __p }

#[inline]
pub unsafe fn __to_address_d84c(__p: *mut *mut __hash_node_base_ff68) -> *mut *mut __hash_node_base_ff68 { __p }

#[inline]
pub unsafe fn __to_address_fcf2(__p: *mut *mut __hash_node_base_5e66) -> *mut *mut __hash_node_base_5e66 { __p }

#[inline]
pub unsafe fn __to_address_5642(__p: *mut *mut __hash_node_base_1b82) -> *mut *mut __hash_node_base_1b82 { __p }

#[inline]
pub unsafe fn __to_address_8d40(__p: *mut *mut __hash_node_base_0efd) -> *mut *mut __hash_node_base_0efd { __p }

#[inline]
pub unsafe fn __to_address_27d5(__p: *mut *mut __hash_node_base_6bce) -> *mut *mut __hash_node_base_6bce { __p }

#[inline]
pub unsafe fn __to_address_426a(__p: *mut *mut __hash_node_base_5825) -> *mut *mut __hash_node_base_5825 { __p }

#[inline]
pub unsafe fn __to_address_f5e8(__p: *mut *mut __hash_node_base_4205) -> *mut *mut __hash_node_base_4205 { __p }

#[inline]
pub unsafe fn __to_address_711f(__p: *mut *mut __hash_node_base_b491) -> *mut *mut __hash_node_base_b491 { __p }

#[inline]
pub unsafe fn __to_address_d06e(__p: *mut *mut __hash_node_base_8d7a) -> *mut *mut __hash_node_base_8d7a { __p }

#[inline]
pub unsafe fn __to_address_a94c(__p: *mut *mut __hash_node_base_f396) -> *mut *mut __hash_node_base_f396 { __p }

#[inline]
pub unsafe fn __to_address_9d83(
    __p: *mut __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_c877b,
) -> *mut __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_c877b {
    __p
}

#[inline]
pub unsafe fn __to_address_cac7(
    __p: *mut __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_455e2,
) -> *mut __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_455e2 {
    __p
}

#[inline]
pub unsafe fn __to_address_c8b2(
    __p: *mut __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_87178,
) -> *mut __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_87178 {
    __p
}

#[inline]
pub unsafe fn __to_address_f36f(
    __p: *mut __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_106fe,
) -> *mut __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_106fe {
    __p
}

#[inline]
pub unsafe fn __to_address_86ab(
    __p: *mut __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_475dc,
) -> *mut __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_475dc {
    __p
}

#[inline]
pub unsafe fn __to_address_cd6c(
    __p: *mut __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_092f9,
) -> *mut __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_092f9 {
    __p
}

#[inline]
pub unsafe fn __to_address_2cdc(
    __p: *mut __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_d1715,
) -> *mut __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_d1715 {
    __p
}

#[inline]
pub unsafe fn __to_address_f3e5(
    __p: *mut __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_b77b0,
) -> *mut __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_b77b0 {
    __p
}

#[inline]
pub unsafe fn __to_address_fca1(
    __p: *mut __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_b3e3c,
) -> *mut __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_b3e3c {
    __p
}

#[inline]
pub unsafe fn __to_address_0d70(
    __p: *mut __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_b9779,
) -> *mut __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_b9779 {
    __p
}

#[inline]
pub unsafe fn __to_address_51c1(
    __p: *mut __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_77ca7,
) -> *mut __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_77ca7 {
    __p
}

#[inline]
pub unsafe fn __to_address_6f33(
    __p: *mut __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_3f7df,
) -> *mut __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_3f7df {
    __p
}

#[inline]
pub unsafe fn __to_address_82df(
    __p: *mut __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_494bd,
) -> *mut __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_494bd {
    __p
}

#[inline]
pub unsafe fn __to_address_ac46(
    __p: *mut __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_d4004,
) -> *mut __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_d4004 {
    __p
}

#[inline]
pub unsafe fn __to_address_a3a3(
    __p: *mut __shared_ptr_emplace_tuple_bool_bool_299d,
) -> *mut __shared_ptr_emplace_tuple_bool_bool_299d {
    __p
}

#[inline]
pub unsafe fn __to_address_c836(__p: *mut __shared_ptr_emplace_1b76) -> *mut __shared_ptr_emplace_1b76 { __p }

#[inline]
pub unsafe fn __to_address_51c7(__p: *mut __shared_ptr_emplace_b5db) -> *mut __shared_ptr_emplace_b5db { __p }

#[inline]
pub unsafe fn __to_address_5e5e(__p: *mut __shared_ptr_emplace_4d27) -> *mut __shared_ptr_emplace_4d27 { __p }

#[inline]
pub unsafe fn __to_address_7574(__p: *mut __shared_ptr_emplace_8bbb) -> *mut __shared_ptr_emplace_8bbb { __p }

#[inline]
pub unsafe fn __to_address_0373(__p: *mut __shared_ptr_emplace_f34a) -> *mut __shared_ptr_emplace_f34a { __p }

#[inline]
pub unsafe fn __to_address_7032(__p: *mut __shared_ptr_emplace_33cf) -> *mut __shared_ptr_emplace_33cf { __p }

#[inline]
pub unsafe fn __to_address_e2a4(__p: *mut __shared_ptr_emplace_9193) -> *mut __shared_ptr_emplace_9193 { __p }

#[inline]
pub unsafe fn __to_address_770c(
    __p: *mut __shared_ptr_emplace_OnceAction_fn_61c0,
) -> *mut __shared_ptr_emplace_OnceAction_fn_61c0 {
    __p
}

#[inline]
pub unsafe fn __to_address_badd(
    __p: *mut __shared_ptr_emplace_OnceAction_fn_3e31,
) -> *mut __shared_ptr_emplace_OnceAction_fn_3e31 {
    __p
}

#[inline]
pub unsafe fn __to_address_a6cc(
    __p: *mut __shared_ptr_emplace_OnceAction_fn_6654,
) -> *mut __shared_ptr_emplace_OnceAction_fn_6654 {
    __p
}

#[inline]
pub unsafe fn __to_address_bdfd(
    __p: *mut __shared_ptr_emplace_OnceAction_fn_e0c9,
) -> *mut __shared_ptr_emplace_OnceAction_fn_e0c9 {
    __p
}

#[inline]
pub unsafe fn __to_address_870e(__p: *mut __shared_ptr_emplace_88de) -> *mut __shared_ptr_emplace_88de { __p }

#[inline]
pub unsafe fn __to_address_9f3f(
    __p: *mut __shared_ptr_emplace_OnceAction_fn_1cdc,
) -> *mut __shared_ptr_emplace_OnceAction_fn_1cdc {
    __p
}

#[inline]
pub unsafe fn __to_address_e3c6(
    __p: *mut __shared_ptr_emplace_OnceAction_fn_c866,
) -> *mut __shared_ptr_emplace_OnceAction_fn_c866 {
    __p
}

#[inline]
pub unsafe fn __to_address_ee33(
    __p: *mut __shared_ptr_emplace_OnceAction_fn_d780,
) -> *mut __shared_ptr_emplace_OnceAction_fn_d780 {
    __p
}

#[inline]
pub unsafe fn __to_address_d190(__p: *mut __shared_ptr_emplace_5a6a) -> *mut __shared_ptr_emplace_5a6a { __p }

#[inline]
pub unsafe fn __to_address_80fd(
    __p: *mut __shared_ptr_emplace_OnceAction_fn_1e17,
) -> *mut __shared_ptr_emplace_OnceAction_fn_1e17 {
    __p
}

#[inline]
pub unsafe fn __to_address_4f1f(
    __p: *mut __shared_ptr_emplace_OnceImpl_usize_97bf,
) -> *mut __shared_ptr_emplace_OnceImpl_usize_97bf {
    __p
}

#[inline]
pub unsafe fn __to_address_7311(
    __p: *mut __shared_ptr_emplace_DeleteNative_c9db,
) -> *mut __shared_ptr_emplace_DeleteNative_c9db {
    __p
}

#[inline]
pub unsafe fn __to_address_d993(__p: *mut __shared_ptr_emplace_e102) -> *mut __shared_ptr_emplace_e102 { __p }

#[inline]
pub unsafe fn __to_address_8d04(
    __p: *mut __shared_ptr_emplace_MockTaskRunner_f6a6,
) -> *mut __shared_ptr_emplace_MockTaskRunner_f6a6 {
    __p
}

#[inline]
pub unsafe fn __to_address_c8fb(
    __p: *mut __shared_ptr_emplace_DeleteCounter_22f4,
) -> *mut __shared_ptr_emplace_DeleteCounter_22f4 {
    __p
}

#[inline]
pub unsafe fn __to_address_6586(__p: *mut __shared_ptr_emplace_2e6a) -> *mut __shared_ptr_emplace_2e6a { __p }

#[inline]
pub unsafe fn __to_address_e4de(
    __p: *mut __shared_ptr_emplace_MockTaskRunner_605d,
) -> *mut __shared_ptr_emplace_MockTaskRunner_605d {
    __p
}

#[inline]
pub unsafe fn __to_address_d4e8(
    __p: *mut __shared_ptr_emplace_CompileResolver_b6fb,
) -> *mut __shared_ptr_emplace_CompileResolver_b6fb {
    __p
}

#[inline]
pub unsafe fn __to_address_9bed(
    __p: *mut __shared_ptr_emplace_MockTaskRunner_68a3,
) -> *mut __shared_ptr_emplace_MockTaskRunner_68a3 {
    __p
}

#[inline]
pub unsafe fn __to_address_34ea(
    __p: *mut __shared_ptr_emplace_MockTaskRunner_a44e,
) -> *mut __shared_ptr_emplace_MockTaskRunner_a44e {
    __p
}

#[inline]
pub unsafe fn __to_address_8d45(
    __p: *mut __shared_ptr_emplace_TestResolver_86cc,
) -> *mut __shared_ptr_emplace_TestResolver_86cc {
    __p
}

#[inline]
pub unsafe fn __to_address_6441(
    __p: *mut __shared_ptr_emplace_TestResolver_e693,
) -> *mut __shared_ptr_emplace_TestResolver_e693 {
    __p
}

#[inline]
pub unsafe fn __to_address_d7f5(
    __p: *mut __shared_ptr_emplace_EmptyResolver_1b3a,
) -> *mut __shared_ptr_emplace_EmptyResolver_1b3a {
    __p
}

#[inline]
pub unsafe fn __to_address_3d90(
    __p: *mut __shared_ptr_emplace_MetricsRecorder_be78,
) -> *mut __shared_ptr_emplace_MetricsRecorder_be78 {
    __p
}

#[inline]
pub unsafe fn __to_address_2824(
    __p: *mut __shared_ptr_emplace_TestResolver_8383,
) -> *mut __shared_ptr_emplace_TestResolver_8383 {
    __p
}

#[inline]
pub unsafe fn __to_address_array_f64_8(__p: *mut array_f64_8) -> *mut array_f64_8 { __p }

#[inline]
pub unsafe fn __to_address_array_f32_16(__p: *mut array_f32_16) -> *mut array_f32_16 { __p }

#[inline]
pub unsafe fn __to_address_array_f32_8(__p: *mut array_f32_8) -> *mut array_f32_8 { __p }

#[inline]
pub unsafe fn __to_address_array_i32_4(__p: *mut array_i32_4) -> *mut array_i32_4 { __p }

#[inline]
pub unsafe fn __to_address_array_i16_16(__p: *mut array_i16_16) -> *mut array_i16_16 { __p }

#[inline]
pub unsafe fn __to_address_array_i8_32(__p: *mut array_i8_32) -> *mut array_i8_32 { __p }

#[inline]
pub unsafe fn __to_address_array_u8_16(__p: *mut array_u8_16) -> *mut array_u8_16 { __p }

#[inline]
pub unsafe fn __to_address_array_u8_32(__p: *mut array_u8_32) -> *mut array_u8_32 { __p }

#[inline]
pub unsafe fn __to_address_array_usize_12(__p: *mut array_usize_12) -> *mut array_usize_12 { __p }

#[inline]
pub unsafe fn __to_address_array_usize_4(__p: *mut array_usize_4) -> *mut array_usize_4 { __p }

#[inline]
pub unsafe fn __to_address_array_usize_8(__p: *mut array_usize_8) -> *mut array_usize_8 { __p }

#[inline]
pub unsafe fn __to_address_array_u16_16(__p: *mut array_u16_16) -> *mut array_u16_16 { __p }

#[inline]
pub unsafe fn __to_address_list_CopyableAny(__p: *mut list_CopyableAny) -> *mut list_CopyableAny { __p }

#[inline]
pub unsafe fn __to_address_list_ElementOfImplCorpusType(
    __p: *mut list_ElementOfImplCorpusType,
) -> *mut list_ElementOfImplCorpusType {
    __p
}

#[inline]
pub unsafe fn __to_address_list_i32(__p: *mut list_i32) -> *mut list_i32 { __p }

#[inline]
pub unsafe fn __to_address_list_tuple_i8(__p: *mut list_tuple_i8) -> *mut list_tuple_i8 { __p }

#[inline]
pub unsafe fn __to_address_f766(__p: *mut list_db77) -> *mut list_db77 { __p }

#[inline]
pub unsafe fn __to_address_46df(
    __p: *mut list_tuple_ElementOfImplCorpusType_u8,
) -> *mut list_tuple_ElementOfImplCorpusType_u8 {
    __p
}

#[inline]
pub unsafe fn __to_address_b075(__p: *mut list_6dd3) -> *mut list_6dd3 { __p }

#[inline]
pub unsafe fn __to_address_list_tuple_string_CopyableAny(
    __p: *mut list_tuple_string_CopyableAny,
) -> *mut list_tuple_string_CopyableAny {
    __p
}

#[inline]
pub unsafe fn __to_address_1e71(__p: *mut list_ff33) -> *mut list_ff33 { __p }

#[inline]
pub unsafe fn __to_address_82d3(__p: *mut list_98dd) -> *mut list_98dd { __p }

#[inline]
pub unsafe fn __to_address_cc72(__p: *mut list_c7b7) -> *mut list_c7b7 { __p }

#[inline]
pub unsafe fn __to_address_1841(__p: *mut list_c801) -> *mut list_c801 { __p }

#[inline]
pub unsafe fn __to_address_8c6b(
    __p: *mut list_tuple_u8_ElementOfImplCorpusType,
) -> *mut list_tuple_u8_ElementOfImplCorpusType {
    __p
}

#[inline]
pub unsafe fn __to_address_da29(__p: *mut list_24c3) -> *mut list_24c3 { __p }

#[inline]
pub unsafe fn __to_address_map_i32_i32(__p: *mut map_i32_i32) -> *mut map_i32_i32 { __p }

#[inline]
pub unsafe fn __to_address_map_string_Value(__p: *mut map_string_Value) -> *mut map_string_Value { __p }

#[inline]
pub unsafe fn __to_address_optional_ASTNode(__p: *mut optional_ASTNode) -> *mut optional_ASTNode { __p }

#[inline]
pub unsafe fn __to_address_optional_i32(__p: *mut optional_i32) -> *mut optional_i32 { __p }

#[inline]
pub unsafe fn __to_address_pair_const_i8_ptr_const_i8_ptr(
    __p: *mut pair_const_i8_ptr_const_i8_ptr,
) -> *mut pair_const_i8_ptr_const_i8_ptr {
    __p
}

#[inline]
pub unsafe fn __to_address_pair_const_UseCounterFeature_i32(
    __p: *mut pair_const_UseCounterFeature_i32,
) -> *mut pair_const_UseCounterFeature_i32 {
    __p
}

#[inline]
pub unsafe fn __to_address_pair_HeapObjectHeader_ptr_bool(
    __p: *mut pair_HeapObjectHeader_ptr_bool,
) -> *mut pair_HeapObjectHeader_ptr_bool {
    __p
}

#[inline]
pub unsafe fn __to_address_pair_f64_usize(__p: *mut pair_f64_usize) -> *mut pair_f64_usize { __p }

#[inline]
pub unsafe fn __to_address_c1ad(__p: *mut pair_span_const_u8_9d38) -> *mut pair_span_const_u8_9d38 { __p }

#[inline]
pub unsafe fn __to_address_pair_string_Value(__p: *mut pair_string_Value) -> *mut pair_string_Value { __p }

#[inline]
pub unsafe fn __to_address_pair_string_Regexp_ptr(__p: *mut pair_string_Regexp_ptr) -> *mut pair_string_Regexp_ptr {
    __p
}

#[inline]
pub unsafe fn __to_address_pair_string_usize(__p: *mut pair_string_usize) -> *mut pair_string_usize { __p }

#[inline]
pub unsafe fn __to_address_pair_string_ByteSize(__p: *mut pair_string_ByteSize) -> *mut pair_string_ByteSize { __p }

#[inline]
pub unsafe fn __to_address_pair_vector_i32_vector_i32(
    __p: *mut pair_vector_i32_vector_i32,
) -> *mut pair_vector_i32_vector_i32 {
    __p
}

#[inline]
pub unsafe fn __to_address_643e(__p: *mut pair_3bd7) -> *mut pair_3bd7 { __p }

#[inline]
pub unsafe fn __to_address_pair_u32_string(__p: *mut pair_u32_string) -> *mut pair_u32_string { __p }

#[inline]
pub unsafe fn __to_address_pair_usize_i32(__p: *mut pair_usize_i32) -> *mut pair_usize_i32 { __p }

#[inline]
pub unsafe fn __to_address_50bc(
    __p: *mut pair_LocationOperand_LocationOperand,
) -> *mut pair_LocationOperand_LocationOperand {
    __p
}

#[inline]
pub unsafe fn __to_address_pair_fn_const_void_ptr(__p: *mut pair_fn_const_void_ptr) -> *mut pair_fn_const_void_ptr {
    __p
}

#[inline]
pub unsafe fn __to_address_set_i32(__p: *mut set_i32) -> *mut set_i32 { __p }

#[inline]
pub unsafe fn __Cr___to_address_shared_ptr_TestInfo_shared_ptr_TestInfo_ptr_141_dcb7d(
    __p: *mut __Cr_shared_ptr_TestInfo_32115,
) -> *mut __Cr_shared_ptr_TestInfo_32115 {
    __p
}

#[inline]
pub unsafe fn __Cr___to_address_shared_ptr_TestInfo_shared_ptr_TestInfo_ptr_141_95748(
    __p: *mut __Cr_shared_ptr_TestInfo_48e9b,
) -> *mut __Cr_shared_ptr_TestInfo_48e9b {
    __p
}

#[inline]
pub unsafe fn __Cr___to_address_shared_ptr_TestInfo_shared_ptr_TestInfo_ptr_141_4b4e5(
    __p: *mut __Cr_shared_ptr_TestInfo_a4087,
) -> *mut __Cr_shared_ptr_TestInfo_a4087 {
    __p
}

#[inline]
pub unsafe fn __Cr___to_address_shared_ptr_TestInfo_shared_ptr_TestInfo_ptr_141_143c4(
    __p: *mut __Cr_shared_ptr_TestInfo_ace03,
) -> *mut __Cr_shared_ptr_TestInfo_ace03 {
    __p
}

#[inline]
pub unsafe fn __Cr___to_address_shared_ptr_TestInfo_shared_ptr_TestInfo_ptr_141_4d962(
    __p: *mut __Cr_shared_ptr_TestInfo_e1c50,
) -> *mut __Cr_shared_ptr_TestInfo_e1c50 {
    __p
}

#[inline]
pub unsafe fn __Cr___to_address_shared_ptr_TestInfo_shared_ptr_TestInfo_ptr_141_3d480(
    __p: *mut __Cr_shared_ptr_TestInfo_e090a,
) -> *mut __Cr_shared_ptr_TestInfo_e090a {
    __p
}

#[inline]
pub unsafe fn __Cr___to_address_shared_ptr_TestInfo_shared_ptr_TestInfo_ptr_141_95b9b(
    __p: *mut __Cr_shared_ptr_TestInfo_70141,
) -> *mut __Cr_shared_ptr_TestInfo_70141 {
    __p
}

#[inline]
pub unsafe fn __Cr___to_address_shared_ptr_TestInfo_shared_ptr_TestInfo_ptr_141_9106f(
    __p: *mut __Cr_shared_ptr_TestInfo_d1edd,
) -> *mut __Cr_shared_ptr_TestInfo_d1edd {
    __p
}

#[inline]
pub unsafe fn __Cr___to_address_shared_ptr_TestInfo_shared_ptr_TestInfo_ptr_141_79371(
    __p: *mut __Cr_shared_ptr_TestInfo_dd7a5,
) -> *mut __Cr_shared_ptr_TestInfo_dd7a5 {
    __p
}

#[inline]
pub unsafe fn __Cr___to_address_shared_ptr_TestInfo_shared_ptr_TestInfo_ptr_141_67bf3(
    __p: *mut __Cr_shared_ptr_TestInfo_292c7,
) -> *mut __Cr_shared_ptr_TestInfo_292c7 {
    __p
}

#[inline]
pub unsafe fn __Cr___to_address_shared_ptr_TestInfo_shared_ptr_TestInfo_ptr_141_ebd21(
    __p: *mut __Cr_shared_ptr_TestInfo_b1149,
) -> *mut __Cr_shared_ptr_TestInfo_b1149 {
    __p
}

#[inline]
pub unsafe fn __Cr___to_address_shared_ptr_TestInfo_shared_ptr_TestInfo_ptr_141_bc7f6(
    __p: *mut __Cr_shared_ptr_TestInfo_58c94,
) -> *mut __Cr_shared_ptr_TestInfo_58c94 {
    __p
}

#[inline]
pub unsafe fn __Cr___to_address_shared_ptr_TestInfo_shared_ptr_TestInfo_ptr_141_1d68b(
    __p: *mut __Cr_shared_ptr_TestInfo_47978,
) -> *mut __Cr_shared_ptr_TestInfo_47978 {
    __p
}

#[inline]
pub unsafe fn __Cr___to_address_shared_ptr_TestInfo_shared_ptr_TestInfo_ptr_141_3c706(
    __p: *mut __Cr_shared_ptr_TestInfo_a4fb9,
) -> *mut __Cr_shared_ptr_TestInfo_a4fb9 {
    __p
}

#[inline]
pub unsafe fn __Cr___to_address_shared_ptr_TestInfo_shared_ptr_TestInfo_ptr_141_671d1(
    __p: *mut __Cr_shared_ptr_TestInfo_8fbc1,
) -> *mut __Cr_shared_ptr_TestInfo_8fbc1 {
    __p
}

#[inline]
pub unsafe fn __Cr___to_address_shared_ptr_TestInfo_shared_ptr_TestInfo_ptr_141_aea81(
    __p: *mut __Cr_shared_ptr_TestInfo_acf37,
) -> *mut __Cr_shared_ptr_TestInfo_acf37 {
    __p
}

#[inline]
pub unsafe fn __Cr___to_address_shared_ptr_TestInfo_shared_ptr_TestInfo_ptr_141_ea2c2(
    __p: *mut __Cr_shared_ptr_TestInfo_e733f,
) -> *mut __Cr_shared_ptr_TestInfo_e733f {
    __p
}

#[inline]
pub unsafe fn __Cr___to_address_shared_ptr_TestInfo_shared_ptr_TestInfo_ptr_141_1cc16(
    __p: *mut __Cr_shared_ptr_TestInfo_906d9,
) -> *mut __Cr_shared_ptr_TestInfo_906d9 {
    __p
}

#[inline]
pub unsafe fn __Cr___to_address_shared_ptr_TestInfo_shared_ptr_TestInfo_ptr_141_a1af3(
    __p: *mut __Cr_shared_ptr_TestInfo_36875,
) -> *mut __Cr_shared_ptr_TestInfo_36875 {
    __p
}

#[inline]
pub unsafe fn __Cr___to_address_shared_ptr_TestInfo_shared_ptr_TestInfo_ptr_141_adf5b(
    __p: *mut __Cr_shared_ptr_TestInfo_ac99e,
) -> *mut __Cr_shared_ptr_TestInfo_ac99e {
    __p
}

#[inline]
pub unsafe fn __Cr___to_address_shared_ptr_TestInfo_shared_ptr_TestInfo_ptr_141_47e55(
    __p: *mut __Cr_shared_ptr_TestInfo_d00de,
) -> *mut __Cr_shared_ptr_TestInfo_d00de {
    __p
}

#[inline]
pub unsafe fn __Cr___to_address_shared_ptr_TestInfo_shared_ptr_TestInfo_ptr_141_4bbed(
    __p: *mut __Cr_shared_ptr_TestInfo_03b8b,
) -> *mut __Cr_shared_ptr_TestInfo_03b8b {
    __p
}

#[inline]
pub unsafe fn __Cr___to_address_shared_ptr_TestInfo_shared_ptr_TestInfo_ptr_141_9b9fc(
    __p: *mut __Cr_shared_ptr_TestInfo_f29e3,
) -> *mut __Cr_shared_ptr_TestInfo_f29e3 {
    __p
}

#[inline]
pub unsafe fn __Cr___to_address_shared_ptr_TestInfo_shared_ptr_TestInfo_ptr_141_70b42(
    __p: *mut __Cr_shared_ptr_TestInfo_01db1,
) -> *mut __Cr_shared_ptr_TestInfo_01db1 {
    __p
}

#[inline]
pub unsafe fn __Cr___to_address_shared_ptr_TestInfo_shared_ptr_TestInfo_ptr_141_1116a(
    __p: *mut __Cr_shared_ptr_TestInfo_26190,
) -> *mut __Cr_shared_ptr_TestInfo_26190 {
    __p
}

#[inline]
pub unsafe fn __Cr___to_address_shared_ptr_TestInfo_shared_ptr_TestInfo_ptr_141_30e39(
    __p: *mut __Cr_shared_ptr_TestInfo_99cfa,
) -> *mut __Cr_shared_ptr_TestInfo_99cfa {
    __p
}

#[inline]
pub unsafe fn __Cr___to_address_shared_ptr_TestInfo_shared_ptr_TestInfo_ptr_141_a6bdc(
    __p: *mut __Cr_shared_ptr_TestInfo_9a36f,
) -> *mut __Cr_shared_ptr_TestInfo_9a36f {
    __p
}

#[inline]
pub unsafe fn __Cr___to_address_shared_ptr_TestInfo_shared_ptr_TestInfo_ptr_141_ccec4(
    __p: *mut __Cr_shared_ptr_TestInfo_89a4d,
) -> *mut __Cr_shared_ptr_TestInfo_89a4d {
    __p
}

#[inline]
pub unsafe fn __Cr___to_address_shared_ptr_TestInfo_shared_ptr_TestInfo_ptr_141_160a2(
    __p: *mut __Cr_shared_ptr_TestInfo_22a01,
) -> *mut __Cr_shared_ptr_TestInfo_22a01 {
    __p
}

#[inline]
pub unsafe fn __Cr___to_address_shared_ptr_TestInfo_shared_ptr_TestInfo_ptr_141_adb1a(
    __p: *mut __Cr_shared_ptr_TestInfo_b693c,
) -> *mut __Cr_shared_ptr_TestInfo_b693c {
    __p
}

#[inline]
pub unsafe fn __Cr___to_address_shared_ptr_TestInfo_shared_ptr_TestInfo_ptr_141_afcf9(
    __p: *mut __Cr_shared_ptr_TestInfo_42626,
) -> *mut __Cr_shared_ptr_TestInfo_42626 {
    __p
}

#[inline]
pub unsafe fn __Cr___to_address_shared_ptr_TestInfo_shared_ptr_TestInfo_ptr_141_10185(
    __p: *mut __Cr_shared_ptr_TestInfo_4a05c,
) -> *mut __Cr_shared_ptr_TestInfo_4a05c {
    __p
}

#[inline]
pub unsafe fn __Cr___to_address_shared_ptr_TestInfo_shared_ptr_TestInfo_ptr_141_41313(
    __p: *mut __Cr_shared_ptr_TestInfo_012c5,
) -> *mut __Cr_shared_ptr_TestInfo_012c5 {
    __p
}

#[inline]
pub unsafe fn __to_address_tuple_bool(__p: *mut tuple_bool) -> *mut tuple_bool { __p }

#[inline]
pub unsafe fn __to_address_tuple_i8(__p: *mut tuple_i8) -> *mut tuple_i8 { __p }

#[inline]
pub unsafe fn __to_address_tuple_const_i8_ptr_i32(__p: *mut tuple_const_i8_ptr_i32) -> *mut tuple_const_i8_ptr_i32 {
    __p
}

#[inline]
pub unsafe fn __to_address_tuple_f64(__p: *mut tuple_f64) -> *mut tuple_f64 { __p }

#[inline]
pub unsafe fn __to_address_4b13(__p: *mut tuple_CopyableAny_7dda) -> *mut tuple_CopyableAny_7dda { __p }

#[inline]
pub unsafe fn __to_address_87f1(__p: *mut tuple_CopyableAny_aefe) -> *mut tuple_CopyableAny_aefe { __p }

#[inline]
pub unsafe fn __to_address_tuple_CopyableAny_CopyableAny(
    __p: *mut tuple_CopyableAny_CopyableAny,
) -> *mut tuple_CopyableAny_CopyableAny {
    __p
}

#[inline]
pub unsafe fn __to_address_tuple_CopyableAny(__p: *mut tuple_CopyableAny) -> *mut tuple_CopyableAny { __p }

#[inline]
pub unsafe fn __to_address_928f(__p: *mut tuple_b38f) -> *mut tuple_b38f { __p }

#[inline]
pub unsafe fn __to_address_3b1b(__p: *mut tuple_1705) -> *mut tuple_1705 { __p }

#[inline]
pub unsafe fn __to_address_4a46(__p: *mut tuple_c20e) -> *mut tuple_c20e { __p }

#[inline]
pub unsafe fn __to_address_d7e9(__p: *mut tuple_5abf) -> *mut tuple_5abf { __p }

#[inline]
pub unsafe fn __to_address_a1f4(__p: *mut tuple_8723) -> *mut tuple_8723 { __p }

#[inline]
pub unsafe fn __to_address_7c26(__p: *mut tuple_59c5) -> *mut tuple_59c5 { __p }

#[inline]
pub unsafe fn __to_address_df81(__p: *mut tuple_cefd) -> *mut tuple_cefd { __p }

#[inline]
pub unsafe fn __to_address_f38d(__p: *mut tuple_225c) -> *mut tuple_225c { __p }

#[inline]
pub unsafe fn __to_address_b568(__p: *mut tuple_292b) -> *mut tuple_292b { __p }

#[inline]
pub unsafe fn __to_address_tuple_ElementOfImplCorpusType_u8(
    __p: *mut tuple_ElementOfImplCorpusType_u8,
) -> *mut tuple_ElementOfImplCorpusType_u8 {
    __p
}

#[inline]
pub unsafe fn __to_address_tuple_ElementOfImplCorpusType(
    __p: *mut tuple_ElementOfImplCorpusType,
) -> *mut tuple_ElementOfImplCorpusType {
    __p
}

#[inline]
pub unsafe fn __to_address_1d37(
    __p: *mut tuple_ASTNode_CopyableAny_CopyableAny,
) -> *mut tuple_ASTNode_CopyableAny_CopyableAny {
    __p
}

#[inline]
pub unsafe fn __to_address_tuple_i32_i32_tuple_i32(__p: *mut tuple_i32_i32_tuple_i32) -> *mut tuple_i32_i32_tuple_i32 {
    __p
}

#[inline]
pub unsafe fn __to_address_tuple_i32_i32_vector_u8_bool(
    __p: *mut tuple_i32_i32_vector_u8_bool,
) -> *mut tuple_i32_i32_vector_u8_bool {
    __p
}

#[inline]
pub unsafe fn __to_address_tuple_i32_i32_vector_u8(__p: *mut tuple_i32_i32_vector_u8) -> *mut tuple_i32_i32_vector_u8 {
    __p
}

#[inline]
pub unsafe fn __to_address_tuple_i32(__p: *mut tuple_i32) -> *mut tuple_i32 { __p }

#[inline]
pub unsafe fn __to_address_tuple_array_i32_4(__p: *mut tuple_array_i32_4) -> *mut tuple_array_i32_4 { __p }

#[inline]
pub unsafe fn __to_address_tuple_list_CopyableAny(__p: *mut tuple_list_CopyableAny) -> *mut tuple_list_CopyableAny {
    __p
}

#[inline]
pub unsafe fn __to_address_tuple_list_i32_list_i32(__p: *mut tuple_list_i32_list_i32) -> *mut tuple_list_i32_list_i32 {
    __p
}

#[inline]
pub unsafe fn __to_address_73c7(__p: *mut tuple_fff1) -> *mut tuple_fff1 { __p }

#[inline]
pub unsafe fn __to_address_1d9b(
    __p: *mut tuple_list_tuple_string_CopyableAny,
) -> *mut tuple_list_tuple_string_CopyableAny {
    __p
}

#[inline]
pub unsafe fn __to_address_f526(__p: *mut tuple_4b37) -> *mut tuple_4b37 { __p }

#[inline]
pub unsafe fn __to_address_9387(__p: *mut tuple_7018) -> *mut tuple_7018 { __p }

#[inline]
pub unsafe fn __to_address_dbbd(__p: *mut tuple_a178) -> *mut tuple_a178 { __p }

#[inline]
pub unsafe fn __to_address_50c8(__p: *mut tuple_5bd2) -> *mut tuple_5bd2 { __p }

#[inline]
pub unsafe fn __to_address_de57(__p: *mut tuple_44cc) -> *mut tuple_44cc { __p }

#[inline]
pub unsafe fn __to_address_tuple_set_i32_set_i32(__p: *mut tuple_set_i32_set_i32) -> *mut tuple_set_i32_set_i32 { __p }

#[inline]
pub unsafe fn __to_address_tuple_string_CopyableAny(
    __p: *mut tuple_string_CopyableAny,
) -> *mut tuple_string_CopyableAny {
    __p
}

#[inline]
pub unsafe fn __to_address_tuple_string_string(__p: *mut tuple_string_string) -> *mut tuple_string_string { __p }

#[inline]
pub unsafe fn __to_address_tuple_string_Flags_vector_u8(
    __p: *mut tuple_string_Flags_vector_u8,
) -> *mut tuple_string_Flags_vector_u8 {
    __p
}

#[inline]
pub unsafe fn __to_address_tuple_string_Flags_vector_u16(
    __p: *mut tuple_string_Flags_vector_u16,
) -> *mut tuple_string_Flags_vector_u16 {
    __p
}

#[inline]
pub unsafe fn __to_address_tuple_string(__p: *mut tuple_string) -> *mut tuple_string { __p }

#[inline]
pub unsafe fn __to_address_15ea(__p: *mut tuple_8356) -> *mut tuple_8356 { __p }

#[inline]
pub unsafe fn __to_address_tuple_tuple_CopyableAny(__p: *mut tuple_tuple_CopyableAny) -> *mut tuple_tuple_CopyableAny {
    __p
}

#[inline]
pub unsafe fn __to_address_a88f(
    __p: *mut tuple_tuple_ElementOfImplCorpusType,
) -> *mut tuple_tuple_ElementOfImplCorpusType {
    __p
}

#[inline]
pub unsafe fn __to_address_25e9(__p: *mut tuple_59d1) -> *mut tuple_59d1 { __p }

#[inline]
pub unsafe fn __to_address_9c7b(__p: *mut tuple_07ea) -> *mut tuple_07ea { __p }

#[inline]
pub unsafe fn __to_address_45ff(__p: *mut tuple_e895) -> *mut tuple_e895 { __p }

#[inline]
pub unsafe fn __to_address_7adf(__p: *mut tuple_7caf) -> *mut tuple_7caf { __p }

#[inline]
pub unsafe fn __to_address_1c4f(__p: *mut tuple_8365) -> *mut tuple_8365 { __p }

#[inline]
pub unsafe fn __to_address_96c8(__p: *mut tuple_d73d) -> *mut tuple_d73d { __p }

#[inline]
pub unsafe fn __to_address_ec60(__p: *mut tuple_f893) -> *mut tuple_f893 { __p }

#[inline]
pub unsafe fn __to_address_tuple_variant_Flag_Flag(__p: *mut tuple_variant_Flag_Flag) -> *mut tuple_variant_Flag_Flag {
    __p
}

#[inline]
pub unsafe fn __to_address_tuple_vector_i32_i32(__p: *mut tuple_vector_i32_i32) -> *mut tuple_vector_i32_i32 { __p }

#[inline]
pub unsafe fn __to_address_tuple_vector_Module(__p: *mut tuple_vector_Module) -> *mut tuple_vector_Module { __p }

#[inline]
pub unsafe fn __to_address_tuple_u8_ElementOfImplCorpusType(
    __p: *mut tuple_u8_ElementOfImplCorpusType,
) -> *mut tuple_u8_ElementOfImplCorpusType {
    __p
}

#[inline]
pub unsafe fn __to_address_tuple_u32(__p: *mut tuple_u32) -> *mut tuple_u32 { __p }

#[inline]
pub unsafe fn __to_address_tuple_ModuleGraphSpec(__p: *mut tuple_ModuleGraphSpec) -> *mut tuple_ModuleGraphSpec { __p }

#[inline]
pub unsafe fn __to_address_e0cf(__p: *mut tuple_WasmOpcode_ca5a) -> *mut tuple_WasmOpcode_ca5a { __p }

#[inline]
pub unsafe fn __to_address_unique_ptr_MutexTestThread(
    __p: *mut unique_ptr_MutexTestThread,
) -> *mut unique_ptr_MutexTestThread {
    __p
}

#[inline]
pub unsafe fn __to_address_unique_ptr_u8_array(__p: *mut unique_ptr_u8_array) -> *mut unique_ptr_u8_array { __p }

#[inline]
pub unsafe fn __to_address_unique_ptr_u32(__p: *mut unique_ptr_u32) -> *mut unique_ptr_u32 { __p }

#[inline]
pub unsafe fn __to_address_unique_ptr_DeserializeThread(
    __p: *mut unique_ptr_DeserializeThread,
) -> *mut unique_ptr_DeserializeThread {
    __p
}

#[inline]
pub unsafe fn __to_address_unique_ptr_MergeThread(__p: *mut unique_ptr_MergeThread) -> *mut unique_ptr_MergeThread {
    __p
}

#[inline]
pub unsafe fn __to_address_unique_ptr_CachedData(__p: *mut unique_ptr_CachedData) -> *mut unique_ptr_CachedData { __p }

#[inline]
pub unsafe fn __to_address_unique_ptr_ConsumeCodeCacheTask(
    __p: *mut unique_ptr_ConsumeCodeCacheTask,
) -> *mut unique_ptr_ConsumeCodeCacheTask {
    __p
}

#[inline]
pub unsafe fn __to_address_e802(
    __p: *mut unique_ptr_ConcurrentAllocationThread,
) -> *mut unique_ptr_ConcurrentAllocationThread {
    __p
}

#[inline]
pub unsafe fn __to_address_a7d9(
    __p: *mut unique_ptr_IdentityMapOnClientThread,
) -> *mut unique_ptr_IdentityMapOnClientThread {
    __p
}

#[inline]
pub unsafe fn __to_address_unique_ptr_InfiniteLooperThread(
    __p: *mut unique_ptr_InfiniteLooperThread,
) -> *mut unique_ptr_InfiniteLooperThread {
    __p
}

#[inline]
pub unsafe fn __to_address_acab(__p: *mut unique_ptr_9903) -> *mut unique_ptr_9903 { __p }

#[inline]
pub unsafe fn __to_address_6719(
    __p: *mut unique_ptr_SharedFixedArrayAllocationThread,
) -> *mut unique_ptr_SharedFixedArrayAllocationThread {
    __p
}

#[inline]
pub unsafe fn __to_address_e2ec(__p: *mut unique_ptr_c5fa) -> *mut unique_ptr_c5fa { __p }

#[inline]
pub unsafe fn __to_address_be0f(
    __p: *mut unique_ptr_SharedMapSpaceAllocationThread,
) -> *mut unique_ptr_SharedMapSpaceAllocationThread {
    __p
}

#[inline]
pub unsafe fn __to_address_f949(
    __p: *mut unique_ptr_SharedOldSpaceAllocationThread,
) -> *mut unique_ptr_SharedOldSpaceAllocationThread {
    __p
}

#[inline]
pub unsafe fn __to_address_82ac(__p: *mut unique_ptr_6b6d) -> *mut unique_ptr_6b6d { __p }

#[inline]
pub unsafe fn __to_address_51f9(__p: *mut unique_ptr_c1d7) -> *mut unique_ptr_c1d7 { __p }

#[inline]
pub unsafe fn __to_address_225d(__p: *mut unique_ptr_b3bc) -> *mut unique_ptr_b3bc { __p }

#[inline]
pub unsafe fn __to_address_5d14(__p: *mut unique_ptr_TestingAssemblerBuffer) -> *mut unique_ptr_TestingAssemblerBuffer {
    __p
}

#[inline]
pub unsafe fn __to_address_7c3e(
    __p: *mut unique_ptr_IsolateAllocatingThread,
) -> *mut unique_ptr_IsolateAllocatingThread {
    __p
}

#[inline]
pub unsafe fn __to_address_eff7(
    __p: *mut variant_i8_ElementOfImplCorpusType,
) -> *mut variant_i8_ElementOfImplCorpusType {
    __p
}

#[inline]
pub unsafe fn __to_address_4e9b(__p: *mut variant_CopyableAny_dc04) -> *mut variant_CopyableAny_dc04 { __p }

#[inline]
pub unsafe fn __to_address_4ca7(__p: *mut variant_CopyableAny_f486) -> *mut variant_CopyableAny_f486 { __p }

#[inline]
pub unsafe fn __to_address_9f50(__p: *mut variant_ede0) -> *mut variant_ede0 { __p }

#[inline]
pub unsafe fn __to_address_9af9(
    __p: *mut variant_ElementOfImplCorpusType_i32,
) -> *mut variant_ElementOfImplCorpusType_i32 {
    __p
}

#[inline]
pub unsafe fn __to_address_1a79(__p: *mut variant_d3fa) -> *mut variant_d3fa { __p }

#[inline]
pub unsafe fn __to_address_a8fa(__p: *mut variant_e1d0) -> *mut variant_e1d0 { __p }

#[inline]
pub unsafe fn __to_address_7c9e(
    __p: *mut variant_ElementOfImplCorpusType_u32,
) -> *mut variant_ElementOfImplCorpusType_u32 {
    __p
}

#[inline]
pub unsafe fn __to_address_f346(__p: *mut variant_09ab) -> *mut variant_09ab { __p }

#[inline]
pub unsafe fn __to_address_9434(__p: *mut variant_00fe) -> *mut variant_00fe { __p }

#[inline]
pub unsafe fn __to_address_2ca4(__p: *mut variant_37e9) -> *mut variant_37e9 { __p }

#[inline]
pub unsafe fn __to_address_b1c4(__p: *mut variant_1f78) -> *mut variant_1f78 { __p }

#[inline]
pub unsafe fn __to_address_variant_Flag_Flag(__p: *mut variant_Flag_Flag) -> *mut variant_Flag_Flag { __p }

#[inline]
pub unsafe fn __to_address_ab86(__p: *mut variant_FunctionType_a37b) -> *mut variant_FunctionType_a37b { __p }

#[inline]
pub unsafe fn __to_address_vector_Value(__p: *mut __Cr_vector_Value_e452e) -> *mut __Cr_vector_Value_e452e { __p }

#[inline]
pub unsafe fn __to_address_vector_LastEdgeAndCounter(
    __p: *mut vector_LastEdgeAndCounter,
) -> *mut vector_LastEdgeAndCounter {
    __p
}

#[inline]
pub unsafe fn __to_address_vector_bool(__p: *mut vector_bool) -> *mut vector_bool { __p }

#[inline]
pub unsafe fn __to_address_vector_Edge(__p: *mut vector_Edge) -> *mut vector_Edge { __p }

#[inline]
pub unsafe fn __to_address_vector_string(__p: *mut vector_string) -> *mut vector_string { __p }

#[inline]
pub unsafe fn __to_address_vector_DriverActionSpec(__p: *mut vector_DriverActionSpec) -> *mut vector_DriverActionSpec {
    __p
}

#[inline]
pub unsafe fn __to_address_vector_EdgeSpec(__p: *mut vector_EdgeSpec) -> *mut vector_EdgeSpec { __p }

#[inline]
pub unsafe fn __to_address_vector_SourceModuleSpec(__p: *mut vector_SourceModuleSpec) -> *mut vector_SourceModuleSpec {
    __p
}

#[inline]
pub unsafe fn __to_address_vector_StmtSpec(__p: *mut vector_StmtSpec) -> *mut vector_StmtSpec { __p }

#[inline]
pub unsafe fn __to_address_vector_SyntheticModuleKind(
    __p: *mut vector_SyntheticModuleKind,
) -> *mut vector_SyntheticModuleKind {
    __p
}

#[inline]
pub unsafe fn __to_address_vector_FuzzBinopOp(__p: *mut vector_FuzzBinopOp) -> *mut vector_FuzzBinopOp { __p }

#[inline]
pub unsafe fn __to_address_vector_FieldType(__p: *mut vector_FieldType) -> *mut vector_FieldType { __p }

#[inline]
pub unsafe fn __to_address_vector_Module(__p: *mut vector_Module) -> *mut vector_Module { __p }

#[inline]
pub unsafe fn __to_address_vector_RecursionGroup(__p: *mut vector_RecursionGroup) -> *mut vector_RecursionGroup { __p }

#[inline]
pub unsafe fn __to_address_vector_SubType(__p: *mut vector_SubType) -> *mut vector_SubType { __p }

#[inline]
pub unsafe fn __to_address_vector_ValType(__p: *mut vector_ValType) -> *mut vector_ValType { __p }

#[inline]
pub unsafe fn __to_address_Matcher_i32_ref(__p: *mut Matcher_i32_ref) -> *mut Matcher_i32_ref { __p }

#[inline]
pub unsafe fn __to_address_fbed(__p: *mut Matcher_f37d) -> *mut Matcher_f37d { __p }

#[inline]
pub unsafe fn __to_address_Matcher_string_ref(__p: *mut Matcher_string_ref) -> *mut Matcher_string_ref { __p }

#[inline]
pub unsafe fn __to_address_Matcher_u8_ref(__p: *mut Matcher_u8_ref) -> *mut Matcher_u8_ref { __p }

#[inline]
pub unsafe fn __to_address_Matcher_u32_ref(__p: *mut Matcher_u32_ref) -> *mut Matcher_u32_ref { __p }

#[inline]
pub unsafe fn __to_address_Matcher_u16_ref(__p: *mut Matcher_u16_ref) -> *mut Matcher_u16_ref { __p }

#[inline]
pub unsafe fn __to_address_Matcher_TryAbortResult_ref(
    __p: *mut Matcher_TryAbortResult_ref,
) -> *mut Matcher_TryAbortResult_ref {
    __p
}

#[inline]
pub unsafe fn __to_address_Matcher_BasicBlock_ptr_ref(
    __p: *mut Matcher_BasicBlock_ptr_ref,
) -> *mut Matcher_BasicBlock_ptr_ref {
    __p
}

#[inline]
pub unsafe fn __to_address_Matcher_Node_ptr(__p: *mut Matcher_Node_ptr) -> *mut Matcher_Node_ptr { __p }

#[inline]
pub unsafe fn __to_address_Matcher_Node_ptr_ref(__p: *mut Matcher_Node_ptr_ref) -> *mut Matcher_Node_ptr_ref { __p }

#[inline]
pub unsafe fn __Cr___to_address_InstantiationInfo_InstantiationInfo_ptr_141_e33c5(
    __p: *mut ParameterizedTestSuiteInfo_RandomNumberGeneratorTest_InstantiationInfo,
) -> *mut ParameterizedTestSuiteInfo_RandomNumberGeneratorTest_InstantiationInfo {
    __p
}

#[inline]
pub unsafe fn __Cr___to_address_InstantiationInfo_InstantiationInfo_ptr_141_fd93d(
    __p: *mut ParameterizedTestSuiteInfo_d072_InstantiationInfo,
) -> *mut ParameterizedTestSuiteInfo_d072_InstantiationInfo {
    __p
}

#[inline]
pub unsafe fn __Cr___to_address_InstantiationInfo_InstantiationInfo_ptr_141_09f29(
    __p: *mut ParameterizedTestSuiteInfo_ExperimentalFlagImplicationTest_InstantiationInfo,
) -> *mut ParameterizedTestSuiteInfo_ExperimentalFlagImplicationTest_InstantiationInfo {
    __p
}

#[inline]
pub unsafe fn __Cr___to_address_InstantiationInfo_InstantiationInfo_ptr_141_d5c5a(
    __p: *mut ParameterizedTestSuiteInfo_MicrotaskQueueTest_InstantiationInfo,
) -> *mut ParameterizedTestSuiteInfo_MicrotaskQueueTest_InstantiationInfo {
    __p
}

#[inline]
pub unsafe fn __Cr___to_address_InstantiationInfo_InstantiationInfo_ptr_141_35a74(
    __p: *mut ParameterizedTestSuiteInfo_SlotConstraintTest_InstantiationInfo,
) -> *mut ParameterizedTestSuiteInfo_SlotConstraintTest_InstantiationInfo {
    __p
}

#[inline]
pub unsafe fn __Cr___to_address_InstantiationInfo_InstantiationInfo_ptr_141_a804d(
    __p: *mut ParameterizedTestSuiteInfo_CommonSharedOperatorTest_InstantiationInfo,
) -> *mut ParameterizedTestSuiteInfo_CommonSharedOperatorTest_InstantiationInfo {
    __p
}

#[inline]
pub unsafe fn __Cr___to_address_InstantiationInfo_InstantiationInfo_ptr_141_2f30f(
    __p: *mut ParameterizedTestSuiteInfo_JSSharedOperatorTest_InstantiationInfo,
) -> *mut ParameterizedTestSuiteInfo_JSSharedOperatorTest_InstantiationInfo {
    __p
}

#[inline]
pub unsafe fn __Cr___to_address_InstantiationInfo_InstantiationInfo_ptr_141_d1577(
    __p: *mut ParameterizedTestSuiteInfo_MachineLoadOperatorTest_InstantiationInfo,
) -> *mut ParameterizedTestSuiteInfo_MachineLoadOperatorTest_InstantiationInfo {
    __p
}

#[inline]
pub unsafe fn __Cr___to_address_InstantiationInfo_InstantiationInfo_ptr_141_b420c(
    __p: *mut ParameterizedTestSuiteInfo_MachineStoreOperatorTest_InstantiationInfo,
) -> *mut ParameterizedTestSuiteInfo_MachineStoreOperatorTest_InstantiationInfo {
    __p
}

#[inline]
pub unsafe fn __Cr___to_address_InstantiationInfo_InstantiationInfo_ptr_141_90d40(
    __p: *mut ParameterizedTestSuiteInfo_9591_InstantiationInfo,
) -> *mut ParameterizedTestSuiteInfo_9591_InstantiationInfo {
    __p
}

#[inline]
pub unsafe fn __Cr___to_address_InstantiationInfo_InstantiationInfo_ptr_141_e7a0f(
    __p: *mut ParameterizedTestSuiteInfo_SimplifiedPureOperatorTest_InstantiationInfo,
) -> *mut ParameterizedTestSuiteInfo_SimplifiedPureOperatorTest_InstantiationInfo {
    __p
}

#[inline]
pub unsafe fn __Cr___to_address_InstantiationInfo_InstantiationInfo_ptr_141_e54b3(
    __p: *mut ParameterizedTestSuiteInfo_cc61_InstantiationInfo,
) -> *mut ParameterizedTestSuiteInfo_cc61_InstantiationInfo {
    __p
}

#[inline]
pub unsafe fn __Cr___to_address_InstantiationInfo_InstantiationInfo_ptr_141_bfb2f(
    __p: *mut ParameterizedTestSuiteInfo_1ec9_InstantiationInfo,
) -> *mut ParameterizedTestSuiteInfo_1ec9_InstantiationInfo {
    __p
}

#[inline]
pub unsafe fn __Cr___to_address_InstantiationInfo_InstantiationInfo_ptr_141_8d44b(
    __p: *mut ParameterizedTestSuiteInfo_f291_InstantiationInfo,
) -> *mut ParameterizedTestSuiteInfo_f291_InstantiationInfo {
    __p
}

#[inline]
pub unsafe fn __Cr___to_address_InstantiationInfo_InstantiationInfo_ptr_141_fbaf1(
    __p: *mut ParameterizedTestSuiteInfo_d5b8_InstantiationInfo,
) -> *mut ParameterizedTestSuiteInfo_d5b8_InstantiationInfo {
    __p
}

#[inline]
pub unsafe fn __Cr___to_address_InstantiationInfo_InstantiationInfo_ptr_141_b571f(
    __p: *mut ParameterizedTestSuiteInfo_e542_InstantiationInfo,
) -> *mut ParameterizedTestSuiteInfo_e542_InstantiationInfo {
    __p
}

#[inline]
pub unsafe fn __Cr___to_address_InstantiationInfo_InstantiationInfo_ptr_141_5f34d(
    __p: *mut ParameterizedTestSuiteInfo_6b70_InstantiationInfo,
) -> *mut ParameterizedTestSuiteInfo_6b70_InstantiationInfo {
    __p
}

#[inline]
pub unsafe fn __Cr___to_address_InstantiationInfo_InstantiationInfo_ptr_141_59f2f(
    __p: *mut ParameterizedTestSuiteInfo_a031_InstantiationInfo,
) -> *mut ParameterizedTestSuiteInfo_a031_InstantiationInfo {
    __p
}

#[inline]
pub unsafe fn __Cr___to_address_InstantiationInfo_InstantiationInfo_ptr_141_515ae(
    __p: *mut ParameterizedTestSuiteInfo_35d5_InstantiationInfo,
) -> *mut ParameterizedTestSuiteInfo_35d5_InstantiationInfo {
    __p
}

#[inline]
pub unsafe fn __Cr___to_address_InstantiationInfo_InstantiationInfo_ptr_141_688ea(
    __p: *mut ParameterizedTestSuiteInfo_86e2_InstantiationInfo,
) -> *mut ParameterizedTestSuiteInfo_86e2_InstantiationInfo {
    __p
}

#[inline]
pub unsafe fn __Cr___to_address_InstantiationInfo_InstantiationInfo_ptr_141_7f917(
    __p: *mut ParameterizedTestSuiteInfo_ab71_InstantiationInfo,
) -> *mut ParameterizedTestSuiteInfo_ab71_InstantiationInfo {
    __p
}

#[inline]
pub unsafe fn __Cr___to_address_InstantiationInfo_InstantiationInfo_ptr_141_28f42(
    __p: *mut ParameterizedTestSuiteInfo_6818_InstantiationInfo,
) -> *mut ParameterizedTestSuiteInfo_6818_InstantiationInfo {
    __p
}

#[inline]
pub unsafe fn __Cr___to_address_InstantiationInfo_InstantiationInfo_ptr_141_177e8(
    __p: *mut ParameterizedTestSuiteInfo_ee71_InstantiationInfo,
) -> *mut ParameterizedTestSuiteInfo_ee71_InstantiationInfo {
    __p
}

#[inline]
pub unsafe fn __Cr___to_address_InstantiationInfo_InstantiationInfo_ptr_141_fe2f9(
    __p: *mut ParameterizedTestSuiteInfo_BytecodeGeneratorTest_InstantiationInfo,
) -> *mut ParameterizedTestSuiteInfo_BytecodeGeneratorTest_InstantiationInfo {
    __p
}

#[inline]
pub unsafe fn __Cr___to_address_InstantiationInfo_InstantiationInfo_ptr_141_44cb6(
    __p: *mut ParameterizedTestSuiteInfo_SourcePositionTest_InstantiationInfo,
) -> *mut ParameterizedTestSuiteInfo_SourcePositionTest_InstantiationInfo {
    __p
}

#[inline]
pub unsafe fn __Cr___to_address_InstantiationInfo_InstantiationInfo_ptr_141_03ed2(
    __p: *mut ParameterizedTestSuiteInfo_9090_InstantiationInfo,
) -> *mut ParameterizedTestSuiteInfo_9090_InstantiationInfo {
    __p
}

#[inline]
pub unsafe fn __Cr___to_address_InstantiationInfo_InstantiationInfo_ptr_141_4b489(
    __p: *mut ParameterizedTestSuiteInfo_e22d_InstantiationInfo,
) -> *mut ParameterizedTestSuiteInfo_e22d_InstantiationInfo {
    __p
}

#[inline]
pub unsafe fn __Cr___to_address_InstantiationInfo_InstantiationInfo_ptr_141_7d10e(
    __p: *mut ParameterizedTestSuiteInfo_8d2e_InstantiationInfo,
) -> *mut ParameterizedTestSuiteInfo_8d2e_InstantiationInfo {
    __p
}

#[inline]
pub unsafe fn __Cr___to_address_InstantiationInfo_InstantiationInfo_ptr_141_9c5c3(
    __p: *mut ParameterizedTestSuiteInfo_03b1_InstantiationInfo,
) -> *mut ParameterizedTestSuiteInfo_03b1_InstantiationInfo {
    __p
}

#[inline]
pub unsafe fn __Cr___to_address_InstantiationInfo_InstantiationInfo_ptr_141_6d661(
    __p: *mut ParameterizedTestSuiteInfo_FunctionBodyDecoderTestTable64_InstantiationInfo,
) -> *mut ParameterizedTestSuiteInfo_FunctionBodyDecoderTestTable64_InstantiationInfo {
    __p
}

#[inline]
pub unsafe fn __Cr___to_address_InstantiationInfo_InstantiationInfo_ptr_141_cc4c9(
    __p: *mut ParameterizedTestSuiteInfo_b4c7_InstantiationInfo,
) -> *mut ParameterizedTestSuiteInfo_b4c7_InstantiationInfo {
    __p
}

#[inline]
pub unsafe fn __Cr___to_address_InstantiationInfo_InstantiationInfo_ptr_141_a6556(
    __p: *mut ParameterizedTestSuiteInfo_TrapHandlerTest_InstantiationInfo,
) -> *mut ParameterizedTestSuiteInfo_TrapHandlerTest_InstantiationInfo {
    __p
}

#[inline]
pub unsafe fn __Cr___to_address_InstantiationInfo_InstantiationInfo_ptr_141_ddb94(
    __p: *mut ParameterizedTestSuiteInfo_WasmUseCounterTest_InstantiationInfo,
) -> *mut ParameterizedTestSuiteInfo_WasmUseCounterTest_InstantiationInfo {
    __p
}

#[inline]
pub unsafe fn __to_address_48c2(
    __p: *mut *mut ParameterizedTestSuiteInfoBase,
) -> *mut *mut ParameterizedTestSuiteInfoBase {
    __p
}

#[inline]
pub unsafe fn __to_address_u64(__p: *mut u64) -> *mut u64 { __p }

#[inline]
pub unsafe fn __to_address_DefaultExportKind(__p: *mut DefaultExportKind) -> *mut DefaultExportKind { __p }

#[inline]
pub unsafe fn __to_address_DriverActionKind(__p: *mut DriverActionKind) -> *mut DriverActionKind { __p }

#[inline]
pub unsafe fn __to_address_DriverActionSpec(__p: *mut DriverActionSpec) -> *mut DriverActionSpec { __p }

#[inline]
pub unsafe fn __to_address_EdgeKind(__p: *mut EdgeKind) -> *mut EdgeKind { __p }

#[inline]
pub unsafe fn __to_address_EdgeSpec(__p: *mut EdgeSpec) -> *mut EdgeSpec { __p }

#[inline]
pub unsafe fn __to_address_ModuleGraphSpec(__p: *mut ModuleGraphSpec) -> *mut ModuleGraphSpec { __p }

#[inline]
pub unsafe fn __to_address_OpKind(__p: *mut OpKind) -> *mut OpKind { __p }

#[inline]
pub unsafe fn __to_address_SourceModuleSpec(__p: *mut SourceModuleSpec) -> *mut SourceModuleSpec { __p }

#[inline]
pub unsafe fn __to_address_StmtSpec(__p: *mut StmtSpec) -> *mut StmtSpec { __p }

#[inline]
pub unsafe fn __to_address_SyntheticModuleKind(__p: *mut SyntheticModuleKind) -> *mut SyntheticModuleKind { __p }

#[inline]
pub unsafe fn __to_address_ThenSettleKind(__p: *mut ThenSettleKind) -> *mut ThenSettleKind { __p }

#[inline]
pub unsafe fn __to_address_WrapperKind(__p: *mut WrapperKind) -> *mut WrapperKind { __p }

#[inline]
pub unsafe fn __to_address_Global_Function(__p: *mut Global_Function) -> *mut Global_Function { __p }

#[inline]
pub unsafe fn __to_address_Global_Module(__p: *mut Global_Module) -> *mut Global_Module { __p }

#[inline]
pub unsafe fn __to_address_Isolate_ptr(__p: *mut *mut Isolate) -> *mut *mut Isolate { __p }

#[inline]
pub unsafe fn __to_address_Local_String_(__p: *mut Local_String_) -> *mut Local_String_ { __p }

#[inline]
pub unsafe fn __to_address_TracedReference_Object(__p: *mut TracedReference_Object) -> *mut TracedReference_Object {
    __p
}

#[inline]
pub unsafe fn __to_address_Foo(__p: *mut Foo) -> *mut Foo { __p }

#[inline]
pub unsafe fn __to_address_NonTrivial_i32(__p: *mut NonTrivial_i32) -> *mut NonTrivial_i32 { __p }

#[inline]
pub unsafe fn __to_address_SharedFlag(__p: *mut SharedFlag) -> *mut SharedFlag { __p }

#[inline]
pub unsafe fn __to_address_ThreadId(__p: *mut ThreadId) -> *mut ThreadId { __p }

#[inline]
pub unsafe fn __to_address_TestClass1(__p: *mut TestClass1) -> *mut TestClass1 { __p }

#[inline]
pub unsafe fn __to_address_Location(__p: *mut Location) -> *mut Location { __p }

#[inline]
pub unsafe fn __to_address_ScopeType(__p: *mut ScopeIterator_ScopeType) -> *mut ScopeIterator_ScopeType { __p }

#[inline]
pub unsafe fn __to_address_ObjectRequest(
    __p: *mut InnerPointerResolutionTest_ObjectRequest,
) -> *mut InnerPointerResolutionTest_ObjectRequest {
    __p
}

#[inline]
pub unsafe fn __to_address_SnapshotScopeId(__p: *mut SnapshotScopeId) -> *mut SnapshotScopeId { __p }

#[inline]
pub unsafe fn __to_address_SnapshotSourceScopeData_ptr(
    __p: *mut *mut SnapshotSourceScopeData,
) -> *mut *mut SnapshotSourceScopeData {
    __p
}

#[inline]
pub unsafe fn __to_address_SnapshotSourceScopeData(__p: *mut SnapshotSourceScopeData) -> *mut SnapshotSourceScopeData {
    __p
}

#[inline]
pub unsafe fn __to_address_TracedReferenceWrapper_ptr(
    __p: *mut *mut TracedReferenceWrapper,
) -> *mut *mut TracedReferenceWrapper {
    __p
}

#[inline]
pub unsafe fn __to_address_VariableDefinition(__p: *mut VariableDefinition) -> *mut VariableDefinition { __p }

#[inline]
pub unsafe fn __Cr___to_address_Chunk_Chunk_ptr_141_4289a(__p: *mut Collector_i32_Chunk) -> *mut Collector_i32_Chunk {
    __p
}

#[inline]
pub unsafe fn __to_address_DirectHandleUnchecked_HeapNumber(
    __p: *mut DirectHandleUnchecked_HeapNumber,
) -> *mut DirectHandleUnchecked_HeapNumber {
    __p
}

#[inline]
pub unsafe fn __to_address_DirectHandleUnchecked_JSObject(
    __p: *mut DirectHandleUnchecked_JSObject,
) -> *mut DirectHandleUnchecked_JSObject {
    __p
}

#[inline]
pub unsafe fn __to_address_FeedbackSlot(__p: *mut FeedbackSlot) -> *mut FeedbackSlot { __p }

#[inline]
pub unsafe fn __to_address_FlagAndName(__p: *mut FlagAndName) -> *mut FlagAndName { __p }

#[inline]
pub unsafe fn __to_address_Float32(__p: *mut Float32) -> *mut Float32 { __p }

#[inline]
pub unsafe fn __to_address_Handle_FixedArray(__p: *mut Handle_FixedArray) -> *mut Handle_FixedArray { __p }

#[inline]
pub unsafe fn __to_address_Handle_HeapNumber(__p: *mut Handle_HeapNumber) -> *mut Handle_HeapNumber { __p }

#[inline]
pub unsafe fn __to_address_Handle_JSArray(__p: *mut Handle_JSArray) -> *mut Handle_JSArray { __p }

#[inline]
pub unsafe fn __to_address_Handle_WasmExportedFunction(
    __p: *mut Handle_WasmExportedFunction,
) -> *mut Handle_WasmExportedFunction {
    __p
}

#[inline]
pub unsafe fn __to_address_const_HeapEntry_ptr(__p: *const *mut HeapEntry) -> *const *mut HeapEntry { __p }

#[inline]
pub unsafe fn __to_address_LocalUnchecked_FixedArray(
    __p: *mut LocalUnchecked_FixedArray,
) -> *mut LocalUnchecked_FixedArray {
    __p
}

#[inline]
pub unsafe fn __to_address_MicrotaskQueueTestConfig(
    __p: *mut MicrotaskQueueTestConfig,
) -> *mut MicrotaskQueueTestConfig {
    __p
}

#[inline]
pub unsafe fn __to_address_ParkedThread_ptr(__p: *mut *mut ParkedThread) -> *mut *mut ParkedThread { __p }

#[inline]
pub unsafe fn __to_address_PositionTableEntry(__p: *mut PositionTableEntry) -> *mut PositionTableEntry { __p }

#[inline]
pub unsafe fn __to_address_PropertyDetails(__p: *mut PropertyDetails) -> *mut PropertyDetails { __p }

#[inline]
pub unsafe fn __to_address_Register(__p: *mut Register) -> *mut Register { __p }

#[inline]
pub unsafe fn __to_address_RunningThread_ptr(__p: *mut *mut RunningThread) -> *mut *mut RunningThread { __p }

#[inline]
pub unsafe fn __to_address_FunctionId(__p: *mut Runtime_FunctionId) -> *mut Runtime_FunctionId { __p }

#[inline]
pub unsafe fn __to_address_Segment_ptr(__p: *mut *mut Segment) -> *mut *mut Segment { __p }

#[inline]
pub unsafe fn __to_address_SegmentBase(
    __p: *mut SegmentedTableBase_SegmentBase,
) -> *mut SegmentedTableBase_SegmentBase {
    __p
}

#[inline]
pub unsafe fn __to_address_Simd128(__p: *mut Simd128) -> *mut Simd128 { __p }

#[inline]
pub unsafe fn __to_address_Tagged_FixedArray(__p: *mut Tagged_FixedArray) -> *mut Tagged_FixedArray { __p }

#[inline]
pub unsafe fn __Cr___to_address_Value_Value_ptr_141_3f5e7(__p: *mut Token_Value) -> *mut Token_Value { __p }

#[inline]
pub unsafe fn __to_address_XMMRegister(__p: *mut XMMRegister) -> *mut XMMRegister { __p }

#[inline]
pub unsafe fn __to_address_ParameterType(__p: *mut ParameterType) -> *mut ParameterType { __p }

#[inline]
pub unsafe fn __to_address_AllocatedOperand(__p: *mut AllocatedOperand) -> *mut AllocatedOperand { __p }

#[inline]
pub unsafe fn __to_address_ConstantOperand(__p: *mut ConstantOperand) -> *mut ConstantOperand { __p }

#[inline]
pub unsafe fn __to_address_ElementAccess(__p: *mut ElementAccess) -> *mut ElementAccess { __p }

#[inline]
pub unsafe fn __to_address_FeedbackSource(__p: *mut FeedbackSource) -> *mut FeedbackSource { __p }

#[inline]
pub unsafe fn __to_address_FrameStateDescriptor_ptr_ptr(
    __p: *mut *mut *mut FrameStateDescriptor,
) -> *mut *mut *mut FrameStateDescriptor {
    __p
}

#[inline]
pub unsafe fn __to_address_Instruction_ptr_ptr(__p: *mut *mut *mut Instruction) -> *mut *mut *mut Instruction { __p }

#[inline]
pub unsafe fn __to_address_BlockCompletion(
    __p: *mut InstructionSequenceTest_BlockCompletion,
) -> *mut InstructionSequenceTest_BlockCompletion {
    __p
}

#[inline]
pub unsafe fn __to_address_LoopData(
    __p: *mut InstructionSequenceTest_LoopData,
) -> *mut InstructionSequenceTest_LoopData {
    __p
}

#[inline]
pub unsafe fn __to_address_PersistentMap_i32_i32(__p: *mut PersistentMap_i32_i32) -> *mut PersistentMap_i32_i32 { __p }

#[inline]
pub unsafe fn __to_address_WriteBarrierKind(__p: *mut WriteBarrierKind) -> *mut WriteBarrierKind { __p }

#[inline]
pub unsafe fn __Cr___to_address_SharedOperator_SharedOperator_ptr_141_2079a(
    __p: *mut SharedOperator,
) -> *mut SharedOperator {
    __p
}

#[inline]
pub unsafe fn __Cr___to_address_SharedOperator_SharedOperator_ptr_141_138a8(
    __p: *mut crate::test_::unittests::compiler::js_operator_unittest::SharedOperator,
) -> *mut crate::test_::unittests::compiler::js_operator_unittest::SharedOperator {
    __p
}

#[inline]
pub unsafe fn __to_address_PureOperator(__p: *mut PureOperator) -> *mut PureOperator { __p }

#[inline]
pub unsafe fn __to_address_BinaryOperation(__p: *mut BinaryOperation) -> *mut BinaryOperation { __p }

#[inline]
pub unsafe fn __to_address_LoadWithToInt64Extension(
    __p: *mut LoadWithToInt64Extension,
) -> *mut LoadWithToInt64Extension {
    __p
}

#[inline]
pub unsafe fn __to_address_MachInst2(__p: *mut MachInst2) -> *mut MachInst2 { __p }

#[inline]
pub unsafe fn __to_address_MemoryAccess(__p: *mut MemoryAccess) -> *mut MemoryAccess { __p }

#[inline]
pub unsafe fn __to_address_AddOrSub128(__p: *mut AddOrSub128) -> *mut AddOrSub128 { __p }

#[inline]
pub unsafe fn __to_address_ArchShuffle(__p: *mut ArchShuffle) -> *mut ArchShuffle { __p }

#[inline]
pub unsafe fn __to_address_BoundedLoop(__p: *mut BoundedLoop) -> *mut BoundedLoop { __p }

#[inline]
pub unsafe fn __to_address_BoundedPartialLoop(__p: *mut BoundedPartialLoop) -> *mut BoundedPartialLoop { __p }

#[inline]
pub unsafe fn __to_address_Float32Type(__p: *mut Float32Type) -> *mut Float32Type { __p }

#[inline]
pub unsafe fn __to_address_Float64Type(__p: *mut Float64Type) -> *mut Float64Type { __p }

#[inline]
pub unsafe fn __Cr___to_address_Entry_Entry_ptr_141_b66d6(
    __p: *mut turboshaft_LayeredHashMap_V_Word32_KnownCondition_Entry_73d97,
) -> *mut turboshaft_LayeredHashMap_V_Word32_KnownCondition_Entry_73d97 {
    __p
}

#[inline]
pub unsafe fn __Cr___to_address_Entry_Entry_ptr_141_136cf(
    __p: *mut turboshaft_LayeredHashMap_V_Word32_KnownCondition_Entry_eedc8,
) -> *mut turboshaft_LayeredHashMap_V_Word32_KnownCondition_Entry_eedc8 {
    __p
}

#[inline]
pub unsafe fn __to_address_OverflowBinopOp(__p: *mut OverflowBinopOp) -> *mut OverflowBinopOp { __p }

#[inline]
pub unsafe fn __to_address_ShuffleWithZeroInput(__p: *mut ShuffleWithZeroInput) -> *mut ShuffleWithZeroInput { __p }

#[inline]
pub unsafe fn __Cr___to_address_LogEntry_LogEntry_ptr_141_f06cf(
    __p: *mut SnapshotTable_bool_KeyData_LogEntry,
) -> *mut SnapshotTable_bool_KeyData_LogEntry {
    __p
}

#[inline]
pub unsafe fn __Cr___to_address_SnapshotData_ptr_SnapshotData_ptr_ptr_141_4112c(
    __p: *mut *mut SnapshotTable_bool_KeyData_SnapshotData,
) -> *mut *mut SnapshotTable_bool_KeyData_SnapshotData {
    __p
}

#[inline]
pub unsafe fn __Cr___to_address_SnapshotData_ptr_SnapshotData_ptr_ptr_141_c69ae(
    __p: *mut *mut SnapshotTable_i32_Data_SnapshotData,
) -> *mut *mut SnapshotTable_i32_Data_SnapshotData {
    __p
}

#[inline]
pub unsafe fn __Cr___to_address_LogEntry_LogEntry_ptr_141_c4302(
    __p: *mut SnapshotTable_i32_LogEntry,
) -> *mut SnapshotTable_i32_LogEntry {
    __p
}

#[inline]
pub unsafe fn __Cr___to_address_SnapshotData_ptr_SnapshotData_ptr_ptr_141_c1d0e(
    __p: *mut *mut SnapshotTable_i32_SnapshotData,
) -> *mut *mut SnapshotTable_i32_SnapshotData {
    __p
}

#[inline]
pub unsafe fn __to_address_dccb(
    __p: *mut *mut SnapshotTableEntry_bool_KeyData,
) -> *mut *mut SnapshotTableEntry_bool_KeyData {
    __p
}

#[inline]
pub unsafe fn __to_address_SnapshotTableEntry_i32_Data_ptr(
    __p: *mut *mut SnapshotTableEntry_i32_Data,
) -> *mut *mut SnapshotTableEntry_i32_Data {
    __p
}

#[inline]
pub unsafe fn __to_address_7864(
    __p: *mut *mut SnapshotTableEntry_i32_NoKeyData,
) -> *mut *mut SnapshotTableEntry_i32_NoKeyData {
    __p
}

#[inline]
pub unsafe fn __to_address_SwizzleConstants(__p: *mut SwizzleConstants) -> *mut SwizzleConstants { __p }

#[inline]
pub unsafe fn __Cr___to_address_Entry_Entry_ptr_141_63ba8(
    __p: *mut ValueNumberingReducer_c194_Entry,
) -> *mut ValueNumberingReducer_c194_Entry {
    __p
}

#[inline]
pub unsafe fn __to_address_Word32Type(__p: *mut Word32Type) -> *mut Word32Type { __p }

#[inline]
pub unsafe fn __to_address_Word64Type(__p: *mut Word64Type) -> *mut Word64Type { __p }

#[inline]
pub unsafe fn __to_address_RegisterTransfer(
    __p: *mut BytecodeRegisterOptimizerTest_RegisterTransfer,
) -> *mut BytecodeRegisterOptimizerTest_RegisterTransfer {
    __p
}

#[inline]
pub unsafe fn __to_address_GoldenCase(__p: *mut GoldenCase) -> *mut GoldenCase { __p }

#[inline]
pub unsafe fn __to_address_TestCaseData(__p: *mut TestCaseData) -> *mut TestCaseData { __p }

#[inline]
pub unsafe fn __to_address_StackEntry(
    __p: *mut HAMT_i32_i32_Iterator__StackEntry,
) -> *mut HAMT_i32_i32_Iterator__StackEntry {
    __p
}

#[inline]
pub unsafe fn __to_address_Flag(__p: *mut Flag) -> *mut Flag { __p }

#[inline]
pub unsafe fn __to_address_Node_ptr(__p: *mut *mut Node) -> *mut *mut Node { __p }

#[inline]
pub unsafe fn __to_address_const_Node_ptr(__p: *const *mut Node) -> *const *mut Node { __p }

#[inline]
pub unsafe fn __to_address_InternalFieldData_ptr(__p: *mut *mut InternalFieldData) -> *mut *mut InternalFieldData {
    __p
}

#[inline]
pub unsafe fn __to_address_OneByteResource_ptr(__p: *mut *mut OneByteResource) -> *mut *mut OneByteResource { __p }

#[inline]
pub unsafe fn __to_address_TwoByteResource_ptr(__p: *mut *mut TwoByteResource) -> *mut *mut TwoByteResource { __p }

#[inline]
pub unsafe fn __to_address_Symbol_ptr(__p: *mut *mut Symbol) -> *mut *mut Symbol { __p }

#[inline]
pub unsafe fn __to_address_const_Symbol_ptr(__p: *const *mut Symbol) -> *const *mut Symbol { __p }

#[inline]
pub unsafe fn __to_address_TorqueMessage(__p: *mut TorqueMessage) -> *mut TorqueMessage { __p }

#[inline]
pub unsafe fn __to_address_BreakPoint(__p: *mut BreakHandler_BreakPoint) -> *mut BreakHandler_BreakPoint { __p }

#[inline]
pub unsafe fn __to_address_BreakpointValues(
    __p: *mut CollectValuesBreakHandler_BreakpointValues,
) -> *mut CollectValuesBreakHandler_BreakpointValues {
    __p
}

#[inline]
pub unsafe fn __to_address_DebugSideTableEntry(__p: *mut DebugSideTableEntry) -> *mut DebugSideTableEntry { __p }

#[inline]
pub unsafe fn __to_address_AddressType(__p: *mut AddressType) -> *mut AddressType { __p }

#[inline]
pub unsafe fn __to_address_CompileType(__p: *mut CompileType) -> *mut CompileType { __p }

#[inline]
pub unsafe fn __to_address_FuzzBinopOp(__p: *mut FuzzBinopOp) -> *mut FuzzBinopOp { __p }

#[inline]
pub unsafe fn __to_address_FuzzExtMulPairwiseTree(__p: *mut FuzzExtMulPairwiseTree) -> *mut FuzzExtMulPairwiseTree {
    __p
}

#[inline]
pub unsafe fn __to_address_GenericKind(__p: *mut GenericKind) -> *mut GenericKind { __p }

#[inline]
pub unsafe fn __to_address_Nullability(__p: *mut Nullability) -> *mut Nullability { __p }

#[inline]
pub unsafe fn __to_address_TrapHandlerStyle(__p: *mut TrapHandlerStyle) -> *mut TrapHandlerStyle { __p }

#[inline]
pub unsafe fn __to_address_WasmOpcode(__p: *mut WasmOpcode) -> *mut WasmOpcode { __p }

#[inline]
pub unsafe fn __to_address_FieldType(__p: *mut FieldType) -> *mut FieldType { __p }

#[inline]
pub unsafe fn __to_address_FunctionType(__p: *mut FunctionType) -> *mut FunctionType { __p }

#[inline]
pub unsafe fn __to_address_Module(__p: *mut Module) -> *mut Module { __p }

#[inline]
pub unsafe fn __to_address_RecursionGroup(__p: *mut RecursionGroup) -> *mut RecursionGroup { __p }

#[inline]
pub unsafe fn __to_address_StructType(__p: *mut StructType) -> *mut StructType { __p }

#[inline]
pub unsafe fn __to_address_SubType(__p: *mut SubType) -> *mut SubType { __p }

#[inline]
pub unsafe fn __to_address_ValType(__p: *mut ValType) -> *mut ValType { __p }

#[inline]
pub unsafe fn __to_address_FMOperation(__p: *mut FMOperation) -> *mut FMOperation { __p }

#[inline]
pub unsafe fn __to_address_WasmModuleCompiled(__p: *mut WasmModuleCompiled) -> *mut WasmModuleCompiled { __p }

#[inline]
pub unsafe fn __to_address_WasmModuleDecoded(__p: *mut WasmModuleDecoded) -> *mut WasmModuleDecoded { __p }

#[inline]
pub unsafe fn __to_address_WasmModuleInstantiated(__p: *mut WasmModuleInstantiated) -> *mut WasmModuleInstantiated {
    __p
}

#[inline]
pub unsafe fn __Cr___to_address_const_void_ptr_void_ptr_ptr_141_26c95(
    __p: *const *mut rt::c_void,
) -> *const *mut rt::c_void {
    __p
}

#[inline]
pub unsafe fn __to_address_57aa(__p: __wrap_iter_b997) -> *const BasicMember_GCed_50b4 {
    __to_address_4b08(__p.op_arrow())
}

#[inline]
pub unsafe fn __to_address_ee56(__p: __wrap_iter_const_CopyableAny_ptr) -> *const CopyableAny {
    __to_address_const_CopyableAny(__p.op_arrow())
}

#[inline]
pub unsafe fn __to_address_d124(__p: __wrap_iter_const_DictionaryEntry_string_ptr) -> *const DictionaryEntry_string {
    __to_address_const_DictionaryEntry_string(__p.op_arrow())
}

#[inline]
pub unsafe fn __to_address_2873(__p: __wrap_iter_761e) -> *const DictionaryEntry_vector_i32 {
    __to_address_const_DictionaryEntry_vector_i32(__p.op_arrow())
}

#[inline]
pub unsafe fn __to_address_2396(__p: __wrap_iter_37a1) -> *const DictionaryEntry_vector_u8 {
    __to_address_const_DictionaryEntry_vector_u8(__p.op_arrow())
}

#[inline]
pub unsafe fn __to_address_7a5d(__p: __wrap_iter_85cb) -> *const DictionaryEntry_vector_u16 {
    __to_address_const_DictionaryEntry_vector_u16(__p.op_arrow())
}

#[inline]
pub unsafe fn __to_address___wrap_iter_const_i16_ptr_0(__p: __wrap_iter_const_i16_ptr) -> *const i16 {
    __to_address_const_i16(__p.op_arrow())
}

#[inline]
pub unsafe fn __to_address___wrap_iter_const_path_ptr_0(__p: __wrap_iter_const_path_ptr) -> *const path {
    __to_address_const_path(__p.op_arrow())
}

#[inline]
pub unsafe fn __to_address_26e2(__p: __wrap_iter_const_pair_i32_i32_ptr) -> *const pair_i32_i32 {
    __to_address_const_pair_i32_i32(__p.op_arrow())
}

#[inline]
pub unsafe fn __to_address_64a7(__p: __wrap_iter_const_DefaultExportKind_ptr) -> *const DefaultExportKind {
    __to_address_const_DefaultExportKind(__p.op_arrow())
}

#[inline]
pub unsafe fn __to_address_c4f5(__p: __wrap_iter_const_DriverActionKind_ptr) -> *const DriverActionKind {
    __to_address_const_DriverActionKind(__p.op_arrow())
}

#[inline]
pub unsafe fn __to_address___wrap_iter_const_EdgeKind_ptr_0(__p: __wrap_iter_const_EdgeKind_ptr) -> *const EdgeKind {
    __to_address_const_EdgeKind(__p.op_arrow())
}

#[inline]
pub unsafe fn __to_address___wrap_iter_const_OpKind_ptr_0(__p: __wrap_iter_const_OpKind_ptr) -> *const OpKind {
    __to_address_const_OpKind(__p.op_arrow())
}

#[inline]
pub unsafe fn __to_address_ae6f(__p: __wrap_iter_const_SyntheticModuleKind_ptr) -> *const SyntheticModuleKind {
    __to_address_const_SyntheticModuleKind(__p.op_arrow())
}

#[inline]
pub unsafe fn __to_address_0f03(__p: __wrap_iter_const_ThenSettleKind_ptr) -> *const ThenSettleKind {
    __to_address_const_ThenSettleKind(__p.op_arrow())
}

#[inline]
pub unsafe fn __to_address_7c77(__p: __wrap_iter_const_WrapperKind_ptr) -> *const WrapperKind {
    __to_address_const_WrapperKind(__p.op_arrow())
}

#[inline]
pub unsafe fn __to_address_1df5(__p: __wrap_iter_const_SharedFlag_ptr) -> *const SharedFlag {
    __to_address_const_SharedFlag(__p.op_arrow())
}

#[inline]
pub unsafe fn __to_address_eceb(__p: __wrap_iter_const_TestClass1_ptr) -> *const TestClass1 {
    __to_address_const_TestClass1(__p.op_arrow())
}

#[inline]
pub unsafe fn __to_address_f089(__p: __wrap_iter_const_ScopeType_ptr) -> *const ScopeIterator_ScopeType {
    __to_address_const_ScopeType(__p.op_arrow())
}

#[inline]
pub unsafe fn __to_address_cbbf(__p: __wrap_iter_const_SnapshotScopeId_ptr) -> *const SnapshotScopeId {
    __to_address_const_SnapshotScopeId(__p.op_arrow())
}

#[inline]
pub unsafe fn __to_address_ed3f(__p: __wrap_iter_const_FlagAndName_ptr) -> *const FlagAndName {
    __to_address_const_FlagAndName(__p.op_arrow())
}

#[inline]
pub unsafe fn __to_address_a1a1(__p: __wrap_iter_const_MachineType_ptr) -> *const MachineType {
    __to_address_const_MachineType(__p.op_arrow())
}

#[inline]
pub unsafe fn __to_address_c55d(__p: __wrap_iter_36f7) -> *const MicrotaskQueueTestConfig {
    __to_address_const_MicrotaskQueueTestConfig(__p.op_arrow())
}

#[inline]
pub unsafe fn __to_address_4b38(__p: __wrap_iter_const_NumberFormatSpan_ptr) -> *const NumberFormatSpan {
    __to_address_const_NumberFormatSpan(__p.op_arrow())
}

#[inline]
pub unsafe fn __to_address_0285(__p: __wrap_iter_const_FunctionId_ptr) -> *const Runtime_FunctionId {
    __to_address_const_FunctionId(__p.op_arrow())
}

#[inline]
pub unsafe fn __to_address_3496(__p: __wrap_iter_const_Tagged_Object_ptr) -> *const Tagged_Object {
    __to_address_const_Tagged_Object(__p.op_arrow())
}

#[inline]
pub unsafe fn __to_address_42ef(__p: __wrap_iter_const_AllocatedOperand_ptr) -> *const AllocatedOperand {
    __to_address_const_AllocatedOperand(__p.op_arrow())
}

#[inline]
pub unsafe fn __to_address_f619(__p: __wrap_iter_const_WriteBarrierKind_ptr) -> *const WriteBarrierKind {
    __to_address_const_WriteBarrierKind(__p.op_arrow())
}

#[inline]
pub unsafe fn __to_address_0bd9(__p: __wrap_iter_const_DebugSideTableEntry_ptr) -> *const DebugSideTableEntry {
    __to_address_const_DebugSideTableEntry(__p.op_arrow())
}

#[inline]
pub unsafe fn __to_address_1794(__p: __wrap_iter_const_AddressType_ptr) -> *const AddressType {
    __to_address_const_AddressType(__p.op_arrow())
}

#[inline]
pub unsafe fn __to_address_7927(__p: __wrap_iter_const_CompileType_ptr) -> *const CompileType {
    __to_address_const_CompileType(__p.op_arrow())
}

#[inline]
pub unsafe fn __to_address___wrap_iter_const_Entry_ptr_0(
    __p: __wrap_iter_const_Entry_ptr,
) -> *const DebugSideTable_Entry {
    __to_address_const_Entry(__p.op_arrow())
}

#[inline]
pub unsafe fn __to_address___wrap_iter_const_Value_ptr_0(
    __p: __Cr___wrap_iter_const_Value_ptr_6149b,
) -> *const DebugSideTable_Entry_Value {
    __Cr___to_address_const_Value_Value_ptr_141_596dc(__p.op_arrow())
}

#[inline]
pub unsafe fn __to_address_0e3b(__p: __wrap_iter_const_GenericKind_ptr) -> *const GenericKind {
    __to_address_const_GenericKind(__p.op_arrow())
}

#[inline]
pub unsafe fn __to_address_1fd2(__p: __wrap_iter_const_Nullability_ptr) -> *const Nullability {
    __to_address_const_Nullability(__p.op_arrow())
}

#[inline]
pub unsafe fn __to_address_cf5e(__p: __wrap_iter_const_TrapHandlerStyle_ptr) -> *const TrapHandlerStyle {
    __to_address_const_TrapHandlerStyle(__p.op_arrow())
}

#[inline]
pub unsafe fn __to_address_435e(__p: __wrap_iter_const_ValueType_ptr) -> *const ValueType {
    __to_address_const_ValueType(__p.op_arrow())
}

#[inline]
pub unsafe fn __to_address_5e70(__p: __wrap_iter_const_WasmOpcode_ptr) -> *const WasmOpcode {
    __to_address_const_WasmOpcode(__p.op_arrow())
}

#[inline]
pub unsafe fn __to_address_5c84(__p: __wrap_iter_const_FieldType_ptr) -> *const FieldType {
    __to_address_const_FieldType(__p.op_arrow())
}

#[inline]
pub unsafe fn __to_address___wrap_iter_const_ValType_ptr_0(__p: __wrap_iter_const_ValType_ptr) -> *const ValType {
    __to_address_const_ValType(__p.op_arrow())
}

#[inline]
pub unsafe fn __to_address_fa57(__p: __wrap_iter_const_HeapBase_ptr_ptr) -> *const *mut HeapBase {
    __to_address_const_HeapBase_ptr(__p.op_arrow())
}

#[inline]
pub unsafe fn __to_address___wrap_iter_Edge_ptr_0(__p: __wrap_iter_Edge_ptr) -> *mut RegexpDFA_Edge {
    __to_address_Edge(__p.op_arrow())
}

#[inline]
pub unsafe fn __to_address_9272(__p: __wrap_iter_StateTransition_ptr) -> *mut RegexpDFA_State_StateTransition {
    __to_address_StateTransition(__p.op_arrow())
}

#[inline]
pub unsafe fn __to_address___wrap_iter_raw_view_ptr_0(
    __p: __wrap_iter_raw_view_ptr,
) -> *mut Splitter_ByChar_AllowEmpty_string_view_ConvertToContainer_vector_string_view_string_view_call_raw_view {
    __to_address_raw_view(__p.op_arrow())
}

#[inline]
pub unsafe fn __to_address_3d4d(__p: __wrap_iter_pair_string_Regexp_ptr_ptr) -> *mut pair_string_Regexp_ptr {
    __to_address_pair_string_Regexp_ptr(__p.op_arrow())
}

#[inline]
pub unsafe fn __to_address___wrap_iter_pair_usize_i32_ptr_0(
    __p: __wrap_iter_pair_usize_i32_ptr,
) -> *mut pair_usize_i32 {
    __to_address_pair_usize_i32(__p.op_arrow())
}

#[inline]
pub unsafe fn __to_address_eff0(__p: __wrap_iter_cf9f) -> *mut pair_LocationOperand_LocationOperand {
    __to_address_50bc(__p.op_arrow())
}

#[inline]
pub unsafe fn __to_address___wrap_iter_u16_ptr_0(__p: __Cr___wrap_iter_u16_ptr_d44c5) -> *mut u16 {
    __Cr___to_address_u16_u16_ptr_141_82f08(__p.op_arrow())
}

#[inline]
pub unsafe fn __to_address___wrap_iter_NonTrivial_i32_ptr_0(
    __p: __wrap_iter_NonTrivial_i32_ptr,
) -> *mut NonTrivial_i32 {
    __to_address_NonTrivial_i32(__p.op_arrow())
}

#[inline]
pub unsafe fn __to_address_1981(__p: __wrap_iter_SnapshotScopeId_ptr) -> *mut SnapshotScopeId {
    __to_address_SnapshotScopeId(__p.op_arrow())
}

#[inline]
pub unsafe fn __to_address_a018(__p: __wrap_iter_Handle_FixedArray_ptr) -> *mut Handle_FixedArray {
    __to_address_Handle_FixedArray(__p.op_arrow())
}

#[inline]
pub unsafe fn __to_address___wrap_iter_Tagged_Object_ptr_0(__p: __wrap_iter_Tagged_Object_ptr) -> *mut Tagged_Object {
    __to_address_Tagged_Object(__p.op_arrow())
}

#[inline]
pub unsafe fn __to_address___wrap_iter_GenericKind_ptr_0(__p: __wrap_iter_GenericKind_ptr) -> *mut GenericKind {
    __to_address_GenericKind(__p.op_arrow())
}

#[inline]
pub unsafe fn __to_address___wrap_iter_WasmOpcode_ptr_0(__p: __wrap_iter_WasmOpcode_ptr) -> *mut WasmOpcode {
    __to_address_WasmOpcode(__p.op_arrow())
}

#[inline]
pub unsafe fn __to_address___wrap_iter_WasmValue_ptr_0(__p: __wrap_iter_WasmValue_ptr) -> *mut WasmValue {
    __to_address_WasmValue(__p.op_arrow())
}

#[inline]
pub unsafe fn __to_address___wrap_iter_void_ptr_ptr_0(__p: __wrap_iter_void_ptr_ptr) -> *mut *mut rt::c_void {
    __to_address_void_ptr(__p.op_arrow())
}

#[inline]
pub unsafe fn to_address_const_isize(__p: *const isize) -> *const isize { __to_address_const_isize(__p) }

#[inline]
pub unsafe fn to_address_const_i16(__p: *const i16) -> *const i16 { __to_address_const_i16(__p) }

#[inline]
pub unsafe fn to_address_const_i8(__p: *const i8) -> *const i8 { __to_address_const_i8(__p) }

#[inline]
pub unsafe fn to_address_const_PrecomputedFixed(__p: *const PrecomputedFixed) -> *const PrecomputedFixed {
    __to_address_const_PrecomputedFixed(__p)
}

#[inline]
pub unsafe fn to_address_const_PrecomputedPrecision(__p: *const PrecomputedPrecision) -> *const PrecomputedPrecision {
    __to_address_const_PrecomputedPrecision(__p)
}

#[inline]
pub unsafe fn to_address_const_PrecomputedShortest(__p: *const PrecomputedShortest) -> *const PrecomputedShortest {
    __to_address_const_PrecomputedShortest(__p)
}

#[inline]
pub unsafe fn to_address_const_Float32(__p: *const Float32) -> *const Float32 { __to_address_const_Float32(__p) }

#[inline]
pub unsafe fn to_address_const_Simd128(__p: *const Simd128) -> *const Simd128 { __to_address_const_Simd128(__p) }

#[inline]
pub unsafe fn __Cr_to_address_const_Snapshot_Snapshot_ptr_183_41216(
    __p: *const SnapshotTable_bool_KeyData_Snapshot,
) -> *const SnapshotTable_bool_KeyData_Snapshot {
    __Cr___to_address_const_Snapshot_Snapshot_ptr_141_c5e70(__p)
}

#[inline]
pub unsafe fn __Cr_to_address_const_Snapshot_Snapshot_ptr_183_d3eb5(
    __p: *const SnapshotTable_i32_Snapshot,
) -> *const SnapshotTable_i32_Snapshot {
    __Cr___to_address_const_Snapshot_Snapshot_ptr_141_f8e30(__p)
}

#[inline]
pub unsafe fn to_address_const_V_Word32(__p: *const V_Word32) -> *const V_Word32 { __to_address_const_V_Word32(__p) }

#[inline]
pub unsafe fn to_address_const_Value(__p: *const DebugSideTable_Entry_Value) -> *const DebugSideTable_Entry_Value {
    __Cr___to_address_const_Value_Value_ptr_141_596dc(__p)
}

#[inline]
pub unsafe fn to_address_const_FMOperation_f64(__p: *const FMOperation_f64) -> *const FMOperation_f64 {
    __to_address_const_FMOperation_f64(__p)
}

#[inline]
pub unsafe fn to_address_const_FMOperation_f32(__p: *const FMOperation_f32) -> *const FMOperation_f32 {
    __to_address_const_FMOperation_f32(__p)
}

#[inline]
pub unsafe fn to_address_const_FMOperation(__p: *const FMOperation) -> *const FMOperation {
    __to_address_const_FMOperation(__p)
}

#[inline]
pub unsafe fn to_address_f64(__p: *mut f64) -> *mut f64 { __to_address_f64(__p) }

#[inline]
pub unsafe fn to_address_f32(__p: *mut f32) -> *mut f32 { __to_address_f32(__p) }

#[inline]
pub unsafe fn to_address_i32_ptr(__p: *mut *mut i32) -> *mut *mut i32 { __to_address_i32_ptr(__p) }

#[inline]
pub unsafe fn to_address_i64(__p: *mut i64) -> *mut i64 { __to_address_i64(__p) }

#[inline]
pub unsafe fn to_address_isize(__p: *mut isize) -> *mut isize { __to_address_isize(__p) }

#[inline]
pub unsafe fn to_address_i16(__p: *mut i16) -> *mut i16 { __to_address_i16(__p) }

#[inline]
pub unsafe fn to_address_i8(__p: *mut i8) -> *mut i8 { __Cr___to_address_i8_i8_ptr_141_6f51d(__p) }

#[inline]
pub unsafe fn to_address_u64(__p: *mut u64) -> *mut u64 { __to_address_u64(__p) }

#[inline]
pub unsafe fn to_address_Local_String_(__p: *mut Local_String_) -> *mut Local_String_ {
    __to_address_Local_String_(__p)
}

#[inline]
pub unsafe fn to_address_Foo(__p: *mut Foo) -> *mut Foo { __to_address_Foo(__p) }

#[inline]
pub unsafe fn to_address_NonTrivial_i32(__p: *mut NonTrivial_i32) -> *mut NonTrivial_i32 {
    __to_address_NonTrivial_i32(__p)
}

#[inline]
pub unsafe fn to_address_Float32(__p: *mut Float32) -> *mut Float32 { __to_address_Float32(__p) }

#[inline]
pub unsafe fn to_address_Simd128(__p: *mut Simd128) -> *mut Simd128 { __to_address_Simd128(__p) }

#[inline]
pub unsafe fn __Cr_to_address_Entry_Entry_ptr_183_01f4e(
    __p: *mut turboshaft_LayeredHashMap_V_Word32_KnownCondition_Entry_73d97,
) -> *mut turboshaft_LayeredHashMap_V_Word32_KnownCondition_Entry_73d97 {
    __Cr___to_address_Entry_Entry_ptr_141_b66d6(__p)
}

#[inline]
pub unsafe fn __Cr_to_address_Entry_Entry_ptr_183_ca21a(
    __p: *mut turboshaft_LayeredHashMap_V_Word32_KnownCondition_Entry_eedc8,
) -> *mut turboshaft_LayeredHashMap_V_Word32_KnownCondition_Entry_eedc8 {
    __Cr___to_address_Entry_Entry_ptr_141_136cf(__p)
}

#[inline]
pub unsafe fn __Cr_to_address_LogEntry_LogEntry_ptr_183_65545(
    __p: *mut SnapshotTable_bool_KeyData_LogEntry,
) -> *mut SnapshotTable_bool_KeyData_LogEntry {
    __Cr___to_address_LogEntry_LogEntry_ptr_141_f06cf(__p)
}

#[inline]
pub unsafe fn __Cr_to_address_LogEntry_LogEntry_ptr_183_3f323(
    __p: *mut SnapshotTable_i32_LogEntry,
) -> *mut SnapshotTable_i32_LogEntry {
    __Cr___to_address_LogEntry_LogEntry_ptr_141_c4302(__p)
}

#[inline]
pub unsafe fn __Cr_to_address_Entry_Entry_ptr_183_713fc(
    __p: *mut ValueNumberingReducer_c194_Entry,
) -> *mut ValueNumberingReducer_c194_Entry {
    __Cr___to_address_Entry_Entry_ptr_141_63ba8(__p)
}

#[inline]
pub unsafe fn to_address_FMOperation(__p: *mut FMOperation) -> *mut FMOperation { __to_address_FMOperation(__p) }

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
