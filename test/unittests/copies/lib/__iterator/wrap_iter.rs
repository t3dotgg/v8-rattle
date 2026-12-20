// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__iterator/wrap_iter.h

use crate::experimental::fuzztests::modules_fuzztest::{
    DefaultExportKind, DriverActionKind, DriverActionSpec, EdgeKind, EdgeSpec, ModuleGraphSpec, OpKind,
    SourceModuleSpec, StmtSpec, SyntheticModuleKind, ThenExportSpec, ThenSettleKind, WrapperKind,
};
use crate::include::cppgc::heap_statistics::HeapStatistics_PageStatistics;
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::Local_String_;
use crate::include::v8_metrics::{WasmModuleCompiled, WasmModuleDecoded, WasmModuleInstantiated};
use crate::include::v8_persistent_handle::Global_Module;
use crate::include::v8_traced_handle::TracedReference_Object;
use crate::lib::__compare::ordering::strong_ordering;
use crate::lib::__filesystem::path::path;
use crate::lib::__utility::pair::{pair_const_i8_ptr_const_i8_ptr, pair_i32_i32};
use crate::lib::__vector::vector::vector_string;
use crate::lib::array::array_i32_4;
use crate::lib::json::value::Value;
use crate::lib::string::string;
use crate::lib::third_party::abseil_cpp::absl::functional::any_invocable::absl_AnyInvocable_fn_1c00c;
use crate::lib::third_party::abseil_cpp::absl::strings::internal::str_split_internal::Splitter_ByChar_AllowEmpty_string_view_ConvertToContainer_vector_string_view_string_view_call_raw_view;
use crate::src::base::strong_alias::SharedFlag;
use crate::src::codegen::machine_type::{MachineRepresentation, MachineType};
use crate::src::codegen::source_position_table::PositionTableEntry;
use crate::src::codegen::x64::register_x64::{Register, XMMRegister};
use crate::src::common::globals::WasmCodePointer;
use crate::src::common::simd128::Simd128;
use crate::src::compiler::backend::instruction::{AllocatedOperand, ConstantOperand, InstructionOperand};
use crate::src::compiler::feedback_source::FeedbackSource;
use crate::src::compiler::operator::Operator;
use crate::src::compiler::simplified_operator::ElementAccess;
use crate::src::compiler::turbofan_types::Type;
use crate::src::compiler::turboshaft::operations::Simd128UnaryOp_Kind;
use crate::src::compiler::turboshaft::types::{Word32Type, Word64Type};
use crate::src::compiler::write_barrier_kind::WriteBarrierKind;
use crate::src::copies::base::flags::Flags;
use crate::src::copies::lib::__iterator::wrap_iter::{
    __Cr___wrap_iter_const_Node_ptr_ptr_0b575, __Cr___wrap_iter_const_u16_ptr_b8fd7, __Cr___wrap_iter_u16_ptr_d44c5,
    __wrap_iter_DirectHandleUnchecked_Object_ptr, __wrap_iter_Handle_JSObject_ptr, __wrap_iter_Tagged_Object_ptr,
    __wrap_iter_ValueType_ptr, __wrap_iter_WasmCode_ptr_ptr, __wrap_iter_b176, __wrap_iter_const_HeapBase_ptr_ptr,
    __wrap_iter_const_ReadOnlyPage_ptr_ptr, __wrap_iter_const_String16_ptr, __wrap_iter_const_ValueType_ptr,
    __wrap_iter_const_f32_ptr, __wrap_iter_const_i32_ptr, __wrap_iter_const_pair_i32_i32_ptr,
    __wrap_iter_const_string_view_ptr, __wrap_iter_const_u32_ptr, __wrap_iter_const_u8_ptr,
    __wrap_iter_pair_i32_i32_ptr, __wrap_iter_string_view_ptr,
};
use crate::src::copies::lib::__memory::pointer_traits::{
    __Cr___to_address_u16_u16_ptr_141_82f08, __to_address_Tagged_Object, __to_address_WasmValue,
    __to_address_const_MachineType, __to_address_const_ValueType, __to_address_const_pair_i32_i32,
    __to_address_void_ptr,
};
use crate::src::copies::lib::__memory::unique_ptr::{
    unique_ptr_CachedData, unique_ptr_ConsumeCodeCacheTask, unique_ptr_CustomSpaceBase, unique_ptr_u8_array,
};
use crate::src::copies::lib::__utility::pair::pair_usize_i32;
use crate::src::copies::lib::__vector::vector::{__Cr_vector_u16_afb8d, vector_i32};
use crate::src::copies::lib::array::{array_u8_16, array_u8_32, array_usize_4};
use crate::src::copies::lib::map::map_i32_i32;
use crate::src::copies::lib::set::set_i32;
use crate::src::copies::lib::tuple::{tuple_bool, tuple_i32, tuple_u32};
use crate::src::debug::debug_interface::ScopeIterator_ScopeType;
use crate::src::debug::interface_types::Location;
use crate::src::handles::handles::{
    DirectHandleUnchecked_Object, DirectHandleUnchecked_String_, Handle_FixedArray, Handle_HeapNumber, Handle_JSArray,
    Handle_JSObject, Handle_Map, Handle_Script, Handle_String_, Handle_WasmExportedFunction,
};
use crate::src::heap::cppgc_internal::heap_base::HeapBase;
use crate::src::heap::cppgc_internal::heap_object_header::HeapObjectHeader;
use crate::src::heap::read_only_spaces::ReadOnlyPage;
use crate::src::inspector::string_16::String16;
use crate::src::objects::intl_objects::NumberFormatSpan;
use crate::src::objects::property_details::PropertyDetails;
use crate::src::objects::tagged::{Tagged_FixedArray, Tagged_Object};
use crate::src::parsing::token::Token_Value;
use crate::src::profiler::heap_snapshot_generator::{HeapGraphEdge, SourceScopeInfo};
use crate::src::regexp::regexp_flags::Flag;
use crate::src::regexp::regexp_nodes::Node;
use crate::src::runtime::runtime::Runtime_FunctionId;
use crate::src::sandbox::segmented_table::SegmentedTableBase_SegmentBase;
use crate::src::torque::copies::lib::__iterator::wrap_iter::__wrap_iter_TorqueMessage_ptr;
use crate::src::torque::utils::TorqueMessage;
use crate::src::utils::boxed_float::Float32;
use crate::src::utils::utils::FeedbackSlot;
use crate::src::wasm::value_type::{GenericKind, Nullability, RefTypeKind, ValueType};
use crate::src::wasm::wasm_code_manager::WasmCode;
use crate::src::wasm::wasm_module::AddressType;
use crate::src::wasm::wasm_opcodes::WasmOpcode;
use crate::src::wasm::wasm_value::WasmValue;
use crate::src::zone::zone_segment::Segment;
use crate::test_::common::copies::lib::__iterator::wrap_iter::{
    __wrap_iter_55e8, __wrap_iter_7f91, __wrap_iter_const_isize_ptr, __wrap_iter_shared_ptr_ExpectationBase_ptr,
};
use crate::test_::common::copies::lib::__memory::pointer_traits::__to_address_const_path;
use crate::test_::common::copies::lib::__memory::shared_ptr::shared_ptr_ExpectationBase;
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
use crate::test_::unittests::compiler::turboshaft_codegen_tester::TurboshaftComparison;
use crate::test_::unittests::compiler::x64::turboshaft_instruction_selector_x64_unittest::{
    AddOrSub128, ArchShuffle, BinaryOperation, LoadWithToInt64Extension, MachInst2, MemoryAccess, OverflowBinopOp,
    ShuffleWithZeroInput, SwizzleConstants,
};
use crate::test_::unittests::copies::include::cppgc::cross_thread_persistent::{
    BasicCrossThreadPersistent_GCed_69a7, BasicCrossThreadPersistent_GCed_e4e9,
};
use crate::test_::unittests::copies::include::cppgc::member::{BasicMember_GCed_50b4, BasicMember_df47};
use crate::test_::unittests::copies::include::cppgc::persistent::{
    BasicPersistent_EphemeronKey_9f7d, BasicPersistent_GCed_131072_161b,
    BasicPersistent_GCed_240_StrongPersistentPolicy, BasicPersistent_GCed_8_StrongPersistentPolicy,
    internal_BasicPersistent_GCed_StrongPersistentPolicy_cfae4,
    internal_BasicPersistent_GCed_WeakPersistentPolicy_648e9,
};
use crate::test_::unittests::copies::include::cppgc::visitor::EphemeronPair_EphemeronKey_EphemeronValue;
use crate::test_::unittests::copies::lib::__memory::pointer_traits::{
    __to_address_4b08, __to_address_50bc, __to_address_7279, __to_address_Edge, __to_address_GenericKind,
    __to_address_Handle_FixedArray, __to_address_NonTrivial_i32, __to_address_SnapshotScopeId, __to_address_Splice,
    __to_address_StateTransition, __to_address_WasmOpcode, __to_address_const_AddressType,
    __to_address_const_AllocatedOperand, __to_address_const_CompileType, __to_address_const_CopyableAny,
    __to_address_const_DebugSideTableEntry, __to_address_const_DefaultExportKind,
    __to_address_const_DictionaryEntry_string, __to_address_const_DictionaryEntry_vector_i32,
    __to_address_const_DictionaryEntry_vector_u16, __to_address_const_DictionaryEntry_vector_u8,
    __to_address_const_DriverActionKind, __to_address_const_EdgeKind, __to_address_const_FieldType,
    __to_address_const_FlagAndName, __to_address_const_FunctionId, __to_address_const_GenericKind,
    __to_address_const_HeapBase_ptr, __to_address_const_MicrotaskQueueTestConfig, __to_address_const_Nullability,
    __to_address_const_NumberFormatSpan, __to_address_const_OpKind, __to_address_const_ScopeType,
    __to_address_const_SharedFlag, __to_address_const_SnapshotScopeId, __to_address_const_StateTransition,
    __to_address_const_SyntheticModuleKind, __to_address_const_Tagged_Object, __to_address_const_TestClass1,
    __to_address_const_ThenSettleKind, __to_address_const_TrapHandlerStyle, __to_address_const_ValType,
    __to_address_const_WasmOpcode, __to_address_const_WrapperKind, __to_address_const_WriteBarrierKind,
    __to_address_const_i16, __to_address_pair_string_Regexp_ptr, __to_address_pair_usize_i32, __to_address_raw_view,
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
    pair_CanonicalShuffle_d4ca, pair_CanonicalShuffle_d4f0, pair_HeapObjectHeader_ptr_bool,
    pair_LocationOperand_LocationOperand, pair_const_UseCounterFeature_i32, pair_f64_usize, pair_fn_const_void_ptr,
    pair_span_const_u8_9d38, pair_string_ByteSize, pair_string_Regexp_ptr, pair_string_Value, pair_u32_string,
    pair_vector_i32_vector_i32,
};
use crate::test_::unittests::copies::lib::__vector::vector::{
    __Cr_vector_Value_e452e, vector_DriverActionSpec, vector_Edge, vector_EdgeSpec, vector_FieldType,
    vector_FuzzBinopOp, vector_Module, vector_RecursionGroup, vector_SourceModuleSpec, vector_StmtSpec, vector_SubType,
    vector_SyntheticModuleKind, vector_ValType,
};
use crate::test_::unittests::copies::lib::array::{
    array_Simd128_2, array_Simd128_3, array_Simd128_4, array_f32_16, array_f32_8, array_f64_8, array_i16_16,
    array_i8_32, array_u16_16, array_usize_12, array_usize_8,
};
use crate::test_::unittests::copies::lib::list::{
    list_24c3, list_6dd3, list_98dd, list_CopyableAny, list_ElementOfImplCorpusType, list_c7b7, list_c801, list_db77,
    list_ff33, list_i32, list_tuple_ElementOfImplCorpusType_u8, list_tuple_i8, list_tuple_string_CopyableAny,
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
use crate::test_::unittests::heap::heap_unittest::Heap_GenerationSizesFromHeapSize_Test_TestBody_GenerationLimit;
use crate::test_::unittests::heap::inner_pointer_resolution_unittest::InnerPointerResolutionTest_ObjectRequest;
use crate::test_::unittests::heap::local_heap_unittest::GCEpilogue;
use crate::test_::unittests::heap::safepoint_unittest::{ParkedThread, RunningThread};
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
use crate::test_::unittests::wasm::wasm_usecounters::CompileType;
use crate::third_party::fuzztest::src::fuzztest::internal::any::CopyableAny;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::element_of_impl::ElementOfImplCorpusType;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::in_grammar_impl::ASTNode;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::regexp_dfa::{
    RegexpDFA_Edge, RegexpDFA_State, RegexpDFA_State_StateTransition,
};
use crate::third_party::fuzztest::src::fuzztest::internal::io::FilePathAndData;
use crate::third_party::fuzztest::src::fuzztest::internal::runtime::FuzzTestFuzzerImpl_Input;
use crate::third_party::fuzztest::src::fuzztest::internal::serialization::IRObject;
use crate::third_party::fuzztest::src::fuzztest::internal::table_of_recent_compares::{
    DictionaryEntry_string, DictionaryEntry_vector_i32, DictionaryEntry_vector_u16, DictionaryEntry_vector_u8,
    TableOfRecentCompares_u32_CompareEntry, TableOfRecentCompares_usize_CompareEntry,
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
use crate::third_party::re2::src::re2::parse::{Frame, Splice};
use crate::third_party::re2::src::re2::prefilter::Prefilter;
use crate::third_party::re2::src::re2::prog::Prog_Inst;
use crate::third_party::re2::src::re2::re2::RE2;
use crate::third_party::re2::src::re2::regexp::{Regexp, RuneRange};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___wrap_iter_Chunk_ptr_e1509 {
    pub __i_: *mut ChunkSource_Chunk,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_GenerationLimit_ptr {
    pub __i_: *mut Heap_GenerationSizesFromHeapSize_Test_TestBody_GenerationLimit,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___wrap_iter_Value_ptr_8b599 {
    pub __i_: *mut Value,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___wrap_iter_TestCase_ptr_54b05 {
    pub __i_: *mut EncodeDecodeString8Test_ErrorCases_Test_TestBody_TestCase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___wrap_iter_TestCase_ptr_3eb10 {
    pub __i_: *mut EncodeDecodeString16Test_ErrorCases_Test_TestBody_TestCase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___wrap_iter_TestCase_ptr_e7f1b {
    pub __i_: *mut EncodeDecodeBinaryTest_ErrorCases_Test_TestBody_TestCase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___wrap_iter_TestCase_ptr_1739e {
    pub __i_: *mut EncodeDecodeInt32Test_DecodeErrorCases_Test_TestBody_TestCase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_AnyInvocable_fn_ptr {
    pub __i_: *mut absl_AnyInvocable_fn_1c00c,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_const_Value_ptr {
    pub __i_: *const Value,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_const_AnyInvocable_fn_ptr {
    pub __i_: *const absl_AnyInvocable_fn_1c00c,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_4e76 {
    pub __i_: *const EphemeronPair_EphemeronKey_EphemeronValue,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_const_PageStatistics_ptr {
    pub __i_: *const HeapStatistics_PageStatistics,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_const_Block_ptr {
    pub __i_: *const Block,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_b997 {
    pub __i_: *const BasicMember_GCed_50b4,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_const_CopyableAny_ptr {
    pub __i_: *const CopyableAny,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_const_DictionaryEntry_string_ptr {
    pub __i_: *const DictionaryEntry_string,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_761e {
    pub __i_: *const DictionaryEntry_vector_i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_37a1 {
    pub __i_: *const DictionaryEntry_vector_u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_85cb {
    pub __i_: *const DictionaryEntry_vector_u16,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_const_Edge_ptr {
    pub __i_: *const RegexpDFA_Edge,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_const_StateTransition_ptr {
    pub __i_: *const RegexpDFA_State_StateTransition,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___wrap_iter_const_CompareEntry_ptr_c39c6 {
    pub __i_: *const TableOfRecentCompares_u32_CompareEntry,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___wrap_iter_const_CompareEntry_ptr_d5130 {
    pub __i_: *const TableOfRecentCompares_usize_CompareEntry,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_const_ASTNode_ptr {
    pub __i_: *const ASTNode,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_const_IRObject_ptr {
    pub __i_: *const IRObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_const_i64_ptr {
    pub __i_: *const i64,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_const_i16_ptr {
    pub __i_: *const i16,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_const_i8_ptr {
    pub __i_: *const i8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_const_array_i32_4_ptr {
    pub __i_: *const array_i32_4,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_const_array_u8_16_ptr {
    pub __i_: *const array_u8_16,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_const_array_Simd128_2_ptr {
    pub __i_: *const array_Simd128_2,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_const_array_Simd128_3_ptr {
    pub __i_: *const array_Simd128_3,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_const_array_Simd128_4_ptr {
    pub __i_: *const array_Simd128_4,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_const_path_ptr {
    pub __i_: *const path,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_const_map_string_Value_ptr {
    pub __i_: *const map_string_Value,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_1dbf {
    pub __i_: *const pair_const_i8_ptr_const_i8_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_9b36 {
    pub __i_: *const pair_const_UseCounterFeature_i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_fb81 {
    pub __i_: *const pair_span_const_u8_9d38,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_const_pair_string_Value_ptr {
    pub __i_: *const pair_string_Value,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_const_pair_string_usize_ptr {
    pub __i_: *const pair_string_usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_const_pair_string_ByteSize_ptr {
    pub __i_: *const pair_string_ByteSize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_f797 {
    pub __i_: *const pair_CanonicalShuffle_d4f0,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_4311 {
    pub __i_: *const pair_CanonicalShuffle_d4ca,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_const_set_i32_ptr {
    pub __i_: *const set_i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_string_ptr_ptr {
    pub __i_: *mut *const string,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_const_tuple_const_i8_ptr_i32_ptr {
    pub __i_: *const tuple_const_i8_ptr_i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_3dc3 {
    pub __i_: *const tuple_i32_i32_vector_u8_bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_20f0 {
    pub __i_: *const tuple_i32_i32_vector_u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_const_tuple_i32_ptr {
    pub __i_: *const tuple_i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_3c13 {
    pub __i_: *const tuple_array_Simd128_4_a123,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_const_tuple_set_i32_set_i32_ptr {
    pub __i_: *const tuple_set_i32_set_i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_const_tuple_string_string_ptr {
    pub __i_: *const tuple_string_string,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_bfaa {
    pub __i_: *const tuple_string_Flags_vector_u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_07f6 {
    pub __i_: *const tuple_string_Flags_vector_u16,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_const_tuple_string_ptr {
    pub __i_: *const tuple_string,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_const_tuple_vector_i32_i32_ptr {
    pub __i_: *const tuple_vector_i32_i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_const_tuple_vector_Module_ptr {
    pub __i_: *const tuple_vector_Module,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_const_tuple_ModuleGraphSpec_ptr {
    pub __i_: *const tuple_ModuleGraphSpec,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_a253 {
    pub __i_: *const tuple_WasmOpcode_7741,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_1a21 {
    pub __i_: *const tuple_WasmOpcode_Float32_Float32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_2b5f {
    pub __i_: *const tuple_WasmOpcode_Float32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_397b {
    pub __i_: *const tuple_WasmOpcode_ca5a,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_d358 {
    pub __i_: *const tuple_WasmOpcode_913c,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_d18e {
    pub __i_: *const tuple_WasmOpcode_25df,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_const_unique_ptr_u32_ptr {
    pub __i_: *const unique_ptr_u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_ed9d {
    pub __i_: *const unique_ptr_IdentityMapOnClientThread,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_e2ef {
    pub __i_: *const unique_ptr_InfiniteLooperThread,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_3efa {
    pub __i_: *const unique_ptr_SharedFixedArrayAllocationThread,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_44a9 {
    pub __i_: *const unique_ptr_c5fa,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_3b93 {
    pub __i_: *const unique_ptr_SharedMapSpaceAllocationThread,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_86fb {
    pub __i_: *const unique_ptr_SharedOldSpaceAllocationThread,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_98bc {
    pub __i_: *const unique_ptr_6b6d,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_ac0b {
    pub __i_: *const unique_ptr_c1d7,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_eb58 {
    pub __i_: *const unique_ptr_b3bc,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_3137 {
    pub __i_: *const variant_GenericKind_u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_7471 {
    pub __i_: *const variant_FunctionType_a37b,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_f09c {
    pub __i_: *const variant_NumType_RefType,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_const_vector_Value_ptr {
    pub __i_: *const __Cr_vector_Value_e452e,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_const_vector_i32_ptr {
    pub __i_: *const vector_i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_const_vector_string_ptr {
    pub __i_: *const vector_string,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_const_vector_u16_ptr {
    pub __i_: *const __Cr_vector_u16_afb8d,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_91ab {
    pub __i_: *const vector_DriverActionSpec,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_const_vector_EdgeSpec_ptr {
    pub __i_: *const vector_EdgeSpec,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_0bb8 {
    pub __i_: *const vector_SourceModuleSpec,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_const_vector_StmtSpec_ptr {
    pub __i_: *const vector_StmtSpec,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_0007 {
    pub __i_: *const vector_SyntheticModuleKind,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_const_vector_FuzzBinopOp_ptr {
    pub __i_: *const vector_FuzzBinopOp,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_const_vector_FieldType_ptr {
    pub __i_: *const vector_FieldType,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_const_vector_Module_ptr {
    pub __i_: *const vector_Module,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_const_vector_RecursionGroup_ptr {
    pub __i_: *const vector_RecursionGroup,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_const_vector_SubType_ptr {
    pub __i_: *const vector_SubType,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_const_vector_ValType_ptr {
    pub __i_: *const vector_ValType,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_const_Matcher_i32_ref_ptr {
    pub __i_: *const Matcher_i32_ref,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_const_Matcher_string_ref_ptr {
    pub __i_: *const Matcher_string_ref,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_fa85 {
    pub __i_: *const Matcher_TryAbortResult_ref,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_const_Matcher_Node_ptr_ptr {
    pub __i_: *const Matcher_Node_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_const_Matcher_Node_ptr_ref_ptr {
    pub __i_: *const Matcher_Node_ptr_ref,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_e535 {
    pub __i_: *mut *const MatcherDescriberInterface,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_TestInfo_ptr_ptr {
    pub __i_: *mut *const TestInfo,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_const_u64_ptr {
    pub __i_: *const u64,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_const_DefaultExportKind_ptr {
    pub __i_: *const DefaultExportKind,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_const_DriverActionKind_ptr {
    pub __i_: *const DriverActionKind,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_const_DriverActionSpec_ptr {
    pub __i_: *const DriverActionSpec,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_const_EdgeKind_ptr {
    pub __i_: *const EdgeKind,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_const_EdgeSpec_ptr {
    pub __i_: *const EdgeSpec,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_const_ModuleGraphSpec_ptr {
    pub __i_: *const ModuleGraphSpec,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_const_OpKind_ptr {
    pub __i_: *const OpKind,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_const_SourceModuleSpec_ptr {
    pub __i_: *const SourceModuleSpec,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_const_StmtSpec_ptr {
    pub __i_: *const StmtSpec,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_const_SyntheticModuleKind_ptr {
    pub __i_: *const SyntheticModuleKind,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_const_ThenExportSpec_ptr {
    pub __i_: *const ThenExportSpec,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_const_ThenSettleKind_ptr {
    pub __i_: *const ThenSettleKind,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_const_WrapperKind_ptr {
    pub __i_: *const WrapperKind,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_const_TracedReference_Object_ptr {
    pub __i_: *const TracedReference_Object,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_const_Foo_ptr {
    pub __i_: *const Foo,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_const_NonTrivial_i32_ptr {
    pub __i_: *const NonTrivial_i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_const_Flags_ptr {
    pub __i_: *const Flags,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_const_SharedFlag_ptr {
    pub __i_: *const SharedFlag,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_const_TestClass1_ptr {
    pub __i_: *const TestClass1,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_const_ScopeType_ptr {
    pub __i_: *const ScopeIterator_ScopeType,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_const_ObjectRequest_ptr {
    pub __i_: *const InnerPointerResolutionTest_ObjectRequest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_const_SnapshotScopeId_ptr {
    pub __i_: *const SnapshotScopeId,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___wrap_iter_SnapshotSourceScopeData_ptr_ptr_1a86c {
    pub __i_: *mut *const SnapshotSourceScopeData,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_4054 {
    pub __i_: *const SnapshotSourceScopeData,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_const_VariableDefinition_ptr {
    pub __i_: *const VariableDefinition,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_const_FlagAndName_ptr {
    pub __i_: *const FlagAndName,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_const_Float32_ptr {
    pub __i_: *const Float32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_const_Handle_FixedArray_ptr {
    pub __i_: *const Handle_FixedArray,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_const_Handle_Script_ptr {
    pub __i_: *const Handle_Script,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_HeapGraphEdge_ptr_ptr {
    pub __i_: *mut *const HeapGraphEdge,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_const_MachineRepresentation_ptr {
    pub __i_: *const MachineRepresentation,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_const_MachineType_ptr {
    pub __i_: *const MachineType,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_36f7 {
    pub __i_: *const MicrotaskQueueTestConfig,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_const_NumberFormatSpan_ptr {
    pub __i_: *const NumberFormatSpan,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_const_PositionTableEntry_ptr {
    pub __i_: *const PositionTableEntry,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_const_FunctionId_ptr {
    pub __i_: *const Runtime_FunctionId,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_const_Simd128_ptr {
    pub __i_: *const Simd128,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_const_SourceScopeInfo_ptr {
    pub __i_: *const SourceScopeInfo,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_const_Tagged_Object_ptr {
    pub __i_: *const Tagged_Object,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_const_ParameterType_ptr {
    pub __i_: *const ParameterType,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_const_AllocatedOperand_ptr {
    pub __i_: *const AllocatedOperand,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_const_ElementAccess_ptr {
    pub __i_: *const ElementAccess,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_const_FeedbackSource_ptr {
    pub __i_: *const FeedbackSource,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_Operator_ptr_ptr {
    pub __i_: *mut *const Operator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_const_WriteBarrierKind_ptr {
    pub __i_: *const WriteBarrierKind,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___wrap_iter_const_SharedOperator_ptr_ac792 {
    pub __i_: *const SharedOperator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___wrap_iter_const_SharedOperator_ptr_82e33 {
    pub __i_: *const crate::test_::unittests::compiler::js_operator_unittest::SharedOperator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_const_PureOperator_ptr {
    pub __i_: *const PureOperator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_const_BinaryOperation_ptr {
    pub __i_: *const BinaryOperation,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_3a9f {
    pub __i_: *const LoadWithToInt64Extension,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_const_MachInst2_ptr {
    pub __i_: *const MachInst2,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_const_MemoryAccess_ptr {
    pub __i_: *const MemoryAccess,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_const_AddOrSub128_ptr {
    pub __i_: *const AddOrSub128,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_const_ArchShuffle_ptr {
    pub __i_: *const ArchShuffle,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_const_BoundedLoop_ptr {
    pub __i_: *const BoundedLoop,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_const_BoundedPartialLoop_ptr {
    pub __i_: *const BoundedPartialLoop,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_const_OverflowBinopOp_ptr {
    pub __i_: *const OverflowBinopOp,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_const_ShuffleWithZeroInput_ptr {
    pub __i_: *const ShuffleWithZeroInput,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_const_SwizzleConstants_ptr {
    pub __i_: *const SwizzleConstants,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_const_TurboshaftComparison_ptr {
    pub __i_: *const TurboshaftComparison,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_const_Word32Type_ptr {
    pub __i_: *const Word32Type,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_const_Word64Type_ptr {
    pub __i_: *const Word64Type,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_const_TestCaseData_ptr {
    pub __i_: *const TestCaseData,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_const_Flag_ptr {
    pub __i_: *const Flag,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_const_DebugSideTableEntry_ptr {
    pub __i_: *const DebugSideTableEntry,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_const_AddressType_ptr {
    pub __i_: *const AddressType,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_const_CompileType_ptr {
    pub __i_: *const CompileType,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_const_FuzzBinopOp_ptr {
    pub __i_: *const FuzzBinopOp,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_const_FuzzExtMulPairwiseTree_ptr {
    pub __i_: *const FuzzExtMulPairwiseTree,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_const_GenericKind_ptr {
    pub __i_: *const GenericKind,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_const_Nullability_ptr {
    pub __i_: *const Nullability,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_const_TrapHandlerStyle_ptr {
    pub __i_: *const TrapHandlerStyle,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_const_WasmOpcode_ptr {
    pub __i_: *const WasmOpcode,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_const_ArrayType_ptr {
    pub __i_: *const ArrayType,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_const_FieldType_ptr {
    pub __i_: *const FieldType,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_const_FunctionType_ptr {
    pub __i_: *const FunctionType,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_const_Module_ptr {
    pub __i_: *const Module,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_const_NumType_ptr {
    pub __i_: *const NumType,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_const_RecursionGroup_ptr {
    pub __i_: *const RecursionGroup,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_const_RefType_ptr {
    pub __i_: *const RefType,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_const_StructType_ptr {
    pub __i_: *const StructType,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_SubType_ptr_ptr {
    pub __i_: *mut *const SubType,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_const_SubType_ptr {
    pub __i_: *const SubType,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_const_ValType_ptr {
    pub __i_: *const ValType,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_void_ptr_ptr {
    pub __i_: *mut *const rt::c_void,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___wrap_iter_const_void_ptr_ptr_7ee15 {
    pub __i_: *const *const rt::c_void,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_b11f {
    pub __i_: *mut EphemeronPair_EphemeronKey_EphemeronValue,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_Block_ptr {
    pub __i_: *mut Block,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_Allocation_ptr {
    pub __i_: *mut TestAllocationSampler_Allocation,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_82f6 {
    pub __i_: *mut BasicCrossThreadPersistent_GCed_69a7,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_674d {
    pub __i_: *mut BasicCrossThreadPersistent_GCed_e4e9,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_7393 {
    pub __i_: *mut BasicMember_GCed_50b4,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_b422 {
    pub __i_: *mut BasicMember_df47,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_e18c {
    pub __i_: *mut internal_BasicPersistent_GCed_StrongPersistentPolicy_cfae4,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_4768 {
    pub __i_: *mut internal_BasicPersistent_GCed_WeakPersistentPolicy_648e9,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_eaf7 {
    pub __i_: *mut BasicPersistent_GCed_131072_161b,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_d4b7 {
    pub __i_: *mut BasicPersistent_GCed_240_StrongPersistentPolicy,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_bd52 {
    pub __i_: *mut BasicPersistent_GCed_8_StrongPersistentPolicy,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_bef3 {
    pub __i_: *mut BasicPersistent_EphemeronKey_9f7d,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_HeapObjectHeader_ptr_ptr {
    pub __i_: *mut *mut HeapObjectHeader,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_CopyableAny_ptr {
    pub __i_: *mut CopyableAny,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_DictionaryEntry_string_ptr {
    pub __i_: *mut DictionaryEntry_string,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_DictionaryEntry_vector_i32_ptr {
    pub __i_: *mut DictionaryEntry_vector_i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_DictionaryEntry_vector_u8_ptr {
    pub __i_: *mut DictionaryEntry_vector_u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_DictionaryEntry_vector_u16_ptr {
    pub __i_: *mut DictionaryEntry_vector_u16,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_ElementOfImplCorpusType_ptr {
    pub __i_: *mut ElementOfImplCorpusType,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_FilePathAndData_ptr {
    pub __i_: *mut FilePathAndData,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_Input_ptr {
    pub __i_: *mut FuzzTestFuzzerImpl_Input,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_Edge_ptr {
    pub __i_: *mut RegexpDFA_Edge,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_State_ptr {
    pub __i_: *mut RegexpDFA_State,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_StateTransition_ptr {
    pub __i_: *mut RegexpDFA_State_StateTransition,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_ASTNode_ptr_ptr {
    pub __i_: *mut *mut ASTNode,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_ASTNode_ptr {
    pub __i_: *mut ASTNode,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_IRObject_ptr {
    pub __i_: *mut IRObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_i64_ptr {
    pub __i_: *mut i64,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_raw_view_ptr {
    pub __i_:
        *mut Splitter_ByChar_AllowEmpty_string_view_ConvertToContainer_vector_string_view_string_view_call_raw_view,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_Frame_ptr {
    pub __i_: *mut Frame,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_Prefilter_ptr_ptr {
    pub __i_: *mut *mut Prefilter,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_Inst_ptr {
    pub __i_: *mut Prog_Inst,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_RE2_ptr_ptr {
    pub __i_: *mut *mut RE2,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_Regexp_ptr_ptr {
    pub __i_: *mut *mut Regexp,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_RuneRange_ptr {
    pub __i_: *mut RuneRange,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_Splice_ptr {
    pub __i_: *mut Splice,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_i16_ptr {
    pub __i_: *mut i16,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_i8_ptr {
    pub __i_: *mut i8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_array_f64_8_ptr {
    pub __i_: *mut array_f64_8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_array_f32_16_ptr {
    pub __i_: *mut array_f32_16,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_array_f32_8_ptr {
    pub __i_: *mut array_f32_8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_array_i32_4_ptr {
    pub __i_: *mut array_i32_4,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_array_i16_16_ptr {
    pub __i_: *mut array_i16_16,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_array_i8_32_ptr {
    pub __i_: *mut array_i8_32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_array_u8_16_ptr {
    pub __i_: *mut array_u8_16,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_array_u8_32_ptr {
    pub __i_: *mut array_u8_32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_array_usize_12_ptr {
    pub __i_: *mut array_usize_12,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_array_usize_4_ptr {
    pub __i_: *mut array_usize_4,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_array_usize_8_ptr {
    pub __i_: *mut array_usize_8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_array_u16_16_ptr {
    pub __i_: *mut array_u16_16,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_list_CopyableAny_ptr {
    pub __i_: *mut list_CopyableAny,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_list_ElementOfImplCorpusType_ptr {
    pub __i_: *mut list_ElementOfImplCorpusType,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_list_i32_ptr {
    pub __i_: *mut list_i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_list_tuple_i8_ptr {
    pub __i_: *mut list_tuple_i8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_3c1f {
    pub __i_: *mut list_db77,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_05bd {
    pub __i_: *mut list_tuple_ElementOfImplCorpusType_u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_12e4 {
    pub __i_: *mut list_6dd3,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_904c {
    pub __i_: *mut list_tuple_string_CopyableAny,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_4847 {
    pub __i_: *mut list_ff33,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_c72e {
    pub __i_: *mut list_98dd,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_ba8e {
    pub __i_: *mut list_c7b7,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_42fa {
    pub __i_: *mut list_c801,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_a33a {
    pub __i_: *mut list_tuple_u8_ElementOfImplCorpusType,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_1860 {
    pub __i_: *mut list_24c3,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_map_i32_i32_ptr {
    pub __i_: *mut map_i32_i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_optional_ASTNode_ptr {
    pub __i_: *mut optional_ASTNode,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_8503 {
    pub __i_: *mut pair_HeapObjectHeader_ptr_bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_pair_f64_usize_ptr {
    pub __i_: *mut pair_f64_usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_d47d {
    pub __i_: *mut pair_span_const_u8_9d38,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_pair_string_Regexp_ptr_ptr {
    pub __i_: *mut pair_string_Regexp_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_pair_vector_i32_vector_i32_ptr {
    pub __i_: *mut pair_vector_i32_vector_i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_pair_u32_string_ptr {
    pub __i_: *mut pair_u32_string,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_pair_usize_i32_ptr {
    pub __i_: *mut pair_usize_i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_cf9f {
    pub __i_: *mut pair_LocationOperand_LocationOperand,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_pair_fn_const_void_ptr_ptr {
    pub __i_: *mut pair_fn_const_void_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___wrap_iter_shared_ptr_TestInfo_ptr_d5ee8 {
    pub __i_: *mut __Cr_shared_ptr_TestInfo_32115,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___wrap_iter_shared_ptr_TestInfo_ptr_59916 {
    pub __i_: *mut __Cr_shared_ptr_TestInfo_48e9b,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___wrap_iter_shared_ptr_TestInfo_ptr_ed020 {
    pub __i_: *mut __Cr_shared_ptr_TestInfo_a4087,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___wrap_iter_shared_ptr_TestInfo_ptr_c4198 {
    pub __i_: *mut __Cr_shared_ptr_TestInfo_ace03,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___wrap_iter_shared_ptr_TestInfo_ptr_48bf9 {
    pub __i_: *mut __Cr_shared_ptr_TestInfo_e1c50,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___wrap_iter_shared_ptr_TestInfo_ptr_b5600 {
    pub __i_: *mut __Cr_shared_ptr_TestInfo_e090a,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___wrap_iter_shared_ptr_TestInfo_ptr_63944 {
    pub __i_: *mut __Cr_shared_ptr_TestInfo_70141,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___wrap_iter_shared_ptr_TestInfo_ptr_97ead {
    pub __i_: *mut __Cr_shared_ptr_TestInfo_d1edd,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___wrap_iter_shared_ptr_TestInfo_ptr_3d775 {
    pub __i_: *mut __Cr_shared_ptr_TestInfo_dd7a5,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___wrap_iter_shared_ptr_TestInfo_ptr_6685b {
    pub __i_: *mut __Cr_shared_ptr_TestInfo_292c7,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___wrap_iter_shared_ptr_TestInfo_ptr_6d038 {
    pub __i_: *mut __Cr_shared_ptr_TestInfo_b1149,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___wrap_iter_shared_ptr_TestInfo_ptr_e9118 {
    pub __i_: *mut __Cr_shared_ptr_TestInfo_58c94,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___wrap_iter_shared_ptr_TestInfo_ptr_71fb7 {
    pub __i_: *mut __Cr_shared_ptr_TestInfo_47978,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___wrap_iter_shared_ptr_TestInfo_ptr_f68dc {
    pub __i_: *mut __Cr_shared_ptr_TestInfo_a4fb9,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___wrap_iter_shared_ptr_TestInfo_ptr_217a3 {
    pub __i_: *mut __Cr_shared_ptr_TestInfo_8fbc1,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___wrap_iter_shared_ptr_TestInfo_ptr_1af21 {
    pub __i_: *mut __Cr_shared_ptr_TestInfo_acf37,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___wrap_iter_shared_ptr_TestInfo_ptr_9b143 {
    pub __i_: *mut __Cr_shared_ptr_TestInfo_e733f,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___wrap_iter_shared_ptr_TestInfo_ptr_b2dca {
    pub __i_: *mut __Cr_shared_ptr_TestInfo_906d9,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___wrap_iter_shared_ptr_TestInfo_ptr_e1b35 {
    pub __i_: *mut __Cr_shared_ptr_TestInfo_36875,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___wrap_iter_shared_ptr_TestInfo_ptr_2953e {
    pub __i_: *mut __Cr_shared_ptr_TestInfo_ac99e,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___wrap_iter_shared_ptr_TestInfo_ptr_96b7d {
    pub __i_: *mut __Cr_shared_ptr_TestInfo_d00de,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___wrap_iter_shared_ptr_TestInfo_ptr_f431a {
    pub __i_: *mut __Cr_shared_ptr_TestInfo_03b8b,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___wrap_iter_shared_ptr_TestInfo_ptr_cf452 {
    pub __i_: *mut __Cr_shared_ptr_TestInfo_f29e3,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___wrap_iter_shared_ptr_TestInfo_ptr_b0969 {
    pub __i_: *mut __Cr_shared_ptr_TestInfo_01db1,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___wrap_iter_shared_ptr_TestInfo_ptr_7a650 {
    pub __i_: *mut __Cr_shared_ptr_TestInfo_26190,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___wrap_iter_shared_ptr_TestInfo_ptr_a2ef0 {
    pub __i_: *mut __Cr_shared_ptr_TestInfo_99cfa,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___wrap_iter_shared_ptr_TestInfo_ptr_f2f5e {
    pub __i_: *mut __Cr_shared_ptr_TestInfo_9a36f,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___wrap_iter_shared_ptr_TestInfo_ptr_bf8c1 {
    pub __i_: *mut __Cr_shared_ptr_TestInfo_89a4d,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___wrap_iter_shared_ptr_TestInfo_ptr_cf4f8 {
    pub __i_: *mut __Cr_shared_ptr_TestInfo_22a01,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___wrap_iter_shared_ptr_TestInfo_ptr_d60ee {
    pub __i_: *mut __Cr_shared_ptr_TestInfo_b693c,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___wrap_iter_shared_ptr_TestInfo_ptr_64e90 {
    pub __i_: *mut __Cr_shared_ptr_TestInfo_42626,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___wrap_iter_shared_ptr_TestInfo_ptr_6e7be {
    pub __i_: *mut __Cr_shared_ptr_TestInfo_4a05c,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___wrap_iter_shared_ptr_TestInfo_ptr_6ab0d {
    pub __i_: *mut __Cr_shared_ptr_TestInfo_012c5,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_tuple_bool_ptr {
    pub __i_: *mut tuple_bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_tuple_i8_ptr {
    pub __i_: *mut tuple_i8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_tuple_f64_ptr {
    pub __i_: *mut tuple_f64,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_b16c {
    pub __i_: *mut tuple_CopyableAny_7dda,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_da8b {
    pub __i_: *mut tuple_CopyableAny_aefe,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_94c8 {
    pub __i_: *mut tuple_CopyableAny_CopyableAny,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_tuple_CopyableAny_ptr {
    pub __i_: *mut tuple_CopyableAny,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_9752 {
    pub __i_: *mut tuple_b38f,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_e82e {
    pub __i_: *mut tuple_1705,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_0169 {
    pub __i_: *mut tuple_c20e,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_2f46 {
    pub __i_: *mut tuple_5abf,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_1967 {
    pub __i_: *mut tuple_8723,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_281d {
    pub __i_: *mut tuple_59c5,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_8b75 {
    pub __i_: *mut tuple_cefd,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_e8df {
    pub __i_: *mut tuple_225c,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_48d7 {
    pub __i_: *mut tuple_292b,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_76ea {
    pub __i_: *mut tuple_ElementOfImplCorpusType_u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_b852 {
    pub __i_: *mut tuple_ElementOfImplCorpusType,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_f381 {
    pub __i_: *mut tuple_ASTNode_CopyableAny_CopyableAny,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_tuple_i32_i32_tuple_i32_ptr {
    pub __i_: *mut tuple_i32_i32_tuple_i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_tuple_i32_i32_vector_u8_bool_ptr {
    pub __i_: *mut tuple_i32_i32_vector_u8_bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_tuple_i32_i32_vector_u8_ptr {
    pub __i_: *mut tuple_i32_i32_vector_u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_tuple_i32_ptr {
    pub __i_: *mut tuple_i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_tuple_array_i32_4_ptr {
    pub __i_: *mut tuple_array_i32_4,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_tuple_list_CopyableAny_ptr {
    pub __i_: *mut tuple_list_CopyableAny,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_tuple_list_i32_list_i32_ptr {
    pub __i_: *mut tuple_list_i32_list_i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_9c8a {
    pub __i_: *mut tuple_fff1,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_e5f9 {
    pub __i_: *mut tuple_list_tuple_string_CopyableAny,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_a835 {
    pub __i_: *mut tuple_4b37,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_73aa {
    pub __i_: *mut tuple_7018,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_dc43 {
    pub __i_: *mut tuple_a178,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_41c4 {
    pub __i_: *mut tuple_5bd2,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_7556 {
    pub __i_: *mut tuple_44cc,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_tuple_string_CopyableAny_ptr {
    pub __i_: *mut tuple_string_CopyableAny,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_tuple_string_string_ptr {
    pub __i_: *mut tuple_string_string,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_tuple_string_ptr {
    pub __i_: *mut tuple_string,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_26d2 {
    pub __i_: *mut tuple_8356,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_tuple_tuple_CopyableAny_ptr {
    pub __i_: *mut tuple_tuple_CopyableAny,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_cd6c {
    pub __i_: *mut tuple_tuple_ElementOfImplCorpusType,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_8e55 {
    pub __i_: *mut tuple_59d1,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_cd6d {
    pub __i_: *mut tuple_07ea,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_c148 {
    pub __i_: *mut tuple_e895,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_bea1 {
    pub __i_: *mut tuple_7caf,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_e26b {
    pub __i_: *mut tuple_8365,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_dd9d {
    pub __i_: *mut tuple_d73d,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_3035 {
    pub __i_: *mut tuple_f893,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_tuple_variant_Flag_Flag_ptr {
    pub __i_: *mut tuple_variant_Flag_Flag,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_tuple_vector_i32_i32_ptr {
    pub __i_: *mut tuple_vector_i32_i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_8410 {
    pub __i_: *mut tuple_u8_ElementOfImplCorpusType,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_tuple_u32_ptr {
    pub __i_: *mut tuple_u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_unique_ptr_MutexTestThread_ptr {
    pub __i_: *mut unique_ptr_MutexTestThread,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_unique_ptr_CustomSpaceBase_ptr {
    pub __i_: *mut unique_ptr_CustomSpaceBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_unique_ptr_u8_array_ptr {
    pub __i_: *mut unique_ptr_u8_array,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_unique_ptr_u32_ptr {
    pub __i_: *mut unique_ptr_u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_unique_ptr_DeserializeThread_ptr {
    pub __i_: *mut unique_ptr_DeserializeThread,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_unique_ptr_MergeThread_ptr {
    pub __i_: *mut unique_ptr_MergeThread,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_unique_ptr_CachedData_ptr {
    pub __i_: *mut unique_ptr_CachedData,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_3bd0 {
    pub __i_: *mut unique_ptr_ConsumeCodeCacheTask,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_b68e {
    pub __i_: *mut unique_ptr_ConcurrentAllocationThread,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_24bc {
    pub __i_: *mut unique_ptr_IdentityMapOnClientThread,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_f630 {
    pub __i_: *mut unique_ptr_InfiniteLooperThread,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_9225 {
    pub __i_: *mut unique_ptr_9903,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_3a81 {
    pub __i_: *mut unique_ptr_SharedFixedArrayAllocationThread,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_47fc {
    pub __i_: *mut unique_ptr_c5fa,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_4cf5 {
    pub __i_: *mut unique_ptr_SharedMapSpaceAllocationThread,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_d2b7 {
    pub __i_: *mut unique_ptr_SharedOldSpaceAllocationThread,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_8fe3 {
    pub __i_: *mut unique_ptr_6b6d,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_10e6 {
    pub __i_: *mut unique_ptr_c1d7,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_f56c {
    pub __i_: *mut unique_ptr_b3bc,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_8c07 {
    pub __i_: *mut unique_ptr_IsolateAllocatingThread,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_a53a {
    pub __i_: *mut variant_i8_ElementOfImplCorpusType,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_0111 {
    pub __i_: *mut variant_CopyableAny_dc04,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_3c6c {
    pub __i_: *mut variant_CopyableAny_f486,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_0446 {
    pub __i_: *mut variant_ede0,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_c357 {
    pub __i_: *mut variant_ElementOfImplCorpusType_i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_8dd2 {
    pub __i_: *mut variant_d3fa,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_5fe8 {
    pub __i_: *mut variant_e1d0,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_5034 {
    pub __i_: *mut variant_ElementOfImplCorpusType_u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_4667 {
    pub __i_: *mut variant_09ab,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_3646 {
    pub __i_: *mut variant_00fe,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_ec55 {
    pub __i_: *mut variant_37e9,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_4c2c {
    pub __i_: *mut variant_1f78,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_variant_Flag_Flag_ptr {
    pub __i_: *mut variant_Flag_Flag,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_vector_Edge_ptr {
    pub __i_: *mut vector_Edge,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_vector_u16_ptr {
    pub __i_: *mut __Cr_vector_u16_afb8d,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_Matcher_i32_ref_ptr {
    pub __i_: *mut Matcher_i32_ref,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_484d {
    pub __i_: *mut Matcher_f37d,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_Matcher_string_ref_ptr {
    pub __i_: *mut Matcher_string_ref,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_Matcher_u8_ref_ptr {
    pub __i_: *mut Matcher_u8_ref,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_Matcher_u32_ref_ptr {
    pub __i_: *mut Matcher_u32_ref,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_Matcher_u16_ref_ptr {
    pub __i_: *mut Matcher_u16_ref,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_Matcher_TryAbortResult_ref_ptr {
    pub __i_: *mut Matcher_TryAbortResult_ref,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_Matcher_BasicBlock_ptr_ref_ptr {
    pub __i_: *mut Matcher_BasicBlock_ptr_ref,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_Matcher_Node_ptr_ptr {
    pub __i_: *mut Matcher_Node_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_Matcher_Node_ptr_ref_ptr {
    pub __i_: *mut Matcher_Node_ptr_ref,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___wrap_iter_InstantiationInfo_ptr_df1ff {
    pub __i_: *mut ParameterizedTestSuiteInfo_RandomNumberGeneratorTest_InstantiationInfo,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___wrap_iter_InstantiationInfo_ptr_2669f {
    pub __i_: *mut ParameterizedTestSuiteInfo_d072_InstantiationInfo,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___wrap_iter_InstantiationInfo_ptr_dacfd {
    pub __i_: *mut ParameterizedTestSuiteInfo_ExperimentalFlagImplicationTest_InstantiationInfo,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___wrap_iter_InstantiationInfo_ptr_5dc8e {
    pub __i_: *mut ParameterizedTestSuiteInfo_MicrotaskQueueTest_InstantiationInfo,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___wrap_iter_InstantiationInfo_ptr_286b4 {
    pub __i_: *mut ParameterizedTestSuiteInfo_SlotConstraintTest_InstantiationInfo,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___wrap_iter_InstantiationInfo_ptr_6aa2a {
    pub __i_: *mut ParameterizedTestSuiteInfo_CommonSharedOperatorTest_InstantiationInfo,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___wrap_iter_InstantiationInfo_ptr_1be35 {
    pub __i_: *mut ParameterizedTestSuiteInfo_JSSharedOperatorTest_InstantiationInfo,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___wrap_iter_InstantiationInfo_ptr_cb708 {
    pub __i_: *mut ParameterizedTestSuiteInfo_MachineLoadOperatorTest_InstantiationInfo,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___wrap_iter_InstantiationInfo_ptr_627e3 {
    pub __i_: *mut ParameterizedTestSuiteInfo_MachineStoreOperatorTest_InstantiationInfo,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___wrap_iter_InstantiationInfo_ptr_3abdf {
    pub __i_: *mut ParameterizedTestSuiteInfo_9591_InstantiationInfo,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___wrap_iter_InstantiationInfo_ptr_c25cd {
    pub __i_: *mut ParameterizedTestSuiteInfo_SimplifiedPureOperatorTest_InstantiationInfo,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___wrap_iter_InstantiationInfo_ptr_5de56 {
    pub __i_: *mut ParameterizedTestSuiteInfo_cc61_InstantiationInfo,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___wrap_iter_InstantiationInfo_ptr_69aef {
    pub __i_: *mut ParameterizedTestSuiteInfo_1ec9_InstantiationInfo,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___wrap_iter_InstantiationInfo_ptr_8bcd4 {
    pub __i_: *mut ParameterizedTestSuiteInfo_f291_InstantiationInfo,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___wrap_iter_InstantiationInfo_ptr_560eb {
    pub __i_: *mut ParameterizedTestSuiteInfo_d5b8_InstantiationInfo,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___wrap_iter_InstantiationInfo_ptr_54c88 {
    pub __i_: *mut ParameterizedTestSuiteInfo_e542_InstantiationInfo,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___wrap_iter_InstantiationInfo_ptr_f7128 {
    pub __i_: *mut ParameterizedTestSuiteInfo_6b70_InstantiationInfo,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___wrap_iter_InstantiationInfo_ptr_7d9fa {
    pub __i_: *mut ParameterizedTestSuiteInfo_a031_InstantiationInfo,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___wrap_iter_InstantiationInfo_ptr_90fb5 {
    pub __i_: *mut ParameterizedTestSuiteInfo_35d5_InstantiationInfo,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___wrap_iter_InstantiationInfo_ptr_89cd5 {
    pub __i_: *mut ParameterizedTestSuiteInfo_86e2_InstantiationInfo,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___wrap_iter_InstantiationInfo_ptr_53b05 {
    pub __i_: *mut ParameterizedTestSuiteInfo_ab71_InstantiationInfo,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___wrap_iter_InstantiationInfo_ptr_082b7 {
    pub __i_: *mut ParameterizedTestSuiteInfo_6818_InstantiationInfo,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___wrap_iter_InstantiationInfo_ptr_8f9b9 {
    pub __i_: *mut ParameterizedTestSuiteInfo_ee71_InstantiationInfo,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___wrap_iter_InstantiationInfo_ptr_51a40 {
    pub __i_: *mut ParameterizedTestSuiteInfo_BytecodeGeneratorTest_InstantiationInfo,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___wrap_iter_InstantiationInfo_ptr_4d138 {
    pub __i_: *mut ParameterizedTestSuiteInfo_SourcePositionTest_InstantiationInfo,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___wrap_iter_InstantiationInfo_ptr_2c9af {
    pub __i_: *mut ParameterizedTestSuiteInfo_9090_InstantiationInfo,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___wrap_iter_InstantiationInfo_ptr_377b9 {
    pub __i_: *mut ParameterizedTestSuiteInfo_e22d_InstantiationInfo,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___wrap_iter_InstantiationInfo_ptr_b5c60 {
    pub __i_: *mut ParameterizedTestSuiteInfo_8d2e_InstantiationInfo,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___wrap_iter_InstantiationInfo_ptr_fcdda {
    pub __i_: *mut ParameterizedTestSuiteInfo_03b1_InstantiationInfo,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___wrap_iter_InstantiationInfo_ptr_5e0aa {
    pub __i_: *mut ParameterizedTestSuiteInfo_FunctionBodyDecoderTestTable64_InstantiationInfo,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___wrap_iter_InstantiationInfo_ptr_28d79 {
    pub __i_: *mut ParameterizedTestSuiteInfo_b4c7_InstantiationInfo,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___wrap_iter_InstantiationInfo_ptr_88cbd {
    pub __i_: *mut ParameterizedTestSuiteInfo_TrapHandlerTest_InstantiationInfo,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___wrap_iter_InstantiationInfo_ptr_acd2c {
    pub __i_: *mut ParameterizedTestSuiteInfo_WasmUseCounterTest_InstantiationInfo,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_u64_ptr {
    pub __i_: *mut u64,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_DriverActionSpec_ptr {
    pub __i_: *mut DriverActionSpec,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_EdgeSpec_ptr {
    pub __i_: *mut EdgeSpec,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_SourceModuleSpec_ptr {
    pub __i_: *mut SourceModuleSpec,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_StmtSpec_ptr {
    pub __i_: *mut StmtSpec,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_SyntheticModuleKind_ptr {
    pub __i_: *mut SyntheticModuleKind,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_Global_Module_ptr {
    pub __i_: *mut Global_Module,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_Isolate_ptr_ptr {
    pub __i_: *mut *mut Isolate,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_Local_String__ptr {
    pub __i_: *mut Local_String_,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_TracedReference_Object_ptr {
    pub __i_: *mut TracedReference_Object,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_NonTrivial_i32_ptr {
    pub __i_: *mut NonTrivial_i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_Location_ptr {
    pub __i_: *mut Location,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_ScopeType_ptr {
    pub __i_: *mut ScopeIterator_ScopeType,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_GCEpilogue_ptr {
    pub __i_: *mut GCEpilogue,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_ObjectRequest_ptr {
    pub __i_: *mut InnerPointerResolutionTest_ObjectRequest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_SnapshotScopeId_ptr {
    pub __i_: *mut SnapshotScopeId,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___wrap_iter_SnapshotSourceScopeData_ptr_ptr_fed9f {
    pub __i_: *mut *mut SnapshotSourceScopeData,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_SnapshotSourceScopeData_ptr {
    pub __i_: *mut SnapshotSourceScopeData,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_TracedReferenceWrapper_ptr_ptr {
    pub __i_: *mut *mut TracedReferenceWrapper,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_VariableDefinition_ptr {
    pub __i_: *mut VariableDefinition,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___wrap_iter_Chunk_ptr_347b5 {
    pub __i_: *mut Collector_i32_Chunk,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_4bca {
    pub __i_: *mut DirectHandleUnchecked_HeapNumber,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_1fd2 {
    pub __i_: *mut DirectHandleUnchecked_JSObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_FeedbackSlot_ptr {
    pub __i_: *mut FeedbackSlot,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_Handle_FixedArray_ptr {
    pub __i_: *mut Handle_FixedArray,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_Handle_HeapNumber_ptr {
    pub __i_: *mut Handle_HeapNumber,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_Handle_JSArray_ptr {
    pub __i_: *mut Handle_JSArray,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_Handle_Map_ptr {
    pub __i_: *mut Handle_Map,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_Handle_String__ptr {
    pub __i_: *mut Handle_String_,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_Handle_WasmExportedFunction_ptr {
    pub __i_: *mut Handle_WasmExportedFunction,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_ParkedThread_ptr_ptr {
    pub __i_: *mut *mut ParkedThread,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_PositionTableEntry_ptr {
    pub __i_: *mut PositionTableEntry,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_PropertyDetails_ptr {
    pub __i_: *mut PropertyDetails,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_Register_ptr {
    pub __i_: *mut Register,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_RunningThread_ptr_ptr {
    pub __i_: *mut *mut RunningThread,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_Segment_ptr_ptr {
    pub __i_: *mut *mut Segment,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_SegmentBase_ptr {
    pub __i_: *mut SegmentedTableBase_SegmentBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_Tagged_FixedArray_ptr {
    pub __i_: *mut Tagged_FixedArray,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___wrap_iter_Value_ptr_4a788 {
    pub __i_: *mut Token_Value,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_WasmCodePointer_ptr {
    pub __i_: *mut WasmCodePointer,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_XMMRegister_ptr {
    pub __i_: *mut XMMRegister,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_AllocatedOperand_ptr {
    pub __i_: *mut AllocatedOperand,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_ConstantOperand_ptr {
    pub __i_: *mut ConstantOperand,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_FeedbackSource_ptr {
    pub __i_: *mut FeedbackSource,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_InstructionOperand_ptr {
    pub __i_: *mut InstructionOperand,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_BlockCompletion_ptr {
    pub __i_: *mut InstructionSequenceTest_BlockCompletion,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_LoopData_ptr {
    pub __i_: *mut InstructionSequenceTest_LoopData,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_PersistentMap_i32_i32_ptr {
    pub __i_: *mut PersistentMap_i32_i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_Type_ptr {
    pub __i_: *mut Type,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_Block_ptr_ptr {
    pub __i_: *mut *mut crate::src::compiler::turboshaft::graph::Block,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_Kind_ptr {
    pub __i_: *mut Simd128UnaryOp_Kind,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_RegisterTransfer_ptr {
    pub __i_: *mut BytecodeRegisterOptimizerTest_RegisterTransfer,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_GoldenCase_ptr {
    pub __i_: *mut GoldenCase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_StackEntry_ptr {
    pub __i_: *mut HAMT_i32_i32_Iterator__StackEntry,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_Flag_ptr {
    pub __i_: *mut Flag,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_Node_ptr_ptr {
    pub __i_: *mut *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_InternalFieldData_ptr_ptr {
    pub __i_: *mut *mut InternalFieldData,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_OneByteResource_ptr_ptr {
    pub __i_: *mut *mut OneByteResource,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_TwoByteResource_ptr_ptr {
    pub __i_: *mut *mut TwoByteResource,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_DebugSideTableEntry_ptr {
    pub __i_: *mut DebugSideTableEntry,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_FuzzBinopOp_ptr {
    pub __i_: *mut FuzzBinopOp,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_GenericKind_ptr {
    pub __i_: *mut GenericKind,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_RefTypeKind_ptr {
    pub __i_: *mut RefTypeKind,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_WasmOpcode_ptr {
    pub __i_: *mut WasmOpcode,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_WasmValue_ptr {
    pub __i_: *mut WasmValue,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_FieldType_ptr {
    pub __i_: *mut FieldType,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_Module_ptr {
    pub __i_: *mut Module,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_RecursionGroup_ptr {
    pub __i_: *mut RecursionGroup,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_SubType_ptr {
    pub __i_: *mut SubType,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_ValType_ptr {
    pub __i_: *mut ValType,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_WasmModuleCompiled_ptr {
    pub __i_: *mut WasmModuleCompiled,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_WasmModuleDecoded_ptr {
    pub __i_: *mut WasmModuleDecoded,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_WasmModuleInstantiated_ptr {
    pub __i_: *mut WasmModuleInstantiated,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___wrap_iter_const_void_ptr_ptr_c9163 {
    pub __i_: *const *mut rt::c_void,
}

impl __wrap_iter_pair_usize_i32_ptr {
    #[inline]
    pub unsafe fn new() -> Self { Self { __i_: std::ptr::null_mut::<pair_usize_i32>() } }
}

impl __wrap_iter_const_Value_ptr {
    #[inline]
    pub unsafe fn new_Value_ptr_0(__u: __Cr___wrap_iter_Value_ptr_8b599) -> Self { Self { __i_: __u.__i_ } }
}

impl __wrap_iter_const_CopyableAny_ptr {
    #[inline]
    pub unsafe fn new_CopyableAny_ptr_0(__u: __wrap_iter_CopyableAny_ptr) -> Self { Self { __i_: __u.__i_ } }
}

impl __wrap_iter_const_DictionaryEntry_string_ptr {
    #[inline]
    pub unsafe fn new_DictionaryEntry_string_ptr_0(__u: __wrap_iter_DictionaryEntry_string_ptr) -> Self {
        Self { __i_: __u.__i_ }
    }
}

impl __wrap_iter_761e {
    #[inline]
    pub unsafe fn new_DictionaryEntry_vector_i32_ptr_0(__u: __wrap_iter_DictionaryEntry_vector_i32_ptr) -> Self {
        Self { __i_: __u.__i_ }
    }
}

impl __wrap_iter_37a1 {
    #[inline]
    pub unsafe fn new_DictionaryEntry_vector_u8_ptr_0(__u: __wrap_iter_DictionaryEntry_vector_u8_ptr) -> Self {
        Self { __i_: __u.__i_ }
    }
}

impl __wrap_iter_85cb {
    #[inline]
    pub unsafe fn new_DictionaryEntry_vector_u16_ptr_0(__u: __wrap_iter_DictionaryEntry_vector_u16_ptr) -> Self {
        Self { __i_: __u.__i_ }
    }
}

impl __wrap_iter_const_Edge_ptr {
    #[inline]
    pub unsafe fn new_Edge_ptr_0(__u: __wrap_iter_Edge_ptr) -> Self { Self { __i_: __u.__i_ } }
}

impl __wrap_iter_const_ASTNode_ptr {
    #[inline]
    pub unsafe fn new_ASTNode_ptr_0(__u: __wrap_iter_ASTNode_ptr) -> Self { Self { __i_: __u.__i_ } }
}

impl __wrap_iter_const_i16_ptr {
    #[inline]
    pub unsafe fn new_i16_ptr_0(__u: __wrap_iter_i16_ptr) -> Self { Self { __i_: __u.__i_ } }
}

impl __wrap_iter_const_pair_i32_i32_ptr {
    #[inline]
    pub unsafe fn new_pair_i32_i32_ptr_0(__u: __wrap_iter_pair_i32_i32_ptr) -> Self { Self { __i_: __u.__i_ } }
}

impl __wrap_iter_const_string_view_ptr {
    #[inline]
    pub unsafe fn new_string_view_ptr_0(__u: __wrap_iter_string_view_ptr) -> Self { Self { __i_: __u.__i_ } }
}

impl __Cr___wrap_iter_const_u16_ptr_b8fd7 {
    #[inline]
    pub unsafe fn new_u16_ptr_0(__u: __Cr___wrap_iter_u16_ptr_d44c5) -> Self { Self { __i_: __u.__i_ } }
}

impl __wrap_iter_const_DriverActionSpec_ptr {
    #[inline]
    pub unsafe fn new_DriverActionSpec_ptr_0(__u: __wrap_iter_DriverActionSpec_ptr) -> Self { Self { __i_: __u.__i_ } }
}

impl __wrap_iter_const_EdgeSpec_ptr {
    #[inline]
    pub unsafe fn new_EdgeSpec_ptr_0(__u: __wrap_iter_EdgeSpec_ptr) -> Self { Self { __i_: __u.__i_ } }
}

impl __wrap_iter_const_SourceModuleSpec_ptr {
    #[inline]
    pub unsafe fn new_SourceModuleSpec_ptr_0(__u: __wrap_iter_SourceModuleSpec_ptr) -> Self { Self { __i_: __u.__i_ } }
}

impl __wrap_iter_const_StmtSpec_ptr {
    #[inline]
    pub unsafe fn new_StmtSpec_ptr_0(__u: __wrap_iter_StmtSpec_ptr) -> Self { Self { __i_: __u.__i_ } }
}

impl __wrap_iter_const_SyntheticModuleKind_ptr {
    #[inline]
    pub unsafe fn new_SyntheticModuleKind_ptr_0(__u: __wrap_iter_SyntheticModuleKind_ptr) -> Self {
        Self { __i_: __u.__i_ }
    }
}

impl __wrap_iter_const_Handle_FixedArray_ptr {
    #[inline]
    pub unsafe fn new_Handle_FixedArray_ptr_0(__u: __wrap_iter_Handle_FixedArray_ptr) -> Self {
        Self { __i_: __u.__i_ }
    }
}

impl __wrap_iter_const_FuzzBinopOp_ptr {
    #[inline]
    pub unsafe fn new_FuzzBinopOp_ptr_0(__u: __wrap_iter_FuzzBinopOp_ptr) -> Self { Self { __i_: __u.__i_ } }
}

impl __wrap_iter_const_ValueType_ptr {
    #[inline]
    pub unsafe fn new_ValueType_ptr_0(__u: __wrap_iter_ValueType_ptr) -> Self { Self { __i_: __u.__i_ } }
}

impl __wrap_iter_const_FieldType_ptr {
    #[inline]
    pub unsafe fn new_FieldType_ptr_0(__u: __wrap_iter_FieldType_ptr) -> Self { Self { __i_: __u.__i_ } }
}

impl __wrap_iter_const_Module_ptr {
    #[inline]
    pub unsafe fn new_Module_ptr_0(__u: __wrap_iter_Module_ptr) -> Self { Self { __i_: __u.__i_ } }
}

impl __wrap_iter_const_RecursionGroup_ptr {
    #[inline]
    pub unsafe fn new_RecursionGroup_ptr_0(__u: __wrap_iter_RecursionGroup_ptr) -> Self { Self { __i_: __u.__i_ } }
}

impl __wrap_iter_const_SubType_ptr {
    #[inline]
    pub unsafe fn new_SubType_ptr_0(__u: __wrap_iter_SubType_ptr) -> Self { Self { __i_: __u.__i_ } }
}

impl __wrap_iter_const_ValType_ptr {
    #[inline]
    pub unsafe fn new_ValType_ptr_0(__u: __wrap_iter_ValType_ptr) -> Self { Self { __i_: __u.__i_ } }
}

impl __Cr___wrap_iter_const_void_ptr_ptr_7ee15 {
    #[inline]
    pub unsafe fn new_void_ptr_ptr_0(__u: __wrap_iter_void_ptr_ptr) -> Self { Self { __i_: __u.__i_ } }
}

impl __Cr___wrap_iter_const_void_ptr_ptr_c9163 {
    #[inline]
    pub unsafe fn new_void_ptr_ptr_0(
        __u: crate::src::copies::lib::__iterator::wrap_iter::__wrap_iter_void_ptr_ptr,
    ) -> Self {
        Self { __i_: __u.__i_ }
    }
}

impl __wrap_iter_const_Value_ptr {
    #[inline]
    pub unsafe fn op_deref(self) -> *const Value { self.__i_ }
}

impl __wrap_iter_const_AnyInvocable_fn_ptr {
    #[inline]
    pub unsafe fn op_deref(self) -> *const absl_AnyInvocable_fn_1c00c { self.__i_ }
}

impl __wrap_iter_const_Block_ptr {
    #[inline]
    pub unsafe fn op_deref(self) -> *const Block { self.__i_ }
}

impl __wrap_iter_const_f32_ptr {
    #[inline]
    pub unsafe fn op_deref(self) -> *const f32 { self.__i_ }
}

impl __wrap_iter_const_CopyableAny_ptr {
    #[inline]
    pub unsafe fn op_deref(self) -> *const CopyableAny { self.__i_ }
}

impl __wrap_iter_const_DictionaryEntry_string_ptr {
    #[inline]
    pub unsafe fn op_deref(self) -> *const DictionaryEntry_string { self.__i_ }
}

impl __wrap_iter_761e {
    #[inline]
    pub unsafe fn op_deref(self) -> *const DictionaryEntry_vector_i32 { self.__i_ }
}

impl __wrap_iter_37a1 {
    #[inline]
    pub unsafe fn op_deref(self) -> *const DictionaryEntry_vector_u8 { self.__i_ }
}

impl __wrap_iter_85cb {
    #[inline]
    pub unsafe fn op_deref(self) -> *const DictionaryEntry_vector_u16 { self.__i_ }
}

impl __wrap_iter_const_Edge_ptr {
    #[inline]
    pub unsafe fn op_deref(self) -> *const RegexpDFA_Edge { self.__i_ }
}

impl __wrap_iter_const_StateTransition_ptr {
    #[inline]
    pub unsafe fn op_deref(self) -> *const RegexpDFA_State_StateTransition { self.__i_ }
}

impl __wrap_iter_const_isize_ptr {
    #[inline]
    pub unsafe fn op_deref(self) -> *const isize { self.__i_ }
}

impl __wrap_iter_const_i64_ptr {
    #[inline]
    pub unsafe fn op_deref(self) -> *const i64 { self.__i_ }
}

impl __wrap_iter_const_i16_ptr {
    #[inline]
    pub unsafe fn op_deref(self) -> *const i16 { self.__i_ }
}

impl __wrap_iter_const_i8_ptr {
    #[inline]
    pub unsafe fn op_deref(self) -> *const i8 { self.__i_ }
}

impl __wrap_iter_const_path_ptr {
    #[inline]
    pub unsafe fn op_deref(self) -> *const path { self.__i_ }
}

impl __wrap_iter_9b36 {
    #[inline]
    pub unsafe fn op_deref(self) -> *const pair_const_UseCounterFeature_i32 { self.__i_ }
}

impl __wrap_iter_fb81 {
    #[inline]
    pub unsafe fn op_deref(self) -> *const pair_span_const_u8_9d38 { self.__i_ }
}

impl __wrap_iter_const_pair_string_usize_ptr {
    #[inline]
    pub unsafe fn op_deref(self) -> *const pair_string_usize { self.__i_ }
}

impl __wrap_iter_const_pair_string_ByteSize_ptr {
    #[inline]
    pub unsafe fn op_deref(self) -> *const pair_string_ByteSize { self.__i_ }
}

impl __wrap_iter_f797 {
    #[inline]
    pub unsafe fn op_deref(self) -> *const pair_CanonicalShuffle_d4f0 { self.__i_ }
}

impl __wrap_iter_const_u64_ptr {
    #[inline]
    pub unsafe fn op_deref(self) -> *const u64 { self.__i_ }
}

impl __wrap_iter_const_Foo_ptr {
    #[inline]
    pub unsafe fn op_deref(self) -> *const Foo { self.__i_ }
}

impl __wrap_iter_const_NonTrivial_i32_ptr {
    #[inline]
    pub unsafe fn op_deref(self) -> *const NonTrivial_i32 { self.__i_ }
}

impl __wrap_iter_const_SharedFlag_ptr {
    #[inline]
    pub unsafe fn op_deref(self) -> *const SharedFlag { self.__i_ }
}

impl __wrap_iter_const_FlagAndName_ptr {
    #[inline]
    pub unsafe fn op_deref(self) -> *const FlagAndName { self.__i_ }
}

impl __wrap_iter_const_Handle_FixedArray_ptr {
    #[inline]
    pub unsafe fn op_deref(self) -> *const Handle_FixedArray { self.__i_ }
}

impl __wrap_iter_const_MachineRepresentation_ptr {
    #[inline]
    pub unsafe fn op_deref(self) -> *const MachineRepresentation { self.__i_ }
}

impl __wrap_iter_const_MachineType_ptr {
    #[inline]
    pub unsafe fn op_deref(self) -> *const MachineType { self.__i_ }
}

impl __wrap_iter_36f7 {
    #[inline]
    pub unsafe fn op_deref(self) -> *const MicrotaskQueueTestConfig { self.__i_ }
}

impl __wrap_iter_const_PositionTableEntry_ptr {
    #[inline]
    pub unsafe fn op_deref(self) -> *const PositionTableEntry { self.__i_ }
}

impl __wrap_iter_const_FunctionId_ptr {
    #[inline]
    pub unsafe fn op_deref(self) -> *const Runtime_FunctionId { self.__i_ }
}

impl __wrap_iter_const_ParameterType_ptr {
    #[inline]
    pub unsafe fn op_deref(self) -> *const ParameterType { self.__i_ }
}

impl __wrap_iter_const_AllocatedOperand_ptr {
    #[inline]
    pub unsafe fn op_deref(self) -> *const AllocatedOperand { self.__i_ }
}

impl __wrap_iter_const_ElementAccess_ptr {
    #[inline]
    pub unsafe fn op_deref(self) -> *const ElementAccess { self.__i_ }
}

impl __wrap_iter_const_WriteBarrierKind_ptr {
    #[inline]
    pub unsafe fn op_deref(self) -> *const WriteBarrierKind { self.__i_ }
}

impl __Cr___wrap_iter_const_SharedOperator_ptr_ac792 {
    #[inline]
    pub unsafe fn op_deref(self) -> *const SharedOperator { self.__i_ }
}

impl __Cr___wrap_iter_const_SharedOperator_ptr_82e33 {
    #[inline]
    pub unsafe fn op_deref(self) -> *const crate::test_::unittests::compiler::js_operator_unittest::SharedOperator {
        self.__i_
    }
}

impl __wrap_iter_const_PureOperator_ptr {
    #[inline]
    pub unsafe fn op_deref(self) -> *const PureOperator { self.__i_ }
}

impl __wrap_iter_const_BinaryOperation_ptr {
    #[inline]
    pub unsafe fn op_deref(self) -> *const BinaryOperation { self.__i_ }
}

impl __wrap_iter_3a9f {
    #[inline]
    pub unsafe fn op_deref(self) -> *const LoadWithToInt64Extension { self.__i_ }
}

impl __wrap_iter_const_MachInst2_ptr {
    #[inline]
    pub unsafe fn op_deref(self) -> *const MachInst2 { self.__i_ }
}

impl __wrap_iter_const_MemoryAccess_ptr {
    #[inline]
    pub unsafe fn op_deref(self) -> *const MemoryAccess { self.__i_ }
}

impl __wrap_iter_const_AddOrSub128_ptr {
    #[inline]
    pub unsafe fn op_deref(self) -> *const AddOrSub128 { self.__i_ }
}

impl __wrap_iter_const_ArchShuffle_ptr {
    #[inline]
    pub unsafe fn op_deref(self) -> *const ArchShuffle { self.__i_ }
}

impl __wrap_iter_const_BoundedLoop_ptr {
    #[inline]
    pub unsafe fn op_deref(self) -> *const BoundedLoop { self.__i_ }
}

impl __wrap_iter_const_BoundedPartialLoop_ptr {
    #[inline]
    pub unsafe fn op_deref(self) -> *const BoundedPartialLoop { self.__i_ }
}

impl __wrap_iter_const_OverflowBinopOp_ptr {
    #[inline]
    pub unsafe fn op_deref(self) -> *const OverflowBinopOp { self.__i_ }
}

impl __wrap_iter_const_ShuffleWithZeroInput_ptr {
    #[inline]
    pub unsafe fn op_deref(self) -> *const ShuffleWithZeroInput { self.__i_ }
}

impl __wrap_iter_const_SwizzleConstants_ptr {
    #[inline]
    pub unsafe fn op_deref(self) -> *const SwizzleConstants { self.__i_ }
}

impl __wrap_iter_const_TestCaseData_ptr {
    #[inline]
    pub unsafe fn op_deref(self) -> *const TestCaseData { self.__i_ }
}

impl __wrap_iter_const_AddressType_ptr {
    #[inline]
    pub unsafe fn op_deref(self) -> *const AddressType { self.__i_ }
}

impl __wrap_iter_const_CompileType_ptr {
    #[inline]
    pub unsafe fn op_deref(self) -> *const CompileType { self.__i_ }
}

impl __wrap_iter_const_TrapHandlerStyle_ptr {
    #[inline]
    pub unsafe fn op_deref(self) -> *const TrapHandlerStyle { self.__i_ }
}

impl __wrap_iter_const_FieldType_ptr {
    #[inline]
    pub unsafe fn op_deref(self) -> *const FieldType { self.__i_ }
}

impl __wrap_iter_const_Module_ptr {
    #[inline]
    pub unsafe fn op_deref(self) -> *const Module { self.__i_ }
}

impl __wrap_iter_const_SubType_ptr {
    #[inline]
    pub unsafe fn op_deref(self) -> *const SubType { self.__i_ }
}

impl __wrap_iter_const_ValType_ptr {
    #[inline]
    pub unsafe fn op_deref(self) -> *const ValType { self.__i_ }
}

impl __Cr___wrap_iter_const_void_ptr_ptr_7ee15 {
    #[inline]
    pub unsafe fn op_deref(self) -> *const *const rt::c_void { self.__i_ }
}

impl __wrap_iter_Block_ptr {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut Block { self.__i_ }
}

impl __wrap_iter_7393 {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut BasicMember_GCed_50b4 { self.__i_ }
}

impl __wrap_iter_Input_ptr {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut FuzzTestFuzzerImpl_Input { self.__i_ }
}

impl __wrap_iter_Edge_ptr {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut RegexpDFA_Edge { self.__i_ }
}

impl __wrap_iter_StateTransition_ptr {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut RegexpDFA_State_StateTransition { self.__i_ }
}

impl __wrap_iter_ASTNode_ptr {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut ASTNode { self.__i_ }
}

impl __wrap_iter_i64_ptr {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut i64 { self.__i_ }
}

impl __wrap_iter_raw_view_ptr {
    #[inline]
    pub unsafe fn op_deref(
        self,
    ) -> *mut Splitter_ByChar_AllowEmpty_string_view_ConvertToContainer_vector_string_view_string_view_call_raw_view
    {
        self.__i_
    }
}

impl __wrap_iter_i16_ptr {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut i16 { self.__i_ }
}

impl __wrap_iter_i8_ptr {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut i8 { self.__i_ }
}

impl __wrap_iter_pair_i32_i32_ptr {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut pair_i32_i32 { self.__i_ }
}

impl __wrap_iter_pair_vector_i32_vector_i32_ptr {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut pair_vector_i32_vector_i32 { self.__i_ }
}

impl __wrap_iter_pair_usize_i32_ptr {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut pair_usize_i32 { self.__i_ }
}

impl __wrap_iter_cf9f {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut pair_LocationOperand_LocationOperand { self.__i_ }
}

impl __wrap_iter_Matcher_i32_ref_ptr {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut Matcher_i32_ref { self.__i_ }
}

impl __wrap_iter_Matcher_string_ref_ptr {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut Matcher_string_ref { self.__i_ }
}

impl __wrap_iter_Matcher_u8_ref_ptr {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut Matcher_u8_ref { self.__i_ }
}

impl __wrap_iter_Matcher_u32_ref_ptr {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut Matcher_u32_ref { self.__i_ }
}

impl __wrap_iter_Matcher_BasicBlock_ptr_ref_ptr {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut Matcher_BasicBlock_ptr_ref { self.__i_ }
}

impl __wrap_iter_Matcher_Node_ptr_ref_ptr {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut Matcher_Node_ptr_ref { self.__i_ }
}

impl __wrap_iter_u64_ptr {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut u64 { self.__i_ }
}

impl __Cr___wrap_iter_u16_ptr_d44c5 {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut u16 { self.__i_ }
}

impl __wrap_iter_4bca {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut DirectHandleUnchecked_HeapNumber { self.__i_ }
}

impl __wrap_iter_DirectHandleUnchecked_Object_ptr {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut DirectHandleUnchecked_Object { self.__i_ }
}

impl __wrap_iter_b176 {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut DirectHandleUnchecked_String_ { self.__i_ }
}

impl __wrap_iter_Handle_FixedArray_ptr {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut Handle_FixedArray { self.__i_ }
}

impl __wrap_iter_Handle_HeapNumber_ptr {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut Handle_HeapNumber { self.__i_ }
}

impl __wrap_iter_Handle_JSObject_ptr {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut Handle_JSObject { self.__i_ }
}

impl __wrap_iter_Handle_WasmExportedFunction_ptr {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut Handle_WasmExportedFunction { self.__i_ }
}

impl __wrap_iter_AllocatedOperand_ptr {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut AllocatedOperand { self.__i_ }
}

impl __wrap_iter_WasmCode_ptr_ptr {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut *mut WasmCode { self.__i_ }
}

impl crate::src::copies::lib::__iterator::wrap_iter::__wrap_iter_void_ptr_ptr {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut *mut rt::c_void { self.__i_ }
}

impl __wrap_iter_b997 {
    #[inline]
    pub unsafe fn op_arrow(self) -> *const BasicMember_GCed_50b4 { __to_address_4b08(self.__i_) }
}

impl __wrap_iter_const_CopyableAny_ptr {
    #[inline]
    pub unsafe fn op_arrow(self) -> *const CopyableAny { __to_address_const_CopyableAny(self.__i_) }
}

impl __wrap_iter_const_DictionaryEntry_string_ptr {
    #[inline]
    pub unsafe fn op_arrow(self) -> *const DictionaryEntry_string {
        __to_address_const_DictionaryEntry_string(self.__i_)
    }
}

impl __wrap_iter_761e {
    #[inline]
    pub unsafe fn op_arrow(self) -> *const DictionaryEntry_vector_i32 {
        __to_address_const_DictionaryEntry_vector_i32(self.__i_)
    }
}

impl __wrap_iter_37a1 {
    #[inline]
    pub unsafe fn op_arrow(self) -> *const DictionaryEntry_vector_u8 {
        __to_address_const_DictionaryEntry_vector_u8(self.__i_)
    }
}

impl __wrap_iter_85cb {
    #[inline]
    pub unsafe fn op_arrow(self) -> *const DictionaryEntry_vector_u16 {
        __to_address_const_DictionaryEntry_vector_u16(self.__i_)
    }
}

impl __wrap_iter_const_StateTransition_ptr {
    #[inline]
    pub unsafe fn op_arrow(self) -> *const RegexpDFA_State_StateTransition {
        __to_address_const_StateTransition(self.__i_)
    }
}

impl __wrap_iter_const_i16_ptr {
    #[inline]
    pub unsafe fn op_arrow(self) -> *const i16 { __to_address_const_i16(self.__i_) }
}

impl __wrap_iter_const_path_ptr {
    #[inline]
    pub unsafe fn op_arrow(self) -> *const path { __to_address_const_path(self.__i_) }
}

impl __wrap_iter_const_pair_i32_i32_ptr {
    #[inline]
    pub unsafe fn op_arrow(self) -> *const pair_i32_i32 { __to_address_const_pair_i32_i32(self.__i_) }
}

impl __wrap_iter_fb81 {
    #[inline]
    pub unsafe fn op_arrow(self) -> *const pair_span_const_u8_9d38 { __to_address_7279(self.__i_) }
}

impl __wrap_iter_const_DefaultExportKind_ptr {
    #[inline]
    pub unsafe fn op_arrow(self) -> *const DefaultExportKind { __to_address_const_DefaultExportKind(self.__i_) }
}

impl __wrap_iter_const_DriverActionKind_ptr {
    #[inline]
    pub unsafe fn op_arrow(self) -> *const DriverActionKind { __to_address_const_DriverActionKind(self.__i_) }
}

impl __wrap_iter_const_EdgeKind_ptr {
    #[inline]
    pub unsafe fn op_arrow(self) -> *const EdgeKind { __to_address_const_EdgeKind(self.__i_) }
}

impl __wrap_iter_const_OpKind_ptr {
    #[inline]
    pub unsafe fn op_arrow(self) -> *const OpKind { __to_address_const_OpKind(self.__i_) }
}

impl __wrap_iter_const_SyntheticModuleKind_ptr {
    #[inline]
    pub unsafe fn op_arrow(self) -> *const SyntheticModuleKind { __to_address_const_SyntheticModuleKind(self.__i_) }
}

impl __wrap_iter_const_ThenSettleKind_ptr {
    #[inline]
    pub unsafe fn op_arrow(self) -> *const ThenSettleKind { __to_address_const_ThenSettleKind(self.__i_) }
}

impl __wrap_iter_const_WrapperKind_ptr {
    #[inline]
    pub unsafe fn op_arrow(self) -> *const WrapperKind { __to_address_const_WrapperKind(self.__i_) }
}

impl __wrap_iter_const_SharedFlag_ptr {
    #[inline]
    pub unsafe fn op_arrow(self) -> *const SharedFlag { __to_address_const_SharedFlag(self.__i_) }
}

impl __wrap_iter_const_TestClass1_ptr {
    #[inline]
    pub unsafe fn op_arrow(self) -> *const TestClass1 { __to_address_const_TestClass1(self.__i_) }
}

impl __wrap_iter_const_ScopeType_ptr {
    #[inline]
    pub unsafe fn op_arrow(self) -> *const ScopeIterator_ScopeType { __to_address_const_ScopeType(self.__i_) }
}

impl __wrap_iter_const_SnapshotScopeId_ptr {
    #[inline]
    pub unsafe fn op_arrow(self) -> *const SnapshotScopeId { __to_address_const_SnapshotScopeId(self.__i_) }
}

impl __wrap_iter_const_FlagAndName_ptr {
    #[inline]
    pub unsafe fn op_arrow(self) -> *const FlagAndName { __to_address_const_FlagAndName(self.__i_) }
}

impl __wrap_iter_const_MachineType_ptr {
    #[inline]
    pub unsafe fn op_arrow(self) -> *const MachineType { __to_address_const_MachineType(self.__i_) }
}

impl __wrap_iter_36f7 {
    #[inline]
    pub unsafe fn op_arrow(self) -> *const MicrotaskQueueTestConfig {
        __to_address_const_MicrotaskQueueTestConfig(self.__i_)
    }
}

impl __wrap_iter_const_NumberFormatSpan_ptr {
    #[inline]
    pub unsafe fn op_arrow(self) -> *const NumberFormatSpan { __to_address_const_NumberFormatSpan(self.__i_) }
}

impl __wrap_iter_const_FunctionId_ptr {
    #[inline]
    pub unsafe fn op_arrow(self) -> *const Runtime_FunctionId { __to_address_const_FunctionId(self.__i_) }
}

impl __wrap_iter_const_Tagged_Object_ptr {
    #[inline]
    pub unsafe fn op_arrow(self) -> *const Tagged_Object { __to_address_const_Tagged_Object(self.__i_) }
}

impl __wrap_iter_const_AllocatedOperand_ptr {
    #[inline]
    pub unsafe fn op_arrow(self) -> *const AllocatedOperand { __to_address_const_AllocatedOperand(self.__i_) }
}

impl __wrap_iter_const_WriteBarrierKind_ptr {
    #[inline]
    pub unsafe fn op_arrow(self) -> *const WriteBarrierKind { __to_address_const_WriteBarrierKind(self.__i_) }
}

impl __wrap_iter_const_DebugSideTableEntry_ptr {
    #[inline]
    pub unsafe fn op_arrow(self) -> *const DebugSideTableEntry { __to_address_const_DebugSideTableEntry(self.__i_) }
}

impl __wrap_iter_const_AddressType_ptr {
    #[inline]
    pub unsafe fn op_arrow(self) -> *const AddressType { __to_address_const_AddressType(self.__i_) }
}

impl __wrap_iter_const_CompileType_ptr {
    #[inline]
    pub unsafe fn op_arrow(self) -> *const CompileType { __to_address_const_CompileType(self.__i_) }
}

impl __wrap_iter_const_GenericKind_ptr {
    #[inline]
    pub unsafe fn op_arrow(self) -> *const GenericKind { __to_address_const_GenericKind(self.__i_) }
}

impl __wrap_iter_const_Nullability_ptr {
    #[inline]
    pub unsafe fn op_arrow(self) -> *const Nullability { __to_address_const_Nullability(self.__i_) }
}

impl __wrap_iter_const_TrapHandlerStyle_ptr {
    #[inline]
    pub unsafe fn op_arrow(self) -> *const TrapHandlerStyle { __to_address_const_TrapHandlerStyle(self.__i_) }
}

impl __wrap_iter_const_ValueType_ptr {
    #[inline]
    pub unsafe fn op_arrow(self) -> *const ValueType { __to_address_const_ValueType(self.__i_) }
}

impl __wrap_iter_const_WasmOpcode_ptr {
    #[inline]
    pub unsafe fn op_arrow(self) -> *const WasmOpcode { __to_address_const_WasmOpcode(self.__i_) }
}

impl __wrap_iter_const_FieldType_ptr {
    #[inline]
    pub unsafe fn op_arrow(self) -> *const FieldType { __to_address_const_FieldType(self.__i_) }
}

impl __wrap_iter_const_ValType_ptr {
    #[inline]
    pub unsafe fn op_arrow(self) -> *const ValType { __to_address_const_ValType(self.__i_) }
}

impl __wrap_iter_const_HeapBase_ptr_ptr {
    #[inline]
    pub unsafe fn op_arrow(self) -> *const *mut HeapBase { __to_address_const_HeapBase_ptr(self.__i_) }
}

impl __wrap_iter_Edge_ptr {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut RegexpDFA_Edge { __to_address_Edge(self.__i_) }
}

impl __wrap_iter_StateTransition_ptr {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut RegexpDFA_State_StateTransition { __to_address_StateTransition(self.__i_) }
}

impl __wrap_iter_raw_view_ptr {
    #[inline]
    pub unsafe fn op_arrow(
        self,
    ) -> *mut Splitter_ByChar_AllowEmpty_string_view_ConvertToContainer_vector_string_view_string_view_call_raw_view
    {
        __to_address_raw_view(self.__i_)
    }
}

impl __wrap_iter_Splice_ptr {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut Splice { __to_address_Splice(self.__i_) }
}

impl __wrap_iter_pair_string_Regexp_ptr_ptr {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut pair_string_Regexp_ptr { __to_address_pair_string_Regexp_ptr(self.__i_) }
}

impl __wrap_iter_pair_usize_i32_ptr {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut pair_usize_i32 { __to_address_pair_usize_i32(self.__i_) }
}

impl __wrap_iter_cf9f {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut pair_LocationOperand_LocationOperand { __to_address_50bc(self.__i_) }
}

impl __Cr___wrap_iter_u16_ptr_d44c5 {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut u16 { __Cr___to_address_u16_u16_ptr_141_82f08(self.__i_) }
}

impl __wrap_iter_NonTrivial_i32_ptr {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut NonTrivial_i32 { __to_address_NonTrivial_i32(self.__i_) }
}

impl __wrap_iter_SnapshotScopeId_ptr {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut SnapshotScopeId { __to_address_SnapshotScopeId(self.__i_) }
}

impl __wrap_iter_Handle_FixedArray_ptr {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut Handle_FixedArray { __to_address_Handle_FixedArray(self.__i_) }
}

impl __wrap_iter_Tagged_Object_ptr {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut Tagged_Object { __to_address_Tagged_Object(self.__i_) }
}

impl __wrap_iter_GenericKind_ptr {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut GenericKind { __to_address_GenericKind(self.__i_) }
}

impl __wrap_iter_WasmOpcode_ptr {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut WasmOpcode { __to_address_WasmOpcode(self.__i_) }
}

impl __wrap_iter_WasmValue_ptr {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut WasmValue { __to_address_WasmValue(self.__i_) }
}

impl crate::src::copies::lib::__iterator::wrap_iter::__wrap_iter_void_ptr_ptr {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut *mut rt::c_void { __to_address_void_ptr(self.__i_) }
}

impl __wrap_iter_const_Value_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.add(1);
        this
    }
}

impl __wrap_iter_const_AnyInvocable_fn_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.add(1);
        this
    }
}

impl __wrap_iter_const_Block_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.add(1);
        this
    }
}

impl __wrap_iter_const_f32_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.add(1);
        this
    }
}

impl __wrap_iter_const_CopyableAny_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.add(1);
        this
    }
}

impl __wrap_iter_const_DictionaryEntry_string_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.add(1);
        this
    }
}

impl __wrap_iter_761e {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.add(1);
        this
    }
}

impl __wrap_iter_37a1 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.add(1);
        this
    }
}

impl __wrap_iter_85cb {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.add(1);
        this
    }
}

impl __wrap_iter_const_Edge_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.add(1);
        this
    }
}

impl __wrap_iter_const_StateTransition_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.add(1);
        this
    }
}

impl __wrap_iter_const_isize_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.add(1);
        this
    }
}

impl __wrap_iter_const_i64_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.add(1);
        this
    }
}

impl __wrap_iter_const_i16_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.add(1);
        this
    }
}

impl __wrap_iter_const_i8_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.add(1);
        this
    }
}

impl __wrap_iter_const_path_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.add(1);
        this
    }
}

impl __wrap_iter_9b36 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.add(1);
        this
    }
}

impl __wrap_iter_fb81 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.add(1);
        this
    }
}

impl __wrap_iter_const_pair_string_usize_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.add(1);
        this
    }
}

impl __wrap_iter_const_pair_string_ByteSize_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.add(1);
        this
    }
}

impl __wrap_iter_f797 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.add(1);
        this
    }
}

impl __wrap_iter_const_u64_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.add(1);
        this
    }
}

impl __wrap_iter_const_Foo_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.add(1);
        this
    }
}

impl __wrap_iter_const_NonTrivial_i32_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.add(1);
        this
    }
}

impl __wrap_iter_const_SharedFlag_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.add(1);
        this
    }
}

impl __wrap_iter_const_FlagAndName_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.add(1);
        this
    }
}

impl __wrap_iter_const_Handle_FixedArray_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.add(1);
        this
    }
}

impl __wrap_iter_const_MachineRepresentation_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.add(1);
        this
    }
}

impl __wrap_iter_const_MachineType_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.add(1);
        this
    }
}

impl __wrap_iter_36f7 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.add(1);
        this
    }
}

impl __wrap_iter_const_PositionTableEntry_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.add(1);
        this
    }
}

impl __wrap_iter_const_FunctionId_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.add(1);
        this
    }
}

impl __wrap_iter_const_ParameterType_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.add(1);
        this
    }
}

impl __wrap_iter_const_AllocatedOperand_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.add(1);
        this
    }
}

impl __wrap_iter_const_ElementAccess_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.add(1);
        this
    }
}

impl __wrap_iter_const_WriteBarrierKind_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.add(1);
        this
    }
}

impl __Cr___wrap_iter_const_SharedOperator_ptr_ac792 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.add(1);
        this
    }
}

impl __Cr___wrap_iter_const_SharedOperator_ptr_82e33 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.add(1);
        this
    }
}

impl __wrap_iter_const_PureOperator_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.add(1);
        this
    }
}

impl __wrap_iter_const_BinaryOperation_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.add(1);
        this
    }
}

impl __wrap_iter_3a9f {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.add(1);
        this
    }
}

impl __wrap_iter_const_MachInst2_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.add(1);
        this
    }
}

impl __wrap_iter_const_MemoryAccess_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.add(1);
        this
    }
}

impl __wrap_iter_const_AddOrSub128_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.add(1);
        this
    }
}

impl __wrap_iter_const_ArchShuffle_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.add(1);
        this
    }
}

impl __wrap_iter_const_BoundedLoop_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.add(1);
        this
    }
}

impl __wrap_iter_const_BoundedPartialLoop_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.add(1);
        this
    }
}

impl __wrap_iter_const_OverflowBinopOp_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.add(1);
        this
    }
}

impl __wrap_iter_const_ShuffleWithZeroInput_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.add(1);
        this
    }
}

impl __wrap_iter_const_SwizzleConstants_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.add(1);
        this
    }
}

impl __wrap_iter_const_TestCaseData_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.add(1);
        this
    }
}

impl __wrap_iter_const_AddressType_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.add(1);
        this
    }
}

impl __wrap_iter_const_CompileType_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.add(1);
        this
    }
}

impl __wrap_iter_const_TrapHandlerStyle_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.add(1);
        this
    }
}

impl __wrap_iter_const_FieldType_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.add(1);
        this
    }
}

impl __wrap_iter_const_Module_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.add(1);
        this
    }
}

impl __wrap_iter_const_SubType_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.add(1);
        this
    }
}

impl __wrap_iter_const_ValType_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.add(1);
        this
    }
}

impl __Cr___wrap_iter_const_void_ptr_ptr_7ee15 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.add(1);
        this
    }
}

impl __wrap_iter_7393 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.add(1);
        this
    }
}

impl __wrap_iter_Input_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.add(1);
        this
    }
}

impl __wrap_iter_Edge_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.add(1);
        this
    }
}

impl __wrap_iter_StateTransition_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.add(1);
        this
    }
}

impl __wrap_iter_i64_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.add(1);
        this
    }
}

impl __wrap_iter_raw_view_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.add(1);
        this
    }
}

impl __wrap_iter_Splice_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.add(1);
        this
    }
}

impl __wrap_iter_i16_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.add(1);
        this
    }
}

impl __wrap_iter_i8_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.add(1);
        this
    }
}

impl __wrap_iter_pair_i32_i32_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.add(1);
        this
    }
}

impl __wrap_iter_pair_vector_i32_vector_i32_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.add(1);
        this
    }
}

impl __wrap_iter_pair_usize_i32_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.add(1);
        this
    }
}

impl __wrap_iter_cf9f {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.add(1);
        this
    }
}

impl __wrap_iter_Matcher_i32_ref_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.add(1);
        this
    }
}

impl __wrap_iter_Matcher_string_ref_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.add(1);
        this
    }
}

impl __wrap_iter_Matcher_u8_ref_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.add(1);
        this
    }
}

impl __wrap_iter_Matcher_u32_ref_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.add(1);
        this
    }
}

impl __wrap_iter_Matcher_BasicBlock_ptr_ref_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.add(1);
        this
    }
}

impl __wrap_iter_Matcher_Node_ptr_ref_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.add(1);
        this
    }
}

impl __wrap_iter_u64_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.add(1);
        this
    }
}

impl __Cr___wrap_iter_u16_ptr_d44c5 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.add(1);
        this
    }
}

impl __wrap_iter_4bca {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.add(1);
        this
    }
}

impl __wrap_iter_DirectHandleUnchecked_Object_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.add(1);
        this
    }
}

impl __wrap_iter_b176 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.add(1);
        this
    }
}

impl __wrap_iter_Handle_FixedArray_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.add(1);
        this
    }
}

impl __wrap_iter_Handle_HeapNumber_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.add(1);
        this
    }
}

impl __wrap_iter_Handle_JSObject_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.add(1);
        this
    }
}

impl __wrap_iter_Handle_WasmExportedFunction_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.add(1);
        this
    }
}

impl __wrap_iter_AllocatedOperand_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.add(1);
        this
    }
}

impl __wrap_iter_WasmCode_ptr_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.add(1);
        this
    }
}

impl crate::src::copies::lib::__iterator::wrap_iter::__wrap_iter_void_ptr_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.add(1);
        this
    }
}

impl __wrap_iter_const_i32_ptr {
    #[inline]
    pub unsafe fn op_post_inc(this: *mut Self, p1: i32) -> Self {
        let tmp = *this;
        Self::op_inc(this);
        tmp
    }
}

impl __wrap_iter_const_u8_ptr {
    #[inline]
    pub unsafe fn op_post_inc(this: *mut Self, p1: i32) -> Self {
        let tmp = *this;
        Self::op_inc(this);
        tmp
    }
}

impl __Cr___wrap_iter_const_u16_ptr_b8fd7 {
    #[inline]
    pub unsafe fn op_post_inc(this: *mut Self, p1: i32) -> Self {
        let tmp = *this;
        Self::op_inc(this);
        tmp
    }
}

impl __wrap_iter_Matcher_i32_ref_ptr {
    #[inline]
    pub unsafe fn op_post_inc(this: *mut Self, p1: i32) -> Self {
        let tmp = *this;
        Self::op_inc(this);
        tmp
    }
}

impl __wrap_iter_Matcher_string_ref_ptr {
    #[inline]
    pub unsafe fn op_post_inc(this: *mut Self, p1: i32) -> Self {
        let tmp = *this;
        Self::op_inc(this);
        tmp
    }
}

impl __wrap_iter_Matcher_u8_ref_ptr {
    #[inline]
    pub unsafe fn op_post_inc(this: *mut Self, p1: i32) -> Self {
        let tmp = *this;
        Self::op_inc(this);
        tmp
    }
}

impl __wrap_iter_Matcher_u32_ref_ptr {
    #[inline]
    pub unsafe fn op_post_inc(this: *mut Self, p1: i32) -> Self {
        let tmp = *this;
        Self::op_inc(this);
        tmp
    }
}

impl __wrap_iter_Matcher_BasicBlock_ptr_ref_ptr {
    #[inline]
    pub unsafe fn op_post_inc(this: *mut Self, p1: i32) -> Self {
        let tmp = *this;
        Self::op_inc(this);
        tmp
    }
}

impl __wrap_iter_Matcher_Node_ptr_ref_ptr {
    #[inline]
    pub unsafe fn op_post_inc(this: *mut Self, p1: i32) -> Self {
        let tmp = *this;
        Self::op_inc(this);
        tmp
    }
}

impl __wrap_iter_7f91 {
    #[inline]
    pub unsafe fn op_dec(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.sub(1);
        this
    }
}

impl __wrap_iter_const_Handle_FixedArray_ptr {
    #[inline]
    pub unsafe fn op_dec(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.sub(1);
        this
    }
}

impl __Cr___wrap_iter_const_void_ptr_ptr_7ee15 {
    #[inline]
    pub unsafe fn op_dec(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.sub(1);
        this
    }
}

impl __wrap_iter_Block_ptr {
    #[inline]
    pub unsafe fn op_dec(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.sub(1);
        this
    }
}

impl __wrap_iter_Input_ptr {
    #[inline]
    pub unsafe fn op_dec(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.sub(1);
        this
    }
}

impl __wrap_iter_Edge_ptr {
    #[inline]
    pub unsafe fn op_dec(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.sub(1);
        this
    }
}

impl __wrap_iter_pair_usize_i32_ptr {
    #[inline]
    pub unsafe fn op_dec(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.sub(1);
        this
    }
}

impl __wrap_iter_AllocatedOperand_ptr {
    #[inline]
    pub unsafe fn op_dec(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.sub(1);
        this
    }
}

impl __wrap_iter_b997 {
    #[inline]
    pub unsafe fn op_add(self, __n: isize) -> Self {
        let mut w = self;
        Self::op_add_assign(&raw mut w, __n);
        w
    }
}

impl __wrap_iter_const_CopyableAny_ptr {
    #[inline]
    pub unsafe fn op_add(self, __n: isize) -> Self {
        let mut w = self;
        Self::op_add_assign(&raw mut w, __n);
        w
    }
}

impl __wrap_iter_const_DictionaryEntry_string_ptr {
    #[inline]
    pub unsafe fn op_add(self, __n: isize) -> Self {
        let mut w = self;
        Self::op_add_assign(&raw mut w, __n);
        w
    }
}

impl __wrap_iter_761e {
    #[inline]
    pub unsafe fn op_add(self, __n: isize) -> Self {
        let mut w = self;
        Self::op_add_assign(&raw mut w, __n);
        w
    }
}

impl __wrap_iter_37a1 {
    #[inline]
    pub unsafe fn op_add(self, __n: isize) -> Self {
        let mut w = self;
        Self::op_add_assign(&raw mut w, __n);
        w
    }
}

impl __wrap_iter_85cb {
    #[inline]
    pub unsafe fn op_add(self, __n: isize) -> Self {
        let mut w = self;
        Self::op_add_assign(&raw mut w, __n);
        w
    }
}

impl __wrap_iter_const_i32_ptr {
    #[inline]
    pub unsafe fn op_add(self, __n: isize) -> Self {
        let mut w = self;
        Self::op_add_assign(&raw mut w, __n);
        w
    }
}

impl __wrap_iter_const_i16_ptr {
    #[inline]
    pub unsafe fn op_add(self, __n: isize) -> Self {
        let mut w = self;
        Self::op_add_assign(&raw mut w, __n);
        w
    }
}

impl __wrap_iter_const_u32_ptr {
    #[inline]
    pub unsafe fn op_add(self, __n: isize) -> Self {
        let mut w = self;
        Self::op_add_assign(&raw mut w, __n);
        w
    }
}

impl __Cr___wrap_iter_const_u16_ptr_b8fd7 {
    #[inline]
    pub unsafe fn op_add(self, __n: isize) -> Self {
        let mut w = self;
        Self::op_add_assign(&raw mut w, __n);
        w
    }
}

impl __wrap_iter_const_DefaultExportKind_ptr {
    #[inline]
    pub unsafe fn op_add(self, __n: isize) -> Self {
        let mut w = self;
        Self::op_add_assign(&raw mut w, __n);
        w
    }
}

impl __wrap_iter_const_DriverActionKind_ptr {
    #[inline]
    pub unsafe fn op_add(self, __n: isize) -> Self {
        let mut w = self;
        Self::op_add_assign(&raw mut w, __n);
        w
    }
}

impl __wrap_iter_const_EdgeKind_ptr {
    #[inline]
    pub unsafe fn op_add(self, __n: isize) -> Self {
        let mut w = self;
        Self::op_add_assign(&raw mut w, __n);
        w
    }
}

impl __wrap_iter_const_OpKind_ptr {
    #[inline]
    pub unsafe fn op_add(self, __n: isize) -> Self {
        let mut w = self;
        Self::op_add_assign(&raw mut w, __n);
        w
    }
}

impl __wrap_iter_const_SyntheticModuleKind_ptr {
    #[inline]
    pub unsafe fn op_add(self, __n: isize) -> Self {
        let mut w = self;
        Self::op_add_assign(&raw mut w, __n);
        w
    }
}

impl __wrap_iter_const_ThenSettleKind_ptr {
    #[inline]
    pub unsafe fn op_add(self, __n: isize) -> Self {
        let mut w = self;
        Self::op_add_assign(&raw mut w, __n);
        w
    }
}

impl __wrap_iter_const_WrapperKind_ptr {
    #[inline]
    pub unsafe fn op_add(self, __n: isize) -> Self {
        let mut w = self;
        Self::op_add_assign(&raw mut w, __n);
        w
    }
}

impl __wrap_iter_const_GenericKind_ptr {
    #[inline]
    pub unsafe fn op_add(self, __n: isize) -> Self {
        let mut w = self;
        Self::op_add_assign(&raw mut w, __n);
        w
    }
}

impl __wrap_iter_const_Nullability_ptr {
    #[inline]
    pub unsafe fn op_add(self, __n: isize) -> Self {
        let mut w = self;
        Self::op_add_assign(&raw mut w, __n);
        w
    }
}

impl __wrap_iter_const_WasmOpcode_ptr {
    #[inline]
    pub unsafe fn op_add(self, __n: isize) -> Self {
        let mut w = self;
        Self::op_add_assign(&raw mut w, __n);
        w
    }
}

impl __wrap_iter_const_FieldType_ptr {
    #[inline]
    pub unsafe fn op_add(self, __n: isize) -> Self {
        let mut w = self;
        Self::op_add_assign(&raw mut w, __n);
        w
    }
}

impl __wrap_iter_const_ValType_ptr {
    #[inline]
    pub unsafe fn op_add(self, __n: isize) -> Self {
        let mut w = self;
        Self::op_add_assign(&raw mut w, __n);
        w
    }
}

impl __wrap_iter_const_HeapBase_ptr_ptr {
    #[inline]
    pub unsafe fn op_add(self, __n: isize) -> Self {
        let mut w = self;
        Self::op_add_assign(&raw mut w, __n);
        w
    }
}

impl __wrap_iter_Input_ptr {
    #[inline]
    pub unsafe fn op_add(self, __n: isize) -> Self {
        let mut w = self;
        Self::op_add_assign(&raw mut w, __n);
        w
    }
}

impl __wrap_iter_Edge_ptr {
    #[inline]
    pub unsafe fn op_add(self, __n: isize) -> Self {
        let mut w = self;
        Self::op_add_assign(&raw mut w, __n);
        w
    }
}

impl __wrap_iter_raw_view_ptr {
    #[inline]
    pub unsafe fn op_add(self, __n: isize) -> Self {
        let mut w = self;
        Self::op_add_assign(&raw mut w, __n);
        w
    }
}

impl __wrap_iter_pair_usize_i32_ptr {
    #[inline]
    pub unsafe fn op_add(self, __n: isize) -> Self {
        let mut w = self;
        Self::op_add_assign(&raw mut w, __n);
        w
    }
}

impl __Cr___wrap_iter_u16_ptr_d44c5 {
    #[inline]
    pub unsafe fn op_add(self, __n: isize) -> Self {
        let mut w = self;
        Self::op_add_assign(&raw mut w, __n);
        w
    }
}

impl __wrap_iter_NonTrivial_i32_ptr {
    #[inline]
    pub unsafe fn op_add(self, __n: isize) -> Self {
        let mut w = self;
        Self::op_add_assign(&raw mut w, __n);
        w
    }
}

impl __wrap_iter_Handle_FixedArray_ptr {
    #[inline]
    pub unsafe fn op_add(self, __n: isize) -> Self {
        let mut w = self;
        Self::op_add_assign(&raw mut w, __n);
        w
    }
}

impl __wrap_iter_AllocatedOperand_ptr {
    #[inline]
    pub unsafe fn op_add(self, __n: isize) -> Self {
        let mut w = self;
        Self::op_add_assign(&raw mut w, __n);
        w
    }
}

impl __wrap_iter_ValType_ptr {
    #[inline]
    pub unsafe fn op_add(self, __n: isize) -> Self {
        let mut w = self;
        Self::op_add_assign(&raw mut w, __n);
        w
    }
}

impl crate::src::copies::lib::__iterator::wrap_iter::__wrap_iter_void_ptr_ptr {
    #[inline]
    pub unsafe fn op_add(self, __n: isize) -> Self {
        let mut w = self;
        Self::op_add_assign(&raw mut w, __n);
        w
    }
}

impl __wrap_iter_b997 {
    #[inline]
    pub unsafe fn op_add_assign(this: *mut Self, __n: isize) -> *mut Self {
        (*this).__i_ = (*this).__i_.offset(__n);
        this
    }
}

impl __wrap_iter_const_CopyableAny_ptr {
    #[inline]
    pub unsafe fn op_add_assign(this: *mut Self, __n: isize) -> *mut Self {
        (*this).__i_ = (*this).__i_.offset(__n);
        this
    }
}

impl __wrap_iter_const_DictionaryEntry_string_ptr {
    #[inline]
    pub unsafe fn op_add_assign(this: *mut Self, __n: isize) -> *mut Self {
        (*this).__i_ = (*this).__i_.offset(__n);
        this
    }
}

impl __wrap_iter_761e {
    #[inline]
    pub unsafe fn op_add_assign(this: *mut Self, __n: isize) -> *mut Self {
        (*this).__i_ = (*this).__i_.offset(__n);
        this
    }
}

impl __wrap_iter_37a1 {
    #[inline]
    pub unsafe fn op_add_assign(this: *mut Self, __n: isize) -> *mut Self {
        (*this).__i_ = (*this).__i_.offset(__n);
        this
    }
}

impl __wrap_iter_85cb {
    #[inline]
    pub unsafe fn op_add_assign(this: *mut Self, __n: isize) -> *mut Self {
        (*this).__i_ = (*this).__i_.offset(__n);
        this
    }
}

impl __wrap_iter_const_StateTransition_ptr {
    #[inline]
    pub unsafe fn op_add_assign(this: *mut Self, __n: isize) -> *mut Self {
        (*this).__i_ = (*this).__i_.offset(__n);
        this
    }
}

impl __wrap_iter_const_i16_ptr {
    #[inline]
    pub unsafe fn op_add_assign(this: *mut Self, __n: isize) -> *mut Self {
        (*this).__i_ = (*this).__i_.offset(__n);
        this
    }
}

impl __wrap_iter_fb81 {
    #[inline]
    pub unsafe fn op_add_assign(this: *mut Self, __n: isize) -> *mut Self {
        (*this).__i_ = (*this).__i_.offset(__n);
        this
    }
}

impl __wrap_iter_const_u32_ptr {
    #[inline]
    pub unsafe fn op_add_assign(this: *mut Self, __n: isize) -> *mut Self {
        (*this).__i_ = (*this).__i_.offset(__n);
        this
    }
}

impl __wrap_iter_const_DefaultExportKind_ptr {
    #[inline]
    pub unsafe fn op_add_assign(this: *mut Self, __n: isize) -> *mut Self {
        (*this).__i_ = (*this).__i_.offset(__n);
        this
    }
}

impl __wrap_iter_const_DriverActionKind_ptr {
    #[inline]
    pub unsafe fn op_add_assign(this: *mut Self, __n: isize) -> *mut Self {
        (*this).__i_ = (*this).__i_.offset(__n);
        this
    }
}

impl __wrap_iter_const_EdgeKind_ptr {
    #[inline]
    pub unsafe fn op_add_assign(this: *mut Self, __n: isize) -> *mut Self {
        (*this).__i_ = (*this).__i_.offset(__n);
        this
    }
}

impl __wrap_iter_const_OpKind_ptr {
    #[inline]
    pub unsafe fn op_add_assign(this: *mut Self, __n: isize) -> *mut Self {
        (*this).__i_ = (*this).__i_.offset(__n);
        this
    }
}

impl __wrap_iter_const_SyntheticModuleKind_ptr {
    #[inline]
    pub unsafe fn op_add_assign(this: *mut Self, __n: isize) -> *mut Self {
        (*this).__i_ = (*this).__i_.offset(__n);
        this
    }
}

impl __wrap_iter_const_ThenSettleKind_ptr {
    #[inline]
    pub unsafe fn op_add_assign(this: *mut Self, __n: isize) -> *mut Self {
        (*this).__i_ = (*this).__i_.offset(__n);
        this
    }
}

impl __wrap_iter_const_WrapperKind_ptr {
    #[inline]
    pub unsafe fn op_add_assign(this: *mut Self, __n: isize) -> *mut Self {
        (*this).__i_ = (*this).__i_.offset(__n);
        this
    }
}

impl __wrap_iter_const_GenericKind_ptr {
    #[inline]
    pub unsafe fn op_add_assign(this: *mut Self, __n: isize) -> *mut Self {
        (*this).__i_ = (*this).__i_.offset(__n);
        this
    }
}

impl __wrap_iter_const_Nullability_ptr {
    #[inline]
    pub unsafe fn op_add_assign(this: *mut Self, __n: isize) -> *mut Self {
        (*this).__i_ = (*this).__i_.offset(__n);
        this
    }
}

impl __wrap_iter_const_WasmOpcode_ptr {
    #[inline]
    pub unsafe fn op_add_assign(this: *mut Self, __n: isize) -> *mut Self {
        (*this).__i_ = (*this).__i_.offset(__n);
        this
    }
}

impl __wrap_iter_const_FieldType_ptr {
    #[inline]
    pub unsafe fn op_add_assign(this: *mut Self, __n: isize) -> *mut Self {
        (*this).__i_ = (*this).__i_.offset(__n);
        this
    }
}

impl __wrap_iter_const_ValType_ptr {
    #[inline]
    pub unsafe fn op_add_assign(this: *mut Self, __n: isize) -> *mut Self {
        (*this).__i_ = (*this).__i_.offset(__n);
        this
    }
}

impl __wrap_iter_const_HeapBase_ptr_ptr {
    #[inline]
    pub unsafe fn op_add_assign(this: *mut Self, __n: isize) -> *mut Self {
        (*this).__i_ = (*this).__i_.offset(__n);
        this
    }
}

impl __wrap_iter_Input_ptr {
    #[inline]
    pub unsafe fn op_add_assign(this: *mut Self, __n: isize) -> *mut Self {
        (*this).__i_ = (*this).__i_.offset(__n);
        this
    }
}

impl __wrap_iter_Edge_ptr {
    #[inline]
    pub unsafe fn op_add_assign(this: *mut Self, __n: isize) -> *mut Self {
        (*this).__i_ = (*this).__i_.offset(__n);
        this
    }
}

impl __wrap_iter_ASTNode_ptr {
    #[inline]
    pub unsafe fn op_add_assign(this: *mut Self, __n: isize) -> *mut Self {
        (*this).__i_ = (*this).__i_.offset(__n);
        this
    }
}

impl __wrap_iter_raw_view_ptr {
    #[inline]
    pub unsafe fn op_add_assign(this: *mut Self, __n: isize) -> *mut Self {
        (*this).__i_ = (*this).__i_.offset(__n);
        this
    }
}

impl __wrap_iter_pair_usize_i32_ptr {
    #[inline]
    pub unsafe fn op_add_assign(this: *mut Self, __n: isize) -> *mut Self {
        (*this).__i_ = (*this).__i_.offset(__n);
        this
    }
}

impl __Cr___wrap_iter_u16_ptr_d44c5 {
    #[inline]
    pub unsafe fn op_add_assign(this: *mut Self, __n: isize) -> *mut Self {
        (*this).__i_ = (*this).__i_.offset(__n);
        this
    }
}

impl __wrap_iter_NonTrivial_i32_ptr {
    #[inline]
    pub unsafe fn op_add_assign(this: *mut Self, __n: isize) -> *mut Self {
        (*this).__i_ = (*this).__i_.offset(__n);
        this
    }
}

impl __wrap_iter_Handle_FixedArray_ptr {
    #[inline]
    pub unsafe fn op_add_assign(this: *mut Self, __n: isize) -> *mut Self {
        (*this).__i_ = (*this).__i_.offset(__n);
        this
    }
}

impl __wrap_iter_AllocatedOperand_ptr {
    #[inline]
    pub unsafe fn op_add_assign(this: *mut Self, __n: isize) -> *mut Self {
        (*this).__i_ = (*this).__i_.offset(__n);
        this
    }
}

impl __wrap_iter_ValType_ptr {
    #[inline]
    pub unsafe fn op_add_assign(this: *mut Self, __n: isize) -> *mut Self {
        (*this).__i_ = (*this).__i_.offset(__n);
        this
    }
}

impl crate::src::copies::lib::__iterator::wrap_iter::__wrap_iter_void_ptr_ptr {
    #[inline]
    pub unsafe fn op_add_assign(this: *mut Self, __n: isize) -> *mut Self {
        (*this).__i_ = (*this).__i_.offset(__n);
        this
    }
}

impl __wrap_iter_const_i32_ptr {
    #[inline]
    pub unsafe fn op_sub(self, __n: isize) -> Self { self.op_add(__n.wrapping_neg()) }
}

impl __wrap_iter_const_u8_ptr {
    #[inline]
    pub unsafe fn op_sub(self, __n: isize) -> Self { self.op_add(__n.wrapping_neg()) }
}

impl __Cr___wrap_iter_const_u16_ptr_b8fd7 {
    #[inline]
    pub unsafe fn op_sub(self, __n: isize) -> Self { self.op_add(__n.wrapping_neg()) }
}

impl __Cr___wrap_iter_Chunk_ptr_e1509 {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut ChunkSource_Chunk { self.__i_.offset(__n) }
}

impl __wrap_iter_AnyInvocable_fn_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut absl_AnyInvocable_fn_1c00c { self.__i_.offset(__n) }
}

impl __wrap_iter_const_PageStatistics_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *const HeapStatistics_PageStatistics { self.__i_.offset(__n) }
}

impl __wrap_iter_const_i16_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *const i16 { self.__i_.offset(__n) }
}

impl __wrap_iter_string_ptr_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut *const string { self.__i_.offset(__n) }
}

impl __wrap_iter_e535 {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut *const MatcherDescriberInterface { self.__i_.offset(__n) }
}

impl __wrap_iter_TestInfo_ptr_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut *const TestInfo { self.__i_.offset(__n) }
}

impl __Cr___wrap_iter_SnapshotSourceScopeData_ptr_ptr_1a86c {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut *const SnapshotSourceScopeData { self.__i_.offset(__n) }
}

impl __wrap_iter_HeapGraphEdge_ptr_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut *const HeapGraphEdge { self.__i_.offset(__n) }
}

impl __wrap_iter_Operator_ptr_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut *const Operator { self.__i_.offset(__n) }
}

impl __wrap_iter_SubType_ptr_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut *const SubType { self.__i_.offset(__n) }
}

impl __wrap_iter_const_String16_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *const String16 { self.__i_.offset(__n) }
}

impl __wrap_iter_void_ptr_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut *const rt::c_void { self.__i_.offset(__n) }
}

impl __wrap_iter_Block_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut Block { self.__i_.offset(__n) }
}

impl __wrap_iter_Allocation_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut TestAllocationSampler_Allocation { self.__i_.offset(__n) }
}

impl __wrap_iter_82f6 {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut BasicCrossThreadPersistent_GCed_69a7 { self.__i_.offset(__n) }
}

impl __wrap_iter_674d {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut BasicCrossThreadPersistent_GCed_e4e9 { self.__i_.offset(__n) }
}

impl __wrap_iter_7393 {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut BasicMember_GCed_50b4 { self.__i_.offset(__n) }
}

impl __wrap_iter_e18c {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut internal_BasicPersistent_GCed_StrongPersistentPolicy_cfae4 {
        self.__i_.offset(__n)
    }
}

impl __wrap_iter_4768 {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut internal_BasicPersistent_GCed_WeakPersistentPolicy_648e9 {
        self.__i_.offset(__n)
    }
}

impl __wrap_iter_d4b7 {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut BasicPersistent_GCed_240_StrongPersistentPolicy {
        self.__i_.offset(__n)
    }
}

impl __wrap_iter_bef3 {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut BasicPersistent_EphemeronKey_9f7d { self.__i_.offset(__n) }
}

impl __wrap_iter_HeapObjectHeader_ptr_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut *mut HeapObjectHeader { self.__i_.offset(__n) }
}

impl __wrap_iter_CopyableAny_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut CopyableAny { self.__i_.offset(__n) }
}

impl __wrap_iter_DictionaryEntry_string_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut DictionaryEntry_string { self.__i_.offset(__n) }
}

impl __wrap_iter_DictionaryEntry_vector_i32_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut DictionaryEntry_vector_i32 { self.__i_.offset(__n) }
}

impl __wrap_iter_DictionaryEntry_vector_u8_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut DictionaryEntry_vector_u8 { self.__i_.offset(__n) }
}

impl __wrap_iter_DictionaryEntry_vector_u16_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut DictionaryEntry_vector_u16 { self.__i_.offset(__n) }
}

impl __wrap_iter_ElementOfImplCorpusType_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut ElementOfImplCorpusType { self.__i_.offset(__n) }
}

impl __wrap_iter_FilePathAndData_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut FilePathAndData { self.__i_.offset(__n) }
}

impl __wrap_iter_Input_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut FuzzTestFuzzerImpl_Input { self.__i_.offset(__n) }
}

impl __wrap_iter_Edge_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut RegexpDFA_Edge { self.__i_.offset(__n) }
}

impl __wrap_iter_StateTransition_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut RegexpDFA_State_StateTransition { self.__i_.offset(__n) }
}

impl __wrap_iter_ASTNode_ptr_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut *mut ASTNode { self.__i_.offset(__n) }
}

impl __wrap_iter_ASTNode_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut ASTNode { self.__i_.offset(__n) }
}

impl __wrap_iter_IRObject_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut IRObject { self.__i_.offset(__n) }
}

impl __wrap_iter_Frame_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut Frame { self.__i_.offset(__n) }
}

impl __wrap_iter_Prefilter_ptr_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut *mut Prefilter { self.__i_.offset(__n) }
}

impl __wrap_iter_Inst_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut Prog_Inst { self.__i_.offset(__n) }
}

impl __wrap_iter_RE2_ptr_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut *mut RE2 { self.__i_.offset(__n) }
}

impl __wrap_iter_Regexp_ptr_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut *mut Regexp { self.__i_.offset(__n) }
}

impl __wrap_iter_RuneRange_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut RuneRange { self.__i_.offset(__n) }
}

impl __wrap_iter_Splice_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut Splice { self.__i_.offset(__n) }
}

impl __wrap_iter_i16_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut i16 { self.__i_.offset(__n) }
}

impl __wrap_iter_array_i32_4_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut array_i32_4 { self.__i_.offset(__n) }
}

impl __wrap_iter_array_u8_16_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut array_u8_16 { self.__i_.offset(__n) }
}

impl __wrap_iter_list_CopyableAny_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut list_CopyableAny { self.__i_.offset(__n) }
}

impl __wrap_iter_list_ElementOfImplCorpusType_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut list_ElementOfImplCorpusType { self.__i_.offset(__n) }
}

impl __wrap_iter_list_i32_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut list_i32 { self.__i_.offset(__n) }
}

impl __wrap_iter_list_tuple_i8_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut list_tuple_i8 { self.__i_.offset(__n) }
}

impl __wrap_iter_3c1f {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut list_db77 { self.__i_.offset(__n) }
}

impl __wrap_iter_05bd {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut list_tuple_ElementOfImplCorpusType_u8 { self.__i_.offset(__n) }
}

impl __wrap_iter_12e4 {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut list_6dd3 { self.__i_.offset(__n) }
}

impl __wrap_iter_904c {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut list_tuple_string_CopyableAny { self.__i_.offset(__n) }
}

impl __wrap_iter_4847 {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut list_ff33 { self.__i_.offset(__n) }
}

impl __wrap_iter_c72e {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut list_98dd { self.__i_.offset(__n) }
}

impl __wrap_iter_ba8e {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut list_c7b7 { self.__i_.offset(__n) }
}

impl __wrap_iter_42fa {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut list_c801 { self.__i_.offset(__n) }
}

impl __wrap_iter_a33a {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut list_tuple_u8_ElementOfImplCorpusType { self.__i_.offset(__n) }
}

impl __wrap_iter_1860 {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut list_24c3 { self.__i_.offset(__n) }
}

impl __wrap_iter_map_i32_i32_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut map_i32_i32 { self.__i_.offset(__n) }
}

impl __wrap_iter_optional_ASTNode_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut optional_ASTNode { self.__i_.offset(__n) }
}

impl __wrap_iter_8503 {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut pair_HeapObjectHeader_ptr_bool { self.__i_.offset(__n) }
}

impl __wrap_iter_pair_f64_usize_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut pair_f64_usize { self.__i_.offset(__n) }
}

impl __wrap_iter_d47d {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut pair_span_const_u8_9d38 { self.__i_.offset(__n) }
}

impl __wrap_iter_pair_string_Regexp_ptr_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut pair_string_Regexp_ptr { self.__i_.offset(__n) }
}

impl __wrap_iter_pair_u32_string_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut pair_u32_string { self.__i_.offset(__n) }
}

impl __wrap_iter_pair_usize_i32_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut pair_usize_i32 { self.__i_.offset(__n) }
}

impl __wrap_iter_cf9f {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut pair_LocationOperand_LocationOperand { self.__i_.offset(__n) }
}

impl __wrap_iter_pair_fn_const_void_ptr_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut pair_fn_const_void_ptr { self.__i_.offset(__n) }
}

impl __wrap_iter_shared_ptr_ExpectationBase_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut shared_ptr_ExpectationBase { self.__i_.offset(__n) }
}

impl __Cr___wrap_iter_shared_ptr_TestInfo_ptr_d5ee8 {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut __Cr_shared_ptr_TestInfo_32115 { self.__i_.offset(__n) }
}

impl __Cr___wrap_iter_shared_ptr_TestInfo_ptr_59916 {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut __Cr_shared_ptr_TestInfo_48e9b { self.__i_.offset(__n) }
}

impl __Cr___wrap_iter_shared_ptr_TestInfo_ptr_ed020 {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut __Cr_shared_ptr_TestInfo_a4087 { self.__i_.offset(__n) }
}

impl __Cr___wrap_iter_shared_ptr_TestInfo_ptr_c4198 {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut __Cr_shared_ptr_TestInfo_ace03 { self.__i_.offset(__n) }
}

impl __Cr___wrap_iter_shared_ptr_TestInfo_ptr_48bf9 {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut __Cr_shared_ptr_TestInfo_e1c50 { self.__i_.offset(__n) }
}

impl __Cr___wrap_iter_shared_ptr_TestInfo_ptr_b5600 {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut __Cr_shared_ptr_TestInfo_e090a { self.__i_.offset(__n) }
}

impl __Cr___wrap_iter_shared_ptr_TestInfo_ptr_63944 {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut __Cr_shared_ptr_TestInfo_70141 { self.__i_.offset(__n) }
}

impl __Cr___wrap_iter_shared_ptr_TestInfo_ptr_97ead {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut __Cr_shared_ptr_TestInfo_d1edd { self.__i_.offset(__n) }
}

impl __Cr___wrap_iter_shared_ptr_TestInfo_ptr_3d775 {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut __Cr_shared_ptr_TestInfo_dd7a5 { self.__i_.offset(__n) }
}

impl __Cr___wrap_iter_shared_ptr_TestInfo_ptr_6685b {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut __Cr_shared_ptr_TestInfo_292c7 { self.__i_.offset(__n) }
}

impl __Cr___wrap_iter_shared_ptr_TestInfo_ptr_6d038 {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut __Cr_shared_ptr_TestInfo_b1149 { self.__i_.offset(__n) }
}

impl __Cr___wrap_iter_shared_ptr_TestInfo_ptr_e9118 {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut __Cr_shared_ptr_TestInfo_58c94 { self.__i_.offset(__n) }
}

impl __Cr___wrap_iter_shared_ptr_TestInfo_ptr_71fb7 {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut __Cr_shared_ptr_TestInfo_47978 { self.__i_.offset(__n) }
}

impl __Cr___wrap_iter_shared_ptr_TestInfo_ptr_f68dc {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut __Cr_shared_ptr_TestInfo_a4fb9 { self.__i_.offset(__n) }
}

impl __Cr___wrap_iter_shared_ptr_TestInfo_ptr_217a3 {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut __Cr_shared_ptr_TestInfo_8fbc1 { self.__i_.offset(__n) }
}

impl __Cr___wrap_iter_shared_ptr_TestInfo_ptr_1af21 {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut __Cr_shared_ptr_TestInfo_acf37 { self.__i_.offset(__n) }
}

impl __Cr___wrap_iter_shared_ptr_TestInfo_ptr_9b143 {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut __Cr_shared_ptr_TestInfo_e733f { self.__i_.offset(__n) }
}

impl __Cr___wrap_iter_shared_ptr_TestInfo_ptr_b2dca {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut __Cr_shared_ptr_TestInfo_906d9 { self.__i_.offset(__n) }
}

impl __Cr___wrap_iter_shared_ptr_TestInfo_ptr_e1b35 {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut __Cr_shared_ptr_TestInfo_36875 { self.__i_.offset(__n) }
}

impl __Cr___wrap_iter_shared_ptr_TestInfo_ptr_2953e {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut __Cr_shared_ptr_TestInfo_ac99e { self.__i_.offset(__n) }
}

impl __Cr___wrap_iter_shared_ptr_TestInfo_ptr_96b7d {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut __Cr_shared_ptr_TestInfo_d00de { self.__i_.offset(__n) }
}

impl __Cr___wrap_iter_shared_ptr_TestInfo_ptr_f431a {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut __Cr_shared_ptr_TestInfo_03b8b { self.__i_.offset(__n) }
}

impl __Cr___wrap_iter_shared_ptr_TestInfo_ptr_cf452 {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut __Cr_shared_ptr_TestInfo_f29e3 { self.__i_.offset(__n) }
}

impl __Cr___wrap_iter_shared_ptr_TestInfo_ptr_b0969 {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut __Cr_shared_ptr_TestInfo_01db1 { self.__i_.offset(__n) }
}

impl __Cr___wrap_iter_shared_ptr_TestInfo_ptr_7a650 {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut __Cr_shared_ptr_TestInfo_26190 { self.__i_.offset(__n) }
}

impl __Cr___wrap_iter_shared_ptr_TestInfo_ptr_a2ef0 {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut __Cr_shared_ptr_TestInfo_99cfa { self.__i_.offset(__n) }
}

impl __Cr___wrap_iter_shared_ptr_TestInfo_ptr_f2f5e {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut __Cr_shared_ptr_TestInfo_9a36f { self.__i_.offset(__n) }
}

impl __Cr___wrap_iter_shared_ptr_TestInfo_ptr_bf8c1 {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut __Cr_shared_ptr_TestInfo_89a4d { self.__i_.offset(__n) }
}

impl __Cr___wrap_iter_shared_ptr_TestInfo_ptr_cf4f8 {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut __Cr_shared_ptr_TestInfo_22a01 { self.__i_.offset(__n) }
}

impl __Cr___wrap_iter_shared_ptr_TestInfo_ptr_d60ee {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut __Cr_shared_ptr_TestInfo_b693c { self.__i_.offset(__n) }
}

impl __Cr___wrap_iter_shared_ptr_TestInfo_ptr_64e90 {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut __Cr_shared_ptr_TestInfo_42626 { self.__i_.offset(__n) }
}

impl __Cr___wrap_iter_shared_ptr_TestInfo_ptr_6e7be {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut __Cr_shared_ptr_TestInfo_4a05c { self.__i_.offset(__n) }
}

impl __Cr___wrap_iter_shared_ptr_TestInfo_ptr_6ab0d {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut __Cr_shared_ptr_TestInfo_012c5 { self.__i_.offset(__n) }
}

impl __wrap_iter_tuple_bool_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut tuple_bool { self.__i_.offset(__n) }
}

impl __wrap_iter_tuple_i8_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut tuple_i8 { self.__i_.offset(__n) }
}

impl __wrap_iter_tuple_f64_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut tuple_f64 { self.__i_.offset(__n) }
}

impl __wrap_iter_b16c {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut tuple_CopyableAny_7dda { self.__i_.offset(__n) }
}

impl __wrap_iter_da8b {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut tuple_CopyableAny_aefe { self.__i_.offset(__n) }
}

impl __wrap_iter_94c8 {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut tuple_CopyableAny_CopyableAny { self.__i_.offset(__n) }
}

impl __wrap_iter_tuple_CopyableAny_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut tuple_CopyableAny { self.__i_.offset(__n) }
}

impl __wrap_iter_9752 {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut tuple_b38f { self.__i_.offset(__n) }
}

impl __wrap_iter_e82e {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut tuple_1705 { self.__i_.offset(__n) }
}

impl __wrap_iter_0169 {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut tuple_c20e { self.__i_.offset(__n) }
}

impl __wrap_iter_2f46 {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut tuple_5abf { self.__i_.offset(__n) }
}

impl __wrap_iter_1967 {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut tuple_8723 { self.__i_.offset(__n) }
}

impl __wrap_iter_281d {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut tuple_59c5 { self.__i_.offset(__n) }
}

impl __wrap_iter_8b75 {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut tuple_cefd { self.__i_.offset(__n) }
}

impl __wrap_iter_e8df {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut tuple_225c { self.__i_.offset(__n) }
}

impl __wrap_iter_48d7 {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut tuple_292b { self.__i_.offset(__n) }
}

impl __wrap_iter_76ea {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut tuple_ElementOfImplCorpusType_u8 { self.__i_.offset(__n) }
}

impl __wrap_iter_b852 {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut tuple_ElementOfImplCorpusType { self.__i_.offset(__n) }
}

impl __wrap_iter_f381 {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut tuple_ASTNode_CopyableAny_CopyableAny { self.__i_.offset(__n) }
}

impl __wrap_iter_tuple_i32_i32_tuple_i32_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut tuple_i32_i32_tuple_i32 { self.__i_.offset(__n) }
}

impl __wrap_iter_tuple_i32_i32_vector_u8_bool_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut tuple_i32_i32_vector_u8_bool { self.__i_.offset(__n) }
}

impl __wrap_iter_tuple_i32_i32_vector_u8_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut tuple_i32_i32_vector_u8 { self.__i_.offset(__n) }
}

impl __wrap_iter_tuple_i32_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut tuple_i32 { self.__i_.offset(__n) }
}

impl __wrap_iter_tuple_array_i32_4_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut tuple_array_i32_4 { self.__i_.offset(__n) }
}

impl __wrap_iter_tuple_list_CopyableAny_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut tuple_list_CopyableAny { self.__i_.offset(__n) }
}

impl __wrap_iter_tuple_list_i32_list_i32_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut tuple_list_i32_list_i32 { self.__i_.offset(__n) }
}

impl __wrap_iter_9c8a {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut tuple_fff1 { self.__i_.offset(__n) }
}

impl __wrap_iter_e5f9 {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut tuple_list_tuple_string_CopyableAny { self.__i_.offset(__n) }
}

impl __wrap_iter_a835 {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut tuple_4b37 { self.__i_.offset(__n) }
}

impl __wrap_iter_73aa {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut tuple_7018 { self.__i_.offset(__n) }
}

impl __wrap_iter_dc43 {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut tuple_a178 { self.__i_.offset(__n) }
}

impl __wrap_iter_41c4 {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut tuple_5bd2 { self.__i_.offset(__n) }
}

impl __wrap_iter_7556 {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut tuple_44cc { self.__i_.offset(__n) }
}

impl __wrap_iter_tuple_string_CopyableAny_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut tuple_string_CopyableAny { self.__i_.offset(__n) }
}

impl __wrap_iter_tuple_string_string_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut tuple_string_string { self.__i_.offset(__n) }
}

impl __wrap_iter_tuple_string_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut tuple_string { self.__i_.offset(__n) }
}

impl __wrap_iter_26d2 {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut tuple_8356 { self.__i_.offset(__n) }
}

impl __wrap_iter_tuple_tuple_CopyableAny_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut tuple_tuple_CopyableAny { self.__i_.offset(__n) }
}

impl __wrap_iter_cd6c {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut tuple_tuple_ElementOfImplCorpusType { self.__i_.offset(__n) }
}

impl __wrap_iter_8e55 {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut tuple_59d1 { self.__i_.offset(__n) }
}

impl __wrap_iter_cd6d {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut tuple_07ea { self.__i_.offset(__n) }
}

impl __wrap_iter_c148 {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut tuple_e895 { self.__i_.offset(__n) }
}

impl __wrap_iter_bea1 {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut tuple_7caf { self.__i_.offset(__n) }
}

impl __wrap_iter_e26b {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut tuple_8365 { self.__i_.offset(__n) }
}

impl __wrap_iter_dd9d {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut tuple_d73d { self.__i_.offset(__n) }
}

impl __wrap_iter_3035 {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut tuple_f893 { self.__i_.offset(__n) }
}

impl __wrap_iter_tuple_variant_Flag_Flag_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut tuple_variant_Flag_Flag { self.__i_.offset(__n) }
}

impl __wrap_iter_tuple_vector_i32_i32_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut tuple_vector_i32_i32 { self.__i_.offset(__n) }
}

impl __wrap_iter_8410 {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut tuple_u8_ElementOfImplCorpusType { self.__i_.offset(__n) }
}

impl __wrap_iter_tuple_u32_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut tuple_u32 { self.__i_.offset(__n) }
}

impl __wrap_iter_unique_ptr_CustomSpaceBase_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut unique_ptr_CustomSpaceBase { self.__i_.offset(__n) }
}

impl __wrap_iter_unique_ptr_u8_array_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut unique_ptr_u8_array { self.__i_.offset(__n) }
}

impl __wrap_iter_unique_ptr_u32_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut unique_ptr_u32 { self.__i_.offset(__n) }
}

impl __wrap_iter_unique_ptr_DeserializeThread_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut unique_ptr_DeserializeThread { self.__i_.offset(__n) }
}

impl __wrap_iter_unique_ptr_MergeThread_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut unique_ptr_MergeThread { self.__i_.offset(__n) }
}

impl __wrap_iter_unique_ptr_CachedData_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut unique_ptr_CachedData { self.__i_.offset(__n) }
}

impl __wrap_iter_3bd0 {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut unique_ptr_ConsumeCodeCacheTask { self.__i_.offset(__n) }
}

impl __wrap_iter_b68e {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut unique_ptr_ConcurrentAllocationThread { self.__i_.offset(__n) }
}

impl __wrap_iter_24bc {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut unique_ptr_IdentityMapOnClientThread { self.__i_.offset(__n) }
}

impl __wrap_iter_f630 {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut unique_ptr_InfiniteLooperThread { self.__i_.offset(__n) }
}

impl __wrap_iter_9225 {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut unique_ptr_9903 { self.__i_.offset(__n) }
}

impl __wrap_iter_3a81 {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut unique_ptr_SharedFixedArrayAllocationThread {
        self.__i_.offset(__n)
    }
}

impl __wrap_iter_47fc {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut unique_ptr_c5fa { self.__i_.offset(__n) }
}

impl __wrap_iter_4cf5 {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut unique_ptr_SharedMapSpaceAllocationThread { self.__i_.offset(__n) }
}

impl __wrap_iter_d2b7 {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut unique_ptr_SharedOldSpaceAllocationThread { self.__i_.offset(__n) }
}

impl __wrap_iter_8fe3 {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut unique_ptr_6b6d { self.__i_.offset(__n) }
}

impl __wrap_iter_10e6 {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut unique_ptr_c1d7 { self.__i_.offset(__n) }
}

impl __wrap_iter_f56c {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut unique_ptr_b3bc { self.__i_.offset(__n) }
}

impl __wrap_iter_8c07 {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut unique_ptr_IsolateAllocatingThread { self.__i_.offset(__n) }
}

impl __wrap_iter_a53a {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut variant_i8_ElementOfImplCorpusType { self.__i_.offset(__n) }
}

impl __wrap_iter_0111 {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut variant_CopyableAny_dc04 { self.__i_.offset(__n) }
}

impl __wrap_iter_3c6c {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut variant_CopyableAny_f486 { self.__i_.offset(__n) }
}

impl __wrap_iter_0446 {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut variant_ede0 { self.__i_.offset(__n) }
}

impl __wrap_iter_c357 {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut variant_ElementOfImplCorpusType_i32 { self.__i_.offset(__n) }
}

impl __wrap_iter_8dd2 {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut variant_d3fa { self.__i_.offset(__n) }
}

impl __wrap_iter_5fe8 {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut variant_e1d0 { self.__i_.offset(__n) }
}

impl __wrap_iter_5034 {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut variant_ElementOfImplCorpusType_u32 { self.__i_.offset(__n) }
}

impl __wrap_iter_4667 {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut variant_09ab { self.__i_.offset(__n) }
}

impl __wrap_iter_3646 {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut variant_00fe { self.__i_.offset(__n) }
}

impl __wrap_iter_ec55 {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut variant_37e9 { self.__i_.offset(__n) }
}

impl __wrap_iter_4c2c {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut variant_1f78 { self.__i_.offset(__n) }
}

impl __wrap_iter_variant_Flag_Flag_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut variant_Flag_Flag { self.__i_.offset(__n) }
}

impl __wrap_iter_vector_Edge_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut vector_Edge { self.__i_.offset(__n) }
}

impl __wrap_iter_vector_u16_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut __Cr_vector_u16_afb8d { self.__i_.offset(__n) }
}

impl __wrap_iter_Matcher_i32_ref_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut Matcher_i32_ref { self.__i_.offset(__n) }
}

impl __wrap_iter_484d {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut Matcher_f37d { self.__i_.offset(__n) }
}

impl __wrap_iter_Matcher_string_ref_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut Matcher_string_ref { self.__i_.offset(__n) }
}

impl __wrap_iter_Matcher_u8_ref_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut Matcher_u8_ref { self.__i_.offset(__n) }
}

impl __wrap_iter_Matcher_u32_ref_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut Matcher_u32_ref { self.__i_.offset(__n) }
}

impl __wrap_iter_Matcher_u16_ref_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut Matcher_u16_ref { self.__i_.offset(__n) }
}

impl __wrap_iter_Matcher_TryAbortResult_ref_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut Matcher_TryAbortResult_ref { self.__i_.offset(__n) }
}

impl __wrap_iter_Matcher_BasicBlock_ptr_ref_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut Matcher_BasicBlock_ptr_ref { self.__i_.offset(__n) }
}

impl __wrap_iter_Matcher_Node_ptr_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut Matcher_Node_ptr { self.__i_.offset(__n) }
}

impl __wrap_iter_Matcher_Node_ptr_ref_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut Matcher_Node_ptr_ref { self.__i_.offset(__n) }
}

impl __Cr___wrap_iter_InstantiationInfo_ptr_df1ff {
    #[inline]
    pub unsafe fn op_index(
        self,
        __n: isize,
    ) -> *mut ParameterizedTestSuiteInfo_RandomNumberGeneratorTest_InstantiationInfo {
        self.__i_.offset(__n)
    }
}

impl __Cr___wrap_iter_InstantiationInfo_ptr_2669f {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut ParameterizedTestSuiteInfo_d072_InstantiationInfo {
        self.__i_.offset(__n)
    }
}

impl __Cr___wrap_iter_InstantiationInfo_ptr_dacfd {
    #[inline]
    pub unsafe fn op_index(
        self,
        __n: isize,
    ) -> *mut ParameterizedTestSuiteInfo_ExperimentalFlagImplicationTest_InstantiationInfo {
        self.__i_.offset(__n)
    }
}

impl __Cr___wrap_iter_InstantiationInfo_ptr_5dc8e {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut ParameterizedTestSuiteInfo_MicrotaskQueueTest_InstantiationInfo {
        self.__i_.offset(__n)
    }
}

impl __Cr___wrap_iter_InstantiationInfo_ptr_286b4 {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut ParameterizedTestSuiteInfo_SlotConstraintTest_InstantiationInfo {
        self.__i_.offset(__n)
    }
}

impl __Cr___wrap_iter_InstantiationInfo_ptr_6aa2a {
    #[inline]
    pub unsafe fn op_index(
        self,
        __n: isize,
    ) -> *mut ParameterizedTestSuiteInfo_CommonSharedOperatorTest_InstantiationInfo {
        self.__i_.offset(__n)
    }
}

impl __Cr___wrap_iter_InstantiationInfo_ptr_1be35 {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut ParameterizedTestSuiteInfo_JSSharedOperatorTest_InstantiationInfo {
        self.__i_.offset(__n)
    }
}

impl __Cr___wrap_iter_InstantiationInfo_ptr_cb708 {
    #[inline]
    pub unsafe fn op_index(
        self,
        __n: isize,
    ) -> *mut ParameterizedTestSuiteInfo_MachineLoadOperatorTest_InstantiationInfo {
        self.__i_.offset(__n)
    }
}

impl __Cr___wrap_iter_InstantiationInfo_ptr_627e3 {
    #[inline]
    pub unsafe fn op_index(
        self,
        __n: isize,
    ) -> *mut ParameterizedTestSuiteInfo_MachineStoreOperatorTest_InstantiationInfo {
        self.__i_.offset(__n)
    }
}

impl __Cr___wrap_iter_InstantiationInfo_ptr_3abdf {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut ParameterizedTestSuiteInfo_9591_InstantiationInfo {
        self.__i_.offset(__n)
    }
}

impl __Cr___wrap_iter_InstantiationInfo_ptr_c25cd {
    #[inline]
    pub unsafe fn op_index(
        self,
        __n: isize,
    ) -> *mut ParameterizedTestSuiteInfo_SimplifiedPureOperatorTest_InstantiationInfo {
        self.__i_.offset(__n)
    }
}

impl __Cr___wrap_iter_InstantiationInfo_ptr_5de56 {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut ParameterizedTestSuiteInfo_cc61_InstantiationInfo {
        self.__i_.offset(__n)
    }
}

impl __Cr___wrap_iter_InstantiationInfo_ptr_69aef {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut ParameterizedTestSuiteInfo_1ec9_InstantiationInfo {
        self.__i_.offset(__n)
    }
}

impl __Cr___wrap_iter_InstantiationInfo_ptr_8bcd4 {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut ParameterizedTestSuiteInfo_f291_InstantiationInfo {
        self.__i_.offset(__n)
    }
}

impl __Cr___wrap_iter_InstantiationInfo_ptr_560eb {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut ParameterizedTestSuiteInfo_d5b8_InstantiationInfo {
        self.__i_.offset(__n)
    }
}

impl __Cr___wrap_iter_InstantiationInfo_ptr_54c88 {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut ParameterizedTestSuiteInfo_e542_InstantiationInfo {
        self.__i_.offset(__n)
    }
}

impl __Cr___wrap_iter_InstantiationInfo_ptr_f7128 {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut ParameterizedTestSuiteInfo_6b70_InstantiationInfo {
        self.__i_.offset(__n)
    }
}

impl __Cr___wrap_iter_InstantiationInfo_ptr_7d9fa {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut ParameterizedTestSuiteInfo_a031_InstantiationInfo {
        self.__i_.offset(__n)
    }
}

impl __Cr___wrap_iter_InstantiationInfo_ptr_90fb5 {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut ParameterizedTestSuiteInfo_35d5_InstantiationInfo {
        self.__i_.offset(__n)
    }
}

impl __Cr___wrap_iter_InstantiationInfo_ptr_89cd5 {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut ParameterizedTestSuiteInfo_86e2_InstantiationInfo {
        self.__i_.offset(__n)
    }
}

impl __Cr___wrap_iter_InstantiationInfo_ptr_53b05 {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut ParameterizedTestSuiteInfo_ab71_InstantiationInfo {
        self.__i_.offset(__n)
    }
}

impl __Cr___wrap_iter_InstantiationInfo_ptr_082b7 {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut ParameterizedTestSuiteInfo_6818_InstantiationInfo {
        self.__i_.offset(__n)
    }
}

impl __Cr___wrap_iter_InstantiationInfo_ptr_8f9b9 {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut ParameterizedTestSuiteInfo_ee71_InstantiationInfo {
        self.__i_.offset(__n)
    }
}

impl __Cr___wrap_iter_InstantiationInfo_ptr_51a40 {
    #[inline]
    pub unsafe fn op_index(
        self,
        __n: isize,
    ) -> *mut ParameterizedTestSuiteInfo_BytecodeGeneratorTest_InstantiationInfo {
        self.__i_.offset(__n)
    }
}

impl __Cr___wrap_iter_InstantiationInfo_ptr_4d138 {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut ParameterizedTestSuiteInfo_SourcePositionTest_InstantiationInfo {
        self.__i_.offset(__n)
    }
}

impl __Cr___wrap_iter_InstantiationInfo_ptr_2c9af {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut ParameterizedTestSuiteInfo_9090_InstantiationInfo {
        self.__i_.offset(__n)
    }
}

impl __Cr___wrap_iter_InstantiationInfo_ptr_377b9 {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut ParameterizedTestSuiteInfo_e22d_InstantiationInfo {
        self.__i_.offset(__n)
    }
}

impl __Cr___wrap_iter_InstantiationInfo_ptr_b5c60 {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut ParameterizedTestSuiteInfo_8d2e_InstantiationInfo {
        self.__i_.offset(__n)
    }
}

impl __Cr___wrap_iter_InstantiationInfo_ptr_fcdda {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut ParameterizedTestSuiteInfo_03b1_InstantiationInfo {
        self.__i_.offset(__n)
    }
}

impl __Cr___wrap_iter_InstantiationInfo_ptr_5e0aa {
    #[inline]
    pub unsafe fn op_index(
        self,
        __n: isize,
    ) -> *mut ParameterizedTestSuiteInfo_FunctionBodyDecoderTestTable64_InstantiationInfo {
        self.__i_.offset(__n)
    }
}

impl __Cr___wrap_iter_InstantiationInfo_ptr_28d79 {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut ParameterizedTestSuiteInfo_b4c7_InstantiationInfo {
        self.__i_.offset(__n)
    }
}

impl __Cr___wrap_iter_InstantiationInfo_ptr_88cbd {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut ParameterizedTestSuiteInfo_TrapHandlerTest_InstantiationInfo {
        self.__i_.offset(__n)
    }
}

impl __Cr___wrap_iter_InstantiationInfo_ptr_acd2c {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut ParameterizedTestSuiteInfo_WasmUseCounterTest_InstantiationInfo {
        self.__i_.offset(__n)
    }
}

impl __wrap_iter_55e8 {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut *mut ParameterizedTestSuiteInfoBase { self.__i_.offset(__n) }
}

impl __wrap_iter_Global_Module_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut Global_Module { self.__i_.offset(__n) }
}

impl __wrap_iter_Isolate_ptr_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut *mut Isolate { self.__i_.offset(__n) }
}

impl __wrap_iter_Local_String__ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut Local_String_ { self.__i_.offset(__n) }
}

impl __wrap_iter_TracedReference_Object_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut TracedReference_Object { self.__i_.offset(__n) }
}

impl __wrap_iter_Location_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut Location { self.__i_.offset(__n) }
}

impl __wrap_iter_ScopeType_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut ScopeIterator_ScopeType { self.__i_.offset(__n) }
}

impl __wrap_iter_ObjectRequest_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut InnerPointerResolutionTest_ObjectRequest { self.__i_.offset(__n) }
}

impl __wrap_iter_SnapshotScopeId_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut SnapshotScopeId { self.__i_.offset(__n) }
}

impl __Cr___wrap_iter_SnapshotSourceScopeData_ptr_ptr_fed9f {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut *mut SnapshotSourceScopeData { self.__i_.offset(__n) }
}

impl __wrap_iter_SnapshotSourceScopeData_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut SnapshotSourceScopeData { self.__i_.offset(__n) }
}

impl __wrap_iter_TracedReferenceWrapper_ptr_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut *mut TracedReferenceWrapper { self.__i_.offset(__n) }
}

impl __wrap_iter_VariableDefinition_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut VariableDefinition { self.__i_.offset(__n) }
}

impl __Cr___wrap_iter_Chunk_ptr_347b5 {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut Collector_i32_Chunk { self.__i_.offset(__n) }
}

impl __wrap_iter_4bca {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut DirectHandleUnchecked_HeapNumber { self.__i_.offset(__n) }
}

impl __wrap_iter_1fd2 {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut DirectHandleUnchecked_JSObject { self.__i_.offset(__n) }
}

impl __wrap_iter_FeedbackSlot_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut FeedbackSlot { self.__i_.offset(__n) }
}

impl __wrap_iter_Handle_FixedArray_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut Handle_FixedArray { self.__i_.offset(__n) }
}

impl __wrap_iter_Handle_HeapNumber_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut Handle_HeapNumber { self.__i_.offset(__n) }
}

impl __wrap_iter_Handle_JSArray_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut Handle_JSArray { self.__i_.offset(__n) }
}

impl __wrap_iter_Handle_Map_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut Handle_Map { self.__i_.offset(__n) }
}

impl __wrap_iter_Handle_String__ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut Handle_String_ { self.__i_.offset(__n) }
}

impl __wrap_iter_Handle_WasmExportedFunction_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut Handle_WasmExportedFunction { self.__i_.offset(__n) }
}

impl __wrap_iter_ParkedThread_ptr_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut *mut ParkedThread { self.__i_.offset(__n) }
}

impl __wrap_iter_PositionTableEntry_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut PositionTableEntry { self.__i_.offset(__n) }
}

impl __wrap_iter_PropertyDetails_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut PropertyDetails { self.__i_.offset(__n) }
}

impl __wrap_iter_const_ReadOnlyPage_ptr_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *const *mut ReadOnlyPage { self.__i_.offset(__n) }
}

impl __wrap_iter_Register_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut Register { self.__i_.offset(__n) }
}

impl __wrap_iter_RunningThread_ptr_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut *mut RunningThread { self.__i_.offset(__n) }
}

impl __wrap_iter_Segment_ptr_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut *mut Segment { self.__i_.offset(__n) }
}

impl __wrap_iter_SegmentBase_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut SegmentedTableBase_SegmentBase { self.__i_.offset(__n) }
}

impl __wrap_iter_Tagged_FixedArray_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut Tagged_FixedArray { self.__i_.offset(__n) }
}

impl __Cr___wrap_iter_Value_ptr_4a788 {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut Token_Value { self.__i_.offset(__n) }
}

impl __wrap_iter_WasmCodePointer_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut WasmCodePointer { self.__i_.offset(__n) }
}

impl __wrap_iter_XMMRegister_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut XMMRegister { self.__i_.offset(__n) }
}

impl __wrap_iter_AllocatedOperand_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut AllocatedOperand { self.__i_.offset(__n) }
}

impl __wrap_iter_ConstantOperand_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut ConstantOperand { self.__i_.offset(__n) }
}

impl __wrap_iter_FeedbackSource_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut FeedbackSource { self.__i_.offset(__n) }
}

impl __wrap_iter_InstructionOperand_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut InstructionOperand { self.__i_.offset(__n) }
}

impl __wrap_iter_BlockCompletion_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut InstructionSequenceTest_BlockCompletion { self.__i_.offset(__n) }
}

impl __wrap_iter_LoopData_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut InstructionSequenceTest_LoopData { self.__i_.offset(__n) }
}

impl __wrap_iter_PersistentMap_i32_i32_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut PersistentMap_i32_i32 { self.__i_.offset(__n) }
}

impl __wrap_iter_Type_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut Type { self.__i_.offset(__n) }
}

impl __wrap_iter_Block_ptr_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut *mut crate::src::compiler::turboshaft::graph::Block {
        self.__i_.offset(__n)
    }
}

impl __wrap_iter_RegisterTransfer_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut BytecodeRegisterOptimizerTest_RegisterTransfer {
        self.__i_.offset(__n)
    }
}

impl __wrap_iter_GoldenCase_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut GoldenCase { self.__i_.offset(__n) }
}

impl __wrap_iter_StackEntry_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut HAMT_i32_i32_Iterator__StackEntry { self.__i_.offset(__n) }
}

impl __wrap_iter_Flag_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut Flag { self.__i_.offset(__n) }
}

impl __wrap_iter_Node_ptr_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut *mut Node { self.__i_.offset(__n) }
}

impl __wrap_iter_InternalFieldData_ptr_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut *mut InternalFieldData { self.__i_.offset(__n) }
}

impl __wrap_iter_OneByteResource_ptr_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut *mut OneByteResource { self.__i_.offset(__n) }
}

impl __wrap_iter_TwoByteResource_ptr_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut *mut TwoByteResource { self.__i_.offset(__n) }
}

impl __wrap_iter_DebugSideTableEntry_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut DebugSideTableEntry { self.__i_.offset(__n) }
}

impl __wrap_iter_RefTypeKind_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut RefTypeKind { self.__i_.offset(__n) }
}

impl __wrap_iter_WasmModuleCompiled_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut WasmModuleCompiled { self.__i_.offset(__n) }
}

impl __wrap_iter_WasmModuleDecoded_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut WasmModuleDecoded { self.__i_.offset(__n) }
}

impl __wrap_iter_WasmModuleInstantiated_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut WasmModuleInstantiated { self.__i_.offset(__n) }
}

impl __Cr___wrap_iter_Chunk_ptr_e1509 {
    #[inline]
    pub unsafe fn new(__x: *mut ChunkSource_Chunk) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_GenerationLimit_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut Heap_GenerationSizesFromHeapSize_Test_TestBody_GenerationLimit) -> Self {
        Self { __i_: __x }
    }
}

impl __Cr___wrap_iter_Value_ptr_8b599 {
    #[inline]
    pub unsafe fn new(__x: *mut Value) -> Self { Self { __i_: __x } }
}

impl __Cr___wrap_iter_TestCase_ptr_54b05 {
    #[inline]
    pub unsafe fn new(__x: *mut EncodeDecodeString8Test_ErrorCases_Test_TestBody_TestCase) -> Self {
        Self { __i_: __x }
    }
}

impl __Cr___wrap_iter_TestCase_ptr_3eb10 {
    #[inline]
    pub unsafe fn new(__x: *mut EncodeDecodeString16Test_ErrorCases_Test_TestBody_TestCase) -> Self {
        Self { __i_: __x }
    }
}

impl __Cr___wrap_iter_TestCase_ptr_e7f1b {
    #[inline]
    pub unsafe fn new(__x: *mut EncodeDecodeBinaryTest_ErrorCases_Test_TestBody_TestCase) -> Self { Self { __i_: __x } }
}

impl __Cr___wrap_iter_TestCase_ptr_1739e {
    #[inline]
    pub unsafe fn new(__x: *mut EncodeDecodeInt32Test_DecodeErrorCases_Test_TestBody_TestCase) -> Self {
        Self { __i_: __x }
    }
}

impl __wrap_iter_AnyInvocable_fn_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut absl_AnyInvocable_fn_1c00c) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_const_Value_ptr {
    #[inline]
    pub unsafe fn new(__x: *const Value) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_const_AnyInvocable_fn_ptr {
    #[inline]
    pub unsafe fn new(__x: *const absl_AnyInvocable_fn_1c00c) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_4e76 {
    #[inline]
    pub unsafe fn new(__x: *const EphemeronPair_EphemeronKey_EphemeronValue) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_const_PageStatistics_ptr {
    #[inline]
    pub unsafe fn new(__x: *const HeapStatistics_PageStatistics) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_const_Block_ptr {
    #[inline]
    pub unsafe fn new(__x: *const Block) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_b997 {
    #[inline]
    pub unsafe fn new(__x: *const BasicMember_GCed_50b4) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_const_f32_ptr {
    #[inline]
    pub unsafe fn new(__x: *const f32) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_const_CopyableAny_ptr {
    #[inline]
    pub unsafe fn new(__x: *const CopyableAny) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_const_DictionaryEntry_string_ptr {
    #[inline]
    pub unsafe fn new(__x: *const DictionaryEntry_string) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_761e {
    #[inline]
    pub unsafe fn new(__x: *const DictionaryEntry_vector_i32) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_37a1 {
    #[inline]
    pub unsafe fn new(__x: *const DictionaryEntry_vector_u8) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_85cb {
    #[inline]
    pub unsafe fn new(__x: *const DictionaryEntry_vector_u16) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_const_Edge_ptr {
    #[inline]
    pub unsafe fn new(__x: *const RegexpDFA_Edge) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_const_StateTransition_ptr {
    #[inline]
    pub unsafe fn new(__x: *const RegexpDFA_State_StateTransition) -> Self { Self { __i_: __x } }
}

impl __Cr___wrap_iter_const_CompareEntry_ptr_c39c6 {
    #[inline]
    pub unsafe fn new(__x: *const TableOfRecentCompares_u32_CompareEntry) -> Self { Self { __i_: __x } }
}

impl __Cr___wrap_iter_const_CompareEntry_ptr_d5130 {
    #[inline]
    pub unsafe fn new(__x: *const TableOfRecentCompares_usize_CompareEntry) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_const_ASTNode_ptr {
    #[inline]
    pub unsafe fn new(__x: *const ASTNode) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_const_IRObject_ptr {
    #[inline]
    pub unsafe fn new(__x: *const IRObject) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_const_i64_ptr {
    #[inline]
    pub unsafe fn new(__x: *const i64) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_const_i16_ptr {
    #[inline]
    pub unsafe fn new(__x: *const i16) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_const_i8_ptr {
    #[inline]
    pub unsafe fn new(__x: *const i8) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_const_array_i32_4_ptr {
    #[inline]
    pub unsafe fn new(__x: *const array_i32_4) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_const_array_u8_16_ptr {
    #[inline]
    pub unsafe fn new(__x: *const array_u8_16) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_const_array_Simd128_2_ptr {
    #[inline]
    pub unsafe fn new(__x: *const array_Simd128_2) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_const_array_Simd128_3_ptr {
    #[inline]
    pub unsafe fn new(__x: *const array_Simd128_3) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_const_array_Simd128_4_ptr {
    #[inline]
    pub unsafe fn new(__x: *const array_Simd128_4) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_const_path_ptr {
    #[inline]
    pub unsafe fn new(__x: *const path) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_const_map_string_Value_ptr {
    #[inline]
    pub unsafe fn new(__x: *const map_string_Value) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_1dbf {
    #[inline]
    pub unsafe fn new(__x: *const pair_const_i8_ptr_const_i8_ptr) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_9b36 {
    #[inline]
    pub unsafe fn new(__x: *const pair_const_UseCounterFeature_i32) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_fb81 {
    #[inline]
    pub unsafe fn new(__x: *const pair_span_const_u8_9d38) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_const_pair_string_Value_ptr {
    #[inline]
    pub unsafe fn new(__x: *const pair_string_Value) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_const_pair_string_usize_ptr {
    #[inline]
    pub unsafe fn new(__x: *const pair_string_usize) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_const_pair_string_ByteSize_ptr {
    #[inline]
    pub unsafe fn new(__x: *const pair_string_ByteSize) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_f797 {
    #[inline]
    pub unsafe fn new(__x: *const pair_CanonicalShuffle_d4f0) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_4311 {
    #[inline]
    pub unsafe fn new(__x: *const pair_CanonicalShuffle_d4ca) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_const_set_i32_ptr {
    #[inline]
    pub unsafe fn new(__x: *const set_i32) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_7f91 {
    #[inline]
    pub unsafe fn new(__x: *const shared_ptr_ExpectationBase) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_string_ptr_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut *const string) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_const_tuple_const_i8_ptr_i32_ptr {
    #[inline]
    pub unsafe fn new(__x: *const tuple_const_i8_ptr_i32) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_3dc3 {
    #[inline]
    pub unsafe fn new(__x: *const tuple_i32_i32_vector_u8_bool) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_20f0 {
    #[inline]
    pub unsafe fn new(__x: *const tuple_i32_i32_vector_u8) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_const_tuple_i32_ptr {
    #[inline]
    pub unsafe fn new(__x: *const tuple_i32) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_3c13 {
    #[inline]
    pub unsafe fn new(__x: *const tuple_array_Simd128_4_a123) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_const_tuple_set_i32_set_i32_ptr {
    #[inline]
    pub unsafe fn new(__x: *const tuple_set_i32_set_i32) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_const_tuple_string_string_ptr {
    #[inline]
    pub unsafe fn new(__x: *const tuple_string_string) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_bfaa {
    #[inline]
    pub unsafe fn new(__x: *const tuple_string_Flags_vector_u8) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_07f6 {
    #[inline]
    pub unsafe fn new(__x: *const tuple_string_Flags_vector_u16) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_const_tuple_string_ptr {
    #[inline]
    pub unsafe fn new(__x: *const tuple_string) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_const_tuple_vector_i32_i32_ptr {
    #[inline]
    pub unsafe fn new(__x: *const tuple_vector_i32_i32) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_const_tuple_vector_Module_ptr {
    #[inline]
    pub unsafe fn new(__x: *const tuple_vector_Module) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_const_tuple_ModuleGraphSpec_ptr {
    #[inline]
    pub unsafe fn new(__x: *const tuple_ModuleGraphSpec) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_a253 {
    #[inline]
    pub unsafe fn new(__x: *const tuple_WasmOpcode_7741) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_1a21 {
    #[inline]
    pub unsafe fn new(__x: *const tuple_WasmOpcode_Float32_Float32) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_2b5f {
    #[inline]
    pub unsafe fn new(__x: *const tuple_WasmOpcode_Float32) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_397b {
    #[inline]
    pub unsafe fn new(__x: *const tuple_WasmOpcode_ca5a) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_d358 {
    #[inline]
    pub unsafe fn new(__x: *const tuple_WasmOpcode_913c) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_d18e {
    #[inline]
    pub unsafe fn new(__x: *const tuple_WasmOpcode_25df) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_const_unique_ptr_u32_ptr {
    #[inline]
    pub unsafe fn new(__x: *const unique_ptr_u32) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_ed9d {
    #[inline]
    pub unsafe fn new(__x: *const unique_ptr_IdentityMapOnClientThread) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_e2ef {
    #[inline]
    pub unsafe fn new(__x: *const unique_ptr_InfiniteLooperThread) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_3efa {
    #[inline]
    pub unsafe fn new(__x: *const unique_ptr_SharedFixedArrayAllocationThread) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_44a9 {
    #[inline]
    pub unsafe fn new(__x: *const unique_ptr_c5fa) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_3b93 {
    #[inline]
    pub unsafe fn new(__x: *const unique_ptr_SharedMapSpaceAllocationThread) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_86fb {
    #[inline]
    pub unsafe fn new(__x: *const unique_ptr_SharedOldSpaceAllocationThread) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_98bc {
    #[inline]
    pub unsafe fn new(__x: *const unique_ptr_6b6d) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_ac0b {
    #[inline]
    pub unsafe fn new(__x: *const unique_ptr_c1d7) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_eb58 {
    #[inline]
    pub unsafe fn new(__x: *const unique_ptr_b3bc) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_3137 {
    #[inline]
    pub unsafe fn new(__x: *const variant_GenericKind_u32) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_7471 {
    #[inline]
    pub unsafe fn new(__x: *const variant_FunctionType_a37b) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_f09c {
    #[inline]
    pub unsafe fn new(__x: *const variant_NumType_RefType) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_const_vector_Value_ptr {
    #[inline]
    pub unsafe fn new(__x: *const __Cr_vector_Value_e452e) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_const_vector_i32_ptr {
    #[inline]
    pub unsafe fn new(__x: *const vector_i32) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_const_vector_string_ptr {
    #[inline]
    pub unsafe fn new(__x: *const vector_string) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_const_vector_u16_ptr {
    #[inline]
    pub unsafe fn new(__x: *const __Cr_vector_u16_afb8d) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_91ab {
    #[inline]
    pub unsafe fn new(__x: *const vector_DriverActionSpec) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_const_vector_EdgeSpec_ptr {
    #[inline]
    pub unsafe fn new(__x: *const vector_EdgeSpec) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_0bb8 {
    #[inline]
    pub unsafe fn new(__x: *const vector_SourceModuleSpec) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_const_vector_StmtSpec_ptr {
    #[inline]
    pub unsafe fn new(__x: *const vector_StmtSpec) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_0007 {
    #[inline]
    pub unsafe fn new(__x: *const vector_SyntheticModuleKind) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_const_vector_FuzzBinopOp_ptr {
    #[inline]
    pub unsafe fn new(__x: *const vector_FuzzBinopOp) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_const_vector_FieldType_ptr {
    #[inline]
    pub unsafe fn new(__x: *const vector_FieldType) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_const_vector_Module_ptr {
    #[inline]
    pub unsafe fn new(__x: *const vector_Module) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_const_vector_RecursionGroup_ptr {
    #[inline]
    pub unsafe fn new(__x: *const vector_RecursionGroup) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_const_vector_SubType_ptr {
    #[inline]
    pub unsafe fn new(__x: *const vector_SubType) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_const_vector_ValType_ptr {
    #[inline]
    pub unsafe fn new(__x: *const vector_ValType) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_const_Matcher_i32_ref_ptr {
    #[inline]
    pub unsafe fn new(__x: *const Matcher_i32_ref) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_const_Matcher_string_ref_ptr {
    #[inline]
    pub unsafe fn new(__x: *const Matcher_string_ref) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_fa85 {
    #[inline]
    pub unsafe fn new(__x: *const Matcher_TryAbortResult_ref) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_const_Matcher_Node_ptr_ptr {
    #[inline]
    pub unsafe fn new(__x: *const Matcher_Node_ptr) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_const_Matcher_Node_ptr_ref_ptr {
    #[inline]
    pub unsafe fn new(__x: *const Matcher_Node_ptr_ref) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_e535 {
    #[inline]
    pub unsafe fn new(__x: *mut *const MatcherDescriberInterface) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_TestInfo_ptr_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut *const TestInfo) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_const_u64_ptr {
    #[inline]
    pub unsafe fn new(__x: *const u64) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_const_DefaultExportKind_ptr {
    #[inline]
    pub unsafe fn new(__x: *const DefaultExportKind) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_const_DriverActionKind_ptr {
    #[inline]
    pub unsafe fn new(__x: *const DriverActionKind) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_const_DriverActionSpec_ptr {
    #[inline]
    pub unsafe fn new(__x: *const DriverActionSpec) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_const_EdgeKind_ptr {
    #[inline]
    pub unsafe fn new(__x: *const EdgeKind) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_const_EdgeSpec_ptr {
    #[inline]
    pub unsafe fn new(__x: *const EdgeSpec) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_const_ModuleGraphSpec_ptr {
    #[inline]
    pub unsafe fn new(__x: *const ModuleGraphSpec) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_const_OpKind_ptr {
    #[inline]
    pub unsafe fn new(__x: *const OpKind) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_const_SourceModuleSpec_ptr {
    #[inline]
    pub unsafe fn new(__x: *const SourceModuleSpec) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_const_StmtSpec_ptr {
    #[inline]
    pub unsafe fn new(__x: *const StmtSpec) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_const_SyntheticModuleKind_ptr {
    #[inline]
    pub unsafe fn new(__x: *const SyntheticModuleKind) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_const_ThenExportSpec_ptr {
    #[inline]
    pub unsafe fn new(__x: *const ThenExportSpec) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_const_ThenSettleKind_ptr {
    #[inline]
    pub unsafe fn new(__x: *const ThenSettleKind) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_const_WrapperKind_ptr {
    #[inline]
    pub unsafe fn new(__x: *const WrapperKind) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_const_TracedReference_Object_ptr {
    #[inline]
    pub unsafe fn new(__x: *const TracedReference_Object) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_const_Foo_ptr {
    #[inline]
    pub unsafe fn new(__x: *const Foo) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_const_NonTrivial_i32_ptr {
    #[inline]
    pub unsafe fn new(__x: *const NonTrivial_i32) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_const_Flags_ptr {
    #[inline]
    pub unsafe fn new(__x: *const Flags) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_const_SharedFlag_ptr {
    #[inline]
    pub unsafe fn new(__x: *const SharedFlag) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_const_TestClass1_ptr {
    #[inline]
    pub unsafe fn new(__x: *const TestClass1) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_const_ScopeType_ptr {
    #[inline]
    pub unsafe fn new(__x: *const ScopeIterator_ScopeType) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_const_ObjectRequest_ptr {
    #[inline]
    pub unsafe fn new(__x: *const InnerPointerResolutionTest_ObjectRequest) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_const_SnapshotScopeId_ptr {
    #[inline]
    pub unsafe fn new(__x: *const SnapshotScopeId) -> Self { Self { __i_: __x } }
}

impl __Cr___wrap_iter_SnapshotSourceScopeData_ptr_ptr_1a86c {
    #[inline]
    pub unsafe fn new(__x: *mut *const SnapshotSourceScopeData) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_4054 {
    #[inline]
    pub unsafe fn new(__x: *const SnapshotSourceScopeData) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_const_VariableDefinition_ptr {
    #[inline]
    pub unsafe fn new(__x: *const VariableDefinition) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_const_FlagAndName_ptr {
    #[inline]
    pub unsafe fn new(__x: *const FlagAndName) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_const_Float32_ptr {
    #[inline]
    pub unsafe fn new(__x: *const Float32) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_const_Handle_FixedArray_ptr {
    #[inline]
    pub unsafe fn new(__x: *const Handle_FixedArray) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_const_Handle_Script_ptr {
    #[inline]
    pub unsafe fn new(__x: *const Handle_Script) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_HeapGraphEdge_ptr_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut *const HeapGraphEdge) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_const_MachineRepresentation_ptr {
    #[inline]
    pub unsafe fn new(__x: *const MachineRepresentation) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_const_MachineType_ptr {
    #[inline]
    pub unsafe fn new(__x: *const MachineType) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_36f7 {
    #[inline]
    pub unsafe fn new(__x: *const MicrotaskQueueTestConfig) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_const_NumberFormatSpan_ptr {
    #[inline]
    pub unsafe fn new(__x: *const NumberFormatSpan) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_const_PositionTableEntry_ptr {
    #[inline]
    pub unsafe fn new(__x: *const PositionTableEntry) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_const_FunctionId_ptr {
    #[inline]
    pub unsafe fn new(__x: *const Runtime_FunctionId) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_const_Simd128_ptr {
    #[inline]
    pub unsafe fn new(__x: *const Simd128) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_const_SourceScopeInfo_ptr {
    #[inline]
    pub unsafe fn new(__x: *const SourceScopeInfo) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_const_Tagged_Object_ptr {
    #[inline]
    pub unsafe fn new(__x: *const Tagged_Object) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_const_ParameterType_ptr {
    #[inline]
    pub unsafe fn new(__x: *const ParameterType) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_const_AllocatedOperand_ptr {
    #[inline]
    pub unsafe fn new(__x: *const AllocatedOperand) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_const_ElementAccess_ptr {
    #[inline]
    pub unsafe fn new(__x: *const ElementAccess) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_const_FeedbackSource_ptr {
    #[inline]
    pub unsafe fn new(__x: *const FeedbackSource) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_Operator_ptr_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut *const Operator) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_const_WriteBarrierKind_ptr {
    #[inline]
    pub unsafe fn new(__x: *const WriteBarrierKind) -> Self { Self { __i_: __x } }
}

impl __Cr___wrap_iter_const_SharedOperator_ptr_ac792 {
    #[inline]
    pub unsafe fn new(__x: *const SharedOperator) -> Self { Self { __i_: __x } }
}

impl __Cr___wrap_iter_const_SharedOperator_ptr_82e33 {
    #[inline]
    pub unsafe fn new(__x: *const crate::test_::unittests::compiler::js_operator_unittest::SharedOperator) -> Self {
        Self { __i_: __x }
    }
}

impl __wrap_iter_const_PureOperator_ptr {
    #[inline]
    pub unsafe fn new(__x: *const PureOperator) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_const_BinaryOperation_ptr {
    #[inline]
    pub unsafe fn new(__x: *const BinaryOperation) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_3a9f {
    #[inline]
    pub unsafe fn new(__x: *const LoadWithToInt64Extension) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_const_MachInst2_ptr {
    #[inline]
    pub unsafe fn new(__x: *const MachInst2) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_const_MemoryAccess_ptr {
    #[inline]
    pub unsafe fn new(__x: *const MemoryAccess) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_const_AddOrSub128_ptr {
    #[inline]
    pub unsafe fn new(__x: *const AddOrSub128) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_const_ArchShuffle_ptr {
    #[inline]
    pub unsafe fn new(__x: *const ArchShuffle) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_const_BoundedLoop_ptr {
    #[inline]
    pub unsafe fn new(__x: *const BoundedLoop) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_const_BoundedPartialLoop_ptr {
    #[inline]
    pub unsafe fn new(__x: *const BoundedPartialLoop) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_const_OverflowBinopOp_ptr {
    #[inline]
    pub unsafe fn new(__x: *const OverflowBinopOp) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_const_ShuffleWithZeroInput_ptr {
    #[inline]
    pub unsafe fn new(__x: *const ShuffleWithZeroInput) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_const_SwizzleConstants_ptr {
    #[inline]
    pub unsafe fn new(__x: *const SwizzleConstants) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_const_TurboshaftComparison_ptr {
    #[inline]
    pub unsafe fn new(__x: *const TurboshaftComparison) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_const_Word32Type_ptr {
    #[inline]
    pub unsafe fn new(__x: *const Word32Type) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_const_Word64Type_ptr {
    #[inline]
    pub unsafe fn new(__x: *const Word64Type) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_const_TestCaseData_ptr {
    #[inline]
    pub unsafe fn new(__x: *const TestCaseData) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_const_Flag_ptr {
    #[inline]
    pub unsafe fn new(__x: *const Flag) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_const_DebugSideTableEntry_ptr {
    #[inline]
    pub unsafe fn new(__x: *const DebugSideTableEntry) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_const_AddressType_ptr {
    #[inline]
    pub unsafe fn new(__x: *const AddressType) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_const_CompileType_ptr {
    #[inline]
    pub unsafe fn new(__x: *const CompileType) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_const_FuzzBinopOp_ptr {
    #[inline]
    pub unsafe fn new(__x: *const FuzzBinopOp) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_const_FuzzExtMulPairwiseTree_ptr {
    #[inline]
    pub unsafe fn new(__x: *const FuzzExtMulPairwiseTree) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_const_GenericKind_ptr {
    #[inline]
    pub unsafe fn new(__x: *const GenericKind) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_const_Nullability_ptr {
    #[inline]
    pub unsafe fn new(__x: *const Nullability) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_const_TrapHandlerStyle_ptr {
    #[inline]
    pub unsafe fn new(__x: *const TrapHandlerStyle) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_const_WasmOpcode_ptr {
    #[inline]
    pub unsafe fn new(__x: *const WasmOpcode) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_const_ArrayType_ptr {
    #[inline]
    pub unsafe fn new(__x: *const ArrayType) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_const_FieldType_ptr {
    #[inline]
    pub unsafe fn new(__x: *const FieldType) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_const_FunctionType_ptr {
    #[inline]
    pub unsafe fn new(__x: *const FunctionType) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_const_Module_ptr {
    #[inline]
    pub unsafe fn new(__x: *const Module) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_const_NumType_ptr {
    #[inline]
    pub unsafe fn new(__x: *const NumType) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_const_RecursionGroup_ptr {
    #[inline]
    pub unsafe fn new(__x: *const RecursionGroup) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_const_RefType_ptr {
    #[inline]
    pub unsafe fn new(__x: *const RefType) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_const_StructType_ptr {
    #[inline]
    pub unsafe fn new(__x: *const StructType) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_SubType_ptr_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut *const SubType) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_const_SubType_ptr {
    #[inline]
    pub unsafe fn new(__x: *const SubType) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_const_ValType_ptr {
    #[inline]
    pub unsafe fn new(__x: *const ValType) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_void_ptr_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut *const rt::c_void) -> Self { Self { __i_: __x } }
}

impl __Cr___wrap_iter_const_void_ptr_ptr_7ee15 {
    #[inline]
    pub unsafe fn new(__x: *const *const rt::c_void) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_b11f {
    #[inline]
    pub unsafe fn new(__x: *mut EphemeronPair_EphemeronKey_EphemeronValue) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_Block_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut Block) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_Allocation_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut TestAllocationSampler_Allocation) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_82f6 {
    #[inline]
    pub unsafe fn new(__x: *mut BasicCrossThreadPersistent_GCed_69a7) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_674d {
    #[inline]
    pub unsafe fn new(__x: *mut BasicCrossThreadPersistent_GCed_e4e9) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_7393 {
    #[inline]
    pub unsafe fn new(__x: *mut BasicMember_GCed_50b4) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_b422 {
    #[inline]
    pub unsafe fn new(__x: *mut BasicMember_df47) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_e18c {
    #[inline]
    pub unsafe fn new(__x: *mut internal_BasicPersistent_GCed_StrongPersistentPolicy_cfae4) -> Self {
        Self { __i_: __x }
    }
}

impl __wrap_iter_4768 {
    #[inline]
    pub unsafe fn new(__x: *mut internal_BasicPersistent_GCed_WeakPersistentPolicy_648e9) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_eaf7 {
    #[inline]
    pub unsafe fn new(__x: *mut BasicPersistent_GCed_131072_161b) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_d4b7 {
    #[inline]
    pub unsafe fn new(__x: *mut BasicPersistent_GCed_240_StrongPersistentPolicy) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_bd52 {
    #[inline]
    pub unsafe fn new(__x: *mut BasicPersistent_GCed_8_StrongPersistentPolicy) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_bef3 {
    #[inline]
    pub unsafe fn new(__x: *mut BasicPersistent_EphemeronKey_9f7d) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_HeapObjectHeader_ptr_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut *mut HeapObjectHeader) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_CopyableAny_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut CopyableAny) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_DictionaryEntry_string_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut DictionaryEntry_string) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_DictionaryEntry_vector_i32_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut DictionaryEntry_vector_i32) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_DictionaryEntry_vector_u8_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut DictionaryEntry_vector_u8) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_DictionaryEntry_vector_u16_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut DictionaryEntry_vector_u16) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_ElementOfImplCorpusType_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut ElementOfImplCorpusType) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_FilePathAndData_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut FilePathAndData) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_Input_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut FuzzTestFuzzerImpl_Input) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_Edge_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut RegexpDFA_Edge) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_State_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut RegexpDFA_State) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_StateTransition_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut RegexpDFA_State_StateTransition) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_ASTNode_ptr_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut *mut ASTNode) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_ASTNode_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut ASTNode) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_IRObject_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut IRObject) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_i64_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut i64) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_raw_view_ptr {
    #[inline]
    pub unsafe fn new(
        __x: *mut Splitter_ByChar_AllowEmpty_string_view_ConvertToContainer_vector_string_view_string_view_call_raw_view,
    ) -> Self {
        Self { __i_: __x }
    }
}

impl __wrap_iter_Frame_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut Frame) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_Prefilter_ptr_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut *mut Prefilter) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_Inst_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut Prog_Inst) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_RE2_ptr_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut *mut RE2) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_Regexp_ptr_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut *mut Regexp) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_RuneRange_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut RuneRange) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_Splice_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut Splice) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_i16_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut i16) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_i8_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut i8) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_array_f64_8_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut array_f64_8) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_array_f32_16_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut array_f32_16) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_array_f32_8_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut array_f32_8) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_array_i32_4_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut array_i32_4) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_array_i16_16_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut array_i16_16) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_array_i8_32_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut array_i8_32) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_array_u8_16_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut array_u8_16) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_array_u8_32_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut array_u8_32) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_array_usize_12_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut array_usize_12) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_array_usize_4_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut array_usize_4) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_array_usize_8_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut array_usize_8) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_array_u16_16_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut array_u16_16) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_list_CopyableAny_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut list_CopyableAny) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_list_ElementOfImplCorpusType_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut list_ElementOfImplCorpusType) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_list_i32_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut list_i32) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_list_tuple_i8_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut list_tuple_i8) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_3c1f {
    #[inline]
    pub unsafe fn new(__x: *mut list_db77) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_05bd {
    #[inline]
    pub unsafe fn new(__x: *mut list_tuple_ElementOfImplCorpusType_u8) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_12e4 {
    #[inline]
    pub unsafe fn new(__x: *mut list_6dd3) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_904c {
    #[inline]
    pub unsafe fn new(__x: *mut list_tuple_string_CopyableAny) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_4847 {
    #[inline]
    pub unsafe fn new(__x: *mut list_ff33) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_c72e {
    #[inline]
    pub unsafe fn new(__x: *mut list_98dd) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_ba8e {
    #[inline]
    pub unsafe fn new(__x: *mut list_c7b7) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_42fa {
    #[inline]
    pub unsafe fn new(__x: *mut list_c801) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_a33a {
    #[inline]
    pub unsafe fn new(__x: *mut list_tuple_u8_ElementOfImplCorpusType) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_1860 {
    #[inline]
    pub unsafe fn new(__x: *mut list_24c3) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_map_i32_i32_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut map_i32_i32) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_optional_ASTNode_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut optional_ASTNode) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_8503 {
    #[inline]
    pub unsafe fn new(__x: *mut pair_HeapObjectHeader_ptr_bool) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_pair_f64_usize_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut pair_f64_usize) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_d47d {
    #[inline]
    pub unsafe fn new(__x: *mut pair_span_const_u8_9d38) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_pair_string_Regexp_ptr_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut pair_string_Regexp_ptr) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_pair_vector_i32_vector_i32_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut pair_vector_i32_vector_i32) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_pair_u32_string_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut pair_u32_string) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_pair_usize_i32_ptr {
    #[inline]
    pub unsafe fn new_pair_usize_i32_ptr(__x: *mut pair_usize_i32) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_cf9f {
    #[inline]
    pub unsafe fn new(__x: *mut pair_LocationOperand_LocationOperand) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_pair_fn_const_void_ptr_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut pair_fn_const_void_ptr) -> Self { Self { __i_: __x } }
}

impl __Cr___wrap_iter_shared_ptr_TestInfo_ptr_d5ee8 {
    #[inline]
    pub unsafe fn new(__x: *mut __Cr_shared_ptr_TestInfo_32115) -> Self { Self { __i_: __x } }
}

impl __Cr___wrap_iter_shared_ptr_TestInfo_ptr_59916 {
    #[inline]
    pub unsafe fn new(__x: *mut __Cr_shared_ptr_TestInfo_48e9b) -> Self { Self { __i_: __x } }
}

impl __Cr___wrap_iter_shared_ptr_TestInfo_ptr_ed020 {
    #[inline]
    pub unsafe fn new(__x: *mut __Cr_shared_ptr_TestInfo_a4087) -> Self { Self { __i_: __x } }
}

impl __Cr___wrap_iter_shared_ptr_TestInfo_ptr_c4198 {
    #[inline]
    pub unsafe fn new(__x: *mut __Cr_shared_ptr_TestInfo_ace03) -> Self { Self { __i_: __x } }
}

impl __Cr___wrap_iter_shared_ptr_TestInfo_ptr_48bf9 {
    #[inline]
    pub unsafe fn new(__x: *mut __Cr_shared_ptr_TestInfo_e1c50) -> Self { Self { __i_: __x } }
}

impl __Cr___wrap_iter_shared_ptr_TestInfo_ptr_b5600 {
    #[inline]
    pub unsafe fn new(__x: *mut __Cr_shared_ptr_TestInfo_e090a) -> Self { Self { __i_: __x } }
}

impl __Cr___wrap_iter_shared_ptr_TestInfo_ptr_63944 {
    #[inline]
    pub unsafe fn new(__x: *mut __Cr_shared_ptr_TestInfo_70141) -> Self { Self { __i_: __x } }
}

impl __Cr___wrap_iter_shared_ptr_TestInfo_ptr_97ead {
    #[inline]
    pub unsafe fn new(__x: *mut __Cr_shared_ptr_TestInfo_d1edd) -> Self { Self { __i_: __x } }
}

impl __Cr___wrap_iter_shared_ptr_TestInfo_ptr_3d775 {
    #[inline]
    pub unsafe fn new(__x: *mut __Cr_shared_ptr_TestInfo_dd7a5) -> Self { Self { __i_: __x } }
}

impl __Cr___wrap_iter_shared_ptr_TestInfo_ptr_6685b {
    #[inline]
    pub unsafe fn new(__x: *mut __Cr_shared_ptr_TestInfo_292c7) -> Self { Self { __i_: __x } }
}

impl __Cr___wrap_iter_shared_ptr_TestInfo_ptr_6d038 {
    #[inline]
    pub unsafe fn new(__x: *mut __Cr_shared_ptr_TestInfo_b1149) -> Self { Self { __i_: __x } }
}

impl __Cr___wrap_iter_shared_ptr_TestInfo_ptr_e9118 {
    #[inline]
    pub unsafe fn new(__x: *mut __Cr_shared_ptr_TestInfo_58c94) -> Self { Self { __i_: __x } }
}

impl __Cr___wrap_iter_shared_ptr_TestInfo_ptr_71fb7 {
    #[inline]
    pub unsafe fn new(__x: *mut __Cr_shared_ptr_TestInfo_47978) -> Self { Self { __i_: __x } }
}

impl __Cr___wrap_iter_shared_ptr_TestInfo_ptr_f68dc {
    #[inline]
    pub unsafe fn new(__x: *mut __Cr_shared_ptr_TestInfo_a4fb9) -> Self { Self { __i_: __x } }
}

impl __Cr___wrap_iter_shared_ptr_TestInfo_ptr_217a3 {
    #[inline]
    pub unsafe fn new(__x: *mut __Cr_shared_ptr_TestInfo_8fbc1) -> Self { Self { __i_: __x } }
}

impl __Cr___wrap_iter_shared_ptr_TestInfo_ptr_1af21 {
    #[inline]
    pub unsafe fn new(__x: *mut __Cr_shared_ptr_TestInfo_acf37) -> Self { Self { __i_: __x } }
}

impl __Cr___wrap_iter_shared_ptr_TestInfo_ptr_9b143 {
    #[inline]
    pub unsafe fn new(__x: *mut __Cr_shared_ptr_TestInfo_e733f) -> Self { Self { __i_: __x } }
}

impl __Cr___wrap_iter_shared_ptr_TestInfo_ptr_b2dca {
    #[inline]
    pub unsafe fn new(__x: *mut __Cr_shared_ptr_TestInfo_906d9) -> Self { Self { __i_: __x } }
}

impl __Cr___wrap_iter_shared_ptr_TestInfo_ptr_e1b35 {
    #[inline]
    pub unsafe fn new(__x: *mut __Cr_shared_ptr_TestInfo_36875) -> Self { Self { __i_: __x } }
}

impl __Cr___wrap_iter_shared_ptr_TestInfo_ptr_2953e {
    #[inline]
    pub unsafe fn new(__x: *mut __Cr_shared_ptr_TestInfo_ac99e) -> Self { Self { __i_: __x } }
}

impl __Cr___wrap_iter_shared_ptr_TestInfo_ptr_96b7d {
    #[inline]
    pub unsafe fn new(__x: *mut __Cr_shared_ptr_TestInfo_d00de) -> Self { Self { __i_: __x } }
}

impl __Cr___wrap_iter_shared_ptr_TestInfo_ptr_f431a {
    #[inline]
    pub unsafe fn new(__x: *mut __Cr_shared_ptr_TestInfo_03b8b) -> Self { Self { __i_: __x } }
}

impl __Cr___wrap_iter_shared_ptr_TestInfo_ptr_cf452 {
    #[inline]
    pub unsafe fn new(__x: *mut __Cr_shared_ptr_TestInfo_f29e3) -> Self { Self { __i_: __x } }
}

impl __Cr___wrap_iter_shared_ptr_TestInfo_ptr_b0969 {
    #[inline]
    pub unsafe fn new(__x: *mut __Cr_shared_ptr_TestInfo_01db1) -> Self { Self { __i_: __x } }
}

impl __Cr___wrap_iter_shared_ptr_TestInfo_ptr_7a650 {
    #[inline]
    pub unsafe fn new(__x: *mut __Cr_shared_ptr_TestInfo_26190) -> Self { Self { __i_: __x } }
}

impl __Cr___wrap_iter_shared_ptr_TestInfo_ptr_a2ef0 {
    #[inline]
    pub unsafe fn new(__x: *mut __Cr_shared_ptr_TestInfo_99cfa) -> Self { Self { __i_: __x } }
}

impl __Cr___wrap_iter_shared_ptr_TestInfo_ptr_f2f5e {
    #[inline]
    pub unsafe fn new(__x: *mut __Cr_shared_ptr_TestInfo_9a36f) -> Self { Self { __i_: __x } }
}

impl __Cr___wrap_iter_shared_ptr_TestInfo_ptr_bf8c1 {
    #[inline]
    pub unsafe fn new(__x: *mut __Cr_shared_ptr_TestInfo_89a4d) -> Self { Self { __i_: __x } }
}

impl __Cr___wrap_iter_shared_ptr_TestInfo_ptr_cf4f8 {
    #[inline]
    pub unsafe fn new(__x: *mut __Cr_shared_ptr_TestInfo_22a01) -> Self { Self { __i_: __x } }
}

impl __Cr___wrap_iter_shared_ptr_TestInfo_ptr_d60ee {
    #[inline]
    pub unsafe fn new(__x: *mut __Cr_shared_ptr_TestInfo_b693c) -> Self { Self { __i_: __x } }
}

impl __Cr___wrap_iter_shared_ptr_TestInfo_ptr_64e90 {
    #[inline]
    pub unsafe fn new(__x: *mut __Cr_shared_ptr_TestInfo_42626) -> Self { Self { __i_: __x } }
}

impl __Cr___wrap_iter_shared_ptr_TestInfo_ptr_6e7be {
    #[inline]
    pub unsafe fn new(__x: *mut __Cr_shared_ptr_TestInfo_4a05c) -> Self { Self { __i_: __x } }
}

impl __Cr___wrap_iter_shared_ptr_TestInfo_ptr_6ab0d {
    #[inline]
    pub unsafe fn new(__x: *mut __Cr_shared_ptr_TestInfo_012c5) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_tuple_bool_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut tuple_bool) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_tuple_i8_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut tuple_i8) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_tuple_f64_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut tuple_f64) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_b16c {
    #[inline]
    pub unsafe fn new(__x: *mut tuple_CopyableAny_7dda) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_da8b {
    #[inline]
    pub unsafe fn new(__x: *mut tuple_CopyableAny_aefe) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_94c8 {
    #[inline]
    pub unsafe fn new(__x: *mut tuple_CopyableAny_CopyableAny) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_tuple_CopyableAny_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut tuple_CopyableAny) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_9752 {
    #[inline]
    pub unsafe fn new(__x: *mut tuple_b38f) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_e82e {
    #[inline]
    pub unsafe fn new(__x: *mut tuple_1705) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_0169 {
    #[inline]
    pub unsafe fn new(__x: *mut tuple_c20e) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_2f46 {
    #[inline]
    pub unsafe fn new(__x: *mut tuple_5abf) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_1967 {
    #[inline]
    pub unsafe fn new(__x: *mut tuple_8723) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_281d {
    #[inline]
    pub unsafe fn new(__x: *mut tuple_59c5) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_8b75 {
    #[inline]
    pub unsafe fn new(__x: *mut tuple_cefd) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_e8df {
    #[inline]
    pub unsafe fn new(__x: *mut tuple_225c) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_48d7 {
    #[inline]
    pub unsafe fn new(__x: *mut tuple_292b) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_76ea {
    #[inline]
    pub unsafe fn new(__x: *mut tuple_ElementOfImplCorpusType_u8) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_b852 {
    #[inline]
    pub unsafe fn new(__x: *mut tuple_ElementOfImplCorpusType) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_f381 {
    #[inline]
    pub unsafe fn new(__x: *mut tuple_ASTNode_CopyableAny_CopyableAny) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_tuple_i32_i32_tuple_i32_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut tuple_i32_i32_tuple_i32) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_tuple_i32_i32_vector_u8_bool_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut tuple_i32_i32_vector_u8_bool) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_tuple_i32_i32_vector_u8_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut tuple_i32_i32_vector_u8) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_tuple_i32_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut tuple_i32) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_tuple_array_i32_4_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut tuple_array_i32_4) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_tuple_list_CopyableAny_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut tuple_list_CopyableAny) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_tuple_list_i32_list_i32_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut tuple_list_i32_list_i32) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_9c8a {
    #[inline]
    pub unsafe fn new(__x: *mut tuple_fff1) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_e5f9 {
    #[inline]
    pub unsafe fn new(__x: *mut tuple_list_tuple_string_CopyableAny) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_a835 {
    #[inline]
    pub unsafe fn new(__x: *mut tuple_4b37) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_73aa {
    #[inline]
    pub unsafe fn new(__x: *mut tuple_7018) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_dc43 {
    #[inline]
    pub unsafe fn new(__x: *mut tuple_a178) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_41c4 {
    #[inline]
    pub unsafe fn new(__x: *mut tuple_5bd2) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_7556 {
    #[inline]
    pub unsafe fn new(__x: *mut tuple_44cc) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_tuple_string_CopyableAny_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut tuple_string_CopyableAny) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_tuple_string_string_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut tuple_string_string) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_tuple_string_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut tuple_string) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_26d2 {
    #[inline]
    pub unsafe fn new(__x: *mut tuple_8356) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_tuple_tuple_CopyableAny_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut tuple_tuple_CopyableAny) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_cd6c {
    #[inline]
    pub unsafe fn new(__x: *mut tuple_tuple_ElementOfImplCorpusType) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_8e55 {
    #[inline]
    pub unsafe fn new(__x: *mut tuple_59d1) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_cd6d {
    #[inline]
    pub unsafe fn new(__x: *mut tuple_07ea) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_c148 {
    #[inline]
    pub unsafe fn new(__x: *mut tuple_e895) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_bea1 {
    #[inline]
    pub unsafe fn new(__x: *mut tuple_7caf) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_e26b {
    #[inline]
    pub unsafe fn new(__x: *mut tuple_8365) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_dd9d {
    #[inline]
    pub unsafe fn new(__x: *mut tuple_d73d) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_3035 {
    #[inline]
    pub unsafe fn new(__x: *mut tuple_f893) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_tuple_variant_Flag_Flag_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut tuple_variant_Flag_Flag) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_tuple_vector_i32_i32_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut tuple_vector_i32_i32) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_8410 {
    #[inline]
    pub unsafe fn new(__x: *mut tuple_u8_ElementOfImplCorpusType) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_tuple_u32_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut tuple_u32) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_unique_ptr_MutexTestThread_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut unique_ptr_MutexTestThread) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_unique_ptr_CustomSpaceBase_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut unique_ptr_CustomSpaceBase) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_unique_ptr_u8_array_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut unique_ptr_u8_array) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_unique_ptr_u32_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut unique_ptr_u32) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_unique_ptr_DeserializeThread_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut unique_ptr_DeserializeThread) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_unique_ptr_MergeThread_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut unique_ptr_MergeThread) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_unique_ptr_CachedData_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut unique_ptr_CachedData) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_3bd0 {
    #[inline]
    pub unsafe fn new(__x: *mut unique_ptr_ConsumeCodeCacheTask) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_b68e {
    #[inline]
    pub unsafe fn new(__x: *mut unique_ptr_ConcurrentAllocationThread) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_24bc {
    #[inline]
    pub unsafe fn new(__x: *mut unique_ptr_IdentityMapOnClientThread) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_f630 {
    #[inline]
    pub unsafe fn new(__x: *mut unique_ptr_InfiniteLooperThread) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_9225 {
    #[inline]
    pub unsafe fn new(__x: *mut unique_ptr_9903) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_3a81 {
    #[inline]
    pub unsafe fn new(__x: *mut unique_ptr_SharedFixedArrayAllocationThread) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_47fc {
    #[inline]
    pub unsafe fn new(__x: *mut unique_ptr_c5fa) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_4cf5 {
    #[inline]
    pub unsafe fn new(__x: *mut unique_ptr_SharedMapSpaceAllocationThread) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_d2b7 {
    #[inline]
    pub unsafe fn new(__x: *mut unique_ptr_SharedOldSpaceAllocationThread) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_8fe3 {
    #[inline]
    pub unsafe fn new(__x: *mut unique_ptr_6b6d) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_10e6 {
    #[inline]
    pub unsafe fn new(__x: *mut unique_ptr_c1d7) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_f56c {
    #[inline]
    pub unsafe fn new(__x: *mut unique_ptr_b3bc) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_8c07 {
    #[inline]
    pub unsafe fn new(__x: *mut unique_ptr_IsolateAllocatingThread) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_a53a {
    #[inline]
    pub unsafe fn new(__x: *mut variant_i8_ElementOfImplCorpusType) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_0111 {
    #[inline]
    pub unsafe fn new(__x: *mut variant_CopyableAny_dc04) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_3c6c {
    #[inline]
    pub unsafe fn new(__x: *mut variant_CopyableAny_f486) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_0446 {
    #[inline]
    pub unsafe fn new(__x: *mut variant_ede0) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_c357 {
    #[inline]
    pub unsafe fn new(__x: *mut variant_ElementOfImplCorpusType_i32) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_8dd2 {
    #[inline]
    pub unsafe fn new(__x: *mut variant_d3fa) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_5fe8 {
    #[inline]
    pub unsafe fn new(__x: *mut variant_e1d0) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_5034 {
    #[inline]
    pub unsafe fn new(__x: *mut variant_ElementOfImplCorpusType_u32) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_4667 {
    #[inline]
    pub unsafe fn new(__x: *mut variant_09ab) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_3646 {
    #[inline]
    pub unsafe fn new(__x: *mut variant_00fe) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_ec55 {
    #[inline]
    pub unsafe fn new(__x: *mut variant_37e9) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_4c2c {
    #[inline]
    pub unsafe fn new(__x: *mut variant_1f78) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_variant_Flag_Flag_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut variant_Flag_Flag) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_vector_Edge_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut vector_Edge) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_vector_u16_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut __Cr_vector_u16_afb8d) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_Matcher_i32_ref_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut Matcher_i32_ref) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_484d {
    #[inline]
    pub unsafe fn new(__x: *mut Matcher_f37d) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_Matcher_string_ref_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut Matcher_string_ref) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_Matcher_u8_ref_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut Matcher_u8_ref) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_Matcher_u32_ref_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut Matcher_u32_ref) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_Matcher_u16_ref_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut Matcher_u16_ref) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_Matcher_TryAbortResult_ref_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut Matcher_TryAbortResult_ref) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_Matcher_BasicBlock_ptr_ref_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut Matcher_BasicBlock_ptr_ref) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_Matcher_Node_ptr_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut Matcher_Node_ptr) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_Matcher_Node_ptr_ref_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut Matcher_Node_ptr_ref) -> Self { Self { __i_: __x } }
}

impl __Cr___wrap_iter_InstantiationInfo_ptr_df1ff {
    #[inline]
    pub unsafe fn new(__x: *mut ParameterizedTestSuiteInfo_RandomNumberGeneratorTest_InstantiationInfo) -> Self {
        Self { __i_: __x }
    }
}

impl __Cr___wrap_iter_InstantiationInfo_ptr_2669f {
    #[inline]
    pub unsafe fn new(__x: *mut ParameterizedTestSuiteInfo_d072_InstantiationInfo) -> Self { Self { __i_: __x } }
}

impl __Cr___wrap_iter_InstantiationInfo_ptr_dacfd {
    #[inline]
    pub unsafe fn new(__x: *mut ParameterizedTestSuiteInfo_ExperimentalFlagImplicationTest_InstantiationInfo) -> Self {
        Self { __i_: __x }
    }
}

impl __Cr___wrap_iter_InstantiationInfo_ptr_5dc8e {
    #[inline]
    pub unsafe fn new(__x: *mut ParameterizedTestSuiteInfo_MicrotaskQueueTest_InstantiationInfo) -> Self {
        Self { __i_: __x }
    }
}

impl __Cr___wrap_iter_InstantiationInfo_ptr_286b4 {
    #[inline]
    pub unsafe fn new(__x: *mut ParameterizedTestSuiteInfo_SlotConstraintTest_InstantiationInfo) -> Self {
        Self { __i_: __x }
    }
}

impl __Cr___wrap_iter_InstantiationInfo_ptr_6aa2a {
    #[inline]
    pub unsafe fn new(__x: *mut ParameterizedTestSuiteInfo_CommonSharedOperatorTest_InstantiationInfo) -> Self {
        Self { __i_: __x }
    }
}

impl __Cr___wrap_iter_InstantiationInfo_ptr_1be35 {
    #[inline]
    pub unsafe fn new(__x: *mut ParameterizedTestSuiteInfo_JSSharedOperatorTest_InstantiationInfo) -> Self {
        Self { __i_: __x }
    }
}

impl __Cr___wrap_iter_InstantiationInfo_ptr_cb708 {
    #[inline]
    pub unsafe fn new(__x: *mut ParameterizedTestSuiteInfo_MachineLoadOperatorTest_InstantiationInfo) -> Self {
        Self { __i_: __x }
    }
}

impl __Cr___wrap_iter_InstantiationInfo_ptr_627e3 {
    #[inline]
    pub unsafe fn new(__x: *mut ParameterizedTestSuiteInfo_MachineStoreOperatorTest_InstantiationInfo) -> Self {
        Self { __i_: __x }
    }
}

impl __Cr___wrap_iter_InstantiationInfo_ptr_3abdf {
    #[inline]
    pub unsafe fn new(__x: *mut ParameterizedTestSuiteInfo_9591_InstantiationInfo) -> Self { Self { __i_: __x } }
}

impl __Cr___wrap_iter_InstantiationInfo_ptr_c25cd {
    #[inline]
    pub unsafe fn new(__x: *mut ParameterizedTestSuiteInfo_SimplifiedPureOperatorTest_InstantiationInfo) -> Self {
        Self { __i_: __x }
    }
}

impl __Cr___wrap_iter_InstantiationInfo_ptr_5de56 {
    #[inline]
    pub unsafe fn new(__x: *mut ParameterizedTestSuiteInfo_cc61_InstantiationInfo) -> Self { Self { __i_: __x } }
}

impl __Cr___wrap_iter_InstantiationInfo_ptr_69aef {
    #[inline]
    pub unsafe fn new(__x: *mut ParameterizedTestSuiteInfo_1ec9_InstantiationInfo) -> Self { Self { __i_: __x } }
}

impl __Cr___wrap_iter_InstantiationInfo_ptr_8bcd4 {
    #[inline]
    pub unsafe fn new(__x: *mut ParameterizedTestSuiteInfo_f291_InstantiationInfo) -> Self { Self { __i_: __x } }
}

impl __Cr___wrap_iter_InstantiationInfo_ptr_560eb {
    #[inline]
    pub unsafe fn new(__x: *mut ParameterizedTestSuiteInfo_d5b8_InstantiationInfo) -> Self { Self { __i_: __x } }
}

impl __Cr___wrap_iter_InstantiationInfo_ptr_54c88 {
    #[inline]
    pub unsafe fn new(__x: *mut ParameterizedTestSuiteInfo_e542_InstantiationInfo) -> Self { Self { __i_: __x } }
}

impl __Cr___wrap_iter_InstantiationInfo_ptr_f7128 {
    #[inline]
    pub unsafe fn new(__x: *mut ParameterizedTestSuiteInfo_6b70_InstantiationInfo) -> Self { Self { __i_: __x } }
}

impl __Cr___wrap_iter_InstantiationInfo_ptr_7d9fa {
    #[inline]
    pub unsafe fn new(__x: *mut ParameterizedTestSuiteInfo_a031_InstantiationInfo) -> Self { Self { __i_: __x } }
}

impl __Cr___wrap_iter_InstantiationInfo_ptr_90fb5 {
    #[inline]
    pub unsafe fn new(__x: *mut ParameterizedTestSuiteInfo_35d5_InstantiationInfo) -> Self { Self { __i_: __x } }
}

impl __Cr___wrap_iter_InstantiationInfo_ptr_89cd5 {
    #[inline]
    pub unsafe fn new(__x: *mut ParameterizedTestSuiteInfo_86e2_InstantiationInfo) -> Self { Self { __i_: __x } }
}

impl __Cr___wrap_iter_InstantiationInfo_ptr_53b05 {
    #[inline]
    pub unsafe fn new(__x: *mut ParameterizedTestSuiteInfo_ab71_InstantiationInfo) -> Self { Self { __i_: __x } }
}

impl __Cr___wrap_iter_InstantiationInfo_ptr_082b7 {
    #[inline]
    pub unsafe fn new(__x: *mut ParameterizedTestSuiteInfo_6818_InstantiationInfo) -> Self { Self { __i_: __x } }
}

impl __Cr___wrap_iter_InstantiationInfo_ptr_8f9b9 {
    #[inline]
    pub unsafe fn new(__x: *mut ParameterizedTestSuiteInfo_ee71_InstantiationInfo) -> Self { Self { __i_: __x } }
}

impl __Cr___wrap_iter_InstantiationInfo_ptr_51a40 {
    #[inline]
    pub unsafe fn new(__x: *mut ParameterizedTestSuiteInfo_BytecodeGeneratorTest_InstantiationInfo) -> Self {
        Self { __i_: __x }
    }
}

impl __Cr___wrap_iter_InstantiationInfo_ptr_4d138 {
    #[inline]
    pub unsafe fn new(__x: *mut ParameterizedTestSuiteInfo_SourcePositionTest_InstantiationInfo) -> Self {
        Self { __i_: __x }
    }
}

impl __Cr___wrap_iter_InstantiationInfo_ptr_2c9af {
    #[inline]
    pub unsafe fn new(__x: *mut ParameterizedTestSuiteInfo_9090_InstantiationInfo) -> Self { Self { __i_: __x } }
}

impl __Cr___wrap_iter_InstantiationInfo_ptr_377b9 {
    #[inline]
    pub unsafe fn new(__x: *mut ParameterizedTestSuiteInfo_e22d_InstantiationInfo) -> Self { Self { __i_: __x } }
}

impl __Cr___wrap_iter_InstantiationInfo_ptr_b5c60 {
    #[inline]
    pub unsafe fn new(__x: *mut ParameterizedTestSuiteInfo_8d2e_InstantiationInfo) -> Self { Self { __i_: __x } }
}

impl __Cr___wrap_iter_InstantiationInfo_ptr_fcdda {
    #[inline]
    pub unsafe fn new(__x: *mut ParameterizedTestSuiteInfo_03b1_InstantiationInfo) -> Self { Self { __i_: __x } }
}

impl __Cr___wrap_iter_InstantiationInfo_ptr_5e0aa {
    #[inline]
    pub unsafe fn new(__x: *mut ParameterizedTestSuiteInfo_FunctionBodyDecoderTestTable64_InstantiationInfo) -> Self {
        Self { __i_: __x }
    }
}

impl __Cr___wrap_iter_InstantiationInfo_ptr_28d79 {
    #[inline]
    pub unsafe fn new(__x: *mut ParameterizedTestSuiteInfo_b4c7_InstantiationInfo) -> Self { Self { __i_: __x } }
}

impl __Cr___wrap_iter_InstantiationInfo_ptr_88cbd {
    #[inline]
    pub unsafe fn new(__x: *mut ParameterizedTestSuiteInfo_TrapHandlerTest_InstantiationInfo) -> Self {
        Self { __i_: __x }
    }
}

impl __Cr___wrap_iter_InstantiationInfo_ptr_acd2c {
    #[inline]
    pub unsafe fn new(__x: *mut ParameterizedTestSuiteInfo_WasmUseCounterTest_InstantiationInfo) -> Self {
        Self { __i_: __x }
    }
}

impl __wrap_iter_u64_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut u64) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_DriverActionSpec_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut DriverActionSpec) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_EdgeSpec_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut EdgeSpec) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_SourceModuleSpec_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut SourceModuleSpec) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_StmtSpec_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut StmtSpec) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_SyntheticModuleKind_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut SyntheticModuleKind) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_Global_Module_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut Global_Module) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_Isolate_ptr_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut *mut Isolate) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_Local_String__ptr {
    #[inline]
    pub unsafe fn new(__x: *mut Local_String_) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_TracedReference_Object_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut TracedReference_Object) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_NonTrivial_i32_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut NonTrivial_i32) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_Location_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut Location) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_ScopeType_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut ScopeIterator_ScopeType) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_GCEpilogue_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut GCEpilogue) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_ObjectRequest_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut InnerPointerResolutionTest_ObjectRequest) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_SnapshotScopeId_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut SnapshotScopeId) -> Self { Self { __i_: __x } }
}

impl __Cr___wrap_iter_SnapshotSourceScopeData_ptr_ptr_fed9f {
    #[inline]
    pub unsafe fn new(__x: *mut *mut SnapshotSourceScopeData) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_SnapshotSourceScopeData_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut SnapshotSourceScopeData) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_TracedReferenceWrapper_ptr_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut *mut TracedReferenceWrapper) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_VariableDefinition_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut VariableDefinition) -> Self { Self { __i_: __x } }
}

impl __Cr___wrap_iter_Chunk_ptr_347b5 {
    #[inline]
    pub unsafe fn new(__x: *mut Collector_i32_Chunk) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_4bca {
    #[inline]
    pub unsafe fn new(__x: *mut DirectHandleUnchecked_HeapNumber) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_1fd2 {
    #[inline]
    pub unsafe fn new(__x: *mut DirectHandleUnchecked_JSObject) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_FeedbackSlot_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut FeedbackSlot) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_Handle_FixedArray_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut Handle_FixedArray) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_Handle_HeapNumber_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut Handle_HeapNumber) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_Handle_JSArray_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut Handle_JSArray) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_Handle_Map_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut Handle_Map) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_Handle_String__ptr {
    #[inline]
    pub unsafe fn new(__x: *mut Handle_String_) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_Handle_WasmExportedFunction_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut Handle_WasmExportedFunction) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_ParkedThread_ptr_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut *mut ParkedThread) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_PositionTableEntry_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut PositionTableEntry) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_PropertyDetails_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut PropertyDetails) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_Register_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut Register) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_RunningThread_ptr_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut *mut RunningThread) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_Segment_ptr_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut *mut Segment) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_SegmentBase_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut SegmentedTableBase_SegmentBase) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_Tagged_FixedArray_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut Tagged_FixedArray) -> Self { Self { __i_: __x } }
}

impl __Cr___wrap_iter_Value_ptr_4a788 {
    #[inline]
    pub unsafe fn new(__x: *mut Token_Value) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_WasmCodePointer_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut WasmCodePointer) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_XMMRegister_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut XMMRegister) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_AllocatedOperand_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut AllocatedOperand) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_ConstantOperand_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut ConstantOperand) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_FeedbackSource_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut FeedbackSource) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_InstructionOperand_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut InstructionOperand) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_BlockCompletion_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut InstructionSequenceTest_BlockCompletion) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_LoopData_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut InstructionSequenceTest_LoopData) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_PersistentMap_i32_i32_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut PersistentMap_i32_i32) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_Type_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut Type) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_Block_ptr_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut *mut crate::src::compiler::turboshaft::graph::Block) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_Kind_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut Simd128UnaryOp_Kind) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_RegisterTransfer_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut BytecodeRegisterOptimizerTest_RegisterTransfer) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_GoldenCase_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut GoldenCase) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_StackEntry_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut HAMT_i32_i32_Iterator__StackEntry) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_Flag_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut Flag) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_Node_ptr_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut *mut Node) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_InternalFieldData_ptr_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut *mut InternalFieldData) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_OneByteResource_ptr_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut *mut OneByteResource) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_TwoByteResource_ptr_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut *mut TwoByteResource) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_TorqueMessage_ptr {
    #[inline]
    pub unsafe fn __Cr_new_TorqueMessage_ptr_98a10(__x: *mut TorqueMessage) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_DebugSideTableEntry_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut DebugSideTableEntry) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_FuzzBinopOp_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut FuzzBinopOp) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_GenericKind_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut GenericKind) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_RefTypeKind_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut RefTypeKind) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_WasmOpcode_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut WasmOpcode) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_WasmValue_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut WasmValue) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_FieldType_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut FieldType) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_Module_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut Module) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_RecursionGroup_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut RecursionGroup) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_SubType_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut SubType) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_ValType_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut ValType) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_WasmModuleCompiled_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut WasmModuleCompiled) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_WasmModuleDecoded_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut WasmModuleDecoded) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_WasmModuleInstantiated_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut WasmModuleInstantiated) -> Self { Self { __i_: __x } }
}

impl __Cr___wrap_iter_const_void_ptr_ptr_c9163 {
    #[inline]
    pub unsafe fn new(__x: *const *mut rt::c_void) -> Self { Self { __i_: __x } }
}

#[inline]
pub unsafe fn op_eq___wrap_iter_i64_ptr_ref(p1: __wrap_iter_i64_ptr, p2: __wrap_iter_i64_ptr) -> bool {
    p1.__i_ == p2.__i_
}

#[inline]
pub unsafe fn op_eq___wrap_iter_const_AddressType_ptr_ref(
    p1: __wrap_iter_const_AddressType_ptr,
    p2: __wrap_iter_const_AddressType_ptr,
) -> bool {
    p1.__i_ == p2.__i_
}

#[inline]
pub unsafe fn op_eq___wrap_iter_Handle_HeapNumber_ptr_ref(
    p1: __wrap_iter_Handle_HeapNumber_ptr,
    p2: __wrap_iter_Handle_HeapNumber_ptr,
) -> bool {
    p1.__i_ == p2.__i_
}

#[inline]
pub unsafe fn __Cr_op_eq___wrap_iter_const_SharedOperator_ptr_ref___wrap_36c09(
    p1: __Cr___wrap_iter_const_SharedOperator_ptr_82e33,
    p2: __Cr___wrap_iter_const_SharedOperator_ptr_82e33,
) -> bool {
    p1.__i_ == p2.__i_
}

#[inline]
pub unsafe fn op_eq___wrap_iter_Matcher_string_ref_ptr_ref(
    p1: __wrap_iter_Matcher_string_ref_ptr,
    p2: __wrap_iter_Matcher_string_ref_ptr,
) -> bool {
    p1.__i_ == p2.__i_
}

#[inline]
pub unsafe fn op_eq___wrap_iter_const_ShuffleWithZeroInput_ptr_ref(
    p1: __wrap_iter_const_ShuffleWithZeroInput_ptr,
    p2: __wrap_iter_const_ShuffleWithZeroInput_ptr,
) -> bool {
    p1.__i_ == p2.__i_
}

#[inline]
pub unsafe fn op_eq___wrap_iter_Matcher_u32_ref_ptr_ref(
    p1: __wrap_iter_Matcher_u32_ref_ptr,
    p2: __wrap_iter_Matcher_u32_ref_ptr,
) -> bool {
    p1.__i_ == p2.__i_
}

#[inline]
pub unsafe fn op_eq___wrap_iter_const_SubType_ptr_ref(
    p1: __wrap_iter_const_SubType_ptr,
    p2: __wrap_iter_const_SubType_ptr,
) -> bool {
    p1.__i_ == p2.__i_
}

#[inline]
pub unsafe fn op_eq___wrap_iter_i16_ptr_ref(p1: __wrap_iter_i16_ptr, p2: __wrap_iter_i16_ptr) -> bool {
    p1.__i_ == p2.__i_
}

#[inline]
pub unsafe fn op_eq___wrap_iter_const_TrapHandlerStyle_ptr_ref(
    p1: __wrap_iter_const_TrapHandlerStyle_ptr,
    p2: __wrap_iter_const_TrapHandlerStyle_ptr,
) -> bool {
    p1.__i_ == p2.__i_
}

#[inline]
pub unsafe fn op_eq___wrap_iter_const_Block_ptr_ref(
    p1: __wrap_iter_const_Block_ptr,
    p2: __wrap_iter_const_Block_ptr,
) -> bool {
    p1.__i_ == p2.__i_
}

#[inline]
pub unsafe fn op_eq___wrap_iter_const_Edge_ptr_ref(
    p1: __wrap_iter_const_Edge_ptr,
    p2: __wrap_iter_const_Edge_ptr,
) -> bool {
    p1.__i_ == p2.__i_
}

#[inline]
pub unsafe fn op_eq___wrap_iter_const_SwizzleConstants_ptr_ref(
    p1: __wrap_iter_const_SwizzleConstants_ptr,
    p2: __wrap_iter_const_SwizzleConstants_ptr,
) -> bool {
    p1.__i_ == p2.__i_
}

#[inline]
pub unsafe fn op_eq___wrap_iter_const_OverflowBinopOp_ptr_ref(
    p1: __wrap_iter_const_OverflowBinopOp_ptr,
    p2: __wrap_iter_const_OverflowBinopOp_ptr,
) -> bool {
    p1.__i_ == p2.__i_
}

#[inline]
pub unsafe fn op_eq___wrap_iter_const_AddOrSub128_ptr_ref(
    p1: __wrap_iter_const_AddOrSub128_ptr,
    p2: __wrap_iter_const_AddOrSub128_ptr,
) -> bool {
    p1.__i_ == p2.__i_
}

#[inline]
pub unsafe fn op_eq___wrap_iter_DirectHandleUnchecked_Object_ptr_ref(
    p1: __wrap_iter_DirectHandleUnchecked_Object_ptr,
    p2: __wrap_iter_DirectHandleUnchecked_Object_ptr,
) -> bool {
    p1.__i_ == p2.__i_
}

#[inline]
pub unsafe fn op_eq___wrap_iter_Handle_FixedArray_ptr_ref(
    p1: __wrap_iter_Handle_FixedArray_ptr,
    p2: __wrap_iter_Handle_FixedArray_ptr,
) -> bool {
    p1.__i_ == p2.__i_
}

#[inline]
pub unsafe fn op_eq___wrap_iter_const_Value_ptr_ref(
    p1: __wrap_iter_const_Value_ptr,
    p2: __wrap_iter_const_Value_ptr,
) -> bool {
    p1.__i_ == p2.__i_
}

#[inline]
pub unsafe fn op_eq___wrap_iter_Matcher_Node_ptr_ref_ptr_ref(
    p1: __wrap_iter_Matcher_Node_ptr_ref_ptr,
    p2: __wrap_iter_Matcher_Node_ptr_ref_ptr,
) -> bool {
    p1.__i_ == p2.__i_
}

#[inline]
pub unsafe fn op_eq___wrap_iter_const_ValType_ptr_ref(
    p1: __wrap_iter_const_ValType_ptr,
    p2: __wrap_iter_const_ValType_ptr,
) -> bool {
    p1.__i_ == p2.__i_
}

#[inline]
pub unsafe fn op_eq___wrap_iter_const_path_ptr_ref(
    p1: __wrap_iter_const_path_ptr,
    p2: __wrap_iter_const_path_ptr,
) -> bool {
    p1.__i_ == p2.__i_
}

#[inline]
pub unsafe fn op_eq___wrap_iter_Matcher_BasicBlock_ptr_ref_ptr_ref(
    p1: __wrap_iter_Matcher_BasicBlock_ptr_ref_ptr,
    p2: __wrap_iter_Matcher_BasicBlock_ptr_ref_ptr,
) -> bool {
    p1.__i_ == p2.__i_
}

#[inline]
pub unsafe fn op_eq(p1: __wrap_iter_36f7, p2: __wrap_iter_36f7) -> bool { p1.__i_ == p2.__i_ }

#[inline]
pub unsafe fn op_eq___wrap_iter_StateTransition_ptr_ref(
    p1: __wrap_iter_StateTransition_ptr,
    p2: __wrap_iter_StateTransition_ptr,
) -> bool {
    p1.__i_ == p2.__i_
}

#[inline]
pub unsafe fn op_eq___wrap_iter_const_Handle_FixedArray_ptr_ref(
    p1: __wrap_iter_const_Handle_FixedArray_ptr,
    p2: __wrap_iter_const_Handle_FixedArray_ptr,
) -> bool {
    p1.__i_ == p2.__i_
}

#[inline]
pub unsafe fn op_eq___wrap_iter_const_HeapBase_ptr_ptr_ref(
    p1: __wrap_iter_const_HeapBase_ptr_ptr,
    p2: __wrap_iter_const_HeapBase_ptr_ptr,
) -> bool {
    p1.__i_ == p2.__i_
}

#[inline]
pub unsafe fn op_eq___wrap_iter_Matcher_u8_ref_ptr_ref(
    p1: __wrap_iter_Matcher_u8_ref_ptr,
    p2: __wrap_iter_Matcher_u8_ref_ptr,
) -> bool {
    p1.__i_ == p2.__i_
}

#[inline]
pub unsafe fn op_eq___wrap_iter_const_NonTrivial_i32_ptr_ref(
    p1: __wrap_iter_const_NonTrivial_i32_ptr,
    p2: __wrap_iter_const_NonTrivial_i32_ptr,
) -> bool {
    p1.__i_ == p2.__i_
}

#[inline]
pub unsafe fn op_eq___wrap_iter_pair_vector_i32_vector_i32_ptr_ref(
    p1: __wrap_iter_pair_vector_i32_vector_i32_ptr,
    p2: __wrap_iter_pair_vector_i32_vector_i32_ptr,
) -> bool {
    p1.__i_ == p2.__i_
}

#[inline]
pub unsafe fn op_eq___wrap_iter_const_CompileType_ptr_ref(
    p1: __wrap_iter_const_CompileType_ptr,
    p2: __wrap_iter_const_CompileType_ptr,
) -> bool {
    p1.__i_ == p2.__i_
}

#[inline]
pub unsafe fn op_eq___wrap_iter_const_ParameterType_ptr_ref(
    p1: __wrap_iter_const_ParameterType_ptr,
    p2: __wrap_iter_const_ParameterType_ptr,
) -> bool {
    p1.__i_ == p2.__i_
}

#[inline]
pub unsafe fn op_eq___wrap_iter_const_ArchShuffle_ptr_ref(
    p1: __wrap_iter_const_ArchShuffle_ptr,
    p2: __wrap_iter_const_ArchShuffle_ptr,
) -> bool {
    p1.__i_ == p2.__i_
}

#[inline]
pub unsafe fn op_eq___wrap_iter_const_ElementAccess_ptr_ref(
    p1: __wrap_iter_const_ElementAccess_ptr,
    p2: __wrap_iter_const_ElementAccess_ptr,
) -> bool {
    p1.__i_ == p2.__i_
}

#[inline]
pub unsafe fn op_eq___wrap_iter_const_MemoryAccess_ptr_ref(
    p1: __wrap_iter_const_MemoryAccess_ptr,
    p2: __wrap_iter_const_MemoryAccess_ptr,
) -> bool {
    p1.__i_ == p2.__i_
}

#[inline]
pub unsafe fn op_eq___wrap_iter_const_FieldType_ptr_ref(
    p1: __wrap_iter_const_FieldType_ptr,
    p2: __wrap_iter_const_FieldType_ptr,
) -> bool {
    p1.__i_ == p2.__i_
}

#[inline]
pub unsafe fn op_eq___wrap_iter_3a9f_ref(p1: __wrap_iter_3a9f, p2: __wrap_iter_3a9f) -> bool { p1.__i_ == p2.__i_ }

#[inline]
pub unsafe fn op_eq___wrap_iter_const_SharedFlag_ptr_ref(
    p1: __wrap_iter_const_SharedFlag_ptr,
    p2: __wrap_iter_const_SharedFlag_ptr,
) -> bool {
    p1.__i_ == p2.__i_
}

#[inline]
pub unsafe fn op_eq___wrap_iter_const_MachInst2_ptr_ref(
    p1: __wrap_iter_const_MachInst2_ptr,
    p2: __wrap_iter_const_MachInst2_ptr,
) -> bool {
    p1.__i_ == p2.__i_
}

#[inline]
pub unsafe fn op_eq___wrap_iter_fb81_ref(p1: __wrap_iter_fb81, p2: __wrap_iter_fb81) -> bool { p1.__i_ == p2.__i_ }

#[inline]
pub unsafe fn op_eq___wrap_iter_Splice_ptr_ref(p1: __wrap_iter_Splice_ptr, p2: __wrap_iter_Splice_ptr) -> bool {
    p1.__i_ == p2.__i_
}

#[inline]
pub unsafe fn op_eq___wrap_iter_Block_ptr_ref(p1: __wrap_iter_Block_ptr, p2: __wrap_iter_Block_ptr) -> bool {
    p1.__i_ == p2.__i_
}

#[inline]
pub unsafe fn op_eq___wrap_iter_const_BinaryOperation_ptr_ref(
    p1: __wrap_iter_const_BinaryOperation_ptr,
    p2: __wrap_iter_const_BinaryOperation_ptr,
) -> bool {
    p1.__i_ == p2.__i_
}

#[inline]
pub unsafe fn op_eq___wrap_iter_const_pair_string_ByteSize_ptr_ref(
    p1: __wrap_iter_const_pair_string_ByteSize_ptr,
    p2: __wrap_iter_const_pair_string_ByteSize_ptr,
) -> bool {
    p1.__i_ == p2.__i_
}

#[inline]
pub unsafe fn op_eq___wrap_iter_pair_usize_i32_ptr_ref(
    p1: __wrap_iter_pair_usize_i32_ptr,
    p2: __wrap_iter_pair_usize_i32_ptr,
) -> bool {
    p1.__i_ == p2.__i_
}

#[inline]
pub unsafe fn op_eq___wrap_iter_const_AllocatedOperand_ptr_ref(
    p1: __wrap_iter_const_AllocatedOperand_ptr,
    p2: __wrap_iter_const_AllocatedOperand_ptr,
) -> bool {
    p1.__i_ == p2.__i_
}

#[inline]
pub unsafe fn op_eq___wrap_iter_const_PositionTableEntry_ptr_ref(
    p1: __wrap_iter_const_PositionTableEntry_ptr,
    p2: __wrap_iter_const_PositionTableEntry_ptr,
) -> bool {
    p1.__i_ == p2.__i_
}

#[inline]
pub unsafe fn op_eq___wrap_iter_void_ptr_ptr_ref(
    p1: crate::src::copies::lib::__iterator::wrap_iter::__wrap_iter_void_ptr_ptr,
    p2: crate::src::copies::lib::__iterator::wrap_iter::__wrap_iter_void_ptr_ptr,
) -> bool {
    p1.__i_ == p2.__i_
}

#[inline]
pub unsafe fn op_eq___wrap_iter_const_FlagAndName_ptr_ref(
    p1: __wrap_iter_const_FlagAndName_ptr,
    p2: __wrap_iter_const_FlagAndName_ptr,
) -> bool {
    p1.__i_ == p2.__i_
}

#[inline]
pub unsafe fn op_eq___wrap_iter_const_Nullability_ptr_ref(
    p1: __wrap_iter_const_Nullability_ptr,
    p2: __wrap_iter_const_Nullability_ptr,
) -> bool {
    p1.__i_ == p2.__i_
}

#[inline]
pub unsafe fn op_eq___wrap_iter_85cb_ref(p1: __wrap_iter_85cb, p2: __wrap_iter_85cb) -> bool { p1.__i_ == p2.__i_ }

#[inline]
pub unsafe fn op_eq___wrap_iter_7f91_ref(p1: __wrap_iter_7f91, p2: __wrap_iter_7f91) -> bool { p1.__i_ == p2.__i_ }

#[inline]
pub unsafe fn op_eq___wrap_iter_const_void_ptr_ptr_ref(
    p1: __Cr___wrap_iter_const_void_ptr_ptr_7ee15,
    p2: __Cr___wrap_iter_const_void_ptr_ptr_7ee15,
) -> bool {
    p1.__i_ == p2.__i_
}

#[inline]
pub unsafe fn op_eq___wrap_iter_9b36_ref(p1: __wrap_iter_9b36, p2: __wrap_iter_9b36) -> bool { p1.__i_ == p2.__i_ }

#[inline]
pub unsafe fn op_eq___wrap_iter_const_i64_ptr_ref(
    p1: __wrap_iter_const_i64_ptr,
    p2: __wrap_iter_const_i64_ptr,
) -> bool {
    p1.__i_ == p2.__i_
}

#[inline]
pub unsafe fn op_eq___wrap_iter_37a1_ref(p1: __wrap_iter_37a1, p2: __wrap_iter_37a1) -> bool { p1.__i_ == p2.__i_ }

#[inline]
pub unsafe fn op_eq___wrap_iter_const_DefaultExportKind_ptr_ref(
    p1: __wrap_iter_const_DefaultExportKind_ptr,
    p2: __wrap_iter_const_DefaultExportKind_ptr,
) -> bool {
    p1.__i_ == p2.__i_
}

#[inline]
pub unsafe fn op_eq___wrap_iter_const_TestCaseData_ptr_ref(
    p1: __wrap_iter_const_TestCaseData_ptr,
    p2: __wrap_iter_const_TestCaseData_ptr,
) -> bool {
    p1.__i_ == p2.__i_
}

#[inline]
pub unsafe fn op_eq___wrap_iter_const_MachineRepresentation_ptr_ref(
    p1: __wrap_iter_const_MachineRepresentation_ptr,
    p2: __wrap_iter_const_MachineRepresentation_ptr,
) -> bool {
    p1.__i_ == p2.__i_
}

#[inline]
pub unsafe fn __Cr_op_eq___wrap_iter_const_SharedOperator_ptr_ref___wrap_968f8(
    p1: __Cr___wrap_iter_const_SharedOperator_ptr_ac792,
    p2: __Cr___wrap_iter_const_SharedOperator_ptr_ac792,
) -> bool {
    p1.__i_ == p2.__i_
}

#[inline]
pub unsafe fn op_eq___wrap_iter_const_BoundedLoop_ptr_ref(
    p1: __wrap_iter_const_BoundedLoop_ptr,
    p2: __wrap_iter_const_BoundedLoop_ptr,
) -> bool {
    p1.__i_ == p2.__i_
}

#[inline]
pub unsafe fn op_eq___wrap_iter_const_PureOperator_ptr_ref(
    p1: __wrap_iter_const_PureOperator_ptr,
    p2: __wrap_iter_const_PureOperator_ptr,
) -> bool {
    p1.__i_ == p2.__i_
}

#[inline]
pub unsafe fn op_eq___wrap_iter_const_isize_ptr_ref(
    p1: __wrap_iter_const_isize_ptr,
    p2: __wrap_iter_const_isize_ptr,
) -> bool {
    p1.__i_ == p2.__i_
}

#[inline]
pub unsafe fn op_eq___wrap_iter_Edge_ptr_ref(p1: __wrap_iter_Edge_ptr, p2: __wrap_iter_Edge_ptr) -> bool {
    p1.__i_ == p2.__i_
}

#[inline]
pub unsafe fn op_eq___wrap_iter_Handle_JSObject_ptr_ref(
    p1: __wrap_iter_Handle_JSObject_ptr,
    p2: __wrap_iter_Handle_JSObject_ptr,
) -> bool {
    p1.__i_ == p2.__i_
}

#[inline]
pub unsafe fn op_eq___wrap_iter_const_ThenSettleKind_ptr_ref(
    p1: __wrap_iter_const_ThenSettleKind_ptr,
    p2: __wrap_iter_const_ThenSettleKind_ptr,
) -> bool {
    p1.__i_ == p2.__i_
}

#[inline]
pub unsafe fn op_eq___wrap_iter_b997_ref(p1: __wrap_iter_b997, p2: __wrap_iter_b997) -> bool { p1.__i_ == p2.__i_ }

#[inline]
pub unsafe fn op_eq___wrap_iter_const_MachineType_ptr_ref(
    p1: __wrap_iter_const_MachineType_ptr,
    p2: __wrap_iter_const_MachineType_ptr,
) -> bool {
    p1.__i_ == p2.__i_
}

#[inline]
pub unsafe fn op_eq___wrap_iter_const_WriteBarrierKind_ptr_ref(
    p1: __wrap_iter_const_WriteBarrierKind_ptr,
    p2: __wrap_iter_const_WriteBarrierKind_ptr,
) -> bool {
    p1.__i_ == p2.__i_
}

#[inline]
pub unsafe fn op_eq___wrap_iter_const_EdgeKind_ptr_ref(
    p1: __wrap_iter_const_EdgeKind_ptr,
    p2: __wrap_iter_const_EdgeKind_ptr,
) -> bool {
    p1.__i_ == p2.__i_
}

#[inline]
pub unsafe fn op_eq___wrap_iter_pair_i32_i32_ptr_ref(
    p1: __wrap_iter_pair_i32_i32_ptr,
    p2: __wrap_iter_pair_i32_i32_ptr,
) -> bool {
    p1.__i_ == p2.__i_
}

#[inline]
pub unsafe fn op_eq___wrap_iter_b176_ref(p1: __wrap_iter_b176, p2: __wrap_iter_b176) -> bool { p1.__i_ == p2.__i_ }

#[inline]
pub unsafe fn op_eq___wrap_iter_const_i16_ptr_ref(
    p1: __wrap_iter_const_i16_ptr,
    p2: __wrap_iter_const_i16_ptr,
) -> bool {
    p1.__i_ == p2.__i_
}

#[inline]
pub unsafe fn op_eq___wrap_iter_const_OpKind_ptr_ref(
    p1: __wrap_iter_const_OpKind_ptr,
    p2: __wrap_iter_const_OpKind_ptr,
) -> bool {
    p1.__i_ == p2.__i_
}

#[inline]
pub unsafe fn op_eq___wrap_iter_761e_ref(p1: __wrap_iter_761e, p2: __wrap_iter_761e) -> bool { p1.__i_ == p2.__i_ }

#[inline]
pub unsafe fn op_eq___wrap_iter_cf9f_ref(p1: __wrap_iter_cf9f, p2: __wrap_iter_cf9f) -> bool { p1.__i_ == p2.__i_ }

#[inline]
pub unsafe fn op_eq___wrap_iter_7393_ref(p1: __wrap_iter_7393, p2: __wrap_iter_7393) -> bool { p1.__i_ == p2.__i_ }

#[inline]
pub unsafe fn op_eq___wrap_iter_const_SyntheticModuleKind_ptr_ref(
    p1: __wrap_iter_const_SyntheticModuleKind_ptr,
    p2: __wrap_iter_const_SyntheticModuleKind_ptr,
) -> bool {
    p1.__i_ == p2.__i_
}

#[inline]
pub unsafe fn op_eq___wrap_iter_WasmCode_ptr_ptr_ref(
    p1: __wrap_iter_WasmCode_ptr_ptr,
    p2: __wrap_iter_WasmCode_ptr_ptr,
) -> bool {
    p1.__i_ == p2.__i_
}

#[inline]
pub unsafe fn op_eq___wrap_iter_const_GenericKind_ptr_ref(
    p1: __wrap_iter_const_GenericKind_ptr,
    p2: __wrap_iter_const_GenericKind_ptr,
) -> bool {
    p1.__i_ == p2.__i_
}

#[inline]
pub unsafe fn op_eq___wrap_iter_i8_ptr_ref(p1: __wrap_iter_i8_ptr, p2: __wrap_iter_i8_ptr) -> bool {
    p1.__i_ == p2.__i_
}

#[inline]
pub unsafe fn op_eq___wrap_iter_const_WrapperKind_ptr_ref(
    p1: __wrap_iter_const_WrapperKind_ptr,
    p2: __wrap_iter_const_WrapperKind_ptr,
) -> bool {
    p1.__i_ == p2.__i_
}

#[inline]
pub unsafe fn op_eq___wrap_iter_const_AnyInvocable_fn_ptr_ref(
    p1: __wrap_iter_const_AnyInvocable_fn_ptr,
    p2: __wrap_iter_const_AnyInvocable_fn_ptr,
) -> bool {
    p1.__i_ == p2.__i_
}

#[inline]
pub unsafe fn op_eq___wrap_iter_Matcher_i32_ref_ptr_ref(
    p1: __wrap_iter_Matcher_i32_ref_ptr,
    p2: __wrap_iter_Matcher_i32_ref_ptr,
) -> bool {
    p1.__i_ == p2.__i_
}

#[inline]
pub unsafe fn op_eq___wrap_iter_const_FunctionId_ptr_ref(
    p1: __wrap_iter_const_FunctionId_ptr,
    p2: __wrap_iter_const_FunctionId_ptr,
) -> bool {
    p1.__i_ == p2.__i_
}

#[inline]
pub unsafe fn op_eq___wrap_iter_const_WasmOpcode_ptr_ref(
    p1: __wrap_iter_const_WasmOpcode_ptr,
    p2: __wrap_iter_const_WasmOpcode_ptr,
) -> bool {
    p1.__i_ == p2.__i_
}

#[inline]
pub unsafe fn op_eq___wrap_iter_const_Foo_ptr_ref(
    p1: __wrap_iter_const_Foo_ptr,
    p2: __wrap_iter_const_Foo_ptr,
) -> bool {
    p1.__i_ == p2.__i_
}

#[inline]
pub unsafe fn op_eq___wrap_iter_const_pair_string_usize_ptr_ref(
    p1: __wrap_iter_const_pair_string_usize_ptr,
    p2: __wrap_iter_const_pair_string_usize_ptr,
) -> bool {
    p1.__i_ == p2.__i_
}

#[inline]
pub unsafe fn op_eq___wrap_iter_4bca_ref(p1: __wrap_iter_4bca, p2: __wrap_iter_4bca) -> bool { p1.__i_ == p2.__i_ }

#[inline]
pub unsafe fn op_eq___wrap_iter_u16_ptr_ref(
    p1: __Cr___wrap_iter_u16_ptr_d44c5,
    p2: __Cr___wrap_iter_u16_ptr_d44c5,
) -> bool {
    p1.__i_ == p2.__i_
}

#[inline]
pub unsafe fn op_eq___wrap_iter_Handle_WasmExportedFunction_ptr_ref(
    p1: __wrap_iter_Handle_WasmExportedFunction_ptr,
    p2: __wrap_iter_Handle_WasmExportedFunction_ptr,
) -> bool {
    p1.__i_ == p2.__i_
}

#[inline]
pub unsafe fn op_eq___wrap_iter_f797_ref(p1: __wrap_iter_f797, p2: __wrap_iter_f797) -> bool { p1.__i_ == p2.__i_ }

#[inline]
pub unsafe fn op_eq___wrap_iter_const_Module_ptr_ref(
    p1: __wrap_iter_const_Module_ptr,
    p2: __wrap_iter_const_Module_ptr,
) -> bool {
    p1.__i_ == p2.__i_
}

#[inline]
pub unsafe fn op_eq___wrap_iter_u64_ptr_ref(p1: __wrap_iter_u64_ptr, p2: __wrap_iter_u64_ptr) -> bool {
    p1.__i_ == p2.__i_
}

#[inline]
pub unsafe fn op_eq___wrap_iter_const_i8_ptr_ref(p1: __wrap_iter_const_i8_ptr, p2: __wrap_iter_const_i8_ptr) -> bool {
    p1.__i_ == p2.__i_
}

#[inline]
pub unsafe fn op_eq___wrap_iter_const_StateTransition_ptr_ref(
    p1: __wrap_iter_const_StateTransition_ptr,
    p2: __wrap_iter_const_StateTransition_ptr,
) -> bool {
    p1.__i_ == p2.__i_
}

#[inline]
pub unsafe fn op_eq___wrap_iter_const_DictionaryEntry_string_ptr_ref(
    p1: __wrap_iter_const_DictionaryEntry_string_ptr,
    p2: __wrap_iter_const_DictionaryEntry_string_ptr,
) -> bool {
    p1.__i_ == p2.__i_
}

#[inline]
pub unsafe fn op_eq___wrap_iter_const_u64_ptr_ref(
    p1: __wrap_iter_const_u64_ptr,
    p2: __wrap_iter_const_u64_ptr,
) -> bool {
    p1.__i_ == p2.__i_
}

#[inline]
pub unsafe fn op_eq___wrap_iter_const_BoundedPartialLoop_ptr_ref(
    p1: __wrap_iter_const_BoundedPartialLoop_ptr,
    p2: __wrap_iter_const_BoundedPartialLoop_ptr,
) -> bool {
    p1.__i_ == p2.__i_
}

#[inline]
pub unsafe fn op_eq___wrap_iter_const_DriverActionKind_ptr_ref(
    p1: __wrap_iter_const_DriverActionKind_ptr,
    p2: __wrap_iter_const_DriverActionKind_ptr,
) -> bool {
    p1.__i_ == p2.__i_
}

#[inline]
pub unsafe fn op_eq___wrap_iter_const_Node_ptr_ptr_ref(
    p1: __Cr___wrap_iter_const_Node_ptr_ptr_0b575,
    p2: __Cr___wrap_iter_const_Node_ptr_ptr_0b575,
) -> bool {
    p1.__i_ == p2.__i_
}

#[inline]
pub unsafe fn __Cr_op_eq_void_ptr_ptr___wrap_iter_const_void_ptr_ptr_ref___wrap_iter__a2331(
    __x: __Cr___wrap_iter_const_void_ptr_ptr_7ee15,
    __y: __wrap_iter_void_ptr_ptr,
) -> bool {
    __x.__i_ == __y.__i_ as *const *const rt::c_void
}

#[inline]
pub unsafe fn op_eq_ASTNode_ptr(__x: __wrap_iter_const_ASTNode_ptr, __y: __wrap_iter_ASTNode_ptr) -> bool {
    __x.__i_ == __y.__i_ as *const ASTNode
}

#[inline]
pub unsafe fn op_eq_pair_i32_i32_ptr(
    __x: __wrap_iter_const_pair_i32_i32_ptr,
    __y: __wrap_iter_pair_i32_i32_ptr,
) -> bool {
    __x.__i_ == __y.__i_ as *const pair_i32_i32
}

#[inline]
pub unsafe fn __Cr_op_eq_void_ptr_ptr___wrap_iter_const_void_ptr_ptr_ref___wrap_iter__85915(
    __x: __Cr___wrap_iter_const_void_ptr_ptr_c9163,
    __y: crate::src::copies::lib::__iterator::wrap_iter::__wrap_iter_void_ptr_ptr,
) -> bool {
    __x.__i_ == __y.__i_ as *const *mut rt::c_void
}

#[inline]
pub unsafe fn op_cmp_const_Edge_ptr(
    __x: __wrap_iter_const_Edge_ptr,
    __y: __wrap_iter_const_Edge_ptr,
) -> strong_ordering {
    if __x.__i_ < __y.__i_ {
        strong_ordering::less
    } else if __x.__i_ > __y.__i_ {
        strong_ordering::greater
    } else {
        strong_ordering::equal
    }
}

#[inline]
pub unsafe fn op_cmp_const_u8_ptr(__x: __wrap_iter_const_u8_ptr, __y: __wrap_iter_const_u8_ptr) -> strong_ordering {
    if __x.__i_ < __y.__i_ {
        strong_ordering::less
    } else if __x.__i_ > __y.__i_ {
        strong_ordering::greater
    } else {
        strong_ordering::equal
    }
}

#[inline]
pub unsafe fn op_cmp_const_u16_ptr(
    __x: __Cr___wrap_iter_const_u16_ptr_b8fd7,
    __y: __Cr___wrap_iter_const_u16_ptr_b8fd7,
) -> strong_ordering {
    if __x.__i_ < __y.__i_ {
        strong_ordering::less
    } else if __x.__i_ > __y.__i_ {
        strong_ordering::greater
    } else {
        strong_ordering::equal
    }
}

#[inline]
pub unsafe fn op_cmp_const_ValType_ptr(
    __x: __wrap_iter_const_ValType_ptr,
    __y: __wrap_iter_const_ValType_ptr,
) -> strong_ordering {
    if __x.__i_ < __y.__i_ {
        strong_ordering::less
    } else if __x.__i_ > __y.__i_ {
        strong_ordering::greater
    } else {
        strong_ordering::equal
    }
}

#[inline]
pub unsafe fn op_cmp_Input_ptr(__x: __wrap_iter_Input_ptr, __y: __wrap_iter_Input_ptr) -> strong_ordering {
    if __x.__i_ < __y.__i_ {
        strong_ordering::less
    } else if __x.__i_ > __y.__i_ {
        strong_ordering::greater
    } else {
        strong_ordering::equal
    }
}

#[inline]
pub unsafe fn op_cmp_Edge_ptr(__x: __wrap_iter_Edge_ptr, __y: __wrap_iter_Edge_ptr) -> strong_ordering {
    if __x.__i_ < __y.__i_ {
        strong_ordering::less
    } else if __x.__i_ > __y.__i_ {
        strong_ordering::greater
    } else {
        strong_ordering::equal
    }
}

#[inline]
pub unsafe fn op_cmp_AllocatedOperand_ptr(
    __x: __wrap_iter_AllocatedOperand_ptr,
    __y: __wrap_iter_AllocatedOperand_ptr,
) -> strong_ordering {
    if __x.__i_ < __y.__i_ {
        strong_ordering::less
    } else if __x.__i_ > __y.__i_ {
        strong_ordering::greater
    } else {
        strong_ordering::equal
    }
}

#[inline]
pub unsafe fn op_sub_Value_ptr(__x: __wrap_iter_const_Value_ptr, __y: __Cr___wrap_iter_Value_ptr_8b599) -> isize {
    rt::ptr_diff(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_sub_const_CopyableAny_ptr(
    __x: __wrap_iter_const_CopyableAny_ptr,
    __y: __wrap_iter_const_CopyableAny_ptr,
) -> isize {
    rt::ptr_diff(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_sub_const_DictionaryEntry_string_ptr(
    __x: __wrap_iter_const_DictionaryEntry_string_ptr,
    __y: __wrap_iter_const_DictionaryEntry_string_ptr,
) -> isize {
    rt::ptr_diff(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_sub_1184(__x: __wrap_iter_761e, __y: __wrap_iter_761e) -> isize { rt::ptr_diff(__x.__i_, __y.__i_) }

#[inline]
pub unsafe fn op_sub_b8c7(__x: __wrap_iter_37a1, __y: __wrap_iter_37a1) -> isize { rt::ptr_diff(__x.__i_, __y.__i_) }

#[inline]
pub unsafe fn op_sub_334f(__x: __wrap_iter_85cb, __y: __wrap_iter_85cb) -> isize { rt::ptr_diff(__x.__i_, __y.__i_) }

#[inline]
pub unsafe fn op_sub_const_Edge_ptr(__x: __wrap_iter_const_Edge_ptr, __y: __wrap_iter_const_Edge_ptr) -> isize {
    rt::ptr_diff(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_sub_const_StateTransition_ptr(
    __x: __wrap_iter_const_StateTransition_ptr,
    __y: __wrap_iter_const_StateTransition_ptr,
) -> isize {
    rt::ptr_diff(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_sub_const_ASTNode_ptr(
    __x: __wrap_iter_const_ASTNode_ptr,
    __y: __wrap_iter_const_ASTNode_ptr,
) -> isize {
    rt::ptr_diff(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_sub_const_i16_ptr(__x: __wrap_iter_const_i16_ptr, __y: __wrap_iter_const_i16_ptr) -> isize {
    rt::ptr_diff(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_sub_const_path_ptr(__x: __wrap_iter_const_path_ptr, __y: __wrap_iter_const_path_ptr) -> isize {
    rt::ptr_diff(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_sub_d0fb(__x: __wrap_iter_fb81, __y: __wrap_iter_fb81) -> isize { rt::ptr_diff(__x.__i_, __y.__i_) }

#[inline]
pub unsafe fn op_sub_const_DefaultExportKind_ptr(
    __x: __wrap_iter_const_DefaultExportKind_ptr,
    __y: __wrap_iter_const_DefaultExportKind_ptr,
) -> isize {
    rt::ptr_diff(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_sub_const_DriverActionKind_ptr(
    __x: __wrap_iter_const_DriverActionKind_ptr,
    __y: __wrap_iter_const_DriverActionKind_ptr,
) -> isize {
    rt::ptr_diff(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_sub_const_EdgeKind_ptr(
    __x: __wrap_iter_const_EdgeKind_ptr,
    __y: __wrap_iter_const_EdgeKind_ptr,
) -> isize {
    rt::ptr_diff(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_sub_const_OpKind_ptr(__x: __wrap_iter_const_OpKind_ptr, __y: __wrap_iter_const_OpKind_ptr) -> isize {
    rt::ptr_diff(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_sub_const_SyntheticModuleKind_ptr(
    __x: __wrap_iter_const_SyntheticModuleKind_ptr,
    __y: __wrap_iter_const_SyntheticModuleKind_ptr,
) -> isize {
    rt::ptr_diff(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_sub_const_ThenSettleKind_ptr(
    __x: __wrap_iter_const_ThenSettleKind_ptr,
    __y: __wrap_iter_const_ThenSettleKind_ptr,
) -> isize {
    rt::ptr_diff(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_sub_const_WrapperKind_ptr(
    __x: __wrap_iter_const_WrapperKind_ptr,
    __y: __wrap_iter_const_WrapperKind_ptr,
) -> isize {
    rt::ptr_diff(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_sub_const_SharedFlag_ptr(
    __x: __wrap_iter_const_SharedFlag_ptr,
    __y: __wrap_iter_const_SharedFlag_ptr,
) -> isize {
    rt::ptr_diff(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_sub_const_FlagAndName_ptr(
    __x: __wrap_iter_const_FlagAndName_ptr,
    __y: __wrap_iter_const_FlagAndName_ptr,
) -> isize {
    rt::ptr_diff(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_sub_const_MachineType_ptr(
    __x: __wrap_iter_const_MachineType_ptr,
    __y: __wrap_iter_const_MachineType_ptr,
) -> isize {
    rt::ptr_diff(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_sub_c0a4(__x: __wrap_iter_36f7, __y: __wrap_iter_36f7) -> isize { rt::ptr_diff(__x.__i_, __y.__i_) }

#[inline]
pub unsafe fn op_sub_const_FunctionId_ptr(
    __x: __wrap_iter_const_FunctionId_ptr,
    __y: __wrap_iter_const_FunctionId_ptr,
) -> isize {
    rt::ptr_diff(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_sub_const_AllocatedOperand_ptr(
    __x: __wrap_iter_const_AllocatedOperand_ptr,
    __y: __wrap_iter_const_AllocatedOperand_ptr,
) -> isize {
    rt::ptr_diff(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_sub_const_WriteBarrierKind_ptr(
    __x: __wrap_iter_const_WriteBarrierKind_ptr,
    __y: __wrap_iter_const_WriteBarrierKind_ptr,
) -> isize {
    rt::ptr_diff(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_sub_const_AddressType_ptr(
    __x: __wrap_iter_const_AddressType_ptr,
    __y: __wrap_iter_const_AddressType_ptr,
) -> isize {
    rt::ptr_diff(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_sub_const_CompileType_ptr(
    __x: __wrap_iter_const_CompileType_ptr,
    __y: __wrap_iter_const_CompileType_ptr,
) -> isize {
    rt::ptr_diff(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_sub_const_GenericKind_ptr(
    __x: __wrap_iter_const_GenericKind_ptr,
    __y: __wrap_iter_const_GenericKind_ptr,
) -> isize {
    rt::ptr_diff(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_sub_const_Nullability_ptr(
    __x: __wrap_iter_const_Nullability_ptr,
    __y: __wrap_iter_const_Nullability_ptr,
) -> isize {
    rt::ptr_diff(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_sub_const_TrapHandlerStyle_ptr(
    __x: __wrap_iter_const_TrapHandlerStyle_ptr,
    __y: __wrap_iter_const_TrapHandlerStyle_ptr,
) -> isize {
    rt::ptr_diff(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_sub_const_ValueType_ptr(
    __x: __wrap_iter_const_ValueType_ptr,
    __y: __wrap_iter_const_ValueType_ptr,
) -> isize {
    rt::ptr_diff(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_sub_const_WasmOpcode_ptr(
    __x: __wrap_iter_const_WasmOpcode_ptr,
    __y: __wrap_iter_const_WasmOpcode_ptr,
) -> isize {
    rt::ptr_diff(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_sub_const_FieldType_ptr(
    __x: __wrap_iter_const_FieldType_ptr,
    __y: __wrap_iter_const_FieldType_ptr,
) -> isize {
    rt::ptr_diff(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_sub_const_ValType_ptr(
    __x: __wrap_iter_const_ValType_ptr,
    __y: __wrap_iter_const_ValType_ptr,
) -> isize {
    rt::ptr_diff(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_sub_CopyableAny_ptr(
    __x: __wrap_iter_const_CopyableAny_ptr,
    __y: __wrap_iter_CopyableAny_ptr,
) -> isize {
    rt::ptr_diff(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_sub_DictionaryEntry_string_ptr(
    __x: __wrap_iter_const_DictionaryEntry_string_ptr,
    __y: __wrap_iter_DictionaryEntry_string_ptr,
) -> isize {
    rt::ptr_diff(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_sub_DictionaryEntry_vector_i32_ptr(
    __x: __wrap_iter_761e,
    __y: __wrap_iter_DictionaryEntry_vector_i32_ptr,
) -> isize {
    rt::ptr_diff(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_sub_DictionaryEntry_vector_u8_ptr(
    __x: __wrap_iter_37a1,
    __y: __wrap_iter_DictionaryEntry_vector_u8_ptr,
) -> isize {
    rt::ptr_diff(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_sub_DictionaryEntry_vector_u16_ptr(
    __x: __wrap_iter_85cb,
    __y: __wrap_iter_DictionaryEntry_vector_u16_ptr,
) -> isize {
    rt::ptr_diff(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_sub_Input_ptr(__x: __wrap_iter_Input_ptr, __y: __wrap_iter_Input_ptr) -> isize {
    rt::ptr_diff(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_sub_Edge_ptr___wrap_iter_const_Edge_ptr_ref(
    __x: __wrap_iter_const_Edge_ptr,
    __y: __wrap_iter_Edge_ptr,
) -> isize {
    rt::ptr_diff(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_sub_Edge_ptr(__x: __wrap_iter_Edge_ptr, __y: __wrap_iter_Edge_ptr) -> isize {
    rt::ptr_diff(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_sub_raw_view_ptr(__x: __wrap_iter_raw_view_ptr, __y: __wrap_iter_raw_view_ptr) -> isize {
    rt::ptr_diff(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_sub_i16_ptr(__x: __wrap_iter_const_i16_ptr, __y: __wrap_iter_i16_ptr) -> isize {
    rt::ptr_diff(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_sub_pair_usize_i32_ptr(
    __x: __wrap_iter_pair_usize_i32_ptr,
    __y: __wrap_iter_pair_usize_i32_ptr,
) -> isize {
    rt::ptr_diff(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_sub_string_view_ptr(
    __x: __wrap_iter_const_string_view_ptr,
    __y: __wrap_iter_string_view_ptr,
) -> isize {
    rt::ptr_diff(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_sub_u16_ptr___wrap_iter_const_u16_ptr_ref(
    __x: __Cr___wrap_iter_const_u16_ptr_b8fd7,
    __y: __Cr___wrap_iter_u16_ptr_d44c5,
) -> isize {
    rt::ptr_diff(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_sub_u16_ptr(__x: __Cr___wrap_iter_u16_ptr_d44c5, __y: __Cr___wrap_iter_u16_ptr_d44c5) -> isize {
    rt::ptr_diff(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_sub_DriverActionSpec_ptr(
    __x: __wrap_iter_const_DriverActionSpec_ptr,
    __y: __wrap_iter_DriverActionSpec_ptr,
) -> isize {
    rt::ptr_diff(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_sub_EdgeSpec_ptr(__x: __wrap_iter_const_EdgeSpec_ptr, __y: __wrap_iter_EdgeSpec_ptr) -> isize {
    rt::ptr_diff(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_sub_SourceModuleSpec_ptr(
    __x: __wrap_iter_const_SourceModuleSpec_ptr,
    __y: __wrap_iter_SourceModuleSpec_ptr,
) -> isize {
    rt::ptr_diff(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_sub_StmtSpec_ptr(__x: __wrap_iter_const_StmtSpec_ptr, __y: __wrap_iter_StmtSpec_ptr) -> isize {
    rt::ptr_diff(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_sub_SyntheticModuleKind_ptr(
    __x: __wrap_iter_const_SyntheticModuleKind_ptr,
    __y: __wrap_iter_SyntheticModuleKind_ptr,
) -> isize {
    rt::ptr_diff(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_sub_NonTrivial_i32_ptr(
    __x: __wrap_iter_NonTrivial_i32_ptr,
    __y: __wrap_iter_NonTrivial_i32_ptr,
) -> isize {
    rt::ptr_diff(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_sub_Handle_FixedArray_ptr(
    __x: __wrap_iter_Handle_FixedArray_ptr,
    __y: __wrap_iter_Handle_FixedArray_ptr,
) -> isize {
    rt::ptr_diff(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_sub_Handle_FixedArray_ptr___wrap_iter_const_Handle_FixedArray_ptr_ref(
    __x: __wrap_iter_const_Handle_FixedArray_ptr,
    __y: __wrap_iter_Handle_FixedArray_ptr,
) -> isize {
    rt::ptr_diff(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_sub_AllocatedOperand_ptr(
    __x: __wrap_iter_AllocatedOperand_ptr,
    __y: __wrap_iter_AllocatedOperand_ptr,
) -> isize {
    rt::ptr_diff(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_sub_FuzzBinopOp_ptr(
    __x: __wrap_iter_const_FuzzBinopOp_ptr,
    __y: __wrap_iter_FuzzBinopOp_ptr,
) -> isize {
    rt::ptr_diff(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_sub_GenericKind_ptr(__x: __wrap_iter_GenericKind_ptr, __y: __wrap_iter_GenericKind_ptr) -> isize {
    rt::ptr_diff(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_sub_ValueType_ptr(__x: __wrap_iter_const_ValueType_ptr, __y: __wrap_iter_ValueType_ptr) -> isize {
    rt::ptr_diff(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_sub_WasmOpcode_ptr(__x: __wrap_iter_WasmOpcode_ptr, __y: __wrap_iter_WasmOpcode_ptr) -> isize {
    rt::ptr_diff(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_sub_WasmValue_ptr(__x: __wrap_iter_WasmValue_ptr, __y: __wrap_iter_WasmValue_ptr) -> isize {
    rt::ptr_diff(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_sub_FieldType_ptr(__x: __wrap_iter_const_FieldType_ptr, __y: __wrap_iter_FieldType_ptr) -> isize {
    rt::ptr_diff(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_sub_Module_ptr(__x: __wrap_iter_const_Module_ptr, __y: __wrap_iter_Module_ptr) -> isize {
    rt::ptr_diff(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_sub_RecursionGroup_ptr(
    __x: __wrap_iter_const_RecursionGroup_ptr,
    __y: __wrap_iter_RecursionGroup_ptr,
) -> isize {
    rt::ptr_diff(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_sub_SubType_ptr(__x: __wrap_iter_const_SubType_ptr, __y: __wrap_iter_SubType_ptr) -> isize {
    rt::ptr_diff(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_sub_ValType_ptr(__x: __wrap_iter_const_ValType_ptr, __y: __wrap_iter_ValType_ptr) -> isize {
    rt::ptr_diff(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_sub_const_void_ptr_ptr(
    __x: __Cr___wrap_iter_const_void_ptr_ptr_c9163,
    __y: __Cr___wrap_iter_const_void_ptr_ptr_c9163,
) -> isize {
    rt::ptr_diff(__x.__i_, __y.__i_)
}
