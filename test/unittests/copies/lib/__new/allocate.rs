//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__new/allocate.h

use crate::experimental::fuzztests::modules_fuzztest::{
    DefaultExportKind, DriverActionKind, DriverActionSpec, EdgeKind, EdgeSpec, ModuleGraphSpec, OpKind,
    SourceModuleSpec, StmtSpec, SyntheticModuleKind, ThenExportSpec, ThenSettleKind, WrapperKind,
};
use crate::include::cppgc::custom_space::CustomSpaceIndex;
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::Local_String_;
use crate::include::v8_metrics::{WasmModuleCompiled, WasmModuleDecoded, WasmModuleInstantiated};
use crate::include::v8_persistent_handle::{Global_Function, Global_Module};
use crate::include::v8_traced_handle::TracedReference_Object;
use crate::lib::__hash_table::{__hash_node_5ff8, __hash_node_base_5e66};
use crate::lib::__new::allocate::__Cr___is_overaligned_for_new_usize_e19b5;
use crate::lib::__optional::optional::optional_i32;
use crate::lib::__utility::element_count::__element_count;
use crate::lib::__utility::pair::pair_const_i8_ptr_const_i8_ptr;
use crate::lib::__vector::vector::vector_string;
use crate::lib::__vector::vector_bool::vector_bool;
use crate::lib::array::array_i32_4;
use crate::lib::json::value::Value;
use crate::lib::string::string;
use crate::lib::third_party::abseil_cpp::absl::flags::internal::flag::{
    FlagOps_Duration_AlignedSpace, FlagOps_TimeBudgetType_AlignedSpace, FlagOps_bool_AlignedSpace,
    FlagOps_optional_bool_AlignedSpace, FlagOps_optional_string_AlignedSpace, FlagOps_optional_usize_AlignedSpace,
    FlagOps_string_AlignedSpace, FlagOps_usize_AlignedSpace,
};
use crate::lib::third_party::abseil_cpp::absl::flags::parse::UnrecognizedFlag;
use crate::lib::third_party::abseil_cpp::absl::functional::any_invocable::absl_AnyInvocable_fn_1c00c;
use crate::src::base::strong_alias::SharedFlag;
use crate::src::base::thread_id::ThreadId;
use crate::src::codegen::source_position_table::PositionTableEntry;
use crate::src::codegen::x64::register_x64::{Register, XMMRegister};
use crate::src::common::globals::WasmCodePointer;
use crate::src::common::simd128::Simd128;
use crate::src::compiler::backend::instruction::{AllocatedOperand, ConstantOperand, FrameStateDescriptor, Instruction};
use crate::src::compiler::feedback_source::FeedbackSource;
use crate::src::compiler::operator::Operator;
use crate::src::compiler::simplified_operator::ElementAccess;
use crate::src::compiler::turboshaft::types::{Float32Type, Float64Type, Word32Type, Word64Type};
use crate::src::compiler::write_barrier_kind::WriteBarrierKind;
use crate::src::copies::base::flags::Flags;
use crate::src::copies::lib::__hash_table::{
    __hash_node_OpIndex_void_ptr, __hash_node_base___hash_node_OpIndex_void_ptr_ptr,
};
use crate::src::copies::lib::__memory::unique_ptr::{
    unique_ptr_CachedData, unique_ptr_ConsumeCodeCacheTask, unique_ptr_CustomSpaceBase, unique_ptr_u8_array,
};
use crate::src::copies::lib::__tree::{__tree_node_InstructionOperand_void_ptr, __tree_node_OpIndex_void_ptr};
use crate::src::copies::lib::__utility::pair::pair_usize_i32;
use crate::src::copies::lib::array::{array_u8_16, array_u8_32, array_usize_4};
use crate::src::copies::lib::map::map_i32_i32;
use crate::src::copies::lib::set::set_i32;
use crate::src::copies::lib::tuple::{tuple_bool, tuple_i32, tuple_u32};
use crate::src::debug::debug_interface::ScopeIterator_ScopeType;
use crate::src::debug::interface_types::Location;
use crate::src::handles::handles::{
    Handle_FixedArray, Handle_HeapNumber, Handle_JSArray, Handle_String_, Handle_WasmExportedFunction,
};
use crate::src::heap::cppgc_internal::heap_object_header::HeapObjectHeader;
use crate::src::objects::property_details::PropertyDetails;
use crate::src::objects::tagged::Tagged_FixedArray;
use crate::src::parsing::token::Token_Value;
use crate::src::profiler::heap_snapshot_generator::HeapGraphEdge;
use crate::src::regexp::regexp_flags::Flag;
use crate::src::regexp::regexp_nodes::Node;
use crate::src::runtime::runtime::Runtime_FunctionId;
use crate::src::sandbox::segmented_table::SegmentedTableBase_SegmentBase;
use crate::src::torque::copies::lib::__hash_table::{__hash_node_0dda, __hash_node_base_5ed9};
use crate::src::torque::copies::lib::__tree::__tree_node_c7d7;
use crate::src::torque::earley_parser::Symbol;
use crate::src::torque::utils::TorqueMessage;
use crate::src::utils::boxed_float::Float32;
use crate::src::utils::utils::FeedbackSlot;
use crate::src::wasm::value_type::{GenericKind, Nullability};
use crate::src::wasm::wasm_code_coverage::WasmCodeRange;
use crate::src::wasm::wasm_module::AddressType;
use crate::src::wasm::wasm_opcodes::WasmOpcode;
use crate::src::wasm::wasm_value::WasmValue;
use crate::src::zone::zone_segment::Segment;
use crate::test_::common::copies::lib::__memory::shared_ptr::shared_ptr_ExpectationBase;
use crate::test_::shared::copies::lib::__utility::pair::pair_string_usize;
use crate::test_::unittests::base::logging_unittest::TestClass1;
use crate::test_::unittests::base::small_vector_unittest::{ImplicitLifetimeNonTrivialConstructor, NonTrivial_i32};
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
    __Cr___hash_node_MockJobHandle_ptr_void_ptr_7525d, __Cr___hash_node_MockJobHandle_ptr_void_ptr_c3294,
    __hash_node_3016, __hash_node_55b8, __hash_node_85c7, __hash_node_CanonicalTypeIndex_void_ptr,
    __hash_node_InlineCacheState_void_ptr, __hash_node_NodeType_void_ptr, __hash_node_base_0efd, __hash_node_base_1b82,
    __hash_node_base_4205, __hash_node_base_5825, __hash_node_base_6bce, __hash_node_base_8d7a, __hash_node_base_a077,
    __hash_node_base_b491, __hash_node_base_f396, __hash_node_base_f664, __hash_node_base_ff68,
    __hash_node_const_HeapEntry_ptr_void_ptr, __hash_node_const_i8_ptr_void_ptr, __hash_node_e83b,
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
    unique_ptr_TestingAssemblerBuffer, unique_ptr_b3bc, unique_ptr_c1d7, unique_ptr_c5fa, unique_ptr_i32,
    unique_ptr_u32,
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
    pair_3bd7, pair_HeapObjectHeader_ptr_bool, pair_LocationOperand_LocationOperand, pair_const_UseCounterFeature_i32,
    pair_f64_usize, pair_fn_const_void_ptr, pair_span_const_u8_9d38, pair_string_ByteSize, pair_string_Regexp_ptr,
    pair_string_Value, pair_u32_string, pair_vector_i32_vector_i32,
};
use crate::test_::unittests::copies::lib::__vector::vector::{
    __Cr_vector_Value_e452e, vector_DriverActionSpec, vector_Edge, vector_EdgeSpec, vector_FieldType,
    vector_FuzzBinopOp, vector_LastEdgeAndCounter, vector_Module, vector_RecursionGroup, vector_SourceModuleSpec,
    vector_StmtSpec, vector_SubType, vector_SyntheticModuleKind, vector_ValType,
};
use crate::test_::unittests::copies::lib::array::{
    array_Simd128_2, array_Simd128_3, array_Simd128_4, array_f32_16, array_f32_8, array_f64_8, array_i16_16,
    array_i8_32, array_u16_16, array_usize_12, array_usize_8,
};
use crate::test_::unittests::copies::lib::list::{
    __list_node_261e, __list_node_3656, __list_node_3af6, __list_node_4eab, __list_node_6b16, __list_node_6e62,
    __list_node_CopyableAny_void_ptr, __list_node_ElementOfImplCorpusType_void_ptr,
    __list_node_JumpTablePatcher_void_ptr, __list_node_JumpTableRunner_void_ptr,
    __list_node_ThreadWithNewIsolate_void_ptr, __list_node_a585, __list_node_ba5d, __list_node_cdb3, __list_node_df83,
    __list_node_ff9f, __list_node_i32_void_ptr, __list_node_tuple_i8_void_ptr, __list_node_usize_void_ptr, list_24c3,
    list_6dd3, list_98dd, list_CopyableAny, list_ElementOfImplCorpusType, list_c7b7, list_c801, list_db77, list_ff33,
    list_i32, list_tuple_ElementOfImplCorpusType_u8, list_tuple_i8, list_tuple_string_CopyableAny,
    list_tuple_u8_ElementOfImplCorpusType,
};
use crate::test_::unittests::copies::lib::map::map_string_Value;
use crate::test_::unittests::copies::lib::tuple::{
    tuple_07ea, tuple_1705, tuple_225c, tuple_292b, tuple_44cc, tuple_4b37, tuple_59c5, tuple_59d1, tuple_5abf,
    tuple_5bd2, tuple_7018, tuple_7caf, tuple_8356, tuple_8365, tuple_8723, tuple_ASTNode_CopyableAny_CopyableAny,
    tuple_CopyableAny, tuple_CopyableAny_7dda, tuple_CopyableAny_CopyableAny, tuple_CopyableAny_aefe,
    tuple_ElementOfImplCorpusType, tuple_ElementOfImplCorpusType_u8, tuple_ModuleGraphSpec, tuple_WasmOpcode_25df,
    tuple_WasmOpcode_7741, tuple_WasmOpcode_913c, tuple_WasmOpcode_Float32, tuple_WasmOpcode_Float32_Float32,
    tuple_WasmOpcode_ca5a, tuple_a178, tuple_array_Simd128_4_a123, tuple_array_i32_4, tuple_b38f, tuple_c20e,
    tuple_cefd, tuple_const_i8_ptr_i32, tuple_d73d, tuple_e895, tuple_f64, tuple_f893, tuple_fff1,
    tuple_i32_i32_tuple_i32, tuple_i32_i32_vector_u8, tuple_i32_i32_vector_u8_bool, tuple_i8, tuple_list_CopyableAny,
    tuple_list_i32_list_i32, tuple_list_tuple_string_CopyableAny, tuple_set_i32_set_i32, tuple_string,
    tuple_string_CopyableAny, tuple_string_Flags_vector_u16, tuple_string_Flags_vector_u8, tuple_string_string,
    tuple_tuple_CopyableAny, tuple_tuple_ElementOfImplCorpusType, tuple_u8_ElementOfImplCorpusType,
    tuple_variant_Flag_Flag, tuple_vector_Module, tuple_vector_i32_i32,
};
use crate::test_::unittests::copies::lib::variant::{
    variant_00fe, variant_09ab, variant_1f78, variant_37e9, variant_CopyableAny_dc04, variant_CopyableAny_f486,
    variant_ElementOfImplCorpusType_i32, variant_ElementOfImplCorpusType_u32, variant_Flag_Flag,
    variant_FunctionType_a37b, variant_GenericKind_u32, variant_NumType_RefType, variant_d3fa, variant_e1d0,
    variant_ede0, variant_i8_ElementOfImplCorpusType,
};
use crate::test_::unittests::copies::src::compiler::persistent_map::PersistentMap_i32_i32;
use crate::test_::unittests::copies::src::handles::handles::{
    DirectHandleUnchecked_HeapNumber, DirectHandleUnchecked_JSObject,
};
use crate::test_::unittests::copies::src::maglev::hamt::HAMT_i32_i32_Iterator__StackEntry;
use crate::test_::unittests::copies::src::maglev::maglev_kna_map::{
    KnaMap_i32_KnaMap_i32_i32_4_4_LeafNode, KnaMap_i32_KnaMap_i32_i32_4_4_TreeNodeBase,
    KnaMap_i32_MockNodeInfo_4_LeafNode, KnaMap_i32_MockNodeInfo_4_TreeNodeBase, KnaMap_i32_i32_4_LeafNode,
    KnaMap_i32_i32_4_TreeNodeBase, KnaMap_i32_i32_LeafNode, KnaMap_i32_i32_TreeNodeBase,
    KnaMap_u32_MockAvailableExpression_4_LeafNode, KnaMap_u32_MockAvailableExpression_4_TreeNodeBase,
};
use crate::test_::unittests::copies::test_::common::collector::Collector_i32_Chunk;
use crate::test_::unittests::copies::third_party::abseil_cpp::absl::container::internal::container_memory::{
    AlignedType_1, AlignedType_2,
};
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
use crate::test_::unittests::heap::strong_root_allocator_unittest::{
    StrongRootAllocatorTest_StructNotRetained_Test_TestBody_Wrapped,
    StrongRootAllocatorTest_VectorOfStructNotRetained_Test_TestBody_Wrapped,
};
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
use crate::test_::unittests::wasm::simd_cross_compiler_determinism_fuzztest::{FuzzBinopOp, FuzzExtMulPairwiseTree};
use crate::test_::unittests::wasm::trap_handler_native_unittest::TrapHandlerStyle;
use crate::test_::unittests::wasm::type_canonicalization_fuzztest::{
    ArrayType, FieldType, FunctionType, Module, NumType, RecursionGroup, RefType, StructType, SubType, ValType,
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
use crate::third_party::fuzztest::src::fuzztest::internal::runtime::{FuzzTest, FuzzTestFuzzerImpl_Input};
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
use crate::third_party::re2::src::re2::nfa::{NFA_AddState, NFA_Thread};
use crate::third_party::re2::src::re2::onepass::InstCond;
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

#[inline]
pub unsafe fn __Cr___libcpp_allocate_Chunk___element_count_usize_35_3ed6f(
    __n: __element_count,
    __align: usize,
) -> *mut ChunkSource_Chunk {
    let size: usize = __n.wrapping_mul(size_of::<ChunkSource_Chunk>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut ChunkSource_Chunk;
    }
    rt::operator_new(size) as *mut ChunkSource_Chunk
}

#[inline]
pub unsafe fn __Cr___libcpp_allocate_AlignedSpace___element_count_usize_35_c09d7(
    __n: __element_count,
    __align: usize,
) -> *mut FlagOps_string_AlignedSpace {
    let size: usize = __n.wrapping_mul(size_of::<FlagOps_string_AlignedSpace>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut FlagOps_string_AlignedSpace;
    }
    rt::operator_new(size) as *mut FlagOps_string_AlignedSpace
}

#[inline]
pub unsafe fn __Cr___libcpp_allocate_AlignedSpace___element_count_usize_35_9fe93(
    __n: __element_count,
    __align: usize,
) -> *mut FlagOps_bool_AlignedSpace {
    let size: usize = __n.wrapping_mul(size_of::<FlagOps_bool_AlignedSpace>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut FlagOps_bool_AlignedSpace;
    }
    rt::operator_new(size) as *mut FlagOps_bool_AlignedSpace
}

#[inline]
pub unsafe fn __Cr___libcpp_allocate_AlignedSpace___element_count_usize_35_27ca6(
    __n: __element_count,
    __align: usize,
) -> *mut FlagOps_TimeBudgetType_AlignedSpace {
    let size: usize = __n.wrapping_mul(size_of::<FlagOps_TimeBudgetType_AlignedSpace>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut FlagOps_TimeBudgetType_AlignedSpace;
    }
    rt::operator_new(size) as *mut FlagOps_TimeBudgetType_AlignedSpace
}

#[inline]
pub unsafe fn __Cr___libcpp_allocate_AlignedSpace___element_count_usize_35_90fd3(
    __n: __element_count,
    __align: usize,
) -> *mut FlagOps_Duration_AlignedSpace {
    let size: usize = __n.wrapping_mul(size_of::<FlagOps_Duration_AlignedSpace>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut FlagOps_Duration_AlignedSpace;
    }
    rt::operator_new(size) as *mut FlagOps_Duration_AlignedSpace
}

#[inline]
pub unsafe fn __Cr___libcpp_allocate_AlignedSpace___element_count_usize_35_af6a0(
    __n: __element_count,
    __align: usize,
) -> *mut FlagOps_optional_string_AlignedSpace {
    let size: usize = __n.wrapping_mul(size_of::<FlagOps_optional_string_AlignedSpace>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut FlagOps_optional_string_AlignedSpace;
    }
    rt::operator_new(size) as *mut FlagOps_optional_string_AlignedSpace
}

#[inline]
pub unsafe fn __Cr___libcpp_allocate_AlignedSpace___element_count_usize_35_fd1ad(
    __n: __element_count,
    __align: usize,
) -> *mut FlagOps_optional_bool_AlignedSpace {
    let size: usize = __n.wrapping_mul(size_of::<FlagOps_optional_bool_AlignedSpace>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut FlagOps_optional_bool_AlignedSpace;
    }
    rt::operator_new(size) as *mut FlagOps_optional_bool_AlignedSpace
}

#[inline]
pub unsafe fn __Cr___libcpp_allocate_AlignedSpace___element_count_usize_35_4759a(
    __n: __element_count,
    __align: usize,
) -> *mut FlagOps_usize_AlignedSpace {
    let size: usize = __n.wrapping_mul(size_of::<FlagOps_usize_AlignedSpace>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut FlagOps_usize_AlignedSpace;
    }
    rt::operator_new(size) as *mut FlagOps_usize_AlignedSpace
}

#[inline]
pub unsafe fn __Cr___libcpp_allocate_AlignedSpace___element_count_usize_35_9c525(
    __n: __element_count,
    __align: usize,
) -> *mut FlagOps_optional_usize_AlignedSpace {
    let size: usize = __n.wrapping_mul(size_of::<FlagOps_optional_usize_AlignedSpace>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut FlagOps_optional_usize_AlignedSpace;
    }
    rt::operator_new(size) as *mut FlagOps_optional_usize_AlignedSpace
}

#[inline]
pub unsafe fn __libcpp_allocate_GenerationLimit(
    __n: __element_count,
    __align: usize,
) -> *mut Heap_GenerationSizesFromHeapSize_Test_TestBody_GenerationLimit {
    let size: usize = __n.wrapping_mul(size_of::<Heap_GenerationSizesFromHeapSize_Test_TestBody_GenerationLimit>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align)
            as *mut Heap_GenerationSizesFromHeapSize_Test_TestBody_GenerationLimit;
    }
    rt::operator_new(size) as *mut Heap_GenerationSizesFromHeapSize_Test_TestBody_GenerationLimit
}

#[inline]
pub unsafe fn __Cr___libcpp_allocate_Value___element_count_usize_35_9f0e5(
    __n: __element_count,
    __align: usize,
) -> *mut Value {
    let size: usize = __n.wrapping_mul(size_of::<Value>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut Value;
    }
    rt::operator_new(size) as *mut Value
}

#[inline]
pub unsafe fn __libcpp_allocate_LastEdgeAndCounter(
    __n: __element_count,
    __align: usize,
) -> *mut RegexpDFA_FindPathWithinLengthDFS_LastEdgeAndCounter {
    let size: usize = __n.wrapping_mul(size_of::<RegexpDFA_FindPathWithinLengthDFS_LastEdgeAndCounter>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut RegexpDFA_FindPathWithinLengthDFS_LastEdgeAndCounter;
    }
    rt::operator_new(size) as *mut RegexpDFA_FindPathWithinLengthDFS_LastEdgeAndCounter
}

#[inline]
pub unsafe fn __libcpp_allocate_OldLimit(
    __n: __element_count,
    __align: usize,
) -> *mut HeapTest_ExpectedGenerationLimitsForPhysicalMemory_Test_TestBody_OldLimit {
    let size: usize =
        __n.wrapping_mul(size_of::<HeapTest_ExpectedGenerationLimitsForPhysicalMemory_Test_TestBody_OldLimit>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align)
            as *mut HeapTest_ExpectedGenerationLimitsForPhysicalMemory_Test_TestBody_OldLimit;
    }
    rt::operator_new(size) as *mut HeapTest_ExpectedGenerationLimitsForPhysicalMemory_Test_TestBody_OldLimit
}

#[inline]
pub unsafe fn __Cr___libcpp_allocate_TestCase___element_count_usize_35_141a6(
    __n: __element_count,
    __align: usize,
) -> *mut EncodeDecodeString8Test_ErrorCases_Test_TestBody_TestCase {
    let size: usize = __n.wrapping_mul(size_of::<EncodeDecodeString8Test_ErrorCases_Test_TestBody_TestCase>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align)
            as *mut EncodeDecodeString8Test_ErrorCases_Test_TestBody_TestCase;
    }
    rt::operator_new(size) as *mut EncodeDecodeString8Test_ErrorCases_Test_TestBody_TestCase
}

#[inline]
pub unsafe fn __Cr___libcpp_allocate_TestCase___element_count_usize_35_c333b(
    __n: __element_count,
    __align: usize,
) -> *mut EncodeDecodeString16Test_ErrorCases_Test_TestBody_TestCase {
    let size: usize = __n.wrapping_mul(size_of::<EncodeDecodeString16Test_ErrorCases_Test_TestBody_TestCase>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align)
            as *mut EncodeDecodeString16Test_ErrorCases_Test_TestBody_TestCase;
    }
    rt::operator_new(size) as *mut EncodeDecodeString16Test_ErrorCases_Test_TestBody_TestCase
}

#[inline]
pub unsafe fn __Cr___libcpp_allocate_TestCase___element_count_usize_35_11149(
    __n: __element_count,
    __align: usize,
) -> *mut EncodeDecodeBinaryTest_ErrorCases_Test_TestBody_TestCase {
    let size: usize = __n.wrapping_mul(size_of::<EncodeDecodeBinaryTest_ErrorCases_Test_TestBody_TestCase>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align)
            as *mut EncodeDecodeBinaryTest_ErrorCases_Test_TestBody_TestCase;
    }
    rt::operator_new(size) as *mut EncodeDecodeBinaryTest_ErrorCases_Test_TestBody_TestCase
}

#[inline]
pub unsafe fn __Cr___libcpp_allocate_TestCase___element_count_usize_35_39c9b(
    __n: __element_count,
    __align: usize,
) -> *mut EncodeDecodeInt32Test_DecodeErrorCases_Test_TestBody_TestCase {
    let size: usize = __n.wrapping_mul(size_of::<EncodeDecodeInt32Test_DecodeErrorCases_Test_TestBody_TestCase>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align)
            as *mut EncodeDecodeInt32Test_DecodeErrorCases_Test_TestBody_TestCase;
    }
    rt::operator_new(size) as *mut EncodeDecodeInt32Test_DecodeErrorCases_Test_TestBody_TestCase
}

#[inline]
pub unsafe fn __Cr___libcpp_allocate_Wrapped___element_count_usize_35_85ffa(
    __n: __element_count,
    __align: usize,
) -> *mut StrongRootAllocatorTest_StructNotRetained_Test_TestBody_Wrapped {
    let size: usize = __n.wrapping_mul(size_of::<StrongRootAllocatorTest_StructNotRetained_Test_TestBody_Wrapped>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align)
            as *mut StrongRootAllocatorTest_StructNotRetained_Test_TestBody_Wrapped;
    }
    rt::operator_new(size) as *mut StrongRootAllocatorTest_StructNotRetained_Test_TestBody_Wrapped
}

#[inline]
pub unsafe fn __Cr___libcpp_allocate_Wrapped___element_count_usize_35_ef00b(
    __n: __element_count,
    __align: usize,
) -> *mut StrongRootAllocatorTest_VectorOfStructNotRetained_Test_TestBody_Wrapped {
    let size: usize =
        __n.wrapping_mul(size_of::<StrongRootAllocatorTest_VectorOfStructNotRetained_Test_TestBody_Wrapped>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align)
            as *mut StrongRootAllocatorTest_VectorOfStructNotRetained_Test_TestBody_Wrapped;
    }
    rt::operator_new(size) as *mut StrongRootAllocatorTest_VectorOfStructNotRetained_Test_TestBody_Wrapped
}

#[inline]
pub unsafe fn __libcpp_allocate_YoungLimit(
    __n: __element_count,
    __align: usize,
) -> *mut HeapTest_ExpectedGenerationLimitsForPhysicalMemory_Test_TestBody_YoungLimit {
    let size: usize =
        __n.wrapping_mul(size_of::<HeapTest_ExpectedGenerationLimitsForPhysicalMemory_Test_TestBody_YoungLimit>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align)
            as *mut HeapTest_ExpectedGenerationLimitsForPhysicalMemory_Test_TestBody_YoungLimit;
    }
    rt::operator_new(size) as *mut HeapTest_ExpectedGenerationLimitsForPhysicalMemory_Test_TestBody_YoungLimit
}

#[inline]
pub unsafe fn __libcpp_allocate_AnyInvocable_fn(
    __n: __element_count,
    __align: usize,
) -> *mut absl_AnyInvocable_fn_1c00c {
    let size: usize = __n.wrapping_mul(size_of::<absl_AnyInvocable_fn_1c00c>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut absl_AnyInvocable_fn_1c00c;
    }
    rt::operator_new(size) as *mut absl_AnyInvocable_fn_1c00c
}

#[inline]
pub unsafe fn __libcpp_allocate_AlignedType_1(__n: __element_count, __align: usize) -> *mut AlignedType_1 {
    let size: usize = __n.wrapping_mul(size_of::<AlignedType_1>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut AlignedType_1;
    }
    rt::operator_new(size) as *mut AlignedType_1
}

#[inline]
pub unsafe fn __libcpp_allocate_AlignedType_2(__n: __element_count, __align: usize) -> *mut AlignedType_2 {
    let size: usize = __n.wrapping_mul(size_of::<AlignedType_2>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut AlignedType_2;
    }
    rt::operator_new(size) as *mut AlignedType_2
}

#[inline]
pub unsafe fn __libcpp_allocate_const_string_ptr(__n: __element_count, __align: usize) -> *mut *const string {
    let size: usize = __n.wrapping_mul(size_of::<*const string>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *const string;
    }
    rt::operator_new(size) as *mut *const string
}

#[inline]
pub unsafe fn __libcpp_allocate_dce7(__n: __element_count, __align: usize) -> *mut *const MatcherDescriberInterface {
    let size: usize = __n.wrapping_mul(size_of::<*const MatcherDescriberInterface>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *const MatcherDescriberInterface;
    }
    rt::operator_new(size) as *mut *const MatcherDescriberInterface
}

#[inline]
pub unsafe fn __libcpp_allocate_const_TestInfo_ptr(__n: __element_count, __align: usize) -> *mut *const TestInfo {
    let size: usize = __n.wrapping_mul(size_of::<*const TestInfo>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *const TestInfo;
    }
    rt::operator_new(size) as *mut *const TestInfo
}

#[inline]
pub unsafe fn __libcpp_allocate_7f8a(__n: __element_count, __align: usize) -> *mut *const SnapshotSourceScopeData {
    let size: usize = __n.wrapping_mul(size_of::<*const SnapshotSourceScopeData>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *const SnapshotSourceScopeData;
    }
    rt::operator_new(size) as *mut *const SnapshotSourceScopeData
}

#[inline]
pub unsafe fn __libcpp_allocate_const_HeapGraphEdge_ptr(
    __n: __element_count,
    __align: usize,
) -> *mut *const HeapGraphEdge {
    let size: usize = __n.wrapping_mul(size_of::<*const HeapGraphEdge>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *const HeapGraphEdge;
    }
    rt::operator_new(size) as *mut *const HeapGraphEdge
}

#[inline]
pub unsafe fn __libcpp_allocate_const_Operator_ptr(__n: __element_count, __align: usize) -> *mut *const Operator {
    let size: usize = __n.wrapping_mul(size_of::<*const Operator>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *const Operator;
    }
    rt::operator_new(size) as *mut *const Operator
}

#[inline]
pub unsafe fn __libcpp_allocate_const_SubType_ptr(__n: __element_count, __align: usize) -> *mut *const SubType {
    let size: usize = __n.wrapping_mul(size_of::<*const SubType>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *const SubType;
    }
    rt::operator_new(size) as *mut *const SubType
}

#[inline]
pub unsafe fn __libcpp_allocate_const_void_ptr(__n: __element_count, __align: usize) -> *mut *const rt::c_void {
    let size: usize = __n.wrapping_mul(size_of::<*const rt::c_void>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *const rt::c_void;
    }
    rt::operator_new(size) as *mut *const rt::c_void
}

#[inline]
pub unsafe fn __libcpp_allocate_CustomSpaceIndex(__n: __element_count, __align: usize) -> *mut CustomSpaceIndex {
    let size: usize = __n.wrapping_mul(size_of::<CustomSpaceIndex>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut CustomSpaceIndex;
    }
    rt::operator_new(size) as *mut CustomSpaceIndex
}

#[inline]
pub unsafe fn __libcpp_allocate_Block(__n: __element_count, __align: usize) -> *mut Block {
    let size: usize = __n.wrapping_mul(size_of::<Block>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut Block;
    }
    rt::operator_new(size) as *mut Block
}

#[inline]
pub unsafe fn __libcpp_allocate_Allocation(
    __n: __element_count,
    __align: usize,
) -> *mut TestAllocationSampler_Allocation {
    let size: usize = __n.wrapping_mul(size_of::<TestAllocationSampler_Allocation>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut TestAllocationSampler_Allocation;
    }
    rt::operator_new(size) as *mut TestAllocationSampler_Allocation
}

#[inline]
pub unsafe fn __libcpp_allocate_3dd4(
    __n: __element_count,
    __align: usize,
) -> *mut BasicCrossThreadPersistent_GCed_69a7 {
    let size: usize = __n.wrapping_mul(size_of::<BasicCrossThreadPersistent_GCed_69a7>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut BasicCrossThreadPersistent_GCed_69a7;
    }
    rt::operator_new(size) as *mut BasicCrossThreadPersistent_GCed_69a7
}

#[inline]
pub unsafe fn __libcpp_allocate_5df8(
    __n: __element_count,
    __align: usize,
) -> *mut BasicCrossThreadPersistent_GCed_e4e9 {
    let size: usize = __n.wrapping_mul(size_of::<BasicCrossThreadPersistent_GCed_e4e9>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut BasicCrossThreadPersistent_GCed_e4e9;
    }
    rt::operator_new(size) as *mut BasicCrossThreadPersistent_GCed_e4e9
}

#[inline]
pub unsafe fn __libcpp_allocate_6224(__n: __element_count, __align: usize) -> *mut BasicMember_GCed_50b4 {
    let size: usize = __n.wrapping_mul(size_of::<BasicMember_GCed_50b4>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut BasicMember_GCed_50b4;
    }
    rt::operator_new(size) as *mut BasicMember_GCed_50b4
}

#[inline]
pub unsafe fn __libcpp_allocate_dbf0(
    __n: __element_count,
    __align: usize,
) -> *mut internal_BasicPersistent_GCed_StrongPersistentPolicy_cfae4 {
    let size: usize = __n.wrapping_mul(size_of::<internal_BasicPersistent_GCed_StrongPersistentPolicy_cfae4>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align)
            as *mut internal_BasicPersistent_GCed_StrongPersistentPolicy_cfae4;
    }
    rt::operator_new(size) as *mut internal_BasicPersistent_GCed_StrongPersistentPolicy_cfae4
}

#[inline]
pub unsafe fn __libcpp_allocate_47c9(
    __n: __element_count,
    __align: usize,
) -> *mut internal_BasicPersistent_GCed_WeakPersistentPolicy_648e9 {
    let size: usize = __n.wrapping_mul(size_of::<internal_BasicPersistent_GCed_WeakPersistentPolicy_648e9>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align)
            as *mut internal_BasicPersistent_GCed_WeakPersistentPolicy_648e9;
    }
    rt::operator_new(size) as *mut internal_BasicPersistent_GCed_WeakPersistentPolicy_648e9
}

#[inline]
pub unsafe fn __libcpp_allocate_748b(__n: __element_count, __align: usize) -> *mut BasicPersistent_GCed_131072_161b {
    let size: usize = __n.wrapping_mul(size_of::<BasicPersistent_GCed_131072_161b>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut BasicPersistent_GCed_131072_161b;
    }
    rt::operator_new(size) as *mut BasicPersistent_GCed_131072_161b
}

#[inline]
pub unsafe fn __libcpp_allocate_7721(
    __n: __element_count,
    __align: usize,
) -> *mut BasicPersistent_GCed_240_StrongPersistentPolicy {
    let size: usize = __n.wrapping_mul(size_of::<BasicPersistent_GCed_240_StrongPersistentPolicy>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut BasicPersistent_GCed_240_StrongPersistentPolicy;
    }
    rt::operator_new(size) as *mut BasicPersistent_GCed_240_StrongPersistentPolicy
}

#[inline]
pub unsafe fn __libcpp_allocate_105c(
    __n: __element_count,
    __align: usize,
) -> *mut BasicPersistent_GCed_8_StrongPersistentPolicy {
    let size: usize = __n.wrapping_mul(size_of::<BasicPersistent_GCed_8_StrongPersistentPolicy>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut BasicPersistent_GCed_8_StrongPersistentPolicy;
    }
    rt::operator_new(size) as *mut BasicPersistent_GCed_8_StrongPersistentPolicy
}

#[inline]
pub unsafe fn __libcpp_allocate_44f3(__n: __element_count, __align: usize) -> *mut BasicPersistent_EphemeronKey_9f7d {
    let size: usize = __n.wrapping_mul(size_of::<BasicPersistent_EphemeronKey_9f7d>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut BasicPersistent_EphemeronKey_9f7d;
    }
    rt::operator_new(size) as *mut BasicPersistent_EphemeronKey_9f7d
}

#[inline]
pub unsafe fn __libcpp_allocate_HeapObjectHeader_ptr(
    __n: __element_count,
    __align: usize,
) -> *mut *mut HeapObjectHeader {
    let size: usize = __n.wrapping_mul(size_of::<*mut HeapObjectHeader>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut HeapObjectHeader;
    }
    rt::operator_new(size) as *mut *mut HeapObjectHeader
}

#[inline]
pub unsafe fn __libcpp_allocate_CopyableAny(__n: __element_count, __align: usize) -> *mut CopyableAny {
    let size: usize = __n.wrapping_mul(size_of::<CopyableAny>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut CopyableAny;
    }
    rt::operator_new(size) as *mut CopyableAny
}

#[inline]
pub unsafe fn __libcpp_allocate_DictionaryEntry_string(
    __n: __element_count,
    __align: usize,
) -> *mut DictionaryEntry_string {
    let size: usize = __n.wrapping_mul(size_of::<DictionaryEntry_string>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut DictionaryEntry_string;
    }
    rt::operator_new(size) as *mut DictionaryEntry_string
}

#[inline]
pub unsafe fn __libcpp_allocate_DictionaryEntry_vector_i32(
    __n: __element_count,
    __align: usize,
) -> *mut DictionaryEntry_vector_i32 {
    let size: usize = __n.wrapping_mul(size_of::<DictionaryEntry_vector_i32>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut DictionaryEntry_vector_i32;
    }
    rt::operator_new(size) as *mut DictionaryEntry_vector_i32
}

#[inline]
pub unsafe fn __libcpp_allocate_DictionaryEntry_vector_u8(
    __n: __element_count,
    __align: usize,
) -> *mut DictionaryEntry_vector_u8 {
    let size: usize = __n.wrapping_mul(size_of::<DictionaryEntry_vector_u8>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut DictionaryEntry_vector_u8;
    }
    rt::operator_new(size) as *mut DictionaryEntry_vector_u8
}

#[inline]
pub unsafe fn __libcpp_allocate_DictionaryEntry_vector_u16(
    __n: __element_count,
    __align: usize,
) -> *mut DictionaryEntry_vector_u16 {
    let size: usize = __n.wrapping_mul(size_of::<DictionaryEntry_vector_u16>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut DictionaryEntry_vector_u16;
    }
    rt::operator_new(size) as *mut DictionaryEntry_vector_u16
}

#[inline]
pub unsafe fn __libcpp_allocate_ElementOfImplCorpusType(
    __n: __element_count,
    __align: usize,
) -> *mut ElementOfImplCorpusType {
    let size: usize = __n.wrapping_mul(size_of::<ElementOfImplCorpusType>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut ElementOfImplCorpusType;
    }
    rt::operator_new(size) as *mut ElementOfImplCorpusType
}

#[inline]
pub unsafe fn __libcpp_allocate_FilePathAndData(__n: __element_count, __align: usize) -> *mut FilePathAndData {
    let size: usize = __n.wrapping_mul(size_of::<FilePathAndData>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut FilePathAndData;
    }
    rt::operator_new(size) as *mut FilePathAndData
}

#[inline]
pub unsafe fn __libcpp_allocate_FuzzTest_ptr(__n: __element_count, __align: usize) -> *mut *mut FuzzTest {
    let size: usize = __n.wrapping_mul(size_of::<*mut FuzzTest>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut FuzzTest;
    }
    rt::operator_new(size) as *mut *mut FuzzTest
}

#[inline]
pub unsafe fn __libcpp_allocate_FuzzTest(__n: __element_count, __align: usize) -> *mut FuzzTest {
    let size: usize = __n.wrapping_mul(size_of::<FuzzTest>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut FuzzTest;
    }
    rt::operator_new(size) as *mut FuzzTest
}

#[inline]
pub unsafe fn __libcpp_allocate_Input_ptr(__n: __element_count, __align: usize) -> *mut *mut FuzzTestFuzzerImpl_Input {
    let size: usize = __n.wrapping_mul(size_of::<*mut FuzzTestFuzzerImpl_Input>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut FuzzTestFuzzerImpl_Input;
    }
    rt::operator_new(size) as *mut *mut FuzzTestFuzzerImpl_Input
}

#[inline]
pub unsafe fn __libcpp_allocate_Input(__n: __element_count, __align: usize) -> *mut FuzzTestFuzzerImpl_Input {
    let size: usize = __n.wrapping_mul(size_of::<FuzzTestFuzzerImpl_Input>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut FuzzTestFuzzerImpl_Input;
    }
    rt::operator_new(size) as *mut FuzzTestFuzzerImpl_Input
}

#[inline]
pub unsafe fn __libcpp_allocate_Edge(__n: __element_count, __align: usize) -> *mut RegexpDFA_Edge {
    let size: usize = __n.wrapping_mul(size_of::<RegexpDFA_Edge>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut RegexpDFA_Edge;
    }
    rt::operator_new(size) as *mut RegexpDFA_Edge
}

#[inline]
pub unsafe fn __libcpp_allocate_StateTransition(
    __n: __element_count,
    __align: usize,
) -> *mut RegexpDFA_State_StateTransition {
    let size: usize = __n.wrapping_mul(size_of::<RegexpDFA_State_StateTransition>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut RegexpDFA_State_StateTransition;
    }
    rt::operator_new(size) as *mut RegexpDFA_State_StateTransition
}

#[inline]
pub unsafe fn __libcpp_allocate_State(__n: __element_count, __align: usize) -> *mut RegexpDFA_State {
    let size: usize = __n.wrapping_mul(size_of::<RegexpDFA_State>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut RegexpDFA_State;
    }
    rt::operator_new(size) as *mut RegexpDFA_State
}

#[inline]
pub unsafe fn __libcpp_allocate_ASTNode_ptr(__n: __element_count, __align: usize) -> *mut *mut ASTNode {
    let size: usize = __n.wrapping_mul(size_of::<*mut ASTNode>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut ASTNode;
    }
    rt::operator_new(size) as *mut *mut ASTNode
}

#[inline]
pub unsafe fn __libcpp_allocate_ASTNode(__n: __element_count, __align: usize) -> *mut ASTNode {
    let size: usize = __n.wrapping_mul(size_of::<ASTNode>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut ASTNode;
    }
    rt::operator_new(size) as *mut ASTNode
}

#[inline]
pub unsafe fn __libcpp_allocate_IRObject(__n: __element_count, __align: usize) -> *mut IRObject {
    let size: usize = __n.wrapping_mul(size_of::<IRObject>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut IRObject;
    }
    rt::operator_new(size) as *mut IRObject
}

#[inline]
pub unsafe fn __libcpp_allocate_State_ptr_ptr(__n: __element_count, __align: usize) -> *mut *mut *mut DFA_State {
    let size: usize = __n.wrapping_mul(size_of::<*mut *mut DFA_State>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut *mut DFA_State;
    }
    rt::operator_new(size) as *mut *mut *mut DFA_State
}

#[inline]
pub unsafe fn __libcpp_allocate_State_ptr(__n: __element_count, __align: usize) -> *mut *mut DFA_State {
    let size: usize = __n.wrapping_mul(size_of::<*mut DFA_State>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut DFA_State;
    }
    rt::operator_new(size) as *mut *mut DFA_State
}

#[inline]
pub unsafe fn __libcpp_allocate_Frame(__n: __element_count, __align: usize) -> *mut Frame {
    let size: usize = __n.wrapping_mul(size_of::<Frame>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut Frame;
    }
    rt::operator_new(size) as *mut Frame
}

#[inline]
pub unsafe fn __libcpp_allocate_InstCond(__n: __element_count, __align: usize) -> *mut InstCond {
    let size: usize = __n.wrapping_mul(size_of::<InstCond>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut InstCond;
    }
    rt::operator_new(size) as *mut InstCond
}

#[inline]
pub unsafe fn __libcpp_allocate_Job(__n: __element_count, __align: usize) -> *mut Job {
    let size: usize = __n.wrapping_mul(size_of::<Job>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut Job;
    }
    rt::operator_new(size) as *mut Job
}

#[inline]
pub unsafe fn __libcpp_allocate_AddState(__n: __element_count, __align: usize) -> *mut NFA_AddState {
    let size: usize = __n.wrapping_mul(size_of::<NFA_AddState>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut NFA_AddState;
    }
    rt::operator_new(size) as *mut NFA_AddState
}

#[inline]
pub unsafe fn __libcpp_allocate_Thread_ptr(__n: __element_count, __align: usize) -> *mut *mut NFA_Thread {
    let size: usize = __n.wrapping_mul(size_of::<*mut NFA_Thread>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut NFA_Thread;
    }
    rt::operator_new(size) as *mut *mut NFA_Thread
}

#[inline]
pub unsafe fn __libcpp_allocate_Thread(__n: __element_count, __align: usize) -> *mut NFA_Thread {
    let size: usize = __n.wrapping_mul(size_of::<NFA_Thread>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut NFA_Thread;
    }
    rt::operator_new(size) as *mut NFA_Thread
}

#[inline]
pub unsafe fn __libcpp_allocate_Prefilter_ptr(__n: __element_count, __align: usize) -> *mut *mut Prefilter {
    let size: usize = __n.wrapping_mul(size_of::<*mut Prefilter>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut Prefilter;
    }
    rt::operator_new(size) as *mut *mut Prefilter
}

#[inline]
pub unsafe fn __libcpp_allocate_Entry(__n: __element_count, __align: usize) -> *mut PrefilterTree_Entry {
    let size: usize = __n.wrapping_mul(size_of::<PrefilterTree_Entry>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut PrefilterTree_Entry;
    }
    rt::operator_new(size) as *mut PrefilterTree_Entry
}

#[inline]
pub unsafe fn __libcpp_allocate_Inst(__n: __element_count, __align: usize) -> *mut Prog_Inst {
    let size: usize = __n.wrapping_mul(size_of::<Prog_Inst>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut Prog_Inst;
    }
    rt::operator_new(size) as *mut Prog_Inst
}

#[inline]
pub unsafe fn __libcpp_allocate_RE2_ptr(__n: __element_count, __align: usize) -> *mut *mut RE2 {
    let size: usize = __n.wrapping_mul(size_of::<*mut RE2>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut RE2;
    }
    rt::operator_new(size) as *mut *mut RE2
}

#[inline]
pub unsafe fn __libcpp_allocate_Regexp_ptr(__n: __element_count, __align: usize) -> *mut *mut Regexp {
    let size: usize = __n.wrapping_mul(size_of::<*mut Regexp>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut Regexp;
    }
    rt::operator_new(size) as *mut *mut Regexp
}

#[inline]
pub unsafe fn __libcpp_allocate_RuneRange(__n: __element_count, __align: usize) -> *mut RuneRange {
    let size: usize = __n.wrapping_mul(size_of::<RuneRange>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut RuneRange;
    }
    rt::operator_new(size) as *mut RuneRange
}

#[inline]
pub unsafe fn __Cr___libcpp_allocate_IndexValue___element_count_usize_35_15176(
    __n: __element_count,
    __align: usize,
) -> *mut SparseArray_i32_IndexValue {
    let size: usize = __n.wrapping_mul(size_of::<SparseArray_i32_IndexValue>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut SparseArray_i32_IndexValue;
    }
    rt::operator_new(size) as *mut SparseArray_i32_IndexValue
}

#[inline]
pub unsafe fn __Cr___libcpp_allocate_IndexValue___element_count_usize_35_87f70(
    __n: __element_count,
    __align: usize,
) -> *mut SparseArray_Thread_ptr_IndexValue {
    let size: usize = __n.wrapping_mul(size_of::<SparseArray_Thread_ptr_IndexValue>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut SparseArray_Thread_ptr_IndexValue;
    }
    rt::operator_new(size) as *mut SparseArray_Thread_ptr_IndexValue
}

#[inline]
pub unsafe fn __libcpp_allocate_Splice(__n: __element_count, __align: usize) -> *mut Splice {
    let size: usize = __n.wrapping_mul(size_of::<Splice>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut Splice;
    }
    rt::operator_new(size) as *mut Splice
}

#[inline]
pub unsafe fn __libcpp_allocate_WalkState_bool_ptr(__n: __element_count, __align: usize) -> *mut *mut WalkState_bool {
    let size: usize = __n.wrapping_mul(size_of::<*mut WalkState_bool>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut WalkState_bool;
    }
    rt::operator_new(size) as *mut *mut WalkState_bool
}

#[inline]
pub unsafe fn __libcpp_allocate_WalkState_bool(__n: __element_count, __align: usize) -> *mut WalkState_bool {
    let size: usize = __n.wrapping_mul(size_of::<WalkState_bool>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut WalkState_bool;
    }
    rt::operator_new(size) as *mut WalkState_bool
}

#[inline]
pub unsafe fn __libcpp_allocate_WalkState_i32_ptr(__n: __element_count, __align: usize) -> *mut *mut WalkState_i32 {
    let size: usize = __n.wrapping_mul(size_of::<*mut WalkState_i32>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut WalkState_i32;
    }
    rt::operator_new(size) as *mut *mut WalkState_i32
}

#[inline]
pub unsafe fn __libcpp_allocate_WalkState_i32(__n: __element_count, __align: usize) -> *mut WalkState_i32 {
    let size: usize = __n.wrapping_mul(size_of::<WalkState_i32>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut WalkState_i32;
    }
    rt::operator_new(size) as *mut WalkState_i32
}

#[inline]
pub unsafe fn __libcpp_allocate_WalkState_Frag_ptr(__n: __element_count, __align: usize) -> *mut *mut WalkState_Frag {
    let size: usize = __n.wrapping_mul(size_of::<*mut WalkState_Frag>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut WalkState_Frag;
    }
    rt::operator_new(size) as *mut *mut WalkState_Frag
}

#[inline]
pub unsafe fn __libcpp_allocate_WalkState_Frag(__n: __element_count, __align: usize) -> *mut WalkState_Frag {
    let size: usize = __n.wrapping_mul(size_of::<WalkState_Frag>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut WalkState_Frag;
    }
    rt::operator_new(size) as *mut WalkState_Frag
}

#[inline]
pub unsafe fn __libcpp_allocate_WalkState_Info_ptr_ptr(
    __n: __element_count,
    __align: usize,
) -> *mut *mut WalkState_Info_ptr {
    let size: usize = __n.wrapping_mul(size_of::<*mut WalkState_Info_ptr>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut WalkState_Info_ptr;
    }
    rt::operator_new(size) as *mut *mut WalkState_Info_ptr
}

#[inline]
pub unsafe fn __libcpp_allocate_WalkState_Info_ptr(__n: __element_count, __align: usize) -> *mut WalkState_Info_ptr {
    let size: usize = __n.wrapping_mul(size_of::<WalkState_Info_ptr>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut WalkState_Info_ptr;
    }
    rt::operator_new(size) as *mut WalkState_Info_ptr
}

#[inline]
pub unsafe fn __libcpp_allocate_WalkState_Regexp_ptr_ptr(
    __n: __element_count,
    __align: usize,
) -> *mut *mut WalkState_Regexp_ptr {
    let size: usize = __n.wrapping_mul(size_of::<*mut WalkState_Regexp_ptr>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut WalkState_Regexp_ptr;
    }
    rt::operator_new(size) as *mut *mut WalkState_Regexp_ptr
}

#[inline]
pub unsafe fn __libcpp_allocate_WalkState_Regexp_ptr(
    __n: __element_count,
    __align: usize,
) -> *mut WalkState_Regexp_ptr {
    let size: usize = __n.wrapping_mul(size_of::<WalkState_Regexp_ptr>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut WalkState_Regexp_ptr;
    }
    rt::operator_new(size) as *mut WalkState_Regexp_ptr
}

#[inline]
pub unsafe fn __libcpp_allocate_i8(__n: __element_count, __align: usize) -> *mut i8 {
    let size: usize = __n.wrapping_mul(size_of::<i8>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut i8;
    }
    rt::operator_new(size) as *mut i8
}

#[inline]
pub unsafe fn __libcpp_allocate_3805(__n: __element_count, __align: usize) -> *mut __hash_node_const_i8_ptr_void_ptr {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_const_i8_ptr_void_ptr>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __hash_node_const_i8_ptr_void_ptr;
    }
    rt::operator_new(size) as *mut __hash_node_const_i8_ptr_void_ptr
}

#[inline]
pub unsafe fn __libcpp_allocate_333d(
    __n: __element_count,
    __align: usize,
) -> *mut __hash_node_const_HeapEntry_ptr_void_ptr {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_const_HeapEntry_ptr_void_ptr>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __hash_node_const_HeapEntry_ptr_void_ptr;
    }
    rt::operator_new(size) as *mut __hash_node_const_HeapEntry_ptr_void_ptr
}

#[inline]
pub unsafe fn __libcpp_allocate_e0db(__n: __element_count, __align: usize) -> *mut __hash_node_0dda {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_0dda>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __hash_node_0dda;
    }
    rt::operator_new(size) as *mut __hash_node_0dda
}

#[inline]
pub unsafe fn __libcpp_allocate_3c08(__n: __element_count, __align: usize) -> *mut __hash_node_e83b {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_e83b>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __hash_node_e83b;
    }
    rt::operator_new(size) as *mut __hash_node_e83b
}

#[inline]
pub unsafe fn __libcpp_allocate_11e4(__n: __element_count, __align: usize) -> *mut __hash_node_5ff8 {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_5ff8>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __hash_node_5ff8;
    }
    rt::operator_new(size) as *mut __hash_node_5ff8
}

#[inline]
pub unsafe fn __libcpp_allocate_bfbd(__n: __element_count, __align: usize) -> *mut __hash_node_55b8 {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_55b8>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __hash_node_55b8;
    }
    rt::operator_new(size) as *mut __hash_node_55b8
}

#[inline]
pub unsafe fn __libcpp_allocate_ba22(__n: __element_count, __align: usize) -> *mut __hash_node_3016 {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_3016>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __hash_node_3016;
    }
    rt::operator_new(size) as *mut __hash_node_3016
}

#[inline]
pub unsafe fn __libcpp_allocate_0bb7(__n: __element_count, __align: usize) -> *mut __hash_node_85c7 {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_85c7>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __hash_node_85c7;
    }
    rt::operator_new(size) as *mut __hash_node_85c7
}

#[inline]
pub unsafe fn __libcpp_allocate_90bf(
    __n: __element_count,
    __align: usize,
) -> *mut __hash_node_InlineCacheState_void_ptr {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_InlineCacheState_void_ptr>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __hash_node_InlineCacheState_void_ptr;
    }
    rt::operator_new(size) as *mut __hash_node_InlineCacheState_void_ptr
}

#[inline]
pub unsafe fn __libcpp_allocate___hash_node_OpIndex_void_ptr(
    __n: __element_count,
    __align: usize,
) -> *mut __hash_node_OpIndex_void_ptr {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_OpIndex_void_ptr>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __hash_node_OpIndex_void_ptr;
    }
    rt::operator_new(size) as *mut __hash_node_OpIndex_void_ptr
}

#[inline]
pub unsafe fn __libcpp_allocate___hash_node_NodeType_void_ptr(
    __n: __element_count,
    __align: usize,
) -> *mut __hash_node_NodeType_void_ptr {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_NodeType_void_ptr>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __hash_node_NodeType_void_ptr;
    }
    rt::operator_new(size) as *mut __hash_node_NodeType_void_ptr
}

#[inline]
pub unsafe fn __libcpp_allocate_727e(
    __n: __element_count,
    __align: usize,
) -> *mut __Cr___hash_node_MockJobHandle_ptr_void_ptr_c3294 {
    let size: usize = __n.wrapping_mul(size_of::<__Cr___hash_node_MockJobHandle_ptr_void_ptr_c3294>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __Cr___hash_node_MockJobHandle_ptr_void_ptr_c3294;
    }
    rt::operator_new(size) as *mut __Cr___hash_node_MockJobHandle_ptr_void_ptr_c3294
}

#[inline]
pub unsafe fn __libcpp_allocate_e046(
    __n: __element_count,
    __align: usize,
) -> *mut __Cr___hash_node_MockJobHandle_ptr_void_ptr_7525d {
    let size: usize = __n.wrapping_mul(size_of::<__Cr___hash_node_MockJobHandle_ptr_void_ptr_7525d>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __Cr___hash_node_MockJobHandle_ptr_void_ptr_7525d;
    }
    rt::operator_new(size) as *mut __Cr___hash_node_MockJobHandle_ptr_void_ptr_7525d
}

#[inline]
pub unsafe fn __libcpp_allocate_42f2(
    __n: __element_count,
    __align: usize,
) -> *mut __hash_node_CanonicalTypeIndex_void_ptr {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_CanonicalTypeIndex_void_ptr>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __hash_node_CanonicalTypeIndex_void_ptr;
    }
    rt::operator_new(size) as *mut __hash_node_CanonicalTypeIndex_void_ptr
}

#[inline]
pub unsafe fn __libcpp_allocate_f1fa(__n: __element_count, __align: usize) -> *mut *mut __hash_node_base_a077 {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base_a077>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut __hash_node_base_a077;
    }
    rt::operator_new(size) as *mut *mut __hash_node_base_a077
}

#[inline]
pub unsafe fn __libcpp_allocate_7ac8(__n: __element_count, __align: usize) -> *mut *mut __hash_node_base_f664 {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base_f664>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut __hash_node_base_f664;
    }
    rt::operator_new(size) as *mut *mut __hash_node_base_f664
}

#[inline]
pub unsafe fn __libcpp_allocate_7c26(__n: __element_count, __align: usize) -> *mut *mut __hash_node_base_5ed9 {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base_5ed9>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut __hash_node_base_5ed9;
    }
    rt::operator_new(size) as *mut *mut __hash_node_base_5ed9
}

#[inline]
pub unsafe fn __libcpp_allocate_6d8b(__n: __element_count, __align: usize) -> *mut *mut __hash_node_base_ff68 {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base_ff68>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut __hash_node_base_ff68;
    }
    rt::operator_new(size) as *mut *mut __hash_node_base_ff68
}

#[inline]
pub unsafe fn __libcpp_allocate_b7ae(__n: __element_count, __align: usize) -> *mut *mut __hash_node_base_5e66 {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base_5e66>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut __hash_node_base_5e66;
    }
    rt::operator_new(size) as *mut *mut __hash_node_base_5e66
}

#[inline]
pub unsafe fn __libcpp_allocate_18b4(__n: __element_count, __align: usize) -> *mut *mut __hash_node_base_1b82 {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base_1b82>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut __hash_node_base_1b82;
    }
    rt::operator_new(size) as *mut *mut __hash_node_base_1b82
}

#[inline]
pub unsafe fn __libcpp_allocate_b65b(__n: __element_count, __align: usize) -> *mut *mut __hash_node_base_0efd {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base_0efd>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut __hash_node_base_0efd;
    }
    rt::operator_new(size) as *mut *mut __hash_node_base_0efd
}

#[inline]
pub unsafe fn __libcpp_allocate_bb7b(__n: __element_count, __align: usize) -> *mut *mut __hash_node_base_6bce {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base_6bce>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut __hash_node_base_6bce;
    }
    rt::operator_new(size) as *mut *mut __hash_node_base_6bce
}

#[inline]
pub unsafe fn __libcpp_allocate_d46c(__n: __element_count, __align: usize) -> *mut *mut __hash_node_base_5825 {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base_5825>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut __hash_node_base_5825;
    }
    rt::operator_new(size) as *mut *mut __hash_node_base_5825
}

#[inline]
pub unsafe fn __libcpp_allocate_b380(
    __n: __element_count,
    __align: usize,
) -> *mut *mut __hash_node_base___hash_node_OpIndex_void_ptr_ptr {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base___hash_node_OpIndex_void_ptr_ptr>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut __hash_node_base___hash_node_OpIndex_void_ptr_ptr;
    }
    rt::operator_new(size) as *mut *mut __hash_node_base___hash_node_OpIndex_void_ptr_ptr
}

#[inline]
pub unsafe fn __libcpp_allocate_58e5(__n: __element_count, __align: usize) -> *mut *mut __hash_node_base_4205 {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base_4205>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut __hash_node_base_4205;
    }
    rt::operator_new(size) as *mut *mut __hash_node_base_4205
}

#[inline]
pub unsafe fn __libcpp_allocate_effa(__n: __element_count, __align: usize) -> *mut *mut __hash_node_base_b491 {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base_b491>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut __hash_node_base_b491;
    }
    rt::operator_new(size) as *mut *mut __hash_node_base_b491
}

#[inline]
pub unsafe fn __libcpp_allocate_7274(__n: __element_count, __align: usize) -> *mut *mut __hash_node_base_8d7a {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base_8d7a>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut __hash_node_base_8d7a;
    }
    rt::operator_new(size) as *mut *mut __hash_node_base_8d7a
}

#[inline]
pub unsafe fn __libcpp_allocate_acca(__n: __element_count, __align: usize) -> *mut *mut __hash_node_base_f396 {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base_f396>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut __hash_node_base_f396;
    }
    rt::operator_new(size) as *mut *mut __hash_node_base_f396
}

#[inline]
pub unsafe fn __libcpp_allocate___list_node_CopyableAny_void_ptr(
    __n: __element_count,
    __align: usize,
) -> *mut __list_node_CopyableAny_void_ptr {
    let size: usize = __n.wrapping_mul(size_of::<__list_node_CopyableAny_void_ptr>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __list_node_CopyableAny_void_ptr;
    }
    rt::operator_new(size) as *mut __list_node_CopyableAny_void_ptr
}

#[inline]
pub unsafe fn __libcpp_allocate_74f3(
    __n: __element_count,
    __align: usize,
) -> *mut __list_node_ElementOfImplCorpusType_void_ptr {
    let size: usize = __n.wrapping_mul(size_of::<__list_node_ElementOfImplCorpusType_void_ptr>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __list_node_ElementOfImplCorpusType_void_ptr;
    }
    rt::operator_new(size) as *mut __list_node_ElementOfImplCorpusType_void_ptr
}

#[inline]
pub unsafe fn __libcpp_allocate___list_node_i32_void_ptr(
    __n: __element_count,
    __align: usize,
) -> *mut __list_node_i32_void_ptr {
    let size: usize = __n.wrapping_mul(size_of::<__list_node_i32_void_ptr>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __list_node_i32_void_ptr;
    }
    rt::operator_new(size) as *mut __list_node_i32_void_ptr
}

#[inline]
pub unsafe fn __libcpp_allocate_de44(__n: __element_count, __align: usize) -> *mut __list_node_261e {
    let size: usize = __n.wrapping_mul(size_of::<__list_node_261e>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __list_node_261e;
    }
    rt::operator_new(size) as *mut __list_node_261e
}

#[inline]
pub unsafe fn __libcpp_allocate___list_node_tuple_i8_void_ptr(
    __n: __element_count,
    __align: usize,
) -> *mut __list_node_tuple_i8_void_ptr {
    let size: usize = __n.wrapping_mul(size_of::<__list_node_tuple_i8_void_ptr>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __list_node_tuple_i8_void_ptr;
    }
    rt::operator_new(size) as *mut __list_node_tuple_i8_void_ptr
}

#[inline]
pub unsafe fn __libcpp_allocate_3097(__n: __element_count, __align: usize) -> *mut __list_node_6b16 {
    let size: usize = __n.wrapping_mul(size_of::<__list_node_6b16>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __list_node_6b16;
    }
    rt::operator_new(size) as *mut __list_node_6b16
}

#[inline]
pub unsafe fn __libcpp_allocate_7008(__n: __element_count, __align: usize) -> *mut __list_node_ba5d {
    let size: usize = __n.wrapping_mul(size_of::<__list_node_ba5d>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __list_node_ba5d;
    }
    rt::operator_new(size) as *mut __list_node_ba5d
}

#[inline]
pub unsafe fn __libcpp_allocate_00d7(__n: __element_count, __align: usize) -> *mut __list_node_4eab {
    let size: usize = __n.wrapping_mul(size_of::<__list_node_4eab>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __list_node_4eab;
    }
    rt::operator_new(size) as *mut __list_node_4eab
}

#[inline]
pub unsafe fn __libcpp_allocate_8eb0(__n: __element_count, __align: usize) -> *mut __list_node_df83 {
    let size: usize = __n.wrapping_mul(size_of::<__list_node_df83>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __list_node_df83;
    }
    rt::operator_new(size) as *mut __list_node_df83
}

#[inline]
pub unsafe fn __libcpp_allocate_e72d(__n: __element_count, __align: usize) -> *mut __list_node_3af6 {
    let size: usize = __n.wrapping_mul(size_of::<__list_node_3af6>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __list_node_3af6;
    }
    rt::operator_new(size) as *mut __list_node_3af6
}

#[inline]
pub unsafe fn __libcpp_allocate_1def(__n: __element_count, __align: usize) -> *mut __list_node_3656 {
    let size: usize = __n.wrapping_mul(size_of::<__list_node_3656>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __list_node_3656;
    }
    rt::operator_new(size) as *mut __list_node_3656
}

#[inline]
pub unsafe fn __libcpp_allocate_e7ce(__n: __element_count, __align: usize) -> *mut __list_node_ff9f {
    let size: usize = __n.wrapping_mul(size_of::<__list_node_ff9f>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __list_node_ff9f;
    }
    rt::operator_new(size) as *mut __list_node_ff9f
}

#[inline]
pub unsafe fn __libcpp_allocate_7a2d(__n: __element_count, __align: usize) -> *mut __list_node_6e62 {
    let size: usize = __n.wrapping_mul(size_of::<__list_node_6e62>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __list_node_6e62;
    }
    rt::operator_new(size) as *mut __list_node_6e62
}

#[inline]
pub unsafe fn __libcpp_allocate_8d7c(__n: __element_count, __align: usize) -> *mut __list_node_a585 {
    let size: usize = __n.wrapping_mul(size_of::<__list_node_a585>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __list_node_a585;
    }
    rt::operator_new(size) as *mut __list_node_a585
}

#[inline]
pub unsafe fn __libcpp_allocate_6679(__n: __element_count, __align: usize) -> *mut __list_node_cdb3 {
    let size: usize = __n.wrapping_mul(size_of::<__list_node_cdb3>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __list_node_cdb3;
    }
    rt::operator_new(size) as *mut __list_node_cdb3
}

#[inline]
pub unsafe fn __libcpp_allocate___list_node_usize_void_ptr(
    __n: __element_count,
    __align: usize,
) -> *mut __list_node_usize_void_ptr {
    let size: usize = __n.wrapping_mul(size_of::<__list_node_usize_void_ptr>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __list_node_usize_void_ptr;
    }
    rt::operator_new(size) as *mut __list_node_usize_void_ptr
}

#[inline]
pub unsafe fn __libcpp_allocate_d6be(
    __n: __element_count,
    __align: usize,
) -> *mut __list_node_JumpTablePatcher_void_ptr {
    let size: usize = __n.wrapping_mul(size_of::<__list_node_JumpTablePatcher_void_ptr>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __list_node_JumpTablePatcher_void_ptr;
    }
    rt::operator_new(size) as *mut __list_node_JumpTablePatcher_void_ptr
}

#[inline]
pub unsafe fn __libcpp_allocate_9d3f(
    __n: __element_count,
    __align: usize,
) -> *mut __list_node_JumpTableRunner_void_ptr {
    let size: usize = __n.wrapping_mul(size_of::<__list_node_JumpTableRunner_void_ptr>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __list_node_JumpTableRunner_void_ptr;
    }
    rt::operator_new(size) as *mut __list_node_JumpTableRunner_void_ptr
}

#[inline]
pub unsafe fn __libcpp_allocate_dbb5(
    __n: __element_count,
    __align: usize,
) -> *mut __list_node_ThreadWithNewIsolate_void_ptr {
    let size: usize = __n.wrapping_mul(size_of::<__list_node_ThreadWithNewIsolate_void_ptr>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __list_node_ThreadWithNewIsolate_void_ptr;
    }
    rt::operator_new(size) as *mut __list_node_ThreadWithNewIsolate_void_ptr
}

#[inline]
pub unsafe fn __libcpp_allocate_4f34(
    __n: __element_count,
    __align: usize,
) -> *mut __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_c877b {
    let size: usize = __n.wrapping_mul(size_of::<__Cr___shared_ptr_emplace_Lambda_allocator_Lambda_c877b>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_c877b;
    }
    rt::operator_new(size) as *mut __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_c877b
}

#[inline]
pub unsafe fn __libcpp_allocate_5ed3(
    __n: __element_count,
    __align: usize,
) -> *mut __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_455e2 {
    let size: usize = __n.wrapping_mul(size_of::<__Cr___shared_ptr_emplace_Lambda_allocator_Lambda_455e2>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_455e2;
    }
    rt::operator_new(size) as *mut __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_455e2
}

#[inline]
pub unsafe fn __libcpp_allocate_2d78(
    __n: __element_count,
    __align: usize,
) -> *mut __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_87178 {
    let size: usize = __n.wrapping_mul(size_of::<__Cr___shared_ptr_emplace_Lambda_allocator_Lambda_87178>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_87178;
    }
    rt::operator_new(size) as *mut __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_87178
}

#[inline]
pub unsafe fn __libcpp_allocate_898d(
    __n: __element_count,
    __align: usize,
) -> *mut __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_106fe {
    let size: usize = __n.wrapping_mul(size_of::<__Cr___shared_ptr_emplace_Lambda_allocator_Lambda_106fe>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_106fe;
    }
    rt::operator_new(size) as *mut __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_106fe
}

#[inline]
pub unsafe fn __libcpp_allocate_fcc8(
    __n: __element_count,
    __align: usize,
) -> *mut __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_475dc {
    let size: usize = __n.wrapping_mul(size_of::<__Cr___shared_ptr_emplace_Lambda_allocator_Lambda_475dc>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_475dc;
    }
    rt::operator_new(size) as *mut __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_475dc
}

#[inline]
pub unsafe fn __libcpp_allocate_0507(
    __n: __element_count,
    __align: usize,
) -> *mut __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_092f9 {
    let size: usize = __n.wrapping_mul(size_of::<__Cr___shared_ptr_emplace_Lambda_allocator_Lambda_092f9>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_092f9;
    }
    rt::operator_new(size) as *mut __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_092f9
}

#[inline]
pub unsafe fn __libcpp_allocate_84b7(
    __n: __element_count,
    __align: usize,
) -> *mut __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_d1715 {
    let size: usize = __n.wrapping_mul(size_of::<__Cr___shared_ptr_emplace_Lambda_allocator_Lambda_d1715>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_d1715;
    }
    rt::operator_new(size) as *mut __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_d1715
}

#[inline]
pub unsafe fn __libcpp_allocate_c18f(
    __n: __element_count,
    __align: usize,
) -> *mut __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_b77b0 {
    let size: usize = __n.wrapping_mul(size_of::<__Cr___shared_ptr_emplace_Lambda_allocator_Lambda_b77b0>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_b77b0;
    }
    rt::operator_new(size) as *mut __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_b77b0
}

#[inline]
pub unsafe fn __libcpp_allocate_1030(
    __n: __element_count,
    __align: usize,
) -> *mut __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_b3e3c {
    let size: usize = __n.wrapping_mul(size_of::<__Cr___shared_ptr_emplace_Lambda_allocator_Lambda_b3e3c>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_b3e3c;
    }
    rt::operator_new(size) as *mut __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_b3e3c
}

#[inline]
pub unsafe fn __libcpp_allocate_d5ba(
    __n: __element_count,
    __align: usize,
) -> *mut __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_b9779 {
    let size: usize = __n.wrapping_mul(size_of::<__Cr___shared_ptr_emplace_Lambda_allocator_Lambda_b9779>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_b9779;
    }
    rt::operator_new(size) as *mut __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_b9779
}

#[inline]
pub unsafe fn __libcpp_allocate_4682(
    __n: __element_count,
    __align: usize,
) -> *mut __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_77ca7 {
    let size: usize = __n.wrapping_mul(size_of::<__Cr___shared_ptr_emplace_Lambda_allocator_Lambda_77ca7>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_77ca7;
    }
    rt::operator_new(size) as *mut __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_77ca7
}

#[inline]
pub unsafe fn __libcpp_allocate_c15a(
    __n: __element_count,
    __align: usize,
) -> *mut __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_3f7df {
    let size: usize = __n.wrapping_mul(size_of::<__Cr___shared_ptr_emplace_Lambda_allocator_Lambda_3f7df>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_3f7df;
    }
    rt::operator_new(size) as *mut __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_3f7df
}

#[inline]
pub unsafe fn __libcpp_allocate_e279(
    __n: __element_count,
    __align: usize,
) -> *mut __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_494bd {
    let size: usize = __n.wrapping_mul(size_of::<__Cr___shared_ptr_emplace_Lambda_allocator_Lambda_494bd>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_494bd;
    }
    rt::operator_new(size) as *mut __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_494bd
}

#[inline]
pub unsafe fn __libcpp_allocate_7cb9(
    __n: __element_count,
    __align: usize,
) -> *mut __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_d4004 {
    let size: usize = __n.wrapping_mul(size_of::<__Cr___shared_ptr_emplace_Lambda_allocator_Lambda_d4004>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_d4004;
    }
    rt::operator_new(size) as *mut __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_d4004
}

#[inline]
pub unsafe fn __libcpp_allocate_19e9(
    __n: __element_count,
    __align: usize,
) -> *mut __shared_ptr_emplace_tuple_bool_bool_299d {
    let size: usize = __n.wrapping_mul(size_of::<__shared_ptr_emplace_tuple_bool_bool_299d>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __shared_ptr_emplace_tuple_bool_bool_299d;
    }
    rt::operator_new(size) as *mut __shared_ptr_emplace_tuple_bool_bool_299d
}

#[inline]
pub unsafe fn __libcpp_allocate_8a56(__n: __element_count, __align: usize) -> *mut __shared_ptr_emplace_1b76 {
    let size: usize = __n.wrapping_mul(size_of::<__shared_ptr_emplace_1b76>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __shared_ptr_emplace_1b76;
    }
    rt::operator_new(size) as *mut __shared_ptr_emplace_1b76
}

#[inline]
pub unsafe fn __libcpp_allocate_0206(__n: __element_count, __align: usize) -> *mut __shared_ptr_emplace_b5db {
    let size: usize = __n.wrapping_mul(size_of::<__shared_ptr_emplace_b5db>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __shared_ptr_emplace_b5db;
    }
    rt::operator_new(size) as *mut __shared_ptr_emplace_b5db
}

#[inline]
pub unsafe fn __libcpp_allocate_67e6(__n: __element_count, __align: usize) -> *mut __shared_ptr_emplace_4d27 {
    let size: usize = __n.wrapping_mul(size_of::<__shared_ptr_emplace_4d27>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __shared_ptr_emplace_4d27;
    }
    rt::operator_new(size) as *mut __shared_ptr_emplace_4d27
}

#[inline]
pub unsafe fn __libcpp_allocate_4dbf(__n: __element_count, __align: usize) -> *mut __shared_ptr_emplace_8bbb {
    let size: usize = __n.wrapping_mul(size_of::<__shared_ptr_emplace_8bbb>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __shared_ptr_emplace_8bbb;
    }
    rt::operator_new(size) as *mut __shared_ptr_emplace_8bbb
}

#[inline]
pub unsafe fn __libcpp_allocate_5100(__n: __element_count, __align: usize) -> *mut __shared_ptr_emplace_f34a {
    let size: usize = __n.wrapping_mul(size_of::<__shared_ptr_emplace_f34a>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __shared_ptr_emplace_f34a;
    }
    rt::operator_new(size) as *mut __shared_ptr_emplace_f34a
}

#[inline]
pub unsafe fn __libcpp_allocate_dc29(__n: __element_count, __align: usize) -> *mut __shared_ptr_emplace_33cf {
    let size: usize = __n.wrapping_mul(size_of::<__shared_ptr_emplace_33cf>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __shared_ptr_emplace_33cf;
    }
    rt::operator_new(size) as *mut __shared_ptr_emplace_33cf
}

#[inline]
pub unsafe fn __libcpp_allocate_ba4d(__n: __element_count, __align: usize) -> *mut __shared_ptr_emplace_9193 {
    let size: usize = __n.wrapping_mul(size_of::<__shared_ptr_emplace_9193>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __shared_ptr_emplace_9193;
    }
    rt::operator_new(size) as *mut __shared_ptr_emplace_9193
}

#[inline]
pub unsafe fn __libcpp_allocate_144e(
    __n: __element_count,
    __align: usize,
) -> *mut __shared_ptr_emplace_OnceAction_fn_61c0 {
    let size: usize = __n.wrapping_mul(size_of::<__shared_ptr_emplace_OnceAction_fn_61c0>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __shared_ptr_emplace_OnceAction_fn_61c0;
    }
    rt::operator_new(size) as *mut __shared_ptr_emplace_OnceAction_fn_61c0
}

#[inline]
pub unsafe fn __libcpp_allocate_0eb3(
    __n: __element_count,
    __align: usize,
) -> *mut __shared_ptr_emplace_OnceAction_fn_3e31 {
    let size: usize = __n.wrapping_mul(size_of::<__shared_ptr_emplace_OnceAction_fn_3e31>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __shared_ptr_emplace_OnceAction_fn_3e31;
    }
    rt::operator_new(size) as *mut __shared_ptr_emplace_OnceAction_fn_3e31
}

#[inline]
pub unsafe fn __libcpp_allocate_6a23(
    __n: __element_count,
    __align: usize,
) -> *mut __shared_ptr_emplace_OnceAction_fn_6654 {
    let size: usize = __n.wrapping_mul(size_of::<__shared_ptr_emplace_OnceAction_fn_6654>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __shared_ptr_emplace_OnceAction_fn_6654;
    }
    rt::operator_new(size) as *mut __shared_ptr_emplace_OnceAction_fn_6654
}

#[inline]
pub unsafe fn __libcpp_allocate_c42d(
    __n: __element_count,
    __align: usize,
) -> *mut __shared_ptr_emplace_OnceAction_fn_e0c9 {
    let size: usize = __n.wrapping_mul(size_of::<__shared_ptr_emplace_OnceAction_fn_e0c9>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __shared_ptr_emplace_OnceAction_fn_e0c9;
    }
    rt::operator_new(size) as *mut __shared_ptr_emplace_OnceAction_fn_e0c9
}

#[inline]
pub unsafe fn __libcpp_allocate_9761(__n: __element_count, __align: usize) -> *mut __shared_ptr_emplace_88de {
    let size: usize = __n.wrapping_mul(size_of::<__shared_ptr_emplace_88de>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __shared_ptr_emplace_88de;
    }
    rt::operator_new(size) as *mut __shared_ptr_emplace_88de
}

#[inline]
pub unsafe fn __libcpp_allocate_d7e3(
    __n: __element_count,
    __align: usize,
) -> *mut __shared_ptr_emplace_OnceAction_fn_1cdc {
    let size: usize = __n.wrapping_mul(size_of::<__shared_ptr_emplace_OnceAction_fn_1cdc>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __shared_ptr_emplace_OnceAction_fn_1cdc;
    }
    rt::operator_new(size) as *mut __shared_ptr_emplace_OnceAction_fn_1cdc
}

#[inline]
pub unsafe fn __libcpp_allocate_3244(
    __n: __element_count,
    __align: usize,
) -> *mut __shared_ptr_emplace_OnceAction_fn_c866 {
    let size: usize = __n.wrapping_mul(size_of::<__shared_ptr_emplace_OnceAction_fn_c866>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __shared_ptr_emplace_OnceAction_fn_c866;
    }
    rt::operator_new(size) as *mut __shared_ptr_emplace_OnceAction_fn_c866
}

#[inline]
pub unsafe fn __libcpp_allocate_25f9(
    __n: __element_count,
    __align: usize,
) -> *mut __shared_ptr_emplace_OnceAction_fn_d780 {
    let size: usize = __n.wrapping_mul(size_of::<__shared_ptr_emplace_OnceAction_fn_d780>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __shared_ptr_emplace_OnceAction_fn_d780;
    }
    rt::operator_new(size) as *mut __shared_ptr_emplace_OnceAction_fn_d780
}

#[inline]
pub unsafe fn __libcpp_allocate_e276(__n: __element_count, __align: usize) -> *mut __shared_ptr_emplace_5a6a {
    let size: usize = __n.wrapping_mul(size_of::<__shared_ptr_emplace_5a6a>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __shared_ptr_emplace_5a6a;
    }
    rt::operator_new(size) as *mut __shared_ptr_emplace_5a6a
}

#[inline]
pub unsafe fn __libcpp_allocate_b095(
    __n: __element_count,
    __align: usize,
) -> *mut __shared_ptr_emplace_OnceAction_fn_1e17 {
    let size: usize = __n.wrapping_mul(size_of::<__shared_ptr_emplace_OnceAction_fn_1e17>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __shared_ptr_emplace_OnceAction_fn_1e17;
    }
    rt::operator_new(size) as *mut __shared_ptr_emplace_OnceAction_fn_1e17
}

#[inline]
pub unsafe fn __libcpp_allocate_4d58(
    __n: __element_count,
    __align: usize,
) -> *mut __shared_ptr_emplace_OnceImpl_usize_97bf {
    let size: usize = __n.wrapping_mul(size_of::<__shared_ptr_emplace_OnceImpl_usize_97bf>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __shared_ptr_emplace_OnceImpl_usize_97bf;
    }
    rt::operator_new(size) as *mut __shared_ptr_emplace_OnceImpl_usize_97bf
}

#[inline]
pub unsafe fn __libcpp_allocate_d755(
    __n: __element_count,
    __align: usize,
) -> *mut __shared_ptr_emplace_DeleteNative_c9db {
    let size: usize = __n.wrapping_mul(size_of::<__shared_ptr_emplace_DeleteNative_c9db>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __shared_ptr_emplace_DeleteNative_c9db;
    }
    rt::operator_new(size) as *mut __shared_ptr_emplace_DeleteNative_c9db
}

#[inline]
pub unsafe fn __libcpp_allocate_00fb(__n: __element_count, __align: usize) -> *mut __shared_ptr_emplace_e102 {
    let size: usize = __n.wrapping_mul(size_of::<__shared_ptr_emplace_e102>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __shared_ptr_emplace_e102;
    }
    rt::operator_new(size) as *mut __shared_ptr_emplace_e102
}

#[inline]
pub unsafe fn __libcpp_allocate_e844(
    __n: __element_count,
    __align: usize,
) -> *mut __shared_ptr_emplace_MockTaskRunner_f6a6 {
    let size: usize = __n.wrapping_mul(size_of::<__shared_ptr_emplace_MockTaskRunner_f6a6>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __shared_ptr_emplace_MockTaskRunner_f6a6;
    }
    rt::operator_new(size) as *mut __shared_ptr_emplace_MockTaskRunner_f6a6
}

#[inline]
pub unsafe fn __libcpp_allocate_8b67(
    __n: __element_count,
    __align: usize,
) -> *mut __shared_ptr_emplace_DeleteCounter_22f4 {
    let size: usize = __n.wrapping_mul(size_of::<__shared_ptr_emplace_DeleteCounter_22f4>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __shared_ptr_emplace_DeleteCounter_22f4;
    }
    rt::operator_new(size) as *mut __shared_ptr_emplace_DeleteCounter_22f4
}

#[inline]
pub unsafe fn __libcpp_allocate_8663(__n: __element_count, __align: usize) -> *mut __shared_ptr_emplace_2e6a {
    let size: usize = __n.wrapping_mul(size_of::<__shared_ptr_emplace_2e6a>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __shared_ptr_emplace_2e6a;
    }
    rt::operator_new(size) as *mut __shared_ptr_emplace_2e6a
}

#[inline]
pub unsafe fn __libcpp_allocate_cffe(
    __n: __element_count,
    __align: usize,
) -> *mut __shared_ptr_emplace_MockTaskRunner_605d {
    let size: usize = __n.wrapping_mul(size_of::<__shared_ptr_emplace_MockTaskRunner_605d>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __shared_ptr_emplace_MockTaskRunner_605d;
    }
    rt::operator_new(size) as *mut __shared_ptr_emplace_MockTaskRunner_605d
}

#[inline]
pub unsafe fn __libcpp_allocate_477e(
    __n: __element_count,
    __align: usize,
) -> *mut __shared_ptr_emplace_CompileResolver_b6fb {
    let size: usize = __n.wrapping_mul(size_of::<__shared_ptr_emplace_CompileResolver_b6fb>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __shared_ptr_emplace_CompileResolver_b6fb;
    }
    rt::operator_new(size) as *mut __shared_ptr_emplace_CompileResolver_b6fb
}

#[inline]
pub unsafe fn __libcpp_allocate_b000(
    __n: __element_count,
    __align: usize,
) -> *mut __shared_ptr_emplace_MockTaskRunner_68a3 {
    let size: usize = __n.wrapping_mul(size_of::<__shared_ptr_emplace_MockTaskRunner_68a3>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __shared_ptr_emplace_MockTaskRunner_68a3;
    }
    rt::operator_new(size) as *mut __shared_ptr_emplace_MockTaskRunner_68a3
}

#[inline]
pub unsafe fn __libcpp_allocate_bdec(
    __n: __element_count,
    __align: usize,
) -> *mut __shared_ptr_emplace_MockTaskRunner_a44e {
    let size: usize = __n.wrapping_mul(size_of::<__shared_ptr_emplace_MockTaskRunner_a44e>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __shared_ptr_emplace_MockTaskRunner_a44e;
    }
    rt::operator_new(size) as *mut __shared_ptr_emplace_MockTaskRunner_a44e
}

#[inline]
pub unsafe fn __libcpp_allocate_aa46(
    __n: __element_count,
    __align: usize,
) -> *mut __shared_ptr_emplace_TestResolver_86cc {
    let size: usize = __n.wrapping_mul(size_of::<__shared_ptr_emplace_TestResolver_86cc>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __shared_ptr_emplace_TestResolver_86cc;
    }
    rt::operator_new(size) as *mut __shared_ptr_emplace_TestResolver_86cc
}

#[inline]
pub unsafe fn __libcpp_allocate_25dd(
    __n: __element_count,
    __align: usize,
) -> *mut __shared_ptr_emplace_TestResolver_e693 {
    let size: usize = __n.wrapping_mul(size_of::<__shared_ptr_emplace_TestResolver_e693>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __shared_ptr_emplace_TestResolver_e693;
    }
    rt::operator_new(size) as *mut __shared_ptr_emplace_TestResolver_e693
}

#[inline]
pub unsafe fn __libcpp_allocate_a999(
    __n: __element_count,
    __align: usize,
) -> *mut __shared_ptr_emplace_EmptyResolver_1b3a {
    let size: usize = __n.wrapping_mul(size_of::<__shared_ptr_emplace_EmptyResolver_1b3a>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __shared_ptr_emplace_EmptyResolver_1b3a;
    }
    rt::operator_new(size) as *mut __shared_ptr_emplace_EmptyResolver_1b3a
}

#[inline]
pub unsafe fn __libcpp_allocate_84f5(
    __n: __element_count,
    __align: usize,
) -> *mut __shared_ptr_emplace_MetricsRecorder_be78 {
    let size: usize = __n.wrapping_mul(size_of::<__shared_ptr_emplace_MetricsRecorder_be78>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __shared_ptr_emplace_MetricsRecorder_be78;
    }
    rt::operator_new(size) as *mut __shared_ptr_emplace_MetricsRecorder_be78
}

#[inline]
pub unsafe fn __libcpp_allocate_b82c(
    __n: __element_count,
    __align: usize,
) -> *mut __shared_ptr_emplace_TestResolver_8383 {
    let size: usize = __n.wrapping_mul(size_of::<__shared_ptr_emplace_TestResolver_8383>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __shared_ptr_emplace_TestResolver_8383;
    }
    rt::operator_new(size) as *mut __shared_ptr_emplace_TestResolver_8383
}

#[inline]
pub unsafe fn __libcpp_allocate_f1fb(__n: __element_count, __align: usize) -> *mut __tree_node_e37d {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node_e37d>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __tree_node_e37d;
    }
    rt::operator_new(size) as *mut __tree_node_e37d
}

#[inline]
pub unsafe fn __libcpp_allocate_bb6a(__n: __element_count, __align: usize) -> *mut __tree_node_2327 {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node_2327>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __tree_node_2327;
    }
    rt::operator_new(size) as *mut __tree_node_2327
}

#[inline]
pub unsafe fn __libcpp_allocate_793f(
    __n: __element_count,
    __align: usize,
) -> *mut __tree_node_const_NotAssignable_ptr_void_ptr {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node_const_NotAssignable_ptr_void_ptr>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __tree_node_const_NotAssignable_ptr_void_ptr;
    }
    rt::operator_new(size) as *mut __tree_node_const_NotAssignable_ptr_void_ptr
}

#[inline]
pub unsafe fn __libcpp_allocate_6f79(__n: __element_count, __align: usize) -> *mut __tree_node_BasePage_ptr_void_ptr {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node_BasePage_ptr_void_ptr>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __tree_node_BasePage_ptr_void_ptr;
    }
    rt::operator_new(size) as *mut __tree_node_BasePage_ptr_void_ptr
}

#[inline]
pub unsafe fn __libcpp_allocate___tree_node_f64_void_ptr(
    __n: __element_count,
    __align: usize,
) -> *mut __tree_node_f64_void_ptr {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node_f64_void_ptr>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __tree_node_f64_void_ptr;
    }
    rt::operator_new(size) as *mut __tree_node_f64_void_ptr
}

#[inline]
pub unsafe fn __libcpp_allocate___tree_node_f32_void_ptr(
    __n: __element_count,
    __align: usize,
) -> *mut __tree_node_f32_void_ptr {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node_f32_void_ptr>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __tree_node_f32_void_ptr;
    }
    rt::operator_new(size) as *mut __tree_node_f32_void_ptr
}

#[inline]
pub unsafe fn __libcpp_allocate___tree_node_i64_void_ptr(
    __n: __element_count,
    __align: usize,
) -> *mut __tree_node_i64_void_ptr {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node_i64_void_ptr>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __tree_node_i64_void_ptr;
    }
    rt::operator_new(size) as *mut __tree_node_i64_void_ptr
}

#[inline]
pub unsafe fn __libcpp_allocate___tree_node_isize_void_ptr(
    __n: __element_count,
    __align: usize,
) -> *mut __tree_node_isize_void_ptr {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node_isize_void_ptr>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __tree_node_isize_void_ptr;
    }
    rt::operator_new(size) as *mut __tree_node_isize_void_ptr
}

#[inline]
pub unsafe fn __libcpp_allocate___tree_node_RuneRange_void_ptr(
    __n: __element_count,
    __align: usize,
) -> *mut __tree_node_RuneRange_void_ptr {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node_RuneRange_void_ptr>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __tree_node_RuneRange_void_ptr;
    }
    rt::operator_new(size) as *mut __tree_node_RuneRange_void_ptr
}

#[inline]
pub unsafe fn __libcpp_allocate___tree_node_i16_void_ptr(
    __n: __element_count,
    __align: usize,
) -> *mut __tree_node_i16_void_ptr {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node_i16_void_ptr>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __tree_node_i16_void_ptr;
    }
    rt::operator_new(size) as *mut __tree_node_i16_void_ptr
}

#[inline]
pub unsafe fn __libcpp_allocate___tree_node_i8_void_ptr(
    __n: __element_count,
    __align: usize,
) -> *mut __tree_node_i8_void_ptr {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node_i8_void_ptr>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __tree_node_i8_void_ptr;
    }
    rt::operator_new(size) as *mut __tree_node_i8_void_ptr
}

#[inline]
pub unsafe fn __libcpp_allocate_69ba(
    __n: __element_count,
    __align: usize,
) -> *mut __tree_node___value_type_i32_string_void_ptr {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node___value_type_i32_string_void_ptr>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __tree_node___value_type_i32_string_void_ptr;
    }
    rt::operator_new(size) as *mut __tree_node___value_type_i32_string_void_ptr
}

#[inline]
pub unsafe fn __libcpp_allocate_3310(__n: __element_count, __align: usize) -> *mut __tree_node_d46e {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node_d46e>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __tree_node_d46e;
    }
    rt::operator_new(size) as *mut __tree_node_d46e
}

#[inline]
pub unsafe fn __libcpp_allocate_2296(__n: __element_count, __align: usize) -> *mut __tree_node_24d6 {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node_24d6>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __tree_node_24d6;
    }
    rt::operator_new(size) as *mut __tree_node_24d6
}

#[inline]
pub unsafe fn __libcpp_allocate_401e(__n: __element_count, __align: usize) -> *mut __tree_node_caf4 {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node_caf4>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __tree_node_caf4;
    }
    rt::operator_new(size) as *mut __tree_node_caf4
}

#[inline]
pub unsafe fn __libcpp_allocate_ea78(__n: __element_count, __align: usize) -> *mut __tree_node_54d3 {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node_54d3>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __tree_node_54d3;
    }
    rt::operator_new(size) as *mut __tree_node_54d3
}

#[inline]
pub unsafe fn __libcpp_allocate_74e0(__n: __element_count, __align: usize) -> *mut __tree_node_40e4 {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node_40e4>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __tree_node_40e4;
    }
    rt::operator_new(size) as *mut __tree_node_40e4
}

#[inline]
pub unsafe fn __libcpp_allocate_15ea(__n: __element_count, __align: usize) -> *mut __tree_node_f348 {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node_f348>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __tree_node_f348;
    }
    rt::operator_new(size) as *mut __tree_node_f348
}

#[inline]
pub unsafe fn __libcpp_allocate_4d96(__n: __element_count, __align: usize) -> *mut __tree_node_e372 {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node_e372>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __tree_node_e372;
    }
    rt::operator_new(size) as *mut __tree_node_e372
}

#[inline]
pub unsafe fn __libcpp_allocate_9c3f(__n: __element_count, __align: usize) -> *mut __tree_node_7ddf {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node_7ddf>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __tree_node_7ddf;
    }
    rt::operator_new(size) as *mut __tree_node_7ddf
}

#[inline]
pub unsafe fn __libcpp_allocate_598c(__n: __element_count, __align: usize) -> *mut __tree_node_8d84 {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node_8d84>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __tree_node_8d84;
    }
    rt::operator_new(size) as *mut __tree_node_8d84
}

#[inline]
pub unsafe fn __libcpp_allocate_e775(__n: __element_count, __align: usize) -> *mut __tree_node_977d {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node_977d>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __tree_node_977d;
    }
    rt::operator_new(size) as *mut __tree_node_977d
}

#[inline]
pub unsafe fn __libcpp_allocate_7381(__n: __element_count, __align: usize) -> *mut __tree_node_c7d7 {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node_c7d7>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __tree_node_c7d7;
    }
    rt::operator_new(size) as *mut __tree_node_c7d7
}

#[inline]
pub unsafe fn __libcpp_allocate_0ca2(__n: __element_count, __align: usize) -> *mut __tree_node_ce73 {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node_ce73>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __tree_node_ce73;
    }
    rt::operator_new(size) as *mut __tree_node_ce73
}

#[inline]
pub unsafe fn __libcpp_allocate_d8e2(
    __n: __element_count,
    __align: usize,
) -> *mut __tree_node___value_type_usize_bool_void_ptr {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node___value_type_usize_bool_void_ptr>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __tree_node___value_type_usize_bool_void_ptr;
    }
    rt::operator_new(size) as *mut __tree_node___value_type_usize_bool_void_ptr
}

#[inline]
pub unsafe fn __libcpp_allocate_35e8(__n: __element_count, __align: usize) -> *mut __tree_node_1750 {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node_1750>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __tree_node_1750;
    }
    rt::operator_new(size) as *mut __tree_node_1750
}

#[inline]
pub unsafe fn __libcpp_allocate_762e(__n: __element_count, __align: usize) -> *mut __tree_node_b088 {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node_b088>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __tree_node_b088;
    }
    rt::operator_new(size) as *mut __tree_node_b088
}

#[inline]
pub unsafe fn __libcpp_allocate_d580(__n: __element_count, __align: usize) -> *mut __tree_node_dc66 {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node_dc66>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __tree_node_dc66;
    }
    rt::operator_new(size) as *mut __tree_node_dc66
}

#[inline]
pub unsafe fn __libcpp_allocate_5331(__n: __element_count, __align: usize) -> *mut __tree_node_1bd3 {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node_1bd3>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __tree_node_1bd3;
    }
    rt::operator_new(size) as *mut __tree_node_1bd3
}

#[inline]
pub unsafe fn __libcpp_allocate_f4ec(__n: __element_count, __align: usize) -> *mut __tree_node_0594 {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node_0594>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __tree_node_0594;
    }
    rt::operator_new(size) as *mut __tree_node_0594
}

#[inline]
pub unsafe fn __libcpp_allocate_f5ca(__n: __element_count, __align: usize) -> *mut __tree_node_5996 {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node_5996>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __tree_node_5996;
    }
    rt::operator_new(size) as *mut __tree_node_5996
}

#[inline]
pub unsafe fn __libcpp_allocate_77f4(__n: __element_count, __align: usize) -> *mut __tree_node_4573 {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node_4573>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __tree_node_4573;
    }
    rt::operator_new(size) as *mut __tree_node_4573
}

#[inline]
pub unsafe fn __libcpp_allocate_86d8(
    __n: __element_count,
    __align: usize,
) -> *mut __tree_node___value_type_Key_Key_void_ptr {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node___value_type_Key_Key_void_ptr>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __tree_node___value_type_Key_Key_void_ptr;
    }
    rt::operator_new(size) as *mut __tree_node___value_type_Key_Key_void_ptr
}

#[inline]
pub unsafe fn __libcpp_allocate_33f1(__n: __element_count, __align: usize) -> *mut __tree_node_3c58 {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node_3c58>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __tree_node_3c58;
    }
    rt::operator_new(size) as *mut __tree_node_3c58
}

#[inline]
pub unsafe fn __libcpp_allocate___tree_node_u8_void_ptr(
    __n: __element_count,
    __align: usize,
) -> *mut __tree_node_u8_void_ptr {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node_u8_void_ptr>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __tree_node_u8_void_ptr;
    }
    rt::operator_new(size) as *mut __tree_node_u8_void_ptr
}

#[inline]
pub unsafe fn __libcpp_allocate___tree_node_u64_void_ptr(
    __n: __element_count,
    __align: usize,
) -> *mut __tree_node_u64_void_ptr {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node_u64_void_ptr>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __tree_node_u64_void_ptr;
    }
    rt::operator_new(size) as *mut __tree_node_u64_void_ptr
}

#[inline]
pub unsafe fn __libcpp_allocate___tree_node_u16_void_ptr(
    __n: __element_count,
    __align: usize,
) -> *mut __tree_node_u16_void_ptr {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node_u16_void_ptr>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __tree_node_u16_void_ptr;
    }
    rt::operator_new(size) as *mut __tree_node_u16_void_ptr
}

#[inline]
pub unsafe fn __libcpp_allocate_bebd(__n: __element_count, __align: usize) -> *mut __tree_node_NormalPage_ptr_void_ptr {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node_NormalPage_ptr_void_ptr>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __tree_node_NormalPage_ptr_void_ptr;
    }
    rt::operator_new(size) as *mut __tree_node_NormalPage_ptr_void_ptr
}

#[inline]
pub unsafe fn __libcpp_allocate_794d(
    __n: __element_count,
    __align: usize,
) -> *mut __tree_node_PositionTableEntry_void_ptr {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node_PositionTableEntry_void_ptr>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __tree_node_PositionTableEntry_void_ptr;
    }
    rt::operator_new(size) as *mut __tree_node_PositionTableEntry_void_ptr
}

#[inline]
pub unsafe fn __libcpp_allocate___tree_node_Tagged_Smi_void_ptr(
    __n: __element_count,
    __align: usize,
) -> *mut __tree_node_Tagged_Smi_void_ptr {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node_Tagged_Smi_void_ptr>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __tree_node_Tagged_Smi_void_ptr;
    }
    rt::operator_new(size) as *mut __tree_node_Tagged_Smi_void_ptr
}

#[inline]
pub unsafe fn __libcpp_allocate_9ea2(
    __n: __element_count,
    __align: usize,
) -> *mut __tree_node_InstructionOperand_void_ptr {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node_InstructionOperand_void_ptr>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __tree_node_InstructionOperand_void_ptr;
    }
    rt::operator_new(size) as *mut __tree_node_InstructionOperand_void_ptr
}

#[inline]
pub unsafe fn __libcpp_allocate___tree_node_OpIndex_void_ptr(
    __n: __element_count,
    __align: usize,
) -> *mut __tree_node_OpIndex_void_ptr {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node_OpIndex_void_ptr>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __tree_node_OpIndex_void_ptr;
    }
    rt::operator_new(size) as *mut __tree_node_OpIndex_void_ptr
}

#[inline]
pub unsafe fn __libcpp_allocate___tree_node_Node_ptr_void_ptr(
    __n: __element_count,
    __align: usize,
) -> *mut __tree_node_Node_ptr_void_ptr {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node_Node_ptr_void_ptr>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __tree_node_Node_ptr_void_ptr;
    }
    rt::operator_new(size) as *mut __tree_node_Node_ptr_void_ptr
}

#[inline]
pub unsafe fn __libcpp_allocate_array_f64_8(__n: __element_count, __align: usize) -> *mut array_f64_8 {
    let size: usize = __n.wrapping_mul(size_of::<array_f64_8>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut array_f64_8;
    }
    rt::operator_new(size) as *mut array_f64_8
}

#[inline]
pub unsafe fn __libcpp_allocate_array_f32_16(__n: __element_count, __align: usize) -> *mut array_f32_16 {
    let size: usize = __n.wrapping_mul(size_of::<array_f32_16>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut array_f32_16;
    }
    rt::operator_new(size) as *mut array_f32_16
}

#[inline]
pub unsafe fn __libcpp_allocate_array_f32_8(__n: __element_count, __align: usize) -> *mut array_f32_8 {
    let size: usize = __n.wrapping_mul(size_of::<array_f32_8>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut array_f32_8;
    }
    rt::operator_new(size) as *mut array_f32_8
}

#[inline]
pub unsafe fn __libcpp_allocate_array_i32_4(__n: __element_count, __align: usize) -> *mut array_i32_4 {
    let size: usize = __n.wrapping_mul(size_of::<array_i32_4>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut array_i32_4;
    }
    rt::operator_new(size) as *mut array_i32_4
}

#[inline]
pub unsafe fn __libcpp_allocate_array_i16_16(__n: __element_count, __align: usize) -> *mut array_i16_16 {
    let size: usize = __n.wrapping_mul(size_of::<array_i16_16>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut array_i16_16;
    }
    rt::operator_new(size) as *mut array_i16_16
}

#[inline]
pub unsafe fn __libcpp_allocate_array_i8_32(__n: __element_count, __align: usize) -> *mut array_i8_32 {
    let size: usize = __n.wrapping_mul(size_of::<array_i8_32>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut array_i8_32;
    }
    rt::operator_new(size) as *mut array_i8_32
}

#[inline]
pub unsafe fn __libcpp_allocate_array_u8_16(__n: __element_count, __align: usize) -> *mut array_u8_16 {
    let size: usize = __n.wrapping_mul(size_of::<array_u8_16>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut array_u8_16;
    }
    rt::operator_new(size) as *mut array_u8_16
}

#[inline]
pub unsafe fn __libcpp_allocate_array_u8_32(__n: __element_count, __align: usize) -> *mut array_u8_32 {
    let size: usize = __n.wrapping_mul(size_of::<array_u8_32>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut array_u8_32;
    }
    rt::operator_new(size) as *mut array_u8_32
}

#[inline]
pub unsafe fn __libcpp_allocate_array_usize_12(__n: __element_count, __align: usize) -> *mut array_usize_12 {
    let size: usize = __n.wrapping_mul(size_of::<array_usize_12>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut array_usize_12;
    }
    rt::operator_new(size) as *mut array_usize_12
}

#[inline]
pub unsafe fn __libcpp_allocate_array_usize_4(__n: __element_count, __align: usize) -> *mut array_usize_4 {
    let size: usize = __n.wrapping_mul(size_of::<array_usize_4>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut array_usize_4;
    }
    rt::operator_new(size) as *mut array_usize_4
}

#[inline]
pub unsafe fn __libcpp_allocate_array_usize_8(__n: __element_count, __align: usize) -> *mut array_usize_8 {
    let size: usize = __n.wrapping_mul(size_of::<array_usize_8>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut array_usize_8;
    }
    rt::operator_new(size) as *mut array_usize_8
}

#[inline]
pub unsafe fn __libcpp_allocate_array_u16_16(__n: __element_count, __align: usize) -> *mut array_u16_16 {
    let size: usize = __n.wrapping_mul(size_of::<array_u16_16>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut array_u16_16;
    }
    rt::operator_new(size) as *mut array_u16_16
}

#[inline]
pub unsafe fn __libcpp_allocate_list_CopyableAny(__n: __element_count, __align: usize) -> *mut list_CopyableAny {
    let size: usize = __n.wrapping_mul(size_of::<list_CopyableAny>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut list_CopyableAny;
    }
    rt::operator_new(size) as *mut list_CopyableAny
}

#[inline]
pub unsafe fn __libcpp_allocate_list_ElementOfImplCorpusType(
    __n: __element_count,
    __align: usize,
) -> *mut list_ElementOfImplCorpusType {
    let size: usize = __n.wrapping_mul(size_of::<list_ElementOfImplCorpusType>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut list_ElementOfImplCorpusType;
    }
    rt::operator_new(size) as *mut list_ElementOfImplCorpusType
}

#[inline]
pub unsafe fn __libcpp_allocate_list_i32(__n: __element_count, __align: usize) -> *mut list_i32 {
    let size: usize = __n.wrapping_mul(size_of::<list_i32>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut list_i32;
    }
    rt::operator_new(size) as *mut list_i32
}

#[inline]
pub unsafe fn __libcpp_allocate_list_tuple_i8(__n: __element_count, __align: usize) -> *mut list_tuple_i8 {
    let size: usize = __n.wrapping_mul(size_of::<list_tuple_i8>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut list_tuple_i8;
    }
    rt::operator_new(size) as *mut list_tuple_i8
}

#[inline]
pub unsafe fn __libcpp_allocate_e378(__n: __element_count, __align: usize) -> *mut list_db77 {
    let size: usize = __n.wrapping_mul(size_of::<list_db77>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut list_db77;
    }
    rt::operator_new(size) as *mut list_db77
}

#[inline]
pub unsafe fn __libcpp_allocate_6291(
    __n: __element_count,
    __align: usize,
) -> *mut list_tuple_ElementOfImplCorpusType_u8 {
    let size: usize = __n.wrapping_mul(size_of::<list_tuple_ElementOfImplCorpusType_u8>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut list_tuple_ElementOfImplCorpusType_u8;
    }
    rt::operator_new(size) as *mut list_tuple_ElementOfImplCorpusType_u8
}

#[inline]
pub unsafe fn __libcpp_allocate_2aea(__n: __element_count, __align: usize) -> *mut list_6dd3 {
    let size: usize = __n.wrapping_mul(size_of::<list_6dd3>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut list_6dd3;
    }
    rt::operator_new(size) as *mut list_6dd3
}

#[inline]
pub unsafe fn __libcpp_allocate_list_tuple_string_CopyableAny(
    __n: __element_count,
    __align: usize,
) -> *mut list_tuple_string_CopyableAny {
    let size: usize = __n.wrapping_mul(size_of::<list_tuple_string_CopyableAny>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut list_tuple_string_CopyableAny;
    }
    rt::operator_new(size) as *mut list_tuple_string_CopyableAny
}

#[inline]
pub unsafe fn __libcpp_allocate_0b62(__n: __element_count, __align: usize) -> *mut list_ff33 {
    let size: usize = __n.wrapping_mul(size_of::<list_ff33>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut list_ff33;
    }
    rt::operator_new(size) as *mut list_ff33
}

#[inline]
pub unsafe fn __libcpp_allocate_c083(__n: __element_count, __align: usize) -> *mut list_98dd {
    let size: usize = __n.wrapping_mul(size_of::<list_98dd>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut list_98dd;
    }
    rt::operator_new(size) as *mut list_98dd
}

#[inline]
pub unsafe fn __libcpp_allocate_090b(__n: __element_count, __align: usize) -> *mut list_c7b7 {
    let size: usize = __n.wrapping_mul(size_of::<list_c7b7>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut list_c7b7;
    }
    rt::operator_new(size) as *mut list_c7b7
}

#[inline]
pub unsafe fn __libcpp_allocate_4658(__n: __element_count, __align: usize) -> *mut list_c801 {
    let size: usize = __n.wrapping_mul(size_of::<list_c801>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut list_c801;
    }
    rt::operator_new(size) as *mut list_c801
}

#[inline]
pub unsafe fn __libcpp_allocate_b5e9(
    __n: __element_count,
    __align: usize,
) -> *mut list_tuple_u8_ElementOfImplCorpusType {
    let size: usize = __n.wrapping_mul(size_of::<list_tuple_u8_ElementOfImplCorpusType>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut list_tuple_u8_ElementOfImplCorpusType;
    }
    rt::operator_new(size) as *mut list_tuple_u8_ElementOfImplCorpusType
}

#[inline]
pub unsafe fn __libcpp_allocate_6554(__n: __element_count, __align: usize) -> *mut list_24c3 {
    let size: usize = __n.wrapping_mul(size_of::<list_24c3>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut list_24c3;
    }
    rt::operator_new(size) as *mut list_24c3
}

#[inline]
pub unsafe fn __libcpp_allocate_map_i32_i32(__n: __element_count, __align: usize) -> *mut map_i32_i32 {
    let size: usize = __n.wrapping_mul(size_of::<map_i32_i32>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut map_i32_i32;
    }
    rt::operator_new(size) as *mut map_i32_i32
}

#[inline]
pub unsafe fn __libcpp_allocate_optional_ASTNode(__n: __element_count, __align: usize) -> *mut optional_ASTNode {
    let size: usize = __n.wrapping_mul(size_of::<optional_ASTNode>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut optional_ASTNode;
    }
    rt::operator_new(size) as *mut optional_ASTNode
}

#[inline]
pub unsafe fn __libcpp_allocate_optional_i32(__n: __element_count, __align: usize) -> *mut optional_i32 {
    let size: usize = __n.wrapping_mul(size_of::<optional_i32>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut optional_i32;
    }
    rt::operator_new(size) as *mut optional_i32
}

#[inline]
pub unsafe fn __libcpp_allocate_pair_const_i8_ptr_const_i8_ptr(
    __n: __element_count,
    __align: usize,
) -> *mut pair_const_i8_ptr_const_i8_ptr {
    let size: usize = __n.wrapping_mul(size_of::<pair_const_i8_ptr_const_i8_ptr>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut pair_const_i8_ptr_const_i8_ptr;
    }
    rt::operator_new(size) as *mut pair_const_i8_ptr_const_i8_ptr
}

#[inline]
pub unsafe fn __libcpp_allocate_pair_const_UseCounterFeature_i32(
    __n: __element_count,
    __align: usize,
) -> *mut pair_const_UseCounterFeature_i32 {
    let size: usize = __n.wrapping_mul(size_of::<pair_const_UseCounterFeature_i32>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut pair_const_UseCounterFeature_i32;
    }
    rt::operator_new(size) as *mut pair_const_UseCounterFeature_i32
}

#[inline]
pub unsafe fn __libcpp_allocate_pair_HeapObjectHeader_ptr_bool(
    __n: __element_count,
    __align: usize,
) -> *mut pair_HeapObjectHeader_ptr_bool {
    let size: usize = __n.wrapping_mul(size_of::<pair_HeapObjectHeader_ptr_bool>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut pair_HeapObjectHeader_ptr_bool;
    }
    rt::operator_new(size) as *mut pair_HeapObjectHeader_ptr_bool
}

#[inline]
pub unsafe fn __libcpp_allocate_pair_f64_usize(__n: __element_count, __align: usize) -> *mut pair_f64_usize {
    let size: usize = __n.wrapping_mul(size_of::<pair_f64_usize>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut pair_f64_usize;
    }
    rt::operator_new(size) as *mut pair_f64_usize
}

#[inline]
pub unsafe fn __libcpp_allocate_ef99(__n: __element_count, __align: usize) -> *mut pair_span_const_u8_9d38 {
    let size: usize = __n.wrapping_mul(size_of::<pair_span_const_u8_9d38>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut pair_span_const_u8_9d38;
    }
    rt::operator_new(size) as *mut pair_span_const_u8_9d38
}

#[inline]
pub unsafe fn __libcpp_allocate_pair_string_Regexp_ptr(
    __n: __element_count,
    __align: usize,
) -> *mut pair_string_Regexp_ptr {
    let size: usize = __n.wrapping_mul(size_of::<pair_string_Regexp_ptr>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut pair_string_Regexp_ptr;
    }
    rt::operator_new(size) as *mut pair_string_Regexp_ptr
}

#[inline]
pub unsafe fn __libcpp_allocate_pair_string_usize(__n: __element_count, __align: usize) -> *mut pair_string_usize {
    let size: usize = __n.wrapping_mul(size_of::<pair_string_usize>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut pair_string_usize;
    }
    rt::operator_new(size) as *mut pair_string_usize
}

#[inline]
pub unsafe fn __libcpp_allocate_pair_string_ByteSize(
    __n: __element_count,
    __align: usize,
) -> *mut pair_string_ByteSize {
    let size: usize = __n.wrapping_mul(size_of::<pair_string_ByteSize>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut pair_string_ByteSize;
    }
    rt::operator_new(size) as *mut pair_string_ByteSize
}

#[inline]
pub unsafe fn __libcpp_allocate_pair_vector_i32_vector_i32(
    __n: __element_count,
    __align: usize,
) -> *mut pair_vector_i32_vector_i32 {
    let size: usize = __n.wrapping_mul(size_of::<pair_vector_i32_vector_i32>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut pair_vector_i32_vector_i32;
    }
    rt::operator_new(size) as *mut pair_vector_i32_vector_i32
}

#[inline]
pub unsafe fn __libcpp_allocate_01fa(__n: __element_count, __align: usize) -> *mut pair_3bd7 {
    let size: usize = __n.wrapping_mul(size_of::<pair_3bd7>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut pair_3bd7;
    }
    rt::operator_new(size) as *mut pair_3bd7
}

#[inline]
pub unsafe fn __libcpp_allocate_pair_u32_string(__n: __element_count, __align: usize) -> *mut pair_u32_string {
    let size: usize = __n.wrapping_mul(size_of::<pair_u32_string>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut pair_u32_string;
    }
    rt::operator_new(size) as *mut pair_u32_string
}

#[inline]
pub unsafe fn __libcpp_allocate_pair_usize_i32(__n: __element_count, __align: usize) -> *mut pair_usize_i32 {
    let size: usize = __n.wrapping_mul(size_of::<pair_usize_i32>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut pair_usize_i32;
    }
    rt::operator_new(size) as *mut pair_usize_i32
}

#[inline]
pub unsafe fn __libcpp_allocate_01cd(
    __n: __element_count,
    __align: usize,
) -> *mut pair_LocationOperand_LocationOperand {
    let size: usize = __n.wrapping_mul(size_of::<pair_LocationOperand_LocationOperand>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut pair_LocationOperand_LocationOperand;
    }
    rt::operator_new(size) as *mut pair_LocationOperand_LocationOperand
}

#[inline]
pub unsafe fn __libcpp_allocate_pair_fn_const_void_ptr(
    __n: __element_count,
    __align: usize,
) -> *mut pair_fn_const_void_ptr {
    let size: usize = __n.wrapping_mul(size_of::<pair_fn_const_void_ptr>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut pair_fn_const_void_ptr;
    }
    rt::operator_new(size) as *mut pair_fn_const_void_ptr
}

#[inline]
pub unsafe fn __libcpp_allocate_shared_ptr_ExpectationBase(
    __n: __element_count,
    __align: usize,
) -> *mut shared_ptr_ExpectationBase {
    let size: usize = __n.wrapping_mul(size_of::<shared_ptr_ExpectationBase>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut shared_ptr_ExpectationBase;
    }
    rt::operator_new(size) as *mut shared_ptr_ExpectationBase
}

#[inline]
pub unsafe fn __Cr___libcpp_allocate_shared_ptr_TestInfo___element_count_usize_35_7ff1f(
    __n: __element_count,
    __align: usize,
) -> *mut __Cr_shared_ptr_TestInfo_32115 {
    let size: usize = __n.wrapping_mul(size_of::<__Cr_shared_ptr_TestInfo_32115>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __Cr_shared_ptr_TestInfo_32115;
    }
    rt::operator_new(size) as *mut __Cr_shared_ptr_TestInfo_32115
}

#[inline]
pub unsafe fn __Cr___libcpp_allocate_shared_ptr_TestInfo___element_count_usize_35_0f0c4(
    __n: __element_count,
    __align: usize,
) -> *mut __Cr_shared_ptr_TestInfo_48e9b {
    let size: usize = __n.wrapping_mul(size_of::<__Cr_shared_ptr_TestInfo_48e9b>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __Cr_shared_ptr_TestInfo_48e9b;
    }
    rt::operator_new(size) as *mut __Cr_shared_ptr_TestInfo_48e9b
}

#[inline]
pub unsafe fn __Cr___libcpp_allocate_shared_ptr_TestInfo___element_count_usize_35_5548a(
    __n: __element_count,
    __align: usize,
) -> *mut __Cr_shared_ptr_TestInfo_a4087 {
    let size: usize = __n.wrapping_mul(size_of::<__Cr_shared_ptr_TestInfo_a4087>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __Cr_shared_ptr_TestInfo_a4087;
    }
    rt::operator_new(size) as *mut __Cr_shared_ptr_TestInfo_a4087
}

#[inline]
pub unsafe fn __Cr___libcpp_allocate_shared_ptr_TestInfo___element_count_usize_35_ce7b4(
    __n: __element_count,
    __align: usize,
) -> *mut __Cr_shared_ptr_TestInfo_ace03 {
    let size: usize = __n.wrapping_mul(size_of::<__Cr_shared_ptr_TestInfo_ace03>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __Cr_shared_ptr_TestInfo_ace03;
    }
    rt::operator_new(size) as *mut __Cr_shared_ptr_TestInfo_ace03
}

#[inline]
pub unsafe fn __Cr___libcpp_allocate_shared_ptr_TestInfo___element_count_usize_35_8477f(
    __n: __element_count,
    __align: usize,
) -> *mut __Cr_shared_ptr_TestInfo_e1c50 {
    let size: usize = __n.wrapping_mul(size_of::<__Cr_shared_ptr_TestInfo_e1c50>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __Cr_shared_ptr_TestInfo_e1c50;
    }
    rt::operator_new(size) as *mut __Cr_shared_ptr_TestInfo_e1c50
}

#[inline]
pub unsafe fn __Cr___libcpp_allocate_shared_ptr_TestInfo___element_count_usize_35_08cbe(
    __n: __element_count,
    __align: usize,
) -> *mut __Cr_shared_ptr_TestInfo_e090a {
    let size: usize = __n.wrapping_mul(size_of::<__Cr_shared_ptr_TestInfo_e090a>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __Cr_shared_ptr_TestInfo_e090a;
    }
    rt::operator_new(size) as *mut __Cr_shared_ptr_TestInfo_e090a
}

#[inline]
pub unsafe fn __Cr___libcpp_allocate_shared_ptr_TestInfo___element_count_usize_35_08e84(
    __n: __element_count,
    __align: usize,
) -> *mut __Cr_shared_ptr_TestInfo_70141 {
    let size: usize = __n.wrapping_mul(size_of::<__Cr_shared_ptr_TestInfo_70141>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __Cr_shared_ptr_TestInfo_70141;
    }
    rt::operator_new(size) as *mut __Cr_shared_ptr_TestInfo_70141
}

#[inline]
pub unsafe fn __Cr___libcpp_allocate_shared_ptr_TestInfo___element_count_usize_35_bc5b3(
    __n: __element_count,
    __align: usize,
) -> *mut __Cr_shared_ptr_TestInfo_d1edd {
    let size: usize = __n.wrapping_mul(size_of::<__Cr_shared_ptr_TestInfo_d1edd>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __Cr_shared_ptr_TestInfo_d1edd;
    }
    rt::operator_new(size) as *mut __Cr_shared_ptr_TestInfo_d1edd
}

#[inline]
pub unsafe fn __Cr___libcpp_allocate_shared_ptr_TestInfo___element_count_usize_35_a3648(
    __n: __element_count,
    __align: usize,
) -> *mut __Cr_shared_ptr_TestInfo_dd7a5 {
    let size: usize = __n.wrapping_mul(size_of::<__Cr_shared_ptr_TestInfo_dd7a5>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __Cr_shared_ptr_TestInfo_dd7a5;
    }
    rt::operator_new(size) as *mut __Cr_shared_ptr_TestInfo_dd7a5
}

#[inline]
pub unsafe fn __Cr___libcpp_allocate_shared_ptr_TestInfo___element_count_usize_35_dcf6b(
    __n: __element_count,
    __align: usize,
) -> *mut __Cr_shared_ptr_TestInfo_292c7 {
    let size: usize = __n.wrapping_mul(size_of::<__Cr_shared_ptr_TestInfo_292c7>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __Cr_shared_ptr_TestInfo_292c7;
    }
    rt::operator_new(size) as *mut __Cr_shared_ptr_TestInfo_292c7
}

#[inline]
pub unsafe fn __Cr___libcpp_allocate_shared_ptr_TestInfo___element_count_usize_35_a0406(
    __n: __element_count,
    __align: usize,
) -> *mut __Cr_shared_ptr_TestInfo_b1149 {
    let size: usize = __n.wrapping_mul(size_of::<__Cr_shared_ptr_TestInfo_b1149>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __Cr_shared_ptr_TestInfo_b1149;
    }
    rt::operator_new(size) as *mut __Cr_shared_ptr_TestInfo_b1149
}

#[inline]
pub unsafe fn __Cr___libcpp_allocate_shared_ptr_TestInfo___element_count_usize_35_eefba(
    __n: __element_count,
    __align: usize,
) -> *mut __Cr_shared_ptr_TestInfo_58c94 {
    let size: usize = __n.wrapping_mul(size_of::<__Cr_shared_ptr_TestInfo_58c94>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __Cr_shared_ptr_TestInfo_58c94;
    }
    rt::operator_new(size) as *mut __Cr_shared_ptr_TestInfo_58c94
}

#[inline]
pub unsafe fn __Cr___libcpp_allocate_shared_ptr_TestInfo___element_count_usize_35_a7082(
    __n: __element_count,
    __align: usize,
) -> *mut __Cr_shared_ptr_TestInfo_47978 {
    let size: usize = __n.wrapping_mul(size_of::<__Cr_shared_ptr_TestInfo_47978>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __Cr_shared_ptr_TestInfo_47978;
    }
    rt::operator_new(size) as *mut __Cr_shared_ptr_TestInfo_47978
}

#[inline]
pub unsafe fn __Cr___libcpp_allocate_shared_ptr_TestInfo___element_count_usize_35_9c017(
    __n: __element_count,
    __align: usize,
) -> *mut __Cr_shared_ptr_TestInfo_a4fb9 {
    let size: usize = __n.wrapping_mul(size_of::<__Cr_shared_ptr_TestInfo_a4fb9>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __Cr_shared_ptr_TestInfo_a4fb9;
    }
    rt::operator_new(size) as *mut __Cr_shared_ptr_TestInfo_a4fb9
}

#[inline]
pub unsafe fn __Cr___libcpp_allocate_shared_ptr_TestInfo___element_count_usize_35_892a3(
    __n: __element_count,
    __align: usize,
) -> *mut __Cr_shared_ptr_TestInfo_8fbc1 {
    let size: usize = __n.wrapping_mul(size_of::<__Cr_shared_ptr_TestInfo_8fbc1>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __Cr_shared_ptr_TestInfo_8fbc1;
    }
    rt::operator_new(size) as *mut __Cr_shared_ptr_TestInfo_8fbc1
}

#[inline]
pub unsafe fn __Cr___libcpp_allocate_shared_ptr_TestInfo___element_count_usize_35_c0c69(
    __n: __element_count,
    __align: usize,
) -> *mut __Cr_shared_ptr_TestInfo_acf37 {
    let size: usize = __n.wrapping_mul(size_of::<__Cr_shared_ptr_TestInfo_acf37>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __Cr_shared_ptr_TestInfo_acf37;
    }
    rt::operator_new(size) as *mut __Cr_shared_ptr_TestInfo_acf37
}

#[inline]
pub unsafe fn __Cr___libcpp_allocate_shared_ptr_TestInfo___element_count_usize_35_cfedd(
    __n: __element_count,
    __align: usize,
) -> *mut __Cr_shared_ptr_TestInfo_e733f {
    let size: usize = __n.wrapping_mul(size_of::<__Cr_shared_ptr_TestInfo_e733f>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __Cr_shared_ptr_TestInfo_e733f;
    }
    rt::operator_new(size) as *mut __Cr_shared_ptr_TestInfo_e733f
}

#[inline]
pub unsafe fn __Cr___libcpp_allocate_shared_ptr_TestInfo___element_count_usize_35_ecafa(
    __n: __element_count,
    __align: usize,
) -> *mut __Cr_shared_ptr_TestInfo_906d9 {
    let size: usize = __n.wrapping_mul(size_of::<__Cr_shared_ptr_TestInfo_906d9>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __Cr_shared_ptr_TestInfo_906d9;
    }
    rt::operator_new(size) as *mut __Cr_shared_ptr_TestInfo_906d9
}

#[inline]
pub unsafe fn __Cr___libcpp_allocate_shared_ptr_TestInfo___element_count_usize_35_a4925(
    __n: __element_count,
    __align: usize,
) -> *mut __Cr_shared_ptr_TestInfo_36875 {
    let size: usize = __n.wrapping_mul(size_of::<__Cr_shared_ptr_TestInfo_36875>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __Cr_shared_ptr_TestInfo_36875;
    }
    rt::operator_new(size) as *mut __Cr_shared_ptr_TestInfo_36875
}

#[inline]
pub unsafe fn __Cr___libcpp_allocate_shared_ptr_TestInfo___element_count_usize_35_32d80(
    __n: __element_count,
    __align: usize,
) -> *mut __Cr_shared_ptr_TestInfo_ac99e {
    let size: usize = __n.wrapping_mul(size_of::<__Cr_shared_ptr_TestInfo_ac99e>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __Cr_shared_ptr_TestInfo_ac99e;
    }
    rt::operator_new(size) as *mut __Cr_shared_ptr_TestInfo_ac99e
}

#[inline]
pub unsafe fn __Cr___libcpp_allocate_shared_ptr_TestInfo___element_count_usize_35_30ce4(
    __n: __element_count,
    __align: usize,
) -> *mut __Cr_shared_ptr_TestInfo_d00de {
    let size: usize = __n.wrapping_mul(size_of::<__Cr_shared_ptr_TestInfo_d00de>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __Cr_shared_ptr_TestInfo_d00de;
    }
    rt::operator_new(size) as *mut __Cr_shared_ptr_TestInfo_d00de
}

#[inline]
pub unsafe fn __Cr___libcpp_allocate_shared_ptr_TestInfo___element_count_usize_35_bf9fe(
    __n: __element_count,
    __align: usize,
) -> *mut __Cr_shared_ptr_TestInfo_03b8b {
    let size: usize = __n.wrapping_mul(size_of::<__Cr_shared_ptr_TestInfo_03b8b>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __Cr_shared_ptr_TestInfo_03b8b;
    }
    rt::operator_new(size) as *mut __Cr_shared_ptr_TestInfo_03b8b
}

#[inline]
pub unsafe fn __Cr___libcpp_allocate_shared_ptr_TestInfo___element_count_usize_35_5b80f(
    __n: __element_count,
    __align: usize,
) -> *mut __Cr_shared_ptr_TestInfo_f29e3 {
    let size: usize = __n.wrapping_mul(size_of::<__Cr_shared_ptr_TestInfo_f29e3>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __Cr_shared_ptr_TestInfo_f29e3;
    }
    rt::operator_new(size) as *mut __Cr_shared_ptr_TestInfo_f29e3
}

#[inline]
pub unsafe fn __Cr___libcpp_allocate_shared_ptr_TestInfo___element_count_usize_35_e919d(
    __n: __element_count,
    __align: usize,
) -> *mut __Cr_shared_ptr_TestInfo_01db1 {
    let size: usize = __n.wrapping_mul(size_of::<__Cr_shared_ptr_TestInfo_01db1>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __Cr_shared_ptr_TestInfo_01db1;
    }
    rt::operator_new(size) as *mut __Cr_shared_ptr_TestInfo_01db1
}

#[inline]
pub unsafe fn __Cr___libcpp_allocate_shared_ptr_TestInfo___element_count_usize_35_892fd(
    __n: __element_count,
    __align: usize,
) -> *mut __Cr_shared_ptr_TestInfo_26190 {
    let size: usize = __n.wrapping_mul(size_of::<__Cr_shared_ptr_TestInfo_26190>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __Cr_shared_ptr_TestInfo_26190;
    }
    rt::operator_new(size) as *mut __Cr_shared_ptr_TestInfo_26190
}

#[inline]
pub unsafe fn __Cr___libcpp_allocate_shared_ptr_TestInfo___element_count_usize_35_b0ac6(
    __n: __element_count,
    __align: usize,
) -> *mut __Cr_shared_ptr_TestInfo_99cfa {
    let size: usize = __n.wrapping_mul(size_of::<__Cr_shared_ptr_TestInfo_99cfa>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __Cr_shared_ptr_TestInfo_99cfa;
    }
    rt::operator_new(size) as *mut __Cr_shared_ptr_TestInfo_99cfa
}

#[inline]
pub unsafe fn __Cr___libcpp_allocate_shared_ptr_TestInfo___element_count_usize_35_95f66(
    __n: __element_count,
    __align: usize,
) -> *mut __Cr_shared_ptr_TestInfo_9a36f {
    let size: usize = __n.wrapping_mul(size_of::<__Cr_shared_ptr_TestInfo_9a36f>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __Cr_shared_ptr_TestInfo_9a36f;
    }
    rt::operator_new(size) as *mut __Cr_shared_ptr_TestInfo_9a36f
}

#[inline]
pub unsafe fn __Cr___libcpp_allocate_shared_ptr_TestInfo___element_count_usize_35_b5257(
    __n: __element_count,
    __align: usize,
) -> *mut __Cr_shared_ptr_TestInfo_89a4d {
    let size: usize = __n.wrapping_mul(size_of::<__Cr_shared_ptr_TestInfo_89a4d>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __Cr_shared_ptr_TestInfo_89a4d;
    }
    rt::operator_new(size) as *mut __Cr_shared_ptr_TestInfo_89a4d
}

#[inline]
pub unsafe fn __Cr___libcpp_allocate_shared_ptr_TestInfo___element_count_usize_35_f3a3f(
    __n: __element_count,
    __align: usize,
) -> *mut __Cr_shared_ptr_TestInfo_22a01 {
    let size: usize = __n.wrapping_mul(size_of::<__Cr_shared_ptr_TestInfo_22a01>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __Cr_shared_ptr_TestInfo_22a01;
    }
    rt::operator_new(size) as *mut __Cr_shared_ptr_TestInfo_22a01
}

#[inline]
pub unsafe fn __Cr___libcpp_allocate_shared_ptr_TestInfo___element_count_usize_35_ad9c4(
    __n: __element_count,
    __align: usize,
) -> *mut __Cr_shared_ptr_TestInfo_b693c {
    let size: usize = __n.wrapping_mul(size_of::<__Cr_shared_ptr_TestInfo_b693c>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __Cr_shared_ptr_TestInfo_b693c;
    }
    rt::operator_new(size) as *mut __Cr_shared_ptr_TestInfo_b693c
}

#[inline]
pub unsafe fn __Cr___libcpp_allocate_shared_ptr_TestInfo___element_count_usize_35_ed9a7(
    __n: __element_count,
    __align: usize,
) -> *mut __Cr_shared_ptr_TestInfo_42626 {
    let size: usize = __n.wrapping_mul(size_of::<__Cr_shared_ptr_TestInfo_42626>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __Cr_shared_ptr_TestInfo_42626;
    }
    rt::operator_new(size) as *mut __Cr_shared_ptr_TestInfo_42626
}

#[inline]
pub unsafe fn __Cr___libcpp_allocate_shared_ptr_TestInfo___element_count_usize_35_40f23(
    __n: __element_count,
    __align: usize,
) -> *mut __Cr_shared_ptr_TestInfo_4a05c {
    let size: usize = __n.wrapping_mul(size_of::<__Cr_shared_ptr_TestInfo_4a05c>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __Cr_shared_ptr_TestInfo_4a05c;
    }
    rt::operator_new(size) as *mut __Cr_shared_ptr_TestInfo_4a05c
}

#[inline]
pub unsafe fn __Cr___libcpp_allocate_shared_ptr_TestInfo___element_count_usize_35_aa998(
    __n: __element_count,
    __align: usize,
) -> *mut __Cr_shared_ptr_TestInfo_012c5 {
    let size: usize = __n.wrapping_mul(size_of::<__Cr_shared_ptr_TestInfo_012c5>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __Cr_shared_ptr_TestInfo_012c5;
    }
    rt::operator_new(size) as *mut __Cr_shared_ptr_TestInfo_012c5
}

#[inline]
pub unsafe fn __libcpp_allocate_tuple_bool(__n: __element_count, __align: usize) -> *mut tuple_bool {
    let size: usize = __n.wrapping_mul(size_of::<tuple_bool>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut tuple_bool;
    }
    rt::operator_new(size) as *mut tuple_bool
}

#[inline]
pub unsafe fn __libcpp_allocate_tuple_i8(__n: __element_count, __align: usize) -> *mut tuple_i8 {
    let size: usize = __n.wrapping_mul(size_of::<tuple_i8>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut tuple_i8;
    }
    rt::operator_new(size) as *mut tuple_i8
}

#[inline]
pub unsafe fn __libcpp_allocate_tuple_const_i8_ptr_i32(
    __n: __element_count,
    __align: usize,
) -> *mut tuple_const_i8_ptr_i32 {
    let size: usize = __n.wrapping_mul(size_of::<tuple_const_i8_ptr_i32>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut tuple_const_i8_ptr_i32;
    }
    rt::operator_new(size) as *mut tuple_const_i8_ptr_i32
}

#[inline]
pub unsafe fn __libcpp_allocate_tuple_f64(__n: __element_count, __align: usize) -> *mut tuple_f64 {
    let size: usize = __n.wrapping_mul(size_of::<tuple_f64>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut tuple_f64;
    }
    rt::operator_new(size) as *mut tuple_f64
}

#[inline]
pub unsafe fn __libcpp_allocate_e4fc(__n: __element_count, __align: usize) -> *mut tuple_CopyableAny_7dda {
    let size: usize = __n.wrapping_mul(size_of::<tuple_CopyableAny_7dda>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut tuple_CopyableAny_7dda;
    }
    rt::operator_new(size) as *mut tuple_CopyableAny_7dda
}

#[inline]
pub unsafe fn __libcpp_allocate_c6a8(__n: __element_count, __align: usize) -> *mut tuple_CopyableAny_aefe {
    let size: usize = __n.wrapping_mul(size_of::<tuple_CopyableAny_aefe>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut tuple_CopyableAny_aefe;
    }
    rt::operator_new(size) as *mut tuple_CopyableAny_aefe
}

#[inline]
pub unsafe fn __libcpp_allocate_tuple_CopyableAny_CopyableAny(
    __n: __element_count,
    __align: usize,
) -> *mut tuple_CopyableAny_CopyableAny {
    let size: usize = __n.wrapping_mul(size_of::<tuple_CopyableAny_CopyableAny>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut tuple_CopyableAny_CopyableAny;
    }
    rt::operator_new(size) as *mut tuple_CopyableAny_CopyableAny
}

#[inline]
pub unsafe fn __libcpp_allocate_tuple_CopyableAny(__n: __element_count, __align: usize) -> *mut tuple_CopyableAny {
    let size: usize = __n.wrapping_mul(size_of::<tuple_CopyableAny>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut tuple_CopyableAny;
    }
    rt::operator_new(size) as *mut tuple_CopyableAny
}

#[inline]
pub unsafe fn __libcpp_allocate_9c68(__n: __element_count, __align: usize) -> *mut tuple_b38f {
    let size: usize = __n.wrapping_mul(size_of::<tuple_b38f>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut tuple_b38f;
    }
    rt::operator_new(size) as *mut tuple_b38f
}

#[inline]
pub unsafe fn __libcpp_allocate_49c3(__n: __element_count, __align: usize) -> *mut tuple_1705 {
    let size: usize = __n.wrapping_mul(size_of::<tuple_1705>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut tuple_1705;
    }
    rt::operator_new(size) as *mut tuple_1705
}

#[inline]
pub unsafe fn __libcpp_allocate_67b1(__n: __element_count, __align: usize) -> *mut tuple_c20e {
    let size: usize = __n.wrapping_mul(size_of::<tuple_c20e>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut tuple_c20e;
    }
    rt::operator_new(size) as *mut tuple_c20e
}

#[inline]
pub unsafe fn __libcpp_allocate_831e(__n: __element_count, __align: usize) -> *mut tuple_5abf {
    let size: usize = __n.wrapping_mul(size_of::<tuple_5abf>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut tuple_5abf;
    }
    rt::operator_new(size) as *mut tuple_5abf
}

#[inline]
pub unsafe fn __libcpp_allocate_76dc(__n: __element_count, __align: usize) -> *mut tuple_8723 {
    let size: usize = __n.wrapping_mul(size_of::<tuple_8723>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut tuple_8723;
    }
    rt::operator_new(size) as *mut tuple_8723
}

#[inline]
pub unsafe fn __libcpp_allocate_822a(__n: __element_count, __align: usize) -> *mut tuple_59c5 {
    let size: usize = __n.wrapping_mul(size_of::<tuple_59c5>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut tuple_59c5;
    }
    rt::operator_new(size) as *mut tuple_59c5
}

#[inline]
pub unsafe fn __libcpp_allocate_6e80(__n: __element_count, __align: usize) -> *mut tuple_cefd {
    let size: usize = __n.wrapping_mul(size_of::<tuple_cefd>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut tuple_cefd;
    }
    rt::operator_new(size) as *mut tuple_cefd
}

#[inline]
pub unsafe fn __libcpp_allocate_11fc(__n: __element_count, __align: usize) -> *mut tuple_225c {
    let size: usize = __n.wrapping_mul(size_of::<tuple_225c>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut tuple_225c;
    }
    rt::operator_new(size) as *mut tuple_225c
}

#[inline]
pub unsafe fn __libcpp_allocate_bbd0(__n: __element_count, __align: usize) -> *mut tuple_292b {
    let size: usize = __n.wrapping_mul(size_of::<tuple_292b>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut tuple_292b;
    }
    rt::operator_new(size) as *mut tuple_292b
}

#[inline]
pub unsafe fn __libcpp_allocate_tuple_ElementOfImplCorpusType_u8(
    __n: __element_count,
    __align: usize,
) -> *mut tuple_ElementOfImplCorpusType_u8 {
    let size: usize = __n.wrapping_mul(size_of::<tuple_ElementOfImplCorpusType_u8>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut tuple_ElementOfImplCorpusType_u8;
    }
    rt::operator_new(size) as *mut tuple_ElementOfImplCorpusType_u8
}

#[inline]
pub unsafe fn __libcpp_allocate_tuple_ElementOfImplCorpusType(
    __n: __element_count,
    __align: usize,
) -> *mut tuple_ElementOfImplCorpusType {
    let size: usize = __n.wrapping_mul(size_of::<tuple_ElementOfImplCorpusType>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut tuple_ElementOfImplCorpusType;
    }
    rt::operator_new(size) as *mut tuple_ElementOfImplCorpusType
}

#[inline]
pub unsafe fn __libcpp_allocate_88ba(
    __n: __element_count,
    __align: usize,
) -> *mut tuple_ASTNode_CopyableAny_CopyableAny {
    let size: usize = __n.wrapping_mul(size_of::<tuple_ASTNode_CopyableAny_CopyableAny>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut tuple_ASTNode_CopyableAny_CopyableAny;
    }
    rt::operator_new(size) as *mut tuple_ASTNode_CopyableAny_CopyableAny
}

#[inline]
pub unsafe fn __libcpp_allocate_tuple_i32_i32_tuple_i32(
    __n: __element_count,
    __align: usize,
) -> *mut tuple_i32_i32_tuple_i32 {
    let size: usize = __n.wrapping_mul(size_of::<tuple_i32_i32_tuple_i32>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut tuple_i32_i32_tuple_i32;
    }
    rt::operator_new(size) as *mut tuple_i32_i32_tuple_i32
}

#[inline]
pub unsafe fn __libcpp_allocate_tuple_i32_i32_vector_u8_bool(
    __n: __element_count,
    __align: usize,
) -> *mut tuple_i32_i32_vector_u8_bool {
    let size: usize = __n.wrapping_mul(size_of::<tuple_i32_i32_vector_u8_bool>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut tuple_i32_i32_vector_u8_bool;
    }
    rt::operator_new(size) as *mut tuple_i32_i32_vector_u8_bool
}

#[inline]
pub unsafe fn __libcpp_allocate_tuple_i32_i32_vector_u8(
    __n: __element_count,
    __align: usize,
) -> *mut tuple_i32_i32_vector_u8 {
    let size: usize = __n.wrapping_mul(size_of::<tuple_i32_i32_vector_u8>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut tuple_i32_i32_vector_u8;
    }
    rt::operator_new(size) as *mut tuple_i32_i32_vector_u8
}

#[inline]
pub unsafe fn __libcpp_allocate_tuple_i32(__n: __element_count, __align: usize) -> *mut tuple_i32 {
    let size: usize = __n.wrapping_mul(size_of::<tuple_i32>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut tuple_i32;
    }
    rt::operator_new(size) as *mut tuple_i32
}

#[inline]
pub unsafe fn __libcpp_allocate_tuple_array_i32_4(__n: __element_count, __align: usize) -> *mut tuple_array_i32_4 {
    let size: usize = __n.wrapping_mul(size_of::<tuple_array_i32_4>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut tuple_array_i32_4;
    }
    rt::operator_new(size) as *mut tuple_array_i32_4
}

#[inline]
pub unsafe fn __libcpp_allocate_tuple_list_CopyableAny(
    __n: __element_count,
    __align: usize,
) -> *mut tuple_list_CopyableAny {
    let size: usize = __n.wrapping_mul(size_of::<tuple_list_CopyableAny>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut tuple_list_CopyableAny;
    }
    rt::operator_new(size) as *mut tuple_list_CopyableAny
}

#[inline]
pub unsafe fn __libcpp_allocate_tuple_list_i32_list_i32(
    __n: __element_count,
    __align: usize,
) -> *mut tuple_list_i32_list_i32 {
    let size: usize = __n.wrapping_mul(size_of::<tuple_list_i32_list_i32>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut tuple_list_i32_list_i32;
    }
    rt::operator_new(size) as *mut tuple_list_i32_list_i32
}

#[inline]
pub unsafe fn __libcpp_allocate_f7e3(__n: __element_count, __align: usize) -> *mut tuple_fff1 {
    let size: usize = __n.wrapping_mul(size_of::<tuple_fff1>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut tuple_fff1;
    }
    rt::operator_new(size) as *mut tuple_fff1
}

#[inline]
pub unsafe fn __libcpp_allocate_a961(__n: __element_count, __align: usize) -> *mut tuple_list_tuple_string_CopyableAny {
    let size: usize = __n.wrapping_mul(size_of::<tuple_list_tuple_string_CopyableAny>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut tuple_list_tuple_string_CopyableAny;
    }
    rt::operator_new(size) as *mut tuple_list_tuple_string_CopyableAny
}

#[inline]
pub unsafe fn __libcpp_allocate_a1ae(__n: __element_count, __align: usize) -> *mut tuple_4b37 {
    let size: usize = __n.wrapping_mul(size_of::<tuple_4b37>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut tuple_4b37;
    }
    rt::operator_new(size) as *mut tuple_4b37
}

#[inline]
pub unsafe fn __libcpp_allocate_06ad(__n: __element_count, __align: usize) -> *mut tuple_7018 {
    let size: usize = __n.wrapping_mul(size_of::<tuple_7018>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut tuple_7018;
    }
    rt::operator_new(size) as *mut tuple_7018
}

#[inline]
pub unsafe fn __libcpp_allocate_2eca(__n: __element_count, __align: usize) -> *mut tuple_a178 {
    let size: usize = __n.wrapping_mul(size_of::<tuple_a178>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut tuple_a178;
    }
    rt::operator_new(size) as *mut tuple_a178
}

#[inline]
pub unsafe fn __libcpp_allocate_6241(__n: __element_count, __align: usize) -> *mut tuple_5bd2 {
    let size: usize = __n.wrapping_mul(size_of::<tuple_5bd2>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut tuple_5bd2;
    }
    rt::operator_new(size) as *mut tuple_5bd2
}

#[inline]
pub unsafe fn __libcpp_allocate_dedf(__n: __element_count, __align: usize) -> *mut tuple_44cc {
    let size: usize = __n.wrapping_mul(size_of::<tuple_44cc>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut tuple_44cc;
    }
    rt::operator_new(size) as *mut tuple_44cc
}

#[inline]
pub unsafe fn __libcpp_allocate_tuple_string_CopyableAny(
    __n: __element_count,
    __align: usize,
) -> *mut tuple_string_CopyableAny {
    let size: usize = __n.wrapping_mul(size_of::<tuple_string_CopyableAny>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut tuple_string_CopyableAny;
    }
    rt::operator_new(size) as *mut tuple_string_CopyableAny
}

#[inline]
pub unsafe fn __libcpp_allocate_tuple_string_string(__n: __element_count, __align: usize) -> *mut tuple_string_string {
    let size: usize = __n.wrapping_mul(size_of::<tuple_string_string>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut tuple_string_string;
    }
    rt::operator_new(size) as *mut tuple_string_string
}

#[inline]
pub unsafe fn __libcpp_allocate_tuple_string(__n: __element_count, __align: usize) -> *mut tuple_string {
    let size: usize = __n.wrapping_mul(size_of::<tuple_string>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut tuple_string;
    }
    rt::operator_new(size) as *mut tuple_string
}

#[inline]
pub unsafe fn __libcpp_allocate_8c96(__n: __element_count, __align: usize) -> *mut tuple_8356 {
    let size: usize = __n.wrapping_mul(size_of::<tuple_8356>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut tuple_8356;
    }
    rt::operator_new(size) as *mut tuple_8356
}

#[inline]
pub unsafe fn __libcpp_allocate_tuple_tuple_CopyableAny(
    __n: __element_count,
    __align: usize,
) -> *mut tuple_tuple_CopyableAny {
    let size: usize = __n.wrapping_mul(size_of::<tuple_tuple_CopyableAny>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut tuple_tuple_CopyableAny;
    }
    rt::operator_new(size) as *mut tuple_tuple_CopyableAny
}

#[inline]
pub unsafe fn __libcpp_allocate_92ad(__n: __element_count, __align: usize) -> *mut tuple_tuple_ElementOfImplCorpusType {
    let size: usize = __n.wrapping_mul(size_of::<tuple_tuple_ElementOfImplCorpusType>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut tuple_tuple_ElementOfImplCorpusType;
    }
    rt::operator_new(size) as *mut tuple_tuple_ElementOfImplCorpusType
}

#[inline]
pub unsafe fn __libcpp_allocate_bd59(__n: __element_count, __align: usize) -> *mut tuple_59d1 {
    let size: usize = __n.wrapping_mul(size_of::<tuple_59d1>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut tuple_59d1;
    }
    rt::operator_new(size) as *mut tuple_59d1
}

#[inline]
pub unsafe fn __libcpp_allocate_f237(__n: __element_count, __align: usize) -> *mut tuple_07ea {
    let size: usize = __n.wrapping_mul(size_of::<tuple_07ea>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut tuple_07ea;
    }
    rt::operator_new(size) as *mut tuple_07ea
}

#[inline]
pub unsafe fn __libcpp_allocate_7e8d(__n: __element_count, __align: usize) -> *mut tuple_e895 {
    let size: usize = __n.wrapping_mul(size_of::<tuple_e895>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut tuple_e895;
    }
    rt::operator_new(size) as *mut tuple_e895
}

#[inline]
pub unsafe fn __libcpp_allocate_f22e(__n: __element_count, __align: usize) -> *mut tuple_7caf {
    let size: usize = __n.wrapping_mul(size_of::<tuple_7caf>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut tuple_7caf;
    }
    rt::operator_new(size) as *mut tuple_7caf
}

#[inline]
pub unsafe fn __libcpp_allocate_76d9(__n: __element_count, __align: usize) -> *mut tuple_8365 {
    let size: usize = __n.wrapping_mul(size_of::<tuple_8365>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut tuple_8365;
    }
    rt::operator_new(size) as *mut tuple_8365
}

#[inline]
pub unsafe fn __libcpp_allocate_31bd(__n: __element_count, __align: usize) -> *mut tuple_d73d {
    let size: usize = __n.wrapping_mul(size_of::<tuple_d73d>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut tuple_d73d;
    }
    rt::operator_new(size) as *mut tuple_d73d
}

#[inline]
pub unsafe fn __libcpp_allocate_8522(__n: __element_count, __align: usize) -> *mut tuple_f893 {
    let size: usize = __n.wrapping_mul(size_of::<tuple_f893>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut tuple_f893;
    }
    rt::operator_new(size) as *mut tuple_f893
}

#[inline]
pub unsafe fn __libcpp_allocate_tuple_variant_Flag_Flag(
    __n: __element_count,
    __align: usize,
) -> *mut tuple_variant_Flag_Flag {
    let size: usize = __n.wrapping_mul(size_of::<tuple_variant_Flag_Flag>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut tuple_variant_Flag_Flag;
    }
    rt::operator_new(size) as *mut tuple_variant_Flag_Flag
}

#[inline]
pub unsafe fn __libcpp_allocate_tuple_vector_i32_i32(
    __n: __element_count,
    __align: usize,
) -> *mut tuple_vector_i32_i32 {
    let size: usize = __n.wrapping_mul(size_of::<tuple_vector_i32_i32>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut tuple_vector_i32_i32;
    }
    rt::operator_new(size) as *mut tuple_vector_i32_i32
}

#[inline]
pub unsafe fn __libcpp_allocate_tuple_u8_ElementOfImplCorpusType(
    __n: __element_count,
    __align: usize,
) -> *mut tuple_u8_ElementOfImplCorpusType {
    let size: usize = __n.wrapping_mul(size_of::<tuple_u8_ElementOfImplCorpusType>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut tuple_u8_ElementOfImplCorpusType;
    }
    rt::operator_new(size) as *mut tuple_u8_ElementOfImplCorpusType
}

#[inline]
pub unsafe fn __libcpp_allocate_tuple_u32(__n: __element_count, __align: usize) -> *mut tuple_u32 {
    let size: usize = __n.wrapping_mul(size_of::<tuple_u32>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut tuple_u32;
    }
    rt::operator_new(size) as *mut tuple_u32
}

#[inline]
pub unsafe fn __libcpp_allocate_unique_ptr_MutexTestThread(
    __n: __element_count,
    __align: usize,
) -> *mut unique_ptr_MutexTestThread {
    let size: usize = __n.wrapping_mul(size_of::<unique_ptr_MutexTestThread>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut unique_ptr_MutexTestThread;
    }
    rt::operator_new(size) as *mut unique_ptr_MutexTestThread
}

#[inline]
pub unsafe fn __libcpp_allocate_unique_ptr_CustomSpaceBase(
    __n: __element_count,
    __align: usize,
) -> *mut unique_ptr_CustomSpaceBase {
    let size: usize = __n.wrapping_mul(size_of::<unique_ptr_CustomSpaceBase>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut unique_ptr_CustomSpaceBase;
    }
    rt::operator_new(size) as *mut unique_ptr_CustomSpaceBase
}

#[inline]
pub unsafe fn __libcpp_allocate_unique_ptr_i32(__n: __element_count, __align: usize) -> *mut unique_ptr_i32 {
    let size: usize = __n.wrapping_mul(size_of::<unique_ptr_i32>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut unique_ptr_i32;
    }
    rt::operator_new(size) as *mut unique_ptr_i32
}

#[inline]
pub unsafe fn __libcpp_allocate_unique_ptr_u8_array(__n: __element_count, __align: usize) -> *mut unique_ptr_u8_array {
    let size: usize = __n.wrapping_mul(size_of::<unique_ptr_u8_array>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut unique_ptr_u8_array;
    }
    rt::operator_new(size) as *mut unique_ptr_u8_array
}

#[inline]
pub unsafe fn __libcpp_allocate_unique_ptr_u32(__n: __element_count, __align: usize) -> *mut unique_ptr_u32 {
    let size: usize = __n.wrapping_mul(size_of::<unique_ptr_u32>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut unique_ptr_u32;
    }
    rt::operator_new(size) as *mut unique_ptr_u32
}

#[inline]
pub unsafe fn __libcpp_allocate_unique_ptr_DeserializeThread(
    __n: __element_count,
    __align: usize,
) -> *mut unique_ptr_DeserializeThread {
    let size: usize = __n.wrapping_mul(size_of::<unique_ptr_DeserializeThread>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut unique_ptr_DeserializeThread;
    }
    rt::operator_new(size) as *mut unique_ptr_DeserializeThread
}

#[inline]
pub unsafe fn __libcpp_allocate_unique_ptr_MergeThread(
    __n: __element_count,
    __align: usize,
) -> *mut unique_ptr_MergeThread {
    let size: usize = __n.wrapping_mul(size_of::<unique_ptr_MergeThread>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut unique_ptr_MergeThread;
    }
    rt::operator_new(size) as *mut unique_ptr_MergeThread
}

#[inline]
pub unsafe fn __libcpp_allocate_unique_ptr_CachedData(
    __n: __element_count,
    __align: usize,
) -> *mut unique_ptr_CachedData {
    let size: usize = __n.wrapping_mul(size_of::<unique_ptr_CachedData>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut unique_ptr_CachedData;
    }
    rt::operator_new(size) as *mut unique_ptr_CachedData
}

#[inline]
pub unsafe fn __libcpp_allocate_unique_ptr_ConsumeCodeCacheTask(
    __n: __element_count,
    __align: usize,
) -> *mut unique_ptr_ConsumeCodeCacheTask {
    let size: usize = __n.wrapping_mul(size_of::<unique_ptr_ConsumeCodeCacheTask>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut unique_ptr_ConsumeCodeCacheTask;
    }
    rt::operator_new(size) as *mut unique_ptr_ConsumeCodeCacheTask
}

#[inline]
pub unsafe fn __libcpp_allocate_e48f(
    __n: __element_count,
    __align: usize,
) -> *mut unique_ptr_ConcurrentAllocationThread {
    let size: usize = __n.wrapping_mul(size_of::<unique_ptr_ConcurrentAllocationThread>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut unique_ptr_ConcurrentAllocationThread;
    }
    rt::operator_new(size) as *mut unique_ptr_ConcurrentAllocationThread
}

#[inline]
pub unsafe fn __libcpp_allocate_5874(
    __n: __element_count,
    __align: usize,
) -> *mut unique_ptr_IdentityMapOnClientThread {
    let size: usize = __n.wrapping_mul(size_of::<unique_ptr_IdentityMapOnClientThread>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut unique_ptr_IdentityMapOnClientThread;
    }
    rt::operator_new(size) as *mut unique_ptr_IdentityMapOnClientThread
}

#[inline]
pub unsafe fn __libcpp_allocate_unique_ptr_InfiniteLooperThread(
    __n: __element_count,
    __align: usize,
) -> *mut unique_ptr_InfiniteLooperThread {
    let size: usize = __n.wrapping_mul(size_of::<unique_ptr_InfiniteLooperThread>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut unique_ptr_InfiniteLooperThread;
    }
    rt::operator_new(size) as *mut unique_ptr_InfiniteLooperThread
}

#[inline]
pub unsafe fn __libcpp_allocate_8fbf(__n: __element_count, __align: usize) -> *mut unique_ptr_9903 {
    let size: usize = __n.wrapping_mul(size_of::<unique_ptr_9903>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut unique_ptr_9903;
    }
    rt::operator_new(size) as *mut unique_ptr_9903
}

#[inline]
pub unsafe fn __libcpp_allocate_e18e(
    __n: __element_count,
    __align: usize,
) -> *mut unique_ptr_SharedFixedArrayAllocationThread {
    let size: usize = __n.wrapping_mul(size_of::<unique_ptr_SharedFixedArrayAllocationThread>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut unique_ptr_SharedFixedArrayAllocationThread;
    }
    rt::operator_new(size) as *mut unique_ptr_SharedFixedArrayAllocationThread
}

#[inline]
pub unsafe fn __libcpp_allocate_3a4d(__n: __element_count, __align: usize) -> *mut unique_ptr_c5fa {
    let size: usize = __n.wrapping_mul(size_of::<unique_ptr_c5fa>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut unique_ptr_c5fa;
    }
    rt::operator_new(size) as *mut unique_ptr_c5fa
}

#[inline]
pub unsafe fn __libcpp_allocate_971b(
    __n: __element_count,
    __align: usize,
) -> *mut unique_ptr_SharedMapSpaceAllocationThread {
    let size: usize = __n.wrapping_mul(size_of::<unique_ptr_SharedMapSpaceAllocationThread>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut unique_ptr_SharedMapSpaceAllocationThread;
    }
    rt::operator_new(size) as *mut unique_ptr_SharedMapSpaceAllocationThread
}

#[inline]
pub unsafe fn __libcpp_allocate_7be9(
    __n: __element_count,
    __align: usize,
) -> *mut unique_ptr_SharedOldSpaceAllocationThread {
    let size: usize = __n.wrapping_mul(size_of::<unique_ptr_SharedOldSpaceAllocationThread>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut unique_ptr_SharedOldSpaceAllocationThread;
    }
    rt::operator_new(size) as *mut unique_ptr_SharedOldSpaceAllocationThread
}

#[inline]
pub unsafe fn __libcpp_allocate_1e2f(__n: __element_count, __align: usize) -> *mut unique_ptr_6b6d {
    let size: usize = __n.wrapping_mul(size_of::<unique_ptr_6b6d>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut unique_ptr_6b6d;
    }
    rt::operator_new(size) as *mut unique_ptr_6b6d
}

#[inline]
pub unsafe fn __libcpp_allocate_4a3d(__n: __element_count, __align: usize) -> *mut unique_ptr_c1d7 {
    let size: usize = __n.wrapping_mul(size_of::<unique_ptr_c1d7>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut unique_ptr_c1d7;
    }
    rt::operator_new(size) as *mut unique_ptr_c1d7
}

#[inline]
pub unsafe fn __libcpp_allocate_77e2(__n: __element_count, __align: usize) -> *mut unique_ptr_b3bc {
    let size: usize = __n.wrapping_mul(size_of::<unique_ptr_b3bc>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut unique_ptr_b3bc;
    }
    rt::operator_new(size) as *mut unique_ptr_b3bc
}

#[inline]
pub unsafe fn __libcpp_allocate_a7d1(__n: __element_count, __align: usize) -> *mut unique_ptr_IsolateAllocatingThread {
    let size: usize = __n.wrapping_mul(size_of::<unique_ptr_IsolateAllocatingThread>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut unique_ptr_IsolateAllocatingThread;
    }
    rt::operator_new(size) as *mut unique_ptr_IsolateAllocatingThread
}

#[inline]
pub unsafe fn __libcpp_allocate_e486(__n: __element_count, __align: usize) -> *mut variant_i8_ElementOfImplCorpusType {
    let size: usize = __n.wrapping_mul(size_of::<variant_i8_ElementOfImplCorpusType>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut variant_i8_ElementOfImplCorpusType;
    }
    rt::operator_new(size) as *mut variant_i8_ElementOfImplCorpusType
}

#[inline]
pub unsafe fn __libcpp_allocate_03f0(__n: __element_count, __align: usize) -> *mut variant_CopyableAny_dc04 {
    let size: usize = __n.wrapping_mul(size_of::<variant_CopyableAny_dc04>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut variant_CopyableAny_dc04;
    }
    rt::operator_new(size) as *mut variant_CopyableAny_dc04
}

#[inline]
pub unsafe fn __libcpp_allocate_1207(__n: __element_count, __align: usize) -> *mut variant_CopyableAny_f486 {
    let size: usize = __n.wrapping_mul(size_of::<variant_CopyableAny_f486>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut variant_CopyableAny_f486;
    }
    rt::operator_new(size) as *mut variant_CopyableAny_f486
}

#[inline]
pub unsafe fn __libcpp_allocate_e820(__n: __element_count, __align: usize) -> *mut variant_ede0 {
    let size: usize = __n.wrapping_mul(size_of::<variant_ede0>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut variant_ede0;
    }
    rt::operator_new(size) as *mut variant_ede0
}

#[inline]
pub unsafe fn __libcpp_allocate_9cd8(__n: __element_count, __align: usize) -> *mut variant_ElementOfImplCorpusType_i32 {
    let size: usize = __n.wrapping_mul(size_of::<variant_ElementOfImplCorpusType_i32>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut variant_ElementOfImplCorpusType_i32;
    }
    rt::operator_new(size) as *mut variant_ElementOfImplCorpusType_i32
}

#[inline]
pub unsafe fn __libcpp_allocate_08e5(__n: __element_count, __align: usize) -> *mut variant_d3fa {
    let size: usize = __n.wrapping_mul(size_of::<variant_d3fa>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut variant_d3fa;
    }
    rt::operator_new(size) as *mut variant_d3fa
}

#[inline]
pub unsafe fn __libcpp_allocate_ab94(__n: __element_count, __align: usize) -> *mut variant_e1d0 {
    let size: usize = __n.wrapping_mul(size_of::<variant_e1d0>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut variant_e1d0;
    }
    rt::operator_new(size) as *mut variant_e1d0
}

#[inline]
pub unsafe fn __libcpp_allocate_ff93(__n: __element_count, __align: usize) -> *mut variant_ElementOfImplCorpusType_u32 {
    let size: usize = __n.wrapping_mul(size_of::<variant_ElementOfImplCorpusType_u32>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut variant_ElementOfImplCorpusType_u32;
    }
    rt::operator_new(size) as *mut variant_ElementOfImplCorpusType_u32
}

#[inline]
pub unsafe fn __libcpp_allocate_441b(__n: __element_count, __align: usize) -> *mut variant_09ab {
    let size: usize = __n.wrapping_mul(size_of::<variant_09ab>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut variant_09ab;
    }
    rt::operator_new(size) as *mut variant_09ab
}

#[inline]
pub unsafe fn __libcpp_allocate_2d2d(__n: __element_count, __align: usize) -> *mut variant_00fe {
    let size: usize = __n.wrapping_mul(size_of::<variant_00fe>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut variant_00fe;
    }
    rt::operator_new(size) as *mut variant_00fe
}

#[inline]
pub unsafe fn __libcpp_allocate_bc65(__n: __element_count, __align: usize) -> *mut variant_37e9 {
    let size: usize = __n.wrapping_mul(size_of::<variant_37e9>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut variant_37e9;
    }
    rt::operator_new(size) as *mut variant_37e9
}

#[inline]
pub unsafe fn __libcpp_allocate_e464(__n: __element_count, __align: usize) -> *mut variant_1f78 {
    let size: usize = __n.wrapping_mul(size_of::<variant_1f78>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut variant_1f78;
    }
    rt::operator_new(size) as *mut variant_1f78
}

#[inline]
pub unsafe fn __libcpp_allocate_variant_Flag_Flag(__n: __element_count, __align: usize) -> *mut variant_Flag_Flag {
    let size: usize = __n.wrapping_mul(size_of::<variant_Flag_Flag>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut variant_Flag_Flag;
    }
    rt::operator_new(size) as *mut variant_Flag_Flag
}

#[inline]
pub unsafe fn __libcpp_allocate_vector_LastEdgeAndCounter(
    __n: __element_count,
    __align: usize,
) -> *mut vector_LastEdgeAndCounter {
    let size: usize = __n.wrapping_mul(size_of::<vector_LastEdgeAndCounter>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut vector_LastEdgeAndCounter;
    }
    rt::operator_new(size) as *mut vector_LastEdgeAndCounter
}

#[inline]
pub unsafe fn __libcpp_allocate_vector_bool(__n: __element_count, __align: usize) -> *mut vector_bool {
    let size: usize = __n.wrapping_mul(size_of::<vector_bool>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut vector_bool;
    }
    rt::operator_new(size) as *mut vector_bool
}

#[inline]
pub unsafe fn __libcpp_allocate_vector_Edge(__n: __element_count, __align: usize) -> *mut vector_Edge {
    let size: usize = __n.wrapping_mul(size_of::<vector_Edge>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut vector_Edge;
    }
    rt::operator_new(size) as *mut vector_Edge
}

#[inline]
pub unsafe fn __libcpp_allocate_vector_string(__n: __element_count, __align: usize) -> *mut vector_string {
    let size: usize = __n.wrapping_mul(size_of::<vector_string>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut vector_string;
    }
    rt::operator_new(size) as *mut vector_string
}

#[inline]
pub unsafe fn __libcpp_allocate_Matcher_i32_ref(__n: __element_count, __align: usize) -> *mut Matcher_i32_ref {
    let size: usize = __n.wrapping_mul(size_of::<Matcher_i32_ref>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut Matcher_i32_ref;
    }
    rt::operator_new(size) as *mut Matcher_i32_ref
}

#[inline]
pub unsafe fn __libcpp_allocate_dd57(__n: __element_count, __align: usize) -> *mut Matcher_f37d {
    let size: usize = __n.wrapping_mul(size_of::<Matcher_f37d>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut Matcher_f37d;
    }
    rt::operator_new(size) as *mut Matcher_f37d
}

#[inline]
pub unsafe fn __libcpp_allocate_Matcher_string_ref(__n: __element_count, __align: usize) -> *mut Matcher_string_ref {
    let size: usize = __n.wrapping_mul(size_of::<Matcher_string_ref>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut Matcher_string_ref;
    }
    rt::operator_new(size) as *mut Matcher_string_ref
}

#[inline]
pub unsafe fn __libcpp_allocate_Matcher_u8_ref(__n: __element_count, __align: usize) -> *mut Matcher_u8_ref {
    let size: usize = __n.wrapping_mul(size_of::<Matcher_u8_ref>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut Matcher_u8_ref;
    }
    rt::operator_new(size) as *mut Matcher_u8_ref
}

#[inline]
pub unsafe fn __libcpp_allocate_Matcher_u32_ref(__n: __element_count, __align: usize) -> *mut Matcher_u32_ref {
    let size: usize = __n.wrapping_mul(size_of::<Matcher_u32_ref>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut Matcher_u32_ref;
    }
    rt::operator_new(size) as *mut Matcher_u32_ref
}

#[inline]
pub unsafe fn __libcpp_allocate_Matcher_u16_ref(__n: __element_count, __align: usize) -> *mut Matcher_u16_ref {
    let size: usize = __n.wrapping_mul(size_of::<Matcher_u16_ref>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut Matcher_u16_ref;
    }
    rt::operator_new(size) as *mut Matcher_u16_ref
}

#[inline]
pub unsafe fn __libcpp_allocate_Matcher_TryAbortResult_ref(
    __n: __element_count,
    __align: usize,
) -> *mut Matcher_TryAbortResult_ref {
    let size: usize = __n.wrapping_mul(size_of::<Matcher_TryAbortResult_ref>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut Matcher_TryAbortResult_ref;
    }
    rt::operator_new(size) as *mut Matcher_TryAbortResult_ref
}

#[inline]
pub unsafe fn __libcpp_allocate_Matcher_BasicBlock_ptr_ref(
    __n: __element_count,
    __align: usize,
) -> *mut Matcher_BasicBlock_ptr_ref {
    let size: usize = __n.wrapping_mul(size_of::<Matcher_BasicBlock_ptr_ref>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut Matcher_BasicBlock_ptr_ref;
    }
    rt::operator_new(size) as *mut Matcher_BasicBlock_ptr_ref
}

#[inline]
pub unsafe fn __libcpp_allocate_Matcher_Node_ptr(__n: __element_count, __align: usize) -> *mut Matcher_Node_ptr {
    let size: usize = __n.wrapping_mul(size_of::<Matcher_Node_ptr>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut Matcher_Node_ptr;
    }
    rt::operator_new(size) as *mut Matcher_Node_ptr
}

#[inline]
pub unsafe fn __libcpp_allocate_Matcher_Node_ptr_ref(
    __n: __element_count,
    __align: usize,
) -> *mut Matcher_Node_ptr_ref {
    let size: usize = __n.wrapping_mul(size_of::<Matcher_Node_ptr_ref>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut Matcher_Node_ptr_ref;
    }
    rt::operator_new(size) as *mut Matcher_Node_ptr_ref
}

#[inline]
pub unsafe fn __Cr___libcpp_allocate_InstantiationInfo___element_count_usize_35_d02c9(
    __n: __element_count,
    __align: usize,
) -> *mut ParameterizedTestSuiteInfo_RandomNumberGeneratorTest_InstantiationInfo {
    let size: usize =
        __n.wrapping_mul(size_of::<ParameterizedTestSuiteInfo_RandomNumberGeneratorTest_InstantiationInfo>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align)
            as *mut ParameterizedTestSuiteInfo_RandomNumberGeneratorTest_InstantiationInfo;
    }
    rt::operator_new(size) as *mut ParameterizedTestSuiteInfo_RandomNumberGeneratorTest_InstantiationInfo
}

#[inline]
pub unsafe fn __Cr___libcpp_allocate_InstantiationInfo___element_count_usize_35_50981(
    __n: __element_count,
    __align: usize,
) -> *mut ParameterizedTestSuiteInfo_d072_InstantiationInfo {
    let size: usize = __n.wrapping_mul(size_of::<ParameterizedTestSuiteInfo_d072_InstantiationInfo>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut ParameterizedTestSuiteInfo_d072_InstantiationInfo;
    }
    rt::operator_new(size) as *mut ParameterizedTestSuiteInfo_d072_InstantiationInfo
}

#[inline]
pub unsafe fn __Cr___libcpp_allocate_InstantiationInfo___element_count_usize_35_a702c(
    __n: __element_count,
    __align: usize,
) -> *mut ParameterizedTestSuiteInfo_ExperimentalFlagImplicationTest_InstantiationInfo {
    let size: usize =
        __n.wrapping_mul(size_of::<ParameterizedTestSuiteInfo_ExperimentalFlagImplicationTest_InstantiationInfo>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align)
            as *mut ParameterizedTestSuiteInfo_ExperimentalFlagImplicationTest_InstantiationInfo;
    }
    rt::operator_new(size) as *mut ParameterizedTestSuiteInfo_ExperimentalFlagImplicationTest_InstantiationInfo
}

#[inline]
pub unsafe fn __Cr___libcpp_allocate_InstantiationInfo___element_count_usize_35_209cc(
    __n: __element_count,
    __align: usize,
) -> *mut ParameterizedTestSuiteInfo_MicrotaskQueueTest_InstantiationInfo {
    let size: usize = __n.wrapping_mul(size_of::<ParameterizedTestSuiteInfo_MicrotaskQueueTest_InstantiationInfo>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align)
            as *mut ParameterizedTestSuiteInfo_MicrotaskQueueTest_InstantiationInfo;
    }
    rt::operator_new(size) as *mut ParameterizedTestSuiteInfo_MicrotaskQueueTest_InstantiationInfo
}

#[inline]
pub unsafe fn __Cr___libcpp_allocate_InstantiationInfo___element_count_usize_35_7c2c0(
    __n: __element_count,
    __align: usize,
) -> *mut ParameterizedTestSuiteInfo_SlotConstraintTest_InstantiationInfo {
    let size: usize = __n.wrapping_mul(size_of::<ParameterizedTestSuiteInfo_SlotConstraintTest_InstantiationInfo>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align)
            as *mut ParameterizedTestSuiteInfo_SlotConstraintTest_InstantiationInfo;
    }
    rt::operator_new(size) as *mut ParameterizedTestSuiteInfo_SlotConstraintTest_InstantiationInfo
}

#[inline]
pub unsafe fn __Cr___libcpp_allocate_InstantiationInfo___element_count_usize_35_9b57e(
    __n: __element_count,
    __align: usize,
) -> *mut ParameterizedTestSuiteInfo_CommonSharedOperatorTest_InstantiationInfo {
    let size: usize =
        __n.wrapping_mul(size_of::<ParameterizedTestSuiteInfo_CommonSharedOperatorTest_InstantiationInfo>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align)
            as *mut ParameterizedTestSuiteInfo_CommonSharedOperatorTest_InstantiationInfo;
    }
    rt::operator_new(size) as *mut ParameterizedTestSuiteInfo_CommonSharedOperatorTest_InstantiationInfo
}

#[inline]
pub unsafe fn __Cr___libcpp_allocate_InstantiationInfo___element_count_usize_35_8e1a5(
    __n: __element_count,
    __align: usize,
) -> *mut ParameterizedTestSuiteInfo_JSSharedOperatorTest_InstantiationInfo {
    let size: usize = __n.wrapping_mul(size_of::<ParameterizedTestSuiteInfo_JSSharedOperatorTest_InstantiationInfo>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align)
            as *mut ParameterizedTestSuiteInfo_JSSharedOperatorTest_InstantiationInfo;
    }
    rt::operator_new(size) as *mut ParameterizedTestSuiteInfo_JSSharedOperatorTest_InstantiationInfo
}

#[inline]
pub unsafe fn __Cr___libcpp_allocate_InstantiationInfo___element_count_usize_35_050e5(
    __n: __element_count,
    __align: usize,
) -> *mut ParameterizedTestSuiteInfo_MachineLoadOperatorTest_InstantiationInfo {
    let size: usize =
        __n.wrapping_mul(size_of::<ParameterizedTestSuiteInfo_MachineLoadOperatorTest_InstantiationInfo>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align)
            as *mut ParameterizedTestSuiteInfo_MachineLoadOperatorTest_InstantiationInfo;
    }
    rt::operator_new(size) as *mut ParameterizedTestSuiteInfo_MachineLoadOperatorTest_InstantiationInfo
}

#[inline]
pub unsafe fn __Cr___libcpp_allocate_InstantiationInfo___element_count_usize_35_0fec9(
    __n: __element_count,
    __align: usize,
) -> *mut ParameterizedTestSuiteInfo_MachineStoreOperatorTest_InstantiationInfo {
    let size: usize =
        __n.wrapping_mul(size_of::<ParameterizedTestSuiteInfo_MachineStoreOperatorTest_InstantiationInfo>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align)
            as *mut ParameterizedTestSuiteInfo_MachineStoreOperatorTest_InstantiationInfo;
    }
    rt::operator_new(size) as *mut ParameterizedTestSuiteInfo_MachineStoreOperatorTest_InstantiationInfo
}

#[inline]
pub unsafe fn __Cr___libcpp_allocate_InstantiationInfo___element_count_usize_35_d5701(
    __n: __element_count,
    __align: usize,
) -> *mut ParameterizedTestSuiteInfo_9591_InstantiationInfo {
    let size: usize = __n.wrapping_mul(size_of::<ParameterizedTestSuiteInfo_9591_InstantiationInfo>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut ParameterizedTestSuiteInfo_9591_InstantiationInfo;
    }
    rt::operator_new(size) as *mut ParameterizedTestSuiteInfo_9591_InstantiationInfo
}

#[inline]
pub unsafe fn __Cr___libcpp_allocate_InstantiationInfo___element_count_usize_35_abbd2(
    __n: __element_count,
    __align: usize,
) -> *mut ParameterizedTestSuiteInfo_SimplifiedPureOperatorTest_InstantiationInfo {
    let size: usize =
        __n.wrapping_mul(size_of::<ParameterizedTestSuiteInfo_SimplifiedPureOperatorTest_InstantiationInfo>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align)
            as *mut ParameterizedTestSuiteInfo_SimplifiedPureOperatorTest_InstantiationInfo;
    }
    rt::operator_new(size) as *mut ParameterizedTestSuiteInfo_SimplifiedPureOperatorTest_InstantiationInfo
}

#[inline]
pub unsafe fn __Cr___libcpp_allocate_InstantiationInfo___element_count_usize_35_a3418(
    __n: __element_count,
    __align: usize,
) -> *mut ParameterizedTestSuiteInfo_cc61_InstantiationInfo {
    let size: usize = __n.wrapping_mul(size_of::<ParameterizedTestSuiteInfo_cc61_InstantiationInfo>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut ParameterizedTestSuiteInfo_cc61_InstantiationInfo;
    }
    rt::operator_new(size) as *mut ParameterizedTestSuiteInfo_cc61_InstantiationInfo
}

#[inline]
pub unsafe fn __Cr___libcpp_allocate_InstantiationInfo___element_count_usize_35_1358c(
    __n: __element_count,
    __align: usize,
) -> *mut ParameterizedTestSuiteInfo_1ec9_InstantiationInfo {
    let size: usize = __n.wrapping_mul(size_of::<ParameterizedTestSuiteInfo_1ec9_InstantiationInfo>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut ParameterizedTestSuiteInfo_1ec9_InstantiationInfo;
    }
    rt::operator_new(size) as *mut ParameterizedTestSuiteInfo_1ec9_InstantiationInfo
}

#[inline]
pub unsafe fn __Cr___libcpp_allocate_InstantiationInfo___element_count_usize_35_afe2c(
    __n: __element_count,
    __align: usize,
) -> *mut ParameterizedTestSuiteInfo_f291_InstantiationInfo {
    let size: usize = __n.wrapping_mul(size_of::<ParameterizedTestSuiteInfo_f291_InstantiationInfo>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut ParameterizedTestSuiteInfo_f291_InstantiationInfo;
    }
    rt::operator_new(size) as *mut ParameterizedTestSuiteInfo_f291_InstantiationInfo
}

#[inline]
pub unsafe fn __Cr___libcpp_allocate_InstantiationInfo___element_count_usize_35_3ca2b(
    __n: __element_count,
    __align: usize,
) -> *mut ParameterizedTestSuiteInfo_d5b8_InstantiationInfo {
    let size: usize = __n.wrapping_mul(size_of::<ParameterizedTestSuiteInfo_d5b8_InstantiationInfo>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut ParameterizedTestSuiteInfo_d5b8_InstantiationInfo;
    }
    rt::operator_new(size) as *mut ParameterizedTestSuiteInfo_d5b8_InstantiationInfo
}

#[inline]
pub unsafe fn __Cr___libcpp_allocate_InstantiationInfo___element_count_usize_35_ff2a9(
    __n: __element_count,
    __align: usize,
) -> *mut ParameterizedTestSuiteInfo_e542_InstantiationInfo {
    let size: usize = __n.wrapping_mul(size_of::<ParameterizedTestSuiteInfo_e542_InstantiationInfo>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut ParameterizedTestSuiteInfo_e542_InstantiationInfo;
    }
    rt::operator_new(size) as *mut ParameterizedTestSuiteInfo_e542_InstantiationInfo
}

#[inline]
pub unsafe fn __Cr___libcpp_allocate_InstantiationInfo___element_count_usize_35_f78a2(
    __n: __element_count,
    __align: usize,
) -> *mut ParameterizedTestSuiteInfo_6b70_InstantiationInfo {
    let size: usize = __n.wrapping_mul(size_of::<ParameterizedTestSuiteInfo_6b70_InstantiationInfo>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut ParameterizedTestSuiteInfo_6b70_InstantiationInfo;
    }
    rt::operator_new(size) as *mut ParameterizedTestSuiteInfo_6b70_InstantiationInfo
}

#[inline]
pub unsafe fn __Cr___libcpp_allocate_InstantiationInfo___element_count_usize_35_e9700(
    __n: __element_count,
    __align: usize,
) -> *mut ParameterizedTestSuiteInfo_a031_InstantiationInfo {
    let size: usize = __n.wrapping_mul(size_of::<ParameterizedTestSuiteInfo_a031_InstantiationInfo>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut ParameterizedTestSuiteInfo_a031_InstantiationInfo;
    }
    rt::operator_new(size) as *mut ParameterizedTestSuiteInfo_a031_InstantiationInfo
}

#[inline]
pub unsafe fn __Cr___libcpp_allocate_InstantiationInfo___element_count_usize_35_e519c(
    __n: __element_count,
    __align: usize,
) -> *mut ParameterizedTestSuiteInfo_35d5_InstantiationInfo {
    let size: usize = __n.wrapping_mul(size_of::<ParameterizedTestSuiteInfo_35d5_InstantiationInfo>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut ParameterizedTestSuiteInfo_35d5_InstantiationInfo;
    }
    rt::operator_new(size) as *mut ParameterizedTestSuiteInfo_35d5_InstantiationInfo
}

#[inline]
pub unsafe fn __Cr___libcpp_allocate_InstantiationInfo___element_count_usize_35_9903d(
    __n: __element_count,
    __align: usize,
) -> *mut ParameterizedTestSuiteInfo_86e2_InstantiationInfo {
    let size: usize = __n.wrapping_mul(size_of::<ParameterizedTestSuiteInfo_86e2_InstantiationInfo>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut ParameterizedTestSuiteInfo_86e2_InstantiationInfo;
    }
    rt::operator_new(size) as *mut ParameterizedTestSuiteInfo_86e2_InstantiationInfo
}

#[inline]
pub unsafe fn __Cr___libcpp_allocate_InstantiationInfo___element_count_usize_35_efe66(
    __n: __element_count,
    __align: usize,
) -> *mut ParameterizedTestSuiteInfo_ab71_InstantiationInfo {
    let size: usize = __n.wrapping_mul(size_of::<ParameterizedTestSuiteInfo_ab71_InstantiationInfo>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut ParameterizedTestSuiteInfo_ab71_InstantiationInfo;
    }
    rt::operator_new(size) as *mut ParameterizedTestSuiteInfo_ab71_InstantiationInfo
}

#[inline]
pub unsafe fn __Cr___libcpp_allocate_InstantiationInfo___element_count_usize_35_e25ff(
    __n: __element_count,
    __align: usize,
) -> *mut ParameterizedTestSuiteInfo_6818_InstantiationInfo {
    let size: usize = __n.wrapping_mul(size_of::<ParameterizedTestSuiteInfo_6818_InstantiationInfo>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut ParameterizedTestSuiteInfo_6818_InstantiationInfo;
    }
    rt::operator_new(size) as *mut ParameterizedTestSuiteInfo_6818_InstantiationInfo
}

#[inline]
pub unsafe fn __Cr___libcpp_allocate_InstantiationInfo___element_count_usize_35_13a05(
    __n: __element_count,
    __align: usize,
) -> *mut ParameterizedTestSuiteInfo_ee71_InstantiationInfo {
    let size: usize = __n.wrapping_mul(size_of::<ParameterizedTestSuiteInfo_ee71_InstantiationInfo>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut ParameterizedTestSuiteInfo_ee71_InstantiationInfo;
    }
    rt::operator_new(size) as *mut ParameterizedTestSuiteInfo_ee71_InstantiationInfo
}

#[inline]
pub unsafe fn __Cr___libcpp_allocate_InstantiationInfo___element_count_usize_35_514cf(
    __n: __element_count,
    __align: usize,
) -> *mut ParameterizedTestSuiteInfo_BytecodeGeneratorTest_InstantiationInfo {
    let size: usize = __n.wrapping_mul(size_of::<ParameterizedTestSuiteInfo_BytecodeGeneratorTest_InstantiationInfo>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align)
            as *mut ParameterizedTestSuiteInfo_BytecodeGeneratorTest_InstantiationInfo;
    }
    rt::operator_new(size) as *mut ParameterizedTestSuiteInfo_BytecodeGeneratorTest_InstantiationInfo
}

#[inline]
pub unsafe fn __Cr___libcpp_allocate_InstantiationInfo___element_count_usize_35_600cb(
    __n: __element_count,
    __align: usize,
) -> *mut ParameterizedTestSuiteInfo_SourcePositionTest_InstantiationInfo {
    let size: usize = __n.wrapping_mul(size_of::<ParameterizedTestSuiteInfo_SourcePositionTest_InstantiationInfo>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align)
            as *mut ParameterizedTestSuiteInfo_SourcePositionTest_InstantiationInfo;
    }
    rt::operator_new(size) as *mut ParameterizedTestSuiteInfo_SourcePositionTest_InstantiationInfo
}

#[inline]
pub unsafe fn __Cr___libcpp_allocate_InstantiationInfo___element_count_usize_35_41fe7(
    __n: __element_count,
    __align: usize,
) -> *mut ParameterizedTestSuiteInfo_9090_InstantiationInfo {
    let size: usize = __n.wrapping_mul(size_of::<ParameterizedTestSuiteInfo_9090_InstantiationInfo>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut ParameterizedTestSuiteInfo_9090_InstantiationInfo;
    }
    rt::operator_new(size) as *mut ParameterizedTestSuiteInfo_9090_InstantiationInfo
}

#[inline]
pub unsafe fn __Cr___libcpp_allocate_InstantiationInfo___element_count_usize_35_9afa2(
    __n: __element_count,
    __align: usize,
) -> *mut ParameterizedTestSuiteInfo_e22d_InstantiationInfo {
    let size: usize = __n.wrapping_mul(size_of::<ParameterizedTestSuiteInfo_e22d_InstantiationInfo>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut ParameterizedTestSuiteInfo_e22d_InstantiationInfo;
    }
    rt::operator_new(size) as *mut ParameterizedTestSuiteInfo_e22d_InstantiationInfo
}

#[inline]
pub unsafe fn __Cr___libcpp_allocate_InstantiationInfo___element_count_usize_35_e5934(
    __n: __element_count,
    __align: usize,
) -> *mut ParameterizedTestSuiteInfo_8d2e_InstantiationInfo {
    let size: usize = __n.wrapping_mul(size_of::<ParameterizedTestSuiteInfo_8d2e_InstantiationInfo>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut ParameterizedTestSuiteInfo_8d2e_InstantiationInfo;
    }
    rt::operator_new(size) as *mut ParameterizedTestSuiteInfo_8d2e_InstantiationInfo
}

#[inline]
pub unsafe fn __Cr___libcpp_allocate_InstantiationInfo___element_count_usize_35_dfb4a(
    __n: __element_count,
    __align: usize,
) -> *mut ParameterizedTestSuiteInfo_03b1_InstantiationInfo {
    let size: usize = __n.wrapping_mul(size_of::<ParameterizedTestSuiteInfo_03b1_InstantiationInfo>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut ParameterizedTestSuiteInfo_03b1_InstantiationInfo;
    }
    rt::operator_new(size) as *mut ParameterizedTestSuiteInfo_03b1_InstantiationInfo
}

#[inline]
pub unsafe fn __Cr___libcpp_allocate_InstantiationInfo___element_count_usize_35_72dd4(
    __n: __element_count,
    __align: usize,
) -> *mut ParameterizedTestSuiteInfo_FunctionBodyDecoderTestTable64_InstantiationInfo {
    let size: usize =
        __n.wrapping_mul(size_of::<ParameterizedTestSuiteInfo_FunctionBodyDecoderTestTable64_InstantiationInfo>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align)
            as *mut ParameterizedTestSuiteInfo_FunctionBodyDecoderTestTable64_InstantiationInfo;
    }
    rt::operator_new(size) as *mut ParameterizedTestSuiteInfo_FunctionBodyDecoderTestTable64_InstantiationInfo
}

#[inline]
pub unsafe fn __Cr___libcpp_allocate_InstantiationInfo___element_count_usize_35_e40d9(
    __n: __element_count,
    __align: usize,
) -> *mut ParameterizedTestSuiteInfo_b4c7_InstantiationInfo {
    let size: usize = __n.wrapping_mul(size_of::<ParameterizedTestSuiteInfo_b4c7_InstantiationInfo>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut ParameterizedTestSuiteInfo_b4c7_InstantiationInfo;
    }
    rt::operator_new(size) as *mut ParameterizedTestSuiteInfo_b4c7_InstantiationInfo
}

#[inline]
pub unsafe fn __Cr___libcpp_allocate_InstantiationInfo___element_count_usize_35_d3afb(
    __n: __element_count,
    __align: usize,
) -> *mut ParameterizedTestSuiteInfo_TrapHandlerTest_InstantiationInfo {
    let size: usize = __n.wrapping_mul(size_of::<ParameterizedTestSuiteInfo_TrapHandlerTest_InstantiationInfo>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align)
            as *mut ParameterizedTestSuiteInfo_TrapHandlerTest_InstantiationInfo;
    }
    rt::operator_new(size) as *mut ParameterizedTestSuiteInfo_TrapHandlerTest_InstantiationInfo
}

#[inline]
pub unsafe fn __Cr___libcpp_allocate_InstantiationInfo___element_count_usize_35_c2281(
    __n: __element_count,
    __align: usize,
) -> *mut ParameterizedTestSuiteInfo_WasmUseCounterTest_InstantiationInfo {
    let size: usize = __n.wrapping_mul(size_of::<ParameterizedTestSuiteInfo_WasmUseCounterTest_InstantiationInfo>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align)
            as *mut ParameterizedTestSuiteInfo_WasmUseCounterTest_InstantiationInfo;
    }
    rt::operator_new(size) as *mut ParameterizedTestSuiteInfo_WasmUseCounterTest_InstantiationInfo
}

#[inline]
pub unsafe fn __libcpp_allocate_e76f(__n: __element_count, __align: usize) -> *mut *mut ParameterizedTestSuiteInfoBase {
    let size: usize = __n.wrapping_mul(size_of::<*mut ParameterizedTestSuiteInfoBase>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut ParameterizedTestSuiteInfoBase;
    }
    rt::operator_new(size) as *mut *mut ParameterizedTestSuiteInfoBase
}

#[inline]
pub unsafe fn __libcpp_allocate_DefaultExportKind(__n: __element_count, __align: usize) -> *mut DefaultExportKind {
    let size: usize = __n.wrapping_mul(size_of::<DefaultExportKind>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut DefaultExportKind;
    }
    rt::operator_new(size) as *mut DefaultExportKind
}

#[inline]
pub unsafe fn __libcpp_allocate_DriverActionKind(__n: __element_count, __align: usize) -> *mut DriverActionKind {
    let size: usize = __n.wrapping_mul(size_of::<DriverActionKind>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut DriverActionKind;
    }
    rt::operator_new(size) as *mut DriverActionKind
}

#[inline]
pub unsafe fn __libcpp_allocate_DriverActionSpec(__n: __element_count, __align: usize) -> *mut DriverActionSpec {
    let size: usize = __n.wrapping_mul(size_of::<DriverActionSpec>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut DriverActionSpec;
    }
    rt::operator_new(size) as *mut DriverActionSpec
}

#[inline]
pub unsafe fn __libcpp_allocate_EdgeKind(__n: __element_count, __align: usize) -> *mut EdgeKind {
    let size: usize = __n.wrapping_mul(size_of::<EdgeKind>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut EdgeKind;
    }
    rt::operator_new(size) as *mut EdgeKind
}

#[inline]
pub unsafe fn __libcpp_allocate_EdgeSpec(__n: __element_count, __align: usize) -> *mut EdgeSpec {
    let size: usize = __n.wrapping_mul(size_of::<EdgeSpec>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut EdgeSpec;
    }
    rt::operator_new(size) as *mut EdgeSpec
}

#[inline]
pub unsafe fn __libcpp_allocate_OpKind(__n: __element_count, __align: usize) -> *mut OpKind {
    let size: usize = __n.wrapping_mul(size_of::<OpKind>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut OpKind;
    }
    rt::operator_new(size) as *mut OpKind
}

#[inline]
pub unsafe fn __libcpp_allocate_SourceModuleSpec(__n: __element_count, __align: usize) -> *mut SourceModuleSpec {
    let size: usize = __n.wrapping_mul(size_of::<SourceModuleSpec>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut SourceModuleSpec;
    }
    rt::operator_new(size) as *mut SourceModuleSpec
}

#[inline]
pub unsafe fn __libcpp_allocate_StmtSpec(__n: __element_count, __align: usize) -> *mut StmtSpec {
    let size: usize = __n.wrapping_mul(size_of::<StmtSpec>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut StmtSpec;
    }
    rt::operator_new(size) as *mut StmtSpec
}

#[inline]
pub unsafe fn __libcpp_allocate_SyntheticModuleKind(__n: __element_count, __align: usize) -> *mut SyntheticModuleKind {
    let size: usize = __n.wrapping_mul(size_of::<SyntheticModuleKind>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut SyntheticModuleKind;
    }
    rt::operator_new(size) as *mut SyntheticModuleKind
}

#[inline]
pub unsafe fn __libcpp_allocate_ThenSettleKind(__n: __element_count, __align: usize) -> *mut ThenSettleKind {
    let size: usize = __n.wrapping_mul(size_of::<ThenSettleKind>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut ThenSettleKind;
    }
    rt::operator_new(size) as *mut ThenSettleKind
}

#[inline]
pub unsafe fn __libcpp_allocate_WrapperKind(__n: __element_count, __align: usize) -> *mut WrapperKind {
    let size: usize = __n.wrapping_mul(size_of::<WrapperKind>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut WrapperKind;
    }
    rt::operator_new(size) as *mut WrapperKind
}

#[inline]
pub unsafe fn __libcpp_allocate_Global_Function(__n: __element_count, __align: usize) -> *mut Global_Function {
    let size: usize = __n.wrapping_mul(size_of::<Global_Function>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut Global_Function;
    }
    rt::operator_new(size) as *mut Global_Function
}

#[inline]
pub unsafe fn __libcpp_allocate_Global_Module(__n: __element_count, __align: usize) -> *mut Global_Module {
    let size: usize = __n.wrapping_mul(size_of::<Global_Module>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut Global_Module;
    }
    rt::operator_new(size) as *mut Global_Module
}

#[inline]
pub unsafe fn __libcpp_allocate_Isolate_ptr(__n: __element_count, __align: usize) -> *mut *mut Isolate {
    let size: usize = __n.wrapping_mul(size_of::<*mut Isolate>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut Isolate;
    }
    rt::operator_new(size) as *mut *mut Isolate
}

#[inline]
pub unsafe fn __libcpp_allocate_Local_String_(__n: __element_count, __align: usize) -> *mut Local_String_ {
    let size: usize = __n.wrapping_mul(size_of::<Local_String_>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut Local_String_;
    }
    rt::operator_new(size) as *mut Local_String_
}

#[inline]
pub unsafe fn __libcpp_allocate_TracedReference_Object(
    __n: __element_count,
    __align: usize,
) -> *mut TracedReference_Object {
    let size: usize = __n.wrapping_mul(size_of::<TracedReference_Object>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut TracedReference_Object;
    }
    rt::operator_new(size) as *mut TracedReference_Object
}

#[inline]
pub unsafe fn __libcpp_allocate_1240(
    __n: __element_count,
    __align: usize,
) -> *mut ImplicitLifetimeNonTrivialConstructor {
    let size: usize = __n.wrapping_mul(size_of::<ImplicitLifetimeNonTrivialConstructor>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut ImplicitLifetimeNonTrivialConstructor;
    }
    rt::operator_new(size) as *mut ImplicitLifetimeNonTrivialConstructor
}

#[inline]
pub unsafe fn __libcpp_allocate_NonTrivial_i32(__n: __element_count, __align: usize) -> *mut NonTrivial_i32 {
    let size: usize = __n.wrapping_mul(size_of::<NonTrivial_i32>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut NonTrivial_i32;
    }
    rt::operator_new(size) as *mut NonTrivial_i32
}

#[inline]
pub unsafe fn __libcpp_allocate_SharedFlag(__n: __element_count, __align: usize) -> *mut SharedFlag {
    let size: usize = __n.wrapping_mul(size_of::<SharedFlag>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut SharedFlag;
    }
    rt::operator_new(size) as *mut SharedFlag
}

#[inline]
pub unsafe fn __libcpp_allocate_ThreadId(__n: __element_count, __align: usize) -> *mut ThreadId {
    let size: usize = __n.wrapping_mul(size_of::<ThreadId>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut ThreadId;
    }
    rt::operator_new(size) as *mut ThreadId
}

#[inline]
pub unsafe fn __libcpp_allocate_TestClass1(__n: __element_count, __align: usize) -> *mut TestClass1 {
    let size: usize = __n.wrapping_mul(size_of::<TestClass1>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut TestClass1;
    }
    rt::operator_new(size) as *mut TestClass1
}

#[inline]
pub unsafe fn __libcpp_allocate_Location(__n: __element_count, __align: usize) -> *mut Location {
    let size: usize = __n.wrapping_mul(size_of::<Location>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut Location;
    }
    rt::operator_new(size) as *mut Location
}

#[inline]
pub unsafe fn __libcpp_allocate_ScopeType(__n: __element_count, __align: usize) -> *mut ScopeIterator_ScopeType {
    let size: usize = __n.wrapping_mul(size_of::<ScopeIterator_ScopeType>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut ScopeIterator_ScopeType;
    }
    rt::operator_new(size) as *mut ScopeIterator_ScopeType
}

#[inline]
pub unsafe fn __libcpp_allocate_ObjectRequest(
    __n: __element_count,
    __align: usize,
) -> *mut InnerPointerResolutionTest_ObjectRequest {
    let size: usize = __n.wrapping_mul(size_of::<InnerPointerResolutionTest_ObjectRequest>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut InnerPointerResolutionTest_ObjectRequest;
    }
    rt::operator_new(size) as *mut InnerPointerResolutionTest_ObjectRequest
}

#[inline]
pub unsafe fn __libcpp_allocate_SnapshotScopeId(__n: __element_count, __align: usize) -> *mut SnapshotScopeId {
    let size: usize = __n.wrapping_mul(size_of::<SnapshotScopeId>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut SnapshotScopeId;
    }
    rt::operator_new(size) as *mut SnapshotScopeId
}

#[inline]
pub unsafe fn __libcpp_allocate_SnapshotSourceScopeData_ptr(
    __n: __element_count,
    __align: usize,
) -> *mut *mut SnapshotSourceScopeData {
    let size: usize = __n.wrapping_mul(size_of::<*mut SnapshotSourceScopeData>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut SnapshotSourceScopeData;
    }
    rt::operator_new(size) as *mut *mut SnapshotSourceScopeData
}

#[inline]
pub unsafe fn __libcpp_allocate_SnapshotSourceScopeData(
    __n: __element_count,
    __align: usize,
) -> *mut SnapshotSourceScopeData {
    let size: usize = __n.wrapping_mul(size_of::<SnapshotSourceScopeData>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut SnapshotSourceScopeData;
    }
    rt::operator_new(size) as *mut SnapshotSourceScopeData
}

#[inline]
pub unsafe fn __libcpp_allocate_TracedReferenceWrapper_ptr(
    __n: __element_count,
    __align: usize,
) -> *mut *mut TracedReferenceWrapper {
    let size: usize = __n.wrapping_mul(size_of::<*mut TracedReferenceWrapper>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut TracedReferenceWrapper;
    }
    rt::operator_new(size) as *mut *mut TracedReferenceWrapper
}

#[inline]
pub unsafe fn __libcpp_allocate_VariableDefinition(__n: __element_count, __align: usize) -> *mut VariableDefinition {
    let size: usize = __n.wrapping_mul(size_of::<VariableDefinition>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut VariableDefinition;
    }
    rt::operator_new(size) as *mut VariableDefinition
}

#[inline]
pub unsafe fn __Cr___libcpp_allocate_Chunk___element_count_usize_35_f3e08(
    __n: __element_count,
    __align: usize,
) -> *mut Collector_i32_Chunk {
    let size: usize = __n.wrapping_mul(size_of::<Collector_i32_Chunk>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut Collector_i32_Chunk;
    }
    rt::operator_new(size) as *mut Collector_i32_Chunk
}

#[inline]
pub unsafe fn __libcpp_allocate_DirectHandleUnchecked_HeapNumber(
    __n: __element_count,
    __align: usize,
) -> *mut DirectHandleUnchecked_HeapNumber {
    let size: usize = __n.wrapping_mul(size_of::<DirectHandleUnchecked_HeapNumber>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut DirectHandleUnchecked_HeapNumber;
    }
    rt::operator_new(size) as *mut DirectHandleUnchecked_HeapNumber
}

#[inline]
pub unsafe fn __libcpp_allocate_DirectHandleUnchecked_JSObject(
    __n: __element_count,
    __align: usize,
) -> *mut DirectHandleUnchecked_JSObject {
    let size: usize = __n.wrapping_mul(size_of::<DirectHandleUnchecked_JSObject>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut DirectHandleUnchecked_JSObject;
    }
    rt::operator_new(size) as *mut DirectHandleUnchecked_JSObject
}

#[inline]
pub unsafe fn __libcpp_allocate_FeedbackSlot(__n: __element_count, __align: usize) -> *mut FeedbackSlot {
    let size: usize = __n.wrapping_mul(size_of::<FeedbackSlot>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut FeedbackSlot;
    }
    rt::operator_new(size) as *mut FeedbackSlot
}

#[inline]
pub unsafe fn __libcpp_allocate_FlagAndName(__n: __element_count, __align: usize) -> *mut FlagAndName {
    let size: usize = __n.wrapping_mul(size_of::<FlagAndName>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut FlagAndName;
    }
    rt::operator_new(size) as *mut FlagAndName
}

#[inline]
pub unsafe fn __libcpp_allocate_Float32(__n: __element_count, __align: usize) -> *mut Float32 {
    let size: usize = __n.wrapping_mul(size_of::<Float32>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut Float32;
    }
    rt::operator_new(size) as *mut Float32
}

#[inline]
pub unsafe fn __libcpp_allocate_Handle_FixedArray(__n: __element_count, __align: usize) -> *mut Handle_FixedArray {
    let size: usize = __n.wrapping_mul(size_of::<Handle_FixedArray>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut Handle_FixedArray;
    }
    rt::operator_new(size) as *mut Handle_FixedArray
}

#[inline]
pub unsafe fn __libcpp_allocate_Handle_HeapNumber(__n: __element_count, __align: usize) -> *mut Handle_HeapNumber {
    let size: usize = __n.wrapping_mul(size_of::<Handle_HeapNumber>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut Handle_HeapNumber;
    }
    rt::operator_new(size) as *mut Handle_HeapNumber
}

#[inline]
pub unsafe fn __libcpp_allocate_Handle_JSArray(__n: __element_count, __align: usize) -> *mut Handle_JSArray {
    let size: usize = __n.wrapping_mul(size_of::<Handle_JSArray>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut Handle_JSArray;
    }
    rt::operator_new(size) as *mut Handle_JSArray
}

#[inline]
pub unsafe fn __libcpp_allocate_Handle_String_(__n: __element_count, __align: usize) -> *mut Handle_String_ {
    let size: usize = __n.wrapping_mul(size_of::<Handle_String_>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut Handle_String_;
    }
    rt::operator_new(size) as *mut Handle_String_
}

#[inline]
pub unsafe fn __libcpp_allocate_Handle_WasmExportedFunction(
    __n: __element_count,
    __align: usize,
) -> *mut Handle_WasmExportedFunction {
    let size: usize = __n.wrapping_mul(size_of::<Handle_WasmExportedFunction>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut Handle_WasmExportedFunction;
    }
    rt::operator_new(size) as *mut Handle_WasmExportedFunction
}

#[inline]
pub unsafe fn __libcpp_allocate_LocalUnchecked_FixedArray(
    __n: __element_count,
    __align: usize,
) -> *mut LocalUnchecked_FixedArray {
    let size: usize = __n.wrapping_mul(size_of::<LocalUnchecked_FixedArray>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut LocalUnchecked_FixedArray;
    }
    rt::operator_new(size) as *mut LocalUnchecked_FixedArray
}

#[inline]
pub unsafe fn __libcpp_allocate_MicrotaskQueueTestConfig(
    __n: __element_count,
    __align: usize,
) -> *mut MicrotaskQueueTestConfig {
    let size: usize = __n.wrapping_mul(size_of::<MicrotaskQueueTestConfig>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut MicrotaskQueueTestConfig;
    }
    rt::operator_new(size) as *mut MicrotaskQueueTestConfig
}

#[inline]
pub unsafe fn __libcpp_allocate_ParkedThread_ptr(__n: __element_count, __align: usize) -> *mut *mut ParkedThread {
    let size: usize = __n.wrapping_mul(size_of::<*mut ParkedThread>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut ParkedThread;
    }
    rt::operator_new(size) as *mut *mut ParkedThread
}

#[inline]
pub unsafe fn __libcpp_allocate_PositionTableEntry(__n: __element_count, __align: usize) -> *mut PositionTableEntry {
    let size: usize = __n.wrapping_mul(size_of::<PositionTableEntry>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut PositionTableEntry;
    }
    rt::operator_new(size) as *mut PositionTableEntry
}

#[inline]
pub unsafe fn __libcpp_allocate_PropertyDetails(__n: __element_count, __align: usize) -> *mut PropertyDetails {
    let size: usize = __n.wrapping_mul(size_of::<PropertyDetails>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut PropertyDetails;
    }
    rt::operator_new(size) as *mut PropertyDetails
}

#[inline]
pub unsafe fn __libcpp_allocate_Register(__n: __element_count, __align: usize) -> *mut Register {
    let size: usize = __n.wrapping_mul(size_of::<Register>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut Register;
    }
    rt::operator_new(size) as *mut Register
}

#[inline]
pub unsafe fn __libcpp_allocate_RunningThread_ptr(__n: __element_count, __align: usize) -> *mut *mut RunningThread {
    let size: usize = __n.wrapping_mul(size_of::<*mut RunningThread>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut RunningThread;
    }
    rt::operator_new(size) as *mut *mut RunningThread
}

#[inline]
pub unsafe fn __libcpp_allocate_FunctionId(__n: __element_count, __align: usize) -> *mut Runtime_FunctionId {
    let size: usize = __n.wrapping_mul(size_of::<Runtime_FunctionId>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut Runtime_FunctionId;
    }
    rt::operator_new(size) as *mut Runtime_FunctionId
}

#[inline]
pub unsafe fn __libcpp_allocate_Segment_ptr(__n: __element_count, __align: usize) -> *mut *mut Segment {
    let size: usize = __n.wrapping_mul(size_of::<*mut Segment>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut Segment;
    }
    rt::operator_new(size) as *mut *mut Segment
}

#[inline]
pub unsafe fn __libcpp_allocate_SegmentBase(
    __n: __element_count,
    __align: usize,
) -> *mut SegmentedTableBase_SegmentBase {
    let size: usize = __n.wrapping_mul(size_of::<SegmentedTableBase_SegmentBase>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut SegmentedTableBase_SegmentBase;
    }
    rt::operator_new(size) as *mut SegmentedTableBase_SegmentBase
}

#[inline]
pub unsafe fn __libcpp_allocate_Tagged_FixedArray(__n: __element_count, __align: usize) -> *mut Tagged_FixedArray {
    let size: usize = __n.wrapping_mul(size_of::<Tagged_FixedArray>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut Tagged_FixedArray;
    }
    rt::operator_new(size) as *mut Tagged_FixedArray
}

#[inline]
pub unsafe fn __Cr___libcpp_allocate_Value___element_count_usize_35_91b60(
    __n: __element_count,
    __align: usize,
) -> *mut Token_Value {
    let size: usize = __n.wrapping_mul(size_of::<Token_Value>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut Token_Value;
    }
    rt::operator_new(size) as *mut Token_Value
}

#[inline]
pub unsafe fn __libcpp_allocate_WasmCodePointer(__n: __element_count, __align: usize) -> *mut WasmCodePointer {
    let size: usize = __n.wrapping_mul(size_of::<WasmCodePointer>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut WasmCodePointer;
    }
    rt::operator_new(size) as *mut WasmCodePointer
}

#[inline]
pub unsafe fn __libcpp_allocate_XMMRegister(__n: __element_count, __align: usize) -> *mut XMMRegister {
    let size: usize = __n.wrapping_mul(size_of::<XMMRegister>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut XMMRegister;
    }
    rt::operator_new(size) as *mut XMMRegister
}

#[inline]
pub unsafe fn __libcpp_allocate_ParameterType(__n: __element_count, __align: usize) -> *mut ParameterType {
    let size: usize = __n.wrapping_mul(size_of::<ParameterType>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut ParameterType;
    }
    rt::operator_new(size) as *mut ParameterType
}

#[inline]
pub unsafe fn __libcpp_allocate_AllocatedOperand(__n: __element_count, __align: usize) -> *mut AllocatedOperand {
    let size: usize = __n.wrapping_mul(size_of::<AllocatedOperand>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut AllocatedOperand;
    }
    rt::operator_new(size) as *mut AllocatedOperand
}

#[inline]
pub unsafe fn __libcpp_allocate_ConstantOperand(__n: __element_count, __align: usize) -> *mut ConstantOperand {
    let size: usize = __n.wrapping_mul(size_of::<ConstantOperand>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut ConstantOperand;
    }
    rt::operator_new(size) as *mut ConstantOperand
}

#[inline]
pub unsafe fn __libcpp_allocate_ElementAccess(__n: __element_count, __align: usize) -> *mut ElementAccess {
    let size: usize = __n.wrapping_mul(size_of::<ElementAccess>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut ElementAccess;
    }
    rt::operator_new(size) as *mut ElementAccess
}

#[inline]
pub unsafe fn __libcpp_allocate_FeedbackSource(__n: __element_count, __align: usize) -> *mut FeedbackSource {
    let size: usize = __n.wrapping_mul(size_of::<FeedbackSource>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut FeedbackSource;
    }
    rt::operator_new(size) as *mut FeedbackSource
}

#[inline]
pub unsafe fn __libcpp_allocate_FrameStateDescriptor_ptr_ptr(
    __n: __element_count,
    __align: usize,
) -> *mut *mut *mut FrameStateDescriptor {
    let size: usize = __n.wrapping_mul(size_of::<*mut *mut FrameStateDescriptor>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut *mut FrameStateDescriptor;
    }
    rt::operator_new(size) as *mut *mut *mut FrameStateDescriptor
}

#[inline]
pub unsafe fn __libcpp_allocate_FrameStateDescriptor_ptr(
    __n: __element_count,
    __align: usize,
) -> *mut *mut FrameStateDescriptor {
    let size: usize = __n.wrapping_mul(size_of::<*mut FrameStateDescriptor>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut FrameStateDescriptor;
    }
    rt::operator_new(size) as *mut *mut FrameStateDescriptor
}

#[inline]
pub unsafe fn __libcpp_allocate_Instruction_ptr_ptr(
    __n: __element_count,
    __align: usize,
) -> *mut *mut *mut Instruction {
    let size: usize = __n.wrapping_mul(size_of::<*mut *mut Instruction>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut *mut Instruction;
    }
    rt::operator_new(size) as *mut *mut *mut Instruction
}

#[inline]
pub unsafe fn __libcpp_allocate_Instruction_ptr(__n: __element_count, __align: usize) -> *mut *mut Instruction {
    let size: usize = __n.wrapping_mul(size_of::<*mut Instruction>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut Instruction;
    }
    rt::operator_new(size) as *mut *mut Instruction
}

#[inline]
pub unsafe fn __libcpp_allocate_BlockCompletion(
    __n: __element_count,
    __align: usize,
) -> *mut InstructionSequenceTest_BlockCompletion {
    let size: usize = __n.wrapping_mul(size_of::<InstructionSequenceTest_BlockCompletion>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut InstructionSequenceTest_BlockCompletion;
    }
    rt::operator_new(size) as *mut InstructionSequenceTest_BlockCompletion
}

#[inline]
pub unsafe fn __libcpp_allocate_LoopData(
    __n: __element_count,
    __align: usize,
) -> *mut InstructionSequenceTest_LoopData {
    let size: usize = __n.wrapping_mul(size_of::<InstructionSequenceTest_LoopData>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut InstructionSequenceTest_LoopData;
    }
    rt::operator_new(size) as *mut InstructionSequenceTest_LoopData
}

#[inline]
pub unsafe fn __libcpp_allocate_PersistentMap_i32_i32(
    __n: __element_count,
    __align: usize,
) -> *mut PersistentMap_i32_i32 {
    let size: usize = __n.wrapping_mul(size_of::<PersistentMap_i32_i32>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut PersistentMap_i32_i32;
    }
    rt::operator_new(size) as *mut PersistentMap_i32_i32
}

#[inline]
pub unsafe fn __libcpp_allocate_WriteBarrierKind(__n: __element_count, __align: usize) -> *mut WriteBarrierKind {
    let size: usize = __n.wrapping_mul(size_of::<WriteBarrierKind>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut WriteBarrierKind;
    }
    rt::operator_new(size) as *mut WriteBarrierKind
}

#[inline]
pub unsafe fn __Cr___libcpp_allocate_SharedOperator___element_count_usize_35_e22b3(
    __n: __element_count,
    __align: usize,
) -> *mut SharedOperator {
    let size: usize = __n.wrapping_mul(size_of::<SharedOperator>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut SharedOperator;
    }
    rt::operator_new(size) as *mut SharedOperator
}

#[inline]
pub unsafe fn __Cr___libcpp_allocate_SharedOperator___element_count_usize_35_f8543(
    __n: __element_count,
    __align: usize,
) -> *mut crate::test_::unittests::compiler::js_operator_unittest::SharedOperator {
    let size: usize =
        __n.wrapping_mul(size_of::<crate::test_::unittests::compiler::js_operator_unittest::SharedOperator>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align)
            as *mut crate::test_::unittests::compiler::js_operator_unittest::SharedOperator;
    }
    rt::operator_new(size) as *mut crate::test_::unittests::compiler::js_operator_unittest::SharedOperator
}

#[inline]
pub unsafe fn __libcpp_allocate_PureOperator(__n: __element_count, __align: usize) -> *mut PureOperator {
    let size: usize = __n.wrapping_mul(size_of::<PureOperator>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut PureOperator;
    }
    rt::operator_new(size) as *mut PureOperator
}

#[inline]
pub unsafe fn __libcpp_allocate_BinaryOperation(__n: __element_count, __align: usize) -> *mut BinaryOperation {
    let size: usize = __n.wrapping_mul(size_of::<BinaryOperation>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut BinaryOperation;
    }
    rt::operator_new(size) as *mut BinaryOperation
}

#[inline]
pub unsafe fn __libcpp_allocate_LoadWithToInt64Extension(
    __n: __element_count,
    __align: usize,
) -> *mut LoadWithToInt64Extension {
    let size: usize = __n.wrapping_mul(size_of::<LoadWithToInt64Extension>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut LoadWithToInt64Extension;
    }
    rt::operator_new(size) as *mut LoadWithToInt64Extension
}

#[inline]
pub unsafe fn __libcpp_allocate_MachInst2(__n: __element_count, __align: usize) -> *mut MachInst2 {
    let size: usize = __n.wrapping_mul(size_of::<MachInst2>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut MachInst2;
    }
    rt::operator_new(size) as *mut MachInst2
}

#[inline]
pub unsafe fn __libcpp_allocate_MemoryAccess(__n: __element_count, __align: usize) -> *mut MemoryAccess {
    let size: usize = __n.wrapping_mul(size_of::<MemoryAccess>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut MemoryAccess;
    }
    rt::operator_new(size) as *mut MemoryAccess
}

#[inline]
pub unsafe fn __libcpp_allocate_AddOrSub128(__n: __element_count, __align: usize) -> *mut AddOrSub128 {
    let size: usize = __n.wrapping_mul(size_of::<AddOrSub128>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut AddOrSub128;
    }
    rt::operator_new(size) as *mut AddOrSub128
}

#[inline]
pub unsafe fn __libcpp_allocate_ArchShuffle(__n: __element_count, __align: usize) -> *mut ArchShuffle {
    let size: usize = __n.wrapping_mul(size_of::<ArchShuffle>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut ArchShuffle;
    }
    rt::operator_new(size) as *mut ArchShuffle
}

#[inline]
pub unsafe fn __libcpp_allocate_BoundedLoop(__n: __element_count, __align: usize) -> *mut BoundedLoop {
    let size: usize = __n.wrapping_mul(size_of::<BoundedLoop>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut BoundedLoop;
    }
    rt::operator_new(size) as *mut BoundedLoop
}

#[inline]
pub unsafe fn __libcpp_allocate_BoundedPartialLoop(__n: __element_count, __align: usize) -> *mut BoundedPartialLoop {
    let size: usize = __n.wrapping_mul(size_of::<BoundedPartialLoop>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut BoundedPartialLoop;
    }
    rt::operator_new(size) as *mut BoundedPartialLoop
}

#[inline]
pub unsafe fn __libcpp_allocate_Float32Type(__n: __element_count, __align: usize) -> *mut Float32Type {
    let size: usize = __n.wrapping_mul(size_of::<Float32Type>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut Float32Type;
    }
    rt::operator_new(size) as *mut Float32Type
}

#[inline]
pub unsafe fn __libcpp_allocate_Float64Type(__n: __element_count, __align: usize) -> *mut Float64Type {
    let size: usize = __n.wrapping_mul(size_of::<Float64Type>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut Float64Type;
    }
    rt::operator_new(size) as *mut Float64Type
}

#[inline]
pub unsafe fn __libcpp_allocate_OverflowBinopOp(__n: __element_count, __align: usize) -> *mut OverflowBinopOp {
    let size: usize = __n.wrapping_mul(size_of::<OverflowBinopOp>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut OverflowBinopOp;
    }
    rt::operator_new(size) as *mut OverflowBinopOp
}

#[inline]
pub unsafe fn __libcpp_allocate_ShuffleWithZeroInput(
    __n: __element_count,
    __align: usize,
) -> *mut ShuffleWithZeroInput {
    let size: usize = __n.wrapping_mul(size_of::<ShuffleWithZeroInput>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut ShuffleWithZeroInput;
    }
    rt::operator_new(size) as *mut ShuffleWithZeroInput
}

#[inline]
pub unsafe fn __libcpp_allocate_SwizzleConstants(__n: __element_count, __align: usize) -> *mut SwizzleConstants {
    let size: usize = __n.wrapping_mul(size_of::<SwizzleConstants>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut SwizzleConstants;
    }
    rt::operator_new(size) as *mut SwizzleConstants
}

#[inline]
pub unsafe fn __libcpp_allocate_Word32Type(__n: __element_count, __align: usize) -> *mut Word32Type {
    let size: usize = __n.wrapping_mul(size_of::<Word32Type>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut Word32Type;
    }
    rt::operator_new(size) as *mut Word32Type
}

#[inline]
pub unsafe fn __libcpp_allocate_Word64Type(__n: __element_count, __align: usize) -> *mut Word64Type {
    let size: usize = __n.wrapping_mul(size_of::<Word64Type>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut Word64Type;
    }
    rt::operator_new(size) as *mut Word64Type
}

#[inline]
pub unsafe fn __libcpp_allocate_RegisterTransfer(
    __n: __element_count,
    __align: usize,
) -> *mut BytecodeRegisterOptimizerTest_RegisterTransfer {
    let size: usize = __n.wrapping_mul(size_of::<BytecodeRegisterOptimizerTest_RegisterTransfer>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut BytecodeRegisterOptimizerTest_RegisterTransfer;
    }
    rt::operator_new(size) as *mut BytecodeRegisterOptimizerTest_RegisterTransfer
}

#[inline]
pub unsafe fn __libcpp_allocate_GoldenCase(__n: __element_count, __align: usize) -> *mut GoldenCase {
    let size: usize = __n.wrapping_mul(size_of::<GoldenCase>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut GoldenCase;
    }
    rt::operator_new(size) as *mut GoldenCase
}

#[inline]
pub unsafe fn __libcpp_allocate_TestCaseData(__n: __element_count, __align: usize) -> *mut TestCaseData {
    let size: usize = __n.wrapping_mul(size_of::<TestCaseData>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut TestCaseData;
    }
    rt::operator_new(size) as *mut TestCaseData
}

#[inline]
pub unsafe fn __libcpp_allocate_StackEntry(
    __n: __element_count,
    __align: usize,
) -> *mut HAMT_i32_i32_Iterator__StackEntry {
    let size: usize = __n.wrapping_mul(size_of::<HAMT_i32_i32_Iterator__StackEntry>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut HAMT_i32_i32_Iterator__StackEntry;
    }
    rt::operator_new(size) as *mut HAMT_i32_i32_Iterator__StackEntry
}

#[inline]
pub unsafe fn __Cr___libcpp_allocate_LeafNode_ptr___element_count_usize_35_08d6c(
    __n: __element_count,
    __align: usize,
) -> *mut *mut KnaMap_i32_i32_4_LeafNode {
    let size: usize = __n.wrapping_mul(size_of::<*mut KnaMap_i32_i32_4_LeafNode>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut KnaMap_i32_i32_4_LeafNode;
    }
    rt::operator_new(size) as *mut *mut KnaMap_i32_i32_4_LeafNode
}

#[inline]
pub unsafe fn __Cr___libcpp_allocate_TreeNodeBase_ptr___element_count_usize_35_161b3(
    __n: __element_count,
    __align: usize,
) -> *mut *mut KnaMap_i32_i32_4_TreeNodeBase {
    let size: usize = __n.wrapping_mul(size_of::<*mut KnaMap_i32_i32_4_TreeNodeBase>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut KnaMap_i32_i32_4_TreeNodeBase;
    }
    rt::operator_new(size) as *mut *mut KnaMap_i32_i32_4_TreeNodeBase
}

#[inline]
pub unsafe fn __Cr___libcpp_allocate_LeafNode_ptr___element_count_usize_35_f6152(
    __n: __element_count,
    __align: usize,
) -> *mut *mut KnaMap_i32_i32_LeafNode {
    let size: usize = __n.wrapping_mul(size_of::<*mut KnaMap_i32_i32_LeafNode>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut KnaMap_i32_i32_LeafNode;
    }
    rt::operator_new(size) as *mut *mut KnaMap_i32_i32_LeafNode
}

#[inline]
pub unsafe fn __Cr___libcpp_allocate_TreeNodeBase_ptr___element_count_usize_35_27a2c(
    __n: __element_count,
    __align: usize,
) -> *mut *mut KnaMap_i32_i32_TreeNodeBase {
    let size: usize = __n.wrapping_mul(size_of::<*mut KnaMap_i32_i32_TreeNodeBase>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut KnaMap_i32_i32_TreeNodeBase;
    }
    rt::operator_new(size) as *mut *mut KnaMap_i32_i32_TreeNodeBase
}

#[inline]
pub unsafe fn __Cr___libcpp_allocate_LeafNode_ptr___element_count_usize_35_28fe3(
    __n: __element_count,
    __align: usize,
) -> *mut *mut KnaMap_i32_MockNodeInfo_4_LeafNode {
    let size: usize = __n.wrapping_mul(size_of::<*mut KnaMap_i32_MockNodeInfo_4_LeafNode>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut KnaMap_i32_MockNodeInfo_4_LeafNode;
    }
    rt::operator_new(size) as *mut *mut KnaMap_i32_MockNodeInfo_4_LeafNode
}

#[inline]
pub unsafe fn __Cr___libcpp_allocate_TreeNodeBase_ptr___element_count_usize_35_89ffd(
    __n: __element_count,
    __align: usize,
) -> *mut *mut KnaMap_i32_MockNodeInfo_4_TreeNodeBase {
    let size: usize = __n.wrapping_mul(size_of::<*mut KnaMap_i32_MockNodeInfo_4_TreeNodeBase>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut KnaMap_i32_MockNodeInfo_4_TreeNodeBase;
    }
    rt::operator_new(size) as *mut *mut KnaMap_i32_MockNodeInfo_4_TreeNodeBase
}

#[inline]
pub unsafe fn __Cr___libcpp_allocate_LeafNode_ptr___element_count_usize_35_bb612(
    __n: __element_count,
    __align: usize,
) -> *mut *mut KnaMap_i32_KnaMap_i32_i32_4_4_LeafNode {
    let size: usize = __n.wrapping_mul(size_of::<*mut KnaMap_i32_KnaMap_i32_i32_4_4_LeafNode>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut KnaMap_i32_KnaMap_i32_i32_4_4_LeafNode;
    }
    rt::operator_new(size) as *mut *mut KnaMap_i32_KnaMap_i32_i32_4_4_LeafNode
}

#[inline]
pub unsafe fn __Cr___libcpp_allocate_TreeNodeBase_ptr___element_count_usize_35_e3da3(
    __n: __element_count,
    __align: usize,
) -> *mut *mut KnaMap_i32_KnaMap_i32_i32_4_4_TreeNodeBase {
    let size: usize = __n.wrapping_mul(size_of::<*mut KnaMap_i32_KnaMap_i32_i32_4_4_TreeNodeBase>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut KnaMap_i32_KnaMap_i32_i32_4_4_TreeNodeBase;
    }
    rt::operator_new(size) as *mut *mut KnaMap_i32_KnaMap_i32_i32_4_4_TreeNodeBase
}

#[inline]
pub unsafe fn __Cr___libcpp_allocate_LeafNode_ptr___element_count_usize_35_97442(
    __n: __element_count,
    __align: usize,
) -> *mut *mut KnaMap_u32_MockAvailableExpression_4_LeafNode {
    let size: usize = __n.wrapping_mul(size_of::<*mut KnaMap_u32_MockAvailableExpression_4_LeafNode>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut KnaMap_u32_MockAvailableExpression_4_LeafNode;
    }
    rt::operator_new(size) as *mut *mut KnaMap_u32_MockAvailableExpression_4_LeafNode
}

#[inline]
pub unsafe fn __Cr___libcpp_allocate_TreeNodeBase_ptr___element_count_usize_35_37e5f(
    __n: __element_count,
    __align: usize,
) -> *mut *mut KnaMap_u32_MockAvailableExpression_4_TreeNodeBase {
    let size: usize = __n.wrapping_mul(size_of::<*mut KnaMap_u32_MockAvailableExpression_4_TreeNodeBase>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut KnaMap_u32_MockAvailableExpression_4_TreeNodeBase;
    }
    rt::operator_new(size) as *mut *mut KnaMap_u32_MockAvailableExpression_4_TreeNodeBase
}

#[inline]
pub unsafe fn __libcpp_allocate_Flag(__n: __element_count, __align: usize) -> *mut Flag {
    let size: usize = __n.wrapping_mul(size_of::<Flag>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut Flag;
    }
    rt::operator_new(size) as *mut Flag
}

#[inline]
pub unsafe fn __libcpp_allocate_Node_ptr(__n: __element_count, __align: usize) -> *mut *mut Node {
    let size: usize = __n.wrapping_mul(size_of::<*mut Node>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut Node;
    }
    rt::operator_new(size) as *mut *mut Node
}

#[inline]
pub unsafe fn __libcpp_allocate_InternalFieldData_ptr(
    __n: __element_count,
    __align: usize,
) -> *mut *mut InternalFieldData {
    let size: usize = __n.wrapping_mul(size_of::<*mut InternalFieldData>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut InternalFieldData;
    }
    rt::operator_new(size) as *mut *mut InternalFieldData
}

#[inline]
pub unsafe fn __libcpp_allocate_OneByteResource_ptr(__n: __element_count, __align: usize) -> *mut *mut OneByteResource {
    let size: usize = __n.wrapping_mul(size_of::<*mut OneByteResource>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut OneByteResource;
    }
    rt::operator_new(size) as *mut *mut OneByteResource
}

#[inline]
pub unsafe fn __libcpp_allocate_TwoByteResource_ptr(__n: __element_count, __align: usize) -> *mut *mut TwoByteResource {
    let size: usize = __n.wrapping_mul(size_of::<*mut TwoByteResource>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut TwoByteResource;
    }
    rt::operator_new(size) as *mut *mut TwoByteResource
}

#[inline]
pub unsafe fn __libcpp_allocate_Symbol_ptr(__n: __element_count, __align: usize) -> *mut *mut Symbol {
    let size: usize = __n.wrapping_mul(size_of::<*mut Symbol>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut Symbol;
    }
    rt::operator_new(size) as *mut *mut Symbol
}

#[inline]
pub unsafe fn __libcpp_allocate_BreakPoint(__n: __element_count, __align: usize) -> *mut BreakHandler_BreakPoint {
    let size: usize = __n.wrapping_mul(size_of::<BreakHandler_BreakPoint>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut BreakHandler_BreakPoint;
    }
    rt::operator_new(size) as *mut BreakHandler_BreakPoint
}

#[inline]
pub unsafe fn __libcpp_allocate_BreakpointValues(
    __n: __element_count,
    __align: usize,
) -> *mut CollectValuesBreakHandler_BreakpointValues {
    let size: usize = __n.wrapping_mul(size_of::<CollectValuesBreakHandler_BreakpointValues>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut CollectValuesBreakHandler_BreakpointValues;
    }
    rt::operator_new(size) as *mut CollectValuesBreakHandler_BreakpointValues
}

#[inline]
pub unsafe fn __libcpp_allocate_DebugSideTableEntry(__n: __element_count, __align: usize) -> *mut DebugSideTableEntry {
    let size: usize = __n.wrapping_mul(size_of::<DebugSideTableEntry>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut DebugSideTableEntry;
    }
    rt::operator_new(size) as *mut DebugSideTableEntry
}

#[inline]
pub unsafe fn __libcpp_allocate_AddressType(__n: __element_count, __align: usize) -> *mut AddressType {
    let size: usize = __n.wrapping_mul(size_of::<AddressType>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut AddressType;
    }
    rt::operator_new(size) as *mut AddressType
}

#[inline]
pub unsafe fn __libcpp_allocate_CompileType(__n: __element_count, __align: usize) -> *mut CompileType {
    let size: usize = __n.wrapping_mul(size_of::<CompileType>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut CompileType;
    }
    rt::operator_new(size) as *mut CompileType
}

#[inline]
pub unsafe fn __libcpp_allocate_FuzzBinopOp(__n: __element_count, __align: usize) -> *mut FuzzBinopOp {
    let size: usize = __n.wrapping_mul(size_of::<FuzzBinopOp>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut FuzzBinopOp;
    }
    rt::operator_new(size) as *mut FuzzBinopOp
}

#[inline]
pub unsafe fn __libcpp_allocate_FuzzExtMulPairwiseTree(
    __n: __element_count,
    __align: usize,
) -> *mut FuzzExtMulPairwiseTree {
    let size: usize = __n.wrapping_mul(size_of::<FuzzExtMulPairwiseTree>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut FuzzExtMulPairwiseTree;
    }
    rt::operator_new(size) as *mut FuzzExtMulPairwiseTree
}

#[inline]
pub unsafe fn __libcpp_allocate_GenericKind(__n: __element_count, __align: usize) -> *mut GenericKind {
    let size: usize = __n.wrapping_mul(size_of::<GenericKind>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut GenericKind;
    }
    rt::operator_new(size) as *mut GenericKind
}

#[inline]
pub unsafe fn __libcpp_allocate_Nullability(__n: __element_count, __align: usize) -> *mut Nullability {
    let size: usize = __n.wrapping_mul(size_of::<Nullability>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut Nullability;
    }
    rt::operator_new(size) as *mut Nullability
}

#[inline]
pub unsafe fn __libcpp_allocate_TrapHandlerStyle(__n: __element_count, __align: usize) -> *mut TrapHandlerStyle {
    let size: usize = __n.wrapping_mul(size_of::<TrapHandlerStyle>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut TrapHandlerStyle;
    }
    rt::operator_new(size) as *mut TrapHandlerStyle
}

#[inline]
pub unsafe fn __libcpp_allocate_WasmCodeRange(__n: __element_count, __align: usize) -> *mut WasmCodeRange {
    let size: usize = __n.wrapping_mul(size_of::<WasmCodeRange>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut WasmCodeRange;
    }
    rt::operator_new(size) as *mut WasmCodeRange
}

#[inline]
pub unsafe fn __libcpp_allocate_WasmOpcode(__n: __element_count, __align: usize) -> *mut WasmOpcode {
    let size: usize = __n.wrapping_mul(size_of::<WasmOpcode>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut WasmOpcode;
    }
    rt::operator_new(size) as *mut WasmOpcode
}

#[inline]
pub unsafe fn __libcpp_allocate_WasmValue(__n: __element_count, __align: usize) -> *mut WasmValue {
    let size: usize = __n.wrapping_mul(size_of::<WasmValue>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut WasmValue;
    }
    rt::operator_new(size) as *mut WasmValue
}

#[inline]
pub unsafe fn __libcpp_allocate_FieldType(__n: __element_count, __align: usize) -> *mut FieldType {
    let size: usize = __n.wrapping_mul(size_of::<FieldType>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut FieldType;
    }
    rt::operator_new(size) as *mut FieldType
}

#[inline]
pub unsafe fn __libcpp_allocate_Module(__n: __element_count, __align: usize) -> *mut Module {
    let size: usize = __n.wrapping_mul(size_of::<Module>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut Module;
    }
    rt::operator_new(size) as *mut Module
}

#[inline]
pub unsafe fn __libcpp_allocate_RecursionGroup(__n: __element_count, __align: usize) -> *mut RecursionGroup {
    let size: usize = __n.wrapping_mul(size_of::<RecursionGroup>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut RecursionGroup;
    }
    rt::operator_new(size) as *mut RecursionGroup
}

#[inline]
pub unsafe fn __libcpp_allocate_SubType(__n: __element_count, __align: usize) -> *mut SubType {
    let size: usize = __n.wrapping_mul(size_of::<SubType>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut SubType;
    }
    rt::operator_new(size) as *mut SubType
}

#[inline]
pub unsafe fn __libcpp_allocate_ValType(__n: __element_count, __align: usize) -> *mut ValType {
    let size: usize = __n.wrapping_mul(size_of::<ValType>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut ValType;
    }
    rt::operator_new(size) as *mut ValType
}

#[inline]
pub unsafe fn __libcpp_allocate_WasmModuleCompiled(__n: __element_count, __align: usize) -> *mut WasmModuleCompiled {
    let size: usize = __n.wrapping_mul(size_of::<WasmModuleCompiled>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut WasmModuleCompiled;
    }
    rt::operator_new(size) as *mut WasmModuleCompiled
}

#[inline]
pub unsafe fn __libcpp_allocate_WasmModuleDecoded(__n: __element_count, __align: usize) -> *mut WasmModuleDecoded {
    let size: usize = __n.wrapping_mul(size_of::<WasmModuleDecoded>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut WasmModuleDecoded;
    }
    rt::operator_new(size) as *mut WasmModuleDecoded
}

#[inline]
pub unsafe fn __libcpp_allocate_WasmModuleInstantiated(
    __n: __element_count,
    __align: usize,
) -> *mut WasmModuleInstantiated {
    let size: usize = __n.wrapping_mul(size_of::<WasmModuleInstantiated>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut WasmModuleInstantiated;
    }
    rt::operator_new(size) as *mut WasmModuleInstantiated
}

#[inline]
pub unsafe fn __Cr___libcpp_deallocate_Chunk_Chunk_ptr___element_count_usize_53_cfa22(
    __ptr: *mut ChunkSource_Chunk,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<ChunkSource_Chunk>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __Cr___libcpp_deallocate_AlignedSpace_AlignedSpace_ptr___element_count_usize_53_dcdc3(
    __ptr: *mut FlagOps_string_AlignedSpace,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<FlagOps_string_AlignedSpace>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __Cr___libcpp_deallocate_AlignedSpace_AlignedSpace_ptr___element_count_usize_53_2177f(
    __ptr: *mut FlagOps_bool_AlignedSpace,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<FlagOps_bool_AlignedSpace>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __Cr___libcpp_deallocate_AlignedSpace_AlignedSpace_ptr___element_count_usize_53_e9979(
    __ptr: *mut FlagOps_TimeBudgetType_AlignedSpace,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<FlagOps_TimeBudgetType_AlignedSpace>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __Cr___libcpp_deallocate_AlignedSpace_AlignedSpace_ptr___element_count_usize_53_402c0(
    __ptr: *mut FlagOps_Duration_AlignedSpace,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<FlagOps_Duration_AlignedSpace>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __Cr___libcpp_deallocate_AlignedSpace_AlignedSpace_ptr___element_count_usize_53_14899(
    __ptr: *mut FlagOps_optional_string_AlignedSpace,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<FlagOps_optional_string_AlignedSpace>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __Cr___libcpp_deallocate_AlignedSpace_AlignedSpace_ptr___element_count_usize_53_cdde0(
    __ptr: *mut FlagOps_optional_bool_AlignedSpace,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<FlagOps_optional_bool_AlignedSpace>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __Cr___libcpp_deallocate_AlignedSpace_AlignedSpace_ptr___element_count_usize_53_659de(
    __ptr: *mut FlagOps_usize_AlignedSpace,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<FlagOps_usize_AlignedSpace>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __Cr___libcpp_deallocate_AlignedSpace_AlignedSpace_ptr___element_count_usize_53_3902f(
    __ptr: *mut FlagOps_optional_usize_AlignedSpace,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<FlagOps_optional_usize_AlignedSpace>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_GenerationLimit(
    __ptr: *mut Heap_GenerationSizesFromHeapSize_Test_TestBody_GenerationLimit,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<Heap_GenerationSizesFromHeapSize_Test_TestBody_GenerationLimit>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __Cr___libcpp_deallocate_Value_Value_ptr___element_count_usize_53_0f3b2(
    __ptr: *mut Value,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<Value>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_LastEdgeAndCounter(
    __ptr: *mut RegexpDFA_FindPathWithinLengthDFS_LastEdgeAndCounter,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<RegexpDFA_FindPathWithinLengthDFS_LastEdgeAndCounter>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_OldLimit(
    __ptr: *mut HeapTest_ExpectedGenerationLimitsForPhysicalMemory_Test_TestBody_OldLimit,
    __n: __element_count,
    __align: usize,
) {
    let size: usize =
        __n.wrapping_mul(size_of::<HeapTest_ExpectedGenerationLimitsForPhysicalMemory_Test_TestBody_OldLimit>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __Cr___libcpp_deallocate_TestCase_TestCase_ptr___element_count_usize_53_d0928(
    __ptr: *mut EncodeDecodeString8Test_ErrorCases_Test_TestBody_TestCase,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<EncodeDecodeString8Test_ErrorCases_Test_TestBody_TestCase>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __Cr___libcpp_deallocate_TestCase_TestCase_ptr___element_count_usize_53_d6323(
    __ptr: *mut EncodeDecodeString16Test_ErrorCases_Test_TestBody_TestCase,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<EncodeDecodeString16Test_ErrorCases_Test_TestBody_TestCase>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __Cr___libcpp_deallocate_TestCase_TestCase_ptr___element_count_usize_53_09b4d(
    __ptr: *mut EncodeDecodeBinaryTest_ErrorCases_Test_TestBody_TestCase,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<EncodeDecodeBinaryTest_ErrorCases_Test_TestBody_TestCase>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __Cr___libcpp_deallocate_TestCase_TestCase_ptr___element_count_usize_53_7236b(
    __ptr: *mut EncodeDecodeInt32Test_DecodeErrorCases_Test_TestBody_TestCase,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<EncodeDecodeInt32Test_DecodeErrorCases_Test_TestBody_TestCase>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __Cr___libcpp_deallocate_Wrapped_Wrapped_ptr___element_count_usize_53_0a9e5(
    __ptr: *mut StrongRootAllocatorTest_StructNotRetained_Test_TestBody_Wrapped,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<StrongRootAllocatorTest_StructNotRetained_Test_TestBody_Wrapped>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __Cr___libcpp_deallocate_Wrapped_Wrapped_ptr___element_count_usize_53_0eb88(
    __ptr: *mut StrongRootAllocatorTest_VectorOfStructNotRetained_Test_TestBody_Wrapped,
    __n: __element_count,
    __align: usize,
) {
    let size: usize =
        __n.wrapping_mul(size_of::<StrongRootAllocatorTest_VectorOfStructNotRetained_Test_TestBody_Wrapped>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_YoungLimit(
    __ptr: *mut HeapTest_ExpectedGenerationLimitsForPhysicalMemory_Test_TestBody_YoungLimit,
    __n: __element_count,
    __align: usize,
) {
    let size: usize =
        __n.wrapping_mul(size_of::<HeapTest_ExpectedGenerationLimitsForPhysicalMemory_Test_TestBody_YoungLimit>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_AnyInvocable_fn(
    __ptr: *mut absl_AnyInvocable_fn_1c00c,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<absl_AnyInvocable_fn_1c00c>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_UnrecognizedFlag(__ptr: *mut UnrecognizedFlag, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<UnrecognizedFlag>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_AlignedType_1(__ptr: *mut AlignedType_1, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<AlignedType_1>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_AlignedType_2(__ptr: *mut AlignedType_2, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<AlignedType_2>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_const_string_ptr(__ptr: *mut *const string, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<*const string>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_b71a(
    __ptr: *mut *const MatcherDescriberInterface,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<*const MatcherDescriberInterface>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_const_TestInfo_ptr(
    __ptr: *mut *const TestInfo,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<*const TestInfo>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_e2ba(
    __ptr: *mut *const SnapshotSourceScopeData,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<*const SnapshotSourceScopeData>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_const_HeapGraphEdge_ptr(
    __ptr: *mut *const HeapGraphEdge,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<*const HeapGraphEdge>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_const_Operator_ptr(
    __ptr: *mut *const Operator,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<*const Operator>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_const_SubType_ptr(__ptr: *mut *const SubType, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<*const SubType>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_Block(__ptr: *mut Block, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<Block>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_Allocation(
    __ptr: *mut TestAllocationSampler_Allocation,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<TestAllocationSampler_Allocation>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_f527(
    __ptr: *mut BasicCrossThreadPersistent_GCed_69a7,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<BasicCrossThreadPersistent_GCed_69a7>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_d755(
    __ptr: *mut BasicCrossThreadPersistent_GCed_e4e9,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<BasicCrossThreadPersistent_GCed_e4e9>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_7528(__ptr: *mut BasicMember_GCed_50b4, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<BasicMember_GCed_50b4>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_a5f5(
    __ptr: *mut internal_BasicPersistent_GCed_StrongPersistentPolicy_cfae4,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<internal_BasicPersistent_GCed_StrongPersistentPolicy_cfae4>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_6ea0(
    __ptr: *mut internal_BasicPersistent_GCed_WeakPersistentPolicy_648e9,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<internal_BasicPersistent_GCed_WeakPersistentPolicy_648e9>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_fff6(
    __ptr: *mut BasicPersistent_GCed_131072_161b,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<BasicPersistent_GCed_131072_161b>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_72f1(
    __ptr: *mut BasicPersistent_GCed_240_StrongPersistentPolicy,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<BasicPersistent_GCed_240_StrongPersistentPolicy>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_32bc(
    __ptr: *mut BasicPersistent_GCed_8_StrongPersistentPolicy,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<BasicPersistent_GCed_8_StrongPersistentPolicy>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_494d(
    __ptr: *mut BasicPersistent_EphemeronKey_9f7d,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<BasicPersistent_EphemeronKey_9f7d>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_HeapObjectHeader_ptr(
    __ptr: *mut *mut HeapObjectHeader,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<*mut HeapObjectHeader>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_CopyableAny(__ptr: *mut CopyableAny, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<CopyableAny>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_DictionaryEntry_string(
    __ptr: *mut DictionaryEntry_string,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<DictionaryEntry_string>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_DictionaryEntry_vector_i32(
    __ptr: *mut DictionaryEntry_vector_i32,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<DictionaryEntry_vector_i32>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_DictionaryEntry_vector_u8(
    __ptr: *mut DictionaryEntry_vector_u8,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<DictionaryEntry_vector_u8>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_DictionaryEntry_vector_u16(
    __ptr: *mut DictionaryEntry_vector_u16,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<DictionaryEntry_vector_u16>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_ElementOfImplCorpusType(
    __ptr: *mut ElementOfImplCorpusType,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<ElementOfImplCorpusType>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_FilePathAndData(__ptr: *mut FilePathAndData, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<FilePathAndData>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_FuzzTest_ptr(__ptr: *mut *mut FuzzTest, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<*mut FuzzTest>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_FuzzTest(__ptr: *mut FuzzTest, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<FuzzTest>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_Input_ptr(
    __ptr: *mut *mut FuzzTestFuzzerImpl_Input,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<*mut FuzzTestFuzzerImpl_Input>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_Input(__ptr: *mut FuzzTestFuzzerImpl_Input, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<FuzzTestFuzzerImpl_Input>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_Edge(__ptr: *mut RegexpDFA_Edge, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<RegexpDFA_Edge>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_StateTransition(
    __ptr: *mut RegexpDFA_State_StateTransition,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<RegexpDFA_State_StateTransition>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_State(__ptr: *mut RegexpDFA_State, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<RegexpDFA_State>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_ASTNode_ptr(__ptr: *mut *mut ASTNode, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<*mut ASTNode>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_ASTNode(__ptr: *mut ASTNode, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<ASTNode>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_IRObject(__ptr: *mut IRObject, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<IRObject>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_State_ptr_ptr(__ptr: *mut *mut *mut DFA_State, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<*mut *mut DFA_State>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_State_ptr(__ptr: *mut *mut DFA_State, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<*mut DFA_State>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_Frame(__ptr: *mut Frame, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<Frame>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_InstCond(__ptr: *mut InstCond, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<InstCond>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_Job(__ptr: *mut Job, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<Job>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_AddState(__ptr: *mut NFA_AddState, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<NFA_AddState>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_Thread_ptr(__ptr: *mut *mut NFA_Thread, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<*mut NFA_Thread>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_Thread(__ptr: *mut NFA_Thread, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<NFA_Thread>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_Prefilter_ptr(__ptr: *mut *mut Prefilter, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<*mut Prefilter>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_Entry(__ptr: *mut PrefilterTree_Entry, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<PrefilterTree_Entry>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_Inst(__ptr: *mut Prog_Inst, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<Prog_Inst>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_RE2_ptr(__ptr: *mut *mut RE2, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<*mut RE2>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_Regexp_ptr(__ptr: *mut *mut Regexp, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<*mut Regexp>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_RuneRange(__ptr: *mut RuneRange, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<RuneRange>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __Cr___libcpp_deallocate_IndexValue_IndexValue_ptr___element_count_usize_53_f9cd2(
    __ptr: *mut SparseArray_i32_IndexValue,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<SparseArray_i32_IndexValue>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __Cr___libcpp_deallocate_IndexValue_IndexValue_ptr___element_count_usize_53_2bb9d(
    __ptr: *mut SparseArray_Thread_ptr_IndexValue,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<SparseArray_Thread_ptr_IndexValue>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_Splice(__ptr: *mut Splice, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<Splice>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_WalkState_bool_ptr(
    __ptr: *mut *mut WalkState_bool,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<*mut WalkState_bool>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_WalkState_bool(__ptr: *mut WalkState_bool, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<WalkState_bool>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_WalkState_i32_ptr(
    __ptr: *mut *mut WalkState_i32,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<*mut WalkState_i32>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_WalkState_i32(__ptr: *mut WalkState_i32, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<WalkState_i32>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_WalkState_Frag_ptr(
    __ptr: *mut *mut WalkState_Frag,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<*mut WalkState_Frag>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_WalkState_Frag(__ptr: *mut WalkState_Frag, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<WalkState_Frag>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_WalkState_Info_ptr_ptr(
    __ptr: *mut *mut WalkState_Info_ptr,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<*mut WalkState_Info_ptr>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_WalkState_Info_ptr(
    __ptr: *mut WalkState_Info_ptr,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<WalkState_Info_ptr>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_WalkState_Regexp_ptr_ptr(
    __ptr: *mut *mut WalkState_Regexp_ptr,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<*mut WalkState_Regexp_ptr>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_WalkState_Regexp_ptr(
    __ptr: *mut WalkState_Regexp_ptr,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<WalkState_Regexp_ptr>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_i8(__ptr: *mut i8, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<i8>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_efa9(
    __ptr: *mut __hash_node_const_i8_ptr_void_ptr,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_const_i8_ptr_void_ptr>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_d249(
    __ptr: *mut __hash_node_const_HeapEntry_ptr_void_ptr,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_const_HeapEntry_ptr_void_ptr>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_cde4(__ptr: *mut __hash_node_e83b, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_e83b>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_1b2f(__ptr: *mut __hash_node_55b8, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_55b8>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_d6b3(__ptr: *mut __hash_node_3016, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_3016>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_e7b9(__ptr: *mut __hash_node_85c7, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_85c7>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_97ef(
    __ptr: *mut __hash_node_InlineCacheState_void_ptr,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_InlineCacheState_void_ptr>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate___hash_node_OpIndex_void_ptr(
    __ptr: *mut __hash_node_OpIndex_void_ptr,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_OpIndex_void_ptr>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate___hash_node_NodeType_void_ptr(
    __ptr: *mut __hash_node_NodeType_void_ptr,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_NodeType_void_ptr>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_b341(
    __ptr: *mut __Cr___hash_node_MockJobHandle_ptr_void_ptr_c3294,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<__Cr___hash_node_MockJobHandle_ptr_void_ptr_c3294>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_55c2(
    __ptr: *mut __Cr___hash_node_MockJobHandle_ptr_void_ptr_7525d,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<__Cr___hash_node_MockJobHandle_ptr_void_ptr_7525d>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_394a(
    __ptr: *mut __hash_node_CanonicalTypeIndex_void_ptr,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_CanonicalTypeIndex_void_ptr>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_1933(__ptr: *mut *mut __hash_node_base_a077, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base_a077>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_9088(__ptr: *mut *mut __hash_node_base_f664, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base_f664>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_d846(__ptr: *mut *mut __hash_node_base_5ed9, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base_5ed9>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_4aad(__ptr: *mut *mut __hash_node_base_ff68, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base_ff68>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_34bc(__ptr: *mut *mut __hash_node_base_1b82, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base_1b82>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_16eb(__ptr: *mut *mut __hash_node_base_0efd, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base_0efd>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_1924(__ptr: *mut *mut __hash_node_base_6bce, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base_6bce>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_09ed(__ptr: *mut *mut __hash_node_base_5825, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base_5825>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_34f2(
    __ptr: *mut *mut __hash_node_base___hash_node_OpIndex_void_ptr_ptr,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base___hash_node_OpIndex_void_ptr_ptr>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_62e2(__ptr: *mut *mut __hash_node_base_4205, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base_4205>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_bfc0(__ptr: *mut *mut __hash_node_base_b491, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base_b491>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_ee19(__ptr: *mut *mut __hash_node_base_8d7a, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base_8d7a>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_4482(__ptr: *mut *mut __hash_node_base_f396, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base_f396>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate___list_node_CopyableAny_void_ptr(
    __ptr: *mut __list_node_CopyableAny_void_ptr,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<__list_node_CopyableAny_void_ptr>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_d527(
    __ptr: *mut __list_node_ElementOfImplCorpusType_void_ptr,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<__list_node_ElementOfImplCorpusType_void_ptr>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate___list_node_i32_void_ptr(
    __ptr: *mut __list_node_i32_void_ptr,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<__list_node_i32_void_ptr>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_8a40(__ptr: *mut __list_node_261e, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__list_node_261e>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate___list_node_tuple_i8_void_ptr(
    __ptr: *mut __list_node_tuple_i8_void_ptr,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<__list_node_tuple_i8_void_ptr>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_54fb(__ptr: *mut __list_node_6b16, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__list_node_6b16>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_0192(__ptr: *mut __list_node_ba5d, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__list_node_ba5d>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_540a(__ptr: *mut __list_node_4eab, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__list_node_4eab>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_8fd3(__ptr: *mut __list_node_df83, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__list_node_df83>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_7214(__ptr: *mut __list_node_3af6, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__list_node_3af6>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_6b69(__ptr: *mut __list_node_3656, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__list_node_3656>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_fe57(__ptr: *mut __list_node_ff9f, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__list_node_ff9f>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_5926(__ptr: *mut __list_node_6e62, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__list_node_6e62>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_c94c(__ptr: *mut __list_node_a585, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__list_node_a585>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_e681(__ptr: *mut __list_node_cdb3, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__list_node_cdb3>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate___list_node_usize_void_ptr(
    __ptr: *mut __list_node_usize_void_ptr,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<__list_node_usize_void_ptr>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_444f(
    __ptr: *mut __list_node_JumpTablePatcher_void_ptr,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<__list_node_JumpTablePatcher_void_ptr>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_ffe9(
    __ptr: *mut __list_node_JumpTableRunner_void_ptr,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<__list_node_JumpTableRunner_void_ptr>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_5f12(
    __ptr: *mut __list_node_ThreadWithNewIsolate_void_ptr,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<__list_node_ThreadWithNewIsolate_void_ptr>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_f87e(
    __ptr: *mut __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_c877b,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<__Cr___shared_ptr_emplace_Lambda_allocator_Lambda_c877b>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_53fb(
    __ptr: *mut __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_455e2,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<__Cr___shared_ptr_emplace_Lambda_allocator_Lambda_455e2>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_9118(
    __ptr: *mut __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_87178,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<__Cr___shared_ptr_emplace_Lambda_allocator_Lambda_87178>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_32b3(
    __ptr: *mut __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_106fe,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<__Cr___shared_ptr_emplace_Lambda_allocator_Lambda_106fe>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_f2ee(
    __ptr: *mut __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_475dc,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<__Cr___shared_ptr_emplace_Lambda_allocator_Lambda_475dc>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_acf1(
    __ptr: *mut __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_092f9,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<__Cr___shared_ptr_emplace_Lambda_allocator_Lambda_092f9>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_18ad(
    __ptr: *mut __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_d1715,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<__Cr___shared_ptr_emplace_Lambda_allocator_Lambda_d1715>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_a34c(
    __ptr: *mut __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_b77b0,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<__Cr___shared_ptr_emplace_Lambda_allocator_Lambda_b77b0>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_18cf(
    __ptr: *mut __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_b3e3c,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<__Cr___shared_ptr_emplace_Lambda_allocator_Lambda_b3e3c>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_59f3(
    __ptr: *mut __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_b9779,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<__Cr___shared_ptr_emplace_Lambda_allocator_Lambda_b9779>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_80a1(
    __ptr: *mut __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_77ca7,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<__Cr___shared_ptr_emplace_Lambda_allocator_Lambda_77ca7>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_30d1(
    __ptr: *mut __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_3f7df,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<__Cr___shared_ptr_emplace_Lambda_allocator_Lambda_3f7df>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_4549(
    __ptr: *mut __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_494bd,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<__Cr___shared_ptr_emplace_Lambda_allocator_Lambda_494bd>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_89c5(
    __ptr: *mut __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_d4004,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<__Cr___shared_ptr_emplace_Lambda_allocator_Lambda_d4004>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_ddc1(
    __ptr: *mut __shared_ptr_emplace_tuple_bool_bool_299d,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<__shared_ptr_emplace_tuple_bool_bool_299d>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_2f2b(__ptr: *mut __shared_ptr_emplace_1b76, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__shared_ptr_emplace_1b76>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_f94c(__ptr: *mut __shared_ptr_emplace_b5db, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__shared_ptr_emplace_b5db>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_4b5f(__ptr: *mut __shared_ptr_emplace_4d27, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__shared_ptr_emplace_4d27>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_b255(__ptr: *mut __shared_ptr_emplace_8bbb, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__shared_ptr_emplace_8bbb>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_f11a(__ptr: *mut __shared_ptr_emplace_f34a, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__shared_ptr_emplace_f34a>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_90c9(__ptr: *mut __shared_ptr_emplace_33cf, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__shared_ptr_emplace_33cf>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_0d46(__ptr: *mut __shared_ptr_emplace_9193, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__shared_ptr_emplace_9193>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_6ca6(
    __ptr: *mut __shared_ptr_emplace_OnceAction_fn_61c0,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<__shared_ptr_emplace_OnceAction_fn_61c0>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_0bcb(
    __ptr: *mut __shared_ptr_emplace_OnceAction_fn_3e31,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<__shared_ptr_emplace_OnceAction_fn_3e31>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_3534(
    __ptr: *mut __shared_ptr_emplace_OnceAction_fn_6654,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<__shared_ptr_emplace_OnceAction_fn_6654>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_d414(
    __ptr: *mut __shared_ptr_emplace_OnceAction_fn_e0c9,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<__shared_ptr_emplace_OnceAction_fn_e0c9>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_8fe7(__ptr: *mut __shared_ptr_emplace_88de, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__shared_ptr_emplace_88de>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_ae82(
    __ptr: *mut __shared_ptr_emplace_OnceAction_fn_1cdc,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<__shared_ptr_emplace_OnceAction_fn_1cdc>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_e4ec(
    __ptr: *mut __shared_ptr_emplace_OnceAction_fn_c866,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<__shared_ptr_emplace_OnceAction_fn_c866>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_6508(
    __ptr: *mut __shared_ptr_emplace_OnceAction_fn_d780,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<__shared_ptr_emplace_OnceAction_fn_d780>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_207d(__ptr: *mut __shared_ptr_emplace_5a6a, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__shared_ptr_emplace_5a6a>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_774b(
    __ptr: *mut __shared_ptr_emplace_OnceAction_fn_1e17,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<__shared_ptr_emplace_OnceAction_fn_1e17>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_8910(
    __ptr: *mut __shared_ptr_emplace_OnceImpl_usize_97bf,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<__shared_ptr_emplace_OnceImpl_usize_97bf>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_a21c(
    __ptr: *mut __shared_ptr_emplace_DeleteNative_c9db,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<__shared_ptr_emplace_DeleteNative_c9db>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_6bd2(__ptr: *mut __shared_ptr_emplace_e102, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__shared_ptr_emplace_e102>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_8fb2(
    __ptr: *mut __shared_ptr_emplace_MockTaskRunner_f6a6,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<__shared_ptr_emplace_MockTaskRunner_f6a6>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_25c9(
    __ptr: *mut __shared_ptr_emplace_DeleteCounter_22f4,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<__shared_ptr_emplace_DeleteCounter_22f4>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_7fbc(__ptr: *mut __shared_ptr_emplace_2e6a, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__shared_ptr_emplace_2e6a>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_9c92(
    __ptr: *mut __shared_ptr_emplace_MockTaskRunner_605d,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<__shared_ptr_emplace_MockTaskRunner_605d>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_57b6(
    __ptr: *mut __shared_ptr_emplace_CompileResolver_b6fb,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<__shared_ptr_emplace_CompileResolver_b6fb>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_1113(
    __ptr: *mut __shared_ptr_emplace_MockTaskRunner_68a3,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<__shared_ptr_emplace_MockTaskRunner_68a3>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_0fcb(
    __ptr: *mut __shared_ptr_emplace_MockTaskRunner_a44e,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<__shared_ptr_emplace_MockTaskRunner_a44e>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_0085(
    __ptr: *mut __shared_ptr_emplace_TestResolver_86cc,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<__shared_ptr_emplace_TestResolver_86cc>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_1bd7(
    __ptr: *mut __shared_ptr_emplace_TestResolver_e693,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<__shared_ptr_emplace_TestResolver_e693>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_cb5c(
    __ptr: *mut __shared_ptr_emplace_EmptyResolver_1b3a,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<__shared_ptr_emplace_EmptyResolver_1b3a>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_b35d___shared_ptr_emplace_MetricsRecorder_be78_ptr(
    __ptr: *mut __shared_ptr_emplace_MetricsRecorder_be78,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<__shared_ptr_emplace_MetricsRecorder_be78>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_cd21(
    __ptr: *mut __shared_ptr_emplace_TestResolver_8383,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<__shared_ptr_emplace_TestResolver_8383>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_167e(__ptr: *mut __shared_ptr_pointer_e410, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__shared_ptr_pointer_e410>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_06bf(
    __ptr: *mut __shared_ptr_pointer_const_RE_ptr_636d,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<__shared_ptr_pointer_const_RE_ptr_636d>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_54d6(__ptr: *mut __shared_ptr_pointer_1d1f, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__shared_ptr_pointer_1d1f>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_1193(
    __ptr: *mut __shared_ptr_pointer_i32_ptr_5ba0,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<__shared_ptr_pointer_i32_ptr_5ba0>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_093f(__ptr: *mut __shared_ptr_pointer_15a0, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__shared_ptr_pointer_15a0>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_d438(__ptr: *mut __shared_ptr_pointer_2e81, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__shared_ptr_pointer_2e81>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_0560(__ptr: *mut __shared_ptr_pointer_9dd7, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__shared_ptr_pointer_9dd7>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_9d3b(__ptr: *mut __shared_ptr_pointer_f210, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__shared_ptr_pointer_f210>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_152d(__ptr: *mut __shared_ptr_pointer_aade, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__shared_ptr_pointer_aade>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_1cec(__ptr: *mut __shared_ptr_pointer_f51d, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__shared_ptr_pointer_f51d>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_70fb(__ptr: *mut __shared_ptr_pointer_5f8f, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__shared_ptr_pointer_5f8f>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_c2e5(__ptr: *mut __shared_ptr_pointer_6c58, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__shared_ptr_pointer_6c58>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_ccf7(__ptr: *mut __shared_ptr_pointer_cb1e, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__shared_ptr_pointer_cb1e>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_9ae7(__ptr: *mut __shared_ptr_pointer_62c3, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__shared_ptr_pointer_62c3>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_442b(__ptr: *mut __shared_ptr_pointer_56bf, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__shared_ptr_pointer_56bf>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_e90d(__ptr: *mut __shared_ptr_pointer_bd4e, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__shared_ptr_pointer_bd4e>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_b35c(__ptr: *mut __shared_ptr_pointer_582a, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__shared_ptr_pointer_582a>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_b239(__ptr: *mut __shared_ptr_pointer_b5dd, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__shared_ptr_pointer_b5dd>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_e524(__ptr: *mut __shared_ptr_pointer_11f5, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__shared_ptr_pointer_11f5>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_c84e(__ptr: *mut __shared_ptr_pointer_75da, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__shared_ptr_pointer_75da>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_8cd4(__ptr: *mut __shared_ptr_pointer_b0ba, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__shared_ptr_pointer_b0ba>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_f316(__ptr: *mut __shared_ptr_pointer_fbee, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__shared_ptr_pointer_fbee>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_507b(__ptr: *mut __shared_ptr_pointer_1716, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__shared_ptr_pointer_1716>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_1b03(__ptr: *mut __shared_ptr_pointer_4200, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__shared_ptr_pointer_4200>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_28a0(__ptr: *mut __shared_ptr_pointer_ab88, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__shared_ptr_pointer_ab88>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_3944(__ptr: *mut __shared_ptr_pointer_46fa, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__shared_ptr_pointer_46fa>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_e963(__ptr: *mut __shared_ptr_pointer_f97a, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__shared_ptr_pointer_f97a>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_b1a4(__ptr: *mut __shared_ptr_pointer_85f1, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__shared_ptr_pointer_85f1>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_e1d1(__ptr: *mut __shared_ptr_pointer_0733, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__shared_ptr_pointer_0733>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_a387(__ptr: *mut __shared_ptr_pointer_1351, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__shared_ptr_pointer_1351>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_c665(__ptr: *mut __shared_ptr_pointer_39f7, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__shared_ptr_pointer_39f7>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_42b7(__ptr: *mut __shared_ptr_pointer_5d3c, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__shared_ptr_pointer_5d3c>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_a7ef(__ptr: *mut __shared_ptr_pointer_eb79, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__shared_ptr_pointer_eb79>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_cb57(__ptr: *mut __shared_ptr_pointer_a014, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__shared_ptr_pointer_a014>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_d2f8(__ptr: *mut __shared_ptr_pointer_83f6, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__shared_ptr_pointer_83f6>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_a0c5(__ptr: *mut __shared_ptr_pointer_b49a, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__shared_ptr_pointer_b49a>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_c2b5(__ptr: *mut __shared_ptr_pointer_6bd7, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__shared_ptr_pointer_6bd7>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_5fcf(__ptr: *mut __shared_ptr_pointer_0c07, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__shared_ptr_pointer_0c07>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_630c(__ptr: *mut __shared_ptr_pointer_311e, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__shared_ptr_pointer_311e>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_a5d7(__ptr: *mut __shared_ptr_pointer_5973, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__shared_ptr_pointer_5973>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_65a9(__ptr: *mut __shared_ptr_pointer_7e9c, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__shared_ptr_pointer_7e9c>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_78e4(__ptr: *mut __shared_ptr_pointer_d9f0, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__shared_ptr_pointer_d9f0>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_d13a(__ptr: *mut __shared_ptr_pointer_a96f, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__shared_ptr_pointer_a96f>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_881a(
    __ptr: *mut __shared_ptr_pointer_TestInfo_ptr_49c9,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<__shared_ptr_pointer_TestInfo_ptr_49c9>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_a865(
    __ptr: *mut __shared_ptr_pointer_TestInfo_ptr_92c2,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<__shared_ptr_pointer_TestInfo_ptr_92c2>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_d97f(
    __ptr: *mut __shared_ptr_pointer_TestInfo_ptr_90b2,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<__shared_ptr_pointer_TestInfo_ptr_90b2>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_213e(
    __ptr: *mut __shared_ptr_pointer_TestInfo_ptr_82e9,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<__shared_ptr_pointer_TestInfo_ptr_82e9>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_abd2(
    __ptr: *mut __shared_ptr_pointer_TestInfo_ptr_a2ec,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<__shared_ptr_pointer_TestInfo_ptr_a2ec>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_99c7(
    __ptr: *mut __shared_ptr_pointer_TestInfo_ptr_ac00,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<__shared_ptr_pointer_TestInfo_ptr_ac00>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_eb57(
    __ptr: *mut __shared_ptr_pointer_TestInfo_ptr_ba8d,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<__shared_ptr_pointer_TestInfo_ptr_ba8d>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_5cb3(
    __ptr: *mut __shared_ptr_pointer_TestInfo_ptr_cae9,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<__shared_ptr_pointer_TestInfo_ptr_cae9>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_e0a8(
    __ptr: *mut __shared_ptr_pointer_TestInfo_ptr_eab1,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<__shared_ptr_pointer_TestInfo_ptr_eab1>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_6a91(
    __ptr: *mut __shared_ptr_pointer_TestInfo_ptr_637c,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<__shared_ptr_pointer_TestInfo_ptr_637c>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_2f83(
    __ptr: *mut __shared_ptr_pointer_TestInfo_ptr_9bae,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<__shared_ptr_pointer_TestInfo_ptr_9bae>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_1f06(
    __ptr: *mut __shared_ptr_pointer_TestInfo_ptr_f89a,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<__shared_ptr_pointer_TestInfo_ptr_f89a>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_41e7(
    __ptr: *mut __shared_ptr_pointer_TestInfo_ptr_21db,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<__shared_ptr_pointer_TestInfo_ptr_21db>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_80fc(
    __ptr: *mut __shared_ptr_pointer_TestInfo_ptr_dccc,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<__shared_ptr_pointer_TestInfo_ptr_dccc>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_e427(
    __ptr: *mut __shared_ptr_pointer_TestInfo_ptr_f0fb,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<__shared_ptr_pointer_TestInfo_ptr_f0fb>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_bd08(
    __ptr: *mut __shared_ptr_pointer_TestInfo_ptr_a0ef,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<__shared_ptr_pointer_TestInfo_ptr_a0ef>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_8c47(
    __ptr: *mut __shared_ptr_pointer_TestInfo_ptr_6daa,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<__shared_ptr_pointer_TestInfo_ptr_6daa>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_b0db(
    __ptr: *mut __shared_ptr_pointer_TestInfo_ptr_bd47,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<__shared_ptr_pointer_TestInfo_ptr_bd47>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_dbc8(
    __ptr: *mut __shared_ptr_pointer_TestInfo_ptr_8405,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<__shared_ptr_pointer_TestInfo_ptr_8405>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_f459(
    __ptr: *mut __shared_ptr_pointer_TestInfo_ptr_4a59,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<__shared_ptr_pointer_TestInfo_ptr_4a59>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_e614(
    __ptr: *mut __shared_ptr_pointer_TestInfo_ptr_4cf0,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<__shared_ptr_pointer_TestInfo_ptr_4cf0>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_5bd6(
    __ptr: *mut __shared_ptr_pointer_TestInfo_ptr_1177,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<__shared_ptr_pointer_TestInfo_ptr_1177>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_ac78(
    __ptr: *mut __shared_ptr_pointer_TestInfo_ptr_b0f5,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<__shared_ptr_pointer_TestInfo_ptr_b0f5>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_07c0(
    __ptr: *mut __shared_ptr_pointer_TestInfo_ptr_db9a,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<__shared_ptr_pointer_TestInfo_ptr_db9a>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_a2f4(
    __ptr: *mut __shared_ptr_pointer_TestInfo_ptr_650d,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<__shared_ptr_pointer_TestInfo_ptr_650d>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_2ad7(
    __ptr: *mut __shared_ptr_pointer_TestInfo_ptr_d24f,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<__shared_ptr_pointer_TestInfo_ptr_d24f>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_b766(
    __ptr: *mut __shared_ptr_pointer_TestInfo_ptr_e1ca,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<__shared_ptr_pointer_TestInfo_ptr_e1ca>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_c5da(
    __ptr: *mut __shared_ptr_pointer_TestInfo_ptr_2235,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<__shared_ptr_pointer_TestInfo_ptr_2235>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_251d(
    __ptr: *mut __shared_ptr_pointer_TestInfo_ptr_6bc2,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<__shared_ptr_pointer_TestInfo_ptr_6bc2>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_e74e(
    __ptr: *mut __shared_ptr_pointer_TestInfo_ptr_fcda,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<__shared_ptr_pointer_TestInfo_ptr_fcda>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_eec2(
    __ptr: *mut __shared_ptr_pointer_TestInfo_ptr_7f04,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<__shared_ptr_pointer_TestInfo_ptr_7f04>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_6f49(
    __ptr: *mut __shared_ptr_pointer_TestInfo_ptr_3cc0,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<__shared_ptr_pointer_TestInfo_ptr_3cc0>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_1fd9(
    __ptr: *mut __shared_ptr_pointer_TestInfo_ptr_c025,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<__shared_ptr_pointer_TestInfo_ptr_c025>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_f537(
    __ptr: *mut __shared_ptr_pointer_State_ptr_8c82,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<__shared_ptr_pointer_State_ptr_8c82>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_aa2d(
    __ptr: *mut __shared_ptr_pointer_State_ptr_c821,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<__shared_ptr_pointer_State_ptr_c821>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_cccf(
    __ptr: *mut __shared_ptr_pointer_State_ptr_272e,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<__shared_ptr_pointer_State_ptr_272e>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_4663(__ptr: *mut __shared_ptr_pointer_f2a8, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__shared_ptr_pointer_f2a8>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_9069(__ptr: *mut __shared_ptr_pointer_5eb3, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__shared_ptr_pointer_5eb3>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_b495(__ptr: *mut __shared_ptr_pointer_ddd8, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__shared_ptr_pointer_ddd8>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_508b(__ptr: *mut __shared_ptr_pointer_848e, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__shared_ptr_pointer_848e>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_ddac(__ptr: *mut __shared_ptr_pointer_b9f4, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__shared_ptr_pointer_b9f4>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_a579(__ptr: *mut __shared_ptr_pointer_621a, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__shared_ptr_pointer_621a>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_ecc6(__ptr: *mut __shared_ptr_pointer_11b2, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__shared_ptr_pointer_11b2>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_d6c5(__ptr: *mut __shared_ptr_pointer_1927, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__shared_ptr_pointer_1927>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_69a5(__ptr: *mut __shared_ptr_pointer_209e, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__shared_ptr_pointer_209e>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_9c40(__ptr: *mut __shared_ptr_pointer_5204, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__shared_ptr_pointer_5204>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_fdf4(__ptr: *mut __shared_ptr_pointer_71f7, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__shared_ptr_pointer_71f7>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_22f3(__ptr: *mut __shared_ptr_pointer_e97a, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__shared_ptr_pointer_e97a>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_decc(__ptr: *mut __shared_ptr_pointer_ef66, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__shared_ptr_pointer_ef66>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_d71b(__ptr: *mut __shared_ptr_pointer_e423, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__shared_ptr_pointer_e423>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_2fef(__ptr: *mut __shared_ptr_pointer_52b6, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__shared_ptr_pointer_52b6>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_2109(
    __ptr: *mut __shared_ptr_pointer_Maybe_u32_ptr_bf42,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<__shared_ptr_pointer_Maybe_u32_ptr_bf42>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_762d(
    __ptr: *mut __shared_ptr_pointer_Reduction_ptr_d69c,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<__shared_ptr_pointer_Reduction_ptr_d69c>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_adf8(
    __ptr: *mut __shared_ptr_pointer_WasmModule_ptr_0e93,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<__shared_ptr_pointer_WasmModule_ptr_0e93>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_9c01(__ptr: *mut __shared_ptr_pointer_83c7, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__shared_ptr_pointer_83c7>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_d14b(__ptr: *mut __tree_node_e37d, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node_e37d>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_478b(__ptr: *mut __tree_node_2327, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node_2327>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_bc57(
    __ptr: *mut __tree_node_const_NotAssignable_ptr_void_ptr,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node_const_NotAssignable_ptr_void_ptr>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_c49a(
    __ptr: *mut __tree_node_BasePage_ptr_void_ptr,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node_BasePage_ptr_void_ptr>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate___tree_node_f64_void_ptr(
    __ptr: *mut __tree_node_f64_void_ptr,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node_f64_void_ptr>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate___tree_node_f32_void_ptr(
    __ptr: *mut __tree_node_f32_void_ptr,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node_f32_void_ptr>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate___tree_node_i64_void_ptr(
    __ptr: *mut __tree_node_i64_void_ptr,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node_i64_void_ptr>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate___tree_node_isize_void_ptr(
    __ptr: *mut __tree_node_isize_void_ptr,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node_isize_void_ptr>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate___tree_node_RuneRange_void_ptr(
    __ptr: *mut __tree_node_RuneRange_void_ptr,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node_RuneRange_void_ptr>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate___tree_node_i16_void_ptr(
    __ptr: *mut __tree_node_i16_void_ptr,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node_i16_void_ptr>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate___tree_node_i8_void_ptr(
    __ptr: *mut __tree_node_i8_void_ptr,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node_i8_void_ptr>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_35d6(__ptr: *mut __tree_node_fee5, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node_fee5>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_8ccb(
    __ptr: *mut __tree_node___value_type_i32_string_void_ptr,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node___value_type_i32_string_void_ptr>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_afa4(__ptr: *mut __tree_node_d46e, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node_d46e>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_4206(__ptr: *mut __tree_node_24d6, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node_24d6>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_05fb(__ptr: *mut __tree_node_caf4, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node_caf4>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_eb42(__ptr: *mut __tree_node_54d3, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node_54d3>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_8aa0(__ptr: *mut __tree_node_40e4, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node_40e4>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_64b8(__ptr: *mut __tree_node_f348, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node_f348>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_1f53(__ptr: *mut __tree_node_e372, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node_e372>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_4b27(__ptr: *mut __tree_node_7ddf, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node_7ddf>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_6ae9(__ptr: *mut __tree_node_8d84, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node_8d84>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_b9ca(__ptr: *mut __tree_node_977d, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node_977d>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_5745(__ptr: *mut __tree_node_ce73, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node_ce73>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_cf29(
    __ptr: *mut __tree_node___value_type_usize_bool_void_ptr,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node___value_type_usize_bool_void_ptr>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_ae79(__ptr: *mut __tree_node_1750, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node_1750>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_bc17(__ptr: *mut __tree_node_b088, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node_b088>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_52dc(__ptr: *mut __tree_node_dc66, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node_dc66>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_a0b8(__ptr: *mut __tree_node_1bd3, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node_1bd3>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_a9c3(__ptr: *mut __tree_node_0594, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node_0594>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_ca54(__ptr: *mut __tree_node_5996, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node_5996>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_e722(__ptr: *mut __tree_node_4573, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node_4573>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_3ce9(
    __ptr: *mut __tree_node___value_type_Key_Key_void_ptr,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node___value_type_Key_Key_void_ptr>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_7792(__ptr: *mut __tree_node_3c58, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node_3c58>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate___tree_node_u8_void_ptr(
    __ptr: *mut __tree_node_u8_void_ptr,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node_u8_void_ptr>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate___tree_node_u64_void_ptr(
    __ptr: *mut __tree_node_u64_void_ptr,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node_u64_void_ptr>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate___tree_node_u16_void_ptr(
    __ptr: *mut __tree_node_u16_void_ptr,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node_u16_void_ptr>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_d15a(
    __ptr: *mut __tree_node_NormalPage_ptr_void_ptr,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node_NormalPage_ptr_void_ptr>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_c97a(
    __ptr: *mut __tree_node_PositionTableEntry_void_ptr,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node_PositionTableEntry_void_ptr>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate___tree_node_Tagged_Smi_void_ptr(
    __ptr: *mut __tree_node_Tagged_Smi_void_ptr,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node_Tagged_Smi_void_ptr>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_69ed(
    __ptr: *mut __tree_node_InstructionOperand_void_ptr,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node_InstructionOperand_void_ptr>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate___tree_node_OpIndex_void_ptr(
    __ptr: *mut __tree_node_OpIndex_void_ptr,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node_OpIndex_void_ptr>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate___tree_node_Node_ptr_void_ptr(
    __ptr: *mut __tree_node_Node_ptr_void_ptr,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node_Node_ptr_void_ptr>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_array_f64_8(__ptr: *mut array_f64_8, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<array_f64_8>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_array_f32_16(__ptr: *mut array_f32_16, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<array_f32_16>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_array_f32_8(__ptr: *mut array_f32_8, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<array_f32_8>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_array_i32_4(__ptr: *mut array_i32_4, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<array_i32_4>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_array_i16_16(__ptr: *mut array_i16_16, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<array_i16_16>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_array_i8_32(__ptr: *mut array_i8_32, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<array_i8_32>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_array_u8_16(__ptr: *mut array_u8_16, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<array_u8_16>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_array_u8_32(__ptr: *mut array_u8_32, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<array_u8_32>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_array_usize_12(__ptr: *mut array_usize_12, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<array_usize_12>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_array_usize_4(__ptr: *mut array_usize_4, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<array_usize_4>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_array_usize_8(__ptr: *mut array_usize_8, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<array_usize_8>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_array_u16_16(__ptr: *mut array_u16_16, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<array_u16_16>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_array_Simd128_2(__ptr: *mut array_Simd128_2, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<array_Simd128_2>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_array_Simd128_3(__ptr: *mut array_Simd128_3, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<array_Simd128_3>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_array_Simd128_4(__ptr: *mut array_Simd128_4, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<array_Simd128_4>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_list_CopyableAny(__ptr: *mut list_CopyableAny, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<list_CopyableAny>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_list_ElementOfImplCorpusType(
    __ptr: *mut list_ElementOfImplCorpusType,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<list_ElementOfImplCorpusType>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_list_i32(__ptr: *mut list_i32, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<list_i32>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_list_tuple_i8(__ptr: *mut list_tuple_i8, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<list_tuple_i8>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_22af(__ptr: *mut list_db77, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<list_db77>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_6150(
    __ptr: *mut list_tuple_ElementOfImplCorpusType_u8,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<list_tuple_ElementOfImplCorpusType_u8>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_f20b(__ptr: *mut list_6dd3, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<list_6dd3>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_list_tuple_string_CopyableAny(
    __ptr: *mut list_tuple_string_CopyableAny,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<list_tuple_string_CopyableAny>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_f205(__ptr: *mut list_ff33, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<list_ff33>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_d207(__ptr: *mut list_98dd, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<list_98dd>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_eb71(__ptr: *mut list_c7b7, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<list_c7b7>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_c1c8(__ptr: *mut list_c801, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<list_c801>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_af6f(
    __ptr: *mut list_tuple_u8_ElementOfImplCorpusType,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<list_tuple_u8_ElementOfImplCorpusType>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_b35d(__ptr: *mut list_24c3, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<list_24c3>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_map_i32_i32(__ptr: *mut map_i32_i32, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<map_i32_i32>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_map_string_Value(__ptr: *mut map_string_Value, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<map_string_Value>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_optional_ASTNode(__ptr: *mut optional_ASTNode, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<optional_ASTNode>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_optional_i32(__ptr: *mut optional_i32, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<optional_i32>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_pair_const_i8_ptr_const_i8_ptr(
    __ptr: *mut pair_const_i8_ptr_const_i8_ptr,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<pair_const_i8_ptr_const_i8_ptr>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_pair_const_UseCounterFeature_i32(
    __ptr: *mut pair_const_UseCounterFeature_i32,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<pair_const_UseCounterFeature_i32>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_pair_HeapObjectHeader_ptr_bool(
    __ptr: *mut pair_HeapObjectHeader_ptr_bool,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<pair_HeapObjectHeader_ptr_bool>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_pair_f64_usize(__ptr: *mut pair_f64_usize, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<pair_f64_usize>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_bc45(__ptr: *mut pair_span_const_u8_9d38, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<pair_span_const_u8_9d38>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_pair_string_Value(
    __ptr: *mut pair_string_Value,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<pair_string_Value>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_pair_string_Regexp_ptr(
    __ptr: *mut pair_string_Regexp_ptr,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<pair_string_Regexp_ptr>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_pair_string_usize(
    __ptr: *mut pair_string_usize,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<pair_string_usize>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_pair_string_ByteSize(
    __ptr: *mut pair_string_ByteSize,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<pair_string_ByteSize>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_pair_vector_i32_vector_i32(
    __ptr: *mut pair_vector_i32_vector_i32,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<pair_vector_i32_vector_i32>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_99fd(__ptr: *mut pair_3bd7, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<pair_3bd7>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_pair_u32_string(__ptr: *mut pair_u32_string, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<pair_u32_string>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_pair_usize_i32(__ptr: *mut pair_usize_i32, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<pair_usize_i32>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_b2b0(
    __ptr: *mut pair_LocationOperand_LocationOperand,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<pair_LocationOperand_LocationOperand>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_pair_fn_const_void_ptr(
    __ptr: *mut pair_fn_const_void_ptr,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<pair_fn_const_void_ptr>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_set_i32(__ptr: *mut set_i32, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<set_i32>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __Cr___libcpp_deallocate_shared_ptr_TestInfo_shared_ptr_TestInfo_ptr___element_count_usize_5_fb0e5(
    __ptr: *mut __Cr_shared_ptr_TestInfo_32115,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<__Cr_shared_ptr_TestInfo_32115>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __Cr___libcpp_deallocate_shared_ptr_TestInfo_shared_ptr_TestInfo_ptr___element_count_usize_5_c4a18(
    __ptr: *mut __Cr_shared_ptr_TestInfo_48e9b,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<__Cr_shared_ptr_TestInfo_48e9b>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __Cr___libcpp_deallocate_shared_ptr_TestInfo_shared_ptr_TestInfo_ptr___element_count_usize_5_a1030(
    __ptr: *mut __Cr_shared_ptr_TestInfo_a4087,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<__Cr_shared_ptr_TestInfo_a4087>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __Cr___libcpp_deallocate_shared_ptr_TestInfo_shared_ptr_TestInfo_ptr___element_count_usize_5_b9c0f(
    __ptr: *mut __Cr_shared_ptr_TestInfo_ace03,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<__Cr_shared_ptr_TestInfo_ace03>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __Cr___libcpp_deallocate_shared_ptr_TestInfo_shared_ptr_TestInfo_ptr___element_count_usize_5_ad084(
    __ptr: *mut __Cr_shared_ptr_TestInfo_e1c50,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<__Cr_shared_ptr_TestInfo_e1c50>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __Cr___libcpp_deallocate_shared_ptr_TestInfo_shared_ptr_TestInfo_ptr___element_count_usize_5_c6721(
    __ptr: *mut __Cr_shared_ptr_TestInfo_e090a,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<__Cr_shared_ptr_TestInfo_e090a>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __Cr___libcpp_deallocate_shared_ptr_TestInfo_shared_ptr_TestInfo_ptr___element_count_usize_5_ee371(
    __ptr: *mut __Cr_shared_ptr_TestInfo_70141,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<__Cr_shared_ptr_TestInfo_70141>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __Cr___libcpp_deallocate_shared_ptr_TestInfo_shared_ptr_TestInfo_ptr___element_count_usize_5_8a2c3(
    __ptr: *mut __Cr_shared_ptr_TestInfo_d1edd,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<__Cr_shared_ptr_TestInfo_d1edd>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __Cr___libcpp_deallocate_shared_ptr_TestInfo_shared_ptr_TestInfo_ptr___element_count_usize_5_94770(
    __ptr: *mut __Cr_shared_ptr_TestInfo_dd7a5,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<__Cr_shared_ptr_TestInfo_dd7a5>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __Cr___libcpp_deallocate_shared_ptr_TestInfo_shared_ptr_TestInfo_ptr___element_count_usize_5_29ae2(
    __ptr: *mut __Cr_shared_ptr_TestInfo_292c7,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<__Cr_shared_ptr_TestInfo_292c7>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __Cr___libcpp_deallocate_shared_ptr_TestInfo_shared_ptr_TestInfo_ptr___element_count_usize_5_966a0(
    __ptr: *mut __Cr_shared_ptr_TestInfo_b1149,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<__Cr_shared_ptr_TestInfo_b1149>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __Cr___libcpp_deallocate_shared_ptr_TestInfo_shared_ptr_TestInfo_ptr___element_count_usize_5_ecffc(
    __ptr: *mut __Cr_shared_ptr_TestInfo_58c94,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<__Cr_shared_ptr_TestInfo_58c94>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __Cr___libcpp_deallocate_shared_ptr_TestInfo_shared_ptr_TestInfo_ptr___element_count_usize_5_e9d1b(
    __ptr: *mut __Cr_shared_ptr_TestInfo_47978,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<__Cr_shared_ptr_TestInfo_47978>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __Cr___libcpp_deallocate_shared_ptr_TestInfo_shared_ptr_TestInfo_ptr___element_count_usize_5_329b8(
    __ptr: *mut __Cr_shared_ptr_TestInfo_a4fb9,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<__Cr_shared_ptr_TestInfo_a4fb9>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __Cr___libcpp_deallocate_shared_ptr_TestInfo_shared_ptr_TestInfo_ptr___element_count_usize_5_1afc0(
    __ptr: *mut __Cr_shared_ptr_TestInfo_8fbc1,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<__Cr_shared_ptr_TestInfo_8fbc1>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __Cr___libcpp_deallocate_shared_ptr_TestInfo_shared_ptr_TestInfo_ptr___element_count_usize_5_80c79(
    __ptr: *mut __Cr_shared_ptr_TestInfo_acf37,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<__Cr_shared_ptr_TestInfo_acf37>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __Cr___libcpp_deallocate_shared_ptr_TestInfo_shared_ptr_TestInfo_ptr___element_count_usize_5_78c95(
    __ptr: *mut __Cr_shared_ptr_TestInfo_e733f,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<__Cr_shared_ptr_TestInfo_e733f>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __Cr___libcpp_deallocate_shared_ptr_TestInfo_shared_ptr_TestInfo_ptr___element_count_usize_5_d65ad(
    __ptr: *mut __Cr_shared_ptr_TestInfo_906d9,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<__Cr_shared_ptr_TestInfo_906d9>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __Cr___libcpp_deallocate_shared_ptr_TestInfo_shared_ptr_TestInfo_ptr___element_count_usize_5_22373(
    __ptr: *mut __Cr_shared_ptr_TestInfo_36875,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<__Cr_shared_ptr_TestInfo_36875>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __Cr___libcpp_deallocate_shared_ptr_TestInfo_shared_ptr_TestInfo_ptr___element_count_usize_5_9dee7(
    __ptr: *mut __Cr_shared_ptr_TestInfo_ac99e,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<__Cr_shared_ptr_TestInfo_ac99e>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __Cr___libcpp_deallocate_shared_ptr_TestInfo_shared_ptr_TestInfo_ptr___element_count_usize_5_c83b7(
    __ptr: *mut __Cr_shared_ptr_TestInfo_d00de,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<__Cr_shared_ptr_TestInfo_d00de>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __Cr___libcpp_deallocate_shared_ptr_TestInfo_shared_ptr_TestInfo_ptr___element_count_usize_5_3a230(
    __ptr: *mut __Cr_shared_ptr_TestInfo_03b8b,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<__Cr_shared_ptr_TestInfo_03b8b>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __Cr___libcpp_deallocate_shared_ptr_TestInfo_shared_ptr_TestInfo_ptr___element_count_usize_5_c8d32(
    __ptr: *mut __Cr_shared_ptr_TestInfo_f29e3,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<__Cr_shared_ptr_TestInfo_f29e3>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __Cr___libcpp_deallocate_shared_ptr_TestInfo_shared_ptr_TestInfo_ptr___element_count_usize_5_18b21(
    __ptr: *mut __Cr_shared_ptr_TestInfo_01db1,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<__Cr_shared_ptr_TestInfo_01db1>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __Cr___libcpp_deallocate_shared_ptr_TestInfo_shared_ptr_TestInfo_ptr___element_count_usize_5_7c856(
    __ptr: *mut __Cr_shared_ptr_TestInfo_26190,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<__Cr_shared_ptr_TestInfo_26190>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __Cr___libcpp_deallocate_shared_ptr_TestInfo_shared_ptr_TestInfo_ptr___element_count_usize_5_e18cd(
    __ptr: *mut __Cr_shared_ptr_TestInfo_99cfa,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<__Cr_shared_ptr_TestInfo_99cfa>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __Cr___libcpp_deallocate_shared_ptr_TestInfo_shared_ptr_TestInfo_ptr___element_count_usize_5_2ab15(
    __ptr: *mut __Cr_shared_ptr_TestInfo_9a36f,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<__Cr_shared_ptr_TestInfo_9a36f>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __Cr___libcpp_deallocate_shared_ptr_TestInfo_shared_ptr_TestInfo_ptr___element_count_usize_5_ab491(
    __ptr: *mut __Cr_shared_ptr_TestInfo_89a4d,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<__Cr_shared_ptr_TestInfo_89a4d>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __Cr___libcpp_deallocate_shared_ptr_TestInfo_shared_ptr_TestInfo_ptr___element_count_usize_5_f9cf2(
    __ptr: *mut __Cr_shared_ptr_TestInfo_22a01,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<__Cr_shared_ptr_TestInfo_22a01>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __Cr___libcpp_deallocate_shared_ptr_TestInfo_shared_ptr_TestInfo_ptr___element_count_usize_5_86ba9(
    __ptr: *mut __Cr_shared_ptr_TestInfo_b693c,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<__Cr_shared_ptr_TestInfo_b693c>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __Cr___libcpp_deallocate_shared_ptr_TestInfo_shared_ptr_TestInfo_ptr___element_count_usize_5_b0265(
    __ptr: *mut __Cr_shared_ptr_TestInfo_42626,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<__Cr_shared_ptr_TestInfo_42626>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __Cr___libcpp_deallocate_shared_ptr_TestInfo_shared_ptr_TestInfo_ptr___element_count_usize_5_3c2fc(
    __ptr: *mut __Cr_shared_ptr_TestInfo_4a05c,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<__Cr_shared_ptr_TestInfo_4a05c>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __Cr___libcpp_deallocate_shared_ptr_TestInfo_shared_ptr_TestInfo_ptr___element_count_usize_5_46e46(
    __ptr: *mut __Cr_shared_ptr_TestInfo_012c5,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<__Cr_shared_ptr_TestInfo_012c5>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_tuple_bool(__ptr: *mut tuple_bool, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<tuple_bool>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_tuple_i8(__ptr: *mut tuple_i8, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<tuple_i8>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_tuple_const_i8_ptr_i32(
    __ptr: *mut tuple_const_i8_ptr_i32,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<tuple_const_i8_ptr_i32>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_tuple_f64(__ptr: *mut tuple_f64, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<tuple_f64>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_db30(__ptr: *mut tuple_CopyableAny_7dda, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<tuple_CopyableAny_7dda>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_cfd1(__ptr: *mut tuple_CopyableAny_aefe, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<tuple_CopyableAny_aefe>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_tuple_CopyableAny_CopyableAny(
    __ptr: *mut tuple_CopyableAny_CopyableAny,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<tuple_CopyableAny_CopyableAny>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_tuple_CopyableAny(
    __ptr: *mut tuple_CopyableAny,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<tuple_CopyableAny>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_2396(__ptr: *mut tuple_b38f, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<tuple_b38f>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_d55e(__ptr: *mut tuple_1705, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<tuple_1705>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_eae4(__ptr: *mut tuple_c20e, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<tuple_c20e>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_8124(__ptr: *mut tuple_5abf, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<tuple_5abf>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_ab56(__ptr: *mut tuple_8723, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<tuple_8723>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_9fb5(__ptr: *mut tuple_59c5, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<tuple_59c5>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_8496(__ptr: *mut tuple_cefd, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<tuple_cefd>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_a7e0(__ptr: *mut tuple_225c, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<tuple_225c>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_02e8(__ptr: *mut tuple_292b, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<tuple_292b>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_tuple_ElementOfImplCorpusType_u8(
    __ptr: *mut tuple_ElementOfImplCorpusType_u8,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<tuple_ElementOfImplCorpusType_u8>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_tuple_ElementOfImplCorpusType(
    __ptr: *mut tuple_ElementOfImplCorpusType,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<tuple_ElementOfImplCorpusType>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_5a97(
    __ptr: *mut tuple_ASTNode_CopyableAny_CopyableAny,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<tuple_ASTNode_CopyableAny_CopyableAny>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_tuple_i32_i32_tuple_i32(
    __ptr: *mut tuple_i32_i32_tuple_i32,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<tuple_i32_i32_tuple_i32>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_tuple_i32_i32_vector_u8_bool(
    __ptr: *mut tuple_i32_i32_vector_u8_bool,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<tuple_i32_i32_vector_u8_bool>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_tuple_i32_i32_vector_u8(
    __ptr: *mut tuple_i32_i32_vector_u8,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<tuple_i32_i32_vector_u8>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_tuple_i32(__ptr: *mut tuple_i32, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<tuple_i32>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_tuple_array_i32_4(
    __ptr: *mut tuple_array_i32_4,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<tuple_array_i32_4>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_af2d(__ptr: *mut tuple_array_Simd128_4_a123, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<tuple_array_Simd128_4_a123>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_tuple_list_CopyableAny(
    __ptr: *mut tuple_list_CopyableAny,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<tuple_list_CopyableAny>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_tuple_list_i32_list_i32(
    __ptr: *mut tuple_list_i32_list_i32,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<tuple_list_i32_list_i32>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_2e27(__ptr: *mut tuple_fff1, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<tuple_fff1>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_7ca2(
    __ptr: *mut tuple_list_tuple_string_CopyableAny,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<tuple_list_tuple_string_CopyableAny>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_4e19(__ptr: *mut tuple_4b37, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<tuple_4b37>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_f9f0(__ptr: *mut tuple_7018, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<tuple_7018>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_42fd(__ptr: *mut tuple_a178, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<tuple_a178>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_92ec(__ptr: *mut tuple_5bd2, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<tuple_5bd2>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_1190(__ptr: *mut tuple_44cc, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<tuple_44cc>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_tuple_set_i32_set_i32(
    __ptr: *mut tuple_set_i32_set_i32,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<tuple_set_i32_set_i32>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_tuple_string_CopyableAny(
    __ptr: *mut tuple_string_CopyableAny,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<tuple_string_CopyableAny>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_tuple_string_string(
    __ptr: *mut tuple_string_string,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<tuple_string_string>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_tuple_string_Flags_vector_u8(
    __ptr: *mut tuple_string_Flags_vector_u8,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<tuple_string_Flags_vector_u8>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_tuple_string_Flags_vector_u16(
    __ptr: *mut tuple_string_Flags_vector_u16,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<tuple_string_Flags_vector_u16>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_tuple_string(__ptr: *mut tuple_string, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<tuple_string>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_aea1(__ptr: *mut tuple_8356, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<tuple_8356>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_tuple_tuple_CopyableAny(
    __ptr: *mut tuple_tuple_CopyableAny,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<tuple_tuple_CopyableAny>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_04f6(
    __ptr: *mut tuple_tuple_ElementOfImplCorpusType,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<tuple_tuple_ElementOfImplCorpusType>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_ef51(__ptr: *mut tuple_59d1, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<tuple_59d1>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_3eeb(__ptr: *mut tuple_07ea, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<tuple_07ea>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_d148(__ptr: *mut tuple_e895, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<tuple_e895>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_dda2(__ptr: *mut tuple_7caf, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<tuple_7caf>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_9b17(__ptr: *mut tuple_8365, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<tuple_8365>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_7db2(__ptr: *mut tuple_d73d, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<tuple_d73d>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_9799(__ptr: *mut tuple_f893, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<tuple_f893>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_tuple_variant_Flag_Flag(
    __ptr: *mut tuple_variant_Flag_Flag,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<tuple_variant_Flag_Flag>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_tuple_vector_i32_i32(
    __ptr: *mut tuple_vector_i32_i32,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<tuple_vector_i32_i32>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_tuple_vector_Module(
    __ptr: *mut tuple_vector_Module,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<tuple_vector_Module>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_tuple_u8_ElementOfImplCorpusType(
    __ptr: *mut tuple_u8_ElementOfImplCorpusType,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<tuple_u8_ElementOfImplCorpusType>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_tuple_u32(__ptr: *mut tuple_u32, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<tuple_u32>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_tuple_ModuleGraphSpec(
    __ptr: *mut tuple_ModuleGraphSpec,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<tuple_ModuleGraphSpec>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_fb27(__ptr: *mut tuple_WasmOpcode_7741, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<tuple_WasmOpcode_7741>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_tuple_WasmOpcode_Float32_Float32(
    __ptr: *mut tuple_WasmOpcode_Float32_Float32,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<tuple_WasmOpcode_Float32_Float32>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_tuple_WasmOpcode_Float32(
    __ptr: *mut tuple_WasmOpcode_Float32,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<tuple_WasmOpcode_Float32>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_9859(__ptr: *mut tuple_WasmOpcode_ca5a, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<tuple_WasmOpcode_ca5a>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_3402(__ptr: *mut tuple_WasmOpcode_913c, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<tuple_WasmOpcode_913c>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_b3c6(__ptr: *mut tuple_WasmOpcode_25df, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<tuple_WasmOpcode_25df>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_unique_ptr_MutexTestThread(
    __ptr: *mut unique_ptr_MutexTestThread,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<unique_ptr_MutexTestThread>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_unique_ptr_i32(__ptr: *mut unique_ptr_i32, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<unique_ptr_i32>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_unique_ptr_u8_array(
    __ptr: *mut unique_ptr_u8_array,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<unique_ptr_u8_array>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_unique_ptr_u32(__ptr: *mut unique_ptr_u32, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<unique_ptr_u32>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_unique_ptr_DeserializeThread(
    __ptr: *mut unique_ptr_DeserializeThread,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<unique_ptr_DeserializeThread>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_unique_ptr_MergeThread(
    __ptr: *mut unique_ptr_MergeThread,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<unique_ptr_MergeThread>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_unique_ptr_CachedData(
    __ptr: *mut unique_ptr_CachedData,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<unique_ptr_CachedData>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_unique_ptr_ConsumeCodeCacheTask(
    __ptr: *mut unique_ptr_ConsumeCodeCacheTask,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<unique_ptr_ConsumeCodeCacheTask>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_f86f(
    __ptr: *mut unique_ptr_ConcurrentAllocationThread,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<unique_ptr_ConcurrentAllocationThread>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_58f6(
    __ptr: *mut unique_ptr_IdentityMapOnClientThread,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<unique_ptr_IdentityMapOnClientThread>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_unique_ptr_InfiniteLooperThread(
    __ptr: *mut unique_ptr_InfiniteLooperThread,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<unique_ptr_InfiniteLooperThread>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_55d0(__ptr: *mut unique_ptr_9903, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<unique_ptr_9903>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_4f75(
    __ptr: *mut unique_ptr_SharedFixedArrayAllocationThread,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<unique_ptr_SharedFixedArrayAllocationThread>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_00f1(__ptr: *mut unique_ptr_c5fa, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<unique_ptr_c5fa>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_66de(
    __ptr: *mut unique_ptr_SharedMapSpaceAllocationThread,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<unique_ptr_SharedMapSpaceAllocationThread>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_50f9(
    __ptr: *mut unique_ptr_SharedOldSpaceAllocationThread,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<unique_ptr_SharedOldSpaceAllocationThread>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_c261(__ptr: *mut unique_ptr_6b6d, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<unique_ptr_6b6d>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_30eb(__ptr: *mut unique_ptr_c1d7, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<unique_ptr_c1d7>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_2c0c(__ptr: *mut unique_ptr_b3bc, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<unique_ptr_b3bc>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_9206(
    __ptr: *mut unique_ptr_TestingAssemblerBuffer,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<unique_ptr_TestingAssemblerBuffer>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_01c4(
    __ptr: *mut unique_ptr_IsolateAllocatingThread,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<unique_ptr_IsolateAllocatingThread>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_fc07(
    __ptr: *mut variant_i8_ElementOfImplCorpusType,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<variant_i8_ElementOfImplCorpusType>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_640c(__ptr: *mut variant_CopyableAny_dc04, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<variant_CopyableAny_dc04>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_baa0(__ptr: *mut variant_CopyableAny_f486, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<variant_CopyableAny_f486>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_7a24(__ptr: *mut variant_ede0, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<variant_ede0>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_6681(
    __ptr: *mut variant_ElementOfImplCorpusType_i32,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<variant_ElementOfImplCorpusType_i32>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_4de2(__ptr: *mut variant_d3fa, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<variant_d3fa>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_5ab3(__ptr: *mut variant_e1d0, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<variant_e1d0>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_3e76(
    __ptr: *mut variant_ElementOfImplCorpusType_u32,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<variant_ElementOfImplCorpusType_u32>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_6355(__ptr: *mut variant_09ab, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<variant_09ab>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_10d5(__ptr: *mut variant_00fe, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<variant_00fe>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_dc88(__ptr: *mut variant_37e9, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<variant_37e9>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_739c(__ptr: *mut variant_1f78, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<variant_1f78>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_variant_Flag_Flag(
    __ptr: *mut variant_Flag_Flag,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<variant_Flag_Flag>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_variant_GenericKind_u32(
    __ptr: *mut variant_GenericKind_u32,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<variant_GenericKind_u32>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_c94f(__ptr: *mut variant_FunctionType_a37b, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<variant_FunctionType_a37b>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_variant_NumType_RefType(
    __ptr: *mut variant_NumType_RefType,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<variant_NumType_RefType>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_vector_Value(
    __ptr: *mut __Cr_vector_Value_e452e,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<__Cr_vector_Value_e452e>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_vector_LastEdgeAndCounter(
    __ptr: *mut vector_LastEdgeAndCounter,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<vector_LastEdgeAndCounter>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_vector_bool(__ptr: *mut vector_bool, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<vector_bool>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_vector_Edge(__ptr: *mut vector_Edge, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<vector_Edge>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_vector_DriverActionSpec(
    __ptr: *mut vector_DriverActionSpec,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<vector_DriverActionSpec>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_vector_EdgeSpec(__ptr: *mut vector_EdgeSpec, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<vector_EdgeSpec>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_vector_SourceModuleSpec(
    __ptr: *mut vector_SourceModuleSpec,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<vector_SourceModuleSpec>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_vector_StmtSpec(__ptr: *mut vector_StmtSpec, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<vector_StmtSpec>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_vector_SyntheticModuleKind(
    __ptr: *mut vector_SyntheticModuleKind,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<vector_SyntheticModuleKind>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_vector_FuzzBinopOp(
    __ptr: *mut vector_FuzzBinopOp,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<vector_FuzzBinopOp>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_vector_FieldType(__ptr: *mut vector_FieldType, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<vector_FieldType>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_vector_Module(__ptr: *mut vector_Module, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<vector_Module>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_vector_RecursionGroup(
    __ptr: *mut vector_RecursionGroup,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<vector_RecursionGroup>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_vector_SubType(__ptr: *mut vector_SubType, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<vector_SubType>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_vector_ValType(__ptr: *mut vector_ValType, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<vector_ValType>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_Matcher_i32_ref(__ptr: *mut Matcher_i32_ref, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<Matcher_i32_ref>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_a93d(__ptr: *mut Matcher_f37d, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<Matcher_f37d>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_Matcher_string_ref(
    __ptr: *mut Matcher_string_ref,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<Matcher_string_ref>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_Matcher_u8_ref(__ptr: *mut Matcher_u8_ref, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<Matcher_u8_ref>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_Matcher_u32_ref(__ptr: *mut Matcher_u32_ref, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<Matcher_u32_ref>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_Matcher_u16_ref(__ptr: *mut Matcher_u16_ref, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<Matcher_u16_ref>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_Matcher_TryAbortResult_ref(
    __ptr: *mut Matcher_TryAbortResult_ref,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<Matcher_TryAbortResult_ref>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_Matcher_BasicBlock_ptr_ref(
    __ptr: *mut Matcher_BasicBlock_ptr_ref,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<Matcher_BasicBlock_ptr_ref>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_Matcher_Node_ptr(__ptr: *mut Matcher_Node_ptr, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<Matcher_Node_ptr>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_Matcher_Node_ptr_ref(
    __ptr: *mut Matcher_Node_ptr_ref,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<Matcher_Node_ptr_ref>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __Cr___libcpp_deallocate_InstantiationInfo_InstantiationInfo_ptr___element_count_usize_53_58f7f(
    __ptr: *mut ParameterizedTestSuiteInfo_RandomNumberGeneratorTest_InstantiationInfo,
    __n: __element_count,
    __align: usize,
) {
    let size: usize =
        __n.wrapping_mul(size_of::<ParameterizedTestSuiteInfo_RandomNumberGeneratorTest_InstantiationInfo>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __Cr___libcpp_deallocate_InstantiationInfo_InstantiationInfo_ptr___element_count_usize_53_38ae1(
    __ptr: *mut ParameterizedTestSuiteInfo_d072_InstantiationInfo,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<ParameterizedTestSuiteInfo_d072_InstantiationInfo>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __Cr___libcpp_deallocate_InstantiationInfo_InstantiationInfo_ptr___element_count_usize_53_b6141(
    __ptr: *mut ParameterizedTestSuiteInfo_ExperimentalFlagImplicationTest_InstantiationInfo,
    __n: __element_count,
    __align: usize,
) {
    let size: usize =
        __n.wrapping_mul(size_of::<ParameterizedTestSuiteInfo_ExperimentalFlagImplicationTest_InstantiationInfo>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __Cr___libcpp_deallocate_InstantiationInfo_InstantiationInfo_ptr___element_count_usize_53_cb4c6(
    __ptr: *mut ParameterizedTestSuiteInfo_MicrotaskQueueTest_InstantiationInfo,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<ParameterizedTestSuiteInfo_MicrotaskQueueTest_InstantiationInfo>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __Cr___libcpp_deallocate_InstantiationInfo_InstantiationInfo_ptr___element_count_usize_53_c34c4(
    __ptr: *mut ParameterizedTestSuiteInfo_SlotConstraintTest_InstantiationInfo,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<ParameterizedTestSuiteInfo_SlotConstraintTest_InstantiationInfo>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __Cr___libcpp_deallocate_InstantiationInfo_InstantiationInfo_ptr___element_count_usize_53_1a8c7(
    __ptr: *mut ParameterizedTestSuiteInfo_CommonSharedOperatorTest_InstantiationInfo,
    __n: __element_count,
    __align: usize,
) {
    let size: usize =
        __n.wrapping_mul(size_of::<ParameterizedTestSuiteInfo_CommonSharedOperatorTest_InstantiationInfo>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __Cr___libcpp_deallocate_InstantiationInfo_InstantiationInfo_ptr___element_count_usize_53_37ab2(
    __ptr: *mut ParameterizedTestSuiteInfo_JSSharedOperatorTest_InstantiationInfo,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<ParameterizedTestSuiteInfo_JSSharedOperatorTest_InstantiationInfo>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __Cr___libcpp_deallocate_InstantiationInfo_InstantiationInfo_ptr___element_count_usize_53_b4932(
    __ptr: *mut ParameterizedTestSuiteInfo_MachineLoadOperatorTest_InstantiationInfo,
    __n: __element_count,
    __align: usize,
) {
    let size: usize =
        __n.wrapping_mul(size_of::<ParameterizedTestSuiteInfo_MachineLoadOperatorTest_InstantiationInfo>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __Cr___libcpp_deallocate_InstantiationInfo_InstantiationInfo_ptr___element_count_usize_53_8ab88(
    __ptr: *mut ParameterizedTestSuiteInfo_MachineStoreOperatorTest_InstantiationInfo,
    __n: __element_count,
    __align: usize,
) {
    let size: usize =
        __n.wrapping_mul(size_of::<ParameterizedTestSuiteInfo_MachineStoreOperatorTest_InstantiationInfo>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __Cr___libcpp_deallocate_InstantiationInfo_InstantiationInfo_ptr___element_count_usize_53_da2c8(
    __ptr: *mut ParameterizedTestSuiteInfo_9591_InstantiationInfo,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<ParameterizedTestSuiteInfo_9591_InstantiationInfo>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __Cr___libcpp_deallocate_InstantiationInfo_InstantiationInfo_ptr___element_count_usize_53_b0bb2(
    __ptr: *mut ParameterizedTestSuiteInfo_SimplifiedPureOperatorTest_InstantiationInfo,
    __n: __element_count,
    __align: usize,
) {
    let size: usize =
        __n.wrapping_mul(size_of::<ParameterizedTestSuiteInfo_SimplifiedPureOperatorTest_InstantiationInfo>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __Cr___libcpp_deallocate_InstantiationInfo_InstantiationInfo_ptr___element_count_usize_53_22aaa(
    __ptr: *mut ParameterizedTestSuiteInfo_cc61_InstantiationInfo,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<ParameterizedTestSuiteInfo_cc61_InstantiationInfo>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __Cr___libcpp_deallocate_InstantiationInfo_InstantiationInfo_ptr___element_count_usize_53_01a99(
    __ptr: *mut ParameterizedTestSuiteInfo_1ec9_InstantiationInfo,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<ParameterizedTestSuiteInfo_1ec9_InstantiationInfo>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __Cr___libcpp_deallocate_InstantiationInfo_InstantiationInfo_ptr___element_count_usize_53_0b836(
    __ptr: *mut ParameterizedTestSuiteInfo_f291_InstantiationInfo,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<ParameterizedTestSuiteInfo_f291_InstantiationInfo>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __Cr___libcpp_deallocate_InstantiationInfo_InstantiationInfo_ptr___element_count_usize_53_467ee(
    __ptr: *mut ParameterizedTestSuiteInfo_d5b8_InstantiationInfo,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<ParameterizedTestSuiteInfo_d5b8_InstantiationInfo>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __Cr___libcpp_deallocate_InstantiationInfo_InstantiationInfo_ptr___element_count_usize_53_b6f50(
    __ptr: *mut ParameterizedTestSuiteInfo_e542_InstantiationInfo,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<ParameterizedTestSuiteInfo_e542_InstantiationInfo>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __Cr___libcpp_deallocate_InstantiationInfo_InstantiationInfo_ptr___element_count_usize_53_2c857(
    __ptr: *mut ParameterizedTestSuiteInfo_6b70_InstantiationInfo,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<ParameterizedTestSuiteInfo_6b70_InstantiationInfo>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __Cr___libcpp_deallocate_InstantiationInfo_InstantiationInfo_ptr___element_count_usize_53_cfeda(
    __ptr: *mut ParameterizedTestSuiteInfo_a031_InstantiationInfo,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<ParameterizedTestSuiteInfo_a031_InstantiationInfo>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __Cr___libcpp_deallocate_InstantiationInfo_InstantiationInfo_ptr___element_count_usize_53_14fe9(
    __ptr: *mut ParameterizedTestSuiteInfo_35d5_InstantiationInfo,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<ParameterizedTestSuiteInfo_35d5_InstantiationInfo>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __Cr___libcpp_deallocate_InstantiationInfo_InstantiationInfo_ptr___element_count_usize_53_ad596(
    __ptr: *mut ParameterizedTestSuiteInfo_86e2_InstantiationInfo,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<ParameterizedTestSuiteInfo_86e2_InstantiationInfo>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __Cr___libcpp_deallocate_InstantiationInfo_InstantiationInfo_ptr___element_count_usize_53_c3b62(
    __ptr: *mut ParameterizedTestSuiteInfo_ab71_InstantiationInfo,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<ParameterizedTestSuiteInfo_ab71_InstantiationInfo>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __Cr___libcpp_deallocate_InstantiationInfo_InstantiationInfo_ptr___element_count_usize_53_524de(
    __ptr: *mut ParameterizedTestSuiteInfo_6818_InstantiationInfo,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<ParameterizedTestSuiteInfo_6818_InstantiationInfo>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __Cr___libcpp_deallocate_InstantiationInfo_InstantiationInfo_ptr___element_count_usize_53_f98e1(
    __ptr: *mut ParameterizedTestSuiteInfo_ee71_InstantiationInfo,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<ParameterizedTestSuiteInfo_ee71_InstantiationInfo>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __Cr___libcpp_deallocate_InstantiationInfo_InstantiationInfo_ptr___element_count_usize_53_a6470(
    __ptr: *mut ParameterizedTestSuiteInfo_BytecodeGeneratorTest_InstantiationInfo,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<ParameterizedTestSuiteInfo_BytecodeGeneratorTest_InstantiationInfo>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __Cr___libcpp_deallocate_InstantiationInfo_InstantiationInfo_ptr___element_count_usize_53_8ff3a(
    __ptr: *mut ParameterizedTestSuiteInfo_SourcePositionTest_InstantiationInfo,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<ParameterizedTestSuiteInfo_SourcePositionTest_InstantiationInfo>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __Cr___libcpp_deallocate_InstantiationInfo_InstantiationInfo_ptr___element_count_usize_53_7bbf4(
    __ptr: *mut ParameterizedTestSuiteInfo_9090_InstantiationInfo,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<ParameterizedTestSuiteInfo_9090_InstantiationInfo>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __Cr___libcpp_deallocate_InstantiationInfo_InstantiationInfo_ptr___element_count_usize_53_9ab93(
    __ptr: *mut ParameterizedTestSuiteInfo_e22d_InstantiationInfo,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<ParameterizedTestSuiteInfo_e22d_InstantiationInfo>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __Cr___libcpp_deallocate_InstantiationInfo_InstantiationInfo_ptr___element_count_usize_53_c09cf(
    __ptr: *mut ParameterizedTestSuiteInfo_8d2e_InstantiationInfo,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<ParameterizedTestSuiteInfo_8d2e_InstantiationInfo>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __Cr___libcpp_deallocate_InstantiationInfo_InstantiationInfo_ptr___element_count_usize_53_f798a(
    __ptr: *mut ParameterizedTestSuiteInfo_03b1_InstantiationInfo,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<ParameterizedTestSuiteInfo_03b1_InstantiationInfo>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __Cr___libcpp_deallocate_InstantiationInfo_InstantiationInfo_ptr___element_count_usize_53_cacdd(
    __ptr: *mut ParameterizedTestSuiteInfo_FunctionBodyDecoderTestTable64_InstantiationInfo,
    __n: __element_count,
    __align: usize,
) {
    let size: usize =
        __n.wrapping_mul(size_of::<ParameterizedTestSuiteInfo_FunctionBodyDecoderTestTable64_InstantiationInfo>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __Cr___libcpp_deallocate_InstantiationInfo_InstantiationInfo_ptr___element_count_usize_53_08b2f(
    __ptr: *mut ParameterizedTestSuiteInfo_b4c7_InstantiationInfo,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<ParameterizedTestSuiteInfo_b4c7_InstantiationInfo>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __Cr___libcpp_deallocate_InstantiationInfo_InstantiationInfo_ptr___element_count_usize_53_5b979(
    __ptr: *mut ParameterizedTestSuiteInfo_TrapHandlerTest_InstantiationInfo,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<ParameterizedTestSuiteInfo_TrapHandlerTest_InstantiationInfo>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __Cr___libcpp_deallocate_InstantiationInfo_InstantiationInfo_ptr___element_count_usize_53_c0a7a(
    __ptr: *mut ParameterizedTestSuiteInfo_WasmUseCounterTest_InstantiationInfo,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<ParameterizedTestSuiteInfo_WasmUseCounterTest_InstantiationInfo>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_DefaultExportKind(
    __ptr: *mut DefaultExportKind,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<DefaultExportKind>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_DriverActionKind(__ptr: *mut DriverActionKind, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<DriverActionKind>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_DriverActionSpec(__ptr: *mut DriverActionSpec, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<DriverActionSpec>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_EdgeKind(__ptr: *mut EdgeKind, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<EdgeKind>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_EdgeSpec(__ptr: *mut EdgeSpec, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<EdgeSpec>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_ModuleGraphSpec(__ptr: *mut ModuleGraphSpec, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<ModuleGraphSpec>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_OpKind(__ptr: *mut OpKind, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<OpKind>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_SourceModuleSpec(__ptr: *mut SourceModuleSpec, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<SourceModuleSpec>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_StmtSpec(__ptr: *mut StmtSpec, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<StmtSpec>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_SyntheticModuleKind(
    __ptr: *mut SyntheticModuleKind,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<SyntheticModuleKind>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_ThenExportSpec(__ptr: *mut ThenExportSpec, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<ThenExportSpec>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_ThenSettleKind(__ptr: *mut ThenSettleKind, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<ThenSettleKind>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_WrapperKind(__ptr: *mut WrapperKind, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<WrapperKind>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_Global_Function(__ptr: *mut Global_Function, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<Global_Function>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_Global_Module(__ptr: *mut Global_Module, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<Global_Module>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_Isolate_ptr(__ptr: *mut *mut Isolate, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<*mut Isolate>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_Local_String_(__ptr: *mut Local_String_, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<Local_String_>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_TracedReference_Object(
    __ptr: *mut TracedReference_Object,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<TracedReference_Object>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_56a5(
    __ptr: *mut ImplicitLifetimeNonTrivialConstructor,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<ImplicitLifetimeNonTrivialConstructor>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_NonTrivial_i32(__ptr: *mut NonTrivial_i32, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<NonTrivial_i32>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_Flags(__ptr: *mut Flags, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<Flags>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_SharedFlag(__ptr: *mut SharedFlag, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<SharedFlag>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_ThreadId(__ptr: *mut ThreadId, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<ThreadId>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_TestClass1(__ptr: *mut TestClass1, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<TestClass1>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_Location(__ptr: *mut Location, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<Location>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_ScopeType(__ptr: *mut ScopeIterator_ScopeType, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<ScopeIterator_ScopeType>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_ObjectRequest(
    __ptr: *mut InnerPointerResolutionTest_ObjectRequest,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<InnerPointerResolutionTest_ObjectRequest>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_SnapshotScopeId(__ptr: *mut SnapshotScopeId, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<SnapshotScopeId>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_SnapshotSourceScopeData_ptr(
    __ptr: *mut *mut SnapshotSourceScopeData,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<*mut SnapshotSourceScopeData>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_SnapshotSourceScopeData(
    __ptr: *mut SnapshotSourceScopeData,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<SnapshotSourceScopeData>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_TracedReferenceWrapper_ptr(
    __ptr: *mut *mut TracedReferenceWrapper,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<*mut TracedReferenceWrapper>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_VariableDefinition(
    __ptr: *mut VariableDefinition,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<VariableDefinition>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __Cr___libcpp_deallocate_Chunk_Chunk_ptr___element_count_usize_53_87ed1(
    __ptr: *mut Collector_i32_Chunk,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<Collector_i32_Chunk>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_DirectHandleUnchecked_HeapNumber(
    __ptr: *mut DirectHandleUnchecked_HeapNumber,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<DirectHandleUnchecked_HeapNumber>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_DirectHandleUnchecked_JSObject(
    __ptr: *mut DirectHandleUnchecked_JSObject,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<DirectHandleUnchecked_JSObject>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_FeedbackSlot(__ptr: *mut FeedbackSlot, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<FeedbackSlot>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_FlagAndName(__ptr: *mut FlagAndName, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<FlagAndName>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_Float32(__ptr: *mut Float32, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<Float32>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_Handle_FixedArray(
    __ptr: *mut Handle_FixedArray,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<Handle_FixedArray>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_Handle_HeapNumber(
    __ptr: *mut Handle_HeapNumber,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<Handle_HeapNumber>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_Handle_JSArray(__ptr: *mut Handle_JSArray, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<Handle_JSArray>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_Handle_String_(__ptr: *mut Handle_String_, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<Handle_String_>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_Handle_WasmExportedFunction(
    __ptr: *mut Handle_WasmExportedFunction,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<Handle_WasmExportedFunction>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_LocalUnchecked_FixedArray(
    __ptr: *mut LocalUnchecked_FixedArray,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<LocalUnchecked_FixedArray>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_MicrotaskQueueTestConfig(
    __ptr: *mut MicrotaskQueueTestConfig,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<MicrotaskQueueTestConfig>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_ParkedThread_ptr(
    __ptr: *mut *mut ParkedThread,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<*mut ParkedThread>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_PositionTableEntry(
    __ptr: *mut PositionTableEntry,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<PositionTableEntry>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_PropertyDetails(__ptr: *mut PropertyDetails, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<PropertyDetails>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_Register(__ptr: *mut Register, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<Register>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_RunningThread_ptr(
    __ptr: *mut *mut RunningThread,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<*mut RunningThread>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_FunctionId(__ptr: *mut Runtime_FunctionId, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<Runtime_FunctionId>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_Segment_ptr(__ptr: *mut *mut Segment, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<*mut Segment>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_SegmentBase(
    __ptr: *mut SegmentedTableBase_SegmentBase,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<SegmentedTableBase_SegmentBase>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_Simd128(__ptr: *mut Simd128, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<Simd128>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_Tagged_FixedArray(
    __ptr: *mut Tagged_FixedArray,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<Tagged_FixedArray>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __Cr___libcpp_deallocate_Value_Value_ptr___element_count_usize_53_7a736(
    __ptr: *mut Token_Value,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<Token_Value>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_WasmCodePointer(__ptr: *mut WasmCodePointer, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<WasmCodePointer>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_XMMRegister(__ptr: *mut XMMRegister, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<XMMRegister>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_ParameterType(__ptr: *mut ParameterType, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<ParameterType>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_AllocatedOperand(__ptr: *mut AllocatedOperand, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<AllocatedOperand>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_ConstantOperand(__ptr: *mut ConstantOperand, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<ConstantOperand>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_ElementAccess(__ptr: *mut ElementAccess, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<ElementAccess>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_FeedbackSource(__ptr: *mut FeedbackSource, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<FeedbackSource>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_FrameStateDescriptor_ptr_ptr(
    __ptr: *mut *mut *mut FrameStateDescriptor,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<*mut *mut FrameStateDescriptor>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_FrameStateDescriptor_ptr(
    __ptr: *mut *mut FrameStateDescriptor,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<*mut FrameStateDescriptor>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_Instruction_ptr_ptr(
    __ptr: *mut *mut *mut Instruction,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<*mut *mut Instruction>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_Instruction_ptr(__ptr: *mut *mut Instruction, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<*mut Instruction>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_BlockCompletion(
    __ptr: *mut InstructionSequenceTest_BlockCompletion,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<InstructionSequenceTest_BlockCompletion>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_LoopData(
    __ptr: *mut InstructionSequenceTest_LoopData,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<InstructionSequenceTest_LoopData>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_PersistentMap_i32_i32(
    __ptr: *mut PersistentMap_i32_i32,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<PersistentMap_i32_i32>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_WriteBarrierKind(__ptr: *mut WriteBarrierKind, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<WriteBarrierKind>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __Cr___libcpp_deallocate_SharedOperator_SharedOperator_ptr___element_count_usize_53_34790(
    __ptr: *mut SharedOperator,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<SharedOperator>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __Cr___libcpp_deallocate_SharedOperator_SharedOperator_ptr___element_count_usize_53_852ea(
    __ptr: *mut crate::test_::unittests::compiler::js_operator_unittest::SharedOperator,
    __n: __element_count,
    __align: usize,
) {
    let size: usize =
        __n.wrapping_mul(size_of::<crate::test_::unittests::compiler::js_operator_unittest::SharedOperator>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_PureOperator(__ptr: *mut PureOperator, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<PureOperator>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_BinaryOperation(__ptr: *mut BinaryOperation, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<BinaryOperation>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_LoadWithToInt64Extension(
    __ptr: *mut LoadWithToInt64Extension,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<LoadWithToInt64Extension>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_MachInst2(__ptr: *mut MachInst2, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<MachInst2>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_MemoryAccess(__ptr: *mut MemoryAccess, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<MemoryAccess>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_AddOrSub128(__ptr: *mut AddOrSub128, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<AddOrSub128>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_ArchShuffle(__ptr: *mut ArchShuffle, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<ArchShuffle>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_BoundedLoop(__ptr: *mut BoundedLoop, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<BoundedLoop>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_BoundedPartialLoop(
    __ptr: *mut BoundedPartialLoop,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<BoundedPartialLoop>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_Float32Type(__ptr: *mut Float32Type, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<Float32Type>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_Float64Type(__ptr: *mut Float64Type, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<Float64Type>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_OverflowBinopOp(__ptr: *mut OverflowBinopOp, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<OverflowBinopOp>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_ShuffleWithZeroInput(
    __ptr: *mut ShuffleWithZeroInput,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<ShuffleWithZeroInput>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_SwizzleConstants(__ptr: *mut SwizzleConstants, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<SwizzleConstants>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_Word32Type(__ptr: *mut Word32Type, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<Word32Type>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_Word64Type(__ptr: *mut Word64Type, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<Word64Type>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_RegisterTransfer(
    __ptr: *mut BytecodeRegisterOptimizerTest_RegisterTransfer,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<BytecodeRegisterOptimizerTest_RegisterTransfer>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_GoldenCase(__ptr: *mut GoldenCase, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<GoldenCase>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_TestCaseData(__ptr: *mut TestCaseData, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<TestCaseData>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_StackEntry(
    __ptr: *mut HAMT_i32_i32_Iterator__StackEntry,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<HAMT_i32_i32_Iterator__StackEntry>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __Cr___libcpp_deallocate_LeafNode_ptr_LeafNode_ptr_ptr___element_count_usize_53_4b7de(
    __ptr: *mut *mut KnaMap_i32_i32_4_LeafNode,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<*mut KnaMap_i32_i32_4_LeafNode>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __Cr___libcpp_deallocate_TreeNodeBase_ptr_TreeNodeBase_ptr_ptr___element_count_usize_53_82473(
    __ptr: *mut *mut KnaMap_i32_i32_4_TreeNodeBase,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<*mut KnaMap_i32_i32_4_TreeNodeBase>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __Cr___libcpp_deallocate_LeafNode_ptr_LeafNode_ptr_ptr___element_count_usize_53_45b06(
    __ptr: *mut *mut KnaMap_i32_i32_LeafNode,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<*mut KnaMap_i32_i32_LeafNode>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __Cr___libcpp_deallocate_TreeNodeBase_ptr_TreeNodeBase_ptr_ptr___element_count_usize_53_589de(
    __ptr: *mut *mut KnaMap_i32_i32_TreeNodeBase,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<*mut KnaMap_i32_i32_TreeNodeBase>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __Cr___libcpp_deallocate_LeafNode_ptr_LeafNode_ptr_ptr___element_count_usize_53_4d7b6(
    __ptr: *mut *mut KnaMap_i32_MockNodeInfo_4_LeafNode,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<*mut KnaMap_i32_MockNodeInfo_4_LeafNode>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __Cr___libcpp_deallocate_TreeNodeBase_ptr_TreeNodeBase_ptr_ptr___element_count_usize_53_1c1fa(
    __ptr: *mut *mut KnaMap_i32_MockNodeInfo_4_TreeNodeBase,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<*mut KnaMap_i32_MockNodeInfo_4_TreeNodeBase>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __Cr___libcpp_deallocate_LeafNode_ptr_LeafNode_ptr_ptr___element_count_usize_53_aa5f0(
    __ptr: *mut *mut KnaMap_i32_KnaMap_i32_i32_4_4_LeafNode,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<*mut KnaMap_i32_KnaMap_i32_i32_4_4_LeafNode>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __Cr___libcpp_deallocate_TreeNodeBase_ptr_TreeNodeBase_ptr_ptr___element_count_usize_53_a3e6f(
    __ptr: *mut *mut KnaMap_i32_KnaMap_i32_i32_4_4_TreeNodeBase,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<*mut KnaMap_i32_KnaMap_i32_i32_4_4_TreeNodeBase>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __Cr___libcpp_deallocate_LeafNode_ptr_LeafNode_ptr_ptr___element_count_usize_53_e8e4f(
    __ptr: *mut *mut KnaMap_u32_MockAvailableExpression_4_LeafNode,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<*mut KnaMap_u32_MockAvailableExpression_4_LeafNode>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __Cr___libcpp_deallocate_TreeNodeBase_ptr_TreeNodeBase_ptr_ptr___element_count_usize_53_91c37(
    __ptr: *mut *mut KnaMap_u32_MockAvailableExpression_4_TreeNodeBase,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<*mut KnaMap_u32_MockAvailableExpression_4_TreeNodeBase>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_Flag(__ptr: *mut Flag, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<Flag>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_Node_ptr(__ptr: *mut *mut Node, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<*mut Node>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_InternalFieldData_ptr(
    __ptr: *mut *mut InternalFieldData,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<*mut InternalFieldData>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_OneByteResource_ptr(
    __ptr: *mut *mut OneByteResource,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<*mut OneByteResource>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_TwoByteResource_ptr(
    __ptr: *mut *mut TwoByteResource,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<*mut TwoByteResource>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_TorqueMessage(__ptr: *mut TorqueMessage, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<TorqueMessage>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_BreakPoint(
    __ptr: *mut BreakHandler_BreakPoint,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<BreakHandler_BreakPoint>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_BreakpointValues(
    __ptr: *mut CollectValuesBreakHandler_BreakpointValues,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<CollectValuesBreakHandler_BreakpointValues>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_DebugSideTableEntry(
    __ptr: *mut DebugSideTableEntry,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<DebugSideTableEntry>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_AddressType(__ptr: *mut AddressType, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<AddressType>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_CompileType(__ptr: *mut CompileType, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<CompileType>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_FuzzBinopOp(__ptr: *mut FuzzBinopOp, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<FuzzBinopOp>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_FuzzExtMulPairwiseTree(
    __ptr: *mut FuzzExtMulPairwiseTree,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<FuzzExtMulPairwiseTree>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_GenericKind(__ptr: *mut GenericKind, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<GenericKind>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_Nullability(__ptr: *mut Nullability, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<Nullability>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_TrapHandlerStyle(__ptr: *mut TrapHandlerStyle, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<TrapHandlerStyle>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_WasmCodeRange(__ptr: *mut WasmCodeRange, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<WasmCodeRange>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_WasmOpcode(__ptr: *mut WasmOpcode, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<WasmOpcode>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_WasmValue(__ptr: *mut WasmValue, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<WasmValue>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_ArrayType(__ptr: *mut ArrayType, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<ArrayType>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_FieldType(__ptr: *mut FieldType, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<FieldType>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_FunctionType(__ptr: *mut FunctionType, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<FunctionType>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_Module(__ptr: *mut Module, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<Module>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_NumType(__ptr: *mut NumType, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<NumType>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_RecursionGroup(__ptr: *mut RecursionGroup, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<RecursionGroup>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_RefType(__ptr: *mut RefType, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<RefType>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_StructType(__ptr: *mut StructType, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<StructType>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_SubType(__ptr: *mut SubType, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<SubType>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_ValType(__ptr: *mut ValType, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<ValType>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_WasmModuleCompiled(
    __ptr: *mut WasmModuleCompiled,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<WasmModuleCompiled>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_WasmModuleDecoded(
    __ptr: *mut WasmModuleDecoded,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<WasmModuleDecoded>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_WasmModuleInstantiated(
    __ptr: *mut WasmModuleInstantiated,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<WasmModuleInstantiated>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_unsized_pair_usize_i32(__ptr: *mut pair_usize_i32, __align: usize) {
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}
