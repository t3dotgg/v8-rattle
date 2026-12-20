// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__memory/construct_at.h

use crate::experimental::fuzztests::modules_fuzztest::{ModuleGraphSpec, ModuleGraphTest_ExportSnapshot, SourceModuleSpec};
use crate::imports::{Json_ctor_Value_ref_6eaf1, Json_ctor_Value_ref_e9d08, Json_dtor_2e845};
use crate::include::cppgc::cross_thread_persistent::BasicCrossThreadPersistent;
use crate::include::cppgc::internal::pointer_policies::{
    StrongCrossThreadPersistentPolicy, StrongPersistentPolicy, WeakCrossThreadPersistentPolicy, WeakPersistentPolicy,
};
use crate::include::cppgc::member::BasicMember_const_GCed_a77d;
use crate::include::cppgc::persistent::{
    BasicPersistent, BasicPersistent_GCed_131072_161b, BasicPersistent_GCed_240_StrongPersistentPolicy,
    BasicPersistent_GCed_8_StrongPersistentPolicy,
};
use crate::include::v8_function::Function;
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::Local;
use crate::include::v8_object::Object;
use crate::include::v8_persistent_handle::Global;
use crate::include::v8_script::Module;
use crate::include::v8_source_location::SourceLocation;
use crate::include::v8_traced_handle::TracedReference;
use crate::lib::__atomic::atomic::atomic_i32;
use crate::lib::__filesystem::path::path;
use crate::lib::__functional::function::{
    __Cr_function_703b7, __Cr_function_7c2b3, __Cr_function_8eaa9, __Cr_function_fn_1027a, __Cr_function_fn_3eedd,
    __Cr_function_fn_96194, __Cr_function_fn_ccfbc, __Cr_function_fn_d0930, __policy_storage,
};
use crate::lib::__hash_table::{__hash_node, __hash_node_54bb, __hash_node_54df, __hash_node_5591};
use crate::lib::__iterator::wrap_iter::__wrap_iter;
use crate::lib::__memory::allocator::{
    allocator, allocator_1011, allocator_3e41, allocator_4e6e, allocator_5354, allocator_5891, allocator_5c83,
    allocator_856a, allocator_9476, allocator_94d0, allocator_9b15, allocator_a10f, allocator_d23a, allocator_e7c9,
    allocator_ef50, allocator_f882,
};
use crate::lib::__memory::construct_at::{
    __Cr___destroy_at_T_58_66fe3, __Cr_construct_at_T_T_35_d9053, construct_at_SourceLocation,
};
use crate::lib::__memory::shared_ptr::{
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
use crate::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_CompactableCustomSpace_b43ea, __Cr_unique_ptr_CompactableCustomSpace_e458b,
    __Cr_unique_ptr_CompactableCustomSpace_f9513, __Cr_unique_ptr_Task_abff1, __Cr_unique_ptr_TracingController_f7ec3,
    unique_ptr_6b6d, unique_ptr_9903, unique_ptr_CachedData, unique_ptr_CompactableCustomSpaceForSampler,
    unique_ptr_ConcurrentAllocationThread, unique_ptr_ConsumeCodeCacheTask, unique_ptr_CustomSpace1,
    unique_ptr_CustomSpace2, unique_ptr_CustomSpaceBase, unique_ptr_CustomSpaceForTest,
    unique_ptr_DefaultCompactableCustomSpace, unique_ptr_DelegatingTracingController, unique_ptr_DeserializeThread,
    unique_ptr_IdentityMapOnClientThread, unique_ptr_InfiniteLooperThread, unique_ptr_IsolateAllocatingThread,
    unique_ptr_MergeThread, unique_ptr_MutexTestThread, unique_ptr_NotCompactableCustomSpace,
    unique_ptr_SharedFixedArrayAllocationThread, unique_ptr_SharedMapSpaceAllocationThread,
    unique_ptr_SharedOldSpaceAllocationThread, unique_ptr_TestingAssemblerBuffer, unique_ptr_b3bc, unique_ptr_c1d7,
    unique_ptr_c5fa, unique_ptr_i32,
};
use crate::lib::__optional::optional::{__Cr_optional_15d95, __Cr_optional_695cf, __optional_move_base_ASTNode_0};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__tree::{
    __Cr___tree_node_51565, __Cr___tree_node_c55ed, __tree_node___value_type_i32_i32_void_ptr,
    __tree_node___value_type_usize_bool_void_ptr,
};
use crate::lib::__utility::in_place::in_place_index_t;
use crate::lib::__utility::pair::{
    pair, pair_3bd7, pair_const_i32_MoveOnlyType_i32, pair_const_i32_string, pair_const_string_5cdf,
    pair_const_string_9b1d, pair_const_string_CachedKey, pair_const_string_CapturedOperation,
    pair_const_string_ExportSnapshot, pair_const_string_Global_Module, pair_const_string_JsonValue,
    pair_const_string_Value, pair_const_string_bool, pair_const_string_f1fd, pair_const_string_i32,
    pair_const_string_unique_ptr_Entry, pair_const_string_usize, pair_const_u32_string,
    pair_const_usize_MoveOnlyType_usize, pair_const_usize_string, pair_span_const_u8_9d38,
};
use crate::lib::__utility::piecewise_construct::piecewise_construct_t;
use crate::lib::__vector::vector::{
    __Cr_vector_Edge_d92ad, __Cr_vector_Value_e452e, __Cr_vector_Value_ee7f6, vector_ASTNode, vector_IRObject,
    vector_JsType, vector_Module, vector_RecursionGroup, vector_SourceModuleSpec, vector_SubType, vector_i32,
    vector_map_string_Value, vector_set_i32, vector_string, vector_u16, vector_vector_DriverActionSpec,
    vector_vector_EdgeSpec, vector_vector_FieldType, vector_vector_FuzzBinopOp, vector_vector_Module,
    vector_vector_RecursionGroup, vector_vector_SourceModuleSpec, vector_vector_StmtSpec, vector_vector_SubType,
    vector_vector_ValType, vector_vector_Value, vector_vector_i32, vector_vector_u16, vector_vector_u8,
};
use crate::lib::__vector::vector_bool::vector_bool;
use crate::lib::initializer_list::initializer_list;
use crate::lib::json::value::Value;
use crate::lib::list::{
    __list_node, __list_node_base, list_6dd3, list_CopyableAny, list_ElementOfImplCorpusType, list_c7b7, list_c801,
    list_i32, list_tuple_string_CopyableAny,
};
use crate::lib::map::{map_i32_i32, map_string_Value};
use crate::lib::set::set_i32;
use crate::lib::source_location::source_location;
use crate::lib::string::basic_string;
use crate::lib::string_view::basic_string_view;
use crate::lib::third_party::abseil_cpp::absl::flags::parse::UnrecognizedFlag;
use crate::lib::third_party::abseil_cpp::absl::functional::any_invocable::AnyInvocable;
use crate::lib::third_party::abseil_cpp::absl::functional::internal::any_invocable::{
    CoreImpl_0_9a01, CoreImpl_0_void_ce91, Impl,
};
use crate::lib::third_party::abseil_cpp::absl::strings::internal::str_split_internal::Splitter_ByChar_AllowEmpty_string_view_ConvertToContainer_vector_string_view_string_view_call_raw_view;
use crate::lib::tuple::{
    __Cr_tuple_39ed7, __Cr_tuple_ae173, tuple_016c, tuple_1705, tuple_292b, tuple_4b37, tuple_5abf, tuple_5bd2,
    tuple_7018, tuple_8356, tuple_8723, tuple_ASTNode_CopyableAny_CopyableAny, tuple_CopyableAny_7dda,
    tuple_CopyableAny_CopyableAny, tuple_CopyableAny_aefe, tuple_ParameterType_i32, tuple_ValueType_SharedFlag,
    tuple_ValueType_bool_SharedFlag, tuple_WasmOpcode_ca5a, tuple_b38f, tuple_bool_bool, tuple_c20e, tuple_ce01,
    tuple_cefd, tuple_d5eb, tuple_d73d, tuple_f893, tuple_fff1, tuple_i32_TestCaseData, tuple_i32_i32_vector_u8,
    tuple_i32_i32_vector_u8_bool, tuple_list_i32_list_i32, tuple_set_i32_set_i32, tuple_string_CopyableAny,
    tuple_string_Flags_vector_u16, tuple_string_Flags_vector_u8, tuple_string_string, tuple_vector_i32_i32,
};
use crate::lib::variant::{
    __union_0_0_47b5, __union_0_0_d626, __union_0_0_i8_ElementOfImplCorpusType, __union_1_0_19a5, __union_1_0_48b1,
    __union_1_0_CopyableAny_6f70, __union_1_0_FunctionType_3b3d, __union_1_0_a1c4, __union_1_0_monostate_959e,
    variant_00fe, variant_37e9, variant_CopyableAny_dc04, variant_CopyableAny_f486, variant_FunctionType_a37b,
    variant_d3fa, variant_e1d0, variant_ede0, variant_i8_ElementOfImplCorpusType,
};
use crate::opaque::{
    SharedFlagTag, __hash_value_type_string_CachedKey, __hash_value_type_string_bool, __hash_value_type_string_i32,
    __hash_value_type_string_unique_ptr_Entry, __hash_value_type_string_usize, __hash_value_type_usize_string,
    __value_type_i32_MoveOnlyType_i32, __value_type_i32_string, __value_type_string_CapturedOperation,
    __value_type_string_ExportSnapshot, __value_type_string_Global_Module, __value_type_string_JsonValue,
    __value_type_string_Value, __value_type_string_i32, __value_type_usize_MoveOnlyType_usize,
};
use crate::src::base::platform::mutex::Mutex;
use crate::src::base::platform::time::TimeTicks;
use crate::src::base::strong_alias::StrongAlias;
use crate::src::codegen::machine_type::{MachineRepresentation, MachineType};
use crate::src::codegen::signature::Signature;
use crate::src::codegen::source_position_table::PositionTableEntry;
use crate::src::compiler::backend::instruction::ConstantOperand;
use crate::src::compiler::node::Node;
use crate::src::compiler::persistent_map::compiler_PersistentMap_7814f;
use crate::src::compiler::schedule::BasicBlock;
use crate::src::compiler::simplified_operator::ElementAccess;
use crate::src::compiler::turboshaft::assembler::CatchScopeImpl;
use crate::src::compiler::write_barrier_kind::WriteBarrierKind;
use crate::src::handles::handles::{Handle, HandleScope};
use crate::src::handles::persistent_handles::PersistentHandlesScope;
use crate::src::inspector::string_16::String16;
use crate::src::objects::managed::CppGCManaged_Ptr;
use crate::src::objects::string::String_;
use crate::src::runtime::runtime::Runtime_FunctionId;
use crate::src::torque::source_positions::SourceFileMap;
use crate::src::wasm::branch_hint_map::BranchHintMap;
use crate::src::wasm::code_space_access::CodeSpaceWriteScope;
use crate::src::wasm::value_type::{IndependentHeapType, ModuleTypeIndex, ValueType};
use crate::src::wasm::wasm_code_manager::NativeModule;
use crate::src::wasm::wasm_module::{
    AddressType, WasmElemSegment, WasmElemSegment_ElementType, WasmElemSegment_Status, WasmTag,
};
use crate::src::wasm::wasm_objects::WasmModuleObject;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::ZoneVector;
use crate::test_::unittests::base::small_vector_unittest::NonTrivial_i32;
use crate::test_::unittests::base::smallmap_unittest::MoveOnlyType;
use crate::test_::unittests::base::utils::random_number_generator_unittest::RandomNumberGeneratorTest;
use crate::test_::unittests::compiler::backend::turboshaft_instruction_selector_unittest::{
    TurboshaftInstructionSelectorAddSub128Test, TurboshaftInstructionSelectorBranchIfOverflowTest,
    TurboshaftInstructionSelectorChangeInt32ToInt64Test, TurboshaftInstructionSelectorChangeUint32ToUint64Test,
    TurboshaftInstructionSelectorElidedChangeUint32ToUint64Test, TurboshaftInstructionSelectorMemoryAccessTest,
    TurboshaftInstructionSelectorSIMDArchShuffleTest, TurboshaftInstructionSelectorSIMDShuffleWithZeroInputTest,
    TurboshaftInstructionSelectorSIMDSwizzleConstantTest, TurboshaftInstructionSelectorTestWithParam_MachineType,
};
use crate::test_::unittests::compiler::common_operator_unittest::{CommonSharedOperatorTest, SharedOperator};
use crate::test_::unittests::compiler::js_operator_unittest::JSSharedOperatorTest;
use crate::test_::unittests::compiler::machine_operator_unittest::{MachineLoadOperatorTest, MachineStoreOperatorTest};
use crate::test_::unittests::compiler::regalloc::register_allocator_unittest::{ParameterType, SlotConstraintTest};
use crate::test_::unittests::compiler::simplified_operator_unittest::{
    PureOperator, SimplifiedElementAccessOperatorTest, SimplifiedPureOperatorTest,
};
use crate::test_::unittests::compiler::turboshaft::loop_unrolling_analyzer_unittest::{
    BoundedLoop, BoundedPartialLoop, LoopUnrollingAnalyzerPartialUnrollTest, LoopUnrollingAnalyzerSmallLoopTest,
};
use crate::test_::unittests::compiler::x64::turboshaft_instruction_selector_x64_unittest::{
    AddOrSub128, ArchShuffle, BinaryOperation, LoadWithToInt64Extension, MachInst2, MemoryAccess, OverflowBinopOp,
    ShuffleWithZeroInput, SwizzleConstants,
};
use crate::test_::unittests::compiler_dispatcher::compiler_dispatcher_unittest::{
    MockPlatform, MockPlatform_MockForegroundTaskRunner,
};
use crate::test_::unittests::copies::lib::list::list_24c3;
use crate::test_::unittests::copies::lib::source_location::{
    __Cr_source_location___impl_value_23f89, __Cr_source_location___impl_value_355c5,
    __Cr_source_location___impl_value_389e4, __Cr_source_location___impl_value_55d48,
    __Cr_source_location___impl_value_56ed4, __Cr_source_location___impl_value_872ce,
    __Cr_source_location___impl_value_935ab, __Cr_source_location___impl_value_a52f7,
    __Cr_source_location___impl_value_a62e0, __Cr_source_location___impl_value_ab9ef,
    __Cr_source_location___impl_value_bf651, __Cr_source_location___impl_value_c0f8f,
    __Cr_source_location___impl_value_c2ca8, __Cr_source_location___impl_value_ca4dc,
    __Cr_source_location___impl_value_dae07, __Cr_source_location___impl_value_fca8c,
    __Cr_source_location___impl_value_fecdc,
};
use crate::test_::unittests::copies::lib::variant::{
    __union_1_0_88a5, __union_1_0_CopyableAny_8e33, __union_1_0_monostate_3ca4, variant_09ab, variant_1f78,
};
use crate::test_::unittests::copies::src::compiler::turboshaft::assembler::{
    Assembler_GraphVisitor_01e4, Assembler_GraphVisitor_04bb, Assembler_GraphVisitor_1320, Assembler_GraphVisitor_4f84,
    Assembler_GraphVisitor_79d5, Assembler_GraphVisitor_7f3a, Assembler_GraphVisitor_LoopPeelingReducer,
    Assembler_GraphVisitor_accf, Assembler_GraphVisitor_d259, Assembler_GraphVisitor_d67f, Assembler_GraphVisitor_edd0,
    Assembler_GraphVisitor_f472, Assembler_GraphVisitor_f4d1, Assembler_GraphVisitor_fe30,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest_matchers::{
    Matcher_TryAbortResult_ref, Matcher_i32_ref,
};
use crate::test_::unittests::execution::microtask_queue_unittest::{MicrotaskQueueTest, MicrotaskQueueTestConfig};
use crate::test_::unittests::flags::flag_definitions_unittest::{ExperimentalFlagImplicationTest, FlagAndName};
use crate::test_::unittests::heap::cppgc::free_list_unittest::Block;
use crate::test_::unittests::heap::cppgc::persistent_family_unittest::GCed;
use crate::test_::unittests::heap::cppgc::test_platform::TestPlatform;
use crate::test_::unittests::heap::cppgc::tests::DelegatingTracingController;
use crate::test_::unittests::heap::cppgc_js::unified_heap_snapshot_unittest::EphemeronKey;
use crate::test_::unittests::heap::memory_measurement_unittest::{MockTaskRunner, MockTaskRunner_vtable};
use crate::test_::unittests::interpreter::bytecode_generator_unittest::{BytecodeGeneratorTest, GoldenCase};
use crate::test_::unittests::interpreter::source_positions_unittest::{SourcePositionTest, TestCaseData};
use crate::test_::unittests::objects::managed_unittest::{DeleteCounter, WithSharedManagedTag};
use crate::test_::unittests::profiler::heap_snapshot_scopes_unittest::{SnapshotSourceScopeData, VariableDefinition};
use crate::test_::unittests::sandbox::bytecode_verifier_unittest::BytecodeVerifierForbiddenRuntimeFunctionTest;
use crate::test_::unittests::test_utils::{CountersMode, IsolateWrapper};
use crate::test_::unittests::wasm::compilation_cache_unittest::TestResolver;
use crate::test_::unittests::wasm::function_body_decoder_unittest::{
    FunctionBodyDecoderTestAtomicInvalid, FunctionBodyDecoderTestAtomicInvalidPacked,
    FunctionBodyDecoderTestAtomicRMWInvalid, FunctionBodyDecoderTestOnBothMemoryTypes, FunctionBodyDecoderTestTable64,
};
use crate::test_::unittests::wasm::jump_table_assembler_unittest::{
    JumpTablePatcher, JumpTablePatcher_vtable, JumpTableRunner, JumpTableRunner_vtable,
};
use crate::test_::unittests::wasm::liftoff_inspection_unittest::DebugSideTableEntry;
use crate::test_::unittests::wasm::memory_protection_unittest::ParameterizedMemoryProtectionTestWithSignalHandling;
use crate::test_::unittests::wasm::streaming_compilation_unittest::{CompilationState, TestResolver_vtable};
use crate::test_::unittests::wasm::streaming_decoder_unittest::{EmptyResolver, EmptyResolver_vtable};
use crate::test_::unittests::wasm::trap_handler_native_unittest::{TrapHandlerStyle, TrapHandlerTest};
use crate::test_::unittests::wasm::type_canonicalization_fuzztest::{
    ArrayType, FunctionType, RecursionGroup, StructType, SubType,
};
use crate::test_::unittests::wasm::wasm_breakpoints_unittest::{
    BreakHandler_BreakPoint, CollectValuesBreakHandler_BreakpointValues,
};
use crate::test_::unittests::wasm::wasm_compile_module::{
    WasmCompileHelper_TestResolver, WasmCompileHelper_TestResolver_vtable,
};
use crate::test_::unittests::wasm::wasm_metrics_unittest::{
    CompilationStatus, CompileResolver, CompileResolver_vtable, MetricsRecorder, MetricsRecorder_vtable,
    MockPlatform_MockTaskRunner,
};
use crate::test_::unittests::wasm::wasm_shared_engine_unittest::{
    NewIsolateScope, ThreadWithNewIsolate, ThreadWithNewIsolate_vtable,
    WasmSharedEngineTest_RunThreadedTierUp_Test_TestBody_Lambda_298,
    WasmSharedEngineTest_RunThreadedTierUp_Test_TestBody_Lambda_308,
};
use crate::test_::unittests::wasm::wasm_usecounters::{CompileType, WasmUseCounterTest};
use crate::test_::unittests::zone::zone_vector_unittest::{CopyAssignable, MoveAssignable, NotAssignable, Trivial};
use crate::third_party::fuzztest::src::fuzztest::internal::any::CopyableAny;
use crate::third_party::fuzztest::src::fuzztest::internal::coverage::ThreadStackInfo;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::element_of_impl::ElementOfImplCorpusType;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::in_grammar_impl::ASTNode;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::regexp_dfa::{
    RegexpDFA_FindPathWithinLengthDFS_LastEdgeAndCounter, RegexpDFA_State, RegexpDFA_State_StateTransition,
};
use crate::third_party::fuzztest::src::fuzztest::internal::io::FilePathAndData;
use crate::third_party::fuzztest::src::fuzztest::internal::registration::BasicTestInfo;
use crate::third_party::fuzztest::src::fuzztest::internal::runtime::{FuzzTest, FuzzTestFuzzerImpl_Input};
use crate::third_party::fuzztest::src::fuzztest::internal::serialization::IRObject;
use crate::third_party::fuzztest::src::fuzztest::internal::table_of_recent_compares::DictionaryEntry;
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_actions::{
    OnceAction, OnceAction_fn, ReturnAction_OnceImpl,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_matchers::{
    Matcher, Matcher_f37d, Matcher_string_ref, Matcher_string_ref_vtable,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_param_util::ParameterizedTestSuiteInfo_TestInfo;
use crate::third_party::inspector_protocol::crdtp::cbor_test::{
    EncodeDecodeBinaryTest_ErrorCases_Test_TestBody_TestCase,
    EncodeDecodeInt32Test_DecodeErrorCases_Test_TestBody_TestCase,
    EncodeDecodeString16Test_ErrorCases_Test_TestBody_TestCase,
    EncodeDecodeString8Test_ErrorCases_Test_TestBody_TestCase,
};
use crate::third_party::re2::src::re2::parse::{Frame, Splice};
use crate::third_party::re2::src::re2::prefilter_tree::PrefilterTree_Entry;
use crate::third_party::re2::src::re2::regexp::Regexp;

// construct_at

#[inline]
pub unsafe fn construct_at_Value_Value_Value_ptr(__location: *mut Value, __args: *mut Value) -> *mut Value {
    Json_ctor_Value_ref_6eaf1(__location, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_Value_Value_ref_Value_ptr(__location: *mut Value, __args: *const Value) -> *mut Value {
    Json_ctor_Value_ref_e9d08(__location, __args);
    __location
}

#[inline]
pub unsafe fn __Cr_construct_at_TestCase_TestCase_ptr_TestCase_ptr_TestCase_ref_35_9ed69(
    __location: *mut EncodeDecodeString8Test_ErrorCases_Test_TestBody_TestCase,
    p1: *const EncodeDecodeString8Test_ErrorCases_Test_TestBody_TestCase,
) -> *mut EncodeDecodeString8Test_ErrorCases_Test_TestBody_TestCase {
    EncodeDecodeString8Test_ErrorCases_Test_TestBody_TestCase::ctor(__location, p1);
    __location
}

#[inline]
pub unsafe fn __Cr_construct_at_TestCase_TestCase_ptr_TestCase_ptr_TestCase_ref_35_5a439(
    __location: *mut EncodeDecodeString16Test_ErrorCases_Test_TestBody_TestCase,
    p1: *const EncodeDecodeString16Test_ErrorCases_Test_TestBody_TestCase,
) -> *mut EncodeDecodeString16Test_ErrorCases_Test_TestBody_TestCase {
    EncodeDecodeString16Test_ErrorCases_Test_TestBody_TestCase::ctor(__location, p1);
    __location
}

#[inline]
pub unsafe fn __Cr_construct_at_TestCase_TestCase_ptr_TestCase_ptr_TestCase_ref_35_491de(
    __location: *mut EncodeDecodeBinaryTest_ErrorCases_Test_TestBody_TestCase,
    p1: *const EncodeDecodeBinaryTest_ErrorCases_Test_TestBody_TestCase,
) -> *mut EncodeDecodeBinaryTest_ErrorCases_Test_TestBody_TestCase {
    EncodeDecodeBinaryTest_ErrorCases_Test_TestBody_TestCase::ctor(__location, p1);
    __location
}

#[inline]
pub unsafe fn __Cr_construct_at_TestCase_TestCase_ptr_TestCase_ptr_TestCase_ref_35_6272a(
    __location: *mut EncodeDecodeInt32Test_DecodeErrorCases_Test_TestBody_TestCase,
    p1: *const EncodeDecodeInt32Test_DecodeErrorCases_Test_TestBody_TestCase,
) -> *mut EncodeDecodeInt32Test_DecodeErrorCases_Test_TestBody_TestCase {
    EncodeDecodeInt32Test_DecodeErrorCases_Test_TestBody_TestCase::ctor(__location, p1);
    __location
}

#[inline]
pub unsafe fn construct_at_AnyInvocable_fn_c931(
    __location: *mut AnyInvocable<Impl<CoreImpl_0_void_ce91>>,
    p1: *mut AnyInvocable<Impl<CoreImpl_0_void_ce91>>,
) -> *mut AnyInvocable<Impl<CoreImpl_0_void_ce91>> {
    AnyInvocable::<Impl<CoreImpl_0_void_ce91>>::absl_ctor_AnyInvocable_fn_ref_d609e(__location, p1);
    __location
}

#[inline]
pub unsafe fn construct_at_bad5(
    __location: *mut BasicCrossThreadPersistent<GCed, StrongCrossThreadPersistentPolicy>,
    other: *const BasicCrossThreadPersistent<GCed, StrongCrossThreadPersistentPolicy>,
    loc: SourceLocation,
) -> *mut BasicCrossThreadPersistent<GCed, StrongCrossThreadPersistentPolicy> {
    BasicCrossThreadPersistent::<GCed, StrongCrossThreadPersistentPolicy>::internal_ctor_BasicCrossThreadPersistent_GCed_69a7_ref_Source_0b816(__location, other, loc);
    __location
}

#[inline]
pub unsafe fn construct_at_e7bb(
    __location: *mut BasicCrossThreadPersistent<GCed, StrongCrossThreadPersistentPolicy>,
    other: *mut BasicCrossThreadPersistent<GCed, StrongCrossThreadPersistentPolicy>,
    loc: SourceLocation,
) -> *mut BasicCrossThreadPersistent<GCed, StrongCrossThreadPersistentPolicy> {
    BasicCrossThreadPersistent::<GCed, StrongCrossThreadPersistentPolicy>::internal_ctor_BasicCrossThreadPersistent_GCed_69a7_ref_Source_9968e(__location, other, loc);
    __location
}

#[inline]
pub unsafe fn construct_at_3eae(
    __location: *mut BasicCrossThreadPersistent<GCed, WeakCrossThreadPersistentPolicy>,
    other: *const BasicCrossThreadPersistent<GCed, WeakCrossThreadPersistentPolicy>,
    loc: SourceLocation,
) -> *mut BasicCrossThreadPersistent<GCed, WeakCrossThreadPersistentPolicy> {
    BasicCrossThreadPersistent::<GCed, WeakCrossThreadPersistentPolicy>::internal_ctor_BasicCrossThreadPersistent_GCed_e4e9_ref_Source_c89b4(__location, other, loc);
    __location
}

#[inline]
pub unsafe fn construct_at_dd20(
    __location: *mut BasicCrossThreadPersistent<GCed, WeakCrossThreadPersistentPolicy>,
    other: *mut BasicCrossThreadPersistent<GCed, WeakCrossThreadPersistentPolicy>,
    loc: SourceLocation,
) -> *mut BasicCrossThreadPersistent<GCed, WeakCrossThreadPersistentPolicy> {
    BasicCrossThreadPersistent::<GCed, WeakCrossThreadPersistentPolicy>::internal_ctor_BasicCrossThreadPersistent_GCed_e4e9_ref_Source_0f328(__location, other, loc);
    __location
}

#[inline]
pub unsafe fn construct_at_71d8(
    __location: *mut BasicMember_const_GCed_a77d,
    other: *mut BasicMember_const_GCed_a77d,
) -> *mut BasicMember_const_GCed_a77d {
    BasicMember_const_GCed_a77d::internal_ctor_T_c2f43(__location, other);
    __location
}

#[inline]
pub unsafe fn construct_at_0895(
    __location: *mut BasicPersistent<GCed, StrongPersistentPolicy>,
    other: *const BasicPersistent<GCed, StrongPersistentPolicy>,
    loc: SourceLocation,
) -> *mut BasicPersistent<GCed, StrongPersistentPolicy> {
    BasicPersistent::<GCed, StrongPersistentPolicy>::ctor_BasicPersistent_GCed_StrongPersistentPolicy_ref(
        __location, other, loc,
    );
    __location
}

#[inline]
pub unsafe fn construct_at_9ba0(
    __location: *mut BasicPersistent<GCed, WeakPersistentPolicy>,
    other: *const BasicPersistent<GCed, WeakPersistentPolicy>,
    loc: SourceLocation,
) -> *mut BasicPersistent<GCed, WeakPersistentPolicy> {
    BasicPersistent::<GCed, WeakPersistentPolicy>::ctor_BasicPersistent_GCed_WeakPersistentPolicy_ref(
        __location, other, loc,
    );
    __location
}

#[inline]
pub unsafe fn construct_at_799c(
    __location: *mut BasicPersistent<EphemeronKey, StrongPersistentPolicy>,
    raw: *mut EphemeronKey,
    loc: SourceLocation,
) -> *mut BasicPersistent<EphemeronKey, StrongPersistentPolicy> {
    BasicPersistent::<EphemeronKey, StrongPersistentPolicy>::ctor_EphemeronKey_ptr(__location, raw, loc);
    __location
}

#[inline]
pub unsafe fn construct_at_TestPlatform_ab38(
    __location: *mut TestPlatform,
    __args: *mut unique_ptr_DelegatingTracingController,
) -> *mut TestPlatform {
    TestPlatform::ctor(
        __location,
        __Cr_unique_ptr_TracingController_f7ec3::__Cr_new_T_192_5224d::<DelegatingTracingController>(__args),
    );
    __location
}

#[inline]
pub unsafe fn construct_at_35fe(
    __location: *mut DictionaryEntry<basic_string<i8>>,
    p1: *const DictionaryEntry<basic_string<i8>>,
) -> *mut DictionaryEntry<basic_string<i8>> {
    DictionaryEntry::<basic_string<i8>>::internal_ctor_DictionaryEntry_string_ref_ae5bf(__location, p1);
    __location
}

#[inline]
pub unsafe fn construct_at_4185(
    __location: *mut DictionaryEntry<basic_string<i8>>,
    p1: *mut DictionaryEntry<basic_string<i8>>,
) -> *mut DictionaryEntry<basic_string<i8>> {
    DictionaryEntry::<basic_string<i8>>::internal_ctor_DictionaryEntry_string_ref_722f1(__location, p1);
    __location
}

#[inline]
pub unsafe fn construct_at_31be(
    __location: *mut DictionaryEntry<vector_JsType>,
    p1: *const DictionaryEntry<vector_JsType>,
) -> *mut DictionaryEntry<vector_JsType> {
    DictionaryEntry::<vector_JsType>::ctor_DictionaryEntry_vector_u8_ref(__location, p1);
    __location
}

#[inline]
pub unsafe fn construct_at_FilePathAndData_0029(
    __location: *mut FilePathAndData,
    p1: *mut FilePathAndData,
) -> *mut FilePathAndData {
    FilePathAndData::ctor(__location, p1);
    __location
}

#[inline]
pub unsafe fn construct_at_FuzzTest_0e2f(
    __location: *mut FuzzTest,
    __args: *mut BasicTestInfo,
    __args_3: *mut AnyInvocable<Impl<CoreImpl_0_9a01>>,
) -> *mut FuzzTest {
    rt::temp!(t_2, BasicTestInfo);
    rt::temp!(t_3, AnyInvocable<Impl<CoreImpl_0_9a01>>);
    BasicTestInfo::internal_ctor_BasicTestInfo_ref_c7ff6(t_2.p(), __args);
    FuzzTest::ctor(__location, t_2.live(), {
        AnyInvocable::<Impl<CoreImpl_0_9a01>>::absl_ctor_AnyInvocable_fn_ref_11b32(t_3.p(), __args_3);
        t_3.live()
    });
    __location
}

#[inline]
pub unsafe fn construct_at_State_State_ptr(__location: *mut RegexpDFA_State) -> *mut RegexpDFA_State {
    RegexpDFA_State::ctor(__location);
    __location
}

#[inline]
pub unsafe fn construct_at_State_State_ptr_State_ref(
    __location: *mut RegexpDFA_State,
    p1: *const RegexpDFA_State,
) -> *mut RegexpDFA_State {
    RegexpDFA_State::ctor_State_ref(__location, p1);
    __location
}

#[inline]
pub unsafe fn construct_at_StateTransition_0a13(
    __location: *mut RegexpDFA_State_StateTransition,
    p1: *const RegexpDFA_State_StateTransition,
) -> *mut RegexpDFA_State_StateTransition {
    RegexpDFA_State_StateTransition::ctor(__location, p1);
    __location
}

#[inline]
pub unsafe fn __Cr_construct_at_ASTNode_ASTNode_ptr_ASTNode_ptr_ASTNode_ref_35_a8208(
    __location: *mut ASTNode,
    p1: *const ASTNode,
) -> *mut ASTNode {
    ASTNode::grammar_ctor_ASTNode_ref_b2e0b(__location, p1);
    __location
}

#[inline]
pub unsafe fn __Cr_construct_at_ASTNode_ASTNode_ptr_ASTNode_ptr_ASTNode_ref_35_d0418(
    __location: *mut ASTNode,
    p1: *mut ASTNode,
) -> *mut ASTNode {
    ASTNode::grammar_ctor_ASTNode_ref_82944(__location, p1);
    __location
}

#[inline]
pub unsafe fn __Cr_construct_at_IRObject_IRObject_ptr_IRObject_ptr_IRObject_ref_35_f9d2f(
    __location: *mut IRObject,
    p1: *const IRObject,
) -> *mut IRObject {
    IRObject::no_adl_ctor_IRObject_ref_3de0c(__location, p1);
    __location
}

#[inline]
pub unsafe fn __Cr_construct_at_IRObject_IRObject_ptr_IRObject_ptr_IRObject_ref_35_f771a(
    __location: *mut IRObject,
    p1: *mut IRObject,
) -> *mut IRObject {
    IRObject::no_adl_ctor_IRObject_ref_cf82d(__location, p1);
    __location
}

#[inline]
pub unsafe fn construct_at_b212(
    __location: *mut __hash_node_54df,
    __hash: usize,
    __na: allocator<__hash_node_54df>,
    __args: pair<i32, i32>,
) -> *mut __hash_node_54df {
    __hash_node_54df::ctor_a9fc(__location, __hash, __na, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_7270(
    __location: *mut __hash_node_5591,
    __hash: usize,
    __na: allocator<__hash_node_5591>,
    __args: piecewise_construct_t,
    __args_2: __Cr_tuple_39ed7<*mut i32>,
    __args_3: __Cr_tuple_ae173,
) -> *mut __hash_node_5591 {
    __hash_node_5591::ctor_d317(__location, __hash, __na, __args, __args_2, __args_3);
    __location
}

#[inline]
pub unsafe fn construct_at_e347(
    __location: *mut __hash_node<__hash_value_type_string_bool, pair_const_string_bool>,
    __hash: usize,
    __na: allocator_a10f,
    __args: *mut pair<*mut i8, bool>,
) -> *mut __hash_node<__hash_value_type_string_bool, pair_const_string_bool> {
    __hash_node::<__hash_value_type_string_bool, pair_const_string_bool>::ctor_017e(__location, __hash, __na, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_1ec2(
    __location: *mut __hash_node<__hash_value_type_string_i32, pair_const_string_i32>,
    __hash: usize,
    __na: allocator_5c83,
    __args: *mut pair_const_string_i32,
) -> *mut __hash_node<__hash_value_type_string_i32, pair_const_string_i32> {
    __hash_node::<__hash_value_type_string_i32, pair_const_string_i32>::ctor_5fc8(__location, __hash, __na, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_ac9e(
    __location: *mut __hash_node<__hash_value_type_string_unique_ptr_Entry, pair_const_string_unique_ptr_Entry>,
    __hash: usize,
    __na: allocator_5354,
    __args: *const i8,
    __args_2: *mut *mut rt::c_void,
) -> *mut __hash_node<__hash_value_type_string_unique_ptr_Entry, pair_const_string_unique_ptr_Entry> {
    __hash_node::<__hash_value_type_string_unique_ptr_Entry, pair_const_string_unique_ptr_Entry>::ctor_4619(
        __location, __hash, __na, __args, __args_2,
    );
    __location
}

#[inline]
pub unsafe fn construct_at_2dec(
    __location: *mut __hash_node<__hash_value_type_string_usize, pair_const_string_usize>,
    __hash: usize,
    __na: allocator_9476,
    __args: *mut basic_string<i8>,
    __args_2: *mut usize,
) -> *mut __hash_node<__hash_value_type_string_usize, pair_const_string_usize> {
    __hash_node::<__hash_value_type_string_usize, pair_const_string_usize>::ctor_86b6(
        __location, __hash, __na, __args, __args_2,
    );
    __location
}

#[inline]
pub unsafe fn construct_at_c8f7(
    __location: *mut __hash_node<__hash_value_type_string_CachedKey, pair_const_string_CachedKey>,
    __hash: usize,
    __na: allocator_1011,
    __args: piecewise_construct_t,
    __args_2: __Cr_tuple_39ed7<*const basic_string<i8>>,
    __args_3: __Cr_tuple_ae173,
) -> *mut __hash_node<__hash_value_type_string_CachedKey, pair_const_string_CachedKey> {
    __hash_node::<__hash_value_type_string_CachedKey, pair_const_string_CachedKey>::ctor_f960(
        __location, __hash, __na, __args, __args_2, __args_3,
    );
    __location
}

#[inline]
pub unsafe fn construct_at_da60(
    __location: *mut __hash_node_54bb,
    __hash: usize,
    __na: allocator<__hash_node_54bb>,
    __args: piecewise_construct_t,
    __args_2: __Cr_tuple_39ed7<*mut u32>,
    __args_3: __Cr_tuple_ae173,
) -> *mut __hash_node_54bb {
    __hash_node_54bb::ctor_f0ee(__location, __hash, __na, __args, __args_2, __args_3);
    __location
}

#[inline]
pub unsafe fn construct_at_09ce(
    __location: *mut __hash_node<__hash_value_type_usize_string, pair_const_usize_string>,
    __hash: usize,
    __na: allocator_9b15,
    __args: *mut pair_const_usize_string,
) -> *mut __hash_node<__hash_value_type_usize_string, pair_const_usize_string> {
    __hash_node::<__hash_value_type_usize_string, pair_const_usize_string>::ctor_f2c6(__location, __hash, __na, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_a40f(
    __location: *mut __tree_node___value_type_i32_i32_void_ptr,
    __na: allocator<__tree_node___value_type_i32_i32_void_ptr>,
    __args: piecewise_construct_t,
    __args_2: __Cr_tuple_39ed7<*mut i32>,
    __args_3: __Cr_tuple_39ed7<*const i32>,
) -> *mut __tree_node___value_type_i32_i32_void_ptr {
    __tree_node___value_type_i32_i32_void_ptr::ctor_f4c9(__location, __na, __args, __args_2, __args_3);
    __location
}

#[inline]
pub unsafe fn construct_at_4de2(
    __location: *mut __Cr___tree_node_c55ed<__value_type_i32_string, pair_const_i32_string>,
    __na: allocator_d23a,
    __args: piecewise_construct_t,
    __args_2: __Cr_tuple_39ed7<*mut i32>,
    __args_3: __Cr_tuple_ae173,
) -> *mut __Cr___tree_node_c55ed<__value_type_i32_string, pair_const_i32_string> {
    __Cr___tree_node_c55ed::<__value_type_i32_string, pair_const_i32_string>::ctor_6fbc(
        __location, __na, __args, __args_2, __args_3,
    );
    __location
}

#[inline]
pub unsafe fn construct_at_cab0(
    __location: *mut __Cr___tree_node_51565<__value_type_i32_MoveOnlyType_i32, pair_const_i32_MoveOnlyType_i32>,
    __na: allocator_e7c9,
    __args: piecewise_construct_t,
    __args_2: __Cr_tuple_39ed7<*const i32>,
    __args_3: __Cr_tuple_ae173,
) -> *mut __Cr___tree_node_51565<__value_type_i32_MoveOnlyType_i32, pair_const_i32_MoveOnlyType_i32> {
    __Cr___tree_node_51565::<__value_type_i32_MoveOnlyType_i32, pair_const_i32_MoveOnlyType_i32>::ctor_1c6c(
        __location, __na, __args, __args_2, __args_3,
    );
    __location
}

#[inline]
pub unsafe fn construct_at_5132(
    __location: *mut __Cr___tree_node_51565<__value_type_i32_MoveOnlyType_i32, pair_const_i32_MoveOnlyType_i32>,
    __na: allocator_e7c9,
    __args: *mut pair_const_i32_MoveOnlyType_i32,
) -> *mut __Cr___tree_node_51565<__value_type_i32_MoveOnlyType_i32, pair_const_i32_MoveOnlyType_i32> {
    __Cr___tree_node_51565::<__value_type_i32_MoveOnlyType_i32, pair_const_i32_MoveOnlyType_i32>::ctor_5a41(
        __location, __na, __args,
    );
    __location
}

#[inline]
pub unsafe fn construct_at_08b6(
    __location: *mut __Cr___tree_node_c55ed<__value_type_string_Value, pair_const_string_Value>,
    __na: allocator_856a,
    __args: *mut pair_const_string_Value,
) -> *mut __Cr___tree_node_c55ed<__value_type_string_Value, pair_const_string_Value> {
    __Cr___tree_node_c55ed::<__value_type_string_Value, pair_const_string_Value>::ctor_1372(__location, __na, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_f523(
    __location: *mut __Cr___tree_node_c55ed<__value_type_string_i32, pair_const_string_i32>,
    __na: allocator_ef50,
    __args: piecewise_construct_t,
    __args_2: __Cr_tuple_39ed7<*mut basic_string<i8>>,
    __args_3: __Cr_tuple_ae173,
) -> *mut __Cr___tree_node_c55ed<__value_type_string_i32, pair_const_string_i32> {
    __Cr___tree_node_c55ed::<__value_type_string_i32, pair_const_string_i32>::ctor_066d(
        __location, __na, __args, __args_2, __args_3,
    );
    __location
}

#[inline]
pub unsafe fn construct_at_2384(
    __location: *mut __Cr___tree_node_c55ed<__value_type_string_i32, pair_const_string_i32>,
    __na: allocator_ef50,
    __args: *mut pair_const_string_i32,
) -> *mut __Cr___tree_node_c55ed<__value_type_string_i32, pair_const_string_i32> {
    __Cr___tree_node_c55ed::<__value_type_string_i32, pair_const_string_i32>::ctor_ac4a(__location, __na, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_0bfc(
    __location: *mut __Cr___tree_node_c55ed<__value_type_string_ExportSnapshot, pair_const_string_ExportSnapshot>,
    __na: allocator_3e41,
    __args: *const basic_string<i8>,
    __args_2: *mut ModuleGraphTest_ExportSnapshot,
) -> *mut __Cr___tree_node_c55ed<__value_type_string_ExportSnapshot, pair_const_string_ExportSnapshot> {
    __Cr___tree_node_c55ed::<__value_type_string_ExportSnapshot, pair_const_string_ExportSnapshot>::ctor_e61b(
        __location, __na, __args, __args_2,
    );
    __location
}

#[inline]
pub unsafe fn construct_at_6c6f(
    __location: *mut __Cr___tree_node_c55ed<__value_type_string_Global_Module, pair_const_string_Global_Module>,
    __na: allocator_5891,
    __args: *mut basic_string<i8>,
    __args_2: *mut Global<Module>,
) -> *mut __Cr___tree_node_c55ed<__value_type_string_Global_Module, pair_const_string_Global_Module> {
    __Cr___tree_node_c55ed::<__value_type_string_Global_Module, pair_const_string_Global_Module>::ctor_e63b(
        __location, __na, __args, __args_2,
    );
    __location
}

#[inline]
pub unsafe fn construct_at_3f13(
    __location: *mut __Cr___tree_node_c55ed<__value_type_string_CapturedOperation, pair_const_string_CapturedOperation>,
    __na: allocator_f882,
    __args: piecewise_construct_t,
    __args_2: __Cr_tuple_39ed7<*const basic_string<i8>>,
    __args_3: __Cr_tuple_ae173,
) -> *mut __Cr___tree_node_c55ed<__value_type_string_CapturedOperation, pair_const_string_CapturedOperation> {
    __Cr___tree_node_c55ed::<__value_type_string_CapturedOperation, pair_const_string_CapturedOperation>::ctor_32b7(
        __location, __na, __args, __args_2, __args_3,
    );
    __location
}

#[inline]
pub unsafe fn construct_at_d919(
    __location: *mut __Cr___tree_node_c55ed<__value_type_string_CapturedOperation, pair_const_string_CapturedOperation>,
    __na: allocator_f882,
    __args: *mut pair_const_string_CapturedOperation,
) -> *mut __Cr___tree_node_c55ed<__value_type_string_CapturedOperation, pair_const_string_CapturedOperation> {
    __Cr___tree_node_c55ed::<__value_type_string_CapturedOperation, pair_const_string_CapturedOperation>::ctor_5f24(
        __location, __na, __args,
    );
    __location
}

#[inline]
pub unsafe fn construct_at_31f6(
    __location: *mut __Cr___tree_node_c55ed<__value_type_string_JsonValue, pair_const_string_JsonValue>,
    __na: allocator_4e6e,
    __args: piecewise_construct_t,
    __args_2: __Cr_tuple_39ed7<*mut basic_string<i8>>,
    __args_3: __Cr_tuple_ae173,
) -> *mut __Cr___tree_node_c55ed<__value_type_string_JsonValue, pair_const_string_JsonValue> {
    __Cr___tree_node_c55ed::<__value_type_string_JsonValue, pair_const_string_JsonValue>::ctor_720f(
        __location, __na, __args, __args_2, __args_3,
    );
    __location
}

#[inline]
pub unsafe fn construct_at_3acc(
    __location: *mut __tree_node___value_type_usize_bool_void_ptr,
    __na: allocator<__tree_node___value_type_usize_bool_void_ptr>,
    __args: piecewise_construct_t,
    __args_2: __Cr_tuple_39ed7<*const usize>,
    __args_3: __Cr_tuple_ae173,
) -> *mut __tree_node___value_type_usize_bool_void_ptr {
    __tree_node___value_type_usize_bool_void_ptr::ctor_873d(__location, __na, __args, __args_2, __args_3);
    __location
}

#[inline]
pub unsafe fn construct_at_3c76(
    __location: *mut __tree_node___value_type_usize_bool_void_ptr,
    __na: allocator<__tree_node___value_type_usize_bool_void_ptr>,
    __args: piecewise_construct_t,
    __args_2: __Cr_tuple_39ed7<*mut usize>,
    __args_3: __Cr_tuple_ae173,
) -> *mut __tree_node___value_type_usize_bool_void_ptr {
    __tree_node___value_type_usize_bool_void_ptr::ctor_89ce(__location, __na, __args, __args_2, __args_3);
    __location
}

#[inline]
pub unsafe fn construct_at_7fdd(
    __location: *mut __Cr___tree_node_c55ed<__value_type_usize_MoveOnlyType_usize, pair_const_usize_MoveOnlyType_usize>,
    __na: allocator_94d0,
    __args: *mut pair_const_usize_MoveOnlyType_usize,
) -> *mut __Cr___tree_node_c55ed<__value_type_usize_MoveOnlyType_usize, pair_const_usize_MoveOnlyType_usize> {
    __Cr___tree_node_c55ed::<__value_type_usize_MoveOnlyType_usize, pair_const_usize_MoveOnlyType_usize>::ctor_d9e5(
        __location, __na, __args,
    );
    __location
}

#[inline]
pub unsafe fn construct_at_1045(
    __location: *mut __Cr___tree_node_c55ed<__value_type_usize_MoveOnlyType_usize, pair_const_usize_MoveOnlyType_usize>,
    __na: allocator_94d0,
    __args: usize,
    __args_2: *mut MoveOnlyType<usize>,
) -> *mut __Cr___tree_node_c55ed<__value_type_usize_MoveOnlyType_usize, pair_const_usize_MoveOnlyType_usize> {
    __Cr___tree_node_c55ed::<__value_type_usize_MoveOnlyType_usize, pair_const_usize_MoveOnlyType_usize>::ctor_6dc5(
        __location, __na, __args, __args_2,
    );
    __location
}

#[inline]
pub unsafe fn construct_at_ab48(
    __location: *mut __Cr___tree_node_c55ed<__value_type_i32_string, pair_const_i32_string>,
    __na: allocator_d23a,
    __args: *mut pair_const_i32_string,
) -> *mut __Cr___tree_node_c55ed<__value_type_i32_string, pair_const_i32_string> {
    __Cr___tree_node_c55ed::<__value_type_i32_string, pair_const_i32_string>::ctor_60db(__location, __na, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_28bb(
    __location: *mut __union_1_0_CopyableAny_6f70,
    p1: in_place_index_t<2>,
    __args: *const __Cr_tuple_39ed7<list_tuple_string_CopyableAny>,
) -> *mut __union_1_0_CopyableAny_6f70 {
    __union_1_0_CopyableAny_6f70::ctor_2_ff77(__location, p1, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_2e10(
    __location: *mut __union_1_0_CopyableAny_6f70,
    p1: in_place_index_t<2>,
    __args: *mut __Cr_tuple_39ed7<list_tuple_string_CopyableAny>,
) -> *mut __union_1_0_CopyableAny_6f70 {
    __union_1_0_CopyableAny_6f70::ctor_2_4ed5(__location, p1, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_7ace(
    __location: *mut __union_1_0_CopyableAny_6f70,
    p1: in_place_index_t<1>,
    __args: *const __Cr_tuple_39ed7<list_CopyableAny>,
) -> *mut __union_1_0_CopyableAny_6f70 {
    __union_1_0_CopyableAny_6f70::ctor_1_tuple_list_CopyableAny_ref(__location, p1, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_1e19(
    __location: *mut __union_1_0_CopyableAny_6f70,
    p1: in_place_index_t<1>,
    __args: *mut __Cr_tuple_39ed7<list_CopyableAny>,
) -> *mut __union_1_0_CopyableAny_6f70 {
    __union_1_0_CopyableAny_6f70::ctor_1_tuple_list_CopyableAny(__location, p1, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_a6b6(
    __location: *mut __union_1_0_a1c4,
    p1: in_place_index_t<3>,
    __args: *const vector_JsType,
) -> *mut __union_1_0_a1c4 {
    __union_1_0_a1c4::ctor_3_vector_u8_ref(__location, p1, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_ae2e(
    __location: *mut __union_1_0_19a5,
    p1: in_place_index_t<3>,
    __args: *const vector_u16,
) -> *mut __union_1_0_19a5 {
    __union_1_0_19a5::ctor_3_vector_u16_ref(__location, p1, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_d892(
    __location: *mut __union_1_0_monostate_959e,
    p1: in_place_index_t<2>,
    __args: initializer_list<ASTNode>,
) -> *mut __union_1_0_monostate_959e {
    __union_1_0_monostate_959e::ctor_2_initializer_list_ASTNode_ref(__location, p1, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_ec0c(
    __location: *mut __union_1_0_monostate_959e,
    p1: in_place_index_t<2>,
    __args: *const vector_ASTNode,
) -> *mut __union_1_0_monostate_959e {
    __union_1_0_monostate_959e::__variant_detail_ctor_2_vector_ASTNode_ref_in_place_index_t_2_vector_ASTNode_ref_726_eb0db(__location, p1, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_8341(
    __location: *mut __union_1_0_monostate_959e,
    p1: in_place_index_t<1>,
    __args: *const __Cr_vector_Edge_d92ad,
) -> *mut __union_1_0_monostate_959e {
    __union_1_0_monostate_959e::__variant_detail_ctor_1_vector_Edge_ref_in_place_index_t_1_vector_Edge_ref_726_54808(
        __location, p1, __args,
    );
    __location
}

#[inline]
pub unsafe fn construct_at_4c02(
    __location: *mut __union_1_0_monostate_959e,
    p1: in_place_index_t<1>,
    __args: *mut __Cr_vector_Edge_d92ad,
) -> *mut __union_1_0_monostate_959e {
    __union_1_0_monostate_959e::__variant_detail_ctor_1_vector_Edge_ref_in_place_index_t_1_vector_Edge_ref_726_b5cb7(
        __location, p1, __args,
    );
    __location
}

#[inline]
pub unsafe fn construct_at_d6b2(
    __location: *mut __union_1_0_monostate_3ca4,
    p1: in_place_index_t<3>,
) -> *mut __union_1_0_monostate_3ca4 {
    __union_1_0_monostate_3ca4::ctor_3(__location, p1);
    __location
}

#[inline]
pub unsafe fn construct_at_75cb(
    __location: *mut __union_1_0_monostate_3ca4,
    p1: in_place_index_t<3>,
    __args: *const basic_string<i8>,
) -> *mut __union_1_0_monostate_3ca4 {
    __union_1_0_monostate_3ca4::ctor_3_string_ref(__location, p1, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_93aa(
    __location: *mut __union_1_0_monostate_3ca4,
    p1: in_place_index_t<3>,
    __args: *mut basic_string<i8>,
) -> *mut __union_1_0_monostate_3ca4 {
    __union_1_0_monostate_3ca4::ctor_3_string(__location, p1, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_3ab9(
    __location: *mut __union_1_0_monostate_3ca4,
    p1: in_place_index_t<4>,
    __args: *const vector_IRObject,
) -> *mut __union_1_0_monostate_3ca4 {
    __union_1_0_monostate_3ca4::ctor_4_vector_IRObject_ref(__location, p1, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_5332(
    __location: *mut __union_1_0_88a5,
    p1: in_place_index_t<0>,
    __args: *const tuple_4b37,
) -> *mut __union_1_0_88a5 {
    __union_1_0_88a5::ctor_812e(__location, p1, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_ea70(
    __location: *mut __union_1_0_88a5,
    p1: in_place_index_t<0>,
    __args: *mut tuple_4b37,
) -> *mut __union_1_0_88a5 {
    __union_1_0_88a5::ctor_e577(__location, p1, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_b7b3(
    __location: *mut __union_1_0_88a5,
    p1: in_place_index_t<1>,
    __args: *const __Cr_tuple_39ed7<list_c801>,
) -> *mut __union_1_0_88a5 {
    __union_1_0_88a5::ctor_1_f544(__location, p1, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_b56a(
    __location: *mut __union_1_0_88a5,
    p1: in_place_index_t<1>,
    __args: *mut __Cr_tuple_39ed7<list_c801>,
) -> *mut __union_1_0_88a5 {
    __union_1_0_88a5::ctor_1_e211(__location, p1, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_ae8d(
    __location: *mut __union_1_0_48b1,
    p1: in_place_index_t<0>,
    __args: *const tuple_7018,
) -> *mut __union_1_0_48b1 {
    __union_1_0_48b1::ctor_d5b5(__location, p1, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_f6ab(
    __location: *mut __union_1_0_48b1,
    p1: in_place_index_t<0>,
    __args: *mut tuple_7018,
) -> *mut __union_1_0_48b1 {
    __union_1_0_48b1::ctor_4a4f(__location, p1, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_9937(
    __location: *mut __union_1_0_48b1,
    p1: in_place_index_t<1>,
    __args: *const tuple_7018,
) -> *mut __union_1_0_48b1 {
    __union_1_0_48b1::ctor_1_62e8(__location, p1, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_a8fb(
    __location: *mut __union_1_0_48b1,
    p1: in_place_index_t<1>,
    __args: *mut tuple_7018,
) -> *mut __union_1_0_48b1 {
    __union_1_0_48b1::ctor_1_0878(__location, p1, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_0c45(
    __location: *mut __union_1_0_FunctionType_3b3d,
    p1: in_place_index_t<0>,
    __args: *const FunctionType,
) -> *mut __union_1_0_FunctionType_3b3d {
    __union_1_0_FunctionType_3b3d::ctor_FunctionType_ref(__location, p1, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_9f9d(
    __location: *mut __union_1_0_FunctionType_3b3d,
    p1: in_place_index_t<1>,
    __args: *const StructType,
) -> *mut __union_1_0_FunctionType_3b3d {
    __union_1_0_FunctionType_3b3d::ctor_1_StructType_ref(__location, p1, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_list_CopyableAny_6fa3(
    __location: *mut list_CopyableAny,
    __c: *const list_CopyableAny,
) -> *mut list_CopyableAny {
    list_CopyableAny::ctor_list_CopyableAny_ref(__location, __c);
    __location
}

#[inline]
pub unsafe fn construct_at_58e2(
    __location: *mut list_ElementOfImplCorpusType,
    __c: *const list_ElementOfImplCorpusType,
) -> *mut list_ElementOfImplCorpusType {
    list_ElementOfImplCorpusType::ctor_list_ElementOfImplCorpusType_ref(__location, __c);
    __location
}

#[inline]
pub unsafe fn construct_at_list_i32_list_i32_ptr(__location: *mut list_i32, __c: *const list_i32) -> *mut list_i32 {
    list_i32::ctor_list_i32_ref(__location, __c);
    __location
}

#[inline]
pub unsafe fn construct_at_77bf(__location: *mut list_6dd3, __c: *const list_6dd3) -> *mut list_6dd3 {
    list_6dd3::ctor_list_6dd3_ref(__location, __c);
    __location
}

#[inline]
pub unsafe fn construct_at_93cc(
    __location: *mut list_tuple_string_CopyableAny,
    __c: *const list_tuple_string_CopyableAny,
) -> *mut list_tuple_string_CopyableAny {
    list_tuple_string_CopyableAny::ctor_list_tuple_string_CopyableAny_ref(__location, __c);
    __location
}

#[inline]
pub unsafe fn construct_at_57b4(__location: *mut list_c7b7, __c: *const list_c7b7) -> *mut list_c7b7 {
    list_c7b7::ctor_list_c7b7_ref(__location, __c);
    __location
}

#[inline]
pub unsafe fn construct_at_74e7(__location: *mut list_24c3, __c: *const list_24c3) -> *mut list_24c3 {
    list_24c3::__Cr_ctor_list_24c3_ref_889f8(__location, __c);
    __location
}

#[inline]
pub unsafe fn construct_at_5e0a(__location: *mut list_24c3, __c: *mut list_24c3) -> *mut list_24c3 {
    list_24c3::__Cr_ctor_list_24c3_ref_6e85b(__location, __c);
    __location
}

#[inline]
pub unsafe fn construct_at_map_i32_i32_map_i32_i32_ptr(__location: *mut map_i32_i32) -> *mut map_i32_i32 {
    map_i32_i32::ctor(__location);
    __location
}

#[inline]
pub unsafe fn construct_at_map_i32_i32_map_i32_i32_ptr_map_i32_i32_ref(
    __location: *mut map_i32_i32,
    __m: *mut map_i32_i32,
) -> *mut map_i32_i32 {
    map_i32_i32::ctor_T(__location, __m);
    __location
}

#[inline]
pub unsafe fn construct_at_optional_ASTNode_cac7(
    __location: *mut __Cr_optional_695cf<ASTNode, __optional_move_base_ASTNode_0>,
    p1: *mut __Cr_optional_695cf<ASTNode, __optional_move_base_ASTNode_0>,
) -> *mut __Cr_optional_695cf<ASTNode, __optional_move_base_ASTNode_0> {
    __Cr_optional_695cf::<ASTNode, __optional_move_base_ASTNode_0>::ctor_optional_ASTNode_ref(__location, p1);
    __location
}

#[inline]
pub unsafe fn construct_at_003a(
    __location: *mut pair_const_i32_string,
    __pc: piecewise_construct_t,
    __first_args: __Cr_tuple_39ed7<*mut i32>,
    __second_args: __Cr_tuple_ae173,
) -> *mut pair_const_i32_string {
    pair_const_i32_string::__Cr_ctor_i32_ref_piecewise_construct_t_tuple_i32_ref_tuple_213_05256(
        __location,
        __pc,
        __first_args,
        __second_args,
    );
    __location
}

#[inline]
pub unsafe fn construct_at_5010(
    __location: *mut pair_const_i32_MoveOnlyType_i32,
    p1: *mut pair_const_i32_MoveOnlyType_i32,
) -> *mut pair_const_i32_MoveOnlyType_i32 {
    pair_const_i32_MoveOnlyType_i32::ctor_pair_const_i32_MoveOnlyType_i32_ref(__location, p1);
    __location
}

#[inline]
pub unsafe fn construct_at_12ac(
    __location: *mut pair<i32, String16>,
    __pc: piecewise_construct_t,
    __first_args: __Cr_tuple_39ed7<*mut i32>,
    __second_args: __Cr_tuple_ae173,
) -> *mut pair<i32, String16> {
    pair::<i32, String16>::__Cr_ctor_i32_ref_piecewise_construct_t_tuple_i32_ref_tuple_213_0e203(
        __location,
        __pc,
        __first_args,
        __second_args,
    );
    __location
}

#[inline]
pub unsafe fn construct_at_62e7(
    __location: *mut pair_const_string_Value,
    __p: *mut pair_const_string_Value,
) -> *mut pair_const_string_Value {
    pair_const_string_Value::ctor_string_Value_0(__location, __p);
    __location
}

#[inline]
pub unsafe fn construct_at_2bc9(
    __location: *mut pair_const_string_bool,
    __p: *mut pair<*mut i8, bool>,
) -> *mut pair_const_string_bool {
    pair_const_string_bool::ctor_i8_ptr_bool_0(__location, __p);
    __location
}

#[inline]
pub unsafe fn construct_at_88b3(
    __location: *mut pair_const_string_unique_ptr_Entry,
    __u1: *const i8,
    __u2: *mut *mut rt::c_void,
) -> *mut pair_const_string_unique_ptr_Entry {
    pair_const_string_unique_ptr_Entry::ctor_i8_ptr_ref_mutrtcvoid_0(__location, __u1, __u2);
    __location
}

#[inline]
pub unsafe fn construct_at_9960(
    __location: *mut pair_const_string_Global_Module,
    __u1: *mut basic_string<i8>,
    __u2: *mut Global<Module>,
) -> *mut pair_const_string_Global_Module {
    pair_const_string_Global_Module::ctor_string_ref_Global_Module_0(__location, __u1, __u2);
    __location
}

#[inline]
pub unsafe fn construct_at_f7f7(
    __location: *mut pair_const_string_CapturedOperation,
    __pc: piecewise_construct_t,
    __first_args: __Cr_tuple_39ed7<*const basic_string<i8>>,
    __second_args: __Cr_tuple_ae173,
) -> *mut pair_const_string_CapturedOperation {
    pair_const_string_CapturedOperation::__Cr_ctor_string_ref_piecewise_construct_t_tuple_string_ref_tuple_21_fb2fe(
        __location,
        __pc,
        __first_args,
        __second_args,
    );
    __location
}

#[inline]
pub unsafe fn construct_at_be9e(
    __location: *mut pair_const_string_CapturedOperation,
    p1: *mut pair_const_string_CapturedOperation,
) -> *mut pair_const_string_CapturedOperation {
    pair_const_string_CapturedOperation::ctor_pair_const_string_CapturedOperation_ref(__location, p1);
    __location
}

#[inline]
pub unsafe fn construct_at_2481(
    __location: *mut pair_const_string_CachedKey,
    __pc: piecewise_construct_t,
    __first_args: __Cr_tuple_39ed7<*const basic_string<i8>>,
    __second_args: __Cr_tuple_ae173,
) -> *mut pair_const_string_CachedKey {
    pair_const_string_CachedKey::__Cr_ctor_string_ref_piecewise_construct_t_tuple_string_ref_tuple_21_d7b0e(
        __location,
        __pc,
        __first_args,
        __second_args,
    );
    __location
}

#[inline]
pub unsafe fn construct_at_c81e(
    __location: *mut pair_const_string_JsonValue,
    __pc: piecewise_construct_t,
    __first_args: __Cr_tuple_39ed7<*mut basic_string<i8>>,
    __second_args: __Cr_tuple_ae173,
) -> *mut pair_const_string_JsonValue {
    pair_const_string_JsonValue::__Cr_ctor_string_ref_piecewise_construct_t_tuple_string_ref_tuple_21_7e249(
        __location,
        __pc,
        __first_args,
        __second_args,
    );
    __location
}

#[inline]
pub unsafe fn construct_at_2435(
    __location: *mut pair_const_usize_MoveOnlyType_usize,
    __u1: usize,
    __u2: *mut MoveOnlyType<usize>,
) -> *mut pair_const_usize_MoveOnlyType_usize {
    pair_const_usize_MoveOnlyType_usize::ctor_usize_ref_MoveOnlyType_usize_0(__location, __u1, __u2);
    __location
}

#[inline]
pub unsafe fn construct_at_abf8(
    __location: *mut pair_const_usize_MoveOnlyType_usize,
    p1: *mut pair_const_usize_MoveOnlyType_usize,
) -> *mut pair_const_usize_MoveOnlyType_usize {
    pair_const_usize_MoveOnlyType_usize::ctor_pair_const_usize_MoveOnlyType_usize_ref(__location, p1);
    __location
}

#[inline]
pub unsafe fn construct_at_7b14(
    __location: *mut pair_const_string_f1fd,
    p1: *mut pair_const_string_f1fd,
) -> *mut pair_const_string_f1fd {
    pair_const_string_f1fd::ctor_pair_string_unique_ptr_MoveOnlyAny_ref(__location, p1);
    __location
}

#[inline]
pub unsafe fn construct_at_208a(
    __location: *mut pair<vector_i32, vector_i32>,
    p1: *const pair<vector_i32, vector_i32>,
) -> *mut pair<vector_i32, vector_i32> {
    pair::<vector_i32, vector_i32>::ctor_pair_vector_i32_vector_i32_ref(__location, p1);
    __location
}

#[inline]
pub unsafe fn construct_at_b904(__location: *mut pair_3bd7, p1: *const pair_3bd7) -> *mut pair_3bd7 {
    pair_3bd7::ctor_pair_3bd7_ref(__location, p1);
    __location
}

#[inline]
pub unsafe fn construct_at_pair_u32_string_ed4c(
    __location: *mut pair_const_u32_string,
    __u1: u32,
    __u2: *mut basic_string<i8>,
) -> *mut pair_const_u32_string {
    pair_const_u32_string::__Cr_ctor_T_string_ref_155_39b8d(__location, __u1, __u2);
    __location
}

#[inline]
pub unsafe fn construct_at_string_view_517b(
    __location: *mut basic_string_view<i8, char_traits_i8>,
    __args: *const basic_string<i8>,
) -> *mut basic_string_view<i8, char_traits_i8> {
    rt::new_at(__location, <basic_string<i8>>::to_string_view(__args))
}

#[inline]
pub unsafe fn construct_at_string_view_ae7d(
    __location: *mut basic_string_view<i8, char_traits_i8>,
    __args: Splitter_ByChar_AllowEmpty_string_view_ConvertToContainer_vector_string_view_string_view_call_raw_view,
) -> *mut basic_string_view<i8, char_traits_i8> {
    rt::new_at(__location, __args.to_string_view())
}

#[inline]
pub unsafe fn construct_at_c14a(__location: *mut tuple_8723, p1: *const tuple_8723) -> *mut tuple_8723 {
    tuple_8723::__Cr_ctor_tuple_8723_ref_5f181(__location, p1);
    __location
}

#[inline]
pub unsafe fn construct_at_2abc(__location: *mut tuple_8723, p1: *mut tuple_8723) -> *mut tuple_8723 {
    tuple_8723::__Cr_ctor_tuple_8723_ref_0bd1f(__location, p1);
    __location
}

#[inline]
pub unsafe fn construct_at_1705(
    __location: *mut tuple_ASTNode_CopyableAny_CopyableAny,
    p1: *const tuple_ASTNode_CopyableAny_CopyableAny,
) -> *mut tuple_ASTNode_CopyableAny_CopyableAny {
    tuple_ASTNode_CopyableAny_CopyableAny::__Cr_ctor_tuple_ASTNode_CopyableAny_CopyableAny_ref_113fd(__location, p1);
    __location
}

#[inline]
pub unsafe fn construct_at_dad2(
    __location: *mut tuple_ASTNode_CopyableAny_CopyableAny,
    p1: *mut tuple_ASTNode_CopyableAny_CopyableAny,
) -> *mut tuple_ASTNode_CopyableAny_CopyableAny {
    tuple_ASTNode_CopyableAny_CopyableAny::__Cr_ctor_tuple_ASTNode_CopyableAny_CopyableAny_ref_3ee67(__location, p1);
    __location
}

#[inline]
pub unsafe fn construct_at_5ae3(
    __location: *mut tuple_i32_i32_vector_u8_bool,
    p1: *const tuple_i32_i32_vector_u8_bool,
) -> *mut tuple_i32_i32_vector_u8_bool {
    tuple_i32_i32_vector_u8_bool::ctor_tuple_i32_i32_vector_u8_bool_ref(__location, p1);
    __location
}

#[inline]
pub unsafe fn construct_at_dc19(
    __location: *mut tuple_i32_i32_vector_u8,
    p1: *const tuple_i32_i32_vector_u8,
) -> *mut tuple_i32_i32_vector_u8 {
    tuple_i32_i32_vector_u8::ctor_tuple_i32_i32_vector_u8_ref(__location, p1);
    __location
}

#[inline]
pub unsafe fn construct_at_b354(
    __location: *mut __Cr_tuple_39ed7<list_CopyableAny>,
    p1: *const __Cr_tuple_39ed7<list_CopyableAny>,
) -> *mut __Cr_tuple_39ed7<list_CopyableAny> {
    __Cr_tuple_39ed7::<list_CopyableAny>::ctor_tuple_list_CopyableAny_ref(__location, p1);
    __location
}

#[inline]
pub unsafe fn construct_at_b000(
    __location: *mut tuple_list_i32_list_i32,
    p1: *const tuple_list_i32_list_i32,
) -> *mut tuple_list_i32_list_i32 {
    tuple_list_i32_list_i32::__Cr_ctor_tuple_list_i32_list_i32_ref_f1df1(__location, p1);
    __location
}

#[inline]
pub unsafe fn construct_at_26b0(
    __location: *mut tuple_list_i32_list_i32,
    p1: *mut tuple_list_i32_list_i32,
) -> *mut tuple_list_i32_list_i32 {
    tuple_list_i32_list_i32::__Cr_ctor_tuple_list_i32_list_i32_ref_50bfa(__location, p1);
    __location
}

#[inline]
pub unsafe fn construct_at_a96b(__location: *mut tuple_fff1, p1: *const tuple_fff1) -> *mut tuple_fff1 {
    tuple_fff1::__Cr_ctor_tuple_fff1_ref_617e5(__location, p1);
    __location
}

#[inline]
pub unsafe fn construct_at_2b67(__location: *mut tuple_fff1, p1: *mut tuple_fff1) -> *mut tuple_fff1 {
    tuple_fff1::__Cr_ctor_tuple_fff1_ref_50875(__location, p1);
    __location
}

#[inline]
pub unsafe fn construct_at_68a2(
    __location: *mut __Cr_tuple_39ed7<list_tuple_string_CopyableAny>,
    p1: *const __Cr_tuple_39ed7<list_tuple_string_CopyableAny>,
) -> *mut __Cr_tuple_39ed7<list_tuple_string_CopyableAny> {
    __Cr_tuple_39ed7::<list_tuple_string_CopyableAny>::ctor_tuple_list_tuple_string_CopyableAny_ref(__location, p1);
    __location
}

#[inline]
pub unsafe fn construct_at_e7b9(__location: *mut tuple_4b37, p1: *const tuple_4b37) -> *mut tuple_4b37 {
    tuple_4b37::__Cr_ctor_tuple_4b37_ref_5ff42(__location, p1);
    __location
}

#[inline]
pub unsafe fn construct_at_21db(__location: *mut tuple_4b37, p1: *mut tuple_4b37) -> *mut tuple_4b37 {
    tuple_4b37::__Cr_ctor_tuple_4b37_ref_9744f(__location, p1);
    __location
}

#[inline]
pub unsafe fn construct_at_d9b8(__location: *mut tuple_7018, p1: *const tuple_7018) -> *mut tuple_7018 {
    tuple_7018::__Cr_ctor_tuple_7018_ref_376aa(__location, p1);
    __location
}

#[inline]
pub unsafe fn construct_at_ca8e(__location: *mut tuple_7018, p1: *mut tuple_7018) -> *mut tuple_7018 {
    tuple_7018::__Cr_ctor_tuple_7018_ref_8c52f(__location, p1);
    __location
}

#[inline]
pub unsafe fn construct_at_35d3(
    __location: *mut __Cr_tuple_39ed7<list_c801>,
    p1: *const __Cr_tuple_39ed7<list_c801>,
) -> *mut __Cr_tuple_39ed7<list_c801> {
    __Cr_tuple_39ed7::<list_c801>::ctor_tuple_a178_ref(__location, p1);
    __location
}

#[inline]
pub unsafe fn construct_at_fa3f(__location: *mut tuple_5bd2, p1: *const tuple_5bd2) -> *mut tuple_5bd2 {
    tuple_5bd2::__Cr_ctor_tuple_5bd2_ref_8f14c(__location, p1);
    __location
}

#[inline]
pub unsafe fn construct_at_6c57(__location: *mut tuple_5bd2, p1: *mut tuple_5bd2) -> *mut tuple_5bd2 {
    tuple_5bd2::__Cr_ctor_tuple_5bd2_ref_16550(__location, p1);
    __location
}

#[inline]
pub unsafe fn construct_at_89fe(
    __location: *mut __Cr_tuple_39ed7<list_24c3>,
    p1: *const __Cr_tuple_39ed7<list_24c3>,
) -> *mut __Cr_tuple_39ed7<list_24c3> {
    __Cr_tuple_39ed7::<list_24c3>::__Cr_ctor_tuple_44cc_ref_05ed5(__location, p1);
    __location
}

#[inline]
pub unsafe fn construct_at_3ffc(
    __location: *mut __Cr_tuple_39ed7<list_24c3>,
    p1: *mut __Cr_tuple_39ed7<list_24c3>,
) -> *mut __Cr_tuple_39ed7<list_24c3> {
    __Cr_tuple_39ed7::<list_24c3>::__Cr_ctor_tuple_44cc_ref_da1a7(__location, p1);
    __location
}

#[inline]
pub unsafe fn construct_at_43b9(
    __location: *mut tuple_string_CopyableAny,
    p1: *const tuple_string_CopyableAny,
) -> *mut tuple_string_CopyableAny {
    tuple_string_CopyableAny::__Cr_ctor_tuple_string_CopyableAny_ref_71026(__location, p1);
    __location
}

#[inline]
pub unsafe fn construct_at_54c1(
    __location: *mut tuple_string_CopyableAny,
    p1: *mut tuple_string_CopyableAny,
) -> *mut tuple_string_CopyableAny {
    tuple_string_CopyableAny::__Cr_ctor_tuple_string_CopyableAny_ref_1373a(__location, p1);
    __location
}

#[inline]
pub unsafe fn construct_at_bda7(
    __location: *mut tuple_string_string,
    p1: *const tuple_string_string,
) -> *mut tuple_string_string {
    tuple_string_string::__Cr_ctor_tuple_string_string_ref_f5f54(__location, p1);
    __location
}

#[inline]
pub unsafe fn construct_at_a8d3(
    __location: *mut tuple_string_string,
    p1: *mut tuple_string_string,
) -> *mut tuple_string_string {
    tuple_string_string::__Cr_ctor_tuple_string_string_ref_a0b05(__location, p1);
    __location
}

#[inline]
pub unsafe fn construct_at_tuple_string_tuple_string_ptr(
    __location: *mut __Cr_tuple_39ed7<basic_string<i8>>,
    __u: *mut basic_string<i8>,
) -> *mut __Cr_tuple_39ed7<basic_string<i8>> {
    __Cr_tuple_39ed7::<basic_string<i8>>::ctor_string_0(__location, __u);
    __location
}

#[inline]
pub unsafe fn __Cr_construct_at_tuple_string_tuple_string_ptr_tuple_string_ptr_tuple_string_ref_35_73a7c(
    __location: *mut __Cr_tuple_39ed7<basic_string<i8>>,
    p1: *const __Cr_tuple_39ed7<basic_string<i8>>,
) -> *mut __Cr_tuple_39ed7<basic_string<i8>> {
    __Cr_tuple_39ed7::<basic_string<i8>>::__Cr_ctor_tuple_string_ref_07300(__location, p1);
    __location
}

#[inline]
pub unsafe fn __Cr_construct_at_tuple_string_tuple_string_ptr_tuple_string_ptr_tuple_string_ref_35_f6db4(
    __location: *mut __Cr_tuple_39ed7<basic_string<i8>>,
    p1: *mut __Cr_tuple_39ed7<basic_string<i8>>,
) -> *mut __Cr_tuple_39ed7<basic_string<i8>> {
    __Cr_tuple_39ed7::<basic_string<i8>>::__Cr_ctor_tuple_string_ref_0aaaf(__location, p1);
    __location
}

#[inline]
pub unsafe fn construct_at_3cec(
    __location: *mut __Cr_tuple_39ed7<tuple_fff1>,
    p1: *const __Cr_tuple_39ed7<tuple_fff1>,
) -> *mut __Cr_tuple_39ed7<tuple_fff1> {
    __Cr_tuple_39ed7::<tuple_fff1>::__Cr_ctor_tuple_59d1_ref_3f4db(__location, p1);
    __location
}

#[inline]
pub unsafe fn construct_at_1886(
    __location: *mut __Cr_tuple_39ed7<tuple_fff1>,
    p1: *mut __Cr_tuple_39ed7<tuple_fff1>,
) -> *mut __Cr_tuple_39ed7<tuple_fff1> {
    __Cr_tuple_39ed7::<tuple_fff1>::__Cr_ctor_tuple_59d1_ref_9f9d3(__location, p1);
    __location
}

#[inline]
pub unsafe fn construct_at_f3f4(__location: *mut tuple_d73d, p1: *const tuple_d73d) -> *mut tuple_d73d {
    tuple_d73d::__Cr_ctor_tuple_d73d_ref_8c89c(__location, p1);
    __location
}

#[inline]
pub unsafe fn construct_at_5598(__location: *mut tuple_d73d, p1: *mut tuple_d73d) -> *mut tuple_d73d {
    tuple_d73d::__Cr_ctor_tuple_d73d_ref_b9fff(__location, p1);
    __location
}

#[inline]
pub unsafe fn construct_at_61a4(
    __location: *mut tuple_vector_i32_i32,
    p1: *const tuple_vector_i32_i32,
) -> *mut tuple_vector_i32_i32 {
    tuple_vector_i32_i32::ctor_tuple_vector_i32_i32_ref(__location, p1);
    __location
}

#[inline]
pub unsafe fn construct_at_7ca0(
    __location: *mut variant_CopyableAny_dc04,
    p1: *const variant_CopyableAny_dc04,
) -> *mut variant_CopyableAny_dc04 {
    variant_CopyableAny_dc04::__Cr_ctor_variant_CopyableAny_dc04_ref_1c58e(__location, p1);
    __location
}

#[inline]
pub unsafe fn construct_at_8d6d(
    __location: *mut variant_CopyableAny_dc04,
    p1: *mut variant_CopyableAny_dc04,
) -> *mut variant_CopyableAny_dc04 {
    variant_CopyableAny_dc04::__Cr_ctor_variant_CopyableAny_dc04_ref_29f64(__location, p1);
    __location
}

#[inline]
pub unsafe fn construct_at_c330(
    __location: *mut variant_CopyableAny_f486,
    p1: in_place_index_t<2>,
    __args: *mut __Cr_tuple_39ed7<list_tuple_string_CopyableAny>,
) -> *mut variant_CopyableAny_f486 {
    variant_CopyableAny_f486::ctor_2_88f0(__location, p1, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_9d48(
    __location: *mut variant_CopyableAny_f486,
    p1: in_place_index_t<1>,
    __args: *mut __Cr_tuple_39ed7<list_CopyableAny>,
) -> *mut variant_CopyableAny_f486 {
    variant_CopyableAny_f486::ctor_1_a546(__location, p1, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_81f9(
    __location: *mut variant_CopyableAny_f486,
    p1: *const variant_CopyableAny_f486,
) -> *mut variant_CopyableAny_f486 {
    variant_CopyableAny_f486::__Cr_ctor_variant_CopyableAny_f486_ref_ec8df(__location, p1);
    __location
}

#[inline]
pub unsafe fn construct_at_db13(
    __location: *mut variant_CopyableAny_f486,
    p1: *mut variant_CopyableAny_f486,
) -> *mut variant_CopyableAny_f486 {
    variant_CopyableAny_f486::__Cr_ctor_variant_CopyableAny_f486_ref_4af43(__location, p1);
    __location
}

#[inline]
pub unsafe fn construct_at_6744(__location: *mut variant_d3fa, p1: *const variant_d3fa) -> *mut variant_d3fa {
    variant_d3fa::__Cr_ctor_variant_d3fa_ref_ed424(__location, p1);
    __location
}

#[inline]
pub unsafe fn construct_at_5988(__location: *mut variant_d3fa, p1: *mut variant_d3fa) -> *mut variant_d3fa {
    variant_d3fa::__Cr_ctor_variant_d3fa_ref_a55b2(__location, p1);
    __location
}

#[inline]
pub unsafe fn construct_at_a80e(__location: *mut variant_e1d0, p1: *const variant_e1d0) -> *mut variant_e1d0 {
    variant_e1d0::__Cr_ctor_variant_e1d0_ref_36fee(__location, p1);
    __location
}

#[inline]
pub unsafe fn construct_at_8dc3(__location: *mut variant_e1d0, p1: *mut variant_e1d0) -> *mut variant_e1d0 {
    variant_e1d0::__Cr_ctor_variant_e1d0_ref_67dd9(__location, p1);
    __location
}

#[inline]
pub unsafe fn construct_at_0ab5(__location: *mut variant_00fe, p1: *const variant_00fe) -> *mut variant_00fe {
    variant_00fe::__Cr_ctor_variant_00fe_ref_b09a4(__location, p1);
    __location
}

#[inline]
pub unsafe fn construct_at_673f(__location: *mut variant_00fe, p1: *mut variant_00fe) -> *mut variant_00fe {
    variant_00fe::__Cr_ctor_variant_00fe_ref_5fe48(__location, p1);
    __location
}

#[inline]
pub unsafe fn construct_at_753f(
    __location: *mut variant_37e9,
    p1: in_place_index_t<0>,
    __args: *mut tuple_7018,
) -> *mut variant_37e9 {
    variant_37e9::ctor_0_a8bc(__location, p1, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_00ab(
    __location: *mut variant_37e9,
    p1: in_place_index_t<1>,
    __args: *mut tuple_7018,
) -> *mut variant_37e9 {
    variant_37e9::ctor_1_74df(__location, p1, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_92d1(__location: *mut variant_37e9, p1: *const variant_37e9) -> *mut variant_37e9 {
    variant_37e9::__Cr_ctor_variant_37e9_ref_5773c(__location, p1);
    __location
}

#[inline]
pub unsafe fn construct_at_9404(__location: *mut variant_37e9, p1: *mut variant_37e9) -> *mut variant_37e9 {
    variant_37e9::__Cr_ctor_variant_37e9_ref_4c451(__location, p1);
    __location
}

#[inline]
pub unsafe fn construct_at_vector_bool_vector_bool_ptr(
    __location: *mut vector_bool,
    __v: *const vector_bool,
) -> *mut vector_bool {
    vector_bool::ctor_vector_bool_ref(__location, __v);
    __location
}

#[inline]
pub unsafe fn construct_at_vector_string_vector_string_ptr(
    __location: *mut vector_string,
    __x: *const vector_string,
) -> *mut vector_string {
    vector_string::__Cr_ctor_vector_string_ref_80f08(__location, __x);
    __location
}

#[inline]
pub unsafe fn construct_at_vector_u16_vector_u16_ptr(
    __location: *mut vector_u16,
    __first: __wrap_iter<*const u16>,
    __last: __wrap_iter<*const u16>,
) -> *mut vector_u16 {
    vector_u16::__Cr_ctor_T_T_211_49019(__location, __first, __last);
    __location
}

#[inline]
pub unsafe fn construct_at_IsolateWrapper_8127(
    __location: *mut IsolateWrapper,
    counters_mode: CountersMode,
    use_statically_set_cpp_heap: bool,
) -> *mut IsolateWrapper {
    IsolateWrapper::ctor(__location, counters_mode, use_statically_set_cpp_heap);
    __location
}

#[inline]
pub unsafe fn construct_at_bb57(
    __location: *mut TracedReference<Object>,
    isolate: *mut Isolate,
    that: Local<Object>,
) -> *mut TracedReference<Object> {
    TracedReference::<Object>::ctor_Isolate_ptr(__location, isolate, that);
    __location
}

#[inline]
pub unsafe fn construct_at_0ae1(
    __location: *mut TracedReference<Object>,
    other: *mut TracedReference<Object>,
) -> *mut TracedReference<Object> {
    TracedReference::<Object>::v8_ctor_TracedReference_Object_ref_266b2(__location, other);
    __location
}

#[inline]
pub unsafe fn construct_at_7188(
    __location: *mut VariableDefinition,
    p1: *mut VariableDefinition,
) -> *mut VariableDefinition {
    VariableDefinition::ctor(__location, p1);
    __location
}

#[inline]
pub unsafe fn construct_at_03cf(
    __location: *mut PersistentHandlesScope,
    isolate: *mut crate::src::execution::isolate::Isolate,
) -> *mut PersistentHandlesScope {
    PersistentHandlesScope::ctor(__location, isolate);
    __location
}

#[inline]
pub unsafe fn construct_at_GoldenCase_GoldenCase_ptr(
    __location: *mut GoldenCase,
    p1: *mut GoldenCase,
) -> *mut GoldenCase {
    GoldenCase::ctor(__location, p1);
    __location
}

#[inline]
pub unsafe fn construct_at_GoldenCase_5c26(
    __location: *mut GoldenCase,
    __args: *mut basic_string<i8>,
    __args_3: *mut basic_string<i8>,
    __args_4: *mut i32,
) -> *mut GoldenCase {
    <basic_string<i8>>::__Cr_ctor_string_ref_366d5(&raw mut (*__location).snippet, __args);
    <basic_string<i8>>::__Cr_ctor_string_ref_366d5(&raw mut (*__location).expectation, __args_3);
    (*__location).line = *__args_4;
    __location
}

#[inline]
pub unsafe fn construct_at_SourceFileMap_SourceFileMap_ptr(
    __location: *mut SourceFileMap,
    p1: *const SourceFileMap,
) -> *mut SourceFileMap {
    SourceFileMap::torque_ctor_SourceFileMap_ref_aadbc(__location, p1);
    __location
}

#[inline]
pub unsafe fn construct_at_BreakpointValues_0d4d(
    __location: *mut CollectValuesBreakHandler_BreakpointValues,
    p1: *const CollectValuesBreakHandler_BreakpointValues,
) -> *mut CollectValuesBreakHandler_BreakpointValues {
    CollectValuesBreakHandler_BreakpointValues::ctor(__location, p1);
    __location
}

#[inline]
pub unsafe fn construct_at_4e00(
    __location: *mut DebugSideTableEntry,
    p1: *const DebugSideTableEntry,
) -> *mut DebugSideTableEntry {
    DebugSideTableEntry::ctor(__location, p1);
    __location
}

#[inline]
pub unsafe fn construct_at_edce(
    __location: *mut DebugSideTableEntry,
    __args: i32,
    __args_3: *mut __Cr_vector_Value_ee7f6,
) -> *mut DebugSideTableEntry {
    rt::new_at(
        __location,
        DebugSideTableEntry::new_i32(__args, &mut rt::scoped(__Cr_vector_Value_ee7f6::__Cr_new_T_8c437(__args_3)).0),
    )
}

#[inline]
pub unsafe fn construct_at_JumpTablePatcher_ce62(
    __location: *mut JumpTablePatcher,
    isolate: *mut crate::src::execution::isolate::Isolate,
    slot_start: usize,
    slot_index: u32,
    thunk1: usize,
    thunk2: usize,
    jump_table_mutex: *mut Mutex,
) -> *mut JumpTablePatcher {
    JumpTablePatcher::ctor(__location, isolate, slot_start, slot_index, thunk1, thunk2, jump_table_mutex);
    __location
}

#[inline]
pub unsafe fn construct_at_JumpTableRunner_fd76(
    __location: *mut JumpTableRunner,
    isolate: *mut crate::src::execution::isolate::Isolate,
    slot_address: usize,
    runner_id: i32,
) -> *mut JumpTableRunner {
    JumpTableRunner::ctor(__location, isolate, slot_address, runner_id);
    __location
}

#[inline]
pub unsafe fn construct_at_MockTaskRunner_6844(
    __location: *mut MockPlatform_MockTaskRunner,
) -> *mut MockPlatform_MockTaskRunner {
    *__location = rt::zeroed!(MockPlatform_MockTaskRunner);
    MockPlatform_MockTaskRunner::ctor(__location);
    __location
}

#[inline]
pub unsafe fn construct_at_MockTaskRunner_2656(
    __location: *mut crate::test_::unittests::wasm::streaming_compilation_unittest::MockPlatform_MockTaskRunner,
) -> *mut crate::test_::unittests::wasm::streaming_compilation_unittest::MockPlatform_MockTaskRunner {
    *__location =
        rt::zeroed!(crate::test_::unittests::wasm::streaming_compilation_unittest::MockPlatform_MockTaskRunner);
    crate::test_::unittests::wasm::streaming_compilation_unittest::MockPlatform_MockTaskRunner::ctor(__location);
    __location
}

#[inline]
pub unsafe fn construct_at_2451(__location: *mut CodeSpaceWriteScope) -> *mut CodeSpaceWriteScope {
    CodeSpaceWriteScope::ctor(__location);
    __location
}

#[inline]
pub unsafe fn construct_at_RecursionGroup_30bb(
    __location: *mut RecursionGroup,
    p1: *const RecursionGroup,
) -> *mut RecursionGroup {
    RecursionGroup::ctor(__location, p1);
    __location
}

#[inline]
pub unsafe fn __Cr_construct_at_SubType_SubType_ptr_SubType_ptr_SubType_ref_35_1ce6c(
    __location: *mut SubType,
    p1: *const SubType,
) -> *mut SubType {
    SubType::test_ctor_SubType_ref_aeda5(__location, p1);
    __location
}

#[inline]
pub unsafe fn __Cr_construct_at_SubType_SubType_ptr_SubType_ptr_SubType_ref_35_c15d5(
    __location: *mut SubType,
    p1: *mut SubType,
) -> *mut SubType {
    SubType::test_ctor_SubType_ref_499f6(__location, p1);
    __location
}

#[inline]
pub unsafe fn construct_at_93ab(
    __location: *mut ThreadWithNewIsolate,
    __args: *mut WasmSharedEngineTest_RunThreadedTierUp_Test_TestBody_Lambda_298,
) -> *mut ThreadWithNewIsolate {
    rt::temp!(t_2, __Cr_function_703b7<*const __policy_storage, *mut NewIsolateScope>);
    __Cr_function_703b7::<*const __policy_storage, *mut NewIsolateScope>::__Cr_ctor_Lambda_void_Lambda_647_eff64(
        t_2.p(),
        WasmSharedEngineTest_RunThreadedTierUp_Test_TestBody_Lambda_298::test_wasm_shared_engine_new_Lambda_ref_7a592(
            __args,
        ),
    );
    ThreadWithNewIsolate::ctor(__location, t_2.live());
    __location
}

#[inline]
pub unsafe fn construct_at_9f04(
    __location: *mut ThreadWithNewIsolate,
    __args: *mut WasmSharedEngineTest_RunThreadedTierUp_Test_TestBody_Lambda_308,
) -> *mut ThreadWithNewIsolate {
    rt::temp!(t_2, __Cr_function_703b7<*const __policy_storage, *mut NewIsolateScope>);
    __Cr_function_703b7::<*const __policy_storage, *mut NewIsolateScope>::__Cr_ctor_Lambda_void_Lambda_647_03a71(
        t_2.p(),
        WasmSharedEngineTest_RunThreadedTierUp_Test_TestBody_Lambda_308::test_wasm_shared_engine_new_Lambda_ref_5723b(
            __args,
        ),
    );
    ThreadWithNewIsolate::ctor(__location, t_2.live());
    __location
}

#[inline]
pub unsafe fn __construct_at_Value_Value_Value_ptr(__location: *mut Value, __args: *mut Value) -> *mut Value {
    construct_at_Value_Value_Value_ptr(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_Value_Value_ref_Value_ptr(__location: *mut Value, __args: *const Value) -> *mut Value {
    construct_at_Value_Value_ref_Value_ptr(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_7322(
    __location: *mut RegexpDFA_FindPathWithinLengthDFS_LastEdgeAndCounter,
) -> *mut RegexpDFA_FindPathWithinLengthDFS_LastEdgeAndCounter {
    __Cr_construct_at_T_T_35_d9053::<RegexpDFA_FindPathWithinLengthDFS_LastEdgeAndCounter>(
        __location,
        RegexpDFA_FindPathWithinLengthDFS_LastEdgeAndCounter::new(),
    )
}

#[inline]
pub unsafe fn __construct_at_TestCase_96ad(
    __location: *mut EncodeDecodeString8Test_ErrorCases_Test_TestBody_TestCase,
    __args: *const EncodeDecodeString8Test_ErrorCases_Test_TestBody_TestCase,
) -> *mut EncodeDecodeString8Test_ErrorCases_Test_TestBody_TestCase {
    __Cr_construct_at_TestCase_TestCase_ptr_TestCase_ptr_TestCase_ref_35_9ed69(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_TestCase_b07d(
    __location: *mut EncodeDecodeString16Test_ErrorCases_Test_TestBody_TestCase,
    __args: *const EncodeDecodeString16Test_ErrorCases_Test_TestBody_TestCase,
) -> *mut EncodeDecodeString16Test_ErrorCases_Test_TestBody_TestCase {
    __Cr_construct_at_TestCase_TestCase_ptr_TestCase_ptr_TestCase_ref_35_5a439(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_TestCase_87c3(
    __location: *mut EncodeDecodeBinaryTest_ErrorCases_Test_TestBody_TestCase,
    __args: *const EncodeDecodeBinaryTest_ErrorCases_Test_TestBody_TestCase,
) -> *mut EncodeDecodeBinaryTest_ErrorCases_Test_TestBody_TestCase {
    __Cr_construct_at_TestCase_TestCase_ptr_TestCase_ptr_TestCase_ref_35_491de(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_TestCase_caad(
    __location: *mut EncodeDecodeInt32Test_DecodeErrorCases_Test_TestBody_TestCase,
    __args: *const EncodeDecodeInt32Test_DecodeErrorCases_Test_TestBody_TestCase,
) -> *mut EncodeDecodeInt32Test_DecodeErrorCases_Test_TestBody_TestCase {
    __Cr_construct_at_TestCase_TestCase_ptr_TestCase_ptr_TestCase_ref_35_6272a(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_AnyInvocable_fn_d2d6(
    __location: *mut AnyInvocable<Impl<CoreImpl_0_void_ce91>>,
    __args: *mut AnyInvocable<Impl<CoreImpl_0_void_ce91>>,
) -> *mut AnyInvocable<Impl<CoreImpl_0_void_ce91>> {
    construct_at_AnyInvocable_fn_c931(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_i8_u8_ref_i8_ptr(__location: *mut i8, __args: u8) -> *mut i8 {
    __Cr_construct_at_T_T_35_d9053::<i8>(__location, __args as i8)
}

#[inline]
pub unsafe fn __construct_at_Block_Block_Block_ptr(__location: *mut Block, __args: *mut Block) -> *mut Block {
    __Cr_construct_at_T_T_35_d9053::<Block>(__location, Block::new_Block_ref(__args))
}

#[inline]
pub unsafe fn __construct_at_Block_usize_Block_ptr(__location: *mut Block, __args: usize) -> *mut Block {
    __Cr_construct_at_T_T_35_d9053::<Block>(__location, Block::new(__args))
}

#[inline]
pub unsafe fn __construct_at_2f12(
    __location: *mut BasicCrossThreadPersistent<GCed, StrongCrossThreadPersistentPolicy>,
    __args: *const BasicCrossThreadPersistent<GCed, StrongCrossThreadPersistentPolicy>,
) -> *mut BasicCrossThreadPersistent<GCed, StrongCrossThreadPersistentPolicy> {
    construct_at_bad5(
        __location,
        __args,
        SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_935ab.p() }),
    )
}

#[inline]
pub unsafe fn __construct_at_bf46(
    __location: *mut BasicCrossThreadPersistent<GCed, StrongCrossThreadPersistentPolicy>,
) -> *mut BasicCrossThreadPersistent<GCed, StrongCrossThreadPersistentPolicy> {
    __Cr_construct_at_T_T_35_d9053::<BasicCrossThreadPersistent<GCed, StrongCrossThreadPersistentPolicy>>(
        __location,
        BasicCrossThreadPersistent::<GCed, StrongCrossThreadPersistentPolicy>::new(SourceLocation::Current(
            source_location { __ptr_: __Cr_source_location___impl_value_fca8c.p() },
        )),
    )
}

#[inline]
pub unsafe fn __construct_at_4397(
    __location: *mut BasicCrossThreadPersistent<GCed, StrongCrossThreadPersistentPolicy>,
    __args: *mut BasicCrossThreadPersistent<GCed, StrongCrossThreadPersistentPolicy>,
) -> *mut BasicCrossThreadPersistent<GCed, StrongCrossThreadPersistentPolicy> {
    construct_at_e7bb(
        __location,
        __args,
        SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_c0f8f.p() }),
    )
}

#[inline]
pub unsafe fn __construct_at_3ecc(
    __location: *mut BasicCrossThreadPersistent<GCed, WeakCrossThreadPersistentPolicy>,
    __args: *const BasicCrossThreadPersistent<GCed, WeakCrossThreadPersistentPolicy>,
) -> *mut BasicCrossThreadPersistent<GCed, WeakCrossThreadPersistentPolicy> {
    construct_at_3eae(
        __location,
        __args,
        SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_55d48.p() }),
    )
}

#[inline]
pub unsafe fn __construct_at_43e2(
    __location: *mut BasicCrossThreadPersistent<GCed, WeakCrossThreadPersistentPolicy>,
) -> *mut BasicCrossThreadPersistent<GCed, WeakCrossThreadPersistentPolicy> {
    __Cr_construct_at_T_T_35_d9053::<BasicCrossThreadPersistent<GCed, WeakCrossThreadPersistentPolicy>>(
        __location,
        BasicCrossThreadPersistent::<GCed, WeakCrossThreadPersistentPolicy>::new(SourceLocation::Current(
            source_location { __ptr_: __Cr_source_location___impl_value_c2ca8.p() },
        )),
    )
}

#[inline]
pub unsafe fn __construct_at_3955(
    __location: *mut BasicCrossThreadPersistent<GCed, WeakCrossThreadPersistentPolicy>,
    __args: *mut BasicCrossThreadPersistent<GCed, WeakCrossThreadPersistentPolicy>,
) -> *mut BasicCrossThreadPersistent<GCed, WeakCrossThreadPersistentPolicy> {
    construct_at_dd20(
        __location,
        __args,
        SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_fecdc.p() }),
    )
}

#[inline]
pub unsafe fn __construct_at_4683(
    __location: *mut BasicMember_const_GCed_a77d,
    __args: *mut BasicMember_const_GCed_a77d,
) -> *mut BasicMember_const_GCed_a77d {
    construct_at_71d8(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_21bf(
    __location: *mut BasicPersistent<GCed, StrongPersistentPolicy>,
    __args: *const BasicPersistent<GCed, StrongPersistentPolicy>,
) -> *mut BasicPersistent<GCed, StrongPersistentPolicy> {
    construct_at_0895(
        __location,
        __args,
        SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_bf651.p() }),
    )
}

#[inline]
pub unsafe fn __construct_at_9150(
    __location: *mut BasicPersistent<GCed, StrongPersistentPolicy>,
) -> *mut BasicPersistent<GCed, StrongPersistentPolicy> {
    __Cr_construct_at_T_T_35_d9053::<BasicPersistent<GCed, StrongPersistentPolicy>>(
        __location,
        BasicPersistent::<GCed, StrongPersistentPolicy>::new(SourceLocation::Current(source_location {
            __ptr_: __Cr_source_location___impl_value_a52f7.p(),
        })),
    )
}

#[inline]
pub unsafe fn __construct_at_7931(
    __location: *mut BasicPersistent<GCed, StrongPersistentPolicy>,
    __args: *mut BasicPersistent<GCed, StrongPersistentPolicy>,
) -> *mut BasicPersistent<GCed, StrongPersistentPolicy> {
    construct_at_SourceLocation::<GCed, StrongPersistentPolicy>(
        __location,
        __args,
        SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_355c5.p() }),
    )
}

#[inline]
pub unsafe fn __construct_at_cae4(
    __location: *mut BasicPersistent<GCed, WeakPersistentPolicy>,
    __args: *const BasicPersistent<GCed, WeakPersistentPolicy>,
) -> *mut BasicPersistent<GCed, WeakPersistentPolicy> {
    construct_at_9ba0(
        __location,
        __args,
        SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_a62e0.p() }),
    )
}

#[inline]
pub unsafe fn __construct_at_e73a(
    __location: *mut BasicPersistent<GCed, WeakPersistentPolicy>,
) -> *mut BasicPersistent<GCed, WeakPersistentPolicy> {
    __Cr_construct_at_T_T_35_d9053::<BasicPersistent<GCed, WeakPersistentPolicy>>(
        __location,
        BasicPersistent::<GCed, WeakPersistentPolicy>::new(SourceLocation::Current(source_location {
            __ptr_: __Cr_source_location___impl_value_389e4.p(),
        })),
    )
}

#[inline]
pub unsafe fn __construct_at_b07e(
    __location: *mut BasicPersistent<GCed, WeakPersistentPolicy>,
    __args: *mut BasicPersistent<GCed, WeakPersistentPolicy>,
) -> *mut BasicPersistent<GCed, WeakPersistentPolicy> {
    construct_at_SourceLocation::<GCed, WeakPersistentPolicy>(
        __location,
        __args,
        SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_ca4dc.p() }),
    )
}

#[inline]
pub unsafe fn __construct_at_1cd6(
    __location: *mut BasicPersistent_GCed_131072_161b,
) -> *mut BasicPersistent_GCed_131072_161b {
    __Cr_construct_at_T_T_35_d9053::<BasicPersistent_GCed_131072_161b>(
        __location,
        BasicPersistent_GCed_131072_161b::new(SourceLocation::Current(source_location {
            __ptr_: __Cr_source_location___impl_value_872ce.p(),
        })),
    )
}

#[inline]
pub unsafe fn __construct_at_8ca2(
    __location: *mut BasicPersistent_GCed_240_StrongPersistentPolicy,
    __args: *mut BasicPersistent_GCed_240_StrongPersistentPolicy,
) -> *mut BasicPersistent_GCed_240_StrongPersistentPolicy {
    construct_at_SourceLocation::<
        crate::test_::unittests::heap::cppgc::sweeper_unittest::GCed<240>,
        StrongPersistentPolicy,
    >(
        __location,
        __args,
        SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_dae07.p() }),
    )
}

#[inline]
pub unsafe fn __construct_at_71a5(
    __location: *mut BasicPersistent_GCed_8_StrongPersistentPolicy,
) -> *mut BasicPersistent_GCed_8_StrongPersistentPolicy {
    __Cr_construct_at_T_T_35_d9053::<BasicPersistent_GCed_8_StrongPersistentPolicy>(
        __location,
        BasicPersistent_GCed_8_StrongPersistentPolicy::new(SourceLocation::Current(source_location {
            __ptr_: __Cr_source_location___impl_value_56ed4.p(),
        })),
    )
}

#[inline]
pub unsafe fn __construct_at_b0d0(
    __location: *mut BasicPersistent<EphemeronKey, StrongPersistentPolicy>,
    __args: *mut BasicPersistent<EphemeronKey, StrongPersistentPolicy>,
) -> *mut BasicPersistent<EphemeronKey, StrongPersistentPolicy> {
    construct_at_SourceLocation::<EphemeronKey, StrongPersistentPolicy>(
        __location,
        __args,
        SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_23f89.p() }),
    )
}

#[inline]
pub unsafe fn __construct_at_f5a0(
    __location: *mut BasicPersistent<EphemeronKey, StrongPersistentPolicy>,
    __args: *mut EphemeronKey,
) -> *mut BasicPersistent<EphemeronKey, StrongPersistentPolicy> {
    construct_at_799c(
        __location,
        __args,
        SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_ab9ef.p() }),
    )
}

#[inline]
pub unsafe fn __construct_at_TestPlatform_3ba7(
    __location: *mut TestPlatform,
    __args: *mut unique_ptr_DelegatingTracingController,
) -> *mut TestPlatform {
    construct_at_TestPlatform_ab38(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_CopyableAny_714f(
    __location: *mut CopyableAny,
    __args: *const CopyableAny,
) -> *mut CopyableAny {
    __Cr_construct_at_T_T_35_d9053::<CopyableAny>(__location, CopyableAny::internal_new_CopyableAny_ref_11b81(__args))
}

#[inline]
pub unsafe fn __construct_at_CopyableAny_5543(
    __location: *mut CopyableAny,
    __args: *mut CopyableAny,
) -> *mut CopyableAny {
    __Cr_construct_at_T_T_35_d9053::<CopyableAny>(__location, CopyableAny::internal_new_CopyableAny_ref_1c830(__args))
}

#[inline]
pub unsafe fn __construct_at_75fe(
    __location: *mut DictionaryEntry<basic_string<i8>>,
    __args: *const DictionaryEntry<basic_string<i8>>,
) -> *mut DictionaryEntry<basic_string<i8>> {
    construct_at_35fe(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_468a(
    __location: *mut DictionaryEntry<basic_string<i8>>,
    __args: *mut DictionaryEntry<basic_string<i8>>,
) -> *mut DictionaryEntry<basic_string<i8>> {
    construct_at_4185(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_b1fe(
    __location: *mut DictionaryEntry<vector_JsType>,
    __args: *const DictionaryEntry<vector_JsType>,
) -> *mut DictionaryEntry<vector_JsType> {
    construct_at_31be(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_FilePathAndData_6868(
    __location: *mut FilePathAndData,
    __args: *mut FilePathAndData,
) -> *mut FilePathAndData {
    construct_at_FilePathAndData_0029(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_FuzzTest_48ef(
    __location: *mut FuzzTest,
    __args: *mut BasicTestInfo,
    __args_3: *mut AnyInvocable<Impl<CoreImpl_0_9a01>>,
) -> *mut FuzzTest {
    construct_at_FuzzTest_0e2f(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_Input_Input_ref_Input_ptr(
    __location: *mut FuzzTestFuzzerImpl_Input,
    __args: *const FuzzTestFuzzerImpl_Input,
) -> *mut FuzzTestFuzzerImpl_Input {
    __Cr_construct_at_T_T_35_d9053::<FuzzTestFuzzerImpl_Input>(
        __location,
        FuzzTestFuzzerImpl_Input::internal_new_Input_ref_e3443(__args),
    )
}

#[inline]
pub unsafe fn __construct_at_Input_Input_Input_ptr(
    __location: *mut FuzzTestFuzzerImpl_Input,
    __args: *mut FuzzTestFuzzerImpl_Input,
) -> *mut FuzzTestFuzzerImpl_Input {
    __Cr_construct_at_T_T_35_d9053::<FuzzTestFuzzerImpl_Input>(
        __location,
        FuzzTestFuzzerImpl_Input::internal_new_Input_ref_b036a(__args),
    )
}

#[inline]
pub unsafe fn __construct_at_State_State_ref_State_ptr(
    __location: *mut RegexpDFA_State,
    __args: *const RegexpDFA_State,
) -> *mut RegexpDFA_State {
    construct_at_State_State_ptr_State_ref(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_State_State_ptr(__location: *mut RegexpDFA_State) -> *mut RegexpDFA_State {
    construct_at_State_State_ptr(__location)
}

#[inline]
pub unsafe fn __construct_at_State_State_State_ptr(
    __location: *mut RegexpDFA_State,
    __args: *mut RegexpDFA_State,
) -> *mut RegexpDFA_State {
    __Cr_construct_at_T_T_35_d9053::<RegexpDFA_State>(__location, RegexpDFA_State::new(__args))
}

#[inline]
pub unsafe fn __construct_at_StateTransition_610e(
    __location: *mut RegexpDFA_State_StateTransition,
    __args: *const RegexpDFA_State_StateTransition,
) -> *mut RegexpDFA_State_StateTransition {
    construct_at_StateTransition_0a13(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_StateTransition_b91a(
    __location: *mut RegexpDFA_State_StateTransition,
    __args: *mut RegexpDFA_State_StateTransition,
) -> *mut RegexpDFA_State_StateTransition {
    __Cr_construct_at_T_T_35_d9053::<RegexpDFA_State_StateTransition>(
        __location,
        RegexpDFA_State_StateTransition::new(__args),
    )
}

#[inline]
pub unsafe fn __construct_at_ThreadStackInfo_24dd(__location: *mut ThreadStackInfo) -> *mut ThreadStackInfo {
    __Cr_construct_at_T_T_35_d9053::<ThreadStackInfo>(__location, ThreadStackInfo::new())
}

#[inline]
pub unsafe fn __construct_at_ASTNode_ASTNode_ref_ASTNode_ptr(
    __location: *mut ASTNode,
    __args: *const ASTNode,
) -> *mut ASTNode {
    __Cr_construct_at_ASTNode_ASTNode_ptr_ASTNode_ptr_ASTNode_ref_35_a8208(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_ASTNode_ASTNode_ASTNode_ptr(
    __location: *mut ASTNode,
    __args: *mut ASTNode,
) -> *mut ASTNode {
    __Cr_construct_at_ASTNode_ASTNode_ptr_ASTNode_ptr_ASTNode_ref_35_d0418(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_IRObject_3719(__location: *mut IRObject, __args: *const IRObject) -> *mut IRObject {
    __Cr_construct_at_IRObject_IRObject_ptr_IRObject_ptr_IRObject_ref_35_f9d2f(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_IRObject_cad2(__location: *mut IRObject, __args: *mut IRObject) -> *mut IRObject {
    __Cr_construct_at_IRObject_IRObject_ptr_IRObject_ptr_IRObject_ref_35_f9d2f(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_IRObject_IRObject_ptr(__location: *mut IRObject) -> *mut IRObject {
    __Cr_construct_at_T_T_35_d9053::<IRObject>(__location, IRObject::new())
}

#[inline]
pub unsafe fn __construct_at_IRObject_IRObject_IRObject_ptr(
    __location: *mut IRObject,
    __args: *mut IRObject,
) -> *mut IRObject {
    __Cr_construct_at_IRObject_IRObject_ptr_IRObject_ptr_IRObject_ref_35_f771a(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_i32_usize_ref_i32_ptr(__location: *mut i32, __args: usize) -> *mut i32 {
    __Cr_construct_at_T_T_35_d9053::<i32>(__location, __args as i32)
}

#[inline]
pub unsafe fn __construct_at_Frame_Frame_Frame_ptr(__location: *mut Frame, __args: *mut Frame) -> *mut Frame {
    __Cr_construct_at_T_T_35_d9053::<Frame>(__location, Frame::new(__args))
}

#[inline]
pub unsafe fn __construct_at_Frame_a8d9(__location: *mut Frame, __args: *mut *mut Regexp, __args_3: i32) -> *mut Frame {
    __Cr_construct_at_T_T_35_d9053::<Frame>(__location, Frame::new_Regexp_ptr_ptr(__args, __args_3))
}

#[inline]
pub unsafe fn __construct_at_Entry_Entry_ptr(__location: *mut PrefilterTree_Entry) -> *mut PrefilterTree_Entry {
    __Cr_construct_at_T_T_35_d9053::<PrefilterTree_Entry>(__location, PrefilterTree_Entry::new())
}

#[inline]
pub unsafe fn __construct_at_Entry_Entry_Entry_ptr(
    __location: *mut PrefilterTree_Entry,
    __args: *mut PrefilterTree_Entry,
) -> *mut PrefilterTree_Entry {
    __Cr_construct_at_T_T_35_d9053::<PrefilterTree_Entry>(__location, PrefilterTree_Entry::new_Entry_ref(__args))
}

#[inline]
pub unsafe fn __construct_at_Splice_d7b1(
    __location: *mut Splice,
    __args: *mut Regexp,
    __args_3: *mut *mut Regexp,
    __args_4: i32,
) -> *mut Splice {
    __Cr_construct_at_T_T_35_d9053::<Splice>(__location, Splice::new(__args, __args_3, __args_4))
}

#[inline]
pub unsafe fn __construct_at_16f1(
    __location: *mut __hash_node_54df,
    __args: usize,
    __args_3: allocator<__hash_node_54df>,
    __args_4: pair<i32, i32>,
) -> *mut __hash_node_54df {
    construct_at_b212(__location, __args, __args_3, __args_4)
}

#[inline]
pub unsafe fn __construct_at_3107(
    __location: *mut __hash_node_5591,
    __args: usize,
    __args_3: allocator<__hash_node_5591>,
    __args_4: piecewise_construct_t,
    __args_5: __Cr_tuple_39ed7<*mut i32>,
    __args_6: __Cr_tuple_ae173,
) -> *mut __hash_node_5591 {
    construct_at_7270(__location, __args, __args_3, __args_4, __args_5, __args_6)
}

#[inline]
pub unsafe fn __construct_at_9884(
    __location: *mut __hash_node<__hash_value_type_string_bool, pair_const_string_bool>,
    __args: i32,
    __args_3: allocator_a10f,
    __args_4: *mut pair<*mut i8, bool>,
) -> *mut __hash_node<__hash_value_type_string_bool, pair_const_string_bool> {
    construct_at_e347(__location, __args as usize, __args_3, __args_4)
}

#[inline]
pub unsafe fn __construct_at_ba9d(
    __location: *mut __hash_node<__hash_value_type_string_i32, pair_const_string_i32>,
    __args: usize,
    __args_3: allocator_5c83,
    __args_4: *mut pair_const_string_i32,
) -> *mut __hash_node<__hash_value_type_string_i32, pair_const_string_i32> {
    construct_at_1ec2(__location, __args, __args_3, __args_4)
}

#[inline]
pub unsafe fn __construct_at_1680(
    __location: *mut __hash_node<__hash_value_type_string_unique_ptr_Entry, pair_const_string_unique_ptr_Entry>,
    __args: i32,
    __args_3: allocator_5354,
    __args_4: *const i8,
    __args_5: *mut *mut rt::c_void,
) -> *mut __hash_node<__hash_value_type_string_unique_ptr_Entry, pair_const_string_unique_ptr_Entry> {
    construct_at_ac9e(__location, __args as usize, __args_3, __args_4, __args_5)
}

#[inline]
pub unsafe fn __construct_at_e2c2(
    __location: *mut __hash_node<__hash_value_type_string_usize, pair_const_string_usize>,
    __args: usize,
    __args_3: allocator_9476,
    __args_4: *mut basic_string<i8>,
    __args_5: *mut usize,
) -> *mut __hash_node<__hash_value_type_string_usize, pair_const_string_usize> {
    construct_at_2dec(__location, __args, __args_3, __args_4, __args_5)
}

#[inline]
pub unsafe fn __construct_at_1a50(
    __location: *mut __hash_node<__hash_value_type_string_CachedKey, pair_const_string_CachedKey>,
    __args: usize,
    __args_3: allocator_1011,
    __args_4: piecewise_construct_t,
    __args_5: __Cr_tuple_39ed7<*const basic_string<i8>>,
    __args_6: __Cr_tuple_ae173,
) -> *mut __hash_node<__hash_value_type_string_CachedKey, pair_const_string_CachedKey> {
    construct_at_c8f7(__location, __args, __args_3, __args_4, __args_5, __args_6)
}

#[inline]
pub unsafe fn __construct_at_51f5(
    __location: *mut __hash_node_54bb,
    __args: usize,
    __args_3: allocator<__hash_node_54bb>,
    __args_4: piecewise_construct_t,
    __args_5: __Cr_tuple_39ed7<*mut u32>,
    __args_6: __Cr_tuple_ae173,
) -> *mut __hash_node_54bb {
    construct_at_da60(__location, __args, __args_3, __args_4, __args_5, __args_6)
}

#[inline]
pub unsafe fn __construct_at_f5d9(
    __location: *mut __hash_node<__hash_value_type_usize_string, pair_const_usize_string>,
    __args: usize,
    __args_3: allocator_9b15,
    __args_4: *mut pair_const_usize_string,
) -> *mut __hash_node<__hash_value_type_usize_string, pair_const_usize_string> {
    construct_at_09ce(__location, __args, __args_3, __args_4)
}

#[inline]
pub unsafe fn __construct_at_2308(
    __location: *mut __list_node<i32>,
    __args: *mut __list_node_base<i32>,
    __args_3: *mut __list_node_base<i32>,
) -> *mut __list_node<i32> {
    __Cr_construct_at_T_T_35_d9053::<__list_node<i32>>(
        __location,
        __list_node::<i32>::new___list_node_base_i32_void_ptr_ptr(__args, __args_3),
    )
}

#[inline]
pub unsafe fn __construct_at_0ede(
    __location: *mut __tree_node___value_type_i32_i32_void_ptr,
    __args: allocator<__tree_node___value_type_i32_i32_void_ptr>,
    __args_3: piecewise_construct_t,
    __args_4: __Cr_tuple_39ed7<*mut i32>,
    __args_5: __Cr_tuple_39ed7<*const i32>,
) -> *mut __tree_node___value_type_i32_i32_void_ptr {
    construct_at_a40f(__location, __args, __args_3, __args_4, __args_5)
}

#[inline]
pub unsafe fn __construct_at_6e01(
    __location: *mut __Cr___tree_node_c55ed<__value_type_i32_string, pair_const_i32_string>,
    __args: allocator_d23a,
    __args_3: piecewise_construct_t,
    __args_4: __Cr_tuple_39ed7<*mut i32>,
    __args_5: __Cr_tuple_ae173,
) -> *mut __Cr___tree_node_c55ed<__value_type_i32_string, pair_const_i32_string> {
    construct_at_4de2(__location, __args, __args_3, __args_4, __args_5)
}

#[inline]
pub unsafe fn __construct_at_8116(
    __location: *mut __Cr___tree_node_51565<__value_type_i32_MoveOnlyType_i32, pair_const_i32_MoveOnlyType_i32>,
    __args: allocator_e7c9,
    __args_3: piecewise_construct_t,
    __args_4: __Cr_tuple_39ed7<*const i32>,
    __args_5: __Cr_tuple_ae173,
) -> *mut __Cr___tree_node_51565<__value_type_i32_MoveOnlyType_i32, pair_const_i32_MoveOnlyType_i32> {
    construct_at_cab0(__location, __args, __args_3, __args_4, __args_5)
}

#[inline]
pub unsafe fn __construct_at_060e(
    __location: *mut __Cr___tree_node_51565<__value_type_i32_MoveOnlyType_i32, pair_const_i32_MoveOnlyType_i32>,
    __args: allocator_e7c9,
    __args_3: *mut pair_const_i32_MoveOnlyType_i32,
) -> *mut __Cr___tree_node_51565<__value_type_i32_MoveOnlyType_i32, pair_const_i32_MoveOnlyType_i32> {
    construct_at_5132(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_138e(
    __location: *mut __Cr___tree_node_c55ed<__value_type_string_Value, pair_const_string_Value>,
    __args: allocator_856a,
    __args_3: *mut pair_const_string_Value,
) -> *mut __Cr___tree_node_c55ed<__value_type_string_Value, pair_const_string_Value> {
    construct_at_08b6(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_1312(
    __location: *mut __Cr___tree_node_c55ed<__value_type_string_i32, pair_const_string_i32>,
    __args: allocator_ef50,
    __args_3: piecewise_construct_t,
    __args_4: __Cr_tuple_39ed7<*mut basic_string<i8>>,
    __args_5: __Cr_tuple_ae173,
) -> *mut __Cr___tree_node_c55ed<__value_type_string_i32, pair_const_string_i32> {
    construct_at_f523(__location, __args, __args_3, __args_4, __args_5)
}

#[inline]
pub unsafe fn __construct_at_6832(
    __location: *mut __Cr___tree_node_c55ed<__value_type_string_i32, pair_const_string_i32>,
    __args: allocator_ef50,
    __args_3: *mut pair_const_string_i32,
) -> *mut __Cr___tree_node_c55ed<__value_type_string_i32, pair_const_string_i32> {
    construct_at_2384(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_aa4f(
    __location: *mut __Cr___tree_node_c55ed<__value_type_string_ExportSnapshot, pair_const_string_ExportSnapshot>,
    __args: allocator_3e41,
    __args_3: *const basic_string<i8>,
    __args_4: *mut ModuleGraphTest_ExportSnapshot,
) -> *mut __Cr___tree_node_c55ed<__value_type_string_ExportSnapshot, pair_const_string_ExportSnapshot> {
    construct_at_0bfc(__location, __args, __args_3, __args_4)
}

#[inline]
pub unsafe fn __construct_at_465f(
    __location: *mut __Cr___tree_node_c55ed<__value_type_string_Global_Module, pair_const_string_Global_Module>,
    __args: allocator_5891,
    __args_3: *mut basic_string<i8>,
    __args_4: *mut Global<Module>,
) -> *mut __Cr___tree_node_c55ed<__value_type_string_Global_Module, pair_const_string_Global_Module> {
    construct_at_6c6f(__location, __args, __args_3, __args_4)
}

#[inline]
pub unsafe fn __construct_at_bb88(
    __location: *mut __Cr___tree_node_c55ed<__value_type_string_CapturedOperation, pair_const_string_CapturedOperation>,
    __args: allocator_f882,
    __args_3: piecewise_construct_t,
    __args_4: __Cr_tuple_39ed7<*const basic_string<i8>>,
    __args_5: __Cr_tuple_ae173,
) -> *mut __Cr___tree_node_c55ed<__value_type_string_CapturedOperation, pair_const_string_CapturedOperation> {
    construct_at_3f13(__location, __args, __args_3, __args_4, __args_5)
}

#[inline]
pub unsafe fn __construct_at_38f5(
    __location: *mut __Cr___tree_node_c55ed<__value_type_string_CapturedOperation, pair_const_string_CapturedOperation>,
    __args: allocator_f882,
    __args_3: *mut pair_const_string_CapturedOperation,
) -> *mut __Cr___tree_node_c55ed<__value_type_string_CapturedOperation, pair_const_string_CapturedOperation> {
    construct_at_d919(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_0a61(
    __location: *mut __Cr___tree_node_c55ed<__value_type_string_JsonValue, pair_const_string_JsonValue>,
    __args: allocator_4e6e,
    __args_3: piecewise_construct_t,
    __args_4: __Cr_tuple_39ed7<*mut basic_string<i8>>,
    __args_5: __Cr_tuple_ae173,
) -> *mut __Cr___tree_node_c55ed<__value_type_string_JsonValue, pair_const_string_JsonValue> {
    construct_at_31f6(__location, __args, __args_3, __args_4, __args_5)
}

#[inline]
pub unsafe fn __construct_at_2a0a(
    __location: *mut __tree_node___value_type_usize_bool_void_ptr,
    __args: allocator<__tree_node___value_type_usize_bool_void_ptr>,
    __args_3: piecewise_construct_t,
    __args_4: __Cr_tuple_39ed7<*const usize>,
    __args_5: __Cr_tuple_ae173,
) -> *mut __tree_node___value_type_usize_bool_void_ptr {
    construct_at_3acc(__location, __args, __args_3, __args_4, __args_5)
}

#[inline]
pub unsafe fn __construct_at_2307(
    __location: *mut __tree_node___value_type_usize_bool_void_ptr,
    __args: allocator<__tree_node___value_type_usize_bool_void_ptr>,
    __args_3: piecewise_construct_t,
    __args_4: __Cr_tuple_39ed7<*mut usize>,
    __args_5: __Cr_tuple_ae173,
) -> *mut __tree_node___value_type_usize_bool_void_ptr {
    construct_at_3c76(__location, __args, __args_3, __args_4, __args_5)
}

#[inline]
pub unsafe fn __construct_at_8727(
    __location: *mut __Cr___tree_node_c55ed<__value_type_usize_MoveOnlyType_usize, pair_const_usize_MoveOnlyType_usize>,
    __args: allocator_94d0,
    __args_3: *mut pair_const_usize_MoveOnlyType_usize,
) -> *mut __Cr___tree_node_c55ed<__value_type_usize_MoveOnlyType_usize, pair_const_usize_MoveOnlyType_usize> {
    construct_at_7fdd(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_e6b8(
    __location: *mut __Cr___tree_node_c55ed<__value_type_usize_MoveOnlyType_usize, pair_const_usize_MoveOnlyType_usize>,
    __args: allocator_94d0,
    __args_3: usize,
    __args_4: *mut MoveOnlyType<usize>,
) -> *mut __Cr___tree_node_c55ed<__value_type_usize_MoveOnlyType_usize, pair_const_usize_MoveOnlyType_usize> {
    construct_at_1045(__location, __args, __args_3, __args_4)
}

#[inline]
pub unsafe fn __construct_at_08b4(
    __location: *mut __Cr___tree_node_c55ed<__value_type_i32_string, pair_const_i32_string>,
    __args: allocator_d23a,
    __args_3: *mut pair_const_i32_string,
) -> *mut __Cr___tree_node_c55ed<__value_type_i32_string, pair_const_i32_string> {
    construct_at_ab48(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_1663(
    __location: *mut __union_1_0_CopyableAny_8e33,
    __args: in_place_index_t<0>,
    __args_3: *const CopyableAny,
) -> *mut __union_1_0_CopyableAny_8e33 {
    __Cr_construct_at_T_T_35_d9053::<__union_1_0_CopyableAny_8e33>(
        __location,
        __union_1_0_CopyableAny_8e33::new_CopyableAny_ref(__args, __args_3),
    )
}

#[inline]
pub unsafe fn __construct_at_cc91(
    __location: *mut __union_1_0_CopyableAny_8e33,
    __args: in_place_index_t<0>,
    __args_3: *mut CopyableAny,
) -> *mut __union_1_0_CopyableAny_8e33 {
    __Cr_construct_at_T_T_35_d9053::<__union_1_0_CopyableAny_8e33>(
        __location,
        __union_1_0_CopyableAny_8e33::new_CopyableAny(__args, __args_3),
    )
}

#[inline]
pub unsafe fn __construct_at_89ca(
    __location: *mut __union_1_0_CopyableAny_8e33,
    __args: in_place_index_t<1>,
    __args_3: *const CopyableAny,
) -> *mut __union_1_0_CopyableAny_8e33 {
    __Cr_construct_at_T_T_35_d9053::<__union_1_0_CopyableAny_8e33>(
        __location,
        __union_1_0_CopyableAny_8e33::new_1_CopyableAny_ref(__args, __args_3),
    )
}

#[inline]
pub unsafe fn __construct_at_885e(
    __location: *mut __union_1_0_CopyableAny_8e33,
    __args: in_place_index_t<1>,
    __args_3: *mut CopyableAny,
) -> *mut __union_1_0_CopyableAny_8e33 {
    __Cr_construct_at_T_T_35_d9053::<__union_1_0_CopyableAny_8e33>(
        __location,
        __union_1_0_CopyableAny_8e33::new_1_CopyableAny(__args, __args_3),
    )
}

#[inline]
pub unsafe fn __construct_at_8653(
    __location: *mut __union_1_0_CopyableAny_8e33,
    __args: in_place_index_t<2>,
    __args_3: *const CopyableAny,
) -> *mut __union_1_0_CopyableAny_8e33 {
    __Cr_construct_at_T_T_35_d9053::<__union_1_0_CopyableAny_8e33>(
        __location,
        __union_1_0_CopyableAny_8e33::new_2_CopyableAny_ref(__args, __args_3),
    )
}

#[inline]
pub unsafe fn __construct_at_d27d(
    __location: *mut __union_1_0_CopyableAny_8e33,
    __args: in_place_index_t<2>,
    __args_3: *mut CopyableAny,
) -> *mut __union_1_0_CopyableAny_8e33 {
    __Cr_construct_at_T_T_35_d9053::<__union_1_0_CopyableAny_8e33>(
        __location,
        __union_1_0_CopyableAny_8e33::new_2_CopyableAny(__args, __args_3),
    )
}

#[inline]
pub unsafe fn __construct_at_a24e(
    __location: *mut __union_1_0_CopyableAny_8e33,
    __args: in_place_index_t<3>,
    __args_3: *const CopyableAny,
) -> *mut __union_1_0_CopyableAny_8e33 {
    __Cr_construct_at_T_T_35_d9053::<__union_1_0_CopyableAny_8e33>(
        __location,
        __union_1_0_CopyableAny_8e33::new_3_CopyableAny_ref(__args, __args_3),
    )
}

#[inline]
pub unsafe fn __construct_at_afce(
    __location: *mut __union_1_0_CopyableAny_8e33,
    __args: in_place_index_t<3>,
    __args_3: *mut CopyableAny,
) -> *mut __union_1_0_CopyableAny_8e33 {
    __Cr_construct_at_T_T_35_d9053::<__union_1_0_CopyableAny_8e33>(
        __location,
        __union_1_0_CopyableAny_8e33::new_3_CopyableAny(__args, __args_3),
    )
}

#[inline]
pub unsafe fn __construct_at_93bf(
    __location: *mut __union_1_0_CopyableAny_6f70,
    __args: in_place_index_t<0>,
    __args_3: *const CopyableAny,
) -> *mut __union_1_0_CopyableAny_6f70 {
    __Cr_construct_at_T_T_35_d9053::<__union_1_0_CopyableAny_6f70>(
        __location,
        __union_1_0_CopyableAny_6f70::new_CopyableAny_ref(__args, __args_3),
    )
}

#[inline]
pub unsafe fn __construct_at_2ec4(
    __location: *mut __union_1_0_CopyableAny_6f70,
    __args: in_place_index_t<0>,
    __args_3: *mut CopyableAny,
) -> *mut __union_1_0_CopyableAny_6f70 {
    __Cr_construct_at_T_T_35_d9053::<__union_1_0_CopyableAny_6f70>(
        __location,
        __union_1_0_CopyableAny_6f70::new_CopyableAny(__args, __args_3),
    )
}

#[inline]
pub unsafe fn __construct_at_a0df(
    __location: *mut __union_1_0_CopyableAny_6f70,
    __args: in_place_index_t<1>,
    __args_3: *const __Cr_tuple_39ed7<list_CopyableAny>,
) -> *mut __union_1_0_CopyableAny_6f70 {
    construct_at_7ace(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_5139(
    __location: *mut __union_1_0_CopyableAny_6f70,
    __args: in_place_index_t<1>,
    __args_3: *mut __Cr_tuple_39ed7<list_CopyableAny>,
) -> *mut __union_1_0_CopyableAny_6f70 {
    construct_at_1e19(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_b1aa(
    __location: *mut __union_1_0_CopyableAny_6f70,
    __args: in_place_index_t<2>,
    __args_3: *const __Cr_tuple_39ed7<list_tuple_string_CopyableAny>,
) -> *mut __union_1_0_CopyableAny_6f70 {
    construct_at_28bb(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_8d40(
    __location: *mut __union_1_0_CopyableAny_6f70,
    __args: in_place_index_t<2>,
    __args_3: *mut __Cr_tuple_39ed7<list_tuple_string_CopyableAny>,
) -> *mut __union_1_0_CopyableAny_6f70 {
    construct_at_2e10(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_2ef6(
    __location: *mut __union_1_0_a1c4,
    __args: in_place_index_t<3>,
    __args_3: *const vector_JsType,
) -> *mut __union_1_0_a1c4 {
    construct_at_a6b6(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_10cd(
    __location: *mut __union_1_0_19a5,
    __args: in_place_index_t<3>,
    __args_3: *const vector_u16,
) -> *mut __union_1_0_19a5 {
    construct_at_ae2e(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_2a87(
    __location: *mut __union_1_0_monostate_959e,
    __args: in_place_index_t<0>,
) -> *mut __union_1_0_monostate_959e {
    __Cr_construct_at_T_T_35_d9053::<__union_1_0_monostate_959e>(
        __location,
        __union_1_0_monostate_959e::__variant_detail_new_in_place_index_t_0_726_b43a6(__args),
    )
}

#[inline]
pub unsafe fn __construct_at_a033(
    __location: *mut __union_1_0_monostate_959e,
    __args: in_place_index_t<1>,
    __args_3: *const __Cr_vector_Edge_d92ad,
) -> *mut __union_1_0_monostate_959e {
    construct_at_8341(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_f08a(
    __location: *mut __union_1_0_monostate_959e,
    __args: in_place_index_t<1>,
    __args_3: *mut __Cr_vector_Edge_d92ad,
) -> *mut __union_1_0_monostate_959e {
    construct_at_4c02(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_0fc9(
    __location: *mut __union_1_0_monostate_959e,
    __args: in_place_index_t<1>,
    __args_3: *mut __Cr_vector_Edge_d92ad,
) -> *mut __union_1_0_monostate_959e {
    __Cr_construct_at_T_T_35_d9053::<__union_1_0_monostate_959e>(
        __location,
        __union_1_0_monostate_959e::new_1_vector_Edge(__args, __args_3),
    )
}

#[inline]
pub unsafe fn __construct_at_093f(
    __location: *mut __union_1_0_monostate_959e,
    __args: in_place_index_t<2>,
    __args_3: *const vector_ASTNode,
) -> *mut __union_1_0_monostate_959e {
    construct_at_ec0c(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_18f0(
    __location: *mut __union_1_0_monostate_959e,
    __args: in_place_index_t<2>,
) -> *mut __union_1_0_monostate_959e {
    __Cr_construct_at_T_T_35_d9053::<__union_1_0_monostate_959e>(
        __location,
        __union_1_0_monostate_959e::new_in_place_index_t_2_726(__args),
    )
}

#[inline]
pub unsafe fn __construct_at_612d(
    __location: *mut __union_1_0_monostate_959e,
    __args: in_place_index_t<2>,
    __args_3: initializer_list<ASTNode>,
) -> *mut __union_1_0_monostate_959e {
    construct_at_d892(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_a9ef(
    __location: *mut __union_1_0_monostate_959e,
    __args: in_place_index_t<2>,
    __args_3: *mut vector_ASTNode,
) -> *mut __union_1_0_monostate_959e {
    __Cr_construct_at_T_T_35_d9053::<__union_1_0_monostate_959e>(
        __location,
        __union_1_0_monostate_959e::new_in_place_index_t_2_T_726(__args, __args_3),
    )
}

#[inline]
pub unsafe fn __construct_at_0144(
    __location: *mut __union_1_0_monostate_3ca4,
    __args: in_place_index_t<1>,
) -> *mut __union_1_0_monostate_3ca4 {
    __Cr_construct_at_T_T_35_d9053::<__union_1_0_monostate_3ca4>(__location, __union_1_0_monostate_3ca4::new_1(__args))
}

#[inline]
pub unsafe fn __construct_at_b8f0(
    __location: *mut __union_1_0_monostate_3ca4,
    __args: in_place_index_t<2>,
) -> *mut __union_1_0_monostate_3ca4 {
    __Cr_construct_at_T_T_35_d9053::<__union_1_0_monostate_3ca4>(__location, __union_1_0_monostate_3ca4::new_2(__args))
}

#[inline]
pub unsafe fn __construct_at_3d2c(
    __location: *mut __union_1_0_monostate_3ca4,
    __args: in_place_index_t<3>,
    __args_3: *const basic_string<i8>,
) -> *mut __union_1_0_monostate_3ca4 {
    construct_at_75cb(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_c01d(
    __location: *mut __union_1_0_monostate_3ca4,
    __args: in_place_index_t<3>,
) -> *mut __union_1_0_monostate_3ca4 {
    construct_at_d6b2(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_f65e(
    __location: *mut __union_1_0_monostate_3ca4,
    __args: in_place_index_t<3>,
    __args_3: *mut basic_string<i8>,
) -> *mut __union_1_0_monostate_3ca4 {
    construct_at_93aa(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_9e41(
    __location: *mut __union_1_0_monostate_3ca4,
    __args: in_place_index_t<4>,
    __args_3: *const vector_IRObject,
) -> *mut __union_1_0_monostate_3ca4 {
    construct_at_3ab9(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_3b8e(
    __location: *mut __union_1_0_monostate_3ca4,
    __args: in_place_index_t<4>,
) -> *mut __union_1_0_monostate_3ca4 {
    __Cr_construct_at_T_T_35_d9053::<__union_1_0_monostate_3ca4>(__location, __union_1_0_monostate_3ca4::new_4(__args))
}

#[inline]
pub unsafe fn __construct_at_c10f(
    __location: *mut __union_1_0_monostate_3ca4,
    __args: in_place_index_t<4>,
    __args_3: *mut vector_IRObject,
) -> *mut __union_1_0_monostate_3ca4 {
    __Cr_construct_at_T_T_35_d9053::<__union_1_0_monostate_3ca4>(
        __location,
        __union_1_0_monostate_3ca4::new_4_vector_IRObject(__args, __args_3),
    )
}

#[inline]
pub unsafe fn __construct_at_4eba(
    __location: *mut __union_1_0_88a5,
    __args: in_place_index_t<0>,
    __args_3: *const tuple_4b37,
) -> *mut __union_1_0_88a5 {
    construct_at_5332(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_50f2(
    __location: *mut __union_1_0_88a5,
    __args: in_place_index_t<0>,
    __args_3: *mut tuple_4b37,
) -> *mut __union_1_0_88a5 {
    construct_at_ea70(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_3281(
    __location: *mut __union_1_0_88a5,
    __args: in_place_index_t<1>,
    __args_3: *const __Cr_tuple_39ed7<list_c801>,
) -> *mut __union_1_0_88a5 {
    construct_at_b7b3(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_a4af(
    __location: *mut __union_1_0_88a5,
    __args: in_place_index_t<1>,
    __args_3: *mut __Cr_tuple_39ed7<list_c801>,
) -> *mut __union_1_0_88a5 {
    construct_at_b56a(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_0b0d(
    __location: *mut __union_1_0_88a5,
    __args: in_place_index_t<2>,
    __args_3: *const __Cr_tuple_39ed7<tuple_f893>,
) -> *mut __union_1_0_88a5 {
    __Cr_construct_at_T_T_35_d9053::<__union_1_0_88a5>(__location, __union_1_0_88a5::new_2_3718(__args, __args_3))
}

#[inline]
pub unsafe fn __construct_at_28c0(
    __location: *mut __union_1_0_88a5,
    __args: in_place_index_t<2>,
    __args_3: *mut __Cr_tuple_39ed7<tuple_f893>,
) -> *mut __union_1_0_88a5 {
    __Cr_construct_at_T_T_35_d9053::<__union_1_0_88a5>(__location, __union_1_0_88a5::new_2_75f6(__args, __args_3))
}

#[inline]
pub unsafe fn __construct_at_6616(
    __location: *mut __union_1_0_48b1,
    __args: in_place_index_t<0>,
    __args_3: *const tuple_7018,
) -> *mut __union_1_0_48b1 {
    construct_at_ae8d(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_45ef(
    __location: *mut __union_1_0_48b1,
    __args: in_place_index_t<0>,
    __args_3: *mut tuple_7018,
) -> *mut __union_1_0_48b1 {
    construct_at_f6ab(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_625f(
    __location: *mut __union_1_0_48b1,
    __args: in_place_index_t<1>,
    __args_3: *const tuple_7018,
) -> *mut __union_1_0_48b1 {
    construct_at_9937(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_e0c2(
    __location: *mut __union_1_0_48b1,
    __args: in_place_index_t<1>,
    __args_3: *mut tuple_7018,
) -> *mut __union_1_0_48b1 {
    construct_at_a8fb(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_04e7(
    __location: *mut __union_1_0_FunctionType_3b3d,
    __args: in_place_index_t<0>,
    __args_3: *const FunctionType,
) -> *mut __union_1_0_FunctionType_3b3d {
    construct_at_0c45(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_de23(
    __location: *mut __union_1_0_FunctionType_3b3d,
    __args: in_place_index_t<0>,
    __args_3: *mut FunctionType,
) -> *mut __union_1_0_FunctionType_3b3d {
    __Cr_construct_at_T_T_35_d9053::<__union_1_0_FunctionType_3b3d>(
        __location,
        __union_1_0_FunctionType_3b3d::new_FunctionType(__args, __args_3),
    )
}

#[inline]
pub unsafe fn __construct_at_84aa(
    __location: *mut __union_1_0_FunctionType_3b3d,
    __args: in_place_index_t<1>,
    __args_3: *const StructType,
) -> *mut __union_1_0_FunctionType_3b3d {
    construct_at_9f9d(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_8122(
    __location: *mut __union_1_0_FunctionType_3b3d,
    __args: in_place_index_t<1>,
    __args_3: *mut StructType,
) -> *mut __union_1_0_FunctionType_3b3d {
    __Cr_construct_at_T_T_35_d9053::<__union_1_0_FunctionType_3b3d>(
        __location,
        __union_1_0_FunctionType_3b3d::new_1_StructType(__args, __args_3),
    )
}

#[inline]
pub unsafe fn __construct_at_92b6(
    __location: *mut __union_1_0_FunctionType_3b3d,
    __args: in_place_index_t<2>,
    __args_3: *const ArrayType,
) -> *mut __union_1_0_FunctionType_3b3d {
    __Cr_construct_at_T_T_35_d9053::<__union_1_0_FunctionType_3b3d>(
        __location,
        __union_1_0_FunctionType_3b3d::new_2_ArrayType_ref(__args, __args_3),
    )
}

#[inline]
pub unsafe fn __construct_at_649d(
    __location: *mut __union_1_0_FunctionType_3b3d,
    __args: in_place_index_t<2>,
    __args_3: *mut ArrayType,
) -> *mut __union_1_0_FunctionType_3b3d {
    __Cr_construct_at_T_T_35_d9053::<__union_1_0_FunctionType_3b3d>(
        __location,
        __union_1_0_FunctionType_3b3d::new_2_ArrayType(__args, __args_3),
    )
}

#[inline]
pub unsafe fn __construct_at_8b71(
    __location: *mut __union_0_0_i8_ElementOfImplCorpusType,
    __args: in_place_index_t<0>,
    __args_3: i8,
) -> *mut __union_0_0_i8_ElementOfImplCorpusType {
    __Cr_construct_at_T_T_35_d9053::<__union_0_0_i8_ElementOfImplCorpusType>(
        __location,
        __union_0_0_i8_ElementOfImplCorpusType::new(__args, __args_3),
    )
}

#[inline]
pub unsafe fn __construct_at_9b85(
    __location: *mut __union_0_0_i8_ElementOfImplCorpusType,
    __args: in_place_index_t<1>,
    __args_3: ElementOfImplCorpusType,
) -> *mut __union_0_0_i8_ElementOfImplCorpusType {
    __Cr_construct_at_T_T_35_d9053::<__union_0_0_i8_ElementOfImplCorpusType>(
        __location,
        __union_0_0_i8_ElementOfImplCorpusType::__variant_detail_new_in_place_index_t_1_T_724_6fb9b(__args, __args_3),
    )
}

#[inline]
pub unsafe fn __construct_at_1094(
    __location: *mut __union_0_0_47b5,
    __args: in_place_index_t<0>,
    __args_3: ElementOfImplCorpusType,
) -> *mut __union_0_0_47b5 {
    __Cr_construct_at_T_T_35_d9053::<__union_0_0_47b5>(__location, __union_0_0_47b5::new(__args, __args_3))
}

#[inline]
pub unsafe fn __construct_at_6de9(
    __location: *mut __union_0_0_47b5,
    __args: in_place_index_t<1>,
    __args_3: ElementOfImplCorpusType,
) -> *mut __union_0_0_47b5 {
    __Cr_construct_at_T_T_35_d9053::<__union_0_0_47b5>(
        __location,
        __union_0_0_47b5::__variant_detail_new_in_place_index_t_1_T_724_50fdb(__args, __args_3),
    )
}

#[inline]
pub unsafe fn __construct_at_fe4f(
    __location: *mut __union_0_0_47b5,
    __args: in_place_index_t<2>,
    __args_3: *mut tuple_cefd,
) -> *mut __union_0_0_47b5 {
    __Cr_construct_at_T_T_35_d9053::<__union_0_0_47b5>(__location, __union_0_0_47b5::new_2_2194(__args, __args_3))
}

#[inline]
pub unsafe fn __construct_at_d56f(
    __location: *mut __union_0_0_d626,
    __args: in_place_index_t<0>,
    __args_3: *mut __Cr_tuple_39ed7<variant_09ab>,
) -> *mut __union_0_0_d626 {
    __Cr_construct_at_T_T_35_d9053::<__union_0_0_d626>(
        __location,
        __union_0_0_d626::__variant_detail_new_in_place_index_t_0_T_724_04623(__args, __args_3),
    )
}

#[inline]
pub unsafe fn __construct_at_function_fn_975a(
    __location: *mut __Cr_function_703b7<*mut vector_map_string_Value>,
    __args: *const __Cr_function_703b7<*mut vector_map_string_Value>,
) -> *mut __Cr_function_703b7<*mut vector_map_string_Value> {
    __Cr_construct_at_T_T_35_d9053::<__Cr_function_703b7<*mut vector_map_string_Value>>(
        __location,
        <__Cr_function_703b7<*mut vector_map_string_Value>>::__Cr_new_function_fn_ref_c7ee5(__args),
    )
}

#[inline]
pub unsafe fn __construct_at_function_fn_6bd2(
    __location: *mut __Cr_function_703b7<*mut vector_map_string_Value>,
    __args: *mut __Cr_function_703b7<*mut vector_map_string_Value>,
) -> *mut __Cr_function_703b7<*mut vector_map_string_Value> {
    __Cr_construct_at_T_T_35_d9053::<__Cr_function_703b7<*mut vector_map_string_Value>>(
        __location,
        <__Cr_function_703b7<*mut vector_map_string_Value>>::__Cr_new_function_fn_ref_f847d(__args),
    )
}

#[inline]
pub unsafe fn __construct_at_function_fn_5fa1(
    __location: *mut __Cr_function_703b7<*mut vector_set_i32>,
    __args: *const __Cr_function_703b7<*mut vector_set_i32>,
) -> *mut __Cr_function_703b7<*mut vector_set_i32> {
    __Cr_construct_at_T_T_35_d9053::<__Cr_function_703b7<*mut vector_set_i32>>(
        __location,
        <__Cr_function_703b7<*mut vector_set_i32>>::__Cr_new_function_fn_ref_ef8c2(__args),
    )
}

#[inline]
pub unsafe fn __construct_at_function_fn_e0c3(
    __location: *mut __Cr_function_703b7<*mut vector_set_i32>,
    __args: *mut __Cr_function_703b7<*mut vector_set_i32>,
) -> *mut __Cr_function_703b7<*mut vector_set_i32> {
    __Cr_construct_at_T_T_35_d9053::<__Cr_function_703b7<*mut vector_set_i32>>(
        __location,
        <__Cr_function_703b7<*mut vector_set_i32>>::__Cr_new_function_fn_ref_9929d(__args),
    )
}

#[inline]
pub unsafe fn __construct_at_function_fn_2bf7(
    __location: *mut __Cr_function_703b7<*mut vector_string>,
    __args: *const __Cr_function_703b7<*mut vector_string>,
) -> *mut __Cr_function_703b7<*mut vector_string> {
    __Cr_construct_at_T_T_35_d9053::<__Cr_function_703b7<*mut vector_string>>(
        __location,
        <__Cr_function_703b7<*mut vector_string>>::__Cr_new_function_fn_ref_591e5(__args),
    )
}

#[inline]
pub unsafe fn __construct_at_function_fn_10ad(
    __location: *mut __Cr_function_703b7<*mut vector_string>,
    __args: *mut __Cr_function_703b7<*mut vector_string>,
) -> *mut __Cr_function_703b7<*mut vector_string> {
    __Cr_construct_at_T_T_35_d9053::<__Cr_function_703b7<*mut vector_string>>(
        __location,
        <__Cr_function_703b7<*mut vector_string>>::__Cr_new_function_fn_ref_2f61b(__args),
    )
}

#[inline]
pub unsafe fn __construct_at_function_fn_ac5e(
    __location: *mut __Cr_function_703b7<*mut vector_vector_Value>,
    __args: *const __Cr_function_703b7<*mut vector_vector_Value>,
) -> *mut __Cr_function_703b7<*mut vector_vector_Value> {
    __Cr_construct_at_T_T_35_d9053::<__Cr_function_703b7<*mut vector_vector_Value>>(
        __location,
        <__Cr_function_703b7<*mut vector_vector_Value>>::__Cr_new_function_fn_ref_8c59b(__args),
    )
}

#[inline]
pub unsafe fn __construct_at_function_fn_292c(
    __location: *mut __Cr_function_703b7<*mut vector_vector_Value>,
    __args: *mut __Cr_function_703b7<*mut vector_vector_Value>,
) -> *mut __Cr_function_703b7<*mut vector_vector_Value> {
    __Cr_construct_at_T_T_35_d9053::<__Cr_function_703b7<*mut vector_vector_Value>>(
        __location,
        <__Cr_function_703b7<*mut vector_vector_Value>>::__Cr_new_function_fn_ref_27c9e(__args),
    )
}

#[inline]
pub unsafe fn __construct_at_function_fn_c7e0(
    __location: *mut __Cr_function_703b7<*mut vector_vector_i32>,
    __args: *const __Cr_function_703b7<*mut vector_vector_i32>,
) -> *mut __Cr_function_703b7<*mut vector_vector_i32> {
    __Cr_construct_at_T_T_35_d9053::<__Cr_function_703b7<*mut vector_vector_i32>>(
        __location,
        <__Cr_function_703b7<*mut vector_vector_i32>>::__Cr_new_function_fn_ref_43fd7(__args),
    )
}

#[inline]
pub unsafe fn __construct_at_function_fn_1ac8(
    __location: *mut __Cr_function_703b7<*mut vector_vector_i32>,
    __args: *mut __Cr_function_703b7<*mut vector_vector_i32>,
) -> *mut __Cr_function_703b7<*mut vector_vector_i32> {
    __Cr_construct_at_T_T_35_d9053::<__Cr_function_703b7<*mut vector_vector_i32>>(
        __location,
        <__Cr_function_703b7<*mut vector_vector_i32>>::__Cr_new_function_fn_ref_9eb40(__args),
    )
}

#[inline]
pub unsafe fn __construct_at_function_fn_ff84(
    __location: *mut __Cr_function_703b7<*mut vector_vector_u8>,
    __args: *const __Cr_function_703b7<*mut vector_vector_u8>,
) -> *mut __Cr_function_703b7<*mut vector_vector_u8> {
    __Cr_construct_at_T_T_35_d9053::<__Cr_function_703b7<*mut vector_vector_u8>>(
        __location,
        <__Cr_function_703b7<*mut vector_vector_u8>>::__Cr_new_function_fn_ref_467a4(__args),
    )
}

#[inline]
pub unsafe fn __construct_at_function_fn_b138(
    __location: *mut __Cr_function_703b7<*mut vector_vector_u8>,
    __args: *mut __Cr_function_703b7<*mut vector_vector_u8>,
) -> *mut __Cr_function_703b7<*mut vector_vector_u8> {
    __Cr_construct_at_T_T_35_d9053::<__Cr_function_703b7<*mut vector_vector_u8>>(
        __location,
        <__Cr_function_703b7<*mut vector_vector_u8>>::__Cr_new_function_fn_ref_e344b(__args),
    )
}

#[inline]
pub unsafe fn __construct_at_function_fn_3960(
    __location: *mut __Cr_function_703b7<*mut vector_vector_u16>,
    __args: *const __Cr_function_703b7<*mut vector_vector_u16>,
) -> *mut __Cr_function_703b7<*mut vector_vector_u16> {
    __Cr_construct_at_T_T_35_d9053::<__Cr_function_703b7<*mut vector_vector_u16>>(
        __location,
        <__Cr_function_703b7<*mut vector_vector_u16>>::__Cr_new_function_fn_ref_197c4(__args),
    )
}

#[inline]
pub unsafe fn __construct_at_function_fn_208a(
    __location: *mut __Cr_function_703b7<*mut vector_vector_u16>,
    __args: *mut __Cr_function_703b7<*mut vector_vector_u16>,
) -> *mut __Cr_function_703b7<*mut vector_vector_u16> {
    __Cr_construct_at_T_T_35_d9053::<__Cr_function_703b7<*mut vector_vector_u16>>(
        __location,
        <__Cr_function_703b7<*mut vector_vector_u16>>::__Cr_new_function_fn_ref_09c0d(__args),
    )
}

#[inline]
pub unsafe fn __construct_at_function_fn_3684(
    __location: *mut __Cr_function_703b7<*mut vector_vector_DriverActionSpec>,
    __args: *const __Cr_function_703b7<*mut vector_vector_DriverActionSpec>,
) -> *mut __Cr_function_703b7<*mut vector_vector_DriverActionSpec> {
    __Cr_construct_at_T_T_35_d9053::<__Cr_function_703b7<*mut vector_vector_DriverActionSpec>>(
        __location,
        <__Cr_function_703b7<*mut vector_vector_DriverActionSpec>>::__Cr_new_function_fn_ref_e5e46(__args),
    )
}

#[inline]
pub unsafe fn __construct_at_function_fn_7d39(
    __location: *mut __Cr_function_703b7<*mut vector_vector_DriverActionSpec>,
    __args: *mut __Cr_function_703b7<*mut vector_vector_DriverActionSpec>,
) -> *mut __Cr_function_703b7<*mut vector_vector_DriverActionSpec> {
    __Cr_construct_at_T_T_35_d9053::<__Cr_function_703b7<*mut vector_vector_DriverActionSpec>>(
        __location,
        <__Cr_function_703b7<*mut vector_vector_DriverActionSpec>>::__Cr_new_function_fn_ref_8e922(__args),
    )
}

#[inline]
pub unsafe fn __construct_at_function_fn_029f(
    __location: *mut __Cr_function_703b7<*mut vector_vector_EdgeSpec>,
    __args: *const __Cr_function_703b7<*mut vector_vector_EdgeSpec>,
) -> *mut __Cr_function_703b7<*mut vector_vector_EdgeSpec> {
    __Cr_construct_at_T_T_35_d9053::<__Cr_function_703b7<*mut vector_vector_EdgeSpec>>(
        __location,
        <__Cr_function_703b7<*mut vector_vector_EdgeSpec>>::__Cr_new_function_fn_ref_583f0(__args),
    )
}

#[inline]
pub unsafe fn __construct_at_function_fn_80f3(
    __location: *mut __Cr_function_703b7<*mut vector_vector_EdgeSpec>,
    __args: *mut __Cr_function_703b7<*mut vector_vector_EdgeSpec>,
) -> *mut __Cr_function_703b7<*mut vector_vector_EdgeSpec> {
    __Cr_construct_at_T_T_35_d9053::<__Cr_function_703b7<*mut vector_vector_EdgeSpec>>(
        __location,
        <__Cr_function_703b7<*mut vector_vector_EdgeSpec>>::__Cr_new_function_fn_ref_fd365(__args),
    )
}

#[inline]
pub unsafe fn __construct_at_function_fn_3ac0(
    __location: *mut __Cr_function_703b7<*mut vector_vector_SourceModuleSpec>,
    __args: *const __Cr_function_703b7<*mut vector_vector_SourceModuleSpec>,
) -> *mut __Cr_function_703b7<*mut vector_vector_SourceModuleSpec> {
    __Cr_construct_at_T_T_35_d9053::<__Cr_function_703b7<*mut vector_vector_SourceModuleSpec>>(
        __location,
        <__Cr_function_703b7<*mut vector_vector_SourceModuleSpec>>::__Cr_new_function_fn_ref_82ddd(__args),
    )
}

#[inline]
pub unsafe fn __construct_at_function_fn_42e0(
    __location: *mut __Cr_function_703b7<*mut vector_vector_SourceModuleSpec>,
    __args: *mut __Cr_function_703b7<*mut vector_vector_SourceModuleSpec>,
) -> *mut __Cr_function_703b7<*mut vector_vector_SourceModuleSpec> {
    __Cr_construct_at_T_T_35_d9053::<__Cr_function_703b7<*mut vector_vector_SourceModuleSpec>>(
        __location,
        <__Cr_function_703b7<*mut vector_vector_SourceModuleSpec>>::__Cr_new_function_fn_ref_eb673(__args),
    )
}

#[inline]
pub unsafe fn __construct_at_function_fn_db06(
    __location: *mut __Cr_function_703b7<*mut vector_vector_StmtSpec>,
    __args: *const __Cr_function_703b7<*mut vector_vector_StmtSpec>,
) -> *mut __Cr_function_703b7<*mut vector_vector_StmtSpec> {
    __Cr_construct_at_T_T_35_d9053::<__Cr_function_703b7<*mut vector_vector_StmtSpec>>(
        __location,
        <__Cr_function_703b7<*mut vector_vector_StmtSpec>>::__Cr_new_function_fn_ref_ce16b(__args),
    )
}

#[inline]
pub unsafe fn __construct_at_function_fn_a630(
    __location: *mut __Cr_function_703b7<*mut vector_vector_StmtSpec>,
    __args: *mut __Cr_function_703b7<*mut vector_vector_StmtSpec>,
) -> *mut __Cr_function_703b7<*mut vector_vector_StmtSpec> {
    __Cr_construct_at_T_T_35_d9053::<__Cr_function_703b7<*mut vector_vector_StmtSpec>>(
        __location,
        <__Cr_function_703b7<*mut vector_vector_StmtSpec>>::__Cr_new_function_fn_ref_710d2(__args),
    )
}

#[inline]
pub unsafe fn __construct_at_function_fn_bb2e(
    __location: *mut __Cr_function_703b7<*mut vector_vector_u8>,
    __args: *const __Cr_function_703b7<*mut vector_vector_u8>,
) -> *mut __Cr_function_703b7<*mut vector_vector_u8> {
    __Cr_construct_at_T_T_35_d9053::<__Cr_function_703b7<*mut vector_vector_u8>>(
        __location,
        <__Cr_function_703b7<*mut vector_vector_u8>>::__Cr_new_function_fn_ref_3938f(__args),
    )
}

#[inline]
pub unsafe fn __construct_at_function_fn_8833(
    __location: *mut __Cr_function_703b7<*mut vector_vector_u8>,
    __args: *mut __Cr_function_703b7<*mut vector_vector_u8>,
) -> *mut __Cr_function_703b7<*mut vector_vector_u8> {
    __Cr_construct_at_T_T_35_d9053::<__Cr_function_703b7<*mut vector_vector_u8>>(
        __location,
        <__Cr_function_703b7<*mut vector_vector_u8>>::__Cr_new_function_fn_ref_d9832(__args),
    )
}

#[inline]
pub unsafe fn __construct_at_function_fn_ac26(
    __location: *mut __Cr_function_703b7<*mut vector_vector_FuzzBinopOp>,
    __args: *const __Cr_function_703b7<*mut vector_vector_FuzzBinopOp>,
) -> *mut __Cr_function_703b7<*mut vector_vector_FuzzBinopOp> {
    __Cr_construct_at_T_T_35_d9053::<__Cr_function_703b7<*mut vector_vector_FuzzBinopOp>>(
        __location,
        <__Cr_function_703b7<*mut vector_vector_FuzzBinopOp>>::__Cr_new_function_fn_ref_4b04b(__args),
    )
}

#[inline]
pub unsafe fn __construct_at_function_fn_a8c2(
    __location: *mut __Cr_function_703b7<*mut vector_vector_FuzzBinopOp>,
    __args: *mut __Cr_function_703b7<*mut vector_vector_FuzzBinopOp>,
) -> *mut __Cr_function_703b7<*mut vector_vector_FuzzBinopOp> {
    __Cr_construct_at_T_T_35_d9053::<__Cr_function_703b7<*mut vector_vector_FuzzBinopOp>>(
        __location,
        <__Cr_function_703b7<*mut vector_vector_FuzzBinopOp>>::__Cr_new_function_fn_ref_f63a8(__args),
    )
}

#[inline]
pub unsafe fn __construct_at_function_fn_6268(
    __location: *mut __Cr_function_703b7<*mut vector_vector_FieldType>,
    __args: *const __Cr_function_703b7<*mut vector_vector_FieldType>,
) -> *mut __Cr_function_703b7<*mut vector_vector_FieldType> {
    __Cr_construct_at_T_T_35_d9053::<__Cr_function_703b7<*mut vector_vector_FieldType>>(
        __location,
        <__Cr_function_703b7<*mut vector_vector_FieldType>>::__Cr_new_function_fn_ref_e6c7c(__args),
    )
}

#[inline]
pub unsafe fn __construct_at_function_fn_8c64(
    __location: *mut __Cr_function_703b7<*mut vector_vector_FieldType>,
    __args: *mut __Cr_function_703b7<*mut vector_vector_FieldType>,
) -> *mut __Cr_function_703b7<*mut vector_vector_FieldType> {
    __Cr_construct_at_T_T_35_d9053::<__Cr_function_703b7<*mut vector_vector_FieldType>>(
        __location,
        <__Cr_function_703b7<*mut vector_vector_FieldType>>::__Cr_new_function_fn_ref_362ad(__args),
    )
}

#[inline]
pub unsafe fn __construct_at_function_fn_3471(
    __location: *mut __Cr_function_703b7<*mut vector_vector_Module>,
    __args: *const __Cr_function_703b7<*mut vector_vector_Module>,
) -> *mut __Cr_function_703b7<*mut vector_vector_Module> {
    __Cr_construct_at_T_T_35_d9053::<__Cr_function_703b7<*mut vector_vector_Module>>(
        __location,
        <__Cr_function_703b7<*mut vector_vector_Module>>::__Cr_new_function_fn_ref_428ee(__args),
    )
}

#[inline]
pub unsafe fn __construct_at_function_fn_238e(
    __location: *mut __Cr_function_703b7<*mut vector_vector_Module>,
    __args: *mut __Cr_function_703b7<*mut vector_vector_Module>,
) -> *mut __Cr_function_703b7<*mut vector_vector_Module> {
    __Cr_construct_at_T_T_35_d9053::<__Cr_function_703b7<*mut vector_vector_Module>>(
        __location,
        <__Cr_function_703b7<*mut vector_vector_Module>>::__Cr_new_function_fn_ref_93265(__args),
    )
}

#[inline]
pub unsafe fn __construct_at_function_fn_3265(
    __location: *mut __Cr_function_703b7<*mut vector_vector_RecursionGroup>,
    __args: *const __Cr_function_703b7<*mut vector_vector_RecursionGroup>,
) -> *mut __Cr_function_703b7<*mut vector_vector_RecursionGroup> {
    __Cr_construct_at_T_T_35_d9053::<__Cr_function_703b7<*mut vector_vector_RecursionGroup>>(
        __location,
        <__Cr_function_703b7<*mut vector_vector_RecursionGroup>>::__Cr_new_function_fn_ref_7fd05(__args),
    )
}

#[inline]
pub unsafe fn __construct_at_function_fn_1ca9(
    __location: *mut __Cr_function_703b7<*mut vector_vector_RecursionGroup>,
    __args: *mut __Cr_function_703b7<*mut vector_vector_RecursionGroup>,
) -> *mut __Cr_function_703b7<*mut vector_vector_RecursionGroup> {
    __Cr_construct_at_T_T_35_d9053::<__Cr_function_703b7<*mut vector_vector_RecursionGroup>>(
        __location,
        <__Cr_function_703b7<*mut vector_vector_RecursionGroup>>::__Cr_new_function_fn_ref_06fe5(__args),
    )
}

#[inline]
pub unsafe fn __construct_at_function_fn_58d0(
    __location: *mut __Cr_function_703b7<*mut vector_vector_SubType>,
    __args: *const __Cr_function_703b7<*mut vector_vector_SubType>,
) -> *mut __Cr_function_703b7<*mut vector_vector_SubType> {
    __Cr_construct_at_T_T_35_d9053::<__Cr_function_703b7<*mut vector_vector_SubType>>(
        __location,
        <__Cr_function_703b7<*mut vector_vector_SubType>>::__Cr_new_function_fn_ref_535c6(__args),
    )
}

#[inline]
pub unsafe fn __construct_at_function_fn_2b93(
    __location: *mut __Cr_function_703b7<*mut vector_vector_SubType>,
    __args: *mut __Cr_function_703b7<*mut vector_vector_SubType>,
) -> *mut __Cr_function_703b7<*mut vector_vector_SubType> {
    __Cr_construct_at_T_T_35_d9053::<__Cr_function_703b7<*mut vector_vector_SubType>>(
        __location,
        <__Cr_function_703b7<*mut vector_vector_SubType>>::__Cr_new_function_fn_ref_cdc12(__args),
    )
}

#[inline]
pub unsafe fn __construct_at_function_fn_5276(
    __location: *mut __Cr_function_703b7<*mut vector_vector_ValType>,
    __args: *const __Cr_function_703b7<*mut vector_vector_ValType>,
) -> *mut __Cr_function_703b7<*mut vector_vector_ValType> {
    __Cr_construct_at_T_T_35_d9053::<__Cr_function_703b7<*mut vector_vector_ValType>>(
        __location,
        <__Cr_function_703b7<*mut vector_vector_ValType>>::__Cr_new_function_fn_ref_3f55d(__args),
    )
}

#[inline]
pub unsafe fn __construct_at_function_fn_4ac2(
    __location: *mut __Cr_function_703b7<*mut vector_vector_ValType>,
    __args: *mut __Cr_function_703b7<*mut vector_vector_ValType>,
) -> *mut __Cr_function_703b7<*mut vector_vector_ValType> {
    __Cr_construct_at_T_T_35_d9053::<__Cr_function_703b7<*mut vector_vector_ValType>>(
        __location,
        <__Cr_function_703b7<*mut vector_vector_ValType>>::__Cr_new_function_fn_ref_c8e3b(__args),
    )
}

#[inline]
pub unsafe fn __construct_at_list_CopyableAny_d636(
    __location: *mut list_CopyableAny,
    __args: *const list_CopyableAny,
) -> *mut list_CopyableAny {
    construct_at_list_CopyableAny_6fa3(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_dcd9(
    __location: *mut list_ElementOfImplCorpusType,
    __args: *const list_ElementOfImplCorpusType,
) -> *mut list_ElementOfImplCorpusType {
    construct_at_58e2(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_list_i32_c99a(__location: *mut list_i32, __args: *const list_i32) -> *mut list_i32 {
    construct_at_list_i32_list_i32_ptr(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_46de(__location: *mut list_6dd3, __args: *const list_6dd3) -> *mut list_6dd3 {
    construct_at_77bf(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_cffc(
    __location: *mut list_tuple_string_CopyableAny,
    __args: *const list_tuple_string_CopyableAny,
) -> *mut list_tuple_string_CopyableAny {
    construct_at_93cc(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_b245(__location: *mut list_c7b7, __args: *const list_c7b7) -> *mut list_c7b7 {
    construct_at_57b4(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_7413(__location: *mut list_24c3, __args: *const list_24c3) -> *mut list_24c3 {
    construct_at_74e7(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_de13(__location: *mut list_24c3, __args: *mut list_24c3) -> *mut list_24c3 {
    construct_at_5e0a(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_map_i32_i32_map_i32_i32_ptr(__location: *mut map_i32_i32) -> *mut map_i32_i32 {
    construct_at_map_i32_i32_map_i32_i32_ptr(__location)
}

#[inline]
pub unsafe fn __construct_at_map_i32_i32_1b3f(
    __location: *mut map_i32_i32,
    __args: *mut map_i32_i32,
) -> *mut map_i32_i32 {
    construct_at_map_i32_i32_map_i32_i32_ptr_map_i32_i32_ref(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_optional_ASTNode_dcd5(
    __location: *mut __Cr_optional_695cf<ASTNode, __optional_move_base_ASTNode_0>,
    __args: *mut __Cr_optional_695cf<ASTNode, __optional_move_base_ASTNode_0>,
) -> *mut __Cr_optional_695cf<ASTNode, __optional_move_base_ASTNode_0> {
    construct_at_optional_ASTNode_cac7(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_optional_i32_optional_i32_ptr(
    __location: *mut __Cr_optional_15d95<i32>,
) -> *mut __Cr_optional_15d95<i32> {
    __Cr_construct_at_T_T_35_d9053::<__Cr_optional_15d95<i32>>(__location, __Cr_optional_15d95::<i32>::__Cr_new_fc009())
}

#[inline]
pub unsafe fn __construct_at_8866(
    __location: *mut pair<i32, i32>,
    __args: piecewise_construct_t,
    __args_3: __Cr_tuple_39ed7<*mut i32>,
    __args_4: __Cr_tuple_39ed7<*const i32>,
) -> *mut pair<i32, i32> {
    __Cr_construct_at_T_T_35_d9053::<pair<i32, i32>>(
        __location,
        pair::<i32, i32>::new_i32_ref_i32_ref(__args, __args_3, __args_4),
    )
}

#[inline]
pub unsafe fn __construct_at_febd(
    __location: *mut pair_const_i32_string,
    __args: piecewise_construct_t,
    __args_3: __Cr_tuple_39ed7<*mut i32>,
    __args_4: __Cr_tuple_ae173,
) -> *mut pair_const_i32_string {
    construct_at_003a(__location, __args, __args_3, __args_4)
}

#[inline]
pub unsafe fn __construct_at_ea4b(
    __location: *mut pair_const_i32_MoveOnlyType_i32,
    __args: piecewise_construct_t,
    __args_3: __Cr_tuple_39ed7<*const i32>,
    __args_4: __Cr_tuple_ae173,
) -> *mut pair_const_i32_MoveOnlyType_i32 {
    __Cr_construct_at_T_T_35_d9053::<pair_const_i32_MoveOnlyType_i32>(
        __location,
        pair_const_i32_MoveOnlyType_i32::__Cr_new_i32_ref_piecewise_construct_t_tuple_i32_ref_tuple_213_27422(
            __args, __args_3, __args_4,
        ),
    )
}

#[inline]
pub unsafe fn __construct_at_f055(
    __location: *mut pair_const_i32_MoveOnlyType_i32,
    __args: *mut pair_const_i32_MoveOnlyType_i32,
) -> *mut pair_const_i32_MoveOnlyType_i32 {
    construct_at_5010(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_d43f(
    __location: *mut pair<i32, String16>,
    __args: piecewise_construct_t,
    __args_3: __Cr_tuple_39ed7<*mut i32>,
    __args_4: __Cr_tuple_ae173,
) -> *mut pair<i32, String16> {
    construct_at_12ac(__location, __args, __args_3, __args_4)
}

#[inline]
pub unsafe fn __construct_at_3c64(
    __location: *mut pair_const_string_Value,
    __args: *mut pair_const_string_Value,
) -> *mut pair_const_string_Value {
    construct_at_62e7(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_2ba9(
    __location: *mut pair_const_string_bool,
    __args: *mut pair<*mut i8, bool>,
) -> *mut pair_const_string_bool {
    construct_at_2bc9(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_a708(
    __location: *mut pair_const_string_unique_ptr_Entry,
    __args: *const i8,
    __args_3: *mut *mut rt::c_void,
) -> *mut pair_const_string_unique_ptr_Entry {
    construct_at_88b3(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_909f(
    __location: *mut pair_const_string_Global_Module,
    __args: *mut basic_string<i8>,
    __args_3: *mut Global<Module>,
) -> *mut pair_const_string_Global_Module {
    construct_at_9960(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_eda1(
    __location: *mut pair_const_string_CapturedOperation,
    __args: piecewise_construct_t,
    __args_3: __Cr_tuple_39ed7<*const basic_string<i8>>,
    __args_4: __Cr_tuple_ae173,
) -> *mut pair_const_string_CapturedOperation {
    construct_at_f7f7(__location, __args, __args_3, __args_4)
}

#[inline]
pub unsafe fn __construct_at_f3c2(
    __location: *mut pair_const_string_CapturedOperation,
    __args: *mut pair_const_string_CapturedOperation,
) -> *mut pair_const_string_CapturedOperation {
    construct_at_be9e(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_20e3(
    __location: *mut pair_const_string_CachedKey,
    __args: piecewise_construct_t,
    __args_3: __Cr_tuple_39ed7<*const basic_string<i8>>,
    __args_4: __Cr_tuple_ae173,
) -> *mut pair_const_string_CachedKey {
    construct_at_2481(__location, __args, __args_3, __args_4)
}

#[inline]
pub unsafe fn __construct_at_dac3(
    __location: *mut pair_const_string_JsonValue,
    __args: piecewise_construct_t,
    __args_3: __Cr_tuple_39ed7<*mut basic_string<i8>>,
    __args_4: __Cr_tuple_ae173,
) -> *mut pair_const_string_JsonValue {
    construct_at_c81e(__location, __args, __args_3, __args_4)
}

#[inline]
pub unsafe fn __construct_at_2294(
    __location: *mut pair<u32, BranchHintMap>,
    __args: piecewise_construct_t,
    __args_3: __Cr_tuple_39ed7<*mut u32>,
    __args_4: __Cr_tuple_ae173,
) -> *mut pair<u32, BranchHintMap> {
    __Cr_construct_at_T_T_35_d9053::<pair<u32, BranchHintMap>>(
        __location,
        pair::<u32, BranchHintMap>::__Cr_new_u32_ref_piecewise_construct_t_tuple_u32_ref_tuple_213_6ef28(
            __args, __args_3, __args_4,
        ),
    )
}

#[inline]
pub unsafe fn __construct_at_24e7(
    __location: *mut pair_const_usize_MoveOnlyType_usize,
    __args: *mut pair_const_usize_MoveOnlyType_usize,
) -> *mut pair_const_usize_MoveOnlyType_usize {
    construct_at_abf8(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_ae30(
    __location: *mut pair_const_usize_MoveOnlyType_usize,
    __args: usize,
    __args_3: *mut MoveOnlyType<usize>,
) -> *mut pair_const_usize_MoveOnlyType_usize {
    construct_at_2435(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_354d(
    __location: *mut pair_const_string_f1fd,
    __args: *mut pair_const_string_f1fd,
) -> *mut pair_const_string_f1fd {
    construct_at_7b14(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_6535(
    __location: *mut pair<__Cr_unique_ptr_Task_abff1, TimeTicks>,
    __args: *mut __Cr_unique_ptr_Task_abff1,
    __args_3: *mut TimeTicks,
) -> *mut pair<__Cr_unique_ptr_Task_abff1, TimeTicks> {
    __Cr_construct_at_T_T_35_d9053::<pair<__Cr_unique_ptr_Task_abff1, TimeTicks>>(
        __location,
        pair::<__Cr_unique_ptr_Task_abff1, TimeTicks>::__Cr_new_T_T_155_7158f(__args, __args_3),
    )
}

#[inline]
pub unsafe fn __construct_at_5fd2(
    __location: *mut pair<vector_i32, vector_i32>,
    __args: *const pair<vector_i32, vector_i32>,
) -> *mut pair<vector_i32, vector_i32> {
    construct_at_208a(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_b333(__location: *mut pair_3bd7, __args: *const pair_3bd7) -> *mut pair_3bd7 {
    construct_at_b904(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_pair_u32_string_7e62(
    __location: *mut pair_const_u32_string,
    __args: u32,
    __args_3: *mut basic_string<i8>,
) -> *mut pair_const_u32_string {
    construct_at_pair_u32_string_ed4c(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_2aa4(
    __location: *mut __Cr_shared_ptr_TestInfo_32115,
    __args: *mut ParameterizedTestSuiteInfo_TestInfo<RandomNumberGeneratorTest, i32>,
) -> *mut __Cr_shared_ptr_TestInfo_32115 {
    __Cr_construct_at_T_T_35_d9053::<__Cr_shared_ptr_TestInfo_32115>(
        __location,
        __Cr_shared_ptr_TestInfo_32115::__Cr_new_TestInfo_0_TestInfo_ptr_300_9e40f(__args),
    )
}

#[inline]
pub unsafe fn __construct_at_627e(
    __location: *mut __Cr_shared_ptr_TestInfo_48e9b,
    __args: *mut ParameterizedTestSuiteInfo_TestInfo<BytecodeVerifierForbiddenRuntimeFunctionTest, Runtime_FunctionId>,
) -> *mut __Cr_shared_ptr_TestInfo_48e9b {
    __Cr_construct_at_T_T_35_d9053::<__Cr_shared_ptr_TestInfo_48e9b>(
        __location,
        __Cr_shared_ptr_TestInfo_48e9b::__Cr_new_TestInfo_0_TestInfo_ptr_300_2cd00(__args),
    )
}

#[inline]
pub unsafe fn __construct_at_cad0(
    __location: *mut __Cr_shared_ptr_TestInfo_a4087,
    __args: *mut ParameterizedTestSuiteInfo_TestInfo<ExperimentalFlagImplicationTest, FlagAndName>,
) -> *mut __Cr_shared_ptr_TestInfo_a4087 {
    __Cr_construct_at_T_T_35_d9053::<__Cr_shared_ptr_TestInfo_a4087>(
        __location,
        __Cr_shared_ptr_TestInfo_a4087::__Cr_new_TestInfo_0_TestInfo_ptr_300_6692a(__args),
    )
}

#[inline]
pub unsafe fn __construct_at_25ba(
    __location: *mut __Cr_shared_ptr_TestInfo_ace03,
    __args: *mut ParameterizedTestSuiteInfo_TestInfo<MicrotaskQueueTest, MicrotaskQueueTestConfig>,
) -> *mut __Cr_shared_ptr_TestInfo_ace03 {
    __Cr_construct_at_T_T_35_d9053::<__Cr_shared_ptr_TestInfo_ace03>(
        __location,
        __Cr_shared_ptr_TestInfo_ace03::__Cr_new_TestInfo_0_TestInfo_ptr_300_9c7b9(__args),
    )
}

#[inline]
pub unsafe fn __construct_at_7078(
    __location: *mut __Cr_shared_ptr_TestInfo_e1c50,
    __args: *mut ParameterizedTestSuiteInfo_TestInfo<SlotConstraintTest, tuple_ParameterType_i32>,
) -> *mut __Cr_shared_ptr_TestInfo_e1c50 {
    __Cr_construct_at_T_T_35_d9053::<__Cr_shared_ptr_TestInfo_e1c50>(
        __location,
        __Cr_shared_ptr_TestInfo_e1c50::__Cr_new_TestInfo_0_TestInfo_ptr_300_59483(__args),
    )
}

#[inline]
pub unsafe fn __construct_at_6bbd(
    __location: *mut __Cr_shared_ptr_TestInfo_e090a,
    __args: *mut ParameterizedTestSuiteInfo_TestInfo<CommonSharedOperatorTest, SharedOperator>,
) -> *mut __Cr_shared_ptr_TestInfo_e090a {
    __Cr_construct_at_T_T_35_d9053::<__Cr_shared_ptr_TestInfo_e090a>(
        __location,
        __Cr_shared_ptr_TestInfo_e090a::__Cr_new_TestInfo_0_TestInfo_ptr_300_33a5b(__args),
    )
}

#[inline]
pub unsafe fn __construct_at_4711(
    __location: *mut __Cr_shared_ptr_TestInfo_70141,
    __args: *mut ParameterizedTestSuiteInfo_TestInfo<
        JSSharedOperatorTest,
        crate::test_::unittests::compiler::js_operator_unittest::SharedOperator,
    >,
) -> *mut __Cr_shared_ptr_TestInfo_70141 {
    __Cr_construct_at_T_T_35_d9053::<__Cr_shared_ptr_TestInfo_70141>(
        __location,
        __Cr_shared_ptr_TestInfo_70141::__Cr_new_TestInfo_0_TestInfo_ptr_300_a95c2(__args),
    )
}

#[inline]
pub unsafe fn __construct_at_ae3b(
    __location: *mut __Cr_shared_ptr_TestInfo_d1edd,
    __args: *mut ParameterizedTestSuiteInfo_TestInfo<MachineLoadOperatorTest, tuple_ce01>,
) -> *mut __Cr_shared_ptr_TestInfo_d1edd {
    __Cr_construct_at_T_T_35_d9053::<__Cr_shared_ptr_TestInfo_d1edd>(
        __location,
        __Cr_shared_ptr_TestInfo_d1edd::__Cr_new_TestInfo_0_TestInfo_ptr_300_5cce1(__args),
    )
}

#[inline]
pub unsafe fn __construct_at_6c8e(
    __location: *mut __Cr_shared_ptr_TestInfo_dd7a5,
    __args: *mut ParameterizedTestSuiteInfo_TestInfo<MachineStoreOperatorTest, tuple_d5eb>,
) -> *mut __Cr_shared_ptr_TestInfo_dd7a5 {
    __Cr_construct_at_T_T_35_d9053::<__Cr_shared_ptr_TestInfo_dd7a5>(
        __location,
        __Cr_shared_ptr_TestInfo_dd7a5::__Cr_new_TestInfo_0_TestInfo_ptr_300_c0a16(__args),
    )
}

#[inline]
pub unsafe fn __construct_at_7457(
    __location: *mut __Cr_shared_ptr_TestInfo_292c7,
    __args: *mut ParameterizedTestSuiteInfo_TestInfo<SimplifiedElementAccessOperatorTest, ElementAccess>,
) -> *mut __Cr_shared_ptr_TestInfo_292c7 {
    __Cr_construct_at_T_T_35_d9053::<__Cr_shared_ptr_TestInfo_292c7>(
        __location,
        __Cr_shared_ptr_TestInfo_292c7::__Cr_new_TestInfo_0_TestInfo_ptr_300_94857(__args),
    )
}

#[inline]
pub unsafe fn __construct_at_eee7(
    __location: *mut __Cr_shared_ptr_TestInfo_b1149,
    __args: *mut ParameterizedTestSuiteInfo_TestInfo<SimplifiedPureOperatorTest, PureOperator>,
) -> *mut __Cr_shared_ptr_TestInfo_b1149 {
    __Cr_construct_at_T_T_35_d9053::<__Cr_shared_ptr_TestInfo_b1149>(
        __location,
        __Cr_shared_ptr_TestInfo_b1149::__Cr_new_TestInfo_0_TestInfo_ptr_300_8d4d1(__args),
    )
}

#[inline]
pub unsafe fn __construct_at_418a(
    __location: *mut __Cr_shared_ptr_TestInfo_58c94,
    __args: *mut ParameterizedTestSuiteInfo_TestInfo<LoopUnrollingAnalyzerSmallLoopTest, BoundedLoop>,
) -> *mut __Cr_shared_ptr_TestInfo_58c94 {
    __Cr_construct_at_T_T_35_d9053::<__Cr_shared_ptr_TestInfo_58c94>(
        __location,
        __Cr_shared_ptr_TestInfo_58c94::__Cr_new_TestInfo_0_TestInfo_ptr_300_3c8f9(__args),
    )
}

#[inline]
pub unsafe fn __construct_at_03e7(
    __location: *mut __Cr_shared_ptr_TestInfo_47978,
    __args: *mut ParameterizedTestSuiteInfo_TestInfo<LoopUnrollingAnalyzerPartialUnrollTest, BoundedPartialLoop>,
) -> *mut __Cr_shared_ptr_TestInfo_47978 {
    __Cr_construct_at_T_T_35_d9053::<__Cr_shared_ptr_TestInfo_47978>(
        __location,
        __Cr_shared_ptr_TestInfo_47978::__Cr_new_TestInfo_0_TestInfo_ptr_300_0ca96(__args),
    )
}

#[inline]
pub unsafe fn __construct_at_34af(
    __location: *mut __Cr_shared_ptr_TestInfo_a4fb9,
    __args: *mut ParameterizedTestSuiteInfo_TestInfo<
        TurboshaftInstructionSelectorTestWithParam_MachineType,
        MachineType,
    >,
) -> *mut __Cr_shared_ptr_TestInfo_a4fb9 {
    __Cr_construct_at_T_T_35_d9053::<__Cr_shared_ptr_TestInfo_a4fb9>(
        __location,
        __Cr_shared_ptr_TestInfo_a4fb9::__Cr_new_TestInfo_0_TestInfo_ptr_300_ee877(__args),
    )
}

#[inline]
pub unsafe fn __construct_at_41a3(
    __location: *mut __Cr_shared_ptr_TestInfo_8fbc1,
    __args: *mut ParameterizedTestSuiteInfo_TestInfo<
        TurboshaftInstructionSelectorChangeUint32ToUint64Test,
        BinaryOperation,
    >,
) -> *mut __Cr_shared_ptr_TestInfo_8fbc1 {
    __Cr_construct_at_T_T_35_d9053::<__Cr_shared_ptr_TestInfo_8fbc1>(
        __location,
        __Cr_shared_ptr_TestInfo_8fbc1::__Cr_new_TestInfo_0_TestInfo_ptr_300_c02df(__args),
    )
}

#[inline]
pub unsafe fn __construct_at_fe13(
    __location: *mut __Cr_shared_ptr_TestInfo_acf37,
    __args: *mut ParameterizedTestSuiteInfo_TestInfo<
        TurboshaftInstructionSelectorChangeInt32ToInt64Test,
        LoadWithToInt64Extension,
    >,
) -> *mut __Cr_shared_ptr_TestInfo_acf37 {
    __Cr_construct_at_T_T_35_d9053::<__Cr_shared_ptr_TestInfo_acf37>(
        __location,
        __Cr_shared_ptr_TestInfo_acf37::__Cr_new_TestInfo_0_TestInfo_ptr_300_9cde2(__args),
    )
}

#[inline]
pub unsafe fn __construct_at_8460(
    __location: *mut __Cr_shared_ptr_TestInfo_e733f,
    __args: *mut ParameterizedTestSuiteInfo_TestInfo<
        TurboshaftInstructionSelectorElidedChangeUint32ToUint64Test,
        MachInst2,
    >,
) -> *mut __Cr_shared_ptr_TestInfo_e733f {
    __Cr_construct_at_T_T_35_d9053::<__Cr_shared_ptr_TestInfo_e733f>(
        __location,
        __Cr_shared_ptr_TestInfo_e733f::__Cr_new_TestInfo_0_TestInfo_ptr_300_0de18(__args),
    )
}

#[inline]
pub unsafe fn __construct_at_0528(
    __location: *mut __Cr_shared_ptr_TestInfo_906d9,
    __args: *mut ParameterizedTestSuiteInfo_TestInfo<TurboshaftInstructionSelectorMemoryAccessTest, MemoryAccess>,
) -> *mut __Cr_shared_ptr_TestInfo_906d9 {
    __Cr_construct_at_T_T_35_d9053::<__Cr_shared_ptr_TestInfo_906d9>(
        __location,
        __Cr_shared_ptr_TestInfo_906d9::__Cr_new_TestInfo_0_TestInfo_ptr_300_ef03a(__args),
    )
}

#[inline]
pub unsafe fn __construct_at_0f16(
    __location: *mut __Cr_shared_ptr_TestInfo_36875,
    __args: *mut ParameterizedTestSuiteInfo_TestInfo<TurboshaftInstructionSelectorAddSub128Test, AddOrSub128>,
) -> *mut __Cr_shared_ptr_TestInfo_36875 {
    __Cr_construct_at_T_T_35_d9053::<__Cr_shared_ptr_TestInfo_36875>(
        __location,
        __Cr_shared_ptr_TestInfo_36875::__Cr_new_TestInfo_0_TestInfo_ptr_300_860fd(__args),
    )
}

#[inline]
pub unsafe fn __construct_at_bcb0(
    __location: *mut __Cr_shared_ptr_TestInfo_ac99e,
    __args: *mut ParameterizedTestSuiteInfo_TestInfo<TurboshaftInstructionSelectorSIMDArchShuffleTest, ArchShuffle>,
) -> *mut __Cr_shared_ptr_TestInfo_ac99e {
    __Cr_construct_at_T_T_35_d9053::<__Cr_shared_ptr_TestInfo_ac99e>(
        __location,
        __Cr_shared_ptr_TestInfo_ac99e::__Cr_new_TestInfo_0_TestInfo_ptr_300_5e64b(__args),
    )
}

#[inline]
pub unsafe fn __construct_at_e330(
    __location: *mut __Cr_shared_ptr_TestInfo_d00de,
    __args: *mut ParameterizedTestSuiteInfo_TestInfo<
        TurboshaftInstructionSelectorBranchIfOverflowTest,
        OverflowBinopOp,
    >,
) -> *mut __Cr_shared_ptr_TestInfo_d00de {
    __Cr_construct_at_T_T_35_d9053::<__Cr_shared_ptr_TestInfo_d00de>(
        __location,
        __Cr_shared_ptr_TestInfo_d00de::__Cr_new_TestInfo_0_TestInfo_ptr_300_2d0d5(__args),
    )
}

#[inline]
pub unsafe fn __construct_at_3fbc(
    __location: *mut __Cr_shared_ptr_TestInfo_03b8b,
    __args: *mut ParameterizedTestSuiteInfo_TestInfo<
        TurboshaftInstructionSelectorSIMDShuffleWithZeroInputTest,
        ShuffleWithZeroInput,
    >,
) -> *mut __Cr_shared_ptr_TestInfo_03b8b {
    __Cr_construct_at_T_T_35_d9053::<__Cr_shared_ptr_TestInfo_03b8b>(
        __location,
        __Cr_shared_ptr_TestInfo_03b8b::__Cr_new_TestInfo_0_TestInfo_ptr_300_e6117(__args),
    )
}

#[inline]
pub unsafe fn __construct_at_2d12(
    __location: *mut __Cr_shared_ptr_TestInfo_f29e3,
    __args: *mut ParameterizedTestSuiteInfo_TestInfo<
        TurboshaftInstructionSelectorSIMDSwizzleConstantTest,
        SwizzleConstants,
    >,
) -> *mut __Cr_shared_ptr_TestInfo_f29e3 {
    __Cr_construct_at_T_T_35_d9053::<__Cr_shared_ptr_TestInfo_f29e3>(
        __location,
        __Cr_shared_ptr_TestInfo_f29e3::__Cr_new_TestInfo_0_TestInfo_ptr_300_de313(__args),
    )
}

#[inline]
pub unsafe fn __construct_at_0a21(
    __location: *mut __Cr_shared_ptr_TestInfo_01db1,
    __args: *mut ParameterizedTestSuiteInfo_TestInfo<BytecodeGeneratorTest, path>,
) -> *mut __Cr_shared_ptr_TestInfo_01db1 {
    __Cr_construct_at_T_T_35_d9053::<__Cr_shared_ptr_TestInfo_01db1>(
        __location,
        __Cr_shared_ptr_TestInfo_01db1::__Cr_new_TestInfo_0_TestInfo_ptr_300_6531e(__args),
    )
}

#[inline]
pub unsafe fn __construct_at_bdfe(
    __location: *mut __Cr_shared_ptr_TestInfo_26190,
    __args: *mut ParameterizedTestSuiteInfo_TestInfo<SourcePositionTest, tuple_i32_TestCaseData>,
) -> *mut __Cr_shared_ptr_TestInfo_26190 {
    __Cr_construct_at_T_T_35_d9053::<__Cr_shared_ptr_TestInfo_26190>(
        __location,
        __Cr_shared_ptr_TestInfo_26190::__Cr_new_TestInfo_0_TestInfo_ptr_300_2f5f2(__args),
    )
}

#[inline]
pub unsafe fn __construct_at_b108(
    __location: *mut __Cr_shared_ptr_TestInfo_99cfa,
    __args: *mut ParameterizedTestSuiteInfo_TestInfo<
        FunctionBodyDecoderTestAtomicInvalid,
        tuple_ValueType_bool_SharedFlag,
    >,
) -> *mut __Cr_shared_ptr_TestInfo_99cfa {
    __Cr_construct_at_T_T_35_d9053::<__Cr_shared_ptr_TestInfo_99cfa>(
        __location,
        __Cr_shared_ptr_TestInfo_99cfa::__Cr_new_TestInfo_0_TestInfo_ptr_300_a75e3(__args),
    )
}

#[inline]
pub unsafe fn __construct_at_0734(
    __location: *mut __Cr_shared_ptr_TestInfo_9a36f,
    __args: *mut ParameterizedTestSuiteInfo_TestInfo<
        FunctionBodyDecoderTestAtomicInvalidPacked,
        tuple_ValueType_SharedFlag,
    >,
) -> *mut __Cr_shared_ptr_TestInfo_9a36f {
    __Cr_construct_at_T_T_35_d9053::<__Cr_shared_ptr_TestInfo_9a36f>(
        __location,
        __Cr_shared_ptr_TestInfo_9a36f::__Cr_new_TestInfo_0_TestInfo_ptr_300_1b37f(__args),
    )
}

#[inline]
pub unsafe fn __construct_at_6583(
    __location: *mut __Cr_shared_ptr_TestInfo_89a4d,
    __args: *mut ParameterizedTestSuiteInfo_TestInfo<
        FunctionBodyDecoderTestAtomicRMWInvalid,
        tuple_ValueType_bool_SharedFlag,
    >,
) -> *mut __Cr_shared_ptr_TestInfo_89a4d {
    __Cr_construct_at_T_T_35_d9053::<__Cr_shared_ptr_TestInfo_89a4d>(
        __location,
        __Cr_shared_ptr_TestInfo_89a4d::__Cr_new_TestInfo_0_TestInfo_ptr_300_787da(__args),
    )
}

#[inline]
pub unsafe fn __construct_at_531e(
    __location: *mut __Cr_shared_ptr_TestInfo_22a01,
    __args: *mut ParameterizedTestSuiteInfo_TestInfo<FunctionBodyDecoderTestOnBothMemoryTypes, AddressType>,
) -> *mut __Cr_shared_ptr_TestInfo_22a01 {
    __Cr_construct_at_T_T_35_d9053::<__Cr_shared_ptr_TestInfo_22a01>(
        __location,
        __Cr_shared_ptr_TestInfo_22a01::__Cr_new_TestInfo_0_TestInfo_ptr_300_34a2b(__args),
    )
}

#[inline]
pub unsafe fn __construct_at_104d(
    __location: *mut __Cr_shared_ptr_TestInfo_b693c,
    __args: *mut ParameterizedTestSuiteInfo_TestInfo<FunctionBodyDecoderTestTable64, AddressType>,
) -> *mut __Cr_shared_ptr_TestInfo_b693c {
    __Cr_construct_at_T_T_35_d9053::<__Cr_shared_ptr_TestInfo_b693c>(
        __location,
        __Cr_shared_ptr_TestInfo_b693c::__Cr_new_TestInfo_0_TestInfo_ptr_300_912b9(__args),
    )
}

#[inline]
pub unsafe fn __construct_at_d342(
    __location: *mut __Cr_shared_ptr_TestInfo_42626,
    __args: *mut ParameterizedTestSuiteInfo_TestInfo<
        ParameterizedMemoryProtectionTestWithSignalHandling,
        tuple_bool_bool,
    >,
) -> *mut __Cr_shared_ptr_TestInfo_42626 {
    __Cr_construct_at_T_T_35_d9053::<__Cr_shared_ptr_TestInfo_42626>(
        __location,
        __Cr_shared_ptr_TestInfo_42626::__Cr_new_TestInfo_0_TestInfo_ptr_300_37e68(__args),
    )
}

#[inline]
pub unsafe fn __construct_at_e66e(
    __location: *mut __Cr_shared_ptr_TestInfo_4a05c,
    __args: *mut ParameterizedTestSuiteInfo_TestInfo<TrapHandlerTest, TrapHandlerStyle>,
) -> *mut __Cr_shared_ptr_TestInfo_4a05c {
    __Cr_construct_at_T_T_35_d9053::<__Cr_shared_ptr_TestInfo_4a05c>(
        __location,
        __Cr_shared_ptr_TestInfo_4a05c::__Cr_new_TestInfo_0_TestInfo_ptr_300_26831(__args),
    )
}

#[inline]
pub unsafe fn __construct_at_dced(
    __location: *mut __Cr_shared_ptr_TestInfo_012c5,
    __args: *mut ParameterizedTestSuiteInfo_TestInfo<WasmUseCounterTest, CompileType>,
) -> *mut __Cr_shared_ptr_TestInfo_012c5 {
    __Cr_construct_at_T_T_35_d9053::<__Cr_shared_ptr_TestInfo_012c5>(
        __location,
        __Cr_shared_ptr_TestInfo_012c5::__Cr_new_TestInfo_0_TestInfo_ptr_300_b3da6(__args),
    )
}

#[inline]
pub unsafe fn __construct_at_string_view_0e96(
    __location: *mut basic_string_view<i8, char_traits_i8>,
    __args: *const basic_string<i8>,
) -> *mut basic_string_view<i8, char_traits_i8> {
    construct_at_string_view_517b(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_string_view_3334(
    __location: *mut basic_string_view<i8, char_traits_i8>,
    __args: Splitter_ByChar_AllowEmpty_string_view_ConvertToContainer_vector_string_view_string_view_call_raw_view,
) -> *mut basic_string_view<i8, char_traits_i8> {
    construct_at_string_view_ae7d(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_string_view_string_view_ptr(
    __location: *mut basic_string_view<i8, char_traits_i8>,
) -> *mut basic_string_view<i8, char_traits_i8> {
    __Cr_construct_at_T_T_35_d9053::<basic_string_view<i8, char_traits_i8>>(
        __location,
        basic_string_view::<i8, char_traits_i8>::new(),
    )
}

#[inline]
pub unsafe fn __construct_at_tuple_bool_bool_e22f(
    __location: *mut tuple_bool_bool,
    __args: bool,
    __args_3: bool,
) -> *mut tuple_bool_bool {
    __Cr_construct_at_T_T_35_d9053::<tuple_bool_bool>(
        __location,
        tuple_bool_bool::new__And_0_bool_ref_bool_ref_596(__args, __args_3),
    )
}

#[inline]
pub unsafe fn __construct_at_e705(
    __location: *mut tuple_CopyableAny_7dda,
    __args: *const tuple_CopyableAny_7dda,
) -> *mut tuple_CopyableAny_7dda {
    __Cr_construct_at_T_T_35_d9053::<tuple_CopyableAny_7dda>(
        __location,
        tuple_CopyableAny_7dda::__Cr_new_tuple_CopyableAny_7dda_ref_f57c7(__args),
    )
}

#[inline]
pub unsafe fn __construct_at_52ee(
    __location: *mut tuple_CopyableAny_7dda,
    __args: *mut tuple_CopyableAny_7dda,
) -> *mut tuple_CopyableAny_7dda {
    __Cr_construct_at_T_T_35_d9053::<tuple_CopyableAny_7dda>(
        __location,
        tuple_CopyableAny_7dda::__Cr_new_tuple_CopyableAny_7dda_ref_2e1f2(__args),
    )
}

#[inline]
pub unsafe fn __construct_at_581c(
    __location: *mut tuple_CopyableAny_aefe,
    __args: *const tuple_CopyableAny_aefe,
) -> *mut tuple_CopyableAny_aefe {
    __Cr_construct_at_T_T_35_d9053::<tuple_CopyableAny_aefe>(
        __location,
        tuple_CopyableAny_aefe::__Cr_new_tuple_CopyableAny_aefe_ref_00fcb(__args),
    )
}

#[inline]
pub unsafe fn __construct_at_98df(
    __location: *mut tuple_CopyableAny_aefe,
    __args: *mut tuple_CopyableAny_aefe,
) -> *mut tuple_CopyableAny_aefe {
    __Cr_construct_at_T_T_35_d9053::<tuple_CopyableAny_aefe>(
        __location,
        tuple_CopyableAny_aefe::__Cr_new_tuple_CopyableAny_aefe_ref_adc4c(__args),
    )
}

#[inline]
pub unsafe fn __construct_at_6486(
    __location: *mut tuple_CopyableAny_CopyableAny,
    __args: *const tuple_CopyableAny_CopyableAny,
) -> *mut tuple_CopyableAny_CopyableAny {
    __Cr_construct_at_T_T_35_d9053::<tuple_CopyableAny_CopyableAny>(
        __location,
        tuple_CopyableAny_CopyableAny::__Cr_new_tuple_CopyableAny_CopyableAny_ref_02ceb(__args),
    )
}

#[inline]
pub unsafe fn __construct_at_0886(
    __location: *mut tuple_CopyableAny_CopyableAny,
    __args: *mut tuple_CopyableAny_CopyableAny,
) -> *mut tuple_CopyableAny_CopyableAny {
    __Cr_construct_at_T_T_35_d9053::<tuple_CopyableAny_CopyableAny>(
        __location,
        tuple_CopyableAny_CopyableAny::__Cr_new_tuple_CopyableAny_CopyableAny_ref_93e4a(__args),
    )
}

#[inline]
pub unsafe fn __construct_at_d216(
    __location: *mut __Cr_tuple_39ed7<CopyableAny>,
    __args: *const __Cr_tuple_39ed7<CopyableAny>,
) -> *mut __Cr_tuple_39ed7<CopyableAny> {
    __Cr_construct_at_T_T_35_d9053::<__Cr_tuple_39ed7<CopyableAny>>(
        __location,
        __Cr_tuple_39ed7::<CopyableAny>::__Cr_new_tuple_CopyableAny_ref_f755c(__args),
    )
}

#[inline]
pub unsafe fn __construct_at_5248(
    __location: *mut __Cr_tuple_39ed7<CopyableAny>,
    __args: *mut __Cr_tuple_39ed7<CopyableAny>,
) -> *mut __Cr_tuple_39ed7<CopyableAny> {
    __Cr_construct_at_T_T_35_d9053::<__Cr_tuple_39ed7<CopyableAny>>(
        __location,
        __Cr_tuple_39ed7::<CopyableAny>::__Cr_new_tuple_CopyableAny_ref_a8ca5(__args),
    )
}

#[inline]
pub unsafe fn __construct_at_8cdc(__location: *mut tuple_b38f, __args: *const tuple_b38f) -> *mut tuple_b38f {
    __Cr_construct_at_T_T_35_d9053::<tuple_b38f>(__location, tuple_b38f::__Cr_new_tuple_b38f_ref_f6742(__args))
}

#[inline]
pub unsafe fn __construct_at_bd12(__location: *mut tuple_b38f, __args: *mut tuple_b38f) -> *mut tuple_b38f {
    __Cr_construct_at_T_T_35_d9053::<tuple_b38f>(__location, tuple_b38f::__Cr_new_tuple_b38f_ref_cb8f9(__args))
}

#[inline]
pub unsafe fn __construct_at_464e(__location: *mut tuple_1705, __args: *const tuple_1705) -> *mut tuple_1705 {
    __Cr_construct_at_T_T_35_d9053::<tuple_1705>(__location, tuple_1705::__Cr_new_tuple_1705_ref_6dc64(__args))
}

#[inline]
pub unsafe fn __construct_at_642a(__location: *mut tuple_1705, __args: *mut tuple_1705) -> *mut tuple_1705 {
    __Cr_construct_at_T_T_35_d9053::<tuple_1705>(__location, tuple_1705::__Cr_new_tuple_1705_ref_89fd7(__args))
}

#[inline]
pub unsafe fn __construct_at_2592(__location: *mut tuple_c20e, __args: *const tuple_c20e) -> *mut tuple_c20e {
    __Cr_construct_at_T_T_35_d9053::<tuple_c20e>(__location, tuple_c20e::__Cr_new_tuple_c20e_ref_b4dfc(__args))
}

#[inline]
pub unsafe fn __construct_at_8414(__location: *mut tuple_c20e, __args: *mut tuple_c20e) -> *mut tuple_c20e {
    __Cr_construct_at_T_T_35_d9053::<tuple_c20e>(__location, tuple_c20e::__Cr_new_tuple_c20e_ref_03fe5(__args))
}

#[inline]
pub unsafe fn __construct_at_3cc1(__location: *mut tuple_5abf, __args: *const tuple_5abf) -> *mut tuple_5abf {
    __Cr_construct_at_T_T_35_d9053::<tuple_5abf>(__location, tuple_5abf::__Cr_new_tuple_5abf_ref_c892a(__args))
}

#[inline]
pub unsafe fn __construct_at_496e(__location: *mut tuple_5abf, __args: *mut tuple_5abf) -> *mut tuple_5abf {
    __Cr_construct_at_T_T_35_d9053::<tuple_5abf>(__location, tuple_5abf::__Cr_new_tuple_5abf_ref_f77d4(__args))
}

#[inline]
pub unsafe fn __construct_at_c735(__location: *mut tuple_8723, __args: *const tuple_8723) -> *mut tuple_8723 {
    construct_at_c14a(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_5ffd(__location: *mut tuple_8723, __args: *mut tuple_8723) -> *mut tuple_8723 {
    construct_at_2abc(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_ed96(__location: *mut tuple_292b, __args: *const tuple_292b) -> *mut tuple_292b {
    __Cr_construct_at_T_T_35_d9053::<tuple_292b>(__location, tuple_292b::__Cr_new_tuple_292b_ref_0da78(__args))
}

#[inline]
pub unsafe fn __construct_at_dede(__location: *mut tuple_292b, __args: *mut tuple_292b) -> *mut tuple_292b {
    __Cr_construct_at_T_T_35_d9053::<tuple_292b>(__location, tuple_292b::__Cr_new_tuple_292b_ref_3a25d(__args))
}

#[inline]
pub unsafe fn __construct_at_3b9e(
    __location: *mut tuple_ASTNode_CopyableAny_CopyableAny,
    __args: *const tuple_ASTNode_CopyableAny_CopyableAny,
) -> *mut tuple_ASTNode_CopyableAny_CopyableAny {
    construct_at_1705(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_c02f(
    __location: *mut tuple_ASTNode_CopyableAny_CopyableAny,
    __args: *mut tuple_ASTNode_CopyableAny_CopyableAny,
) -> *mut tuple_ASTNode_CopyableAny_CopyableAny {
    construct_at_dad2(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_7937(
    __location: *mut tuple_i32_i32_vector_u8_bool,
    __args: *const tuple_i32_i32_vector_u8_bool,
) -> *mut tuple_i32_i32_vector_u8_bool {
    construct_at_5ae3(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_d6fa(
    __location: *mut tuple_i32_i32_vector_u8_bool,
    __args: *mut tuple_i32_i32_vector_u8_bool,
) -> *mut tuple_i32_i32_vector_u8_bool {
    __Cr_construct_at_T_T_35_d9053::<tuple_i32_i32_vector_u8_bool>(
        __location,
        tuple_i32_i32_vector_u8_bool::new_tuple_i32_i32_vector_u8_bool_ref(__args),
    )
}

#[inline]
pub unsafe fn __construct_at_831d(
    __location: *mut tuple_i32_i32_vector_u8,
    __args: *const tuple_i32_i32_vector_u8,
) -> *mut tuple_i32_i32_vector_u8 {
    construct_at_dc19(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_27f4(
    __location: *mut tuple_i32_i32_vector_u8,
    __args: *mut tuple_i32_i32_vector_u8,
) -> *mut tuple_i32_i32_vector_u8 {
    __Cr_construct_at_T_T_35_d9053::<tuple_i32_i32_vector_u8>(
        __location,
        tuple_i32_i32_vector_u8::new_tuple_i32_i32_vector_u8_ref(__args),
    )
}

#[inline]
pub unsafe fn __construct_at_c03a(
    __location: *mut tuple_i32_TestCaseData,
    __args: i32,
    __args_3: *const TestCaseData,
) -> *mut tuple_i32_TestCaseData {
    __Cr_construct_at_T_T_35_d9053::<tuple_i32_TestCaseData>(
        __location,
        tuple_i32_TestCaseData::new__And_0_i32_ref_TestCaseData_ref_596(__args, __args_3),
    )
}

#[inline]
pub unsafe fn __construct_at_05e4(
    __location: *mut __Cr_tuple_39ed7<list_CopyableAny>,
    __args: *const __Cr_tuple_39ed7<list_CopyableAny>,
) -> *mut __Cr_tuple_39ed7<list_CopyableAny> {
    construct_at_b354(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_c36b(
    __location: *mut tuple_list_i32_list_i32,
    __args: *const tuple_list_i32_list_i32,
) -> *mut tuple_list_i32_list_i32 {
    construct_at_b000(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_70e9(
    __location: *mut tuple_list_i32_list_i32,
    __args: *mut tuple_list_i32_list_i32,
) -> *mut tuple_list_i32_list_i32 {
    construct_at_26b0(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_dc28(__location: *mut tuple_fff1, __args: *const tuple_fff1) -> *mut tuple_fff1 {
    construct_at_a96b(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_8e0e(__location: *mut tuple_fff1, __args: *mut tuple_fff1) -> *mut tuple_fff1 {
    construct_at_2b67(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_6bcc(
    __location: *mut __Cr_tuple_39ed7<list_tuple_string_CopyableAny>,
    __args: *const __Cr_tuple_39ed7<list_tuple_string_CopyableAny>,
) -> *mut __Cr_tuple_39ed7<list_tuple_string_CopyableAny> {
    construct_at_68a2(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_dfa6(__location: *mut tuple_4b37, __args: *const tuple_4b37) -> *mut tuple_4b37 {
    construct_at_e7b9(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_886e(__location: *mut tuple_4b37, __args: *mut tuple_4b37) -> *mut tuple_4b37 {
    construct_at_21db(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_dd64(__location: *mut tuple_7018, __args: *const tuple_7018) -> *mut tuple_7018 {
    construct_at_d9b8(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_094c(__location: *mut tuple_7018, __args: *mut tuple_7018) -> *mut tuple_7018 {
    construct_at_ca8e(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_fc5e(
    __location: *mut __Cr_tuple_39ed7<list_c801>,
    __args: *const __Cr_tuple_39ed7<list_c801>,
) -> *mut __Cr_tuple_39ed7<list_c801> {
    construct_at_35d3(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_507a(__location: *mut tuple_5bd2, __args: *const tuple_5bd2) -> *mut tuple_5bd2 {
    construct_at_fa3f(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_8e46(__location: *mut tuple_5bd2, __args: *mut tuple_5bd2) -> *mut tuple_5bd2 {
    construct_at_6c57(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_bee4(
    __location: *mut __Cr_tuple_39ed7<list_24c3>,
    __args: *const __Cr_tuple_39ed7<list_24c3>,
) -> *mut __Cr_tuple_39ed7<list_24c3> {
    construct_at_89fe(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_6290(
    __location: *mut __Cr_tuple_39ed7<list_24c3>,
    __args: *mut __Cr_tuple_39ed7<list_24c3>,
) -> *mut __Cr_tuple_39ed7<list_24c3> {
    construct_at_3ffc(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_985a(
    __location: *mut tuple_string_CopyableAny,
    __args: *const tuple_string_CopyableAny,
) -> *mut tuple_string_CopyableAny {
    construct_at_43b9(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_df13(
    __location: *mut tuple_string_CopyableAny,
    __args: *mut tuple_string_CopyableAny,
) -> *mut tuple_string_CopyableAny {
    construct_at_54c1(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_319a(
    __location: *mut tuple_string_string,
    __args: *const tuple_string_string,
) -> *mut tuple_string_string {
    construct_at_bda7(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_6d8f(
    __location: *mut tuple_string_string,
    __args: *mut tuple_string_string,
) -> *mut tuple_string_string {
    construct_at_a8d3(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_tuple_string_5ab0(
    __location: *mut __Cr_tuple_39ed7<basic_string<i8>>,
    __args: *const __Cr_tuple_39ed7<basic_string<i8>>,
) -> *mut __Cr_tuple_39ed7<basic_string<i8>> {
    __Cr_construct_at_tuple_string_tuple_string_ptr_tuple_string_ptr_tuple_string_ref_35_73a7c(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_tuple_string_4be1(
    __location: *mut __Cr_tuple_39ed7<basic_string<i8>>,
    __args: *mut basic_string<i8>,
) -> *mut __Cr_tuple_39ed7<basic_string<i8>> {
    construct_at_tuple_string_tuple_string_ptr(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_tuple_string_8358(
    __location: *mut __Cr_tuple_39ed7<basic_string<i8>>,
    __args: *mut __Cr_tuple_39ed7<basic_string<i8>>,
) -> *mut __Cr_tuple_39ed7<basic_string<i8>> {
    __Cr_construct_at_tuple_string_tuple_string_ptr_tuple_string_ptr_tuple_string_ref_35_f6db4(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_bbc0(__location: *mut tuple_8356, __args: *const tuple_8356) -> *mut tuple_8356 {
    __Cr_construct_at_T_T_35_d9053::<tuple_8356>(__location, tuple_8356::__Cr_new_tuple_8356_ref_601f6(__args))
}

#[inline]
pub unsafe fn __construct_at_95ed(__location: *mut tuple_8356, __args: *mut tuple_8356) -> *mut tuple_8356 {
    __Cr_construct_at_T_T_35_d9053::<tuple_8356>(__location, tuple_8356::__Cr_new_tuple_8356_ref_70492(__args))
}

#[inline]
pub unsafe fn __construct_at_b799(
    __location: *mut __Cr_tuple_39ed7<__Cr_tuple_39ed7<CopyableAny>>,
    __args: *const __Cr_tuple_39ed7<__Cr_tuple_39ed7<CopyableAny>>,
) -> *mut __Cr_tuple_39ed7<__Cr_tuple_39ed7<CopyableAny>> {
    __Cr_construct_at_T_T_35_d9053::<__Cr_tuple_39ed7<__Cr_tuple_39ed7<CopyableAny>>>(
        __location,
        __Cr_tuple_39ed7::<__Cr_tuple_39ed7<CopyableAny>>::__Cr_new_tuple_tuple_CopyableAny_ref_3e027(__args),
    )
}

#[inline]
pub unsafe fn __construct_at_b0ed(
    __location: *mut __Cr_tuple_39ed7<__Cr_tuple_39ed7<CopyableAny>>,
    __args: *mut __Cr_tuple_39ed7<__Cr_tuple_39ed7<CopyableAny>>,
) -> *mut __Cr_tuple_39ed7<__Cr_tuple_39ed7<CopyableAny>> {
    __Cr_construct_at_T_T_35_d9053::<__Cr_tuple_39ed7<__Cr_tuple_39ed7<CopyableAny>>>(
        __location,
        __Cr_tuple_39ed7::<__Cr_tuple_39ed7<CopyableAny>>::__Cr_new_tuple_tuple_CopyableAny_ref_7e915(__args),
    )
}

#[inline]
pub unsafe fn __construct_at_0cee(
    __location: *mut __Cr_tuple_39ed7<tuple_fff1>,
    __args: *const __Cr_tuple_39ed7<tuple_fff1>,
) -> *mut __Cr_tuple_39ed7<tuple_fff1> {
    construct_at_3cec(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_7898(
    __location: *mut __Cr_tuple_39ed7<tuple_fff1>,
    __args: *mut __Cr_tuple_39ed7<tuple_fff1>,
) -> *mut __Cr_tuple_39ed7<tuple_fff1> {
    construct_at_1886(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_dff1(__location: *mut tuple_d73d, __args: *const tuple_d73d) -> *mut tuple_d73d {
    construct_at_f3f4(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_b755(__location: *mut tuple_d73d, __args: *mut tuple_d73d) -> *mut tuple_d73d {
    construct_at_5598(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_4c10(
    __location: *mut tuple_vector_i32_i32,
    __args: *const tuple_vector_i32_i32,
) -> *mut tuple_vector_i32_i32 {
    construct_at_61a4(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_be10(
    __location: *mut tuple_vector_i32_i32,
    __args: *mut tuple_vector_i32_i32,
) -> *mut tuple_vector_i32_i32 {
    __Cr_construct_at_T_T_35_d9053::<tuple_vector_i32_i32>(
        __location,
        tuple_vector_i32_i32::new_tuple_vector_i32_i32_ref(__args),
    )
}

#[inline]
pub unsafe fn __construct_at_b673(
    __location: *mut tuple_d5eb,
    __args: MachineRepresentation,
    __args_3: tuple_016c,
) -> *mut tuple_d5eb {
    __Cr_construct_at_T_T_35_d9053::<tuple_d5eb>(
        __location,
        tuple_d5eb::new__And_0_MachineRepresentation_ref_tuple_016c_ref_596(__args, __args_3),
    )
}

#[inline]
pub unsafe fn __construct_at_dd81(
    __location: *mut tuple_ce01,
    __args: MachineRepresentation,
    __args_3: MachineType,
) -> *mut tuple_ce01 {
    __Cr_construct_at_T_T_35_d9053::<tuple_ce01>(
        __location,
        tuple_ce01::new__And_0_MachineRepresentation_ref_MachineType_ref_596(__args, __args_3),
    )
}

#[inline]
pub unsafe fn __construct_at_c144(
    __location: *mut tuple_016c,
    __args: MachineRepresentation,
    __args_3: WriteBarrierKind,
) -> *mut tuple_016c {
    __Cr_construct_at_T_T_35_d9053::<tuple_016c>(
        __location,
        tuple_016c::new__And_0_MachineRepresentation_ref_WriteBarrierKind_ref_(__args, __args_3),
    )
}

#[inline]
pub unsafe fn __construct_at_53cb(
    __location: *mut tuple_ParameterType_i32,
    __args: ParameterType,
    __args_3: i32,
) -> *mut tuple_ParameterType_i32 {
    __Cr_construct_at_T_T_35_d9053::<tuple_ParameterType_i32>(
        __location,
        tuple_ParameterType_i32::new__And_0_ParameterType_ref(__args, __args_3),
    )
}

#[inline]
pub unsafe fn __construct_at_8d1e(
    __location: *mut tuple_ValueType_bool_SharedFlag,
    __args: ValueType,
    __args_3: bool,
    __args_4: StrongAlias<SharedFlagTag, bool>,
) -> *mut tuple_ValueType_bool_SharedFlag {
    __Cr_construct_at_T_T_35_d9053::<tuple_ValueType_bool_SharedFlag>(
        __location,
        tuple_ValueType_bool_SharedFlag::new__And_0_ValueType_ref(__args, __args_3, __args_4),
    )
}

#[inline]
pub unsafe fn __construct_at_c6d6(
    __location: *mut tuple_ValueType_SharedFlag,
    __args: ValueType,
    __args_3: StrongAlias<SharedFlagTag, bool>,
) -> *mut tuple_ValueType_SharedFlag {
    __Cr_construct_at_T_T_35_d9053::<tuple_ValueType_SharedFlag>(
        __location,
        tuple_ValueType_SharedFlag::new__And_0_ValueType_ref_SharedFlag_ref_596(__args, __args_3),
    )
}

#[inline]
pub unsafe fn __construct_at_cf38(
    __location: *mut unique_ptr_CustomSpaceBase,
    __args: *mut __Cr_unique_ptr_CompactableCustomSpace_b43ea,
) -> *mut unique_ptr_CustomSpaceBase {
    __Cr_construct_at_T_T_35_d9053::<unique_ptr_CustomSpaceBase>(
        __location,
        unique_ptr_CustomSpaceBase::new_cf64(__args),
    )
}

#[inline]
pub unsafe fn __construct_at_9476(
    __location: *mut unique_ptr_CustomSpaceBase,
    __args: *mut __Cr_unique_ptr_CompactableCustomSpace_e458b,
) -> *mut unique_ptr_CustomSpaceBase {
    __Cr_construct_at_T_T_35_d9053::<unique_ptr_CustomSpaceBase>(
        __location,
        unique_ptr_CustomSpaceBase::new_1d24(__args),
    )
}

#[inline]
pub unsafe fn __construct_at_42b0(
    __location: *mut unique_ptr_CustomSpaceBase,
    __args: *mut __Cr_unique_ptr_CompactableCustomSpace_f9513,
) -> *mut unique_ptr_CustomSpaceBase {
    __Cr_construct_at_T_T_35_d9053::<unique_ptr_CustomSpaceBase>(
        __location,
        unique_ptr_CustomSpaceBase::new_ac0f(__args),
    )
}

#[inline]
pub unsafe fn __construct_at_ec01(
    __location: *mut unique_ptr_CustomSpaceBase,
    __args: *mut unique_ptr_CompactableCustomSpaceForSampler,
) -> *mut unique_ptr_CustomSpaceBase {
    __Cr_construct_at_T_T_35_d9053::<unique_ptr_CustomSpaceBase>(
        __location,
        unique_ptr_CustomSpaceBase::new_7db4(__args),
    )
}

#[inline]
pub unsafe fn __construct_at_1dda(
    __location: *mut unique_ptr_CustomSpaceBase,
    __args: *mut unique_ptr_CustomSpace1,
) -> *mut unique_ptr_CustomSpaceBase {
    __Cr_construct_at_T_T_35_d9053::<unique_ptr_CustomSpaceBase>(
        __location,
        unique_ptr_CustomSpaceBase::new_CustomSpace1_3df0(__args),
    )
}

#[inline]
pub unsafe fn __construct_at_842b(
    __location: *mut unique_ptr_CustomSpaceBase,
    __args: *mut unique_ptr_CustomSpace2,
) -> *mut unique_ptr_CustomSpaceBase {
    __Cr_construct_at_T_T_35_d9053::<unique_ptr_CustomSpaceBase>(
        __location,
        unique_ptr_CustomSpaceBase::new_CustomSpace2_75ea(__args),
    )
}

#[inline]
pub unsafe fn __construct_at_b9c3(
    __location: *mut unique_ptr_CustomSpaceBase,
    __args: *mut unique_ptr_CustomSpaceForTest,
) -> *mut unique_ptr_CustomSpaceBase {
    __Cr_construct_at_T_T_35_d9053::<unique_ptr_CustomSpaceBase>(
        __location,
        unique_ptr_CustomSpaceBase::new_4799(__args),
    )
}

#[inline]
pub unsafe fn __construct_at_a3d2(
    __location: *mut unique_ptr_CustomSpaceBase,
    __args: *mut unique_ptr_DefaultCompactableCustomSpace,
) -> *mut unique_ptr_CustomSpaceBase {
    __Cr_construct_at_T_T_35_d9053::<unique_ptr_CustomSpaceBase>(
        __location,
        unique_ptr_CustomSpaceBase::new_26b7(__args),
    )
}

#[inline]
pub unsafe fn __construct_at_9f43(
    __location: *mut unique_ptr_CustomSpaceBase,
    __args: *mut unique_ptr_NotCompactableCustomSpace,
) -> *mut unique_ptr_CustomSpaceBase {
    __Cr_construct_at_T_T_35_d9053::<unique_ptr_CustomSpaceBase>(
        __location,
        unique_ptr_CustomSpaceBase::new_686e(__args),
    )
}

#[inline]
pub unsafe fn __construct_at_2305(
    __location: *mut variant_i8_ElementOfImplCorpusType,
    __args: in_place_index_t<0>,
    __args_3: i8,
) -> *mut variant_i8_ElementOfImplCorpusType {
    __Cr_construct_at_T_T_35_d9053::<variant_i8_ElementOfImplCorpusType>(
        __location,
        variant_i8_ElementOfImplCorpusType::new_0_i8_i32_i8_0(__args, __args_3),
    )
}

#[inline]
pub unsafe fn __construct_at_e731(
    __location: *mut variant_i8_ElementOfImplCorpusType,
    __args: in_place_index_t<1>,
    __args_3: ElementOfImplCorpusType,
) -> *mut variant_i8_ElementOfImplCorpusType {
    __Cr_construct_at_T_T_35_d9053::<variant_i8_ElementOfImplCorpusType>(
        __location,
        variant_i8_ElementOfImplCorpusType::new_1_3622(__args, __args_3),
    )
}

#[inline]
pub unsafe fn __construct_at_8895(
    __location: *mut variant_CopyableAny_dc04,
    __args: in_place_index_t<0>,
    __args_3: *mut CopyableAny,
) -> *mut variant_CopyableAny_dc04 {
    __Cr_construct_at_T_T_35_d9053::<variant_CopyableAny_dc04>(
        __location,
        variant_CopyableAny_dc04::new_0_CopyableAny_i32_CopyableAny_0(__args, __args_3),
    )
}

#[inline]
pub unsafe fn __construct_at_01e1(
    __location: *mut variant_CopyableAny_dc04,
    __args: in_place_index_t<1>,
    __args_3: *mut CopyableAny,
) -> *mut variant_CopyableAny_dc04 {
    __Cr_construct_at_T_T_35_d9053::<variant_CopyableAny_dc04>(
        __location,
        variant_CopyableAny_dc04::new_1_CopyableAny_i32_CopyableAny_0(__args, __args_3),
    )
}

#[inline]
pub unsafe fn __construct_at_f7b6(
    __location: *mut variant_CopyableAny_dc04,
    __args: in_place_index_t<2>,
    __args_3: *mut CopyableAny,
) -> *mut variant_CopyableAny_dc04 {
    __Cr_construct_at_T_T_35_d9053::<variant_CopyableAny_dc04>(
        __location,
        variant_CopyableAny_dc04::new_2_CopyableAny_i32_CopyableAny_0(__args, __args_3),
    )
}

#[inline]
pub unsafe fn __construct_at_5fe0(
    __location: *mut variant_CopyableAny_dc04,
    __args: in_place_index_t<3>,
    __args_3: *mut CopyableAny,
) -> *mut variant_CopyableAny_dc04 {
    __Cr_construct_at_T_T_35_d9053::<variant_CopyableAny_dc04>(
        __location,
        variant_CopyableAny_dc04::new_3_CopyableAny_i32_CopyableAny_0(__args, __args_3),
    )
}

#[inline]
pub unsafe fn __construct_at_e5d5(
    __location: *mut variant_CopyableAny_dc04,
    __args: *const variant_CopyableAny_dc04,
) -> *mut variant_CopyableAny_dc04 {
    construct_at_7ca0(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_f7cb(
    __location: *mut variant_CopyableAny_dc04,
    __args: *mut variant_CopyableAny_dc04,
) -> *mut variant_CopyableAny_dc04 {
    construct_at_8d6d(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_adde(
    __location: *mut variant_CopyableAny_f486,
    __args: in_place_index_t<0>,
    __args_3: *mut CopyableAny,
) -> *mut variant_CopyableAny_f486 {
    __Cr_construct_at_T_T_35_d9053::<variant_CopyableAny_f486>(
        __location,
        variant_CopyableAny_f486::new_0_CopyableAny_i32_CopyableAny_0(__args, __args_3),
    )
}

#[inline]
pub unsafe fn __construct_at_c12b(
    __location: *mut variant_CopyableAny_f486,
    __args: in_place_index_t<1>,
    __args_3: *mut __Cr_tuple_39ed7<list_CopyableAny>,
) -> *mut variant_CopyableAny_f486 {
    construct_at_9d48(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_40d9(
    __location: *mut variant_CopyableAny_f486,
    __args: in_place_index_t<2>,
    __args_3: *mut __Cr_tuple_39ed7<list_tuple_string_CopyableAny>,
) -> *mut variant_CopyableAny_f486 {
    construct_at_c330(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_79e9(
    __location: *mut variant_CopyableAny_f486,
    __args: *const variant_CopyableAny_f486,
) -> *mut variant_CopyableAny_f486 {
    construct_at_81f9(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_1f2c(
    __location: *mut variant_CopyableAny_f486,
    __args: *mut variant_CopyableAny_f486,
) -> *mut variant_CopyableAny_f486 {
    construct_at_db13(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_5c3e(
    __location: *mut variant_ede0,
    __args: in_place_index_t<0>,
    __args_3: ElementOfImplCorpusType,
) -> *mut variant_ede0 {
    __Cr_construct_at_T_T_35_d9053::<variant_ede0>(__location, variant_ede0::new_0_6369(__args, __args_3))
}

#[inline]
pub unsafe fn __construct_at_8ce7(
    __location: *mut variant_ede0,
    __args: in_place_index_t<1>,
    __args_3: ElementOfImplCorpusType,
) -> *mut variant_ede0 {
    __Cr_construct_at_T_T_35_d9053::<variant_ede0>(__location, variant_ede0::new_1_7d6d(__args, __args_3))
}

#[inline]
pub unsafe fn __construct_at_0c1d(
    __location: *mut variant_ede0,
    __args: in_place_index_t<2>,
    __args_3: *mut tuple_cefd,
) -> *mut variant_ede0 {
    __Cr_construct_at_T_T_35_d9053::<variant_ede0>(__location, variant_ede0::new_2_c53b(__args, __args_3))
}

#[inline]
pub unsafe fn __construct_at_397b(__location: *mut variant_d3fa, __args: *const variant_d3fa) -> *mut variant_d3fa {
    construct_at_6744(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_30f4(__location: *mut variant_d3fa, __args: *mut variant_d3fa) -> *mut variant_d3fa {
    construct_at_5988(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_6982(__location: *mut variant_e1d0, __args: *const variant_e1d0) -> *mut variant_e1d0 {
    construct_at_a80e(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_e43f(__location: *mut variant_e1d0, __args: *mut variant_e1d0) -> *mut variant_e1d0 {
    construct_at_8dc3(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_16d5(__location: *mut variant_00fe, __args: *const variant_00fe) -> *mut variant_00fe {
    construct_at_0ab5(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_e4d1(__location: *mut variant_00fe, __args: *mut variant_00fe) -> *mut variant_00fe {
    construct_at_673f(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_aeba(
    __location: *mut variant_37e9,
    __args: in_place_index_t<0>,
    __args_3: *mut tuple_7018,
) -> *mut variant_37e9 {
    construct_at_753f(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_e614(
    __location: *mut variant_37e9,
    __args: in_place_index_t<1>,
    __args_3: *mut tuple_7018,
) -> *mut variant_37e9 {
    construct_at_00ab(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_20c0(__location: *mut variant_37e9, __args: *const variant_37e9) -> *mut variant_37e9 {
    construct_at_92d1(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_5638(__location: *mut variant_37e9, __args: *mut variant_37e9) -> *mut variant_37e9 {
    construct_at_9404(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_0411(
    __location: *mut variant_1f78,
    __args: in_place_index_t<0>,
    __args_3: *mut __Cr_tuple_39ed7<variant_09ab>,
) -> *mut variant_1f78 {
    __Cr_construct_at_T_T_35_d9053::<variant_1f78>(__location, variant_1f78::new_0_fdf6(__args, __args_3))
}

#[inline]
pub unsafe fn __construct_at_d750(
    __location: *mut variant_1f78,
    __args: in_place_index_t<1>,
    __args_3: __Cr_tuple_39ed7<__Cr_tuple_39ed7<usize>>,
) -> *mut variant_1f78 {
    __Cr_construct_at_T_T_35_d9053::<variant_1f78>(__location, variant_1f78::new_1_cd70(__args, __args_3))
}

#[inline]
pub unsafe fn __construct_at_vector_bool_e42c(
    __location: *mut vector_bool,
    __args: *const vector_bool,
) -> *mut vector_bool {
    construct_at_vector_bool_vector_bool_ptr(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_vector_string_1d82(
    __location: *mut vector_string,
    __args: *const vector_string,
) -> *mut vector_string {
    construct_at_vector_string_vector_string_ptr(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_vector_u16_6391(
    __location: *mut vector_u16,
    __args: __wrap_iter<*const u16>,
    __args_3: __wrap_iter<*const u16>,
) -> *mut vector_u16 {
    construct_at_vector_u16_vector_u16_ptr(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_Matcher_i32_ref_3620(
    __location: *mut Matcher_i32_ref,
    __args: *mut Matcher_i32_ref,
) -> *mut Matcher_i32_ref {
    __Cr_construct_at_T_T_35_d9053::<Matcher_i32_ref>(
        __location,
        Matcher_i32_ref::testing_new_Matcher_i32_ref_ref_29131(__args),
    )
}

#[inline]
pub unsafe fn __construct_at_6d58(__location: *mut Matcher_f37d, __args: *mut Matcher_f37d) -> *mut Matcher_f37d {
    __Cr_construct_at_T_T_35_d9053::<Matcher_f37d>(__location, Matcher_f37d::new_Matcher_f37d_ref(__args))
}

#[inline]
pub unsafe fn __construct_at_81c9(
    __location: *mut Matcher_string_ref,
    __args: *mut Matcher_string_ref,
) -> *mut Matcher_string_ref {
    __Cr_construct_at_T_T_35_d9053::<Matcher_string_ref>(
        __location,
        Matcher_string_ref::testing_new_Matcher_string_ref_ref_f8801(__args),
    )
}

#[inline]
pub unsafe fn __construct_at_Matcher_u8_ref_3995(
    __location: *mut Matcher<*const u8, u8>,
    __args: *mut Matcher<*const u8, u8>,
) -> *mut Matcher<*const u8, u8> {
    __Cr_construct_at_T_T_35_d9053::<Matcher<*const u8, u8>>(
        __location,
        Matcher::<*const u8, u8>::testing_new_Matcher_u8_ref_ref_72801(__args),
    )
}

#[inline]
pub unsafe fn __construct_at_Matcher_u32_ref_9553(
    __location: *mut Matcher<*const u32, u32>,
    __args: *mut Matcher<*const u32, u32>,
) -> *mut Matcher<*const u32, u32> {
    __Cr_construct_at_T_T_35_d9053::<Matcher<*const u32, u32>>(
        __location,
        Matcher::<*const u32, u32>::testing_new_Matcher_u32_ref_ref_fc181(__args),
    )
}

#[inline]
pub unsafe fn __construct_at_Matcher_u16_ref_a8f5(
    __location: *mut Matcher<*const u16, u16>,
    __args: *mut Matcher<*const u16, u16>,
) -> *mut Matcher<*const u16, u16> {
    __Cr_construct_at_T_T_35_d9053::<Matcher<*const u16, u16>>(
        __location,
        Matcher::<*const u16, u16>::new_Matcher_u16_ref_ref(__args),
    )
}

#[inline]
pub unsafe fn __construct_at_936e(
    __location: *mut Matcher_TryAbortResult_ref,
    __args: *mut Matcher_TryAbortResult_ref,
) -> *mut Matcher_TryAbortResult_ref {
    __Cr_construct_at_T_T_35_d9053::<Matcher_TryAbortResult_ref>(__location, Matcher_TryAbortResult_ref::new(__args))
}

#[inline]
pub unsafe fn __construct_at_827e(
    __location: *mut Matcher<*const *mut BasicBlock, *mut BasicBlock>,
    __args: *mut Matcher<*const *mut BasicBlock, *mut BasicBlock>,
) -> *mut Matcher<*const *mut BasicBlock, *mut BasicBlock> {
    __Cr_construct_at_T_T_35_d9053::<Matcher<*const *mut BasicBlock, *mut BasicBlock>>(
        __location,
        Matcher::<*const *mut BasicBlock, *mut BasicBlock>::testing_new_Matcher_BasicBlock_ptr_ref_ref_fcf76(__args),
    )
}

#[inline]
pub unsafe fn __construct_at_Matcher_Node_ptr_94a8(
    __location: *mut Matcher<*mut Node>,
    __args: *const Matcher<*mut Node>,
) -> *mut Matcher<*mut Node> {
    __Cr_construct_at_T_T_35_d9053::<Matcher<*mut Node>>(
        __location,
        <Matcher<*mut Node>>::testing_new_Matcher_Node_ptr_ref_ed5f4(__args),
    )
}

#[inline]
pub unsafe fn __construct_at_Matcher_Node_ptr_3d90(
    __location: *mut Matcher<*mut Node>,
    __args: *mut Matcher<*mut Node>,
) -> *mut Matcher<*mut Node> {
    __Cr_construct_at_T_T_35_d9053::<Matcher<*mut Node>>(
        __location,
        <Matcher<*mut Node>>::testing_new_Matcher_Node_ptr_ref_171d8(__args),
    )
}

#[inline]
pub unsafe fn __construct_at_53f4(
    __location: *mut Matcher<*const *mut Node, *mut Node>,
    __args: *mut Matcher<*const *mut Node, *mut Node>,
) -> *mut Matcher<*const *mut Node, *mut Node> {
    __Cr_construct_at_T_T_35_d9053::<Matcher<*const *mut Node, *mut Node>>(
        __location,
        Matcher::<*const *mut Node, *mut Node>::testing_new_Matcher_Node_ptr_ref_ref_f0465(__args),
    )
}

#[inline]
pub unsafe fn __construct_at_OnceAction_fn_0b9f(
    __location: *mut OnceAction<__Cr_function_8eaa9<*mut Isolate>>,
    __args: *mut OnceAction<__Cr_function_8eaa9<*mut Isolate>>,
) -> *mut OnceAction<__Cr_function_8eaa9<*mut Isolate>> {
    __Cr_construct_at_T_T_35_d9053::<OnceAction<__Cr_function_8eaa9<*mut Isolate>>>(
        __location,
        OnceAction::<__Cr_function_8eaa9<*mut Isolate>>::testing_new_OnceAction_fn_ref_2ff3f(__args),
    )
}

#[inline]
pub unsafe fn __construct_at_OnceAction_fn_9110(
    __location: *mut OnceAction<__Cr_function_7c2b3<usize>>,
    __args: *mut OnceAction<__Cr_function_7c2b3<usize>>,
) -> *mut OnceAction<__Cr_function_7c2b3<usize>> {
    __Cr_construct_at_T_T_35_d9053::<OnceAction<__Cr_function_7c2b3<usize>>>(
        __location,
        OnceAction::<__Cr_function_7c2b3<usize>>::testing_new_OnceAction_fn_ref_13762(__args),
    )
}

#[inline]
pub unsafe fn __construct_at_OnceAction_fn_dd4f(
    __location: *mut OnceAction<__Cr_function_fn_ccfbc>,
    __args: *mut OnceAction<__Cr_function_fn_ccfbc>,
) -> *mut OnceAction<__Cr_function_fn_ccfbc> {
    __Cr_construct_at_T_T_35_d9053::<OnceAction<__Cr_function_fn_ccfbc>>(
        __location,
        OnceAction::<__Cr_function_fn_ccfbc>::testing_new_OnceAction_fn_ref_3a3fa(__args),
    )
}

#[inline]
pub unsafe fn __construct_at_OnceAction_fn_cc48(
    __location: *mut OnceAction<__Cr_function_fn_1027a>,
    __args: *mut OnceAction<__Cr_function_fn_1027a>,
) -> *mut OnceAction<__Cr_function_fn_1027a> {
    __Cr_construct_at_T_T_35_d9053::<OnceAction<__Cr_function_fn_1027a>>(
        __location,
        OnceAction::<__Cr_function_fn_1027a>::testing_new_OnceAction_fn_ref_9b5a0(__args),
    )
}

#[inline]
pub unsafe fn __construct_at_OnceAction_fn_bdac(
    __location: *mut OnceAction<__Cr_function_fn_96194>,
    __args: *mut OnceAction<__Cr_function_fn_96194>,
) -> *mut OnceAction<__Cr_function_fn_96194> {
    __Cr_construct_at_T_T_35_d9053::<OnceAction<__Cr_function_fn_96194>>(
        __location,
        OnceAction::<__Cr_function_fn_96194>::testing_new_OnceAction_fn_ref_e4309(__args),
    )
}

#[inline]
pub unsafe fn __construct_at_OnceAction_fn_2554(
    __location: *mut OnceAction<__Cr_function_fn_3eedd>,
    __args: *mut OnceAction<__Cr_function_fn_3eedd>,
) -> *mut OnceAction<__Cr_function_fn_3eedd> {
    __Cr_construct_at_T_T_35_d9053::<OnceAction<__Cr_function_fn_3eedd>>(
        __location,
        OnceAction::<__Cr_function_fn_3eedd>::testing_new_OnceAction_fn_ref_236d0(__args),
    )
}

#[inline]
pub unsafe fn __construct_at_OnceAction_fn_5f6d(
    __location: *mut OnceAction_fn,
    __args: *mut OnceAction_fn,
) -> *mut OnceAction_fn {
    __Cr_construct_at_T_T_35_d9053::<OnceAction_fn>(
        __location,
        OnceAction_fn::testing_new_OnceAction_fn_ref_4aac9(__args),
    )
}

#[inline]
pub unsafe fn __construct_at_OnceAction_fn_efe6(
    __location: *mut OnceAction<__Cr_function_fn_d0930>,
    __args: *mut OnceAction<__Cr_function_fn_d0930>,
) -> *mut OnceAction<__Cr_function_fn_d0930> {
    __Cr_construct_at_T_T_35_d9053::<OnceAction<__Cr_function_fn_d0930>>(
        __location,
        OnceAction::<__Cr_function_fn_d0930>::testing_new_OnceAction_fn_ref_928a5(__args),
    )
}

#[inline]
pub unsafe fn __construct_at_OnceImpl_usize_a179(
    __location: *mut ReturnAction_OnceImpl<i32, usize>,
    __args: ReturnAction_OnceImpl<i32, usize>,
) -> *mut ReturnAction_OnceImpl<i32, usize> {
    __Cr_construct_at_T_T_35_d9053::<ReturnAction_OnceImpl<i32, usize>>(
        __location,
        ReturnAction_OnceImpl::<i32, usize>::new(__args),
    )
}

#[inline]
pub unsafe fn __construct_at_SourceModuleSpec_954c(
    __location: *mut SourceModuleSpec,
    __args: *mut SourceModuleSpec,
) -> *mut SourceModuleSpec {
    __Cr_construct_at_T_T_35_d9053::<SourceModuleSpec>(__location, SourceModuleSpec::new(__args))
}

#[inline]
pub unsafe fn __construct_at_Global_Function_d6ba(__location: *mut Global<Function>) -> *mut Global<Function> {
    __Cr_construct_at_T_T_35_d9053::<Global<Function>>(__location, Global::<Function>::new())
}

#[inline]
pub unsafe fn __construct_at_IsolateWrapper_f099(
    __location: *mut IsolateWrapper,
    __args: CountersMode,
) -> *mut IsolateWrapper {
    construct_at_IsolateWrapper_8127(__location, __args, true)
}

#[inline]
pub unsafe fn __construct_at_ee47(
    __location: *mut TracedReference<Object>,
    __args: *mut Isolate,
    __args_3: Local<Object>,
) -> *mut TracedReference<Object> {
    construct_at_bb57(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_a6af(__location: *mut TracedReference<Object>) -> *mut TracedReference<Object> {
    __Cr_construct_at_T_T_35_d9053::<TracedReference<Object>>(__location, TracedReference::<Object>::new())
}

#[inline]
pub unsafe fn __construct_at_b03a(
    __location: *mut TracedReference<Object>,
    __args: *mut TracedReference<Object>,
) -> *mut TracedReference<Object> {
    construct_at_0ae1(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_27ba(
    __location: *mut MockPlatform_MockForegroundTaskRunner,
    __args: *mut MockPlatform,
) -> *mut MockPlatform_MockForegroundTaskRunner {
    __Cr_construct_at_T_T_35_d9053::<MockPlatform_MockForegroundTaskRunner>(
        __location,
        MockPlatform_MockForegroundTaskRunner::new(__args),
    )
}

#[inline]
pub unsafe fn __construct_at_MockTaskRunner_aabd(__location: *mut MockTaskRunner) -> *mut MockTaskRunner {
    __Cr_construct_at_T_T_35_d9053::<MockTaskRunner>(__location, MockTaskRunner::new())
}

#[inline]
pub unsafe fn __construct_at_3104(
    __location: *mut SnapshotSourceScopeData,
    __args: *mut SnapshotSourceScopeData,
) -> *mut SnapshotSourceScopeData {
    __Cr_construct_at_T_T_35_d9053::<SnapshotSourceScopeData>(
        __location,
        SnapshotSourceScopeData::new_SnapshotSourceScopeData_ref(__args),
    )
}

#[inline]
pub unsafe fn __construct_at_1196(
    __location: *mut VariableDefinition,
    __args: *mut VariableDefinition,
) -> *mut VariableDefinition {
    construct_at_7188(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_Ptr_Ptr_Ptr_ptr(
    __location: *mut CppGCManaged_Ptr<NativeModule>,
    __args: *mut CppGCManaged_Ptr<NativeModule>,
) -> *mut CppGCManaged_Ptr<NativeModule> {
    __Cr_construct_at_T_T_35_d9053::<CppGCManaged_Ptr<NativeModule>>(
        __location,
        CppGCManaged_Ptr::<NativeModule>::new_Ptr_ref(__args),
    )
}

#[inline]
pub unsafe fn __construct_at_DeleteCounter_9824(
    __location: *mut DeleteCounter,
    __args: *mut i32,
) -> *mut DeleteCounter {
    __Cr_construct_at_T_T_35_d9053::<DeleteCounter>(__location, DeleteCounter::new(__args))
}

#[inline]
pub unsafe fn __construct_at_Handle_Object_e62a(
    __location: *mut Handle<crate::src::objects::objects::Object>,
    __args: Handle<String_>,
) -> *mut Handle<crate::src::objects::objects::Object> {
    __Cr_construct_at_T_T_35_d9053::<Handle<crate::src::objects::objects::Object>>(
        __location,
        Handle::<crate::src::objects::objects::Object>::new_T_172::<String_>(__args),
    )
}

#[inline]
pub unsafe fn __construct_at_HandleScope_a21f(
    __location: *mut HandleScope,
    __args: *mut crate::src::execution::isolate::Isolate,
) -> *mut HandleScope {
    __Cr_construct_at_T_T_35_d9053::<HandleScope>(__location, HandleScope::new(__args))
}

#[inline]
pub unsafe fn __construct_at_3d4b(__location: *mut PositionTableEntry) -> *mut PositionTableEntry {
    __Cr_construct_at_T_T_35_d9053::<PositionTableEntry>(__location, PositionTableEntry::new())
}

#[inline]
pub unsafe fn __construct_at_d045(__location: *mut WithSharedManagedTag, __args: i32) -> *mut WithSharedManagedTag {
    __Cr_construct_at_T_T_35_d9053::<WithSharedManagedTag>(__location, WithSharedManagedTag::new(__args))
}

#[inline]
pub unsafe fn __construct_at_3e66(
    __location: *mut ZoneVector<CopyAssignable>,
    __args: initializer_list<CopyAssignable>,
    __args_3: *mut Zone,
) -> *mut ZoneVector<CopyAssignable> {
    __Cr_construct_at_T_T_35_d9053::<ZoneVector<CopyAssignable>>(
        __location,
        ZoneVector::<CopyAssignable>::new_initializer_list_CopyAssignable(__args, __args_3),
    )
}

#[inline]
pub unsafe fn __construct_at_6b4f(
    __location: *mut ZoneVector<MoveAssignable>,
    __args: initializer_list<MoveAssignable>,
    __args_3: *mut Zone,
) -> *mut ZoneVector<MoveAssignable> {
    __Cr_construct_at_T_T_35_d9053::<ZoneVector<MoveAssignable>>(
        __location,
        ZoneVector::<MoveAssignable>::new_initializer_list_MoveAssignable(__args, __args_3),
    )
}

#[inline]
pub unsafe fn __construct_at_59ab(
    __location: *mut ZoneVector<NotAssignable>,
    __args: initializer_list<NotAssignable>,
    __args_3: *mut Zone,
) -> *mut ZoneVector<NotAssignable> {
    __Cr_construct_at_T_T_35_d9053::<ZoneVector<NotAssignable>>(
        __location,
        ZoneVector::<NotAssignable>::new_initializer_list_NotAssignable(__args, __args_3),
    )
}

#[inline]
pub unsafe fn __construct_at_35db(
    __location: *mut ZoneVector<Trivial>,
    __args: initializer_list<Trivial>,
    __args_3: *mut Zone,
) -> *mut ZoneVector<Trivial> {
    __Cr_construct_at_T_T_35_d9053::<ZoneVector<Trivial>>(__location, ZoneVector::<Trivial>::new_T(__args, __args_3))
}

#[inline]
pub unsafe fn __construct_at_ConstantOperand_a382(
    __location: *mut ConstantOperand,
    __args: i32,
) -> *mut ConstantOperand {
    __Cr_construct_at_T_T_35_d9053::<ConstantOperand>(__location, ConstantOperand::new(__args))
}

#[inline]
pub unsafe fn __construct_at_5bbc(
    __location: *mut compiler_PersistentMap_7814f<i32>,
    __args: *mut Zone,
) -> *mut compiler_PersistentMap_7814f<i32> {
    __Cr_construct_at_T_T_35_d9053::<compiler_PersistentMap_7814f<i32>>(
        __location,
        <compiler_PersistentMap_7814f<i32>>::new(__args, 0),
    )
}

#[inline]
pub unsafe fn __construct_at_b6a1(
    __location: *mut CatchScopeImpl<Assembler_GraphVisitor_edd0>,
    __args: *mut Assembler_GraphVisitor_edd0,
    __args_3: *mut crate::src::compiler::turboshaft::graph::Block,
) -> *mut CatchScopeImpl<Assembler_GraphVisitor_edd0> {
    __Cr_construct_at_T_T_35_d9053::<CatchScopeImpl<Assembler_GraphVisitor_edd0>>(
        __location,
        CatchScopeImpl::<Assembler_GraphVisitor_edd0>::new_Assembler_GraphVisitor_edd0_ref(__args, __args_3),
    )
}

#[inline]
pub unsafe fn __construct_at_cf6e(
    __location: *mut CatchScopeImpl<Assembler_GraphVisitor_d67f>,
    __args: *mut Assembler_GraphVisitor_d67f,
    __args_3: *mut crate::src::compiler::turboshaft::graph::Block,
) -> *mut CatchScopeImpl<Assembler_GraphVisitor_d67f> {
    __Cr_construct_at_T_T_35_d9053::<CatchScopeImpl<Assembler_GraphVisitor_d67f>>(
        __location,
        CatchScopeImpl::<Assembler_GraphVisitor_d67f>::new_Assembler_GraphVisitor_d67f_ref(__args, __args_3),
    )
}

#[inline]
pub unsafe fn __construct_at_89f2(
    __location: *mut CatchScopeImpl<Assembler_GraphVisitor_1320>,
    __args: *mut Assembler_GraphVisitor_1320,
    __args_3: *mut crate::src::compiler::turboshaft::graph::Block,
) -> *mut CatchScopeImpl<Assembler_GraphVisitor_1320> {
    __Cr_construct_at_T_T_35_d9053::<CatchScopeImpl<Assembler_GraphVisitor_1320>>(
        __location,
        CatchScopeImpl::<Assembler_GraphVisitor_1320>::new_Assembler_GraphVisitor_1320_ref(__args, __args_3),
    )
}

#[inline]
pub unsafe fn __construct_at_0a15(
    __location: *mut CatchScopeImpl<Assembler_GraphVisitor_7f3a>,
    __args: *mut Assembler_GraphVisitor_7f3a,
    __args_3: *mut crate::src::compiler::turboshaft::graph::Block,
) -> *mut CatchScopeImpl<Assembler_GraphVisitor_7f3a> {
    __Cr_construct_at_T_T_35_d9053::<CatchScopeImpl<Assembler_GraphVisitor_7f3a>>(
        __location,
        CatchScopeImpl::<Assembler_GraphVisitor_7f3a>::new_Assembler_GraphVisitor_7f3a_ref(__args, __args_3),
    )
}

#[inline]
pub unsafe fn __construct_at_c1ff(
    __location: *mut CatchScopeImpl<Assembler_GraphVisitor_f472>,
    __args: *mut Assembler_GraphVisitor_f472,
    __args_3: *mut crate::src::compiler::turboshaft::graph::Block,
) -> *mut CatchScopeImpl<Assembler_GraphVisitor_f472> {
    __Cr_construct_at_T_T_35_d9053::<CatchScopeImpl<Assembler_GraphVisitor_f472>>(
        __location,
        CatchScopeImpl::<Assembler_GraphVisitor_f472>::new_Assembler_GraphVisitor_f472_ref(__args, __args_3),
    )
}

#[inline]
pub unsafe fn __construct_at_b64b(
    __location: *mut CatchScopeImpl<Assembler_GraphVisitor_accf>,
    __args: *mut Assembler_GraphVisitor_accf,
    __args_3: *mut crate::src::compiler::turboshaft::graph::Block,
) -> *mut CatchScopeImpl<Assembler_GraphVisitor_accf> {
    __Cr_construct_at_T_T_35_d9053::<CatchScopeImpl<Assembler_GraphVisitor_accf>>(
        __location,
        CatchScopeImpl::<Assembler_GraphVisitor_accf>::new_Assembler_GraphVisitor_accf_ref(__args, __args_3),
    )
}

#[inline]
pub unsafe fn __construct_at_520f(
    __location: *mut CatchScopeImpl<Assembler_GraphVisitor_fe30>,
    __args: *mut Assembler_GraphVisitor_fe30,
    __args_3: *mut crate::src::compiler::turboshaft::graph::Block,
) -> *mut CatchScopeImpl<Assembler_GraphVisitor_fe30> {
    __Cr_construct_at_T_T_35_d9053::<CatchScopeImpl<Assembler_GraphVisitor_fe30>>(
        __location,
        CatchScopeImpl::<Assembler_GraphVisitor_fe30>::new_Assembler_GraphVisitor_fe30_ref(__args, __args_3),
    )
}

#[inline]
pub unsafe fn __construct_at_7318(
    __location: *mut CatchScopeImpl<Assembler_GraphVisitor_LoopPeelingReducer>,
    __args: *mut Assembler_GraphVisitor_LoopPeelingReducer,
    __args_3: *mut crate::src::compiler::turboshaft::graph::Block,
) -> *mut CatchScopeImpl<Assembler_GraphVisitor_LoopPeelingReducer> {
    __Cr_construct_at_T_T_35_d9053::<CatchScopeImpl<Assembler_GraphVisitor_LoopPeelingReducer>>(
        __location,
        CatchScopeImpl::<Assembler_GraphVisitor_LoopPeelingReducer>::new_Assembler_GraphVisitor_LoopPeelingReducer_ref(
            __args, __args_3,
        ),
    )
}

#[inline]
pub unsafe fn __construct_at_7fc3(
    __location: *mut CatchScopeImpl<Assembler_GraphVisitor_04bb>,
    __args: *mut Assembler_GraphVisitor_04bb,
    __args_3: *mut crate::src::compiler::turboshaft::graph::Block,
) -> *mut CatchScopeImpl<Assembler_GraphVisitor_04bb> {
    __Cr_construct_at_T_T_35_d9053::<CatchScopeImpl<Assembler_GraphVisitor_04bb>>(
        __location,
        CatchScopeImpl::<Assembler_GraphVisitor_04bb>::new_Assembler_GraphVisitor_04bb_ref(__args, __args_3),
    )
}

#[inline]
pub unsafe fn __construct_at_e467(
    __location: *mut CatchScopeImpl<Assembler_GraphVisitor_01e4>,
    __args: *mut Assembler_GraphVisitor_01e4,
    __args_3: *mut crate::src::compiler::turboshaft::graph::Block,
) -> *mut CatchScopeImpl<Assembler_GraphVisitor_01e4> {
    __Cr_construct_at_T_T_35_d9053::<CatchScopeImpl<Assembler_GraphVisitor_01e4>>(
        __location,
        CatchScopeImpl::<Assembler_GraphVisitor_01e4>::new_Assembler_GraphVisitor_01e4_ref(__args, __args_3),
    )
}

#[inline]
pub unsafe fn __construct_at_4bd4(
    __location: *mut CatchScopeImpl<Assembler_GraphVisitor_4f84>,
    __args: *mut Assembler_GraphVisitor_4f84,
    __args_3: *mut crate::src::compiler::turboshaft::graph::Block,
) -> *mut CatchScopeImpl<Assembler_GraphVisitor_4f84> {
    __Cr_construct_at_T_T_35_d9053::<CatchScopeImpl<Assembler_GraphVisitor_4f84>>(
        __location,
        CatchScopeImpl::<Assembler_GraphVisitor_4f84>::new_Assembler_GraphVisitor_4f84_ref(__args, __args_3),
    )
}

#[inline]
pub unsafe fn __construct_at_5890(
    __location: *mut CatchScopeImpl<Assembler_GraphVisitor_79d5>,
    __args: *mut Assembler_GraphVisitor_79d5,
    __args_3: *mut crate::src::compiler::turboshaft::graph::Block,
) -> *mut CatchScopeImpl<Assembler_GraphVisitor_79d5> {
    __Cr_construct_at_T_T_35_d9053::<CatchScopeImpl<Assembler_GraphVisitor_79d5>>(
        __location,
        CatchScopeImpl::<Assembler_GraphVisitor_79d5>::new_Assembler_GraphVisitor_79d5_ref(__args, __args_3),
    )
}

#[inline]
pub unsafe fn __construct_at_eb5c(
    __location: *mut CatchScopeImpl<Assembler_GraphVisitor_f4d1>,
    __args: *mut Assembler_GraphVisitor_f4d1,
    __args_3: *mut crate::src::compiler::turboshaft::graph::Block,
) -> *mut CatchScopeImpl<Assembler_GraphVisitor_f4d1> {
    __Cr_construct_at_T_T_35_d9053::<CatchScopeImpl<Assembler_GraphVisitor_f4d1>>(
        __location,
        CatchScopeImpl::<Assembler_GraphVisitor_f4d1>::new_Assembler_GraphVisitor_f4d1_ref(__args, __args_3),
    )
}

#[inline]
pub unsafe fn __construct_at_19cc(
    __location: *mut CatchScopeImpl<Assembler_GraphVisitor_d259>,
    __args: *mut Assembler_GraphVisitor_d259,
    __args_3: *mut crate::src::compiler::turboshaft::graph::Block,
) -> *mut CatchScopeImpl<Assembler_GraphVisitor_d259> {
    __Cr_construct_at_T_T_35_d9053::<CatchScopeImpl<Assembler_GraphVisitor_d259>>(
        __location,
        CatchScopeImpl::<Assembler_GraphVisitor_d259>::new_Assembler_GraphVisitor_d259_ref(__args, __args_3),
    )
}

#[inline]
pub unsafe fn __construct_at_GoldenCase_473d(
    __location: *mut GoldenCase,
    __args: *mut basic_string<i8>,
    __args_3: *mut basic_string<i8>,
    __args_4: *mut i32,
) -> *mut GoldenCase {
    construct_at_GoldenCase_5c26(__location, __args, __args_3, __args_4)
}

#[inline]
pub unsafe fn __construct_at_GoldenCase_9923(__location: *mut GoldenCase, __args: *mut GoldenCase) -> *mut GoldenCase {
    construct_at_GoldenCase_GoldenCase_ptr(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_MockTaskRunner_6b5d(
    __location: *mut crate::test_::unittests::heap::memory_reducer_unittest::MockTaskRunner,
) -> *mut crate::test_::unittests::heap::memory_reducer_unittest::MockTaskRunner {
    __Cr_construct_at_T_T_35_d9053::<crate::test_::unittests::heap::memory_reducer_unittest::MockTaskRunner>(
        __location,
        crate::test_::unittests::heap::memory_reducer_unittest::MockTaskRunner::new(),
    )
}

#[inline]
pub unsafe fn __construct_at_SourceFileMap_f8f0(
    __location: *mut SourceFileMap,
    __args: *mut SourceFileMap,
) -> *mut SourceFileMap {
    construct_at_SourceFileMap_SourceFileMap_ptr(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_BreakPoint_5e73(
    __location: *mut BreakHandler_BreakPoint,
    __args: *const BreakHandler_BreakPoint,
) -> *mut BreakHandler_BreakPoint {
    __Cr_construct_at_T_T_35_d9053::<BreakHandler_BreakPoint>(__location, BreakHandler_BreakPoint::new(__args))
}

#[inline]
pub unsafe fn __construct_at_BreakpointValues_1a2a(
    __location: *mut CollectValuesBreakHandler_BreakpointValues,
    __args: *const CollectValuesBreakHandler_BreakpointValues,
) -> *mut CollectValuesBreakHandler_BreakpointValues {
    construct_at_BreakpointValues_0d4d(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_CompileResolver_9b74(
    __location: *mut CompileResolver,
    __args: *mut CompilationStatus,
    __args_3: *mut basic_string<i8>,
    __args_4: *mut crate::src::execution::isolate::Isolate,
    __args_5: *mut CppGCManaged_Ptr<NativeModule>,
) -> *mut CompileResolver {
    __Cr_construct_at_T_T_35_d9053::<CompileResolver>(
        __location,
        CompileResolver::new(__args, __args_3, __args_4, __args_5),
    )
}

#[inline]
pub unsafe fn __construct_at_fb7b(
    __location: *mut DebugSideTableEntry,
    __args: *const DebugSideTableEntry,
) -> *mut DebugSideTableEntry {
    construct_at_4e00(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_8ba8(
    __location: *mut DebugSideTableEntry,
    __args: i32,
    __args_3: *mut __Cr_vector_Value_ee7f6,
) -> *mut DebugSideTableEntry {
    construct_at_edce(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_0b84(
    __location: *mut DebugSideTableEntry,
    __args: *mut DebugSideTableEntry,
) -> *mut DebugSideTableEntry {
    __Cr_construct_at_T_T_35_d9053::<DebugSideTableEntry>(__location, DebugSideTableEntry::new(__args))
}

#[inline]
pub unsafe fn __construct_at_JumpTablePatcher_61f6(
    __location: *mut JumpTablePatcher,
    __args: *mut crate::src::execution::isolate::Isolate,
    __args_3: usize,
    __args_4: i32,
    __args_5: usize,
    __args_6: usize,
    __args_7: *mut Mutex,
) -> *mut JumpTablePatcher {
    construct_at_JumpTablePatcher_ce62(__location, __args, __args_3, __args_4 as u32, __args_5, __args_6, __args_7)
}

#[inline]
pub unsafe fn __construct_at_JumpTableRunner_38a2(
    __location: *mut JumpTableRunner,
    __args: *mut crate::src::execution::isolate::Isolate,
    __args_3: usize,
    __args_4: i32,
) -> *mut JumpTableRunner {
    construct_at_JumpTableRunner_fd76(__location, __args, __args_3, __args_4)
}

#[inline]
pub unsafe fn __construct_at_MockTaskRunner_134a(
    __location: *mut MockPlatform_MockTaskRunner,
) -> *mut MockPlatform_MockTaskRunner {
    construct_at_MockTaskRunner_6844(__location)
}

#[inline]
pub unsafe fn __construct_at_MockTaskRunner_ade5(
    __location: *mut crate::test_::unittests::wasm::streaming_compilation_unittest::MockPlatform_MockTaskRunner,
) -> *mut crate::test_::unittests::wasm::streaming_compilation_unittest::MockPlatform_MockTaskRunner {
    construct_at_MockTaskRunner_2656(__location)
}

#[inline]
pub unsafe fn __construct_at_TestResolver_8c6c(
    __location: *mut TestResolver,
    __args: *mut atomic_i32,
) -> *mut TestResolver {
    __Cr_construct_at_T_T_35_d9053::<TestResolver>(__location, TestResolver::new(__args))
}

#[inline]
pub unsafe fn __construct_at_TestResolver_e700(
    __location: *mut crate::test_::unittests::wasm::streaming_compilation_unittest::TestResolver,
    __args: *mut crate::src::execution::isolate::Isolate,
    __args_3: *mut CompilationState,
    __args_4: *mut basic_string<i8>,
    __args_5: *mut Handle<WasmModuleObject>,
) -> *mut crate::test_::unittests::wasm::streaming_compilation_unittest::TestResolver {
    __Cr_construct_at_T_T_35_d9053::<crate::test_::unittests::wasm::streaming_compilation_unittest::TestResolver>(
        __location,
        crate::test_::unittests::wasm::streaming_compilation_unittest::TestResolver::new(
            __args, __args_3, __args_4, __args_5,
        ),
    )
}

#[inline]
pub unsafe fn __construct_at_96ca(__location: *mut CodeSpaceWriteScope) -> *mut CodeSpaceWriteScope {
    construct_at_2451(__location)
}

#[inline]
pub unsafe fn __construct_at_EmptyResolver_EmptyResolver_ptr(__location: *mut EmptyResolver) -> *mut EmptyResolver {
    __Cr_construct_at_T_T_35_d9053::<EmptyResolver>(__location, EmptyResolver::new())
}

#[inline]
pub unsafe fn __construct_at_MetricsRecorder_129b(__location: *mut MetricsRecorder) -> *mut MetricsRecorder {
    __Cr_construct_at_T_T_35_d9053::<MetricsRecorder>(__location, MetricsRecorder::new())
}

#[inline]
pub unsafe fn __construct_at_TestResolver_TestResolver_ptr(
    __location: *mut WasmCompileHelper_TestResolver,
) -> *mut WasmCompileHelper_TestResolver {
    __Cr_construct_at_T_T_35_d9053::<WasmCompileHelper_TestResolver>(__location, WasmCompileHelper_TestResolver::new())
}

#[inline]
pub unsafe fn __construct_at_WasmElemSegment_4d19(
    __location: *mut WasmElemSegment,
    __args: WasmElemSegment_Status,
    __args_3: StrongAlias<SharedFlagTag, bool>,
    __args_4: IndependentHeapType,
    __args_5: WasmElemSegment_ElementType,
    __args_6: i32,
    __args_7: i32,
) -> *mut WasmElemSegment {
    __Cr_construct_at_T_T_35_d9053::<WasmElemSegment>(
        __location,
        WasmElemSegment::new_Status(
            __args,
            __args_3,
            __args_4.base.to_ValueType(),
            __args_5,
            __args_6 as u32,
            __args_7 as u32,
        ),
    )
}

#[inline]
pub unsafe fn __construct_at_WasmElemSegment_5193(
    __location: *mut WasmElemSegment,
    __args: WasmElemSegment_Status,
    __args_3: StrongAlias<SharedFlagTag, bool>,
    __args_4: ValueType,
    __args_5: WasmElemSegment_ElementType,
    __args_6: i32,
    __args_7: i32,
) -> *mut WasmElemSegment {
    __Cr_construct_at_T_T_35_d9053::<WasmElemSegment>(
        __location,
        WasmElemSegment::new_Status(__args, __args_3, __args_4, __args_5, __args_6 as u32, __args_7 as u32),
    )
}

#[inline]
pub unsafe fn __construct_at_WasmTag_8de6(
    __location: *mut WasmTag,
    __args: *mut Signature<ValueType>,
    __args_3: ModuleTypeIndex,
) -> *mut WasmTag {
    __Cr_construct_at_T_T_35_d9053::<WasmTag>(__location, WasmTag::new(__args, __args_3))
}

#[inline]
pub unsafe fn __construct_at_Module_Module_Module_ptr(
    __location: *mut crate::test_::unittests::wasm::type_canonicalization_fuzztest::Module,
    __args: *mut crate::test_::unittests::wasm::type_canonicalization_fuzztest::Module,
) -> *mut crate::test_::unittests::wasm::type_canonicalization_fuzztest::Module {
    __Cr_construct_at_T_T_35_d9053::<crate::test_::unittests::wasm::type_canonicalization_fuzztest::Module>(
        __location,
        crate::test_::unittests::wasm::type_canonicalization_fuzztest::Module::new(__args),
    )
}

#[inline]
pub unsafe fn __construct_at_RecursionGroup_991e(
    __location: *mut RecursionGroup,
    __args: *const RecursionGroup,
) -> *mut RecursionGroup {
    construct_at_RecursionGroup_30bb(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_RecursionGroup_067b(
    __location: *mut RecursionGroup,
    __args: *mut RecursionGroup,
) -> *mut RecursionGroup {
    __Cr_construct_at_T_T_35_d9053::<RecursionGroup>(__location, RecursionGroup::new(__args))
}

#[inline]
pub unsafe fn __construct_at_SubType_SubType_ref_SubType_ptr(
    __location: *mut SubType,
    __args: *const SubType,
) -> *mut SubType {
    __Cr_construct_at_SubType_SubType_ptr_SubType_ptr_SubType_ref_35_1ce6c(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_SubType_SubType_SubType_ptr(
    __location: *mut SubType,
    __args: *mut SubType,
) -> *mut SubType {
    __Cr_construct_at_SubType_SubType_ptr_SubType_ptr_SubType_ref_35_c15d5(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_ecf7(
    __location: *mut ThreadWithNewIsolate,
    __args: *mut WasmSharedEngineTest_RunThreadedTierUp_Test_TestBody_Lambda_298,
) -> *mut ThreadWithNewIsolate {
    construct_at_93ab(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_bd70(
    __location: *mut ThreadWithNewIsolate,
    __args: *mut WasmSharedEngineTest_RunThreadedTierUp_Test_TestBody_Lambda_308,
) -> *mut ThreadWithNewIsolate {
    construct_at_9f04(__location, __args)
}

// destroy_at

// The internal functions are available regardless of the language version (with the exception of the `__destroy_at`
// taking an array).

#[inline]
pub unsafe fn __destroy_at_Value(__loc: *mut Value) { Json_dtor_2e845(__loc); }

#[inline]
pub unsafe fn __Cr___destroy_at_TestCase_TestCase_ptr_58_4ef39(
    __loc: *mut EncodeDecodeString8Test_ErrorCases_Test_TestBody_TestCase,
) {
    EncodeDecodeString8Test_ErrorCases_Test_TestBody_TestCase::dtor(__loc);
}

#[inline]
pub unsafe fn __Cr___destroy_at_TestCase_TestCase_ptr_58_51725(
    __loc: *mut EncodeDecodeString16Test_ErrorCases_Test_TestBody_TestCase,
) {
    EncodeDecodeString16Test_ErrorCases_Test_TestBody_TestCase::dtor(__loc);
}

#[inline]
pub unsafe fn __Cr___destroy_at_TestCase_TestCase_ptr_58_ca66f(
    __loc: *mut EncodeDecodeBinaryTest_ErrorCases_Test_TestBody_TestCase,
) {
    EncodeDecodeBinaryTest_ErrorCases_Test_TestBody_TestCase::dtor(__loc);
}

#[inline]
pub unsafe fn __Cr___destroy_at_TestCase_TestCase_ptr_58_b3dfc(
    __loc: *mut EncodeDecodeInt32Test_DecodeErrorCases_Test_TestBody_TestCase,
) {
    EncodeDecodeInt32Test_DecodeErrorCases_Test_TestBody_TestCase::dtor(__loc);
}

#[inline]
pub unsafe fn __destroy_at_AnyInvocable_fn(__loc: *mut AnyInvocable<Impl<CoreImpl_0_void_ce91>>) {
    AnyInvocable::<Impl<CoreImpl_0_void_ce91>>::absl_dtor_df33e(__loc);
}

#[inline]
pub unsafe fn __destroy_at_UnrecognizedFlag(__loc: *mut UnrecognizedFlag) { UnrecognizedFlag::dtor(__loc); }

#[inline]
pub unsafe fn __destroy_at_Block(__loc: *mut Block) { Block::dtor(__loc); }

#[inline]
pub unsafe fn __destroy_at_8a86(__loc: *mut BasicCrossThreadPersistent<GCed, StrongCrossThreadPersistentPolicy>) {
    BasicCrossThreadPersistent::<GCed, StrongCrossThreadPersistentPolicy>::internal_dtor_cf0ff(__loc);
}

#[inline]
pub unsafe fn __destroy_at_2ffe(__loc: *mut BasicCrossThreadPersistent<GCed, WeakCrossThreadPersistentPolicy>) {
    BasicCrossThreadPersistent::<GCed, WeakCrossThreadPersistentPolicy>::internal_dtor_7466d(__loc);
}

#[inline]
pub unsafe fn __destroy_at_CopyableAny(__loc: *mut CopyableAny) { CopyableAny::dtor(__loc); }

#[inline]
pub unsafe fn __destroy_at_DictionaryEntry_string(__loc: *mut DictionaryEntry<basic_string<i8>>) {
    DictionaryEntry::<basic_string<i8>>::internal_dtor_a576f(__loc);
}

#[inline]
pub unsafe fn __destroy_at_FilePathAndData(__loc: *mut FilePathAndData) { FilePathAndData::dtor(__loc); }

#[inline]
pub unsafe fn __destroy_at_Input(__loc: *mut FuzzTestFuzzerImpl_Input) { FuzzTestFuzzerImpl_Input::dtor(__loc); }

#[inline]
pub unsafe fn __destroy_at_StateTransition(__loc: *mut RegexpDFA_State_StateTransition) {
    RegexpDFA_State_StateTransition::dtor(__loc);
}

#[inline]
pub unsafe fn __destroy_at_State(__loc: *mut RegexpDFA_State) { RegexpDFA_State::dtor(__loc); }

#[inline]
pub unsafe fn __destroy_at_ASTNode(__loc: *mut ASTNode) { ASTNode::dtor(__loc); }

#[inline]
pub unsafe fn __destroy_at_IRObject(__loc: *mut IRObject) { IRObject::dtor(__loc); }

#[inline]
pub unsafe fn __destroy_at_Frame(__loc: *mut Frame) { Frame::dtor(__loc); }

#[inline]
pub unsafe fn __destroy_at_Entry(__loc: *mut PrefilterTree_Entry) { PrefilterTree_Entry::dtor(__loc); }

#[inline]
pub unsafe fn __destroy_at_list_CopyableAny(__loc: *mut list_CopyableAny) { list_CopyableAny::__Cr_dtor_47ce2(__loc); }

#[inline]
pub unsafe fn __destroy_at_a2bd(__loc: *mut list_6dd3) { list_6dd3::__Cr_dtor_335b2(__loc); }

#[inline]
pub unsafe fn __destroy_at_list_tuple_string_CopyableAny(__loc: *mut list_tuple_string_CopyableAny) {
    list_tuple_string_CopyableAny::__Cr_dtor_f588a(__loc);
}

#[inline]
pub unsafe fn __destroy_at_8557(__loc: *mut list_c7b7) { list_c7b7::__Cr_dtor_9e5d6(__loc); }

#[inline]
pub unsafe fn __destroy_at_2687(__loc: *mut list_24c3) { list_24c3::dtor(__loc); }

#[inline]
pub unsafe fn __destroy_at_map_i32_i32(__loc: *mut map_i32_i32) { map_i32_i32::__Cr_dtor_d26fd(__loc); }

#[inline]
pub unsafe fn __destroy_at_map_string_Value(__loc: *mut map_string_Value) { map_string_Value::__Cr_dtor_69acd(__loc); }

#[inline]
pub unsafe fn __destroy_at_optional_ASTNode(__loc: *mut __Cr_optional_695cf<ASTNode, __optional_move_base_ASTNode_0>) {
    __Cr_optional_695cf::<ASTNode, __optional_move_base_ASTNode_0>::__Cr_dtor_f2455(__loc);
}

#[inline]
pub unsafe fn __destroy_at_6b47(__loc: *mut pair_const_string_9b1d) { pair_const_string_9b1d::__Cr_dtor_03cdb(__loc); }

#[inline]
pub unsafe fn __destroy_at_60bb(__loc: *mut pair_const_string_unique_ptr_Entry) {
    pair_const_string_unique_ptr_Entry::__Cr_dtor_5109c(__loc);
}

#[inline]
pub unsafe fn __destroy_at_6a78(__loc: *mut pair_const_string_5cdf) { pair_const_string_5cdf::__Cr_dtor_61ead(__loc); }

#[inline]
pub unsafe fn __destroy_at_pair_const_string_Global_Module(__loc: *mut pair_const_string_Global_Module) {
    pair_const_string_Global_Module::__Cr_dtor_624c8(__loc);
}

#[inline]
pub unsafe fn __destroy_at_230f(__loc: *mut pair_const_string_CapturedOperation) {
    pair_const_string_CapturedOperation::__Cr_dtor_7b4a2(__loc);
}

#[inline]
pub unsafe fn __destroy_at_db2b(__loc: *mut pair_span_const_u8_9d38) {
    pair_span_const_u8_9d38::__Cr_dtor_b1478(__loc);
}

#[inline]
pub unsafe fn __destroy_at_pair_unique_ptr_Task_TimeTicks(__loc: *mut pair<__Cr_unique_ptr_Task_abff1, TimeTicks>) {
    pair::<__Cr_unique_ptr_Task_abff1, TimeTicks>::__Cr_dtor_6dbcb(__loc);
}

#[inline]
pub unsafe fn __destroy_at_pair_vector_i32_vector_i32(__loc: *mut pair<vector_i32, vector_i32>) {
    pair::<vector_i32, vector_i32>::__Cr_dtor_942e7(__loc);
}

#[inline]
pub unsafe fn __destroy_at_911c(__loc: *mut pair_3bd7) { pair_3bd7::__Cr_dtor_590d2(__loc); }

#[inline]
pub unsafe fn __destroy_at_set_i32(__loc: *mut set_i32) { set_i32::__Cr_dtor_92975(__loc); }

#[inline]
pub unsafe fn __destroy_at_1b4f(__loc: *mut tuple_CopyableAny_7dda) { tuple_CopyableAny_7dda::__Cr_dtor_65ed1(__loc); }

#[inline]
pub unsafe fn __destroy_at_91d1(__loc: *mut tuple_CopyableAny_aefe) { tuple_CopyableAny_aefe::__Cr_dtor_2c7e4(__loc); }

#[inline]
pub unsafe fn __destroy_at_tuple_CopyableAny_CopyableAny(__loc: *mut tuple_CopyableAny_CopyableAny) {
    tuple_CopyableAny_CopyableAny::__Cr_dtor_abd5e(__loc);
}

#[inline]
pub unsafe fn __destroy_at_tuple_CopyableAny(__loc: *mut __Cr_tuple_39ed7<CopyableAny>) {
    __Cr_tuple_39ed7::<CopyableAny>::__Cr_dtor_3c021(__loc);
}

#[inline]
pub unsafe fn __destroy_at_4e15(__loc: *mut tuple_b38f) { tuple_b38f::__Cr_dtor_73e3b(__loc); }

#[inline]
pub unsafe fn __destroy_at_947c(__loc: *mut tuple_1705) { tuple_1705::__Cr_dtor_77a86(__loc); }

#[inline]
pub unsafe fn __destroy_at_94c0(__loc: *mut tuple_c20e) { tuple_c20e::__Cr_dtor_ef013(__loc); }

#[inline]
pub unsafe fn __destroy_at_94a2(__loc: *mut tuple_5abf) { tuple_5abf::__Cr_dtor_f6581(__loc); }

#[inline]
pub unsafe fn __destroy_at_8ac7(__loc: *mut tuple_8723) { tuple_8723::__Cr_dtor_72d57(__loc); }

#[inline]
pub unsafe fn __destroy_at_c274(__loc: *mut tuple_292b) { tuple_292b::__Cr_dtor_b6111(__loc); }

#[inline]
pub unsafe fn __destroy_at_6dbe(__loc: *mut tuple_ASTNode_CopyableAny_CopyableAny) {
    tuple_ASTNode_CopyableAny_CopyableAny::__Cr_dtor_88a9f(__loc);
}

#[inline]
pub unsafe fn __destroy_at_tuple_i32_i32_vector_u8_bool(__loc: *mut tuple_i32_i32_vector_u8_bool) {
    tuple_i32_i32_vector_u8_bool::__Cr_dtor_38b9f(__loc);
}

#[inline]
pub unsafe fn __destroy_at_tuple_i32_i32_vector_u8(__loc: *mut tuple_i32_i32_vector_u8) {
    tuple_i32_i32_vector_u8::__Cr_dtor_2d5ca(__loc);
}

#[inline]
pub unsafe fn __destroy_at_tuple_list_CopyableAny(__loc: *mut __Cr_tuple_39ed7<list_CopyableAny>) {
    __Cr_tuple_39ed7::<list_CopyableAny>::__Cr_dtor_987c6(__loc);
}

#[inline]
pub unsafe fn __destroy_at_tuple_list_i32_list_i32(__loc: *mut tuple_list_i32_list_i32) {
    tuple_list_i32_list_i32::__Cr_dtor_9cc93(__loc);
}

#[inline]
pub unsafe fn __destroy_at_370e(__loc: *mut tuple_fff1) { tuple_fff1::__Cr_dtor_795da(__loc); }

#[inline]
pub unsafe fn __destroy_at_48e5(__loc: *mut __Cr_tuple_39ed7<list_tuple_string_CopyableAny>) {
    __Cr_tuple_39ed7::<list_tuple_string_CopyableAny>::__Cr_dtor_3876e(__loc);
}

#[inline]
pub unsafe fn __destroy_at_4a10(__loc: *mut tuple_4b37) { tuple_4b37::__Cr_dtor_e0165(__loc); }

#[inline]
pub unsafe fn __destroy_at_21a5(__loc: *mut tuple_7018) { tuple_7018::__Cr_dtor_2229c(__loc); }

#[inline]
pub unsafe fn __destroy_at_efb4(__loc: *mut __Cr_tuple_39ed7<list_c801>) {
    __Cr_tuple_39ed7::<list_c801>::__Cr_dtor_33bbd(__loc);
}

#[inline]
pub unsafe fn __destroy_at_c93c(__loc: *mut tuple_5bd2) { tuple_5bd2::__Cr_dtor_8935c(__loc); }

#[inline]
pub unsafe fn __destroy_at_b521(__loc: *mut __Cr_tuple_39ed7<list_24c3>) {
    __Cr_tuple_39ed7::<list_24c3>::__Cr_dtor_2724b(__loc);
}

#[inline]
pub unsafe fn __destroy_at_tuple_set_i32_set_i32(__loc: *mut tuple_set_i32_set_i32) {
    tuple_set_i32_set_i32::__Cr_dtor_e0b54(__loc);
}

#[inline]
pub unsafe fn __destroy_at_tuple_string_CopyableAny(__loc: *mut tuple_string_CopyableAny) {
    tuple_string_CopyableAny::__Cr_dtor_b3680(__loc);
}

#[inline]
pub unsafe fn __destroy_at_tuple_string_string(__loc: *mut tuple_string_string) {
    tuple_string_string::__Cr_dtor_2bba3(__loc);
}

#[inline]
pub unsafe fn __destroy_at_tuple_string_Flags_vector_u8(__loc: *mut tuple_string_Flags_vector_u8) {
    tuple_string_Flags_vector_u8::__Cr_dtor_213b3(__loc);
}

#[inline]
pub unsafe fn __destroy_at_tuple_string_Flags_vector_u16(__loc: *mut tuple_string_Flags_vector_u16) {
    tuple_string_Flags_vector_u16::__Cr_dtor_5d92b(__loc);
}

#[inline]
pub unsafe fn __destroy_at_tuple_string(__loc: *mut __Cr_tuple_39ed7<basic_string<i8>>) {
    __Cr_tuple_39ed7::<basic_string<i8>>::__Cr_dtor_2d73a(__loc);
}

#[inline]
pub unsafe fn __destroy_at_62c3(__loc: *mut tuple_8356) { tuple_8356::__Cr_dtor_df4f6(__loc); }

#[inline]
pub unsafe fn __destroy_at_tuple_tuple_CopyableAny(__loc: *mut __Cr_tuple_39ed7<__Cr_tuple_39ed7<CopyableAny>>) {
    __Cr_tuple_39ed7::<__Cr_tuple_39ed7<CopyableAny>>::__Cr_dtor_1737f(__loc);
}

#[inline]
pub unsafe fn __destroy_at_2386(__loc: *mut __Cr_tuple_39ed7<tuple_fff1>) {
    __Cr_tuple_39ed7::<tuple_fff1>::__Cr_dtor_a6ef5(__loc);
}

#[inline]
pub unsafe fn __destroy_at_cf42(__loc: *mut tuple_d73d) { tuple_d73d::__Cr_dtor_7c047(__loc); }

#[inline]
pub unsafe fn __destroy_at_tuple_vector_i32_i32(__loc: *mut tuple_vector_i32_i32) {
    tuple_vector_i32_i32::__Cr_dtor_7580d(__loc);
}

#[inline]
pub unsafe fn __destroy_at_tuple_vector_Module(__loc: *mut __Cr_tuple_39ed7<vector_Module>) {
    __Cr_tuple_39ed7::<vector_Module>::__Cr_dtor_c8d26(__loc);
}

#[inline]
pub unsafe fn __destroy_at_tuple_ModuleGraphSpec(__loc: *mut __Cr_tuple_39ed7<ModuleGraphSpec>) {
    __Cr_tuple_39ed7::<ModuleGraphSpec>::__Cr_dtor_169cd(__loc);
}

#[inline]
pub unsafe fn __destroy_at_5442(__loc: *mut tuple_WasmOpcode_ca5a) { tuple_WasmOpcode_ca5a::__Cr_dtor_30589(__loc); }

#[inline]
pub unsafe fn __destroy_at_unique_ptr_MutexTestThread(__loc: *mut unique_ptr_MutexTestThread) {
    unique_ptr_MutexTestThread::__Cr_dtor_f63bd(__loc);
}

#[inline]
pub unsafe fn __destroy_at_unique_ptr_DeserializeThread(__loc: *mut unique_ptr_DeserializeThread) {
    unique_ptr_DeserializeThread::__Cr_dtor_91c71(__loc);
}

#[inline]
pub unsafe fn __destroy_at_unique_ptr_MergeThread(__loc: *mut unique_ptr_MergeThread) {
    unique_ptr_MergeThread::__Cr_dtor_d6d80(__loc);
}

#[inline]
pub unsafe fn __destroy_at_unique_ptr_CachedData(__loc: *mut unique_ptr_CachedData) {
    unique_ptr_CachedData::__Cr_dtor_32ff3(__loc);
}

#[inline]
pub unsafe fn __destroy_at_unique_ptr_ConsumeCodeCacheTask(__loc: *mut unique_ptr_ConsumeCodeCacheTask) {
    unique_ptr_ConsumeCodeCacheTask::__Cr_dtor_768c3(__loc);
}

#[inline]
pub unsafe fn __destroy_at_7dcd(__loc: *mut unique_ptr_ConcurrentAllocationThread) {
    unique_ptr_ConcurrentAllocationThread::__Cr_dtor_393b1(__loc);
}

#[inline]
pub unsafe fn __destroy_at_f36d(__loc: *mut unique_ptr_IdentityMapOnClientThread) {
    unique_ptr_IdentityMapOnClientThread::__Cr_dtor_37710(__loc);
}

#[inline]
pub unsafe fn __destroy_at_unique_ptr_InfiniteLooperThread(__loc: *mut unique_ptr_InfiniteLooperThread) {
    unique_ptr_InfiniteLooperThread::__Cr_dtor_bbc44(__loc);
}

#[inline]
pub unsafe fn __destroy_at_3f29(__loc: *mut unique_ptr_9903) { unique_ptr_9903::__Cr_dtor_79139(__loc); }

#[inline]
pub unsafe fn __destroy_at_4e28(__loc: *mut unique_ptr_SharedFixedArrayAllocationThread) {
    unique_ptr_SharedFixedArrayAllocationThread::__Cr_dtor_745d8(__loc);
}

#[inline]
pub unsafe fn __destroy_at_a363(__loc: *mut unique_ptr_c5fa) { unique_ptr_c5fa::__Cr_dtor_ce977(__loc); }

#[inline]
pub unsafe fn __destroy_at_d7b7(__loc: *mut unique_ptr_SharedMapSpaceAllocationThread) {
    unique_ptr_SharedMapSpaceAllocationThread::__Cr_dtor_31f77(__loc);
}

#[inline]
pub unsafe fn __destroy_at_012c(__loc: *mut unique_ptr_SharedOldSpaceAllocationThread) {
    unique_ptr_SharedOldSpaceAllocationThread::__Cr_dtor_bbbfd(__loc);
}

#[inline]
pub unsafe fn __destroy_at_fff4(__loc: *mut unique_ptr_6b6d) { unique_ptr_6b6d::__Cr_dtor_f0132(__loc); }

#[inline]
pub unsafe fn __destroy_at_1ab3(__loc: *mut unique_ptr_c1d7) { unique_ptr_c1d7::__Cr_dtor_0e32a(__loc); }

#[inline]
pub unsafe fn __destroy_at_0690(__loc: *mut unique_ptr_b3bc) { unique_ptr_b3bc::__Cr_dtor_32c9d(__loc); }

#[inline]
pub unsafe fn __destroy_at_fa1b(__loc: *mut unique_ptr_TestingAssemblerBuffer) {
    unique_ptr_TestingAssemblerBuffer::__Cr_dtor_e1e7e(__loc);
}

#[inline]
pub unsafe fn __destroy_at_0e2d(__loc: *mut unique_ptr_IsolateAllocatingThread) {
    unique_ptr_IsolateAllocatingThread::__Cr_dtor_4cd94(__loc);
}

#[inline]
pub unsafe fn __destroy_at_a45d(__loc: *mut variant_CopyableAny_dc04) {
    variant_CopyableAny_dc04::__Cr_dtor_3abf6(__loc);
}

#[inline]
pub unsafe fn __destroy_at_1d73(__loc: *mut variant_CopyableAny_f486) {
    variant_CopyableAny_f486::__Cr_dtor_d8613(__loc);
}

#[inline]
pub unsafe fn __destroy_at_a1ab(__loc: *mut variant_d3fa) { variant_d3fa::__Cr_dtor_23405(__loc); }

#[inline]
pub unsafe fn __destroy_at_e333(__loc: *mut variant_e1d0) { variant_e1d0::__Cr_dtor_9b7cf(__loc); }

#[inline]
pub unsafe fn __destroy_at_e3c5(__loc: *mut variant_00fe) { variant_00fe::__Cr_dtor_8283d(__loc); }

#[inline]
pub unsafe fn __destroy_at_4c7b(__loc: *mut variant_37e9) { variant_37e9::__Cr_dtor_91a2f(__loc); }

#[inline]
pub unsafe fn __destroy_at_b893(__loc: *mut variant_FunctionType_a37b) {
    variant_FunctionType_a37b::__Cr_dtor_a87dc(__loc);
}

#[inline]
pub unsafe fn __destroy_at_vector_Value(__loc: *mut __Cr_vector_Value_e452e) {
    __Cr_vector_Value_e452e::__Cr_dtor_7b13c(__loc);
}

#[inline]
pub unsafe fn __destroy_at_vector_bool(__loc: *mut vector_bool) { vector_bool::dtor(__loc); }

#[inline]
pub unsafe fn __destroy_at_vector_SourceModuleSpec(__loc: *mut vector_SourceModuleSpec) {
    vector_SourceModuleSpec::__Cr_dtor_7d18b(__loc);
}

#[inline]
pub unsafe fn __destroy_at_vector_Module(__loc: *mut vector_Module) { vector_Module::__Cr_dtor_b6134(__loc); }

#[inline]
pub unsafe fn __destroy_at_vector_RecursionGroup(__loc: *mut vector_RecursionGroup) {
    vector_RecursionGroup::__Cr_dtor_94404(__loc);
}

#[inline]
pub unsafe fn __destroy_at_vector_SubType(__loc: *mut vector_SubType) { vector_SubType::__Cr_dtor_52a82(__loc); }

#[inline]
pub unsafe fn __destroy_at_Matcher_string_ref(__loc: *mut Matcher_string_ref) {
    ((**(__loc as *const *const Matcher_string_ref_vtable)).destroy)(__loc);
}

#[inline]
pub unsafe fn __Cr___destroy_at_OnceAction_fn_OnceAction_fn_ptr_58_a21f4(
    __loc: *mut OnceAction<__Cr_function_8eaa9<*mut Isolate>>,
) {
    OnceAction::<__Cr_function_8eaa9<*mut Isolate>>::testing_dtor_cb7e8(__loc);
}

#[inline]
pub unsafe fn __Cr___destroy_at_OnceAction_fn_OnceAction_fn_ptr_58_d3c44(
    __loc: *mut OnceAction<__Cr_function_7c2b3<usize>>,
) {
    OnceAction::<__Cr_function_7c2b3<usize>>::testing_dtor_972d5(__loc);
}

#[inline]
pub unsafe fn __Cr___destroy_at_OnceAction_fn_OnceAction_fn_ptr_58_a49ad(
    __loc: *mut OnceAction<__Cr_function_fn_ccfbc>,
) {
    OnceAction::<__Cr_function_fn_ccfbc>::testing_dtor_294fc(__loc);
}

#[inline]
pub unsafe fn __Cr___destroy_at_OnceAction_fn_OnceAction_fn_ptr_58_abc7a(
    __loc: *mut OnceAction<__Cr_function_fn_1027a>,
) {
    OnceAction::<__Cr_function_fn_1027a>::testing_dtor_2033b(__loc);
}

#[inline]
pub unsafe fn __Cr___destroy_at_OnceAction_fn_OnceAction_fn_ptr_58_e9a69(
    __loc: *mut OnceAction<__Cr_function_fn_96194>,
) {
    OnceAction::<__Cr_function_fn_96194>::testing_dtor_87c58(__loc);
}

#[inline]
pub unsafe fn __Cr___destroy_at_OnceAction_fn_OnceAction_fn_ptr_58_8a93e(
    __loc: *mut OnceAction<__Cr_function_fn_3eedd>,
) {
    OnceAction::<__Cr_function_fn_3eedd>::testing_dtor_b6157(__loc);
}

#[inline]
pub unsafe fn __Cr___destroy_at_OnceAction_fn_OnceAction_fn_ptr_58_046b4(__loc: *mut OnceAction_fn) {
    OnceAction_fn::testing_dtor_58e82(__loc);
}

#[inline]
pub unsafe fn __Cr___destroy_at_OnceAction_fn_OnceAction_fn_ptr_58_7fd67(
    __loc: *mut OnceAction<__Cr_function_fn_d0930>,
) {
    OnceAction::<__Cr_function_fn_d0930>::testing_dtor_98df5(__loc);
}

#[inline]
pub unsafe fn __destroy_at_OnceImpl_usize(__loc: *mut ReturnAction_OnceImpl<i32, usize>) {
    ReturnAction_OnceImpl::<i32, usize>::dtor(__loc);
}

#[inline]
pub unsafe fn __destroy_at_ModuleGraphSpec(__loc: *mut ModuleGraphSpec) { ModuleGraphSpec::dtor(__loc); }

#[inline]
pub unsafe fn __destroy_at_SourceModuleSpec(__loc: *mut SourceModuleSpec) { SourceModuleSpec::dtor(__loc); }

#[inline]
pub unsafe fn __destroy_at_NonTrivial_i32(__loc: *mut NonTrivial_i32) { NonTrivial_i32::dtor(__loc); }

#[inline]
pub unsafe fn __Cr___destroy_at_MockTaskRunner_MockTaskRunner_ptr_58_b720b(__loc: *mut MockTaskRunner) {
    ((**(__loc as *const *const MockTaskRunner_vtable)).destroy)(__loc);
}

#[inline]
pub unsafe fn __destroy_at_SnapshotSourceScopeData(__loc: *mut SnapshotSourceScopeData) {
    SnapshotSourceScopeData::dtor(__loc);
}

#[inline]
pub unsafe fn __destroy_at_VariableDefinition(__loc: *mut VariableDefinition) { VariableDefinition::dtor(__loc); }

#[inline]
pub unsafe fn __destroy_at_DeleteCounter(__loc: *mut DeleteCounter) { DeleteCounter::dtor(__loc); }

#[inline]
pub unsafe fn __destroy_at_GoldenCase(__loc: *mut GoldenCase) { GoldenCase::dtor(__loc); }

#[inline]
pub unsafe fn __Cr___destroy_at_MockTaskRunner_MockTaskRunner_ptr_58_9f008(
    __loc: *mut crate::test_::unittests::heap::memory_reducer_unittest::MockTaskRunner,
) {
    crate::test_::unittests::heap::memory_reducer_unittest::MockTaskRunner::dtor(__loc);
}

#[inline]
pub unsafe fn __destroy_at_BreakPoint(__loc: *mut BreakHandler_BreakPoint) { BreakHandler_BreakPoint::dtor(__loc); }

#[inline]
pub unsafe fn __destroy_at_BreakpointValues(__loc: *mut CollectValuesBreakHandler_BreakpointValues) {
    CollectValuesBreakHandler_BreakpointValues::dtor(__loc);
}

#[inline]
pub unsafe fn __destroy_at_CompileResolver(__loc: *mut CompileResolver) {
    ((**(__loc as *const *const CompileResolver_vtable)).destroy)(__loc);
}

#[inline]
pub unsafe fn __destroy_at_DebugSideTableEntry(__loc: *mut DebugSideTableEntry) { DebugSideTableEntry::dtor(__loc); }

#[inline]
pub unsafe fn __destroy_at_JumpTablePatcher(__loc: *mut JumpTablePatcher) {
    ((**(__loc as *const *const JumpTablePatcher_vtable)).destroy)(__loc);
}

#[inline]
pub unsafe fn __destroy_at_JumpTableRunner(__loc: *mut JumpTableRunner) {
    ((**(__loc as *const *const JumpTableRunner_vtable)).destroy)(__loc);
}

#[inline]
pub unsafe fn __Cr___destroy_at_MockTaskRunner_MockTaskRunner_ptr_58_ebf23(__loc: *mut MockPlatform_MockTaskRunner) {
    MockPlatform_MockTaskRunner::dtor(__loc);
}

#[inline]
pub unsafe fn __Cr___destroy_at_MockTaskRunner_MockTaskRunner_ptr_58_3c3d3(
    __loc: *mut crate::test_::unittests::wasm::streaming_compilation_unittest::MockPlatform_MockTaskRunner,
) {
    crate::test_::unittests::wasm::streaming_compilation_unittest::MockPlatform_MockTaskRunner::dtor(__loc);
}

#[inline]
pub unsafe fn __Cr___destroy_at_TestResolver_TestResolver_ptr_58_938c4(
    __loc: *mut crate::test_::unittests::wasm::streaming_compilation_unittest::TestResolver,
) {
    ((**(__loc as *const *const TestResolver_vtable)).destroy)(__loc);
}

#[inline]
pub unsafe fn __Cr___destroy_at_TestResolver_TestResolver_ptr_58_32757(__loc: *mut TestResolver) {
    ((**(__loc as *const *const crate::test_::unittests::wasm::compilation_cache_unittest::TestResolver_vtable))
        .destroy)(__loc);
}

#[inline]
pub unsafe fn __destroy_at_EmptyResolver(__loc: *mut EmptyResolver) {
    ((**(__loc as *const *const EmptyResolver_vtable)).destroy)(__loc);
}

#[inline]
pub unsafe fn __destroy_at_MetricsRecorder(__loc: *mut MetricsRecorder) {
    ((**(__loc as *const *const MetricsRecorder_vtable)).destroy)(__loc);
}

#[inline]
pub unsafe fn __Cr___destroy_at_TestResolver_TestResolver_ptr_58_c89f9(__loc: *mut WasmCompileHelper_TestResolver) {
    ((**(__loc as *const *const WasmCompileHelper_TestResolver_vtable)).destroy)(__loc);
}

#[inline]
pub unsafe fn __destroy_at_FunctionType(__loc: *mut FunctionType) { FunctionType::dtor(__loc); }

#[inline]
pub unsafe fn __destroy_at_Module(__loc: *mut crate::test_::unittests::wasm::type_canonicalization_fuzztest::Module) {
    crate::test_::unittests::wasm::type_canonicalization_fuzztest::Module::dtor(__loc);
}

#[inline]
pub unsafe fn __destroy_at_RecursionGroup(__loc: *mut RecursionGroup) { RecursionGroup::dtor(__loc); }

#[inline]
pub unsafe fn __destroy_at_StructType(__loc: *mut StructType) { StructType::dtor(__loc); }

#[inline]
pub unsafe fn __destroy_at_SubType(__loc: *mut SubType) { SubType::dtor(__loc); }

#[inline]
pub unsafe fn __destroy_at_ThreadWithNewIsolate(__loc: *mut ThreadWithNewIsolate) {
    ((**(__loc as *const *const ThreadWithNewIsolate_vtable)).destroy)(__loc);
}

#[inline]
pub unsafe fn destroy_at_unique_ptr_i32(__loc: *mut unique_ptr_i32) { __Cr___destroy_at_T_58_66fe3::<i32>(__loc); }

#[inline]
pub unsafe fn destroy_at_4276(__loc: *mut variant_00fe) { __destroy_at_e3c5(__loc); }
