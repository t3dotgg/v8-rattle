//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__memory/allocate_at_least.h

use crate::experimental::fuzztests::modules_fuzztest::{
    DefaultExportKind, DriverActionKind, DriverActionSpec, EdgeKind, EdgeSpec, OpKind, SourceModuleSpec, StmtSpec,
    SyntheticModuleKind, ThenSettleKind, WrapperKind,
};
use crate::include::cppgc::custom_space::CustomSpaceIndex;
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::Local_String_;
use crate::include::v8_metrics::{WasmModuleCompiled, WasmModuleDecoded, WasmModuleInstantiated};
use crate::include::v8_persistent_handle::{Global_Function, Global_Module};
use crate::include::v8_traced_handle::TracedReference_Object;
use crate::lib::__optional::optional::optional_i32;
use crate::lib::__utility::pair::pair_const_i8_ptr_const_i8_ptr;
use crate::lib::__vector::vector::vector_string;
use crate::lib::__vector::vector_bool::vector_bool;
use crate::lib::array::array_i32_4;
use crate::lib::json::value::Value;
use crate::lib::string::string;
use crate::lib::third_party::abseil_cpp::absl::functional::any_invocable::absl_AnyInvocable_fn_1c00c;
use crate::src::base::strong_alias::SharedFlag;
use crate::src::base::thread_id::ThreadId;
use crate::src::codegen::source_position_table::PositionTableEntry;
use crate::src::codegen::x64::register_x64::{Register, XMMRegister};
use crate::src::common::globals::WasmCodePointer;
use crate::src::compiler::backend::instruction::{
    AllocatedOperand, ConstantOperand, FrameStateDescriptor, Instruction, InstructionOperand,
};
use crate::src::compiler::feedback_source::FeedbackSource;
use crate::src::compiler::operator::Operator;
use crate::src::compiler::simplified_operator::ElementAccess;
use crate::src::compiler::turboshaft::types::{Float32Type, Float64Type, Word32Type, Word64Type};
use crate::src::compiler::write_barrier_kind::WriteBarrierKind;
use crate::src::copies::lib::__memory::allocate_at_least::__allocation_result_i32_ptr;
use crate::src::copies::lib::__memory::allocator::{
    __Cr_allocator_Block_ptr_8552e, allocator_CustomSpaceIndex, allocator_Handle_Map, allocator_HeapObjectHeader_ptr,
    allocator_InstructionOperand, allocator_unique_ptr_CustomSpaceBase,
};
use crate::src::copies::lib::__memory::unique_ptr::{
    unique_ptr_CachedData, unique_ptr_ConsumeCodeCacheTask, unique_ptr_CustomSpaceBase, unique_ptr_u8_array,
};
use crate::src::copies::lib::__utility::pair::pair_usize_i32;
use crate::src::copies::lib::array::{array_u8_16, array_u8_32, array_usize_4};
use crate::src::copies::lib::map::map_i32_i32;
use crate::src::copies::lib::tuple::{tuple_bool, tuple_i32, tuple_u32};
use crate::src::debug::debug_interface::ScopeIterator_ScopeType;
use crate::src::debug::interface_types::Location;
use crate::src::handles::handles::{
    Handle_FixedArray, Handle_HeapNumber, Handle_JSArray, Handle_Map, Handle_String_, Handle_WasmExportedFunction,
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
use crate::src::torque::copies::lib::__memory::allocate_at_least::{
    __allocation_result_Symbol_ptr_ptr, __allocation_result_vector_string_ptr,
};
use crate::src::torque::copies::lib::__memory::allocator::{allocator_Symbol_ptr, allocator_vector_string};
use crate::src::torque::earley_parser::Symbol;
use crate::src::utils::utils::FeedbackSlot;
use crate::src::wasm::value_type::{GenericKind, Nullability};
use crate::src::wasm::wasm_code_coverage::WasmCodeRange;
use crate::src::wasm::wasm_module::AddressType;
use crate::src::wasm::wasm_opcodes::WasmOpcode;
use crate::src::wasm::wasm_value::WasmValue;
use crate::src::zone::zone_allocator::{RecyclingZoneAllocator_i32, ZoneIntAllocator};
use crate::src::zone::zone_segment::Segment;
use crate::test_::common::copies::lib::__memory::allocator::{
    allocator_const_void_ptr, allocator_eb02, allocator_shared_ptr_ExpectationBase,
};
use crate::test_::common::copies::lib::__memory::shared_ptr::shared_ptr_ExpectationBase;
use crate::test_::shared::copies::lib::__utility::pair::pair_string_usize;
use crate::test_::unittests::base::logging_unittest::TestClass1;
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
use crate::test_::unittests::copies::include::v8_internal::internal_StrongRootAllocator_Wrapped_5e260;
use crate::test_::unittests::copies::include::v8_local_handle::LocalUnchecked_FixedArray;
use crate::test_::unittests::copies::lib::__memory::allocator::{
    __Cr_allocator_Chunk_773b5, __Cr_allocator_Chunk_ad100, __Cr_allocator_InstantiationInfo_1058b,
    __Cr_allocator_InstantiationInfo_1c79e, __Cr_allocator_InstantiationInfo_2600a,
    __Cr_allocator_InstantiationInfo_272bc, __Cr_allocator_InstantiationInfo_2ca35,
    __Cr_allocator_InstantiationInfo_43040, __Cr_allocator_InstantiationInfo_4a470,
    __Cr_allocator_InstantiationInfo_4c001, __Cr_allocator_InstantiationInfo_4c1fc,
    __Cr_allocator_InstantiationInfo_4cebd, __Cr_allocator_InstantiationInfo_4d724,
    __Cr_allocator_InstantiationInfo_4e9d8, __Cr_allocator_InstantiationInfo_57bc6,
    __Cr_allocator_InstantiationInfo_60d85, __Cr_allocator_InstantiationInfo_6e622,
    __Cr_allocator_InstantiationInfo_6feea, __Cr_allocator_InstantiationInfo_77d43,
    __Cr_allocator_InstantiationInfo_8782a, __Cr_allocator_InstantiationInfo_9bea0,
    __Cr_allocator_InstantiationInfo_a0773, __Cr_allocator_InstantiationInfo_b09ba,
    __Cr_allocator_InstantiationInfo_b4e96, __Cr_allocator_InstantiationInfo_c0681,
    __Cr_allocator_InstantiationInfo_c19dc, __Cr_allocator_InstantiationInfo_c37ff,
    __Cr_allocator_InstantiationInfo_c462e, __Cr_allocator_InstantiationInfo_c6a93,
    __Cr_allocator_InstantiationInfo_ccda7, __Cr_allocator_InstantiationInfo_d04da,
    __Cr_allocator_InstantiationInfo_d342d, __Cr_allocator_InstantiationInfo_e6f6c,
    __Cr_allocator_InstantiationInfo_e7b66, __Cr_allocator_InstantiationInfo_f7089,
    __Cr_allocator_SharedOperator_da978, __Cr_allocator_SharedOperator_e1a16, __Cr_allocator_State_8f3d0,
    __Cr_allocator_TestCase_207b2, __Cr_allocator_TestCase_d66e8, __Cr_allocator_TestCase_db987,
    __Cr_allocator_TestCase_f53b5, __Cr_allocator_Value_56af6, __Cr_allocator_Value_e93dc,
    __Cr_allocator_Wrapped_b1da8, __Cr_allocator_shared_ptr_TestInfo_01699, __Cr_allocator_shared_ptr_TestInfo_03c28,
    __Cr_allocator_shared_ptr_TestInfo_094b5, __Cr_allocator_shared_ptr_TestInfo_0f17a,
    __Cr_allocator_shared_ptr_TestInfo_14141, __Cr_allocator_shared_ptr_TestInfo_1705b,
    __Cr_allocator_shared_ptr_TestInfo_1d3bc, __Cr_allocator_shared_ptr_TestInfo_1f10d,
    __Cr_allocator_shared_ptr_TestInfo_2511b, __Cr_allocator_shared_ptr_TestInfo_3478e,
    __Cr_allocator_shared_ptr_TestInfo_37044, __Cr_allocator_shared_ptr_TestInfo_41b81,
    __Cr_allocator_shared_ptr_TestInfo_4d600, __Cr_allocator_shared_ptr_TestInfo_57e34,
    __Cr_allocator_shared_ptr_TestInfo_584f1, __Cr_allocator_shared_ptr_TestInfo_5f218,
    __Cr_allocator_shared_ptr_TestInfo_626b4, __Cr_allocator_shared_ptr_TestInfo_69515,
    __Cr_allocator_shared_ptr_TestInfo_6a51f, __Cr_allocator_shared_ptr_TestInfo_6ce2e,
    __Cr_allocator_shared_ptr_TestInfo_77cfb, __Cr_allocator_shared_ptr_TestInfo_8ccd6,
    __Cr_allocator_shared_ptr_TestInfo_9aaa4, __Cr_allocator_shared_ptr_TestInfo_a593d,
    __Cr_allocator_shared_ptr_TestInfo_c9bd9, __Cr_allocator_shared_ptr_TestInfo_cb8e5,
    __Cr_allocator_shared_ptr_TestInfo_d9503, __Cr_allocator_shared_ptr_TestInfo_dd6b8,
    __Cr_allocator_shared_ptr_TestInfo_ded6c, __Cr_allocator_shared_ptr_TestInfo_e0e62,
    __Cr_allocator_shared_ptr_TestInfo_e90b8, __Cr_allocator_shared_ptr_TestInfo_f08de,
    __Cr_allocator_shared_ptr_TestInfo_fb6b8, allocator_0420, allocator_07af, allocator_0c54, allocator_1143,
    allocator_11ad, allocator_1975, allocator_1c93, allocator_1dbf, allocator_1f0c, allocator_2225, allocator_24fb,
    allocator_2503, allocator_2980, allocator_2981, allocator_2c53, allocator_2ed2, allocator_329d, allocator_32cd,
    allocator_356a, allocator_36b4, allocator_375c, allocator_39d9, allocator_3db1, allocator_419f, allocator_4b70,
    allocator_504b, allocator_5308, allocator_589b, allocator_63d3, allocator_6ab5, allocator_6cb4, allocator_7137,
    allocator_72b9, allocator_75ea, allocator_77ff, allocator_7c77, allocator_8197, allocator_8216, allocator_856f,
    allocator_8671, allocator_8761, allocator_894b, allocator_8ccc, allocator_9b88, allocator_ASTNode,
    allocator_ASTNode_ptr, allocator_AddOrSub128, allocator_AddressType, allocator_AllocatedOperand,
    allocator_Allocation, allocator_AnyInvocable_fn, allocator_ArchShuffle, allocator_BinaryOperation, allocator_Block,
    allocator_BlockCompletion, allocator_BoundedLoop, allocator_BoundedPartialLoop, allocator_BreakPoint,
    allocator_BreakpointValues, allocator_CompileType, allocator_ConstantOperand, allocator_CopyableAny,
    allocator_DebugSideTableEntry, allocator_DefaultExportKind, allocator_DictionaryEntry_string,
    allocator_DictionaryEntry_vector_i32, allocator_DictionaryEntry_vector_u16, allocator_DictionaryEntry_vector_u8,
    allocator_DirectHandleUnchecked_HeapNumber, allocator_DirectHandleUnchecked_JSObject, allocator_DriverActionKind,
    allocator_DriverActionSpec, allocator_Edge, allocator_EdgeKind, allocator_EdgeSpec, allocator_ElementAccess,
    allocator_ElementOfImplCorpusType, allocator_Entry, allocator_FeedbackSlot, allocator_FeedbackSource,
    allocator_FieldType, allocator_FilePathAndData, allocator_Flag, allocator_FlagAndName, allocator_Float32Type,
    allocator_Float64Type, allocator_Frame, allocator_FrameStateDescriptor_ptr_ptr, allocator_FunctionId,
    allocator_FuzzBinopOp, allocator_FuzzExtMulPairwiseTree, allocator_FuzzTest_ptr, allocator_GenerationLimit,
    allocator_GenericKind, allocator_Global_Function, allocator_Global_Module, allocator_GoldenCase,
    allocator_Handle_FixedArray, allocator_Handle_HeapNumber, allocator_Handle_JSArray, allocator_Handle_String_,
    allocator_Handle_WasmExportedFunction, allocator_IRObject, allocator_Input, allocator_Input_ptr, allocator_Inst,
    allocator_Instruction_ptr_ptr, allocator_InternalFieldData_ptr, allocator_Isolate_ptr,
    allocator_LastEdgeAndCounter, allocator_LoadWithToInt64Extension, allocator_LocalUnchecked_FixedArray,
    allocator_Local_String_, allocator_Location, allocator_LoopData, allocator_MachInst2,
    allocator_Matcher_BasicBlock_ptr_ref, allocator_Matcher_Node_ptr, allocator_Matcher_Node_ptr_ref,
    allocator_Matcher_TryAbortResult_ref, allocator_Matcher_i32_ref, allocator_Matcher_string_ref,
    allocator_Matcher_u16_ref, allocator_Matcher_u32_ref, allocator_Matcher_u8_ref, allocator_MemoryAccess,
    allocator_MicrotaskQueueTestConfig, allocator_Module, allocator_Node_ptr, allocator_Nullability,
    allocator_ObjectRequest, allocator_OldLimit, allocator_OneByteResource_ptr, allocator_OpKind,
    allocator_OverflowBinopOp, allocator_ParameterType, allocator_ParkedThread_ptr, allocator_PersistentMap_i32_i32,
    allocator_PositionTableEntry, allocator_Prefilter_ptr, allocator_PropertyDetails, allocator_PureOperator,
    allocator_RE2_ptr, allocator_RecursionGroup, allocator_Regexp_ptr, allocator_Register, allocator_RegisterTransfer,
    allocator_RuneRange, allocator_RunningThread_ptr, allocator_ScopeType, allocator_SegmentBase,
    allocator_Segment_ptr, allocator_SharedFlag, allocator_ShuffleWithZeroInput, allocator_SnapshotScopeId,
    allocator_SnapshotSourceScopeData, allocator_SnapshotSourceScopeData_ptr, allocator_SourceModuleSpec,
    allocator_Splice, allocator_StackEntry, allocator_StateTransition, allocator_State_ptr_ptr, allocator_StmtSpec,
    allocator_SubType, allocator_SwizzleConstants, allocator_SyntheticModuleKind, allocator_Tagged_FixedArray,
    allocator_TestCaseData, allocator_TestClass1, allocator_ThenSettleKind, allocator_ThreadId, allocator_Thread_ptr,
    allocator_TracedReferenceWrapper_ptr, allocator_TracedReference_Object, allocator_TrapHandlerStyle,
    allocator_TwoByteResource_ptr, allocator_ValType, allocator_VariableDefinition, allocator_WalkState_Frag_ptr,
    allocator_WalkState_Info_ptr_ptr, allocator_WalkState_Regexp_ptr_ptr, allocator_WalkState_bool_ptr,
    allocator_WalkState_i32_ptr, allocator_WasmCodePointer, allocator_WasmCodeRange, allocator_WasmModuleCompiled,
    allocator_WasmModuleDecoded, allocator_WasmModuleInstantiated, allocator_WasmOpcode, allocator_WasmValue,
    allocator_Word32Type, allocator_Word64Type, allocator_WrapperKind, allocator_WriteBarrierKind,
    allocator_XMMRegister, allocator_YoungLimit, allocator_a290, allocator_a590, allocator_a669, allocator_a6e7,
    allocator_aca7, allocator_array_f32_16, allocator_array_f32_8, allocator_array_f64_8, allocator_array_i16_16,
    allocator_array_i32_4, allocator_array_i8_32, allocator_array_u16_16, allocator_array_u8_16, allocator_array_u8_32,
    allocator_array_usize_12, allocator_array_usize_4, allocator_array_usize_8, allocator_b34d, allocator_b739,
    allocator_bedc, allocator_c0b9, allocator_c7f2, allocator_cd9a, allocator_cdb2, allocator_ce71, allocator_cf61,
    allocator_cf8a, allocator_const_HeapGraphEdge_ptr, allocator_const_Operator_ptr, allocator_const_SubType_ptr,
    allocator_const_TestInfo_ptr, allocator_const_string_ptr, allocator_d288, allocator_d56d, allocator_d5ef,
    allocator_d625, allocator_d7fb, allocator_d9a9, allocator_dc00, allocator_dde4, allocator_df65, allocator_e21a,
    allocator_e56d, allocator_e7a9, allocator_eac5, allocator_ed8e, allocator_f876, allocator_faa9, allocator_i8,
    allocator_list_CopyableAny, allocator_list_ElementOfImplCorpusType, allocator_list_i32, allocator_list_tuple_i8,
    allocator_list_tuple_string_CopyableAny, allocator_map_i32_i32, allocator_optional_ASTNode, allocator_optional_i32,
    allocator_pair_HeapObjectHeader_ptr_bool, allocator_pair_const_UseCounterFeature_i32,
    allocator_pair_const_i8_ptr_const_i8_ptr, allocator_pair_f64_usize, allocator_pair_fn_const_void_ptr,
    allocator_pair_string_ByteSize, allocator_pair_string_Regexp_ptr, allocator_pair_string_usize,
    allocator_pair_u32_string, allocator_pair_usize_i32, allocator_pair_vector_i32_vector_i32,
    allocator_tuple_CopyableAny, allocator_tuple_CopyableAny_CopyableAny, allocator_tuple_ElementOfImplCorpusType,
    allocator_tuple_ElementOfImplCorpusType_u8, allocator_tuple_array_i32_4, allocator_tuple_bool,
    allocator_tuple_const_i8_ptr_i32, allocator_tuple_f64, allocator_tuple_i32, allocator_tuple_i32_i32_tuple_i32,
    allocator_tuple_i32_i32_vector_u8, allocator_tuple_i32_i32_vector_u8_bool, allocator_tuple_i8,
    allocator_tuple_list_CopyableAny, allocator_tuple_list_i32_list_i32, allocator_tuple_string,
    allocator_tuple_string_CopyableAny, allocator_tuple_string_string, allocator_tuple_tuple_CopyableAny,
    allocator_tuple_u32, allocator_tuple_u8_ElementOfImplCorpusType, allocator_tuple_variant_Flag_Flag,
    allocator_tuple_vector_i32_i32, allocator_unique_ptr_CachedData, allocator_unique_ptr_ConsumeCodeCacheTask,
    allocator_unique_ptr_DeserializeThread, allocator_unique_ptr_InfiniteLooperThread,
    allocator_unique_ptr_MergeThread, allocator_unique_ptr_MutexTestThread, allocator_unique_ptr_u32,
    allocator_unique_ptr_u8_array, allocator_variant_Flag_Flag, allocator_vector_Edge,
    allocator_vector_LastEdgeAndCounter, allocator_vector_bool,
};
use crate::test_::unittests::copies::lib::__memory::shared_ptr::{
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
};
use crate::test_::unittests::copies::lib::__memory::unique_ptr::{
    unique_ptr_6b6d, unique_ptr_9903, unique_ptr_ConcurrentAllocationThread, unique_ptr_DeserializeThread,
    unique_ptr_IdentityMapOnClientThread, unique_ptr_InfiniteLooperThread, unique_ptr_IsolateAllocatingThread,
    unique_ptr_MergeThread, unique_ptr_MutexTestThread, unique_ptr_SharedFixedArrayAllocationThread,
    unique_ptr_SharedMapSpaceAllocationThread, unique_ptr_SharedOldSpaceAllocationThread, unique_ptr_b3bc,
    unique_ptr_c1d7, unique_ptr_c5fa, unique_ptr_u32,
};
use crate::test_::unittests::copies::lib::__optional::optional::optional_ASTNode;
use crate::test_::unittests::copies::lib::__utility::pair::{
    pair_3bd7, pair_HeapObjectHeader_ptr_bool, pair_LocationOperand_LocationOperand, pair_const_UseCounterFeature_i32,
    pair_f64_usize, pair_fn_const_void_ptr, pair_span_const_u8_9d38, pair_string_ByteSize, pair_string_Regexp_ptr,
    pair_u32_string, pair_vector_i32_vector_i32,
};
use crate::test_::unittests::copies::lib::__vector::vector::{vector_Edge, vector_LastEdgeAndCounter};
use crate::test_::unittests::copies::lib::array::{
    array_f32_16, array_f32_8, array_f64_8, array_i16_16, array_i8_32, array_u16_16, array_usize_12, array_usize_8,
};
use crate::test_::unittests::copies::lib::list::{
    list_24c3, list_6dd3, list_98dd, list_CopyableAny, list_ElementOfImplCorpusType, list_c7b7, list_c801, list_db77,
    list_ff33, list_i32, list_tuple_ElementOfImplCorpusType_u8, list_tuple_i8, list_tuple_string_CopyableAny,
    list_tuple_u8_ElementOfImplCorpusType,
};
use crate::test_::unittests::copies::lib::tuple::{
    tuple_07ea, tuple_1705, tuple_225c, tuple_292b, tuple_44cc, tuple_4b37, tuple_59c5, tuple_59d1, tuple_5abf,
    tuple_5bd2, tuple_7018, tuple_7caf, tuple_8356, tuple_8365, tuple_8723, tuple_ASTNode_CopyableAny_CopyableAny,
    tuple_CopyableAny, tuple_CopyableAny_7dda, tuple_CopyableAny_CopyableAny, tuple_CopyableAny_aefe,
    tuple_ElementOfImplCorpusType, tuple_ElementOfImplCorpusType_u8, tuple_a178, tuple_array_i32_4, tuple_b38f,
    tuple_c20e, tuple_cefd, tuple_const_i8_ptr_i32, tuple_d73d, tuple_e895, tuple_f64, tuple_f893, tuple_fff1,
    tuple_i32_i32_tuple_i32, tuple_i32_i32_vector_u8, tuple_i32_i32_vector_u8_bool, tuple_i8, tuple_list_CopyableAny,
    tuple_list_i32_list_i32, tuple_list_tuple_string_CopyableAny, tuple_string, tuple_string_CopyableAny,
    tuple_string_string, tuple_tuple_CopyableAny, tuple_tuple_ElementOfImplCorpusType,
    tuple_u8_ElementOfImplCorpusType, tuple_variant_Flag_Flag, tuple_vector_i32_i32,
};
use crate::test_::unittests::copies::lib::variant::{
    variant_00fe, variant_09ab, variant_1f78, variant_37e9, variant_CopyableAny_dc04, variant_CopyableAny_f486,
    variant_ElementOfImplCorpusType_i32, variant_ElementOfImplCorpusType_u32, variant_Flag_Flag, variant_d3fa,
    variant_e1d0, variant_ede0, variant_i8_ElementOfImplCorpusType,
};
use crate::test_::unittests::copies::src::compiler::persistent_map::PersistentMap_i32_i32;
use crate::test_::unittests::copies::src::compiler::turboshaft::snapshot_table::{
    SnapshotTableEntry_bool_KeyData, SnapshotTableEntry_i32_Data, SnapshotTableEntry_i32_NoKeyData,
    SnapshotTable_bool_KeyData_SnapshotData, SnapshotTable_i32_Data_SnapshotData, SnapshotTable_i32_SnapshotData,
};
use crate::test_::unittests::copies::src::handles::handles::{
    DirectHandleUnchecked_HeapNumber, DirectHandleUnchecked_JSObject,
};
use crate::test_::unittests::copies::src::maglev::hamt::HAMT_i32_i32_Iterator__StackEntry;
use crate::test_::unittests::copies::src::zone::zone_allocator::{
    RecyclingZoneAllocator_SnapshotTableEntry_i32_Data_ptr, RecyclingZoneAllocator_d769, RecyclingZoneAllocator_ef76,
    internal_RecyclingZoneAllocator_SnapshotData_ptr_2454d, internal_RecyclingZoneAllocator_SnapshotData_ptr_2a861,
    internal_RecyclingZoneAllocator_SnapshotData_ptr_bb3a5,
};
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
use crate::test_::unittests::wasm::simd_cross_compiler_determinism_fuzztest::{FuzzBinopOp, FuzzExtMulPairwiseTree};
use crate::test_::unittests::wasm::trap_handler_native_unittest::TrapHandlerStyle;
use crate::test_::unittests::wasm::type_canonicalization_fuzztest::{FieldType, Module, RecursionGroup, SubType, ValType};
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
use crate::third_party::re2::src::re2::dfa::DFA_State;
use crate::third_party::re2::src::re2::nfa::NFA_Thread;
use crate::third_party::re2::src::re2::parse::{Frame, Splice};
use crate::third_party::re2::src::re2::prefilter::Prefilter;
use crate::third_party::re2::src::re2::prefilter_tree::PrefilterTree_Entry;
use crate::third_party::re2::src::re2::prog::Prog_Inst;
use crate::third_party::re2::src::re2::re2::RE2;
use crate::third_party::re2::src::re2::regexp::{Regexp, RuneRange};
use crate::third_party::re2::src::re2::walker::{
    WalkState_Frag, WalkState_Info_ptr, WalkState_Regexp_ptr, WalkState_bool, WalkState_i32,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___allocation_result_Chunk_ptr_dc4cc {
    pub ptr: *mut ChunkSource_Chunk,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_GenerationLimit_ptr {
    pub ptr: *mut Heap_GenerationSizesFromHeapSize_Test_TestBody_GenerationLimit,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___allocation_result_Value_ptr_0166d {
    pub ptr: *mut Value,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_LastEdgeAndCounter_ptr {
    pub ptr: *mut RegexpDFA_FindPathWithinLengthDFS_LastEdgeAndCounter,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_OldLimit_ptr {
    pub ptr: *mut HeapTest_ExpectedGenerationLimitsForPhysicalMemory_Test_TestBody_OldLimit,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___allocation_result_TestCase_ptr_7e3f0 {
    pub ptr: *mut EncodeDecodeString8Test_ErrorCases_Test_TestBody_TestCase,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___allocation_result_TestCase_ptr_657ef {
    pub ptr: *mut EncodeDecodeString16Test_ErrorCases_Test_TestBody_TestCase,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___allocation_result_TestCase_ptr_74c34 {
    pub ptr: *mut EncodeDecodeBinaryTest_ErrorCases_Test_TestBody_TestCase,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___allocation_result_TestCase_ptr_0663a {
    pub ptr: *mut EncodeDecodeInt32Test_DecodeErrorCases_Test_TestBody_TestCase,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_Wrapped_ptr {
    pub ptr: *mut StrongRootAllocatorTest_VectorOfStructNotRetained_Test_TestBody_Wrapped,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_YoungLimit_ptr {
    pub ptr: *mut HeapTest_ExpectedGenerationLimitsForPhysicalMemory_Test_TestBody_YoungLimit,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_AnyInvocable_fn_ptr {
    pub ptr: *mut absl_AnyInvocable_fn_1c00c,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_string_ptr_ptr {
    pub ptr: *mut *const string,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_6ab7 {
    pub ptr: *mut *const MatcherDescriberInterface,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_TestInfo_ptr_ptr {
    pub ptr: *mut *const TestInfo,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___allocation_result_SnapshotSourceScopeData_ptr_ptr_99741 {
    pub ptr: *mut *const SnapshotSourceScopeData,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_HeapGraphEdge_ptr_ptr {
    pub ptr: *mut *const HeapGraphEdge,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_Operator_ptr_ptr {
    pub ptr: *mut *const Operator,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_SubType_ptr_ptr {
    pub ptr: *mut *const SubType,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_void_ptr_ptr {
    pub ptr: *mut *const rt::c_void,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_CustomSpaceIndex_ptr {
    pub ptr: *mut CustomSpaceIndex,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_Block_ptr {
    pub ptr: *mut Block,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_Allocation_ptr {
    pub ptr: *mut TestAllocationSampler_Allocation,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_a3f8 {
    pub ptr: *mut BasicCrossThreadPersistent_GCed_69a7,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_8599 {
    pub ptr: *mut BasicCrossThreadPersistent_GCed_e4e9,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_2d44 {
    pub ptr: *mut BasicMember_GCed_50b4,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_2789 {
    pub ptr: *mut internal_BasicPersistent_GCed_StrongPersistentPolicy_cfae4,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_6187 {
    pub ptr: *mut internal_BasicPersistent_GCed_WeakPersistentPolicy_648e9,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_3a71 {
    pub ptr: *mut BasicPersistent_GCed_131072_161b,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_393b {
    pub ptr: *mut BasicPersistent_GCed_240_StrongPersistentPolicy,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_42c5 {
    pub ptr: *mut BasicPersistent_GCed_8_StrongPersistentPolicy,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_9c32 {
    pub ptr: *mut BasicPersistent_EphemeronKey_9f7d,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_HeapObjectHeader_ptr_ptr {
    pub ptr: *mut *mut HeapObjectHeader,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_CopyableAny_ptr {
    pub ptr: *mut CopyableAny,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_DictionaryEntry_string_ptr {
    pub ptr: *mut DictionaryEntry_string,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_DictionaryEntry_vector_i32_ptr {
    pub ptr: *mut DictionaryEntry_vector_i32,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_DictionaryEntry_vector_u8_ptr {
    pub ptr: *mut DictionaryEntry_vector_u8,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_DictionaryEntry_vector_u16_ptr {
    pub ptr: *mut DictionaryEntry_vector_u16,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_ElementOfImplCorpusType_ptr {
    pub ptr: *mut ElementOfImplCorpusType,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_FilePathAndData_ptr {
    pub ptr: *mut FilePathAndData,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_FuzzTest_ptr_ptr {
    pub ptr: *mut *mut FuzzTest,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_Input_ptr_ptr {
    pub ptr: *mut *mut FuzzTestFuzzerImpl_Input,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_Input_ptr {
    pub ptr: *mut FuzzTestFuzzerImpl_Input,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_Edge_ptr {
    pub ptr: *mut RegexpDFA_Edge,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_State_ptr {
    pub ptr: *mut RegexpDFA_State,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_StateTransition_ptr {
    pub ptr: *mut RegexpDFA_State_StateTransition,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_ASTNode_ptr_ptr {
    pub ptr: *mut *mut ASTNode,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_ASTNode_ptr {
    pub ptr: *mut ASTNode,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_IRObject_ptr {
    pub ptr: *mut IRObject,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_State_ptr_ptr_ptr {
    pub ptr: *mut *mut *mut DFA_State,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_Frame_ptr {
    pub ptr: *mut Frame,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_Thread_ptr_ptr {
    pub ptr: *mut *mut NFA_Thread,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_Prefilter_ptr_ptr {
    pub ptr: *mut *mut Prefilter,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_Entry_ptr {
    pub ptr: *mut PrefilterTree_Entry,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_Inst_ptr {
    pub ptr: *mut Prog_Inst,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_RE2_ptr_ptr {
    pub ptr: *mut *mut RE2,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_Regexp_ptr_ptr {
    pub ptr: *mut *mut Regexp,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_RuneRange_ptr {
    pub ptr: *mut RuneRange,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_Splice_ptr {
    pub ptr: *mut Splice,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_WalkState_bool_ptr_ptr {
    pub ptr: *mut *mut WalkState_bool,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_WalkState_i32_ptr_ptr {
    pub ptr: *mut *mut WalkState_i32,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_WalkState_Frag_ptr_ptr {
    pub ptr: *mut *mut WalkState_Frag,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_WalkState_Info_ptr_ptr_ptr {
    pub ptr: *mut *mut WalkState_Info_ptr,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_WalkState_Regexp_ptr_ptr_ptr {
    pub ptr: *mut *mut WalkState_Regexp_ptr,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_i8_ptr {
    pub ptr: *mut i8,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_array_f64_8_ptr {
    pub ptr: *mut array_f64_8,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_array_f32_16_ptr {
    pub ptr: *mut array_f32_16,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_array_f32_8_ptr {
    pub ptr: *mut array_f32_8,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_array_i32_4_ptr {
    pub ptr: *mut array_i32_4,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_array_i16_16_ptr {
    pub ptr: *mut array_i16_16,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_array_i8_32_ptr {
    pub ptr: *mut array_i8_32,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_array_u8_16_ptr {
    pub ptr: *mut array_u8_16,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_array_u8_32_ptr {
    pub ptr: *mut array_u8_32,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_array_usize_12_ptr {
    pub ptr: *mut array_usize_12,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_array_usize_4_ptr {
    pub ptr: *mut array_usize_4,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_array_usize_8_ptr {
    pub ptr: *mut array_usize_8,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_array_u16_16_ptr {
    pub ptr: *mut array_u16_16,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_list_CopyableAny_ptr {
    pub ptr: *mut list_CopyableAny,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_list_ElementOfImplCorpusType_ptr {
    pub ptr: *mut list_ElementOfImplCorpusType,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_list_i32_ptr {
    pub ptr: *mut list_i32,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_list_tuple_i8_ptr {
    pub ptr: *mut list_tuple_i8,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_fb07 {
    pub ptr: *mut list_db77,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_452a {
    pub ptr: *mut list_tuple_ElementOfImplCorpusType_u8,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_9139 {
    pub ptr: *mut list_6dd3,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_0ca3 {
    pub ptr: *mut list_tuple_string_CopyableAny,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_ab11 {
    pub ptr: *mut list_ff33,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_ef01 {
    pub ptr: *mut list_98dd,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_30b8 {
    pub ptr: *mut list_c7b7,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_bec5 {
    pub ptr: *mut list_c801,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_108b {
    pub ptr: *mut list_tuple_u8_ElementOfImplCorpusType,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_4bae {
    pub ptr: *mut list_24c3,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_map_i32_i32_ptr {
    pub ptr: *mut map_i32_i32,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_optional_ASTNode_ptr {
    pub ptr: *mut optional_ASTNode,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_optional_i32_ptr {
    pub ptr: *mut optional_i32,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_5e27 {
    pub ptr: *mut pair_const_i8_ptr_const_i8_ptr,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_fc3e {
    pub ptr: *mut pair_const_UseCounterFeature_i32,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_8457 {
    pub ptr: *mut pair_HeapObjectHeader_ptr_bool,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_pair_f64_usize_ptr {
    pub ptr: *mut pair_f64_usize,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_47f1 {
    pub ptr: *mut pair_span_const_u8_9d38,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_pair_string_Regexp_ptr_ptr {
    pub ptr: *mut pair_string_Regexp_ptr,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_pair_string_usize_ptr {
    pub ptr: *mut pair_string_usize,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_pair_string_ByteSize_ptr {
    pub ptr: *mut pair_string_ByteSize,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_pair_vector_i32_vector_i32_ptr {
    pub ptr: *mut pair_vector_i32_vector_i32,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_3061 {
    pub ptr: *mut pair_3bd7,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_pair_u32_string_ptr {
    pub ptr: *mut pair_u32_string,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_pair_usize_i32_ptr {
    pub ptr: *mut pair_usize_i32,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_2170 {
    pub ptr: *mut pair_LocationOperand_LocationOperand,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_pair_fn_const_void_ptr_ptr {
    pub ptr: *mut pair_fn_const_void_ptr,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_shared_ptr_ExpectationBase_ptr {
    pub ptr: *mut shared_ptr_ExpectationBase,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___allocation_result_shared_ptr_TestInfo_ptr_2122a {
    pub ptr: *mut __Cr_shared_ptr_TestInfo_32115,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___allocation_result_shared_ptr_TestInfo_ptr_40d76 {
    pub ptr: *mut __Cr_shared_ptr_TestInfo_48e9b,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___allocation_result_shared_ptr_TestInfo_ptr_4b2bf {
    pub ptr: *mut __Cr_shared_ptr_TestInfo_a4087,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___allocation_result_shared_ptr_TestInfo_ptr_fe216 {
    pub ptr: *mut __Cr_shared_ptr_TestInfo_ace03,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___allocation_result_shared_ptr_TestInfo_ptr_8062c {
    pub ptr: *mut __Cr_shared_ptr_TestInfo_e1c50,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___allocation_result_shared_ptr_TestInfo_ptr_5eff8 {
    pub ptr: *mut __Cr_shared_ptr_TestInfo_e090a,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___allocation_result_shared_ptr_TestInfo_ptr_94823 {
    pub ptr: *mut __Cr_shared_ptr_TestInfo_70141,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___allocation_result_shared_ptr_TestInfo_ptr_ea9ec {
    pub ptr: *mut __Cr_shared_ptr_TestInfo_d1edd,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___allocation_result_shared_ptr_TestInfo_ptr_1fd97 {
    pub ptr: *mut __Cr_shared_ptr_TestInfo_dd7a5,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___allocation_result_shared_ptr_TestInfo_ptr_a1f10 {
    pub ptr: *mut __Cr_shared_ptr_TestInfo_292c7,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___allocation_result_shared_ptr_TestInfo_ptr_99c9e {
    pub ptr: *mut __Cr_shared_ptr_TestInfo_b1149,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___allocation_result_shared_ptr_TestInfo_ptr_12373 {
    pub ptr: *mut __Cr_shared_ptr_TestInfo_58c94,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___allocation_result_shared_ptr_TestInfo_ptr_bbfc0 {
    pub ptr: *mut __Cr_shared_ptr_TestInfo_47978,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___allocation_result_shared_ptr_TestInfo_ptr_2cac1 {
    pub ptr: *mut __Cr_shared_ptr_TestInfo_a4fb9,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___allocation_result_shared_ptr_TestInfo_ptr_82a58 {
    pub ptr: *mut __Cr_shared_ptr_TestInfo_8fbc1,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___allocation_result_shared_ptr_TestInfo_ptr_4ec37 {
    pub ptr: *mut __Cr_shared_ptr_TestInfo_acf37,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___allocation_result_shared_ptr_TestInfo_ptr_48c92 {
    pub ptr: *mut __Cr_shared_ptr_TestInfo_e733f,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___allocation_result_shared_ptr_TestInfo_ptr_eee67 {
    pub ptr: *mut __Cr_shared_ptr_TestInfo_906d9,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___allocation_result_shared_ptr_TestInfo_ptr_ddede {
    pub ptr: *mut __Cr_shared_ptr_TestInfo_36875,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___allocation_result_shared_ptr_TestInfo_ptr_8825b {
    pub ptr: *mut __Cr_shared_ptr_TestInfo_ac99e,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___allocation_result_shared_ptr_TestInfo_ptr_8a85a {
    pub ptr: *mut __Cr_shared_ptr_TestInfo_d00de,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___allocation_result_shared_ptr_TestInfo_ptr_a805f {
    pub ptr: *mut __Cr_shared_ptr_TestInfo_03b8b,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___allocation_result_shared_ptr_TestInfo_ptr_b45bf {
    pub ptr: *mut __Cr_shared_ptr_TestInfo_f29e3,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___allocation_result_shared_ptr_TestInfo_ptr_54676 {
    pub ptr: *mut __Cr_shared_ptr_TestInfo_01db1,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___allocation_result_shared_ptr_TestInfo_ptr_d1bf7 {
    pub ptr: *mut __Cr_shared_ptr_TestInfo_26190,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___allocation_result_shared_ptr_TestInfo_ptr_354cb {
    pub ptr: *mut __Cr_shared_ptr_TestInfo_99cfa,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___allocation_result_shared_ptr_TestInfo_ptr_7197a {
    pub ptr: *mut __Cr_shared_ptr_TestInfo_9a36f,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___allocation_result_shared_ptr_TestInfo_ptr_7ceeb {
    pub ptr: *mut __Cr_shared_ptr_TestInfo_89a4d,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___allocation_result_shared_ptr_TestInfo_ptr_91139 {
    pub ptr: *mut __Cr_shared_ptr_TestInfo_22a01,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___allocation_result_shared_ptr_TestInfo_ptr_20457 {
    pub ptr: *mut __Cr_shared_ptr_TestInfo_b693c,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___allocation_result_shared_ptr_TestInfo_ptr_fbd90 {
    pub ptr: *mut __Cr_shared_ptr_TestInfo_42626,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___allocation_result_shared_ptr_TestInfo_ptr_00f3d {
    pub ptr: *mut __Cr_shared_ptr_TestInfo_4a05c,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___allocation_result_shared_ptr_TestInfo_ptr_be538 {
    pub ptr: *mut __Cr_shared_ptr_TestInfo_012c5,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_tuple_bool_ptr {
    pub ptr: *mut tuple_bool,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_tuple_i8_ptr {
    pub ptr: *mut tuple_i8,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_tuple_const_i8_ptr_i32_ptr {
    pub ptr: *mut tuple_const_i8_ptr_i32,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_tuple_f64_ptr {
    pub ptr: *mut tuple_f64,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_c7ff {
    pub ptr: *mut tuple_CopyableAny_7dda,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_49a5 {
    pub ptr: *mut tuple_CopyableAny_aefe,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_02d0 {
    pub ptr: *mut tuple_CopyableAny_CopyableAny,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_tuple_CopyableAny_ptr {
    pub ptr: *mut tuple_CopyableAny,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_eb4d {
    pub ptr: *mut tuple_b38f,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_1a7c {
    pub ptr: *mut tuple_1705,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_68e5 {
    pub ptr: *mut tuple_c20e,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_6217 {
    pub ptr: *mut tuple_5abf,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_5fce {
    pub ptr: *mut tuple_8723,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_4952 {
    pub ptr: *mut tuple_59c5,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_0cc0 {
    pub ptr: *mut tuple_cefd,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_2cd5 {
    pub ptr: *mut tuple_225c,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_9504 {
    pub ptr: *mut tuple_292b,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_c651 {
    pub ptr: *mut tuple_ElementOfImplCorpusType_u8,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_9f24 {
    pub ptr: *mut tuple_ElementOfImplCorpusType,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_96e3 {
    pub ptr: *mut tuple_ASTNode_CopyableAny_CopyableAny,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_tuple_i32_i32_tuple_i32_ptr {
    pub ptr: *mut tuple_i32_i32_tuple_i32,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_tuple_i32_i32_vector_u8_bool_ptr {
    pub ptr: *mut tuple_i32_i32_vector_u8_bool,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_tuple_i32_i32_vector_u8_ptr {
    pub ptr: *mut tuple_i32_i32_vector_u8,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_tuple_i32_ptr {
    pub ptr: *mut tuple_i32,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_tuple_array_i32_4_ptr {
    pub ptr: *mut tuple_array_i32_4,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_tuple_list_CopyableAny_ptr {
    pub ptr: *mut tuple_list_CopyableAny,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_tuple_list_i32_list_i32_ptr {
    pub ptr: *mut tuple_list_i32_list_i32,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_c7bc {
    pub ptr: *mut tuple_fff1,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_a9ed {
    pub ptr: *mut tuple_list_tuple_string_CopyableAny,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_f3e3 {
    pub ptr: *mut tuple_4b37,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_a35f {
    pub ptr: *mut tuple_7018,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_183e {
    pub ptr: *mut tuple_a178,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_9d38 {
    pub ptr: *mut tuple_5bd2,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_4e83 {
    pub ptr: *mut tuple_44cc,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_tuple_string_CopyableAny_ptr {
    pub ptr: *mut tuple_string_CopyableAny,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_tuple_string_string_ptr {
    pub ptr: *mut tuple_string_string,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_tuple_string_ptr {
    pub ptr: *mut tuple_string,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_2531 {
    pub ptr: *mut tuple_8356,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_tuple_tuple_CopyableAny_ptr {
    pub ptr: *mut tuple_tuple_CopyableAny,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_6254 {
    pub ptr: *mut tuple_tuple_ElementOfImplCorpusType,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_bcef {
    pub ptr: *mut tuple_59d1,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_30d8 {
    pub ptr: *mut tuple_07ea,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_677d {
    pub ptr: *mut tuple_e895,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_d4ba {
    pub ptr: *mut tuple_7caf,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_eada {
    pub ptr: *mut tuple_8365,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_b6a4 {
    pub ptr: *mut tuple_d73d,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_6a38 {
    pub ptr: *mut tuple_f893,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_tuple_variant_Flag_Flag_ptr {
    pub ptr: *mut tuple_variant_Flag_Flag,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_tuple_vector_i32_i32_ptr {
    pub ptr: *mut tuple_vector_i32_i32,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_5c17 {
    pub ptr: *mut tuple_u8_ElementOfImplCorpusType,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_tuple_u32_ptr {
    pub ptr: *mut tuple_u32,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_unique_ptr_MutexTestThread_ptr {
    pub ptr: *mut unique_ptr_MutexTestThread,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_unique_ptr_CustomSpaceBase_ptr {
    pub ptr: *mut unique_ptr_CustomSpaceBase,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_unique_ptr_u8_array_ptr {
    pub ptr: *mut unique_ptr_u8_array,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_unique_ptr_u32_ptr {
    pub ptr: *mut unique_ptr_u32,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_unique_ptr_DeserializeThread_ptr {
    pub ptr: *mut unique_ptr_DeserializeThread,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_unique_ptr_MergeThread_ptr {
    pub ptr: *mut unique_ptr_MergeThread,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_unique_ptr_CachedData_ptr {
    pub ptr: *mut unique_ptr_CachedData,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_7845 {
    pub ptr: *mut unique_ptr_ConsumeCodeCacheTask,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_cc3e {
    pub ptr: *mut unique_ptr_ConcurrentAllocationThread,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_b8be {
    pub ptr: *mut unique_ptr_IdentityMapOnClientThread,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_1abd {
    pub ptr: *mut unique_ptr_InfiniteLooperThread,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_1043 {
    pub ptr: *mut unique_ptr_9903,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_d4e2 {
    pub ptr: *mut unique_ptr_SharedFixedArrayAllocationThread,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_9960 {
    pub ptr: *mut unique_ptr_c5fa,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_aefe {
    pub ptr: *mut unique_ptr_SharedMapSpaceAllocationThread,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_696a {
    pub ptr: *mut unique_ptr_SharedOldSpaceAllocationThread,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_eeec {
    pub ptr: *mut unique_ptr_6b6d,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_92dd {
    pub ptr: *mut unique_ptr_c1d7,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_3516 {
    pub ptr: *mut unique_ptr_b3bc,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_32c8 {
    pub ptr: *mut unique_ptr_IsolateAllocatingThread,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_c7e4 {
    pub ptr: *mut variant_i8_ElementOfImplCorpusType,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_4c68 {
    pub ptr: *mut variant_CopyableAny_dc04,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_7fca {
    pub ptr: *mut variant_CopyableAny_f486,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_8487 {
    pub ptr: *mut variant_ede0,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_837c {
    pub ptr: *mut variant_ElementOfImplCorpusType_i32,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_c645 {
    pub ptr: *mut variant_d3fa,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_1460 {
    pub ptr: *mut variant_e1d0,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_5dbc {
    pub ptr: *mut variant_ElementOfImplCorpusType_u32,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_e1ad {
    pub ptr: *mut variant_09ab,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_df81 {
    pub ptr: *mut variant_00fe,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_f831 {
    pub ptr: *mut variant_37e9,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_80a1 {
    pub ptr: *mut variant_1f78,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_variant_Flag_Flag_ptr {
    pub ptr: *mut variant_Flag_Flag,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_vector_LastEdgeAndCounter_ptr {
    pub ptr: *mut vector_LastEdgeAndCounter,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_vector_bool_ptr {
    pub ptr: *mut vector_bool,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_vector_Edge_ptr {
    pub ptr: *mut vector_Edge,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_Matcher_i32_ref_ptr {
    pub ptr: *mut Matcher_i32_ref,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_6b0b {
    pub ptr: *mut Matcher_f37d,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_Matcher_string_ref_ptr {
    pub ptr: *mut Matcher_string_ref,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_Matcher_u8_ref_ptr {
    pub ptr: *mut Matcher_u8_ref,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_Matcher_u32_ref_ptr {
    pub ptr: *mut Matcher_u32_ref,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_Matcher_u16_ref_ptr {
    pub ptr: *mut Matcher_u16_ref,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_Matcher_TryAbortResult_ref_ptr {
    pub ptr: *mut Matcher_TryAbortResult_ref,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_Matcher_BasicBlock_ptr_ref_ptr {
    pub ptr: *mut Matcher_BasicBlock_ptr_ref,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_Matcher_Node_ptr_ptr {
    pub ptr: *mut Matcher_Node_ptr,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_Matcher_Node_ptr_ref_ptr {
    pub ptr: *mut Matcher_Node_ptr_ref,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___allocation_result_InstantiationInfo_ptr_da9fa {
    pub ptr: *mut ParameterizedTestSuiteInfo_RandomNumberGeneratorTest_InstantiationInfo,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___allocation_result_InstantiationInfo_ptr_a419e {
    pub ptr: *mut ParameterizedTestSuiteInfo_d072_InstantiationInfo,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___allocation_result_InstantiationInfo_ptr_c473e {
    pub ptr: *mut ParameterizedTestSuiteInfo_ExperimentalFlagImplicationTest_InstantiationInfo,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___allocation_result_InstantiationInfo_ptr_6c4e9 {
    pub ptr: *mut ParameterizedTestSuiteInfo_MicrotaskQueueTest_InstantiationInfo,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___allocation_result_InstantiationInfo_ptr_c28cb {
    pub ptr: *mut ParameterizedTestSuiteInfo_SlotConstraintTest_InstantiationInfo,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___allocation_result_InstantiationInfo_ptr_6bd46 {
    pub ptr: *mut ParameterizedTestSuiteInfo_CommonSharedOperatorTest_InstantiationInfo,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___allocation_result_InstantiationInfo_ptr_21bda {
    pub ptr: *mut ParameterizedTestSuiteInfo_JSSharedOperatorTest_InstantiationInfo,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___allocation_result_InstantiationInfo_ptr_b021b {
    pub ptr: *mut ParameterizedTestSuiteInfo_MachineLoadOperatorTest_InstantiationInfo,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___allocation_result_InstantiationInfo_ptr_10e5c {
    pub ptr: *mut ParameterizedTestSuiteInfo_MachineStoreOperatorTest_InstantiationInfo,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___allocation_result_InstantiationInfo_ptr_7f8e3 {
    pub ptr: *mut ParameterizedTestSuiteInfo_9591_InstantiationInfo,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___allocation_result_InstantiationInfo_ptr_a5ada {
    pub ptr: *mut ParameterizedTestSuiteInfo_SimplifiedPureOperatorTest_InstantiationInfo,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___allocation_result_InstantiationInfo_ptr_4834e {
    pub ptr: *mut ParameterizedTestSuiteInfo_cc61_InstantiationInfo,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___allocation_result_InstantiationInfo_ptr_4572b {
    pub ptr: *mut ParameterizedTestSuiteInfo_1ec9_InstantiationInfo,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___allocation_result_InstantiationInfo_ptr_be879 {
    pub ptr: *mut ParameterizedTestSuiteInfo_f291_InstantiationInfo,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___allocation_result_InstantiationInfo_ptr_17527 {
    pub ptr: *mut ParameterizedTestSuiteInfo_d5b8_InstantiationInfo,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___allocation_result_InstantiationInfo_ptr_b9a74 {
    pub ptr: *mut ParameterizedTestSuiteInfo_e542_InstantiationInfo,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___allocation_result_InstantiationInfo_ptr_3fde9 {
    pub ptr: *mut ParameterizedTestSuiteInfo_6b70_InstantiationInfo,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___allocation_result_InstantiationInfo_ptr_e587e {
    pub ptr: *mut ParameterizedTestSuiteInfo_a031_InstantiationInfo,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___allocation_result_InstantiationInfo_ptr_a7f45 {
    pub ptr: *mut ParameterizedTestSuiteInfo_35d5_InstantiationInfo,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___allocation_result_InstantiationInfo_ptr_1432a {
    pub ptr: *mut ParameterizedTestSuiteInfo_86e2_InstantiationInfo,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___allocation_result_InstantiationInfo_ptr_115fb {
    pub ptr: *mut ParameterizedTestSuiteInfo_ab71_InstantiationInfo,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___allocation_result_InstantiationInfo_ptr_40805 {
    pub ptr: *mut ParameterizedTestSuiteInfo_6818_InstantiationInfo,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___allocation_result_InstantiationInfo_ptr_91dbd {
    pub ptr: *mut ParameterizedTestSuiteInfo_ee71_InstantiationInfo,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___allocation_result_InstantiationInfo_ptr_0bcae {
    pub ptr: *mut ParameterizedTestSuiteInfo_BytecodeGeneratorTest_InstantiationInfo,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___allocation_result_InstantiationInfo_ptr_39518 {
    pub ptr: *mut ParameterizedTestSuiteInfo_SourcePositionTest_InstantiationInfo,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___allocation_result_InstantiationInfo_ptr_74313 {
    pub ptr: *mut ParameterizedTestSuiteInfo_9090_InstantiationInfo,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___allocation_result_InstantiationInfo_ptr_d38cc {
    pub ptr: *mut ParameterizedTestSuiteInfo_e22d_InstantiationInfo,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___allocation_result_InstantiationInfo_ptr_0f3c9 {
    pub ptr: *mut ParameterizedTestSuiteInfo_8d2e_InstantiationInfo,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___allocation_result_InstantiationInfo_ptr_431e4 {
    pub ptr: *mut ParameterizedTestSuiteInfo_03b1_InstantiationInfo,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___allocation_result_InstantiationInfo_ptr_d1aec {
    pub ptr: *mut ParameterizedTestSuiteInfo_FunctionBodyDecoderTestTable64_InstantiationInfo,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___allocation_result_InstantiationInfo_ptr_a7fbe {
    pub ptr: *mut ParameterizedTestSuiteInfo_b4c7_InstantiationInfo,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___allocation_result_InstantiationInfo_ptr_911a5 {
    pub ptr: *mut ParameterizedTestSuiteInfo_TrapHandlerTest_InstantiationInfo,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___allocation_result_InstantiationInfo_ptr_a3aff {
    pub ptr: *mut ParameterizedTestSuiteInfo_WasmUseCounterTest_InstantiationInfo,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_63da {
    pub ptr: *mut *mut ParameterizedTestSuiteInfoBase,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_DefaultExportKind_ptr {
    pub ptr: *mut DefaultExportKind,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_DriverActionKind_ptr {
    pub ptr: *mut DriverActionKind,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_DriverActionSpec_ptr {
    pub ptr: *mut DriverActionSpec,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_EdgeKind_ptr {
    pub ptr: *mut EdgeKind,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_EdgeSpec_ptr {
    pub ptr: *mut EdgeSpec,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_OpKind_ptr {
    pub ptr: *mut OpKind,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_SourceModuleSpec_ptr {
    pub ptr: *mut SourceModuleSpec,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_StmtSpec_ptr {
    pub ptr: *mut StmtSpec,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_SyntheticModuleKind_ptr {
    pub ptr: *mut SyntheticModuleKind,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_ThenSettleKind_ptr {
    pub ptr: *mut ThenSettleKind,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_WrapperKind_ptr {
    pub ptr: *mut WrapperKind,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_Global_Function_ptr {
    pub ptr: *mut Global_Function,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_Global_Module_ptr {
    pub ptr: *mut Global_Module,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_Isolate_ptr_ptr {
    pub ptr: *mut *mut Isolate,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_Local_String__ptr {
    pub ptr: *mut Local_String_,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_TracedReference_Object_ptr {
    pub ptr: *mut TracedReference_Object,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_SharedFlag_ptr {
    pub ptr: *mut SharedFlag,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_ThreadId_ptr {
    pub ptr: *mut ThreadId,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_TestClass1_ptr {
    pub ptr: *mut TestClass1,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_Location_ptr {
    pub ptr: *mut Location,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_ScopeType_ptr {
    pub ptr: *mut ScopeIterator_ScopeType,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_ObjectRequest_ptr {
    pub ptr: *mut InnerPointerResolutionTest_ObjectRequest,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_SnapshotScopeId_ptr {
    pub ptr: *mut SnapshotScopeId,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___allocation_result_SnapshotSourceScopeData_ptr_ptr_52660 {
    pub ptr: *mut *mut SnapshotSourceScopeData,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_SnapshotSourceScopeData_ptr {
    pub ptr: *mut SnapshotSourceScopeData,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_TracedReferenceWrapper_ptr_ptr {
    pub ptr: *mut *mut TracedReferenceWrapper,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_VariableDefinition_ptr {
    pub ptr: *mut VariableDefinition,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___allocation_result_Chunk_ptr_2fb08 {
    pub ptr: *mut Collector_i32_Chunk,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_a412 {
    pub ptr: *mut DirectHandleUnchecked_HeapNumber,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_e5de {
    pub ptr: *mut DirectHandleUnchecked_JSObject,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_FeedbackSlot_ptr {
    pub ptr: *mut FeedbackSlot,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_FlagAndName_ptr {
    pub ptr: *mut FlagAndName,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_Handle_FixedArray_ptr {
    pub ptr: *mut Handle_FixedArray,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_Handle_HeapNumber_ptr {
    pub ptr: *mut Handle_HeapNumber,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_Handle_JSArray_ptr {
    pub ptr: *mut Handle_JSArray,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_Handle_Map_ptr {
    pub ptr: *mut Handle_Map,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_Handle_String__ptr {
    pub ptr: *mut Handle_String_,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_Handle_WasmExportedFunction_ptr {
    pub ptr: *mut Handle_WasmExportedFunction,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_LocalUnchecked_FixedArray_ptr {
    pub ptr: *mut LocalUnchecked_FixedArray,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_MicrotaskQueueTestConfig_ptr {
    pub ptr: *mut MicrotaskQueueTestConfig,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_ParkedThread_ptr_ptr {
    pub ptr: *mut *mut ParkedThread,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_PositionTableEntry_ptr {
    pub ptr: *mut PositionTableEntry,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_PropertyDetails_ptr {
    pub ptr: *mut PropertyDetails,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_Register_ptr {
    pub ptr: *mut Register,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_RunningThread_ptr_ptr {
    pub ptr: *mut *mut RunningThread,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_FunctionId_ptr {
    pub ptr: *mut Runtime_FunctionId,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_Segment_ptr_ptr {
    pub ptr: *mut *mut Segment,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_SegmentBase_ptr {
    pub ptr: *mut SegmentedTableBase_SegmentBase,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_Tagged_FixedArray_ptr {
    pub ptr: *mut Tagged_FixedArray,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___allocation_result_Value_ptr_03297 {
    pub ptr: *mut Token_Value,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_WasmCodePointer_ptr {
    pub ptr: *mut WasmCodePointer,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_XMMRegister_ptr {
    pub ptr: *mut XMMRegister,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_ParameterType_ptr {
    pub ptr: *mut ParameterType,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_AllocatedOperand_ptr {
    pub ptr: *mut AllocatedOperand,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_ConstantOperand_ptr {
    pub ptr: *mut ConstantOperand,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_ElementAccess_ptr {
    pub ptr: *mut ElementAccess,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_FeedbackSource_ptr {
    pub ptr: *mut FeedbackSource,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_FrameStateDescriptor_ptr_ptr_ptr {
    pub ptr: *mut *mut *mut FrameStateDescriptor,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_Instruction_ptr_ptr_ptr {
    pub ptr: *mut *mut *mut Instruction,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_InstructionOperand_ptr {
    pub ptr: *mut InstructionOperand,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_BlockCompletion_ptr {
    pub ptr: *mut InstructionSequenceTest_BlockCompletion,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_LoopData_ptr {
    pub ptr: *mut InstructionSequenceTest_LoopData,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_PersistentMap_i32_i32_ptr {
    pub ptr: *mut PersistentMap_i32_i32,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_WriteBarrierKind_ptr {
    pub ptr: *mut WriteBarrierKind,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___allocation_result_SharedOperator_ptr_e62bb {
    pub ptr: *mut SharedOperator,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___allocation_result_SharedOperator_ptr_da1a7 {
    pub ptr: *mut crate::test_::unittests::compiler::js_operator_unittest::SharedOperator,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_PureOperator_ptr {
    pub ptr: *mut PureOperator,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_BinaryOperation_ptr {
    pub ptr: *mut BinaryOperation,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_LoadWithToInt64Extension_ptr {
    pub ptr: *mut LoadWithToInt64Extension,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_MachInst2_ptr {
    pub ptr: *mut MachInst2,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_MemoryAccess_ptr {
    pub ptr: *mut MemoryAccess,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_AddOrSub128_ptr {
    pub ptr: *mut AddOrSub128,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_ArchShuffle_ptr {
    pub ptr: *mut ArchShuffle,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_Block_ptr_ptr {
    pub ptr: *mut *mut crate::src::compiler::turboshaft::graph::Block,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_BoundedLoop_ptr {
    pub ptr: *mut BoundedLoop,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_BoundedPartialLoop_ptr {
    pub ptr: *mut BoundedPartialLoop,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_Float32Type_ptr {
    pub ptr: *mut Float32Type,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_Float64Type_ptr {
    pub ptr: *mut Float64Type,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_OverflowBinopOp_ptr {
    pub ptr: *mut OverflowBinopOp,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_ShuffleWithZeroInput_ptr {
    pub ptr: *mut ShuffleWithZeroInput,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___allocation_result_SnapshotData_ptr_ptr_d7ff2 {
    pub ptr: *mut *mut SnapshotTable_bool_KeyData_SnapshotData,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___allocation_result_SnapshotData_ptr_ptr_e6ac0 {
    pub ptr: *mut *mut SnapshotTable_i32_Data_SnapshotData,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___allocation_result_SnapshotData_ptr_ptr_aa4e4 {
    pub ptr: *mut *mut SnapshotTable_i32_SnapshotData,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_0a4f {
    pub ptr: *mut *mut SnapshotTableEntry_bool_KeyData,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_7992 {
    pub ptr: *mut *mut SnapshotTableEntry_i32_Data,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_58ec {
    pub ptr: *mut *mut SnapshotTableEntry_i32_NoKeyData,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_SwizzleConstants_ptr {
    pub ptr: *mut SwizzleConstants,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_Word32Type_ptr {
    pub ptr: *mut Word32Type,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_Word64Type_ptr {
    pub ptr: *mut Word64Type,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_RegisterTransfer_ptr {
    pub ptr: *mut BytecodeRegisterOptimizerTest_RegisterTransfer,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_GoldenCase_ptr {
    pub ptr: *mut GoldenCase,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_TestCaseData_ptr {
    pub ptr: *mut TestCaseData,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_StackEntry_ptr {
    pub ptr: *mut HAMT_i32_i32_Iterator__StackEntry,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_Flag_ptr {
    pub ptr: *mut Flag,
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
pub struct __allocation_result_InternalFieldData_ptr_ptr {
    pub ptr: *mut *mut InternalFieldData,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_OneByteResource_ptr_ptr {
    pub ptr: *mut *mut OneByteResource,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_TwoByteResource_ptr_ptr {
    pub ptr: *mut *mut TwoByteResource,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_BreakPoint_ptr {
    pub ptr: *mut BreakHandler_BreakPoint,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_BreakpointValues_ptr {
    pub ptr: *mut CollectValuesBreakHandler_BreakpointValues,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_DebugSideTableEntry_ptr {
    pub ptr: *mut DebugSideTableEntry,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_AddressType_ptr {
    pub ptr: *mut AddressType,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_CompileType_ptr {
    pub ptr: *mut CompileType,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_FuzzBinopOp_ptr {
    pub ptr: *mut FuzzBinopOp,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_FuzzExtMulPairwiseTree_ptr {
    pub ptr: *mut FuzzExtMulPairwiseTree,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_GenericKind_ptr {
    pub ptr: *mut GenericKind,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_Nullability_ptr {
    pub ptr: *mut Nullability,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_TrapHandlerStyle_ptr {
    pub ptr: *mut TrapHandlerStyle,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_WasmCodeRange_ptr {
    pub ptr: *mut WasmCodeRange,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_WasmOpcode_ptr {
    pub ptr: *mut WasmOpcode,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_WasmValue_ptr {
    pub ptr: *mut WasmValue,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_FieldType_ptr {
    pub ptr: *mut FieldType,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_Module_ptr {
    pub ptr: *mut Module,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_RecursionGroup_ptr {
    pub ptr: *mut RecursionGroup,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_SubType_ptr {
    pub ptr: *mut SubType,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_ValType_ptr {
    pub ptr: *mut ValType,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_WasmModuleCompiled_ptr {
    pub ptr: *mut WasmModuleCompiled,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_WasmModuleDecoded_ptr {
    pub ptr: *mut WasmModuleDecoded,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_WasmModuleInstantiated_ptr {
    pub ptr: *mut WasmModuleInstantiated,
    pub count: usize,
}

impl __Cr___allocation_result_Chunk_ptr_dc4cc {
    #[inline]
    pub unsafe fn new(__ptr: *mut ChunkSource_Chunk, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_GenerationLimit_ptr {
    #[inline]
    pub unsafe fn new(
        __ptr: *mut Heap_GenerationSizesFromHeapSize_Test_TestBody_GenerationLimit,
        __count: usize,
    ) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __Cr___allocation_result_Value_ptr_0166d {
    #[inline]
    pub unsafe fn new(__ptr: *mut Value, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_LastEdgeAndCounter_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut RegexpDFA_FindPathWithinLengthDFS_LastEdgeAndCounter, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_OldLimit_ptr {
    #[inline]
    pub unsafe fn new(
        __ptr: *mut HeapTest_ExpectedGenerationLimitsForPhysicalMemory_Test_TestBody_OldLimit,
        __count: usize,
    ) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __Cr___allocation_result_TestCase_ptr_7e3f0 {
    #[inline]
    pub unsafe fn new(__ptr: *mut EncodeDecodeString8Test_ErrorCases_Test_TestBody_TestCase, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __Cr___allocation_result_TestCase_ptr_657ef {
    #[inline]
    pub unsafe fn new(__ptr: *mut EncodeDecodeString16Test_ErrorCases_Test_TestBody_TestCase, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __Cr___allocation_result_TestCase_ptr_74c34 {
    #[inline]
    pub unsafe fn new(__ptr: *mut EncodeDecodeBinaryTest_ErrorCases_Test_TestBody_TestCase, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __Cr___allocation_result_TestCase_ptr_0663a {
    #[inline]
    pub unsafe fn new(
        __ptr: *mut EncodeDecodeInt32Test_DecodeErrorCases_Test_TestBody_TestCase,
        __count: usize,
    ) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_Wrapped_ptr {
    #[inline]
    pub unsafe fn new(
        __ptr: *mut StrongRootAllocatorTest_VectorOfStructNotRetained_Test_TestBody_Wrapped,
        __count: usize,
    ) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_YoungLimit_ptr {
    #[inline]
    pub unsafe fn new(
        __ptr: *mut HeapTest_ExpectedGenerationLimitsForPhysicalMemory_Test_TestBody_YoungLimit,
        __count: usize,
    ) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_AnyInvocable_fn_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut absl_AnyInvocable_fn_1c00c, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_string_ptr_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut *const string, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_6ab7 {
    #[inline]
    pub unsafe fn new(__ptr: *mut *const MatcherDescriberInterface, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_TestInfo_ptr_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut *const TestInfo, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __Cr___allocation_result_SnapshotSourceScopeData_ptr_ptr_99741 {
    #[inline]
    pub unsafe fn new(__ptr: *mut *const SnapshotSourceScopeData, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_HeapGraphEdge_ptr_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut *const HeapGraphEdge, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_Operator_ptr_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut *const Operator, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_SubType_ptr_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut *const SubType, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_void_ptr_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut *const rt::c_void, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_CustomSpaceIndex_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut CustomSpaceIndex, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_Block_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut Block, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_Allocation_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut TestAllocationSampler_Allocation, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_a3f8 {
    #[inline]
    pub unsafe fn new(__ptr: *mut BasicCrossThreadPersistent_GCed_69a7, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_8599 {
    #[inline]
    pub unsafe fn new(__ptr: *mut BasicCrossThreadPersistent_GCed_e4e9, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_2d44 {
    #[inline]
    pub unsafe fn new(__ptr: *mut BasicMember_GCed_50b4, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_2789 {
    #[inline]
    pub unsafe fn new(__ptr: *mut internal_BasicPersistent_GCed_StrongPersistentPolicy_cfae4, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_6187 {
    #[inline]
    pub unsafe fn new(__ptr: *mut internal_BasicPersistent_GCed_WeakPersistentPolicy_648e9, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_3a71 {
    #[inline]
    pub unsafe fn new(__ptr: *mut BasicPersistent_GCed_131072_161b, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_393b {
    #[inline]
    pub unsafe fn new(__ptr: *mut BasicPersistent_GCed_240_StrongPersistentPolicy, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_42c5 {
    #[inline]
    pub unsafe fn new(__ptr: *mut BasicPersistent_GCed_8_StrongPersistentPolicy, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_9c32 {
    #[inline]
    pub unsafe fn new(__ptr: *mut BasicPersistent_EphemeronKey_9f7d, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_HeapObjectHeader_ptr_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut *mut HeapObjectHeader, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_CopyableAny_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut CopyableAny, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_DictionaryEntry_string_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut DictionaryEntry_string, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_DictionaryEntry_vector_i32_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut DictionaryEntry_vector_i32, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_DictionaryEntry_vector_u8_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut DictionaryEntry_vector_u8, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_DictionaryEntry_vector_u16_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut DictionaryEntry_vector_u16, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_ElementOfImplCorpusType_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut ElementOfImplCorpusType, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_FilePathAndData_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut FilePathAndData, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_FuzzTest_ptr_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut *mut FuzzTest, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_Input_ptr_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut *mut FuzzTestFuzzerImpl_Input, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_Input_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut FuzzTestFuzzerImpl_Input, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_Edge_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut RegexpDFA_Edge, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_State_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut RegexpDFA_State, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_StateTransition_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut RegexpDFA_State_StateTransition, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_ASTNode_ptr_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut *mut ASTNode, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_ASTNode_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut ASTNode, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_IRObject_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut IRObject, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_State_ptr_ptr_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut *mut *mut DFA_State, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_Frame_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut Frame, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_Thread_ptr_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut *mut NFA_Thread, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_Prefilter_ptr_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut *mut Prefilter, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_Entry_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut PrefilterTree_Entry, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_Inst_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut Prog_Inst, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_RE2_ptr_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut *mut RE2, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_Regexp_ptr_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut *mut Regexp, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_RuneRange_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut RuneRange, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_Splice_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut Splice, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_WalkState_bool_ptr_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut *mut WalkState_bool, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_WalkState_i32_ptr_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut *mut WalkState_i32, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_WalkState_Frag_ptr_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut *mut WalkState_Frag, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_WalkState_Info_ptr_ptr_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut *mut WalkState_Info_ptr, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_WalkState_Regexp_ptr_ptr_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut *mut WalkState_Regexp_ptr, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_i8_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut i8, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_array_f64_8_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut array_f64_8, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_array_f32_16_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut array_f32_16, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_array_f32_8_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut array_f32_8, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_array_i32_4_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut array_i32_4, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_array_i16_16_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut array_i16_16, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_array_i8_32_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut array_i8_32, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_array_u8_16_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut array_u8_16, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_array_u8_32_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut array_u8_32, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_array_usize_12_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut array_usize_12, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_array_usize_4_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut array_usize_4, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_array_usize_8_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut array_usize_8, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_array_u16_16_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut array_u16_16, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_list_CopyableAny_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut list_CopyableAny, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_list_ElementOfImplCorpusType_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut list_ElementOfImplCorpusType, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_list_i32_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut list_i32, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_list_tuple_i8_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut list_tuple_i8, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_fb07 {
    #[inline]
    pub unsafe fn new(__ptr: *mut list_db77, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_452a {
    #[inline]
    pub unsafe fn new(__ptr: *mut list_tuple_ElementOfImplCorpusType_u8, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_9139 {
    #[inline]
    pub unsafe fn new(__ptr: *mut list_6dd3, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_0ca3 {
    #[inline]
    pub unsafe fn new(__ptr: *mut list_tuple_string_CopyableAny, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_ab11 {
    #[inline]
    pub unsafe fn new(__ptr: *mut list_ff33, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_ef01 {
    #[inline]
    pub unsafe fn new(__ptr: *mut list_98dd, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_30b8 {
    #[inline]
    pub unsafe fn new(__ptr: *mut list_c7b7, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_bec5 {
    #[inline]
    pub unsafe fn new(__ptr: *mut list_c801, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_108b {
    #[inline]
    pub unsafe fn new(__ptr: *mut list_tuple_u8_ElementOfImplCorpusType, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_4bae {
    #[inline]
    pub unsafe fn new(__ptr: *mut list_24c3, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_map_i32_i32_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut map_i32_i32, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_optional_ASTNode_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut optional_ASTNode, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_optional_i32_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut optional_i32, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_5e27 {
    #[inline]
    pub unsafe fn new(__ptr: *mut pair_const_i8_ptr_const_i8_ptr, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_fc3e {
    #[inline]
    pub unsafe fn new(__ptr: *mut pair_const_UseCounterFeature_i32, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_8457 {
    #[inline]
    pub unsafe fn new(__ptr: *mut pair_HeapObjectHeader_ptr_bool, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_pair_f64_usize_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut pair_f64_usize, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_47f1 {
    #[inline]
    pub unsafe fn new(__ptr: *mut pair_span_const_u8_9d38, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_pair_string_Regexp_ptr_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut pair_string_Regexp_ptr, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_pair_string_usize_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut pair_string_usize, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_pair_string_ByteSize_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut pair_string_ByteSize, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_pair_vector_i32_vector_i32_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut pair_vector_i32_vector_i32, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_3061 {
    #[inline]
    pub unsafe fn new(__ptr: *mut pair_3bd7, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_pair_u32_string_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut pair_u32_string, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_pair_usize_i32_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut pair_usize_i32, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_2170 {
    #[inline]
    pub unsafe fn new(__ptr: *mut pair_LocationOperand_LocationOperand, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_pair_fn_const_void_ptr_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut pair_fn_const_void_ptr, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_shared_ptr_ExpectationBase_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut shared_ptr_ExpectationBase, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __Cr___allocation_result_shared_ptr_TestInfo_ptr_2122a {
    #[inline]
    pub unsafe fn new(__ptr: *mut __Cr_shared_ptr_TestInfo_32115, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __Cr___allocation_result_shared_ptr_TestInfo_ptr_40d76 {
    #[inline]
    pub unsafe fn new(__ptr: *mut __Cr_shared_ptr_TestInfo_48e9b, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __Cr___allocation_result_shared_ptr_TestInfo_ptr_4b2bf {
    #[inline]
    pub unsafe fn new(__ptr: *mut __Cr_shared_ptr_TestInfo_a4087, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __Cr___allocation_result_shared_ptr_TestInfo_ptr_fe216 {
    #[inline]
    pub unsafe fn new(__ptr: *mut __Cr_shared_ptr_TestInfo_ace03, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __Cr___allocation_result_shared_ptr_TestInfo_ptr_8062c {
    #[inline]
    pub unsafe fn new(__ptr: *mut __Cr_shared_ptr_TestInfo_e1c50, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __Cr___allocation_result_shared_ptr_TestInfo_ptr_5eff8 {
    #[inline]
    pub unsafe fn new(__ptr: *mut __Cr_shared_ptr_TestInfo_e090a, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __Cr___allocation_result_shared_ptr_TestInfo_ptr_94823 {
    #[inline]
    pub unsafe fn new(__ptr: *mut __Cr_shared_ptr_TestInfo_70141, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __Cr___allocation_result_shared_ptr_TestInfo_ptr_ea9ec {
    #[inline]
    pub unsafe fn new(__ptr: *mut __Cr_shared_ptr_TestInfo_d1edd, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __Cr___allocation_result_shared_ptr_TestInfo_ptr_1fd97 {
    #[inline]
    pub unsafe fn new(__ptr: *mut __Cr_shared_ptr_TestInfo_dd7a5, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __Cr___allocation_result_shared_ptr_TestInfo_ptr_a1f10 {
    #[inline]
    pub unsafe fn new(__ptr: *mut __Cr_shared_ptr_TestInfo_292c7, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __Cr___allocation_result_shared_ptr_TestInfo_ptr_99c9e {
    #[inline]
    pub unsafe fn new(__ptr: *mut __Cr_shared_ptr_TestInfo_b1149, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __Cr___allocation_result_shared_ptr_TestInfo_ptr_12373 {
    #[inline]
    pub unsafe fn new(__ptr: *mut __Cr_shared_ptr_TestInfo_58c94, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __Cr___allocation_result_shared_ptr_TestInfo_ptr_bbfc0 {
    #[inline]
    pub unsafe fn new(__ptr: *mut __Cr_shared_ptr_TestInfo_47978, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __Cr___allocation_result_shared_ptr_TestInfo_ptr_2cac1 {
    #[inline]
    pub unsafe fn new(__ptr: *mut __Cr_shared_ptr_TestInfo_a4fb9, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __Cr___allocation_result_shared_ptr_TestInfo_ptr_82a58 {
    #[inline]
    pub unsafe fn new(__ptr: *mut __Cr_shared_ptr_TestInfo_8fbc1, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __Cr___allocation_result_shared_ptr_TestInfo_ptr_4ec37 {
    #[inline]
    pub unsafe fn new(__ptr: *mut __Cr_shared_ptr_TestInfo_acf37, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __Cr___allocation_result_shared_ptr_TestInfo_ptr_48c92 {
    #[inline]
    pub unsafe fn new(__ptr: *mut __Cr_shared_ptr_TestInfo_e733f, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __Cr___allocation_result_shared_ptr_TestInfo_ptr_eee67 {
    #[inline]
    pub unsafe fn new(__ptr: *mut __Cr_shared_ptr_TestInfo_906d9, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __Cr___allocation_result_shared_ptr_TestInfo_ptr_ddede {
    #[inline]
    pub unsafe fn new(__ptr: *mut __Cr_shared_ptr_TestInfo_36875, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __Cr___allocation_result_shared_ptr_TestInfo_ptr_8825b {
    #[inline]
    pub unsafe fn new(__ptr: *mut __Cr_shared_ptr_TestInfo_ac99e, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __Cr___allocation_result_shared_ptr_TestInfo_ptr_8a85a {
    #[inline]
    pub unsafe fn new(__ptr: *mut __Cr_shared_ptr_TestInfo_d00de, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __Cr___allocation_result_shared_ptr_TestInfo_ptr_a805f {
    #[inline]
    pub unsafe fn new(__ptr: *mut __Cr_shared_ptr_TestInfo_03b8b, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __Cr___allocation_result_shared_ptr_TestInfo_ptr_b45bf {
    #[inline]
    pub unsafe fn new(__ptr: *mut __Cr_shared_ptr_TestInfo_f29e3, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __Cr___allocation_result_shared_ptr_TestInfo_ptr_54676 {
    #[inline]
    pub unsafe fn new(__ptr: *mut __Cr_shared_ptr_TestInfo_01db1, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __Cr___allocation_result_shared_ptr_TestInfo_ptr_d1bf7 {
    #[inline]
    pub unsafe fn new(__ptr: *mut __Cr_shared_ptr_TestInfo_26190, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __Cr___allocation_result_shared_ptr_TestInfo_ptr_354cb {
    #[inline]
    pub unsafe fn new(__ptr: *mut __Cr_shared_ptr_TestInfo_99cfa, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __Cr___allocation_result_shared_ptr_TestInfo_ptr_7197a {
    #[inline]
    pub unsafe fn new(__ptr: *mut __Cr_shared_ptr_TestInfo_9a36f, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __Cr___allocation_result_shared_ptr_TestInfo_ptr_7ceeb {
    #[inline]
    pub unsafe fn new(__ptr: *mut __Cr_shared_ptr_TestInfo_89a4d, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __Cr___allocation_result_shared_ptr_TestInfo_ptr_91139 {
    #[inline]
    pub unsafe fn new(__ptr: *mut __Cr_shared_ptr_TestInfo_22a01, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __Cr___allocation_result_shared_ptr_TestInfo_ptr_20457 {
    #[inline]
    pub unsafe fn new(__ptr: *mut __Cr_shared_ptr_TestInfo_b693c, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __Cr___allocation_result_shared_ptr_TestInfo_ptr_fbd90 {
    #[inline]
    pub unsafe fn new(__ptr: *mut __Cr_shared_ptr_TestInfo_42626, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __Cr___allocation_result_shared_ptr_TestInfo_ptr_00f3d {
    #[inline]
    pub unsafe fn new(__ptr: *mut __Cr_shared_ptr_TestInfo_4a05c, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __Cr___allocation_result_shared_ptr_TestInfo_ptr_be538 {
    #[inline]
    pub unsafe fn new(__ptr: *mut __Cr_shared_ptr_TestInfo_012c5, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_tuple_bool_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut tuple_bool, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_tuple_i8_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut tuple_i8, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_tuple_const_i8_ptr_i32_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut tuple_const_i8_ptr_i32, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_tuple_f64_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut tuple_f64, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_c7ff {
    #[inline]
    pub unsafe fn new(__ptr: *mut tuple_CopyableAny_7dda, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_49a5 {
    #[inline]
    pub unsafe fn new(__ptr: *mut tuple_CopyableAny_aefe, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_02d0 {
    #[inline]
    pub unsafe fn new(__ptr: *mut tuple_CopyableAny_CopyableAny, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_tuple_CopyableAny_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut tuple_CopyableAny, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_eb4d {
    #[inline]
    pub unsafe fn new(__ptr: *mut tuple_b38f, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_1a7c {
    #[inline]
    pub unsafe fn new(__ptr: *mut tuple_1705, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_68e5 {
    #[inline]
    pub unsafe fn new(__ptr: *mut tuple_c20e, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_6217 {
    #[inline]
    pub unsafe fn new(__ptr: *mut tuple_5abf, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_5fce {
    #[inline]
    pub unsafe fn new(__ptr: *mut tuple_8723, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_4952 {
    #[inline]
    pub unsafe fn new(__ptr: *mut tuple_59c5, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_0cc0 {
    #[inline]
    pub unsafe fn new(__ptr: *mut tuple_cefd, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_2cd5 {
    #[inline]
    pub unsafe fn new(__ptr: *mut tuple_225c, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_9504 {
    #[inline]
    pub unsafe fn new(__ptr: *mut tuple_292b, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_c651 {
    #[inline]
    pub unsafe fn new(__ptr: *mut tuple_ElementOfImplCorpusType_u8, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_9f24 {
    #[inline]
    pub unsafe fn new(__ptr: *mut tuple_ElementOfImplCorpusType, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_96e3 {
    #[inline]
    pub unsafe fn new(__ptr: *mut tuple_ASTNode_CopyableAny_CopyableAny, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_tuple_i32_i32_tuple_i32_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut tuple_i32_i32_tuple_i32, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_tuple_i32_i32_vector_u8_bool_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut tuple_i32_i32_vector_u8_bool, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_tuple_i32_i32_vector_u8_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut tuple_i32_i32_vector_u8, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_tuple_i32_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut tuple_i32, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_tuple_array_i32_4_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut tuple_array_i32_4, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_tuple_list_CopyableAny_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut tuple_list_CopyableAny, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_tuple_list_i32_list_i32_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut tuple_list_i32_list_i32, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_c7bc {
    #[inline]
    pub unsafe fn new(__ptr: *mut tuple_fff1, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_a9ed {
    #[inline]
    pub unsafe fn new(__ptr: *mut tuple_list_tuple_string_CopyableAny, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_f3e3 {
    #[inline]
    pub unsafe fn new(__ptr: *mut tuple_4b37, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_a35f {
    #[inline]
    pub unsafe fn new(__ptr: *mut tuple_7018, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_183e {
    #[inline]
    pub unsafe fn new(__ptr: *mut tuple_a178, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_9d38 {
    #[inline]
    pub unsafe fn new(__ptr: *mut tuple_5bd2, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_4e83 {
    #[inline]
    pub unsafe fn new(__ptr: *mut tuple_44cc, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_tuple_string_CopyableAny_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut tuple_string_CopyableAny, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_tuple_string_string_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut tuple_string_string, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_tuple_string_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut tuple_string, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_2531 {
    #[inline]
    pub unsafe fn new(__ptr: *mut tuple_8356, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_tuple_tuple_CopyableAny_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut tuple_tuple_CopyableAny, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_6254 {
    #[inline]
    pub unsafe fn new(__ptr: *mut tuple_tuple_ElementOfImplCorpusType, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_bcef {
    #[inline]
    pub unsafe fn new(__ptr: *mut tuple_59d1, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_30d8 {
    #[inline]
    pub unsafe fn new(__ptr: *mut tuple_07ea, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_677d {
    #[inline]
    pub unsafe fn new(__ptr: *mut tuple_e895, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_d4ba {
    #[inline]
    pub unsafe fn new(__ptr: *mut tuple_7caf, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_eada {
    #[inline]
    pub unsafe fn new(__ptr: *mut tuple_8365, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_b6a4 {
    #[inline]
    pub unsafe fn new(__ptr: *mut tuple_d73d, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_6a38 {
    #[inline]
    pub unsafe fn new(__ptr: *mut tuple_f893, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_tuple_variant_Flag_Flag_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut tuple_variant_Flag_Flag, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_tuple_vector_i32_i32_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut tuple_vector_i32_i32, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_5c17 {
    #[inline]
    pub unsafe fn new(__ptr: *mut tuple_u8_ElementOfImplCorpusType, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_tuple_u32_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut tuple_u32, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_unique_ptr_MutexTestThread_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut unique_ptr_MutexTestThread, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_unique_ptr_CustomSpaceBase_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut unique_ptr_CustomSpaceBase, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_unique_ptr_u8_array_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut unique_ptr_u8_array, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_unique_ptr_u32_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut unique_ptr_u32, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_unique_ptr_DeserializeThread_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut unique_ptr_DeserializeThread, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_unique_ptr_MergeThread_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut unique_ptr_MergeThread, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_unique_ptr_CachedData_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut unique_ptr_CachedData, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_7845 {
    #[inline]
    pub unsafe fn new(__ptr: *mut unique_ptr_ConsumeCodeCacheTask, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_cc3e {
    #[inline]
    pub unsafe fn new(__ptr: *mut unique_ptr_ConcurrentAllocationThread, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_b8be {
    #[inline]
    pub unsafe fn new(__ptr: *mut unique_ptr_IdentityMapOnClientThread, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_1abd {
    #[inline]
    pub unsafe fn new(__ptr: *mut unique_ptr_InfiniteLooperThread, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_1043 {
    #[inline]
    pub unsafe fn new(__ptr: *mut unique_ptr_9903, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_d4e2 {
    #[inline]
    pub unsafe fn new(__ptr: *mut unique_ptr_SharedFixedArrayAllocationThread, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_9960 {
    #[inline]
    pub unsafe fn new(__ptr: *mut unique_ptr_c5fa, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_aefe {
    #[inline]
    pub unsafe fn new(__ptr: *mut unique_ptr_SharedMapSpaceAllocationThread, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_696a {
    #[inline]
    pub unsafe fn new(__ptr: *mut unique_ptr_SharedOldSpaceAllocationThread, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_eeec {
    #[inline]
    pub unsafe fn new(__ptr: *mut unique_ptr_6b6d, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_92dd {
    #[inline]
    pub unsafe fn new(__ptr: *mut unique_ptr_c1d7, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_3516 {
    #[inline]
    pub unsafe fn new(__ptr: *mut unique_ptr_b3bc, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_32c8 {
    #[inline]
    pub unsafe fn new(__ptr: *mut unique_ptr_IsolateAllocatingThread, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_c7e4 {
    #[inline]
    pub unsafe fn new(__ptr: *mut variant_i8_ElementOfImplCorpusType, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_4c68 {
    #[inline]
    pub unsafe fn new(__ptr: *mut variant_CopyableAny_dc04, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_7fca {
    #[inline]
    pub unsafe fn new(__ptr: *mut variant_CopyableAny_f486, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_8487 {
    #[inline]
    pub unsafe fn new(__ptr: *mut variant_ede0, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_837c {
    #[inline]
    pub unsafe fn new(__ptr: *mut variant_ElementOfImplCorpusType_i32, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_c645 {
    #[inline]
    pub unsafe fn new(__ptr: *mut variant_d3fa, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_1460 {
    #[inline]
    pub unsafe fn new(__ptr: *mut variant_e1d0, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_5dbc {
    #[inline]
    pub unsafe fn new(__ptr: *mut variant_ElementOfImplCorpusType_u32, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_e1ad {
    #[inline]
    pub unsafe fn new(__ptr: *mut variant_09ab, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_df81 {
    #[inline]
    pub unsafe fn new(__ptr: *mut variant_00fe, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_f831 {
    #[inline]
    pub unsafe fn new(__ptr: *mut variant_37e9, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_80a1 {
    #[inline]
    pub unsafe fn new(__ptr: *mut variant_1f78, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_variant_Flag_Flag_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut variant_Flag_Flag, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_vector_LastEdgeAndCounter_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut vector_LastEdgeAndCounter, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_vector_bool_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut vector_bool, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_vector_Edge_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut vector_Edge, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_vector_string_ptr {
    #[inline]
    pub unsafe fn __Cr_new_vector_string_ptr_usize_eabdf(__ptr: *mut vector_string, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_Matcher_i32_ref_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut Matcher_i32_ref, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_6b0b {
    #[inline]
    pub unsafe fn new(__ptr: *mut Matcher_f37d, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_Matcher_string_ref_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut Matcher_string_ref, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_Matcher_u8_ref_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut Matcher_u8_ref, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_Matcher_u32_ref_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut Matcher_u32_ref, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_Matcher_u16_ref_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut Matcher_u16_ref, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_Matcher_TryAbortResult_ref_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut Matcher_TryAbortResult_ref, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_Matcher_BasicBlock_ptr_ref_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut Matcher_BasicBlock_ptr_ref, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_Matcher_Node_ptr_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut Matcher_Node_ptr, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_Matcher_Node_ptr_ref_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut Matcher_Node_ptr_ref, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __Cr___allocation_result_InstantiationInfo_ptr_da9fa {
    #[inline]
    pub unsafe fn new(
        __ptr: *mut ParameterizedTestSuiteInfo_RandomNumberGeneratorTest_InstantiationInfo,
        __count: usize,
    ) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __Cr___allocation_result_InstantiationInfo_ptr_a419e {
    #[inline]
    pub unsafe fn new(__ptr: *mut ParameterizedTestSuiteInfo_d072_InstantiationInfo, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __Cr___allocation_result_InstantiationInfo_ptr_c473e {
    #[inline]
    pub unsafe fn new(
        __ptr: *mut ParameterizedTestSuiteInfo_ExperimentalFlagImplicationTest_InstantiationInfo,
        __count: usize,
    ) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __Cr___allocation_result_InstantiationInfo_ptr_6c4e9 {
    #[inline]
    pub unsafe fn new(
        __ptr: *mut ParameterizedTestSuiteInfo_MicrotaskQueueTest_InstantiationInfo,
        __count: usize,
    ) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __Cr___allocation_result_InstantiationInfo_ptr_c28cb {
    #[inline]
    pub unsafe fn new(
        __ptr: *mut ParameterizedTestSuiteInfo_SlotConstraintTest_InstantiationInfo,
        __count: usize,
    ) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __Cr___allocation_result_InstantiationInfo_ptr_6bd46 {
    #[inline]
    pub unsafe fn new(
        __ptr: *mut ParameterizedTestSuiteInfo_CommonSharedOperatorTest_InstantiationInfo,
        __count: usize,
    ) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __Cr___allocation_result_InstantiationInfo_ptr_21bda {
    #[inline]
    pub unsafe fn new(
        __ptr: *mut ParameterizedTestSuiteInfo_JSSharedOperatorTest_InstantiationInfo,
        __count: usize,
    ) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __Cr___allocation_result_InstantiationInfo_ptr_b021b {
    #[inline]
    pub unsafe fn new(
        __ptr: *mut ParameterizedTestSuiteInfo_MachineLoadOperatorTest_InstantiationInfo,
        __count: usize,
    ) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __Cr___allocation_result_InstantiationInfo_ptr_10e5c {
    #[inline]
    pub unsafe fn new(
        __ptr: *mut ParameterizedTestSuiteInfo_MachineStoreOperatorTest_InstantiationInfo,
        __count: usize,
    ) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __Cr___allocation_result_InstantiationInfo_ptr_7f8e3 {
    #[inline]
    pub unsafe fn new(__ptr: *mut ParameterizedTestSuiteInfo_9591_InstantiationInfo, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __Cr___allocation_result_InstantiationInfo_ptr_a5ada {
    #[inline]
    pub unsafe fn new(
        __ptr: *mut ParameterizedTestSuiteInfo_SimplifiedPureOperatorTest_InstantiationInfo,
        __count: usize,
    ) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __Cr___allocation_result_InstantiationInfo_ptr_4834e {
    #[inline]
    pub unsafe fn new(__ptr: *mut ParameterizedTestSuiteInfo_cc61_InstantiationInfo, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __Cr___allocation_result_InstantiationInfo_ptr_4572b {
    #[inline]
    pub unsafe fn new(__ptr: *mut ParameterizedTestSuiteInfo_1ec9_InstantiationInfo, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __Cr___allocation_result_InstantiationInfo_ptr_be879 {
    #[inline]
    pub unsafe fn new(__ptr: *mut ParameterizedTestSuiteInfo_f291_InstantiationInfo, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __Cr___allocation_result_InstantiationInfo_ptr_17527 {
    #[inline]
    pub unsafe fn new(__ptr: *mut ParameterizedTestSuiteInfo_d5b8_InstantiationInfo, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __Cr___allocation_result_InstantiationInfo_ptr_b9a74 {
    #[inline]
    pub unsafe fn new(__ptr: *mut ParameterizedTestSuiteInfo_e542_InstantiationInfo, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __Cr___allocation_result_InstantiationInfo_ptr_3fde9 {
    #[inline]
    pub unsafe fn new(__ptr: *mut ParameterizedTestSuiteInfo_6b70_InstantiationInfo, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __Cr___allocation_result_InstantiationInfo_ptr_e587e {
    #[inline]
    pub unsafe fn new(__ptr: *mut ParameterizedTestSuiteInfo_a031_InstantiationInfo, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __Cr___allocation_result_InstantiationInfo_ptr_a7f45 {
    #[inline]
    pub unsafe fn new(__ptr: *mut ParameterizedTestSuiteInfo_35d5_InstantiationInfo, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __Cr___allocation_result_InstantiationInfo_ptr_1432a {
    #[inline]
    pub unsafe fn new(__ptr: *mut ParameterizedTestSuiteInfo_86e2_InstantiationInfo, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __Cr___allocation_result_InstantiationInfo_ptr_115fb {
    #[inline]
    pub unsafe fn new(__ptr: *mut ParameterizedTestSuiteInfo_ab71_InstantiationInfo, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __Cr___allocation_result_InstantiationInfo_ptr_40805 {
    #[inline]
    pub unsafe fn new(__ptr: *mut ParameterizedTestSuiteInfo_6818_InstantiationInfo, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __Cr___allocation_result_InstantiationInfo_ptr_91dbd {
    #[inline]
    pub unsafe fn new(__ptr: *mut ParameterizedTestSuiteInfo_ee71_InstantiationInfo, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __Cr___allocation_result_InstantiationInfo_ptr_0bcae {
    #[inline]
    pub unsafe fn new(
        __ptr: *mut ParameterizedTestSuiteInfo_BytecodeGeneratorTest_InstantiationInfo,
        __count: usize,
    ) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __Cr___allocation_result_InstantiationInfo_ptr_39518 {
    #[inline]
    pub unsafe fn new(
        __ptr: *mut ParameterizedTestSuiteInfo_SourcePositionTest_InstantiationInfo,
        __count: usize,
    ) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __Cr___allocation_result_InstantiationInfo_ptr_74313 {
    #[inline]
    pub unsafe fn new(__ptr: *mut ParameterizedTestSuiteInfo_9090_InstantiationInfo, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __Cr___allocation_result_InstantiationInfo_ptr_d38cc {
    #[inline]
    pub unsafe fn new(__ptr: *mut ParameterizedTestSuiteInfo_e22d_InstantiationInfo, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __Cr___allocation_result_InstantiationInfo_ptr_0f3c9 {
    #[inline]
    pub unsafe fn new(__ptr: *mut ParameterizedTestSuiteInfo_8d2e_InstantiationInfo, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __Cr___allocation_result_InstantiationInfo_ptr_431e4 {
    #[inline]
    pub unsafe fn new(__ptr: *mut ParameterizedTestSuiteInfo_03b1_InstantiationInfo, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __Cr___allocation_result_InstantiationInfo_ptr_d1aec {
    #[inline]
    pub unsafe fn new(
        __ptr: *mut ParameterizedTestSuiteInfo_FunctionBodyDecoderTestTable64_InstantiationInfo,
        __count: usize,
    ) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __Cr___allocation_result_InstantiationInfo_ptr_a7fbe {
    #[inline]
    pub unsafe fn new(__ptr: *mut ParameterizedTestSuiteInfo_b4c7_InstantiationInfo, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __Cr___allocation_result_InstantiationInfo_ptr_911a5 {
    #[inline]
    pub unsafe fn new(
        __ptr: *mut ParameterizedTestSuiteInfo_TrapHandlerTest_InstantiationInfo,
        __count: usize,
    ) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __Cr___allocation_result_InstantiationInfo_ptr_a3aff {
    #[inline]
    pub unsafe fn new(
        __ptr: *mut ParameterizedTestSuiteInfo_WasmUseCounterTest_InstantiationInfo,
        __count: usize,
    ) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_63da {
    #[inline]
    pub unsafe fn new(__ptr: *mut *mut ParameterizedTestSuiteInfoBase, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_DefaultExportKind_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut DefaultExportKind, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_DriverActionKind_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut DriverActionKind, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_DriverActionSpec_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut DriverActionSpec, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_EdgeKind_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut EdgeKind, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_EdgeSpec_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut EdgeSpec, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_OpKind_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut OpKind, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_SourceModuleSpec_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut SourceModuleSpec, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_StmtSpec_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut StmtSpec, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_SyntheticModuleKind_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut SyntheticModuleKind, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_ThenSettleKind_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut ThenSettleKind, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_WrapperKind_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut WrapperKind, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_Global_Function_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut Global_Function, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_Global_Module_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut Global_Module, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_Isolate_ptr_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut *mut Isolate, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_Local_String__ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut Local_String_, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_TracedReference_Object_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut TracedReference_Object, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_SharedFlag_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut SharedFlag, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_ThreadId_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut ThreadId, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_TestClass1_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut TestClass1, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_Location_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut Location, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_ScopeType_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut ScopeIterator_ScopeType, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_ObjectRequest_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut InnerPointerResolutionTest_ObjectRequest, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_SnapshotScopeId_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut SnapshotScopeId, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __Cr___allocation_result_SnapshotSourceScopeData_ptr_ptr_52660 {
    #[inline]
    pub unsafe fn new(__ptr: *mut *mut SnapshotSourceScopeData, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_SnapshotSourceScopeData_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut SnapshotSourceScopeData, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_TracedReferenceWrapper_ptr_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut *mut TracedReferenceWrapper, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_VariableDefinition_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut VariableDefinition, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __Cr___allocation_result_Chunk_ptr_2fb08 {
    #[inline]
    pub unsafe fn new(__ptr: *mut Collector_i32_Chunk, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_a412 {
    #[inline]
    pub unsafe fn new(__ptr: *mut DirectHandleUnchecked_HeapNumber, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_e5de {
    #[inline]
    pub unsafe fn new(__ptr: *mut DirectHandleUnchecked_JSObject, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_FeedbackSlot_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut FeedbackSlot, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_FlagAndName_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut FlagAndName, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_Handle_FixedArray_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut Handle_FixedArray, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_Handle_HeapNumber_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut Handle_HeapNumber, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_Handle_JSArray_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut Handle_JSArray, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_Handle_Map_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut Handle_Map, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_Handle_String__ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut Handle_String_, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_Handle_WasmExportedFunction_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut Handle_WasmExportedFunction, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_LocalUnchecked_FixedArray_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut LocalUnchecked_FixedArray, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_MicrotaskQueueTestConfig_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut MicrotaskQueueTestConfig, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_ParkedThread_ptr_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut *mut ParkedThread, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_PositionTableEntry_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut PositionTableEntry, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_PropertyDetails_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut PropertyDetails, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_Register_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut Register, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_RunningThread_ptr_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut *mut RunningThread, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_FunctionId_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut Runtime_FunctionId, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_Segment_ptr_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut *mut Segment, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_SegmentBase_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut SegmentedTableBase_SegmentBase, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_Tagged_FixedArray_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut Tagged_FixedArray, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __Cr___allocation_result_Value_ptr_03297 {
    #[inline]
    pub unsafe fn new(__ptr: *mut Token_Value, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_WasmCodePointer_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut WasmCodePointer, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_XMMRegister_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut XMMRegister, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_ParameterType_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut ParameterType, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_AllocatedOperand_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut AllocatedOperand, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_ConstantOperand_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut ConstantOperand, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_ElementAccess_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut ElementAccess, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_FeedbackSource_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut FeedbackSource, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_FrameStateDescriptor_ptr_ptr_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut *mut *mut FrameStateDescriptor, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_Instruction_ptr_ptr_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut *mut *mut Instruction, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_InstructionOperand_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut InstructionOperand, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_BlockCompletion_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut InstructionSequenceTest_BlockCompletion, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_LoopData_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut InstructionSequenceTest_LoopData, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_PersistentMap_i32_i32_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut PersistentMap_i32_i32, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_WriteBarrierKind_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut WriteBarrierKind, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __Cr___allocation_result_SharedOperator_ptr_e62bb {
    #[inline]
    pub unsafe fn new(__ptr: *mut SharedOperator, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __Cr___allocation_result_SharedOperator_ptr_da1a7 {
    #[inline]
    pub unsafe fn new(
        __ptr: *mut crate::test_::unittests::compiler::js_operator_unittest::SharedOperator,
        __count: usize,
    ) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_PureOperator_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut PureOperator, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_BinaryOperation_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut BinaryOperation, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_LoadWithToInt64Extension_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut LoadWithToInt64Extension, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_MachInst2_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut MachInst2, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_MemoryAccess_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut MemoryAccess, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_AddOrSub128_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut AddOrSub128, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_ArchShuffle_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut ArchShuffle, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_Block_ptr_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut *mut crate::src::compiler::turboshaft::graph::Block, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_BoundedLoop_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut BoundedLoop, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_BoundedPartialLoop_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut BoundedPartialLoop, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_Float32Type_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut Float32Type, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_Float64Type_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut Float64Type, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_OverflowBinopOp_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut OverflowBinopOp, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_ShuffleWithZeroInput_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut ShuffleWithZeroInput, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __Cr___allocation_result_SnapshotData_ptr_ptr_d7ff2 {
    #[inline]
    pub unsafe fn new(__ptr: *mut *mut SnapshotTable_bool_KeyData_SnapshotData, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __Cr___allocation_result_SnapshotData_ptr_ptr_e6ac0 {
    #[inline]
    pub unsafe fn new(__ptr: *mut *mut SnapshotTable_i32_Data_SnapshotData, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __Cr___allocation_result_SnapshotData_ptr_ptr_aa4e4 {
    #[inline]
    pub unsafe fn new(__ptr: *mut *mut SnapshotTable_i32_SnapshotData, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_0a4f {
    #[inline]
    pub unsafe fn new(__ptr: *mut *mut SnapshotTableEntry_bool_KeyData, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_7992 {
    #[inline]
    pub unsafe fn new(__ptr: *mut *mut SnapshotTableEntry_i32_Data, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_58ec {
    #[inline]
    pub unsafe fn new(__ptr: *mut *mut SnapshotTableEntry_i32_NoKeyData, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_SwizzleConstants_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut SwizzleConstants, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_Word32Type_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut Word32Type, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_Word64Type_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut Word64Type, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_RegisterTransfer_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut BytecodeRegisterOptimizerTest_RegisterTransfer, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_GoldenCase_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut GoldenCase, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_TestCaseData_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut TestCaseData, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_StackEntry_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut HAMT_i32_i32_Iterator__StackEntry, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_Flag_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut Flag, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_Node_ptr_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut *mut Node, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_InternalFieldData_ptr_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut *mut InternalFieldData, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_OneByteResource_ptr_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut *mut OneByteResource, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_TwoByteResource_ptr_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut *mut TwoByteResource, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_Symbol_ptr_ptr {
    #[inline]
    pub unsafe fn __Cr_new_Symbol_ptr_ptr_usize_3ef4f(__ptr: *mut *mut Symbol, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_BreakPoint_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut BreakHandler_BreakPoint, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_BreakpointValues_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut CollectValuesBreakHandler_BreakpointValues, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_DebugSideTableEntry_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut DebugSideTableEntry, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_AddressType_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut AddressType, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_CompileType_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut CompileType, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_FuzzBinopOp_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut FuzzBinopOp, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_FuzzExtMulPairwiseTree_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut FuzzExtMulPairwiseTree, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_GenericKind_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut GenericKind, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_Nullability_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut Nullability, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_TrapHandlerStyle_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut TrapHandlerStyle, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_WasmCodeRange_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut WasmCodeRange, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_WasmOpcode_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut WasmOpcode, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_WasmValue_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut WasmValue, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_FieldType_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut FieldType, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_Module_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut Module, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_RecursionGroup_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut RecursionGroup, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_SubType_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut SubType, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_ValType_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut ValType, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_WasmModuleCompiled_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut WasmModuleCompiled, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_WasmModuleDecoded_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut WasmModuleDecoded, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_WasmModuleInstantiated_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut WasmModuleInstantiated, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

#[inline]
pub unsafe fn __allocate_at_least_allocator_Chunk_c5d1(
    __alloc: *mut __Cr_allocator_Chunk_773b5,
    __n: usize,
) -> __Cr___allocation_result_Chunk_ptr_dc4cc {
    __Cr___allocation_result_Chunk_ptr_dc4cc::new(__Cr_allocator_Chunk_773b5::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_6225(
    __alloc: *mut allocator_GenerationLimit,
    __n: usize,
) -> __allocation_result_GenerationLimit_ptr {
    __allocation_result_GenerationLimit_ptr::new(allocator_GenerationLimit::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_allocator_Value_55a5(
    __alloc: *mut __Cr_allocator_Value_56af6,
    __n: usize,
) -> __Cr___allocation_result_Value_ptr_0166d {
    __Cr___allocation_result_Value_ptr_0166d::new(__Cr_allocator_Value_56af6::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_38de(
    __alloc: *mut allocator_LastEdgeAndCounter,
    __n: usize,
) -> __allocation_result_LastEdgeAndCounter_ptr {
    __allocation_result_LastEdgeAndCounter_ptr::new(allocator_LastEdgeAndCounter::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_59eb(
    __alloc: *mut allocator_OldLimit,
    __n: usize,
) -> __allocation_result_OldLimit_ptr {
    __allocation_result_OldLimit_ptr::new(allocator_OldLimit::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_b98b(
    __alloc: *mut __Cr_allocator_TestCase_f53b5,
    __n: usize,
) -> __Cr___allocation_result_TestCase_ptr_7e3f0 {
    __Cr___allocation_result_TestCase_ptr_7e3f0::new(__Cr_allocator_TestCase_f53b5::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_feb8(
    __alloc: *mut __Cr_allocator_TestCase_db987,
    __n: usize,
) -> __Cr___allocation_result_TestCase_ptr_74c34 {
    __Cr___allocation_result_TestCase_ptr_74c34::new(__Cr_allocator_TestCase_db987::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_33a1(
    __alloc: *mut __Cr_allocator_TestCase_207b2,
    __n: usize,
) -> __Cr___allocation_result_TestCase_ptr_0663a {
    __Cr___allocation_result_TestCase_ptr_0663a::new(__Cr_allocator_TestCase_207b2::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_a604(
    __alloc: *mut __Cr_allocator_TestCase_d66e8,
    __n: usize,
) -> __Cr___allocation_result_TestCase_ptr_657ef {
    __Cr___allocation_result_TestCase_ptr_657ef::new(__Cr_allocator_TestCase_d66e8::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_fe22(
    __alloc: *mut allocator_YoungLimit,
    __n: usize,
) -> __allocation_result_YoungLimit_ptr {
    __allocation_result_YoungLimit_ptr::new(allocator_YoungLimit::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_5f3b(
    __alloc: *mut allocator_AnyInvocable_fn,
    __n: usize,
) -> __allocation_result_AnyInvocable_fn_ptr {
    __allocation_result_AnyInvocable_fn_ptr::new(allocator_AnyInvocable_fn::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_0ef6(
    __alloc: *mut allocator_const_string_ptr,
    __n: usize,
) -> __allocation_result_string_ptr_ptr {
    __allocation_result_string_ptr_ptr::new(allocator_const_string_ptr::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_740e(__alloc: *mut allocator_504b, __n: usize) -> __allocation_result_6ab7 {
    __allocation_result_6ab7::new(allocator_504b::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_6fe2(
    __alloc: *mut allocator_const_TestInfo_ptr,
    __n: usize,
) -> __allocation_result_TestInfo_ptr_ptr {
    __allocation_result_TestInfo_ptr_ptr::new(allocator_const_TestInfo_ptr::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_e8b2(
    __alloc: *mut allocator_894b,
    __n: usize,
) -> __Cr___allocation_result_SnapshotSourceScopeData_ptr_ptr_99741 {
    __Cr___allocation_result_SnapshotSourceScopeData_ptr_ptr_99741::new(allocator_894b::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_750a(
    __alloc: *mut allocator_const_HeapGraphEdge_ptr,
    __n: usize,
) -> __allocation_result_HeapGraphEdge_ptr_ptr {
    __allocation_result_HeapGraphEdge_ptr_ptr::new(allocator_const_HeapGraphEdge_ptr::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_a2c2(
    __alloc: *mut allocator_const_Operator_ptr,
    __n: usize,
) -> __allocation_result_Operator_ptr_ptr {
    __allocation_result_Operator_ptr_ptr::new(allocator_const_Operator_ptr::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_ffb9(
    __alloc: *mut allocator_const_SubType_ptr,
    __n: usize,
) -> __allocation_result_SubType_ptr_ptr {
    __allocation_result_SubType_ptr_ptr::new(allocator_const_SubType_ptr::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_1b4f(
    __alloc: *mut allocator_const_void_ptr,
    __n: usize,
) -> __allocation_result_void_ptr_ptr {
    __allocation_result_void_ptr_ptr::new(allocator_const_void_ptr::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_6d82(
    __alloc: *mut allocator_CustomSpaceIndex,
    __n: usize,
) -> __allocation_result_CustomSpaceIndex_ptr {
    __allocation_result_CustomSpaceIndex_ptr::new(allocator_CustomSpaceIndex::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_allocator_Block_be53(
    __alloc: *mut allocator_Block,
    __n: usize,
) -> __allocation_result_Block_ptr {
    __allocation_result_Block_ptr::new(allocator_Block::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_8175(
    __alloc: *mut allocator_Allocation,
    __n: usize,
) -> __allocation_result_Allocation_ptr {
    __allocation_result_Allocation_ptr::new(allocator_Allocation::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_8079(__alloc: *mut allocator_375c, __n: usize) -> __allocation_result_a3f8 {
    __allocation_result_a3f8::new(allocator_375c::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_89e5(__alloc: *mut allocator_3db1, __n: usize) -> __allocation_result_8599 {
    __allocation_result_8599::new(allocator_3db1::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_8b72(__alloc: *mut allocator_cf8a, __n: usize) -> __allocation_result_2d44 {
    __allocation_result_2d44::new(allocator_cf8a::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_26f9(__alloc: *mut allocator_ce71, __n: usize) -> __allocation_result_2789 {
    __allocation_result_2789::new(allocator_ce71::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_db9f(__alloc: *mut allocator_75ea, __n: usize) -> __allocation_result_6187 {
    __allocation_result_6187::new(allocator_75ea::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_838f(__alloc: *mut allocator_e21a, __n: usize) -> __allocation_result_3a71 {
    __allocation_result_3a71::new(allocator_e21a::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_a0f7(__alloc: *mut allocator_8671, __n: usize) -> __allocation_result_393b {
    __allocation_result_393b::new(allocator_8671::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_e094(__alloc: *mut allocator_9b88, __n: usize) -> __allocation_result_42c5 {
    __allocation_result_42c5::new(allocator_9b88::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_fe52(__alloc: *mut allocator_77ff, __n: usize) -> __allocation_result_9c32 {
    __allocation_result_9c32::new(allocator_77ff::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_335a(
    __alloc: *mut allocator_HeapObjectHeader_ptr,
    __n: usize,
) -> __allocation_result_HeapObjectHeader_ptr_ptr {
    __allocation_result_HeapObjectHeader_ptr_ptr::new(allocator_HeapObjectHeader_ptr::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_a443(
    __alloc: *mut allocator_CopyableAny,
    __n: usize,
) -> __allocation_result_CopyableAny_ptr {
    __allocation_result_CopyableAny_ptr::new(allocator_CopyableAny::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_8864(
    __alloc: *mut allocator_DictionaryEntry_string,
    __n: usize,
) -> __allocation_result_DictionaryEntry_string_ptr {
    __allocation_result_DictionaryEntry_string_ptr::new(allocator_DictionaryEntry_string::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_977f(
    __alloc: *mut allocator_DictionaryEntry_vector_i32,
    __n: usize,
) -> __allocation_result_DictionaryEntry_vector_i32_ptr {
    __allocation_result_DictionaryEntry_vector_i32_ptr::new(
        allocator_DictionaryEntry_vector_i32::allocate(__alloc, __n),
        __n,
    )
}

#[inline]
pub unsafe fn __allocate_at_least_7766(
    __alloc: *mut allocator_DictionaryEntry_vector_u8,
    __n: usize,
) -> __allocation_result_DictionaryEntry_vector_u8_ptr {
    __allocation_result_DictionaryEntry_vector_u8_ptr::new(
        allocator_DictionaryEntry_vector_u8::allocate(__alloc, __n),
        __n,
    )
}

#[inline]
pub unsafe fn __allocate_at_least_3b59(
    __alloc: *mut allocator_DictionaryEntry_vector_u16,
    __n: usize,
) -> __allocation_result_DictionaryEntry_vector_u16_ptr {
    __allocation_result_DictionaryEntry_vector_u16_ptr::new(
        allocator_DictionaryEntry_vector_u16::allocate(__alloc, __n),
        __n,
    )
}

#[inline]
pub unsafe fn __allocate_at_least_ee1c(
    __alloc: *mut allocator_ElementOfImplCorpusType,
    __n: usize,
) -> __allocation_result_ElementOfImplCorpusType_ptr {
    __allocation_result_ElementOfImplCorpusType_ptr::new(allocator_ElementOfImplCorpusType::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_6902(
    __alloc: *mut allocator_FilePathAndData,
    __n: usize,
) -> __allocation_result_FilePathAndData_ptr {
    __allocation_result_FilePathAndData_ptr::new(allocator_FilePathAndData::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_d535(
    __alloc: *mut allocator_FuzzTest_ptr,
    __n: usize,
) -> __allocation_result_FuzzTest_ptr_ptr {
    __allocation_result_FuzzTest_ptr_ptr::new(allocator_FuzzTest_ptr::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_6e8e(
    __alloc: *mut allocator_Input_ptr,
    __n: usize,
) -> __allocation_result_Input_ptr_ptr {
    __allocation_result_Input_ptr_ptr::new(allocator_Input_ptr::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_allocator_Input_22c5(
    __alloc: *mut allocator_Input,
    __n: usize,
) -> __allocation_result_Input_ptr {
    __allocation_result_Input_ptr::new(allocator_Input::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_allocator_Edge_d110(
    __alloc: *mut allocator_Edge,
    __n: usize,
) -> __allocation_result_Edge_ptr {
    __allocation_result_Edge_ptr::new(allocator_Edge::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_b193(
    __alloc: *mut allocator_StateTransition,
    __n: usize,
) -> __allocation_result_StateTransition_ptr {
    __allocation_result_StateTransition_ptr::new(allocator_StateTransition::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_allocator_State_17d1(
    __alloc: *mut __Cr_allocator_State_8f3d0,
    __n: usize,
) -> __allocation_result_State_ptr {
    __allocation_result_State_ptr::new(__Cr_allocator_State_8f3d0::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_690f(
    __alloc: *mut allocator_ASTNode_ptr,
    __n: usize,
) -> __allocation_result_ASTNode_ptr_ptr {
    __allocation_result_ASTNode_ptr_ptr::new(allocator_ASTNode_ptr::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_e572(__alloc: *mut allocator_ASTNode, __n: usize) -> __allocation_result_ASTNode_ptr {
    __allocation_result_ASTNode_ptr::new(allocator_ASTNode::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_e264(
    __alloc: *mut allocator_IRObject,
    __n: usize,
) -> __allocation_result_IRObject_ptr {
    __allocation_result_IRObject_ptr::new(allocator_IRObject::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_b921(
    __alloc: *mut allocator_State_ptr_ptr,
    __n: usize,
) -> __allocation_result_State_ptr_ptr_ptr {
    __allocation_result_State_ptr_ptr_ptr::new(allocator_State_ptr_ptr::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_allocator_Frame_af50(
    __alloc: *mut allocator_Frame,
    __n: usize,
) -> __allocation_result_Frame_ptr {
    __allocation_result_Frame_ptr::new(allocator_Frame::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_e85e(
    __alloc: *mut allocator_Thread_ptr,
    __n: usize,
) -> __allocation_result_Thread_ptr_ptr {
    __allocation_result_Thread_ptr_ptr::new(allocator_Thread_ptr::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_94d3(
    __alloc: *mut allocator_Prefilter_ptr,
    __n: usize,
) -> __allocation_result_Prefilter_ptr_ptr {
    __allocation_result_Prefilter_ptr_ptr::new(allocator_Prefilter_ptr::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_allocator_Entry_299c(
    __alloc: *mut allocator_Entry,
    __n: usize,
) -> __allocation_result_Entry_ptr {
    __allocation_result_Entry_ptr::new(allocator_Entry::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_allocator_Inst_f89c(
    __alloc: *mut allocator_Inst,
    __n: usize,
) -> __allocation_result_Inst_ptr {
    __allocation_result_Inst_ptr::new(allocator_Inst::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_3905(__alloc: *mut allocator_RE2_ptr, __n: usize) -> __allocation_result_RE2_ptr_ptr {
    __allocation_result_RE2_ptr_ptr::new(allocator_RE2_ptr::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_767f(
    __alloc: *mut allocator_Regexp_ptr,
    __n: usize,
) -> __allocation_result_Regexp_ptr_ptr {
    __allocation_result_Regexp_ptr_ptr::new(allocator_Regexp_ptr::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_df24(
    __alloc: *mut allocator_RuneRange,
    __n: usize,
) -> __allocation_result_RuneRange_ptr {
    __allocation_result_RuneRange_ptr::new(allocator_RuneRange::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_allocator_Splice_6349(
    __alloc: *mut allocator_Splice,
    __n: usize,
) -> __allocation_result_Splice_ptr {
    __allocation_result_Splice_ptr::new(allocator_Splice::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_4f34(
    __alloc: *mut allocator_WalkState_bool_ptr,
    __n: usize,
) -> __allocation_result_WalkState_bool_ptr_ptr {
    __allocation_result_WalkState_bool_ptr_ptr::new(allocator_WalkState_bool_ptr::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_e9b8(
    __alloc: *mut allocator_WalkState_i32_ptr,
    __n: usize,
) -> __allocation_result_WalkState_i32_ptr_ptr {
    __allocation_result_WalkState_i32_ptr_ptr::new(allocator_WalkState_i32_ptr::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_b54c(
    __alloc: *mut allocator_WalkState_Frag_ptr,
    __n: usize,
) -> __allocation_result_WalkState_Frag_ptr_ptr {
    __allocation_result_WalkState_Frag_ptr_ptr::new(allocator_WalkState_Frag_ptr::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_b25a(
    __alloc: *mut allocator_WalkState_Info_ptr_ptr,
    __n: usize,
) -> __allocation_result_WalkState_Info_ptr_ptr_ptr {
    __allocation_result_WalkState_Info_ptr_ptr_ptr::new(allocator_WalkState_Info_ptr_ptr::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_219f(
    __alloc: *mut allocator_WalkState_Regexp_ptr_ptr,
    __n: usize,
) -> __allocation_result_WalkState_Regexp_ptr_ptr_ptr {
    __allocation_result_WalkState_Regexp_ptr_ptr_ptr::new(
        allocator_WalkState_Regexp_ptr_ptr::allocate(__alloc, __n),
        __n,
    )
}

#[inline]
pub unsafe fn __allocate_at_least_allocator_i8_3d77(
    __alloc: *mut allocator_i8,
    __n: usize,
) -> __allocation_result_i8_ptr {
    __allocation_result_i8_ptr::new(allocator_i8::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_a2bc(
    __alloc: *mut allocator_array_f64_8,
    __n: usize,
) -> __allocation_result_array_f64_8_ptr {
    __allocation_result_array_f64_8_ptr::new(allocator_array_f64_8::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_a8c3(
    __alloc: *mut allocator_array_f32_16,
    __n: usize,
) -> __allocation_result_array_f32_16_ptr {
    __allocation_result_array_f32_16_ptr::new(allocator_array_f32_16::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_409e(
    __alloc: *mut allocator_array_f32_8,
    __n: usize,
) -> __allocation_result_array_f32_8_ptr {
    __allocation_result_array_f32_8_ptr::new(allocator_array_f32_8::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_427d(
    __alloc: *mut allocator_array_i32_4,
    __n: usize,
) -> __allocation_result_array_i32_4_ptr {
    __allocation_result_array_i32_4_ptr::new(allocator_array_i32_4::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_6fd6(
    __alloc: *mut allocator_array_i16_16,
    __n: usize,
) -> __allocation_result_array_i16_16_ptr {
    __allocation_result_array_i16_16_ptr::new(allocator_array_i16_16::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_fecf(
    __alloc: *mut allocator_array_i8_32,
    __n: usize,
) -> __allocation_result_array_i8_32_ptr {
    __allocation_result_array_i8_32_ptr::new(allocator_array_i8_32::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_d01f(
    __alloc: *mut allocator_array_u8_16,
    __n: usize,
) -> __allocation_result_array_u8_16_ptr {
    __allocation_result_array_u8_16_ptr::new(allocator_array_u8_16::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_448b(
    __alloc: *mut allocator_array_u8_32,
    __n: usize,
) -> __allocation_result_array_u8_32_ptr {
    __allocation_result_array_u8_32_ptr::new(allocator_array_u8_32::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_e96f(
    __alloc: *mut allocator_array_usize_12,
    __n: usize,
) -> __allocation_result_array_usize_12_ptr {
    __allocation_result_array_usize_12_ptr::new(allocator_array_usize_12::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_7d37(
    __alloc: *mut allocator_array_usize_4,
    __n: usize,
) -> __allocation_result_array_usize_4_ptr {
    __allocation_result_array_usize_4_ptr::new(allocator_array_usize_4::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_3961(
    __alloc: *mut allocator_array_usize_8,
    __n: usize,
) -> __allocation_result_array_usize_8_ptr {
    __allocation_result_array_usize_8_ptr::new(allocator_array_usize_8::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_813d(
    __alloc: *mut allocator_array_u16_16,
    __n: usize,
) -> __allocation_result_array_u16_16_ptr {
    __allocation_result_array_u16_16_ptr::new(allocator_array_u16_16::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_707c(
    __alloc: *mut allocator_list_CopyableAny,
    __n: usize,
) -> __allocation_result_list_CopyableAny_ptr {
    __allocation_result_list_CopyableAny_ptr::new(allocator_list_CopyableAny::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_66f4(
    __alloc: *mut allocator_list_ElementOfImplCorpusType,
    __n: usize,
) -> __allocation_result_list_ElementOfImplCorpusType_ptr {
    __allocation_result_list_ElementOfImplCorpusType_ptr::new(
        allocator_list_ElementOfImplCorpusType::allocate(__alloc, __n),
        __n,
    )
}

#[inline]
pub unsafe fn __allocate_at_least_ca42(
    __alloc: *mut allocator_list_i32,
    __n: usize,
) -> __allocation_result_list_i32_ptr {
    __allocation_result_list_i32_ptr::new(allocator_list_i32::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_f72f(
    __alloc: *mut allocator_list_tuple_i8,
    __n: usize,
) -> __allocation_result_list_tuple_i8_ptr {
    __allocation_result_list_tuple_i8_ptr::new(allocator_list_tuple_i8::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_3865(__alloc: *mut allocator_5308, __n: usize) -> __allocation_result_fb07 {
    __allocation_result_fb07::new(allocator_5308::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_bd15(__alloc: *mut allocator_8761, __n: usize) -> __allocation_result_452a {
    __allocation_result_452a::new(allocator_8761::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_90a5(__alloc: *mut allocator_1143, __n: usize) -> __allocation_result_9139 {
    __allocation_result_9139::new(allocator_1143::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_ee83(
    __alloc: *mut allocator_list_tuple_string_CopyableAny,
    __n: usize,
) -> __allocation_result_0ca3 {
    __allocation_result_0ca3::new(allocator_list_tuple_string_CopyableAny::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_8fd9(__alloc: *mut allocator_a590, __n: usize) -> __allocation_result_ab11 {
    __allocation_result_ab11::new(allocator_a590::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_daf0(__alloc: *mut allocator_cf61, __n: usize) -> __allocation_result_ef01 {
    __allocation_result_ef01::new(allocator_cf61::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_0d4d(__alloc: *mut allocator_8216, __n: usize) -> __allocation_result_30b8 {
    __allocation_result_30b8::new(allocator_8216::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_57a9(__alloc: *mut allocator_eac5, __n: usize) -> __allocation_result_bec5 {
    __allocation_result_bec5::new(allocator_eac5::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_64ec(__alloc: *mut allocator_b34d, __n: usize) -> __allocation_result_108b {
    __allocation_result_108b::new(allocator_b34d::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_0c1a(__alloc: *mut allocator_d288, __n: usize) -> __allocation_result_4bae {
    __allocation_result_4bae::new(allocator_d288::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_9f40(
    __alloc: *mut allocator_map_i32_i32,
    __n: usize,
) -> __allocation_result_map_i32_i32_ptr {
    __allocation_result_map_i32_i32_ptr::new(allocator_map_i32_i32::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_a4d2(
    __alloc: *mut allocator_optional_ASTNode,
    __n: usize,
) -> __allocation_result_optional_ASTNode_ptr {
    __allocation_result_optional_ASTNode_ptr::new(allocator_optional_ASTNode::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_241d(
    __alloc: *mut allocator_optional_i32,
    __n: usize,
) -> __allocation_result_optional_i32_ptr {
    __allocation_result_optional_i32_ptr::new(allocator_optional_i32::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_ca8e(
    __alloc: *mut allocator_pair_const_i8_ptr_const_i8_ptr,
    __n: usize,
) -> __allocation_result_5e27 {
    __allocation_result_5e27::new(allocator_pair_const_i8_ptr_const_i8_ptr::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_a435(
    __alloc: *mut allocator_pair_const_UseCounterFeature_i32,
    __n: usize,
) -> __allocation_result_fc3e {
    __allocation_result_fc3e::new(allocator_pair_const_UseCounterFeature_i32::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_07b1(
    __alloc: *mut allocator_pair_HeapObjectHeader_ptr_bool,
    __n: usize,
) -> __allocation_result_8457 {
    __allocation_result_8457::new(allocator_pair_HeapObjectHeader_ptr_bool::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_9231(
    __alloc: *mut allocator_pair_f64_usize,
    __n: usize,
) -> __allocation_result_pair_f64_usize_ptr {
    __allocation_result_pair_f64_usize_ptr::new(allocator_pair_f64_usize::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_8217(__alloc: *mut allocator_8197, __n: usize) -> __allocation_result_47f1 {
    __allocation_result_47f1::new(allocator_8197::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_7541(
    __alloc: *mut allocator_pair_string_Regexp_ptr,
    __n: usize,
) -> __allocation_result_pair_string_Regexp_ptr_ptr {
    __allocation_result_pair_string_Regexp_ptr_ptr::new(allocator_pair_string_Regexp_ptr::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_5695(
    __alloc: *mut allocator_pair_string_usize,
    __n: usize,
) -> __allocation_result_pair_string_usize_ptr {
    __allocation_result_pair_string_usize_ptr::new(allocator_pair_string_usize::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_32e3(
    __alloc: *mut allocator_pair_string_ByteSize,
    __n: usize,
) -> __allocation_result_pair_string_ByteSize_ptr {
    __allocation_result_pair_string_ByteSize_ptr::new(allocator_pair_string_ByteSize::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_4982(
    __alloc: *mut allocator_pair_vector_i32_vector_i32,
    __n: usize,
) -> __allocation_result_pair_vector_i32_vector_i32_ptr {
    __allocation_result_pair_vector_i32_vector_i32_ptr::new(
        allocator_pair_vector_i32_vector_i32::allocate(__alloc, __n),
        __n,
    )
}

#[inline]
pub unsafe fn __allocate_at_least_e45f(__alloc: *mut allocator_faa9, __n: usize) -> __allocation_result_3061 {
    __allocation_result_3061::new(allocator_faa9::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_b1c1(
    __alloc: *mut allocator_pair_u32_string,
    __n: usize,
) -> __allocation_result_pair_u32_string_ptr {
    __allocation_result_pair_u32_string_ptr::new(allocator_pair_u32_string::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_05cb(
    __alloc: *mut allocator_pair_usize_i32,
    __n: usize,
) -> __allocation_result_pair_usize_i32_ptr {
    __allocation_result_pair_usize_i32_ptr::new(allocator_pair_usize_i32::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_dba3(__alloc: *mut allocator_0420, __n: usize) -> __allocation_result_2170 {
    __allocation_result_2170::new(allocator_0420::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_9094(
    __alloc: *mut allocator_pair_fn_const_void_ptr,
    __n: usize,
) -> __allocation_result_pair_fn_const_void_ptr_ptr {
    __allocation_result_pair_fn_const_void_ptr_ptr::new(allocator_pair_fn_const_void_ptr::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_a84b(
    __alloc: *mut allocator_shared_ptr_ExpectationBase,
    __n: usize,
) -> __allocation_result_shared_ptr_ExpectationBase_ptr {
    __allocation_result_shared_ptr_ExpectationBase_ptr::new(
        allocator_shared_ptr_ExpectationBase::allocate(__alloc, __n),
        __n,
    )
}

#[inline]
pub unsafe fn __allocate_at_least_7a45(
    __alloc: *mut __Cr_allocator_shared_ptr_TestInfo_8ccd6,
    __n: usize,
) -> __Cr___allocation_result_shared_ptr_TestInfo_ptr_2122a {
    __Cr___allocation_result_shared_ptr_TestInfo_ptr_2122a::new(
        __Cr_allocator_shared_ptr_TestInfo_8ccd6::allocate(__alloc, __n),
        __n,
    )
}

#[inline]
pub unsafe fn __allocate_at_least_6b85(
    __alloc: *mut __Cr_allocator_shared_ptr_TestInfo_e90b8,
    __n: usize,
) -> __Cr___allocation_result_shared_ptr_TestInfo_ptr_40d76 {
    __Cr___allocation_result_shared_ptr_TestInfo_ptr_40d76::new(
        __Cr_allocator_shared_ptr_TestInfo_e90b8::allocate(__alloc, __n),
        __n,
    )
}

#[inline]
pub unsafe fn __allocate_at_least_e5e1(
    __alloc: *mut __Cr_allocator_shared_ptr_TestInfo_3478e,
    __n: usize,
) -> __Cr___allocation_result_shared_ptr_TestInfo_ptr_4b2bf {
    __Cr___allocation_result_shared_ptr_TestInfo_ptr_4b2bf::new(
        __Cr_allocator_shared_ptr_TestInfo_3478e::allocate(__alloc, __n),
        __n,
    )
}

#[inline]
pub unsafe fn __allocate_at_least_3e27(
    __alloc: *mut __Cr_allocator_shared_ptr_TestInfo_4d600,
    __n: usize,
) -> __Cr___allocation_result_shared_ptr_TestInfo_ptr_fe216 {
    __Cr___allocation_result_shared_ptr_TestInfo_ptr_fe216::new(
        __Cr_allocator_shared_ptr_TestInfo_4d600::allocate(__alloc, __n),
        __n,
    )
}

#[inline]
pub unsafe fn __allocate_at_least_ba87(
    __alloc: *mut __Cr_allocator_shared_ptr_TestInfo_1705b,
    __n: usize,
) -> __Cr___allocation_result_shared_ptr_TestInfo_ptr_8062c {
    __Cr___allocation_result_shared_ptr_TestInfo_ptr_8062c::new(
        __Cr_allocator_shared_ptr_TestInfo_1705b::allocate(__alloc, __n),
        __n,
    )
}

#[inline]
pub unsafe fn __allocate_at_least_3c00(
    __alloc: *mut __Cr_allocator_shared_ptr_TestInfo_1f10d,
    __n: usize,
) -> __Cr___allocation_result_shared_ptr_TestInfo_ptr_5eff8 {
    __Cr___allocation_result_shared_ptr_TestInfo_ptr_5eff8::new(
        __Cr_allocator_shared_ptr_TestInfo_1f10d::allocate(__alloc, __n),
        __n,
    )
}

#[inline]
pub unsafe fn __allocate_at_least_d98c(
    __alloc: *mut __Cr_allocator_shared_ptr_TestInfo_41b81,
    __n: usize,
) -> __Cr___allocation_result_shared_ptr_TestInfo_ptr_94823 {
    __Cr___allocation_result_shared_ptr_TestInfo_ptr_94823::new(
        __Cr_allocator_shared_ptr_TestInfo_41b81::allocate(__alloc, __n),
        __n,
    )
}

#[inline]
pub unsafe fn __allocate_at_least_e441(
    __alloc: *mut __Cr_allocator_shared_ptr_TestInfo_a593d,
    __n: usize,
) -> __Cr___allocation_result_shared_ptr_TestInfo_ptr_ea9ec {
    __Cr___allocation_result_shared_ptr_TestInfo_ptr_ea9ec::new(
        __Cr_allocator_shared_ptr_TestInfo_a593d::allocate(__alloc, __n),
        __n,
    )
}

#[inline]
pub unsafe fn __allocate_at_least_9b48(
    __alloc: *mut __Cr_allocator_shared_ptr_TestInfo_584f1,
    __n: usize,
) -> __Cr___allocation_result_shared_ptr_TestInfo_ptr_1fd97 {
    __Cr___allocation_result_shared_ptr_TestInfo_ptr_1fd97::new(
        __Cr_allocator_shared_ptr_TestInfo_584f1::allocate(__alloc, __n),
        __n,
    )
}

#[inline]
pub unsafe fn __allocate_at_least_6fcf(
    __alloc: *mut __Cr_allocator_shared_ptr_TestInfo_6a51f,
    __n: usize,
) -> __Cr___allocation_result_shared_ptr_TestInfo_ptr_a1f10 {
    __Cr___allocation_result_shared_ptr_TestInfo_ptr_a1f10::new(
        __Cr_allocator_shared_ptr_TestInfo_6a51f::allocate(__alloc, __n),
        __n,
    )
}

#[inline]
pub unsafe fn __allocate_at_least_756d(
    __alloc: *mut __Cr_allocator_shared_ptr_TestInfo_cb8e5,
    __n: usize,
) -> __Cr___allocation_result_shared_ptr_TestInfo_ptr_99c9e {
    __Cr___allocation_result_shared_ptr_TestInfo_ptr_99c9e::new(
        __Cr_allocator_shared_ptr_TestInfo_cb8e5::allocate(__alloc, __n),
        __n,
    )
}

#[inline]
pub unsafe fn __allocate_at_least_93ea(
    __alloc: *mut __Cr_allocator_shared_ptr_TestInfo_57e34,
    __n: usize,
) -> __Cr___allocation_result_shared_ptr_TestInfo_ptr_12373 {
    __Cr___allocation_result_shared_ptr_TestInfo_ptr_12373::new(
        __Cr_allocator_shared_ptr_TestInfo_57e34::allocate(__alloc, __n),
        __n,
    )
}

#[inline]
pub unsafe fn __allocate_at_least_203a(
    __alloc: *mut __Cr_allocator_shared_ptr_TestInfo_2511b,
    __n: usize,
) -> __Cr___allocation_result_shared_ptr_TestInfo_ptr_bbfc0 {
    __Cr___allocation_result_shared_ptr_TestInfo_ptr_bbfc0::new(
        __Cr_allocator_shared_ptr_TestInfo_2511b::allocate(__alloc, __n),
        __n,
    )
}

#[inline]
pub unsafe fn __allocate_at_least_1d2c(
    __alloc: *mut __Cr_allocator_shared_ptr_TestInfo_9aaa4,
    __n: usize,
) -> __Cr___allocation_result_shared_ptr_TestInfo_ptr_2cac1 {
    __Cr___allocation_result_shared_ptr_TestInfo_ptr_2cac1::new(
        __Cr_allocator_shared_ptr_TestInfo_9aaa4::allocate(__alloc, __n),
        __n,
    )
}

#[inline]
pub unsafe fn __allocate_at_least_2287(
    __alloc: *mut __Cr_allocator_shared_ptr_TestInfo_094b5,
    __n: usize,
) -> __Cr___allocation_result_shared_ptr_TestInfo_ptr_82a58 {
    __Cr___allocation_result_shared_ptr_TestInfo_ptr_82a58::new(
        __Cr_allocator_shared_ptr_TestInfo_094b5::allocate(__alloc, __n),
        __n,
    )
}

#[inline]
pub unsafe fn __allocate_at_least_2325(
    __alloc: *mut __Cr_allocator_shared_ptr_TestInfo_6ce2e,
    __n: usize,
) -> __Cr___allocation_result_shared_ptr_TestInfo_ptr_4ec37 {
    __Cr___allocation_result_shared_ptr_TestInfo_ptr_4ec37::new(
        __Cr_allocator_shared_ptr_TestInfo_6ce2e::allocate(__alloc, __n),
        __n,
    )
}

#[inline]
pub unsafe fn __allocate_at_least_ef8f(
    __alloc: *mut __Cr_allocator_shared_ptr_TestInfo_14141,
    __n: usize,
) -> __Cr___allocation_result_shared_ptr_TestInfo_ptr_48c92 {
    __Cr___allocation_result_shared_ptr_TestInfo_ptr_48c92::new(
        __Cr_allocator_shared_ptr_TestInfo_14141::allocate(__alloc, __n),
        __n,
    )
}

#[inline]
pub unsafe fn __allocate_at_least_1e80(
    __alloc: *mut __Cr_allocator_shared_ptr_TestInfo_1d3bc,
    __n: usize,
) -> __Cr___allocation_result_shared_ptr_TestInfo_ptr_eee67 {
    __Cr___allocation_result_shared_ptr_TestInfo_ptr_eee67::new(
        __Cr_allocator_shared_ptr_TestInfo_1d3bc::allocate(__alloc, __n),
        __n,
    )
}

#[inline]
pub unsafe fn __allocate_at_least_9042(
    __alloc: *mut __Cr_allocator_shared_ptr_TestInfo_69515,
    __n: usize,
) -> __Cr___allocation_result_shared_ptr_TestInfo_ptr_ddede {
    __Cr___allocation_result_shared_ptr_TestInfo_ptr_ddede::new(
        __Cr_allocator_shared_ptr_TestInfo_69515::allocate(__alloc, __n),
        __n,
    )
}

#[inline]
pub unsafe fn __allocate_at_least_6633(
    __alloc: *mut __Cr_allocator_shared_ptr_TestInfo_77cfb,
    __n: usize,
) -> __Cr___allocation_result_shared_ptr_TestInfo_ptr_8825b {
    __Cr___allocation_result_shared_ptr_TestInfo_ptr_8825b::new(
        __Cr_allocator_shared_ptr_TestInfo_77cfb::allocate(__alloc, __n),
        __n,
    )
}

#[inline]
pub unsafe fn __allocate_at_least_0036(
    __alloc: *mut __Cr_allocator_shared_ptr_TestInfo_ded6c,
    __n: usize,
) -> __Cr___allocation_result_shared_ptr_TestInfo_ptr_8a85a {
    __Cr___allocation_result_shared_ptr_TestInfo_ptr_8a85a::new(
        __Cr_allocator_shared_ptr_TestInfo_ded6c::allocate(__alloc, __n),
        __n,
    )
}

#[inline]
pub unsafe fn __allocate_at_least_7d08(
    __alloc: *mut __Cr_allocator_shared_ptr_TestInfo_f08de,
    __n: usize,
) -> __Cr___allocation_result_shared_ptr_TestInfo_ptr_a805f {
    __Cr___allocation_result_shared_ptr_TestInfo_ptr_a805f::new(
        __Cr_allocator_shared_ptr_TestInfo_f08de::allocate(__alloc, __n),
        __n,
    )
}

#[inline]
pub unsafe fn __allocate_at_least_9d35(
    __alloc: *mut __Cr_allocator_shared_ptr_TestInfo_03c28,
    __n: usize,
) -> __Cr___allocation_result_shared_ptr_TestInfo_ptr_b45bf {
    __Cr___allocation_result_shared_ptr_TestInfo_ptr_b45bf::new(
        __Cr_allocator_shared_ptr_TestInfo_03c28::allocate(__alloc, __n),
        __n,
    )
}

#[inline]
pub unsafe fn __allocate_at_least_10db(
    __alloc: *mut __Cr_allocator_shared_ptr_TestInfo_626b4,
    __n: usize,
) -> __Cr___allocation_result_shared_ptr_TestInfo_ptr_54676 {
    __Cr___allocation_result_shared_ptr_TestInfo_ptr_54676::new(
        __Cr_allocator_shared_ptr_TestInfo_626b4::allocate(__alloc, __n),
        __n,
    )
}

#[inline]
pub unsafe fn __allocate_at_least_6cf6(
    __alloc: *mut __Cr_allocator_shared_ptr_TestInfo_dd6b8,
    __n: usize,
) -> __Cr___allocation_result_shared_ptr_TestInfo_ptr_d1bf7 {
    __Cr___allocation_result_shared_ptr_TestInfo_ptr_d1bf7::new(
        __Cr_allocator_shared_ptr_TestInfo_dd6b8::allocate(__alloc, __n),
        __n,
    )
}

#[inline]
pub unsafe fn __allocate_at_least_ce8b(
    __alloc: *mut __Cr_allocator_shared_ptr_TestInfo_c9bd9,
    __n: usize,
) -> __Cr___allocation_result_shared_ptr_TestInfo_ptr_354cb {
    __Cr___allocation_result_shared_ptr_TestInfo_ptr_354cb::new(
        __Cr_allocator_shared_ptr_TestInfo_c9bd9::allocate(__alloc, __n),
        __n,
    )
}

#[inline]
pub unsafe fn __allocate_at_least_23dd(
    __alloc: *mut __Cr_allocator_shared_ptr_TestInfo_01699,
    __n: usize,
) -> __Cr___allocation_result_shared_ptr_TestInfo_ptr_7197a {
    __Cr___allocation_result_shared_ptr_TestInfo_ptr_7197a::new(
        __Cr_allocator_shared_ptr_TestInfo_01699::allocate(__alloc, __n),
        __n,
    )
}

#[inline]
pub unsafe fn __allocate_at_least_cda0(
    __alloc: *mut __Cr_allocator_shared_ptr_TestInfo_d9503,
    __n: usize,
) -> __Cr___allocation_result_shared_ptr_TestInfo_ptr_7ceeb {
    __Cr___allocation_result_shared_ptr_TestInfo_ptr_7ceeb::new(
        __Cr_allocator_shared_ptr_TestInfo_d9503::allocate(__alloc, __n),
        __n,
    )
}

#[inline]
pub unsafe fn __allocate_at_least_89e2(
    __alloc: *mut __Cr_allocator_shared_ptr_TestInfo_e0e62,
    __n: usize,
) -> __Cr___allocation_result_shared_ptr_TestInfo_ptr_91139 {
    __Cr___allocation_result_shared_ptr_TestInfo_ptr_91139::new(
        __Cr_allocator_shared_ptr_TestInfo_e0e62::allocate(__alloc, __n),
        __n,
    )
}

#[inline]
pub unsafe fn __allocate_at_least_fbe1(
    __alloc: *mut __Cr_allocator_shared_ptr_TestInfo_fb6b8,
    __n: usize,
) -> __Cr___allocation_result_shared_ptr_TestInfo_ptr_20457 {
    __Cr___allocation_result_shared_ptr_TestInfo_ptr_20457::new(
        __Cr_allocator_shared_ptr_TestInfo_fb6b8::allocate(__alloc, __n),
        __n,
    )
}

#[inline]
pub unsafe fn __allocate_at_least_1f67(
    __alloc: *mut __Cr_allocator_shared_ptr_TestInfo_5f218,
    __n: usize,
) -> __Cr___allocation_result_shared_ptr_TestInfo_ptr_fbd90 {
    __Cr___allocation_result_shared_ptr_TestInfo_ptr_fbd90::new(
        __Cr_allocator_shared_ptr_TestInfo_5f218::allocate(__alloc, __n),
        __n,
    )
}

#[inline]
pub unsafe fn __allocate_at_least_a68c(
    __alloc: *mut __Cr_allocator_shared_ptr_TestInfo_0f17a,
    __n: usize,
) -> __Cr___allocation_result_shared_ptr_TestInfo_ptr_00f3d {
    __Cr___allocation_result_shared_ptr_TestInfo_ptr_00f3d::new(
        __Cr_allocator_shared_ptr_TestInfo_0f17a::allocate(__alloc, __n),
        __n,
    )
}

#[inline]
pub unsafe fn __allocate_at_least_faaa(
    __alloc: *mut __Cr_allocator_shared_ptr_TestInfo_37044,
    __n: usize,
) -> __Cr___allocation_result_shared_ptr_TestInfo_ptr_be538 {
    __Cr___allocation_result_shared_ptr_TestInfo_ptr_be538::new(
        __Cr_allocator_shared_ptr_TestInfo_37044::allocate(__alloc, __n),
        __n,
    )
}

#[inline]
pub unsafe fn __allocate_at_least_176c(
    __alloc: *mut allocator_tuple_bool,
    __n: usize,
) -> __allocation_result_tuple_bool_ptr {
    __allocation_result_tuple_bool_ptr::new(allocator_tuple_bool::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_6407(
    __alloc: *mut allocator_tuple_i8,
    __n: usize,
) -> __allocation_result_tuple_i8_ptr {
    __allocation_result_tuple_i8_ptr::new(allocator_tuple_i8::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_4408(
    __alloc: *mut allocator_tuple_const_i8_ptr_i32,
    __n: usize,
) -> __allocation_result_tuple_const_i8_ptr_i32_ptr {
    __allocation_result_tuple_const_i8_ptr_i32_ptr::new(allocator_tuple_const_i8_ptr_i32::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_1732(
    __alloc: *mut allocator_tuple_f64,
    __n: usize,
) -> __allocation_result_tuple_f64_ptr {
    __allocation_result_tuple_f64_ptr::new(allocator_tuple_f64::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_defd(__alloc: *mut allocator_df65, __n: usize) -> __allocation_result_c7ff {
    __allocation_result_c7ff::new(allocator_df65::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_68c9(__alloc: *mut allocator_0c54, __n: usize) -> __allocation_result_49a5 {
    __allocation_result_49a5::new(allocator_0c54::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_a06a(
    __alloc: *mut allocator_tuple_CopyableAny_CopyableAny,
    __n: usize,
) -> __allocation_result_02d0 {
    __allocation_result_02d0::new(allocator_tuple_CopyableAny_CopyableAny::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_03b7(
    __alloc: *mut allocator_tuple_CopyableAny,
    __n: usize,
) -> __allocation_result_tuple_CopyableAny_ptr {
    __allocation_result_tuple_CopyableAny_ptr::new(allocator_tuple_CopyableAny::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_835a(__alloc: *mut allocator_a6e7, __n: usize) -> __allocation_result_eb4d {
    __allocation_result_eb4d::new(allocator_a6e7::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_c4b3(__alloc: *mut allocator_cd9a, __n: usize) -> __allocation_result_1a7c {
    __allocation_result_1a7c::new(allocator_cd9a::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_70c5(__alloc: *mut allocator_d5ef, __n: usize) -> __allocation_result_68e5 {
    __allocation_result_68e5::new(allocator_d5ef::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_1663(__alloc: *mut allocator_b739, __n: usize) -> __allocation_result_6217 {
    __allocation_result_6217::new(allocator_b739::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_3bea(__alloc: *mut allocator_7c77, __n: usize) -> __allocation_result_5fce {
    __allocation_result_5fce::new(allocator_7c77::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_22e7(__alloc: *mut allocator_2225, __n: usize) -> __allocation_result_4952 {
    __allocation_result_4952::new(allocator_2225::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_db26(__alloc: *mut allocator_2503, __n: usize) -> __allocation_result_0cc0 {
    __allocation_result_0cc0::new(allocator_2503::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_b5bb(__alloc: *mut allocator_36b4, __n: usize) -> __allocation_result_2cd5 {
    __allocation_result_2cd5::new(allocator_36b4::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_9768(__alloc: *mut allocator_7137, __n: usize) -> __allocation_result_9504 {
    __allocation_result_9504::new(allocator_7137::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_75af(
    __alloc: *mut allocator_tuple_ElementOfImplCorpusType_u8,
    __n: usize,
) -> __allocation_result_c651 {
    __allocation_result_c651::new(allocator_tuple_ElementOfImplCorpusType_u8::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_aa97(
    __alloc: *mut allocator_tuple_ElementOfImplCorpusType,
    __n: usize,
) -> __allocation_result_9f24 {
    __allocation_result_9f24::new(allocator_tuple_ElementOfImplCorpusType::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_960c(__alloc: *mut allocator_dc00, __n: usize) -> __allocation_result_96e3 {
    __allocation_result_96e3::new(allocator_dc00::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_de55(
    __alloc: *mut allocator_tuple_i32_i32_tuple_i32,
    __n: usize,
) -> __allocation_result_tuple_i32_i32_tuple_i32_ptr {
    __allocation_result_tuple_i32_i32_tuple_i32_ptr::new(allocator_tuple_i32_i32_tuple_i32::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_8732(
    __alloc: *mut allocator_tuple_i32_i32_vector_u8_bool,
    __n: usize,
) -> __allocation_result_tuple_i32_i32_vector_u8_bool_ptr {
    __allocation_result_tuple_i32_i32_vector_u8_bool_ptr::new(
        allocator_tuple_i32_i32_vector_u8_bool::allocate(__alloc, __n),
        __n,
    )
}

#[inline]
pub unsafe fn __allocate_at_least_a49f(
    __alloc: *mut allocator_tuple_i32_i32_vector_u8,
    __n: usize,
) -> __allocation_result_tuple_i32_i32_vector_u8_ptr {
    __allocation_result_tuple_i32_i32_vector_u8_ptr::new(allocator_tuple_i32_i32_vector_u8::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_59bb(
    __alloc: *mut allocator_tuple_i32,
    __n: usize,
) -> __allocation_result_tuple_i32_ptr {
    __allocation_result_tuple_i32_ptr::new(allocator_tuple_i32::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_2bc5(
    __alloc: *mut allocator_tuple_array_i32_4,
    __n: usize,
) -> __allocation_result_tuple_array_i32_4_ptr {
    __allocation_result_tuple_array_i32_4_ptr::new(allocator_tuple_array_i32_4::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_11e9(
    __alloc: *mut allocator_tuple_list_CopyableAny,
    __n: usize,
) -> __allocation_result_tuple_list_CopyableAny_ptr {
    __allocation_result_tuple_list_CopyableAny_ptr::new(allocator_tuple_list_CopyableAny::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_7390(
    __alloc: *mut allocator_tuple_list_i32_list_i32,
    __n: usize,
) -> __allocation_result_tuple_list_i32_list_i32_ptr {
    __allocation_result_tuple_list_i32_list_i32_ptr::new(allocator_tuple_list_i32_list_i32::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_7686(__alloc: *mut allocator_d7fb, __n: usize) -> __allocation_result_c7bc {
    __allocation_result_c7bc::new(allocator_d7fb::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_3600(__alloc: *mut allocator_24fb, __n: usize) -> __allocation_result_a9ed {
    __allocation_result_a9ed::new(allocator_24fb::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_a0cd(__alloc: *mut allocator_dde4, __n: usize) -> __allocation_result_f3e3 {
    __allocation_result_f3e3::new(allocator_dde4::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_f39d(__alloc: *mut allocator_07af, __n: usize) -> __allocation_result_a35f {
    __allocation_result_a35f::new(allocator_07af::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_1857(__alloc: *mut allocator_1f0c, __n: usize) -> __allocation_result_183e {
    __allocation_result_183e::new(allocator_1f0c::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_bd7a(__alloc: *mut allocator_4b70, __n: usize) -> __allocation_result_9d38 {
    __allocation_result_9d38::new(allocator_4b70::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_f6ff(__alloc: *mut allocator_63d3, __n: usize) -> __allocation_result_4e83 {
    __allocation_result_4e83::new(allocator_63d3::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_46e9(
    __alloc: *mut allocator_tuple_string_CopyableAny,
    __n: usize,
) -> __allocation_result_tuple_string_CopyableAny_ptr {
    __allocation_result_tuple_string_CopyableAny_ptr::new(
        allocator_tuple_string_CopyableAny::allocate(__alloc, __n),
        __n,
    )
}

#[inline]
pub unsafe fn __allocate_at_least_b005(
    __alloc: *mut allocator_tuple_string_string,
    __n: usize,
) -> __allocation_result_tuple_string_string_ptr {
    __allocation_result_tuple_string_string_ptr::new(allocator_tuple_string_string::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_80df(
    __alloc: *mut allocator_tuple_string,
    __n: usize,
) -> __allocation_result_tuple_string_ptr {
    __allocation_result_tuple_string_ptr::new(allocator_tuple_string::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_c191(__alloc: *mut allocator_2c53, __n: usize) -> __allocation_result_2531 {
    __allocation_result_2531::new(allocator_2c53::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_0e3d(
    __alloc: *mut allocator_tuple_tuple_CopyableAny,
    __n: usize,
) -> __allocation_result_tuple_tuple_CopyableAny_ptr {
    __allocation_result_tuple_tuple_CopyableAny_ptr::new(allocator_tuple_tuple_CopyableAny::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_6884(__alloc: *mut allocator_419f, __n: usize) -> __allocation_result_6254 {
    __allocation_result_6254::new(allocator_419f::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_1201(__alloc: *mut allocator_2ed2, __n: usize) -> __allocation_result_bcef {
    __allocation_result_bcef::new(allocator_2ed2::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_4044(__alloc: *mut allocator_2980, __n: usize) -> __allocation_result_30d8 {
    __allocation_result_30d8::new(allocator_2980::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_dbf3(__alloc: *mut allocator_356a, __n: usize) -> __allocation_result_677d {
    __allocation_result_677d::new(allocator_356a::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_ca55(__alloc: *mut allocator_72b9, __n: usize) -> __allocation_result_d4ba {
    __allocation_result_d4ba::new(allocator_72b9::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_7cc3(__alloc: *mut allocator_11ad, __n: usize) -> __allocation_result_eada {
    __allocation_result_eada::new(allocator_11ad::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_da88(__alloc: *mut allocator_cdb2, __n: usize) -> __allocation_result_b6a4 {
    __allocation_result_b6a4::new(allocator_cdb2::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_c6d9(__alloc: *mut allocator_d625, __n: usize) -> __allocation_result_6a38 {
    __allocation_result_6a38::new(allocator_d625::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_4201(
    __alloc: *mut allocator_tuple_variant_Flag_Flag,
    __n: usize,
) -> __allocation_result_tuple_variant_Flag_Flag_ptr {
    __allocation_result_tuple_variant_Flag_Flag_ptr::new(allocator_tuple_variant_Flag_Flag::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_2998(
    __alloc: *mut allocator_tuple_vector_i32_i32,
    __n: usize,
) -> __allocation_result_tuple_vector_i32_i32_ptr {
    __allocation_result_tuple_vector_i32_i32_ptr::new(allocator_tuple_vector_i32_i32::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_6cd8(
    __alloc: *mut allocator_tuple_u8_ElementOfImplCorpusType,
    __n: usize,
) -> __allocation_result_5c17 {
    __allocation_result_5c17::new(allocator_tuple_u8_ElementOfImplCorpusType::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_3733(
    __alloc: *mut allocator_tuple_u32,
    __n: usize,
) -> __allocation_result_tuple_u32_ptr {
    __allocation_result_tuple_u32_ptr::new(allocator_tuple_u32::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_9211(
    __alloc: *mut allocator_unique_ptr_MutexTestThread,
    __n: usize,
) -> __allocation_result_unique_ptr_MutexTestThread_ptr {
    __allocation_result_unique_ptr_MutexTestThread_ptr::new(
        allocator_unique_ptr_MutexTestThread::allocate(__alloc, __n),
        __n,
    )
}

#[inline]
pub unsafe fn __allocate_at_least_f182(
    __alloc: *mut allocator_unique_ptr_CustomSpaceBase,
    __n: usize,
) -> __allocation_result_unique_ptr_CustomSpaceBase_ptr {
    __allocation_result_unique_ptr_CustomSpaceBase_ptr::new(
        allocator_unique_ptr_CustomSpaceBase::allocate(__alloc, __n),
        __n,
    )
}

#[inline]
pub unsafe fn __allocate_at_least_fc8d(
    __alloc: *mut allocator_unique_ptr_u8_array,
    __n: usize,
) -> __allocation_result_unique_ptr_u8_array_ptr {
    __allocation_result_unique_ptr_u8_array_ptr::new(allocator_unique_ptr_u8_array::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_46ac(
    __alloc: *mut allocator_unique_ptr_u32,
    __n: usize,
) -> __allocation_result_unique_ptr_u32_ptr {
    __allocation_result_unique_ptr_u32_ptr::new(allocator_unique_ptr_u32::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_11c1(
    __alloc: *mut allocator_unique_ptr_DeserializeThread,
    __n: usize,
) -> __allocation_result_unique_ptr_DeserializeThread_ptr {
    __allocation_result_unique_ptr_DeserializeThread_ptr::new(
        allocator_unique_ptr_DeserializeThread::allocate(__alloc, __n),
        __n,
    )
}

#[inline]
pub unsafe fn __allocate_at_least_3236(
    __alloc: *mut allocator_unique_ptr_MergeThread,
    __n: usize,
) -> __allocation_result_unique_ptr_MergeThread_ptr {
    __allocation_result_unique_ptr_MergeThread_ptr::new(allocator_unique_ptr_MergeThread::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_84a6(
    __alloc: *mut allocator_unique_ptr_CachedData,
    __n: usize,
) -> __allocation_result_unique_ptr_CachedData_ptr {
    __allocation_result_unique_ptr_CachedData_ptr::new(allocator_unique_ptr_CachedData::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_2f87(
    __alloc: *mut allocator_unique_ptr_ConsumeCodeCacheTask,
    __n: usize,
) -> __allocation_result_7845 {
    __allocation_result_7845::new(allocator_unique_ptr_ConsumeCodeCacheTask::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_f19d(__alloc: *mut allocator_a669, __n: usize) -> __allocation_result_cc3e {
    __allocation_result_cc3e::new(allocator_a669::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_0fa0(__alloc: *mut allocator_1dbf, __n: usize) -> __allocation_result_b8be {
    __allocation_result_b8be::new(allocator_1dbf::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_8d11(
    __alloc: *mut allocator_unique_ptr_InfiniteLooperThread,
    __n: usize,
) -> __allocation_result_1abd {
    __allocation_result_1abd::new(allocator_unique_ptr_InfiniteLooperThread::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_7d3b(__alloc: *mut allocator_1c93, __n: usize) -> __allocation_result_1043 {
    __allocation_result_1043::new(allocator_1c93::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_ac12(__alloc: *mut allocator_bedc, __n: usize) -> __allocation_result_d4e2 {
    __allocation_result_d4e2::new(allocator_bedc::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_3c37(__alloc: *mut allocator_2981, __n: usize) -> __allocation_result_9960 {
    __allocation_result_9960::new(allocator_2981::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_3328(__alloc: *mut allocator_329d, __n: usize) -> __allocation_result_aefe {
    __allocation_result_aefe::new(allocator_329d::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_e150(__alloc: *mut allocator_589b, __n: usize) -> __allocation_result_696a {
    __allocation_result_696a::new(allocator_589b::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_f140(__alloc: *mut allocator_d9a9, __n: usize) -> __allocation_result_eeec {
    __allocation_result_eeec::new(allocator_d9a9::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_6818(__alloc: *mut allocator_e56d, __n: usize) -> __allocation_result_92dd {
    __allocation_result_92dd::new(allocator_e56d::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_c8a4(__alloc: *mut allocator_ed8e, __n: usize) -> __allocation_result_3516 {
    __allocation_result_3516::new(allocator_ed8e::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_794d(__alloc: *mut allocator_c7f2, __n: usize) -> __allocation_result_32c8 {
    __allocation_result_32c8::new(allocator_c7f2::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_e544(__alloc: *mut allocator_8ccc, __n: usize) -> __allocation_result_c7e4 {
    __allocation_result_c7e4::new(allocator_8ccc::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_871c(__alloc: *mut allocator_32cd, __n: usize) -> __allocation_result_4c68 {
    __allocation_result_4c68::new(allocator_32cd::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_5ef6(__alloc: *mut allocator_a290, __n: usize) -> __allocation_result_7fca {
    __allocation_result_7fca::new(allocator_a290::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_d9dd(__alloc: *mut allocator_6ab5, __n: usize) -> __allocation_result_8487 {
    __allocation_result_8487::new(allocator_6ab5::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_b3cf(__alloc: *mut allocator_39d9, __n: usize) -> __allocation_result_837c {
    __allocation_result_837c::new(allocator_39d9::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_1ed0(__alloc: *mut allocator_aca7, __n: usize) -> __allocation_result_c645 {
    __allocation_result_c645::new(allocator_aca7::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_711b(__alloc: *mut allocator_c0b9, __n: usize) -> __allocation_result_1460 {
    __allocation_result_1460::new(allocator_c0b9::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_e1bb(__alloc: *mut allocator_e7a9, __n: usize) -> __allocation_result_5dbc {
    __allocation_result_5dbc::new(allocator_e7a9::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_e0f9(__alloc: *mut allocator_d56d, __n: usize) -> __allocation_result_e1ad {
    __allocation_result_e1ad::new(allocator_d56d::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_2f5b(__alloc: *mut allocator_856f, __n: usize) -> __allocation_result_df81 {
    __allocation_result_df81::new(allocator_856f::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_7d46(__alloc: *mut allocator_1975, __n: usize) -> __allocation_result_f831 {
    __allocation_result_f831::new(allocator_1975::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_e650(__alloc: *mut allocator_f876, __n: usize) -> __allocation_result_80a1 {
    __allocation_result_80a1::new(allocator_f876::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_a175(
    __alloc: *mut allocator_variant_Flag_Flag,
    __n: usize,
) -> __allocation_result_variant_Flag_Flag_ptr {
    __allocation_result_variant_Flag_Flag_ptr::new(allocator_variant_Flag_Flag::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_2e96(
    __alloc: *mut allocator_vector_LastEdgeAndCounter,
    __n: usize,
) -> __allocation_result_vector_LastEdgeAndCounter_ptr {
    __allocation_result_vector_LastEdgeAndCounter_ptr::new(
        allocator_vector_LastEdgeAndCounter::allocate(__alloc, __n),
        __n,
    )
}

#[inline]
pub unsafe fn __allocate_at_least_74cc(
    __alloc: *mut allocator_vector_bool,
    __n: usize,
) -> __allocation_result_vector_bool_ptr {
    __allocation_result_vector_bool_ptr::new(allocator_vector_bool::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_3c1d(
    __alloc: *mut allocator_vector_Edge,
    __n: usize,
) -> __allocation_result_vector_Edge_ptr {
    __allocation_result_vector_Edge_ptr::new(allocator_vector_Edge::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_4e58(
    __alloc: *mut allocator_vector_string,
    __n: usize,
) -> __allocation_result_vector_string_ptr {
    __allocation_result_vector_string_ptr::__Cr_new_vector_string_ptr_usize_eabdf(
        allocator_vector_string::__Cr_allocate_usize_3e6d0(__alloc, __n),
        __n,
    )
}

#[inline]
pub unsafe fn __allocate_at_least_8782(
    __alloc: *mut allocator_Matcher_i32_ref,
    __n: usize,
) -> __allocation_result_Matcher_i32_ref_ptr {
    __allocation_result_Matcher_i32_ref_ptr::new(allocator_Matcher_i32_ref::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_d9f4(__alloc: *mut allocator_6cb4, __n: usize) -> __allocation_result_6b0b {
    __allocation_result_6b0b::new(allocator_6cb4::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_fd28(
    __alloc: *mut allocator_Matcher_string_ref,
    __n: usize,
) -> __allocation_result_Matcher_string_ref_ptr {
    __allocation_result_Matcher_string_ref_ptr::new(allocator_Matcher_string_ref::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_7e8c(
    __alloc: *mut allocator_Matcher_u8_ref,
    __n: usize,
) -> __allocation_result_Matcher_u8_ref_ptr {
    __allocation_result_Matcher_u8_ref_ptr::new(allocator_Matcher_u8_ref::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_cb3e(
    __alloc: *mut allocator_Matcher_u32_ref,
    __n: usize,
) -> __allocation_result_Matcher_u32_ref_ptr {
    __allocation_result_Matcher_u32_ref_ptr::new(allocator_Matcher_u32_ref::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_075f(
    __alloc: *mut allocator_Matcher_u16_ref,
    __n: usize,
) -> __allocation_result_Matcher_u16_ref_ptr {
    __allocation_result_Matcher_u16_ref_ptr::new(allocator_Matcher_u16_ref::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_7013(
    __alloc: *mut allocator_Matcher_TryAbortResult_ref,
    __n: usize,
) -> __allocation_result_Matcher_TryAbortResult_ref_ptr {
    __allocation_result_Matcher_TryAbortResult_ref_ptr::new(
        allocator_Matcher_TryAbortResult_ref::allocate(__alloc, __n),
        __n,
    )
}

#[inline]
pub unsafe fn __allocate_at_least_5919(
    __alloc: *mut allocator_Matcher_BasicBlock_ptr_ref,
    __n: usize,
) -> __allocation_result_Matcher_BasicBlock_ptr_ref_ptr {
    __allocation_result_Matcher_BasicBlock_ptr_ref_ptr::new(
        allocator_Matcher_BasicBlock_ptr_ref::allocate(__alloc, __n),
        __n,
    )
}

#[inline]
pub unsafe fn __allocate_at_least_f749(
    __alloc: *mut allocator_Matcher_Node_ptr,
    __n: usize,
) -> __allocation_result_Matcher_Node_ptr_ptr {
    __allocation_result_Matcher_Node_ptr_ptr::new(allocator_Matcher_Node_ptr::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_2556(
    __alloc: *mut allocator_Matcher_Node_ptr_ref,
    __n: usize,
) -> __allocation_result_Matcher_Node_ptr_ref_ptr {
    __allocation_result_Matcher_Node_ptr_ref_ptr::new(allocator_Matcher_Node_ptr_ref::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_da42(
    __alloc: *mut __Cr_allocator_InstantiationInfo_1058b,
    __n: usize,
) -> __Cr___allocation_result_InstantiationInfo_ptr_da9fa {
    __Cr___allocation_result_InstantiationInfo_ptr_da9fa::new(
        __Cr_allocator_InstantiationInfo_1058b::allocate(__alloc, __n),
        __n,
    )
}

#[inline]
pub unsafe fn __allocate_at_least_c367(
    __alloc: *mut __Cr_allocator_InstantiationInfo_f7089,
    __n: usize,
) -> __Cr___allocation_result_InstantiationInfo_ptr_a419e {
    __Cr___allocation_result_InstantiationInfo_ptr_a419e::new(
        __Cr_allocator_InstantiationInfo_f7089::allocate(__alloc, __n),
        __n,
    )
}

#[inline]
pub unsafe fn __allocate_at_least_942b(
    __alloc: *mut __Cr_allocator_InstantiationInfo_c6a93,
    __n: usize,
) -> __Cr___allocation_result_InstantiationInfo_ptr_c473e {
    __Cr___allocation_result_InstantiationInfo_ptr_c473e::new(
        __Cr_allocator_InstantiationInfo_c6a93::allocate(__alloc, __n),
        __n,
    )
}

#[inline]
pub unsafe fn __allocate_at_least_70d5(
    __alloc: *mut __Cr_allocator_InstantiationInfo_4c001,
    __n: usize,
) -> __Cr___allocation_result_InstantiationInfo_ptr_6c4e9 {
    __Cr___allocation_result_InstantiationInfo_ptr_6c4e9::new(
        __Cr_allocator_InstantiationInfo_4c001::allocate(__alloc, __n),
        __n,
    )
}

#[inline]
pub unsafe fn __allocate_at_least_3668(
    __alloc: *mut __Cr_allocator_InstantiationInfo_d342d,
    __n: usize,
) -> __Cr___allocation_result_InstantiationInfo_ptr_c28cb {
    __Cr___allocation_result_InstantiationInfo_ptr_c28cb::new(
        __Cr_allocator_InstantiationInfo_d342d::allocate(__alloc, __n),
        __n,
    )
}

#[inline]
pub unsafe fn __allocate_at_least_7559(
    __alloc: *mut __Cr_allocator_InstantiationInfo_a0773,
    __n: usize,
) -> __Cr___allocation_result_InstantiationInfo_ptr_6bd46 {
    __Cr___allocation_result_InstantiationInfo_ptr_6bd46::new(
        __Cr_allocator_InstantiationInfo_a0773::allocate(__alloc, __n),
        __n,
    )
}

#[inline]
pub unsafe fn __allocate_at_least_e0f6(
    __alloc: *mut __Cr_allocator_InstantiationInfo_4d724,
    __n: usize,
) -> __Cr___allocation_result_InstantiationInfo_ptr_21bda {
    __Cr___allocation_result_InstantiationInfo_ptr_21bda::new(
        __Cr_allocator_InstantiationInfo_4d724::allocate(__alloc, __n),
        __n,
    )
}

#[inline]
pub unsafe fn __allocate_at_least_452e(
    __alloc: *mut __Cr_allocator_InstantiationInfo_77d43,
    __n: usize,
) -> __Cr___allocation_result_InstantiationInfo_ptr_b021b {
    __Cr___allocation_result_InstantiationInfo_ptr_b021b::new(
        __Cr_allocator_InstantiationInfo_77d43::allocate(__alloc, __n),
        __n,
    )
}

#[inline]
pub unsafe fn __allocate_at_least_a8ae(
    __alloc: *mut __Cr_allocator_InstantiationInfo_4a470,
    __n: usize,
) -> __Cr___allocation_result_InstantiationInfo_ptr_10e5c {
    __Cr___allocation_result_InstantiationInfo_ptr_10e5c::new(
        __Cr_allocator_InstantiationInfo_4a470::allocate(__alloc, __n),
        __n,
    )
}

#[inline]
pub unsafe fn __allocate_at_least_654a(
    __alloc: *mut __Cr_allocator_InstantiationInfo_d04da,
    __n: usize,
) -> __Cr___allocation_result_InstantiationInfo_ptr_7f8e3 {
    __Cr___allocation_result_InstantiationInfo_ptr_7f8e3::new(
        __Cr_allocator_InstantiationInfo_d04da::allocate(__alloc, __n),
        __n,
    )
}

#[inline]
pub unsafe fn __allocate_at_least_3b7b(
    __alloc: *mut __Cr_allocator_InstantiationInfo_4c1fc,
    __n: usize,
) -> __Cr___allocation_result_InstantiationInfo_ptr_a5ada {
    __Cr___allocation_result_InstantiationInfo_ptr_a5ada::new(
        __Cr_allocator_InstantiationInfo_4c1fc::allocate(__alloc, __n),
        __n,
    )
}

#[inline]
pub unsafe fn __allocate_at_least_1051(
    __alloc: *mut __Cr_allocator_InstantiationInfo_c19dc,
    __n: usize,
) -> __Cr___allocation_result_InstantiationInfo_ptr_4834e {
    __Cr___allocation_result_InstantiationInfo_ptr_4834e::new(
        __Cr_allocator_InstantiationInfo_c19dc::allocate(__alloc, __n),
        __n,
    )
}

#[inline]
pub unsafe fn __allocate_at_least_01b1(
    __alloc: *mut __Cr_allocator_InstantiationInfo_c462e,
    __n: usize,
) -> __Cr___allocation_result_InstantiationInfo_ptr_4572b {
    __Cr___allocation_result_InstantiationInfo_ptr_4572b::new(
        __Cr_allocator_InstantiationInfo_c462e::allocate(__alloc, __n),
        __n,
    )
}

#[inline]
pub unsafe fn __allocate_at_least_dab0(
    __alloc: *mut __Cr_allocator_InstantiationInfo_c37ff,
    __n: usize,
) -> __Cr___allocation_result_InstantiationInfo_ptr_be879 {
    __Cr___allocation_result_InstantiationInfo_ptr_be879::new(
        __Cr_allocator_InstantiationInfo_c37ff::allocate(__alloc, __n),
        __n,
    )
}

#[inline]
pub unsafe fn __allocate_at_least_3cd7(
    __alloc: *mut __Cr_allocator_InstantiationInfo_b4e96,
    __n: usize,
) -> __Cr___allocation_result_InstantiationInfo_ptr_17527 {
    __Cr___allocation_result_InstantiationInfo_ptr_17527::new(
        __Cr_allocator_InstantiationInfo_b4e96::allocate(__alloc, __n),
        __n,
    )
}

#[inline]
pub unsafe fn __allocate_at_least_59aa(
    __alloc: *mut __Cr_allocator_InstantiationInfo_1c79e,
    __n: usize,
) -> __Cr___allocation_result_InstantiationInfo_ptr_b9a74 {
    __Cr___allocation_result_InstantiationInfo_ptr_b9a74::new(
        __Cr_allocator_InstantiationInfo_1c79e::allocate(__alloc, __n),
        __n,
    )
}

#[inline]
pub unsafe fn __allocate_at_least_1fa8(
    __alloc: *mut __Cr_allocator_InstantiationInfo_57bc6,
    __n: usize,
) -> __Cr___allocation_result_InstantiationInfo_ptr_3fde9 {
    __Cr___allocation_result_InstantiationInfo_ptr_3fde9::new(
        __Cr_allocator_InstantiationInfo_57bc6::allocate(__alloc, __n),
        __n,
    )
}

#[inline]
pub unsafe fn __allocate_at_least_c2aa(
    __alloc: *mut __Cr_allocator_InstantiationInfo_6feea,
    __n: usize,
) -> __Cr___allocation_result_InstantiationInfo_ptr_e587e {
    __Cr___allocation_result_InstantiationInfo_ptr_e587e::new(
        __Cr_allocator_InstantiationInfo_6feea::allocate(__alloc, __n),
        __n,
    )
}

#[inline]
pub unsafe fn __allocate_at_least_1f13(
    __alloc: *mut __Cr_allocator_InstantiationInfo_8782a,
    __n: usize,
) -> __Cr___allocation_result_InstantiationInfo_ptr_a7f45 {
    __Cr___allocation_result_InstantiationInfo_ptr_a7f45::new(
        __Cr_allocator_InstantiationInfo_8782a::allocate(__alloc, __n),
        __n,
    )
}

#[inline]
pub unsafe fn __allocate_at_least_e510(
    __alloc: *mut __Cr_allocator_InstantiationInfo_e7b66,
    __n: usize,
) -> __Cr___allocation_result_InstantiationInfo_ptr_1432a {
    __Cr___allocation_result_InstantiationInfo_ptr_1432a::new(
        __Cr_allocator_InstantiationInfo_e7b66::allocate(__alloc, __n),
        __n,
    )
}

#[inline]
pub unsafe fn __allocate_at_least_f24b(
    __alloc: *mut __Cr_allocator_InstantiationInfo_272bc,
    __n: usize,
) -> __Cr___allocation_result_InstantiationInfo_ptr_115fb {
    __Cr___allocation_result_InstantiationInfo_ptr_115fb::new(
        __Cr_allocator_InstantiationInfo_272bc::allocate(__alloc, __n),
        __n,
    )
}

#[inline]
pub unsafe fn __allocate_at_least_ece2(
    __alloc: *mut __Cr_allocator_InstantiationInfo_c0681,
    __n: usize,
) -> __Cr___allocation_result_InstantiationInfo_ptr_40805 {
    __Cr___allocation_result_InstantiationInfo_ptr_40805::new(
        __Cr_allocator_InstantiationInfo_c0681::allocate(__alloc, __n),
        __n,
    )
}

#[inline]
pub unsafe fn __allocate_at_least_7abd(
    __alloc: *mut __Cr_allocator_InstantiationInfo_2ca35,
    __n: usize,
) -> __Cr___allocation_result_InstantiationInfo_ptr_91dbd {
    __Cr___allocation_result_InstantiationInfo_ptr_91dbd::new(
        __Cr_allocator_InstantiationInfo_2ca35::allocate(__alloc, __n),
        __n,
    )
}

#[inline]
pub unsafe fn __allocate_at_least_25bf(
    __alloc: *mut __Cr_allocator_InstantiationInfo_b09ba,
    __n: usize,
) -> __Cr___allocation_result_InstantiationInfo_ptr_0bcae {
    __Cr___allocation_result_InstantiationInfo_ptr_0bcae::new(
        __Cr_allocator_InstantiationInfo_b09ba::allocate(__alloc, __n),
        __n,
    )
}

#[inline]
pub unsafe fn __allocate_at_least_5647(
    __alloc: *mut __Cr_allocator_InstantiationInfo_2600a,
    __n: usize,
) -> __Cr___allocation_result_InstantiationInfo_ptr_39518 {
    __Cr___allocation_result_InstantiationInfo_ptr_39518::new(
        __Cr_allocator_InstantiationInfo_2600a::allocate(__alloc, __n),
        __n,
    )
}

#[inline]
pub unsafe fn __allocate_at_least_e51d(
    __alloc: *mut __Cr_allocator_InstantiationInfo_ccda7,
    __n: usize,
) -> __Cr___allocation_result_InstantiationInfo_ptr_74313 {
    __Cr___allocation_result_InstantiationInfo_ptr_74313::new(
        __Cr_allocator_InstantiationInfo_ccda7::allocate(__alloc, __n),
        __n,
    )
}

#[inline]
pub unsafe fn __allocate_at_least_6e8b(
    __alloc: *mut __Cr_allocator_InstantiationInfo_9bea0,
    __n: usize,
) -> __Cr___allocation_result_InstantiationInfo_ptr_d38cc {
    __Cr___allocation_result_InstantiationInfo_ptr_d38cc::new(
        __Cr_allocator_InstantiationInfo_9bea0::allocate(__alloc, __n),
        __n,
    )
}

#[inline]
pub unsafe fn __allocate_at_least_bfc5(
    __alloc: *mut __Cr_allocator_InstantiationInfo_4cebd,
    __n: usize,
) -> __Cr___allocation_result_InstantiationInfo_ptr_0f3c9 {
    __Cr___allocation_result_InstantiationInfo_ptr_0f3c9::new(
        __Cr_allocator_InstantiationInfo_4cebd::allocate(__alloc, __n),
        __n,
    )
}

#[inline]
pub unsafe fn __allocate_at_least_767b(
    __alloc: *mut __Cr_allocator_InstantiationInfo_6e622,
    __n: usize,
) -> __Cr___allocation_result_InstantiationInfo_ptr_431e4 {
    __Cr___allocation_result_InstantiationInfo_ptr_431e4::new(
        __Cr_allocator_InstantiationInfo_6e622::allocate(__alloc, __n),
        __n,
    )
}

#[inline]
pub unsafe fn __allocate_at_least_bc3e(
    __alloc: *mut __Cr_allocator_InstantiationInfo_60d85,
    __n: usize,
) -> __Cr___allocation_result_InstantiationInfo_ptr_d1aec {
    __Cr___allocation_result_InstantiationInfo_ptr_d1aec::new(
        __Cr_allocator_InstantiationInfo_60d85::allocate(__alloc, __n),
        __n,
    )
}

#[inline]
pub unsafe fn __allocate_at_least_0fc0(
    __alloc: *mut __Cr_allocator_InstantiationInfo_e6f6c,
    __n: usize,
) -> __Cr___allocation_result_InstantiationInfo_ptr_a7fbe {
    __Cr___allocation_result_InstantiationInfo_ptr_a7fbe::new(
        __Cr_allocator_InstantiationInfo_e6f6c::allocate(__alloc, __n),
        __n,
    )
}

#[inline]
pub unsafe fn __allocate_at_least_6dfe(
    __alloc: *mut __Cr_allocator_InstantiationInfo_4e9d8,
    __n: usize,
) -> __Cr___allocation_result_InstantiationInfo_ptr_911a5 {
    __Cr___allocation_result_InstantiationInfo_ptr_911a5::new(
        __Cr_allocator_InstantiationInfo_4e9d8::allocate(__alloc, __n),
        __n,
    )
}

#[inline]
pub unsafe fn __allocate_at_least_a07d(
    __alloc: *mut __Cr_allocator_InstantiationInfo_43040,
    __n: usize,
) -> __Cr___allocation_result_InstantiationInfo_ptr_a3aff {
    __Cr___allocation_result_InstantiationInfo_ptr_a3aff::new(
        __Cr_allocator_InstantiationInfo_43040::allocate(__alloc, __n),
        __n,
    )
}

#[inline]
pub unsafe fn __allocate_at_least_aeb7(__alloc: *mut allocator_eb02, __n: usize) -> __allocation_result_63da {
    __allocation_result_63da::new(allocator_eb02::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_470b(
    __alloc: *mut allocator_DefaultExportKind,
    __n: usize,
) -> __allocation_result_DefaultExportKind_ptr {
    __allocation_result_DefaultExportKind_ptr::new(allocator_DefaultExportKind::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_6e9f(
    __alloc: *mut allocator_DriverActionKind,
    __n: usize,
) -> __allocation_result_DriverActionKind_ptr {
    __allocation_result_DriverActionKind_ptr::new(allocator_DriverActionKind::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_8343(
    __alloc: *mut allocator_DriverActionSpec,
    __n: usize,
) -> __allocation_result_DriverActionSpec_ptr {
    __allocation_result_DriverActionSpec_ptr::new(allocator_DriverActionSpec::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_1cb5(
    __alloc: *mut allocator_EdgeKind,
    __n: usize,
) -> __allocation_result_EdgeKind_ptr {
    __allocation_result_EdgeKind_ptr::new(allocator_EdgeKind::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_f4d3(
    __alloc: *mut allocator_EdgeSpec,
    __n: usize,
) -> __allocation_result_EdgeSpec_ptr {
    __allocation_result_EdgeSpec_ptr::new(allocator_EdgeSpec::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_allocator_OpKind_a1d0(
    __alloc: *mut allocator_OpKind,
    __n: usize,
) -> __allocation_result_OpKind_ptr {
    __allocation_result_OpKind_ptr::new(allocator_OpKind::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_912f(
    __alloc: *mut allocator_SourceModuleSpec,
    __n: usize,
) -> __allocation_result_SourceModuleSpec_ptr {
    __allocation_result_SourceModuleSpec_ptr::new(allocator_SourceModuleSpec::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_ded8(
    __alloc: *mut allocator_StmtSpec,
    __n: usize,
) -> __allocation_result_StmtSpec_ptr {
    __allocation_result_StmtSpec_ptr::new(allocator_StmtSpec::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_0295(
    __alloc: *mut allocator_SyntheticModuleKind,
    __n: usize,
) -> __allocation_result_SyntheticModuleKind_ptr {
    __allocation_result_SyntheticModuleKind_ptr::new(allocator_SyntheticModuleKind::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_e79e(
    __alloc: *mut allocator_ThenSettleKind,
    __n: usize,
) -> __allocation_result_ThenSettleKind_ptr {
    __allocation_result_ThenSettleKind_ptr::new(allocator_ThenSettleKind::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_2b55(
    __alloc: *mut allocator_WrapperKind,
    __n: usize,
) -> __allocation_result_WrapperKind_ptr {
    __allocation_result_WrapperKind_ptr::new(allocator_WrapperKind::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_ff16(
    __alloc: *mut allocator_Global_Function,
    __n: usize,
) -> __allocation_result_Global_Function_ptr {
    __allocation_result_Global_Function_ptr::new(allocator_Global_Function::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_6aab(
    __alloc: *mut allocator_Global_Module,
    __n: usize,
) -> __allocation_result_Global_Module_ptr {
    __allocation_result_Global_Module_ptr::new(allocator_Global_Module::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_66f7(
    __alloc: *mut allocator_Isolate_ptr,
    __n: usize,
) -> __allocation_result_Isolate_ptr_ptr {
    __allocation_result_Isolate_ptr_ptr::new(allocator_Isolate_ptr::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_9d6a(
    __alloc: *mut allocator_Local_String_,
    __n: usize,
) -> __allocation_result_Local_String__ptr {
    __allocation_result_Local_String__ptr::new(allocator_Local_String_::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_faff(
    __alloc: *mut allocator_TracedReference_Object,
    __n: usize,
) -> __allocation_result_TracedReference_Object_ptr {
    __allocation_result_TracedReference_Object_ptr::new(allocator_TracedReference_Object::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_6cd9(
    __alloc: *mut allocator_SharedFlag,
    __n: usize,
) -> __allocation_result_SharedFlag_ptr {
    __allocation_result_SharedFlag_ptr::new(allocator_SharedFlag::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_229c(
    __alloc: *mut allocator_ThreadId,
    __n: usize,
) -> __allocation_result_ThreadId_ptr {
    __allocation_result_ThreadId_ptr::new(allocator_ThreadId::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_c03f(
    __alloc: *mut allocator_TestClass1,
    __n: usize,
) -> __allocation_result_TestClass1_ptr {
    __allocation_result_TestClass1_ptr::new(allocator_TestClass1::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_e76c(
    __alloc: *mut allocator_Location,
    __n: usize,
) -> __allocation_result_Location_ptr {
    __allocation_result_Location_ptr::new(allocator_Location::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_9f74(
    __alloc: *mut allocator_ScopeType,
    __n: usize,
) -> __allocation_result_ScopeType_ptr {
    __allocation_result_ScopeType_ptr::new(allocator_ScopeType::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_a710(
    __alloc: *mut allocator_ObjectRequest,
    __n: usize,
) -> __allocation_result_ObjectRequest_ptr {
    __allocation_result_ObjectRequest_ptr::new(allocator_ObjectRequest::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_ece8(
    __alloc: *mut allocator_SnapshotScopeId,
    __n: usize,
) -> __allocation_result_SnapshotScopeId_ptr {
    __allocation_result_SnapshotScopeId_ptr::new(allocator_SnapshotScopeId::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_75b5(
    __alloc: *mut allocator_SnapshotSourceScopeData_ptr,
    __n: usize,
) -> __Cr___allocation_result_SnapshotSourceScopeData_ptr_ptr_52660 {
    __Cr___allocation_result_SnapshotSourceScopeData_ptr_ptr_52660::new(
        allocator_SnapshotSourceScopeData_ptr::allocate(__alloc, __n),
        __n,
    )
}

#[inline]
pub unsafe fn __allocate_at_least_0ff4(
    __alloc: *mut allocator_SnapshotSourceScopeData,
    __n: usize,
) -> __allocation_result_SnapshotSourceScopeData_ptr {
    __allocation_result_SnapshotSourceScopeData_ptr::new(allocator_SnapshotSourceScopeData::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_3aad(
    __alloc: *mut allocator_TracedReferenceWrapper_ptr,
    __n: usize,
) -> __allocation_result_TracedReferenceWrapper_ptr_ptr {
    __allocation_result_TracedReferenceWrapper_ptr_ptr::new(
        allocator_TracedReferenceWrapper_ptr::allocate(__alloc, __n),
        __n,
    )
}

#[inline]
pub unsafe fn __allocate_at_least_af8e(
    __alloc: *mut allocator_VariableDefinition,
    __n: usize,
) -> __allocation_result_VariableDefinition_ptr {
    __allocation_result_VariableDefinition_ptr::new(allocator_VariableDefinition::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_allocator_Chunk_2687(
    __alloc: *mut __Cr_allocator_Chunk_ad100,
    __n: usize,
) -> __Cr___allocation_result_Chunk_ptr_2fb08 {
    __Cr___allocation_result_Chunk_ptr_2fb08::new(__Cr_allocator_Chunk_ad100::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_3d8d(
    __alloc: *mut allocator_DirectHandleUnchecked_HeapNumber,
    __n: usize,
) -> __allocation_result_a412 {
    __allocation_result_a412::new(allocator_DirectHandleUnchecked_HeapNumber::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_8265(
    __alloc: *mut allocator_DirectHandleUnchecked_JSObject,
    __n: usize,
) -> __allocation_result_e5de {
    __allocation_result_e5de::new(allocator_DirectHandleUnchecked_JSObject::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_1b9e(
    __alloc: *mut allocator_FeedbackSlot,
    __n: usize,
) -> __allocation_result_FeedbackSlot_ptr {
    __allocation_result_FeedbackSlot_ptr::new(allocator_FeedbackSlot::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_5a9b(
    __alloc: *mut allocator_FlagAndName,
    __n: usize,
) -> __allocation_result_FlagAndName_ptr {
    __allocation_result_FlagAndName_ptr::new(allocator_FlagAndName::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_0ee5(
    __alloc: *mut allocator_Handle_FixedArray,
    __n: usize,
) -> __allocation_result_Handle_FixedArray_ptr {
    __allocation_result_Handle_FixedArray_ptr::new(allocator_Handle_FixedArray::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_4f6d(
    __alloc: *mut allocator_Handle_HeapNumber,
    __n: usize,
) -> __allocation_result_Handle_HeapNumber_ptr {
    __allocation_result_Handle_HeapNumber_ptr::new(allocator_Handle_HeapNumber::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_d8d2(
    __alloc: *mut allocator_Handle_JSArray,
    __n: usize,
) -> __allocation_result_Handle_JSArray_ptr {
    __allocation_result_Handle_JSArray_ptr::new(allocator_Handle_JSArray::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_ffe9(
    __alloc: *mut allocator_Handle_Map,
    __n: usize,
) -> __allocation_result_Handle_Map_ptr {
    __allocation_result_Handle_Map_ptr::new(allocator_Handle_Map::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_790d(
    __alloc: *mut allocator_Handle_String_,
    __n: usize,
) -> __allocation_result_Handle_String__ptr {
    __allocation_result_Handle_String__ptr::new(allocator_Handle_String_::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_0d92(
    __alloc: *mut allocator_Handle_WasmExportedFunction,
    __n: usize,
) -> __allocation_result_Handle_WasmExportedFunction_ptr {
    __allocation_result_Handle_WasmExportedFunction_ptr::new(
        allocator_Handle_WasmExportedFunction::allocate(__alloc, __n),
        __n,
    )
}

#[inline]
pub unsafe fn __allocate_at_least_2d98(
    __alloc: *mut allocator_LocalUnchecked_FixedArray,
    __n: usize,
) -> __allocation_result_LocalUnchecked_FixedArray_ptr {
    __allocation_result_LocalUnchecked_FixedArray_ptr::new(
        allocator_LocalUnchecked_FixedArray::allocate(__alloc, __n),
        __n,
    )
}

#[inline]
pub unsafe fn __allocate_at_least_06b0(
    __alloc: *mut allocator_MicrotaskQueueTestConfig,
    __n: usize,
) -> __allocation_result_MicrotaskQueueTestConfig_ptr {
    __allocation_result_MicrotaskQueueTestConfig_ptr::new(
        allocator_MicrotaskQueueTestConfig::allocate(__alloc, __n),
        __n,
    )
}

#[inline]
pub unsafe fn __allocate_at_least_207d(
    __alloc: *mut allocator_ParkedThread_ptr,
    __n: usize,
) -> __allocation_result_ParkedThread_ptr_ptr {
    __allocation_result_ParkedThread_ptr_ptr::new(allocator_ParkedThread_ptr::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_aaca(
    __alloc: *mut allocator_PositionTableEntry,
    __n: usize,
) -> __allocation_result_PositionTableEntry_ptr {
    __allocation_result_PositionTableEntry_ptr::new(allocator_PositionTableEntry::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_f7d9(
    __alloc: *mut allocator_PropertyDetails,
    __n: usize,
) -> __allocation_result_PropertyDetails_ptr {
    __allocation_result_PropertyDetails_ptr::new(allocator_PropertyDetails::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_eb7d(
    __alloc: *mut allocator_Register,
    __n: usize,
) -> __allocation_result_Register_ptr {
    __allocation_result_Register_ptr::new(allocator_Register::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_e468(
    __alloc: *mut allocator_RunningThread_ptr,
    __n: usize,
) -> __allocation_result_RunningThread_ptr_ptr {
    __allocation_result_RunningThread_ptr_ptr::new(allocator_RunningThread_ptr::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_e83a(
    __alloc: *mut allocator_FunctionId,
    __n: usize,
) -> __allocation_result_FunctionId_ptr {
    __allocation_result_FunctionId_ptr::new(allocator_FunctionId::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_f7c3(
    __alloc: *mut allocator_Segment_ptr,
    __n: usize,
) -> __allocation_result_Segment_ptr_ptr {
    __allocation_result_Segment_ptr_ptr::new(allocator_Segment_ptr::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_1a46(
    __alloc: *mut allocator_SegmentBase,
    __n: usize,
) -> __allocation_result_SegmentBase_ptr {
    __allocation_result_SegmentBase_ptr::new(allocator_SegmentBase::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_cb53(
    __alloc: *mut allocator_Tagged_FixedArray,
    __n: usize,
) -> __allocation_result_Tagged_FixedArray_ptr {
    __allocation_result_Tagged_FixedArray_ptr::new(allocator_Tagged_FixedArray::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_allocator_Value_cd12(
    __alloc: *mut __Cr_allocator_Value_e93dc,
    __n: usize,
) -> __Cr___allocation_result_Value_ptr_03297 {
    __Cr___allocation_result_Value_ptr_03297::new(__Cr_allocator_Value_e93dc::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_c197(
    __alloc: *mut allocator_WasmCodePointer,
    __n: usize,
) -> __allocation_result_WasmCodePointer_ptr {
    __allocation_result_WasmCodePointer_ptr::new(allocator_WasmCodePointer::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_38e6(
    __alloc: *mut allocator_XMMRegister,
    __n: usize,
) -> __allocation_result_XMMRegister_ptr {
    __allocation_result_XMMRegister_ptr::new(allocator_XMMRegister::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_0318(
    __alloc: *mut allocator_ParameterType,
    __n: usize,
) -> __allocation_result_ParameterType_ptr {
    __allocation_result_ParameterType_ptr::new(allocator_ParameterType::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_3127(
    __alloc: *mut allocator_AllocatedOperand,
    __n: usize,
) -> __allocation_result_AllocatedOperand_ptr {
    __allocation_result_AllocatedOperand_ptr::new(allocator_AllocatedOperand::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_8d6b(
    __alloc: *mut allocator_ConstantOperand,
    __n: usize,
) -> __allocation_result_ConstantOperand_ptr {
    __allocation_result_ConstantOperand_ptr::new(allocator_ConstantOperand::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_f582(
    __alloc: *mut allocator_ElementAccess,
    __n: usize,
) -> __allocation_result_ElementAccess_ptr {
    __allocation_result_ElementAccess_ptr::new(allocator_ElementAccess::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_3562(
    __alloc: *mut allocator_FeedbackSource,
    __n: usize,
) -> __allocation_result_FeedbackSource_ptr {
    __allocation_result_FeedbackSource_ptr::new(allocator_FeedbackSource::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_8ac9(
    __alloc: *mut allocator_FrameStateDescriptor_ptr_ptr,
    __n: usize,
) -> __allocation_result_FrameStateDescriptor_ptr_ptr_ptr {
    __allocation_result_FrameStateDescriptor_ptr_ptr_ptr::new(
        allocator_FrameStateDescriptor_ptr_ptr::allocate(__alloc, __n),
        __n,
    )
}

#[inline]
pub unsafe fn __allocate_at_least_7a55(
    __alloc: *mut allocator_Instruction_ptr_ptr,
    __n: usize,
) -> __allocation_result_Instruction_ptr_ptr_ptr {
    __allocation_result_Instruction_ptr_ptr_ptr::new(allocator_Instruction_ptr_ptr::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_80c2(
    __alloc: *mut allocator_InstructionOperand,
    __n: usize,
) -> __allocation_result_InstructionOperand_ptr {
    __allocation_result_InstructionOperand_ptr::new(allocator_InstructionOperand::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_0e4c(
    __alloc: *mut allocator_BlockCompletion,
    __n: usize,
) -> __allocation_result_BlockCompletion_ptr {
    __allocation_result_BlockCompletion_ptr::new(allocator_BlockCompletion::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_6486(
    __alloc: *mut allocator_LoopData,
    __n: usize,
) -> __allocation_result_LoopData_ptr {
    __allocation_result_LoopData_ptr::new(allocator_LoopData::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_980a(
    __alloc: *mut allocator_PersistentMap_i32_i32,
    __n: usize,
) -> __allocation_result_PersistentMap_i32_i32_ptr {
    __allocation_result_PersistentMap_i32_i32_ptr::new(allocator_PersistentMap_i32_i32::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_423a(
    __alloc: *mut allocator_WriteBarrierKind,
    __n: usize,
) -> __allocation_result_WriteBarrierKind_ptr {
    __allocation_result_WriteBarrierKind_ptr::new(allocator_WriteBarrierKind::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_b664(
    __alloc: *mut __Cr_allocator_SharedOperator_e1a16,
    __n: usize,
) -> __Cr___allocation_result_SharedOperator_ptr_e62bb {
    __Cr___allocation_result_SharedOperator_ptr_e62bb::new(
        __Cr_allocator_SharedOperator_e1a16::allocate(__alloc, __n),
        __n,
    )
}

#[inline]
pub unsafe fn __allocate_at_least_cc05(
    __alloc: *mut __Cr_allocator_SharedOperator_da978,
    __n: usize,
) -> __Cr___allocation_result_SharedOperator_ptr_da1a7 {
    __Cr___allocation_result_SharedOperator_ptr_da1a7::new(
        __Cr_allocator_SharedOperator_da978::allocate(__alloc, __n),
        __n,
    )
}

#[inline]
pub unsafe fn __allocate_at_least_9c79(
    __alloc: *mut allocator_PureOperator,
    __n: usize,
) -> __allocation_result_PureOperator_ptr {
    __allocation_result_PureOperator_ptr::new(allocator_PureOperator::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_f785(
    __alloc: *mut allocator_BinaryOperation,
    __n: usize,
) -> __allocation_result_BinaryOperation_ptr {
    __allocation_result_BinaryOperation_ptr::new(allocator_BinaryOperation::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_9ea5(
    __alloc: *mut allocator_LoadWithToInt64Extension,
    __n: usize,
) -> __allocation_result_LoadWithToInt64Extension_ptr {
    __allocation_result_LoadWithToInt64Extension_ptr::new(
        allocator_LoadWithToInt64Extension::allocate(__alloc, __n),
        __n,
    )
}

#[inline]
pub unsafe fn __allocate_at_least_7424(
    __alloc: *mut allocator_MachInst2,
    __n: usize,
) -> __allocation_result_MachInst2_ptr {
    __allocation_result_MachInst2_ptr::new(allocator_MachInst2::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_d49c(
    __alloc: *mut allocator_MemoryAccess,
    __n: usize,
) -> __allocation_result_MemoryAccess_ptr {
    __allocation_result_MemoryAccess_ptr::new(allocator_MemoryAccess::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_0d26(
    __alloc: *mut allocator_AddOrSub128,
    __n: usize,
) -> __allocation_result_AddOrSub128_ptr {
    __allocation_result_AddOrSub128_ptr::new(allocator_AddOrSub128::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_75ad(
    __alloc: *mut allocator_ArchShuffle,
    __n: usize,
) -> __allocation_result_ArchShuffle_ptr {
    __allocation_result_ArchShuffle_ptr::new(allocator_ArchShuffle::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_8fc2(
    __alloc: *mut __Cr_allocator_Block_ptr_8552e,
    __n: usize,
) -> __allocation_result_Block_ptr_ptr {
    __allocation_result_Block_ptr_ptr::new(__Cr_allocator_Block_ptr_8552e::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_cf92(
    __alloc: *mut allocator_BoundedLoop,
    __n: usize,
) -> __allocation_result_BoundedLoop_ptr {
    __allocation_result_BoundedLoop_ptr::new(allocator_BoundedLoop::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_3147(
    __alloc: *mut allocator_BoundedPartialLoop,
    __n: usize,
) -> __allocation_result_BoundedPartialLoop_ptr {
    __allocation_result_BoundedPartialLoop_ptr::new(allocator_BoundedPartialLoop::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_fe80(
    __alloc: *mut allocator_Float32Type,
    __n: usize,
) -> __allocation_result_Float32Type_ptr {
    __allocation_result_Float32Type_ptr::new(allocator_Float32Type::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_defd_allocator_Float64Type_ref(
    __alloc: *mut allocator_Float64Type,
    __n: usize,
) -> __allocation_result_Float64Type_ptr {
    __allocation_result_Float64Type_ptr::new(allocator_Float64Type::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_17f2(
    __alloc: *mut allocator_OverflowBinopOp,
    __n: usize,
) -> __allocation_result_OverflowBinopOp_ptr {
    __allocation_result_OverflowBinopOp_ptr::new(allocator_OverflowBinopOp::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_6a8b(
    __alloc: *mut allocator_ShuffleWithZeroInput,
    __n: usize,
) -> __allocation_result_ShuffleWithZeroInput_ptr {
    __allocation_result_ShuffleWithZeroInput_ptr::new(allocator_ShuffleWithZeroInput::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_e204(
    __alloc: *mut allocator_SwizzleConstants,
    __n: usize,
) -> __allocation_result_SwizzleConstants_ptr {
    __allocation_result_SwizzleConstants_ptr::new(allocator_SwizzleConstants::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_d39c(
    __alloc: *mut allocator_Word32Type,
    __n: usize,
) -> __allocation_result_Word32Type_ptr {
    __allocation_result_Word32Type_ptr::new(allocator_Word32Type::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_6ba4(
    __alloc: *mut allocator_Word64Type,
    __n: usize,
) -> __allocation_result_Word64Type_ptr {
    __allocation_result_Word64Type_ptr::new(allocator_Word64Type::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_f027(
    __alloc: *mut allocator_RegisterTransfer,
    __n: usize,
) -> __allocation_result_RegisterTransfer_ptr {
    __allocation_result_RegisterTransfer_ptr::new(allocator_RegisterTransfer::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_fe2c(
    __alloc: *mut allocator_GoldenCase,
    __n: usize,
) -> __allocation_result_GoldenCase_ptr {
    __allocation_result_GoldenCase_ptr::new(allocator_GoldenCase::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_d497(
    __alloc: *mut allocator_TestCaseData,
    __n: usize,
) -> __allocation_result_TestCaseData_ptr {
    __allocation_result_TestCaseData_ptr::new(allocator_TestCaseData::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_d120(
    __alloc: *mut allocator_StackEntry,
    __n: usize,
) -> __allocation_result_StackEntry_ptr {
    __allocation_result_StackEntry_ptr::new(allocator_StackEntry::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_allocator_Flag_7ef3(
    __alloc: *mut allocator_Flag,
    __n: usize,
) -> __allocation_result_Flag_ptr {
    __allocation_result_Flag_ptr::new(allocator_Flag::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_6203(
    __alloc: *mut allocator_Node_ptr,
    __n: usize,
) -> __allocation_result_Node_ptr_ptr {
    __allocation_result_Node_ptr_ptr::new(allocator_Node_ptr::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_8c10(
    __alloc: *mut allocator_InternalFieldData_ptr,
    __n: usize,
) -> __allocation_result_InternalFieldData_ptr_ptr {
    __allocation_result_InternalFieldData_ptr_ptr::new(allocator_InternalFieldData_ptr::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_7f25(
    __alloc: *mut allocator_OneByteResource_ptr,
    __n: usize,
) -> __allocation_result_OneByteResource_ptr_ptr {
    __allocation_result_OneByteResource_ptr_ptr::new(allocator_OneByteResource_ptr::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_c08f(
    __alloc: *mut allocator_TwoByteResource_ptr,
    __n: usize,
) -> __allocation_result_TwoByteResource_ptr_ptr {
    __allocation_result_TwoByteResource_ptr_ptr::new(allocator_TwoByteResource_ptr::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_4aa5(
    __alloc: *mut allocator_Symbol_ptr,
    __n: usize,
) -> __allocation_result_Symbol_ptr_ptr {
    __allocation_result_Symbol_ptr_ptr::__Cr_new_Symbol_ptr_ptr_usize_3ef4f(
        allocator_Symbol_ptr::__Cr_allocate_usize_04603(__alloc, __n),
        __n,
    )
}

#[inline]
pub unsafe fn __allocate_at_least_53dc(
    __alloc: *mut allocator_BreakPoint,
    __n: usize,
) -> __allocation_result_BreakPoint_ptr {
    __allocation_result_BreakPoint_ptr::new(allocator_BreakPoint::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_6736(
    __alloc: *mut allocator_BreakpointValues,
    __n: usize,
) -> __allocation_result_BreakpointValues_ptr {
    __allocation_result_BreakpointValues_ptr::new(allocator_BreakpointValues::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_853f(
    __alloc: *mut allocator_DebugSideTableEntry,
    __n: usize,
) -> __allocation_result_DebugSideTableEntry_ptr {
    __allocation_result_DebugSideTableEntry_ptr::new(allocator_DebugSideTableEntry::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_dcf1(
    __alloc: *mut allocator_AddressType,
    __n: usize,
) -> __allocation_result_AddressType_ptr {
    __allocation_result_AddressType_ptr::new(allocator_AddressType::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_609a(
    __alloc: *mut allocator_CompileType,
    __n: usize,
) -> __allocation_result_CompileType_ptr {
    __allocation_result_CompileType_ptr::new(allocator_CompileType::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_3857(
    __alloc: *mut allocator_FuzzBinopOp,
    __n: usize,
) -> __allocation_result_FuzzBinopOp_ptr {
    __allocation_result_FuzzBinopOp_ptr::new(allocator_FuzzBinopOp::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_6e6f(
    __alloc: *mut allocator_FuzzExtMulPairwiseTree,
    __n: usize,
) -> __allocation_result_FuzzExtMulPairwiseTree_ptr {
    __allocation_result_FuzzExtMulPairwiseTree_ptr::new(allocator_FuzzExtMulPairwiseTree::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_fc37(
    __alloc: *mut allocator_GenericKind,
    __n: usize,
) -> __allocation_result_GenericKind_ptr {
    __allocation_result_GenericKind_ptr::new(allocator_GenericKind::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_0d46(
    __alloc: *mut allocator_Nullability,
    __n: usize,
) -> __allocation_result_Nullability_ptr {
    __allocation_result_Nullability_ptr::new(allocator_Nullability::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_bb3c(
    __alloc: *mut allocator_TrapHandlerStyle,
    __n: usize,
) -> __allocation_result_TrapHandlerStyle_ptr {
    __allocation_result_TrapHandlerStyle_ptr::new(allocator_TrapHandlerStyle::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_a0fd(
    __alloc: *mut allocator_WasmCodeRange,
    __n: usize,
) -> __allocation_result_WasmCodeRange_ptr {
    __allocation_result_WasmCodeRange_ptr::new(allocator_WasmCodeRange::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_8d9e(
    __alloc: *mut allocator_WasmOpcode,
    __n: usize,
) -> __allocation_result_WasmOpcode_ptr {
    __allocation_result_WasmOpcode_ptr::new(allocator_WasmOpcode::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_93df(
    __alloc: *mut allocator_WasmValue,
    __n: usize,
) -> __allocation_result_WasmValue_ptr {
    __allocation_result_WasmValue_ptr::new(allocator_WasmValue::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_1973(
    __alloc: *mut allocator_FieldType,
    __n: usize,
) -> __allocation_result_FieldType_ptr {
    __allocation_result_FieldType_ptr::new(allocator_FieldType::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_allocator_Module_023a(
    __alloc: *mut allocator_Module,
    __n: usize,
) -> __allocation_result_Module_ptr {
    __allocation_result_Module_ptr::new(allocator_Module::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_1242(
    __alloc: *mut allocator_RecursionGroup,
    __n: usize,
) -> __allocation_result_RecursionGroup_ptr {
    __allocation_result_RecursionGroup_ptr::new(allocator_RecursionGroup::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_81ee(__alloc: *mut allocator_SubType, __n: usize) -> __allocation_result_SubType_ptr {
    __allocation_result_SubType_ptr::new(allocator_SubType::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_5cb4(__alloc: *mut allocator_ValType, __n: usize) -> __allocation_result_ValType_ptr {
    __allocation_result_ValType_ptr::new(allocator_ValType::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_ceb3(
    __alloc: *mut allocator_WasmModuleCompiled,
    __n: usize,
) -> __allocation_result_WasmModuleCompiled_ptr {
    __allocation_result_WasmModuleCompiled_ptr::new(allocator_WasmModuleCompiled::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_ed2c(
    __alloc: *mut allocator_WasmModuleDecoded,
    __n: usize,
) -> __allocation_result_WasmModuleDecoded_ptr {
    __allocation_result_WasmModuleDecoded_ptr::new(allocator_WasmModuleDecoded::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_e2e8(
    __alloc: *mut allocator_WasmModuleInstantiated,
    __n: usize,
) -> __allocation_result_WasmModuleInstantiated_ptr {
    __allocation_result_WasmModuleInstantiated_ptr::new(allocator_WasmModuleInstantiated::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_8f8b(
    __alloc: *mut RecyclingZoneAllocator_i32,
    __n: usize,
) -> __allocation_result_i32_ptr {
    __allocation_result_i32_ptr::new(RecyclingZoneAllocator_i32::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_e755(
    __alloc: *mut internal_RecyclingZoneAllocator_SnapshotData_ptr_2a861,
    __n: usize,
) -> __Cr___allocation_result_SnapshotData_ptr_ptr_d7ff2 {
    __Cr___allocation_result_SnapshotData_ptr_ptr_d7ff2::new(
        internal_RecyclingZoneAllocator_SnapshotData_ptr_2a861::allocate(__alloc, __n),
        __n,
    )
}

#[inline]
pub unsafe fn __allocate_at_least_dc0e(
    __alloc: *mut internal_RecyclingZoneAllocator_SnapshotData_ptr_bb3a5,
    __n: usize,
) -> __Cr___allocation_result_SnapshotData_ptr_ptr_e6ac0 {
    __Cr___allocation_result_SnapshotData_ptr_ptr_e6ac0::new(
        internal_RecyclingZoneAllocator_SnapshotData_ptr_bb3a5::allocate(__alloc, __n),
        __n,
    )
}

#[inline]
pub unsafe fn __allocate_at_least_c9cd(
    __alloc: *mut internal_RecyclingZoneAllocator_SnapshotData_ptr_2454d,
    __n: usize,
) -> __Cr___allocation_result_SnapshotData_ptr_ptr_aa4e4 {
    __Cr___allocation_result_SnapshotData_ptr_ptr_aa4e4::new(
        internal_RecyclingZoneAllocator_SnapshotData_ptr_2454d::allocate(__alloc, __n),
        __n,
    )
}

#[inline]
pub unsafe fn __allocate_at_least_04a9(
    __alloc: *mut RecyclingZoneAllocator_d769,
    __n: usize,
) -> __allocation_result_0a4f {
    __allocation_result_0a4f::new(RecyclingZoneAllocator_d769::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_3c8e(
    __alloc: *mut RecyclingZoneAllocator_SnapshotTableEntry_i32_Data_ptr,
    __n: usize,
) -> __allocation_result_7992 {
    __allocation_result_7992::new(RecyclingZoneAllocator_SnapshotTableEntry_i32_Data_ptr::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_0ab7(
    __alloc: *mut RecyclingZoneAllocator_ef76,
    __n: usize,
) -> __allocation_result_58ec {
    __allocation_result_58ec::new(RecyclingZoneAllocator_ef76::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_5384(
    __alloc: *mut internal_StrongRootAllocator_Wrapped_5e260,
    __n: usize,
) -> __allocation_result_Wrapped_ptr {
    __allocation_result_Wrapped_ptr::new(
        __Cr_allocator_Wrapped_b1da8::allocate(__alloc as *mut __Cr_allocator_Wrapped_b1da8, __n),
        __n,
    )
}

#[inline]
pub unsafe fn __allocate_at_least_ZoneIntAllocator_cccf(
    __alloc: *mut ZoneIntAllocator,
    __n: usize,
) -> __allocation_result_i32_ptr {
    __allocation_result_i32_ptr::new(ZoneIntAllocator::allocate(__alloc, __n), __n)
}
