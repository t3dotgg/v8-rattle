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
use crate::lib::__memory::allocator::{allocator_9476, allocator_adf1, allocator_string};
use crate::lib::__memory::allocator_traits::{allocator_traits_7034, allocator_traits_77e5};
use crate::lib::__new::exceptions::__throw_bad_array_new_length;
use crate::lib::__optional::optional::optional_i32;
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
use crate::src::copies::lib::__memory::allocator::{
    __Cr_allocator_u16_52d2b, allocator_CustomSpaceIndex, allocator_HeapEntry_ptr, allocator_HeapObjectHeader_ptr,
    allocator_MemoryRange, allocator_WasmModule, allocator_i32, allocator_u32, allocator_u8,
    allocator_unique_ptr_CustomSpaceBase,
};
use crate::src::copies::lib::__memory::allocator_traits::{
    allocator_traits_1cb2, allocator_traits_allocator_CustomSpaceIndex, allocator_traits_allocator_HeapObjectHeader_ptr,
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
use crate::src::torque::copies::lib::__memory::allocator::{
    allocator_4e6e, allocator_Symbol_ptr, allocator_TorqueMessage, allocator_a10f, allocator_aecf,
    allocator_vector_string,
};
use crate::src::torque::copies::lib::__memory::allocator_traits::{
    allocator_traits_04c6, allocator_traits_342b, allocator_traits_allocator_Symbol_ptr,
    allocator_traits_allocator_vector_string, allocator_traits_c916,
};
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
use crate::test_::common::copies::lib::__memory::allocator::{
    allocator_const_void_ptr, allocator_eb02, allocator_shared_ptr_ExpectationBase,
};
use crate::test_::common::copies::lib::__memory::allocator_traits::{
    allocator_traits_allocator_const_void_ptr, allocator_traits_d4f3, allocator_traits_fe66,
};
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
use crate::test_::unittests::copies::lib::__memory::allocator_traits::{
    __Cr_allocator_traits_allocator_AlignedSpace_19c1b, __Cr_allocator_traits_allocator_AlignedSpace_212ce,
    __Cr_allocator_traits_allocator_AlignedSpace_26597, __Cr_allocator_traits_allocator_AlignedSpace_2e40c,
    __Cr_allocator_traits_allocator_AlignedSpace_38224, __Cr_allocator_traits_allocator_AlignedSpace_a8904,
    __Cr_allocator_traits_allocator_AlignedSpace_ce619, __Cr_allocator_traits_allocator_AlignedSpace_f875d,
    __Cr_allocator_traits_allocator_Chunk_c9432, __Cr_allocator_traits_allocator_Chunk_e572a,
    __Cr_allocator_traits_allocator_IndexValue_2810d, __Cr_allocator_traits_allocator_IndexValue_ce9a8,
    __Cr_allocator_traits_allocator_InstantiationInfo_040f5, __Cr_allocator_traits_allocator_InstantiationInfo_06398,
    __Cr_allocator_traits_allocator_InstantiationInfo_0fb12, __Cr_allocator_traits_allocator_InstantiationInfo_1ee71,
    __Cr_allocator_traits_allocator_InstantiationInfo_26d92, __Cr_allocator_traits_allocator_InstantiationInfo_2b189,
    __Cr_allocator_traits_allocator_InstantiationInfo_30dd2, __Cr_allocator_traits_allocator_InstantiationInfo_3ec31,
    __Cr_allocator_traits_allocator_InstantiationInfo_4dd1a, __Cr_allocator_traits_allocator_InstantiationInfo_51c2b,
    __Cr_allocator_traits_allocator_InstantiationInfo_579d5, __Cr_allocator_traits_allocator_InstantiationInfo_5a05c,
    __Cr_allocator_traits_allocator_InstantiationInfo_5eb46, __Cr_allocator_traits_allocator_InstantiationInfo_62fdd,
    __Cr_allocator_traits_allocator_InstantiationInfo_7491c, __Cr_allocator_traits_allocator_InstantiationInfo_89f48,
    __Cr_allocator_traits_allocator_InstantiationInfo_8ed0e, __Cr_allocator_traits_allocator_InstantiationInfo_90ced,
    __Cr_allocator_traits_allocator_InstantiationInfo_92613, __Cr_allocator_traits_allocator_InstantiationInfo_a31a8,
    __Cr_allocator_traits_allocator_InstantiationInfo_ad493, __Cr_allocator_traits_allocator_InstantiationInfo_b2bbf,
    __Cr_allocator_traits_allocator_InstantiationInfo_b4343, __Cr_allocator_traits_allocator_InstantiationInfo_b4a39,
    __Cr_allocator_traits_allocator_InstantiationInfo_be760, __Cr_allocator_traits_allocator_InstantiationInfo_cac51,
    __Cr_allocator_traits_allocator_InstantiationInfo_cb277, __Cr_allocator_traits_allocator_InstantiationInfo_def7f,
    __Cr_allocator_traits_allocator_InstantiationInfo_e14cb, __Cr_allocator_traits_allocator_InstantiationInfo_edb87,
    __Cr_allocator_traits_allocator_InstantiationInfo_f0682, __Cr_allocator_traits_allocator_InstantiationInfo_f333a,
    __Cr_allocator_traits_allocator_InstantiationInfo_fdd5d, __Cr_allocator_traits_allocator_LeafNode_ptr_576b8,
    __Cr_allocator_traits_allocator_LeafNode_ptr_80c5c, __Cr_allocator_traits_allocator_LeafNode_ptr_82762,
    __Cr_allocator_traits_allocator_LeafNode_ptr_9237b, __Cr_allocator_traits_allocator_LeafNode_ptr_c3bb9,
    __Cr_allocator_traits_allocator_SharedOperator_196dc, __Cr_allocator_traits_allocator_SharedOperator_c2041,
    __Cr_allocator_traits_allocator_TestCase_02173, __Cr_allocator_traits_allocator_TestCase_768a2,
    __Cr_allocator_traits_allocator_TestCase_a5565, __Cr_allocator_traits_allocator_TestCase_b58d1,
    __Cr_allocator_traits_allocator_TreeNodeBase_ptr_6f37e, __Cr_allocator_traits_allocator_TreeNodeBase_ptr_76a17,
    __Cr_allocator_traits_allocator_TreeNodeBase_ptr_7bf7d, __Cr_allocator_traits_allocator_TreeNodeBase_ptr_84839,
    __Cr_allocator_traits_allocator_TreeNodeBase_ptr_bae00, __Cr_allocator_traits_allocator_Value_3ba48,
    __Cr_allocator_traits_allocator_Value_c15c0, __Cr_allocator_traits_allocator_Wrapped_973ae,
    __Cr_allocator_traits_allocator_Wrapped_9b602, __Cr_allocator_traits_allocator_shared_ptr_TestInfo_06e94,
    __Cr_allocator_traits_allocator_shared_ptr_TestInfo_0e7fa,
    __Cr_allocator_traits_allocator_shared_ptr_TestInfo_163db,
    __Cr_allocator_traits_allocator_shared_ptr_TestInfo_1651e,
    __Cr_allocator_traits_allocator_shared_ptr_TestInfo_1692c,
    __Cr_allocator_traits_allocator_shared_ptr_TestInfo_1eb79,
    __Cr_allocator_traits_allocator_shared_ptr_TestInfo_28769,
    __Cr_allocator_traits_allocator_shared_ptr_TestInfo_48d21,
    __Cr_allocator_traits_allocator_shared_ptr_TestInfo_65686,
    __Cr_allocator_traits_allocator_shared_ptr_TestInfo_69b51,
    __Cr_allocator_traits_allocator_shared_ptr_TestInfo_75542,
    __Cr_allocator_traits_allocator_shared_ptr_TestInfo_80236,
    __Cr_allocator_traits_allocator_shared_ptr_TestInfo_85421,
    __Cr_allocator_traits_allocator_shared_ptr_TestInfo_8ef71,
    __Cr_allocator_traits_allocator_shared_ptr_TestInfo_9318e,
    __Cr_allocator_traits_allocator_shared_ptr_TestInfo_a1cd0,
    __Cr_allocator_traits_allocator_shared_ptr_TestInfo_a204e,
    __Cr_allocator_traits_allocator_shared_ptr_TestInfo_a4f6b,
    __Cr_allocator_traits_allocator_shared_ptr_TestInfo_b0621,
    __Cr_allocator_traits_allocator_shared_ptr_TestInfo_b0684,
    __Cr_allocator_traits_allocator_shared_ptr_TestInfo_b4396,
    __Cr_allocator_traits_allocator_shared_ptr_TestInfo_b7811,
    __Cr_allocator_traits_allocator_shared_ptr_TestInfo_c95c2,
    __Cr_allocator_traits_allocator_shared_ptr_TestInfo_ca19d,
    __Cr_allocator_traits_allocator_shared_ptr_TestInfo_d34c0,
    __Cr_allocator_traits_allocator_shared_ptr_TestInfo_d734c,
    __Cr_allocator_traits_allocator_shared_ptr_TestInfo_dc52b,
    __Cr_allocator_traits_allocator_shared_ptr_TestInfo_df4c4,
    __Cr_allocator_traits_allocator_shared_ptr_TestInfo_e335e,
    __Cr_allocator_traits_allocator_shared_ptr_TestInfo_f0bc5,
    __Cr_allocator_traits_allocator_shared_ptr_TestInfo_f6eed,
    __Cr_allocator_traits_allocator_shared_ptr_TestInfo_f73ee,
    __Cr_allocator_traits_allocator_shared_ptr_TestInfo_f9f2b, __Cr_allocator_traits_f1b3_cf1b3,
    __Cr_allocator_traits_f702_ff702, allocator_traits_00ca, allocator_traits_010a, allocator_traits_02c3,
    allocator_traits_03d6, allocator_traits_03e2, allocator_traits_0501, allocator_traits_058e, allocator_traits_07c6,
    allocator_traits_087d, allocator_traits_089f, allocator_traits_08d8, allocator_traits_093e, allocator_traits_0a22,
    allocator_traits_0a76, allocator_traits_0af8, allocator_traits_0b82, allocator_traits_0caa, allocator_traits_0e09,
    allocator_traits_0f2d, allocator_traits_1065, allocator_traits_1331, allocator_traits_1386, allocator_traits_139a,
    allocator_traits_1673, allocator_traits_16b3, allocator_traits_1842, allocator_traits_1ab5, allocator_traits_1ab6,
    allocator_traits_1aef, allocator_traits_1b3c, allocator_traits_1e05, allocator_traits_20f0, allocator_traits_21a6,
    allocator_traits_233c, allocator_traits_23e3, allocator_traits_24e9, allocator_traits_25f8, allocator_traits_2800,
    allocator_traits_2887, allocator_traits_289a, allocator_traits_2bea, allocator_traits_2c66, allocator_traits_2da6,
    allocator_traits_2ebf, allocator_traits_30c9, allocator_traits_31a6, allocator_traits_3276, allocator_traits_3432,
    allocator_traits_356e, allocator_traits_3717, allocator_traits_37a4, allocator_traits_3816, allocator_traits_382c,
    allocator_traits_395e, allocator_traits_39c4, allocator_traits_3aa8, allocator_traits_3ac8, allocator_traits_3b17,
    allocator_traits_3b36, allocator_traits_3b62, allocator_traits_3d68, allocator_traits_402f, allocator_traits_40bb,
    allocator_traits_40c9, allocator_traits_4135, allocator_traits_41ab, allocator_traits_4237, allocator_traits_43a1,
    allocator_traits_43be, allocator_traits_44d4, allocator_traits_450d, allocator_traits_453f, allocator_traits_4776,
    allocator_traits_4953, allocator_traits_4989, allocator_traits_4b7f, allocator_traits_4b9e, allocator_traits_4ba0,
    allocator_traits_4bd9, allocator_traits_4c15, allocator_traits_4c40, allocator_traits_4cf6, allocator_traits_4dcf,
    allocator_traits_4df1, allocator_traits_4ef9, allocator_traits_4f5f, allocator_traits_4f89, allocator_traits_525b,
    allocator_traits_5387, allocator_traits_5448, allocator_traits_54bc, allocator_traits_55f2, allocator_traits_5961,
    allocator_traits_59b6, allocator_traits_5b9b, allocator_traits_5c54, allocator_traits_5ed0, allocator_traits_5ee9,
    allocator_traits_5f1b, allocator_traits_5f42, allocator_traits_60d7, allocator_traits_610d, allocator_traits_61b7,
    allocator_traits_6373, allocator_traits_6563, allocator_traits_66da, allocator_traits_6738, allocator_traits_6824,
    allocator_traits_691e, allocator_traits_69af, allocator_traits_6c13, allocator_traits_6c44, allocator_traits_6ccf,
    allocator_traits_6f41, allocator_traits_7082, allocator_traits_7139, allocator_traits_72bf, allocator_traits_732b,
    allocator_traits_74ff, allocator_traits_76c6, allocator_traits_76c9, allocator_traits_7765, allocator_traits_786e,
    allocator_traits_7925, allocator_traits_797b, allocator_traits_7982, allocator_traits_7a50, allocator_traits_7b2e,
    allocator_traits_7c2d, allocator_traits_7d3b, allocator_traits_7df7, allocator_traits_7e6f, allocator_traits_802f,
    allocator_traits_8099, allocator_traits_8100, allocator_traits_819a, allocator_traits_81fa, allocator_traits_8403,
    allocator_traits_85af, allocator_traits_8600, allocator_traits_867a, allocator_traits_871c, allocator_traits_876c,
    allocator_traits_87e7, allocator_traits_89aa, allocator_traits_8be0, allocator_traits_8c77, allocator_traits_8c8a,
    allocator_traits_8cbf, allocator_traits_8f5b, allocator_traits_9089, allocator_traits_9094, allocator_traits_911e,
    allocator_traits_92be, allocator_traits_9370, allocator_traits_9393, allocator_traits_9488, allocator_traits_9a8d,
    allocator_traits_9b20, allocator_traits_9ce5, allocator_traits_9f84, allocator_traits_9ff2, allocator_traits_a3f5,
    allocator_traits_a4e9, allocator_traits_a5fb, allocator_traits_a6a0, allocator_traits_a6b7, allocator_traits_a75e,
    allocator_traits_a763, allocator_traits_a7eb, allocator_traits_a888, allocator_traits_a8cc, allocator_traits_aade,
    allocator_traits_ae3e, allocator_traits_ae81, allocator_traits_allocator_ASTNode,
    allocator_traits_allocator_ASTNode_ptr, allocator_traits_allocator_AddOrSub128,
    allocator_traits_allocator_AddState, allocator_traits_allocator_AddressType,
    allocator_traits_allocator_AlignedType_1, allocator_traits_allocator_AlignedType_2,
    allocator_traits_allocator_AllocatedOperand, allocator_traits_allocator_Allocation,
    allocator_traits_allocator_AnyInvocable_fn, allocator_traits_allocator_ArchShuffle,
    allocator_traits_allocator_BinaryOperation, allocator_traits_allocator_Block,
    allocator_traits_allocator_BlockCompletion, allocator_traits_allocator_BoundedLoop,
    allocator_traits_allocator_BoundedPartialLoop, allocator_traits_allocator_BreakPoint,
    allocator_traits_allocator_BreakpointValues, allocator_traits_allocator_CompileType,
    allocator_traits_allocator_ConstantOperand, allocator_traits_allocator_CopyableAny,
    allocator_traits_allocator_DebugSideTableEntry, allocator_traits_allocator_DefaultExportKind,
    allocator_traits_allocator_DictionaryEntry_string, allocator_traits_allocator_DriverActionKind,
    allocator_traits_allocator_DriverActionSpec, allocator_traits_allocator_Edge, allocator_traits_allocator_EdgeKind,
    allocator_traits_allocator_EdgeSpec, allocator_traits_allocator_ElementAccess, allocator_traits_allocator_Entry,
    allocator_traits_allocator_FeedbackSlot, allocator_traits_allocator_FeedbackSource,
    allocator_traits_allocator_FieldType, allocator_traits_allocator_FilePathAndData, allocator_traits_allocator_Flag,
    allocator_traits_allocator_FlagAndName, allocator_traits_allocator_Float32, allocator_traits_allocator_Float32Type,
    allocator_traits_allocator_Float64Type, allocator_traits_allocator_Frame, allocator_traits_allocator_FunctionId,
    allocator_traits_allocator_FuzzBinopOp, allocator_traits_allocator_FuzzExtMulPairwiseTree,
    allocator_traits_allocator_FuzzTest, allocator_traits_allocator_FuzzTest_ptr,
    allocator_traits_allocator_GenerationLimit, allocator_traits_allocator_GenericKind,
    allocator_traits_allocator_Global_Function, allocator_traits_allocator_Global_Module,
    allocator_traits_allocator_GoldenCase, allocator_traits_allocator_Handle_FixedArray,
    allocator_traits_allocator_Handle_HeapNumber, allocator_traits_allocator_Handle_JSArray,
    allocator_traits_allocator_Handle_String_, allocator_traits_allocator_IRObject, allocator_traits_allocator_Input,
    allocator_traits_allocator_Input_ptr, allocator_traits_allocator_Inst, allocator_traits_allocator_InstCond,
    allocator_traits_allocator_Instruction_ptr, allocator_traits_allocator_Instruction_ptr_ptr,
    allocator_traits_allocator_InternalFieldData_ptr, allocator_traits_allocator_Isolate_ptr,
    allocator_traits_allocator_Job, allocator_traits_allocator_LastEdgeAndCounter,
    allocator_traits_allocator_Local_String_, allocator_traits_allocator_Location, allocator_traits_allocator_LoopData,
    allocator_traits_allocator_MachInst2, allocator_traits_allocator_Matcher_Node_ptr,
    allocator_traits_allocator_Matcher_Node_ptr_ref, allocator_traits_allocator_Matcher_i32_ref,
    allocator_traits_allocator_Matcher_string_ref, allocator_traits_allocator_Matcher_u16_ref,
    allocator_traits_allocator_Matcher_u32_ref, allocator_traits_allocator_Matcher_u8_ref,
    allocator_traits_allocator_MemoryAccess, allocator_traits_allocator_Module, allocator_traits_allocator_Node_ptr,
    allocator_traits_allocator_NonTrivial_i32, allocator_traits_allocator_Nullability,
    allocator_traits_allocator_ObjectRequest, allocator_traits_allocator_OldLimit,
    allocator_traits_allocator_OneByteResource_ptr, allocator_traits_allocator_OpKind,
    allocator_traits_allocator_OverflowBinopOp, allocator_traits_allocator_ParameterType,
    allocator_traits_allocator_ParkedThread_ptr, allocator_traits_allocator_PersistentMap_i32_i32,
    allocator_traits_allocator_PositionTableEntry, allocator_traits_allocator_Prefilter_ptr,
    allocator_traits_allocator_PropertyDetails, allocator_traits_allocator_PureOperator,
    allocator_traits_allocator_RE2_ptr, allocator_traits_allocator_RecursionGroup,
    allocator_traits_allocator_Regexp_ptr, allocator_traits_allocator_Register,
    allocator_traits_allocator_RegisterTransfer, allocator_traits_allocator_RuneRange,
    allocator_traits_allocator_RunningThread_ptr, allocator_traits_allocator_ScopeType,
    allocator_traits_allocator_SegmentBase, allocator_traits_allocator_Segment_ptr,
    allocator_traits_allocator_SharedFlag, allocator_traits_allocator_ShuffleWithZeroInput,
    allocator_traits_allocator_SnapshotScopeId, allocator_traits_allocator_SourceModuleSpec,
    allocator_traits_allocator_Splice, allocator_traits_allocator_StackEntry, allocator_traits_allocator_State,
    allocator_traits_allocator_StateTransition, allocator_traits_allocator_State_ptr,
    allocator_traits_allocator_State_ptr_ptr, allocator_traits_allocator_StmtSpec, allocator_traits_allocator_SubType,
    allocator_traits_allocator_SwizzleConstants, allocator_traits_allocator_SyntheticModuleKind,
    allocator_traits_allocator_Tagged_FixedArray, allocator_traits_allocator_TestCaseData,
    allocator_traits_allocator_TestClass1, allocator_traits_allocator_ThenSettleKind,
    allocator_traits_allocator_Thread, allocator_traits_allocator_ThreadId, allocator_traits_allocator_Thread_ptr,
    allocator_traits_allocator_TracedReference_Object, allocator_traits_allocator_TrapHandlerStyle,
    allocator_traits_allocator_TwoByteResource_ptr, allocator_traits_allocator_ValType,
    allocator_traits_allocator_VariableDefinition, allocator_traits_allocator_WalkState_Frag,
    allocator_traits_allocator_WalkState_Frag_ptr, allocator_traits_allocator_WalkState_Info_ptr,
    allocator_traits_allocator_WalkState_Info_ptr_ptr, allocator_traits_allocator_WalkState_Regexp_ptr,
    allocator_traits_allocator_WalkState_bool, allocator_traits_allocator_WalkState_bool_ptr,
    allocator_traits_allocator_WalkState_i32, allocator_traits_allocator_WalkState_i32_ptr,
    allocator_traits_allocator_WasmCodePointer, allocator_traits_allocator_WasmCodeRange,
    allocator_traits_allocator_WasmModuleCompiled, allocator_traits_allocator_WasmModuleDecoded,
    allocator_traits_allocator_WasmModuleInstantiated, allocator_traits_allocator_WasmOpcode,
    allocator_traits_allocator_WasmValue, allocator_traits_allocator_Word32Type, allocator_traits_allocator_Word64Type,
    allocator_traits_allocator_WrapperKind, allocator_traits_allocator_WriteBarrierKind,
    allocator_traits_allocator_XMMRegister, allocator_traits_allocator_YoungLimit,
    allocator_traits_allocator_array_f32_16, allocator_traits_allocator_array_f32_8,
    allocator_traits_allocator_array_f64_8, allocator_traits_allocator_array_i16_16,
    allocator_traits_allocator_array_i32_4, allocator_traits_allocator_array_i8_32,
    allocator_traits_allocator_array_u16_16, allocator_traits_allocator_array_u8_16,
    allocator_traits_allocator_array_u8_32, allocator_traits_allocator_array_usize_12,
    allocator_traits_allocator_array_usize_4, allocator_traits_allocator_array_usize_8,
    allocator_traits_allocator_const_Operator_ptr, allocator_traits_allocator_const_SubType_ptr,
    allocator_traits_allocator_const_TestInfo_ptr, allocator_traits_allocator_const_string_ptr,
    allocator_traits_allocator_i8, allocator_traits_allocator_list_CopyableAny, allocator_traits_allocator_list_i32,
    allocator_traits_allocator_list_tuple_i8, allocator_traits_allocator_map_i32_i32,
    allocator_traits_allocator_optional_ASTNode, allocator_traits_allocator_optional_i32,
    allocator_traits_allocator_pair_f64_usize, allocator_traits_allocator_pair_fn_const_void_ptr,
    allocator_traits_allocator_pair_string_ByteSize, allocator_traits_allocator_pair_string_Regexp_ptr,
    allocator_traits_allocator_pair_string_usize, allocator_traits_allocator_pair_u32_string,
    allocator_traits_allocator_pair_usize_i32, allocator_traits_allocator_tuple_CopyableAny,
    allocator_traits_allocator_tuple_array_i32_4, allocator_traits_allocator_tuple_bool,
    allocator_traits_allocator_tuple_const_i8_ptr_i32, allocator_traits_allocator_tuple_f64,
    allocator_traits_allocator_tuple_i32, allocator_traits_allocator_tuple_i8,
    allocator_traits_allocator_tuple_list_CopyableAny, allocator_traits_allocator_tuple_string,
    allocator_traits_allocator_tuple_string_string, allocator_traits_allocator_tuple_u32,
    allocator_traits_allocator_tuple_vector_i32_i32, allocator_traits_allocator_unique_ptr_CachedData,
    allocator_traits_allocator_unique_ptr_MergeThread, allocator_traits_allocator_unique_ptr_i32,
    allocator_traits_allocator_unique_ptr_u32, allocator_traits_allocator_unique_ptr_u8_array,
    allocator_traits_allocator_variant_Flag_Flag, allocator_traits_allocator_vector_Edge,
    allocator_traits_allocator_vector_bool, allocator_traits_b033, allocator_traits_b14a, allocator_traits_b355,
    allocator_traits_b4df, allocator_traits_b4f9, allocator_traits_b623, allocator_traits_b670, allocator_traits_b6f3,
    allocator_traits_b894, allocator_traits_b9f6, allocator_traits_bc3b, allocator_traits_c21a, allocator_traits_c27a,
    allocator_traits_c2b1, allocator_traits_c2ce, allocator_traits_c2ef, allocator_traits_c451, allocator_traits_c6ee,
    allocator_traits_c704, allocator_traits_c72b, allocator_traits_c93b, allocator_traits_ca40, allocator_traits_caf0,
    allocator_traits_cbb7, allocator_traits_ce48, allocator_traits_d037, allocator_traits_d0ed, allocator_traits_d0fa,
    allocator_traits_d12e, allocator_traits_d581, allocator_traits_d584, allocator_traits_d598, allocator_traits_d740,
    allocator_traits_d780, allocator_traits_d844, allocator_traits_d845, allocator_traits_d8e0, allocator_traits_d8ef,
    allocator_traits_d9bd, allocator_traits_d9f6, allocator_traits_dc1e, allocator_traits_dd06, allocator_traits_ddd8,
    allocator_traits_e009, allocator_traits_e15f, allocator_traits_e1ac, allocator_traits_e258, allocator_traits_e333,
    allocator_traits_e350, allocator_traits_e4ce, allocator_traits_e705, allocator_traits_e9ea, allocator_traits_ea18,
    allocator_traits_ec2e, allocator_traits_ecc9, allocator_traits_ecd2, allocator_traits_ed03, allocator_traits_edd2,
    allocator_traits_ee15, allocator_traits_f046, allocator_traits_f050, allocator_traits_f0ef, allocator_traits_f319,
    allocator_traits_f3f2, allocator_traits_f6d8, allocator_traits_f7d1, allocator_traits_f7e8, allocator_traits_f9ec,
    allocator_traits_fc9a, allocator_traits_fdee, allocator_traits_ff4b, allocator_traits_ff94,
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
use crate::test_::unittests::copies::lib::__new::allocate::{
    __Cr___libcpp_allocate_AlignedSpace___element_count_usize_35_27ca6,
    __Cr___libcpp_allocate_AlignedSpace___element_count_usize_35_4759a,
    __Cr___libcpp_allocate_AlignedSpace___element_count_usize_35_90fd3,
    __Cr___libcpp_allocate_AlignedSpace___element_count_usize_35_9c525,
    __Cr___libcpp_allocate_AlignedSpace___element_count_usize_35_9fe93,
    __Cr___libcpp_allocate_AlignedSpace___element_count_usize_35_af6a0,
    __Cr___libcpp_allocate_AlignedSpace___element_count_usize_35_c09d7,
    __Cr___libcpp_allocate_AlignedSpace___element_count_usize_35_fd1ad,
    __Cr___libcpp_allocate_Chunk___element_count_usize_35_3ed6f,
    __Cr___libcpp_allocate_Chunk___element_count_usize_35_f3e08,
    __Cr___libcpp_allocate_IndexValue___element_count_usize_35_15176,
    __Cr___libcpp_allocate_IndexValue___element_count_usize_35_87f70,
    __Cr___libcpp_allocate_InstantiationInfo___element_count_usize_35_050e5,
    __Cr___libcpp_allocate_InstantiationInfo___element_count_usize_35_0fec9,
    __Cr___libcpp_allocate_InstantiationInfo___element_count_usize_35_1358c,
    __Cr___libcpp_allocate_InstantiationInfo___element_count_usize_35_13a05,
    __Cr___libcpp_allocate_InstantiationInfo___element_count_usize_35_209cc,
    __Cr___libcpp_allocate_InstantiationInfo___element_count_usize_35_3ca2b,
    __Cr___libcpp_allocate_InstantiationInfo___element_count_usize_35_41fe7,
    __Cr___libcpp_allocate_InstantiationInfo___element_count_usize_35_50981,
    __Cr___libcpp_allocate_InstantiationInfo___element_count_usize_35_514cf,
    __Cr___libcpp_allocate_InstantiationInfo___element_count_usize_35_600cb,
    __Cr___libcpp_allocate_InstantiationInfo___element_count_usize_35_72dd4,
    __Cr___libcpp_allocate_InstantiationInfo___element_count_usize_35_7c2c0,
    __Cr___libcpp_allocate_InstantiationInfo___element_count_usize_35_8e1a5,
    __Cr___libcpp_allocate_InstantiationInfo___element_count_usize_35_9903d,
    __Cr___libcpp_allocate_InstantiationInfo___element_count_usize_35_9afa2,
    __Cr___libcpp_allocate_InstantiationInfo___element_count_usize_35_9b57e,
    __Cr___libcpp_allocate_InstantiationInfo___element_count_usize_35_a3418,
    __Cr___libcpp_allocate_InstantiationInfo___element_count_usize_35_a702c,
    __Cr___libcpp_allocate_InstantiationInfo___element_count_usize_35_abbd2,
    __Cr___libcpp_allocate_InstantiationInfo___element_count_usize_35_afe2c,
    __Cr___libcpp_allocate_InstantiationInfo___element_count_usize_35_c2281,
    __Cr___libcpp_allocate_InstantiationInfo___element_count_usize_35_d02c9,
    __Cr___libcpp_allocate_InstantiationInfo___element_count_usize_35_d3afb,
    __Cr___libcpp_allocate_InstantiationInfo___element_count_usize_35_d5701,
    __Cr___libcpp_allocate_InstantiationInfo___element_count_usize_35_dfb4a,
    __Cr___libcpp_allocate_InstantiationInfo___element_count_usize_35_e25ff,
    __Cr___libcpp_allocate_InstantiationInfo___element_count_usize_35_e40d9,
    __Cr___libcpp_allocate_InstantiationInfo___element_count_usize_35_e519c,
    __Cr___libcpp_allocate_InstantiationInfo___element_count_usize_35_e5934,
    __Cr___libcpp_allocate_InstantiationInfo___element_count_usize_35_e9700,
    __Cr___libcpp_allocate_InstantiationInfo___element_count_usize_35_efe66,
    __Cr___libcpp_allocate_InstantiationInfo___element_count_usize_35_f78a2,
    __Cr___libcpp_allocate_InstantiationInfo___element_count_usize_35_ff2a9,
    __Cr___libcpp_allocate_LeafNode_ptr___element_count_usize_35_08d6c,
    __Cr___libcpp_allocate_LeafNode_ptr___element_count_usize_35_28fe3,
    __Cr___libcpp_allocate_LeafNode_ptr___element_count_usize_35_97442,
    __Cr___libcpp_allocate_LeafNode_ptr___element_count_usize_35_bb612,
    __Cr___libcpp_allocate_LeafNode_ptr___element_count_usize_35_f6152,
    __Cr___libcpp_allocate_SharedOperator___element_count_usize_35_e22b3,
    __Cr___libcpp_allocate_SharedOperator___element_count_usize_35_f8543,
    __Cr___libcpp_allocate_TestCase___element_count_usize_35_11149,
    __Cr___libcpp_allocate_TestCase___element_count_usize_35_141a6,
    __Cr___libcpp_allocate_TestCase___element_count_usize_35_39c9b,
    __Cr___libcpp_allocate_TestCase___element_count_usize_35_c333b,
    __Cr___libcpp_allocate_TreeNodeBase_ptr___element_count_usize_35_161b3,
    __Cr___libcpp_allocate_TreeNodeBase_ptr___element_count_usize_35_27a2c,
    __Cr___libcpp_allocate_TreeNodeBase_ptr___element_count_usize_35_37e5f,
    __Cr___libcpp_allocate_TreeNodeBase_ptr___element_count_usize_35_89ffd,
    __Cr___libcpp_allocate_TreeNodeBase_ptr___element_count_usize_35_e3da3,
    __Cr___libcpp_allocate_Value___element_count_usize_35_91b60,
    __Cr___libcpp_allocate_Value___element_count_usize_35_9f0e5,
    __Cr___libcpp_allocate_Wrapped___element_count_usize_35_85ffa,
    __Cr___libcpp_allocate_Wrapped___element_count_usize_35_ef00b,
    __Cr___libcpp_allocate_shared_ptr_TestInfo___element_count_usize_35_08cbe,
    __Cr___libcpp_allocate_shared_ptr_TestInfo___element_count_usize_35_08e84,
    __Cr___libcpp_allocate_shared_ptr_TestInfo___element_count_usize_35_0f0c4,
    __Cr___libcpp_allocate_shared_ptr_TestInfo___element_count_usize_35_30ce4,
    __Cr___libcpp_allocate_shared_ptr_TestInfo___element_count_usize_35_32d80,
    __Cr___libcpp_allocate_shared_ptr_TestInfo___element_count_usize_35_40f23,
    __Cr___libcpp_allocate_shared_ptr_TestInfo___element_count_usize_35_5548a,
    __Cr___libcpp_allocate_shared_ptr_TestInfo___element_count_usize_35_5b80f,
    __Cr___libcpp_allocate_shared_ptr_TestInfo___element_count_usize_35_7ff1f,
    __Cr___libcpp_allocate_shared_ptr_TestInfo___element_count_usize_35_8477f,
    __Cr___libcpp_allocate_shared_ptr_TestInfo___element_count_usize_35_892a3,
    __Cr___libcpp_allocate_shared_ptr_TestInfo___element_count_usize_35_892fd,
    __Cr___libcpp_allocate_shared_ptr_TestInfo___element_count_usize_35_95f66,
    __Cr___libcpp_allocate_shared_ptr_TestInfo___element_count_usize_35_9c017,
    __Cr___libcpp_allocate_shared_ptr_TestInfo___element_count_usize_35_a0406,
    __Cr___libcpp_allocate_shared_ptr_TestInfo___element_count_usize_35_a3648,
    __Cr___libcpp_allocate_shared_ptr_TestInfo___element_count_usize_35_a4925,
    __Cr___libcpp_allocate_shared_ptr_TestInfo___element_count_usize_35_a7082,
    __Cr___libcpp_allocate_shared_ptr_TestInfo___element_count_usize_35_aa998,
    __Cr___libcpp_allocate_shared_ptr_TestInfo___element_count_usize_35_ad9c4,
    __Cr___libcpp_allocate_shared_ptr_TestInfo___element_count_usize_35_b0ac6,
    __Cr___libcpp_allocate_shared_ptr_TestInfo___element_count_usize_35_b5257,
    __Cr___libcpp_allocate_shared_ptr_TestInfo___element_count_usize_35_bc5b3,
    __Cr___libcpp_allocate_shared_ptr_TestInfo___element_count_usize_35_bf9fe,
    __Cr___libcpp_allocate_shared_ptr_TestInfo___element_count_usize_35_c0c69,
    __Cr___libcpp_allocate_shared_ptr_TestInfo___element_count_usize_35_ce7b4,
    __Cr___libcpp_allocate_shared_ptr_TestInfo___element_count_usize_35_cfedd,
    __Cr___libcpp_allocate_shared_ptr_TestInfo___element_count_usize_35_dcf6b,
    __Cr___libcpp_allocate_shared_ptr_TestInfo___element_count_usize_35_e919d,
    __Cr___libcpp_allocate_shared_ptr_TestInfo___element_count_usize_35_ecafa,
    __Cr___libcpp_allocate_shared_ptr_TestInfo___element_count_usize_35_ed9a7,
    __Cr___libcpp_allocate_shared_ptr_TestInfo___element_count_usize_35_eefba,
    __Cr___libcpp_allocate_shared_ptr_TestInfo___element_count_usize_35_f3a3f,
    __Cr___libcpp_deallocate_AlignedSpace_AlignedSpace_ptr___element_count_usize_53_14899,
    __Cr___libcpp_deallocate_AlignedSpace_AlignedSpace_ptr___element_count_usize_53_2177f,
    __Cr___libcpp_deallocate_AlignedSpace_AlignedSpace_ptr___element_count_usize_53_3902f,
    __Cr___libcpp_deallocate_AlignedSpace_AlignedSpace_ptr___element_count_usize_53_402c0,
    __Cr___libcpp_deallocate_AlignedSpace_AlignedSpace_ptr___element_count_usize_53_659de,
    __Cr___libcpp_deallocate_AlignedSpace_AlignedSpace_ptr___element_count_usize_53_cdde0,
    __Cr___libcpp_deallocate_AlignedSpace_AlignedSpace_ptr___element_count_usize_53_dcdc3,
    __Cr___libcpp_deallocate_AlignedSpace_AlignedSpace_ptr___element_count_usize_53_e9979,
    __Cr___libcpp_deallocate_Chunk_Chunk_ptr___element_count_usize_53_87ed1,
    __Cr___libcpp_deallocate_Chunk_Chunk_ptr___element_count_usize_53_cfa22,
    __Cr___libcpp_deallocate_IndexValue_IndexValue_ptr___element_count_usize_53_2bb9d,
    __Cr___libcpp_deallocate_IndexValue_IndexValue_ptr___element_count_usize_53_f9cd2,
    __Cr___libcpp_deallocate_InstantiationInfo_InstantiationInfo_ptr___element_count_usize_53_01a99,
    __Cr___libcpp_deallocate_InstantiationInfo_InstantiationInfo_ptr___element_count_usize_53_08b2f,
    __Cr___libcpp_deallocate_InstantiationInfo_InstantiationInfo_ptr___element_count_usize_53_0b836,
    __Cr___libcpp_deallocate_InstantiationInfo_InstantiationInfo_ptr___element_count_usize_53_14fe9,
    __Cr___libcpp_deallocate_InstantiationInfo_InstantiationInfo_ptr___element_count_usize_53_1a8c7,
    __Cr___libcpp_deallocate_InstantiationInfo_InstantiationInfo_ptr___element_count_usize_53_22aaa,
    __Cr___libcpp_deallocate_InstantiationInfo_InstantiationInfo_ptr___element_count_usize_53_2c857,
    __Cr___libcpp_deallocate_InstantiationInfo_InstantiationInfo_ptr___element_count_usize_53_37ab2,
    __Cr___libcpp_deallocate_InstantiationInfo_InstantiationInfo_ptr___element_count_usize_53_38ae1,
    __Cr___libcpp_deallocate_InstantiationInfo_InstantiationInfo_ptr___element_count_usize_53_467ee,
    __Cr___libcpp_deallocate_InstantiationInfo_InstantiationInfo_ptr___element_count_usize_53_524de,
    __Cr___libcpp_deallocate_InstantiationInfo_InstantiationInfo_ptr___element_count_usize_53_58f7f,
    __Cr___libcpp_deallocate_InstantiationInfo_InstantiationInfo_ptr___element_count_usize_53_5b979,
    __Cr___libcpp_deallocate_InstantiationInfo_InstantiationInfo_ptr___element_count_usize_53_7bbf4,
    __Cr___libcpp_deallocate_InstantiationInfo_InstantiationInfo_ptr___element_count_usize_53_8ab88,
    __Cr___libcpp_deallocate_InstantiationInfo_InstantiationInfo_ptr___element_count_usize_53_8ff3a,
    __Cr___libcpp_deallocate_InstantiationInfo_InstantiationInfo_ptr___element_count_usize_53_9ab93,
    __Cr___libcpp_deallocate_InstantiationInfo_InstantiationInfo_ptr___element_count_usize_53_a6470,
    __Cr___libcpp_deallocate_InstantiationInfo_InstantiationInfo_ptr___element_count_usize_53_ad596,
    __Cr___libcpp_deallocate_InstantiationInfo_InstantiationInfo_ptr___element_count_usize_53_b0bb2,
    __Cr___libcpp_deallocate_InstantiationInfo_InstantiationInfo_ptr___element_count_usize_53_b4932,
    __Cr___libcpp_deallocate_InstantiationInfo_InstantiationInfo_ptr___element_count_usize_53_b6141,
    __Cr___libcpp_deallocate_InstantiationInfo_InstantiationInfo_ptr___element_count_usize_53_b6f50,
    __Cr___libcpp_deallocate_InstantiationInfo_InstantiationInfo_ptr___element_count_usize_53_c09cf,
    __Cr___libcpp_deallocate_InstantiationInfo_InstantiationInfo_ptr___element_count_usize_53_c0a7a,
    __Cr___libcpp_deallocate_InstantiationInfo_InstantiationInfo_ptr___element_count_usize_53_c34c4,
    __Cr___libcpp_deallocate_InstantiationInfo_InstantiationInfo_ptr___element_count_usize_53_c3b62,
    __Cr___libcpp_deallocate_InstantiationInfo_InstantiationInfo_ptr___element_count_usize_53_cacdd,
    __Cr___libcpp_deallocate_InstantiationInfo_InstantiationInfo_ptr___element_count_usize_53_cb4c6,
    __Cr___libcpp_deallocate_InstantiationInfo_InstantiationInfo_ptr___element_count_usize_53_cfeda,
    __Cr___libcpp_deallocate_InstantiationInfo_InstantiationInfo_ptr___element_count_usize_53_da2c8,
    __Cr___libcpp_deallocate_InstantiationInfo_InstantiationInfo_ptr___element_count_usize_53_f798a,
    __Cr___libcpp_deallocate_InstantiationInfo_InstantiationInfo_ptr___element_count_usize_53_f98e1,
    __Cr___libcpp_deallocate_LeafNode_ptr_LeafNode_ptr_ptr___element_count_usize_53_45b06,
    __Cr___libcpp_deallocate_LeafNode_ptr_LeafNode_ptr_ptr___element_count_usize_53_4b7de,
    __Cr___libcpp_deallocate_LeafNode_ptr_LeafNode_ptr_ptr___element_count_usize_53_4d7b6,
    __Cr___libcpp_deallocate_LeafNode_ptr_LeafNode_ptr_ptr___element_count_usize_53_aa5f0,
    __Cr___libcpp_deallocate_LeafNode_ptr_LeafNode_ptr_ptr___element_count_usize_53_e8e4f,
    __Cr___libcpp_deallocate_SharedOperator_SharedOperator_ptr___element_count_usize_53_34790,
    __Cr___libcpp_deallocate_SharedOperator_SharedOperator_ptr___element_count_usize_53_852ea,
    __Cr___libcpp_deallocate_TestCase_TestCase_ptr___element_count_usize_53_09b4d,
    __Cr___libcpp_deallocate_TestCase_TestCase_ptr___element_count_usize_53_7236b,
    __Cr___libcpp_deallocate_TestCase_TestCase_ptr___element_count_usize_53_d0928,
    __Cr___libcpp_deallocate_TestCase_TestCase_ptr___element_count_usize_53_d6323,
    __Cr___libcpp_deallocate_TreeNodeBase_ptr_TreeNodeBase_ptr_ptr___element_count_usize_53_1c1fa,
    __Cr___libcpp_deallocate_TreeNodeBase_ptr_TreeNodeBase_ptr_ptr___element_count_usize_53_589de,
    __Cr___libcpp_deallocate_TreeNodeBase_ptr_TreeNodeBase_ptr_ptr___element_count_usize_53_82473,
    __Cr___libcpp_deallocate_TreeNodeBase_ptr_TreeNodeBase_ptr_ptr___element_count_usize_53_91c37,
    __Cr___libcpp_deallocate_TreeNodeBase_ptr_TreeNodeBase_ptr_ptr___element_count_usize_53_a3e6f,
    __Cr___libcpp_deallocate_Value_Value_ptr___element_count_usize_53_0f3b2,
    __Cr___libcpp_deallocate_Value_Value_ptr___element_count_usize_53_7a736,
    __Cr___libcpp_deallocate_Wrapped_Wrapped_ptr___element_count_usize_53_0a9e5,
    __Cr___libcpp_deallocate_Wrapped_Wrapped_ptr___element_count_usize_53_0eb88,
    __Cr___libcpp_deallocate_shared_ptr_TestInfo_shared_ptr_TestInfo_ptr___element_count_usize_5_18b21,
    __Cr___libcpp_deallocate_shared_ptr_TestInfo_shared_ptr_TestInfo_ptr___element_count_usize_5_1afc0,
    __Cr___libcpp_deallocate_shared_ptr_TestInfo_shared_ptr_TestInfo_ptr___element_count_usize_5_22373,
    __Cr___libcpp_deallocate_shared_ptr_TestInfo_shared_ptr_TestInfo_ptr___element_count_usize_5_29ae2,
    __Cr___libcpp_deallocate_shared_ptr_TestInfo_shared_ptr_TestInfo_ptr___element_count_usize_5_2ab15,
    __Cr___libcpp_deallocate_shared_ptr_TestInfo_shared_ptr_TestInfo_ptr___element_count_usize_5_329b8,
    __Cr___libcpp_deallocate_shared_ptr_TestInfo_shared_ptr_TestInfo_ptr___element_count_usize_5_3a230,
    __Cr___libcpp_deallocate_shared_ptr_TestInfo_shared_ptr_TestInfo_ptr___element_count_usize_5_3c2fc,
    __Cr___libcpp_deallocate_shared_ptr_TestInfo_shared_ptr_TestInfo_ptr___element_count_usize_5_46e46,
    __Cr___libcpp_deallocate_shared_ptr_TestInfo_shared_ptr_TestInfo_ptr___element_count_usize_5_78c95,
    __Cr___libcpp_deallocate_shared_ptr_TestInfo_shared_ptr_TestInfo_ptr___element_count_usize_5_7c856,
    __Cr___libcpp_deallocate_shared_ptr_TestInfo_shared_ptr_TestInfo_ptr___element_count_usize_5_80c79,
    __Cr___libcpp_deallocate_shared_ptr_TestInfo_shared_ptr_TestInfo_ptr___element_count_usize_5_86ba9,
    __Cr___libcpp_deallocate_shared_ptr_TestInfo_shared_ptr_TestInfo_ptr___element_count_usize_5_8a2c3,
    __Cr___libcpp_deallocate_shared_ptr_TestInfo_shared_ptr_TestInfo_ptr___element_count_usize_5_94770,
    __Cr___libcpp_deallocate_shared_ptr_TestInfo_shared_ptr_TestInfo_ptr___element_count_usize_5_966a0,
    __Cr___libcpp_deallocate_shared_ptr_TestInfo_shared_ptr_TestInfo_ptr___element_count_usize_5_9dee7,
    __Cr___libcpp_deallocate_shared_ptr_TestInfo_shared_ptr_TestInfo_ptr___element_count_usize_5_a1030,
    __Cr___libcpp_deallocate_shared_ptr_TestInfo_shared_ptr_TestInfo_ptr___element_count_usize_5_ab491,
    __Cr___libcpp_deallocate_shared_ptr_TestInfo_shared_ptr_TestInfo_ptr___element_count_usize_5_ad084,
    __Cr___libcpp_deallocate_shared_ptr_TestInfo_shared_ptr_TestInfo_ptr___element_count_usize_5_b0265,
    __Cr___libcpp_deallocate_shared_ptr_TestInfo_shared_ptr_TestInfo_ptr___element_count_usize_5_b9c0f,
    __Cr___libcpp_deallocate_shared_ptr_TestInfo_shared_ptr_TestInfo_ptr___element_count_usize_5_c4a18,
    __Cr___libcpp_deallocate_shared_ptr_TestInfo_shared_ptr_TestInfo_ptr___element_count_usize_5_c6721,
    __Cr___libcpp_deallocate_shared_ptr_TestInfo_shared_ptr_TestInfo_ptr___element_count_usize_5_c83b7,
    __Cr___libcpp_deallocate_shared_ptr_TestInfo_shared_ptr_TestInfo_ptr___element_count_usize_5_c8d32,
    __Cr___libcpp_deallocate_shared_ptr_TestInfo_shared_ptr_TestInfo_ptr___element_count_usize_5_d65ad,
    __Cr___libcpp_deallocate_shared_ptr_TestInfo_shared_ptr_TestInfo_ptr___element_count_usize_5_e18cd,
    __Cr___libcpp_deallocate_shared_ptr_TestInfo_shared_ptr_TestInfo_ptr___element_count_usize_5_e9d1b,
    __Cr___libcpp_deallocate_shared_ptr_TestInfo_shared_ptr_TestInfo_ptr___element_count_usize_5_ecffc,
    __Cr___libcpp_deallocate_shared_ptr_TestInfo_shared_ptr_TestInfo_ptr___element_count_usize_5_ee371,
    __Cr___libcpp_deallocate_shared_ptr_TestInfo_shared_ptr_TestInfo_ptr___element_count_usize_5_f9cf2,
    __Cr___libcpp_deallocate_shared_ptr_TestInfo_shared_ptr_TestInfo_ptr___element_count_usize_5_fb0e5,
    __libcpp_allocate_00d7, __libcpp_allocate_00fb, __libcpp_allocate_01cd, __libcpp_allocate_01fa,
    __libcpp_allocate_0206, __libcpp_allocate_03f0, __libcpp_allocate_0507, __libcpp_allocate_06ad,
    __libcpp_allocate_08e5, __libcpp_allocate_090b, __libcpp_allocate_0b62, __libcpp_allocate_0bb7,
    __libcpp_allocate_0ca2, __libcpp_allocate_0eb3, __libcpp_allocate_1030, __libcpp_allocate_105c,
    __libcpp_allocate_11e4, __libcpp_allocate_11fc, __libcpp_allocate_1207, __libcpp_allocate_1240,
    __libcpp_allocate_144e, __libcpp_allocate_15ea, __libcpp_allocate_18b4, __libcpp_allocate_19e9,
    __libcpp_allocate_1def, __libcpp_allocate_1e2f, __libcpp_allocate_2296, __libcpp_allocate_25dd,
    __libcpp_allocate_25f9, __libcpp_allocate_2aea, __libcpp_allocate_2d2d, __libcpp_allocate_2d78,
    __libcpp_allocate_2eca, __libcpp_allocate_3097, __libcpp_allocate_31bd, __libcpp_allocate_3244,
    __libcpp_allocate_3310, __libcpp_allocate_333d, __libcpp_allocate_33f1, __libcpp_allocate_35e8,
    __libcpp_allocate_3805, __libcpp_allocate_3a4d, __libcpp_allocate_3c08, __libcpp_allocate_3dd4,
    __libcpp_allocate_401e, __libcpp_allocate_42f2, __libcpp_allocate_441b, __libcpp_allocate_44f3,
    __libcpp_allocate_4658, __libcpp_allocate_4682, __libcpp_allocate_477e, __libcpp_allocate_47c9,
    __libcpp_allocate_49c3, __libcpp_allocate_4a3d, __libcpp_allocate_4d58, __libcpp_allocate_4d96,
    __libcpp_allocate_4dbf, __libcpp_allocate_4f34, __libcpp_allocate_5100, __libcpp_allocate_5331,
    __libcpp_allocate_5874, __libcpp_allocate_58e5, __libcpp_allocate_598c, __libcpp_allocate_5df8,
    __libcpp_allocate_5ed3, __libcpp_allocate_6224, __libcpp_allocate_6241, __libcpp_allocate_6291,
    __libcpp_allocate_6554, __libcpp_allocate_6679, __libcpp_allocate_67b1, __libcpp_allocate_67e6,
    __libcpp_allocate_69ba, __libcpp_allocate_6a23, __libcpp_allocate_6d8b, __libcpp_allocate_6e80,
    __libcpp_allocate_6f79, __libcpp_allocate_7008, __libcpp_allocate_7274, __libcpp_allocate_727e,
    __libcpp_allocate_7381, __libcpp_allocate_748b, __libcpp_allocate_74e0, __libcpp_allocate_74f3,
    __libcpp_allocate_762e, __libcpp_allocate_76d9, __libcpp_allocate_76dc, __libcpp_allocate_7721,
    __libcpp_allocate_77e2, __libcpp_allocate_77f4, __libcpp_allocate_793f, __libcpp_allocate_794d,
    __libcpp_allocate_7a2d, __libcpp_allocate_7ac8, __libcpp_allocate_7be9, __libcpp_allocate_7c26,
    __libcpp_allocate_7cb9, __libcpp_allocate_7e8d, __libcpp_allocate_7f8a, __libcpp_allocate_822a,
    __libcpp_allocate_831e, __libcpp_allocate_84b7, __libcpp_allocate_84f5, __libcpp_allocate_8522,
    __libcpp_allocate_8663, __libcpp_allocate_86d8, __libcpp_allocate_88ba, __libcpp_allocate_898d,
    __libcpp_allocate_8a56, __libcpp_allocate_8b67, __libcpp_allocate_8c96, __libcpp_allocate_8d7c,
    __libcpp_allocate_8eb0, __libcpp_allocate_8fbf, __libcpp_allocate_90bf, __libcpp_allocate_92ad,
    __libcpp_allocate_971b, __libcpp_allocate_9761, __libcpp_allocate_9c3f, __libcpp_allocate_9c68,
    __libcpp_allocate_9cd8, __libcpp_allocate_9d3f, __libcpp_allocate_9ea2, __libcpp_allocate_ASTNode,
    __libcpp_allocate_ASTNode_ptr, __libcpp_allocate_AddOrSub128, __libcpp_allocate_AddState,
    __libcpp_allocate_AddressType, __libcpp_allocate_AlignedType_1, __libcpp_allocate_AlignedType_2,
    __libcpp_allocate_AllocatedOperand, __libcpp_allocate_Allocation, __libcpp_allocate_AnyInvocable_fn,
    __libcpp_allocate_ArchShuffle, __libcpp_allocate_BinaryOperation, __libcpp_allocate_Block,
    __libcpp_allocate_BlockCompletion, __libcpp_allocate_BoundedLoop, __libcpp_allocate_BoundedPartialLoop,
    __libcpp_allocate_BreakPoint, __libcpp_allocate_BreakpointValues, __libcpp_allocate_CompileType,
    __libcpp_allocate_ConstantOperand, __libcpp_allocate_CopyableAny, __libcpp_allocate_CustomSpaceIndex,
    __libcpp_allocate_DebugSideTableEntry, __libcpp_allocate_DefaultExportKind,
    __libcpp_allocate_DictionaryEntry_string, __libcpp_allocate_DictionaryEntry_vector_i32,
    __libcpp_allocate_DictionaryEntry_vector_u16, __libcpp_allocate_DictionaryEntry_vector_u8,
    __libcpp_allocate_DirectHandleUnchecked_HeapNumber, __libcpp_allocate_DirectHandleUnchecked_JSObject,
    __libcpp_allocate_DriverActionKind, __libcpp_allocate_DriverActionSpec, __libcpp_allocate_Edge,
    __libcpp_allocate_EdgeKind, __libcpp_allocate_EdgeSpec, __libcpp_allocate_ElementAccess,
    __libcpp_allocate_ElementOfImplCorpusType, __libcpp_allocate_Entry, __libcpp_allocate_FeedbackSlot,
    __libcpp_allocate_FeedbackSource, __libcpp_allocate_FieldType, __libcpp_allocate_FilePathAndData,
    __libcpp_allocate_Flag, __libcpp_allocate_FlagAndName, __libcpp_allocate_Float32, __libcpp_allocate_Float32Type,
    __libcpp_allocate_Float64Type, __libcpp_allocate_Frame, __libcpp_allocate_FrameStateDescriptor_ptr,
    __libcpp_allocate_FrameStateDescriptor_ptr_ptr, __libcpp_allocate_FunctionId, __libcpp_allocate_FuzzBinopOp,
    __libcpp_allocate_FuzzExtMulPairwiseTree, __libcpp_allocate_FuzzTest, __libcpp_allocate_FuzzTest_ptr,
    __libcpp_allocate_GenerationLimit, __libcpp_allocate_GenericKind, __libcpp_allocate_Global_Function,
    __libcpp_allocate_Global_Module, __libcpp_allocate_GoldenCase, __libcpp_allocate_Handle_FixedArray,
    __libcpp_allocate_Handle_HeapNumber, __libcpp_allocate_Handle_JSArray, __libcpp_allocate_Handle_String_,
    __libcpp_allocate_Handle_WasmExportedFunction, __libcpp_allocate_HeapObjectHeader_ptr, __libcpp_allocate_IRObject,
    __libcpp_allocate_Input, __libcpp_allocate_Input_ptr, __libcpp_allocate_Inst, __libcpp_allocate_InstCond,
    __libcpp_allocate_Instruction_ptr, __libcpp_allocate_Instruction_ptr_ptr, __libcpp_allocate_InternalFieldData_ptr,
    __libcpp_allocate_Isolate_ptr, __libcpp_allocate_Job, __libcpp_allocate_LastEdgeAndCounter,
    __libcpp_allocate_LoadWithToInt64Extension, __libcpp_allocate_LocalUnchecked_FixedArray,
    __libcpp_allocate_Local_String_, __libcpp_allocate_Location, __libcpp_allocate_LoopData,
    __libcpp_allocate_MachInst2, __libcpp_allocate_Matcher_BasicBlock_ptr_ref, __libcpp_allocate_Matcher_Node_ptr,
    __libcpp_allocate_Matcher_Node_ptr_ref, __libcpp_allocate_Matcher_TryAbortResult_ref,
    __libcpp_allocate_Matcher_i32_ref, __libcpp_allocate_Matcher_string_ref, __libcpp_allocate_Matcher_u16_ref,
    __libcpp_allocate_Matcher_u32_ref, __libcpp_allocate_Matcher_u8_ref, __libcpp_allocate_MemoryAccess,
    __libcpp_allocate_MicrotaskQueueTestConfig, __libcpp_allocate_Module, __libcpp_allocate_Node_ptr,
    __libcpp_allocate_NonTrivial_i32, __libcpp_allocate_Nullability, __libcpp_allocate_ObjectRequest,
    __libcpp_allocate_OldLimit, __libcpp_allocate_OneByteResource_ptr, __libcpp_allocate_OpKind,
    __libcpp_allocate_OverflowBinopOp, __libcpp_allocate_ParameterType, __libcpp_allocate_ParkedThread_ptr,
    __libcpp_allocate_PersistentMap_i32_i32, __libcpp_allocate_PositionTableEntry, __libcpp_allocate_Prefilter_ptr,
    __libcpp_allocate_PropertyDetails, __libcpp_allocate_PureOperator, __libcpp_allocate_RE2_ptr,
    __libcpp_allocate_RecursionGroup, __libcpp_allocate_Regexp_ptr, __libcpp_allocate_Register,
    __libcpp_allocate_RegisterTransfer, __libcpp_allocate_RuneRange, __libcpp_allocate_RunningThread_ptr,
    __libcpp_allocate_ScopeType, __libcpp_allocate_SegmentBase, __libcpp_allocate_Segment_ptr,
    __libcpp_allocate_SharedFlag, __libcpp_allocate_ShuffleWithZeroInput, __libcpp_allocate_SnapshotScopeId,
    __libcpp_allocate_SnapshotSourceScopeData, __libcpp_allocate_SnapshotSourceScopeData_ptr,
    __libcpp_allocate_SourceModuleSpec, __libcpp_allocate_Splice, __libcpp_allocate_StackEntry,
    __libcpp_allocate_State, __libcpp_allocate_StateTransition, __libcpp_allocate_State_ptr,
    __libcpp_allocate_State_ptr_ptr, __libcpp_allocate_StmtSpec, __libcpp_allocate_SubType,
    __libcpp_allocate_SwizzleConstants, __libcpp_allocate_Symbol_ptr, __libcpp_allocate_SyntheticModuleKind,
    __libcpp_allocate_Tagged_FixedArray, __libcpp_allocate_TestCaseData, __libcpp_allocate_TestClass1,
    __libcpp_allocate_ThenSettleKind, __libcpp_allocate_Thread, __libcpp_allocate_ThreadId,
    __libcpp_allocate_Thread_ptr, __libcpp_allocate_TracedReferenceWrapper_ptr,
    __libcpp_allocate_TracedReference_Object, __libcpp_allocate_TrapHandlerStyle,
    __libcpp_allocate_TwoByteResource_ptr, __libcpp_allocate_ValType, __libcpp_allocate_VariableDefinition,
    __libcpp_allocate_WalkState_Frag, __libcpp_allocate_WalkState_Frag_ptr, __libcpp_allocate_WalkState_Info_ptr,
    __libcpp_allocate_WalkState_Info_ptr_ptr, __libcpp_allocate_WalkState_Regexp_ptr,
    __libcpp_allocate_WalkState_Regexp_ptr_ptr, __libcpp_allocate_WalkState_bool, __libcpp_allocate_WalkState_bool_ptr,
    __libcpp_allocate_WalkState_i32, __libcpp_allocate_WalkState_i32_ptr, __libcpp_allocate_WasmCodePointer,
    __libcpp_allocate_WasmCodeRange, __libcpp_allocate_WasmModuleCompiled, __libcpp_allocate_WasmModuleDecoded,
    __libcpp_allocate_WasmModuleInstantiated, __libcpp_allocate_WasmOpcode, __libcpp_allocate_WasmValue,
    __libcpp_allocate_Word32Type, __libcpp_allocate_Word64Type, __libcpp_allocate_WrapperKind,
    __libcpp_allocate_WriteBarrierKind, __libcpp_allocate_XMMRegister, __libcpp_allocate_YoungLimit,
    __libcpp_allocate___hash_node_NodeType_void_ptr, __libcpp_allocate___hash_node_OpIndex_void_ptr,
    __libcpp_allocate___list_node_CopyableAny_void_ptr, __libcpp_allocate___list_node_i32_void_ptr,
    __libcpp_allocate___list_node_tuple_i8_void_ptr, __libcpp_allocate___list_node_usize_void_ptr,
    __libcpp_allocate___tree_node_Node_ptr_void_ptr, __libcpp_allocate___tree_node_OpIndex_void_ptr,
    __libcpp_allocate___tree_node_RuneRange_void_ptr, __libcpp_allocate___tree_node_Tagged_Smi_void_ptr,
    __libcpp_allocate___tree_node_f32_void_ptr, __libcpp_allocate___tree_node_f64_void_ptr,
    __libcpp_allocate___tree_node_i16_void_ptr, __libcpp_allocate___tree_node_i64_void_ptr,
    __libcpp_allocate___tree_node_i8_void_ptr, __libcpp_allocate___tree_node_isize_void_ptr,
    __libcpp_allocate___tree_node_u16_void_ptr, __libcpp_allocate___tree_node_u64_void_ptr,
    __libcpp_allocate___tree_node_u8_void_ptr, __libcpp_allocate_a1ae, __libcpp_allocate_a7d1, __libcpp_allocate_a961,
    __libcpp_allocate_a999, __libcpp_allocate_aa46, __libcpp_allocate_ab94, __libcpp_allocate_acca,
    __libcpp_allocate_array_f32_16, __libcpp_allocate_array_f32_8, __libcpp_allocate_array_f64_8,
    __libcpp_allocate_array_i16_16, __libcpp_allocate_array_i32_4, __libcpp_allocate_array_i8_32,
    __libcpp_allocate_array_u16_16, __libcpp_allocate_array_u8_16, __libcpp_allocate_array_u8_32,
    __libcpp_allocate_array_usize_12, __libcpp_allocate_array_usize_4, __libcpp_allocate_array_usize_8,
    __libcpp_allocate_b000, __libcpp_allocate_b095, __libcpp_allocate_b380, __libcpp_allocate_b5e9,
    __libcpp_allocate_b65b, __libcpp_allocate_b7ae, __libcpp_allocate_b82c, __libcpp_allocate_ba22,
    __libcpp_allocate_ba4d, __libcpp_allocate_bb6a, __libcpp_allocate_bb7b, __libcpp_allocate_bbd0,
    __libcpp_allocate_bc65, __libcpp_allocate_bd59, __libcpp_allocate_bdec, __libcpp_allocate_bebd,
    __libcpp_allocate_bfbd, __libcpp_allocate_c083, __libcpp_allocate_c15a, __libcpp_allocate_c18f,
    __libcpp_allocate_c42d, __libcpp_allocate_c6a8, __libcpp_allocate_cffe, __libcpp_allocate_const_HeapGraphEdge_ptr,
    __libcpp_allocate_const_Operator_ptr, __libcpp_allocate_const_SubType_ptr, __libcpp_allocate_const_TestInfo_ptr,
    __libcpp_allocate_const_string_ptr, __libcpp_allocate_const_void_ptr, __libcpp_allocate_d46c,
    __libcpp_allocate_d580, __libcpp_allocate_d5ba, __libcpp_allocate_d6be, __libcpp_allocate_d755,
    __libcpp_allocate_d7e3, __libcpp_allocate_d8e2, __libcpp_allocate_dbb5, __libcpp_allocate_dbf0,
    __libcpp_allocate_dc29, __libcpp_allocate_dce7, __libcpp_allocate_dd57, __libcpp_allocate_de44,
    __libcpp_allocate_dedf, __libcpp_allocate_e046, __libcpp_allocate_e0db, __libcpp_allocate_e18e,
    __libcpp_allocate_e276, __libcpp_allocate_e279, __libcpp_allocate_e378, __libcpp_allocate_e464,
    __libcpp_allocate_e486, __libcpp_allocate_e48f, __libcpp_allocate_e4fc, __libcpp_allocate_e72d,
    __libcpp_allocate_e76f, __libcpp_allocate_e775, __libcpp_allocate_e7ce, __libcpp_allocate_e820,
    __libcpp_allocate_e844, __libcpp_allocate_ea78, __libcpp_allocate_ef99, __libcpp_allocate_effa,
    __libcpp_allocate_f1fa, __libcpp_allocate_f1fb, __libcpp_allocate_f22e, __libcpp_allocate_f237,
    __libcpp_allocate_f4ec, __libcpp_allocate_f5ca, __libcpp_allocate_f7e3, __libcpp_allocate_fcc8,
    __libcpp_allocate_ff93, __libcpp_allocate_i8, __libcpp_allocate_list_CopyableAny,
    __libcpp_allocate_list_ElementOfImplCorpusType, __libcpp_allocate_list_i32, __libcpp_allocate_list_tuple_i8,
    __libcpp_allocate_list_tuple_string_CopyableAny, __libcpp_allocate_map_i32_i32, __libcpp_allocate_optional_ASTNode,
    __libcpp_allocate_optional_i32, __libcpp_allocate_pair_HeapObjectHeader_ptr_bool,
    __libcpp_allocate_pair_const_UseCounterFeature_i32, __libcpp_allocate_pair_const_i8_ptr_const_i8_ptr,
    __libcpp_allocate_pair_f64_usize, __libcpp_allocate_pair_fn_const_void_ptr, __libcpp_allocate_pair_string_ByteSize,
    __libcpp_allocate_pair_string_Regexp_ptr, __libcpp_allocate_pair_string_usize, __libcpp_allocate_pair_u32_string,
    __libcpp_allocate_pair_usize_i32, __libcpp_allocate_pair_vector_i32_vector_i32,
    __libcpp_allocate_shared_ptr_ExpectationBase, __libcpp_allocate_tuple_CopyableAny,
    __libcpp_allocate_tuple_CopyableAny_CopyableAny, __libcpp_allocate_tuple_ElementOfImplCorpusType,
    __libcpp_allocate_tuple_ElementOfImplCorpusType_u8, __libcpp_allocate_tuple_array_i32_4,
    __libcpp_allocate_tuple_bool, __libcpp_allocate_tuple_const_i8_ptr_i32, __libcpp_allocate_tuple_f64,
    __libcpp_allocate_tuple_i32, __libcpp_allocate_tuple_i32_i32_tuple_i32, __libcpp_allocate_tuple_i32_i32_vector_u8,
    __libcpp_allocate_tuple_i32_i32_vector_u8_bool, __libcpp_allocate_tuple_i8,
    __libcpp_allocate_tuple_list_CopyableAny, __libcpp_allocate_tuple_list_i32_list_i32,
    __libcpp_allocate_tuple_string, __libcpp_allocate_tuple_string_CopyableAny, __libcpp_allocate_tuple_string_string,
    __libcpp_allocate_tuple_tuple_CopyableAny, __libcpp_allocate_tuple_u32,
    __libcpp_allocate_tuple_u8_ElementOfImplCorpusType, __libcpp_allocate_tuple_variant_Flag_Flag,
    __libcpp_allocate_tuple_vector_i32_i32, __libcpp_allocate_unique_ptr_CachedData,
    __libcpp_allocate_unique_ptr_ConsumeCodeCacheTask, __libcpp_allocate_unique_ptr_CustomSpaceBase,
    __libcpp_allocate_unique_ptr_DeserializeThread, __libcpp_allocate_unique_ptr_InfiniteLooperThread,
    __libcpp_allocate_unique_ptr_MergeThread, __libcpp_allocate_unique_ptr_MutexTestThread,
    __libcpp_allocate_unique_ptr_i32, __libcpp_allocate_unique_ptr_u32, __libcpp_allocate_unique_ptr_u8_array,
    __libcpp_allocate_variant_Flag_Flag, __libcpp_allocate_vector_Edge, __libcpp_allocate_vector_LastEdgeAndCounter,
    __libcpp_allocate_vector_bool, __libcpp_allocate_vector_string, __libcpp_deallocate_0085, __libcpp_deallocate_00f1,
    __libcpp_deallocate_0192, __libcpp_deallocate_01c4, __libcpp_deallocate_02e8, __libcpp_deallocate_04f6,
    __libcpp_deallocate_0560, __libcpp_deallocate_05fb, __libcpp_deallocate_06bf, __libcpp_deallocate_07c0,
    __libcpp_deallocate_093f, __libcpp_deallocate_09ed, __libcpp_deallocate_0bcb, __libcpp_deallocate_0d46,
    __libcpp_deallocate_0fcb, __libcpp_deallocate_10d5, __libcpp_deallocate_1113, __libcpp_deallocate_1190,
    __libcpp_deallocate_1193, __libcpp_deallocate_152d, __libcpp_deallocate_167e, __libcpp_deallocate_16eb,
    __libcpp_deallocate_18ad, __libcpp_deallocate_18cf, __libcpp_deallocate_1924, __libcpp_deallocate_1933,
    __libcpp_deallocate_1b03, __libcpp_deallocate_1b2f, __libcpp_deallocate_1bd7, __libcpp_deallocate_1cec,
    __libcpp_deallocate_1f06, __libcpp_deallocate_1f53, __libcpp_deallocate_1fd9, __libcpp_deallocate_207d,
    __libcpp_deallocate_2109, __libcpp_deallocate_213e, __libcpp_deallocate_22af, __libcpp_deallocate_22f3,
    __libcpp_deallocate_2396, __libcpp_deallocate_251d, __libcpp_deallocate_25c9, __libcpp_deallocate_28a0,
    __libcpp_deallocate_2ad7, __libcpp_deallocate_2c0c, __libcpp_deallocate_2e27, __libcpp_deallocate_2f2b,
    __libcpp_deallocate_2f83, __libcpp_deallocate_2fef, __libcpp_deallocate_30d1, __libcpp_deallocate_30eb,
    __libcpp_deallocate_32b3, __libcpp_deallocate_32bc, __libcpp_deallocate_3402, __libcpp_deallocate_34bc,
    __libcpp_deallocate_34f2, __libcpp_deallocate_3534, __libcpp_deallocate_35d6, __libcpp_deallocate_3944,
    __libcpp_deallocate_394a, __libcpp_deallocate_3ce9, __libcpp_deallocate_3e76, __libcpp_deallocate_3eeb,
    __libcpp_deallocate_41e7, __libcpp_deallocate_4206, __libcpp_deallocate_42b7, __libcpp_deallocate_42fd,
    __libcpp_deallocate_442b, __libcpp_deallocate_444f, __libcpp_deallocate_4482, __libcpp_deallocate_4549,
    __libcpp_deallocate_4663, __libcpp_deallocate_478b, __libcpp_deallocate_494d, __libcpp_deallocate_4aad,
    __libcpp_deallocate_4b27, __libcpp_deallocate_4b5f, __libcpp_deallocate_4de2, __libcpp_deallocate_4e19,
    __libcpp_deallocate_4f75, __libcpp_deallocate_507b, __libcpp_deallocate_508b, __libcpp_deallocate_50f9,
    __libcpp_deallocate_52dc, __libcpp_deallocate_53fb, __libcpp_deallocate_540a, __libcpp_deallocate_54d6,
    __libcpp_deallocate_54fb, __libcpp_deallocate_55c2, __libcpp_deallocate_55d0, __libcpp_deallocate_56a5,
    __libcpp_deallocate_5745, __libcpp_deallocate_57b6, __libcpp_deallocate_58f6, __libcpp_deallocate_5926,
    __libcpp_deallocate_59f3, __libcpp_deallocate_5a97, __libcpp_deallocate_5ab3, __libcpp_deallocate_5bd6,
    __libcpp_deallocate_5cb3, __libcpp_deallocate_5f12, __libcpp_deallocate_5fcf, __libcpp_deallocate_6150,
    __libcpp_deallocate_62e2, __libcpp_deallocate_630c, __libcpp_deallocate_6355, __libcpp_deallocate_640c,
    __libcpp_deallocate_64b8, __libcpp_deallocate_6508, __libcpp_deallocate_65a9, __libcpp_deallocate_6681,
    __libcpp_deallocate_66de, __libcpp_deallocate_69a5, __libcpp_deallocate_69ed, __libcpp_deallocate_6a91,
    __libcpp_deallocate_6ae9, __libcpp_deallocate_6b69, __libcpp_deallocate_6bd2, __libcpp_deallocate_6ca6,
    __libcpp_deallocate_6ea0, __libcpp_deallocate_6f49, __libcpp_deallocate_70fb, __libcpp_deallocate_7214,
    __libcpp_deallocate_72f1, __libcpp_deallocate_739c, __libcpp_deallocate_7528, __libcpp_deallocate_762d,
    __libcpp_deallocate_774b, __libcpp_deallocate_7792, __libcpp_deallocate_78e4, __libcpp_deallocate_7a24,
    __libcpp_deallocate_7ca2, __libcpp_deallocate_7db2, __libcpp_deallocate_7fbc, __libcpp_deallocate_80a1,
    __libcpp_deallocate_80fc, __libcpp_deallocate_8124, __libcpp_deallocate_8496, __libcpp_deallocate_881a,
    __libcpp_deallocate_8910, __libcpp_deallocate_89c5, __libcpp_deallocate_8a40, __libcpp_deallocate_8aa0,
    __libcpp_deallocate_8c47, __libcpp_deallocate_8ccb, __libcpp_deallocate_8cd4, __libcpp_deallocate_8fb2,
    __libcpp_deallocate_8fd3, __libcpp_deallocate_8fe7, __libcpp_deallocate_9069, __libcpp_deallocate_9088,
    __libcpp_deallocate_90c9, __libcpp_deallocate_9118, __libcpp_deallocate_9206, __libcpp_deallocate_92ec,
    __libcpp_deallocate_9799, __libcpp_deallocate_97ef, __libcpp_deallocate_9859, __libcpp_deallocate_99c7,
    __libcpp_deallocate_99fd, __libcpp_deallocate_9ae7, __libcpp_deallocate_9b17, __libcpp_deallocate_9c01,
    __libcpp_deallocate_9c40, __libcpp_deallocate_9c92, __libcpp_deallocate_9d3b, __libcpp_deallocate_9fb5,
    __libcpp_deallocate_ASTNode, __libcpp_deallocate_ASTNode_ptr, __libcpp_deallocate_AddOrSub128,
    __libcpp_deallocate_AddState, __libcpp_deallocate_AddressType, __libcpp_deallocate_AlignedType_1,
    __libcpp_deallocate_AlignedType_2, __libcpp_deallocate_AllocatedOperand, __libcpp_deallocate_Allocation,
    __libcpp_deallocate_AnyInvocable_fn, __libcpp_deallocate_ArchShuffle, __libcpp_deallocate_ArrayType,
    __libcpp_deallocate_BinaryOperation, __libcpp_deallocate_Block, __libcpp_deallocate_BlockCompletion,
    __libcpp_deallocate_BoundedLoop, __libcpp_deallocate_BoundedPartialLoop, __libcpp_deallocate_BreakPoint,
    __libcpp_deallocate_BreakpointValues, __libcpp_deallocate_CompileType, __libcpp_deallocate_ConstantOperand,
    __libcpp_deallocate_CopyableAny, __libcpp_deallocate_DebugSideTableEntry, __libcpp_deallocate_DefaultExportKind,
    __libcpp_deallocate_DictionaryEntry_string, __libcpp_deallocate_DictionaryEntry_vector_i32,
    __libcpp_deallocate_DictionaryEntry_vector_u16, __libcpp_deallocate_DictionaryEntry_vector_u8,
    __libcpp_deallocate_DirectHandleUnchecked_HeapNumber, __libcpp_deallocate_DirectHandleUnchecked_JSObject,
    __libcpp_deallocate_DriverActionKind, __libcpp_deallocate_DriverActionSpec, __libcpp_deallocate_Edge,
    __libcpp_deallocate_EdgeKind, __libcpp_deallocate_EdgeSpec, __libcpp_deallocate_ElementAccess,
    __libcpp_deallocate_ElementOfImplCorpusType, __libcpp_deallocate_Entry, __libcpp_deallocate_FeedbackSlot,
    __libcpp_deallocate_FeedbackSource, __libcpp_deallocate_FieldType, __libcpp_deallocate_FilePathAndData,
    __libcpp_deallocate_Flag, __libcpp_deallocate_FlagAndName, __libcpp_deallocate_Flags, __libcpp_deallocate_Float32,
    __libcpp_deallocate_Float32Type, __libcpp_deallocate_Float64Type, __libcpp_deallocate_Frame,
    __libcpp_deallocate_FrameStateDescriptor_ptr, __libcpp_deallocate_FrameStateDescriptor_ptr_ptr,
    __libcpp_deallocate_FunctionId, __libcpp_deallocate_FunctionType, __libcpp_deallocate_FuzzBinopOp,
    __libcpp_deallocate_FuzzExtMulPairwiseTree, __libcpp_deallocate_FuzzTest, __libcpp_deallocate_FuzzTest_ptr,
    __libcpp_deallocate_GenerationLimit, __libcpp_deallocate_GenericKind, __libcpp_deallocate_Global_Function,
    __libcpp_deallocate_Global_Module, __libcpp_deallocate_GoldenCase, __libcpp_deallocate_Handle_FixedArray,
    __libcpp_deallocate_Handle_HeapNumber, __libcpp_deallocate_Handle_JSArray, __libcpp_deallocate_Handle_String_,
    __libcpp_deallocate_Handle_WasmExportedFunction, __libcpp_deallocate_HeapObjectHeader_ptr,
    __libcpp_deallocate_IRObject, __libcpp_deallocate_Input, __libcpp_deallocate_Input_ptr, __libcpp_deallocate_Inst,
    __libcpp_deallocate_InstCond, __libcpp_deallocate_Instruction_ptr, __libcpp_deallocate_Instruction_ptr_ptr,
    __libcpp_deallocate_InternalFieldData_ptr, __libcpp_deallocate_Isolate_ptr, __libcpp_deallocate_Job,
    __libcpp_deallocate_LastEdgeAndCounter, __libcpp_deallocate_LoadWithToInt64Extension,
    __libcpp_deallocate_LocalUnchecked_FixedArray, __libcpp_deallocate_Local_String_, __libcpp_deallocate_Location,
    __libcpp_deallocate_LoopData, __libcpp_deallocate_MachInst2, __libcpp_deallocate_Matcher_BasicBlock_ptr_ref,
    __libcpp_deallocate_Matcher_Node_ptr, __libcpp_deallocate_Matcher_Node_ptr_ref,
    __libcpp_deallocate_Matcher_TryAbortResult_ref, __libcpp_deallocate_Matcher_i32_ref,
    __libcpp_deallocate_Matcher_string_ref, __libcpp_deallocate_Matcher_u16_ref, __libcpp_deallocate_Matcher_u32_ref,
    __libcpp_deallocate_Matcher_u8_ref, __libcpp_deallocate_MemoryAccess, __libcpp_deallocate_MicrotaskQueueTestConfig,
    __libcpp_deallocate_Module, __libcpp_deallocate_ModuleGraphSpec, __libcpp_deallocate_Node_ptr,
    __libcpp_deallocate_NonTrivial_i32, __libcpp_deallocate_Nullability, __libcpp_deallocate_NumType,
    __libcpp_deallocate_ObjectRequest, __libcpp_deallocate_OldLimit, __libcpp_deallocate_OneByteResource_ptr,
    __libcpp_deallocate_OpKind, __libcpp_deallocate_OverflowBinopOp, __libcpp_deallocate_ParameterType,
    __libcpp_deallocate_ParkedThread_ptr, __libcpp_deallocate_PersistentMap_i32_i32,
    __libcpp_deallocate_PositionTableEntry, __libcpp_deallocate_Prefilter_ptr, __libcpp_deallocate_PropertyDetails,
    __libcpp_deallocate_PureOperator, __libcpp_deallocate_RE2_ptr, __libcpp_deallocate_RecursionGroup,
    __libcpp_deallocate_RefType, __libcpp_deallocate_Regexp_ptr, __libcpp_deallocate_Register,
    __libcpp_deallocate_RegisterTransfer, __libcpp_deallocate_RuneRange, __libcpp_deallocate_RunningThread_ptr,
    __libcpp_deallocate_ScopeType, __libcpp_deallocate_SegmentBase, __libcpp_deallocate_Segment_ptr,
    __libcpp_deallocate_SharedFlag, __libcpp_deallocate_ShuffleWithZeroInput, __libcpp_deallocate_Simd128,
    __libcpp_deallocate_SnapshotScopeId, __libcpp_deallocate_SnapshotSourceScopeData,
    __libcpp_deallocate_SnapshotSourceScopeData_ptr, __libcpp_deallocate_SourceModuleSpec, __libcpp_deallocate_Splice,
    __libcpp_deallocate_StackEntry, __libcpp_deallocate_State, __libcpp_deallocate_StateTransition,
    __libcpp_deallocate_State_ptr, __libcpp_deallocate_State_ptr_ptr, __libcpp_deallocate_StmtSpec,
    __libcpp_deallocate_StructType, __libcpp_deallocate_SubType, __libcpp_deallocate_SwizzleConstants,
    __libcpp_deallocate_SyntheticModuleKind, __libcpp_deallocate_Tagged_FixedArray, __libcpp_deallocate_TestCaseData,
    __libcpp_deallocate_TestClass1, __libcpp_deallocate_ThenExportSpec, __libcpp_deallocate_ThenSettleKind,
    __libcpp_deallocate_Thread, __libcpp_deallocate_ThreadId, __libcpp_deallocate_Thread_ptr,
    __libcpp_deallocate_TorqueMessage, __libcpp_deallocate_TracedReferenceWrapper_ptr,
    __libcpp_deallocate_TracedReference_Object, __libcpp_deallocate_TrapHandlerStyle,
    __libcpp_deallocate_TwoByteResource_ptr, __libcpp_deallocate_UnrecognizedFlag, __libcpp_deallocate_ValType,
    __libcpp_deallocate_VariableDefinition, __libcpp_deallocate_WalkState_Frag, __libcpp_deallocate_WalkState_Frag_ptr,
    __libcpp_deallocate_WalkState_Info_ptr, __libcpp_deallocate_WalkState_Info_ptr_ptr,
    __libcpp_deallocate_WalkState_Regexp_ptr, __libcpp_deallocate_WalkState_Regexp_ptr_ptr,
    __libcpp_deallocate_WalkState_bool, __libcpp_deallocate_WalkState_bool_ptr, __libcpp_deallocate_WalkState_i32,
    __libcpp_deallocate_WalkState_i32_ptr, __libcpp_deallocate_WasmCodePointer, __libcpp_deallocate_WasmCodeRange,
    __libcpp_deallocate_WasmModuleCompiled, __libcpp_deallocate_WasmModuleDecoded,
    __libcpp_deallocate_WasmModuleInstantiated, __libcpp_deallocate_WasmOpcode, __libcpp_deallocate_WasmValue,
    __libcpp_deallocate_Word32Type, __libcpp_deallocate_Word64Type, __libcpp_deallocate_WrapperKind,
    __libcpp_deallocate_WriteBarrierKind, __libcpp_deallocate_XMMRegister, __libcpp_deallocate_YoungLimit,
    __libcpp_deallocate___hash_node_NodeType_void_ptr, __libcpp_deallocate___hash_node_OpIndex_void_ptr,
    __libcpp_deallocate___list_node_CopyableAny_void_ptr, __libcpp_deallocate___list_node_i32_void_ptr,
    __libcpp_deallocate___list_node_tuple_i8_void_ptr, __libcpp_deallocate___list_node_usize_void_ptr,
    __libcpp_deallocate___tree_node_Node_ptr_void_ptr, __libcpp_deallocate___tree_node_OpIndex_void_ptr,
    __libcpp_deallocate___tree_node_RuneRange_void_ptr, __libcpp_deallocate___tree_node_Tagged_Smi_void_ptr,
    __libcpp_deallocate___tree_node_f32_void_ptr, __libcpp_deallocate___tree_node_f64_void_ptr,
    __libcpp_deallocate___tree_node_i16_void_ptr, __libcpp_deallocate___tree_node_i64_void_ptr,
    __libcpp_deallocate___tree_node_i8_void_ptr, __libcpp_deallocate___tree_node_isize_void_ptr,
    __libcpp_deallocate___tree_node_u16_void_ptr, __libcpp_deallocate___tree_node_u64_void_ptr,
    __libcpp_deallocate___tree_node_u8_void_ptr, __libcpp_deallocate_a0b8, __libcpp_deallocate_a0c5,
    __libcpp_deallocate_a21c, __libcpp_deallocate_a2f4, __libcpp_deallocate_a34c, __libcpp_deallocate_a387,
    __libcpp_deallocate_a579, __libcpp_deallocate_a5d7, __libcpp_deallocate_a5f5, __libcpp_deallocate_a7e0,
    __libcpp_deallocate_a7ef, __libcpp_deallocate_a865, __libcpp_deallocate_a93d, __libcpp_deallocate_a9c3,
    __libcpp_deallocate_aa2d, __libcpp_deallocate_ab56, __libcpp_deallocate_abd2, __libcpp_deallocate_ac78,
    __libcpp_deallocate_acf1, __libcpp_deallocate_adf8, __libcpp_deallocate_ae79, __libcpp_deallocate_ae82,
    __libcpp_deallocate_aea1, __libcpp_deallocate_af2d, __libcpp_deallocate_af6f, __libcpp_deallocate_afa4,
    __libcpp_deallocate_array_Simd128_2, __libcpp_deallocate_array_Simd128_3, __libcpp_deallocate_array_Simd128_4,
    __libcpp_deallocate_array_f32_16, __libcpp_deallocate_array_f32_8, __libcpp_deallocate_array_f64_8,
    __libcpp_deallocate_array_i16_16, __libcpp_deallocate_array_i32_4, __libcpp_deallocate_array_i8_32,
    __libcpp_deallocate_array_u16_16, __libcpp_deallocate_array_u8_16, __libcpp_deallocate_array_u8_32,
    __libcpp_deallocate_array_usize_12, __libcpp_deallocate_array_usize_4, __libcpp_deallocate_array_usize_8,
    __libcpp_deallocate_b0db, __libcpp_deallocate_b1a4, __libcpp_deallocate_b239, __libcpp_deallocate_b255,
    __libcpp_deallocate_b2b0, __libcpp_deallocate_b341, __libcpp_deallocate_b35c, __libcpp_deallocate_b35d,
    __libcpp_deallocate_b35d___shared_ptr_emplace_MetricsRecorder_be78_ptr, __libcpp_deallocate_b3c6,
    __libcpp_deallocate_b495, __libcpp_deallocate_b71a, __libcpp_deallocate_b766, __libcpp_deallocate_b9ca,
    __libcpp_deallocate_baa0, __libcpp_deallocate_bc17, __libcpp_deallocate_bc45, __libcpp_deallocate_bc57,
    __libcpp_deallocate_bd08, __libcpp_deallocate_bfc0, __libcpp_deallocate_c1c8, __libcpp_deallocate_c261,
    __libcpp_deallocate_c2b5, __libcpp_deallocate_c2e5, __libcpp_deallocate_c49a, __libcpp_deallocate_c5da,
    __libcpp_deallocate_c665, __libcpp_deallocate_c84e, __libcpp_deallocate_c94c, __libcpp_deallocate_c94f,
    __libcpp_deallocate_c97a, __libcpp_deallocate_ca54, __libcpp_deallocate_cb57, __libcpp_deallocate_cb5c,
    __libcpp_deallocate_cccf, __libcpp_deallocate_ccf7, __libcpp_deallocate_cd21, __libcpp_deallocate_cde4,
    __libcpp_deallocate_cf29, __libcpp_deallocate_cfd1, __libcpp_deallocate_const_HeapGraphEdge_ptr,
    __libcpp_deallocate_const_Operator_ptr, __libcpp_deallocate_const_SubType_ptr,
    __libcpp_deallocate_const_TestInfo_ptr, __libcpp_deallocate_const_string_ptr, __libcpp_deallocate_d13a,
    __libcpp_deallocate_d148, __libcpp_deallocate_d14b, __libcpp_deallocate_d15a, __libcpp_deallocate_d207,
    __libcpp_deallocate_d249, __libcpp_deallocate_d2f8, __libcpp_deallocate_d414, __libcpp_deallocate_d438,
    __libcpp_deallocate_d527, __libcpp_deallocate_d55e, __libcpp_deallocate_d6b3, __libcpp_deallocate_d6c5,
    __libcpp_deallocate_d71b, __libcpp_deallocate_d755, __libcpp_deallocate_d846, __libcpp_deallocate_d97f,
    __libcpp_deallocate_db30, __libcpp_deallocate_dbc8, __libcpp_deallocate_dc88, __libcpp_deallocate_dda2,
    __libcpp_deallocate_ddac, __libcpp_deallocate_ddc1, __libcpp_deallocate_decc, __libcpp_deallocate_e0a8,
    __libcpp_deallocate_e1d1, __libcpp_deallocate_e2ba, __libcpp_deallocate_e427, __libcpp_deallocate_e4ec,
    __libcpp_deallocate_e524, __libcpp_deallocate_e614, __libcpp_deallocate_e681, __libcpp_deallocate_e722,
    __libcpp_deallocate_e74e, __libcpp_deallocate_e7b9, __libcpp_deallocate_e90d, __libcpp_deallocate_e963,
    __libcpp_deallocate_eae4, __libcpp_deallocate_eb42, __libcpp_deallocate_eb57, __libcpp_deallocate_eb71,
    __libcpp_deallocate_ecc6, __libcpp_deallocate_ee19, __libcpp_deallocate_eec2, __libcpp_deallocate_ef51,
    __libcpp_deallocate_efa9, __libcpp_deallocate_f11a, __libcpp_deallocate_f205, __libcpp_deallocate_f20b,
    __libcpp_deallocate_f2ee, __libcpp_deallocate_f316, __libcpp_deallocate_f459, __libcpp_deallocate_f527,
    __libcpp_deallocate_f537, __libcpp_deallocate_f86f, __libcpp_deallocate_f87e, __libcpp_deallocate_f94c,
    __libcpp_deallocate_f9f0, __libcpp_deallocate_fb27, __libcpp_deallocate_fc07, __libcpp_deallocate_fdf4,
    __libcpp_deallocate_fe57, __libcpp_deallocate_ffe9, __libcpp_deallocate_fff6, __libcpp_deallocate_i8,
    __libcpp_deallocate_list_CopyableAny, __libcpp_deallocate_list_ElementOfImplCorpusType,
    __libcpp_deallocate_list_i32, __libcpp_deallocate_list_tuple_i8, __libcpp_deallocate_list_tuple_string_CopyableAny,
    __libcpp_deallocate_map_i32_i32, __libcpp_deallocate_map_string_Value, __libcpp_deallocate_optional_ASTNode,
    __libcpp_deallocate_optional_i32, __libcpp_deallocate_pair_HeapObjectHeader_ptr_bool,
    __libcpp_deallocate_pair_const_UseCounterFeature_i32, __libcpp_deallocate_pair_const_i8_ptr_const_i8_ptr,
    __libcpp_deallocate_pair_f64_usize, __libcpp_deallocate_pair_fn_const_void_ptr,
    __libcpp_deallocate_pair_string_ByteSize, __libcpp_deallocate_pair_string_Regexp_ptr,
    __libcpp_deallocate_pair_string_Value, __libcpp_deallocate_pair_string_usize, __libcpp_deallocate_pair_u32_string,
    __libcpp_deallocate_pair_usize_i32, __libcpp_deallocate_pair_vector_i32_vector_i32, __libcpp_deallocate_set_i32,
    __libcpp_deallocate_tuple_CopyableAny, __libcpp_deallocate_tuple_CopyableAny_CopyableAny,
    __libcpp_deallocate_tuple_ElementOfImplCorpusType, __libcpp_deallocate_tuple_ElementOfImplCorpusType_u8,
    __libcpp_deallocate_tuple_ModuleGraphSpec, __libcpp_deallocate_tuple_WasmOpcode_Float32,
    __libcpp_deallocate_tuple_WasmOpcode_Float32_Float32, __libcpp_deallocate_tuple_array_i32_4,
    __libcpp_deallocate_tuple_bool, __libcpp_deallocate_tuple_const_i8_ptr_i32, __libcpp_deallocate_tuple_f64,
    __libcpp_deallocate_tuple_i32, __libcpp_deallocate_tuple_i32_i32_tuple_i32,
    __libcpp_deallocate_tuple_i32_i32_vector_u8, __libcpp_deallocate_tuple_i32_i32_vector_u8_bool,
    __libcpp_deallocate_tuple_i8, __libcpp_deallocate_tuple_list_CopyableAny,
    __libcpp_deallocate_tuple_list_i32_list_i32, __libcpp_deallocate_tuple_set_i32_set_i32,
    __libcpp_deallocate_tuple_string, __libcpp_deallocate_tuple_string_CopyableAny,
    __libcpp_deallocate_tuple_string_Flags_vector_u16, __libcpp_deallocate_tuple_string_Flags_vector_u8,
    __libcpp_deallocate_tuple_string_string, __libcpp_deallocate_tuple_tuple_CopyableAny,
    __libcpp_deallocate_tuple_u32, __libcpp_deallocate_tuple_u8_ElementOfImplCorpusType,
    __libcpp_deallocate_tuple_variant_Flag_Flag, __libcpp_deallocate_tuple_vector_Module,
    __libcpp_deallocate_tuple_vector_i32_i32, __libcpp_deallocate_unique_ptr_CachedData,
    __libcpp_deallocate_unique_ptr_ConsumeCodeCacheTask, __libcpp_deallocate_unique_ptr_DeserializeThread,
    __libcpp_deallocate_unique_ptr_InfiniteLooperThread, __libcpp_deallocate_unique_ptr_MergeThread,
    __libcpp_deallocate_unique_ptr_MutexTestThread, __libcpp_deallocate_unique_ptr_i32,
    __libcpp_deallocate_unique_ptr_u32, __libcpp_deallocate_unique_ptr_u8_array, __libcpp_deallocate_variant_Flag_Flag,
    __libcpp_deallocate_variant_GenericKind_u32, __libcpp_deallocate_variant_NumType_RefType,
    __libcpp_deallocate_vector_DriverActionSpec, __libcpp_deallocate_vector_Edge, __libcpp_deallocate_vector_EdgeSpec,
    __libcpp_deallocate_vector_FieldType, __libcpp_deallocate_vector_FuzzBinopOp,
    __libcpp_deallocate_vector_LastEdgeAndCounter, __libcpp_deallocate_vector_Module,
    __libcpp_deallocate_vector_RecursionGroup, __libcpp_deallocate_vector_SourceModuleSpec,
    __libcpp_deallocate_vector_StmtSpec, __libcpp_deallocate_vector_SubType,
    __libcpp_deallocate_vector_SyntheticModuleKind, __libcpp_deallocate_vector_ValType,
    __libcpp_deallocate_vector_Value, __libcpp_deallocate_vector_bool,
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_Chunk_773b5 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_Lambda_9a196 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_Lambda_c4585 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_Lambda_20cc3 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_Lambda_487b5 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_Lambda_8a9e9 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_Lambda_90fbc {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_Lambda_abe67 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_Lambda_fea2d {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_Lambda_81981 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_Lambda_e9ee4 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_Lambda_790e4 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_Lambda_d9188 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_Lambda_fb430 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_Lambda_fa120 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_AlignedSpace_6a8d4 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_AlignedSpace_f7226 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_AlignedSpace_a841a {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_AlignedSpace_3edb0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_AlignedSpace_0f074 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_AlignedSpace_36c80 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_AlignedSpace_3cb66 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_AlignedSpace_0b67f {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_GenerationLimit {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_Value_56af6 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_LastEdgeAndCounter {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_OldLimit {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_TestCase_f53b5 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_TestCase_db987 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_TestCase_207b2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_TestCase_d66e8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_Wrapped_828e5 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_Wrapped_b1da8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_YoungLimit {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_AnyInvocable_fn {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_UnrecognizedFlag {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_AlignedType_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_AlignedType_2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_6599 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_const_string_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_504b {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_const_TestInfo_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_894b {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_const_HeapGraphEdge_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_const_Operator_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_const_SubType_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_Block {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_MockTaskRunner_f667d {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_Allocation {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_375c {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_3db1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_cf8a {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_ce71 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_75ea {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_e21a {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_8671 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_9b88 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_77ff {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_CopyableAny {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_DictionaryEntry_string {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_DictionaryEntry_vector_i32 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_DictionaryEntry_vector_u8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_DictionaryEntry_vector_u16 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_ElementOfImplCorpusType {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_FilePathAndData {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_FuzzTest_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_FuzzTest {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_Input_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_Input {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_Edge {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_StateTransition {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_State_8f3d0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_ASTNode_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_ASTNode {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_IRObject {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_State_ptr_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_State_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_Frame {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_InstCond {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_Job {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_AddState {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_Thread_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_Thread {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_Prefilter_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_Entry {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_Inst {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_RE2_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_Regexp_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_RuneRange {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_IndexValue_31d6c {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_IndexValue_47070 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_Splice {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_WalkState_bool_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_WalkState_bool {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_WalkState_i32_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_WalkState_i32 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_WalkState_Frag_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_WalkState_Frag {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_WalkState_Info_ptr_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_WalkState_Info_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_WalkState_Regexp_ptr_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_WalkState_Regexp_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_i8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_3ee4 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_c995 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_5354 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_1011 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_9b15 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_ac17 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_5241 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator___hash_node_OpIndex_void_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator___hash_node_NodeType_void_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_bf54 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_e69c {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_29d9 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_af58 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_887d {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_7444 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_f83b {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_1172 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_9eac {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_ddbe {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_69e3 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_f4dd {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_951f {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_63ff {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_02e1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator___list_node_CopyableAny_void_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_dd0b {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator___list_node_i32_void_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_5206 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator___list_node_tuple_i8_void_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_2903 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_6b8a {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_92fa {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_bf8c {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_822b {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_0b87 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_5221 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_6304 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_2d38 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_514c {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator___list_node_usize_void_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_750f {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_be29 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_8b79 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_5460 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_9aa3 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_2638 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_9c8f {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_d865 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_af17 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_f0f8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_2d86 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_df2f {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_d2f0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_2245 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_3b40 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_1d39 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_a283 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_17cc {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_208e {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_baf7 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_c6eb {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_be62 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_0c7a {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_4abd {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_6aba {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_046f {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_6132 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_eeef {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_1ae5 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_7986 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_641b {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_6e22 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_b5bf {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_767c {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_e2ac {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_4c58 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_3cba {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_fdb8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_5bcc {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_b431 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_45a4 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_b53f {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_f212 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_9669 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_f5e3 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_1844 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_2191 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_c329 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_8335 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_6712 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_076a {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_60cd {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_bf49 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_b220 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_dee4 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_32b4 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_ce48 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_2c48 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_c9e7 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_bc18 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_6b92 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_02df {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_079f {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_7a0a {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_38d5 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_aa34 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_f4ad {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_7b9a {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_c2da {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_33b8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_00ec {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_19b6 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_48a3 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_0d80 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_d5a7 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_efdc {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_25fa {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_9350 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_14eb {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_5094 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_0642 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_ecac {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_9b92 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_d688 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_a3dd {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_b504 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_7d96 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_6c62 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_7ffa {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_55d6 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_503d {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_8f3b {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_2c56 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_6fba {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_a97d {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_ac31 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_cc66 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_ba73 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_ba6e {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_8174 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_cf56 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_a0d4 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_ee3e {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_8047 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_6f63 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_9d80 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_20a5 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_4818 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_c094 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_715e {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_d825 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_c9e2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_2c38 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_28ef {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_1978 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_5e31 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_4bc4 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_b197 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_9447 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_4fc2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_dc6e {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_52f3 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_b37e {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_d4c8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_5bfa {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_be5f {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_f584 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_f991 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_0432 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_00ce {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_7e24 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_dbbe {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_9963 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_999a {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_1138 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_b262 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_c3f0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_03bf {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_a725 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_311b {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_3d99 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_fdad {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_2661 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_8f8c {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_a50e {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_22dd {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_2615 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_f90c {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_7a9c {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_154b {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_0d14 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_1c61 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator___tree_node_f64_void_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator___tree_node_f32_void_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator___tree_node_i64_void_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator___tree_node_isize_void_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator___tree_node_RuneRange_void_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator___tree_node_i16_void_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator___tree_node_i8_void_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_a093 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_d23a {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_e7c9 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_8295 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_c204 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_0e9e {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_856a {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_c820 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_176d {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_3e41 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_5891 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_f882 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_36cd {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_8435 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_94d0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_88eb {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_2c6d {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_ef4a {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_87bb {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_6e99 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_910e {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_0e19 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_e324 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator___tree_node_u8_void_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator___tree_node_u64_void_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator___tree_node_u16_void_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_b59d {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_b7cd {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator___tree_node_Tagged_Smi_void_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_570f {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator___tree_node_OpIndex_void_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator___tree_node_Node_ptr_void_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_array_f64_8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_array_f32_16 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_array_f32_8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_array_i32_4 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_array_i16_16 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_array_i8_32 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_array_u8_16 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_array_u8_32 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_array_usize_12 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_array_usize_4 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_array_usize_8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_array_u16_16 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_array_Simd128_2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_array_Simd128_3 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_array_Simd128_4 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_list_CopyableAny {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_list_ElementOfImplCorpusType {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_list_i32 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_list_tuple_i8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_5308 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_8761 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_1143 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_list_tuple_string_CopyableAny {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_a590 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_cf61 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_8216 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_eac5 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_b34d {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_d288 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_map_i32_i32 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_map_string_Value {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_optional_ASTNode {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_optional_i32 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_pair_const_FastTypeIdType_fn {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_pair_const_i8_ptr_const_i8_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_pair_const_i32_i32 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_84fc {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_pair_const_string_pair_fn_fn {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_8405 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_pair_const_usize_i32 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_pair_const_UseCounterFeature_i32 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_2d65 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_pair_HeapObjectHeader_ptr_bool {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_pair_f64_usize {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_pair_const_State_ptr_i32 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_pair_const_Regexp_ptr_i32 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_8197 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_pair_string_Value {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_pair_string_Regexp_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_pair_string_usize {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_pair_string_ByteSize {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_pair_vector_i32_vector_i32 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_faa9 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_pair_u32_string {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_pair_usize_i32 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_0420 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_pair_fn_const_void_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_set_i32 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_shared_ptr_TestInfo_8ccd6 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_shared_ptr_TestInfo_e90b8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_shared_ptr_TestInfo_3478e {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_shared_ptr_TestInfo_4d600 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_shared_ptr_TestInfo_1705b {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_shared_ptr_TestInfo_1f10d {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_shared_ptr_TestInfo_41b81 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_shared_ptr_TestInfo_a593d {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_shared_ptr_TestInfo_584f1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_shared_ptr_TestInfo_6a51f {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_shared_ptr_TestInfo_cb8e5 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_shared_ptr_TestInfo_57e34 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_shared_ptr_TestInfo_2511b {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_shared_ptr_TestInfo_9aaa4 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_shared_ptr_TestInfo_094b5 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_shared_ptr_TestInfo_6ce2e {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_shared_ptr_TestInfo_14141 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_shared_ptr_TestInfo_1d3bc {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_shared_ptr_TestInfo_69515 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_shared_ptr_TestInfo_77cfb {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_shared_ptr_TestInfo_ded6c {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_shared_ptr_TestInfo_f08de {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_shared_ptr_TestInfo_03c28 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_shared_ptr_TestInfo_626b4 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_shared_ptr_TestInfo_dd6b8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_shared_ptr_TestInfo_c9bd9 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_shared_ptr_TestInfo_01699 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_shared_ptr_TestInfo_d9503 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_shared_ptr_TestInfo_e0e62 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_shared_ptr_TestInfo_fb6b8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_shared_ptr_TestInfo_5f218 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_shared_ptr_TestInfo_0f17a {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_shared_ptr_TestInfo_37044 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_tuple_bool_bool {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_tuple_bool {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_tuple_i8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_tuple_const_i8_ptr_i32 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_tuple_f64 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_df65 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_0c54 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_tuple_CopyableAny_CopyableAny {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_tuple_CopyableAny {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_a6e7 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_cd9a {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_d5ef {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_b739 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_7c77 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_2225 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_2503 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_36b4 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_7137 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_tuple_ElementOfImplCorpusType_u8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_tuple_ElementOfImplCorpusType {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_dc00 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_tuple_i32_i32_tuple_i32 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_tuple_i32_i32_vector_u8_bool {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_tuple_i32_i32_vector_u8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_tuple_i32_TestCaseData {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_tuple_i32 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_tuple_array_i32_4 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_d62b {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_tuple_list_CopyableAny {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_tuple_list_i32_list_i32 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_d7fb {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_24fb {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_dde4 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_07af {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_1f0c {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_4b70 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_63d3 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_tuple_set_i32_set_i32 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_tuple_string_CopyableAny {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_tuple_string_string {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_tuple_string_Flags_vector_u8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_tuple_string_Flags_vector_u16 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_tuple_string {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_2c53 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_tuple_tuple_CopyableAny {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_419f {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_2ed2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_2980 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_356a {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_72b9 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_11ad {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_cdb2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_d625 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_tuple_variant_Flag_Flag {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_tuple_vector_i32_i32 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_tuple_vector_Module {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_tuple_u8_ElementOfImplCorpusType {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_tuple_u32 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_tuple_ModuleGraphSpec {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_c8d9 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_60f0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_9f39 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_tuple_ParameterType_i32 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_tuple_ValueType_bool_SharedFlag {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_tuple_ValueType_SharedFlag {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_9bb9 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_tuple_WasmOpcode_Float32_Float32 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_tuple_WasmOpcode_Float32 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_8319 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_ddf8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_369f {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_unique_ptr_MutexTestThread {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_unique_ptr_i32 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_unique_ptr_u8_array {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_unique_ptr_u32 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_unique_ptr_DeserializeThread {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_unique_ptr_MergeThread {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_unique_ptr_CachedData {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_unique_ptr_ConsumeCodeCacheTask {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_a669 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_1dbf {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_unique_ptr_InfiniteLooperThread {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_1c93 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_bedc {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_2981 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_329d {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_589b {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_d9a9 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_e56d {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_ed8e {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_c60f {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_c7f2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_8ccc {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_32cd {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_a290 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_6ab5 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_39d9 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_aca7 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_c0b9 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_e7a9 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_d56d {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_856f {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_1975 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_f876 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_variant_Flag_Flag {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_variant_GenericKind_u32 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_4b02 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_variant_NumType_RefType {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_vector_Value {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_vector_LastEdgeAndCounter {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_vector_bool {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_vector_Edge {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_vector_DriverActionSpec {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_vector_EdgeSpec {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_vector_SourceModuleSpec {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_vector_StmtSpec {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_vector_SyntheticModuleKind {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_vector_FuzzBinopOp {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_vector_FieldType {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_vector_Module {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_vector_RecursionGroup {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_vector_SubType {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_vector_ValType {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_Matcher_i32_ref {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_6cb4 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_Matcher_string_ref {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_Matcher_u8_ref {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_Matcher_u32_ref {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_Matcher_u16_ref {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_Matcher_TryAbortResult_ref {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_Matcher_BasicBlock_ptr_ref {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_Matcher_Node_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_Matcher_Node_ptr_ref {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_OnceAction_fn_12dd2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_OnceAction_fn_01d1c {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_OnceAction_fn_c1490 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_4941 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_OnceAction_fn_9d6ef {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_OnceAction_fn_55b5d {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_OnceAction_fn_545b0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_e963 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_OnceAction_fn_9b26a {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_OnceAction_fn_8c7c9 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_ParamGeneratorInterface_bool {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_ParamGeneratorInterface_i32 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_ParamGeneratorInterface_path {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_a495 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_b6b9 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_c01e {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_4d57 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_b4e5 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_50fa {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_964f {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_ab95 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_e88a {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_0846 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_3373 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_9db1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_c466 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_5a0a {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_54d0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_b1c8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_71d5 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_b298 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_183d {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_7139 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_88b0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_286a {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_26d6 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_a705 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_fcec {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_6970 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_d261 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_060e {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_2404 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_5698 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_ec32 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_62ae {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_f768 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_852a {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_4188 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_4b01 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_InstantiationInfo_1058b {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_TestInfo_2a370 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_InstantiationInfo_f7089 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_TestInfo_02f6d {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_InstantiationInfo_c6a93 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_TestInfo_8421e {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_InstantiationInfo_4c001 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_TestInfo_5a27d {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_InstantiationInfo_d342d {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_TestInfo_f7635 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_InstantiationInfo_a0773 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_TestInfo_e8c84 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_InstantiationInfo_4d724 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_TestInfo_c1c24 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_InstantiationInfo_77d43 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_TestInfo_03725 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_InstantiationInfo_4a470 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_TestInfo_2e4cc {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_InstantiationInfo_d04da {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_TestInfo_68337 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_InstantiationInfo_4c1fc {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_TestInfo_ca397 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_InstantiationInfo_c19dc {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_TestInfo_ef386 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_InstantiationInfo_c462e {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_TestInfo_03bda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_InstantiationInfo_c37ff {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_TestInfo_a1017 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_InstantiationInfo_b4e96 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_TestInfo_4c84b {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_InstantiationInfo_1c79e {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_TestInfo_7b14f {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_InstantiationInfo_57bc6 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_TestInfo_6ec58 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_InstantiationInfo_6feea {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_TestInfo_f2e39 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_InstantiationInfo_8782a {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_TestInfo_a8881 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_InstantiationInfo_e7b66 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_TestInfo_08381 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_InstantiationInfo_272bc {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_TestInfo_e2b66 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_InstantiationInfo_c0681 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_TestInfo_29417 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_InstantiationInfo_2ca35 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_TestInfo_852db {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_InstantiationInfo_b09ba {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_TestInfo_1baa7 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_InstantiationInfo_2600a {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_TestInfo_16fe0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_InstantiationInfo_ccda7 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_TestInfo_aa4be {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_InstantiationInfo_9bea0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_TestInfo_48c29 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_InstantiationInfo_4cebd {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_TestInfo_57a7f {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_InstantiationInfo_6e622 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_TestInfo_2bc8e {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_InstantiationInfo_60d85 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_TestInfo_2769f {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_InstantiationInfo_e6f6c {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_TestInfo_d9e41 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_InstantiationInfo_4e9d8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_TestInfo_3aea8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_InstantiationInfo_43040 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_TestInfo_69acc {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_RE {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_State_550f7 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_OnceImpl_usize {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_State_fe3a6 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_State_b87d9 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_TypedExpectation_fn_27e00 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_TypedExpectation_fn_7a145 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_TypedExpectation_fn_f31cb {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_TypedExpectation_fn_53ff9 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_TypedExpectation_fn_75531 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_TypedExpectation_fn_ae198 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_TypedExpectation_fn_bf1f5 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_TypedExpectation_fn_7c350 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_TypedExpectation_fn_b1338 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_TypedExpectation_fn_6ae94 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_TypedExpectation_fn_e64dd {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_TypedExpectation_fn_48603 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_TypedExpectation_fn_397b6 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_TypedExpectation_fn_bc516 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_TypedExpectation_fn_b0846 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_DefaultExportKind {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_DriverActionKind {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_DriverActionSpec {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_EdgeKind {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_EdgeSpec {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_ModuleGraphSpec {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_OpKind {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_SourceModuleSpec {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_StmtSpec {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_SyntheticModuleKind {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_ThenExportSpec {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_ThenSettleKind {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_WrapperKind {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_Global_Function {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_Global_Module {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_Isolate_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_Local_String_ {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_Maybe_u32 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_TracedReference_Object {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_7622 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_NonTrivial_i32 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_Flags {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_SharedFlag {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_ThreadId {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_TestClass1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_Location {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_ScopeType {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_DeleteNative {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_ObjectRequest {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_MockForegroundTaskRunner {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_MockTaskRunner_f73bf {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_SnapshotScopeId {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_SnapshotSourceScopeData_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_SnapshotSourceScopeData {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_TracedReferenceWrapper_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_VariableDefinition {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_Chunk_ad100 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_DeleteCounter {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_DirectHandleUnchecked_HeapNumber {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_DirectHandleUnchecked_JSObject {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_FeedbackSlot {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_FlagAndName {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_Float32 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_Handle_FixedArray {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_Handle_HeapNumber {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_Handle_JSArray {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_Handle_String_ {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_Handle_WasmExportedFunction {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_LocalUnchecked_FixedArray {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_MicrotaskQueueTestConfig {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_ParkedThread_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_PositionTableEntry {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_PropertyDetails {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_Register {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_RunningThread_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_FunctionId {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_Segment_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_SegmentBase {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_Simd128 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_Tagged_FixedArray {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_Value_e93dc {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_WasmCodePointer {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_WithSharedManagedTag {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_XMMRegister {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_ParameterType {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_AllocatedOperand {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_ConstantOperand {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_ElementAccess {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_FeedbackSource {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_FrameStateDescriptor_ptr_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_FrameStateDescriptor_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_Instruction_ptr_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_Instruction_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_BlockCompletion {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_LoopData {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_PersistentMap_i32_i32 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_Reduction {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_WriteBarrierKind {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_SharedOperator_e1a16 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_SharedOperator_da978 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_PureOperator {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_BinaryOperation {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_LoadWithToInt64Extension {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_MachInst2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_MemoryAccess {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_AddOrSub128 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_ArchShuffle {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_BoundedLoop {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_BoundedPartialLoop {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_Float32Type {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_Float64Type {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_OverflowBinopOp {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_ShuffleWithZeroInput {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_SwizzleConstants {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_Word32Type {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_Word64Type {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_RegisterTransfer {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_GoldenCase {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_TestCaseData {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_StackEntry {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_LeafNode_ptr_e0ec2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_TreeNodeBase_ptr_84652 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_LeafNode_ptr_d6e66 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_TreeNodeBase_ptr_220a8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_LeafNode_ptr_24e06 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_TreeNodeBase_ptr_832df {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_LeafNode_ptr_44096 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_TreeNodeBase_ptr_7697b {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_LeafNode_ptr_30386 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_TreeNodeBase_ptr_0f807 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_MockTaskRunner_78e73 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_Flag {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_Node_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_InternalFieldData_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_OneByteResource_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_TwoByteResource_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_BreakPoint {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_BreakpointValues {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_CompileResolver {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_DebugSideTableEntry {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_MockTaskRunner_dc469 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_MockTaskRunner_70191 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_TestResolver_e0773 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_TestResolver_5deff {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_AddressType {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_CompileType {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_EmptyResolver {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_FuzzBinopOp {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_FuzzExtMulPairwiseTree {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_GenericKind {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_MetricsRecorder {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_Nullability {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_TrapHandlerStyle {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_WasmCodeRange {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_TestResolver_fa028 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_WasmOpcode {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_WasmValue {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_ArrayType {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_FieldType {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_FunctionType {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_Module {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_NumType {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_RecursionGroup {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_RefType {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_StructType {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_SubType {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_ValType {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_MockCompilationResolver {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_WasmModuleCompiled {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_WasmModuleDecoded {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_WasmModuleInstantiated {
    pub _empty: u8,
}

impl allocator_AlignedType_1 {
    #[inline]
    pub unsafe fn new_i8(p1: crate::lib::__memory::allocator::allocator_i8) -> Self { Self { _empty: 0 } }
}

impl allocator_AlignedType_2 {
    #[inline]
    pub unsafe fn new_i8(p1: crate::lib::__memory::allocator::allocator_i8) -> Self { Self { _empty: 0 } }
}

impl crate::lib::__memory::allocator::allocator_i8 {
    #[inline]
    pub unsafe fn new_string(p1: allocator_string) -> Self { Self { _empty: 0 } }
}

impl allocator_DictionaryEntry_string {
    #[inline]
    pub unsafe fn new_i8(p1: crate::lib::__memory::allocator::allocator_i8) -> Self { Self { _empty: 0 } }
}

impl allocator_DictionaryEntry_vector_i32 {
    #[inline]
    pub unsafe fn new_i8(p1: crate::lib::__memory::allocator::allocator_i8) -> Self { Self { _empty: 0 } }
}

impl allocator_DictionaryEntry_vector_u8 {
    #[inline]
    pub unsafe fn new_i8(p1: crate::lib::__memory::allocator::allocator_i8) -> Self { Self { _empty: 0 } }
}

impl allocator_DictionaryEntry_vector_u16 {
    #[inline]
    pub unsafe fn new_i8(p1: crate::lib::__memory::allocator::allocator_i8) -> Self { Self { _empty: 0 } }
}

impl allocator_State_ptr {
    #[inline]
    pub unsafe fn new_i8(p1: crate::lib::__memory::allocator::allocator_i8) -> Self { Self { _empty: 0 } }
}

impl allocator_Prefilter_ptr {
    #[inline]
    pub unsafe fn new_i8(p1: crate::lib::__memory::allocator::allocator_i8) -> Self { Self { _empty: 0 } }
}

impl allocator_5460 {
    #[inline]
    pub unsafe fn new_Lambda(p1: __Cr_allocator_Lambda_9a196) -> Self { Self { _empty: 0 } }
}

impl allocator_9aa3 {
    #[inline]
    pub unsafe fn new_Lambda(p1: __Cr_allocator_Lambda_c4585) -> Self { Self { _empty: 0 } }
}

impl allocator_2638 {
    #[inline]
    pub unsafe fn new_Lambda(p1: __Cr_allocator_Lambda_20cc3) -> Self { Self { _empty: 0 } }
}

impl allocator_9c8f {
    #[inline]
    pub unsafe fn new_Lambda(p1: __Cr_allocator_Lambda_487b5) -> Self { Self { _empty: 0 } }
}

impl allocator_d865 {
    #[inline]
    pub unsafe fn new_Lambda(p1: __Cr_allocator_Lambda_8a9e9) -> Self { Self { _empty: 0 } }
}

impl allocator_af17 {
    #[inline]
    pub unsafe fn new_Lambda(p1: __Cr_allocator_Lambda_90fbc) -> Self { Self { _empty: 0 } }
}

impl allocator_f0f8 {
    #[inline]
    pub unsafe fn new_Lambda(p1: __Cr_allocator_Lambda_abe67) -> Self { Self { _empty: 0 } }
}

impl allocator_2d86 {
    #[inline]
    pub unsafe fn new_Lambda(p1: __Cr_allocator_Lambda_fea2d) -> Self { Self { _empty: 0 } }
}

impl allocator_df2f {
    #[inline]
    pub unsafe fn new_Lambda(p1: __Cr_allocator_Lambda_81981) -> Self { Self { _empty: 0 } }
}

impl allocator_d2f0 {
    #[inline]
    pub unsafe fn new_Lambda(p1: __Cr_allocator_Lambda_e9ee4) -> Self { Self { _empty: 0 } }
}

impl allocator_2245 {
    #[inline]
    pub unsafe fn new_Lambda(p1: __Cr_allocator_Lambda_790e4) -> Self { Self { _empty: 0 } }
}

impl allocator_3b40 {
    #[inline]
    pub unsafe fn new_Lambda(p1: __Cr_allocator_Lambda_d9188) -> Self { Self { _empty: 0 } }
}

impl allocator_1d39 {
    #[inline]
    pub unsafe fn new_Lambda(p1: __Cr_allocator_Lambda_fb430) -> Self { Self { _empty: 0 } }
}

impl allocator_a283 {
    #[inline]
    pub unsafe fn new_Lambda(p1: __Cr_allocator_Lambda_fa120) -> Self { Self { _empty: 0 } }
}

impl allocator_17cc {
    #[inline]
    pub unsafe fn new_tuple_bool_bool(p1: allocator_tuple_bool_bool) -> Self { Self { _empty: 0 } }
}

impl allocator_208e {
    #[inline]
    pub unsafe fn new_tuple_i32_TestCaseData(p1: allocator_tuple_i32_TestCaseData) -> Self { Self { _empty: 0 } }
}

impl allocator_baf7 {
    #[inline]
    pub unsafe fn new_a349(p1: allocator_c8d9) -> Self { Self { _empty: 0 } }
}

impl allocator_c6eb {
    #[inline]
    pub unsafe fn new_c2c6(p1: allocator_60f0) -> Self { Self { _empty: 0 } }
}

impl allocator_be62 {
    #[inline]
    pub unsafe fn new_ee30(p1: allocator_9f39) -> Self { Self { _empty: 0 } }
}

impl allocator_0c7a {
    #[inline]
    pub unsafe fn new_tuple_ParameterType_i32(p1: allocator_tuple_ParameterType_i32) -> Self { Self { _empty: 0 } }
}

impl allocator_4abd {
    #[inline]
    pub unsafe fn new_tuple_ValueType_bool_SharedFlag(p1: allocator_tuple_ValueType_bool_SharedFlag) -> Self {
        Self { _empty: 0 }
    }
}

impl allocator_6aba {
    #[inline]
    pub unsafe fn new_tuple_ValueType_SharedFlag(p1: allocator_tuple_ValueType_SharedFlag) -> Self {
        Self { _empty: 0 }
    }
}

impl allocator_046f {
    #[inline]
    pub unsafe fn new_OnceAction_fn(p1: __Cr_allocator_OnceAction_fn_12dd2) -> Self { Self { _empty: 0 } }
}

impl allocator_6132 {
    #[inline]
    pub unsafe fn new_OnceAction_fn(p1: __Cr_allocator_OnceAction_fn_01d1c) -> Self { Self { _empty: 0 } }
}

impl allocator_eeef {
    #[inline]
    pub unsafe fn new_OnceAction_fn(p1: __Cr_allocator_OnceAction_fn_c1490) -> Self { Self { _empty: 0 } }
}

impl allocator_1ae5 {
    #[inline]
    pub unsafe fn new_OnceAction_fn(p1: __Cr_allocator_OnceAction_fn_9d6ef) -> Self { Self { _empty: 0 } }
}

impl allocator_7986 {
    #[inline]
    pub unsafe fn new_96d7(p1: allocator_4941) -> Self { Self { _empty: 0 } }
}

impl allocator_641b {
    #[inline]
    pub unsafe fn new_OnceAction_fn(p1: __Cr_allocator_OnceAction_fn_55b5d) -> Self { Self { _empty: 0 } }
}

impl allocator_6e22 {
    #[inline]
    pub unsafe fn new_OnceAction_fn(p1: __Cr_allocator_OnceAction_fn_545b0) -> Self { Self { _empty: 0 } }
}

impl allocator_b5bf {
    #[inline]
    pub unsafe fn new_OnceAction_fn(p1: __Cr_allocator_OnceAction_fn_9b26a) -> Self { Self { _empty: 0 } }
}

impl allocator_767c {
    #[inline]
    pub unsafe fn new_2be2(p1: allocator_e963) -> Self { Self { _empty: 0 } }
}

impl allocator_e2ac {
    #[inline]
    pub unsafe fn new_OnceAction_fn(p1: __Cr_allocator_OnceAction_fn_8c7c9) -> Self { Self { _empty: 0 } }
}

impl allocator_4c58 {
    #[inline]
    pub unsafe fn new_OnceImpl_usize(p1: allocator_OnceImpl_usize) -> Self { Self { _empty: 0 } }
}

impl allocator_3cba {
    #[inline]
    pub unsafe fn new_DeleteNative(p1: allocator_DeleteNative) -> Self { Self { _empty: 0 } }
}

impl allocator_fdb8 {
    #[inline]
    pub unsafe fn new_MockForegroundTaskRunner(p1: allocator_MockForegroundTaskRunner) -> Self { Self { _empty: 0 } }
}

impl allocator_5bcc {
    #[inline]
    pub unsafe fn new_MockTaskRunner(p1: __Cr_allocator_MockTaskRunner_f73bf) -> Self { Self { _empty: 0 } }
}

impl allocator_b431 {
    #[inline]
    pub unsafe fn new_DeleteCounter(p1: allocator_DeleteCounter) -> Self { Self { _empty: 0 } }
}

impl allocator_45a4 {
    #[inline]
    pub unsafe fn new_WithSharedManagedTag(p1: allocator_WithSharedManagedTag) -> Self { Self { _empty: 0 } }
}

impl allocator_b53f {
    #[inline]
    pub unsafe fn new_MockTaskRunner(p1: __Cr_allocator_MockTaskRunner_78e73) -> Self { Self { _empty: 0 } }
}

impl allocator_f212 {
    #[inline]
    pub unsafe fn new_CompileResolver(p1: allocator_CompileResolver) -> Self { Self { _empty: 0 } }
}

impl allocator_f5e3 {
    #[inline]
    pub unsafe fn new_MockTaskRunner(p1: __Cr_allocator_MockTaskRunner_dc469) -> Self { Self { _empty: 0 } }
}

impl allocator_9669 {
    #[inline]
    pub unsafe fn new_MockTaskRunner(p1: __Cr_allocator_MockTaskRunner_70191) -> Self { Self { _empty: 0 } }
}

impl allocator_2191 {
    #[inline]
    pub unsafe fn new_TestResolver(p1: __Cr_allocator_TestResolver_e0773) -> Self { Self { _empty: 0 } }
}

impl allocator_1844 {
    #[inline]
    pub unsafe fn new_TestResolver(p1: __Cr_allocator_TestResolver_5deff) -> Self { Self { _empty: 0 } }
}

impl allocator_c329 {
    #[inline]
    pub unsafe fn new_EmptyResolver(p1: allocator_EmptyResolver) -> Self { Self { _empty: 0 } }
}

impl allocator_8335 {
    #[inline]
    pub unsafe fn new_MetricsRecorder(p1: allocator_MetricsRecorder) -> Self { Self { _empty: 0 } }
}

impl allocator_6712 {
    #[inline]
    pub unsafe fn new_TestResolver(p1: __Cr_allocator_TestResolver_fa028) -> Self { Self { _empty: 0 } }
}

impl allocator_076a {
    #[inline]
    pub unsafe fn new_35e6(p1: allocator_6599) -> Self { Self { _empty: 0 } }
}

impl allocator_60cd {
    #[inline]
    pub unsafe fn new_RE(p1: allocator_RE) -> Self { Self { _empty: 0 } }
}

impl allocator_bf49 {
    #[inline]
    pub unsafe fn new_MockTaskRunner(p1: __Cr_allocator_MockTaskRunner_f667d) -> Self { Self { _empty: 0 } }
}

impl allocator_b220 {
    #[inline]
    pub unsafe fn new_i32(p1: allocator_i32) -> Self { Self { _empty: 0 } }
}

impl allocator_dee4 {
    #[inline]
    pub unsafe fn new_ParamGeneratorInterface_bool(p1: allocator_ParamGeneratorInterface_bool) -> Self {
        Self { _empty: 0 }
    }
}

impl allocator_32b4 {
    #[inline]
    pub unsafe fn new_ParamGeneratorInterface_i32(p1: allocator_ParamGeneratorInterface_i32) -> Self {
        Self { _empty: 0 }
    }
}

impl allocator_ce48 {
    #[inline]
    pub unsafe fn new_ParamGeneratorInterface_path(p1: allocator_ParamGeneratorInterface_path) -> Self {
        Self { _empty: 0 }
    }
}

impl allocator_2c48 {
    #[inline]
    pub unsafe fn new_420c(p1: allocator_a495) -> Self { Self { _empty: 0 } }
}

impl allocator_c9e7 {
    #[inline]
    pub unsafe fn new_19ca(p1: allocator_b6b9) -> Self { Self { _empty: 0 } }
}

impl allocator_bc18 {
    #[inline]
    pub unsafe fn new_d2a6(p1: allocator_c01e) -> Self { Self { _empty: 0 } }
}

impl allocator_6b92 {
    #[inline]
    pub unsafe fn new_0226(p1: allocator_4d57) -> Self { Self { _empty: 0 } }
}

impl allocator_02df {
    #[inline]
    pub unsafe fn new_4a10(p1: allocator_b4e5) -> Self { Self { _empty: 0 } }
}

impl allocator_079f {
    #[inline]
    pub unsafe fn new_f6ec(p1: allocator_50fa) -> Self { Self { _empty: 0 } }
}

impl allocator_7a0a {
    #[inline]
    pub unsafe fn new_d5d9(p1: allocator_964f) -> Self { Self { _empty: 0 } }
}

impl allocator_38d5 {
    #[inline]
    pub unsafe fn new_a47d(p1: allocator_ab95) -> Self { Self { _empty: 0 } }
}

impl allocator_aa34 {
    #[inline]
    pub unsafe fn new_1669(p1: allocator_e88a) -> Self { Self { _empty: 0 } }
}

impl allocator_f4ad {
    #[inline]
    pub unsafe fn new_a8da(p1: allocator_0846) -> Self { Self { _empty: 0 } }
}

impl allocator_7b9a {
    #[inline]
    pub unsafe fn new_6bd4(p1: allocator_3373) -> Self { Self { _empty: 0 } }
}

impl allocator_c2da {
    #[inline]
    pub unsafe fn new_3d1a(p1: allocator_9db1) -> Self { Self { _empty: 0 } }
}

impl allocator_33b8 {
    #[inline]
    pub unsafe fn new_759d(p1: allocator_c466) -> Self { Self { _empty: 0 } }
}

impl allocator_00ec {
    #[inline]
    pub unsafe fn new_5f2c(p1: allocator_5a0a) -> Self { Self { _empty: 0 } }
}

impl allocator_19b6 {
    #[inline]
    pub unsafe fn new_6c48(p1: allocator_54d0) -> Self { Self { _empty: 0 } }
}

impl allocator_48a3 {
    #[inline]
    pub unsafe fn new_60b3(p1: allocator_b1c8) -> Self { Self { _empty: 0 } }
}

impl allocator_0d80 {
    #[inline]
    pub unsafe fn new_548a(p1: allocator_71d5) -> Self { Self { _empty: 0 } }
}

impl allocator_d5a7 {
    #[inline]
    pub unsafe fn new_4355(p1: allocator_b298) -> Self { Self { _empty: 0 } }
}

impl allocator_efdc {
    #[inline]
    pub unsafe fn new_d235(p1: allocator_183d) -> Self { Self { _empty: 0 } }
}

impl allocator_25fa {
    #[inline]
    pub unsafe fn new_fcfb(p1: allocator_7139) -> Self { Self { _empty: 0 } }
}

impl allocator_9350 {
    #[inline]
    pub unsafe fn new_9475(p1: allocator_88b0) -> Self { Self { _empty: 0 } }
}

impl allocator_14eb {
    #[inline]
    pub unsafe fn new_19fe(p1: allocator_286a) -> Self { Self { _empty: 0 } }
}

impl allocator_5094 {
    #[inline]
    pub unsafe fn new_0a1a(p1: allocator_26d6) -> Self { Self { _empty: 0 } }
}

impl allocator_0642 {
    #[inline]
    pub unsafe fn new_e291(p1: allocator_a705) -> Self { Self { _empty: 0 } }
}

impl allocator_ecac {
    #[inline]
    pub unsafe fn new_0b0d(p1: allocator_fcec) -> Self { Self { _empty: 0 } }
}

impl allocator_9b92 {
    #[inline]
    pub unsafe fn new_b60b(p1: allocator_6970) -> Self { Self { _empty: 0 } }
}

impl allocator_d688 {
    #[inline]
    pub unsafe fn new_5660(p1: allocator_d261) -> Self { Self { _empty: 0 } }
}

impl allocator_a3dd {
    #[inline]
    pub unsafe fn new_01ef(p1: allocator_060e) -> Self { Self { _empty: 0 } }
}

impl allocator_b504 {
    #[inline]
    pub unsafe fn new_a114(p1: allocator_2404) -> Self { Self { _empty: 0 } }
}

impl allocator_7d96 {
    #[inline]
    pub unsafe fn new_6e46(p1: allocator_5698) -> Self { Self { _empty: 0 } }
}

impl allocator_6c62 {
    #[inline]
    pub unsafe fn new_6f50(p1: allocator_ec32) -> Self { Self { _empty: 0 } }
}

impl allocator_7ffa {
    #[inline]
    pub unsafe fn new_b23e(p1: allocator_62ae) -> Self { Self { _empty: 0 } }
}

impl allocator_55d6 {
    #[inline]
    pub unsafe fn new_0600(p1: allocator_f768) -> Self { Self { _empty: 0 } }
}

impl allocator_503d {
    #[inline]
    pub unsafe fn new_5759(p1: allocator_852a) -> Self { Self { _empty: 0 } }
}

impl allocator_8f3b {
    #[inline]
    pub unsafe fn new_602f(p1: allocator_4188) -> Self { Self { _empty: 0 } }
}

impl allocator_2c56 {
    #[inline]
    pub unsafe fn new_d743(p1: allocator_4b01) -> Self { Self { _empty: 0 } }
}

impl allocator_6fba {
    #[inline]
    pub unsafe fn new_TestInfo(p1: __Cr_allocator_TestInfo_2a370) -> Self { Self { _empty: 0 } }
}

impl allocator_a97d {
    #[inline]
    pub unsafe fn new_TestInfo(p1: __Cr_allocator_TestInfo_02f6d) -> Self { Self { _empty: 0 } }
}

impl allocator_ac31 {
    #[inline]
    pub unsafe fn new_TestInfo(p1: __Cr_allocator_TestInfo_8421e) -> Self { Self { _empty: 0 } }
}

impl allocator_cc66 {
    #[inline]
    pub unsafe fn new_TestInfo(p1: __Cr_allocator_TestInfo_5a27d) -> Self { Self { _empty: 0 } }
}

impl allocator_ba73 {
    #[inline]
    pub unsafe fn new_TestInfo(p1: __Cr_allocator_TestInfo_f7635) -> Self { Self { _empty: 0 } }
}

impl allocator_ba6e {
    #[inline]
    pub unsafe fn new_TestInfo(p1: __Cr_allocator_TestInfo_e8c84) -> Self { Self { _empty: 0 } }
}

impl allocator_8174 {
    #[inline]
    pub unsafe fn new_TestInfo(p1: __Cr_allocator_TestInfo_c1c24) -> Self { Self { _empty: 0 } }
}

impl allocator_cf56 {
    #[inline]
    pub unsafe fn new_TestInfo(p1: __Cr_allocator_TestInfo_03725) -> Self { Self { _empty: 0 } }
}

impl allocator_a0d4 {
    #[inline]
    pub unsafe fn new_TestInfo(p1: __Cr_allocator_TestInfo_2e4cc) -> Self { Self { _empty: 0 } }
}

impl allocator_ee3e {
    #[inline]
    pub unsafe fn new_TestInfo(p1: __Cr_allocator_TestInfo_68337) -> Self { Self { _empty: 0 } }
}

impl allocator_8047 {
    #[inline]
    pub unsafe fn new_TestInfo(p1: __Cr_allocator_TestInfo_ca397) -> Self { Self { _empty: 0 } }
}

impl allocator_6f63 {
    #[inline]
    pub unsafe fn new_TestInfo(p1: __Cr_allocator_TestInfo_ef386) -> Self { Self { _empty: 0 } }
}

impl allocator_9d80 {
    #[inline]
    pub unsafe fn new_TestInfo(p1: __Cr_allocator_TestInfo_03bda) -> Self { Self { _empty: 0 } }
}

impl allocator_20a5 {
    #[inline]
    pub unsafe fn new_TestInfo(p1: __Cr_allocator_TestInfo_a1017) -> Self { Self { _empty: 0 } }
}

impl allocator_4818 {
    #[inline]
    pub unsafe fn new_TestInfo(p1: __Cr_allocator_TestInfo_4c84b) -> Self { Self { _empty: 0 } }
}

impl allocator_c094 {
    #[inline]
    pub unsafe fn new_TestInfo(p1: __Cr_allocator_TestInfo_7b14f) -> Self { Self { _empty: 0 } }
}

impl allocator_715e {
    #[inline]
    pub unsafe fn new_TestInfo(p1: __Cr_allocator_TestInfo_6ec58) -> Self { Self { _empty: 0 } }
}

impl allocator_d825 {
    #[inline]
    pub unsafe fn new_TestInfo(p1: __Cr_allocator_TestInfo_f2e39) -> Self { Self { _empty: 0 } }
}

impl allocator_c9e2 {
    #[inline]
    pub unsafe fn new_TestInfo(p1: __Cr_allocator_TestInfo_a8881) -> Self { Self { _empty: 0 } }
}

impl allocator_2c38 {
    #[inline]
    pub unsafe fn new_TestInfo(p1: __Cr_allocator_TestInfo_08381) -> Self { Self { _empty: 0 } }
}

impl allocator_28ef {
    #[inline]
    pub unsafe fn new_TestInfo(p1: __Cr_allocator_TestInfo_e2b66) -> Self { Self { _empty: 0 } }
}

impl allocator_1978 {
    #[inline]
    pub unsafe fn new_TestInfo(p1: __Cr_allocator_TestInfo_29417) -> Self { Self { _empty: 0 } }
}

impl allocator_5e31 {
    #[inline]
    pub unsafe fn new_TestInfo(p1: __Cr_allocator_TestInfo_852db) -> Self { Self { _empty: 0 } }
}

impl allocator_4bc4 {
    #[inline]
    pub unsafe fn new_TestInfo(p1: __Cr_allocator_TestInfo_1baa7) -> Self { Self { _empty: 0 } }
}

impl allocator_b197 {
    #[inline]
    pub unsafe fn new_TestInfo(p1: __Cr_allocator_TestInfo_16fe0) -> Self { Self { _empty: 0 } }
}

impl allocator_9447 {
    #[inline]
    pub unsafe fn new_TestInfo(p1: __Cr_allocator_TestInfo_aa4be) -> Self { Self { _empty: 0 } }
}

impl allocator_4fc2 {
    #[inline]
    pub unsafe fn new_TestInfo(p1: __Cr_allocator_TestInfo_48c29) -> Self { Self { _empty: 0 } }
}

impl allocator_dc6e {
    #[inline]
    pub unsafe fn new_TestInfo(p1: __Cr_allocator_TestInfo_57a7f) -> Self { Self { _empty: 0 } }
}

impl allocator_52f3 {
    #[inline]
    pub unsafe fn new_TestInfo(p1: __Cr_allocator_TestInfo_2bc8e) -> Self { Self { _empty: 0 } }
}

impl allocator_b37e {
    #[inline]
    pub unsafe fn new_TestInfo(p1: __Cr_allocator_TestInfo_2769f) -> Self { Self { _empty: 0 } }
}

impl allocator_d4c8 {
    #[inline]
    pub unsafe fn new_TestInfo(p1: __Cr_allocator_TestInfo_d9e41) -> Self { Self { _empty: 0 } }
}

impl allocator_5bfa {
    #[inline]
    pub unsafe fn new_TestInfo(p1: __Cr_allocator_TestInfo_3aea8) -> Self { Self { _empty: 0 } }
}

impl allocator_be5f {
    #[inline]
    pub unsafe fn new_TestInfo(p1: __Cr_allocator_TestInfo_69acc) -> Self { Self { _empty: 0 } }
}

impl allocator_f584 {
    #[inline]
    pub unsafe fn new_State(p1: __Cr_allocator_State_550f7) -> Self { Self { _empty: 0 } }
}

impl allocator_f991 {
    #[inline]
    pub unsafe fn new_State(p1: __Cr_allocator_State_fe3a6) -> Self { Self { _empty: 0 } }
}

impl allocator_0432 {
    #[inline]
    pub unsafe fn new_State(p1: __Cr_allocator_State_b87d9) -> Self { Self { _empty: 0 } }
}

impl allocator_00ce {
    #[inline]
    pub unsafe fn new_TypedExpectation_fn(p1: __Cr_allocator_TypedExpectation_fn_27e00) -> Self { Self { _empty: 0 } }
}

impl allocator_7e24 {
    #[inline]
    pub unsafe fn new_TypedExpectation_fn(p1: __Cr_allocator_TypedExpectation_fn_7a145) -> Self { Self { _empty: 0 } }
}

impl allocator_dbbe {
    #[inline]
    pub unsafe fn new_TypedExpectation_fn(p1: __Cr_allocator_TypedExpectation_fn_f31cb) -> Self { Self { _empty: 0 } }
}

impl allocator_9963 {
    #[inline]
    pub unsafe fn new_TypedExpectation_fn(p1: __Cr_allocator_TypedExpectation_fn_53ff9) -> Self { Self { _empty: 0 } }
}

impl allocator_999a {
    #[inline]
    pub unsafe fn new_TypedExpectation_fn(p1: __Cr_allocator_TypedExpectation_fn_75531) -> Self { Self { _empty: 0 } }
}

impl allocator_1138 {
    #[inline]
    pub unsafe fn new_TypedExpectation_fn(p1: __Cr_allocator_TypedExpectation_fn_ae198) -> Self { Self { _empty: 0 } }
}

impl allocator_b262 {
    #[inline]
    pub unsafe fn new_TypedExpectation_fn(p1: __Cr_allocator_TypedExpectation_fn_bf1f5) -> Self { Self { _empty: 0 } }
}

impl allocator_c3f0 {
    #[inline]
    pub unsafe fn new_TypedExpectation_fn(p1: __Cr_allocator_TypedExpectation_fn_7c350) -> Self { Self { _empty: 0 } }
}

impl allocator_03bf {
    #[inline]
    pub unsafe fn new_TypedExpectation_fn(p1: __Cr_allocator_TypedExpectation_fn_b1338) -> Self { Self { _empty: 0 } }
}

impl allocator_a725 {
    #[inline]
    pub unsafe fn new_TypedExpectation_fn(p1: __Cr_allocator_TypedExpectation_fn_6ae94) -> Self { Self { _empty: 0 } }
}

impl allocator_311b {
    #[inline]
    pub unsafe fn new_TypedExpectation_fn(p1: __Cr_allocator_TypedExpectation_fn_e64dd) -> Self { Self { _empty: 0 } }
}

impl allocator_3d99 {
    #[inline]
    pub unsafe fn new_TypedExpectation_fn(p1: __Cr_allocator_TypedExpectation_fn_48603) -> Self { Self { _empty: 0 } }
}

impl allocator_fdad {
    #[inline]
    pub unsafe fn new_TypedExpectation_fn(p1: __Cr_allocator_TypedExpectation_fn_397b6) -> Self { Self { _empty: 0 } }
}

impl allocator_2661 {
    #[inline]
    pub unsafe fn new_TypedExpectation_fn(p1: __Cr_allocator_TypedExpectation_fn_bc516) -> Self { Self { _empty: 0 } }
}

impl allocator_8f8c {
    #[inline]
    pub unsafe fn new_TypedExpectation_fn(p1: __Cr_allocator_TypedExpectation_fn_b0846) -> Self { Self { _empty: 0 } }
}

impl allocator_a50e {
    #[inline]
    pub unsafe fn new_Maybe_u32(p1: allocator_Maybe_u32) -> Self { Self { _empty: 0 } }
}

impl allocator_22dd {
    #[inline]
    pub unsafe fn new_Reduction(p1: allocator_Reduction) -> Self { Self { _empty: 0 } }
}

impl allocator_2615 {
    #[inline]
    pub unsafe fn new_WasmModule(p1: allocator_WasmModule) -> Self { Self { _empty: 0 } }
}

impl allocator_f90c {
    #[inline]
    pub unsafe fn new_MockCompilationResolver(p1: allocator_MockCompilationResolver) -> Self { Self { _empty: 0 } }
}

impl allocator_pair_const_FastTypeIdType_fn {
    #[inline]
    pub unsafe fn new_i8(p1: crate::lib::__memory::allocator::allocator_i8) -> Self { Self { _empty: 0 } }
}

impl allocator_pair_const_i32_i32 {
    #[inline]
    pub unsafe fn new_i8(p1: crate::lib::__memory::allocator::allocator_i8) -> Self { Self { _empty: 0 } }
}

impl allocator_84fc {
    #[inline]
    pub unsafe fn new_i8(p1: crate::lib::__memory::allocator::allocator_i8) -> Self { Self { _empty: 0 } }
}

impl allocator_pair_const_string_pair_fn_fn {
    #[inline]
    pub unsafe fn new_i8(p1: crate::lib::__memory::allocator::allocator_i8) -> Self { Self { _empty: 0 } }
}

impl allocator_8405 {
    #[inline]
    pub unsafe fn new_i8(p1: crate::lib::__memory::allocator::allocator_i8) -> Self { Self { _empty: 0 } }
}

impl allocator_pair_const_usize_i32 {
    #[inline]
    pub unsafe fn new_i8(p1: crate::lib::__memory::allocator::allocator_i8) -> Self { Self { _empty: 0 } }
}

impl allocator_2d65 {
    #[inline]
    pub unsafe fn new_i8(p1: crate::lib::__memory::allocator::allocator_i8) -> Self { Self { _empty: 0 } }
}

impl allocator_pair_const_State_ptr_i32 {
    #[inline]
    pub unsafe fn new_i8(p1: crate::lib::__memory::allocator::allocator_i8) -> Self { Self { _empty: 0 } }
}

impl allocator_pair_const_Regexp_ptr_i32 {
    #[inline]
    pub unsafe fn new_i8(p1: crate::lib::__memory::allocator::allocator_i8) -> Self { Self { _empty: 0 } }
}

impl allocator_string {
    #[inline]
    pub unsafe fn new_i8(p1: crate::lib::__memory::allocator::allocator_i8) -> Self { Self { _empty: 0 } }
}

impl allocator_u8 {
    #[inline]
    pub unsafe fn new_i8(p1: crate::lib::__memory::allocator::allocator_i8) -> Self { Self { _empty: 0 } }
}

impl allocator_u32 {
    #[inline]
    pub unsafe fn new_i8(p1: crate::lib::__memory::allocator::allocator_i8) -> Self { Self { _empty: 0 } }
}

impl __Cr_allocator_u16_52d2b {
    #[inline]
    pub unsafe fn new_i8(p1: crate::lib::__memory::allocator::allocator_i8) -> Self { Self { _empty: 0 } }
}

impl __Cr_allocator_Chunk_773b5 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut ChunkSource_Chunk {
        if __n > __Cr_allocator_traits_allocator_Chunk_e572a::max_size_allocator_Chunk_0(*this) {
            __throw_bad_array_new_length();
        }
        __Cr___libcpp_allocate_Chunk___element_count_usize_35_3ed6f(__n, align_of::<ChunkSource_Chunk>())
    }
}

impl __Cr_allocator_AlignedSpace_6a8d4 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut FlagOps_optional_string_AlignedSpace {
        if __n > __Cr_allocator_traits_allocator_AlignedSpace_19c1b::max_size_allocator_AlignedSpace_0(*this) {
            __throw_bad_array_new_length();
        }
        __Cr___libcpp_allocate_AlignedSpace___element_count_usize_35_af6a0(
            __n,
            align_of::<FlagOps_optional_string_AlignedSpace>(),
        )
    }
}

impl __Cr_allocator_AlignedSpace_f7226 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut FlagOps_usize_AlignedSpace {
        if __n > __Cr_allocator_traits_allocator_AlignedSpace_38224::max_size_allocator_AlignedSpace_0(*this) {
            __throw_bad_array_new_length();
        }
        __Cr___libcpp_allocate_AlignedSpace___element_count_usize_35_4759a(
            __n,
            align_of::<FlagOps_usize_AlignedSpace>(),
        )
    }
}

impl __Cr_allocator_AlignedSpace_a841a {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut FlagOps_bool_AlignedSpace {
        if __n > __Cr_allocator_traits_allocator_AlignedSpace_f875d::max_size_allocator_AlignedSpace_0(*this) {
            __throw_bad_array_new_length();
        }
        __Cr___libcpp_allocate_AlignedSpace___element_count_usize_35_9fe93(__n, align_of::<FlagOps_bool_AlignedSpace>())
    }
}

impl __Cr_allocator_AlignedSpace_3edb0 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut FlagOps_optional_bool_AlignedSpace {
        if __n > __Cr_allocator_traits_allocator_AlignedSpace_212ce::max_size_allocator_AlignedSpace_0(*this) {
            __throw_bad_array_new_length();
        }
        __Cr___libcpp_allocate_AlignedSpace___element_count_usize_35_fd1ad(
            __n,
            align_of::<FlagOps_optional_bool_AlignedSpace>(),
        )
    }
}

impl __Cr_allocator_AlignedSpace_0f074 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut FlagOps_TimeBudgetType_AlignedSpace {
        if __n > __Cr_allocator_traits_allocator_AlignedSpace_26597::max_size_allocator_AlignedSpace_0(*this) {
            __throw_bad_array_new_length();
        }
        __Cr___libcpp_allocate_AlignedSpace___element_count_usize_35_27ca6(
            __n,
            align_of::<FlagOps_TimeBudgetType_AlignedSpace>(),
        )
    }
}

impl __Cr_allocator_AlignedSpace_36c80 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut FlagOps_optional_usize_AlignedSpace {
        if __n > __Cr_allocator_traits_allocator_AlignedSpace_a8904::max_size_allocator_AlignedSpace_0(*this) {
            __throw_bad_array_new_length();
        }
        __Cr___libcpp_allocate_AlignedSpace___element_count_usize_35_9c525(
            __n,
            align_of::<FlagOps_optional_usize_AlignedSpace>(),
        )
    }
}

impl __Cr_allocator_AlignedSpace_3cb66 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut FlagOps_string_AlignedSpace {
        if __n > __Cr_allocator_traits_allocator_AlignedSpace_ce619::max_size_allocator_AlignedSpace_0(*this) {
            __throw_bad_array_new_length();
        }
        __Cr___libcpp_allocate_AlignedSpace___element_count_usize_35_c09d7(
            __n,
            align_of::<FlagOps_string_AlignedSpace>(),
        )
    }
}

impl __Cr_allocator_AlignedSpace_0b67f {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut FlagOps_Duration_AlignedSpace {
        if __n > __Cr_allocator_traits_allocator_AlignedSpace_2e40c::max_size_allocator_AlignedSpace_0(*this) {
            __throw_bad_array_new_length();
        }
        __Cr___libcpp_allocate_AlignedSpace___element_count_usize_35_90fd3(
            __n,
            align_of::<FlagOps_Duration_AlignedSpace>(),
        )
    }
}

impl allocator_GenerationLimit {
    #[inline]
    pub unsafe fn allocate(
        this: *mut Self,
        __n: usize,
    ) -> *mut Heap_GenerationSizesFromHeapSize_Test_TestBody_GenerationLimit {
        if __n > allocator_traits_allocator_GenerationLimit::max_size_allocator_GenerationLimit_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_GenerationLimit(
            __n,
            align_of::<Heap_GenerationSizesFromHeapSize_Test_TestBody_GenerationLimit>(),
        )
    }
}

impl __Cr_allocator_Value_56af6 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut Value {
        if __n > __Cr_allocator_traits_allocator_Value_3ba48::max_size_allocator_Value_0(*this) {
            __throw_bad_array_new_length();
        }
        __Cr___libcpp_allocate_Value___element_count_usize_35_9f0e5(__n, align_of::<Value>())
    }
}

impl allocator_LastEdgeAndCounter {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut RegexpDFA_FindPathWithinLengthDFS_LastEdgeAndCounter {
        if __n > allocator_traits_allocator_LastEdgeAndCounter::max_size_allocator_LastEdgeAndCounter_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_LastEdgeAndCounter(__n, align_of::<RegexpDFA_FindPathWithinLengthDFS_LastEdgeAndCounter>())
    }
}

impl allocator_OldLimit {
    #[inline]
    pub unsafe fn allocate(
        this: *mut Self,
        __n: usize,
    ) -> *mut HeapTest_ExpectedGenerationLimitsForPhysicalMemory_Test_TestBody_OldLimit {
        if __n > allocator_traits_allocator_OldLimit::max_size_allocator_OldLimit_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_OldLimit(
            __n,
            align_of::<HeapTest_ExpectedGenerationLimitsForPhysicalMemory_Test_TestBody_OldLimit>(),
        )
    }
}

impl __Cr_allocator_TestCase_f53b5 {
    #[inline]
    pub unsafe fn allocate(
        this: *mut Self,
        __n: usize,
    ) -> *mut EncodeDecodeString8Test_ErrorCases_Test_TestBody_TestCase {
        if __n > __Cr_allocator_traits_allocator_TestCase_02173::max_size_allocator_TestCase_0(*this) {
            __throw_bad_array_new_length();
        }
        __Cr___libcpp_allocate_TestCase___element_count_usize_35_141a6(
            __n,
            align_of::<EncodeDecodeString8Test_ErrorCases_Test_TestBody_TestCase>(),
        )
    }
}

impl __Cr_allocator_TestCase_db987 {
    #[inline]
    pub unsafe fn allocate(
        this: *mut Self,
        __n: usize,
    ) -> *mut EncodeDecodeBinaryTest_ErrorCases_Test_TestBody_TestCase {
        if __n > __Cr_allocator_traits_allocator_TestCase_768a2::max_size_allocator_TestCase_0(*this) {
            __throw_bad_array_new_length();
        }
        __Cr___libcpp_allocate_TestCase___element_count_usize_35_11149(
            __n,
            align_of::<EncodeDecodeBinaryTest_ErrorCases_Test_TestBody_TestCase>(),
        )
    }
}

impl __Cr_allocator_TestCase_207b2 {
    #[inline]
    pub unsafe fn allocate(
        this: *mut Self,
        __n: usize,
    ) -> *mut EncodeDecodeInt32Test_DecodeErrorCases_Test_TestBody_TestCase {
        if __n > __Cr_allocator_traits_allocator_TestCase_a5565::max_size_allocator_TestCase_0(*this) {
            __throw_bad_array_new_length();
        }
        __Cr___libcpp_allocate_TestCase___element_count_usize_35_39c9b(
            __n,
            align_of::<EncodeDecodeInt32Test_DecodeErrorCases_Test_TestBody_TestCase>(),
        )
    }
}

impl __Cr_allocator_TestCase_d66e8 {
    #[inline]
    pub unsafe fn allocate(
        this: *mut Self,
        __n: usize,
    ) -> *mut EncodeDecodeString16Test_ErrorCases_Test_TestBody_TestCase {
        if __n > __Cr_allocator_traits_allocator_TestCase_b58d1::max_size_allocator_TestCase_0(*this) {
            __throw_bad_array_new_length();
        }
        __Cr___libcpp_allocate_TestCase___element_count_usize_35_c333b(
            __n,
            align_of::<EncodeDecodeString16Test_ErrorCases_Test_TestBody_TestCase>(),
        )
    }
}

impl __Cr_allocator_Wrapped_828e5 {
    #[inline]
    pub unsafe fn allocate(
        this: *mut Self,
        __n: usize,
    ) -> *mut StrongRootAllocatorTest_StructNotRetained_Test_TestBody_Wrapped {
        if __n > __Cr_allocator_traits_allocator_Wrapped_973ae::max_size_allocator_Wrapped_0(*this) {
            __throw_bad_array_new_length();
        }
        __Cr___libcpp_allocate_Wrapped___element_count_usize_35_85ffa(
            __n,
            align_of::<StrongRootAllocatorTest_StructNotRetained_Test_TestBody_Wrapped>(),
        )
    }
}

impl __Cr_allocator_Wrapped_b1da8 {
    #[inline]
    pub unsafe fn allocate(
        this: *mut Self,
        __n: usize,
    ) -> *mut StrongRootAllocatorTest_VectorOfStructNotRetained_Test_TestBody_Wrapped {
        if __n > __Cr_allocator_traits_allocator_Wrapped_9b602::max_size_allocator_Wrapped_0(*this) {
            __throw_bad_array_new_length();
        }
        __Cr___libcpp_allocate_Wrapped___element_count_usize_35_ef00b(
            __n,
            align_of::<StrongRootAllocatorTest_VectorOfStructNotRetained_Test_TestBody_Wrapped>(),
        )
    }
}

impl allocator_YoungLimit {
    #[inline]
    pub unsafe fn allocate(
        this: *mut Self,
        __n: usize,
    ) -> *mut HeapTest_ExpectedGenerationLimitsForPhysicalMemory_Test_TestBody_YoungLimit {
        if __n > allocator_traits_allocator_YoungLimit::max_size_allocator_YoungLimit_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_YoungLimit(
            __n,
            align_of::<HeapTest_ExpectedGenerationLimitsForPhysicalMemory_Test_TestBody_YoungLimit>(),
        )
    }
}

impl allocator_AnyInvocable_fn {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut absl_AnyInvocable_fn_1c00c {
        if __n > allocator_traits_allocator_AnyInvocable_fn::max_size_allocator_AnyInvocable_fn_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_AnyInvocable_fn(__n, align_of::<absl_AnyInvocable_fn_1c00c>())
    }
}

impl allocator_AlignedType_1 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut AlignedType_1 {
        if __n > allocator_traits_allocator_AlignedType_1::max_size_allocator_AlignedType_1_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_AlignedType_1(__n, align_of::<AlignedType_1>())
    }
}

impl allocator_AlignedType_2 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut AlignedType_2 {
        if __n > allocator_traits_allocator_AlignedType_2::max_size_allocator_AlignedType_2_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_AlignedType_2(__n, align_of::<AlignedType_2>())
    }
}

impl allocator_const_string_ptr {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *const string {
        if __n > allocator_traits_allocator_const_string_ptr::max_size_allocator_const_string_ptr_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_const_string_ptr(__n, align_of::<*const string>())
    }
}

impl allocator_504b {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *const MatcherDescriberInterface {
        if __n > allocator_traits_e15f::max_size_f571(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_dce7(__n, align_of::<*const MatcherDescriberInterface>())
    }
}

impl allocator_const_TestInfo_ptr {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *const TestInfo {
        if __n > allocator_traits_allocator_const_TestInfo_ptr::max_size_allocator_const_TestInfo_ptr_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_const_TestInfo_ptr(__n, align_of::<*const TestInfo>())
    }
}

impl allocator_894b {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *const SnapshotSourceScopeData {
        if __n > allocator_traits_1065::max_size_58fb(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_7f8a(__n, align_of::<*const SnapshotSourceScopeData>())
    }
}

impl allocator_const_HeapGraphEdge_ptr {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *const HeapGraphEdge {
        if __n > allocator_traits_30c9::max_size_4054(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_const_HeapGraphEdge_ptr(__n, align_of::<*const HeapGraphEdge>())
    }
}

impl allocator_const_Operator_ptr {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *const Operator {
        if __n > allocator_traits_allocator_const_Operator_ptr::max_size_allocator_const_Operator_ptr_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_const_Operator_ptr(__n, align_of::<*const Operator>())
    }
}

impl allocator_const_SubType_ptr {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *const SubType {
        if __n > allocator_traits_allocator_const_SubType_ptr::max_size_allocator_const_SubType_ptr_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_const_SubType_ptr(__n, align_of::<*const SubType>())
    }
}

impl allocator_const_void_ptr {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *const rt::c_void {
        if __n > allocator_traits_allocator_const_void_ptr::max_size_allocator_const_void_ptr_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_const_void_ptr(__n, align_of::<*const rt::c_void>())
    }
}

impl allocator_CustomSpaceIndex {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut CustomSpaceIndex {
        if __n > allocator_traits_allocator_CustomSpaceIndex::max_size_allocator_CustomSpaceIndex_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_CustomSpaceIndex(__n, align_of::<CustomSpaceIndex>())
    }
}

impl allocator_Block {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut Block {
        if __n > allocator_traits_allocator_Block::max_size_allocator_Block_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_Block(__n, align_of::<Block>())
    }
}

impl allocator_Allocation {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut TestAllocationSampler_Allocation {
        if __n > allocator_traits_allocator_Allocation::max_size_allocator_Allocation_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_Allocation(__n, align_of::<TestAllocationSampler_Allocation>())
    }
}

impl allocator_375c {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut BasicCrossThreadPersistent_GCed_69a7 {
        if __n > allocator_traits_d598::max_size_05ec(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_3dd4(__n, align_of::<BasicCrossThreadPersistent_GCed_69a7>())
    }
}

impl allocator_3db1 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut BasicCrossThreadPersistent_GCed_e4e9 {
        if __n > allocator_traits_ec2e::max_size_b699(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_5df8(__n, align_of::<BasicCrossThreadPersistent_GCed_e4e9>())
    }
}

impl allocator_cf8a {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut BasicMember_GCed_50b4 {
        if __n > allocator_traits_a6a0::max_size_b4f0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_6224(__n, align_of::<BasicMember_GCed_50b4>())
    }
}

impl allocator_ce71 {
    #[inline]
    pub unsafe fn allocate(
        this: *mut Self,
        __n: usize,
    ) -> *mut internal_BasicPersistent_GCed_StrongPersistentPolicy_cfae4 {
        if __n > allocator_traits_911e::max_size_4c1b(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_dbf0(__n, align_of::<internal_BasicPersistent_GCed_StrongPersistentPolicy_cfae4>())
    }
}

impl allocator_75ea {
    #[inline]
    pub unsafe fn allocate(
        this: *mut Self,
        __n: usize,
    ) -> *mut internal_BasicPersistent_GCed_WeakPersistentPolicy_648e9 {
        if __n > allocator_traits_9ff2::max_size_42fe(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_47c9(__n, align_of::<internal_BasicPersistent_GCed_WeakPersistentPolicy_648e9>())
    }
}

impl allocator_e21a {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut BasicPersistent_GCed_131072_161b {
        if __n > allocator_traits_8099::max_size_b8f9(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_748b(__n, align_of::<BasicPersistent_GCed_131072_161b>())
    }
}

impl allocator_8671 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut BasicPersistent_GCed_240_StrongPersistentPolicy {
        if __n > allocator_traits_d8e0::max_size_7e1a(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_7721(__n, align_of::<BasicPersistent_GCed_240_StrongPersistentPolicy>())
    }
}

impl allocator_9b88 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut BasicPersistent_GCed_8_StrongPersistentPolicy {
        if __n > allocator_traits_03d6::max_size_24f3(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_105c(__n, align_of::<BasicPersistent_GCed_8_StrongPersistentPolicy>())
    }
}

impl allocator_77ff {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut BasicPersistent_EphemeronKey_9f7d {
        if __n > allocator_traits_d740::max_size_7f47(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_44f3(__n, align_of::<BasicPersistent_EphemeronKey_9f7d>())
    }
}

impl allocator_HeapObjectHeader_ptr {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut HeapObjectHeader {
        if __n > allocator_traits_allocator_HeapObjectHeader_ptr::max_size_allocator_HeapObjectHeader_ptr_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_HeapObjectHeader_ptr(__n, align_of::<*mut HeapObjectHeader>())
    }
}

impl allocator_CopyableAny {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut CopyableAny {
        if __n > allocator_traits_allocator_CopyableAny::max_size_allocator_CopyableAny_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_CopyableAny(__n, align_of::<CopyableAny>())
    }
}

impl allocator_DictionaryEntry_string {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut DictionaryEntry_string {
        if __n > allocator_traits_allocator_DictionaryEntry_string::max_size_f1ed(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_DictionaryEntry_string(__n, align_of::<DictionaryEntry_string>())
    }
}

impl allocator_DictionaryEntry_vector_i32 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut DictionaryEntry_vector_i32 {
        if __n > allocator_traits_08d8::max_size_9879(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_DictionaryEntry_vector_i32(__n, align_of::<DictionaryEntry_vector_i32>())
    }
}

impl allocator_DictionaryEntry_vector_u8 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut DictionaryEntry_vector_u8 {
        if __n > allocator_traits_a3f5::max_size_6175(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_DictionaryEntry_vector_u8(__n, align_of::<DictionaryEntry_vector_u8>())
    }
}

impl allocator_DictionaryEntry_vector_u16 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut DictionaryEntry_vector_u16 {
        if __n > allocator_traits_f0ef::max_size_1067(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_DictionaryEntry_vector_u16(__n, align_of::<DictionaryEntry_vector_u16>())
    }
}

impl allocator_ElementOfImplCorpusType {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut ElementOfImplCorpusType {
        if __n > allocator_traits_d9bd::max_size_c398(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_ElementOfImplCorpusType(__n, align_of::<ElementOfImplCorpusType>())
    }
}

impl allocator_FilePathAndData {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut FilePathAndData {
        if __n > allocator_traits_allocator_FilePathAndData::max_size_allocator_FilePathAndData_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_FilePathAndData(__n, align_of::<FilePathAndData>())
    }
}

impl allocator_FuzzTest_ptr {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut FuzzTest {
        if __n > allocator_traits_allocator_FuzzTest_ptr::max_size_allocator_FuzzTest_ptr_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_FuzzTest_ptr(__n, align_of::<*mut FuzzTest>())
    }
}

impl allocator_FuzzTest {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut FuzzTest {
        if __n > allocator_traits_allocator_FuzzTest::max_size_allocator_FuzzTest_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_FuzzTest(__n, align_of::<FuzzTest>())
    }
}

impl allocator_Input_ptr {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut FuzzTestFuzzerImpl_Input {
        if __n > allocator_traits_allocator_Input_ptr::max_size_allocator_Input_ptr_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_Input_ptr(__n, align_of::<*mut FuzzTestFuzzerImpl_Input>())
    }
}

impl allocator_Input {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut FuzzTestFuzzerImpl_Input {
        if __n > allocator_traits_allocator_Input::max_size_allocator_Input_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_Input(__n, align_of::<FuzzTestFuzzerImpl_Input>())
    }
}

impl allocator_Edge {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut RegexpDFA_Edge {
        if __n > allocator_traits_allocator_Edge::max_size_allocator_Edge_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_Edge(__n, align_of::<RegexpDFA_Edge>())
    }
}

impl allocator_StateTransition {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut RegexpDFA_State_StateTransition {
        if __n > allocator_traits_allocator_StateTransition::max_size_allocator_StateTransition_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_StateTransition(__n, align_of::<RegexpDFA_State_StateTransition>())
    }
}

impl __Cr_allocator_State_8f3d0 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut RegexpDFA_State {
        if __n > allocator_traits_allocator_State::max_size_allocator_State_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_State(__n, align_of::<RegexpDFA_State>())
    }
}

impl allocator_ASTNode_ptr {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut ASTNode {
        if __n > allocator_traits_allocator_ASTNode_ptr::max_size_allocator_ASTNode_ptr_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_ASTNode_ptr(__n, align_of::<*mut ASTNode>())
    }
}

impl allocator_ASTNode {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut ASTNode {
        if __n > allocator_traits_allocator_ASTNode::max_size_allocator_ASTNode_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_ASTNode(__n, align_of::<ASTNode>())
    }
}

impl allocator_IRObject {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut IRObject {
        if __n > allocator_traits_allocator_IRObject::max_size_allocator_IRObject_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_IRObject(__n, align_of::<IRObject>())
    }
}

impl allocator_State_ptr_ptr {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut *mut DFA_State {
        if __n > allocator_traits_allocator_State_ptr_ptr::max_size_allocator_State_ptr_ptr_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_State_ptr_ptr(__n, align_of::<*mut *mut DFA_State>())
    }
}

impl allocator_State_ptr {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut DFA_State {
        if __n > allocator_traits_allocator_State_ptr::max_size_allocator_State_ptr_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_State_ptr(__n, align_of::<*mut DFA_State>())
    }
}

impl allocator_Frame {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut Frame {
        if __n > allocator_traits_allocator_Frame::max_size_allocator_Frame_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_Frame(__n, align_of::<Frame>())
    }
}

impl allocator_InstCond {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut InstCond {
        if __n > allocator_traits_allocator_InstCond::max_size_allocator_InstCond_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_InstCond(__n, align_of::<InstCond>())
    }
}

impl allocator_Job {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut Job {
        if __n > allocator_traits_allocator_Job::max_size_allocator_Job_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_Job(__n, align_of::<Job>())
    }
}

impl allocator_AddState {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut NFA_AddState {
        if __n > allocator_traits_allocator_AddState::max_size_allocator_AddState_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_AddState(__n, align_of::<NFA_AddState>())
    }
}

impl allocator_Thread_ptr {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut NFA_Thread {
        if __n > allocator_traits_allocator_Thread_ptr::max_size_allocator_Thread_ptr_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_Thread_ptr(__n, align_of::<*mut NFA_Thread>())
    }
}

impl allocator_Thread {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut NFA_Thread {
        if __n > allocator_traits_allocator_Thread::max_size_allocator_Thread_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_Thread(__n, align_of::<NFA_Thread>())
    }
}

impl allocator_Prefilter_ptr {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut Prefilter {
        if __n > allocator_traits_allocator_Prefilter_ptr::max_size_allocator_Prefilter_ptr_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_Prefilter_ptr(__n, align_of::<*mut Prefilter>())
    }
}

impl allocator_Entry {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut PrefilterTree_Entry {
        if __n > allocator_traits_allocator_Entry::max_size_allocator_Entry_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_Entry(__n, align_of::<PrefilterTree_Entry>())
    }
}

impl allocator_Inst {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut Prog_Inst {
        if __n > allocator_traits_allocator_Inst::max_size_allocator_Inst_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_Inst(__n, align_of::<Prog_Inst>())
    }
}

impl allocator_RE2_ptr {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut RE2 {
        if __n > allocator_traits_allocator_RE2_ptr::max_size_allocator_RE2_ptr_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_RE2_ptr(__n, align_of::<*mut RE2>())
    }
}

impl allocator_Regexp_ptr {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut Regexp {
        if __n > allocator_traits_allocator_Regexp_ptr::max_size_allocator_Regexp_ptr_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_Regexp_ptr(__n, align_of::<*mut Regexp>())
    }
}

impl allocator_RuneRange {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut RuneRange {
        if __n > allocator_traits_allocator_RuneRange::max_size_allocator_RuneRange_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_RuneRange(__n, align_of::<RuneRange>())
    }
}

impl __Cr_allocator_IndexValue_31d6c {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut SparseArray_i32_IndexValue {
        if __n > __Cr_allocator_traits_allocator_IndexValue_ce9a8::max_size_allocator_IndexValue_0(*this) {
            __throw_bad_array_new_length();
        }
        __Cr___libcpp_allocate_IndexValue___element_count_usize_35_15176(__n, align_of::<SparseArray_i32_IndexValue>())
    }
}

impl __Cr_allocator_IndexValue_47070 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut SparseArray_Thread_ptr_IndexValue {
        if __n > __Cr_allocator_traits_allocator_IndexValue_2810d::max_size_allocator_IndexValue_0(*this) {
            __throw_bad_array_new_length();
        }
        __Cr___libcpp_allocate_IndexValue___element_count_usize_35_87f70(
            __n,
            align_of::<SparseArray_Thread_ptr_IndexValue>(),
        )
    }
}

impl allocator_Splice {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut Splice {
        if __n > allocator_traits_allocator_Splice::max_size_allocator_Splice_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_Splice(__n, align_of::<Splice>())
    }
}

impl allocator_WalkState_bool_ptr {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut WalkState_bool {
        if __n > allocator_traits_allocator_WalkState_bool_ptr::max_size_allocator_WalkState_bool_ptr_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_WalkState_bool_ptr(__n, align_of::<*mut WalkState_bool>())
    }
}

impl allocator_WalkState_bool {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut WalkState_bool {
        if __n > allocator_traits_allocator_WalkState_bool::max_size_allocator_WalkState_bool_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_WalkState_bool(__n, align_of::<WalkState_bool>())
    }
}

impl allocator_WalkState_i32_ptr {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut WalkState_i32 {
        if __n > allocator_traits_allocator_WalkState_i32_ptr::max_size_allocator_WalkState_i32_ptr_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_WalkState_i32_ptr(__n, align_of::<*mut WalkState_i32>())
    }
}

impl allocator_WalkState_i32 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut WalkState_i32 {
        if __n > allocator_traits_allocator_WalkState_i32::max_size_allocator_WalkState_i32_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_WalkState_i32(__n, align_of::<WalkState_i32>())
    }
}

impl allocator_WalkState_Frag_ptr {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut WalkState_Frag {
        if __n > allocator_traits_allocator_WalkState_Frag_ptr::max_size_allocator_WalkState_Frag_ptr_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_WalkState_Frag_ptr(__n, align_of::<*mut WalkState_Frag>())
    }
}

impl allocator_WalkState_Frag {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut WalkState_Frag {
        if __n > allocator_traits_allocator_WalkState_Frag::max_size_allocator_WalkState_Frag_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_WalkState_Frag(__n, align_of::<WalkState_Frag>())
    }
}

impl allocator_WalkState_Info_ptr_ptr {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut WalkState_Info_ptr {
        if __n > allocator_traits_allocator_WalkState_Info_ptr_ptr::max_size_d808(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_WalkState_Info_ptr_ptr(__n, align_of::<*mut WalkState_Info_ptr>())
    }
}

impl allocator_WalkState_Info_ptr {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut WalkState_Info_ptr {
        if __n > allocator_traits_allocator_WalkState_Info_ptr::max_size_allocator_WalkState_Info_ptr_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_WalkState_Info_ptr(__n, align_of::<WalkState_Info_ptr>())
    }
}

impl allocator_WalkState_Regexp_ptr_ptr {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut WalkState_Regexp_ptr {
        if __n > allocator_traits_9094::max_size_8711(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_WalkState_Regexp_ptr_ptr(__n, align_of::<*mut WalkState_Regexp_ptr>())
    }
}

impl allocator_WalkState_Regexp_ptr {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut WalkState_Regexp_ptr {
        if __n > allocator_traits_allocator_WalkState_Regexp_ptr::max_size_allocator_WalkState_Regexp_ptr_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_WalkState_Regexp_ptr(__n, align_of::<WalkState_Regexp_ptr>())
    }
}

impl allocator_i8 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut i8 {
        if __n > allocator_traits_allocator_i8::max_size_allocator_i8_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_i8(__n, align_of::<i8>())
    }
}

impl allocator_3ee4 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __hash_node_const_i8_ptr_void_ptr {
        if __n > allocator_traits_76c9::max_size_5a67(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_3805(__n, align_of::<__hash_node_const_i8_ptr_void_ptr>())
    }
}

impl allocator_c995 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __hash_node_const_HeapEntry_ptr_void_ptr {
        if __n > allocator_traits_5448::max_size_f3d9(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_333d(__n, align_of::<__hash_node_const_HeapEntry_ptr_void_ptr>())
    }
}

impl allocator_a10f {
    #[inline]
    pub unsafe fn __Cr_allocate_usize_bbdb6(this: *mut Self, __n: usize) -> *mut __hash_node_0dda {
        if __n > allocator_traits_342b::max_size_1b38(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_e0db(__n, align_of::<__hash_node_0dda>())
    }
}

impl allocator_5354 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __hash_node_e83b {
        if __n > allocator_traits_e350::max_size_b3f6(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_3c08(__n, align_of::<__hash_node_e83b>())
    }
}

impl allocator_9476 {
    #[inline]
    pub unsafe fn __Cr_allocate_usize_4d269(this: *mut Self, __n: usize) -> *mut __hash_node_5ff8 {
        if __n > allocator_traits_77e5::max_size_25af(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_11e4(__n, align_of::<__hash_node_5ff8>())
    }
}

impl allocator_1011 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __hash_node_55b8 {
        if __n > allocator_traits_0f2d::max_size_5860(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_bfbd(__n, align_of::<__hash_node_55b8>())
    }
}

impl allocator_9b15 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __hash_node_3016 {
        if __n > allocator_traits_5f42::max_size_8f8c(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_ba22(__n, align_of::<__hash_node_3016>())
    }
}

impl allocator_ac17 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __hash_node_85c7 {
        if __n > allocator_traits_4135::max_size_3398(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_0bb7(__n, align_of::<__hash_node_85c7>())
    }
}

impl allocator_5241 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __hash_node_InlineCacheState_void_ptr {
        if __n > allocator_traits_395e::max_size_3538(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_90bf(__n, align_of::<__hash_node_InlineCacheState_void_ptr>())
    }
}

impl allocator___hash_node_OpIndex_void_ptr {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __hash_node_OpIndex_void_ptr {
        if __n > allocator_traits_9ce5::max_size_5b1a(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate___hash_node_OpIndex_void_ptr(__n, align_of::<__hash_node_OpIndex_void_ptr>())
    }
}

impl allocator___hash_node_NodeType_void_ptr {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __hash_node_NodeType_void_ptr {
        if __n > allocator_traits_81fa::max_size_346d(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate___hash_node_NodeType_void_ptr(__n, align_of::<__hash_node_NodeType_void_ptr>())
    }
}

impl allocator_bf54 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __Cr___hash_node_MockJobHandle_ptr_void_ptr_7525d {
        if __n > allocator_traits_61b7::max_size_d3f4(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_e046(__n, align_of::<__Cr___hash_node_MockJobHandle_ptr_void_ptr_7525d>())
    }
}

impl allocator_e69c {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __Cr___hash_node_MockJobHandle_ptr_void_ptr_c3294 {
        if __n > allocator_traits_8100::max_size_8108(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_727e(__n, align_of::<__Cr___hash_node_MockJobHandle_ptr_void_ptr_c3294>())
    }
}

impl allocator_29d9 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __hash_node_CanonicalTypeIndex_void_ptr {
        if __n > allocator_traits_85af::max_size_a30e(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_42f2(__n, align_of::<__hash_node_CanonicalTypeIndex_void_ptr>())
    }
}

impl allocator_af58 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut __hash_node_base_a077 {
        if __n > allocator_traits_786e::max_size_6e4a(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_f1fa(__n, align_of::<*mut __hash_node_base_a077>())
    }
}

impl allocator_887d {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut __hash_node_base_f664 {
        if __n > allocator_traits_0a76::max_size_75ea(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_7ac8(__n, align_of::<*mut __hash_node_base_f664>())
    }
}

impl allocator_aecf {
    #[inline]
    pub unsafe fn __Cr_allocate_usize_6a980(this: *mut Self, __n: usize) -> *mut *mut __hash_node_base_5ed9 {
        if __n > allocator_traits_c916::max_size_416b(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_7c26(__n, align_of::<*mut __hash_node_base_5ed9>())
    }
}

impl allocator_7444 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut __hash_node_base_ff68 {
        if __n > allocator_traits_4c15::max_size_ffa7(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_6d8b(__n, align_of::<*mut __hash_node_base_ff68>())
    }
}

impl allocator_adf1 {
    #[inline]
    pub unsafe fn __Cr_allocate_usize_6cb21(this: *mut Self, __n: usize) -> *mut *mut __hash_node_base_5e66 {
        if __n > allocator_traits_7034::max_size_dc16(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_b7ae(__n, align_of::<*mut __hash_node_base_5e66>())
    }
}

impl allocator_f83b {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut __hash_node_base_1b82 {
        if __n > allocator_traits_23e3::max_size_7084(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_18b4(__n, align_of::<*mut __hash_node_base_1b82>())
    }
}

impl allocator_1172 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut __hash_node_base_0efd {
        if __n > allocator_traits_d780::max_size_043b(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_b65b(__n, align_of::<*mut __hash_node_base_0efd>())
    }
}

impl allocator_9eac {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut __hash_node_base_6bce {
        if __n > allocator_traits_d845::max_size_51b1(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_bb7b(__n, align_of::<*mut __hash_node_base_6bce>())
    }
}

impl allocator_ddbe {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut __hash_node_base_5825 {
        if __n > allocator_traits_e1ac::max_size_30fc(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_d46c(__n, align_of::<*mut __hash_node_base_5825>())
    }
}

impl allocator_69e3 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut __hash_node_base___hash_node_OpIndex_void_ptr_ptr {
        if __n > allocator_traits_5c54::max_size_9fe3(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_b380(__n, align_of::<*mut __hash_node_base___hash_node_OpIndex_void_ptr_ptr>())
    }
}

impl allocator_f4dd {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut __hash_node_base_4205 {
        if __n > allocator_traits_4b7f::max_size_ffff(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_58e5(__n, align_of::<*mut __hash_node_base_4205>())
    }
}

impl allocator_951f {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut __hash_node_base_b491 {
        if __n > allocator_traits_7c2d::max_size_9ce7(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_effa(__n, align_of::<*mut __hash_node_base_b491>())
    }
}

impl allocator_63ff {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut __hash_node_base_8d7a {
        if __n > allocator_traits_0501::max_size_00b8(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_7274(__n, align_of::<*mut __hash_node_base_8d7a>())
    }
}

impl allocator_02e1 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut __hash_node_base_f396 {
        if __n > allocator_traits_ae81::max_size_9568(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_acca(__n, align_of::<*mut __hash_node_base_f396>())
    }
}

impl allocator___list_node_CopyableAny_void_ptr {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __list_node_CopyableAny_void_ptr {
        if __n > allocator_traits_f7d1::max_size_dcaa(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate___list_node_CopyableAny_void_ptr(__n, align_of::<__list_node_CopyableAny_void_ptr>())
    }
}

impl allocator_dd0b {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __list_node_ElementOfImplCorpusType_void_ptr {
        if __n > allocator_traits_5ed0::max_size_0278(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_74f3(__n, align_of::<__list_node_ElementOfImplCorpusType_void_ptr>())
    }
}

impl allocator___list_node_i32_void_ptr {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __list_node_i32_void_ptr {
        if __n > allocator_traits_02c3::max_size_c092(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate___list_node_i32_void_ptr(__n, align_of::<__list_node_i32_void_ptr>())
    }
}

impl allocator_5206 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __list_node_261e {
        if __n > allocator_traits_ecc9::max_size_170b(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_de44(__n, align_of::<__list_node_261e>())
    }
}

impl allocator___list_node_tuple_i8_void_ptr {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __list_node_tuple_i8_void_ptr {
        if __n > allocator_traits_39c4::max_size_f15e(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate___list_node_tuple_i8_void_ptr(__n, align_of::<__list_node_tuple_i8_void_ptr>())
    }
}

impl allocator_2903 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __list_node_6b16 {
        if __n > allocator_traits_b894::max_size_bca9(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_3097(__n, align_of::<__list_node_6b16>())
    }
}

impl allocator_6b8a {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __list_node_ba5d {
        if __n > allocator_traits_819a::max_size_2249(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_7008(__n, align_of::<__list_node_ba5d>())
    }
}

impl allocator_92fa {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __list_node_4eab {
        if __n > allocator_traits_ddd8::max_size_e196(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_00d7(__n, align_of::<__list_node_4eab>())
    }
}

impl allocator_bf8c {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __list_node_df83 {
        if __n > allocator_traits_edd2::max_size_fbe4(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_8eb0(__n, align_of::<__list_node_df83>())
    }
}

impl allocator_822b {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __list_node_3af6 {
        if __n > allocator_traits_a8cc::max_size_b3ad(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_e72d(__n, align_of::<__list_node_3af6>())
    }
}

impl allocator_0b87 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __list_node_3656 {
        if __n > allocator_traits_ed03::max_size_caf6(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_1def(__n, align_of::<__list_node_3656>())
    }
}

impl allocator_5221 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __list_node_ff9f {
        if __n > __Cr_allocator_traits_f1b3_cf1b3::max_size_81c8(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_e7ce(__n, align_of::<__list_node_ff9f>())
    }
}

impl allocator_6304 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __list_node_6e62 {
        if __n > allocator_traits_8600::max_size_f99b(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_7a2d(__n, align_of::<__list_node_6e62>())
    }
}

impl allocator_2d38 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __list_node_a585 {
        if __n > allocator_traits_e009::max_size_aef9(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_8d7c(__n, align_of::<__list_node_a585>())
    }
}

impl allocator_514c {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __list_node_cdb3 {
        if __n > allocator_traits_8403::max_size_afc7(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_6679(__n, align_of::<__list_node_cdb3>())
    }
}

impl allocator___list_node_usize_void_ptr {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __list_node_usize_void_ptr {
        if __n > allocator_traits_1386::max_size_10fb(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate___list_node_usize_void_ptr(__n, align_of::<__list_node_usize_void_ptr>())
    }
}

impl allocator_750f {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __list_node_JumpTablePatcher_void_ptr {
        if __n > allocator_traits_6f41::max_size_e06b(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_d6be(__n, align_of::<__list_node_JumpTablePatcher_void_ptr>())
    }
}

impl allocator_be29 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __list_node_JumpTableRunner_void_ptr {
        if __n > allocator_traits_3b36::max_size_8bd6(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_9d3f(__n, align_of::<__list_node_JumpTableRunner_void_ptr>())
    }
}

impl allocator_8b79 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __list_node_ThreadWithNewIsolate_void_ptr {
        if __n > allocator_traits_d584::max_size_a74c(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_dbb5(__n, align_of::<__list_node_ThreadWithNewIsolate_void_ptr>())
    }
}

impl allocator_5460 {
    #[inline]
    pub unsafe fn allocate(
        this: *mut Self,
        __n: usize,
    ) -> *mut __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_c877b {
        if __n > allocator_traits_54bc::max_size_4de3(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_4f34(__n, align_of::<__Cr___shared_ptr_emplace_Lambda_allocator_Lambda_c877b>())
    }
}

impl allocator_9aa3 {
    #[inline]
    pub unsafe fn allocate(
        this: *mut Self,
        __n: usize,
    ) -> *mut __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_455e2 {
        if __n > allocator_traits_5961::max_size_05e7(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_5ed3(__n, align_of::<__Cr___shared_ptr_emplace_Lambda_allocator_Lambda_455e2>())
    }
}

impl allocator_2638 {
    #[inline]
    pub unsafe fn allocate(
        this: *mut Self,
        __n: usize,
    ) -> *mut __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_87178 {
        if __n > allocator_traits_c451::max_size_18f7(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_2d78(__n, align_of::<__Cr___shared_ptr_emplace_Lambda_allocator_Lambda_87178>())
    }
}

impl allocator_9c8f {
    #[inline]
    pub unsafe fn allocate(
        this: *mut Self,
        __n: usize,
    ) -> *mut __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_106fe {
        if __n > allocator_traits_b6f3::max_size_2d67(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_898d(__n, align_of::<__Cr___shared_ptr_emplace_Lambda_allocator_Lambda_106fe>())
    }
}

impl allocator_d865 {
    #[inline]
    pub unsafe fn allocate(
        this: *mut Self,
        __n: usize,
    ) -> *mut __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_475dc {
        if __n > allocator_traits_d0ed::max_size_e9ab(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_fcc8(__n, align_of::<__Cr___shared_ptr_emplace_Lambda_allocator_Lambda_475dc>())
    }
}

impl allocator_af17 {
    #[inline]
    pub unsafe fn allocate(
        this: *mut Self,
        __n: usize,
    ) -> *mut __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_092f9 {
        if __n > allocator_traits_ea18::max_size_aa02(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_0507(__n, align_of::<__Cr___shared_ptr_emplace_Lambda_allocator_Lambda_092f9>())
    }
}

impl allocator_f0f8 {
    #[inline]
    pub unsafe fn allocate(
        this: *mut Self,
        __n: usize,
    ) -> *mut __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_d1715 {
        if __n > allocator_traits_797b::max_size_8740(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_84b7(__n, align_of::<__Cr___shared_ptr_emplace_Lambda_allocator_Lambda_d1715>())
    }
}

impl allocator_2d86 {
    #[inline]
    pub unsafe fn allocate(
        this: *mut Self,
        __n: usize,
    ) -> *mut __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_b77b0 {
        if __n > allocator_traits_b9f6::max_size_416e(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_c18f(__n, align_of::<__Cr___shared_ptr_emplace_Lambda_allocator_Lambda_b77b0>())
    }
}

impl allocator_df2f {
    #[inline]
    pub unsafe fn allocate(
        this: *mut Self,
        __n: usize,
    ) -> *mut __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_b3e3c {
        if __n > allocator_traits_dc1e::max_size_8a94(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_1030(__n, align_of::<__Cr___shared_ptr_emplace_Lambda_allocator_Lambda_b3e3c>())
    }
}

impl allocator_d2f0 {
    #[inline]
    pub unsafe fn allocate(
        this: *mut Self,
        __n: usize,
    ) -> *mut __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_b9779 {
        if __n > allocator_traits_8c77::max_size_d2e7(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_d5ba(__n, align_of::<__Cr___shared_ptr_emplace_Lambda_allocator_Lambda_b9779>())
    }
}

impl allocator_2245 {
    #[inline]
    pub unsafe fn allocate(
        this: *mut Self,
        __n: usize,
    ) -> *mut __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_77ca7 {
        if __n > allocator_traits_76c6::max_size_4333(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_4682(__n, align_of::<__Cr___shared_ptr_emplace_Lambda_allocator_Lambda_77ca7>())
    }
}

impl allocator_3b40 {
    #[inline]
    pub unsafe fn allocate(
        this: *mut Self,
        __n: usize,
    ) -> *mut __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_3f7df {
        if __n > allocator_traits_691e::max_size_bc0b(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_c15a(__n, align_of::<__Cr___shared_ptr_emplace_Lambda_allocator_Lambda_3f7df>())
    }
}

impl allocator_1d39 {
    #[inline]
    pub unsafe fn allocate(
        this: *mut Self,
        __n: usize,
    ) -> *mut __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_494bd {
        if __n > allocator_traits_3432::max_size_3ba8(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_e279(__n, align_of::<__Cr___shared_ptr_emplace_Lambda_allocator_Lambda_494bd>())
    }
}

impl allocator_a283 {
    #[inline]
    pub unsafe fn allocate(
        this: *mut Self,
        __n: usize,
    ) -> *mut __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_d4004 {
        if __n > allocator_traits_6563::max_size_ec42(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_7cb9(__n, align_of::<__Cr___shared_ptr_emplace_Lambda_allocator_Lambda_d4004>())
    }
}

impl allocator_17cc {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __shared_ptr_emplace_tuple_bool_bool_299d {
        if __n > allocator_traits_b4f9::max_size_b77c(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_19e9(__n, align_of::<__shared_ptr_emplace_tuple_bool_bool_299d>())
    }
}

impl allocator_208e {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __shared_ptr_emplace_1b76 {
        if __n > allocator_traits_40c9::max_size_9bce(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_8a56(__n, align_of::<__shared_ptr_emplace_1b76>())
    }
}

impl allocator_baf7 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __shared_ptr_emplace_b5db {
        if __n > allocator_traits_233c::max_size_736a(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_0206(__n, align_of::<__shared_ptr_emplace_b5db>())
    }
}

impl allocator_c6eb {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __shared_ptr_emplace_4d27 {
        if __n > allocator_traits_402f::max_size_f9b7(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_67e6(__n, align_of::<__shared_ptr_emplace_4d27>())
    }
}

impl allocator_be62 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __shared_ptr_emplace_8bbb {
        if __n > allocator_traits_6373::max_size_a297(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_4dbf(__n, align_of::<__shared_ptr_emplace_8bbb>())
    }
}

impl allocator_0c7a {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __shared_ptr_emplace_f34a {
        if __n > allocator_traits_bc3b::max_size_d802(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_5100(__n, align_of::<__shared_ptr_emplace_f34a>())
    }
}

impl allocator_4abd {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __shared_ptr_emplace_33cf {
        if __n > allocator_traits_b14a::max_size_c78e(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_dc29(__n, align_of::<__shared_ptr_emplace_33cf>())
    }
}

impl allocator_6aba {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __shared_ptr_emplace_9193 {
        if __n > allocator_traits_31a6::max_size_5416(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_ba4d(__n, align_of::<__shared_ptr_emplace_9193>())
    }
}

impl allocator_046f {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __shared_ptr_emplace_OnceAction_fn_61c0 {
        if __n > allocator_traits_4989::max_size_a199(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_144e(__n, align_of::<__shared_ptr_emplace_OnceAction_fn_61c0>())
    }
}

impl allocator_6132 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __shared_ptr_emplace_OnceAction_fn_3e31 {
        if __n > allocator_traits_1673::max_size_5895(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_0eb3(__n, align_of::<__shared_ptr_emplace_OnceAction_fn_3e31>())
    }
}

impl allocator_eeef {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __shared_ptr_emplace_OnceAction_fn_6654 {
        if __n > allocator_traits_5387::max_size_28c5(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_6a23(__n, align_of::<__shared_ptr_emplace_OnceAction_fn_6654>())
    }
}

impl allocator_1ae5 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __shared_ptr_emplace_OnceAction_fn_e0c9 {
        if __n > allocator_traits_b4df::max_size_5f44(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_c42d(__n, align_of::<__shared_ptr_emplace_OnceAction_fn_e0c9>())
    }
}

impl allocator_7986 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __shared_ptr_emplace_88de {
        if __n > allocator_traits_6824::max_size_59bb(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_9761(__n, align_of::<__shared_ptr_emplace_88de>())
    }
}

impl allocator_641b {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __shared_ptr_emplace_OnceAction_fn_1cdc {
        if __n > allocator_traits_92be::max_size_b4d1(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_d7e3(__n, align_of::<__shared_ptr_emplace_OnceAction_fn_1cdc>())
    }
}

impl allocator_6e22 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __shared_ptr_emplace_OnceAction_fn_c866 {
        if __n > allocator_traits_16b3::max_size_a7a0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_3244(__n, align_of::<__shared_ptr_emplace_OnceAction_fn_c866>())
    }
}

impl allocator_b5bf {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __shared_ptr_emplace_OnceAction_fn_d780 {
        if __n > allocator_traits_5b9b::max_size_2d14(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_25f9(__n, align_of::<__shared_ptr_emplace_OnceAction_fn_d780>())
    }
}

impl allocator_767c {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __shared_ptr_emplace_5a6a {
        if __n > allocator_traits_525b::max_size_856d(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_e276(__n, align_of::<__shared_ptr_emplace_5a6a>())
    }
}

impl allocator_e2ac {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __shared_ptr_emplace_OnceAction_fn_1e17 {
        if __n > allocator_traits_3816::max_size_96e0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_b095(__n, align_of::<__shared_ptr_emplace_OnceAction_fn_1e17>())
    }
}

impl allocator_4c58 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __shared_ptr_emplace_OnceImpl_usize_97bf {
        if __n > allocator_traits_d0fa::max_size_5698(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_4d58(__n, align_of::<__shared_ptr_emplace_OnceImpl_usize_97bf>())
    }
}

impl allocator_3cba {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __shared_ptr_emplace_DeleteNative_c9db {
        if __n > allocator_traits_5f1b::max_size_f699(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_d755(__n, align_of::<__shared_ptr_emplace_DeleteNative_c9db>())
    }
}

impl allocator_fdb8 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __shared_ptr_emplace_e102 {
        if __n > allocator_traits_2bea::max_size_a6a5(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_00fb(__n, align_of::<__shared_ptr_emplace_e102>())
    }
}

impl allocator_5bcc {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __shared_ptr_emplace_MockTaskRunner_f6a6 {
        if __n > allocator_traits_37a4::max_size_21c5(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_e844(__n, align_of::<__shared_ptr_emplace_MockTaskRunner_f6a6>())
    }
}

impl allocator_b431 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __shared_ptr_emplace_DeleteCounter_22f4 {
        if __n > allocator_traits_139a::max_size_8546(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_8b67(__n, align_of::<__shared_ptr_emplace_DeleteCounter_22f4>())
    }
}

impl allocator_45a4 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __shared_ptr_emplace_2e6a {
        if __n > allocator_traits_4f5f::max_size_422c(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_8663(__n, align_of::<__shared_ptr_emplace_2e6a>())
    }
}

impl allocator_b53f {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __shared_ptr_emplace_MockTaskRunner_605d {
        if __n > allocator_traits_c27a::max_size_b6ab(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_cffe(__n, align_of::<__shared_ptr_emplace_MockTaskRunner_605d>())
    }
}

impl allocator_f212 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __shared_ptr_emplace_CompileResolver_b6fb {
        if __n > allocator_traits_1e05::max_size_0501(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_477e(__n, align_of::<__shared_ptr_emplace_CompileResolver_b6fb>())
    }
}

impl allocator_9669 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __shared_ptr_emplace_MockTaskRunner_a44e {
        if __n > allocator_traits_2887::max_size_e257(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_bdec(__n, align_of::<__shared_ptr_emplace_MockTaskRunner_a44e>())
    }
}

impl allocator_f5e3 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __shared_ptr_emplace_MockTaskRunner_68a3 {
        if __n > allocator_traits_4cf6::max_size_9706(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_b000(__n, align_of::<__shared_ptr_emplace_MockTaskRunner_68a3>())
    }
}

impl allocator_1844 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __shared_ptr_emplace_TestResolver_86cc {
        if __n > allocator_traits_3aa8::max_size_8b93(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_aa46(__n, align_of::<__shared_ptr_emplace_TestResolver_86cc>())
    }
}

impl allocator_2191 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __shared_ptr_emplace_TestResolver_e693 {
        if __n > allocator_traits_4c40::max_size_44fb(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_25dd(__n, align_of::<__shared_ptr_emplace_TestResolver_e693>())
    }
}

impl allocator_c329 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __shared_ptr_emplace_EmptyResolver_1b3a {
        if __n > allocator_traits_4ef9::max_size_f5cf(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_a999(__n, align_of::<__shared_ptr_emplace_EmptyResolver_1b3a>())
    }
}

impl allocator_8335 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __shared_ptr_emplace_MetricsRecorder_be78 {
        if __n > allocator_traits_9393::max_size_0175(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_84f5(__n, align_of::<__shared_ptr_emplace_MetricsRecorder_be78>())
    }
}

impl allocator_6712 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __shared_ptr_emplace_TestResolver_8383 {
        if __n > allocator_traits_c2ce::max_size_3081(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_b82c(__n, align_of::<__shared_ptr_emplace_TestResolver_8383>())
    }
}

impl allocator_7a9c {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __tree_node_e37d {
        if __n > allocator_traits_2c66::max_size_8c13(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_f1fb(__n, align_of::<__tree_node_e37d>())
    }
}

impl allocator_154b {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __tree_node_2327 {
        if __n > allocator_traits_d9f6::max_size_8969(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_bb6a(__n, align_of::<__tree_node_2327>())
    }
}

impl allocator_0d14 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __tree_node_const_NotAssignable_ptr_void_ptr {
        if __n > allocator_traits_1ab6::max_size_3852(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_793f(__n, align_of::<__tree_node_const_NotAssignable_ptr_void_ptr>())
    }
}

impl allocator_1c61 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __tree_node_BasePage_ptr_void_ptr {
        if __n > allocator_traits_4f89::max_size_38dc(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_6f79(__n, align_of::<__tree_node_BasePage_ptr_void_ptr>())
    }
}

impl allocator___tree_node_f64_void_ptr {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __tree_node_f64_void_ptr {
        if __n > allocator_traits_b033::max_size_3d3b(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate___tree_node_f64_void_ptr(__n, align_of::<__tree_node_f64_void_ptr>())
    }
}

impl allocator___tree_node_f32_void_ptr {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __tree_node_f32_void_ptr {
        if __n > allocator_traits_087d::max_size_9b8f(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate___tree_node_f32_void_ptr(__n, align_of::<__tree_node_f32_void_ptr>())
    }
}

impl allocator___tree_node_i64_void_ptr {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __tree_node_i64_void_ptr {
        if __n > allocator_traits_4237::max_size_4057(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate___tree_node_i64_void_ptr(__n, align_of::<__tree_node_i64_void_ptr>())
    }
}

impl allocator___tree_node_isize_void_ptr {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __tree_node_isize_void_ptr {
        if __n > allocator_traits_21a6::max_size_d35b(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate___tree_node_isize_void_ptr(__n, align_of::<__tree_node_isize_void_ptr>())
    }
}

impl allocator___tree_node_RuneRange_void_ptr {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __tree_node_RuneRange_void_ptr {
        if __n > allocator_traits_72bf::max_size_8058(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate___tree_node_RuneRange_void_ptr(__n, align_of::<__tree_node_RuneRange_void_ptr>())
    }
}

impl allocator___tree_node_i16_void_ptr {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __tree_node_i16_void_ptr {
        if __n > allocator_traits_60d7::max_size_ac48(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate___tree_node_i16_void_ptr(__n, align_of::<__tree_node_i16_void_ptr>())
    }
}

impl allocator___tree_node_i8_void_ptr {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __tree_node_i8_void_ptr {
        if __n > allocator_traits_e333::max_size_0db3(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate___tree_node_i8_void_ptr(__n, align_of::<__tree_node_i8_void_ptr>())
    }
}

impl allocator_d23a {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __tree_node___value_type_i32_string_void_ptr {
        if __n > allocator_traits_a763::max_size_2b53(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_69ba(__n, align_of::<__tree_node___value_type_i32_string_void_ptr>())
    }
}

impl allocator_e7c9 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __tree_node_d46e {
        if __n > allocator_traits_3ac8::max_size_ac07(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_3310(__n, align_of::<__tree_node_d46e>())
    }
}

impl allocator_8295 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __tree_node_24d6 {
        if __n > allocator_traits_289a::max_size_fa14(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_2296(__n, align_of::<__tree_node_24d6>())
    }
}

impl allocator_c204 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __tree_node_caf4 {
        if __n > allocator_traits_7139::max_size_438e(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_401e(__n, align_of::<__tree_node_caf4>())
    }
}

impl allocator_0e9e {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __tree_node_54d3 {
        if __n > allocator_traits_1842::max_size_db30(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_ea78(__n, align_of::<__tree_node_54d3>())
    }
}

impl allocator_856a {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __tree_node_40e4 {
        if __n > allocator_traits_5ee9::max_size_0dce(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_74e0(__n, align_of::<__tree_node_40e4>())
    }
}

impl allocator_c820 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __tree_node_f348 {
        if __n > allocator_traits_d581::max_size_9fac(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_15ea(__n, align_of::<__tree_node_f348>())
    }
}

impl allocator_176d {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __tree_node_e372 {
        if __n > allocator_traits_9089::max_size_7362(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_4d96(__n, align_of::<__tree_node_e372>())
    }
}

impl allocator_3e41 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __tree_node_7ddf {
        if __n > allocator_traits_382c::max_size_1eeb(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_9c3f(__n, align_of::<__tree_node_7ddf>())
    }
}

impl allocator_5891 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __tree_node_8d84 {
        if __n > allocator_traits_9a8d::max_size_01bd(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_598c(__n, align_of::<__tree_node_8d84>())
    }
}

impl allocator_f882 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __tree_node_977d {
        if __n > allocator_traits_3b62::max_size_0355(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_e775(__n, align_of::<__tree_node_977d>())
    }
}

impl allocator_4e6e {
    #[inline]
    pub unsafe fn __Cr_allocate_usize_e6781(this: *mut Self, __n: usize) -> *mut __tree_node_c7d7 {
        if __n > allocator_traits_04c6::max_size_87a8(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_7381(__n, align_of::<__tree_node_c7d7>())
    }
}

impl allocator_36cd {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __tree_node_ce73 {
        if __n > allocator_traits_20f0::max_size_8a8d(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_0ca2(__n, align_of::<__tree_node_ce73>())
    }
}

impl allocator_8435 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __tree_node___value_type_usize_bool_void_ptr {
        if __n > allocator_traits_7925::max_size_5835(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_d8e2(__n, align_of::<__tree_node___value_type_usize_bool_void_ptr>())
    }
}

impl allocator_94d0 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __tree_node_1750 {
        if __n > allocator_traits_55f2::max_size_6307(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_35e8(__n, align_of::<__tree_node_1750>())
    }
}

impl allocator_88eb {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __tree_node_b088 {
        if __n > allocator_traits_9b20::max_size_25eb(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_762e(__n, align_of::<__tree_node_b088>())
    }
}

impl allocator_2c6d {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __tree_node_dc66 {
        if __n > allocator_traits_2ebf::max_size_34e2(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_d580(__n, align_of::<__tree_node_dc66>())
    }
}

impl allocator_ef4a {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __tree_node_1bd3 {
        if __n > allocator_traits_43be::max_size_4773(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_5331(__n, align_of::<__tree_node_1bd3>())
    }
}

impl allocator_87bb {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __tree_node_0594 {
        if __n > allocator_traits_1b3c::max_size_b49a(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_f4ec(__n, align_of::<__tree_node_0594>())
    }
}

impl allocator_6e99 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __tree_node_5996 {
        if __n > allocator_traits_f050::max_size_1df2(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_f5ca(__n, align_of::<__tree_node_5996>())
    }
}

impl allocator_910e {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __tree_node_4573 {
        if __n > allocator_traits_69af::max_size_657d(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_77f4(__n, align_of::<__tree_node_4573>())
    }
}

impl allocator_0e19 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __tree_node___value_type_Key_Key_void_ptr {
        if __n > allocator_traits_4776::max_size_8ac1(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_86d8(__n, align_of::<__tree_node___value_type_Key_Key_void_ptr>())
    }
}

impl allocator_e324 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __tree_node_3c58 {
        if __n > allocator_traits_e4ce::max_size_0826(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_33f1(__n, align_of::<__tree_node_3c58>())
    }
}

impl allocator___tree_node_u8_void_ptr {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __tree_node_u8_void_ptr {
        if __n > allocator_traits_2da6::max_size_e5db(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate___tree_node_u8_void_ptr(__n, align_of::<__tree_node_u8_void_ptr>())
    }
}

impl allocator___tree_node_u64_void_ptr {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __tree_node_u64_void_ptr {
        if __n > allocator_traits_41ab::max_size_f892(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate___tree_node_u64_void_ptr(__n, align_of::<__tree_node_u64_void_ptr>())
    }
}

impl allocator___tree_node_u16_void_ptr {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __tree_node_u16_void_ptr {
        if __n > allocator_traits_87e7::max_size_bfa5(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate___tree_node_u16_void_ptr(__n, align_of::<__tree_node_u16_void_ptr>())
    }
}

impl allocator_b59d {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __tree_node_NormalPage_ptr_void_ptr {
        if __n > allocator_traits_f046::max_size_59f5(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_bebd(__n, align_of::<__tree_node_NormalPage_ptr_void_ptr>())
    }
}

impl allocator_b7cd {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __tree_node_PositionTableEntry_void_ptr {
        if __n > allocator_traits_0a22::max_size_2d3c(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_794d(__n, align_of::<__tree_node_PositionTableEntry_void_ptr>())
    }
}

impl allocator___tree_node_Tagged_Smi_void_ptr {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __tree_node_Tagged_Smi_void_ptr {
        if __n > allocator_traits_4bd9::max_size_0cdd(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate___tree_node_Tagged_Smi_void_ptr(__n, align_of::<__tree_node_Tagged_Smi_void_ptr>())
    }
}

impl allocator_570f {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __tree_node_InstructionOperand_void_ptr {
        if __n > allocator_traits_25f8::max_size_aad2(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_9ea2(__n, align_of::<__tree_node_InstructionOperand_void_ptr>())
    }
}

impl allocator___tree_node_OpIndex_void_ptr {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __tree_node_OpIndex_void_ptr {
        if __n > allocator_traits_d12e::max_size_45e3(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate___tree_node_OpIndex_void_ptr(__n, align_of::<__tree_node_OpIndex_void_ptr>())
    }
}

impl allocator___tree_node_Node_ptr_void_ptr {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __tree_node_Node_ptr_void_ptr {
        if __n > allocator_traits_dd06::max_size_d23f(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate___tree_node_Node_ptr_void_ptr(__n, align_of::<__tree_node_Node_ptr_void_ptr>())
    }
}

impl allocator_array_f64_8 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut array_f64_8 {
        if __n > allocator_traits_allocator_array_f64_8::max_size_allocator_array_f64_8_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_array_f64_8(__n, align_of::<array_f64_8>())
    }
}

impl allocator_array_f32_16 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut array_f32_16 {
        if __n > allocator_traits_allocator_array_f32_16::max_size_allocator_array_f32_16_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_array_f32_16(__n, align_of::<array_f32_16>())
    }
}

impl allocator_array_f32_8 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut array_f32_8 {
        if __n > allocator_traits_allocator_array_f32_8::max_size_allocator_array_f32_8_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_array_f32_8(__n, align_of::<array_f32_8>())
    }
}

impl allocator_array_i32_4 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut array_i32_4 {
        if __n > allocator_traits_allocator_array_i32_4::max_size_allocator_array_i32_4_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_array_i32_4(__n, align_of::<array_i32_4>())
    }
}

impl allocator_array_i16_16 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut array_i16_16 {
        if __n > allocator_traits_allocator_array_i16_16::max_size_allocator_array_i16_16_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_array_i16_16(__n, align_of::<array_i16_16>())
    }
}

impl allocator_array_i8_32 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut array_i8_32 {
        if __n > allocator_traits_allocator_array_i8_32::max_size_allocator_array_i8_32_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_array_i8_32(__n, align_of::<array_i8_32>())
    }
}

impl allocator_array_u8_16 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut array_u8_16 {
        if __n > allocator_traits_allocator_array_u8_16::max_size_allocator_array_u8_16_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_array_u8_16(__n, align_of::<array_u8_16>())
    }
}

impl allocator_array_u8_32 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut array_u8_32 {
        if __n > allocator_traits_allocator_array_u8_32::max_size_allocator_array_u8_32_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_array_u8_32(__n, align_of::<array_u8_32>())
    }
}

impl allocator_array_usize_12 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut array_usize_12 {
        if __n > allocator_traits_allocator_array_usize_12::max_size_allocator_array_usize_12_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_array_usize_12(__n, align_of::<array_usize_12>())
    }
}

impl allocator_array_usize_4 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut array_usize_4 {
        if __n > allocator_traits_allocator_array_usize_4::max_size_allocator_array_usize_4_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_array_usize_4(__n, align_of::<array_usize_4>())
    }
}

impl allocator_array_usize_8 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut array_usize_8 {
        if __n > allocator_traits_allocator_array_usize_8::max_size_allocator_array_usize_8_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_array_usize_8(__n, align_of::<array_usize_8>())
    }
}

impl allocator_array_u16_16 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut array_u16_16 {
        if __n > allocator_traits_allocator_array_u16_16::max_size_allocator_array_u16_16_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_array_u16_16(__n, align_of::<array_u16_16>())
    }
}

impl allocator_list_CopyableAny {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut list_CopyableAny {
        if __n > allocator_traits_allocator_list_CopyableAny::max_size_allocator_list_CopyableAny_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_list_CopyableAny(__n, align_of::<list_CopyableAny>())
    }
}

impl allocator_list_ElementOfImplCorpusType {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut list_ElementOfImplCorpusType {
        if __n > allocator_traits_ae3e::max_size_66dc(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_list_ElementOfImplCorpusType(__n, align_of::<list_ElementOfImplCorpusType>())
    }
}

impl allocator_list_i32 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut list_i32 {
        if __n > allocator_traits_allocator_list_i32::max_size_allocator_list_i32_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_list_i32(__n, align_of::<list_i32>())
    }
}

impl allocator_list_tuple_i8 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut list_tuple_i8 {
        if __n > allocator_traits_allocator_list_tuple_i8::max_size_allocator_list_tuple_i8_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_list_tuple_i8(__n, align_of::<list_tuple_i8>())
    }
}

impl allocator_5308 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut list_db77 {
        if __n > allocator_traits_03e2::max_size_09a3(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_e378(__n, align_of::<list_db77>())
    }
}

impl allocator_8761 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut list_tuple_ElementOfImplCorpusType_u8 {
        if __n > allocator_traits_8be0::max_size_5461(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_6291(__n, align_of::<list_tuple_ElementOfImplCorpusType_u8>())
    }
}

impl allocator_1143 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut list_6dd3 {
        if __n > allocator_traits_f6d8::max_size_74e4(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_2aea(__n, align_of::<list_6dd3>())
    }
}

impl allocator_list_tuple_string_CopyableAny {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut list_tuple_string_CopyableAny {
        if __n > allocator_traits_f3f2::max_size_1a2c(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_list_tuple_string_CopyableAny(__n, align_of::<list_tuple_string_CopyableAny>())
    }
}

impl allocator_a590 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut list_ff33 {
        if __n > allocator_traits_6c13::max_size_f7ce(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_0b62(__n, align_of::<list_ff33>())
    }
}

impl allocator_cf61 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut list_98dd {
        if __n > allocator_traits_6738::max_size_9fbe(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_c083(__n, align_of::<list_98dd>())
    }
}

impl allocator_8216 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut list_c7b7 {
        if __n > allocator_traits_d844::max_size_caf2(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_090b(__n, align_of::<list_c7b7>())
    }
}

impl allocator_eac5 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut list_c801 {
        if __n > allocator_traits_010a::max_size_8424(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_4658(__n, align_of::<list_c801>())
    }
}

impl allocator_b34d {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut list_tuple_u8_ElementOfImplCorpusType {
        if __n > allocator_traits_093e::max_size_d40d(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_b5e9(__n, align_of::<list_tuple_u8_ElementOfImplCorpusType>())
    }
}

impl allocator_d288 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut list_24c3 {
        if __n > allocator_traits_7a50::max_size_28d4(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_6554(__n, align_of::<list_24c3>())
    }
}

impl allocator_map_i32_i32 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut map_i32_i32 {
        if __n > allocator_traits_allocator_map_i32_i32::max_size_allocator_map_i32_i32_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_map_i32_i32(__n, align_of::<map_i32_i32>())
    }
}

impl allocator_optional_ASTNode {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut optional_ASTNode {
        if __n > allocator_traits_allocator_optional_ASTNode::max_size_allocator_optional_ASTNode_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_optional_ASTNode(__n, align_of::<optional_ASTNode>())
    }
}

impl allocator_optional_i32 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut optional_i32 {
        if __n > allocator_traits_allocator_optional_i32::max_size_allocator_optional_i32_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_optional_i32(__n, align_of::<optional_i32>())
    }
}

impl allocator_pair_const_i8_ptr_const_i8_ptr {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut pair_const_i8_ptr_const_i8_ptr {
        if __n > allocator_traits_3b17::max_size_1e3e(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_pair_const_i8_ptr_const_i8_ptr(__n, align_of::<pair_const_i8_ptr_const_i8_ptr>())
    }
}

impl allocator_pair_const_UseCounterFeature_i32 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut pair_const_UseCounterFeature_i32 {
        if __n > allocator_traits_4953::max_size_90a2(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_pair_const_UseCounterFeature_i32(__n, align_of::<pair_const_UseCounterFeature_i32>())
    }
}

impl allocator_pair_HeapObjectHeader_ptr_bool {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut pair_HeapObjectHeader_ptr_bool {
        if __n > allocator_traits_c72b::max_size_7e8b(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_pair_HeapObjectHeader_ptr_bool(__n, align_of::<pair_HeapObjectHeader_ptr_bool>())
    }
}

impl allocator_pair_f64_usize {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut pair_f64_usize {
        if __n > allocator_traits_allocator_pair_f64_usize::max_size_allocator_pair_f64_usize_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_pair_f64_usize(__n, align_of::<pair_f64_usize>())
    }
}

impl allocator_8197 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut pair_span_const_u8_9d38 {
        if __n > allocator_traits_089f::max_size_8d10(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_ef99(__n, align_of::<pair_span_const_u8_9d38>())
    }
}

impl allocator_pair_string_Regexp_ptr {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut pair_string_Regexp_ptr {
        if __n > allocator_traits_allocator_pair_string_Regexp_ptr::max_size_be2b(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_pair_string_Regexp_ptr(__n, align_of::<pair_string_Regexp_ptr>())
    }
}

impl allocator_pair_string_usize {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut pair_string_usize {
        if __n > allocator_traits_allocator_pair_string_usize::max_size_allocator_pair_string_usize_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_pair_string_usize(__n, align_of::<pair_string_usize>())
    }
}

impl allocator_pair_string_ByteSize {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut pair_string_ByteSize {
        if __n > allocator_traits_allocator_pair_string_ByteSize::max_size_allocator_pair_string_ByteSize_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_pair_string_ByteSize(__n, align_of::<pair_string_ByteSize>())
    }
}

impl allocator_pair_vector_i32_vector_i32 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut pair_vector_i32_vector_i32 {
        if __n > allocator_traits_4dcf::max_size_9b34(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_pair_vector_i32_vector_i32(__n, align_of::<pair_vector_i32_vector_i32>())
    }
}

impl allocator_faa9 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut pair_3bd7 {
        if __n > allocator_traits_8c8a::max_size_4ab6(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_01fa(__n, align_of::<pair_3bd7>())
    }
}

impl allocator_pair_u32_string {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut pair_u32_string {
        if __n > allocator_traits_allocator_pair_u32_string::max_size_allocator_pair_u32_string_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_pair_u32_string(__n, align_of::<pair_u32_string>())
    }
}

impl allocator_pair_usize_i32 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut pair_usize_i32 {
        if __n > allocator_traits_allocator_pair_usize_i32::max_size_allocator_pair_usize_i32_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_pair_usize_i32(__n, align_of::<pair_usize_i32>())
    }
}

impl allocator_0420 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut pair_LocationOperand_LocationOperand {
        if __n > allocator_traits_a888::max_size_9e99(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_01cd(__n, align_of::<pair_LocationOperand_LocationOperand>())
    }
}

impl allocator_pair_fn_const_void_ptr {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut pair_fn_const_void_ptr {
        if __n > allocator_traits_allocator_pair_fn_const_void_ptr::max_size_ce44(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_pair_fn_const_void_ptr(__n, align_of::<pair_fn_const_void_ptr>())
    }
}

impl allocator_shared_ptr_ExpectationBase {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut shared_ptr_ExpectationBase {
        if __n > allocator_traits_d4f3::max_size_d419(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_shared_ptr_ExpectationBase(__n, align_of::<shared_ptr_ExpectationBase>())
    }
}

impl __Cr_allocator_shared_ptr_TestInfo_8ccd6 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __Cr_shared_ptr_TestInfo_32115 {
        if __n
            > __Cr_allocator_traits_allocator_shared_ptr_TestInfo_df4c4::max_size_allocator_shared_ptr_TestInfo_0(*this)
        {
            __throw_bad_array_new_length();
        }
        __Cr___libcpp_allocate_shared_ptr_TestInfo___element_count_usize_35_7ff1f(
            __n,
            align_of::<__Cr_shared_ptr_TestInfo_32115>(),
        )
    }
}

impl __Cr_allocator_shared_ptr_TestInfo_e90b8 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __Cr_shared_ptr_TestInfo_48e9b {
        if __n
            > __Cr_allocator_traits_allocator_shared_ptr_TestInfo_ca19d::max_size_allocator_shared_ptr_TestInfo_0(*this)
        {
            __throw_bad_array_new_length();
        }
        __Cr___libcpp_allocate_shared_ptr_TestInfo___element_count_usize_35_0f0c4(
            __n,
            align_of::<__Cr_shared_ptr_TestInfo_48e9b>(),
        )
    }
}

impl __Cr_allocator_shared_ptr_TestInfo_3478e {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __Cr_shared_ptr_TestInfo_a4087 {
        if __n
            > __Cr_allocator_traits_allocator_shared_ptr_TestInfo_c95c2::max_size_allocator_shared_ptr_TestInfo_0(*this)
        {
            __throw_bad_array_new_length();
        }
        __Cr___libcpp_allocate_shared_ptr_TestInfo___element_count_usize_35_5548a(
            __n,
            align_of::<__Cr_shared_ptr_TestInfo_a4087>(),
        )
    }
}

impl __Cr_allocator_shared_ptr_TestInfo_4d600 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __Cr_shared_ptr_TestInfo_ace03 {
        if __n
            > __Cr_allocator_traits_allocator_shared_ptr_TestInfo_a1cd0::max_size_allocator_shared_ptr_TestInfo_0(*this)
        {
            __throw_bad_array_new_length();
        }
        __Cr___libcpp_allocate_shared_ptr_TestInfo___element_count_usize_35_ce7b4(
            __n,
            align_of::<__Cr_shared_ptr_TestInfo_ace03>(),
        )
    }
}

impl __Cr_allocator_shared_ptr_TestInfo_1705b {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __Cr_shared_ptr_TestInfo_e1c50 {
        if __n
            > __Cr_allocator_traits_allocator_shared_ptr_TestInfo_06e94::max_size_allocator_shared_ptr_TestInfo_0(*this)
        {
            __throw_bad_array_new_length();
        }
        __Cr___libcpp_allocate_shared_ptr_TestInfo___element_count_usize_35_8477f(
            __n,
            align_of::<__Cr_shared_ptr_TestInfo_e1c50>(),
        )
    }
}

impl __Cr_allocator_shared_ptr_TestInfo_1f10d {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __Cr_shared_ptr_TestInfo_e090a {
        if __n
            > __Cr_allocator_traits_allocator_shared_ptr_TestInfo_0e7fa::max_size_allocator_shared_ptr_TestInfo_0(*this)
        {
            __throw_bad_array_new_length();
        }
        __Cr___libcpp_allocate_shared_ptr_TestInfo___element_count_usize_35_08cbe(
            __n,
            align_of::<__Cr_shared_ptr_TestInfo_e090a>(),
        )
    }
}

impl __Cr_allocator_shared_ptr_TestInfo_41b81 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __Cr_shared_ptr_TestInfo_70141 {
        if __n
            > __Cr_allocator_traits_allocator_shared_ptr_TestInfo_a4f6b::max_size_allocator_shared_ptr_TestInfo_0(*this)
        {
            __throw_bad_array_new_length();
        }
        __Cr___libcpp_allocate_shared_ptr_TestInfo___element_count_usize_35_08e84(
            __n,
            align_of::<__Cr_shared_ptr_TestInfo_70141>(),
        )
    }
}

impl __Cr_allocator_shared_ptr_TestInfo_a593d {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __Cr_shared_ptr_TestInfo_d1edd {
        if __n
            > __Cr_allocator_traits_allocator_shared_ptr_TestInfo_163db::max_size_allocator_shared_ptr_TestInfo_0(*this)
        {
            __throw_bad_array_new_length();
        }
        __Cr___libcpp_allocate_shared_ptr_TestInfo___element_count_usize_35_bc5b3(
            __n,
            align_of::<__Cr_shared_ptr_TestInfo_d1edd>(),
        )
    }
}

impl __Cr_allocator_shared_ptr_TestInfo_584f1 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __Cr_shared_ptr_TestInfo_dd7a5 {
        if __n
            > __Cr_allocator_traits_allocator_shared_ptr_TestInfo_b0684::max_size_allocator_shared_ptr_TestInfo_0(*this)
        {
            __throw_bad_array_new_length();
        }
        __Cr___libcpp_allocate_shared_ptr_TestInfo___element_count_usize_35_a3648(
            __n,
            align_of::<__Cr_shared_ptr_TestInfo_dd7a5>(),
        )
    }
}

impl __Cr_allocator_shared_ptr_TestInfo_6a51f {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __Cr_shared_ptr_TestInfo_292c7 {
        if __n
            > __Cr_allocator_traits_allocator_shared_ptr_TestInfo_e335e::max_size_allocator_shared_ptr_TestInfo_0(*this)
        {
            __throw_bad_array_new_length();
        }
        __Cr___libcpp_allocate_shared_ptr_TestInfo___element_count_usize_35_dcf6b(
            __n,
            align_of::<__Cr_shared_ptr_TestInfo_292c7>(),
        )
    }
}

impl __Cr_allocator_shared_ptr_TestInfo_cb8e5 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __Cr_shared_ptr_TestInfo_b1149 {
        if __n
            > __Cr_allocator_traits_allocator_shared_ptr_TestInfo_d34c0::max_size_allocator_shared_ptr_TestInfo_0(*this)
        {
            __throw_bad_array_new_length();
        }
        __Cr___libcpp_allocate_shared_ptr_TestInfo___element_count_usize_35_a0406(
            __n,
            align_of::<__Cr_shared_ptr_TestInfo_b1149>(),
        )
    }
}

impl __Cr_allocator_shared_ptr_TestInfo_57e34 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __Cr_shared_ptr_TestInfo_58c94 {
        if __n
            > __Cr_allocator_traits_allocator_shared_ptr_TestInfo_b4396::max_size_allocator_shared_ptr_TestInfo_0(*this)
        {
            __throw_bad_array_new_length();
        }
        __Cr___libcpp_allocate_shared_ptr_TestInfo___element_count_usize_35_eefba(
            __n,
            align_of::<__Cr_shared_ptr_TestInfo_58c94>(),
        )
    }
}

impl __Cr_allocator_shared_ptr_TestInfo_2511b {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __Cr_shared_ptr_TestInfo_47978 {
        if __n
            > __Cr_allocator_traits_allocator_shared_ptr_TestInfo_d734c::max_size_allocator_shared_ptr_TestInfo_0(*this)
        {
            __throw_bad_array_new_length();
        }
        __Cr___libcpp_allocate_shared_ptr_TestInfo___element_count_usize_35_a7082(
            __n,
            align_of::<__Cr_shared_ptr_TestInfo_47978>(),
        )
    }
}

impl __Cr_allocator_shared_ptr_TestInfo_9aaa4 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __Cr_shared_ptr_TestInfo_a4fb9 {
        if __n
            > __Cr_allocator_traits_allocator_shared_ptr_TestInfo_9318e::max_size_allocator_shared_ptr_TestInfo_0(*this)
        {
            __throw_bad_array_new_length();
        }
        __Cr___libcpp_allocate_shared_ptr_TestInfo___element_count_usize_35_9c017(
            __n,
            align_of::<__Cr_shared_ptr_TestInfo_a4fb9>(),
        )
    }
}

impl __Cr_allocator_shared_ptr_TestInfo_094b5 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __Cr_shared_ptr_TestInfo_8fbc1 {
        if __n
            > __Cr_allocator_traits_allocator_shared_ptr_TestInfo_48d21::max_size_allocator_shared_ptr_TestInfo_0(*this)
        {
            __throw_bad_array_new_length();
        }
        __Cr___libcpp_allocate_shared_ptr_TestInfo___element_count_usize_35_892a3(
            __n,
            align_of::<__Cr_shared_ptr_TestInfo_8fbc1>(),
        )
    }
}

impl __Cr_allocator_shared_ptr_TestInfo_6ce2e {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __Cr_shared_ptr_TestInfo_acf37 {
        if __n
            > __Cr_allocator_traits_allocator_shared_ptr_TestInfo_dc52b::max_size_allocator_shared_ptr_TestInfo_0(*this)
        {
            __throw_bad_array_new_length();
        }
        __Cr___libcpp_allocate_shared_ptr_TestInfo___element_count_usize_35_c0c69(
            __n,
            align_of::<__Cr_shared_ptr_TestInfo_acf37>(),
        )
    }
}

impl __Cr_allocator_shared_ptr_TestInfo_14141 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __Cr_shared_ptr_TestInfo_e733f {
        if __n
            > __Cr_allocator_traits_allocator_shared_ptr_TestInfo_69b51::max_size_allocator_shared_ptr_TestInfo_0(*this)
        {
            __throw_bad_array_new_length();
        }
        __Cr___libcpp_allocate_shared_ptr_TestInfo___element_count_usize_35_cfedd(
            __n,
            align_of::<__Cr_shared_ptr_TestInfo_e733f>(),
        )
    }
}

impl __Cr_allocator_shared_ptr_TestInfo_1d3bc {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __Cr_shared_ptr_TestInfo_906d9 {
        if __n
            > __Cr_allocator_traits_allocator_shared_ptr_TestInfo_f0bc5::max_size_allocator_shared_ptr_TestInfo_0(*this)
        {
            __throw_bad_array_new_length();
        }
        __Cr___libcpp_allocate_shared_ptr_TestInfo___element_count_usize_35_ecafa(
            __n,
            align_of::<__Cr_shared_ptr_TestInfo_906d9>(),
        )
    }
}

impl __Cr_allocator_shared_ptr_TestInfo_69515 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __Cr_shared_ptr_TestInfo_36875 {
        if __n
            > __Cr_allocator_traits_allocator_shared_ptr_TestInfo_75542::max_size_allocator_shared_ptr_TestInfo_0(*this)
        {
            __throw_bad_array_new_length();
        }
        __Cr___libcpp_allocate_shared_ptr_TestInfo___element_count_usize_35_a4925(
            __n,
            align_of::<__Cr_shared_ptr_TestInfo_36875>(),
        )
    }
}

impl __Cr_allocator_shared_ptr_TestInfo_77cfb {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __Cr_shared_ptr_TestInfo_ac99e {
        if __n
            > __Cr_allocator_traits_allocator_shared_ptr_TestInfo_b0621::max_size_allocator_shared_ptr_TestInfo_0(*this)
        {
            __throw_bad_array_new_length();
        }
        __Cr___libcpp_allocate_shared_ptr_TestInfo___element_count_usize_35_32d80(
            __n,
            align_of::<__Cr_shared_ptr_TestInfo_ac99e>(),
        )
    }
}

impl __Cr_allocator_shared_ptr_TestInfo_ded6c {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __Cr_shared_ptr_TestInfo_d00de {
        if __n
            > __Cr_allocator_traits_allocator_shared_ptr_TestInfo_80236::max_size_allocator_shared_ptr_TestInfo_0(*this)
        {
            __throw_bad_array_new_length();
        }
        __Cr___libcpp_allocate_shared_ptr_TestInfo___element_count_usize_35_30ce4(
            __n,
            align_of::<__Cr_shared_ptr_TestInfo_d00de>(),
        )
    }
}

impl __Cr_allocator_shared_ptr_TestInfo_f08de {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __Cr_shared_ptr_TestInfo_03b8b {
        if __n
            > __Cr_allocator_traits_allocator_shared_ptr_TestInfo_85421::max_size_allocator_shared_ptr_TestInfo_0(*this)
        {
            __throw_bad_array_new_length();
        }
        __Cr___libcpp_allocate_shared_ptr_TestInfo___element_count_usize_35_bf9fe(
            __n,
            align_of::<__Cr_shared_ptr_TestInfo_03b8b>(),
        )
    }
}

impl __Cr_allocator_shared_ptr_TestInfo_03c28 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __Cr_shared_ptr_TestInfo_f29e3 {
        if __n
            > __Cr_allocator_traits_allocator_shared_ptr_TestInfo_8ef71::max_size_allocator_shared_ptr_TestInfo_0(*this)
        {
            __throw_bad_array_new_length();
        }
        __Cr___libcpp_allocate_shared_ptr_TestInfo___element_count_usize_35_5b80f(
            __n,
            align_of::<__Cr_shared_ptr_TestInfo_f29e3>(),
        )
    }
}

impl __Cr_allocator_shared_ptr_TestInfo_626b4 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __Cr_shared_ptr_TestInfo_01db1 {
        if __n
            > __Cr_allocator_traits_allocator_shared_ptr_TestInfo_1eb79::max_size_allocator_shared_ptr_TestInfo_0(*this)
        {
            __throw_bad_array_new_length();
        }
        __Cr___libcpp_allocate_shared_ptr_TestInfo___element_count_usize_35_e919d(
            __n,
            align_of::<__Cr_shared_ptr_TestInfo_01db1>(),
        )
    }
}

impl __Cr_allocator_shared_ptr_TestInfo_dd6b8 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __Cr_shared_ptr_TestInfo_26190 {
        if __n
            > __Cr_allocator_traits_allocator_shared_ptr_TestInfo_b7811::max_size_allocator_shared_ptr_TestInfo_0(*this)
        {
            __throw_bad_array_new_length();
        }
        __Cr___libcpp_allocate_shared_ptr_TestInfo___element_count_usize_35_892fd(
            __n,
            align_of::<__Cr_shared_ptr_TestInfo_26190>(),
        )
    }
}

impl __Cr_allocator_shared_ptr_TestInfo_c9bd9 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __Cr_shared_ptr_TestInfo_99cfa {
        if __n
            > __Cr_allocator_traits_allocator_shared_ptr_TestInfo_65686::max_size_allocator_shared_ptr_TestInfo_0(*this)
        {
            __throw_bad_array_new_length();
        }
        __Cr___libcpp_allocate_shared_ptr_TestInfo___element_count_usize_35_b0ac6(
            __n,
            align_of::<__Cr_shared_ptr_TestInfo_99cfa>(),
        )
    }
}

impl __Cr_allocator_shared_ptr_TestInfo_01699 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __Cr_shared_ptr_TestInfo_9a36f {
        if __n
            > __Cr_allocator_traits_allocator_shared_ptr_TestInfo_a204e::max_size_allocator_shared_ptr_TestInfo_0(*this)
        {
            __throw_bad_array_new_length();
        }
        __Cr___libcpp_allocate_shared_ptr_TestInfo___element_count_usize_35_95f66(
            __n,
            align_of::<__Cr_shared_ptr_TestInfo_9a36f>(),
        )
    }
}

impl __Cr_allocator_shared_ptr_TestInfo_d9503 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __Cr_shared_ptr_TestInfo_89a4d {
        if __n
            > __Cr_allocator_traits_allocator_shared_ptr_TestInfo_f6eed::max_size_allocator_shared_ptr_TestInfo_0(*this)
        {
            __throw_bad_array_new_length();
        }
        __Cr___libcpp_allocate_shared_ptr_TestInfo___element_count_usize_35_b5257(
            __n,
            align_of::<__Cr_shared_ptr_TestInfo_89a4d>(),
        )
    }
}

impl __Cr_allocator_shared_ptr_TestInfo_e0e62 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __Cr_shared_ptr_TestInfo_22a01 {
        if __n
            > __Cr_allocator_traits_allocator_shared_ptr_TestInfo_1651e::max_size_allocator_shared_ptr_TestInfo_0(*this)
        {
            __throw_bad_array_new_length();
        }
        __Cr___libcpp_allocate_shared_ptr_TestInfo___element_count_usize_35_f3a3f(
            __n,
            align_of::<__Cr_shared_ptr_TestInfo_22a01>(),
        )
    }
}

impl __Cr_allocator_shared_ptr_TestInfo_fb6b8 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __Cr_shared_ptr_TestInfo_b693c {
        if __n
            > __Cr_allocator_traits_allocator_shared_ptr_TestInfo_28769::max_size_allocator_shared_ptr_TestInfo_0(*this)
        {
            __throw_bad_array_new_length();
        }
        __Cr___libcpp_allocate_shared_ptr_TestInfo___element_count_usize_35_ad9c4(
            __n,
            align_of::<__Cr_shared_ptr_TestInfo_b693c>(),
        )
    }
}

impl __Cr_allocator_shared_ptr_TestInfo_5f218 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __Cr_shared_ptr_TestInfo_42626 {
        if __n
            > __Cr_allocator_traits_allocator_shared_ptr_TestInfo_1692c::max_size_allocator_shared_ptr_TestInfo_0(*this)
        {
            __throw_bad_array_new_length();
        }
        __Cr___libcpp_allocate_shared_ptr_TestInfo___element_count_usize_35_ed9a7(
            __n,
            align_of::<__Cr_shared_ptr_TestInfo_42626>(),
        )
    }
}

impl __Cr_allocator_shared_ptr_TestInfo_0f17a {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __Cr_shared_ptr_TestInfo_4a05c {
        if __n
            > __Cr_allocator_traits_allocator_shared_ptr_TestInfo_f9f2b::max_size_allocator_shared_ptr_TestInfo_0(*this)
        {
            __throw_bad_array_new_length();
        }
        __Cr___libcpp_allocate_shared_ptr_TestInfo___element_count_usize_35_40f23(
            __n,
            align_of::<__Cr_shared_ptr_TestInfo_4a05c>(),
        )
    }
}

impl __Cr_allocator_shared_ptr_TestInfo_37044 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __Cr_shared_ptr_TestInfo_012c5 {
        if __n
            > __Cr_allocator_traits_allocator_shared_ptr_TestInfo_f73ee::max_size_allocator_shared_ptr_TestInfo_0(*this)
        {
            __throw_bad_array_new_length();
        }
        __Cr___libcpp_allocate_shared_ptr_TestInfo___element_count_usize_35_aa998(
            __n,
            align_of::<__Cr_shared_ptr_TestInfo_012c5>(),
        )
    }
}

impl allocator_tuple_bool {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut tuple_bool {
        if __n > allocator_traits_allocator_tuple_bool::max_size_allocator_tuple_bool_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_tuple_bool(__n, align_of::<tuple_bool>())
    }
}

impl allocator_tuple_i8 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut tuple_i8 {
        if __n > allocator_traits_allocator_tuple_i8::max_size_allocator_tuple_i8_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_tuple_i8(__n, align_of::<tuple_i8>())
    }
}

impl allocator_tuple_const_i8_ptr_i32 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut tuple_const_i8_ptr_i32 {
        if __n > allocator_traits_allocator_tuple_const_i8_ptr_i32::max_size_5fd0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_tuple_const_i8_ptr_i32(__n, align_of::<tuple_const_i8_ptr_i32>())
    }
}

impl allocator_tuple_f64 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut tuple_f64 {
        if __n > allocator_traits_allocator_tuple_f64::max_size_allocator_tuple_f64_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_tuple_f64(__n, align_of::<tuple_f64>())
    }
}

impl allocator_df65 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut tuple_CopyableAny_7dda {
        if __n > allocator_traits_f9ec::max_size_7b8f(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_e4fc(__n, align_of::<tuple_CopyableAny_7dda>())
    }
}

impl allocator_0c54 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut tuple_CopyableAny_aefe {
        if __n > allocator_traits_c6ee::max_size_ba05(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_c6a8(__n, align_of::<tuple_CopyableAny_aefe>())
    }
}

impl allocator_tuple_CopyableAny_CopyableAny {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut tuple_CopyableAny_CopyableAny {
        if __n > allocator_traits_c2ef::max_size_c547(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_tuple_CopyableAny_CopyableAny(__n, align_of::<tuple_CopyableAny_CopyableAny>())
    }
}

impl allocator_tuple_CopyableAny {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut tuple_CopyableAny {
        if __n > allocator_traits_allocator_tuple_CopyableAny::max_size_allocator_tuple_CopyableAny_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_tuple_CopyableAny(__n, align_of::<tuple_CopyableAny>())
    }
}

impl allocator_a6e7 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut tuple_b38f {
        if __n > allocator_traits_7765::max_size_e7af(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_9c68(__n, align_of::<tuple_b38f>())
    }
}

impl allocator_cd9a {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut tuple_1705 {
        if __n > allocator_traits_a6b7::max_size_a68b(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_49c3(__n, align_of::<tuple_1705>())
    }
}

impl allocator_d5ef {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut tuple_c20e {
        if __n > allocator_traits_802f::max_size_9559(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_67b1(__n, align_of::<tuple_c20e>())
    }
}

impl allocator_b739 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut tuple_5abf {
        if __n > allocator_traits_4b9e::max_size_3ae4(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_831e(__n, align_of::<tuple_5abf>())
    }
}

impl allocator_7c77 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut tuple_8723 {
        if __n > allocator_traits_c2b1::max_size_9fab(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_76dc(__n, align_of::<tuple_8723>())
    }
}

impl allocator_2225 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut tuple_59c5 {
        if __n > allocator_traits_9f84::max_size_d089(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_822a(__n, align_of::<tuple_59c5>())
    }
}

impl allocator_2503 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut tuple_cefd {
        if __n > allocator_traits_ecd2::max_size_a064(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_6e80(__n, align_of::<tuple_cefd>())
    }
}

impl allocator_36b4 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut tuple_225c {
        if __n > allocator_traits_f7e8::max_size_eeec(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_11fc(__n, align_of::<tuple_225c>())
    }
}

impl allocator_7137 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut tuple_292b {
        if __n > allocator_traits_356e::max_size_71de(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_bbd0(__n, align_of::<tuple_292b>())
    }
}

impl allocator_tuple_ElementOfImplCorpusType_u8 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut tuple_ElementOfImplCorpusType_u8 {
        if __n > allocator_traits_24e9::max_size_1867(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_tuple_ElementOfImplCorpusType_u8(__n, align_of::<tuple_ElementOfImplCorpusType_u8>())
    }
}

impl allocator_tuple_ElementOfImplCorpusType {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut tuple_ElementOfImplCorpusType {
        if __n > allocator_traits_c93b::max_size_bdd5(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_tuple_ElementOfImplCorpusType(__n, align_of::<tuple_ElementOfImplCorpusType>())
    }
}

impl allocator_dc00 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut tuple_ASTNode_CopyableAny_CopyableAny {
        if __n > allocator_traits_1aef::max_size_9011(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_88ba(__n, align_of::<tuple_ASTNode_CopyableAny_CopyableAny>())
    }
}

impl allocator_tuple_i32_i32_tuple_i32 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut tuple_i32_i32_tuple_i32 {
        if __n > allocator_traits_c21a::max_size_a8e7(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_tuple_i32_i32_tuple_i32(__n, align_of::<tuple_i32_i32_tuple_i32>())
    }
}

impl allocator_tuple_i32_i32_vector_u8_bool {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut tuple_i32_i32_vector_u8_bool {
        if __n > allocator_traits_fdee::max_size_70c8(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_tuple_i32_i32_vector_u8_bool(__n, align_of::<tuple_i32_i32_vector_u8_bool>())
    }
}

impl allocator_tuple_i32_i32_vector_u8 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut tuple_i32_i32_vector_u8 {
        if __n > allocator_traits_7082::max_size_989d(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_tuple_i32_i32_vector_u8(__n, align_of::<tuple_i32_i32_vector_u8>())
    }
}

impl allocator_tuple_i32 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut tuple_i32 {
        if __n > allocator_traits_allocator_tuple_i32::max_size_allocator_tuple_i32_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_tuple_i32(__n, align_of::<tuple_i32>())
    }
}

impl allocator_tuple_array_i32_4 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut tuple_array_i32_4 {
        if __n > allocator_traits_allocator_tuple_array_i32_4::max_size_allocator_tuple_array_i32_4_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_tuple_array_i32_4(__n, align_of::<tuple_array_i32_4>())
    }
}

impl allocator_tuple_list_CopyableAny {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut tuple_list_CopyableAny {
        if __n > allocator_traits_allocator_tuple_list_CopyableAny::max_size_161b(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_tuple_list_CopyableAny(__n, align_of::<tuple_list_CopyableAny>())
    }
}

impl allocator_tuple_list_i32_list_i32 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut tuple_list_i32_list_i32 {
        if __n > allocator_traits_2800::max_size_130f(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_tuple_list_i32_list_i32(__n, align_of::<tuple_list_i32_list_i32>())
    }
}

impl allocator_d7fb {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut tuple_fff1 {
        if __n > allocator_traits_453f::max_size_b2cf(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_f7e3(__n, align_of::<tuple_fff1>())
    }
}

impl allocator_24fb {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut tuple_list_tuple_string_CopyableAny {
        if __n > allocator_traits_00ca::max_size_804e(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_a961(__n, align_of::<tuple_list_tuple_string_CopyableAny>())
    }
}

impl allocator_dde4 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut tuple_4b37 {
        if __n > allocator_traits_a4e9::max_size_2b9e(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_a1ae(__n, align_of::<tuple_4b37>())
    }
}

impl allocator_07af {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut tuple_7018 {
        if __n > allocator_traits_7e6f::max_size_9971(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_06ad(__n, align_of::<tuple_7018>())
    }
}

impl allocator_1f0c {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut tuple_a178 {
        if __n > allocator_traits_b670::max_size_9a86(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_2eca(__n, align_of::<tuple_a178>())
    }
}

impl allocator_4b70 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut tuple_5bd2 {
        if __n > allocator_traits_058e::max_size_5ac6(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_6241(__n, align_of::<tuple_5bd2>())
    }
}

impl allocator_63d3 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut tuple_44cc {
        if __n > allocator_traits_ff4b::max_size_83cb(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_dedf(__n, align_of::<tuple_44cc>())
    }
}

impl allocator_tuple_string_CopyableAny {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut tuple_string_CopyableAny {
        if __n > allocator_traits_8f5b::max_size_9261(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_tuple_string_CopyableAny(__n, align_of::<tuple_string_CopyableAny>())
    }
}

impl allocator_tuple_string_string {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut tuple_string_string {
        if __n > allocator_traits_allocator_tuple_string_string::max_size_allocator_tuple_string_string_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_tuple_string_string(__n, align_of::<tuple_string_string>())
    }
}

impl allocator_tuple_string {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut tuple_string {
        if __n > allocator_traits_allocator_tuple_string::max_size_allocator_tuple_string_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_tuple_string(__n, align_of::<tuple_string>())
    }
}

impl allocator_2c53 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut tuple_8356 {
        if __n > allocator_traits_d037::max_size_2e56(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_8c96(__n, align_of::<tuple_8356>())
    }
}

impl allocator_tuple_tuple_CopyableAny {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut tuple_tuple_CopyableAny {
        if __n > allocator_traits_f319::max_size_636a(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_tuple_tuple_CopyableAny(__n, align_of::<tuple_tuple_CopyableAny>())
    }
}

impl allocator_419f {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut tuple_tuple_ElementOfImplCorpusType {
        if __n > allocator_traits_6c44::max_size_7057(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_92ad(__n, align_of::<tuple_tuple_ElementOfImplCorpusType>())
    }
}

impl allocator_2ed2 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut tuple_59d1 {
        if __n > __Cr_allocator_traits_f702_ff702::max_size_5737(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_bd59(__n, align_of::<tuple_59d1>())
    }
}

impl allocator_2980 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut tuple_07ea {
        if __n > allocator_traits_1ab5::max_size_7858(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_f237(__n, align_of::<tuple_07ea>())
    }
}

impl allocator_356a {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut tuple_e895 {
        if __n > allocator_traits_7b2e::max_size_75a1(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_7e8d(__n, align_of::<tuple_e895>())
    }
}

impl allocator_72b9 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut tuple_7caf {
        if __n > allocator_traits_450d::max_size_2cb6(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_f22e(__n, align_of::<tuple_7caf>())
    }
}

impl allocator_11ad {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut tuple_8365 {
        if __n > allocator_traits_89aa::max_size_6d05(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_76d9(__n, align_of::<tuple_8365>())
    }
}

impl allocator_cdb2 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut tuple_d73d {
        if __n > allocator_traits_3276::max_size_05da(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_31bd(__n, align_of::<tuple_d73d>())
    }
}

impl allocator_d625 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut tuple_f893 {
        if __n > allocator_traits_74ff::max_size_be83(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_8522(__n, align_of::<tuple_f893>())
    }
}

impl allocator_tuple_variant_Flag_Flag {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut tuple_variant_Flag_Flag {
        if __n > allocator_traits_b623::max_size_9875(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_tuple_variant_Flag_Flag(__n, align_of::<tuple_variant_Flag_Flag>())
    }
}

impl allocator_tuple_vector_i32_i32 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut tuple_vector_i32_i32 {
        if __n > allocator_traits_allocator_tuple_vector_i32_i32::max_size_allocator_tuple_vector_i32_i32_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_tuple_vector_i32_i32(__n, align_of::<tuple_vector_i32_i32>())
    }
}

impl allocator_tuple_u8_ElementOfImplCorpusType {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut tuple_u8_ElementOfImplCorpusType {
        if __n > allocator_traits_40bb::max_size_f398(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_tuple_u8_ElementOfImplCorpusType(__n, align_of::<tuple_u8_ElementOfImplCorpusType>())
    }
}

impl allocator_tuple_u32 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut tuple_u32 {
        if __n > allocator_traits_allocator_tuple_u32::max_size_allocator_tuple_u32_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_tuple_u32(__n, align_of::<tuple_u32>())
    }
}

impl allocator_unique_ptr_MutexTestThread {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut unique_ptr_MutexTestThread {
        if __n > allocator_traits_43a1::max_size_33ad(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_unique_ptr_MutexTestThread(__n, align_of::<unique_ptr_MutexTestThread>())
    }
}

impl allocator_unique_ptr_CustomSpaceBase {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut unique_ptr_CustomSpaceBase {
        if __n > allocator_traits_1cb2::max_size_8461(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_unique_ptr_CustomSpaceBase(__n, align_of::<unique_ptr_CustomSpaceBase>())
    }
}

impl allocator_unique_ptr_i32 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut unique_ptr_i32 {
        if __n > allocator_traits_allocator_unique_ptr_i32::max_size_allocator_unique_ptr_i32_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_unique_ptr_i32(__n, align_of::<unique_ptr_i32>())
    }
}

impl allocator_unique_ptr_u8_array {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut unique_ptr_u8_array {
        if __n > allocator_traits_allocator_unique_ptr_u8_array::max_size_allocator_unique_ptr_u8_array_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_unique_ptr_u8_array(__n, align_of::<unique_ptr_u8_array>())
    }
}

impl allocator_unique_ptr_u32 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut unique_ptr_u32 {
        if __n > allocator_traits_allocator_unique_ptr_u32::max_size_allocator_unique_ptr_u32_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_unique_ptr_u32(__n, align_of::<unique_ptr_u32>())
    }
}

impl allocator_unique_ptr_DeserializeThread {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut unique_ptr_DeserializeThread {
        if __n > allocator_traits_0caa::max_size_3744(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_unique_ptr_DeserializeThread(__n, align_of::<unique_ptr_DeserializeThread>())
    }
}

impl allocator_unique_ptr_MergeThread {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut unique_ptr_MergeThread {
        if __n > allocator_traits_allocator_unique_ptr_MergeThread::max_size_a07e(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_unique_ptr_MergeThread(__n, align_of::<unique_ptr_MergeThread>())
    }
}

impl allocator_unique_ptr_CachedData {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut unique_ptr_CachedData {
        if __n > allocator_traits_allocator_unique_ptr_CachedData::max_size_6cef(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_unique_ptr_CachedData(__n, align_of::<unique_ptr_CachedData>())
    }
}

impl allocator_unique_ptr_ConsumeCodeCacheTask {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut unique_ptr_ConsumeCodeCacheTask {
        if __n > allocator_traits_e705::max_size_8a57(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_unique_ptr_ConsumeCodeCacheTask(__n, align_of::<unique_ptr_ConsumeCodeCacheTask>())
    }
}

impl allocator_a669 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut unique_ptr_ConcurrentAllocationThread {
        if __n > allocator_traits_8cbf::max_size_57da(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_e48f(__n, align_of::<unique_ptr_ConcurrentAllocationThread>())
    }
}

impl allocator_1dbf {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut unique_ptr_IdentityMapOnClientThread {
        if __n > allocator_traits_66da::max_size_d55d(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_5874(__n, align_of::<unique_ptr_IdentityMapOnClientThread>())
    }
}

impl allocator_unique_ptr_InfiniteLooperThread {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut unique_ptr_InfiniteLooperThread {
        if __n > allocator_traits_0af8::max_size_4426(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_unique_ptr_InfiniteLooperThread(__n, align_of::<unique_ptr_InfiniteLooperThread>())
    }
}

impl allocator_1c93 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut unique_ptr_9903 {
        if __n > allocator_traits_1331::max_size_c5e8(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_8fbf(__n, align_of::<unique_ptr_9903>())
    }
}

impl allocator_bedc {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut unique_ptr_SharedFixedArrayAllocationThread {
        if __n > allocator_traits_44d4::max_size_b5c7(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_e18e(__n, align_of::<unique_ptr_SharedFixedArrayAllocationThread>())
    }
}

impl allocator_2981 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut unique_ptr_c5fa {
        if __n > allocator_traits_610d::max_size_27bc(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_3a4d(__n, align_of::<unique_ptr_c5fa>())
    }
}

impl allocator_329d {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut unique_ptr_SharedMapSpaceAllocationThread {
        if __n > allocator_traits_9488::max_size_5a3a(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_971b(__n, align_of::<unique_ptr_SharedMapSpaceAllocationThread>())
    }
}

impl allocator_589b {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut unique_ptr_SharedOldSpaceAllocationThread {
        if __n > allocator_traits_ca40::max_size_9e58(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_7be9(__n, align_of::<unique_ptr_SharedOldSpaceAllocationThread>())
    }
}

impl allocator_d9a9 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut unique_ptr_6b6d {
        if __n > allocator_traits_e258::max_size_de8a(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_1e2f(__n, align_of::<unique_ptr_6b6d>())
    }
}

impl allocator_e56d {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut unique_ptr_c1d7 {
        if __n > allocator_traits_4ba0::max_size_d898(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_4a3d(__n, align_of::<unique_ptr_c1d7>())
    }
}

impl allocator_ed8e {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut unique_ptr_b3bc {
        if __n > allocator_traits_a5fb::max_size_8cb8(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_77e2(__n, align_of::<unique_ptr_b3bc>())
    }
}

impl allocator_c7f2 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut unique_ptr_IsolateAllocatingThread {
        if __n > allocator_traits_7982::max_size_fae5(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_a7d1(__n, align_of::<unique_ptr_IsolateAllocatingThread>())
    }
}

impl allocator_8ccc {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut variant_i8_ElementOfImplCorpusType {
        if __n > allocator_traits_a75e::max_size_cc75(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_e486(__n, align_of::<variant_i8_ElementOfImplCorpusType>())
    }
}

impl allocator_32cd {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut variant_CopyableAny_dc04 {
        if __n > allocator_traits_fc9a::max_size_5b37(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_03f0(__n, align_of::<variant_CopyableAny_dc04>())
    }
}

impl allocator_a290 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut variant_CopyableAny_f486 {
        if __n > allocator_traits_b355::max_size_1d2f(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_1207(__n, align_of::<variant_CopyableAny_f486>())
    }
}

impl allocator_6ab5 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut variant_ede0 {
        if __n > allocator_traits_871c::max_size_44ba(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_e820(__n, align_of::<variant_ede0>())
    }
}

impl allocator_39d9 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut variant_ElementOfImplCorpusType_i32 {
        if __n > allocator_traits_ff94::max_size_0ced(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_9cd8(__n, align_of::<variant_ElementOfImplCorpusType_i32>())
    }
}

impl allocator_aca7 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut variant_d3fa {
        if __n > allocator_traits_7d3b::max_size_7d68(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_08e5(__n, align_of::<variant_d3fa>())
    }
}

impl allocator_c0b9 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut variant_e1d0 {
        if __n > allocator_traits_ce48::max_size_3323(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_ab94(__n, align_of::<variant_e1d0>())
    }
}

impl allocator_e7a9 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut variant_ElementOfImplCorpusType_u32 {
        if __n > allocator_traits_732b::max_size_745b(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_ff93(__n, align_of::<variant_ElementOfImplCorpusType_u32>())
    }
}

impl allocator_d56d {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut variant_09ab {
        if __n > allocator_traits_9370::max_size_ef1d(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_441b(__n, align_of::<variant_09ab>())
    }
}

impl allocator_856f {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut variant_00fe {
        if __n > allocator_traits_6ccf::max_size_8806(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_2d2d(__n, align_of::<variant_00fe>())
    }
}

impl allocator_1975 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut variant_37e9 {
        if __n > allocator_traits_4df1::max_size_221e(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_bc65(__n, align_of::<variant_37e9>())
    }
}

impl allocator_f876 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut variant_1f78 {
        if __n > allocator_traits_a7eb::max_size_f19f(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_e464(__n, align_of::<variant_1f78>())
    }
}

impl allocator_variant_Flag_Flag {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut variant_Flag_Flag {
        if __n > allocator_traits_allocator_variant_Flag_Flag::max_size_allocator_variant_Flag_Flag_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_variant_Flag_Flag(__n, align_of::<variant_Flag_Flag>())
    }
}

impl allocator_vector_LastEdgeAndCounter {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut vector_LastEdgeAndCounter {
        if __n > allocator_traits_7df7::max_size_866b(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_vector_LastEdgeAndCounter(__n, align_of::<vector_LastEdgeAndCounter>())
    }
}

impl allocator_vector_bool {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut vector_bool {
        if __n > allocator_traits_allocator_vector_bool::max_size_allocator_vector_bool_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_vector_bool(__n, align_of::<vector_bool>())
    }
}

impl allocator_vector_Edge {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut vector_Edge {
        if __n > allocator_traits_allocator_vector_Edge::max_size_allocator_vector_Edge_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_vector_Edge(__n, align_of::<vector_Edge>())
    }
}

impl allocator_vector_string {
    #[inline]
    pub unsafe fn __Cr_allocate_usize_3e6d0(this: *mut Self, __n: usize) -> *mut vector_string {
        if __n > allocator_traits_allocator_vector_string::__Cr_max_size_allocator_vector_string_0_allocator_vector_string_ref_385_3fe9d(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_vector_string(__n, align_of::<vector_string>())
    }
}

impl allocator_Matcher_i32_ref {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut Matcher_i32_ref {
        if __n > allocator_traits_allocator_Matcher_i32_ref::max_size_allocator_Matcher_i32_ref_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_Matcher_i32_ref(__n, align_of::<Matcher_i32_ref>())
    }
}

impl allocator_6cb4 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut Matcher_f37d {
        if __n > allocator_traits_e9ea::max_size_29c4(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_dd57(__n, align_of::<Matcher_f37d>())
    }
}

impl allocator_Matcher_string_ref {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut Matcher_string_ref {
        if __n > allocator_traits_allocator_Matcher_string_ref::max_size_allocator_Matcher_string_ref_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_Matcher_string_ref(__n, align_of::<Matcher_string_ref>())
    }
}

impl allocator_Matcher_u8_ref {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut Matcher_u8_ref {
        if __n > allocator_traits_allocator_Matcher_u8_ref::max_size_allocator_Matcher_u8_ref_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_Matcher_u8_ref(__n, align_of::<Matcher_u8_ref>())
    }
}

impl allocator_Matcher_u32_ref {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut Matcher_u32_ref {
        if __n > allocator_traits_allocator_Matcher_u32_ref::max_size_allocator_Matcher_u32_ref_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_Matcher_u32_ref(__n, align_of::<Matcher_u32_ref>())
    }
}

impl allocator_Matcher_u16_ref {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut Matcher_u16_ref {
        if __n > allocator_traits_allocator_Matcher_u16_ref::max_size_allocator_Matcher_u16_ref_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_Matcher_u16_ref(__n, align_of::<Matcher_u16_ref>())
    }
}

impl allocator_Matcher_TryAbortResult_ref {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut Matcher_TryAbortResult_ref {
        if __n > allocator_traits_867a::max_size_20fd(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_Matcher_TryAbortResult_ref(__n, align_of::<Matcher_TryAbortResult_ref>())
    }
}

impl allocator_Matcher_BasicBlock_ptr_ref {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut Matcher_BasicBlock_ptr_ref {
        if __n > allocator_traits_07c6::max_size_5586(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_Matcher_BasicBlock_ptr_ref(__n, align_of::<Matcher_BasicBlock_ptr_ref>())
    }
}

impl allocator_Matcher_Node_ptr {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut Matcher_Node_ptr {
        if __n > allocator_traits_allocator_Matcher_Node_ptr::max_size_allocator_Matcher_Node_ptr_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_Matcher_Node_ptr(__n, align_of::<Matcher_Node_ptr>())
    }
}

impl allocator_Matcher_Node_ptr_ref {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut Matcher_Node_ptr_ref {
        if __n > allocator_traits_allocator_Matcher_Node_ptr_ref::max_size_allocator_Matcher_Node_ptr_ref_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_Matcher_Node_ptr_ref(__n, align_of::<Matcher_Node_ptr_ref>())
    }
}

impl __Cr_allocator_InstantiationInfo_1058b {
    #[inline]
    pub unsafe fn allocate(
        this: *mut Self,
        __n: usize,
    ) -> *mut ParameterizedTestSuiteInfo_RandomNumberGeneratorTest_InstantiationInfo {
        if __n > __Cr_allocator_traits_allocator_InstantiationInfo_be760::max_size_allocator_InstantiationInfo_0(*this)
        {
            __throw_bad_array_new_length();
        }
        __Cr___libcpp_allocate_InstantiationInfo___element_count_usize_35_d02c9(
            __n,
            align_of::<ParameterizedTestSuiteInfo_RandomNumberGeneratorTest_InstantiationInfo>(),
        )
    }
}

impl __Cr_allocator_InstantiationInfo_f7089 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut ParameterizedTestSuiteInfo_d072_InstantiationInfo {
        if __n > __Cr_allocator_traits_allocator_InstantiationInfo_edb87::max_size_allocator_InstantiationInfo_0(*this)
        {
            __throw_bad_array_new_length();
        }
        __Cr___libcpp_allocate_InstantiationInfo___element_count_usize_35_50981(
            __n,
            align_of::<ParameterizedTestSuiteInfo_d072_InstantiationInfo>(),
        )
    }
}

impl __Cr_allocator_InstantiationInfo_c6a93 {
    #[inline]
    pub unsafe fn allocate(
        this: *mut Self,
        __n: usize,
    ) -> *mut ParameterizedTestSuiteInfo_ExperimentalFlagImplicationTest_InstantiationInfo {
        if __n > __Cr_allocator_traits_allocator_InstantiationInfo_0fb12::max_size_allocator_InstantiationInfo_0(*this)
        {
            __throw_bad_array_new_length();
        }
        __Cr___libcpp_allocate_InstantiationInfo___element_count_usize_35_a702c(
            __n,
            align_of::<ParameterizedTestSuiteInfo_ExperimentalFlagImplicationTest_InstantiationInfo>(),
        )
    }
}

impl __Cr_allocator_InstantiationInfo_4c001 {
    #[inline]
    pub unsafe fn allocate(
        this: *mut Self,
        __n: usize,
    ) -> *mut ParameterizedTestSuiteInfo_MicrotaskQueueTest_InstantiationInfo {
        if __n > __Cr_allocator_traits_allocator_InstantiationInfo_8ed0e::max_size_allocator_InstantiationInfo_0(*this)
        {
            __throw_bad_array_new_length();
        }
        __Cr___libcpp_allocate_InstantiationInfo___element_count_usize_35_209cc(
            __n,
            align_of::<ParameterizedTestSuiteInfo_MicrotaskQueueTest_InstantiationInfo>(),
        )
    }
}

impl __Cr_allocator_InstantiationInfo_d342d {
    #[inline]
    pub unsafe fn allocate(
        this: *mut Self,
        __n: usize,
    ) -> *mut ParameterizedTestSuiteInfo_SlotConstraintTest_InstantiationInfo {
        if __n > __Cr_allocator_traits_allocator_InstantiationInfo_89f48::max_size_allocator_InstantiationInfo_0(*this)
        {
            __throw_bad_array_new_length();
        }
        __Cr___libcpp_allocate_InstantiationInfo___element_count_usize_35_7c2c0(
            __n,
            align_of::<ParameterizedTestSuiteInfo_SlotConstraintTest_InstantiationInfo>(),
        )
    }
}

impl __Cr_allocator_InstantiationInfo_a0773 {
    #[inline]
    pub unsafe fn allocate(
        this: *mut Self,
        __n: usize,
    ) -> *mut ParameterizedTestSuiteInfo_CommonSharedOperatorTest_InstantiationInfo {
        if __n > __Cr_allocator_traits_allocator_InstantiationInfo_fdd5d::max_size_allocator_InstantiationInfo_0(*this)
        {
            __throw_bad_array_new_length();
        }
        __Cr___libcpp_allocate_InstantiationInfo___element_count_usize_35_9b57e(
            __n,
            align_of::<ParameterizedTestSuiteInfo_CommonSharedOperatorTest_InstantiationInfo>(),
        )
    }
}

impl __Cr_allocator_InstantiationInfo_4d724 {
    #[inline]
    pub unsafe fn allocate(
        this: *mut Self,
        __n: usize,
    ) -> *mut ParameterizedTestSuiteInfo_JSSharedOperatorTest_InstantiationInfo {
        if __n > __Cr_allocator_traits_allocator_InstantiationInfo_579d5::max_size_allocator_InstantiationInfo_0(*this)
        {
            __throw_bad_array_new_length();
        }
        __Cr___libcpp_allocate_InstantiationInfo___element_count_usize_35_8e1a5(
            __n,
            align_of::<ParameterizedTestSuiteInfo_JSSharedOperatorTest_InstantiationInfo>(),
        )
    }
}

impl __Cr_allocator_InstantiationInfo_77d43 {
    #[inline]
    pub unsafe fn allocate(
        this: *mut Self,
        __n: usize,
    ) -> *mut ParameterizedTestSuiteInfo_MachineLoadOperatorTest_InstantiationInfo {
        if __n > __Cr_allocator_traits_allocator_InstantiationInfo_06398::max_size_allocator_InstantiationInfo_0(*this)
        {
            __throw_bad_array_new_length();
        }
        __Cr___libcpp_allocate_InstantiationInfo___element_count_usize_35_050e5(
            __n,
            align_of::<ParameterizedTestSuiteInfo_MachineLoadOperatorTest_InstantiationInfo>(),
        )
    }
}

impl __Cr_allocator_InstantiationInfo_4a470 {
    #[inline]
    pub unsafe fn allocate(
        this: *mut Self,
        __n: usize,
    ) -> *mut ParameterizedTestSuiteInfo_MachineStoreOperatorTest_InstantiationInfo {
        if __n > __Cr_allocator_traits_allocator_InstantiationInfo_5eb46::max_size_allocator_InstantiationInfo_0(*this)
        {
            __throw_bad_array_new_length();
        }
        __Cr___libcpp_allocate_InstantiationInfo___element_count_usize_35_0fec9(
            __n,
            align_of::<ParameterizedTestSuiteInfo_MachineStoreOperatorTest_InstantiationInfo>(),
        )
    }
}

impl __Cr_allocator_InstantiationInfo_d04da {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut ParameterizedTestSuiteInfo_9591_InstantiationInfo {
        if __n > __Cr_allocator_traits_allocator_InstantiationInfo_def7f::max_size_allocator_InstantiationInfo_0(*this)
        {
            __throw_bad_array_new_length();
        }
        __Cr___libcpp_allocate_InstantiationInfo___element_count_usize_35_d5701(
            __n,
            align_of::<ParameterizedTestSuiteInfo_9591_InstantiationInfo>(),
        )
    }
}

impl __Cr_allocator_InstantiationInfo_4c1fc {
    #[inline]
    pub unsafe fn allocate(
        this: *mut Self,
        __n: usize,
    ) -> *mut ParameterizedTestSuiteInfo_SimplifiedPureOperatorTest_InstantiationInfo {
        if __n > __Cr_allocator_traits_allocator_InstantiationInfo_5a05c::max_size_allocator_InstantiationInfo_0(*this)
        {
            __throw_bad_array_new_length();
        }
        __Cr___libcpp_allocate_InstantiationInfo___element_count_usize_35_abbd2(
            __n,
            align_of::<ParameterizedTestSuiteInfo_SimplifiedPureOperatorTest_InstantiationInfo>(),
        )
    }
}

impl __Cr_allocator_InstantiationInfo_c19dc {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut ParameterizedTestSuiteInfo_cc61_InstantiationInfo {
        if __n > __Cr_allocator_traits_allocator_InstantiationInfo_90ced::max_size_allocator_InstantiationInfo_0(*this)
        {
            __throw_bad_array_new_length();
        }
        __Cr___libcpp_allocate_InstantiationInfo___element_count_usize_35_a3418(
            __n,
            align_of::<ParameterizedTestSuiteInfo_cc61_InstantiationInfo>(),
        )
    }
}

impl __Cr_allocator_InstantiationInfo_c462e {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut ParameterizedTestSuiteInfo_1ec9_InstantiationInfo {
        if __n > __Cr_allocator_traits_allocator_InstantiationInfo_30dd2::max_size_allocator_InstantiationInfo_0(*this)
        {
            __throw_bad_array_new_length();
        }
        __Cr___libcpp_allocate_InstantiationInfo___element_count_usize_35_1358c(
            __n,
            align_of::<ParameterizedTestSuiteInfo_1ec9_InstantiationInfo>(),
        )
    }
}

impl __Cr_allocator_InstantiationInfo_c37ff {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut ParameterizedTestSuiteInfo_f291_InstantiationInfo {
        if __n > __Cr_allocator_traits_allocator_InstantiationInfo_7491c::max_size_allocator_InstantiationInfo_0(*this)
        {
            __throw_bad_array_new_length();
        }
        __Cr___libcpp_allocate_InstantiationInfo___element_count_usize_35_afe2c(
            __n,
            align_of::<ParameterizedTestSuiteInfo_f291_InstantiationInfo>(),
        )
    }
}

impl __Cr_allocator_InstantiationInfo_b4e96 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut ParameterizedTestSuiteInfo_d5b8_InstantiationInfo {
        if __n > __Cr_allocator_traits_allocator_InstantiationInfo_cac51::max_size_allocator_InstantiationInfo_0(*this)
        {
            __throw_bad_array_new_length();
        }
        __Cr___libcpp_allocate_InstantiationInfo___element_count_usize_35_3ca2b(
            __n,
            align_of::<ParameterizedTestSuiteInfo_d5b8_InstantiationInfo>(),
        )
    }
}

impl __Cr_allocator_InstantiationInfo_1c79e {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut ParameterizedTestSuiteInfo_e542_InstantiationInfo {
        if __n > __Cr_allocator_traits_allocator_InstantiationInfo_040f5::max_size_allocator_InstantiationInfo_0(*this)
        {
            __throw_bad_array_new_length();
        }
        __Cr___libcpp_allocate_InstantiationInfo___element_count_usize_35_ff2a9(
            __n,
            align_of::<ParameterizedTestSuiteInfo_e542_InstantiationInfo>(),
        )
    }
}

impl __Cr_allocator_InstantiationInfo_57bc6 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut ParameterizedTestSuiteInfo_6b70_InstantiationInfo {
        if __n > __Cr_allocator_traits_allocator_InstantiationInfo_b4a39::max_size_allocator_InstantiationInfo_0(*this)
        {
            __throw_bad_array_new_length();
        }
        __Cr___libcpp_allocate_InstantiationInfo___element_count_usize_35_f78a2(
            __n,
            align_of::<ParameterizedTestSuiteInfo_6b70_InstantiationInfo>(),
        )
    }
}

impl __Cr_allocator_InstantiationInfo_6feea {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut ParameterizedTestSuiteInfo_a031_InstantiationInfo {
        if __n > __Cr_allocator_traits_allocator_InstantiationInfo_b4343::max_size_allocator_InstantiationInfo_0(*this)
        {
            __throw_bad_array_new_length();
        }
        __Cr___libcpp_allocate_InstantiationInfo___element_count_usize_35_e9700(
            __n,
            align_of::<ParameterizedTestSuiteInfo_a031_InstantiationInfo>(),
        )
    }
}

impl __Cr_allocator_InstantiationInfo_8782a {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut ParameterizedTestSuiteInfo_35d5_InstantiationInfo {
        if __n > __Cr_allocator_traits_allocator_InstantiationInfo_51c2b::max_size_allocator_InstantiationInfo_0(*this)
        {
            __throw_bad_array_new_length();
        }
        __Cr___libcpp_allocate_InstantiationInfo___element_count_usize_35_e519c(
            __n,
            align_of::<ParameterizedTestSuiteInfo_35d5_InstantiationInfo>(),
        )
    }
}

impl __Cr_allocator_InstantiationInfo_e7b66 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut ParameterizedTestSuiteInfo_86e2_InstantiationInfo {
        if __n > __Cr_allocator_traits_allocator_InstantiationInfo_e14cb::max_size_allocator_InstantiationInfo_0(*this)
        {
            __throw_bad_array_new_length();
        }
        __Cr___libcpp_allocate_InstantiationInfo___element_count_usize_35_9903d(
            __n,
            align_of::<ParameterizedTestSuiteInfo_86e2_InstantiationInfo>(),
        )
    }
}

impl __Cr_allocator_InstantiationInfo_272bc {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut ParameterizedTestSuiteInfo_ab71_InstantiationInfo {
        if __n > __Cr_allocator_traits_allocator_InstantiationInfo_4dd1a::max_size_allocator_InstantiationInfo_0(*this)
        {
            __throw_bad_array_new_length();
        }
        __Cr___libcpp_allocate_InstantiationInfo___element_count_usize_35_efe66(
            __n,
            align_of::<ParameterizedTestSuiteInfo_ab71_InstantiationInfo>(),
        )
    }
}

impl __Cr_allocator_InstantiationInfo_c0681 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut ParameterizedTestSuiteInfo_6818_InstantiationInfo {
        if __n > __Cr_allocator_traits_allocator_InstantiationInfo_92613::max_size_allocator_InstantiationInfo_0(*this)
        {
            __throw_bad_array_new_length();
        }
        __Cr___libcpp_allocate_InstantiationInfo___element_count_usize_35_e25ff(
            __n,
            align_of::<ParameterizedTestSuiteInfo_6818_InstantiationInfo>(),
        )
    }
}

impl __Cr_allocator_InstantiationInfo_2ca35 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut ParameterizedTestSuiteInfo_ee71_InstantiationInfo {
        if __n > __Cr_allocator_traits_allocator_InstantiationInfo_b2bbf::max_size_allocator_InstantiationInfo_0(*this)
        {
            __throw_bad_array_new_length();
        }
        __Cr___libcpp_allocate_InstantiationInfo___element_count_usize_35_13a05(
            __n,
            align_of::<ParameterizedTestSuiteInfo_ee71_InstantiationInfo>(),
        )
    }
}

impl __Cr_allocator_InstantiationInfo_b09ba {
    #[inline]
    pub unsafe fn allocate(
        this: *mut Self,
        __n: usize,
    ) -> *mut ParameterizedTestSuiteInfo_BytecodeGeneratorTest_InstantiationInfo {
        if __n > __Cr_allocator_traits_allocator_InstantiationInfo_cb277::max_size_allocator_InstantiationInfo_0(*this)
        {
            __throw_bad_array_new_length();
        }
        __Cr___libcpp_allocate_InstantiationInfo___element_count_usize_35_514cf(
            __n,
            align_of::<ParameterizedTestSuiteInfo_BytecodeGeneratorTest_InstantiationInfo>(),
        )
    }
}

impl __Cr_allocator_InstantiationInfo_2600a {
    #[inline]
    pub unsafe fn allocate(
        this: *mut Self,
        __n: usize,
    ) -> *mut ParameterizedTestSuiteInfo_SourcePositionTest_InstantiationInfo {
        if __n > __Cr_allocator_traits_allocator_InstantiationInfo_26d92::max_size_allocator_InstantiationInfo_0(*this)
        {
            __throw_bad_array_new_length();
        }
        __Cr___libcpp_allocate_InstantiationInfo___element_count_usize_35_600cb(
            __n,
            align_of::<ParameterizedTestSuiteInfo_SourcePositionTest_InstantiationInfo>(),
        )
    }
}

impl __Cr_allocator_InstantiationInfo_ccda7 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut ParameterizedTestSuiteInfo_9090_InstantiationInfo {
        if __n > __Cr_allocator_traits_allocator_InstantiationInfo_f0682::max_size_allocator_InstantiationInfo_0(*this)
        {
            __throw_bad_array_new_length();
        }
        __Cr___libcpp_allocate_InstantiationInfo___element_count_usize_35_41fe7(
            __n,
            align_of::<ParameterizedTestSuiteInfo_9090_InstantiationInfo>(),
        )
    }
}

impl __Cr_allocator_InstantiationInfo_9bea0 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut ParameterizedTestSuiteInfo_e22d_InstantiationInfo {
        if __n > __Cr_allocator_traits_allocator_InstantiationInfo_ad493::max_size_allocator_InstantiationInfo_0(*this)
        {
            __throw_bad_array_new_length();
        }
        __Cr___libcpp_allocate_InstantiationInfo___element_count_usize_35_9afa2(
            __n,
            align_of::<ParameterizedTestSuiteInfo_e22d_InstantiationInfo>(),
        )
    }
}

impl __Cr_allocator_InstantiationInfo_4cebd {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut ParameterizedTestSuiteInfo_8d2e_InstantiationInfo {
        if __n > __Cr_allocator_traits_allocator_InstantiationInfo_2b189::max_size_allocator_InstantiationInfo_0(*this)
        {
            __throw_bad_array_new_length();
        }
        __Cr___libcpp_allocate_InstantiationInfo___element_count_usize_35_e5934(
            __n,
            align_of::<ParameterizedTestSuiteInfo_8d2e_InstantiationInfo>(),
        )
    }
}

impl __Cr_allocator_InstantiationInfo_6e622 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut ParameterizedTestSuiteInfo_03b1_InstantiationInfo {
        if __n > __Cr_allocator_traits_allocator_InstantiationInfo_1ee71::max_size_allocator_InstantiationInfo_0(*this)
        {
            __throw_bad_array_new_length();
        }
        __Cr___libcpp_allocate_InstantiationInfo___element_count_usize_35_dfb4a(
            __n,
            align_of::<ParameterizedTestSuiteInfo_03b1_InstantiationInfo>(),
        )
    }
}

impl __Cr_allocator_InstantiationInfo_60d85 {
    #[inline]
    pub unsafe fn allocate(
        this: *mut Self,
        __n: usize,
    ) -> *mut ParameterizedTestSuiteInfo_FunctionBodyDecoderTestTable64_InstantiationInfo {
        if __n > __Cr_allocator_traits_allocator_InstantiationInfo_f333a::max_size_allocator_InstantiationInfo_0(*this)
        {
            __throw_bad_array_new_length();
        }
        __Cr___libcpp_allocate_InstantiationInfo___element_count_usize_35_72dd4(
            __n,
            align_of::<ParameterizedTestSuiteInfo_FunctionBodyDecoderTestTable64_InstantiationInfo>(),
        )
    }
}

impl __Cr_allocator_InstantiationInfo_e6f6c {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut ParameterizedTestSuiteInfo_b4c7_InstantiationInfo {
        if __n > __Cr_allocator_traits_allocator_InstantiationInfo_62fdd::max_size_allocator_InstantiationInfo_0(*this)
        {
            __throw_bad_array_new_length();
        }
        __Cr___libcpp_allocate_InstantiationInfo___element_count_usize_35_e40d9(
            __n,
            align_of::<ParameterizedTestSuiteInfo_b4c7_InstantiationInfo>(),
        )
    }
}

impl __Cr_allocator_InstantiationInfo_4e9d8 {
    #[inline]
    pub unsafe fn allocate(
        this: *mut Self,
        __n: usize,
    ) -> *mut ParameterizedTestSuiteInfo_TrapHandlerTest_InstantiationInfo {
        if __n > __Cr_allocator_traits_allocator_InstantiationInfo_3ec31::max_size_allocator_InstantiationInfo_0(*this)
        {
            __throw_bad_array_new_length();
        }
        __Cr___libcpp_allocate_InstantiationInfo___element_count_usize_35_d3afb(
            __n,
            align_of::<ParameterizedTestSuiteInfo_TrapHandlerTest_InstantiationInfo>(),
        )
    }
}

impl __Cr_allocator_InstantiationInfo_43040 {
    #[inline]
    pub unsafe fn allocate(
        this: *mut Self,
        __n: usize,
    ) -> *mut ParameterizedTestSuiteInfo_WasmUseCounterTest_InstantiationInfo {
        if __n > __Cr_allocator_traits_allocator_InstantiationInfo_a31a8::max_size_allocator_InstantiationInfo_0(*this)
        {
            __throw_bad_array_new_length();
        }
        __Cr___libcpp_allocate_InstantiationInfo___element_count_usize_35_c2281(
            __n,
            align_of::<ParameterizedTestSuiteInfo_WasmUseCounterTest_InstantiationInfo>(),
        )
    }
}

impl allocator_eb02 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut ParameterizedTestSuiteInfoBase {
        if __n > allocator_traits_fe66::max_size_2e32(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_e76f(__n, align_of::<*mut ParameterizedTestSuiteInfoBase>())
    }
}

impl allocator_DefaultExportKind {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut DefaultExportKind {
        if __n > allocator_traits_allocator_DefaultExportKind::max_size_allocator_DefaultExportKind_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_DefaultExportKind(__n, align_of::<DefaultExportKind>())
    }
}

impl allocator_DriverActionKind {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut DriverActionKind {
        if __n > allocator_traits_allocator_DriverActionKind::max_size_allocator_DriverActionKind_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_DriverActionKind(__n, align_of::<DriverActionKind>())
    }
}

impl allocator_DriverActionSpec {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut DriverActionSpec {
        if __n > allocator_traits_allocator_DriverActionSpec::max_size_allocator_DriverActionSpec_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_DriverActionSpec(__n, align_of::<DriverActionSpec>())
    }
}

impl allocator_EdgeKind {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut EdgeKind {
        if __n > allocator_traits_allocator_EdgeKind::max_size_allocator_EdgeKind_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_EdgeKind(__n, align_of::<EdgeKind>())
    }
}

impl allocator_EdgeSpec {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut EdgeSpec {
        if __n > allocator_traits_allocator_EdgeSpec::max_size_allocator_EdgeSpec_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_EdgeSpec(__n, align_of::<EdgeSpec>())
    }
}

impl allocator_OpKind {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut OpKind {
        if __n > allocator_traits_allocator_OpKind::max_size_allocator_OpKind_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_OpKind(__n, align_of::<OpKind>())
    }
}

impl allocator_SourceModuleSpec {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut SourceModuleSpec {
        if __n > allocator_traits_allocator_SourceModuleSpec::max_size_allocator_SourceModuleSpec_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_SourceModuleSpec(__n, align_of::<SourceModuleSpec>())
    }
}

impl allocator_StmtSpec {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut StmtSpec {
        if __n > allocator_traits_allocator_StmtSpec::max_size_allocator_StmtSpec_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_StmtSpec(__n, align_of::<StmtSpec>())
    }
}

impl allocator_SyntheticModuleKind {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut SyntheticModuleKind {
        if __n > allocator_traits_allocator_SyntheticModuleKind::max_size_allocator_SyntheticModuleKind_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_SyntheticModuleKind(__n, align_of::<SyntheticModuleKind>())
    }
}

impl allocator_ThenSettleKind {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut ThenSettleKind {
        if __n > allocator_traits_allocator_ThenSettleKind::max_size_allocator_ThenSettleKind_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_ThenSettleKind(__n, align_of::<ThenSettleKind>())
    }
}

impl allocator_WrapperKind {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut WrapperKind {
        if __n > allocator_traits_allocator_WrapperKind::max_size_allocator_WrapperKind_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_WrapperKind(__n, align_of::<WrapperKind>())
    }
}

impl allocator_Global_Function {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut Global_Function {
        if __n > allocator_traits_allocator_Global_Function::max_size_allocator_Global_Function_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_Global_Function(__n, align_of::<Global_Function>())
    }
}

impl allocator_Global_Module {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut Global_Module {
        if __n > allocator_traits_allocator_Global_Module::max_size_allocator_Global_Module_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_Global_Module(__n, align_of::<Global_Module>())
    }
}

impl allocator_Isolate_ptr {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut Isolate {
        if __n > allocator_traits_allocator_Isolate_ptr::max_size_allocator_Isolate_ptr_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_Isolate_ptr(__n, align_of::<*mut Isolate>())
    }
}

impl allocator_Local_String_ {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut Local_String_ {
        if __n > allocator_traits_allocator_Local_String_::max_size_allocator_Local_String__0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_Local_String_(__n, align_of::<Local_String_>())
    }
}

impl allocator_TracedReference_Object {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut TracedReference_Object {
        if __n > allocator_traits_allocator_TracedReference_Object::max_size_80ff(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_TracedReference_Object(__n, align_of::<TracedReference_Object>())
    }
}

impl allocator_7622 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut ImplicitLifetimeNonTrivialConstructor {
        if __n > allocator_traits_876c::max_size_9272(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_1240(__n, align_of::<ImplicitLifetimeNonTrivialConstructor>())
    }
}

impl allocator_NonTrivial_i32 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut NonTrivial_i32 {
        if __n > allocator_traits_allocator_NonTrivial_i32::max_size_allocator_NonTrivial_i32_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_NonTrivial_i32(__n, align_of::<NonTrivial_i32>())
    }
}

impl allocator_SharedFlag {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut SharedFlag {
        if __n > allocator_traits_allocator_SharedFlag::max_size_allocator_SharedFlag_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_SharedFlag(__n, align_of::<SharedFlag>())
    }
}

impl allocator_ThreadId {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut ThreadId {
        if __n > allocator_traits_allocator_ThreadId::max_size_allocator_ThreadId_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_ThreadId(__n, align_of::<ThreadId>())
    }
}

impl allocator_TestClass1 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut TestClass1 {
        if __n > allocator_traits_allocator_TestClass1::max_size_allocator_TestClass1_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_TestClass1(__n, align_of::<TestClass1>())
    }
}

impl allocator_Location {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut Location {
        if __n > allocator_traits_allocator_Location::max_size_allocator_Location_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_Location(__n, align_of::<Location>())
    }
}

impl allocator_ScopeType {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut ScopeIterator_ScopeType {
        if __n > allocator_traits_allocator_ScopeType::max_size_allocator_ScopeType_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_ScopeType(__n, align_of::<ScopeIterator_ScopeType>())
    }
}

impl allocator_ObjectRequest {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut InnerPointerResolutionTest_ObjectRequest {
        if __n > allocator_traits_allocator_ObjectRequest::max_size_allocator_ObjectRequest_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_ObjectRequest(__n, align_of::<InnerPointerResolutionTest_ObjectRequest>())
    }
}

impl allocator_SnapshotScopeId {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut SnapshotScopeId {
        if __n > allocator_traits_allocator_SnapshotScopeId::max_size_allocator_SnapshotScopeId_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_SnapshotScopeId(__n, align_of::<SnapshotScopeId>())
    }
}

impl allocator_SnapshotSourceScopeData_ptr {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut SnapshotSourceScopeData {
        if __n > allocator_traits_ee15::max_size_9be2(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_SnapshotSourceScopeData_ptr(__n, align_of::<*mut SnapshotSourceScopeData>())
    }
}

impl allocator_SnapshotSourceScopeData {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut SnapshotSourceScopeData {
        if __n > allocator_traits_d8ef::max_size_67e7(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_SnapshotSourceScopeData(__n, align_of::<SnapshotSourceScopeData>())
    }
}

impl allocator_TracedReferenceWrapper_ptr {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut TracedReferenceWrapper {
        if __n > allocator_traits_59b6::max_size_c65b(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_TracedReferenceWrapper_ptr(__n, align_of::<*mut TracedReferenceWrapper>())
    }
}

impl allocator_VariableDefinition {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut VariableDefinition {
        if __n > allocator_traits_allocator_VariableDefinition::max_size_allocator_VariableDefinition_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_VariableDefinition(__n, align_of::<VariableDefinition>())
    }
}

impl __Cr_allocator_Chunk_ad100 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut Collector_i32_Chunk {
        if __n > __Cr_allocator_traits_allocator_Chunk_c9432::max_size_allocator_Chunk_0(*this) {
            __throw_bad_array_new_length();
        }
        __Cr___libcpp_allocate_Chunk___element_count_usize_35_f3e08(__n, align_of::<Collector_i32_Chunk>())
    }
}

impl allocator_DirectHandleUnchecked_HeapNumber {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut DirectHandleUnchecked_HeapNumber {
        if __n > allocator_traits_0b82::max_size_0c5d(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_DirectHandleUnchecked_HeapNumber(__n, align_of::<DirectHandleUnchecked_HeapNumber>())
    }
}

impl allocator_DirectHandleUnchecked_JSObject {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut DirectHandleUnchecked_JSObject {
        if __n > allocator_traits_c704::max_size_511a(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_DirectHandleUnchecked_JSObject(__n, align_of::<DirectHandleUnchecked_JSObject>())
    }
}

impl allocator_FeedbackSlot {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut FeedbackSlot {
        if __n > allocator_traits_allocator_FeedbackSlot::max_size_allocator_FeedbackSlot_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_FeedbackSlot(__n, align_of::<FeedbackSlot>())
    }
}

impl allocator_FlagAndName {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut FlagAndName {
        if __n > allocator_traits_allocator_FlagAndName::max_size_allocator_FlagAndName_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_FlagAndName(__n, align_of::<FlagAndName>())
    }
}

impl allocator_Float32 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut Float32 {
        if __n > allocator_traits_allocator_Float32::max_size_allocator_Float32_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_Float32(__n, align_of::<Float32>())
    }
}

impl allocator_Handle_FixedArray {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut Handle_FixedArray {
        if __n > allocator_traits_allocator_Handle_FixedArray::max_size_allocator_Handle_FixedArray_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_Handle_FixedArray(__n, align_of::<Handle_FixedArray>())
    }
}

impl allocator_Handle_HeapNumber {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut Handle_HeapNumber {
        if __n > allocator_traits_allocator_Handle_HeapNumber::max_size_allocator_Handle_HeapNumber_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_Handle_HeapNumber(__n, align_of::<Handle_HeapNumber>())
    }
}

impl allocator_Handle_JSArray {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut Handle_JSArray {
        if __n > allocator_traits_allocator_Handle_JSArray::max_size_allocator_Handle_JSArray_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_Handle_JSArray(__n, align_of::<Handle_JSArray>())
    }
}

impl allocator_Handle_String_ {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut Handle_String_ {
        if __n > allocator_traits_allocator_Handle_String_::max_size_allocator_Handle_String__0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_Handle_String_(__n, align_of::<Handle_String_>())
    }
}

impl allocator_Handle_WasmExportedFunction {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut Handle_WasmExportedFunction {
        if __n > allocator_traits_caf0::max_size_2c31(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_Handle_WasmExportedFunction(__n, align_of::<Handle_WasmExportedFunction>())
    }
}

impl allocator_LocalUnchecked_FixedArray {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut LocalUnchecked_FixedArray {
        if __n > allocator_traits_cbb7::max_size_b0f5(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_LocalUnchecked_FixedArray(__n, align_of::<LocalUnchecked_FixedArray>())
    }
}

impl allocator_MicrotaskQueueTestConfig {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut MicrotaskQueueTestConfig {
        if __n > allocator_traits_3717::max_size_6bc2(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_MicrotaskQueueTestConfig(__n, align_of::<MicrotaskQueueTestConfig>())
    }
}

impl allocator_ParkedThread_ptr {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut ParkedThread {
        if __n > allocator_traits_allocator_ParkedThread_ptr::max_size_allocator_ParkedThread_ptr_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_ParkedThread_ptr(__n, align_of::<*mut ParkedThread>())
    }
}

impl allocator_PositionTableEntry {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut PositionTableEntry {
        if __n > allocator_traits_allocator_PositionTableEntry::max_size_allocator_PositionTableEntry_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_PositionTableEntry(__n, align_of::<PositionTableEntry>())
    }
}

impl allocator_PropertyDetails {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut PropertyDetails {
        if __n > allocator_traits_allocator_PropertyDetails::max_size_allocator_PropertyDetails_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_PropertyDetails(__n, align_of::<PropertyDetails>())
    }
}

impl allocator_Register {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut Register {
        if __n > allocator_traits_allocator_Register::max_size_allocator_Register_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_Register(__n, align_of::<Register>())
    }
}

impl allocator_RunningThread_ptr {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut RunningThread {
        if __n > allocator_traits_allocator_RunningThread_ptr::max_size_allocator_RunningThread_ptr_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_RunningThread_ptr(__n, align_of::<*mut RunningThread>())
    }
}

impl allocator_FunctionId {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut Runtime_FunctionId {
        if __n > allocator_traits_allocator_FunctionId::max_size_allocator_FunctionId_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_FunctionId(__n, align_of::<Runtime_FunctionId>())
    }
}

impl allocator_Segment_ptr {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut Segment {
        if __n > allocator_traits_allocator_Segment_ptr::max_size_allocator_Segment_ptr_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_Segment_ptr(__n, align_of::<*mut Segment>())
    }
}

impl allocator_SegmentBase {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut SegmentedTableBase_SegmentBase {
        if __n > allocator_traits_allocator_SegmentBase::max_size_allocator_SegmentBase_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_SegmentBase(__n, align_of::<SegmentedTableBase_SegmentBase>())
    }
}

impl allocator_Tagged_FixedArray {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut Tagged_FixedArray {
        if __n > allocator_traits_allocator_Tagged_FixedArray::max_size_allocator_Tagged_FixedArray_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_Tagged_FixedArray(__n, align_of::<Tagged_FixedArray>())
    }
}

impl __Cr_allocator_Value_e93dc {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut Token_Value {
        if __n > __Cr_allocator_traits_allocator_Value_c15c0::max_size_allocator_Value_0(*this) {
            __throw_bad_array_new_length();
        }
        __Cr___libcpp_allocate_Value___element_count_usize_35_91b60(__n, align_of::<Token_Value>())
    }
}

impl allocator_WasmCodePointer {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut WasmCodePointer {
        if __n > allocator_traits_allocator_WasmCodePointer::max_size_allocator_WasmCodePointer_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_WasmCodePointer(__n, align_of::<WasmCodePointer>())
    }
}

impl allocator_XMMRegister {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut XMMRegister {
        if __n > allocator_traits_allocator_XMMRegister::max_size_allocator_XMMRegister_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_XMMRegister(__n, align_of::<XMMRegister>())
    }
}

impl allocator_ParameterType {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut ParameterType {
        if __n > allocator_traits_allocator_ParameterType::max_size_allocator_ParameterType_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_ParameterType(__n, align_of::<ParameterType>())
    }
}

impl allocator_AllocatedOperand {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut AllocatedOperand {
        if __n > allocator_traits_allocator_AllocatedOperand::max_size_allocator_AllocatedOperand_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_AllocatedOperand(__n, align_of::<AllocatedOperand>())
    }
}

impl allocator_ConstantOperand {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut ConstantOperand {
        if __n > allocator_traits_allocator_ConstantOperand::max_size_allocator_ConstantOperand_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_ConstantOperand(__n, align_of::<ConstantOperand>())
    }
}

impl allocator_ElementAccess {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut ElementAccess {
        if __n > allocator_traits_allocator_ElementAccess::max_size_allocator_ElementAccess_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_ElementAccess(__n, align_of::<ElementAccess>())
    }
}

impl allocator_FeedbackSource {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut FeedbackSource {
        if __n > allocator_traits_allocator_FeedbackSource::max_size_allocator_FeedbackSource_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_FeedbackSource(__n, align_of::<FeedbackSource>())
    }
}

impl allocator_FrameStateDescriptor_ptr_ptr {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut *mut FrameStateDescriptor {
        if __n > allocator_traits_0e09::max_size_50ec(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_FrameStateDescriptor_ptr_ptr(__n, align_of::<*mut *mut FrameStateDescriptor>())
    }
}

impl allocator_FrameStateDescriptor_ptr {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut FrameStateDescriptor {
        if __n > allocator_traits_aade::max_size_2e55(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_FrameStateDescriptor_ptr(__n, align_of::<*mut FrameStateDescriptor>())
    }
}

impl allocator_Instruction_ptr_ptr {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut *mut Instruction {
        if __n > allocator_traits_allocator_Instruction_ptr_ptr::max_size_allocator_Instruction_ptr_ptr_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_Instruction_ptr_ptr(__n, align_of::<*mut *mut Instruction>())
    }
}

impl allocator_Instruction_ptr {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut Instruction {
        if __n > allocator_traits_allocator_Instruction_ptr::max_size_allocator_Instruction_ptr_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_Instruction_ptr(__n, align_of::<*mut Instruction>())
    }
}

impl allocator_BlockCompletion {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut InstructionSequenceTest_BlockCompletion {
        if __n > allocator_traits_allocator_BlockCompletion::max_size_allocator_BlockCompletion_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_BlockCompletion(__n, align_of::<InstructionSequenceTest_BlockCompletion>())
    }
}

impl allocator_LoopData {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut InstructionSequenceTest_LoopData {
        if __n > allocator_traits_allocator_LoopData::max_size_allocator_LoopData_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_LoopData(__n, align_of::<InstructionSequenceTest_LoopData>())
    }
}

impl allocator_PersistentMap_i32_i32 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut PersistentMap_i32_i32 {
        if __n > allocator_traits_allocator_PersistentMap_i32_i32::max_size_0ba9(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_PersistentMap_i32_i32(__n, align_of::<PersistentMap_i32_i32>())
    }
}

impl allocator_WriteBarrierKind {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut WriteBarrierKind {
        if __n > allocator_traits_allocator_WriteBarrierKind::max_size_allocator_WriteBarrierKind_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_WriteBarrierKind(__n, align_of::<WriteBarrierKind>())
    }
}

impl __Cr_allocator_SharedOperator_e1a16 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut SharedOperator {
        if __n > __Cr_allocator_traits_allocator_SharedOperator_196dc::max_size_allocator_SharedOperator_0(*this) {
            __throw_bad_array_new_length();
        }
        __Cr___libcpp_allocate_SharedOperator___element_count_usize_35_e22b3(__n, align_of::<SharedOperator>())
    }
}

impl __Cr_allocator_SharedOperator_da978 {
    #[inline]
    pub unsafe fn allocate(
        this: *mut Self,
        __n: usize,
    ) -> *mut crate::test_::unittests::compiler::js_operator_unittest::SharedOperator {
        if __n > __Cr_allocator_traits_allocator_SharedOperator_c2041::max_size_allocator_SharedOperator_0(*this) {
            __throw_bad_array_new_length();
        }
        __Cr___libcpp_allocate_SharedOperator___element_count_usize_35_f8543(
            __n,
            align_of::<crate::test_::unittests::compiler::js_operator_unittest::SharedOperator>(),
        )
    }
}

impl allocator_PureOperator {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut PureOperator {
        if __n > allocator_traits_allocator_PureOperator::max_size_allocator_PureOperator_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_PureOperator(__n, align_of::<PureOperator>())
    }
}

impl allocator_BinaryOperation {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut BinaryOperation {
        if __n > allocator_traits_allocator_BinaryOperation::max_size_allocator_BinaryOperation_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_BinaryOperation(__n, align_of::<BinaryOperation>())
    }
}

impl allocator_LoadWithToInt64Extension {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut LoadWithToInt64Extension {
        if __n > allocator_traits_3d68::max_size_14c3(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_LoadWithToInt64Extension(__n, align_of::<LoadWithToInt64Extension>())
    }
}

impl allocator_MachInst2 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut MachInst2 {
        if __n > allocator_traits_allocator_MachInst2::max_size_allocator_MachInst2_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_MachInst2(__n, align_of::<MachInst2>())
    }
}

impl allocator_MemoryAccess {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut MemoryAccess {
        if __n > allocator_traits_allocator_MemoryAccess::max_size_allocator_MemoryAccess_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_MemoryAccess(__n, align_of::<MemoryAccess>())
    }
}

impl allocator_AddOrSub128 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut AddOrSub128 {
        if __n > allocator_traits_allocator_AddOrSub128::max_size_allocator_AddOrSub128_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_AddOrSub128(__n, align_of::<AddOrSub128>())
    }
}

impl allocator_ArchShuffle {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut ArchShuffle {
        if __n > allocator_traits_allocator_ArchShuffle::max_size_allocator_ArchShuffle_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_ArchShuffle(__n, align_of::<ArchShuffle>())
    }
}

impl allocator_BoundedLoop {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut BoundedLoop {
        if __n > allocator_traits_allocator_BoundedLoop::max_size_allocator_BoundedLoop_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_BoundedLoop(__n, align_of::<BoundedLoop>())
    }
}

impl allocator_BoundedPartialLoop {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut BoundedPartialLoop {
        if __n > allocator_traits_allocator_BoundedPartialLoop::max_size_allocator_BoundedPartialLoop_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_BoundedPartialLoop(__n, align_of::<BoundedPartialLoop>())
    }
}

impl allocator_Float32Type {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut Float32Type {
        if __n > allocator_traits_allocator_Float32Type::max_size_allocator_Float32Type_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_Float32Type(__n, align_of::<Float32Type>())
    }
}

impl allocator_Float64Type {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut Float64Type {
        if __n > allocator_traits_allocator_Float64Type::max_size_allocator_Float64Type_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_Float64Type(__n, align_of::<Float64Type>())
    }
}

impl allocator_OverflowBinopOp {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut OverflowBinopOp {
        if __n > allocator_traits_allocator_OverflowBinopOp::max_size_allocator_OverflowBinopOp_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_OverflowBinopOp(__n, align_of::<OverflowBinopOp>())
    }
}

impl allocator_ShuffleWithZeroInput {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut ShuffleWithZeroInput {
        if __n > allocator_traits_allocator_ShuffleWithZeroInput::max_size_allocator_ShuffleWithZeroInput_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_ShuffleWithZeroInput(__n, align_of::<ShuffleWithZeroInput>())
    }
}

impl allocator_SwizzleConstants {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut SwizzleConstants {
        if __n > allocator_traits_allocator_SwizzleConstants::max_size_allocator_SwizzleConstants_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_SwizzleConstants(__n, align_of::<SwizzleConstants>())
    }
}

impl allocator_Word32Type {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut Word32Type {
        if __n > allocator_traits_allocator_Word32Type::max_size_allocator_Word32Type_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_Word32Type(__n, align_of::<Word32Type>())
    }
}

impl allocator_Word64Type {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut Word64Type {
        if __n > allocator_traits_allocator_Word64Type::max_size_allocator_Word64Type_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_Word64Type(__n, align_of::<Word64Type>())
    }
}

impl allocator_RegisterTransfer {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut BytecodeRegisterOptimizerTest_RegisterTransfer {
        if __n > allocator_traits_allocator_RegisterTransfer::max_size_allocator_RegisterTransfer_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_RegisterTransfer(__n, align_of::<BytecodeRegisterOptimizerTest_RegisterTransfer>())
    }
}

impl allocator_GoldenCase {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut GoldenCase {
        if __n > allocator_traits_allocator_GoldenCase::max_size_allocator_GoldenCase_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_GoldenCase(__n, align_of::<GoldenCase>())
    }
}

impl allocator_TestCaseData {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut TestCaseData {
        if __n > allocator_traits_allocator_TestCaseData::max_size_allocator_TestCaseData_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_TestCaseData(__n, align_of::<TestCaseData>())
    }
}

impl allocator_StackEntry {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut HAMT_i32_i32_Iterator__StackEntry {
        if __n > allocator_traits_allocator_StackEntry::max_size_allocator_StackEntry_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_StackEntry(__n, align_of::<HAMT_i32_i32_Iterator__StackEntry>())
    }
}

impl __Cr_allocator_LeafNode_ptr_e0ec2 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut KnaMap_i32_i32_4_LeafNode {
        if __n > __Cr_allocator_traits_allocator_LeafNode_ptr_9237b::max_size_allocator_LeafNode_ptr_0(*this) {
            __throw_bad_array_new_length();
        }
        __Cr___libcpp_allocate_LeafNode_ptr___element_count_usize_35_08d6c(
            __n,
            align_of::<*mut KnaMap_i32_i32_4_LeafNode>(),
        )
    }
}

impl __Cr_allocator_TreeNodeBase_ptr_84652 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut KnaMap_i32_i32_4_TreeNodeBase {
        if __n > __Cr_allocator_traits_allocator_TreeNodeBase_ptr_76a17::max_size_allocator_TreeNodeBase_ptr_0(*this) {
            __throw_bad_array_new_length();
        }
        __Cr___libcpp_allocate_TreeNodeBase_ptr___element_count_usize_35_161b3(
            __n,
            align_of::<*mut KnaMap_i32_i32_4_TreeNodeBase>(),
        )
    }
}

impl __Cr_allocator_LeafNode_ptr_d6e66 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut KnaMap_i32_i32_LeafNode {
        if __n > __Cr_allocator_traits_allocator_LeafNode_ptr_82762::max_size_allocator_LeafNode_ptr_0(*this) {
            __throw_bad_array_new_length();
        }
        __Cr___libcpp_allocate_LeafNode_ptr___element_count_usize_35_f6152(
            __n,
            align_of::<*mut KnaMap_i32_i32_LeafNode>(),
        )
    }
}

impl __Cr_allocator_TreeNodeBase_ptr_220a8 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut KnaMap_i32_i32_TreeNodeBase {
        if __n > __Cr_allocator_traits_allocator_TreeNodeBase_ptr_84839::max_size_allocator_TreeNodeBase_ptr_0(*this) {
            __throw_bad_array_new_length();
        }
        __Cr___libcpp_allocate_TreeNodeBase_ptr___element_count_usize_35_27a2c(
            __n,
            align_of::<*mut KnaMap_i32_i32_TreeNodeBase>(),
        )
    }
}

impl __Cr_allocator_LeafNode_ptr_24e06 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut KnaMap_i32_MockNodeInfo_4_LeafNode {
        if __n > __Cr_allocator_traits_allocator_LeafNode_ptr_80c5c::max_size_allocator_LeafNode_ptr_0(*this) {
            __throw_bad_array_new_length();
        }
        __Cr___libcpp_allocate_LeafNode_ptr___element_count_usize_35_28fe3(
            __n,
            align_of::<*mut KnaMap_i32_MockNodeInfo_4_LeafNode>(),
        )
    }
}

impl __Cr_allocator_TreeNodeBase_ptr_832df {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut KnaMap_i32_MockNodeInfo_4_TreeNodeBase {
        if __n > __Cr_allocator_traits_allocator_TreeNodeBase_ptr_7bf7d::max_size_allocator_TreeNodeBase_ptr_0(*this) {
            __throw_bad_array_new_length();
        }
        __Cr___libcpp_allocate_TreeNodeBase_ptr___element_count_usize_35_89ffd(
            __n,
            align_of::<*mut KnaMap_i32_MockNodeInfo_4_TreeNodeBase>(),
        )
    }
}

impl __Cr_allocator_LeafNode_ptr_44096 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut KnaMap_i32_KnaMap_i32_i32_4_4_LeafNode {
        if __n > __Cr_allocator_traits_allocator_LeafNode_ptr_576b8::max_size_allocator_LeafNode_ptr_0(*this) {
            __throw_bad_array_new_length();
        }
        __Cr___libcpp_allocate_LeafNode_ptr___element_count_usize_35_bb612(
            __n,
            align_of::<*mut KnaMap_i32_KnaMap_i32_i32_4_4_LeafNode>(),
        )
    }
}

impl __Cr_allocator_TreeNodeBase_ptr_7697b {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut KnaMap_i32_KnaMap_i32_i32_4_4_TreeNodeBase {
        if __n > __Cr_allocator_traits_allocator_TreeNodeBase_ptr_bae00::max_size_allocator_TreeNodeBase_ptr_0(*this) {
            __throw_bad_array_new_length();
        }
        __Cr___libcpp_allocate_TreeNodeBase_ptr___element_count_usize_35_e3da3(
            __n,
            align_of::<*mut KnaMap_i32_KnaMap_i32_i32_4_4_TreeNodeBase>(),
        )
    }
}

impl __Cr_allocator_LeafNode_ptr_30386 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut KnaMap_u32_MockAvailableExpression_4_LeafNode {
        if __n > __Cr_allocator_traits_allocator_LeafNode_ptr_c3bb9::max_size_allocator_LeafNode_ptr_0(*this) {
            __throw_bad_array_new_length();
        }
        __Cr___libcpp_allocate_LeafNode_ptr___element_count_usize_35_97442(
            __n,
            align_of::<*mut KnaMap_u32_MockAvailableExpression_4_LeafNode>(),
        )
    }
}

impl __Cr_allocator_TreeNodeBase_ptr_0f807 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut KnaMap_u32_MockAvailableExpression_4_TreeNodeBase {
        if __n > __Cr_allocator_traits_allocator_TreeNodeBase_ptr_6f37e::max_size_allocator_TreeNodeBase_ptr_0(*this) {
            __throw_bad_array_new_length();
        }
        __Cr___libcpp_allocate_TreeNodeBase_ptr___element_count_usize_35_37e5f(
            __n,
            align_of::<*mut KnaMap_u32_MockAvailableExpression_4_TreeNodeBase>(),
        )
    }
}

impl allocator_Flag {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut Flag {
        if __n > allocator_traits_allocator_Flag::max_size_allocator_Flag_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_Flag(__n, align_of::<Flag>())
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

impl allocator_InternalFieldData_ptr {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut InternalFieldData {
        if __n > allocator_traits_allocator_InternalFieldData_ptr::max_size_e1ad(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_InternalFieldData_ptr(__n, align_of::<*mut InternalFieldData>())
    }
}

impl allocator_OneByteResource_ptr {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut OneByteResource {
        if __n > allocator_traits_allocator_OneByteResource_ptr::max_size_allocator_OneByteResource_ptr_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_OneByteResource_ptr(__n, align_of::<*mut OneByteResource>())
    }
}

impl allocator_TwoByteResource_ptr {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut TwoByteResource {
        if __n > allocator_traits_allocator_TwoByteResource_ptr::max_size_allocator_TwoByteResource_ptr_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_TwoByteResource_ptr(__n, align_of::<*mut TwoByteResource>())
    }
}

impl allocator_Symbol_ptr {
    #[inline]
    pub unsafe fn __Cr_allocate_usize_04603(this: *mut Self, __n: usize) -> *mut *mut Symbol {
        if __n > allocator_traits_allocator_Symbol_ptr::__Cr_max_size_allocator_Symbol_ptr_0_allocator_Symbol_ptr_ref_385_18f0b(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_Symbol_ptr(__n, align_of::<*mut Symbol>())
    }
}

impl allocator_BreakPoint {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut BreakHandler_BreakPoint {
        if __n > allocator_traits_allocator_BreakPoint::max_size_allocator_BreakPoint_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_BreakPoint(__n, align_of::<BreakHandler_BreakPoint>())
    }
}

impl allocator_BreakpointValues {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut CollectValuesBreakHandler_BreakpointValues {
        if __n > allocator_traits_allocator_BreakpointValues::max_size_allocator_BreakpointValues_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_BreakpointValues(__n, align_of::<CollectValuesBreakHandler_BreakpointValues>())
    }
}

impl allocator_DebugSideTableEntry {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut DebugSideTableEntry {
        if __n > allocator_traits_allocator_DebugSideTableEntry::max_size_allocator_DebugSideTableEntry_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_DebugSideTableEntry(__n, align_of::<DebugSideTableEntry>())
    }
}

impl allocator_AddressType {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut AddressType {
        if __n > allocator_traits_allocator_AddressType::max_size_allocator_AddressType_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_AddressType(__n, align_of::<AddressType>())
    }
}

impl allocator_CompileType {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut CompileType {
        if __n > allocator_traits_allocator_CompileType::max_size_allocator_CompileType_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_CompileType(__n, align_of::<CompileType>())
    }
}

impl allocator_FuzzBinopOp {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut FuzzBinopOp {
        if __n > allocator_traits_allocator_FuzzBinopOp::max_size_allocator_FuzzBinopOp_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_FuzzBinopOp(__n, align_of::<FuzzBinopOp>())
    }
}

impl allocator_FuzzExtMulPairwiseTree {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut FuzzExtMulPairwiseTree {
        if __n > allocator_traits_allocator_FuzzExtMulPairwiseTree::max_size_918d(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_FuzzExtMulPairwiseTree(__n, align_of::<FuzzExtMulPairwiseTree>())
    }
}

impl allocator_GenericKind {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut GenericKind {
        if __n > allocator_traits_allocator_GenericKind::max_size_allocator_GenericKind_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_GenericKind(__n, align_of::<GenericKind>())
    }
}

impl allocator_Nullability {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut Nullability {
        if __n > allocator_traits_allocator_Nullability::max_size_allocator_Nullability_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_Nullability(__n, align_of::<Nullability>())
    }
}

impl allocator_TrapHandlerStyle {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut TrapHandlerStyle {
        if __n > allocator_traits_allocator_TrapHandlerStyle::max_size_allocator_TrapHandlerStyle_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_TrapHandlerStyle(__n, align_of::<TrapHandlerStyle>())
    }
}

impl allocator_WasmCodeRange {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut WasmCodeRange {
        if __n > allocator_traits_allocator_WasmCodeRange::max_size_allocator_WasmCodeRange_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_WasmCodeRange(__n, align_of::<WasmCodeRange>())
    }
}

impl allocator_WasmOpcode {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut WasmOpcode {
        if __n > allocator_traits_allocator_WasmOpcode::max_size_allocator_WasmOpcode_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_WasmOpcode(__n, align_of::<WasmOpcode>())
    }
}

impl allocator_WasmValue {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut WasmValue {
        if __n > allocator_traits_allocator_WasmValue::max_size_allocator_WasmValue_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_WasmValue(__n, align_of::<WasmValue>())
    }
}

impl allocator_FieldType {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut FieldType {
        if __n > allocator_traits_allocator_FieldType::max_size_allocator_FieldType_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_FieldType(__n, align_of::<FieldType>())
    }
}

impl allocator_Module {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut Module {
        if __n > allocator_traits_allocator_Module::max_size_allocator_Module_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_Module(__n, align_of::<Module>())
    }
}

impl allocator_RecursionGroup {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut RecursionGroup {
        if __n > allocator_traits_allocator_RecursionGroup::max_size_allocator_RecursionGroup_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_RecursionGroup(__n, align_of::<RecursionGroup>())
    }
}

impl allocator_SubType {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut SubType {
        if __n > allocator_traits_allocator_SubType::max_size_allocator_SubType_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_SubType(__n, align_of::<SubType>())
    }
}

impl allocator_ValType {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut ValType {
        if __n > allocator_traits_allocator_ValType::max_size_allocator_ValType_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_ValType(__n, align_of::<ValType>())
    }
}

impl allocator_WasmModuleCompiled {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut WasmModuleCompiled {
        if __n > allocator_traits_allocator_WasmModuleCompiled::max_size_allocator_WasmModuleCompiled_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_WasmModuleCompiled(__n, align_of::<WasmModuleCompiled>())
    }
}

impl allocator_WasmModuleDecoded {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut WasmModuleDecoded {
        if __n > allocator_traits_allocator_WasmModuleDecoded::max_size_allocator_WasmModuleDecoded_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_WasmModuleDecoded(__n, align_of::<WasmModuleDecoded>())
    }
}

impl allocator_WasmModuleInstantiated {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut WasmModuleInstantiated {
        if __n > allocator_traits_allocator_WasmModuleInstantiated::max_size_6be5(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_WasmModuleInstantiated(__n, align_of::<WasmModuleInstantiated>())
    }
}

impl __Cr_allocator_Chunk_773b5 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut ChunkSource_Chunk, __n: usize) {
        __Cr___libcpp_deallocate_Chunk_Chunk_ptr___element_count_usize_53_cfa22(
            __p,
            __n,
            align_of::<ChunkSource_Chunk>(),
        );
    }
}

impl __Cr_allocator_AlignedSpace_6a8d4 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut FlagOps_optional_string_AlignedSpace, __n: usize) {
        __Cr___libcpp_deallocate_AlignedSpace_AlignedSpace_ptr___element_count_usize_53_14899(
            __p,
            __n,
            align_of::<FlagOps_optional_string_AlignedSpace>(),
        );
    }
}

impl __Cr_allocator_AlignedSpace_f7226 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut FlagOps_usize_AlignedSpace, __n: usize) {
        __Cr___libcpp_deallocate_AlignedSpace_AlignedSpace_ptr___element_count_usize_53_659de(
            __p,
            __n,
            align_of::<FlagOps_usize_AlignedSpace>(),
        );
    }
}

impl __Cr_allocator_AlignedSpace_a841a {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut FlagOps_bool_AlignedSpace, __n: usize) {
        __Cr___libcpp_deallocate_AlignedSpace_AlignedSpace_ptr___element_count_usize_53_2177f(
            __p,
            __n,
            align_of::<FlagOps_bool_AlignedSpace>(),
        );
    }
}

impl __Cr_allocator_AlignedSpace_3edb0 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut FlagOps_optional_bool_AlignedSpace, __n: usize) {
        __Cr___libcpp_deallocate_AlignedSpace_AlignedSpace_ptr___element_count_usize_53_cdde0(
            __p,
            __n,
            align_of::<FlagOps_optional_bool_AlignedSpace>(),
        );
    }
}

impl __Cr_allocator_AlignedSpace_0f074 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut FlagOps_TimeBudgetType_AlignedSpace, __n: usize) {
        __Cr___libcpp_deallocate_AlignedSpace_AlignedSpace_ptr___element_count_usize_53_e9979(
            __p,
            __n,
            align_of::<FlagOps_TimeBudgetType_AlignedSpace>(),
        );
    }
}

impl __Cr_allocator_AlignedSpace_36c80 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut FlagOps_optional_usize_AlignedSpace, __n: usize) {
        __Cr___libcpp_deallocate_AlignedSpace_AlignedSpace_ptr___element_count_usize_53_3902f(
            __p,
            __n,
            align_of::<FlagOps_optional_usize_AlignedSpace>(),
        );
    }
}

impl __Cr_allocator_AlignedSpace_3cb66 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut FlagOps_string_AlignedSpace, __n: usize) {
        __Cr___libcpp_deallocate_AlignedSpace_AlignedSpace_ptr___element_count_usize_53_dcdc3(
            __p,
            __n,
            align_of::<FlagOps_string_AlignedSpace>(),
        );
    }
}

impl __Cr_allocator_AlignedSpace_0b67f {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut FlagOps_Duration_AlignedSpace, __n: usize) {
        __Cr___libcpp_deallocate_AlignedSpace_AlignedSpace_ptr___element_count_usize_53_402c0(
            __p,
            __n,
            align_of::<FlagOps_Duration_AlignedSpace>(),
        );
    }
}

impl allocator_GenerationLimit {
    #[inline]
    pub unsafe fn deallocate(
        this: *mut Self,
        __p: *mut Heap_GenerationSizesFromHeapSize_Test_TestBody_GenerationLimit,
        __n: usize,
    ) {
        __libcpp_deallocate_GenerationLimit(
            __p,
            __n,
            align_of::<Heap_GenerationSizesFromHeapSize_Test_TestBody_GenerationLimit>(),
        );
    }
}

impl __Cr_allocator_Value_56af6 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut Value, __n: usize) {
        __Cr___libcpp_deallocate_Value_Value_ptr___element_count_usize_53_0f3b2(__p, __n, align_of::<Value>());
    }
}

impl allocator_LastEdgeAndCounter {
    #[inline]
    pub unsafe fn deallocate(
        this: *mut Self,
        __p: *mut RegexpDFA_FindPathWithinLengthDFS_LastEdgeAndCounter,
        __n: usize,
    ) {
        __libcpp_deallocate_LastEdgeAndCounter(
            __p,
            __n,
            align_of::<RegexpDFA_FindPathWithinLengthDFS_LastEdgeAndCounter>(),
        );
    }
}

impl allocator_OldLimit {
    #[inline]
    pub unsafe fn deallocate(
        this: *mut Self,
        __p: *mut HeapTest_ExpectedGenerationLimitsForPhysicalMemory_Test_TestBody_OldLimit,
        __n: usize,
    ) {
        __libcpp_deallocate_OldLimit(
            __p,
            __n,
            align_of::<HeapTest_ExpectedGenerationLimitsForPhysicalMemory_Test_TestBody_OldLimit>(),
        );
    }
}

impl __Cr_allocator_TestCase_f53b5 {
    #[inline]
    pub unsafe fn deallocate(
        this: *mut Self,
        __p: *mut EncodeDecodeString8Test_ErrorCases_Test_TestBody_TestCase,
        __n: usize,
    ) {
        __Cr___libcpp_deallocate_TestCase_TestCase_ptr___element_count_usize_53_d0928(
            __p,
            __n,
            align_of::<EncodeDecodeString8Test_ErrorCases_Test_TestBody_TestCase>(),
        );
    }
}

impl __Cr_allocator_TestCase_db987 {
    #[inline]
    pub unsafe fn deallocate(
        this: *mut Self,
        __p: *mut EncodeDecodeBinaryTest_ErrorCases_Test_TestBody_TestCase,
        __n: usize,
    ) {
        __Cr___libcpp_deallocate_TestCase_TestCase_ptr___element_count_usize_53_09b4d(
            __p,
            __n,
            align_of::<EncodeDecodeBinaryTest_ErrorCases_Test_TestBody_TestCase>(),
        );
    }
}

impl __Cr_allocator_TestCase_207b2 {
    #[inline]
    pub unsafe fn deallocate(
        this: *mut Self,
        __p: *mut EncodeDecodeInt32Test_DecodeErrorCases_Test_TestBody_TestCase,
        __n: usize,
    ) {
        __Cr___libcpp_deallocate_TestCase_TestCase_ptr___element_count_usize_53_7236b(
            __p,
            __n,
            align_of::<EncodeDecodeInt32Test_DecodeErrorCases_Test_TestBody_TestCase>(),
        );
    }
}

impl __Cr_allocator_TestCase_d66e8 {
    #[inline]
    pub unsafe fn deallocate(
        this: *mut Self,
        __p: *mut EncodeDecodeString16Test_ErrorCases_Test_TestBody_TestCase,
        __n: usize,
    ) {
        __Cr___libcpp_deallocate_TestCase_TestCase_ptr___element_count_usize_53_d6323(
            __p,
            __n,
            align_of::<EncodeDecodeString16Test_ErrorCases_Test_TestBody_TestCase>(),
        );
    }
}

impl __Cr_allocator_Wrapped_828e5 {
    #[inline]
    pub unsafe fn deallocate(
        this: *mut Self,
        __p: *mut StrongRootAllocatorTest_StructNotRetained_Test_TestBody_Wrapped,
        __n: usize,
    ) {
        __Cr___libcpp_deallocate_Wrapped_Wrapped_ptr___element_count_usize_53_0a9e5(
            __p,
            __n,
            align_of::<StrongRootAllocatorTest_StructNotRetained_Test_TestBody_Wrapped>(),
        );
    }
}

impl __Cr_allocator_Wrapped_b1da8 {
    #[inline]
    pub unsafe fn deallocate(
        this: *mut Self,
        __p: *mut StrongRootAllocatorTest_VectorOfStructNotRetained_Test_TestBody_Wrapped,
        __n: usize,
    ) {
        __Cr___libcpp_deallocate_Wrapped_Wrapped_ptr___element_count_usize_53_0eb88(
            __p,
            __n,
            align_of::<StrongRootAllocatorTest_VectorOfStructNotRetained_Test_TestBody_Wrapped>(),
        );
    }
}

impl allocator_YoungLimit {
    #[inline]
    pub unsafe fn deallocate(
        this: *mut Self,
        __p: *mut HeapTest_ExpectedGenerationLimitsForPhysicalMemory_Test_TestBody_YoungLimit,
        __n: usize,
    ) {
        __libcpp_deallocate_YoungLimit(
            __p,
            __n,
            align_of::<HeapTest_ExpectedGenerationLimitsForPhysicalMemory_Test_TestBody_YoungLimit>(),
        );
    }
}

impl allocator_AnyInvocable_fn {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut absl_AnyInvocable_fn_1c00c, __n: usize) {
        __libcpp_deallocate_AnyInvocable_fn(__p, __n, align_of::<absl_AnyInvocable_fn_1c00c>());
    }
}

impl allocator_UnrecognizedFlag {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut UnrecognizedFlag, __n: usize) {
        __libcpp_deallocate_UnrecognizedFlag(__p, __n, align_of::<UnrecognizedFlag>());
    }
}

impl allocator_AlignedType_1 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut AlignedType_1, __n: usize) {
        __libcpp_deallocate_AlignedType_1(__p, __n, align_of::<AlignedType_1>());
    }
}

impl allocator_AlignedType_2 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut AlignedType_2, __n: usize) {
        __libcpp_deallocate_AlignedType_2(__p, __n, align_of::<AlignedType_2>());
    }
}

impl allocator_const_string_ptr {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *const string, __n: usize) {
        __libcpp_deallocate_const_string_ptr(__p, __n, align_of::<*const string>());
    }
}

impl allocator_504b {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *const MatcherDescriberInterface, __n: usize) {
        __libcpp_deallocate_b71a(__p, __n, align_of::<*const MatcherDescriberInterface>());
    }
}

impl allocator_const_TestInfo_ptr {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *const TestInfo, __n: usize) {
        __libcpp_deallocate_const_TestInfo_ptr(__p, __n, align_of::<*const TestInfo>());
    }
}

impl allocator_894b {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *const SnapshotSourceScopeData, __n: usize) {
        __libcpp_deallocate_e2ba(__p, __n, align_of::<*const SnapshotSourceScopeData>());
    }
}

impl allocator_const_HeapGraphEdge_ptr {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *const HeapGraphEdge, __n: usize) {
        __libcpp_deallocate_const_HeapGraphEdge_ptr(__p, __n, align_of::<*const HeapGraphEdge>());
    }
}

impl allocator_const_Operator_ptr {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *const Operator, __n: usize) {
        __libcpp_deallocate_const_Operator_ptr(__p, __n, align_of::<*const Operator>());
    }
}

impl allocator_const_SubType_ptr {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *const SubType, __n: usize) {
        __libcpp_deallocate_const_SubType_ptr(__p, __n, align_of::<*const SubType>());
    }
}

impl allocator_Block {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut Block, __n: usize) {
        __libcpp_deallocate_Block(__p, __n, align_of::<Block>());
    }
}

impl allocator_Allocation {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut TestAllocationSampler_Allocation, __n: usize) {
        __libcpp_deallocate_Allocation(__p, __n, align_of::<TestAllocationSampler_Allocation>());
    }
}

impl allocator_375c {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut BasicCrossThreadPersistent_GCed_69a7, __n: usize) {
        __libcpp_deallocate_f527(__p, __n, align_of::<BasicCrossThreadPersistent_GCed_69a7>());
    }
}

impl allocator_3db1 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut BasicCrossThreadPersistent_GCed_e4e9, __n: usize) {
        __libcpp_deallocate_d755(__p, __n, align_of::<BasicCrossThreadPersistent_GCed_e4e9>());
    }
}

impl allocator_cf8a {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut BasicMember_GCed_50b4, __n: usize) {
        __libcpp_deallocate_7528(__p, __n, align_of::<BasicMember_GCed_50b4>());
    }
}

impl allocator_ce71 {
    #[inline]
    pub unsafe fn deallocate(
        this: *mut Self,
        __p: *mut internal_BasicPersistent_GCed_StrongPersistentPolicy_cfae4,
        __n: usize,
    ) {
        __libcpp_deallocate_a5f5(__p, __n, align_of::<internal_BasicPersistent_GCed_StrongPersistentPolicy_cfae4>());
    }
}

impl allocator_75ea {
    #[inline]
    pub unsafe fn deallocate(
        this: *mut Self,
        __p: *mut internal_BasicPersistent_GCed_WeakPersistentPolicy_648e9,
        __n: usize,
    ) {
        __libcpp_deallocate_6ea0(__p, __n, align_of::<internal_BasicPersistent_GCed_WeakPersistentPolicy_648e9>());
    }
}

impl allocator_e21a {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut BasicPersistent_GCed_131072_161b, __n: usize) {
        __libcpp_deallocate_fff6(__p, __n, align_of::<BasicPersistent_GCed_131072_161b>());
    }
}

impl allocator_8671 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut BasicPersistent_GCed_240_StrongPersistentPolicy, __n: usize) {
        __libcpp_deallocate_72f1(__p, __n, align_of::<BasicPersistent_GCed_240_StrongPersistentPolicy>());
    }
}

impl allocator_9b88 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut BasicPersistent_GCed_8_StrongPersistentPolicy, __n: usize) {
        __libcpp_deallocate_32bc(__p, __n, align_of::<BasicPersistent_GCed_8_StrongPersistentPolicy>());
    }
}

impl allocator_77ff {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut BasicPersistent_EphemeronKey_9f7d, __n: usize) {
        __libcpp_deallocate_494d(__p, __n, align_of::<BasicPersistent_EphemeronKey_9f7d>());
    }
}

impl allocator_HeapObjectHeader_ptr {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *mut HeapObjectHeader, __n: usize) {
        __libcpp_deallocate_HeapObjectHeader_ptr(__p, __n, align_of::<*mut HeapObjectHeader>());
    }
}

impl allocator_CopyableAny {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut CopyableAny, __n: usize) {
        __libcpp_deallocate_CopyableAny(__p, __n, align_of::<CopyableAny>());
    }
}

impl allocator_DictionaryEntry_string {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut DictionaryEntry_string, __n: usize) {
        __libcpp_deallocate_DictionaryEntry_string(__p, __n, align_of::<DictionaryEntry_string>());
    }
}

impl allocator_DictionaryEntry_vector_i32 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut DictionaryEntry_vector_i32, __n: usize) {
        __libcpp_deallocate_DictionaryEntry_vector_i32(__p, __n, align_of::<DictionaryEntry_vector_i32>());
    }
}

impl allocator_DictionaryEntry_vector_u8 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut DictionaryEntry_vector_u8, __n: usize) {
        __libcpp_deallocate_DictionaryEntry_vector_u8(__p, __n, align_of::<DictionaryEntry_vector_u8>());
    }
}

impl allocator_DictionaryEntry_vector_u16 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut DictionaryEntry_vector_u16, __n: usize) {
        __libcpp_deallocate_DictionaryEntry_vector_u16(__p, __n, align_of::<DictionaryEntry_vector_u16>());
    }
}

impl allocator_ElementOfImplCorpusType {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut ElementOfImplCorpusType, __n: usize) {
        __libcpp_deallocate_ElementOfImplCorpusType(__p, __n, align_of::<ElementOfImplCorpusType>());
    }
}

impl allocator_FilePathAndData {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut FilePathAndData, __n: usize) {
        __libcpp_deallocate_FilePathAndData(__p, __n, align_of::<FilePathAndData>());
    }
}

impl allocator_FuzzTest_ptr {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *mut FuzzTest, __n: usize) {
        __libcpp_deallocate_FuzzTest_ptr(__p, __n, align_of::<*mut FuzzTest>());
    }
}

impl allocator_FuzzTest {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut FuzzTest, __n: usize) {
        __libcpp_deallocate_FuzzTest(__p, __n, align_of::<FuzzTest>());
    }
}

impl allocator_Input_ptr {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *mut FuzzTestFuzzerImpl_Input, __n: usize) {
        __libcpp_deallocate_Input_ptr(__p, __n, align_of::<*mut FuzzTestFuzzerImpl_Input>());
    }
}

impl allocator_Input {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut FuzzTestFuzzerImpl_Input, __n: usize) {
        __libcpp_deallocate_Input(__p, __n, align_of::<FuzzTestFuzzerImpl_Input>());
    }
}

impl allocator_Edge {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut RegexpDFA_Edge, __n: usize) {
        __libcpp_deallocate_Edge(__p, __n, align_of::<RegexpDFA_Edge>());
    }
}

impl allocator_StateTransition {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut RegexpDFA_State_StateTransition, __n: usize) {
        __libcpp_deallocate_StateTransition(__p, __n, align_of::<RegexpDFA_State_StateTransition>());
    }
}

impl __Cr_allocator_State_8f3d0 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut RegexpDFA_State, __n: usize) {
        __libcpp_deallocate_State(__p, __n, align_of::<RegexpDFA_State>());
    }
}

impl allocator_ASTNode_ptr {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *mut ASTNode, __n: usize) {
        __libcpp_deallocate_ASTNode_ptr(__p, __n, align_of::<*mut ASTNode>());
    }
}

impl allocator_ASTNode {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut ASTNode, __n: usize) {
        __libcpp_deallocate_ASTNode(__p, __n, align_of::<ASTNode>());
    }
}

impl allocator_IRObject {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut IRObject, __n: usize) {
        __libcpp_deallocate_IRObject(__p, __n, align_of::<IRObject>());
    }
}

impl allocator_State_ptr_ptr {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *mut *mut DFA_State, __n: usize) {
        __libcpp_deallocate_State_ptr_ptr(__p, __n, align_of::<*mut *mut DFA_State>());
    }
}

impl allocator_State_ptr {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *mut DFA_State, __n: usize) {
        __libcpp_deallocate_State_ptr(__p, __n, align_of::<*mut DFA_State>());
    }
}

impl allocator_Frame {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut Frame, __n: usize) {
        __libcpp_deallocate_Frame(__p, __n, align_of::<Frame>());
    }
}

impl allocator_InstCond {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut InstCond, __n: usize) {
        __libcpp_deallocate_InstCond(__p, __n, align_of::<InstCond>());
    }
}

impl allocator_Job {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut Job, __n: usize) {
        __libcpp_deallocate_Job(__p, __n, align_of::<Job>());
    }
}

impl allocator_AddState {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut NFA_AddState, __n: usize) {
        __libcpp_deallocate_AddState(__p, __n, align_of::<NFA_AddState>());
    }
}

impl allocator_Thread_ptr {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *mut NFA_Thread, __n: usize) {
        __libcpp_deallocate_Thread_ptr(__p, __n, align_of::<*mut NFA_Thread>());
    }
}

impl allocator_Thread {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut NFA_Thread, __n: usize) {
        __libcpp_deallocate_Thread(__p, __n, align_of::<NFA_Thread>());
    }
}

impl allocator_Prefilter_ptr {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *mut Prefilter, __n: usize) {
        __libcpp_deallocate_Prefilter_ptr(__p, __n, align_of::<*mut Prefilter>());
    }
}

impl allocator_Entry {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut PrefilterTree_Entry, __n: usize) {
        __libcpp_deallocate_Entry(__p, __n, align_of::<PrefilterTree_Entry>());
    }
}

impl allocator_Inst {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut Prog_Inst, __n: usize) {
        __libcpp_deallocate_Inst(__p, __n, align_of::<Prog_Inst>());
    }
}

impl allocator_RE2_ptr {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *mut RE2, __n: usize) {
        __libcpp_deallocate_RE2_ptr(__p, __n, align_of::<*mut RE2>());
    }
}

impl allocator_Regexp_ptr {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *mut Regexp, __n: usize) {
        __libcpp_deallocate_Regexp_ptr(__p, __n, align_of::<*mut Regexp>());
    }
}

impl allocator_RuneRange {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut RuneRange, __n: usize) {
        __libcpp_deallocate_RuneRange(__p, __n, align_of::<RuneRange>());
    }
}

impl __Cr_allocator_IndexValue_31d6c {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut SparseArray_i32_IndexValue, __n: usize) {
        __Cr___libcpp_deallocate_IndexValue_IndexValue_ptr___element_count_usize_53_f9cd2(
            __p,
            __n,
            align_of::<SparseArray_i32_IndexValue>(),
        );
    }
}

impl __Cr_allocator_IndexValue_47070 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut SparseArray_Thread_ptr_IndexValue, __n: usize) {
        __Cr___libcpp_deallocate_IndexValue_IndexValue_ptr___element_count_usize_53_2bb9d(
            __p,
            __n,
            align_of::<SparseArray_Thread_ptr_IndexValue>(),
        );
    }
}

impl allocator_Splice {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut Splice, __n: usize) {
        __libcpp_deallocate_Splice(__p, __n, align_of::<Splice>());
    }
}

impl allocator_WalkState_bool_ptr {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *mut WalkState_bool, __n: usize) {
        __libcpp_deallocate_WalkState_bool_ptr(__p, __n, align_of::<*mut WalkState_bool>());
    }
}

impl allocator_WalkState_bool {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut WalkState_bool, __n: usize) {
        __libcpp_deallocate_WalkState_bool(__p, __n, align_of::<WalkState_bool>());
    }
}

impl allocator_WalkState_i32_ptr {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *mut WalkState_i32, __n: usize) {
        __libcpp_deallocate_WalkState_i32_ptr(__p, __n, align_of::<*mut WalkState_i32>());
    }
}

impl allocator_WalkState_i32 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut WalkState_i32, __n: usize) {
        __libcpp_deallocate_WalkState_i32(__p, __n, align_of::<WalkState_i32>());
    }
}

impl allocator_WalkState_Frag_ptr {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *mut WalkState_Frag, __n: usize) {
        __libcpp_deallocate_WalkState_Frag_ptr(__p, __n, align_of::<*mut WalkState_Frag>());
    }
}

impl allocator_WalkState_Frag {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut WalkState_Frag, __n: usize) {
        __libcpp_deallocate_WalkState_Frag(__p, __n, align_of::<WalkState_Frag>());
    }
}

impl allocator_WalkState_Info_ptr_ptr {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *mut WalkState_Info_ptr, __n: usize) {
        __libcpp_deallocate_WalkState_Info_ptr_ptr(__p, __n, align_of::<*mut WalkState_Info_ptr>());
    }
}

impl allocator_WalkState_Info_ptr {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut WalkState_Info_ptr, __n: usize) {
        __libcpp_deallocate_WalkState_Info_ptr(__p, __n, align_of::<WalkState_Info_ptr>());
    }
}

impl allocator_WalkState_Regexp_ptr_ptr {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *mut WalkState_Regexp_ptr, __n: usize) {
        __libcpp_deallocate_WalkState_Regexp_ptr_ptr(__p, __n, align_of::<*mut WalkState_Regexp_ptr>());
    }
}

impl allocator_WalkState_Regexp_ptr {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut WalkState_Regexp_ptr, __n: usize) {
        __libcpp_deallocate_WalkState_Regexp_ptr(__p, __n, align_of::<WalkState_Regexp_ptr>());
    }
}

impl allocator_i8 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut i8, __n: usize) {
        __libcpp_deallocate_i8(__p, __n, align_of::<i8>());
    }
}

impl allocator_3ee4 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __hash_node_const_i8_ptr_void_ptr, __n: usize) {
        __libcpp_deallocate_efa9(__p, __n, align_of::<__hash_node_const_i8_ptr_void_ptr>());
    }
}

impl allocator_c995 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __hash_node_const_HeapEntry_ptr_void_ptr, __n: usize) {
        __libcpp_deallocate_d249(__p, __n, align_of::<__hash_node_const_HeapEntry_ptr_void_ptr>());
    }
}

impl allocator_5354 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __hash_node_e83b, __n: usize) {
        __libcpp_deallocate_cde4(__p, __n, align_of::<__hash_node_e83b>());
    }
}

impl allocator_1011 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __hash_node_55b8, __n: usize) {
        __libcpp_deallocate_1b2f(__p, __n, align_of::<__hash_node_55b8>());
    }
}

impl allocator_9b15 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __hash_node_3016, __n: usize) {
        __libcpp_deallocate_d6b3(__p, __n, align_of::<__hash_node_3016>());
    }
}

impl allocator_ac17 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __hash_node_85c7, __n: usize) {
        __libcpp_deallocate_e7b9(__p, __n, align_of::<__hash_node_85c7>());
    }
}

impl allocator_5241 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __hash_node_InlineCacheState_void_ptr, __n: usize) {
        __libcpp_deallocate_97ef(__p, __n, align_of::<__hash_node_InlineCacheState_void_ptr>());
    }
}

impl allocator___hash_node_OpIndex_void_ptr {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __hash_node_OpIndex_void_ptr, __n: usize) {
        __libcpp_deallocate___hash_node_OpIndex_void_ptr(__p, __n, align_of::<__hash_node_OpIndex_void_ptr>());
    }
}

impl allocator___hash_node_NodeType_void_ptr {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __hash_node_NodeType_void_ptr, __n: usize) {
        __libcpp_deallocate___hash_node_NodeType_void_ptr(__p, __n, align_of::<__hash_node_NodeType_void_ptr>());
    }
}

impl allocator_bf54 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __Cr___hash_node_MockJobHandle_ptr_void_ptr_7525d, __n: usize) {
        __libcpp_deallocate_55c2(__p, __n, align_of::<__Cr___hash_node_MockJobHandle_ptr_void_ptr_7525d>());
    }
}

impl allocator_e69c {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __Cr___hash_node_MockJobHandle_ptr_void_ptr_c3294, __n: usize) {
        __libcpp_deallocate_b341(__p, __n, align_of::<__Cr___hash_node_MockJobHandle_ptr_void_ptr_c3294>());
    }
}

impl allocator_29d9 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __hash_node_CanonicalTypeIndex_void_ptr, __n: usize) {
        __libcpp_deallocate_394a(__p, __n, align_of::<__hash_node_CanonicalTypeIndex_void_ptr>());
    }
}

impl allocator_af58 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *mut __hash_node_base_a077, __n: usize) {
        __libcpp_deallocate_1933(__p, __n, align_of::<*mut __hash_node_base_a077>());
    }
}

impl allocator_887d {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *mut __hash_node_base_f664, __n: usize) {
        __libcpp_deallocate_9088(__p, __n, align_of::<*mut __hash_node_base_f664>());
    }
}

impl allocator_aecf {
    #[inline]
    pub unsafe fn __Cr_deallocate___hash_node_base_5ed9_ptr_ptr_usize_24873(
        this: *mut Self,
        __p: *mut *mut __hash_node_base_5ed9,
        __n: usize,
    ) {
        __libcpp_deallocate_d846(__p, __n, align_of::<*mut __hash_node_base_5ed9>());
    }
}

impl allocator_7444 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *mut __hash_node_base_ff68, __n: usize) {
        __libcpp_deallocate_4aad(__p, __n, align_of::<*mut __hash_node_base_ff68>());
    }
}

impl allocator_f83b {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *mut __hash_node_base_1b82, __n: usize) {
        __libcpp_deallocate_34bc(__p, __n, align_of::<*mut __hash_node_base_1b82>());
    }
}

impl allocator_1172 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *mut __hash_node_base_0efd, __n: usize) {
        __libcpp_deallocate_16eb(__p, __n, align_of::<*mut __hash_node_base_0efd>());
    }
}

impl allocator_9eac {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *mut __hash_node_base_6bce, __n: usize) {
        __libcpp_deallocate_1924(__p, __n, align_of::<*mut __hash_node_base_6bce>());
    }
}

impl allocator_ddbe {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *mut __hash_node_base_5825, __n: usize) {
        __libcpp_deallocate_09ed(__p, __n, align_of::<*mut __hash_node_base_5825>());
    }
}

impl allocator_69e3 {
    #[inline]
    pub unsafe fn deallocate(
        this: *mut Self,
        __p: *mut *mut __hash_node_base___hash_node_OpIndex_void_ptr_ptr,
        __n: usize,
    ) {
        __libcpp_deallocate_34f2(__p, __n, align_of::<*mut __hash_node_base___hash_node_OpIndex_void_ptr_ptr>());
    }
}

impl allocator_f4dd {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *mut __hash_node_base_4205, __n: usize) {
        __libcpp_deallocate_62e2(__p, __n, align_of::<*mut __hash_node_base_4205>());
    }
}

impl allocator_951f {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *mut __hash_node_base_b491, __n: usize) {
        __libcpp_deallocate_bfc0(__p, __n, align_of::<*mut __hash_node_base_b491>());
    }
}

impl allocator_63ff {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *mut __hash_node_base_8d7a, __n: usize) {
        __libcpp_deallocate_ee19(__p, __n, align_of::<*mut __hash_node_base_8d7a>());
    }
}

impl allocator_02e1 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *mut __hash_node_base_f396, __n: usize) {
        __libcpp_deallocate_4482(__p, __n, align_of::<*mut __hash_node_base_f396>());
    }
}

impl allocator___list_node_CopyableAny_void_ptr {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __list_node_CopyableAny_void_ptr, __n: usize) {
        __libcpp_deallocate___list_node_CopyableAny_void_ptr(__p, __n, align_of::<__list_node_CopyableAny_void_ptr>());
    }
}

impl allocator_dd0b {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __list_node_ElementOfImplCorpusType_void_ptr, __n: usize) {
        __libcpp_deallocate_d527(__p, __n, align_of::<__list_node_ElementOfImplCorpusType_void_ptr>());
    }
}

impl allocator___list_node_i32_void_ptr {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __list_node_i32_void_ptr, __n: usize) {
        __libcpp_deallocate___list_node_i32_void_ptr(__p, __n, align_of::<__list_node_i32_void_ptr>());
    }
}

impl allocator_5206 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __list_node_261e, __n: usize) {
        __libcpp_deallocate_8a40(__p, __n, align_of::<__list_node_261e>());
    }
}

impl allocator___list_node_tuple_i8_void_ptr {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __list_node_tuple_i8_void_ptr, __n: usize) {
        __libcpp_deallocate___list_node_tuple_i8_void_ptr(__p, __n, align_of::<__list_node_tuple_i8_void_ptr>());
    }
}

impl allocator_2903 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __list_node_6b16, __n: usize) {
        __libcpp_deallocate_54fb(__p, __n, align_of::<__list_node_6b16>());
    }
}

impl allocator_6b8a {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __list_node_ba5d, __n: usize) {
        __libcpp_deallocate_0192(__p, __n, align_of::<__list_node_ba5d>());
    }
}

impl allocator_92fa {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __list_node_4eab, __n: usize) {
        __libcpp_deallocate_540a(__p, __n, align_of::<__list_node_4eab>());
    }
}

impl allocator_bf8c {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __list_node_df83, __n: usize) {
        __libcpp_deallocate_8fd3(__p, __n, align_of::<__list_node_df83>());
    }
}

impl allocator_822b {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __list_node_3af6, __n: usize) {
        __libcpp_deallocate_7214(__p, __n, align_of::<__list_node_3af6>());
    }
}

impl allocator_0b87 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __list_node_3656, __n: usize) {
        __libcpp_deallocate_6b69(__p, __n, align_of::<__list_node_3656>());
    }
}

impl allocator_5221 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __list_node_ff9f, __n: usize) {
        __libcpp_deallocate_fe57(__p, __n, align_of::<__list_node_ff9f>());
    }
}

impl allocator_6304 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __list_node_6e62, __n: usize) {
        __libcpp_deallocate_5926(__p, __n, align_of::<__list_node_6e62>());
    }
}

impl allocator_2d38 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __list_node_a585, __n: usize) {
        __libcpp_deallocate_c94c(__p, __n, align_of::<__list_node_a585>());
    }
}

impl allocator_514c {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __list_node_cdb3, __n: usize) {
        __libcpp_deallocate_e681(__p, __n, align_of::<__list_node_cdb3>());
    }
}

impl allocator___list_node_usize_void_ptr {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __list_node_usize_void_ptr, __n: usize) {
        __libcpp_deallocate___list_node_usize_void_ptr(__p, __n, align_of::<__list_node_usize_void_ptr>());
    }
}

impl allocator_750f {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __list_node_JumpTablePatcher_void_ptr, __n: usize) {
        __libcpp_deallocate_444f(__p, __n, align_of::<__list_node_JumpTablePatcher_void_ptr>());
    }
}

impl allocator_be29 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __list_node_JumpTableRunner_void_ptr, __n: usize) {
        __libcpp_deallocate_ffe9(__p, __n, align_of::<__list_node_JumpTableRunner_void_ptr>());
    }
}

impl allocator_8b79 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __list_node_ThreadWithNewIsolate_void_ptr, __n: usize) {
        __libcpp_deallocate_5f12(__p, __n, align_of::<__list_node_ThreadWithNewIsolate_void_ptr>());
    }
}

impl allocator_5460 {
    #[inline]
    pub unsafe fn deallocate(
        this: *mut Self,
        __p: *mut __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_c877b,
        __n: usize,
    ) {
        __libcpp_deallocate_f87e(__p, __n, align_of::<__Cr___shared_ptr_emplace_Lambda_allocator_Lambda_c877b>());
    }
}

impl allocator_9aa3 {
    #[inline]
    pub unsafe fn deallocate(
        this: *mut Self,
        __p: *mut __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_455e2,
        __n: usize,
    ) {
        __libcpp_deallocate_53fb(__p, __n, align_of::<__Cr___shared_ptr_emplace_Lambda_allocator_Lambda_455e2>());
    }
}

impl allocator_2638 {
    #[inline]
    pub unsafe fn deallocate(
        this: *mut Self,
        __p: *mut __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_87178,
        __n: usize,
    ) {
        __libcpp_deallocate_9118(__p, __n, align_of::<__Cr___shared_ptr_emplace_Lambda_allocator_Lambda_87178>());
    }
}

impl allocator_9c8f {
    #[inline]
    pub unsafe fn deallocate(
        this: *mut Self,
        __p: *mut __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_106fe,
        __n: usize,
    ) {
        __libcpp_deallocate_32b3(__p, __n, align_of::<__Cr___shared_ptr_emplace_Lambda_allocator_Lambda_106fe>());
    }
}

impl allocator_d865 {
    #[inline]
    pub unsafe fn deallocate(
        this: *mut Self,
        __p: *mut __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_475dc,
        __n: usize,
    ) {
        __libcpp_deallocate_f2ee(__p, __n, align_of::<__Cr___shared_ptr_emplace_Lambda_allocator_Lambda_475dc>());
    }
}

impl allocator_af17 {
    #[inline]
    pub unsafe fn deallocate(
        this: *mut Self,
        __p: *mut __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_092f9,
        __n: usize,
    ) {
        __libcpp_deallocate_acf1(__p, __n, align_of::<__Cr___shared_ptr_emplace_Lambda_allocator_Lambda_092f9>());
    }
}

impl allocator_f0f8 {
    #[inline]
    pub unsafe fn deallocate(
        this: *mut Self,
        __p: *mut __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_d1715,
        __n: usize,
    ) {
        __libcpp_deallocate_18ad(__p, __n, align_of::<__Cr___shared_ptr_emplace_Lambda_allocator_Lambda_d1715>());
    }
}

impl allocator_2d86 {
    #[inline]
    pub unsafe fn deallocate(
        this: *mut Self,
        __p: *mut __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_b77b0,
        __n: usize,
    ) {
        __libcpp_deallocate_a34c(__p, __n, align_of::<__Cr___shared_ptr_emplace_Lambda_allocator_Lambda_b77b0>());
    }
}

impl allocator_df2f {
    #[inline]
    pub unsafe fn deallocate(
        this: *mut Self,
        __p: *mut __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_b3e3c,
        __n: usize,
    ) {
        __libcpp_deallocate_18cf(__p, __n, align_of::<__Cr___shared_ptr_emplace_Lambda_allocator_Lambda_b3e3c>());
    }
}

impl allocator_d2f0 {
    #[inline]
    pub unsafe fn deallocate(
        this: *mut Self,
        __p: *mut __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_b9779,
        __n: usize,
    ) {
        __libcpp_deallocate_59f3(__p, __n, align_of::<__Cr___shared_ptr_emplace_Lambda_allocator_Lambda_b9779>());
    }
}

impl allocator_2245 {
    #[inline]
    pub unsafe fn deallocate(
        this: *mut Self,
        __p: *mut __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_77ca7,
        __n: usize,
    ) {
        __libcpp_deallocate_80a1(__p, __n, align_of::<__Cr___shared_ptr_emplace_Lambda_allocator_Lambda_77ca7>());
    }
}

impl allocator_3b40 {
    #[inline]
    pub unsafe fn deallocate(
        this: *mut Self,
        __p: *mut __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_3f7df,
        __n: usize,
    ) {
        __libcpp_deallocate_30d1(__p, __n, align_of::<__Cr___shared_ptr_emplace_Lambda_allocator_Lambda_3f7df>());
    }
}

impl allocator_1d39 {
    #[inline]
    pub unsafe fn deallocate(
        this: *mut Self,
        __p: *mut __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_494bd,
        __n: usize,
    ) {
        __libcpp_deallocate_4549(__p, __n, align_of::<__Cr___shared_ptr_emplace_Lambda_allocator_Lambda_494bd>());
    }
}

impl allocator_a283 {
    #[inline]
    pub unsafe fn deallocate(
        this: *mut Self,
        __p: *mut __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_d4004,
        __n: usize,
    ) {
        __libcpp_deallocate_89c5(__p, __n, align_of::<__Cr___shared_ptr_emplace_Lambda_allocator_Lambda_d4004>());
    }
}

impl allocator_17cc {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __shared_ptr_emplace_tuple_bool_bool_299d, __n: usize) {
        __libcpp_deallocate_ddc1(__p, __n, align_of::<__shared_ptr_emplace_tuple_bool_bool_299d>());
    }
}

impl allocator_208e {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __shared_ptr_emplace_1b76, __n: usize) {
        __libcpp_deallocate_2f2b(__p, __n, align_of::<__shared_ptr_emplace_1b76>());
    }
}

impl allocator_baf7 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __shared_ptr_emplace_b5db, __n: usize) {
        __libcpp_deallocate_f94c(__p, __n, align_of::<__shared_ptr_emplace_b5db>());
    }
}

impl allocator_c6eb {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __shared_ptr_emplace_4d27, __n: usize) {
        __libcpp_deallocate_4b5f(__p, __n, align_of::<__shared_ptr_emplace_4d27>());
    }
}

impl allocator_be62 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __shared_ptr_emplace_8bbb, __n: usize) {
        __libcpp_deallocate_b255(__p, __n, align_of::<__shared_ptr_emplace_8bbb>());
    }
}

impl allocator_0c7a {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __shared_ptr_emplace_f34a, __n: usize) {
        __libcpp_deallocate_f11a(__p, __n, align_of::<__shared_ptr_emplace_f34a>());
    }
}

impl allocator_4abd {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __shared_ptr_emplace_33cf, __n: usize) {
        __libcpp_deallocate_90c9(__p, __n, align_of::<__shared_ptr_emplace_33cf>());
    }
}

impl allocator_6aba {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __shared_ptr_emplace_9193, __n: usize) {
        __libcpp_deallocate_0d46(__p, __n, align_of::<__shared_ptr_emplace_9193>());
    }
}

impl allocator_046f {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __shared_ptr_emplace_OnceAction_fn_61c0, __n: usize) {
        __libcpp_deallocate_6ca6(__p, __n, align_of::<__shared_ptr_emplace_OnceAction_fn_61c0>());
    }
}

impl allocator_6132 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __shared_ptr_emplace_OnceAction_fn_3e31, __n: usize) {
        __libcpp_deallocate_0bcb(__p, __n, align_of::<__shared_ptr_emplace_OnceAction_fn_3e31>());
    }
}

impl allocator_eeef {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __shared_ptr_emplace_OnceAction_fn_6654, __n: usize) {
        __libcpp_deallocate_3534(__p, __n, align_of::<__shared_ptr_emplace_OnceAction_fn_6654>());
    }
}

impl allocator_1ae5 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __shared_ptr_emplace_OnceAction_fn_e0c9, __n: usize) {
        __libcpp_deallocate_d414(__p, __n, align_of::<__shared_ptr_emplace_OnceAction_fn_e0c9>());
    }
}

impl allocator_7986 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __shared_ptr_emplace_88de, __n: usize) {
        __libcpp_deallocate_8fe7(__p, __n, align_of::<__shared_ptr_emplace_88de>());
    }
}

impl allocator_641b {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __shared_ptr_emplace_OnceAction_fn_1cdc, __n: usize) {
        __libcpp_deallocate_ae82(__p, __n, align_of::<__shared_ptr_emplace_OnceAction_fn_1cdc>());
    }
}

impl allocator_6e22 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __shared_ptr_emplace_OnceAction_fn_c866, __n: usize) {
        __libcpp_deallocate_e4ec(__p, __n, align_of::<__shared_ptr_emplace_OnceAction_fn_c866>());
    }
}

impl allocator_b5bf {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __shared_ptr_emplace_OnceAction_fn_d780, __n: usize) {
        __libcpp_deallocate_6508(__p, __n, align_of::<__shared_ptr_emplace_OnceAction_fn_d780>());
    }
}

impl allocator_767c {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __shared_ptr_emplace_5a6a, __n: usize) {
        __libcpp_deallocate_207d(__p, __n, align_of::<__shared_ptr_emplace_5a6a>());
    }
}

impl allocator_e2ac {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __shared_ptr_emplace_OnceAction_fn_1e17, __n: usize) {
        __libcpp_deallocate_774b(__p, __n, align_of::<__shared_ptr_emplace_OnceAction_fn_1e17>());
    }
}

impl allocator_4c58 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __shared_ptr_emplace_OnceImpl_usize_97bf, __n: usize) {
        __libcpp_deallocate_8910(__p, __n, align_of::<__shared_ptr_emplace_OnceImpl_usize_97bf>());
    }
}

impl allocator_3cba {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __shared_ptr_emplace_DeleteNative_c9db, __n: usize) {
        __libcpp_deallocate_a21c(__p, __n, align_of::<__shared_ptr_emplace_DeleteNative_c9db>());
    }
}

impl allocator_fdb8 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __shared_ptr_emplace_e102, __n: usize) {
        __libcpp_deallocate_6bd2(__p, __n, align_of::<__shared_ptr_emplace_e102>());
    }
}

impl allocator_5bcc {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __shared_ptr_emplace_MockTaskRunner_f6a6, __n: usize) {
        __libcpp_deallocate_8fb2(__p, __n, align_of::<__shared_ptr_emplace_MockTaskRunner_f6a6>());
    }
}

impl allocator_b431 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __shared_ptr_emplace_DeleteCounter_22f4, __n: usize) {
        __libcpp_deallocate_25c9(__p, __n, align_of::<__shared_ptr_emplace_DeleteCounter_22f4>());
    }
}

impl allocator_45a4 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __shared_ptr_emplace_2e6a, __n: usize) {
        __libcpp_deallocate_7fbc(__p, __n, align_of::<__shared_ptr_emplace_2e6a>());
    }
}

impl allocator_b53f {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __shared_ptr_emplace_MockTaskRunner_605d, __n: usize) {
        __libcpp_deallocate_9c92(__p, __n, align_of::<__shared_ptr_emplace_MockTaskRunner_605d>());
    }
}

impl allocator_f212 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __shared_ptr_emplace_CompileResolver_b6fb, __n: usize) {
        __libcpp_deallocate_57b6(__p, __n, align_of::<__shared_ptr_emplace_CompileResolver_b6fb>());
    }
}

impl allocator_9669 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __shared_ptr_emplace_MockTaskRunner_a44e, __n: usize) {
        __libcpp_deallocate_0fcb(__p, __n, align_of::<__shared_ptr_emplace_MockTaskRunner_a44e>());
    }
}

impl allocator_f5e3 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __shared_ptr_emplace_MockTaskRunner_68a3, __n: usize) {
        __libcpp_deallocate_1113(__p, __n, align_of::<__shared_ptr_emplace_MockTaskRunner_68a3>());
    }
}

impl allocator_1844 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __shared_ptr_emplace_TestResolver_86cc, __n: usize) {
        __libcpp_deallocate_0085(__p, __n, align_of::<__shared_ptr_emplace_TestResolver_86cc>());
    }
}

impl allocator_2191 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __shared_ptr_emplace_TestResolver_e693, __n: usize) {
        __libcpp_deallocate_1bd7(__p, __n, align_of::<__shared_ptr_emplace_TestResolver_e693>());
    }
}

impl allocator_c329 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __shared_ptr_emplace_EmptyResolver_1b3a, __n: usize) {
        __libcpp_deallocate_cb5c(__p, __n, align_of::<__shared_ptr_emplace_EmptyResolver_1b3a>());
    }
}

impl allocator_8335 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __shared_ptr_emplace_MetricsRecorder_be78, __n: usize) {
        __libcpp_deallocate_b35d___shared_ptr_emplace_MetricsRecorder_be78_ptr(
            __p,
            __n,
            align_of::<__shared_ptr_emplace_MetricsRecorder_be78>(),
        );
    }
}

impl allocator_6712 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __shared_ptr_emplace_TestResolver_8383, __n: usize) {
        __libcpp_deallocate_cd21(__p, __n, align_of::<__shared_ptr_emplace_TestResolver_8383>());
    }
}

impl allocator_076a {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __shared_ptr_pointer_e410, __n: usize) {
        __libcpp_deallocate_167e(__p, __n, align_of::<__shared_ptr_pointer_e410>());
    }
}

impl allocator_60cd {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __shared_ptr_pointer_const_RE_ptr_636d, __n: usize) {
        __libcpp_deallocate_06bf(__p, __n, align_of::<__shared_ptr_pointer_const_RE_ptr_636d>());
    }
}

impl allocator_bf49 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __shared_ptr_pointer_1d1f, __n: usize) {
        __libcpp_deallocate_54d6(__p, __n, align_of::<__shared_ptr_pointer_1d1f>());
    }
}

impl allocator_b220 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __shared_ptr_pointer_i32_ptr_5ba0, __n: usize) {
        __libcpp_deallocate_1193(__p, __n, align_of::<__shared_ptr_pointer_i32_ptr_5ba0>());
    }
}

impl allocator_dee4 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __shared_ptr_pointer_15a0, __n: usize) {
        __libcpp_deallocate_093f(__p, __n, align_of::<__shared_ptr_pointer_15a0>());
    }
}

impl allocator_32b4 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __shared_ptr_pointer_2e81, __n: usize) {
        __libcpp_deallocate_d438(__p, __n, align_of::<__shared_ptr_pointer_2e81>());
    }
}

impl allocator_ce48 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __shared_ptr_pointer_9dd7, __n: usize) {
        __libcpp_deallocate_0560(__p, __n, align_of::<__shared_ptr_pointer_9dd7>());
    }
}

impl allocator_2c48 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __shared_ptr_pointer_f210, __n: usize) {
        __libcpp_deallocate_9d3b(__p, __n, align_of::<__shared_ptr_pointer_f210>());
    }
}

impl allocator_c9e7 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __shared_ptr_pointer_aade, __n: usize) {
        __libcpp_deallocate_152d(__p, __n, align_of::<__shared_ptr_pointer_aade>());
    }
}

impl allocator_bc18 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __shared_ptr_pointer_f51d, __n: usize) {
        __libcpp_deallocate_1cec(__p, __n, align_of::<__shared_ptr_pointer_f51d>());
    }
}

impl allocator_6b92 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __shared_ptr_pointer_5f8f, __n: usize) {
        __libcpp_deallocate_70fb(__p, __n, align_of::<__shared_ptr_pointer_5f8f>());
    }
}

impl allocator_02df {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __shared_ptr_pointer_6c58, __n: usize) {
        __libcpp_deallocate_c2e5(__p, __n, align_of::<__shared_ptr_pointer_6c58>());
    }
}

impl allocator_079f {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __shared_ptr_pointer_cb1e, __n: usize) {
        __libcpp_deallocate_ccf7(__p, __n, align_of::<__shared_ptr_pointer_cb1e>());
    }
}

impl allocator_7a0a {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __shared_ptr_pointer_62c3, __n: usize) {
        __libcpp_deallocate_9ae7(__p, __n, align_of::<__shared_ptr_pointer_62c3>());
    }
}

impl allocator_38d5 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __shared_ptr_pointer_56bf, __n: usize) {
        __libcpp_deallocate_442b(__p, __n, align_of::<__shared_ptr_pointer_56bf>());
    }
}

impl allocator_aa34 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __shared_ptr_pointer_bd4e, __n: usize) {
        __libcpp_deallocate_e90d(__p, __n, align_of::<__shared_ptr_pointer_bd4e>());
    }
}

impl allocator_f4ad {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __shared_ptr_pointer_582a, __n: usize) {
        __libcpp_deallocate_b35c(__p, __n, align_of::<__shared_ptr_pointer_582a>());
    }
}

impl allocator_7b9a {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __shared_ptr_pointer_b5dd, __n: usize) {
        __libcpp_deallocate_b239(__p, __n, align_of::<__shared_ptr_pointer_b5dd>());
    }
}

impl allocator_c2da {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __shared_ptr_pointer_11f5, __n: usize) {
        __libcpp_deallocate_e524(__p, __n, align_of::<__shared_ptr_pointer_11f5>());
    }
}

impl allocator_33b8 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __shared_ptr_pointer_75da, __n: usize) {
        __libcpp_deallocate_c84e(__p, __n, align_of::<__shared_ptr_pointer_75da>());
    }
}

impl allocator_00ec {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __shared_ptr_pointer_b0ba, __n: usize) {
        __libcpp_deallocate_8cd4(__p, __n, align_of::<__shared_ptr_pointer_b0ba>());
    }
}

impl allocator_19b6 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __shared_ptr_pointer_fbee, __n: usize) {
        __libcpp_deallocate_f316(__p, __n, align_of::<__shared_ptr_pointer_fbee>());
    }
}

impl allocator_48a3 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __shared_ptr_pointer_1716, __n: usize) {
        __libcpp_deallocate_507b(__p, __n, align_of::<__shared_ptr_pointer_1716>());
    }
}

impl allocator_0d80 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __shared_ptr_pointer_4200, __n: usize) {
        __libcpp_deallocate_1b03(__p, __n, align_of::<__shared_ptr_pointer_4200>());
    }
}

impl allocator_d5a7 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __shared_ptr_pointer_ab88, __n: usize) {
        __libcpp_deallocate_28a0(__p, __n, align_of::<__shared_ptr_pointer_ab88>());
    }
}

impl allocator_efdc {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __shared_ptr_pointer_46fa, __n: usize) {
        __libcpp_deallocate_3944(__p, __n, align_of::<__shared_ptr_pointer_46fa>());
    }
}

impl allocator_25fa {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __shared_ptr_pointer_f97a, __n: usize) {
        __libcpp_deallocate_e963(__p, __n, align_of::<__shared_ptr_pointer_f97a>());
    }
}

impl allocator_9350 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __shared_ptr_pointer_85f1, __n: usize) {
        __libcpp_deallocate_b1a4(__p, __n, align_of::<__shared_ptr_pointer_85f1>());
    }
}

impl allocator_14eb {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __shared_ptr_pointer_0733, __n: usize) {
        __libcpp_deallocate_e1d1(__p, __n, align_of::<__shared_ptr_pointer_0733>());
    }
}

impl allocator_5094 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __shared_ptr_pointer_1351, __n: usize) {
        __libcpp_deallocate_a387(__p, __n, align_of::<__shared_ptr_pointer_1351>());
    }
}

impl allocator_0642 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __shared_ptr_pointer_39f7, __n: usize) {
        __libcpp_deallocate_c665(__p, __n, align_of::<__shared_ptr_pointer_39f7>());
    }
}

impl allocator_ecac {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __shared_ptr_pointer_5d3c, __n: usize) {
        __libcpp_deallocate_42b7(__p, __n, align_of::<__shared_ptr_pointer_5d3c>());
    }
}

impl allocator_9b92 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __shared_ptr_pointer_eb79, __n: usize) {
        __libcpp_deallocate_a7ef(__p, __n, align_of::<__shared_ptr_pointer_eb79>());
    }
}

impl allocator_d688 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __shared_ptr_pointer_a014, __n: usize) {
        __libcpp_deallocate_cb57(__p, __n, align_of::<__shared_ptr_pointer_a014>());
    }
}

impl allocator_a3dd {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __shared_ptr_pointer_83f6, __n: usize) {
        __libcpp_deallocate_d2f8(__p, __n, align_of::<__shared_ptr_pointer_83f6>());
    }
}

impl allocator_b504 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __shared_ptr_pointer_b49a, __n: usize) {
        __libcpp_deallocate_a0c5(__p, __n, align_of::<__shared_ptr_pointer_b49a>());
    }
}

impl allocator_7d96 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __shared_ptr_pointer_6bd7, __n: usize) {
        __libcpp_deallocate_c2b5(__p, __n, align_of::<__shared_ptr_pointer_6bd7>());
    }
}

impl allocator_6c62 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __shared_ptr_pointer_0c07, __n: usize) {
        __libcpp_deallocate_5fcf(__p, __n, align_of::<__shared_ptr_pointer_0c07>());
    }
}

impl allocator_7ffa {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __shared_ptr_pointer_311e, __n: usize) {
        __libcpp_deallocate_630c(__p, __n, align_of::<__shared_ptr_pointer_311e>());
    }
}

impl allocator_55d6 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __shared_ptr_pointer_5973, __n: usize) {
        __libcpp_deallocate_a5d7(__p, __n, align_of::<__shared_ptr_pointer_5973>());
    }
}

impl allocator_503d {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __shared_ptr_pointer_7e9c, __n: usize) {
        __libcpp_deallocate_65a9(__p, __n, align_of::<__shared_ptr_pointer_7e9c>());
    }
}

impl allocator_8f3b {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __shared_ptr_pointer_d9f0, __n: usize) {
        __libcpp_deallocate_78e4(__p, __n, align_of::<__shared_ptr_pointer_d9f0>());
    }
}

impl allocator_2c56 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __shared_ptr_pointer_a96f, __n: usize) {
        __libcpp_deallocate_d13a(__p, __n, align_of::<__shared_ptr_pointer_a96f>());
    }
}

impl allocator_6fba {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __shared_ptr_pointer_TestInfo_ptr_49c9, __n: usize) {
        __libcpp_deallocate_881a(__p, __n, align_of::<__shared_ptr_pointer_TestInfo_ptr_49c9>());
    }
}

impl allocator_a97d {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __shared_ptr_pointer_TestInfo_ptr_92c2, __n: usize) {
        __libcpp_deallocate_a865(__p, __n, align_of::<__shared_ptr_pointer_TestInfo_ptr_92c2>());
    }
}

impl allocator_ac31 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __shared_ptr_pointer_TestInfo_ptr_90b2, __n: usize) {
        __libcpp_deallocate_d97f(__p, __n, align_of::<__shared_ptr_pointer_TestInfo_ptr_90b2>());
    }
}

impl allocator_cc66 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __shared_ptr_pointer_TestInfo_ptr_82e9, __n: usize) {
        __libcpp_deallocate_213e(__p, __n, align_of::<__shared_ptr_pointer_TestInfo_ptr_82e9>());
    }
}

impl allocator_ba73 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __shared_ptr_pointer_TestInfo_ptr_a2ec, __n: usize) {
        __libcpp_deallocate_abd2(__p, __n, align_of::<__shared_ptr_pointer_TestInfo_ptr_a2ec>());
    }
}

impl allocator_ba6e {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __shared_ptr_pointer_TestInfo_ptr_ac00, __n: usize) {
        __libcpp_deallocate_99c7(__p, __n, align_of::<__shared_ptr_pointer_TestInfo_ptr_ac00>());
    }
}

impl allocator_8174 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __shared_ptr_pointer_TestInfo_ptr_ba8d, __n: usize) {
        __libcpp_deallocate_eb57(__p, __n, align_of::<__shared_ptr_pointer_TestInfo_ptr_ba8d>());
    }
}

impl allocator_cf56 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __shared_ptr_pointer_TestInfo_ptr_cae9, __n: usize) {
        __libcpp_deallocate_5cb3(__p, __n, align_of::<__shared_ptr_pointer_TestInfo_ptr_cae9>());
    }
}

impl allocator_a0d4 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __shared_ptr_pointer_TestInfo_ptr_eab1, __n: usize) {
        __libcpp_deallocate_e0a8(__p, __n, align_of::<__shared_ptr_pointer_TestInfo_ptr_eab1>());
    }
}

impl allocator_ee3e {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __shared_ptr_pointer_TestInfo_ptr_637c, __n: usize) {
        __libcpp_deallocate_6a91(__p, __n, align_of::<__shared_ptr_pointer_TestInfo_ptr_637c>());
    }
}

impl allocator_8047 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __shared_ptr_pointer_TestInfo_ptr_9bae, __n: usize) {
        __libcpp_deallocate_2f83(__p, __n, align_of::<__shared_ptr_pointer_TestInfo_ptr_9bae>());
    }
}

impl allocator_6f63 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __shared_ptr_pointer_TestInfo_ptr_f89a, __n: usize) {
        __libcpp_deallocate_1f06(__p, __n, align_of::<__shared_ptr_pointer_TestInfo_ptr_f89a>());
    }
}

impl allocator_9d80 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __shared_ptr_pointer_TestInfo_ptr_21db, __n: usize) {
        __libcpp_deallocate_41e7(__p, __n, align_of::<__shared_ptr_pointer_TestInfo_ptr_21db>());
    }
}

impl allocator_20a5 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __shared_ptr_pointer_TestInfo_ptr_dccc, __n: usize) {
        __libcpp_deallocate_80fc(__p, __n, align_of::<__shared_ptr_pointer_TestInfo_ptr_dccc>());
    }
}

impl allocator_4818 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __shared_ptr_pointer_TestInfo_ptr_f0fb, __n: usize) {
        __libcpp_deallocate_e427(__p, __n, align_of::<__shared_ptr_pointer_TestInfo_ptr_f0fb>());
    }
}

impl allocator_c094 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __shared_ptr_pointer_TestInfo_ptr_a0ef, __n: usize) {
        __libcpp_deallocate_bd08(__p, __n, align_of::<__shared_ptr_pointer_TestInfo_ptr_a0ef>());
    }
}

impl allocator_715e {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __shared_ptr_pointer_TestInfo_ptr_6daa, __n: usize) {
        __libcpp_deallocate_8c47(__p, __n, align_of::<__shared_ptr_pointer_TestInfo_ptr_6daa>());
    }
}

impl allocator_d825 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __shared_ptr_pointer_TestInfo_ptr_bd47, __n: usize) {
        __libcpp_deallocate_b0db(__p, __n, align_of::<__shared_ptr_pointer_TestInfo_ptr_bd47>());
    }
}

impl allocator_c9e2 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __shared_ptr_pointer_TestInfo_ptr_8405, __n: usize) {
        __libcpp_deallocate_dbc8(__p, __n, align_of::<__shared_ptr_pointer_TestInfo_ptr_8405>());
    }
}

impl allocator_2c38 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __shared_ptr_pointer_TestInfo_ptr_4a59, __n: usize) {
        __libcpp_deallocate_f459(__p, __n, align_of::<__shared_ptr_pointer_TestInfo_ptr_4a59>());
    }
}

impl allocator_28ef {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __shared_ptr_pointer_TestInfo_ptr_4cf0, __n: usize) {
        __libcpp_deallocate_e614(__p, __n, align_of::<__shared_ptr_pointer_TestInfo_ptr_4cf0>());
    }
}

impl allocator_1978 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __shared_ptr_pointer_TestInfo_ptr_1177, __n: usize) {
        __libcpp_deallocate_5bd6(__p, __n, align_of::<__shared_ptr_pointer_TestInfo_ptr_1177>());
    }
}

impl allocator_5e31 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __shared_ptr_pointer_TestInfo_ptr_b0f5, __n: usize) {
        __libcpp_deallocate_ac78(__p, __n, align_of::<__shared_ptr_pointer_TestInfo_ptr_b0f5>());
    }
}

impl allocator_4bc4 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __shared_ptr_pointer_TestInfo_ptr_db9a, __n: usize) {
        __libcpp_deallocate_07c0(__p, __n, align_of::<__shared_ptr_pointer_TestInfo_ptr_db9a>());
    }
}

impl allocator_b197 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __shared_ptr_pointer_TestInfo_ptr_650d, __n: usize) {
        __libcpp_deallocate_a2f4(__p, __n, align_of::<__shared_ptr_pointer_TestInfo_ptr_650d>());
    }
}

impl allocator_9447 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __shared_ptr_pointer_TestInfo_ptr_d24f, __n: usize) {
        __libcpp_deallocate_2ad7(__p, __n, align_of::<__shared_ptr_pointer_TestInfo_ptr_d24f>());
    }
}

impl allocator_4fc2 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __shared_ptr_pointer_TestInfo_ptr_e1ca, __n: usize) {
        __libcpp_deallocate_b766(__p, __n, align_of::<__shared_ptr_pointer_TestInfo_ptr_e1ca>());
    }
}

impl allocator_dc6e {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __shared_ptr_pointer_TestInfo_ptr_2235, __n: usize) {
        __libcpp_deallocate_c5da(__p, __n, align_of::<__shared_ptr_pointer_TestInfo_ptr_2235>());
    }
}

impl allocator_52f3 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __shared_ptr_pointer_TestInfo_ptr_6bc2, __n: usize) {
        __libcpp_deallocate_251d(__p, __n, align_of::<__shared_ptr_pointer_TestInfo_ptr_6bc2>());
    }
}

impl allocator_b37e {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __shared_ptr_pointer_TestInfo_ptr_fcda, __n: usize) {
        __libcpp_deallocate_e74e(__p, __n, align_of::<__shared_ptr_pointer_TestInfo_ptr_fcda>());
    }
}

impl allocator_d4c8 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __shared_ptr_pointer_TestInfo_ptr_7f04, __n: usize) {
        __libcpp_deallocate_eec2(__p, __n, align_of::<__shared_ptr_pointer_TestInfo_ptr_7f04>());
    }
}

impl allocator_5bfa {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __shared_ptr_pointer_TestInfo_ptr_3cc0, __n: usize) {
        __libcpp_deallocate_6f49(__p, __n, align_of::<__shared_ptr_pointer_TestInfo_ptr_3cc0>());
    }
}

impl allocator_be5f {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __shared_ptr_pointer_TestInfo_ptr_c025, __n: usize) {
        __libcpp_deallocate_1fd9(__p, __n, align_of::<__shared_ptr_pointer_TestInfo_ptr_c025>());
    }
}

impl allocator_f584 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __shared_ptr_pointer_State_ptr_8c82, __n: usize) {
        __libcpp_deallocate_f537(__p, __n, align_of::<__shared_ptr_pointer_State_ptr_8c82>());
    }
}

impl allocator_f991 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __shared_ptr_pointer_State_ptr_c821, __n: usize) {
        __libcpp_deallocate_aa2d(__p, __n, align_of::<__shared_ptr_pointer_State_ptr_c821>());
    }
}

impl allocator_0432 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __shared_ptr_pointer_State_ptr_272e, __n: usize) {
        __libcpp_deallocate_cccf(__p, __n, align_of::<__shared_ptr_pointer_State_ptr_272e>());
    }
}

impl allocator_00ce {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __shared_ptr_pointer_f2a8, __n: usize) {
        __libcpp_deallocate_4663(__p, __n, align_of::<__shared_ptr_pointer_f2a8>());
    }
}

impl allocator_7e24 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __shared_ptr_pointer_5eb3, __n: usize) {
        __libcpp_deallocate_9069(__p, __n, align_of::<__shared_ptr_pointer_5eb3>());
    }
}

impl allocator_dbbe {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __shared_ptr_pointer_ddd8, __n: usize) {
        __libcpp_deallocate_b495(__p, __n, align_of::<__shared_ptr_pointer_ddd8>());
    }
}

impl allocator_9963 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __shared_ptr_pointer_848e, __n: usize) {
        __libcpp_deallocate_508b(__p, __n, align_of::<__shared_ptr_pointer_848e>());
    }
}

impl allocator_999a {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __shared_ptr_pointer_b9f4, __n: usize) {
        __libcpp_deallocate_ddac(__p, __n, align_of::<__shared_ptr_pointer_b9f4>());
    }
}

impl allocator_1138 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __shared_ptr_pointer_621a, __n: usize) {
        __libcpp_deallocate_a579(__p, __n, align_of::<__shared_ptr_pointer_621a>());
    }
}

impl allocator_b262 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __shared_ptr_pointer_11b2, __n: usize) {
        __libcpp_deallocate_ecc6(__p, __n, align_of::<__shared_ptr_pointer_11b2>());
    }
}

impl allocator_c3f0 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __shared_ptr_pointer_1927, __n: usize) {
        __libcpp_deallocate_d6c5(__p, __n, align_of::<__shared_ptr_pointer_1927>());
    }
}

impl allocator_03bf {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __shared_ptr_pointer_209e, __n: usize) {
        __libcpp_deallocate_69a5(__p, __n, align_of::<__shared_ptr_pointer_209e>());
    }
}

impl allocator_a725 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __shared_ptr_pointer_5204, __n: usize) {
        __libcpp_deallocate_9c40(__p, __n, align_of::<__shared_ptr_pointer_5204>());
    }
}

impl allocator_311b {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __shared_ptr_pointer_71f7, __n: usize) {
        __libcpp_deallocate_fdf4(__p, __n, align_of::<__shared_ptr_pointer_71f7>());
    }
}

impl allocator_3d99 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __shared_ptr_pointer_e97a, __n: usize) {
        __libcpp_deallocate_22f3(__p, __n, align_of::<__shared_ptr_pointer_e97a>());
    }
}

impl allocator_fdad {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __shared_ptr_pointer_ef66, __n: usize) {
        __libcpp_deallocate_decc(__p, __n, align_of::<__shared_ptr_pointer_ef66>());
    }
}

impl allocator_2661 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __shared_ptr_pointer_e423, __n: usize) {
        __libcpp_deallocate_d71b(__p, __n, align_of::<__shared_ptr_pointer_e423>());
    }
}

impl allocator_8f8c {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __shared_ptr_pointer_52b6, __n: usize) {
        __libcpp_deallocate_2fef(__p, __n, align_of::<__shared_ptr_pointer_52b6>());
    }
}

impl allocator_a50e {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __shared_ptr_pointer_Maybe_u32_ptr_bf42, __n: usize) {
        __libcpp_deallocate_2109(__p, __n, align_of::<__shared_ptr_pointer_Maybe_u32_ptr_bf42>());
    }
}

impl allocator_22dd {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __shared_ptr_pointer_Reduction_ptr_d69c, __n: usize) {
        __libcpp_deallocate_762d(__p, __n, align_of::<__shared_ptr_pointer_Reduction_ptr_d69c>());
    }
}

impl allocator_2615 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __shared_ptr_pointer_WasmModule_ptr_0e93, __n: usize) {
        __libcpp_deallocate_adf8(__p, __n, align_of::<__shared_ptr_pointer_WasmModule_ptr_0e93>());
    }
}

impl allocator_f90c {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __shared_ptr_pointer_83c7, __n: usize) {
        __libcpp_deallocate_9c01(__p, __n, align_of::<__shared_ptr_pointer_83c7>());
    }
}

impl allocator_7a9c {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __tree_node_e37d, __n: usize) {
        __libcpp_deallocate_d14b(__p, __n, align_of::<__tree_node_e37d>());
    }
}

impl allocator_154b {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __tree_node_2327, __n: usize) {
        __libcpp_deallocate_478b(__p, __n, align_of::<__tree_node_2327>());
    }
}

impl allocator_0d14 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __tree_node_const_NotAssignable_ptr_void_ptr, __n: usize) {
        __libcpp_deallocate_bc57(__p, __n, align_of::<__tree_node_const_NotAssignable_ptr_void_ptr>());
    }
}

impl allocator_1c61 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __tree_node_BasePage_ptr_void_ptr, __n: usize) {
        __libcpp_deallocate_c49a(__p, __n, align_of::<__tree_node_BasePage_ptr_void_ptr>());
    }
}

impl allocator___tree_node_f64_void_ptr {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __tree_node_f64_void_ptr, __n: usize) {
        __libcpp_deallocate___tree_node_f64_void_ptr(__p, __n, align_of::<__tree_node_f64_void_ptr>());
    }
}

impl allocator___tree_node_f32_void_ptr {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __tree_node_f32_void_ptr, __n: usize) {
        __libcpp_deallocate___tree_node_f32_void_ptr(__p, __n, align_of::<__tree_node_f32_void_ptr>());
    }
}

impl allocator___tree_node_i64_void_ptr {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __tree_node_i64_void_ptr, __n: usize) {
        __libcpp_deallocate___tree_node_i64_void_ptr(__p, __n, align_of::<__tree_node_i64_void_ptr>());
    }
}

impl allocator___tree_node_isize_void_ptr {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __tree_node_isize_void_ptr, __n: usize) {
        __libcpp_deallocate___tree_node_isize_void_ptr(__p, __n, align_of::<__tree_node_isize_void_ptr>());
    }
}

impl allocator___tree_node_RuneRange_void_ptr {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __tree_node_RuneRange_void_ptr, __n: usize) {
        __libcpp_deallocate___tree_node_RuneRange_void_ptr(__p, __n, align_of::<__tree_node_RuneRange_void_ptr>());
    }
}

impl allocator___tree_node_i16_void_ptr {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __tree_node_i16_void_ptr, __n: usize) {
        __libcpp_deallocate___tree_node_i16_void_ptr(__p, __n, align_of::<__tree_node_i16_void_ptr>());
    }
}

impl allocator___tree_node_i8_void_ptr {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __tree_node_i8_void_ptr, __n: usize) {
        __libcpp_deallocate___tree_node_i8_void_ptr(__p, __n, align_of::<__tree_node_i8_void_ptr>());
    }
}

impl allocator_a093 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __tree_node_fee5, __n: usize) {
        __libcpp_deallocate_35d6(__p, __n, align_of::<__tree_node_fee5>());
    }
}

impl allocator_d23a {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __tree_node___value_type_i32_string_void_ptr, __n: usize) {
        __libcpp_deallocate_8ccb(__p, __n, align_of::<__tree_node___value_type_i32_string_void_ptr>());
    }
}

impl allocator_e7c9 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __tree_node_d46e, __n: usize) {
        __libcpp_deallocate_afa4(__p, __n, align_of::<__tree_node_d46e>());
    }
}

impl allocator_8295 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __tree_node_24d6, __n: usize) {
        __libcpp_deallocate_4206(__p, __n, align_of::<__tree_node_24d6>());
    }
}

impl allocator_c204 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __tree_node_caf4, __n: usize) {
        __libcpp_deallocate_05fb(__p, __n, align_of::<__tree_node_caf4>());
    }
}

impl allocator_0e9e {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __tree_node_54d3, __n: usize) {
        __libcpp_deallocate_eb42(__p, __n, align_of::<__tree_node_54d3>());
    }
}

impl allocator_856a {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __tree_node_40e4, __n: usize) {
        __libcpp_deallocate_8aa0(__p, __n, align_of::<__tree_node_40e4>());
    }
}

impl allocator_c820 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __tree_node_f348, __n: usize) {
        __libcpp_deallocate_64b8(__p, __n, align_of::<__tree_node_f348>());
    }
}

impl allocator_176d {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __tree_node_e372, __n: usize) {
        __libcpp_deallocate_1f53(__p, __n, align_of::<__tree_node_e372>());
    }
}

impl allocator_3e41 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __tree_node_7ddf, __n: usize) {
        __libcpp_deallocate_4b27(__p, __n, align_of::<__tree_node_7ddf>());
    }
}

impl allocator_5891 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __tree_node_8d84, __n: usize) {
        __libcpp_deallocate_6ae9(__p, __n, align_of::<__tree_node_8d84>());
    }
}

impl allocator_f882 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __tree_node_977d, __n: usize) {
        __libcpp_deallocate_b9ca(__p, __n, align_of::<__tree_node_977d>());
    }
}

impl allocator_36cd {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __tree_node_ce73, __n: usize) {
        __libcpp_deallocate_5745(__p, __n, align_of::<__tree_node_ce73>());
    }
}

impl allocator_8435 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __tree_node___value_type_usize_bool_void_ptr, __n: usize) {
        __libcpp_deallocate_cf29(__p, __n, align_of::<__tree_node___value_type_usize_bool_void_ptr>());
    }
}

impl allocator_94d0 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __tree_node_1750, __n: usize) {
        __libcpp_deallocate_ae79(__p, __n, align_of::<__tree_node_1750>());
    }
}

impl allocator_88eb {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __tree_node_b088, __n: usize) {
        __libcpp_deallocate_bc17(__p, __n, align_of::<__tree_node_b088>());
    }
}

impl allocator_2c6d {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __tree_node_dc66, __n: usize) {
        __libcpp_deallocate_52dc(__p, __n, align_of::<__tree_node_dc66>());
    }
}

impl allocator_ef4a {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __tree_node_1bd3, __n: usize) {
        __libcpp_deallocate_a0b8(__p, __n, align_of::<__tree_node_1bd3>());
    }
}

impl allocator_87bb {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __tree_node_0594, __n: usize) {
        __libcpp_deallocate_a9c3(__p, __n, align_of::<__tree_node_0594>());
    }
}

impl allocator_6e99 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __tree_node_5996, __n: usize) {
        __libcpp_deallocate_ca54(__p, __n, align_of::<__tree_node_5996>());
    }
}

impl allocator_910e {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __tree_node_4573, __n: usize) {
        __libcpp_deallocate_e722(__p, __n, align_of::<__tree_node_4573>());
    }
}

impl allocator_0e19 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __tree_node___value_type_Key_Key_void_ptr, __n: usize) {
        __libcpp_deallocate_3ce9(__p, __n, align_of::<__tree_node___value_type_Key_Key_void_ptr>());
    }
}

impl allocator_e324 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __tree_node_3c58, __n: usize) {
        __libcpp_deallocate_7792(__p, __n, align_of::<__tree_node_3c58>());
    }
}

impl allocator___tree_node_u8_void_ptr {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __tree_node_u8_void_ptr, __n: usize) {
        __libcpp_deallocate___tree_node_u8_void_ptr(__p, __n, align_of::<__tree_node_u8_void_ptr>());
    }
}

impl allocator___tree_node_u64_void_ptr {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __tree_node_u64_void_ptr, __n: usize) {
        __libcpp_deallocate___tree_node_u64_void_ptr(__p, __n, align_of::<__tree_node_u64_void_ptr>());
    }
}

impl allocator___tree_node_u16_void_ptr {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __tree_node_u16_void_ptr, __n: usize) {
        __libcpp_deallocate___tree_node_u16_void_ptr(__p, __n, align_of::<__tree_node_u16_void_ptr>());
    }
}

impl allocator_b59d {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __tree_node_NormalPage_ptr_void_ptr, __n: usize) {
        __libcpp_deallocate_d15a(__p, __n, align_of::<__tree_node_NormalPage_ptr_void_ptr>());
    }
}

impl allocator_b7cd {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __tree_node_PositionTableEntry_void_ptr, __n: usize) {
        __libcpp_deallocate_c97a(__p, __n, align_of::<__tree_node_PositionTableEntry_void_ptr>());
    }
}

impl allocator___tree_node_Tagged_Smi_void_ptr {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __tree_node_Tagged_Smi_void_ptr, __n: usize) {
        __libcpp_deallocate___tree_node_Tagged_Smi_void_ptr(__p, __n, align_of::<__tree_node_Tagged_Smi_void_ptr>());
    }
}

impl allocator_570f {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __tree_node_InstructionOperand_void_ptr, __n: usize) {
        __libcpp_deallocate_69ed(__p, __n, align_of::<__tree_node_InstructionOperand_void_ptr>());
    }
}

impl allocator___tree_node_OpIndex_void_ptr {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __tree_node_OpIndex_void_ptr, __n: usize) {
        __libcpp_deallocate___tree_node_OpIndex_void_ptr(__p, __n, align_of::<__tree_node_OpIndex_void_ptr>());
    }
}

impl allocator___tree_node_Node_ptr_void_ptr {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __tree_node_Node_ptr_void_ptr, __n: usize) {
        __libcpp_deallocate___tree_node_Node_ptr_void_ptr(__p, __n, align_of::<__tree_node_Node_ptr_void_ptr>());
    }
}

impl allocator_array_f64_8 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut array_f64_8, __n: usize) {
        __libcpp_deallocate_array_f64_8(__p, __n, align_of::<array_f64_8>());
    }
}

impl allocator_array_f32_16 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut array_f32_16, __n: usize) {
        __libcpp_deallocate_array_f32_16(__p, __n, align_of::<array_f32_16>());
    }
}

impl allocator_array_f32_8 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut array_f32_8, __n: usize) {
        __libcpp_deallocate_array_f32_8(__p, __n, align_of::<array_f32_8>());
    }
}

impl allocator_array_i32_4 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut array_i32_4, __n: usize) {
        __libcpp_deallocate_array_i32_4(__p, __n, align_of::<array_i32_4>());
    }
}

impl allocator_array_i16_16 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut array_i16_16, __n: usize) {
        __libcpp_deallocate_array_i16_16(__p, __n, align_of::<array_i16_16>());
    }
}

impl allocator_array_i8_32 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut array_i8_32, __n: usize) {
        __libcpp_deallocate_array_i8_32(__p, __n, align_of::<array_i8_32>());
    }
}

impl allocator_array_u8_16 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut array_u8_16, __n: usize) {
        __libcpp_deallocate_array_u8_16(__p, __n, align_of::<array_u8_16>());
    }
}

impl allocator_array_u8_32 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut array_u8_32, __n: usize) {
        __libcpp_deallocate_array_u8_32(__p, __n, align_of::<array_u8_32>());
    }
}

impl allocator_array_usize_12 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut array_usize_12, __n: usize) {
        __libcpp_deallocate_array_usize_12(__p, __n, align_of::<array_usize_12>());
    }
}

impl allocator_array_usize_4 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut array_usize_4, __n: usize) {
        __libcpp_deallocate_array_usize_4(__p, __n, align_of::<array_usize_4>());
    }
}

impl allocator_array_usize_8 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut array_usize_8, __n: usize) {
        __libcpp_deallocate_array_usize_8(__p, __n, align_of::<array_usize_8>());
    }
}

impl allocator_array_u16_16 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut array_u16_16, __n: usize) {
        __libcpp_deallocate_array_u16_16(__p, __n, align_of::<array_u16_16>());
    }
}

impl allocator_array_Simd128_2 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut array_Simd128_2, __n: usize) {
        __libcpp_deallocate_array_Simd128_2(__p, __n, align_of::<array_Simd128_2>());
    }
}

impl allocator_array_Simd128_3 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut array_Simd128_3, __n: usize) {
        __libcpp_deallocate_array_Simd128_3(__p, __n, align_of::<array_Simd128_3>());
    }
}

impl allocator_array_Simd128_4 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut array_Simd128_4, __n: usize) {
        __libcpp_deallocate_array_Simd128_4(__p, __n, align_of::<array_Simd128_4>());
    }
}

impl allocator_list_CopyableAny {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut list_CopyableAny, __n: usize) {
        __libcpp_deallocate_list_CopyableAny(__p, __n, align_of::<list_CopyableAny>());
    }
}

impl allocator_list_ElementOfImplCorpusType {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut list_ElementOfImplCorpusType, __n: usize) {
        __libcpp_deallocate_list_ElementOfImplCorpusType(__p, __n, align_of::<list_ElementOfImplCorpusType>());
    }
}

impl allocator_list_i32 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut list_i32, __n: usize) {
        __libcpp_deallocate_list_i32(__p, __n, align_of::<list_i32>());
    }
}

impl allocator_list_tuple_i8 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut list_tuple_i8, __n: usize) {
        __libcpp_deallocate_list_tuple_i8(__p, __n, align_of::<list_tuple_i8>());
    }
}

impl allocator_5308 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut list_db77, __n: usize) {
        __libcpp_deallocate_22af(__p, __n, align_of::<list_db77>());
    }
}

impl allocator_8761 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut list_tuple_ElementOfImplCorpusType_u8, __n: usize) {
        __libcpp_deallocate_6150(__p, __n, align_of::<list_tuple_ElementOfImplCorpusType_u8>());
    }
}

impl allocator_1143 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut list_6dd3, __n: usize) {
        __libcpp_deallocate_f20b(__p, __n, align_of::<list_6dd3>());
    }
}

impl allocator_list_tuple_string_CopyableAny {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut list_tuple_string_CopyableAny, __n: usize) {
        __libcpp_deallocate_list_tuple_string_CopyableAny(__p, __n, align_of::<list_tuple_string_CopyableAny>());
    }
}

impl allocator_a590 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut list_ff33, __n: usize) {
        __libcpp_deallocate_f205(__p, __n, align_of::<list_ff33>());
    }
}

impl allocator_cf61 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut list_98dd, __n: usize) {
        __libcpp_deallocate_d207(__p, __n, align_of::<list_98dd>());
    }
}

impl allocator_8216 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut list_c7b7, __n: usize) {
        __libcpp_deallocate_eb71(__p, __n, align_of::<list_c7b7>());
    }
}

impl allocator_eac5 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut list_c801, __n: usize) {
        __libcpp_deallocate_c1c8(__p, __n, align_of::<list_c801>());
    }
}

impl allocator_b34d {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut list_tuple_u8_ElementOfImplCorpusType, __n: usize) {
        __libcpp_deallocate_af6f(__p, __n, align_of::<list_tuple_u8_ElementOfImplCorpusType>());
    }
}

impl allocator_d288 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut list_24c3, __n: usize) {
        __libcpp_deallocate_b35d(__p, __n, align_of::<list_24c3>());
    }
}

impl allocator_map_i32_i32 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut map_i32_i32, __n: usize) {
        __libcpp_deallocate_map_i32_i32(__p, __n, align_of::<map_i32_i32>());
    }
}

impl allocator_map_string_Value {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut map_string_Value, __n: usize) {
        __libcpp_deallocate_map_string_Value(__p, __n, align_of::<map_string_Value>());
    }
}

impl allocator_optional_ASTNode {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut optional_ASTNode, __n: usize) {
        __libcpp_deallocate_optional_ASTNode(__p, __n, align_of::<optional_ASTNode>());
    }
}

impl allocator_optional_i32 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut optional_i32, __n: usize) {
        __libcpp_deallocate_optional_i32(__p, __n, align_of::<optional_i32>());
    }
}

impl allocator_pair_const_i8_ptr_const_i8_ptr {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut pair_const_i8_ptr_const_i8_ptr, __n: usize) {
        __libcpp_deallocate_pair_const_i8_ptr_const_i8_ptr(__p, __n, align_of::<pair_const_i8_ptr_const_i8_ptr>());
    }
}

impl allocator_pair_const_UseCounterFeature_i32 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut pair_const_UseCounterFeature_i32, __n: usize) {
        __libcpp_deallocate_pair_const_UseCounterFeature_i32(__p, __n, align_of::<pair_const_UseCounterFeature_i32>());
    }
}

impl allocator_pair_HeapObjectHeader_ptr_bool {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut pair_HeapObjectHeader_ptr_bool, __n: usize) {
        __libcpp_deallocate_pair_HeapObjectHeader_ptr_bool(__p, __n, align_of::<pair_HeapObjectHeader_ptr_bool>());
    }
}

impl allocator_pair_f64_usize {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut pair_f64_usize, __n: usize) {
        __libcpp_deallocate_pair_f64_usize(__p, __n, align_of::<pair_f64_usize>());
    }
}

impl allocator_8197 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut pair_span_const_u8_9d38, __n: usize) {
        __libcpp_deallocate_bc45(__p, __n, align_of::<pair_span_const_u8_9d38>());
    }
}

impl allocator_pair_string_Value {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut pair_string_Value, __n: usize) {
        __libcpp_deallocate_pair_string_Value(__p, __n, align_of::<pair_string_Value>());
    }
}

impl allocator_pair_string_Regexp_ptr {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut pair_string_Regexp_ptr, __n: usize) {
        __libcpp_deallocate_pair_string_Regexp_ptr(__p, __n, align_of::<pair_string_Regexp_ptr>());
    }
}

impl allocator_pair_string_usize {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut pair_string_usize, __n: usize) {
        __libcpp_deallocate_pair_string_usize(__p, __n, align_of::<pair_string_usize>());
    }
}

impl allocator_pair_string_ByteSize {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut pair_string_ByteSize, __n: usize) {
        __libcpp_deallocate_pair_string_ByteSize(__p, __n, align_of::<pair_string_ByteSize>());
    }
}

impl allocator_pair_vector_i32_vector_i32 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut pair_vector_i32_vector_i32, __n: usize) {
        __libcpp_deallocate_pair_vector_i32_vector_i32(__p, __n, align_of::<pair_vector_i32_vector_i32>());
    }
}

impl allocator_faa9 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut pair_3bd7, __n: usize) {
        __libcpp_deallocate_99fd(__p, __n, align_of::<pair_3bd7>());
    }
}

impl allocator_pair_u32_string {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut pair_u32_string, __n: usize) {
        __libcpp_deallocate_pair_u32_string(__p, __n, align_of::<pair_u32_string>());
    }
}

impl allocator_pair_usize_i32 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut pair_usize_i32, __n: usize) {
        __libcpp_deallocate_pair_usize_i32(__p, __n, align_of::<pair_usize_i32>());
    }
}

impl allocator_0420 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut pair_LocationOperand_LocationOperand, __n: usize) {
        __libcpp_deallocate_b2b0(__p, __n, align_of::<pair_LocationOperand_LocationOperand>());
    }
}

impl allocator_pair_fn_const_void_ptr {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut pair_fn_const_void_ptr, __n: usize) {
        __libcpp_deallocate_pair_fn_const_void_ptr(__p, __n, align_of::<pair_fn_const_void_ptr>());
    }
}

impl allocator_set_i32 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut set_i32, __n: usize) {
        __libcpp_deallocate_set_i32(__p, __n, align_of::<set_i32>());
    }
}

impl __Cr_allocator_shared_ptr_TestInfo_8ccd6 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __Cr_shared_ptr_TestInfo_32115, __n: usize) {
        __Cr___libcpp_deallocate_shared_ptr_TestInfo_shared_ptr_TestInfo_ptr___element_count_usize_5_fb0e5(
            __p,
            __n,
            align_of::<__Cr_shared_ptr_TestInfo_32115>(),
        );
    }
}

impl __Cr_allocator_shared_ptr_TestInfo_e90b8 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __Cr_shared_ptr_TestInfo_48e9b, __n: usize) {
        __Cr___libcpp_deallocate_shared_ptr_TestInfo_shared_ptr_TestInfo_ptr___element_count_usize_5_c4a18(
            __p,
            __n,
            align_of::<__Cr_shared_ptr_TestInfo_48e9b>(),
        );
    }
}

impl __Cr_allocator_shared_ptr_TestInfo_3478e {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __Cr_shared_ptr_TestInfo_a4087, __n: usize) {
        __Cr___libcpp_deallocate_shared_ptr_TestInfo_shared_ptr_TestInfo_ptr___element_count_usize_5_a1030(
            __p,
            __n,
            align_of::<__Cr_shared_ptr_TestInfo_a4087>(),
        );
    }
}

impl __Cr_allocator_shared_ptr_TestInfo_4d600 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __Cr_shared_ptr_TestInfo_ace03, __n: usize) {
        __Cr___libcpp_deallocate_shared_ptr_TestInfo_shared_ptr_TestInfo_ptr___element_count_usize_5_b9c0f(
            __p,
            __n,
            align_of::<__Cr_shared_ptr_TestInfo_ace03>(),
        );
    }
}

impl __Cr_allocator_shared_ptr_TestInfo_1705b {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __Cr_shared_ptr_TestInfo_e1c50, __n: usize) {
        __Cr___libcpp_deallocate_shared_ptr_TestInfo_shared_ptr_TestInfo_ptr___element_count_usize_5_ad084(
            __p,
            __n,
            align_of::<__Cr_shared_ptr_TestInfo_e1c50>(),
        );
    }
}

impl __Cr_allocator_shared_ptr_TestInfo_1f10d {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __Cr_shared_ptr_TestInfo_e090a, __n: usize) {
        __Cr___libcpp_deallocate_shared_ptr_TestInfo_shared_ptr_TestInfo_ptr___element_count_usize_5_c6721(
            __p,
            __n,
            align_of::<__Cr_shared_ptr_TestInfo_e090a>(),
        );
    }
}

impl __Cr_allocator_shared_ptr_TestInfo_41b81 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __Cr_shared_ptr_TestInfo_70141, __n: usize) {
        __Cr___libcpp_deallocate_shared_ptr_TestInfo_shared_ptr_TestInfo_ptr___element_count_usize_5_ee371(
            __p,
            __n,
            align_of::<__Cr_shared_ptr_TestInfo_70141>(),
        );
    }
}

impl __Cr_allocator_shared_ptr_TestInfo_a593d {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __Cr_shared_ptr_TestInfo_d1edd, __n: usize) {
        __Cr___libcpp_deallocate_shared_ptr_TestInfo_shared_ptr_TestInfo_ptr___element_count_usize_5_8a2c3(
            __p,
            __n,
            align_of::<__Cr_shared_ptr_TestInfo_d1edd>(),
        );
    }
}

impl __Cr_allocator_shared_ptr_TestInfo_584f1 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __Cr_shared_ptr_TestInfo_dd7a5, __n: usize) {
        __Cr___libcpp_deallocate_shared_ptr_TestInfo_shared_ptr_TestInfo_ptr___element_count_usize_5_94770(
            __p,
            __n,
            align_of::<__Cr_shared_ptr_TestInfo_dd7a5>(),
        );
    }
}

impl __Cr_allocator_shared_ptr_TestInfo_6a51f {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __Cr_shared_ptr_TestInfo_292c7, __n: usize) {
        __Cr___libcpp_deallocate_shared_ptr_TestInfo_shared_ptr_TestInfo_ptr___element_count_usize_5_29ae2(
            __p,
            __n,
            align_of::<__Cr_shared_ptr_TestInfo_292c7>(),
        );
    }
}

impl __Cr_allocator_shared_ptr_TestInfo_cb8e5 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __Cr_shared_ptr_TestInfo_b1149, __n: usize) {
        __Cr___libcpp_deallocate_shared_ptr_TestInfo_shared_ptr_TestInfo_ptr___element_count_usize_5_966a0(
            __p,
            __n,
            align_of::<__Cr_shared_ptr_TestInfo_b1149>(),
        );
    }
}

impl __Cr_allocator_shared_ptr_TestInfo_57e34 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __Cr_shared_ptr_TestInfo_58c94, __n: usize) {
        __Cr___libcpp_deallocate_shared_ptr_TestInfo_shared_ptr_TestInfo_ptr___element_count_usize_5_ecffc(
            __p,
            __n,
            align_of::<__Cr_shared_ptr_TestInfo_58c94>(),
        );
    }
}

impl __Cr_allocator_shared_ptr_TestInfo_2511b {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __Cr_shared_ptr_TestInfo_47978, __n: usize) {
        __Cr___libcpp_deallocate_shared_ptr_TestInfo_shared_ptr_TestInfo_ptr___element_count_usize_5_e9d1b(
            __p,
            __n,
            align_of::<__Cr_shared_ptr_TestInfo_47978>(),
        );
    }
}

impl __Cr_allocator_shared_ptr_TestInfo_9aaa4 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __Cr_shared_ptr_TestInfo_a4fb9, __n: usize) {
        __Cr___libcpp_deallocate_shared_ptr_TestInfo_shared_ptr_TestInfo_ptr___element_count_usize_5_329b8(
            __p,
            __n,
            align_of::<__Cr_shared_ptr_TestInfo_a4fb9>(),
        );
    }
}

impl __Cr_allocator_shared_ptr_TestInfo_094b5 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __Cr_shared_ptr_TestInfo_8fbc1, __n: usize) {
        __Cr___libcpp_deallocate_shared_ptr_TestInfo_shared_ptr_TestInfo_ptr___element_count_usize_5_1afc0(
            __p,
            __n,
            align_of::<__Cr_shared_ptr_TestInfo_8fbc1>(),
        );
    }
}

impl __Cr_allocator_shared_ptr_TestInfo_6ce2e {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __Cr_shared_ptr_TestInfo_acf37, __n: usize) {
        __Cr___libcpp_deallocate_shared_ptr_TestInfo_shared_ptr_TestInfo_ptr___element_count_usize_5_80c79(
            __p,
            __n,
            align_of::<__Cr_shared_ptr_TestInfo_acf37>(),
        );
    }
}

impl __Cr_allocator_shared_ptr_TestInfo_14141 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __Cr_shared_ptr_TestInfo_e733f, __n: usize) {
        __Cr___libcpp_deallocate_shared_ptr_TestInfo_shared_ptr_TestInfo_ptr___element_count_usize_5_78c95(
            __p,
            __n,
            align_of::<__Cr_shared_ptr_TestInfo_e733f>(),
        );
    }
}

impl __Cr_allocator_shared_ptr_TestInfo_1d3bc {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __Cr_shared_ptr_TestInfo_906d9, __n: usize) {
        __Cr___libcpp_deallocate_shared_ptr_TestInfo_shared_ptr_TestInfo_ptr___element_count_usize_5_d65ad(
            __p,
            __n,
            align_of::<__Cr_shared_ptr_TestInfo_906d9>(),
        );
    }
}

impl __Cr_allocator_shared_ptr_TestInfo_69515 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __Cr_shared_ptr_TestInfo_36875, __n: usize) {
        __Cr___libcpp_deallocate_shared_ptr_TestInfo_shared_ptr_TestInfo_ptr___element_count_usize_5_22373(
            __p,
            __n,
            align_of::<__Cr_shared_ptr_TestInfo_36875>(),
        );
    }
}

impl __Cr_allocator_shared_ptr_TestInfo_77cfb {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __Cr_shared_ptr_TestInfo_ac99e, __n: usize) {
        __Cr___libcpp_deallocate_shared_ptr_TestInfo_shared_ptr_TestInfo_ptr___element_count_usize_5_9dee7(
            __p,
            __n,
            align_of::<__Cr_shared_ptr_TestInfo_ac99e>(),
        );
    }
}

impl __Cr_allocator_shared_ptr_TestInfo_ded6c {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __Cr_shared_ptr_TestInfo_d00de, __n: usize) {
        __Cr___libcpp_deallocate_shared_ptr_TestInfo_shared_ptr_TestInfo_ptr___element_count_usize_5_c83b7(
            __p,
            __n,
            align_of::<__Cr_shared_ptr_TestInfo_d00de>(),
        );
    }
}

impl __Cr_allocator_shared_ptr_TestInfo_f08de {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __Cr_shared_ptr_TestInfo_03b8b, __n: usize) {
        __Cr___libcpp_deallocate_shared_ptr_TestInfo_shared_ptr_TestInfo_ptr___element_count_usize_5_3a230(
            __p,
            __n,
            align_of::<__Cr_shared_ptr_TestInfo_03b8b>(),
        );
    }
}

impl __Cr_allocator_shared_ptr_TestInfo_03c28 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __Cr_shared_ptr_TestInfo_f29e3, __n: usize) {
        __Cr___libcpp_deallocate_shared_ptr_TestInfo_shared_ptr_TestInfo_ptr___element_count_usize_5_c8d32(
            __p,
            __n,
            align_of::<__Cr_shared_ptr_TestInfo_f29e3>(),
        );
    }
}

impl __Cr_allocator_shared_ptr_TestInfo_626b4 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __Cr_shared_ptr_TestInfo_01db1, __n: usize) {
        __Cr___libcpp_deallocate_shared_ptr_TestInfo_shared_ptr_TestInfo_ptr___element_count_usize_5_18b21(
            __p,
            __n,
            align_of::<__Cr_shared_ptr_TestInfo_01db1>(),
        );
    }
}

impl __Cr_allocator_shared_ptr_TestInfo_dd6b8 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __Cr_shared_ptr_TestInfo_26190, __n: usize) {
        __Cr___libcpp_deallocate_shared_ptr_TestInfo_shared_ptr_TestInfo_ptr___element_count_usize_5_7c856(
            __p,
            __n,
            align_of::<__Cr_shared_ptr_TestInfo_26190>(),
        );
    }
}

impl __Cr_allocator_shared_ptr_TestInfo_c9bd9 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __Cr_shared_ptr_TestInfo_99cfa, __n: usize) {
        __Cr___libcpp_deallocate_shared_ptr_TestInfo_shared_ptr_TestInfo_ptr___element_count_usize_5_e18cd(
            __p,
            __n,
            align_of::<__Cr_shared_ptr_TestInfo_99cfa>(),
        );
    }
}

impl __Cr_allocator_shared_ptr_TestInfo_01699 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __Cr_shared_ptr_TestInfo_9a36f, __n: usize) {
        __Cr___libcpp_deallocate_shared_ptr_TestInfo_shared_ptr_TestInfo_ptr___element_count_usize_5_2ab15(
            __p,
            __n,
            align_of::<__Cr_shared_ptr_TestInfo_9a36f>(),
        );
    }
}

impl __Cr_allocator_shared_ptr_TestInfo_d9503 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __Cr_shared_ptr_TestInfo_89a4d, __n: usize) {
        __Cr___libcpp_deallocate_shared_ptr_TestInfo_shared_ptr_TestInfo_ptr___element_count_usize_5_ab491(
            __p,
            __n,
            align_of::<__Cr_shared_ptr_TestInfo_89a4d>(),
        );
    }
}

impl __Cr_allocator_shared_ptr_TestInfo_e0e62 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __Cr_shared_ptr_TestInfo_22a01, __n: usize) {
        __Cr___libcpp_deallocate_shared_ptr_TestInfo_shared_ptr_TestInfo_ptr___element_count_usize_5_f9cf2(
            __p,
            __n,
            align_of::<__Cr_shared_ptr_TestInfo_22a01>(),
        );
    }
}

impl __Cr_allocator_shared_ptr_TestInfo_fb6b8 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __Cr_shared_ptr_TestInfo_b693c, __n: usize) {
        __Cr___libcpp_deallocate_shared_ptr_TestInfo_shared_ptr_TestInfo_ptr___element_count_usize_5_86ba9(
            __p,
            __n,
            align_of::<__Cr_shared_ptr_TestInfo_b693c>(),
        );
    }
}

impl __Cr_allocator_shared_ptr_TestInfo_5f218 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __Cr_shared_ptr_TestInfo_42626, __n: usize) {
        __Cr___libcpp_deallocate_shared_ptr_TestInfo_shared_ptr_TestInfo_ptr___element_count_usize_5_b0265(
            __p,
            __n,
            align_of::<__Cr_shared_ptr_TestInfo_42626>(),
        );
    }
}

impl __Cr_allocator_shared_ptr_TestInfo_0f17a {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __Cr_shared_ptr_TestInfo_4a05c, __n: usize) {
        __Cr___libcpp_deallocate_shared_ptr_TestInfo_shared_ptr_TestInfo_ptr___element_count_usize_5_3c2fc(
            __p,
            __n,
            align_of::<__Cr_shared_ptr_TestInfo_4a05c>(),
        );
    }
}

impl __Cr_allocator_shared_ptr_TestInfo_37044 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __Cr_shared_ptr_TestInfo_012c5, __n: usize) {
        __Cr___libcpp_deallocate_shared_ptr_TestInfo_shared_ptr_TestInfo_ptr___element_count_usize_5_46e46(
            __p,
            __n,
            align_of::<__Cr_shared_ptr_TestInfo_012c5>(),
        );
    }
}

impl allocator_tuple_bool {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut tuple_bool, __n: usize) {
        __libcpp_deallocate_tuple_bool(__p, __n, align_of::<tuple_bool>());
    }
}

impl allocator_tuple_i8 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut tuple_i8, __n: usize) {
        __libcpp_deallocate_tuple_i8(__p, __n, align_of::<tuple_i8>());
    }
}

impl allocator_tuple_const_i8_ptr_i32 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut tuple_const_i8_ptr_i32, __n: usize) {
        __libcpp_deallocate_tuple_const_i8_ptr_i32(__p, __n, align_of::<tuple_const_i8_ptr_i32>());
    }
}

impl allocator_tuple_f64 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut tuple_f64, __n: usize) {
        __libcpp_deallocate_tuple_f64(__p, __n, align_of::<tuple_f64>());
    }
}

impl allocator_df65 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut tuple_CopyableAny_7dda, __n: usize) {
        __libcpp_deallocate_db30(__p, __n, align_of::<tuple_CopyableAny_7dda>());
    }
}

impl allocator_0c54 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut tuple_CopyableAny_aefe, __n: usize) {
        __libcpp_deallocate_cfd1(__p, __n, align_of::<tuple_CopyableAny_aefe>());
    }
}

impl allocator_tuple_CopyableAny_CopyableAny {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut tuple_CopyableAny_CopyableAny, __n: usize) {
        __libcpp_deallocate_tuple_CopyableAny_CopyableAny(__p, __n, align_of::<tuple_CopyableAny_CopyableAny>());
    }
}

impl allocator_tuple_CopyableAny {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut tuple_CopyableAny, __n: usize) {
        __libcpp_deallocate_tuple_CopyableAny(__p, __n, align_of::<tuple_CopyableAny>());
    }
}

impl allocator_a6e7 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut tuple_b38f, __n: usize) {
        __libcpp_deallocate_2396(__p, __n, align_of::<tuple_b38f>());
    }
}

impl allocator_cd9a {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut tuple_1705, __n: usize) {
        __libcpp_deallocate_d55e(__p, __n, align_of::<tuple_1705>());
    }
}

impl allocator_d5ef {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut tuple_c20e, __n: usize) {
        __libcpp_deallocate_eae4(__p, __n, align_of::<tuple_c20e>());
    }
}

impl allocator_b739 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut tuple_5abf, __n: usize) {
        __libcpp_deallocate_8124(__p, __n, align_of::<tuple_5abf>());
    }
}

impl allocator_7c77 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut tuple_8723, __n: usize) {
        __libcpp_deallocate_ab56(__p, __n, align_of::<tuple_8723>());
    }
}

impl allocator_2225 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut tuple_59c5, __n: usize) {
        __libcpp_deallocate_9fb5(__p, __n, align_of::<tuple_59c5>());
    }
}

impl allocator_2503 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut tuple_cefd, __n: usize) {
        __libcpp_deallocate_8496(__p, __n, align_of::<tuple_cefd>());
    }
}

impl allocator_36b4 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut tuple_225c, __n: usize) {
        __libcpp_deallocate_a7e0(__p, __n, align_of::<tuple_225c>());
    }
}

impl allocator_7137 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut tuple_292b, __n: usize) {
        __libcpp_deallocate_02e8(__p, __n, align_of::<tuple_292b>());
    }
}

impl allocator_tuple_ElementOfImplCorpusType_u8 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut tuple_ElementOfImplCorpusType_u8, __n: usize) {
        __libcpp_deallocate_tuple_ElementOfImplCorpusType_u8(__p, __n, align_of::<tuple_ElementOfImplCorpusType_u8>());
    }
}

impl allocator_tuple_ElementOfImplCorpusType {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut tuple_ElementOfImplCorpusType, __n: usize) {
        __libcpp_deallocate_tuple_ElementOfImplCorpusType(__p, __n, align_of::<tuple_ElementOfImplCorpusType>());
    }
}

impl allocator_dc00 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut tuple_ASTNode_CopyableAny_CopyableAny, __n: usize) {
        __libcpp_deallocate_5a97(__p, __n, align_of::<tuple_ASTNode_CopyableAny_CopyableAny>());
    }
}

impl allocator_tuple_i32_i32_tuple_i32 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut tuple_i32_i32_tuple_i32, __n: usize) {
        __libcpp_deallocate_tuple_i32_i32_tuple_i32(__p, __n, align_of::<tuple_i32_i32_tuple_i32>());
    }
}

impl allocator_tuple_i32_i32_vector_u8_bool {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut tuple_i32_i32_vector_u8_bool, __n: usize) {
        __libcpp_deallocate_tuple_i32_i32_vector_u8_bool(__p, __n, align_of::<tuple_i32_i32_vector_u8_bool>());
    }
}

impl allocator_tuple_i32_i32_vector_u8 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut tuple_i32_i32_vector_u8, __n: usize) {
        __libcpp_deallocate_tuple_i32_i32_vector_u8(__p, __n, align_of::<tuple_i32_i32_vector_u8>());
    }
}

impl allocator_tuple_i32 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut tuple_i32, __n: usize) {
        __libcpp_deallocate_tuple_i32(__p, __n, align_of::<tuple_i32>());
    }
}

impl allocator_tuple_array_i32_4 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut tuple_array_i32_4, __n: usize) {
        __libcpp_deallocate_tuple_array_i32_4(__p, __n, align_of::<tuple_array_i32_4>());
    }
}

impl allocator_d62b {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut tuple_array_Simd128_4_a123, __n: usize) {
        __libcpp_deallocate_af2d(__p, __n, align_of::<tuple_array_Simd128_4_a123>());
    }
}

impl allocator_tuple_list_CopyableAny {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut tuple_list_CopyableAny, __n: usize) {
        __libcpp_deallocate_tuple_list_CopyableAny(__p, __n, align_of::<tuple_list_CopyableAny>());
    }
}

impl allocator_tuple_list_i32_list_i32 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut tuple_list_i32_list_i32, __n: usize) {
        __libcpp_deallocate_tuple_list_i32_list_i32(__p, __n, align_of::<tuple_list_i32_list_i32>());
    }
}

impl allocator_d7fb {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut tuple_fff1, __n: usize) {
        __libcpp_deallocate_2e27(__p, __n, align_of::<tuple_fff1>());
    }
}

impl allocator_24fb {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut tuple_list_tuple_string_CopyableAny, __n: usize) {
        __libcpp_deallocate_7ca2(__p, __n, align_of::<tuple_list_tuple_string_CopyableAny>());
    }
}

impl allocator_dde4 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut tuple_4b37, __n: usize) {
        __libcpp_deallocate_4e19(__p, __n, align_of::<tuple_4b37>());
    }
}

impl allocator_07af {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut tuple_7018, __n: usize) {
        __libcpp_deallocate_f9f0(__p, __n, align_of::<tuple_7018>());
    }
}

impl allocator_1f0c {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut tuple_a178, __n: usize) {
        __libcpp_deallocate_42fd(__p, __n, align_of::<tuple_a178>());
    }
}

impl allocator_4b70 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut tuple_5bd2, __n: usize) {
        __libcpp_deallocate_92ec(__p, __n, align_of::<tuple_5bd2>());
    }
}

impl allocator_63d3 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut tuple_44cc, __n: usize) {
        __libcpp_deallocate_1190(__p, __n, align_of::<tuple_44cc>());
    }
}

impl allocator_tuple_set_i32_set_i32 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut tuple_set_i32_set_i32, __n: usize) {
        __libcpp_deallocate_tuple_set_i32_set_i32(__p, __n, align_of::<tuple_set_i32_set_i32>());
    }
}

impl allocator_tuple_string_CopyableAny {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut tuple_string_CopyableAny, __n: usize) {
        __libcpp_deallocate_tuple_string_CopyableAny(__p, __n, align_of::<tuple_string_CopyableAny>());
    }
}

impl allocator_tuple_string_string {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut tuple_string_string, __n: usize) {
        __libcpp_deallocate_tuple_string_string(__p, __n, align_of::<tuple_string_string>());
    }
}

impl allocator_tuple_string_Flags_vector_u8 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut tuple_string_Flags_vector_u8, __n: usize) {
        __libcpp_deallocate_tuple_string_Flags_vector_u8(__p, __n, align_of::<tuple_string_Flags_vector_u8>());
    }
}

impl allocator_tuple_string_Flags_vector_u16 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut tuple_string_Flags_vector_u16, __n: usize) {
        __libcpp_deallocate_tuple_string_Flags_vector_u16(__p, __n, align_of::<tuple_string_Flags_vector_u16>());
    }
}

impl allocator_tuple_string {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut tuple_string, __n: usize) {
        __libcpp_deallocate_tuple_string(__p, __n, align_of::<tuple_string>());
    }
}

impl allocator_2c53 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut tuple_8356, __n: usize) {
        __libcpp_deallocate_aea1(__p, __n, align_of::<tuple_8356>());
    }
}

impl allocator_tuple_tuple_CopyableAny {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut tuple_tuple_CopyableAny, __n: usize) {
        __libcpp_deallocate_tuple_tuple_CopyableAny(__p, __n, align_of::<tuple_tuple_CopyableAny>());
    }
}

impl allocator_419f {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut tuple_tuple_ElementOfImplCorpusType, __n: usize) {
        __libcpp_deallocate_04f6(__p, __n, align_of::<tuple_tuple_ElementOfImplCorpusType>());
    }
}

impl allocator_2ed2 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut tuple_59d1, __n: usize) {
        __libcpp_deallocate_ef51(__p, __n, align_of::<tuple_59d1>());
    }
}

impl allocator_2980 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut tuple_07ea, __n: usize) {
        __libcpp_deallocate_3eeb(__p, __n, align_of::<tuple_07ea>());
    }
}

impl allocator_356a {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut tuple_e895, __n: usize) {
        __libcpp_deallocate_d148(__p, __n, align_of::<tuple_e895>());
    }
}

impl allocator_72b9 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut tuple_7caf, __n: usize) {
        __libcpp_deallocate_dda2(__p, __n, align_of::<tuple_7caf>());
    }
}

impl allocator_11ad {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut tuple_8365, __n: usize) {
        __libcpp_deallocate_9b17(__p, __n, align_of::<tuple_8365>());
    }
}

impl allocator_cdb2 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut tuple_d73d, __n: usize) {
        __libcpp_deallocate_7db2(__p, __n, align_of::<tuple_d73d>());
    }
}

impl allocator_d625 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut tuple_f893, __n: usize) {
        __libcpp_deallocate_9799(__p, __n, align_of::<tuple_f893>());
    }
}

impl allocator_tuple_variant_Flag_Flag {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut tuple_variant_Flag_Flag, __n: usize) {
        __libcpp_deallocate_tuple_variant_Flag_Flag(__p, __n, align_of::<tuple_variant_Flag_Flag>());
    }
}

impl allocator_tuple_vector_i32_i32 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut tuple_vector_i32_i32, __n: usize) {
        __libcpp_deallocate_tuple_vector_i32_i32(__p, __n, align_of::<tuple_vector_i32_i32>());
    }
}

impl allocator_tuple_vector_Module {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut tuple_vector_Module, __n: usize) {
        __libcpp_deallocate_tuple_vector_Module(__p, __n, align_of::<tuple_vector_Module>());
    }
}

impl allocator_tuple_u8_ElementOfImplCorpusType {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut tuple_u8_ElementOfImplCorpusType, __n: usize) {
        __libcpp_deallocate_tuple_u8_ElementOfImplCorpusType(__p, __n, align_of::<tuple_u8_ElementOfImplCorpusType>());
    }
}

impl allocator_tuple_u32 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut tuple_u32, __n: usize) {
        __libcpp_deallocate_tuple_u32(__p, __n, align_of::<tuple_u32>());
    }
}

impl allocator_tuple_ModuleGraphSpec {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut tuple_ModuleGraphSpec, __n: usize) {
        __libcpp_deallocate_tuple_ModuleGraphSpec(__p, __n, align_of::<tuple_ModuleGraphSpec>());
    }
}

impl allocator_9bb9 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut tuple_WasmOpcode_7741, __n: usize) {
        __libcpp_deallocate_fb27(__p, __n, align_of::<tuple_WasmOpcode_7741>());
    }
}

impl allocator_tuple_WasmOpcode_Float32_Float32 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut tuple_WasmOpcode_Float32_Float32, __n: usize) {
        __libcpp_deallocate_tuple_WasmOpcode_Float32_Float32(__p, __n, align_of::<tuple_WasmOpcode_Float32_Float32>());
    }
}

impl allocator_tuple_WasmOpcode_Float32 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut tuple_WasmOpcode_Float32, __n: usize) {
        __libcpp_deallocate_tuple_WasmOpcode_Float32(__p, __n, align_of::<tuple_WasmOpcode_Float32>());
    }
}

impl allocator_8319 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut tuple_WasmOpcode_ca5a, __n: usize) {
        __libcpp_deallocate_9859(__p, __n, align_of::<tuple_WasmOpcode_ca5a>());
    }
}

impl allocator_ddf8 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut tuple_WasmOpcode_913c, __n: usize) {
        __libcpp_deallocate_3402(__p, __n, align_of::<tuple_WasmOpcode_913c>());
    }
}

impl allocator_369f {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut tuple_WasmOpcode_25df, __n: usize) {
        __libcpp_deallocate_b3c6(__p, __n, align_of::<tuple_WasmOpcode_25df>());
    }
}

impl allocator_unique_ptr_MutexTestThread {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut unique_ptr_MutexTestThread, __n: usize) {
        __libcpp_deallocate_unique_ptr_MutexTestThread(__p, __n, align_of::<unique_ptr_MutexTestThread>());
    }
}

impl allocator_unique_ptr_i32 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut unique_ptr_i32, __n: usize) {
        __libcpp_deallocate_unique_ptr_i32(__p, __n, align_of::<unique_ptr_i32>());
    }
}

impl allocator_unique_ptr_u8_array {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut unique_ptr_u8_array, __n: usize) {
        __libcpp_deallocate_unique_ptr_u8_array(__p, __n, align_of::<unique_ptr_u8_array>());
    }
}

impl allocator_unique_ptr_u32 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut unique_ptr_u32, __n: usize) {
        __libcpp_deallocate_unique_ptr_u32(__p, __n, align_of::<unique_ptr_u32>());
    }
}

impl allocator_unique_ptr_DeserializeThread {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut unique_ptr_DeserializeThread, __n: usize) {
        __libcpp_deallocate_unique_ptr_DeserializeThread(__p, __n, align_of::<unique_ptr_DeserializeThread>());
    }
}

impl allocator_unique_ptr_MergeThread {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut unique_ptr_MergeThread, __n: usize) {
        __libcpp_deallocate_unique_ptr_MergeThread(__p, __n, align_of::<unique_ptr_MergeThread>());
    }
}

impl allocator_unique_ptr_CachedData {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut unique_ptr_CachedData, __n: usize) {
        __libcpp_deallocate_unique_ptr_CachedData(__p, __n, align_of::<unique_ptr_CachedData>());
    }
}

impl allocator_unique_ptr_ConsumeCodeCacheTask {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut unique_ptr_ConsumeCodeCacheTask, __n: usize) {
        __libcpp_deallocate_unique_ptr_ConsumeCodeCacheTask(__p, __n, align_of::<unique_ptr_ConsumeCodeCacheTask>());
    }
}

impl allocator_a669 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut unique_ptr_ConcurrentAllocationThread, __n: usize) {
        __libcpp_deallocate_f86f(__p, __n, align_of::<unique_ptr_ConcurrentAllocationThread>());
    }
}

impl allocator_1dbf {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut unique_ptr_IdentityMapOnClientThread, __n: usize) {
        __libcpp_deallocate_58f6(__p, __n, align_of::<unique_ptr_IdentityMapOnClientThread>());
    }
}

impl allocator_unique_ptr_InfiniteLooperThread {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut unique_ptr_InfiniteLooperThread, __n: usize) {
        __libcpp_deallocate_unique_ptr_InfiniteLooperThread(__p, __n, align_of::<unique_ptr_InfiniteLooperThread>());
    }
}

impl allocator_1c93 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut unique_ptr_9903, __n: usize) {
        __libcpp_deallocate_55d0(__p, __n, align_of::<unique_ptr_9903>());
    }
}

impl allocator_bedc {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut unique_ptr_SharedFixedArrayAllocationThread, __n: usize) {
        __libcpp_deallocate_4f75(__p, __n, align_of::<unique_ptr_SharedFixedArrayAllocationThread>());
    }
}

impl allocator_2981 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut unique_ptr_c5fa, __n: usize) {
        __libcpp_deallocate_00f1(__p, __n, align_of::<unique_ptr_c5fa>());
    }
}

impl allocator_329d {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut unique_ptr_SharedMapSpaceAllocationThread, __n: usize) {
        __libcpp_deallocate_66de(__p, __n, align_of::<unique_ptr_SharedMapSpaceAllocationThread>());
    }
}

impl allocator_589b {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut unique_ptr_SharedOldSpaceAllocationThread, __n: usize) {
        __libcpp_deallocate_50f9(__p, __n, align_of::<unique_ptr_SharedOldSpaceAllocationThread>());
    }
}

impl allocator_d9a9 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut unique_ptr_6b6d, __n: usize) {
        __libcpp_deallocate_c261(__p, __n, align_of::<unique_ptr_6b6d>());
    }
}

impl allocator_e56d {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut unique_ptr_c1d7, __n: usize) {
        __libcpp_deallocate_30eb(__p, __n, align_of::<unique_ptr_c1d7>());
    }
}

impl allocator_ed8e {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut unique_ptr_b3bc, __n: usize) {
        __libcpp_deallocate_2c0c(__p, __n, align_of::<unique_ptr_b3bc>());
    }
}

impl allocator_c60f {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut unique_ptr_TestingAssemblerBuffer, __n: usize) {
        __libcpp_deallocate_9206(__p, __n, align_of::<unique_ptr_TestingAssemblerBuffer>());
    }
}

impl allocator_c7f2 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut unique_ptr_IsolateAllocatingThread, __n: usize) {
        __libcpp_deallocate_01c4(__p, __n, align_of::<unique_ptr_IsolateAllocatingThread>());
    }
}

impl allocator_8ccc {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut variant_i8_ElementOfImplCorpusType, __n: usize) {
        __libcpp_deallocate_fc07(__p, __n, align_of::<variant_i8_ElementOfImplCorpusType>());
    }
}

impl allocator_32cd {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut variant_CopyableAny_dc04, __n: usize) {
        __libcpp_deallocate_640c(__p, __n, align_of::<variant_CopyableAny_dc04>());
    }
}

impl allocator_a290 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut variant_CopyableAny_f486, __n: usize) {
        __libcpp_deallocate_baa0(__p, __n, align_of::<variant_CopyableAny_f486>());
    }
}

impl allocator_6ab5 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut variant_ede0, __n: usize) {
        __libcpp_deallocate_7a24(__p, __n, align_of::<variant_ede0>());
    }
}

impl allocator_39d9 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut variant_ElementOfImplCorpusType_i32, __n: usize) {
        __libcpp_deallocate_6681(__p, __n, align_of::<variant_ElementOfImplCorpusType_i32>());
    }
}

impl allocator_aca7 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut variant_d3fa, __n: usize) {
        __libcpp_deallocate_4de2(__p, __n, align_of::<variant_d3fa>());
    }
}

impl allocator_c0b9 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut variant_e1d0, __n: usize) {
        __libcpp_deallocate_5ab3(__p, __n, align_of::<variant_e1d0>());
    }
}

impl allocator_e7a9 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut variant_ElementOfImplCorpusType_u32, __n: usize) {
        __libcpp_deallocate_3e76(__p, __n, align_of::<variant_ElementOfImplCorpusType_u32>());
    }
}

impl allocator_d56d {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut variant_09ab, __n: usize) {
        __libcpp_deallocate_6355(__p, __n, align_of::<variant_09ab>());
    }
}

impl allocator_856f {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut variant_00fe, __n: usize) {
        __libcpp_deallocate_10d5(__p, __n, align_of::<variant_00fe>());
    }
}

impl allocator_1975 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut variant_37e9, __n: usize) {
        __libcpp_deallocate_dc88(__p, __n, align_of::<variant_37e9>());
    }
}

impl allocator_f876 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut variant_1f78, __n: usize) {
        __libcpp_deallocate_739c(__p, __n, align_of::<variant_1f78>());
    }
}

impl allocator_variant_Flag_Flag {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut variant_Flag_Flag, __n: usize) {
        __libcpp_deallocate_variant_Flag_Flag(__p, __n, align_of::<variant_Flag_Flag>());
    }
}

impl allocator_variant_GenericKind_u32 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut variant_GenericKind_u32, __n: usize) {
        __libcpp_deallocate_variant_GenericKind_u32(__p, __n, align_of::<variant_GenericKind_u32>());
    }
}

impl allocator_4b02 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut variant_FunctionType_a37b, __n: usize) {
        __libcpp_deallocate_c94f(__p, __n, align_of::<variant_FunctionType_a37b>());
    }
}

impl allocator_variant_NumType_RefType {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut variant_NumType_RefType, __n: usize) {
        __libcpp_deallocate_variant_NumType_RefType(__p, __n, align_of::<variant_NumType_RefType>());
    }
}

impl allocator_vector_Value {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __Cr_vector_Value_e452e, __n: usize) {
        __libcpp_deallocate_vector_Value(__p, __n, align_of::<__Cr_vector_Value_e452e>());
    }
}

impl allocator_vector_LastEdgeAndCounter {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut vector_LastEdgeAndCounter, __n: usize) {
        __libcpp_deallocate_vector_LastEdgeAndCounter(__p, __n, align_of::<vector_LastEdgeAndCounter>());
    }
}

impl allocator_vector_bool {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut vector_bool, __n: usize) {
        __libcpp_deallocate_vector_bool(__p, __n, align_of::<vector_bool>());
    }
}

impl allocator_vector_Edge {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut vector_Edge, __n: usize) {
        __libcpp_deallocate_vector_Edge(__p, __n, align_of::<vector_Edge>());
    }
}

impl allocator_vector_DriverActionSpec {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut vector_DriverActionSpec, __n: usize) {
        __libcpp_deallocate_vector_DriverActionSpec(__p, __n, align_of::<vector_DriverActionSpec>());
    }
}

impl allocator_vector_EdgeSpec {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut vector_EdgeSpec, __n: usize) {
        __libcpp_deallocate_vector_EdgeSpec(__p, __n, align_of::<vector_EdgeSpec>());
    }
}

impl allocator_vector_SourceModuleSpec {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut vector_SourceModuleSpec, __n: usize) {
        __libcpp_deallocate_vector_SourceModuleSpec(__p, __n, align_of::<vector_SourceModuleSpec>());
    }
}

impl allocator_vector_StmtSpec {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut vector_StmtSpec, __n: usize) {
        __libcpp_deallocate_vector_StmtSpec(__p, __n, align_of::<vector_StmtSpec>());
    }
}

impl allocator_vector_SyntheticModuleKind {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut vector_SyntheticModuleKind, __n: usize) {
        __libcpp_deallocate_vector_SyntheticModuleKind(__p, __n, align_of::<vector_SyntheticModuleKind>());
    }
}

impl allocator_vector_FuzzBinopOp {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut vector_FuzzBinopOp, __n: usize) {
        __libcpp_deallocate_vector_FuzzBinopOp(__p, __n, align_of::<vector_FuzzBinopOp>());
    }
}

impl allocator_vector_FieldType {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut vector_FieldType, __n: usize) {
        __libcpp_deallocate_vector_FieldType(__p, __n, align_of::<vector_FieldType>());
    }
}

impl allocator_vector_Module {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut vector_Module, __n: usize) {
        __libcpp_deallocate_vector_Module(__p, __n, align_of::<vector_Module>());
    }
}

impl allocator_vector_RecursionGroup {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut vector_RecursionGroup, __n: usize) {
        __libcpp_deallocate_vector_RecursionGroup(__p, __n, align_of::<vector_RecursionGroup>());
    }
}

impl allocator_vector_SubType {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut vector_SubType, __n: usize) {
        __libcpp_deallocate_vector_SubType(__p, __n, align_of::<vector_SubType>());
    }
}

impl allocator_vector_ValType {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut vector_ValType, __n: usize) {
        __libcpp_deallocate_vector_ValType(__p, __n, align_of::<vector_ValType>());
    }
}

impl allocator_Matcher_i32_ref {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut Matcher_i32_ref, __n: usize) {
        __libcpp_deallocate_Matcher_i32_ref(__p, __n, align_of::<Matcher_i32_ref>());
    }
}

impl allocator_6cb4 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut Matcher_f37d, __n: usize) {
        __libcpp_deallocate_a93d(__p, __n, align_of::<Matcher_f37d>());
    }
}

impl allocator_Matcher_string_ref {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut Matcher_string_ref, __n: usize) {
        __libcpp_deallocate_Matcher_string_ref(__p, __n, align_of::<Matcher_string_ref>());
    }
}

impl allocator_Matcher_u8_ref {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut Matcher_u8_ref, __n: usize) {
        __libcpp_deallocate_Matcher_u8_ref(__p, __n, align_of::<Matcher_u8_ref>());
    }
}

impl allocator_Matcher_u32_ref {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut Matcher_u32_ref, __n: usize) {
        __libcpp_deallocate_Matcher_u32_ref(__p, __n, align_of::<Matcher_u32_ref>());
    }
}

impl allocator_Matcher_u16_ref {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut Matcher_u16_ref, __n: usize) {
        __libcpp_deallocate_Matcher_u16_ref(__p, __n, align_of::<Matcher_u16_ref>());
    }
}

impl allocator_Matcher_TryAbortResult_ref {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut Matcher_TryAbortResult_ref, __n: usize) {
        __libcpp_deallocate_Matcher_TryAbortResult_ref(__p, __n, align_of::<Matcher_TryAbortResult_ref>());
    }
}

impl allocator_Matcher_BasicBlock_ptr_ref {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut Matcher_BasicBlock_ptr_ref, __n: usize) {
        __libcpp_deallocate_Matcher_BasicBlock_ptr_ref(__p, __n, align_of::<Matcher_BasicBlock_ptr_ref>());
    }
}

impl allocator_Matcher_Node_ptr {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut Matcher_Node_ptr, __n: usize) {
        __libcpp_deallocate_Matcher_Node_ptr(__p, __n, align_of::<Matcher_Node_ptr>());
    }
}

impl allocator_Matcher_Node_ptr_ref {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut Matcher_Node_ptr_ref, __n: usize) {
        __libcpp_deallocate_Matcher_Node_ptr_ref(__p, __n, align_of::<Matcher_Node_ptr_ref>());
    }
}

impl __Cr_allocator_InstantiationInfo_1058b {
    #[inline]
    pub unsafe fn deallocate(
        this: *mut Self,
        __p: *mut ParameterizedTestSuiteInfo_RandomNumberGeneratorTest_InstantiationInfo,
        __n: usize,
    ) {
        __Cr___libcpp_deallocate_InstantiationInfo_InstantiationInfo_ptr___element_count_usize_53_58f7f(
            __p,
            __n,
            align_of::<ParameterizedTestSuiteInfo_RandomNumberGeneratorTest_InstantiationInfo>(),
        );
    }
}

impl __Cr_allocator_InstantiationInfo_f7089 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut ParameterizedTestSuiteInfo_d072_InstantiationInfo, __n: usize) {
        __Cr___libcpp_deallocate_InstantiationInfo_InstantiationInfo_ptr___element_count_usize_53_38ae1(
            __p,
            __n,
            align_of::<ParameterizedTestSuiteInfo_d072_InstantiationInfo>(),
        );
    }
}

impl __Cr_allocator_InstantiationInfo_c6a93 {
    #[inline]
    pub unsafe fn deallocate(
        this: *mut Self,
        __p: *mut ParameterizedTestSuiteInfo_ExperimentalFlagImplicationTest_InstantiationInfo,
        __n: usize,
    ) {
        __Cr___libcpp_deallocate_InstantiationInfo_InstantiationInfo_ptr___element_count_usize_53_b6141(
            __p,
            __n,
            align_of::<ParameterizedTestSuiteInfo_ExperimentalFlagImplicationTest_InstantiationInfo>(),
        );
    }
}

impl __Cr_allocator_InstantiationInfo_4c001 {
    #[inline]
    pub unsafe fn deallocate(
        this: *mut Self,
        __p: *mut ParameterizedTestSuiteInfo_MicrotaskQueueTest_InstantiationInfo,
        __n: usize,
    ) {
        __Cr___libcpp_deallocate_InstantiationInfo_InstantiationInfo_ptr___element_count_usize_53_cb4c6(
            __p,
            __n,
            align_of::<ParameterizedTestSuiteInfo_MicrotaskQueueTest_InstantiationInfo>(),
        );
    }
}

impl __Cr_allocator_InstantiationInfo_d342d {
    #[inline]
    pub unsafe fn deallocate(
        this: *mut Self,
        __p: *mut ParameterizedTestSuiteInfo_SlotConstraintTest_InstantiationInfo,
        __n: usize,
    ) {
        __Cr___libcpp_deallocate_InstantiationInfo_InstantiationInfo_ptr___element_count_usize_53_c34c4(
            __p,
            __n,
            align_of::<ParameterizedTestSuiteInfo_SlotConstraintTest_InstantiationInfo>(),
        );
    }
}

impl __Cr_allocator_InstantiationInfo_a0773 {
    #[inline]
    pub unsafe fn deallocate(
        this: *mut Self,
        __p: *mut ParameterizedTestSuiteInfo_CommonSharedOperatorTest_InstantiationInfo,
        __n: usize,
    ) {
        __Cr___libcpp_deallocate_InstantiationInfo_InstantiationInfo_ptr___element_count_usize_53_1a8c7(
            __p,
            __n,
            align_of::<ParameterizedTestSuiteInfo_CommonSharedOperatorTest_InstantiationInfo>(),
        );
    }
}

impl __Cr_allocator_InstantiationInfo_4d724 {
    #[inline]
    pub unsafe fn deallocate(
        this: *mut Self,
        __p: *mut ParameterizedTestSuiteInfo_JSSharedOperatorTest_InstantiationInfo,
        __n: usize,
    ) {
        __Cr___libcpp_deallocate_InstantiationInfo_InstantiationInfo_ptr___element_count_usize_53_37ab2(
            __p,
            __n,
            align_of::<ParameterizedTestSuiteInfo_JSSharedOperatorTest_InstantiationInfo>(),
        );
    }
}

impl __Cr_allocator_InstantiationInfo_77d43 {
    #[inline]
    pub unsafe fn deallocate(
        this: *mut Self,
        __p: *mut ParameterizedTestSuiteInfo_MachineLoadOperatorTest_InstantiationInfo,
        __n: usize,
    ) {
        __Cr___libcpp_deallocate_InstantiationInfo_InstantiationInfo_ptr___element_count_usize_53_b4932(
            __p,
            __n,
            align_of::<ParameterizedTestSuiteInfo_MachineLoadOperatorTest_InstantiationInfo>(),
        );
    }
}

impl __Cr_allocator_InstantiationInfo_4a470 {
    #[inline]
    pub unsafe fn deallocate(
        this: *mut Self,
        __p: *mut ParameterizedTestSuiteInfo_MachineStoreOperatorTest_InstantiationInfo,
        __n: usize,
    ) {
        __Cr___libcpp_deallocate_InstantiationInfo_InstantiationInfo_ptr___element_count_usize_53_8ab88(
            __p,
            __n,
            align_of::<ParameterizedTestSuiteInfo_MachineStoreOperatorTest_InstantiationInfo>(),
        );
    }
}

impl __Cr_allocator_InstantiationInfo_d04da {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut ParameterizedTestSuiteInfo_9591_InstantiationInfo, __n: usize) {
        __Cr___libcpp_deallocate_InstantiationInfo_InstantiationInfo_ptr___element_count_usize_53_da2c8(
            __p,
            __n,
            align_of::<ParameterizedTestSuiteInfo_9591_InstantiationInfo>(),
        );
    }
}

impl __Cr_allocator_InstantiationInfo_4c1fc {
    #[inline]
    pub unsafe fn deallocate(
        this: *mut Self,
        __p: *mut ParameterizedTestSuiteInfo_SimplifiedPureOperatorTest_InstantiationInfo,
        __n: usize,
    ) {
        __Cr___libcpp_deallocate_InstantiationInfo_InstantiationInfo_ptr___element_count_usize_53_b0bb2(
            __p,
            __n,
            align_of::<ParameterizedTestSuiteInfo_SimplifiedPureOperatorTest_InstantiationInfo>(),
        );
    }
}

impl __Cr_allocator_InstantiationInfo_c19dc {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut ParameterizedTestSuiteInfo_cc61_InstantiationInfo, __n: usize) {
        __Cr___libcpp_deallocate_InstantiationInfo_InstantiationInfo_ptr___element_count_usize_53_22aaa(
            __p,
            __n,
            align_of::<ParameterizedTestSuiteInfo_cc61_InstantiationInfo>(),
        );
    }
}

impl __Cr_allocator_InstantiationInfo_c462e {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut ParameterizedTestSuiteInfo_1ec9_InstantiationInfo, __n: usize) {
        __Cr___libcpp_deallocate_InstantiationInfo_InstantiationInfo_ptr___element_count_usize_53_01a99(
            __p,
            __n,
            align_of::<ParameterizedTestSuiteInfo_1ec9_InstantiationInfo>(),
        );
    }
}

impl __Cr_allocator_InstantiationInfo_c37ff {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut ParameterizedTestSuiteInfo_f291_InstantiationInfo, __n: usize) {
        __Cr___libcpp_deallocate_InstantiationInfo_InstantiationInfo_ptr___element_count_usize_53_0b836(
            __p,
            __n,
            align_of::<ParameterizedTestSuiteInfo_f291_InstantiationInfo>(),
        );
    }
}

impl __Cr_allocator_InstantiationInfo_b4e96 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut ParameterizedTestSuiteInfo_d5b8_InstantiationInfo, __n: usize) {
        __Cr___libcpp_deallocate_InstantiationInfo_InstantiationInfo_ptr___element_count_usize_53_467ee(
            __p,
            __n,
            align_of::<ParameterizedTestSuiteInfo_d5b8_InstantiationInfo>(),
        );
    }
}

impl __Cr_allocator_InstantiationInfo_1c79e {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut ParameterizedTestSuiteInfo_e542_InstantiationInfo, __n: usize) {
        __Cr___libcpp_deallocate_InstantiationInfo_InstantiationInfo_ptr___element_count_usize_53_b6f50(
            __p,
            __n,
            align_of::<ParameterizedTestSuiteInfo_e542_InstantiationInfo>(),
        );
    }
}

impl __Cr_allocator_InstantiationInfo_57bc6 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut ParameterizedTestSuiteInfo_6b70_InstantiationInfo, __n: usize) {
        __Cr___libcpp_deallocate_InstantiationInfo_InstantiationInfo_ptr___element_count_usize_53_2c857(
            __p,
            __n,
            align_of::<ParameterizedTestSuiteInfo_6b70_InstantiationInfo>(),
        );
    }
}

impl __Cr_allocator_InstantiationInfo_6feea {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut ParameterizedTestSuiteInfo_a031_InstantiationInfo, __n: usize) {
        __Cr___libcpp_deallocate_InstantiationInfo_InstantiationInfo_ptr___element_count_usize_53_cfeda(
            __p,
            __n,
            align_of::<ParameterizedTestSuiteInfo_a031_InstantiationInfo>(),
        );
    }
}

impl __Cr_allocator_InstantiationInfo_8782a {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut ParameterizedTestSuiteInfo_35d5_InstantiationInfo, __n: usize) {
        __Cr___libcpp_deallocate_InstantiationInfo_InstantiationInfo_ptr___element_count_usize_53_14fe9(
            __p,
            __n,
            align_of::<ParameterizedTestSuiteInfo_35d5_InstantiationInfo>(),
        );
    }
}

impl __Cr_allocator_InstantiationInfo_e7b66 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut ParameterizedTestSuiteInfo_86e2_InstantiationInfo, __n: usize) {
        __Cr___libcpp_deallocate_InstantiationInfo_InstantiationInfo_ptr___element_count_usize_53_ad596(
            __p,
            __n,
            align_of::<ParameterizedTestSuiteInfo_86e2_InstantiationInfo>(),
        );
    }
}

impl __Cr_allocator_InstantiationInfo_272bc {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut ParameterizedTestSuiteInfo_ab71_InstantiationInfo, __n: usize) {
        __Cr___libcpp_deallocate_InstantiationInfo_InstantiationInfo_ptr___element_count_usize_53_c3b62(
            __p,
            __n,
            align_of::<ParameterizedTestSuiteInfo_ab71_InstantiationInfo>(),
        );
    }
}

impl __Cr_allocator_InstantiationInfo_c0681 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut ParameterizedTestSuiteInfo_6818_InstantiationInfo, __n: usize) {
        __Cr___libcpp_deallocate_InstantiationInfo_InstantiationInfo_ptr___element_count_usize_53_524de(
            __p,
            __n,
            align_of::<ParameterizedTestSuiteInfo_6818_InstantiationInfo>(),
        );
    }
}

impl __Cr_allocator_InstantiationInfo_2ca35 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut ParameterizedTestSuiteInfo_ee71_InstantiationInfo, __n: usize) {
        __Cr___libcpp_deallocate_InstantiationInfo_InstantiationInfo_ptr___element_count_usize_53_f98e1(
            __p,
            __n,
            align_of::<ParameterizedTestSuiteInfo_ee71_InstantiationInfo>(),
        );
    }
}

impl __Cr_allocator_InstantiationInfo_b09ba {
    #[inline]
    pub unsafe fn deallocate(
        this: *mut Self,
        __p: *mut ParameterizedTestSuiteInfo_BytecodeGeneratorTest_InstantiationInfo,
        __n: usize,
    ) {
        __Cr___libcpp_deallocate_InstantiationInfo_InstantiationInfo_ptr___element_count_usize_53_a6470(
            __p,
            __n,
            align_of::<ParameterizedTestSuiteInfo_BytecodeGeneratorTest_InstantiationInfo>(),
        );
    }
}

impl __Cr_allocator_InstantiationInfo_2600a {
    #[inline]
    pub unsafe fn deallocate(
        this: *mut Self,
        __p: *mut ParameterizedTestSuiteInfo_SourcePositionTest_InstantiationInfo,
        __n: usize,
    ) {
        __Cr___libcpp_deallocate_InstantiationInfo_InstantiationInfo_ptr___element_count_usize_53_8ff3a(
            __p,
            __n,
            align_of::<ParameterizedTestSuiteInfo_SourcePositionTest_InstantiationInfo>(),
        );
    }
}

impl __Cr_allocator_InstantiationInfo_ccda7 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut ParameterizedTestSuiteInfo_9090_InstantiationInfo, __n: usize) {
        __Cr___libcpp_deallocate_InstantiationInfo_InstantiationInfo_ptr___element_count_usize_53_7bbf4(
            __p,
            __n,
            align_of::<ParameterizedTestSuiteInfo_9090_InstantiationInfo>(),
        );
    }
}

impl __Cr_allocator_InstantiationInfo_9bea0 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut ParameterizedTestSuiteInfo_e22d_InstantiationInfo, __n: usize) {
        __Cr___libcpp_deallocate_InstantiationInfo_InstantiationInfo_ptr___element_count_usize_53_9ab93(
            __p,
            __n,
            align_of::<ParameterizedTestSuiteInfo_e22d_InstantiationInfo>(),
        );
    }
}

impl __Cr_allocator_InstantiationInfo_4cebd {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut ParameterizedTestSuiteInfo_8d2e_InstantiationInfo, __n: usize) {
        __Cr___libcpp_deallocate_InstantiationInfo_InstantiationInfo_ptr___element_count_usize_53_c09cf(
            __p,
            __n,
            align_of::<ParameterizedTestSuiteInfo_8d2e_InstantiationInfo>(),
        );
    }
}

impl __Cr_allocator_InstantiationInfo_6e622 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut ParameterizedTestSuiteInfo_03b1_InstantiationInfo, __n: usize) {
        __Cr___libcpp_deallocate_InstantiationInfo_InstantiationInfo_ptr___element_count_usize_53_f798a(
            __p,
            __n,
            align_of::<ParameterizedTestSuiteInfo_03b1_InstantiationInfo>(),
        );
    }
}

impl __Cr_allocator_InstantiationInfo_60d85 {
    #[inline]
    pub unsafe fn deallocate(
        this: *mut Self,
        __p: *mut ParameterizedTestSuiteInfo_FunctionBodyDecoderTestTable64_InstantiationInfo,
        __n: usize,
    ) {
        __Cr___libcpp_deallocate_InstantiationInfo_InstantiationInfo_ptr___element_count_usize_53_cacdd(
            __p,
            __n,
            align_of::<ParameterizedTestSuiteInfo_FunctionBodyDecoderTestTable64_InstantiationInfo>(),
        );
    }
}

impl __Cr_allocator_InstantiationInfo_e6f6c {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut ParameterizedTestSuiteInfo_b4c7_InstantiationInfo, __n: usize) {
        __Cr___libcpp_deallocate_InstantiationInfo_InstantiationInfo_ptr___element_count_usize_53_08b2f(
            __p,
            __n,
            align_of::<ParameterizedTestSuiteInfo_b4c7_InstantiationInfo>(),
        );
    }
}

impl __Cr_allocator_InstantiationInfo_4e9d8 {
    #[inline]
    pub unsafe fn deallocate(
        this: *mut Self,
        __p: *mut ParameterizedTestSuiteInfo_TrapHandlerTest_InstantiationInfo,
        __n: usize,
    ) {
        __Cr___libcpp_deallocate_InstantiationInfo_InstantiationInfo_ptr___element_count_usize_53_5b979(
            __p,
            __n,
            align_of::<ParameterizedTestSuiteInfo_TrapHandlerTest_InstantiationInfo>(),
        );
    }
}

impl __Cr_allocator_InstantiationInfo_43040 {
    #[inline]
    pub unsafe fn deallocate(
        this: *mut Self,
        __p: *mut ParameterizedTestSuiteInfo_WasmUseCounterTest_InstantiationInfo,
        __n: usize,
    ) {
        __Cr___libcpp_deallocate_InstantiationInfo_InstantiationInfo_ptr___element_count_usize_53_c0a7a(
            __p,
            __n,
            align_of::<ParameterizedTestSuiteInfo_WasmUseCounterTest_InstantiationInfo>(),
        );
    }
}

impl allocator_DefaultExportKind {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut DefaultExportKind, __n: usize) {
        __libcpp_deallocate_DefaultExportKind(__p, __n, align_of::<DefaultExportKind>());
    }
}

impl allocator_DriverActionKind {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut DriverActionKind, __n: usize) {
        __libcpp_deallocate_DriverActionKind(__p, __n, align_of::<DriverActionKind>());
    }
}

impl allocator_DriverActionSpec {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut DriverActionSpec, __n: usize) {
        __libcpp_deallocate_DriverActionSpec(__p, __n, align_of::<DriverActionSpec>());
    }
}

impl allocator_EdgeKind {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut EdgeKind, __n: usize) {
        __libcpp_deallocate_EdgeKind(__p, __n, align_of::<EdgeKind>());
    }
}

impl allocator_EdgeSpec {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut EdgeSpec, __n: usize) {
        __libcpp_deallocate_EdgeSpec(__p, __n, align_of::<EdgeSpec>());
    }
}

impl allocator_ModuleGraphSpec {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut ModuleGraphSpec, __n: usize) {
        __libcpp_deallocate_ModuleGraphSpec(__p, __n, align_of::<ModuleGraphSpec>());
    }
}

impl allocator_OpKind {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut OpKind, __n: usize) {
        __libcpp_deallocate_OpKind(__p, __n, align_of::<OpKind>());
    }
}

impl allocator_SourceModuleSpec {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut SourceModuleSpec, __n: usize) {
        __libcpp_deallocate_SourceModuleSpec(__p, __n, align_of::<SourceModuleSpec>());
    }
}

impl allocator_StmtSpec {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut StmtSpec, __n: usize) {
        __libcpp_deallocate_StmtSpec(__p, __n, align_of::<StmtSpec>());
    }
}

impl allocator_SyntheticModuleKind {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut SyntheticModuleKind, __n: usize) {
        __libcpp_deallocate_SyntheticModuleKind(__p, __n, align_of::<SyntheticModuleKind>());
    }
}

impl allocator_ThenExportSpec {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut ThenExportSpec, __n: usize) {
        __libcpp_deallocate_ThenExportSpec(__p, __n, align_of::<ThenExportSpec>());
    }
}

impl allocator_ThenSettleKind {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut ThenSettleKind, __n: usize) {
        __libcpp_deallocate_ThenSettleKind(__p, __n, align_of::<ThenSettleKind>());
    }
}

impl allocator_WrapperKind {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut WrapperKind, __n: usize) {
        __libcpp_deallocate_WrapperKind(__p, __n, align_of::<WrapperKind>());
    }
}

impl allocator_Global_Function {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut Global_Function, __n: usize) {
        __libcpp_deallocate_Global_Function(__p, __n, align_of::<Global_Function>());
    }
}

impl allocator_Global_Module {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut Global_Module, __n: usize) {
        __libcpp_deallocate_Global_Module(__p, __n, align_of::<Global_Module>());
    }
}

impl allocator_Isolate_ptr {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *mut Isolate, __n: usize) {
        __libcpp_deallocate_Isolate_ptr(__p, __n, align_of::<*mut Isolate>());
    }
}

impl allocator_Local_String_ {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut Local_String_, __n: usize) {
        __libcpp_deallocate_Local_String_(__p, __n, align_of::<Local_String_>());
    }
}

impl allocator_TracedReference_Object {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut TracedReference_Object, __n: usize) {
        __libcpp_deallocate_TracedReference_Object(__p, __n, align_of::<TracedReference_Object>());
    }
}

impl allocator_7622 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut ImplicitLifetimeNonTrivialConstructor, __n: usize) {
        __libcpp_deallocate_56a5(__p, __n, align_of::<ImplicitLifetimeNonTrivialConstructor>());
    }
}

impl allocator_NonTrivial_i32 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut NonTrivial_i32, __n: usize) {
        __libcpp_deallocate_NonTrivial_i32(__p, __n, align_of::<NonTrivial_i32>());
    }
}

impl allocator_Flags {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut Flags, __n: usize) {
        __libcpp_deallocate_Flags(__p, __n, align_of::<Flags>());
    }
}

impl allocator_SharedFlag {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut SharedFlag, __n: usize) {
        __libcpp_deallocate_SharedFlag(__p, __n, align_of::<SharedFlag>());
    }
}

impl allocator_ThreadId {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut ThreadId, __n: usize) {
        __libcpp_deallocate_ThreadId(__p, __n, align_of::<ThreadId>());
    }
}

impl allocator_TestClass1 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut TestClass1, __n: usize) {
        __libcpp_deallocate_TestClass1(__p, __n, align_of::<TestClass1>());
    }
}

impl allocator_Location {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut Location, __n: usize) {
        __libcpp_deallocate_Location(__p, __n, align_of::<Location>());
    }
}

impl allocator_ScopeType {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut ScopeIterator_ScopeType, __n: usize) {
        __libcpp_deallocate_ScopeType(__p, __n, align_of::<ScopeIterator_ScopeType>());
    }
}

impl allocator_ObjectRequest {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut InnerPointerResolutionTest_ObjectRequest, __n: usize) {
        __libcpp_deallocate_ObjectRequest(__p, __n, align_of::<InnerPointerResolutionTest_ObjectRequest>());
    }
}

impl allocator_SnapshotScopeId {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut SnapshotScopeId, __n: usize) {
        __libcpp_deallocate_SnapshotScopeId(__p, __n, align_of::<SnapshotScopeId>());
    }
}

impl allocator_SnapshotSourceScopeData_ptr {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *mut SnapshotSourceScopeData, __n: usize) {
        __libcpp_deallocate_SnapshotSourceScopeData_ptr(__p, __n, align_of::<*mut SnapshotSourceScopeData>());
    }
}

impl allocator_SnapshotSourceScopeData {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut SnapshotSourceScopeData, __n: usize) {
        __libcpp_deallocate_SnapshotSourceScopeData(__p, __n, align_of::<SnapshotSourceScopeData>());
    }
}

impl allocator_TracedReferenceWrapper_ptr {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *mut TracedReferenceWrapper, __n: usize) {
        __libcpp_deallocate_TracedReferenceWrapper_ptr(__p, __n, align_of::<*mut TracedReferenceWrapper>());
    }
}

impl allocator_VariableDefinition {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut VariableDefinition, __n: usize) {
        __libcpp_deallocate_VariableDefinition(__p, __n, align_of::<VariableDefinition>());
    }
}

impl __Cr_allocator_Chunk_ad100 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut Collector_i32_Chunk, __n: usize) {
        __Cr___libcpp_deallocate_Chunk_Chunk_ptr___element_count_usize_53_87ed1(
            __p,
            __n,
            align_of::<Collector_i32_Chunk>(),
        );
    }
}

impl allocator_DirectHandleUnchecked_HeapNumber {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut DirectHandleUnchecked_HeapNumber, __n: usize) {
        __libcpp_deallocate_DirectHandleUnchecked_HeapNumber(__p, __n, align_of::<DirectHandleUnchecked_HeapNumber>());
    }
}

impl allocator_DirectHandleUnchecked_JSObject {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut DirectHandleUnchecked_JSObject, __n: usize) {
        __libcpp_deallocate_DirectHandleUnchecked_JSObject(__p, __n, align_of::<DirectHandleUnchecked_JSObject>());
    }
}

impl allocator_FeedbackSlot {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut FeedbackSlot, __n: usize) {
        __libcpp_deallocate_FeedbackSlot(__p, __n, align_of::<FeedbackSlot>());
    }
}

impl allocator_FlagAndName {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut FlagAndName, __n: usize) {
        __libcpp_deallocate_FlagAndName(__p, __n, align_of::<FlagAndName>());
    }
}

impl allocator_Float32 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut Float32, __n: usize) {
        __libcpp_deallocate_Float32(__p, __n, align_of::<Float32>());
    }
}

impl allocator_Handle_FixedArray {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut Handle_FixedArray, __n: usize) {
        __libcpp_deallocate_Handle_FixedArray(__p, __n, align_of::<Handle_FixedArray>());
    }
}

impl allocator_Handle_HeapNumber {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut Handle_HeapNumber, __n: usize) {
        __libcpp_deallocate_Handle_HeapNumber(__p, __n, align_of::<Handle_HeapNumber>());
    }
}

impl allocator_Handle_JSArray {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut Handle_JSArray, __n: usize) {
        __libcpp_deallocate_Handle_JSArray(__p, __n, align_of::<Handle_JSArray>());
    }
}

impl allocator_Handle_String_ {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut Handle_String_, __n: usize) {
        __libcpp_deallocate_Handle_String_(__p, __n, align_of::<Handle_String_>());
    }
}

impl allocator_Handle_WasmExportedFunction {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut Handle_WasmExportedFunction, __n: usize) {
        __libcpp_deallocate_Handle_WasmExportedFunction(__p, __n, align_of::<Handle_WasmExportedFunction>());
    }
}

impl allocator_LocalUnchecked_FixedArray {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut LocalUnchecked_FixedArray, __n: usize) {
        __libcpp_deallocate_LocalUnchecked_FixedArray(__p, __n, align_of::<LocalUnchecked_FixedArray>());
    }
}

impl allocator_MicrotaskQueueTestConfig {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut MicrotaskQueueTestConfig, __n: usize) {
        __libcpp_deallocate_MicrotaskQueueTestConfig(__p, __n, align_of::<MicrotaskQueueTestConfig>());
    }
}

impl allocator_ParkedThread_ptr {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *mut ParkedThread, __n: usize) {
        __libcpp_deallocate_ParkedThread_ptr(__p, __n, align_of::<*mut ParkedThread>());
    }
}

impl allocator_PositionTableEntry {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut PositionTableEntry, __n: usize) {
        __libcpp_deallocate_PositionTableEntry(__p, __n, align_of::<PositionTableEntry>());
    }
}

impl allocator_PropertyDetails {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut PropertyDetails, __n: usize) {
        __libcpp_deallocate_PropertyDetails(__p, __n, align_of::<PropertyDetails>());
    }
}

impl allocator_Register {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut Register, __n: usize) {
        __libcpp_deallocate_Register(__p, __n, align_of::<Register>());
    }
}

impl allocator_RunningThread_ptr {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *mut RunningThread, __n: usize) {
        __libcpp_deallocate_RunningThread_ptr(__p, __n, align_of::<*mut RunningThread>());
    }
}

impl allocator_FunctionId {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut Runtime_FunctionId, __n: usize) {
        __libcpp_deallocate_FunctionId(__p, __n, align_of::<Runtime_FunctionId>());
    }
}

impl allocator_Segment_ptr {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *mut Segment, __n: usize) {
        __libcpp_deallocate_Segment_ptr(__p, __n, align_of::<*mut Segment>());
    }
}

impl allocator_SegmentBase {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut SegmentedTableBase_SegmentBase, __n: usize) {
        __libcpp_deallocate_SegmentBase(__p, __n, align_of::<SegmentedTableBase_SegmentBase>());
    }
}

impl allocator_Simd128 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut Simd128, __n: usize) {
        __libcpp_deallocate_Simd128(__p, __n, align_of::<Simd128>());
    }
}

impl allocator_Tagged_FixedArray {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut Tagged_FixedArray, __n: usize) {
        __libcpp_deallocate_Tagged_FixedArray(__p, __n, align_of::<Tagged_FixedArray>());
    }
}

impl __Cr_allocator_Value_e93dc {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut Token_Value, __n: usize) {
        __Cr___libcpp_deallocate_Value_Value_ptr___element_count_usize_53_7a736(__p, __n, align_of::<Token_Value>());
    }
}

impl allocator_WasmCodePointer {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut WasmCodePointer, __n: usize) {
        __libcpp_deallocate_WasmCodePointer(__p, __n, align_of::<WasmCodePointer>());
    }
}

impl allocator_XMMRegister {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut XMMRegister, __n: usize) {
        __libcpp_deallocate_XMMRegister(__p, __n, align_of::<XMMRegister>());
    }
}

impl allocator_ParameterType {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut ParameterType, __n: usize) {
        __libcpp_deallocate_ParameterType(__p, __n, align_of::<ParameterType>());
    }
}

impl allocator_AllocatedOperand {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut AllocatedOperand, __n: usize) {
        __libcpp_deallocate_AllocatedOperand(__p, __n, align_of::<AllocatedOperand>());
    }
}

impl allocator_ConstantOperand {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut ConstantOperand, __n: usize) {
        __libcpp_deallocate_ConstantOperand(__p, __n, align_of::<ConstantOperand>());
    }
}

impl allocator_ElementAccess {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut ElementAccess, __n: usize) {
        __libcpp_deallocate_ElementAccess(__p, __n, align_of::<ElementAccess>());
    }
}

impl allocator_FeedbackSource {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut FeedbackSource, __n: usize) {
        __libcpp_deallocate_FeedbackSource(__p, __n, align_of::<FeedbackSource>());
    }
}

impl allocator_FrameStateDescriptor_ptr_ptr {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *mut *mut FrameStateDescriptor, __n: usize) {
        __libcpp_deallocate_FrameStateDescriptor_ptr_ptr(__p, __n, align_of::<*mut *mut FrameStateDescriptor>());
    }
}

impl allocator_FrameStateDescriptor_ptr {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *mut FrameStateDescriptor, __n: usize) {
        __libcpp_deallocate_FrameStateDescriptor_ptr(__p, __n, align_of::<*mut FrameStateDescriptor>());
    }
}

impl allocator_Instruction_ptr_ptr {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *mut *mut Instruction, __n: usize) {
        __libcpp_deallocate_Instruction_ptr_ptr(__p, __n, align_of::<*mut *mut Instruction>());
    }
}

impl allocator_Instruction_ptr {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *mut Instruction, __n: usize) {
        __libcpp_deallocate_Instruction_ptr(__p, __n, align_of::<*mut Instruction>());
    }
}

impl allocator_BlockCompletion {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut InstructionSequenceTest_BlockCompletion, __n: usize) {
        __libcpp_deallocate_BlockCompletion(__p, __n, align_of::<InstructionSequenceTest_BlockCompletion>());
    }
}

impl allocator_LoopData {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut InstructionSequenceTest_LoopData, __n: usize) {
        __libcpp_deallocate_LoopData(__p, __n, align_of::<InstructionSequenceTest_LoopData>());
    }
}

impl allocator_PersistentMap_i32_i32 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut PersistentMap_i32_i32, __n: usize) {
        __libcpp_deallocate_PersistentMap_i32_i32(__p, __n, align_of::<PersistentMap_i32_i32>());
    }
}

impl allocator_WriteBarrierKind {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut WriteBarrierKind, __n: usize) {
        __libcpp_deallocate_WriteBarrierKind(__p, __n, align_of::<WriteBarrierKind>());
    }
}

impl __Cr_allocator_SharedOperator_e1a16 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut SharedOperator, __n: usize) {
        __Cr___libcpp_deallocate_SharedOperator_SharedOperator_ptr___element_count_usize_53_34790(
            __p,
            __n,
            align_of::<SharedOperator>(),
        );
    }
}

impl __Cr_allocator_SharedOperator_da978 {
    #[inline]
    pub unsafe fn deallocate(
        this: *mut Self,
        __p: *mut crate::test_::unittests::compiler::js_operator_unittest::SharedOperator,
        __n: usize,
    ) {
        __Cr___libcpp_deallocate_SharedOperator_SharedOperator_ptr___element_count_usize_53_852ea(
            __p,
            __n,
            align_of::<crate::test_::unittests::compiler::js_operator_unittest::SharedOperator>(),
        );
    }
}

impl allocator_PureOperator {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut PureOperator, __n: usize) {
        __libcpp_deallocate_PureOperator(__p, __n, align_of::<PureOperator>());
    }
}

impl allocator_BinaryOperation {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut BinaryOperation, __n: usize) {
        __libcpp_deallocate_BinaryOperation(__p, __n, align_of::<BinaryOperation>());
    }
}

impl allocator_LoadWithToInt64Extension {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut LoadWithToInt64Extension, __n: usize) {
        __libcpp_deallocate_LoadWithToInt64Extension(__p, __n, align_of::<LoadWithToInt64Extension>());
    }
}

impl allocator_MachInst2 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut MachInst2, __n: usize) {
        __libcpp_deallocate_MachInst2(__p, __n, align_of::<MachInst2>());
    }
}

impl allocator_MemoryAccess {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut MemoryAccess, __n: usize) {
        __libcpp_deallocate_MemoryAccess(__p, __n, align_of::<MemoryAccess>());
    }
}

impl allocator_AddOrSub128 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut AddOrSub128, __n: usize) {
        __libcpp_deallocate_AddOrSub128(__p, __n, align_of::<AddOrSub128>());
    }
}

impl allocator_ArchShuffle {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut ArchShuffle, __n: usize) {
        __libcpp_deallocate_ArchShuffle(__p, __n, align_of::<ArchShuffle>());
    }
}

impl allocator_BoundedLoop {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut BoundedLoop, __n: usize) {
        __libcpp_deallocate_BoundedLoop(__p, __n, align_of::<BoundedLoop>());
    }
}

impl allocator_BoundedPartialLoop {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut BoundedPartialLoop, __n: usize) {
        __libcpp_deallocate_BoundedPartialLoop(__p, __n, align_of::<BoundedPartialLoop>());
    }
}

impl allocator_Float32Type {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut Float32Type, __n: usize) {
        __libcpp_deallocate_Float32Type(__p, __n, align_of::<Float32Type>());
    }
}

impl allocator_Float64Type {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut Float64Type, __n: usize) {
        __libcpp_deallocate_Float64Type(__p, __n, align_of::<Float64Type>());
    }
}

impl allocator_OverflowBinopOp {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut OverflowBinopOp, __n: usize) {
        __libcpp_deallocate_OverflowBinopOp(__p, __n, align_of::<OverflowBinopOp>());
    }
}

impl allocator_ShuffleWithZeroInput {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut ShuffleWithZeroInput, __n: usize) {
        __libcpp_deallocate_ShuffleWithZeroInput(__p, __n, align_of::<ShuffleWithZeroInput>());
    }
}

impl allocator_SwizzleConstants {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut SwizzleConstants, __n: usize) {
        __libcpp_deallocate_SwizzleConstants(__p, __n, align_of::<SwizzleConstants>());
    }
}

impl allocator_Word32Type {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut Word32Type, __n: usize) {
        __libcpp_deallocate_Word32Type(__p, __n, align_of::<Word32Type>());
    }
}

impl allocator_Word64Type {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut Word64Type, __n: usize) {
        __libcpp_deallocate_Word64Type(__p, __n, align_of::<Word64Type>());
    }
}

impl allocator_RegisterTransfer {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut BytecodeRegisterOptimizerTest_RegisterTransfer, __n: usize) {
        __libcpp_deallocate_RegisterTransfer(__p, __n, align_of::<BytecodeRegisterOptimizerTest_RegisterTransfer>());
    }
}

impl allocator_GoldenCase {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut GoldenCase, __n: usize) {
        __libcpp_deallocate_GoldenCase(__p, __n, align_of::<GoldenCase>());
    }
}

impl allocator_TestCaseData {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut TestCaseData, __n: usize) {
        __libcpp_deallocate_TestCaseData(__p, __n, align_of::<TestCaseData>());
    }
}

impl allocator_StackEntry {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut HAMT_i32_i32_Iterator__StackEntry, __n: usize) {
        __libcpp_deallocate_StackEntry(__p, __n, align_of::<HAMT_i32_i32_Iterator__StackEntry>());
    }
}

impl __Cr_allocator_LeafNode_ptr_e0ec2 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *mut KnaMap_i32_i32_4_LeafNode, __n: usize) {
        __Cr___libcpp_deallocate_LeafNode_ptr_LeafNode_ptr_ptr___element_count_usize_53_4b7de(
            __p,
            __n,
            align_of::<*mut KnaMap_i32_i32_4_LeafNode>(),
        );
    }
}

impl __Cr_allocator_TreeNodeBase_ptr_84652 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *mut KnaMap_i32_i32_4_TreeNodeBase, __n: usize) {
        __Cr___libcpp_deallocate_TreeNodeBase_ptr_TreeNodeBase_ptr_ptr___element_count_usize_53_82473(
            __p,
            __n,
            align_of::<*mut KnaMap_i32_i32_4_TreeNodeBase>(),
        );
    }
}

impl __Cr_allocator_LeafNode_ptr_d6e66 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *mut KnaMap_i32_i32_LeafNode, __n: usize) {
        __Cr___libcpp_deallocate_LeafNode_ptr_LeafNode_ptr_ptr___element_count_usize_53_45b06(
            __p,
            __n,
            align_of::<*mut KnaMap_i32_i32_LeafNode>(),
        );
    }
}

impl __Cr_allocator_TreeNodeBase_ptr_220a8 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *mut KnaMap_i32_i32_TreeNodeBase, __n: usize) {
        __Cr___libcpp_deallocate_TreeNodeBase_ptr_TreeNodeBase_ptr_ptr___element_count_usize_53_589de(
            __p,
            __n,
            align_of::<*mut KnaMap_i32_i32_TreeNodeBase>(),
        );
    }
}

impl __Cr_allocator_LeafNode_ptr_24e06 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *mut KnaMap_i32_MockNodeInfo_4_LeafNode, __n: usize) {
        __Cr___libcpp_deallocate_LeafNode_ptr_LeafNode_ptr_ptr___element_count_usize_53_4d7b6(
            __p,
            __n,
            align_of::<*mut KnaMap_i32_MockNodeInfo_4_LeafNode>(),
        );
    }
}

impl __Cr_allocator_TreeNodeBase_ptr_832df {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *mut KnaMap_i32_MockNodeInfo_4_TreeNodeBase, __n: usize) {
        __Cr___libcpp_deallocate_TreeNodeBase_ptr_TreeNodeBase_ptr_ptr___element_count_usize_53_1c1fa(
            __p,
            __n,
            align_of::<*mut KnaMap_i32_MockNodeInfo_4_TreeNodeBase>(),
        );
    }
}

impl __Cr_allocator_LeafNode_ptr_44096 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *mut KnaMap_i32_KnaMap_i32_i32_4_4_LeafNode, __n: usize) {
        __Cr___libcpp_deallocate_LeafNode_ptr_LeafNode_ptr_ptr___element_count_usize_53_aa5f0(
            __p,
            __n,
            align_of::<*mut KnaMap_i32_KnaMap_i32_i32_4_4_LeafNode>(),
        );
    }
}

impl __Cr_allocator_TreeNodeBase_ptr_7697b {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *mut KnaMap_i32_KnaMap_i32_i32_4_4_TreeNodeBase, __n: usize) {
        __Cr___libcpp_deallocate_TreeNodeBase_ptr_TreeNodeBase_ptr_ptr___element_count_usize_53_a3e6f(
            __p,
            __n,
            align_of::<*mut KnaMap_i32_KnaMap_i32_i32_4_4_TreeNodeBase>(),
        );
    }
}

impl __Cr_allocator_LeafNode_ptr_30386 {
    #[inline]
    pub unsafe fn deallocate(
        this: *mut Self,
        __p: *mut *mut KnaMap_u32_MockAvailableExpression_4_LeafNode,
        __n: usize,
    ) {
        __Cr___libcpp_deallocate_LeafNode_ptr_LeafNode_ptr_ptr___element_count_usize_53_e8e4f(
            __p,
            __n,
            align_of::<*mut KnaMap_u32_MockAvailableExpression_4_LeafNode>(),
        );
    }
}

impl __Cr_allocator_TreeNodeBase_ptr_0f807 {
    #[inline]
    pub unsafe fn deallocate(
        this: *mut Self,
        __p: *mut *mut KnaMap_u32_MockAvailableExpression_4_TreeNodeBase,
        __n: usize,
    ) {
        __Cr___libcpp_deallocate_TreeNodeBase_ptr_TreeNodeBase_ptr_ptr___element_count_usize_53_91c37(
            __p,
            __n,
            align_of::<*mut KnaMap_u32_MockAvailableExpression_4_TreeNodeBase>(),
        );
    }
}

impl allocator_Flag {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut Flag, __n: usize) {
        __libcpp_deallocate_Flag(__p, __n, align_of::<Flag>());
    }
}

impl allocator_Node_ptr {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *mut Node, __n: usize) {
        __libcpp_deallocate_Node_ptr(__p, __n, align_of::<*mut Node>());
    }
}

impl allocator_InternalFieldData_ptr {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *mut InternalFieldData, __n: usize) {
        __libcpp_deallocate_InternalFieldData_ptr(__p, __n, align_of::<*mut InternalFieldData>());
    }
}

impl allocator_OneByteResource_ptr {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *mut OneByteResource, __n: usize) {
        __libcpp_deallocate_OneByteResource_ptr(__p, __n, align_of::<*mut OneByteResource>());
    }
}

impl allocator_TwoByteResource_ptr {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *mut TwoByteResource, __n: usize) {
        __libcpp_deallocate_TwoByteResource_ptr(__p, __n, align_of::<*mut TwoByteResource>());
    }
}

impl allocator_TorqueMessage {
    #[inline]
    pub unsafe fn __Cr_deallocate_TorqueMessage_ptr_usize_f2ff4(this: *mut Self, __p: *mut TorqueMessage, __n: usize) {
        __libcpp_deallocate_TorqueMessage(__p, __n, align_of::<TorqueMessage>());
    }
}

impl allocator_BreakPoint {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut BreakHandler_BreakPoint, __n: usize) {
        __libcpp_deallocate_BreakPoint(__p, __n, align_of::<BreakHandler_BreakPoint>());
    }
}

impl allocator_BreakpointValues {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut CollectValuesBreakHandler_BreakpointValues, __n: usize) {
        __libcpp_deallocate_BreakpointValues(__p, __n, align_of::<CollectValuesBreakHandler_BreakpointValues>());
    }
}

impl allocator_DebugSideTableEntry {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut DebugSideTableEntry, __n: usize) {
        __libcpp_deallocate_DebugSideTableEntry(__p, __n, align_of::<DebugSideTableEntry>());
    }
}

impl allocator_AddressType {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut AddressType, __n: usize) {
        __libcpp_deallocate_AddressType(__p, __n, align_of::<AddressType>());
    }
}

impl allocator_CompileType {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut CompileType, __n: usize) {
        __libcpp_deallocate_CompileType(__p, __n, align_of::<CompileType>());
    }
}

impl allocator_FuzzBinopOp {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut FuzzBinopOp, __n: usize) {
        __libcpp_deallocate_FuzzBinopOp(__p, __n, align_of::<FuzzBinopOp>());
    }
}

impl allocator_FuzzExtMulPairwiseTree {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut FuzzExtMulPairwiseTree, __n: usize) {
        __libcpp_deallocate_FuzzExtMulPairwiseTree(__p, __n, align_of::<FuzzExtMulPairwiseTree>());
    }
}

impl allocator_GenericKind {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut GenericKind, __n: usize) {
        __libcpp_deallocate_GenericKind(__p, __n, align_of::<GenericKind>());
    }
}

impl allocator_Nullability {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut Nullability, __n: usize) {
        __libcpp_deallocate_Nullability(__p, __n, align_of::<Nullability>());
    }
}

impl allocator_TrapHandlerStyle {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut TrapHandlerStyle, __n: usize) {
        __libcpp_deallocate_TrapHandlerStyle(__p, __n, align_of::<TrapHandlerStyle>());
    }
}

impl allocator_WasmCodeRange {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut WasmCodeRange, __n: usize) {
        __libcpp_deallocate_WasmCodeRange(__p, __n, align_of::<WasmCodeRange>());
    }
}

impl allocator_WasmOpcode {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut WasmOpcode, __n: usize) {
        __libcpp_deallocate_WasmOpcode(__p, __n, align_of::<WasmOpcode>());
    }
}

impl allocator_WasmValue {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut WasmValue, __n: usize) {
        __libcpp_deallocate_WasmValue(__p, __n, align_of::<WasmValue>());
    }
}

impl allocator_ArrayType {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut ArrayType, __n: usize) {
        __libcpp_deallocate_ArrayType(__p, __n, align_of::<ArrayType>());
    }
}

impl allocator_FieldType {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut FieldType, __n: usize) {
        __libcpp_deallocate_FieldType(__p, __n, align_of::<FieldType>());
    }
}

impl allocator_FunctionType {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut FunctionType, __n: usize) {
        __libcpp_deallocate_FunctionType(__p, __n, align_of::<FunctionType>());
    }
}

impl allocator_Module {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut Module, __n: usize) {
        __libcpp_deallocate_Module(__p, __n, align_of::<Module>());
    }
}

impl allocator_NumType {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut NumType, __n: usize) {
        __libcpp_deallocate_NumType(__p, __n, align_of::<NumType>());
    }
}

impl allocator_RecursionGroup {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut RecursionGroup, __n: usize) {
        __libcpp_deallocate_RecursionGroup(__p, __n, align_of::<RecursionGroup>());
    }
}

impl allocator_RefType {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut RefType, __n: usize) {
        __libcpp_deallocate_RefType(__p, __n, align_of::<RefType>());
    }
}

impl allocator_StructType {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut StructType, __n: usize) {
        __libcpp_deallocate_StructType(__p, __n, align_of::<StructType>());
    }
}

impl allocator_SubType {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut SubType, __n: usize) {
        __libcpp_deallocate_SubType(__p, __n, align_of::<SubType>());
    }
}

impl allocator_ValType {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut ValType, __n: usize) {
        __libcpp_deallocate_ValType(__p, __n, align_of::<ValType>());
    }
}

impl allocator_WasmModuleCompiled {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut WasmModuleCompiled, __n: usize) {
        __libcpp_deallocate_WasmModuleCompiled(__p, __n, align_of::<WasmModuleCompiled>());
    }
}

impl allocator_WasmModuleDecoded {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut WasmModuleDecoded, __n: usize) {
        __libcpp_deallocate_WasmModuleDecoded(__p, __n, align_of::<WasmModuleDecoded>());
    }
}

impl allocator_WasmModuleInstantiated {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut WasmModuleInstantiated, __n: usize) {
        __libcpp_deallocate_WasmModuleInstantiated(__p, __n, align_of::<WasmModuleInstantiated>());
    }
}

#[inline]
pub unsafe fn op_eq_const_void_ptr_const_void_ptr(p1: allocator_const_void_ptr, p2: allocator_const_void_ptr) -> bool {
    true
}

#[inline]
pub unsafe fn op_eq_MemoryRange_MemoryRange(p1: allocator_MemoryRange, p2: allocator_MemoryRange) -> bool { true }

#[inline]
pub unsafe fn op_eq_HeapEntry_ptr_HeapEntry_ptr(p1: allocator_HeapEntry_ptr, p2: allocator_HeapEntry_ptr) -> bool {
    true
}
