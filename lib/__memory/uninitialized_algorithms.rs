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

use crate::copies::lib::__memory::destroy::__allocator_destroy_b468;
use crate::lib::__algorithm::copy::{
    __Cr_copy_T_T_T_128_2080f, __Cr_copy_T_T_T_128_8e2cf, __Cr_copy_T_T_T_128_8e529, __Cr_copy_T_T_T_128_a1e0f,
    __Cr_copy_T_T_T_128_ab743, __Cr_copy_T_T_T_128_abaf9,
};
use crate::lib::__algorithm::in_out_result::__in_out_result;
use crate::lib::__algorithm::unwrap_iter::{__Cr___rewrap_iter_T_T_75_3dc93, __Cr___unwrap_iter_T_62_5a597};
use crate::lib::__algorithm::unwrap_range::{
    __Cr___unwrap_range_T_T_35_4158b, __Cr___unwrap_range_T_T_35_8a49b, __Cr___unwrap_range_T_T_35_8c377,
};
use crate::lib::__hash_table::{__Cr_op_ne_T_T_abc4b, __hash_const_iterator, __hash_node};
use crate::lib::__iterator::wrap_iter::{__Cr_op_eq_T_T_1f82b, __wrap_iter};
use crate::lib::__memory::allocation_guard::__allocation_guard;
use crate::lib::__memory::allocator::{
    allocator, allocator_419f, allocator_pair_const_UseCounterFeature_i32, allocator_pair_const_i32_i32,
    allocator_pair_const_i8_ptr_const_i8_ptr, allocator_pair_const_i8_ptr_i32, allocator_pair_f64_usize,
    allocator_pair_u32_f64, allocator_pair_u32_u32, allocator_pair_usize_const_i8_ptr,
    allocator_pair_vector_i32_vector_i32, allocator_string_view, allocator_tuple_string,
};
use crate::lib::__memory::allocator_traits::allocator_traits;
use crate::lib::__memory::shared_ptr::shared_ptr;
use crate::lib::__memory::unique_ptr::__Cr_unique_ptr_Task_abff1;
use crate::lib::__optional::optional::__Cr_optional_695cf;
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__utility::exception_guard::{__Cr___make_exception_guard_T_135_366b1, __exception_guard_noexceptions};
use crate::lib::__utility::pair::{
    pair, pair_const_string_const_string, pair_const_string_usize, pair_const_string_view_i32,
    pair_span_const_u8_member, pair_span_const_u8_span_const_u8, pair_string_view_string_view,
};
use crate::lib::__vector::vector::{
    __Cr_vector_a38e9, vector_JsType, vector__ConstructTransaction, vector_i32, vector_string, vector_u16,
};
use crate::lib::list::{__Cr_list_f801f, __list_node, list_ElementOfImplCorpusType, list_i32, list_tuple_i8};
use crate::lib::map::map_i32_i32;
use crate::lib::string::basic_string;
use crate::lib::string_view::basic_string_view;
use crate::lib::third_party::icu::source::common::unicode::locid::Locale;
use crate::lib::third_party::icu::source::common::unicode::unistr::UnicodeString;
use crate::lib::tuple::{__Cr_tuple_39ed7, tuple_array_i32_4};
use crate::src::base::platform::platform::OS_SharedLibraryAddress;
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::{
    container_internal_op_ne_iterator_ref_iterator_ref_2bc3d, container_internal_raw_hash_set_iterator_4711d,
};
#[cfg(feature = "benchmarks")]
use crate::third_party::google_benchmark_chrome::src::include::benchmark::reporter::BenchmarkReporter_Run;
#[cfg(feature = "benchmarks")]
use crate::third_party::google_benchmark_chrome::src::include::benchmark::sysinfo::CPUInfo_CacheInfo;
#[cfg(feature = "benchmarks")]
use crate::third_party::google_benchmark_chrome::src::src::benchmark_api_internal::BenchmarkInstance;
#[cfg(feature = "benchmarks")]
use crate::third_party::google_benchmark_chrome::src::src::benchmark_runner::BenchmarkRunner;
#[cfg(feature = "cctest")]
use crate::test_::cctest::test_api_interceptors::DefineNamedOwnICInterceptorConfig;
#[cfg(feature = "cctest")]
use crate::test_::cctest::test_api_stack_traces::{DynamicScriptCompiledEvent, PersistentScriptData};
#[cfg(feature = "cctest")]
use crate::test_::cctest::test_disasm_regex_helper::RegexParser_SymbolVectorElem;
#[cfg(feature = "debug_helper")]
use crate::tools::debug_helper::get_object_properties::TypedObject;
#[cfg(feature = "redline")]
use crate::experimental::redline::base::json_parser::JsonValue;
#[cfg(feature = "redline")]
use crate::experimental::redline::core_::environment::{BuiltinGlobal, BuiltinType, DiscoveredApi, EnumList, OptionsBag};
#[cfg(feature = "redline")]
use crate::experimental::redline::core_::program::Program;
#[cfg(feature = "redline")]
use crate::experimental::redline::core_::tunable::Tunable;
#[cfg(feature = "redline")]
use crate::experimental::redline::engine::amplifier::{AmplifyStrategyInfo, Rule};
#[cfg(feature = "redline")]
use crate::experimental::redline::engine::fuzzer::Fuzzer_TargetFlagEntry;
#[cfg(feature = "redline")]
use crate::experimental::redline::fast::ast::Node;
#[cfg(feature = "redline")]
use crate::experimental::redline::generators::generator::GenContext;
#[cfg(feature = "redline")]
use crate::experimental::redline::generators::wasm_module::WasmSignature;
#[cfg(feature = "redline")]
use crate::experimental::redline::mutators::explore::{ExploreArg, ExploreProbe};
#[cfg(feature = "redline")]
use crate::experimental::redline::mutators::probing::Hit;
#[cfg(feature = "redline")]
use crate::lib::__memory::allocator::allocator_ProgramPtr;
#[cfg(feature = "redline")]
use crate::lib::__utility::pair::pair_string_JsonValue;
#[cfg(feature = "shell")]
use crate::lib::__utility::pair::{pair_Global_String__Global_Module, pair_const_string_Counter_ptr};
#[cfg(feature = "shell")]
use crate::lib::tuple::tuple_Global_Promise_67ea;
#[cfg(feature = "shell")]
use crate::src::d8::d8::{BundlePart, Realm, TryExecuteBundle_ExecutionItem};
#[cfg(feature = "testing")]
use crate::lib::__filesystem::path::path;
#[cfg(feature = "testing")]
use crate::lib::__memory::allocator::allocator_pair_WasmValue_WasmValue;
#[cfg(feature = "testing")]
use crate::third_party::googletest::src::googletest::include::gtest::gtest::TestProperty;
#[cfg(feature = "testing")]
use crate::third_party::googletest::src::googletest::include::gtest::gtest_matchers::{
    Matcher, Matcher_f37d, Matcher_string_ref,
};
#[cfg(feature = "testing")]
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResult;
#[cfg(feature = "testing")]
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_param_util::ParameterizedTestSuiteInfo_InstantiationInfo;
#[cfg(feature = "testing")]
use crate::third_party::googletest::src::googletest::src::gtest_internal::TraceInfo;
#[cfg(feature = "tests")]
use crate::lib::__memory::destroy::__Cr___allocator_destroy_allocator_Chunk_ref_Chunk_ptr_Chunk_ptr_48_074a9;
#[cfg(feature = "tests")]
use crate::test_::common::collector::Collector_Chunk;
#[cfg(feature = "torque_base")]
use crate::lib::__utility::pair::{pair_GenericCallable_ptr_string, pair_const_string_JsonValue};
#[cfg(feature = "torque_base")]
use crate::src::torque::ast::{
    Annotation, ClassFieldExpression, ConditionalAnnotation, EnumDescription, EnumDescription_Entry, LabelAndTypes,
};
#[cfg(feature = "torque_base")]
use crate::src::torque::cpp_builder::{Function_Parameter, TemplateParameter};
#[cfg(feature = "torque_base")]
use crate::src::torque::earley_parser::ParseResult;
#[cfg(feature = "torque_base")]
use crate::src::torque::global_context::GlobalContext_KytheInlineMetadata;
#[cfg(feature = "torque_base")]
use crate::src::torque::instructions::Instruction;
#[cfg(feature = "torque_base")]
use crate::src::torque::torque_parser::EnumEntry;
#[cfg(feature = "torque_base")]
use crate::src::torque::types::{BitField, LabelDeclaration, Signature, TypeChecker, VisitResult};
#[cfg(feature = "torque_base")]
use crate::src::torque::utils::TorqueMessage;
#[cfg(feature = "unittests")]
use crate::experimental::fuzztests::modules_fuzztest::SourceModuleSpec;
#[cfg(feature = "unittests")]
use crate::include::cppgc::member::BasicMember_const_GCed_a77d;
#[cfg(feature = "unittests")]
use crate::include::cppgc::persistent::BasicPersistent_GCed_240_StrongPersistentPolicy;
#[cfg(feature = "unittests")]
use crate::lib::__memory::allocator::{
    __Cr_allocator_InstantiationInfo_1058b, __Cr_allocator_InstantiationInfo_1c79e,
    __Cr_allocator_InstantiationInfo_2600a, __Cr_allocator_InstantiationInfo_272bc,
    __Cr_allocator_InstantiationInfo_2ca35, __Cr_allocator_InstantiationInfo_43040,
    __Cr_allocator_InstantiationInfo_4a470, __Cr_allocator_InstantiationInfo_4c001,
    __Cr_allocator_InstantiationInfo_4c1fc, __Cr_allocator_InstantiationInfo_4cebd,
    __Cr_allocator_InstantiationInfo_4d724, __Cr_allocator_InstantiationInfo_4e9d8,
    __Cr_allocator_InstantiationInfo_57bc6, __Cr_allocator_InstantiationInfo_60d85,
    __Cr_allocator_InstantiationInfo_6e622, __Cr_allocator_InstantiationInfo_6feea,
    __Cr_allocator_InstantiationInfo_77d43, __Cr_allocator_InstantiationInfo_8782a,
    __Cr_allocator_InstantiationInfo_9bea0, __Cr_allocator_InstantiationInfo_a0773,
    __Cr_allocator_InstantiationInfo_b09ba, __Cr_allocator_InstantiationInfo_b4e96,
    __Cr_allocator_InstantiationInfo_c0681, __Cr_allocator_InstantiationInfo_c19dc,
    __Cr_allocator_InstantiationInfo_c37ff, __Cr_allocator_InstantiationInfo_c462e,
    __Cr_allocator_InstantiationInfo_c6a93, __Cr_allocator_InstantiationInfo_ccda7,
    __Cr_allocator_InstantiationInfo_d04da, __Cr_allocator_InstantiationInfo_d342d,
    __Cr_allocator_InstantiationInfo_e6f6c, __Cr_allocator_InstantiationInfo_e7b66,
    __Cr_allocator_InstantiationInfo_f7089, allocator_375c, allocator_3db1, allocator_75ea, allocator_77ff,
    allocator_AnyInvocable_fn, allocator_DictionaryEntry_string, allocator_Matcher_BasicBlock_ptr_ref,
    allocator_Matcher_Node_ptr_ref, allocator_Matcher_u16_ref, allocator_Matcher_u32_ref, allocator_Matcher_u8_ref,
    allocator_ce71, allocator_optional_ASTNode, allocator_tuple_tuple_CopyableAny,
};
#[cfg(feature = "unittests")]
use crate::lib::__memory::destroy::{
    __Cr___allocator_destroy_T_T_T_48_aa3d3, __allocator_destroy_allocator_InstantiationInfo_ref,
};
#[cfg(feature = "unittests")]
use crate::lib::__optional::optional::__optional_move_base_ASTNode_0;
#[cfg(feature = "unittests")]
use crate::lib::__utility::pair::{pair_3bd7, pair_string_ByteSize};
#[cfg(feature = "unittests")]
use crate::lib::__vector::vector::__Cr_vector_Edge_d92ad;
#[cfg(feature = "unittests")]
use crate::lib::list::{
    list_6dd3, list_98dd, list_CopyableAny, list_c7b7, list_c801, list_db77, list_ff33,
    list_tuple_ElementOfImplCorpusType_u8, list_tuple_string_CopyableAny, list_tuple_u8_ElementOfImplCorpusType,
};
#[cfg(feature = "unittests")]
use crate::lib::third_party::abseil_cpp::absl::functional::any_invocable::AnyInvocable;
#[cfg(feature = "unittests")]
use crate::lib::third_party::abseil_cpp::absl::functional::internal::any_invocable::{CoreImpl_0_void_ce91, Impl};
#[cfg(feature = "unittests")]
use crate::lib::tuple::{
    tuple_1705, tuple_225c, tuple_292b, tuple_4b37, tuple_59c5, tuple_5abf, tuple_5bd2, tuple_7018, tuple_7caf,
    tuple_8356, tuple_8723, tuple_ASTNode_CopyableAny_CopyableAny, tuple_CopyableAny_7dda,
    tuple_CopyableAny_CopyableAny, tuple_CopyableAny_aefe, tuple_ElementOfImplCorpusType_u8, tuple_ParameterType_i32,
    tuple_ValueType_SharedFlag, tuple_ValueType_bool_SharedFlag, tuple_b38f, tuple_bool_bool, tuple_c20e, tuple_ce01,
    tuple_cefd, tuple_const_i8_ptr_i32, tuple_d5eb, tuple_d73d, tuple_f893, tuple_fff1, tuple_i32_TestCaseData,
    tuple_i32_i32_tuple_i32, tuple_i32_i32_vector_u8, tuple_i32_i32_vector_u8_bool, tuple_list_i32_list_i32,
    tuple_string_CopyableAny, tuple_string_string, tuple_u8_ElementOfImplCorpusType, tuple_vector_i32_i32,
};
#[cfg(feature = "unittests")]
use crate::lib::variant::{
    variant_00fe, variant_CopyableAny_dc04, variant_CopyableAny_f486, variant_d3fa, variant_e1d0, variant_ede0,
};
#[cfg(feature = "unittests")]
use crate::src::compiler::turboshaft::assembler::EmitProjectionReducer_a72d;
#[cfg(feature = "unittests")]
use crate::test_::unittests::base::small_vector_unittest::NonTrivial_i32;
#[cfg(feature = "unittests")]
use crate::test_::unittests::base::utils::random_number_generator_unittest::RandomNumberGeneratorTest;
#[cfg(feature = "unittests")]
use crate::test_::unittests::compiler::backend::turboshaft_instruction_selector_unittest::{
    TurboshaftInstructionSelectorAddSub128Test, TurboshaftInstructionSelectorBranchIfOverflowTest,
    TurboshaftInstructionSelectorChangeInt32ToInt64Test, TurboshaftInstructionSelectorChangeUint32ToUint64Test,
    TurboshaftInstructionSelectorElidedChangeUint32ToUint64Test, TurboshaftInstructionSelectorMemoryAccessTest,
    TurboshaftInstructionSelectorSIMDArchShuffleTest, TurboshaftInstructionSelectorSIMDShuffleWithZeroInputTest,
    TurboshaftInstructionSelectorSIMDSwizzleConstantTest, TurboshaftInstructionSelectorTestWithParam_MachineType,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::compiler::common_operator_unittest::{CommonSharedOperatorTest, SharedOperator};
#[cfg(feature = "unittests")]
use crate::test_::unittests::compiler::js_operator_unittest::JSSharedOperatorTest;
#[cfg(feature = "unittests")]
use crate::test_::unittests::compiler::machine_operator_unittest::{MachineLoadOperatorTest, MachineStoreOperatorTest};
#[cfg(feature = "unittests")]
use crate::test_::unittests::compiler::regalloc::register_allocator_unittest::SlotConstraintTest;
#[cfg(feature = "unittests")]
use crate::test_::unittests::compiler::simplified_operator_unittest::{
    PureOperator, SimplifiedElementAccessOperatorTest, SimplifiedPureOperatorTest,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::compiler::turboshaft::loop_unrolling_analyzer_unittest::{
    BoundedLoop, BoundedPartialLoop, LoopUnrollingAnalyzerPartialUnrollTest, LoopUnrollingAnalyzerSmallLoopTest,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::compiler::x64::turboshaft_instruction_selector_x64_unittest::{
    AddOrSub128, ArchShuffle, BinaryOperation, LoadWithToInt64Extension, MachInst2, MemoryAccess, OverflowBinopOp,
    ShuffleWithZeroInput, SwizzleConstants,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::lib::list::list_24c3;
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::lib::variant::{variant_09ab, variant_1f78};
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest_matchers::{
    Matcher_TryAbortResult_ref, Matcher_i32_ref,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::execution::microtask_queue_unittest::{MicrotaskQueueTest, MicrotaskQueueTestConfig};
#[cfg(feature = "unittests")]
use crate::test_::unittests::flags::flag_definitions_unittest::{ExperimentalFlagImplicationTest, FlagAndName};
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc::free_list_unittest::Block;
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc::persistent_family_unittest::GCed;
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc_js::unified_heap_snapshot_unittest::EphemeronKey;
#[cfg(feature = "unittests")]
use crate::test_::unittests::interpreter::bytecode_generator_unittest::{BytecodeGeneratorTest, GoldenCase};
#[cfg(feature = "unittests")]
use crate::test_::unittests::interpreter::source_positions_unittest::{SourcePositionTest, TestCaseData};
#[cfg(feature = "unittests")]
use crate::test_::unittests::profiler::heap_snapshot_scopes_unittest::{SnapshotSourceScopeData, VariableDefinition};
#[cfg(feature = "unittests")]
use crate::test_::unittests::sandbox::bytecode_verifier_unittest::BytecodeVerifierForbiddenRuntimeFunctionTest;
#[cfg(feature = "unittests")]
use crate::test_::unittests::wasm::function_body_decoder_unittest::{
    FunctionBodyDecoderTestAtomicInvalid, FunctionBodyDecoderTestAtomicInvalidPacked,
    FunctionBodyDecoderTestAtomicRMWInvalid, FunctionBodyDecoderTestOnBothMemoryTypes, FunctionBodyDecoderTestTable64,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::wasm::liftoff_inspection_unittest::DebugSideTableEntry;
#[cfg(feature = "unittests")]
use crate::test_::unittests::wasm::memory_protection_unittest::ParameterizedMemoryProtectionTestWithSignalHandling;
#[cfg(feature = "unittests")]
use crate::test_::unittests::wasm::trap_handler_native_unittest::{TrapHandlerStyle, TrapHandlerTest};
#[cfg(feature = "unittests")]
use crate::test_::unittests::wasm::type_canonicalization_fuzztest::{RecursionGroup, SubType};
#[cfg(feature = "unittests")]
use crate::test_::unittests::wasm::wasm_breakpoints_unittest::{
    BreakHandler_BreakPoint, CollectValuesBreakHandler_BreakpointValues,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::wasm::wasm_usecounters::{CompileType, WasmUseCounterTest};
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::any::CopyableAny;
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::domains::in_grammar_impl::ASTNode;
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::domains::regexp_dfa::{
    RegexpDFA_State, RegexpDFA_State_StateTransition,
};
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::io::FilePathAndData;
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::runtime::FuzzTestFuzzerImpl_Input;
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::serialization::IRObject;
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::table_of_recent_compares::DictionaryEntry;
#[cfg(feature = "unittests")]
use crate::third_party::inspector_protocol::crdtp::cbor_test::{
    EncodeDecodeBinaryTest_ErrorCases_Test_TestBody_TestCase,
    EncodeDecodeInt32Test_DecodeErrorCases_Test_TestBody_TestCase,
    EncodeDecodeString16Test_ErrorCases_Test_TestBody_TestCase,
    EncodeDecodeString8Test_ErrorCases_Test_TestBody_TestCase,
};
#[cfg(feature = "unittests")]
use crate::third_party::re2::src::re2::parse::Frame;
#[cfg(feature = "unittests")]
use crate::third_party::re2::src::re2::prefilter_tree::PrefilterTree_Entry;
#[cfg(feature = "v8")]
use crate::include::cppgc::cross_thread_persistent::BasicCrossThreadPersistent;
#[cfg(feature = "v8")]
use crate::include::cppgc::heap_statistics::{HeapStatistics_PageStatistics, HeapStatistics_SpaceStatistics};
#[cfg(feature = "v8")]
use crate::include::cppgc::internal::pointer_policies::{
    StrongCrossThreadPersistentPolicy, StrongPersistentPolicy, WeakCrossThreadPersistentPolicy, WeakPersistentPolicy,
};
#[cfg(feature = "v8")]
use crate::include::cppgc::persistent::BasicPersistent;
#[cfg(feature = "v8")]
use crate::include::v8_array_buffer::{ArrayBuffer, BackingStore, SharedArrayBuffer};
#[cfg(feature = "v8")]
use crate::include::v8_context::Context;
#[cfg(feature = "v8")]
use crate::include::v8_inspector::V8StackTraceId;
#[cfg(feature = "v8")]
use crate::include::v8_persistent_handle::Global;
#[cfg(feature = "v8")]
use crate::include::v8_profiler::CpuProfileDeoptInfo;
#[cfg(feature = "v8")]
use crate::include::v8_script::Module;
#[cfg(feature = "v8")]
use crate::include::v8_traced_handle::TracedReference;
#[cfg(feature = "v8")]
use crate::include::v8_wasm::{CompiledWasmModule, WasmModuleObject};
#[cfg(feature = "v8")]
use crate::lib::__memory::allocator::{
    allocator_1ee2, allocator_772a, allocator_Local, allocator_pair_i32_String16, allocator_shared_ptr_Global_Value,
    allocator_ssub_match,
};
#[cfg(feature = "v8")]
use crate::lib::__memory::destroy::{
    __Cr___allocator_destroy_T_T_T_48_48745, __Cr___allocator_destroy_T_T_T_48_f5db3,
    __Cr___allocator_destroy_allocator_Chunk_ref_Chunk_ptr_Chunk_ptr_48_7352f,
    __allocator_destroy_allocator_JsonContinuation_ref,
};
#[cfg(feature = "v8")]
use crate::lib::__memory::unique_ptr::unique_ptr_DictionaryValue;
#[cfg(feature = "v8")]
use crate::lib::__thread::thread::thread;
#[cfg(feature = "v8")]
use crate::lib::__utility::pair::{
    __Cr_pair_fn_void_ptr_77475, pair_1640, pair_Global_Context_const_i8_ptr, pair_u32_CallTargetVector,
};
#[cfg(feature = "v8")]
use crate::lib::__vector::vector::vector_ValueType;
#[cfg(feature = "v8")]
use crate::lib::regex::{__state_i8, sub_match};
#[cfg(feature = "v8")]
use crate::lib::tuple::{tuple_ValueNode_ptr_i32, tuple_const_i8_ptr_0dbc, tuple_const_i8_ptr_601b};
#[cfg(feature = "v8")]
use crate::lib::unordered_map::unordered_map_9342;
#[cfg(feature = "v8")]
use crate::lib::variant::{variant_ExitCodeT_SignalT, variant_i8_ElementOfImplCorpusType};
#[cfg(feature = "v8")]
use crate::src::base::unique_array::UniqueArray;
#[cfg(feature = "v8")]
use crate::src::base::vector::base_Vector_d161b;
#[cfg(feature = "v8")]
use crate::src::codegen::code_comments::CodeCommentEntry;
#[cfg(feature = "v8")]
use crate::src::codegen::compiler::DeferredFinalizationJobData;
#[cfg(feature = "v8")]
use crate::src::codegen::machine_type::MachineType;
#[cfg(feature = "v8")]
use crate::src::compiler::compilation_dependencies::CompilationDependency;
#[cfg(feature = "v8")]
use crate::src::compiler::heap_refs::MapRef;
#[cfg(feature = "v8")]
use crate::src::compiler::schedule::BasicBlock;
#[cfg(feature = "v8")]
use crate::src::compiler::simplified_operator::ElementAccess;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::branch_elimination_reducer::BranchEliminationReducer_KnownCondition;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::index::{Any, FloatWithBits, OpIndex, V, WordWithBits};
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::layered_hash_map::LayeredHashMap_Entry;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::operations::PhiOp;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::snapshot_table::SnapshotTable_Snapshot;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::value_numbering_reducer::ValueNumberingReducer_Entry;
#[cfg(feature = "v8")]
use crate::src::debug::debug_coverage::{CoverageFunction, CoverageScript};
#[cfg(feature = "v8")]
use crate::src::debug::debug_evaluate::DebugEvaluate_ContextBuilder_ContextChainElement;
#[cfg(feature = "v8")]
use crate::src::debug::debug_interface::Script;
#[cfg(feature = "v8")]
use crate::src::diagnostics::objects_printer::StackTraceDebugDetails;
#[cfg(feature = "v8")]
use crate::src::execution::microtask_queue::MicrotaskQueue;
#[cfg(feature = "v8")]
use crate::src::handles::handles::{DirectHandleUnchecked, Handle};
#[cfg(feature = "v8")]
use crate::src::heap::base::worklist::Worklist_Local;
#[cfg(feature = "v8")]
use crate::src::heap::cppgc_internal::sweeper::SweepingState_SweptPageState;
#[cfg(feature = "v8")]
use crate::src::heap::marking_worklist::ContextWorklistPair;
#[cfg(feature = "v8")]
use crate::src::heap::memory_pool::{MemoryPool_PooledVirtualMemory, PooledPage};
#[cfg(feature = "v8")]
use crate::src::heap::safepoint::PerClientSafepointData;
#[cfg(feature = "v8")]
use crate::src::inspector::string_16::String16;
#[cfg(feature = "v8")]
use crate::src::inspector::v8_debugger_agent_impl::DisassemblyChunk;
#[cfg(feature = "v8")]
use crate::src::inspector::v8_profiler_agent_impl::V8ProfilerAgentImpl_ProfileDescriptor;
#[cfg(feature = "v8")]
use crate::src::inspector::v8_stack_trace_impl::StackFrame;
#[cfg(feature = "v8")]
use crate::src::inspector::value_mirror::{EntryMirror, InternalPropertyMirror, PrivatePropertyMirror, PropertyMirror};
#[cfg(feature = "v8")]
use crate::src::json::json_parser::JsonParser_JsonContinuation;
#[cfg(feature = "v8")]
use crate::src::libplatform::default_foreground_task_runner::DefaultForegroundTaskRunner_DelayedEntry;
#[cfg(feature = "v8")]
use crate::src::maglev::hamt::HAMT;
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_ir::{Field, PropertyKey, ValueNode};
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_kna_map::{
    KnaMap_TreeNodeBase, KnaMap_ValueNode_ptr_ValueNode_ptr, maglev_KnaMap_LeafNode_9747f, maglev_KnaMap_LeafNode_cfed5,
};
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_known_node_aspects::{KnownNodeAspects_AvailableExpression, NodeInfo};
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_pre_regalloc_codegen_processors::LiveRangeAndNextUseProcessor_LoopUsedNodes;
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_range::Range;
#[cfg(feature = "v8")]
use crate::src::maglev::turbolev_escape_analysis::ObjectField;
#[cfg(feature = "v8")]
use crate::src::objects::bigint::BigInt;
#[cfg(feature = "v8")]
use crate::src::objects::heap_number::HeapNumber;
#[cfg(feature = "v8")]
use crate::src::objects::heap_object::HeapObject;
#[cfg(feature = "v8")]
use crate::src::objects::instance_type::InstanceType;
#[cfg(feature = "v8")]
use crate::src::objects::js_date_time_format::{PatternData, PatternItem, PatternMap};
#[cfg(feature = "v8")]
use crate::src::objects::js_duration_format::Part;
#[cfg(feature = "v8")]
use crate::src::objects::js_generator::JSGeneratorObject;
#[cfg(feature = "v8")]
use crate::src::objects::map::Map;
#[cfg(feature = "v8")]
use crate::src::objects::objects::Object;
#[cfg(feature = "v8")]
use crate::src::objects::oddball::Boolean;
#[cfg(feature = "v8")]
use crate::src::objects::smi::Smi;
#[cfg(feature = "v8")]
use crate::src::objects::string::{InternalizedString, String_};
#[cfg(feature = "v8")]
use crate::src::objects::tagged::{Tagged_HeapObject, internal_Tagged_c3d49};
#[cfg(feature = "v8")]
use crate::src::objects::union::{JSAny, Union_Smi_HeapNumber_Undefined};
#[cfg(feature = "v8")]
use crate::src::parsing::scanner_character_streams::{ChunkedStream_Chunk, Utf8ExternalStreamingStream_Chunk};
#[cfg(feature = "v8")]
use crate::src::runtime::runtime::Runtime_FunctionId;
#[cfg(feature = "v8")]
use crate::src::utils::allocation::VirtualMemory;
#[cfg(feature = "v8")]
use crate::src::wasm::baseline::liftoff_compiler::DebugSideTableBuilder_EntryBuilder;
#[cfg(feature = "v8")]
use crate::src::wasm::constant_expression_interface::ConstantExpressionInterface_Value;
#[cfg(feature = "v8")]
use crate::src::wasm::decoder::{Decoder_FullValidationTag, Decoder_NoValidationTag};
#[cfg(feature = "v8")]
use crate::src::wasm::function_body_decoder_impl::WasmDecoder_DecodeLocals_DecodedLocalEntry;
#[cfg(feature = "v8")]
use crate::src::wasm::function_compiler::WasmCompilationResult;
#[cfg(feature = "v8")]
use crate::src::wasm::fuzzing::random_module_generation::ExportData;
#[cfg(feature = "v8")]
use crate::src::wasm::turboshaft_graph_interface::Value;
#[cfg(feature = "v8")]
use crate::src::wasm::value_type::ValueType;
#[cfg(feature = "v8")]
use crate::src::wasm::wasm_code_manager::UnpublishedWasmCode;
#[cfg(feature = "v8")]
use crate::src::wasm::wasm_debug::{DebugInfoImpl_CachedDebuggingCode, DebugSideTable_Entry};
#[cfg(feature = "v8")]
use crate::src::wasm::wasm_engine::WeakScriptHandle;
#[cfg(feature = "v8")]
use crate::src::wasm::wasm_module::{AdaptiveMap, AddressType, WireBytesRef};
#[cfg(feature = "v8")]
use crate::src::wasm::wasm_objects::WasmFuncRef;
#[cfg(feature = "v8")]
use crate::src::wasm::wasm_serialization::DeserializationUnit;
#[cfg(feature = "v8")]
use crate::src::wasm::wasm_value::WasmValue;
#[cfg(feature = "v8")]
use crate::third_party::abseil_cpp::absl::container::flat_hash_set::FlatHashSetPolicy;
#[cfg(feature = "v8")]
use crate::third_party::google_benchmark_chrome::src::include::benchmark::statistics::Statistics;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __always_false {
    pub _empty: u8,
}

impl __always_false {
    #[inline]
    pub unsafe fn call<T: Copy>(self, p1: *mut *mut T) -> bool { false }
}

// uninitialized_copy

#[inline]
pub unsafe fn __Cr___uninitialized_copy_T_T_T___always_false_58_9bd65<_ValueType: Copy>(
    mut __ifirst: *mut _ValueType,
    __ilast: *mut _ValueType,
    mut __ofirst: *mut _ValueType,
    __stop_copying: __always_false,
) -> __in_out_result<*mut _ValueType, *mut _ValueType> {
    let mut idx = __ofirst;
    let mut guard =
        rt::room::<__exception_guard_noexceptions<__uninitialized_copy_Lambda<_ValueType, *mut _ValueType>>>();
    __Cr___make_exception_guard_T_135_366b1::<__uninitialized_copy_Lambda<_ValueType, *mut _ValueType>>(
        &raw mut guard,
        __uninitialized_copy_Lambda::<_ValueType, *mut _ValueType> {
            __ofirst: &raw mut __ofirst,
            __idx: &raw mut idx,
            _of: std::marker::PhantomData,
        },
    );
    while __ifirst != __ilast && !__stop_copying.call::<_ValueType>(&raw mut idx) {
        rt::new_at(idx, *__ifirst);
        __ifirst = __ifirst.add(1);
        idx = idx.add(1);
    }
    __exception_guard_noexceptions::<__uninitialized_copy_Lambda<_ValueType, *mut _ValueType>>::__complete(
        &raw mut guard,
    );
    __in_out_result::<*mut _ValueType, *mut _ValueType> { __in_: __ifirst, __out_: idx }
}

#[inline]
pub unsafe fn __Cr___uninitialized_copy_T_T_T___always_false_58_3dfff<_ValueType: Copy>(
    mut __ifirst: __wrap_iter<*const _ValueType>,
    __ilast: __wrap_iter<*const _ValueType>,
    mut __ofirst: *mut _ValueType,
    __stop_copying: __always_false,
) -> __in_out_result<__wrap_iter<*const _ValueType>, *mut _ValueType> {
    let mut idx = __ofirst;
    let mut guard = rt::room::<
        __exception_guard_noexceptions<__uninitialized_copy_Lambda<_ValueType, __wrap_iter<*const _ValueType>>>,
    >();
    __Cr___make_exception_guard_T_135_366b1::<__uninitialized_copy_Lambda<_ValueType, __wrap_iter<*const _ValueType>>>(
        &raw mut guard,
        __uninitialized_copy_Lambda::<_ValueType, __wrap_iter<*const _ValueType>> {
            __ofirst: &raw mut __ofirst,
            __idx: &raw mut idx,
            _of: std::marker::PhantomData,
        },
    );
    while !__Cr_op_eq_T_T_1f82b::<_ValueType>(__ifirst, __ilast) && !__stop_copying.call::<_ValueType>(&raw mut idx) {
        rt::new_at(idx, *__ifirst.op_deref());
        __wrap_iter::<*const _ValueType>::__Cr_op_inc_9f5ff(&raw mut __ifirst);
        idx = idx.add(1);
    }
    __exception_guard_noexceptions::<__uninitialized_copy_Lambda<_ValueType, __wrap_iter<*const _ValueType>>>::__complete(&raw mut guard);
    __in_out_result::<__wrap_iter<*const _ValueType>, *mut _ValueType> { __in_: __ifirst, __out_: idx }
}

#[inline]
pub unsafe fn __Cr___uninitialized_copy_T_T_T___always_false_58_77c3b<_ValueType: Copy>(
    mut __ifirst: *const _ValueType,
    __ilast: *const _ValueType,
    mut __ofirst: *mut _ValueType,
    __stop_copying: __always_false,
) -> __in_out_result<*const _ValueType, *mut _ValueType> {
    let mut idx = __ofirst;
    let mut guard =
        rt::room::<__exception_guard_noexceptions<__uninitialized_copy_Lambda<_ValueType, *const _ValueType>>>();
    __Cr___make_exception_guard_T_135_366b1::<__uninitialized_copy_Lambda<_ValueType, *const _ValueType>>(
        &raw mut guard,
        __uninitialized_copy_Lambda::<_ValueType, *const _ValueType> {
            __ofirst: &raw mut __ofirst,
            __idx: &raw mut idx,
            _of: std::marker::PhantomData,
        },
    );
    while __ifirst != __ilast && !__stop_copying.call::<_ValueType>(&raw mut idx) {
        rt::new_at(idx, *__ifirst);
        __ifirst = __ifirst.add(1);
        idx = idx.add(1);
    }
    __exception_guard_noexceptions::<__uninitialized_copy_Lambda<_ValueType, *const _ValueType>>::__complete(
        &raw mut guard,
    );
    __in_out_result::<*const _ValueType, *mut _ValueType> { __in_: __ifirst, __out_: idx }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __uninitialized_copy_Lambda<_ValueType, _InputIterator> {
    pub __ofirst: *mut *mut _ValueType,
    pub __idx: *mut *mut _ValueType,
    pub _of: std::marker::PhantomData<_InputIterator>,
}

#[cfg(feature = "unittests")]
pub type __uninitialized_copy_NonTrivial_i32_53ae_Lambda =
    __uninitialized_copy_Lambda<NonTrivial_i32, __wrap_iter<*const NonTrivial_i32>>;

#[cfg(feature = "v8")]
pub type __uninitialized_copy_ValueType_94ba_Lambda =
    __uninitialized_copy_Lambda<ValueType, __wrap_iter<*const ValueType>>;

#[cfg(feature = "v8")]
pub type __uninitialized_copy_Value_0ec6_Lambda = __uninitialized_copy_Lambda<Value, __wrap_iter<*const Value>>;

#[cfg(feature = "v8")]
pub type __uninitialized_copy_Value_755b_Lambda = __uninitialized_copy_Lambda<
    ConstantExpressionInterface_Value,
    __wrap_iter<*const ConstantExpressionInterface_Value>,
>;

#[cfg(feature = "v8")]
pub type __uninitialized_copy_OpIndex_705d_Lambda = __uninitialized_copy_Lambda<OpIndex, __wrap_iter<*const OpIndex>>;

pub type __uninitialized_copy_i32_6b19_Lambda = __uninitialized_copy_Lambda<i32, __wrap_iter<*const i32>>;

pub unsafe fn __Cr_uninitialized_copy_T_T_T_71_3a0d7<T: Copy>(
    __ifirst: *const T,
    __ilast: *const T,
    __ofirst: *mut T,
) -> *mut T {
    let result = __Cr___uninitialized_copy_T_T_T___always_false_58_77c3b::<T>(
        __ifirst,
        __ilast,
        __ofirst,
        rt::zeroed!(__always_false),
    );
    result.__out_
}

pub unsafe fn __Cr_uninitialized_copy_T_T_T_71_e50c7<T: Copy>(
    __ifirst: *mut T,
    __ilast: *mut T,
    __ofirst: *mut T,
) -> *mut T {
    let result = __Cr___uninitialized_copy_T_T_T___always_false_58_9bd65::<T>(
        __ifirst,
        __ilast,
        __ofirst,
        rt::zeroed!(__always_false),
    );
    result.__out_
}

pub unsafe fn __Cr_uninitialized_copy_T_T_T_71_1a273<T: Copy>(
    __ifirst: __wrap_iter<*const T>,
    __ilast: __wrap_iter<*const T>,
    __ofirst: *mut T,
) -> *mut T {
    let result = __Cr___uninitialized_copy_T_T_T___always_false_58_3dfff::<T>(
        __ifirst,
        __ilast,
        __ofirst,
        rt::zeroed!(__always_false),
    );
    result.__out_
}

// uninitialized_fill

#[inline]
pub unsafe fn __uninitialized_fill<_ValueType: Copy>(
    mut __first: *mut _ValueType,
    __last: *mut _ValueType,
    __x: *const _ValueType,
) -> *mut _ValueType {
    let mut idx = __first;
    let mut guard = rt::room::<__exception_guard_noexceptions<__uninitialized_fill_Lambda<_ValueType>>>();
    __Cr___make_exception_guard_T_135_366b1::<__uninitialized_fill_Lambda<_ValueType>>(
        &raw mut guard,
        __uninitialized_fill_Lambda::<_ValueType> { __first: &raw mut __first, __idx: &raw mut idx },
    );
    while idx != __last {
        rt::new_at(idx, *__x);
        idx = idx.add(1);
    }
    __exception_guard_noexceptions::<__uninitialized_fill_Lambda<_ValueType>>::__complete(&raw mut guard);
    idx
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __uninitialized_fill_Lambda<_ValueType> {
    pub __first: *mut *mut _ValueType,
    pub __idx: *mut *mut _ValueType,
}

#[inline]
pub unsafe fn uninitialized_fill<_Tp: Copy>(__first: *mut _Tp, __last: *mut _Tp, __x: *const _Tp) {
    __uninitialized_fill::<_Tp>(__first, __last, __x);
}

// uninitialized_fill_n

#[inline]
pub unsafe fn __uninitialized_fill_n_usize<_ValueType: Copy>(
    mut __first: *mut _ValueType,
    mut __n: usize,
    __x: *const _ValueType,
) -> *mut _ValueType {
    let mut idx = __first;
    let mut guard = rt::room::<__exception_guard_noexceptions<__uninitialized_fill_n_Lambda<_ValueType, usize>>>();
    __Cr___make_exception_guard_T_135_366b1::<__uninitialized_fill_n_Lambda<_ValueType, usize>>(
        &raw mut guard,
        __uninitialized_fill_n_Lambda::<_ValueType, usize> {
            __first: &raw mut __first,
            __idx: &raw mut idx,
            _of: std::marker::PhantomData,
        },
    );
    while __n > 0 {
        rt::new_at(idx, *__x);
        idx = idx.add(1);
        __n -= 1;
    }
    __exception_guard_noexceptions::<__uninitialized_fill_n_Lambda<_ValueType, usize>>::__complete(&raw mut guard);
    idx
}

#[inline]
pub unsafe fn __uninitialized_fill_n<_ValueType: Copy>(
    mut __first: *mut _ValueType,
    mut __n: i32,
    __x: *const _ValueType,
) -> *mut _ValueType {
    let mut idx = __first;
    let mut guard = rt::room::<__exception_guard_noexceptions<__uninitialized_fill_n_Lambda<_ValueType, i32>>>();
    __Cr___make_exception_guard_T_135_366b1::<__uninitialized_fill_n_Lambda<_ValueType, i32>>(
        &raw mut guard,
        __uninitialized_fill_n_Lambda::<_ValueType, i32> {
            __first: &raw mut __first,
            __idx: &raw mut idx,
            _of: std::marker::PhantomData,
        },
    );
    while __n > 0 {
        rt::new_at(idx, *__x);
        idx = idx.add(1);
        __n -= 1;
    }
    __exception_guard_noexceptions::<__uninitialized_fill_n_Lambda<_ValueType, i32>>::__complete(&raw mut guard);
    idx
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __uninitialized_fill_n_Lambda<_ValueType, _Size> {
    pub __first: *mut *mut _ValueType,
    pub __idx: *mut *mut _ValueType,
    pub _of: std::marker::PhantomData<_Size>,
}

#[inline]
pub unsafe fn uninitialized_fill_n_usize<_Tp: Copy>(__first: *mut _Tp, __n: usize, __x: *const _Tp) -> *mut _Tp {
    __uninitialized_fill_n_usize::<_Tp>(__first, __n, __x)
}

#[inline]
pub unsafe fn uninitialized_fill_n<_Tp: Copy>(__first: *mut _Tp, __n: i32, __x: *const _Tp) -> *mut _Tp {
    __uninitialized_fill_n::<_Tp>(__first, __n, __x)
}

#[inline]
pub unsafe fn __deref_move<_Iter: Copy>(__it: _Iter) -> _Iter { __it }

// uninitialized_default_construct

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __uninitialized_default_construct<T: Copy>(
    mut __first: *mut WasmDecoder_DecodeLocals_DecodedLocalEntry<T>,
    __last: *mut WasmDecoder_DecodeLocals_DecodedLocalEntry<T>,
) -> *mut WasmDecoder_DecodeLocals_DecodedLocalEntry<T> {
    let mut idx = __first;
    let mut guard = rt::room::<
        __exception_guard_noexceptions<
            __uninitialized_default_construct_Lambda<WasmDecoder_DecodeLocals_DecodedLocalEntry<T>>,
        >,
    >();
    __Cr___make_exception_guard_T_135_366b1::<
        __uninitialized_default_construct_Lambda<WasmDecoder_DecodeLocals_DecodedLocalEntry<T>>,
    >(
        &raw mut guard,
        __uninitialized_default_construct_Lambda::<WasmDecoder_DecodeLocals_DecodedLocalEntry<T>> {
            __first: &raw mut __first,
            __idx: &raw mut idx,
        },
    );
    while idx != __last {
        rt::new_at(idx, WasmDecoder_DecodeLocals_DecodedLocalEntry::<T>::new());
        idx = idx.add(1);
    }
    __exception_guard_noexceptions::<
        __uninitialized_default_construct_Lambda<WasmDecoder_DecodeLocals_DecodedLocalEntry<T>>,
    >::__complete(&raw mut guard);
    idx
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __uninitialized_default_construct_Lambda<_ValueType> {
    pub __first: *mut *mut _ValueType,
    pub __idx: *mut *mut _ValueType,
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn uninitialized_default_construct<T: Copy>(
    __first: *mut WasmDecoder_DecodeLocals_DecodedLocalEntry<T>,
    __last: *mut WasmDecoder_DecodeLocals_DecodedLocalEntry<T>,
) {
    __uninitialized_default_construct::<T>(__first, __last);
}

// uninitialized_value_construct_n

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr___uninitialized_value_construct_n_Entry_ptr_usize_220_573ff<T: Copy>(
    mut __first: *mut LayeredHashMap_Entry<BranchEliminationReducer_KnownCondition<T>>,
    mut __n: usize,
) -> *mut LayeredHashMap_Entry<BranchEliminationReducer_KnownCondition<T>> {
    let mut idx = __first;
    let mut guard = rt::room::<
        __exception_guard_noexceptions<
            __uninitialized_value_construct_n_Lambda<LayeredHashMap_Entry<BranchEliminationReducer_KnownCondition<T>>>,
        >,
    >();
    __Cr___make_exception_guard_T_135_366b1::<
        __uninitialized_value_construct_n_Lambda<LayeredHashMap_Entry<BranchEliminationReducer_KnownCondition<T>>>,
    >(
        &raw mut guard,
        __uninitialized_value_construct_n_Lambda::<LayeredHashMap_Entry<BranchEliminationReducer_KnownCondition<T>>> {
            __first: &raw mut __first,
            __idx: &raw mut idx,
        },
    );
    while __n > 0 {
        rt::new_at(idx, LayeredHashMap_Entry::<BranchEliminationReducer_KnownCondition<T>>::new());
        idx = idx.add(1);
        __n -= 1;
    }
    __exception_guard_noexceptions::<
        __uninitialized_value_construct_n_Lambda<LayeredHashMap_Entry<BranchEliminationReducer_KnownCondition<T>>>,
    >::__complete(&raw mut guard);
    idx
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr___uninitialized_value_construct_n_Entry_ptr_usize_220_d325d<T: Copy>(
    mut __first: *mut ValueNumberingReducer_Entry<T>,
    mut __n: usize,
) -> *mut ValueNumberingReducer_Entry<T> {
    let mut idx = __first;
    let mut guard = rt::room::<
        __exception_guard_noexceptions<__uninitialized_value_construct_n_Lambda<ValueNumberingReducer_Entry<T>>>,
    >();
    __Cr___make_exception_guard_T_135_366b1::<__uninitialized_value_construct_n_Lambda<ValueNumberingReducer_Entry<T>>>(
        &raw mut guard,
        __uninitialized_value_construct_n_Lambda::<ValueNumberingReducer_Entry<T>> {
            __first: &raw mut __first,
            __idx: &raw mut idx,
        },
    );
    while __n > 0 {
        rt::new_at(idx, ValueNumberingReducer_Entry::<T>::new());
        idx = idx.add(1);
        __n -= 1;
    }
    __exception_guard_noexceptions::<__uninitialized_value_construct_n_Lambda<ValueNumberingReducer_Entry<T>>>::__complete(&raw mut guard);
    idx
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __uninitialized_value_construct_n_Lambda<_ValueType> {
    pub __first: *mut *mut _ValueType,
    pub __idx: *mut *mut _ValueType,
}

#[cfg(feature = "unittests")]
pub type __uninitialized_value_construct_n_Entry_Entry_ptr_usize_Lambda = __uninitialized_value_construct_n_Lambda<
    LayeredHashMap_Entry<BranchEliminationReducer_KnownCondition<EmitProjectionReducer_a72d>>,
>;

#[cfg(feature = "v8")]
pub type __uninitialized_value_construct_n_4c7f_Lambda =
    __uninitialized_value_construct_n_Lambda<HAMT<*mut ValueNode, Range>>;

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr_uninitialized_value_construct_n_Entry_ptr_usize_232_76667<T: Copy>(
    __first: *mut LayeredHashMap_Entry<BranchEliminationReducer_KnownCondition<T>>,
    __n: usize,
) -> *mut LayeredHashMap_Entry<BranchEliminationReducer_KnownCondition<T>> {
    __Cr___uninitialized_value_construct_n_Entry_ptr_usize_220_573ff::<T>(__first, __n)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr_uninitialized_value_construct_n_Entry_ptr_usize_232_69b79<T: Copy>(
    __first: *mut ValueNumberingReducer_Entry<T>,
    __n: usize,
) -> *mut ValueNumberingReducer_Entry<T> {
    __Cr___uninitialized_value_construct_n_Entry_ptr_usize_220_d325d::<T>(__first, __n)
}

// uninitialized_move

#[inline]
pub unsafe fn __Cr___uninitialized_move_T_T_T___always_false_Lambda_246_91e9f<_ValueType: Copy>(
    mut __ifirst: *mut _ValueType,
    __ilast: *mut _ValueType,
    mut __ofirst: *mut _ValueType,
    __stop_moving: __always_false,
    __iter_move: uninitialized_move_Lambda<*mut _ValueType, *mut _ValueType>,
) -> __in_out_result<*mut _ValueType, *mut _ValueType> {
    let mut idx = __ofirst;
    let mut guard =
        rt::room::<__exception_guard_noexceptions<__uninitialized_move_Lambda<_ValueType, *mut _ValueType>>>();
    __Cr___make_exception_guard_T_135_366b1::<__uninitialized_move_Lambda<_ValueType, *mut _ValueType>>(
        &raw mut guard,
        __uninitialized_move_Lambda::<_ValueType, *mut _ValueType> {
            __ofirst: &raw mut __ofirst,
            __idx: &raw mut idx,
            _of: std::marker::PhantomData,
        },
    );
    while __ifirst != __ilast && !__stop_moving.call::<_ValueType>(&raw mut idx) {
        rt::new_at(
            idx,
            *uninitialized_move_Lambda::<*mut _ValueType, *mut _ValueType>::call(&raw const __iter_move, __ifirst),
        );
        idx = idx.add(1);
        __ifirst = __ifirst.add(1);
    }
    __exception_guard_noexceptions::<__uninitialized_move_Lambda<_ValueType, *mut _ValueType>>::__complete(
        &raw mut guard,
    );
    __in_out_result::<*mut _ValueType, *mut _ValueType> { __in_: __ifirst, __out_: idx }
}

#[inline]
pub unsafe fn __Cr___uninitialized_move_T_T_T___always_false_Lambda_246_d9343<_ValueType: Copy>(
    mut __ifirst: *const _ValueType,
    __ilast: *const _ValueType,
    mut __ofirst: *mut _ValueType,
    __stop_moving: __always_false,
    __iter_move: uninitialized_move_Lambda<*const _ValueType, *mut _ValueType>,
) -> __in_out_result<*const _ValueType, *mut _ValueType> {
    let mut idx = __ofirst;
    let mut guard =
        rt::room::<__exception_guard_noexceptions<__uninitialized_move_Lambda<_ValueType, *const _ValueType>>>();
    __Cr___make_exception_guard_T_135_366b1::<__uninitialized_move_Lambda<_ValueType, *const _ValueType>>(
        &raw mut guard,
        __uninitialized_move_Lambda::<_ValueType, *const _ValueType> {
            __ofirst: &raw mut __ofirst,
            __idx: &raw mut idx,
            _of: std::marker::PhantomData,
        },
    );
    while __ifirst != __ilast && !__stop_moving.call::<_ValueType>(&raw mut idx) {
        rt::new_at(
            idx,
            *uninitialized_move_Lambda::<*const _ValueType, *mut _ValueType>::call(&raw const __iter_move, __ifirst),
        );
        idx = idx.add(1);
        __ifirst = __ifirst.add(1);
    }
    __exception_guard_noexceptions::<__uninitialized_move_Lambda<_ValueType, *const _ValueType>>::__complete(
        &raw mut guard,
    );
    __in_out_result::<*const _ValueType, *mut _ValueType> { __in_: __ifirst, __out_: idx }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __uninitialized_move_Lambda<_ValueType, _InputIterator> {
    pub __ofirst: *mut *mut _ValueType,
    pub __idx: *mut *mut _ValueType,
    pub _of: std::marker::PhantomData<_InputIterator>,
}

#[cfg(feature = "v8")]
pub type __uninitialized_move_V_BigInt_a04e_Lambda = __uninitialized_move_Lambda<V<BigInt>, *mut V<BigInt>>;

#[cfg(feature = "v8")]
pub type __uninitialized_move_2875_Lambda =
    __uninitialized_move_Lambda<pair<*mut ValueNode, Field>, *mut pair<*mut ValueNode, Field>>;

#[cfg(feature = "v8")]
pub type __uninitialized_move_V_Map_V_Map_ptr_c8f6_Lambda = __uninitialized_move_Lambda<V<Map>, *mut V<Map>>;

#[cfg(feature = "v8")]
pub type __uninitialized_move_Tagged_Map_72fc_Lambda =
    __uninitialized_move_Lambda<internal_Tagged_c3d49<Map>, *mut internal_Tagged_c3d49<Map>>;

#[cfg(feature = "v8")]
pub type __uninitialized_move_092e_Lambda =
    __uninitialized_move_Lambda<DirectHandleUnchecked<Object>, *mut DirectHandleUnchecked<Object>>;

#[cfg(feature = "v8")]
pub type __uninitialized_move_V_Boolean_c299_Lambda = __uninitialized_move_Lambda<V<Boolean>, *mut V<Boolean>>;

#[cfg(feature = "v8")]
pub type __uninitialized_move_8522_Lambda =
    __uninitialized_move_Lambda<pair<InstanceType, MapRef>, *const pair<InstanceType, MapRef>>;

#[cfg(feature = "v8")]
pub type __uninitialized_move_2c7c_Lambda =
    __uninitialized_move_Lambda<pair<InstanceType, MapRef>, *mut pair<InstanceType, MapRef>>;

#[cfg(feature = "v8")]
pub type __uninitialized_move_e808_Lambda =
    __uninitialized_move_Lambda<V<Union_Smi_HeapNumber_Undefined>, *mut V<Union_Smi_HeapNumber_Undefined>>;

#[cfg(feature = "v8")]
pub type __uninitialized_move_Vector_const_u8_0f99_Lambda =
    __uninitialized_move_Lambda<base_Vector_d161b<u8>, *mut base_Vector_d161b<u8>>;

#[cfg(feature = "v8")]
pub type __uninitialized_move_V_WasmFuncRef_81f7_Lambda =
    __uninitialized_move_Lambda<V<WasmFuncRef>, *mut V<WasmFuncRef>>;

#[cfg(feature = "v8")]
pub type __uninitialized_move_V_Float64_7c9a_Lambda =
    __uninitialized_move_Lambda<V<FloatWithBits<64>>, *mut V<FloatWithBits<64>>>;

#[cfg(feature = "v8")]
pub type __uninitialized_move_Snapshot_c3f5_Lambda = __uninitialized_move_Lambda<
    SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
>;

#[cfg(feature = "v8")]
pub type __uninitialized_move_98b9_Lambda =
    __uninitialized_move_Lambda<DirectHandleUnchecked<JSAny>, *mut DirectHandleUnchecked<JSAny>>;

#[cfg(feature = "v8")]
pub type __uninitialized_move_4c0c_Lambda = __uninitialized_move_Lambda<
    WasmDecoder_DecodeLocals_DecodedLocalEntry<Decoder_FullValidationTag>,
    *mut WasmDecoder_DecodeLocals_DecodedLocalEntry<Decoder_FullValidationTag>,
>;

#[cfg(feature = "v8")]
pub type __uninitialized_move_Handle_Object_9f8f_Lambda =
    __uninitialized_move_Lambda<Handle<Object>, *mut Handle<Object>>;

#[cfg(feature = "v8")]
pub type __uninitialized_move_Snapshot_0754_Lambda =
    __uninitialized_move_Lambda<SnapshotTable_Snapshot<ValueType>, *mut SnapshotTable_Snapshot<ValueType>>;

#[cfg(feature = "v8")]
pub type __uninitialized_move_V_Object_5942_Lambda = __uninitialized_move_Lambda<V<Object>, *mut V<Object>>;

#[cfg(feature = "v8")]
pub type __uninitialized_move_V_Word64_2ccc_Lambda =
    __uninitialized_move_Lambda<V<WordWithBits<64>>, *mut V<WordWithBits<64>>>;

#[cfg(feature = "v8")]
pub type __uninitialized_move_V_Word32_f28a_Lambda =
    __uninitialized_move_Lambda<V<WordWithBits<32>>, *mut V<WordWithBits<32>>>;

#[cfg(feature = "v8")]
pub type __uninitialized_move_Handle_Map_89c1_Lambda = __uninitialized_move_Lambda<Handle<Map>, *mut Handle<Map>>;

#[cfg(feature = "unittests")]
pub type __uninitialized_move_c845_Lambda =
    __uninitialized_move_Lambda<DirectHandleUnchecked<HeapNumber>, *mut DirectHandleUnchecked<HeapNumber>>;

#[cfg(feature = "v8")]
pub type __uninitialized_move_354f_Lambda =
    __uninitialized_move_Lambda<pair<*const PhiOp, OpIndex>, *mut pair<*const PhiOp, OpIndex>>;

#[cfg(feature = "v8")]
pub type __uninitialized_move_18ea_Lambda =
    __uninitialized_move_Lambda<DirectHandleUnchecked<Map>, *mut DirectHandleUnchecked<Map>>;

#[cfg(feature = "v8")]
pub type __uninitialized_move_e184_Lambda =
    __uninitialized_move_Lambda<V<InternalizedString>, *mut V<InternalizedString>>;

#[cfg(feature = "v8")]
pub type __uninitialized_move_V_String__c91e_Lambda = __uninitialized_move_Lambda<V<String_>, *mut V<String_>>;

#[cfg(feature = "v8")]
pub type __uninitialized_move_V_Smi_V_Smi_ptr_28fe_Lambda = __uninitialized_move_Lambda<V<Smi>, *mut V<Smi>>;

#[cfg(feature = "v8")]
pub type __uninitialized_move_V_HeapObject_fbf8_Lambda = __uninitialized_move_Lambda<V<HeapObject>, *mut V<HeapObject>>;

#[cfg(feature = "v8")]
pub type __uninitialized_move_dc3d_Lambda = __uninitialized_move_Lambda<
    DirectHandleUnchecked<JSGeneratorObject>,
    *mut DirectHandleUnchecked<JSGeneratorObject>,
>;

#[cfg(feature = "v8")]
pub type __uninitialized_move_V_Any_V_Any_ptr_67b7_Lambda = __uninitialized_move_Lambda<V<Any>, *mut V<Any>>;

#[cfg(feature = "v8")]
pub type __uninitialized_move_5d5a_Lambda = __uninitialized_move_Lambda<
    WasmDecoder_DecodeLocals_DecodedLocalEntry<Decoder_NoValidationTag>,
    *mut WasmDecoder_DecodeLocals_DecodedLocalEntry<Decoder_NoValidationTag>,
>;

#[cfg(feature = "v8")]
pub type __uninitialized_move_Tagged_String__c3f9_Lambda =
    __uninitialized_move_Lambda<internal_Tagged_c3d49<String_>, *const internal_Tagged_c3d49<String_>>;

#[cfg(feature = "v8")]
pub type __uninitialized_move_Tagged_String__2115_Lambda =
    __uninitialized_move_Lambda<internal_Tagged_c3d49<String_>, *mut internal_Tagged_c3d49<String_>>;

#[cfg(feature = "v8")]
pub type __uninitialized_move_a141_Lambda =
    __uninitialized_move_Lambda<DirectHandleUnchecked<String_>, *mut DirectHandleUnchecked<String_>>;

#[cfg(feature = "unittests")]
pub type __uninitialized_move_LeafNode_ptr_7439_Lambda = __uninitialized_move_Lambda<
    *mut maglev_KnaMap_LeafNode_cfed5<i32, i32>,
    *mut *mut maglev_KnaMap_LeafNode_cfed5<i32, i32>,
>;

#[cfg(feature = "v8")]
pub type __uninitialized_move_TreeNodeBase_ptr_b33e_Lambda = __uninitialized_move_Lambda<
    *mut KnaMap_TreeNodeBase<PropertyKey, KnaMap_ValueNode_ptr_ValueNode_ptr>,
    *mut *mut KnaMap_TreeNodeBase<PropertyKey, KnaMap_ValueNode_ptr_ValueNode_ptr>,
>;

#[cfg(feature = "v8")]
pub type __uninitialized_move_TreeNodeBase_ptr_31cc_Lambda = __uninitialized_move_Lambda<
    *mut KnaMap_TreeNodeBase<*mut ValueNode, *mut ValueNode>,
    *mut *mut KnaMap_TreeNodeBase<*mut ValueNode, *mut ValueNode>,
>;

#[cfg(feature = "v8")]
pub type __uninitialized_move_LeafNode_ptr_ce71_Lambda = __uninitialized_move_Lambda<
    *mut maglev_KnaMap_LeafNode_9747f<u32, KnownNodeAspects_AvailableExpression>,
    *mut *mut maglev_KnaMap_LeafNode_9747f<u32, KnownNodeAspects_AvailableExpression>,
>;

#[cfg(feature = "v8")]
pub type __uninitialized_move_LeafNode_ptr_e430_Lambda = __uninitialized_move_Lambda<
    *mut maglev_KnaMap_LeafNode_9747f<tuple_ValueNode_ptr_i32, *mut ValueNode>,
    *mut *mut maglev_KnaMap_LeafNode_9747f<tuple_ValueNode_ptr_i32, *mut ValueNode>,
>;

#[cfg(feature = "v8")]
pub type __uninitialized_move_TreeNodeBase_ptr_2dca_Lambda = __uninitialized_move_Lambda<
    *mut KnaMap_TreeNodeBase<*mut ValueNode, NodeInfo>,
    *mut *mut KnaMap_TreeNodeBase<*mut ValueNode, NodeInfo>,
>;

#[cfg(feature = "v8")]
pub type __uninitialized_move_TreeNodeBase_ptr_baa3_Lambda = __uninitialized_move_Lambda<
    *mut KnaMap_TreeNodeBase<tuple_ValueNode_ptr_i32, *mut ValueNode>,
    *mut *mut KnaMap_TreeNodeBase<tuple_ValueNode_ptr_i32, *mut ValueNode>,
>;

#[cfg(feature = "v8")]
pub type __uninitialized_move_LeafNode_ptr_6da6_Lambda = __uninitialized_move_Lambda<
    *mut maglev_KnaMap_LeafNode_9747f<*mut ValueNode, NodeInfo>,
    *mut *mut maglev_KnaMap_LeafNode_9747f<*mut ValueNode, NodeInfo>,
>;

#[cfg(feature = "v8")]
pub type __uninitialized_move_TreeNodeBase_ptr_9389_Lambda = __uninitialized_move_Lambda<
    *mut KnaMap_TreeNodeBase<u32, KnownNodeAspects_AvailableExpression>,
    *mut *mut KnaMap_TreeNodeBase<u32, KnownNodeAspects_AvailableExpression>,
>;

#[cfg(feature = "unittests")]
pub type __uninitialized_move_TreeNodeBase_ptr_101b_Lambda =
    __uninitialized_move_Lambda<*mut KnaMap_TreeNodeBase<i32, i32>, *mut *mut KnaMap_TreeNodeBase<i32, i32>>;

#[cfg(feature = "v8")]
pub type __uninitialized_move_LeafNode_ptr_ecd8_Lambda = __uninitialized_move_Lambda<
    *mut maglev_KnaMap_LeafNode_9747f<PropertyKey, KnaMap_ValueNode_ptr_ValueNode_ptr>,
    *mut *mut maglev_KnaMap_LeafNode_9747f<PropertyKey, KnaMap_ValueNode_ptr_ValueNode_ptr>,
>;

#[cfg(feature = "v8")]
pub type __uninitialized_move_LeafNode_ptr_c95a_Lambda = __uninitialized_move_Lambda<
    *mut maglev_KnaMap_LeafNode_9747f<*mut ValueNode, *mut ValueNode>,
    *mut *mut maglev_KnaMap_LeafNode_9747f<*mut ValueNode, *mut ValueNode>,
>;

#[inline]
pub unsafe fn __Cr_uninitialized_move_T_T_T_263_ec7d7<T: Copy>(
    __ifirst: *mut T,
    __ilast: *mut T,
    __ofirst: *mut T,
) -> *mut T {
    let iter_move = uninitialized_move_Lambda::<*mut T, *mut T> { _empty: 0, _of: std::marker::PhantomData };
    let result = __Cr___uninitialized_move_T_T_T___always_false_Lambda_246_91e9f::<T>(
        __ifirst,
        __ilast,
        __ofirst,
        rt::zeroed!(__always_false),
        iter_move,
    );
    result.__out_
}

#[inline]
pub unsafe fn __Cr_uninitialized_move_T_T_T_263_771b5<T: Copy>(
    __ifirst: *const T,
    __ilast: *const T,
    __ofirst: *mut T,
) -> *mut T {
    let iter_move = uninitialized_move_Lambda::<*const T, *mut T> { _empty: 0, _of: std::marker::PhantomData };
    let result = __Cr___uninitialized_move_T_T_T___always_false_Lambda_246_d9343::<T>(
        __ifirst,
        __ilast,
        __ofirst,
        rt::zeroed!(__always_false),
        iter_move,
    );
    result.__out_
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct uninitialized_move_Lambda<_InputIterator, _ForwardIterator> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<(_InputIterator, _ForwardIterator)>,
}

#[cfg(feature = "v8")]
pub type uninitialized_move_LeafNode_ptr_ptr_bdcc_Lambda = uninitialized_move_Lambda<
    *mut *mut maglev_KnaMap_LeafNode_9747f<*mut ValueNode, *mut ValueNode>,
    *mut *mut maglev_KnaMap_LeafNode_9747f<*mut ValueNode, *mut ValueNode>,
>;

#[cfg(feature = "v8")]
pub type uninitialized_move_LeafNode_ptr_ptr_60a8_Lambda = uninitialized_move_Lambda<
    *mut *mut maglev_KnaMap_LeafNode_9747f<PropertyKey, KnaMap_ValueNode_ptr_ValueNode_ptr>,
    *mut *mut maglev_KnaMap_LeafNode_9747f<PropertyKey, KnaMap_ValueNode_ptr_ValueNode_ptr>,
>;

#[cfg(feature = "v8")]
pub type uninitialized_move_eefd_Lambda = uninitialized_move_Lambda<
    *mut *mut KnaMap_TreeNodeBase<*mut ValueNode, *mut ValueNode>,
    *mut *mut KnaMap_TreeNodeBase<*mut ValueNode, *mut ValueNode>,
>;

#[cfg(feature = "unittests")]
pub type uninitialized_move_f542_Lambda =
    uninitialized_move_Lambda<*mut DirectHandleUnchecked<HeapNumber>, *mut DirectHandleUnchecked<HeapNumber>>;

#[cfg(feature = "v8")]
pub type uninitialized_move_cf9f_Lambda =
    uninitialized_move_Lambda<*mut DirectHandleUnchecked<JSAny>, *mut DirectHandleUnchecked<JSAny>>;

#[cfg(feature = "v8")]
pub type uninitialized_move_Tagged_Map_ptr_Tagged_Map_ptr_Lambda =
    uninitialized_move_Lambda<*mut internal_Tagged_c3d49<Map>, *mut internal_Tagged_c3d49<Map>>;

#[cfg(feature = "v8")]
pub type __Cr_uninitialized_move_Snapshot_ptr_Snapshot_ptr_Lambda_265_6d0fa = uninitialized_move_Lambda<
    *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
>;

#[cfg(feature = "v8")]
pub type uninitialized_move_9c27_Lambda = uninitialized_move_Lambda<
    *mut *mut KnaMap_TreeNodeBase<PropertyKey, KnaMap_ValueNode_ptr_ValueNode_ptr>,
    *mut *mut KnaMap_TreeNodeBase<PropertyKey, KnaMap_ValueNode_ptr_ValueNode_ptr>,
>;

#[cfg(feature = "v8")]
pub type uninitialized_move_V_Word64_ptr_V_Word64_ptr_Lambda =
    uninitialized_move_Lambda<*mut V<WordWithBits<64>>, *mut V<WordWithBits<64>>>;

#[cfg(feature = "unittests")]
pub type uninitialized_move_63e8_Lambda =
    uninitialized_move_Lambda<*mut *mut KnaMap_TreeNodeBase<i32, i32>, *mut *mut KnaMap_TreeNodeBase<i32, i32>>;

#[cfg(feature = "v8")]
pub type uninitialized_move_V_Map_ptr_V_Map_ptr_Lambda = uninitialized_move_Lambda<*mut V<Map>, *mut V<Map>>;

#[cfg(feature = "v8")]
pub type uninitialized_move_V_Any_ptr_V_Any_ptr_Lambda = uninitialized_move_Lambda<*mut V<Any>, *mut V<Any>>;

#[cfg(feature = "v8")]
pub type uninitialized_move_V_Word32_ptr_V_Word32_ptr_Lambda =
    uninitialized_move_Lambda<*mut V<WordWithBits<32>>, *mut V<WordWithBits<32>>>;

#[cfg(feature = "v8")]
pub type uninitialized_move_Handle_Map_ptr_Handle_Map_ptr_Lambda =
    uninitialized_move_Lambda<*mut Handle<Map>, *mut Handle<Map>>;

#[cfg(feature = "v8")]
pub type uninitialized_move_LeafNode_ptr_ptr_2651_Lambda = uninitialized_move_Lambda<
    *mut *mut maglev_KnaMap_LeafNode_9747f<*mut ValueNode, NodeInfo>,
    *mut *mut maglev_KnaMap_LeafNode_9747f<*mut ValueNode, NodeInfo>,
>;

#[cfg(feature = "v8")]
pub type uninitialized_move_097e_Lambda = uninitialized_move_Lambda<
    *mut WasmDecoder_DecodeLocals_DecodedLocalEntry<Decoder_NoValidationTag>,
    *mut WasmDecoder_DecodeLocals_DecodedLocalEntry<Decoder_NoValidationTag>,
>;

#[cfg(feature = "v8")]
pub type uninitialized_move_a067_Lambda =
    uninitialized_move_Lambda<*const pair<InstanceType, MapRef>, *mut pair<InstanceType, MapRef>>;

#[cfg(feature = "v8")]
pub type uninitialized_move_2db6_Lambda = uninitialized_move_Lambda<*mut Handle<Object>, *mut Handle<Object>>;

#[cfg(feature = "v8")]
pub type uninitialized_move_LeafNode_ptr_ptr_811d_Lambda = uninitialized_move_Lambda<
    *mut *mut maglev_KnaMap_LeafNode_9747f<u32, KnownNodeAspects_AvailableExpression>,
    *mut *mut maglev_KnaMap_LeafNode_9747f<u32, KnownNodeAspects_AvailableExpression>,
>;

#[cfg(feature = "v8")]
pub type __Cr_uninitialized_move_Snapshot_ptr_Snapshot_ptr_Lambda_265_7c614 =
    uninitialized_move_Lambda<*mut SnapshotTable_Snapshot<ValueType>, *mut SnapshotTable_Snapshot<ValueType>>;

#[cfg(feature = "v8")]
pub type uninitialized_move_V_String__ptr_V_String__ptr_Lambda =
    uninitialized_move_Lambda<*mut V<String_>, *mut V<String_>>;

#[cfg(feature = "v8")]
pub type uninitialized_move_2999_Lambda = uninitialized_move_Lambda<
    *mut *mut KnaMap_TreeNodeBase<*mut ValueNode, NodeInfo>,
    *mut *mut KnaMap_TreeNodeBase<*mut ValueNode, NodeInfo>,
>;

#[cfg(feature = "v8")]
pub type uninitialized_move_V_Float64_ptr_V_Float64_ptr_Lambda =
    uninitialized_move_Lambda<*mut V<FloatWithBits<64>>, *mut V<FloatWithBits<64>>>;

#[cfg(feature = "v8")]
pub type uninitialized_move_de54_Lambda = uninitialized_move_Lambda<
    *mut WasmDecoder_DecodeLocals_DecodedLocalEntry<Decoder_FullValidationTag>,
    *mut WasmDecoder_DecodeLocals_DecodedLocalEntry<Decoder_FullValidationTag>,
>;

#[cfg(feature = "v8")]
pub type uninitialized_move_V_Boolean_ptr_V_Boolean_ptr_Lambda =
    uninitialized_move_Lambda<*mut V<Boolean>, *mut V<Boolean>>;

#[cfg(feature = "v8")]
pub type uninitialized_move_LeafNode_ptr_ptr_93c8_Lambda = uninitialized_move_Lambda<
    *mut *mut maglev_KnaMap_LeafNode_9747f<tuple_ValueNode_ptr_i32, *mut ValueNode>,
    *mut *mut maglev_KnaMap_LeafNode_9747f<tuple_ValueNode_ptr_i32, *mut ValueNode>,
>;

#[cfg(feature = "v8")]
pub type uninitialized_move_e007_Lambda =
    uninitialized_move_Lambda<*mut pair<InstanceType, MapRef>, *mut pair<InstanceType, MapRef>>;

#[cfg(feature = "v8")]
pub type uninitialized_move_V_BigInt_ptr_V_BigInt_ptr_Lambda =
    uninitialized_move_Lambda<*mut V<BigInt>, *mut V<BigInt>>;

#[cfg(feature = "v8")]
pub type uninitialized_move_4ab1_Lambda =
    uninitialized_move_Lambda<*mut pair<*const PhiOp, OpIndex>, *mut pair<*const PhiOp, OpIndex>>;

#[cfg(feature = "v8")]
pub type uninitialized_move_749b_Lambda =
    uninitialized_move_Lambda<*mut pair<*mut ValueNode, Field>, *mut pair<*mut ValueNode, Field>>;

#[cfg(feature = "v8")]
pub type uninitialized_move_add5_Lambda = uninitialized_move_Lambda<*mut V<WasmFuncRef>, *mut V<WasmFuncRef>>;

#[cfg(feature = "v8")]
pub type uninitialized_move_V_HeapObject_ptr_72ee_Lambda =
    uninitialized_move_Lambda<*mut V<HeapObject>, *mut V<HeapObject>>;

#[cfg(feature = "v8")]
pub type uninitialized_move_bf48_Lambda =
    uninitialized_move_Lambda<*mut base_Vector_d161b<u8>, *mut base_Vector_d161b<u8>>;

#[cfg(feature = "v8")]
pub type uninitialized_move_d44d_Lambda = uninitialized_move_Lambda<
    *mut *mut KnaMap_TreeNodeBase<u32, KnownNodeAspects_AvailableExpression>,
    *mut *mut KnaMap_TreeNodeBase<u32, KnownNodeAspects_AvailableExpression>,
>;

#[cfg(feature = "v8")]
pub type uninitialized_move_e4cf_Lambda =
    uninitialized_move_Lambda<*mut DirectHandleUnchecked<String_>, *mut DirectHandleUnchecked<String_>>;

#[cfg(feature = "v8")]
pub type uninitialized_move_76a7_Lambda = uninitialized_move_Lambda<
    *mut DirectHandleUnchecked<JSGeneratorObject>,
    *mut DirectHandleUnchecked<JSGeneratorObject>,
>;

#[cfg(feature = "unittests")]
pub type uninitialized_move_LeafNode_ptr_ptr_70a6_Lambda = uninitialized_move_Lambda<
    *mut *mut maglev_KnaMap_LeafNode_cfed5<i32, i32>,
    *mut *mut maglev_KnaMap_LeafNode_cfed5<i32, i32>,
>;

#[cfg(feature = "v8")]
pub type uninitialized_move_1bd9_Lambda =
    uninitialized_move_Lambda<*mut V<InternalizedString>, *mut V<InternalizedString>>;

#[cfg(feature = "v8")]
pub type uninitialized_move_42cf_Lambda =
    uninitialized_move_Lambda<*mut DirectHandleUnchecked<Object>, *mut DirectHandleUnchecked<Object>>;

#[cfg(feature = "v8")]
pub type uninitialized_move_V_Object_ptr_V_Object_ptr_Lambda =
    uninitialized_move_Lambda<*mut V<Object>, *mut V<Object>>;

#[cfg(feature = "v8")]
pub type uninitialized_move_8713_Lambda =
    uninitialized_move_Lambda<*mut V<Union_Smi_HeapNumber_Undefined>, *mut V<Union_Smi_HeapNumber_Undefined>>;

#[cfg(feature = "v8")]
pub type uninitialized_move_V_Smi_ptr_V_Smi_ptr_Lambda = uninitialized_move_Lambda<*mut V<Smi>, *mut V<Smi>>;

#[cfg(feature = "v8")]
pub type uninitialized_move_266f_Lambda =
    uninitialized_move_Lambda<*mut internal_Tagged_c3d49<String_>, *mut internal_Tagged_c3d49<String_>>;

#[cfg(feature = "v8")]
pub type uninitialized_move_99ed_Lambda =
    uninitialized_move_Lambda<*const internal_Tagged_c3d49<String_>, *mut internal_Tagged_c3d49<String_>>;

#[cfg(feature = "v8")]
pub type uninitialized_move_b912_Lambda = uninitialized_move_Lambda<
    *mut *mut KnaMap_TreeNodeBase<tuple_ValueNode_ptr_i32, *mut ValueNode>,
    *mut *mut KnaMap_TreeNodeBase<tuple_ValueNode_ptr_i32, *mut ValueNode>,
>;

#[cfg(feature = "v8")]
pub type uninitialized_move_dc8e_Lambda =
    uninitialized_move_Lambda<*mut DirectHandleUnchecked<Map>, *mut DirectHandleUnchecked<Map>>;

impl<_InputIterator: Copy, T: Copy> uninitialized_move_Lambda<_InputIterator, *mut T> {
    #[inline]
    pub unsafe fn call(this: *const Self, __iter: _InputIterator) -> _InputIterator {
        __deref_move::<_InputIterator>(__iter)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct _AllocatorDestroyRangeReverse<_Alloc, _Iter> {
    pub __alloc_: *mut _Alloc,
    pub __first_: *mut _Iter,
    pub __last_: *mut _Iter,
}

#[cfg(feature = "cctest")]
pub type _AllocatorDestroyRangeReverse_3178 =
    _AllocatorDestroyRangeReverse<allocator<DefineNamedOwnICInterceptorConfig>, *mut DefineNamedOwnICInterceptorConfig>;

#[cfg(feature = "cctest")]
pub type _AllocatorDestroyRangeReverse_d007 =
    _AllocatorDestroyRangeReverse<allocator<DynamicScriptCompiledEvent>, *mut DynamicScriptCompiledEvent>;

#[cfg(feature = "shell")]
pub type _AllocatorDestroyRangeReverse_673d =
    _AllocatorDestroyRangeReverse<allocator<TryExecuteBundle_ExecutionItem>, *mut TryExecuteBundle_ExecutionItem>;

#[cfg(feature = "unittests")]
pub type _AllocatorDestroyRangeReverse_allocator_Value_Value_ptr =
    _AllocatorDestroyRangeReverse<allocator<crate::lib::json::value::Value>, *mut crate::lib::json::value::Value>;

#[cfg(feature = "cctest")]
pub type _AllocatorDestroyRangeReverse_c261 =
    _AllocatorDestroyRangeReverse<allocator<PersistentScriptData>, *mut PersistentScriptData>;

#[cfg(feature = "unittests")]
pub type __Cr__AllocatorDestroyRangeReverse_allocator_TestCase_TestCase_ptr_4d212 = _AllocatorDestroyRangeReverse<
    allocator<EncodeDecodeString8Test_ErrorCases_Test_TestBody_TestCase>,
    *mut EncodeDecodeString8Test_ErrorCases_Test_TestBody_TestCase,
>;

#[cfg(feature = "unittests")]
pub type __Cr__AllocatorDestroyRangeReverse_allocator_TestCase_TestCase_ptr_f780a = _AllocatorDestroyRangeReverse<
    allocator<EncodeDecodeBinaryTest_ErrorCases_Test_TestBody_TestCase>,
    *mut EncodeDecodeBinaryTest_ErrorCases_Test_TestBody_TestCase,
>;

#[cfg(feature = "unittests")]
pub type __Cr__AllocatorDestroyRangeReverse_allocator_TestCase_TestCase_ptr_46c5c = _AllocatorDestroyRangeReverse<
    allocator<EncodeDecodeInt32Test_DecodeErrorCases_Test_TestBody_TestCase>,
    *mut EncodeDecodeInt32Test_DecodeErrorCases_Test_TestBody_TestCase,
>;

#[cfg(feature = "unittests")]
pub type __Cr__AllocatorDestroyRangeReverse_allocator_TestCase_TestCase_ptr_4a122 = _AllocatorDestroyRangeReverse<
    allocator<EncodeDecodeString16Test_ErrorCases_Test_TestBody_TestCase>,
    *mut EncodeDecodeString16Test_ErrorCases_Test_TestBody_TestCase,
>;

#[cfg(feature = "v8")]
pub type _AllocatorDestroyRangeReverse_d407 =
    _AllocatorDestroyRangeReverse<allocator<StackTraceDebugDetails>, *mut StackTraceDebugDetails>;

#[cfg(feature = "unittests")]
pub type _AllocatorDestroyRangeReverse_69c6 =
    _AllocatorDestroyRangeReverse<allocator_AnyInvocable_fn, *mut AnyInvocable<Impl<CoreImpl_0_void_ce91>>>;

#[cfg(feature = "benchmarks")]
pub type _AllocatorDestroyRangeReverse_allocator_Run_Run_ptr =
    _AllocatorDestroyRangeReverse<allocator<BenchmarkReporter_Run>, *mut BenchmarkReporter_Run>;

#[cfg(feature = "benchmarks")]
pub type _AllocatorDestroyRangeReverse_a7f8 =
    _AllocatorDestroyRangeReverse<allocator<CPUInfo_CacheInfo>, *mut CPUInfo_CacheInfo>;

#[cfg(feature = "benchmarks")]
pub type _AllocatorDestroyRangeReverse_d051 =
    _AllocatorDestroyRangeReverse<allocator<BenchmarkInstance>, *mut BenchmarkInstance>;

#[cfg(feature = "benchmarks")]
pub type _AllocatorDestroyRangeReverse_8874 =
    _AllocatorDestroyRangeReverse<allocator<BenchmarkRunner>, *mut BenchmarkRunner>;

#[cfg(feature = "benchmarks")]
pub type _AllocatorDestroyRangeReverse_94a1 = _AllocatorDestroyRangeReverse<allocator<Statistics>, *mut Statistics>;

pub type _AllocatorDestroyRangeReverse_allocator_u16_u16_ptr = _AllocatorDestroyRangeReverse<allocator<u16>, *mut u16>;

pub type _AllocatorDestroyRangeReverse_allocator_i8_i8_ptr = _AllocatorDestroyRangeReverse<allocator<i8>, *mut i8>;

#[cfg(feature = "redline")]
pub type _AllocatorDestroyRangeReverse_6b80 =
    _AllocatorDestroyRangeReverse<allocator<*const Tunable>, *mut *const Tunable>;

#[cfg(feature = "v8")]
pub type _AllocatorDestroyRangeReverse_3f28 =
    _AllocatorDestroyRangeReverse<allocator<*const CompilationDependency>, *mut *const CompilationDependency>;

#[cfg(feature = "v8")]
pub type _AllocatorDestroyRangeReverse_906b =
    _AllocatorDestroyRangeReverse<allocator<HeapStatistics_PageStatistics>, *mut HeapStatistics_PageStatistics>;

#[cfg(feature = "v8")]
pub type _AllocatorDestroyRangeReverse_5547 =
    _AllocatorDestroyRangeReverse<allocator<HeapStatistics_SpaceStatistics>, *mut HeapStatistics_SpaceStatistics>;

#[cfg(feature = "unittests")]
pub type _AllocatorDestroyRangeReverse_allocator_Block_Block_ptr =
    _AllocatorDestroyRangeReverse<allocator<Block>, *mut Block>;

#[cfg(feature = "v8")]
pub type _AllocatorDestroyRangeReverse_1254 =
    _AllocatorDestroyRangeReverse<allocator<SweepingState_SweptPageState>, *mut SweepingState_SweptPageState>;

#[cfg(feature = "unittests")]
pub type _AllocatorDestroyRangeReverse_7b51 = _AllocatorDestroyRangeReverse<
    allocator_375c,
    *mut BasicCrossThreadPersistent<GCed, StrongCrossThreadPersistentPolicy>,
>;

#[cfg(feature = "unittests")]
pub type _AllocatorDestroyRangeReverse_5f20 = _AllocatorDestroyRangeReverse<
    allocator_3db1,
    *mut BasicCrossThreadPersistent<GCed, WeakCrossThreadPersistentPolicy>,
>;

#[cfg(feature = "unittests")]
pub type _AllocatorDestroyRangeReverse_dbe7 =
    _AllocatorDestroyRangeReverse<allocator<BasicMember_const_GCed_a77d>, *mut BasicMember_const_GCed_a77d>;

#[cfg(feature = "unittests")]
pub type _AllocatorDestroyRangeReverse_4cb2 =
    _AllocatorDestroyRangeReverse<allocator_ce71, *mut BasicPersistent<GCed, StrongPersistentPolicy>>;

#[cfg(feature = "unittests")]
pub type _AllocatorDestroyRangeReverse_1715 =
    _AllocatorDestroyRangeReverse<allocator_75ea, *mut BasicPersistent<GCed, WeakPersistentPolicy>>;

#[cfg(feature = "unittests")]
pub type _AllocatorDestroyRangeReverse_ee22 = _AllocatorDestroyRangeReverse<
    allocator<BasicPersistent_GCed_240_StrongPersistentPolicy>,
    *mut BasicPersistent_GCed_240_StrongPersistentPolicy,
>;

#[cfg(feature = "unittests")]
pub type _AllocatorDestroyRangeReverse_4f51 =
    _AllocatorDestroyRangeReverse<allocator_77ff, *mut BasicPersistent<EphemeronKey, StrongPersistentPolicy>>;

#[cfg(feature = "v8")]
pub type _AllocatorDestroyRangeReverse_62fe =
    _AllocatorDestroyRangeReverse<allocator_1ee2, *mut BasicPersistent<MicrotaskQueue, WeakPersistentPolicy>>;

#[cfg(feature = "unittests")]
pub type _AllocatorDestroyRangeReverse_812b = _AllocatorDestroyRangeReverse<allocator<CopyableAny>, *mut CopyableAny>;

#[cfg(feature = "unittests")]
pub type _AllocatorDestroyRangeReverse_d96f =
    _AllocatorDestroyRangeReverse<allocator_DictionaryEntry_string, *mut DictionaryEntry<basic_string<i8>>>;

#[cfg(feature = "unittests")]
pub type _AllocatorDestroyRangeReverse_b6c8 =
    _AllocatorDestroyRangeReverse<allocator<DictionaryEntry<vector_i32>>, *mut DictionaryEntry<vector_i32>>;

#[cfg(feature = "unittests")]
pub type _AllocatorDestroyRangeReverse_3c3c =
    _AllocatorDestroyRangeReverse<allocator<DictionaryEntry<vector_JsType>>, *mut DictionaryEntry<vector_JsType>>;

#[cfg(feature = "unittests")]
pub type _AllocatorDestroyRangeReverse_22c7 =
    _AllocatorDestroyRangeReverse<allocator<DictionaryEntry<vector_u16>>, *mut DictionaryEntry<vector_u16>>;

#[cfg(feature = "unittests")]
pub type _AllocatorDestroyRangeReverse_40e2 =
    _AllocatorDestroyRangeReverse<allocator<FilePathAndData>, *mut FilePathAndData>;

#[cfg(feature = "unittests")]
pub type _AllocatorDestroyRangeReverse_allocator_Input_Input_ptr =
    _AllocatorDestroyRangeReverse<allocator<FuzzTestFuzzerImpl_Input>, *mut FuzzTestFuzzerImpl_Input>;

#[cfg(feature = "unittests")]
pub type _AllocatorDestroyRangeReverse_8258 =
    _AllocatorDestroyRangeReverse<allocator<RegexpDFA_State_StateTransition>, *mut RegexpDFA_State_StateTransition>;

#[cfg(feature = "unittests")]
pub type _AllocatorDestroyRangeReverse_allocator_State_State_ptr =
    _AllocatorDestroyRangeReverse<allocator<RegexpDFA_State>, *mut RegexpDFA_State>;

#[cfg(feature = "unittests")]
pub type _AllocatorDestroyRangeReverse_allocator_ASTNode_ASTNode_ptr =
    _AllocatorDestroyRangeReverse<allocator<ASTNode>, *mut ASTNode>;

#[cfg(feature = "unittests")]
pub type _AllocatorDestroyRangeReverse_allocator_IRObject_IRObject_ptr =
    _AllocatorDestroyRangeReverse<allocator<IRObject>, *mut IRObject>;

#[cfg(feature = "v8")]
pub type _AllocatorDestroyRangeReverse_allocator_Local_Local_ptr =
    _AllocatorDestroyRangeReverse<allocator_Local, *mut Worklist_Local<Tagged_HeapObject, 64>>;

pub type _AllocatorDestroyRangeReverse_allocator_Locale_Locale_ptr =
    _AllocatorDestroyRangeReverse<allocator<Locale>, *mut Locale>;

pub type _AllocatorDestroyRangeReverse_e735 =
    _AllocatorDestroyRangeReverse<allocator<UnicodeString>, *mut UnicodeString>;

pub type _AllocatorDestroyRangeReverse_allocator_i32_i32_ptr = _AllocatorDestroyRangeReverse<allocator<i32>, *mut i32>;

#[cfg(feature = "unittests")]
pub type _AllocatorDestroyRangeReverse_allocator_Frame_Frame_ptr =
    _AllocatorDestroyRangeReverse<allocator<Frame>, *mut Frame>;

#[cfg(feature = "unittests")]
pub type __Cr__AllocatorDestroyRangeReverse_allocator_Entry_Entry_ptr_5322c =
    _AllocatorDestroyRangeReverse<allocator<PrefilterTree_Entry>, *mut PrefilterTree_Entry>;

#[cfg(feature = "redline")]
pub type _AllocatorDestroyRangeReverse_allocator_Hit_Hit_ptr = _AllocatorDestroyRangeReverse<allocator<Hit>, *mut Hit>;

#[cfg(feature = "redline")]
pub type _AllocatorDestroyRangeReverse_allocator_Rule_Rule_ptr =
    _AllocatorDestroyRangeReverse<allocator<Rule>, *mut Rule>;

#[cfg(feature = "redline")]
pub type _AllocatorDestroyRangeReverse_4647 =
    _AllocatorDestroyRangeReverse<allocator<AmplifyStrategyInfo>, *mut AmplifyStrategyInfo>;

#[cfg(feature = "redline")]
pub type _AllocatorDestroyRangeReverse_6b5a =
    _AllocatorDestroyRangeReverse<allocator<BuiltinGlobal>, *mut BuiltinGlobal>;

#[cfg(feature = "redline")]
pub type _AllocatorDestroyRangeReverse_4a8e = _AllocatorDestroyRangeReverse<allocator<BuiltinType>, *mut BuiltinType>;

#[cfg(feature = "redline")]
pub type _AllocatorDestroyRangeReverse_ea8d =
    _AllocatorDestroyRangeReverse<allocator<DiscoveredApi>, *mut DiscoveredApi>;

#[cfg(feature = "redline")]
pub type _AllocatorDestroyRangeReverse_allocator_EnumList_EnumList_ptr =
    _AllocatorDestroyRangeReverse<allocator<EnumList>, *mut EnumList>;

#[cfg(feature = "redline")]
pub type _AllocatorDestroyRangeReverse_c6fb = _AllocatorDestroyRangeReverse<allocator<ExploreArg>, *mut ExploreArg>;

#[cfg(feature = "redline")]
pub type _AllocatorDestroyRangeReverse_bae3 = _AllocatorDestroyRangeReverse<allocator<ExploreProbe>, *mut ExploreProbe>;

#[cfg(feature = "redline")]
pub type _AllocatorDestroyRangeReverse_5dd3 =
    _AllocatorDestroyRangeReverse<allocator<Fuzzer_TargetFlagEntry>, *mut Fuzzer_TargetFlagEntry>;

#[cfg(feature = "redline")]
pub type _AllocatorDestroyRangeReverse_56d6 = _AllocatorDestroyRangeReverse<allocator<GenContext>, *mut GenContext>;

#[cfg(feature = "redline")]
pub type _AllocatorDestroyRangeReverse_12e7 = _AllocatorDestroyRangeReverse<allocator<JsonValue>, *mut JsonValue>;

#[cfg(feature = "redline")]
pub type _AllocatorDestroyRangeReverse_7114 = _AllocatorDestroyRangeReverse<allocator<OptionsBag>, *mut OptionsBag>;

#[cfg(feature = "redline")]
pub type _AllocatorDestroyRangeReverse_c3c1 =
    _AllocatorDestroyRangeReverse<allocator<WasmSignature>, *mut WasmSignature>;

#[cfg(feature = "redline")]
pub type _AllocatorDestroyRangeReverse_allocator_Node_ptr_Node_ptr_ptr =
    _AllocatorDestroyRangeReverse<allocator<*mut Node>, *mut *mut Node>;

#[cfg(feature = "v8")]
pub type _AllocatorDestroyRangeReverse_3032 = _AllocatorDestroyRangeReverse<allocator<__state_i8>, *mut __state_i8>;

#[cfg(feature = "v8")]
pub type _AllocatorDestroyRangeReverse_9ea0 =
    _AllocatorDestroyRangeReverse<allocator<sub_match<*const i8>>, *mut sub_match<*const i8>>;

#[cfg(feature = "testing")]
pub type _AllocatorDestroyRangeReverse_allocator_path_path_ptr =
    _AllocatorDestroyRangeReverse<allocator<path>, *mut path>;

#[cfg(feature = "unittests")]
pub type _AllocatorDestroyRangeReverse_4c28 =
    _AllocatorDestroyRangeReverse<allocator<list_CopyableAny>, *mut list_CopyableAny>;

pub type _AllocatorDestroyRangeReverse_83f7 =
    _AllocatorDestroyRangeReverse<allocator<list_ElementOfImplCorpusType>, *mut list_ElementOfImplCorpusType>;

pub type _AllocatorDestroyRangeReverse_allocator_list_i32_list_i32_ptr =
    _AllocatorDestroyRangeReverse<allocator<list_i32>, *mut list_i32>;

pub type _AllocatorDestroyRangeReverse_ae96 =
    _AllocatorDestroyRangeReverse<allocator<list_tuple_i8>, *mut list_tuple_i8>;

#[cfg(feature = "unittests")]
pub type _AllocatorDestroyRangeReverse_719b = _AllocatorDestroyRangeReverse<allocator<list_db77>, *mut list_db77>;

#[cfg(feature = "unittests")]
pub type _AllocatorDestroyRangeReverse_57ae = _AllocatorDestroyRangeReverse<
    allocator<list_tuple_ElementOfImplCorpusType_u8>,
    *mut list_tuple_ElementOfImplCorpusType_u8,
>;

#[cfg(feature = "unittests")]
pub type _AllocatorDestroyRangeReverse_ab69 = _AllocatorDestroyRangeReverse<allocator<list_6dd3>, *mut list_6dd3>;

#[cfg(feature = "unittests")]
pub type _AllocatorDestroyRangeReverse_b2e8 =
    _AllocatorDestroyRangeReverse<allocator<list_tuple_string_CopyableAny>, *mut list_tuple_string_CopyableAny>;

#[cfg(feature = "unittests")]
pub type _AllocatorDestroyRangeReverse_8cfe = _AllocatorDestroyRangeReverse<allocator<list_ff33>, *mut list_ff33>;

#[cfg(feature = "unittests")]
pub type _AllocatorDestroyRangeReverse_a6d2 = _AllocatorDestroyRangeReverse<allocator<list_98dd>, *mut list_98dd>;

#[cfg(feature = "unittests")]
pub type _AllocatorDestroyRangeReverse_0863 = _AllocatorDestroyRangeReverse<allocator<list_c7b7>, *mut list_c7b7>;

#[cfg(feature = "unittests")]
pub type _AllocatorDestroyRangeReverse_b661 = _AllocatorDestroyRangeReverse<allocator<list_c801>, *mut list_c801>;

#[cfg(feature = "unittests")]
pub type _AllocatorDestroyRangeReverse_eb5d = _AllocatorDestroyRangeReverse<
    allocator<list_tuple_u8_ElementOfImplCorpusType>,
    *mut list_tuple_u8_ElementOfImplCorpusType,
>;

#[cfg(feature = "unittests")]
pub type _AllocatorDestroyRangeReverse_bc38 = _AllocatorDestroyRangeReverse<allocator<list_24c3>, *mut list_24c3>;

pub type _AllocatorDestroyRangeReverse_b95e = _AllocatorDestroyRangeReverse<allocator<map_i32_i32>, *mut map_i32_i32>;

#[cfg(feature = "unittests")]
pub type _AllocatorDestroyRangeReverse_a8a8 = _AllocatorDestroyRangeReverse<
    allocator_optional_ASTNode,
    *mut __Cr_optional_695cf<ASTNode, __optional_move_base_ASTNode_0>,
>;

pub type _AllocatorDestroyRangeReverse_9f2a =
    _AllocatorDestroyRangeReverse<allocator_pair_const_i8_ptr_const_i8_ptr, *mut pair<*const i8, *const i8>>;

pub type _AllocatorDestroyRangeReverse_f62a =
    _AllocatorDestroyRangeReverse<allocator_pair_const_i8_ptr_i32, *mut pair<*const i8, i32>>;

pub type _AllocatorDestroyRangeReverse_cda7 =
    _AllocatorDestroyRangeReverse<allocator_pair_const_UseCounterFeature_i32, *mut pair<u32, i32>>;

pub type _AllocatorDestroyRangeReverse_a0bb =
    _AllocatorDestroyRangeReverse<allocator_pair_f64_usize, *mut pair<f64, usize>>;

pub type _AllocatorDestroyRangeReverse_d94d =
    _AllocatorDestroyRangeReverse<allocator_pair_const_i32_i32, *mut pair<i32, i32>>;

#[cfg(feature = "v8")]
pub type _AllocatorDestroyRangeReverse_d753 =
    _AllocatorDestroyRangeReverse<allocator_pair_i32_String16, *mut pair<i32, String16>>;

pub type _AllocatorDestroyRangeReverse_6399 =
    _AllocatorDestroyRangeReverse<allocator<pair_span_const_u8_span_const_u8>, *mut pair_span_const_u8_span_const_u8>;

pub type _AllocatorDestroyRangeReverse_96f7 =
    _AllocatorDestroyRangeReverse<allocator<pair_span_const_u8_member>, *mut pair_span_const_u8_member>;

#[cfg(feature = "redline")]
pub type _AllocatorDestroyRangeReverse_e3d9 =
    _AllocatorDestroyRangeReverse<allocator<pair_string_JsonValue>, *mut pair_string_JsonValue>;

pub type _AllocatorDestroyRangeReverse_17d7 =
    _AllocatorDestroyRangeReverse<allocator<pair_const_string_const_string>, *mut pair_const_string_const_string>;

pub type _AllocatorDestroyRangeReverse_8c5e =
    _AllocatorDestroyRangeReverse<allocator<pair_const_string_usize>, *mut pair_const_string_usize>;

#[cfg(feature = "shell")]
pub type _AllocatorDestroyRangeReverse_a10d =
    _AllocatorDestroyRangeReverse<allocator<pair_const_string_Counter_ptr>, *mut pair_const_string_Counter_ptr>;

#[cfg(feature = "unittests")]
pub type _AllocatorDestroyRangeReverse_8853 =
    _AllocatorDestroyRangeReverse<allocator<pair_string_ByteSize>, *mut pair_string_ByteSize>;

#[cfg(feature = "torque_base")]
pub type _AllocatorDestroyRangeReverse_a3a9 =
    _AllocatorDestroyRangeReverse<allocator<pair_const_string_JsonValue>, *mut pair_const_string_JsonValue>;

pub type _AllocatorDestroyRangeReverse_5fb6 =
    _AllocatorDestroyRangeReverse<allocator<pair_const_string_view_i32>, *mut pair_const_string_view_i32>;

pub type _AllocatorDestroyRangeReverse_1067 =
    _AllocatorDestroyRangeReverse<allocator<pair_string_view_string_view>, *mut pair_string_view_string_view>;

pub type _AllocatorDestroyRangeReverse_7005 =
    _AllocatorDestroyRangeReverse<allocator_pair_vector_i32_vector_i32, *mut pair<vector_i32, vector_i32>>;

#[cfg(feature = "unittests")]
pub type _AllocatorDestroyRangeReverse_e991 = _AllocatorDestroyRangeReverse<allocator<pair_3bd7>, *mut pair_3bd7>;

pub type _AllocatorDestroyRangeReverse_b088 =
    _AllocatorDestroyRangeReverse<allocator_pair_u32_f64, *mut pair<u32, f64>>;

pub type _AllocatorDestroyRangeReverse_fd7b =
    _AllocatorDestroyRangeReverse<allocator_pair_u32_u32, *mut pair<u32, u32>>;

#[cfg(feature = "v8")]
pub type _AllocatorDestroyRangeReverse_fb8e =
    _AllocatorDestroyRangeReverse<allocator<pair_u32_CallTargetVector>, *mut pair_u32_CallTargetVector>;

pub type _AllocatorDestroyRangeReverse_734f =
    _AllocatorDestroyRangeReverse<allocator_pair_usize_const_i8_ptr, *mut pair<usize, *const i8>>;

#[cfg(feature = "v8")]
pub type _AllocatorDestroyRangeReverse_0d1d =
    _AllocatorDestroyRangeReverse<allocator<pair_Global_Context_const_i8_ptr>, *mut pair_Global_Context_const_i8_ptr>;

#[cfg(feature = "shell")]
pub type _AllocatorDestroyRangeReverse_b120 =
    _AllocatorDestroyRangeReverse<allocator<pair_Global_String__Global_Module>, *mut pair_Global_String__Global_Module>;

#[cfg(feature = "v8")]
pub type _AllocatorDestroyRangeReverse_3108 = _AllocatorDestroyRangeReverse<allocator<pair_1640>, *mut pair_1640>;

#[cfg(feature = "torque_base")]
pub type _AllocatorDestroyRangeReverse_7652 =
    _AllocatorDestroyRangeReverse<allocator<pair_GenericCallable_ptr_string>, *mut pair_GenericCallable_ptr_string>;

#[cfg(feature = "testing")]
pub type _AllocatorDestroyRangeReverse_c038 =
    _AllocatorDestroyRangeReverse<allocator_pair_WasmValue_WasmValue, *mut pair<WasmValue, WasmValue>>;

#[cfg(feature = "v8")]
pub type _AllocatorDestroyRangeReverse_70a9 =
    _AllocatorDestroyRangeReverse<allocator_772a, *mut pair<String16, unique_ptr_DictionaryValue>>;

#[cfg(feature = "v8")]
pub type _AllocatorDestroyRangeReverse_aee9 =
    _AllocatorDestroyRangeReverse<allocator<__Cr_pair_fn_void_ptr_77475>, *mut __Cr_pair_fn_void_ptr_77475>;

#[cfg(feature = "redline")]
pub type _AllocatorDestroyRangeReverse_54aa =
    _AllocatorDestroyRangeReverse<allocator_ProgramPtr, *mut shared_ptr<Program, *const Program>>;

#[cfg(feature = "shell")]
pub type _AllocatorDestroyRangeReverse_3e17 =
    _AllocatorDestroyRangeReverse<allocator<shared_ptr<BackingStore>>, *mut shared_ptr<BackingStore>>;

#[cfg(feature = "v8")]
pub type _AllocatorDestroyRangeReverse_767f = _AllocatorDestroyRangeReverse<
    allocator_shared_ptr_Global_Value,
    *mut shared_ptr<Global<crate::include::v8_value::Value>>,
>;

#[cfg(feature = "v8")]
pub type _AllocatorDestroyRangeReverse_dd73 =
    _AllocatorDestroyRangeReverse<allocator<shared_ptr<StackFrame>>, *mut shared_ptr<StackFrame>>;

#[cfg(feature = "v8")]
pub type _AllocatorDestroyRangeReverse_2fbb =
    _AllocatorDestroyRangeReverse<allocator_ssub_match, *mut sub_match<__wrap_iter<*const i8>>>;

pub type _AllocatorDestroyRangeReverse_allocator_string_string_ptr =
    _AllocatorDestroyRangeReverse<allocator<basic_string<i8>>, *mut basic_string<i8>>;

pub type _AllocatorDestroyRangeReverse_23b1 =
    _AllocatorDestroyRangeReverse<allocator_string_view, *mut basic_string_view<i8, char_traits_i8>>;

#[cfg(feature = "redline")]
pub type _AllocatorDestroyRangeReverse_allocator_thread_thread_ptr =
    _AllocatorDestroyRangeReverse<allocator<thread>, *mut thread>;

pub type _AllocatorDestroyRangeReverse_3036 =
    _AllocatorDestroyRangeReverse<allocator<__Cr_tuple_39ed7<bool>>, *mut __Cr_tuple_39ed7<bool>>;

pub type _AllocatorDestroyRangeReverse_allocator_tuple_i8_tuple_i8_ptr =
    _AllocatorDestroyRangeReverse<allocator<__Cr_tuple_39ed7<i8>>, *mut __Cr_tuple_39ed7<i8>>;

#[cfg(feature = "unittests")]
pub type _AllocatorDestroyRangeReverse_1f30 =
    _AllocatorDestroyRangeReverse<allocator<tuple_const_i8_ptr_i32>, *mut tuple_const_i8_ptr_i32>;

#[cfg(feature = "v8")]
pub type _AllocatorDestroyRangeReverse_c8b2 =
    _AllocatorDestroyRangeReverse<allocator<tuple_const_i8_ptr_601b>, *mut tuple_const_i8_ptr_601b>;

#[cfg(feature = "v8")]
pub type _AllocatorDestroyRangeReverse_bf10 =
    _AllocatorDestroyRangeReverse<allocator<tuple_const_i8_ptr_0dbc>, *mut tuple_const_i8_ptr_0dbc>;

pub type _AllocatorDestroyRangeReverse_89f9 =
    _AllocatorDestroyRangeReverse<allocator<__Cr_tuple_39ed7<f64>>, *mut __Cr_tuple_39ed7<f64>>;

#[cfg(feature = "unittests")]
pub type _AllocatorDestroyRangeReverse_89c1 =
    _AllocatorDestroyRangeReverse<allocator<tuple_CopyableAny_7dda>, *mut tuple_CopyableAny_7dda>;

#[cfg(feature = "unittests")]
pub type _AllocatorDestroyRangeReverse_f755 =
    _AllocatorDestroyRangeReverse<allocator<tuple_CopyableAny_aefe>, *mut tuple_CopyableAny_aefe>;

#[cfg(feature = "unittests")]
pub type _AllocatorDestroyRangeReverse_620e =
    _AllocatorDestroyRangeReverse<allocator<tuple_CopyableAny_CopyableAny>, *mut tuple_CopyableAny_CopyableAny>;

#[cfg(feature = "unittests")]
pub type _AllocatorDestroyRangeReverse_c61f =
    _AllocatorDestroyRangeReverse<allocator<__Cr_tuple_39ed7<CopyableAny>>, *mut __Cr_tuple_39ed7<CopyableAny>>;

#[cfg(feature = "unittests")]
pub type _AllocatorDestroyRangeReverse_ce5a = _AllocatorDestroyRangeReverse<allocator<tuple_b38f>, *mut tuple_b38f>;

#[cfg(feature = "unittests")]
pub type _AllocatorDestroyRangeReverse_7eda = _AllocatorDestroyRangeReverse<allocator<tuple_1705>, *mut tuple_1705>;

#[cfg(feature = "unittests")]
pub type _AllocatorDestroyRangeReverse_8b8b = _AllocatorDestroyRangeReverse<allocator<tuple_c20e>, *mut tuple_c20e>;

#[cfg(feature = "unittests")]
pub type _AllocatorDestroyRangeReverse_51b3 = _AllocatorDestroyRangeReverse<allocator<tuple_5abf>, *mut tuple_5abf>;

#[cfg(feature = "unittests")]
pub type _AllocatorDestroyRangeReverse_5553 = _AllocatorDestroyRangeReverse<allocator<tuple_8723>, *mut tuple_8723>;

#[cfg(feature = "unittests")]
pub type _AllocatorDestroyRangeReverse_0dd9 = _AllocatorDestroyRangeReverse<allocator<tuple_59c5>, *mut tuple_59c5>;

#[cfg(feature = "unittests")]
pub type _AllocatorDestroyRangeReverse_d467 = _AllocatorDestroyRangeReverse<allocator<tuple_cefd>, *mut tuple_cefd>;

#[cfg(feature = "unittests")]
pub type _AllocatorDestroyRangeReverse_10f5 = _AllocatorDestroyRangeReverse<allocator<tuple_225c>, *mut tuple_225c>;

#[cfg(feature = "unittests")]
pub type _AllocatorDestroyRangeReverse_dc4d = _AllocatorDestroyRangeReverse<allocator<tuple_292b>, *mut tuple_292b>;

#[cfg(feature = "unittests")]
pub type _AllocatorDestroyRangeReverse_1aa0 =
    _AllocatorDestroyRangeReverse<allocator<tuple_ElementOfImplCorpusType_u8>, *mut tuple_ElementOfImplCorpusType_u8>;

pub type _AllocatorDestroyRangeReverse_d0c0 =
    _AllocatorDestroyRangeReverse<allocator<__Cr_tuple_39ed7<usize>>, *mut __Cr_tuple_39ed7<usize>>;

#[cfg(feature = "unittests")]
pub type _AllocatorDestroyRangeReverse_9776 = _AllocatorDestroyRangeReverse<
    allocator<tuple_ASTNode_CopyableAny_CopyableAny>,
    *mut tuple_ASTNode_CopyableAny_CopyableAny,
>;

#[cfg(feature = "unittests")]
pub type _AllocatorDestroyRangeReverse_9365 =
    _AllocatorDestroyRangeReverse<allocator<tuple_i32_i32_tuple_i32>, *mut tuple_i32_i32_tuple_i32>;

#[cfg(feature = "unittests")]
pub type _AllocatorDestroyRangeReverse_9b48 =
    _AllocatorDestroyRangeReverse<allocator<tuple_i32_i32_vector_u8_bool>, *mut tuple_i32_i32_vector_u8_bool>;

#[cfg(feature = "unittests")]
pub type _AllocatorDestroyRangeReverse_64bd =
    _AllocatorDestroyRangeReverse<allocator<tuple_i32_i32_vector_u8>, *mut tuple_i32_i32_vector_u8>;

pub type _AllocatorDestroyRangeReverse_9e43 =
    _AllocatorDestroyRangeReverse<allocator<__Cr_tuple_39ed7<i32>>, *mut __Cr_tuple_39ed7<i32>>;

pub type _AllocatorDestroyRangeReverse_7da3 =
    _AllocatorDestroyRangeReverse<allocator<tuple_array_i32_4>, *mut tuple_array_i32_4>;

#[cfg(feature = "unittests")]
pub type _AllocatorDestroyRangeReverse_7c13 = _AllocatorDestroyRangeReverse<
    allocator<__Cr_tuple_39ed7<list_CopyableAny>>,
    *mut __Cr_tuple_39ed7<list_CopyableAny>,
>;

#[cfg(feature = "unittests")]
pub type _AllocatorDestroyRangeReverse_2f12 =
    _AllocatorDestroyRangeReverse<allocator<tuple_list_i32_list_i32>, *mut tuple_list_i32_list_i32>;

#[cfg(feature = "unittests")]
pub type _AllocatorDestroyRangeReverse_8081 = _AllocatorDestroyRangeReverse<allocator<tuple_fff1>, *mut tuple_fff1>;

#[cfg(feature = "unittests")]
pub type _AllocatorDestroyRangeReverse_13d7 = _AllocatorDestroyRangeReverse<
    allocator<__Cr_tuple_39ed7<list_tuple_string_CopyableAny>>,
    *mut __Cr_tuple_39ed7<list_tuple_string_CopyableAny>,
>;

#[cfg(feature = "unittests")]
pub type _AllocatorDestroyRangeReverse_b003 = _AllocatorDestroyRangeReverse<allocator<tuple_4b37>, *mut tuple_4b37>;

#[cfg(feature = "unittests")]
pub type _AllocatorDestroyRangeReverse_9335 = _AllocatorDestroyRangeReverse<allocator<tuple_7018>, *mut tuple_7018>;

#[cfg(feature = "unittests")]
pub type _AllocatorDestroyRangeReverse_2d4f =
    _AllocatorDestroyRangeReverse<allocator<__Cr_tuple_39ed7<list_c801>>, *mut __Cr_tuple_39ed7<list_c801>>;

#[cfg(feature = "unittests")]
pub type _AllocatorDestroyRangeReverse_beaa = _AllocatorDestroyRangeReverse<allocator<tuple_5bd2>, *mut tuple_5bd2>;

#[cfg(feature = "unittests")]
pub type _AllocatorDestroyRangeReverse_e8bc =
    _AllocatorDestroyRangeReverse<allocator<__Cr_tuple_39ed7<list_24c3>>, *mut __Cr_tuple_39ed7<list_24c3>>;

#[cfg(feature = "unittests")]
pub type _AllocatorDestroyRangeReverse_4c2f =
    _AllocatorDestroyRangeReverse<allocator<tuple_string_CopyableAny>, *mut tuple_string_CopyableAny>;

#[cfg(feature = "unittests")]
pub type _AllocatorDestroyRangeReverse_d8c1 =
    _AllocatorDestroyRangeReverse<allocator<tuple_string_string>, *mut tuple_string_string>;

pub type _AllocatorDestroyRangeReverse_906e =
    _AllocatorDestroyRangeReverse<allocator_tuple_string, *mut __Cr_tuple_39ed7<basic_string<i8>>>;

#[cfg(feature = "unittests")]
pub type _AllocatorDestroyRangeReverse_1cd5 = _AllocatorDestroyRangeReverse<allocator<tuple_8356>, *mut tuple_8356>;

#[cfg(feature = "unittests")]
pub type _AllocatorDestroyRangeReverse_1794 = _AllocatorDestroyRangeReverse<
    allocator_tuple_tuple_CopyableAny,
    *mut __Cr_tuple_39ed7<__Cr_tuple_39ed7<CopyableAny>>,
>;

pub type _AllocatorDestroyRangeReverse_f5ad =
    _AllocatorDestroyRangeReverse<allocator_419f, *mut __Cr_tuple_39ed7<__Cr_tuple_39ed7<usize>>>;

#[cfg(feature = "unittests")]
pub type _AllocatorDestroyRangeReverse_8c1b =
    _AllocatorDestroyRangeReverse<allocator<__Cr_tuple_39ed7<tuple_fff1>>, *mut __Cr_tuple_39ed7<tuple_fff1>>;

#[cfg(feature = "unittests")]
pub type _AllocatorDestroyRangeReverse_d103 =
    _AllocatorDestroyRangeReverse<allocator<__Cr_tuple_39ed7<tuple_f893>>, *mut __Cr_tuple_39ed7<tuple_f893>>;

#[cfg(feature = "unittests")]
pub type _AllocatorDestroyRangeReverse_893e = _AllocatorDestroyRangeReverse<
    allocator<__Cr_tuple_39ed7<variant_i8_ElementOfImplCorpusType>>,
    *mut __Cr_tuple_39ed7<variant_i8_ElementOfImplCorpusType>,
>;

#[cfg(feature = "unittests")]
pub type _AllocatorDestroyRangeReverse_63e7 = _AllocatorDestroyRangeReverse<allocator<tuple_7caf>, *mut tuple_7caf>;

#[cfg(feature = "unittests")]
pub type _AllocatorDestroyRangeReverse_9321 =
    _AllocatorDestroyRangeReverse<allocator<__Cr_tuple_39ed7<variant_09ab>>, *mut __Cr_tuple_39ed7<variant_09ab>>;

#[cfg(feature = "unittests")]
pub type _AllocatorDestroyRangeReverse_00c8 = _AllocatorDestroyRangeReverse<allocator<tuple_d73d>, *mut tuple_d73d>;

#[cfg(feature = "unittests")]
pub type _AllocatorDestroyRangeReverse_5cbb = _AllocatorDestroyRangeReverse<allocator<tuple_f893>, *mut tuple_f893>;

#[cfg(feature = "unittests")]
pub type _AllocatorDestroyRangeReverse_63d1 = _AllocatorDestroyRangeReverse<
    allocator<__Cr_tuple_39ed7<variant_ExitCodeT_SignalT>>,
    *mut __Cr_tuple_39ed7<variant_ExitCodeT_SignalT>,
>;

#[cfg(feature = "unittests")]
pub type _AllocatorDestroyRangeReverse_d6ec =
    _AllocatorDestroyRangeReverse<allocator<tuple_vector_i32_i32>, *mut tuple_vector_i32_i32>;

#[cfg(feature = "unittests")]
pub type _AllocatorDestroyRangeReverse_846c =
    _AllocatorDestroyRangeReverse<allocator<tuple_u8_ElementOfImplCorpusType>, *mut tuple_u8_ElementOfImplCorpusType>;

pub type _AllocatorDestroyRangeReverse_0e1a =
    _AllocatorDestroyRangeReverse<allocator<__Cr_tuple_39ed7<u32>>, *mut __Cr_tuple_39ed7<u32>>;

#[cfg(feature = "shell")]
pub type _AllocatorDestroyRangeReverse_8ad0 =
    _AllocatorDestroyRangeReverse<allocator<tuple_Global_Promise_67ea>, *mut tuple_Global_Promise_67ea>;

pub type _AllocatorDestroyRangeReverse_54c5 =
    _AllocatorDestroyRangeReverse<allocator<__Cr_unique_ptr_Task_abff1>, *mut __Cr_unique_ptr_Task_abff1>;

#[cfg(feature = "v8")]
pub type _AllocatorDestroyRangeReverse_7606 =
    _AllocatorDestroyRangeReverse<allocator<unordered_map_9342>, *mut unordered_map_9342>;

#[cfg(feature = "unittests")]
pub type _AllocatorDestroyRangeReverse_c3e3 =
    _AllocatorDestroyRangeReverse<allocator<variant_CopyableAny_dc04>, *mut variant_CopyableAny_dc04>;

#[cfg(feature = "unittests")]
pub type _AllocatorDestroyRangeReverse_68ab =
    _AllocatorDestroyRangeReverse<allocator<variant_CopyableAny_f486>, *mut variant_CopyableAny_f486>;

#[cfg(feature = "unittests")]
pub type _AllocatorDestroyRangeReverse_ab7a = _AllocatorDestroyRangeReverse<allocator<variant_ede0>, *mut variant_ede0>;

#[cfg(feature = "unittests")]
pub type _AllocatorDestroyRangeReverse_2329 = _AllocatorDestroyRangeReverse<allocator<variant_d3fa>, *mut variant_d3fa>;

#[cfg(feature = "unittests")]
pub type _AllocatorDestroyRangeReverse_4fa2 = _AllocatorDestroyRangeReverse<allocator<variant_e1d0>, *mut variant_e1d0>;

#[cfg(feature = "unittests")]
pub type _AllocatorDestroyRangeReverse_5c43 = _AllocatorDestroyRangeReverse<allocator<variant_09ab>, *mut variant_09ab>;

#[cfg(feature = "unittests")]
pub type _AllocatorDestroyRangeReverse_6314 = _AllocatorDestroyRangeReverse<allocator<variant_00fe>, *mut variant_00fe>;

#[cfg(feature = "unittests")]
pub type _AllocatorDestroyRangeReverse_8d33 = _AllocatorDestroyRangeReverse<allocator<variant_1f78>, *mut variant_1f78>;

#[cfg(feature = "unittests")]
pub type _AllocatorDestroyRangeReverse_8f5f =
    _AllocatorDestroyRangeReverse<allocator<__Cr_vector_Edge_d92ad>, *mut __Cr_vector_Edge_d92ad>;

pub type _AllocatorDestroyRangeReverse_35db = _AllocatorDestroyRangeReverse<allocator<vector_i32>, *mut vector_i32>;

pub type _AllocatorDestroyRangeReverse_1653 =
    _AllocatorDestroyRangeReverse<allocator<vector_string>, *mut vector_string>;

pub type _AllocatorDestroyRangeReverse_d4e8 =
    _AllocatorDestroyRangeReverse<allocator<vector_JsType>, *mut vector_JsType>;

pub type _AllocatorDestroyRangeReverse_2bd5 = _AllocatorDestroyRangeReverse<allocator<vector_u16>, *mut vector_u16>;

#[cfg(feature = "v8")]
pub type _AllocatorDestroyRangeReverse_8336 =
    _AllocatorDestroyRangeReverse<allocator<vector_ValueType>, *mut vector_ValueType>;

#[cfg(feature = "unittests")]
pub type _AllocatorDestroyRangeReverse_2159 =
    _AllocatorDestroyRangeReverse<allocator<Matcher_i32_ref>, *mut Matcher_i32_ref>;

#[cfg(feature = "unittests")]
pub type _AllocatorDestroyRangeReverse_786a = _AllocatorDestroyRangeReverse<allocator<Matcher_f37d>, *mut Matcher_f37d>;

#[cfg(feature = "unittests")]
pub type _AllocatorDestroyRangeReverse_918c =
    _AllocatorDestroyRangeReverse<allocator<Matcher_string_ref>, *mut Matcher_string_ref>;

#[cfg(feature = "unittests")]
pub type _AllocatorDestroyRangeReverse_5313 =
    _AllocatorDestroyRangeReverse<allocator_Matcher_u8_ref, *mut Matcher<*const u8, u8>>;

#[cfg(feature = "unittests")]
pub type _AllocatorDestroyRangeReverse_5183 =
    _AllocatorDestroyRangeReverse<allocator_Matcher_u32_ref, *mut Matcher<*const u32, u32>>;

#[cfg(feature = "unittests")]
pub type _AllocatorDestroyRangeReverse_0e41 =
    _AllocatorDestroyRangeReverse<allocator_Matcher_u16_ref, *mut Matcher<*const u16, u16>>;

#[cfg(feature = "unittests")]
pub type _AllocatorDestroyRangeReverse_fe70 =
    _AllocatorDestroyRangeReverse<allocator<Matcher_TryAbortResult_ref>, *mut Matcher_TryAbortResult_ref>;

#[cfg(feature = "unittests")]
pub type _AllocatorDestroyRangeReverse_ded5 = _AllocatorDestroyRangeReverse<
    allocator_Matcher_BasicBlock_ptr_ref,
    *mut Matcher<*const *mut BasicBlock, *mut BasicBlock>,
>;

#[cfg(feature = "unittests")]
pub type _AllocatorDestroyRangeReverse_770f = _AllocatorDestroyRangeReverse<
    allocator<Matcher<*mut crate::src::compiler::node::Node>>,
    *mut Matcher<*mut crate::src::compiler::node::Node>,
>;

#[cfg(feature = "unittests")]
pub type _AllocatorDestroyRangeReverse_340c = _AllocatorDestroyRangeReverse<
    allocator_Matcher_Node_ptr_ref,
    *mut Matcher<*const *mut crate::src::compiler::node::Node, *mut crate::src::compiler::node::Node>,
>;

#[cfg(feature = "testing")]
pub type _AllocatorDestroyRangeReverse_414a =
    _AllocatorDestroyRangeReverse<allocator<TestPartResult>, *mut TestPartResult>;

#[cfg(feature = "testing")]
pub type _AllocatorDestroyRangeReverse_7fed = _AllocatorDestroyRangeReverse<allocator<TestProperty>, *mut TestProperty>;

#[cfg(feature = "unittests")]
pub type _AllocatorDestroyRangeReverse_6eb6 = _AllocatorDestroyRangeReverse<
    __Cr_allocator_InstantiationInfo_1058b,
    *mut ParameterizedTestSuiteInfo_InstantiationInfo<RandomNumberGeneratorTest, i32>,
>;

#[cfg(feature = "unittests")]
pub type _AllocatorDestroyRangeReverse_e5d7 = _AllocatorDestroyRangeReverse<
    __Cr_allocator_InstantiationInfo_f7089,
    *mut ParameterizedTestSuiteInfo_InstantiationInfo<BytecodeVerifierForbiddenRuntimeFunctionTest, Runtime_FunctionId>,
>;

#[cfg(feature = "unittests")]
pub type _AllocatorDestroyRangeReverse_c810 = _AllocatorDestroyRangeReverse<
    __Cr_allocator_InstantiationInfo_c6a93,
    *mut ParameterizedTestSuiteInfo_InstantiationInfo<ExperimentalFlagImplicationTest, FlagAndName>,
>;

#[cfg(feature = "unittests")]
pub type _AllocatorDestroyRangeReverse_df2c = _AllocatorDestroyRangeReverse<
    __Cr_allocator_InstantiationInfo_4c001,
    *mut ParameterizedTestSuiteInfo_InstantiationInfo<MicrotaskQueueTest, MicrotaskQueueTestConfig>,
>;

#[cfg(feature = "unittests")]
pub type _AllocatorDestroyRangeReverse_d880 = _AllocatorDestroyRangeReverse<
    __Cr_allocator_InstantiationInfo_d342d,
    *mut ParameterizedTestSuiteInfo_InstantiationInfo<SlotConstraintTest, tuple_ParameterType_i32>,
>;

#[cfg(feature = "unittests")]
pub type _AllocatorDestroyRangeReverse_c25d = _AllocatorDestroyRangeReverse<
    __Cr_allocator_InstantiationInfo_a0773,
    *mut ParameterizedTestSuiteInfo_InstantiationInfo<CommonSharedOperatorTest, SharedOperator>,
>;

#[cfg(feature = "unittests")]
pub type _AllocatorDestroyRangeReverse_76d9 = _AllocatorDestroyRangeReverse<
    __Cr_allocator_InstantiationInfo_4d724,
    *mut ParameterizedTestSuiteInfo_InstantiationInfo<
        JSSharedOperatorTest,
        crate::test_::unittests::compiler::js_operator_unittest::SharedOperator,
    >,
>;

#[cfg(feature = "unittests")]
pub type _AllocatorDestroyRangeReverse_425d = _AllocatorDestroyRangeReverse<
    __Cr_allocator_InstantiationInfo_77d43,
    *mut ParameterizedTestSuiteInfo_InstantiationInfo<MachineLoadOperatorTest, tuple_ce01>,
>;

#[cfg(feature = "unittests")]
pub type _AllocatorDestroyRangeReverse_bcf8 = _AllocatorDestroyRangeReverse<
    __Cr_allocator_InstantiationInfo_4a470,
    *mut ParameterizedTestSuiteInfo_InstantiationInfo<MachineStoreOperatorTest, tuple_d5eb>,
>;

#[cfg(feature = "unittests")]
pub type _AllocatorDestroyRangeReverse_b35a = _AllocatorDestroyRangeReverse<
    __Cr_allocator_InstantiationInfo_d04da,
    *mut ParameterizedTestSuiteInfo_InstantiationInfo<SimplifiedElementAccessOperatorTest, ElementAccess>,
>;

#[cfg(feature = "unittests")]
pub type _AllocatorDestroyRangeReverse_5627 = _AllocatorDestroyRangeReverse<
    __Cr_allocator_InstantiationInfo_4c1fc,
    *mut ParameterizedTestSuiteInfo_InstantiationInfo<SimplifiedPureOperatorTest, PureOperator>,
>;

#[cfg(feature = "unittests")]
pub type _AllocatorDestroyRangeReverse_cf78 = _AllocatorDestroyRangeReverse<
    __Cr_allocator_InstantiationInfo_c19dc,
    *mut ParameterizedTestSuiteInfo_InstantiationInfo<LoopUnrollingAnalyzerSmallLoopTest, BoundedLoop>,
>;

#[cfg(feature = "unittests")]
pub type _AllocatorDestroyRangeReverse_997f = _AllocatorDestroyRangeReverse<
    __Cr_allocator_InstantiationInfo_c462e,
    *mut ParameterizedTestSuiteInfo_InstantiationInfo<LoopUnrollingAnalyzerPartialUnrollTest, BoundedPartialLoop>,
>;

#[cfg(feature = "unittests")]
pub type _AllocatorDestroyRangeReverse_79dc = _AllocatorDestroyRangeReverse<
    __Cr_allocator_InstantiationInfo_c37ff,
    *mut ParameterizedTestSuiteInfo_InstantiationInfo<
        TurboshaftInstructionSelectorTestWithParam_MachineType,
        MachineType,
    >,
>;

#[cfg(feature = "unittests")]
pub type _AllocatorDestroyRangeReverse_38bb = _AllocatorDestroyRangeReverse<
    __Cr_allocator_InstantiationInfo_b4e96,
    *mut ParameterizedTestSuiteInfo_InstantiationInfo<
        TurboshaftInstructionSelectorChangeUint32ToUint64Test,
        BinaryOperation,
    >,
>;

#[cfg(feature = "unittests")]
pub type _AllocatorDestroyRangeReverse_89c6 = _AllocatorDestroyRangeReverse<
    __Cr_allocator_InstantiationInfo_1c79e,
    *mut ParameterizedTestSuiteInfo_InstantiationInfo<
        TurboshaftInstructionSelectorChangeInt32ToInt64Test,
        LoadWithToInt64Extension,
    >,
>;

#[cfg(feature = "unittests")]
pub type _AllocatorDestroyRangeReverse_02cd = _AllocatorDestroyRangeReverse<
    __Cr_allocator_InstantiationInfo_57bc6,
    *mut ParameterizedTestSuiteInfo_InstantiationInfo<
        TurboshaftInstructionSelectorElidedChangeUint32ToUint64Test,
        MachInst2,
    >,
>;

#[cfg(feature = "unittests")]
pub type _AllocatorDestroyRangeReverse_968f = _AllocatorDestroyRangeReverse<
    __Cr_allocator_InstantiationInfo_6feea,
    *mut ParameterizedTestSuiteInfo_InstantiationInfo<TurboshaftInstructionSelectorMemoryAccessTest, MemoryAccess>,
>;

#[cfg(feature = "unittests")]
pub type _AllocatorDestroyRangeReverse_e26f = _AllocatorDestroyRangeReverse<
    __Cr_allocator_InstantiationInfo_8782a,
    *mut ParameterizedTestSuiteInfo_InstantiationInfo<TurboshaftInstructionSelectorAddSub128Test, AddOrSub128>,
>;

#[cfg(feature = "unittests")]
pub type _AllocatorDestroyRangeReverse_765c = _AllocatorDestroyRangeReverse<
    __Cr_allocator_InstantiationInfo_e7b66,
    *mut ParameterizedTestSuiteInfo_InstantiationInfo<TurboshaftInstructionSelectorSIMDArchShuffleTest, ArchShuffle>,
>;

#[cfg(feature = "unittests")]
pub type _AllocatorDestroyRangeReverse_9a08 = _AllocatorDestroyRangeReverse<
    __Cr_allocator_InstantiationInfo_272bc,
    *mut ParameterizedTestSuiteInfo_InstantiationInfo<
        TurboshaftInstructionSelectorBranchIfOverflowTest,
        OverflowBinopOp,
    >,
>;

#[cfg(feature = "unittests")]
pub type _AllocatorDestroyRangeReverse_93da = _AllocatorDestroyRangeReverse<
    __Cr_allocator_InstantiationInfo_c0681,
    *mut ParameterizedTestSuiteInfo_InstantiationInfo<
        TurboshaftInstructionSelectorSIMDShuffleWithZeroInputTest,
        ShuffleWithZeroInput,
    >,
>;

#[cfg(feature = "unittests")]
pub type _AllocatorDestroyRangeReverse_9491 = _AllocatorDestroyRangeReverse<
    __Cr_allocator_InstantiationInfo_2ca35,
    *mut ParameterizedTestSuiteInfo_InstantiationInfo<
        TurboshaftInstructionSelectorSIMDSwizzleConstantTest,
        SwizzleConstants,
    >,
>;

#[cfg(feature = "unittests")]
pub type _AllocatorDestroyRangeReverse_0181 = _AllocatorDestroyRangeReverse<
    __Cr_allocator_InstantiationInfo_b09ba,
    *mut ParameterizedTestSuiteInfo_InstantiationInfo<BytecodeGeneratorTest, path>,
>;

#[cfg(feature = "unittests")]
pub type _AllocatorDestroyRangeReverse_0809 = _AllocatorDestroyRangeReverse<
    __Cr_allocator_InstantiationInfo_2600a,
    *mut ParameterizedTestSuiteInfo_InstantiationInfo<SourcePositionTest, tuple_i32_TestCaseData>,
>;

#[cfg(feature = "unittests")]
pub type _AllocatorDestroyRangeReverse_4099 = _AllocatorDestroyRangeReverse<
    __Cr_allocator_InstantiationInfo_ccda7,
    *mut ParameterizedTestSuiteInfo_InstantiationInfo<
        FunctionBodyDecoderTestAtomicInvalid,
        tuple_ValueType_bool_SharedFlag,
    >,
>;

#[cfg(feature = "unittests")]
pub type _AllocatorDestroyRangeReverse_832a = _AllocatorDestroyRangeReverse<
    __Cr_allocator_InstantiationInfo_9bea0,
    *mut ParameterizedTestSuiteInfo_InstantiationInfo<
        FunctionBodyDecoderTestAtomicInvalidPacked,
        tuple_ValueType_SharedFlag,
    >,
>;

#[cfg(feature = "unittests")]
pub type _AllocatorDestroyRangeReverse_5362 = _AllocatorDestroyRangeReverse<
    __Cr_allocator_InstantiationInfo_4cebd,
    *mut ParameterizedTestSuiteInfo_InstantiationInfo<
        FunctionBodyDecoderTestAtomicRMWInvalid,
        tuple_ValueType_bool_SharedFlag,
    >,
>;

#[cfg(feature = "unittests")]
pub type _AllocatorDestroyRangeReverse_a0cf = _AllocatorDestroyRangeReverse<
    __Cr_allocator_InstantiationInfo_6e622,
    *mut ParameterizedTestSuiteInfo_InstantiationInfo<FunctionBodyDecoderTestOnBothMemoryTypes, AddressType>,
>;

#[cfg(feature = "unittests")]
pub type _AllocatorDestroyRangeReverse_d726 = _AllocatorDestroyRangeReverse<
    __Cr_allocator_InstantiationInfo_60d85,
    *mut ParameterizedTestSuiteInfo_InstantiationInfo<FunctionBodyDecoderTestTable64, AddressType>,
>;

#[cfg(feature = "unittests")]
pub type _AllocatorDestroyRangeReverse_0dd7 = _AllocatorDestroyRangeReverse<
    __Cr_allocator_InstantiationInfo_e6f6c,
    *mut ParameterizedTestSuiteInfo_InstantiationInfo<
        ParameterizedMemoryProtectionTestWithSignalHandling,
        tuple_bool_bool,
    >,
>;

#[cfg(feature = "unittests")]
pub type _AllocatorDestroyRangeReverse_b649 = _AllocatorDestroyRangeReverse<
    __Cr_allocator_InstantiationInfo_4e9d8,
    *mut ParameterizedTestSuiteInfo_InstantiationInfo<TrapHandlerTest, TrapHandlerStyle>,
>;

#[cfg(feature = "unittests")]
pub type _AllocatorDestroyRangeReverse_045f = _AllocatorDestroyRangeReverse<
    __Cr_allocator_InstantiationInfo_43040,
    *mut ParameterizedTestSuiteInfo_InstantiationInfo<WasmUseCounterTest, CompileType>,
>;

#[cfg(feature = "testing")]
pub type _AllocatorDestroyRangeReverse_9157 = _AllocatorDestroyRangeReverse<allocator<TraceInfo>, *mut TraceInfo>;

pub type _AllocatorDestroyRangeReverse_allocator_u8_u8_ptr = _AllocatorDestroyRangeReverse<allocator<u8>, *mut u8>;

pub type _AllocatorDestroyRangeReverse_allocator_u32_u32_ptr = _AllocatorDestroyRangeReverse<allocator<u32>, *mut u32>;

pub type _AllocatorDestroyRangeReverse_allocator_usize_usize_ptr =
    _AllocatorDestroyRangeReverse<allocator<usize>, *mut usize>;

#[cfg(feature = "unittests")]
pub type _AllocatorDestroyRangeReverse_6cb2 =
    _AllocatorDestroyRangeReverse<allocator<SourceModuleSpec>, *mut SourceModuleSpec>;

#[cfg(feature = "shell")]
pub type _AllocatorDestroyRangeReverse_50d9 = _AllocatorDestroyRangeReverse<allocator<BundlePart>, *mut BundlePart>;

#[cfg(feature = "v8")]
pub type _AllocatorDestroyRangeReverse_fb76 =
    _AllocatorDestroyRangeReverse<allocator<CompiledWasmModule>, *mut CompiledWasmModule>;

#[cfg(feature = "v8")]
pub type _AllocatorDestroyRangeReverse_f658 =
    _AllocatorDestroyRangeReverse<allocator<CpuProfileDeoptInfo>, *mut CpuProfileDeoptInfo>;

#[cfg(feature = "v8")]
pub type _AllocatorDestroyRangeReverse_13b5 =
    _AllocatorDestroyRangeReverse<allocator<Global<ArrayBuffer>>, *mut Global<ArrayBuffer>>;

#[cfg(feature = "testing")]
pub type _AllocatorDestroyRangeReverse_10b1 =
    _AllocatorDestroyRangeReverse<allocator<Global<Context>>, *mut Global<Context>>;

#[cfg(feature = "unittests")]
pub type _AllocatorDestroyRangeReverse_9da7 =
    _AllocatorDestroyRangeReverse<allocator<Global<Module>>, *mut Global<Module>>;

#[cfg(feature = "v8")]
pub type _AllocatorDestroyRangeReverse_2a0f = _AllocatorDestroyRangeReverse<
    allocator<Global<crate::include::v8_object::Object>>,
    *mut Global<crate::include::v8_object::Object>,
>;

#[cfg(feature = "shell")]
pub type _AllocatorDestroyRangeReverse_c4bc =
    _AllocatorDestroyRangeReverse<allocator<Global<SharedArrayBuffer>>, *mut Global<SharedArrayBuffer>>;

#[cfg(feature = "v8")]
pub type _AllocatorDestroyRangeReverse_6a84 = _AllocatorDestroyRangeReverse<
    allocator<Global<crate::include::v8_primitive::String_>>,
    *mut Global<crate::include::v8_primitive::String_>,
>;

#[cfg(feature = "shell")]
pub type _AllocatorDestroyRangeReverse_a04a =
    _AllocatorDestroyRangeReverse<allocator<Global<WasmModuleObject>>, *mut Global<WasmModuleObject>>;

#[cfg(feature = "v8")]
pub type _AllocatorDestroyRangeReverse_f7b5 =
    _AllocatorDestroyRangeReverse<allocator<Global<Script>>, *mut Global<Script>>;

#[cfg(feature = "shell")]
pub type _AllocatorDestroyRangeReverse_allocator_Realm_Realm_ptr =
    _AllocatorDestroyRangeReverse<allocator<Realm>, *mut Realm>;

#[cfg(feature = "unittests")]
pub type _AllocatorDestroyRangeReverse_05d1 = _AllocatorDestroyRangeReverse<
    allocator<TracedReference<crate::include::v8_object::Object>>,
    *mut TracedReference<crate::include::v8_object::Object>,
>;

pub type _AllocatorDestroyRangeReverse_184e =
    _AllocatorDestroyRangeReverse<allocator<OS_SharedLibraryAddress>, *mut OS_SharedLibraryAddress>;

#[cfg(feature = "v8")]
pub type _AllocatorDestroyRangeReverse_41dc =
    _AllocatorDestroyRangeReverse<allocator<UniqueArray<i8>>, *mut UniqueArray<i8>>;

#[cfg(feature = "v8")]
pub type _AllocatorDestroyRangeReverse_allocator_Part_Part_ptr =
    _AllocatorDestroyRangeReverse<allocator<Part>, *mut Part>;

#[cfg(feature = "v8")]
pub type _AllocatorDestroyRangeReverse_2c07 = _AllocatorDestroyRangeReverse<allocator<PatternData>, *mut PatternData>;

#[cfg(feature = "v8")]
pub type _AllocatorDestroyRangeReverse_3624 = _AllocatorDestroyRangeReverse<allocator<PatternItem>, *mut PatternItem>;

#[cfg(feature = "v8")]
pub type _AllocatorDestroyRangeReverse_a5f8 = _AllocatorDestroyRangeReverse<allocator<PatternMap>, *mut PatternMap>;

#[cfg(feature = "unittests")]
pub type _AllocatorDestroyRangeReverse_0efc =
    _AllocatorDestroyRangeReverse<allocator<SnapshotSourceScopeData>, *mut SnapshotSourceScopeData>;

#[cfg(feature = "unittests")]
pub type _AllocatorDestroyRangeReverse_d958 =
    _AllocatorDestroyRangeReverse<allocator<VariableDefinition>, *mut VariableDefinition>;

#[cfg(feature = "v8")]
pub type __Cr__AllocatorDestroyRangeReverse_allocator_Chunk_Chunk_ptr_03074 =
    _AllocatorDestroyRangeReverse<allocator<ChunkedStream_Chunk<u8>>, *mut ChunkedStream_Chunk<u8>>;

#[cfg(feature = "v8")]
pub type __Cr__AllocatorDestroyRangeReverse_allocator_Chunk_Chunk_ptr_c4cd3 =
    _AllocatorDestroyRangeReverse<allocator<ChunkedStream_Chunk<u16>>, *mut ChunkedStream_Chunk<u16>>;

#[cfg(feature = "v8")]
pub type _AllocatorDestroyRangeReverse_b4e1 =
    _AllocatorDestroyRangeReverse<allocator<CodeCommentEntry>, *mut CodeCommentEntry>;

#[cfg(feature = "tests")]
pub type __Cr__AllocatorDestroyRangeReverse_allocator_Chunk_Chunk_ptr_4745a =
    _AllocatorDestroyRangeReverse<allocator<Collector_Chunk<i8>>, *mut Collector_Chunk<i8>>;

#[cfg(feature = "unittests")]
pub type __Cr__AllocatorDestroyRangeReverse_allocator_Chunk_Chunk_ptr_dcea4 =
    _AllocatorDestroyRangeReverse<allocator<Collector_Chunk<i32>>, *mut Collector_Chunk<i32>>;

#[cfg(feature = "v8")]
pub type _AllocatorDestroyRangeReverse_44dd =
    _AllocatorDestroyRangeReverse<allocator<ContextWorklistPair>, *mut ContextWorklistPair>;

#[cfg(feature = "v8")]
pub type _AllocatorDestroyRangeReverse_1f3a =
    _AllocatorDestroyRangeReverse<allocator<CoverageFunction>, *mut CoverageFunction>;

#[cfg(feature = "v8")]
pub type _AllocatorDestroyRangeReverse_0e3e =
    _AllocatorDestroyRangeReverse<allocator<CoverageScript>, *mut CoverageScript>;

#[cfg(feature = "v8")]
pub type _AllocatorDestroyRangeReverse_8016 = _AllocatorDestroyRangeReverse<
    allocator<DebugEvaluate_ContextBuilder_ContextChainElement>,
    *mut DebugEvaluate_ContextBuilder_ContextChainElement,
>;

#[cfg(feature = "v8")]
pub type _AllocatorDestroyRangeReverse_ed30 =
    _AllocatorDestroyRangeReverse<allocator<DeferredFinalizationJobData>, *mut DeferredFinalizationJobData>;

#[cfg(feature = "v8")]
pub type _AllocatorDestroyRangeReverse_939f =
    _AllocatorDestroyRangeReverse<allocator<JsonParser_JsonContinuation<u8>>, *mut JsonParser_JsonContinuation<u8>>;

#[cfg(feature = "v8")]
pub type _AllocatorDestroyRangeReverse_b2be =
    _AllocatorDestroyRangeReverse<allocator<JsonParser_JsonContinuation<u16>>, *mut JsonParser_JsonContinuation<u16>>;

#[cfg(feature = "v8")]
pub type _AllocatorDestroyRangeReverse_98d5 =
    _AllocatorDestroyRangeReverse<allocator<MemoryPool_PooledVirtualMemory>, *mut MemoryPool_PooledVirtualMemory>;

#[cfg(feature = "v8")]
pub type _AllocatorDestroyRangeReverse_a3b7 =
    _AllocatorDestroyRangeReverse<allocator<PerClientSafepointData>, *mut PerClientSafepointData>;

#[cfg(feature = "v8")]
pub type _AllocatorDestroyRangeReverse_bb55 = _AllocatorDestroyRangeReverse<allocator<PooledPage>, *mut PooledPage>;

#[cfg(feature = "cctest")]
pub type _AllocatorDestroyRangeReverse_fe83 =
    _AllocatorDestroyRangeReverse<allocator<RegexParser_SymbolVectorElem>, *mut RegexParser_SymbolVectorElem>;

#[cfg(feature = "v8")]
pub type __Cr__AllocatorDestroyRangeReverse_allocator_Chunk_Chunk_ptr_efab9 =
    _AllocatorDestroyRangeReverse<allocator<Utf8ExternalStreamingStream_Chunk>, *mut Utf8ExternalStreamingStream_Chunk>;

#[cfg(feature = "v8")]
pub type _AllocatorDestroyRangeReverse_e20c =
    _AllocatorDestroyRangeReverse<allocator<VirtualMemory>, *mut VirtualMemory>;

#[cfg(feature = "debug_helper")]
pub type _AllocatorDestroyRangeReverse_7794 = _AllocatorDestroyRangeReverse<allocator<TypedObject>, *mut TypedObject>;

#[cfg(feature = "unittests")]
pub type _AllocatorDestroyRangeReverse_9b64 = _AllocatorDestroyRangeReverse<allocator<GoldenCase>, *mut GoldenCase>;

#[cfg(feature = "unittests")]
pub type _AllocatorDestroyRangeReverse_3c96 = _AllocatorDestroyRangeReverse<allocator<TestCaseData>, *mut TestCaseData>;

#[cfg(feature = "v8")]
pub type _AllocatorDestroyRangeReverse_362c = _AllocatorDestroyRangeReverse<
    allocator<LiveRangeAndNextUseProcessor_LoopUsedNodes>,
    *mut LiveRangeAndNextUseProcessor_LoopUsedNodes,
>;

#[cfg(feature = "torque_base")]
pub type _AllocatorDestroyRangeReverse_0e26 = _AllocatorDestroyRangeReverse<allocator<Annotation>, *mut Annotation>;

#[cfg(feature = "torque_base")]
pub type _AllocatorDestroyRangeReverse_allocator_BitField_BitField_ptr =
    _AllocatorDestroyRangeReverse<allocator<BitField>, *mut BitField>;

#[cfg(feature = "torque_base")]
pub type _AllocatorDestroyRangeReverse_2935 =
    _AllocatorDestroyRangeReverse<allocator<ClassFieldExpression>, *mut ClassFieldExpression>;

#[cfg(feature = "torque_base")]
pub type _AllocatorDestroyRangeReverse_9be8 =
    _AllocatorDestroyRangeReverse<allocator<ConditionalAnnotation>, *mut ConditionalAnnotation>;

#[cfg(feature = "torque_base")]
pub type __Cr__AllocatorDestroyRangeReverse_allocator_Entry_Entry_ptr_522d2 =
    _AllocatorDestroyRangeReverse<allocator<EnumDescription_Entry>, *mut EnumDescription_Entry>;

#[cfg(feature = "torque_base")]
pub type _AllocatorDestroyRangeReverse_a9cb =
    _AllocatorDestroyRangeReverse<allocator<EnumDescription>, *mut EnumDescription>;

#[cfg(feature = "torque_base")]
pub type _AllocatorDestroyRangeReverse_9d57 = _AllocatorDestroyRangeReverse<allocator<EnumEntry>, *mut EnumEntry>;

#[cfg(feature = "torque_base")]
pub type _AllocatorDestroyRangeReverse_allocator_Field_Field_ptr =
    _AllocatorDestroyRangeReverse<allocator<crate::src::torque::types::Field>, *mut crate::src::torque::types::Field>;

#[cfg(feature = "torque_base")]
pub type _AllocatorDestroyRangeReverse_eb67 =
    _AllocatorDestroyRangeReverse<allocator<GlobalContext_KytheInlineMetadata>, *mut GlobalContext_KytheInlineMetadata>;

#[cfg(feature = "torque_base")]
pub type _AllocatorDestroyRangeReverse_acf6 = _AllocatorDestroyRangeReverse<allocator<Instruction>, *mut Instruction>;

#[cfg(feature = "torque_base")]
pub type _AllocatorDestroyRangeReverse_e252 =
    _AllocatorDestroyRangeReverse<allocator<LabelAndTypes>, *mut LabelAndTypes>;

#[cfg(feature = "torque_base")]
pub type _AllocatorDestroyRangeReverse_80ea =
    _AllocatorDestroyRangeReverse<allocator<LabelDeclaration>, *mut LabelDeclaration>;

#[cfg(feature = "torque_base")]
pub type _AllocatorDestroyRangeReverse_40bd = _AllocatorDestroyRangeReverse<allocator<ParseResult>, *mut ParseResult>;

#[cfg(feature = "torque_base")]
pub type _AllocatorDestroyRangeReverse_d905 = _AllocatorDestroyRangeReverse<allocator<Signature>, *mut Signature>;

#[cfg(feature = "torque_base")]
pub type _AllocatorDestroyRangeReverse_7fb3 =
    _AllocatorDestroyRangeReverse<allocator<TorqueMessage>, *mut TorqueMessage>;

#[cfg(feature = "torque_base")]
pub type _AllocatorDestroyRangeReverse_8d96 = _AllocatorDestroyRangeReverse<allocator<TypeChecker>, *mut TypeChecker>;

#[cfg(feature = "torque_base")]
pub type _AllocatorDestroyRangeReverse_0ac5 = _AllocatorDestroyRangeReverse<allocator<VisitResult>, *mut VisitResult>;

#[cfg(feature = "torque_base")]
pub type _AllocatorDestroyRangeReverse_ed95 =
    _AllocatorDestroyRangeReverse<allocator<Function_Parameter>, *mut Function_Parameter>;

#[cfg(feature = "torque_base")]
pub type _AllocatorDestroyRangeReverse_0965 =
    _AllocatorDestroyRangeReverse<allocator<TemplateParameter>, *mut TemplateParameter>;

#[cfg(feature = "torque_base")]
pub type _AllocatorDestroyRangeReverse_6ada = _AllocatorDestroyRangeReverse<
    allocator<crate::src::torque::ls::json::JsonValue>,
    *mut crate::src::torque::ls::json::JsonValue,
>;

#[cfg(feature = "unittests")]
pub type _AllocatorDestroyRangeReverse_9195 =
    _AllocatorDestroyRangeReverse<allocator<BreakHandler_BreakPoint>, *mut BreakHandler_BreakPoint>;

#[cfg(feature = "unittests")]
pub type _AllocatorDestroyRangeReverse_cf76 = _AllocatorDestroyRangeReverse<
    allocator<CollectValuesBreakHandler_BreakpointValues>,
    *mut CollectValuesBreakHandler_BreakpointValues,
>;

#[cfg(feature = "v8")]
pub type _AllocatorDestroyRangeReverse_dd4f = _AllocatorDestroyRangeReverse<
    allocator<DebugSideTableBuilder_EntryBuilder>,
    *mut DebugSideTableBuilder_EntryBuilder,
>;

#[cfg(feature = "unittests")]
pub type _AllocatorDestroyRangeReverse_5eb5 =
    _AllocatorDestroyRangeReverse<allocator<DebugSideTableEntry>, *mut DebugSideTableEntry>;

#[cfg(feature = "v8")]
pub type _AllocatorDestroyRangeReverse_9405 =
    _AllocatorDestroyRangeReverse<allocator<WeakScriptHandle>, *mut WeakScriptHandle>;

#[cfg(feature = "v8")]
pub type _AllocatorDestroyRangeReverse_allocator_NameMap_NameMap_ptr =
    _AllocatorDestroyRangeReverse<allocator<AdaptiveMap<WireBytesRef>>, *mut AdaptiveMap<WireBytesRef>>;

#[cfg(feature = "v8")]
pub type _AllocatorDestroyRangeReverse_e708 =
    _AllocatorDestroyRangeReverse<allocator<DebugInfoImpl_CachedDebuggingCode>, *mut DebugInfoImpl_CachedDebuggingCode>;

#[cfg(feature = "v8")]
pub type __Cr__AllocatorDestroyRangeReverse_allocator_Entry_Entry_ptr_733ed =
    _AllocatorDestroyRangeReverse<allocator<DebugSideTable_Entry>, *mut DebugSideTable_Entry>;

#[cfg(feature = "v8")]
pub type _AllocatorDestroyRangeReverse_25e3 =
    _AllocatorDestroyRangeReverse<allocator<DeserializationUnit>, *mut DeserializationUnit>;

#[cfg(feature = "v8")]
pub type _AllocatorDestroyRangeReverse_e867 =
    _AllocatorDestroyRangeReverse<allocator<UnpublishedWasmCode>, *mut UnpublishedWasmCode>;

#[cfg(feature = "v8")]
pub type _AllocatorDestroyRangeReverse_b8e0 =
    _AllocatorDestroyRangeReverse<allocator<WasmCompilationResult>, *mut WasmCompilationResult>;

#[cfg(feature = "v8")]
pub type _AllocatorDestroyRangeReverse_5dbb = _AllocatorDestroyRangeReverse<allocator<ExportData>, *mut ExportData>;

#[cfg(feature = "unittests")]
pub type _AllocatorDestroyRangeReverse_allocator_Module_Module_ptr = _AllocatorDestroyRangeReverse<
    allocator<crate::test_::unittests::wasm::type_canonicalization_fuzztest::Module>,
    *mut crate::test_::unittests::wasm::type_canonicalization_fuzztest::Module,
>;

#[cfg(feature = "unittests")]
pub type _AllocatorDestroyRangeReverse_8061 =
    _AllocatorDestroyRangeReverse<allocator<RecursionGroup>, *mut RecursionGroup>;

#[cfg(feature = "unittests")]
pub type _AllocatorDestroyRangeReverse_allocator_SubType_SubType_ptr =
    _AllocatorDestroyRangeReverse<allocator<SubType>, *mut SubType>;

#[cfg(feature = "v8")]
pub type _AllocatorDestroyRangeReverse_ae76 = _AllocatorDestroyRangeReverse<
    allocator<DefaultForegroundTaskRunner_DelayedEntry>,
    *mut DefaultForegroundTaskRunner_DelayedEntry,
>;

#[cfg(feature = "v8")]
pub type _AllocatorDestroyRangeReverse_42b3 = _AllocatorDestroyRangeReverse<allocator<EntryMirror>, *mut EntryMirror>;

#[cfg(feature = "v8")]
pub type _AllocatorDestroyRangeReverse_a9c7 =
    _AllocatorDestroyRangeReverse<allocator<DisassemblyChunk>, *mut DisassemblyChunk>;

#[cfg(feature = "v8")]
pub type _AllocatorDestroyRangeReverse_b52f =
    _AllocatorDestroyRangeReverse<allocator<InternalPropertyMirror>, *mut InternalPropertyMirror>;

#[cfg(feature = "v8")]
pub type _AllocatorDestroyRangeReverse_84db =
    _AllocatorDestroyRangeReverse<allocator<PrivatePropertyMirror>, *mut PrivatePropertyMirror>;

#[cfg(feature = "v8")]
pub type _AllocatorDestroyRangeReverse_f265 =
    _AllocatorDestroyRangeReverse<allocator<PropertyMirror>, *mut PropertyMirror>;

#[cfg(feature = "v8")]
pub type _AllocatorDestroyRangeReverse_allocator_String16_String16_ptr =
    _AllocatorDestroyRangeReverse<allocator<String16>, *mut String16>;

#[cfg(feature = "v8")]
pub type _AllocatorDestroyRangeReverse_28cc = _AllocatorDestroyRangeReverse<
    allocator<V8ProfilerAgentImpl_ProfileDescriptor>,
    *mut V8ProfilerAgentImpl_ProfileDescriptor,
>;

#[cfg(feature = "v8")]
pub type _AllocatorDestroyRangeReverse_e4d4 =
    _AllocatorDestroyRangeReverse<allocator<V8StackTraceId>, *mut V8StackTraceId>;

impl<T: Copy> _AllocatorDestroyRangeReverse<allocator<T>, *mut T> {
    #[inline]
    pub unsafe fn new(__alloc: *mut allocator<T>, __first: *mut *mut T, __last: *mut *mut T) -> Self {
        Self { __alloc_: __alloc, __first_: __first, __last_: __last }
    }
}

/// Copy-construct [__first1, __last1) in [__first2, __first2 + N), where N is distance(__first1, __last1).
///
/// The caller has to ensure that __first2 can hold at least N uninitialized elements. If an exception is thrown the
/// already copied elements are destroyed in reverse order of their construction.
#[inline]
pub unsafe fn __Cr___uninitialized_allocator_copy_impl_T_T_T_T_328_6a809<T: Copy>(
    __alloc: *mut allocator<T>,
    mut __first1: *const T,
    __last1: *const T,
    mut __first2: *mut T,
) -> *mut T {
    let mut destruct_first = __first2;
    let mut guard = rt::room::<__exception_guard_noexceptions<_AllocatorDestroyRangeReverse<allocator<T>, *mut T>>>();
    __Cr___make_exception_guard_T_135_366b1::<_AllocatorDestroyRangeReverse<allocator<T>, *mut T>>(
        &raw mut guard,
        _AllocatorDestroyRangeReverse::<allocator<T>, *mut T>::new(__alloc, &raw mut destruct_first, &raw mut __first2),
    );
    while __first1 != __last1 {
        allocator_traits::<allocator<T>>::__Cr_construct_T_T_T_361_17111::<allocator<T>, T>(
            *__alloc, __first2, *__first1,
        );
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    __exception_guard_noexceptions::<_AllocatorDestroyRangeReverse<allocator<T>, *mut T>>::__complete(&raw mut guard);
    __first2
}

#[inline]
pub unsafe fn __Cr___uninitialized_allocator_copy_impl_T_T_T_T_328_3d143<T: Copy>(
    __alloc: *mut allocator<T>,
    mut __first1: __hash_const_iterator<*mut __hash_node<T, T>>,
    __last1: __hash_const_iterator<*mut __hash_node<T, T>>,
    mut __first2: *mut T,
) -> *mut T {
    let mut destruct_first = __first2;
    let mut guard = rt::room::<__exception_guard_noexceptions<_AllocatorDestroyRangeReverse<allocator<T>, *mut T>>>();
    __Cr___make_exception_guard_T_135_366b1::<_AllocatorDestroyRangeReverse<allocator<T>, *mut T>>(
        &raw mut guard,
        _AllocatorDestroyRangeReverse::<allocator<T>, *mut T>::new(__alloc, &raw mut destruct_first, &raw mut __first2),
    );
    while __Cr_op_ne_T_T_abc4b::<T, T>(__first1, __last1) {
        allocator_traits::<allocator<T>>::__Cr_construct_T_T_T_361_17111::<allocator<T>, T>(
            *__alloc,
            __first2,
            *__first1.op_deref(),
        );
        __hash_const_iterator::<*mut __hash_node<T, T>>::op_inc(&raw mut __first1);
        __first2 = __first2.add(1);
    }
    __exception_guard_noexceptions::<_AllocatorDestroyRangeReverse<allocator<T>, *mut T>>::__complete(&raw mut guard);
    __first2
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn __Cr___uninitialized_allocator_copy_impl_T_iterator_iterator_T_328_f4b93<T: Copy>(
    __alloc: *mut allocator<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>,
    mut __first1: container_internal_raw_hash_set_iterator_4711d<
        FlatHashSetPolicy<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>,
        DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
    >,
    __last1: container_internal_raw_hash_set_iterator_4711d<
        FlatHashSetPolicy<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>,
        DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
    >,
    mut __first2: *mut DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
) -> *mut DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>
where
    vector__ConstructTransaction<T, allocator<T>, __Cr_vector_a38e9<T, allocator<T>>>: rt::Destroy,
{
    let mut destruct_first = __first2;
    let mut guard = rt::room::<
        __exception_guard_noexceptions<
            _AllocatorDestroyRangeReverse<
                allocator<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>,
                *mut DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
            >,
        >,
    >();
    __Cr___make_exception_guard_T_135_366b1::<
        _AllocatorDestroyRangeReverse<
            allocator<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>,
            *mut DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
        >,
    >(
        &raw mut guard,
        _AllocatorDestroyRangeReverse::<
            allocator<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>,
            *mut DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
        >::new(__alloc, &raw mut destruct_first, &raw mut __first2),
    );
    while container_internal_op_ne_iterator_ref_iterator_ref_2bc3d::<
        FlatHashSetPolicy<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>,
        DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
    >(&raw const __first1, &raw const __last1)
    {
        let a_2 = __first2;
        let a_3 = container_internal_raw_hash_set_iterator_4711d::<
            FlatHashSetPolicy<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>,
            DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
        >::container_internal_op_deref_const_e3293(&raw const __first1);
        allocator_traits::<allocator<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>>::__Cr_construct_T_T_T_361_63c33(*__alloc, a_2, a_3);
        container_internal_raw_hash_set_iterator_4711d::<
            FlatHashSetPolicy<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>,
            DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
        >::op_inc(&raw mut __first1);
        __first2 = __first2.add(1);
    }
    __exception_guard_noexceptions::<
        _AllocatorDestroyRangeReverse<
            allocator<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>,
            *mut DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
        >,
    >::__complete(&raw mut guard);
    __first2
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn __Cr___uninitialized_allocator_copy_impl_T_T_T_T_328_a26c9<T: Copy>(
    __alloc: *mut allocator<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>,
    mut __first1: *const DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
    __last1: *const DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
    mut __first2: *mut DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
) -> *mut DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>
where
    vector__ConstructTransaction<T, allocator<T>, __Cr_vector_a38e9<T, allocator<T>>>: rt::Destroy,
{
    let mut destruct_first = __first2;
    let mut guard = rt::room::<
        __exception_guard_noexceptions<
            _AllocatorDestroyRangeReverse<
                allocator<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>,
                *mut DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
            >,
        >,
    >();
    __Cr___make_exception_guard_T_135_366b1::<
        _AllocatorDestroyRangeReverse<
            allocator<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>,
            *mut DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
        >,
    >(
        &raw mut guard,
        _AllocatorDestroyRangeReverse::<
            allocator<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>,
            *mut DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
        >::new(__alloc, &raw mut destruct_first, &raw mut __first2),
    );
    while __first1 != __last1 {
        allocator_traits::<allocator<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>>::__Cr_construct_T_T_T_361_63c33(*__alloc, __first2, __first1);
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    __exception_guard_noexceptions::<
        _AllocatorDestroyRangeReverse<
            allocator<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>,
            *mut DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
        >,
    >::__complete(&raw mut guard);
    __first2
}

#[inline]
pub unsafe fn __Cr___uninitialized_allocator_copy_impl_T_T_T_T_328_e917b<T: Copy>(
    __alloc: *mut allocator<T>,
    mut __first1: *const T,
    __last1: *const T,
    mut __first2: *mut T,
) -> *mut T {
    let mut destruct_first = __first2;
    let mut guard = rt::room::<__exception_guard_noexceptions<_AllocatorDestroyRangeReverse<allocator<T>, *mut T>>>();
    __Cr___make_exception_guard_T_135_366b1::<_AllocatorDestroyRangeReverse<allocator<T>, *mut T>>(
        &raw mut guard,
        _AllocatorDestroyRangeReverse::<allocator<T>, *mut T>::new(__alloc, &raw mut destruct_first, &raw mut __first2),
    );
    while __first1 != __last1 {
        allocator_traits::<allocator<T>>::__Cr_construct_T_T_T_361_6f243::<allocator<T>, T>(
            *__alloc, __first2, __first1,
        );
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    __exception_guard_noexceptions::<_AllocatorDestroyRangeReverse<allocator<T>, *mut T>>::__complete(&raw mut guard);
    __first2
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn __Cr___uninitialized_allocator_copy_impl_T_T_T_T_328_2a62f<T: Copy>(
    __alloc: *mut allocator<__Cr_list_f801f<T, allocator<T>>>,
    mut __first1: *const __Cr_list_f801f<T, allocator<T>>,
    __last1: *const __Cr_list_f801f<T, allocator<T>>,
    mut __first2: *mut __Cr_list_f801f<T, allocator<T>>,
) -> *mut __Cr_list_f801f<T, allocator<T>>
where
    __allocation_guard<allocator<__list_node<T>>, __list_node<T>>: rt::Destroy,
{
    let mut destruct_first = __first2;
    let mut guard = rt::room::<
        __exception_guard_noexceptions<
            _AllocatorDestroyRangeReverse<
                allocator<__Cr_list_f801f<T, allocator<T>>>,
                *mut __Cr_list_f801f<T, allocator<T>>,
            >,
        >,
    >();
    __Cr___make_exception_guard_T_135_366b1::<
        _AllocatorDestroyRangeReverse<
            allocator<__Cr_list_f801f<T, allocator<T>>>,
            *mut __Cr_list_f801f<T, allocator<T>>,
        >,
    >(
        &raw mut guard,
        _AllocatorDestroyRangeReverse::<
            allocator<__Cr_list_f801f<T, allocator<T>>>,
            *mut __Cr_list_f801f<T, allocator<T>>,
        >::new(__alloc, &raw mut destruct_first, &raw mut __first2),
    );
    while __first1 != __last1 {
        allocator_traits::<allocator<__Cr_list_f801f<T, allocator<T>>>>::__Cr_construct_T_T_T_361_55c45(
            *__alloc, __first2, __first1,
        );
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    __exception_guard_noexceptions::<
        _AllocatorDestroyRangeReverse<
            allocator<__Cr_list_f801f<T, allocator<T>>>,
            *mut __Cr_list_f801f<T, allocator<T>>,
        >,
    >::__complete(&raw mut guard);
    __first2
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn __Cr___uninitialized_allocator_copy_impl_T_T_T_T_328_e37a3<T: Copy>(
    __alloc: *mut allocator<__Cr_list_f801f<T, allocator<T>>>,
    mut __first1: *const __Cr_list_f801f<T, allocator<T>>,
    __last1: *const __Cr_list_f801f<T, allocator<T>>,
    mut __first2: *mut __Cr_list_f801f<T, allocator<T>>,
) -> *mut __Cr_list_f801f<T, allocator<T>>
where
    __allocation_guard<allocator<__list_node<T>>, __list_node<T>>: rt::Destroy,
{
    let mut destruct_first = __first2;
    let mut guard = rt::room::<
        __exception_guard_noexceptions<
            _AllocatorDestroyRangeReverse<
                allocator<__Cr_list_f801f<T, allocator<T>>>,
                *mut __Cr_list_f801f<T, allocator<T>>,
            >,
        >,
    >();
    __Cr___make_exception_guard_T_135_366b1::<
        _AllocatorDestroyRangeReverse<
            allocator<__Cr_list_f801f<T, allocator<T>>>,
            *mut __Cr_list_f801f<T, allocator<T>>,
        >,
    >(
        &raw mut guard,
        _AllocatorDestroyRangeReverse::<
            allocator<__Cr_list_f801f<T, allocator<T>>>,
            *mut __Cr_list_f801f<T, allocator<T>>,
        >::new(__alloc, &raw mut destruct_first, &raw mut __first2),
    );
    while __first1 != __last1 {
        allocator_traits::<allocator<__Cr_list_f801f<T, allocator<T>>>>::__Cr_construct_T_T_T_361_6fba5(
            *__alloc, __first2, __first1,
        );
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    __exception_guard_noexceptions::<
        _AllocatorDestroyRangeReverse<
            allocator<__Cr_list_f801f<T, allocator<T>>>,
            *mut __Cr_list_f801f<T, allocator<T>>,
        >,
    >::__complete(&raw mut guard);
    __first2
}

#[inline]
pub unsafe fn __Cr___uninitialized_allocator_copy_impl_T_T_T_T_328_6048f<T: Copy>(
    __alloc: *mut allocator<pair<basic_string<i8>, T>>,
    mut __first1: *const pair<basic_string<i8>, T>,
    __last1: *const pair<basic_string<i8>, T>,
    mut __first2: *mut pair<basic_string<i8>, T>,
) -> *mut pair<basic_string<i8>, T> {
    let mut destruct_first = __first2;
    let mut guard = rt::room::<
        __exception_guard_noexceptions<
            _AllocatorDestroyRangeReverse<allocator<pair<basic_string<i8>, T>>, *mut pair<basic_string<i8>, T>>,
        >,
    >();
    __Cr___make_exception_guard_T_135_366b1::<
        _AllocatorDestroyRangeReverse<allocator<pair<basic_string<i8>, T>>, *mut pair<basic_string<i8>, T>>,
    >(
        &raw mut guard,
        _AllocatorDestroyRangeReverse::<allocator<pair<basic_string<i8>, T>>, *mut pair<basic_string<i8>, T>>::new(
            __alloc,
            &raw mut destruct_first,
            &raw mut __first2,
        ),
    );
    while __first1 != __last1 {
        allocator_traits::<allocator<pair<basic_string<i8>, T>>>::__Cr_construct_T_T_T_361_83ce3::<T>(
            *__alloc, __first2, __first1,
        );
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    __exception_guard_noexceptions::<
        _AllocatorDestroyRangeReverse<allocator<pair<basic_string<i8>, T>>, *mut pair<basic_string<i8>, T>>,
    >::__complete(&raw mut guard);
    __first2
}

#[inline]
pub unsafe fn __Cr___uninitialized_allocator_copy_impl_T_T_T_T_328_dc01d<T: Copy, U: Copy>(
    __alloc: *mut allocator<shared_ptr<T, U>>,
    mut __first1: *const shared_ptr<T, U>,
    __last1: *const shared_ptr<T, U>,
    mut __first2: *mut shared_ptr<T, U>,
) -> *mut shared_ptr<T, U> {
    let mut destruct_first = __first2;
    let mut guard = rt::room::<
        __exception_guard_noexceptions<
            _AllocatorDestroyRangeReverse<allocator<shared_ptr<T, U>>, *mut shared_ptr<T, U>>,
        >,
    >();
    __Cr___make_exception_guard_T_135_366b1::<
        _AllocatorDestroyRangeReverse<allocator<shared_ptr<T, U>>, *mut shared_ptr<T, U>>,
    >(
        &raw mut guard,
        _AllocatorDestroyRangeReverse::<allocator<shared_ptr<T, U>>, *mut shared_ptr<T, U>>::new(
            __alloc,
            &raw mut destruct_first,
            &raw mut __first2,
        ),
    );
    while __first1 != __last1 {
        allocator_traits::<allocator<shared_ptr<T, U>>>::__Cr_construct_T_T_T_361_7131f::<T, U>(
            *__alloc, __first2, *__first1,
        );
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    __exception_guard_noexceptions::<_AllocatorDestroyRangeReverse<allocator<shared_ptr<T, U>>, *mut shared_ptr<T, U>>>::__complete(&raw mut guard);
    __first2
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr___uninitialized_allocator_copy_impl_T_T_T_T_328_3cfb5<T: Copy>(
    __alloc: *mut allocator<__Cr_vector_a38e9<T, allocator<T>>>,
    mut __first1: *const __Cr_vector_a38e9<T, allocator<T>>,
    __last1: *const __Cr_vector_a38e9<T, allocator<T>>,
    mut __first2: *mut __Cr_vector_a38e9<T, allocator<T>>,
) -> *mut __Cr_vector_a38e9<T, allocator<T>>
where
    vector__ConstructTransaction<T, allocator<T>, __Cr_vector_a38e9<T, allocator<T>>>: rt::Destroy,
{
    let mut destruct_first = __first2;
    let mut guard = rt::room::<
        __exception_guard_noexceptions<
            _AllocatorDestroyRangeReverse<
                allocator<__Cr_vector_a38e9<T, allocator<T>>>,
                *mut __Cr_vector_a38e9<T, allocator<T>>,
            >,
        >,
    >();
    __Cr___make_exception_guard_T_135_366b1::<
        _AllocatorDestroyRangeReverse<
            allocator<__Cr_vector_a38e9<T, allocator<T>>>,
            *mut __Cr_vector_a38e9<T, allocator<T>>,
        >,
    >(
        &raw mut guard,
        _AllocatorDestroyRangeReverse::<
            allocator<__Cr_vector_a38e9<T, allocator<T>>>,
            *mut __Cr_vector_a38e9<T, allocator<T>>,
        >::new(__alloc, &raw mut destruct_first, &raw mut __first2),
    );
    while __first1 != __last1 {
        allocator_traits::<allocator<__Cr_vector_a38e9<T, allocator<T>>>>::__Cr_construct_T_T_T_361_bfeb7(
            *__alloc, __first2, __first1,
        );
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    __exception_guard_noexceptions::<
        _AllocatorDestroyRangeReverse<
            allocator<__Cr_vector_a38e9<T, allocator<T>>>,
            *mut __Cr_vector_a38e9<T, allocator<T>>,
        >,
    >::__complete(&raw mut guard);
    __first2
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn __Cr___uninitialized_allocator_copy_impl_T_iterator_iterator_T_328_ee9f9<T: Copy>(
    __alloc: *mut allocator<T>,
    mut __first1: container_internal_raw_hash_set_iterator_4711d<FlatHashSetPolicy<T>, T>,
    __last1: container_internal_raw_hash_set_iterator_4711d<FlatHashSetPolicy<T>, T>,
    mut __first2: *mut T,
) -> *mut T {
    let mut destruct_first = __first2;
    let mut guard = rt::room::<__exception_guard_noexceptions<_AllocatorDestroyRangeReverse<allocator<T>, *mut T>>>();
    __Cr___make_exception_guard_T_135_366b1::<_AllocatorDestroyRangeReverse<allocator<T>, *mut T>>(
        &raw mut guard,
        _AllocatorDestroyRangeReverse::<allocator<T>, *mut T>::new(__alloc, &raw mut destruct_first, &raw mut __first2),
    );
    while container_internal_op_ne_iterator_ref_iterator_ref_2bc3d::<FlatHashSetPolicy<T>, T>(
        &raw const __first1,
        &raw const __last1,
    ) {
        let a_2 = __first2;
        let p_3 = container_internal_raw_hash_set_iterator_4711d::<FlatHashSetPolicy<T>, T>::container_internal_op_deref_const_e3293(&raw const __first1);
        allocator_traits::<allocator<T>>::__Cr_construct_T_T_T_361_17111::<allocator<T>, T>(*__alloc, a_2, *p_3);
        container_internal_raw_hash_set_iterator_4711d::<FlatHashSetPolicy<T>, T>::op_inc(&raw mut __first1);
        __first2 = __first2.add(1);
    }
    __exception_guard_noexceptions::<_AllocatorDestroyRangeReverse<allocator<T>, *mut T>>::__complete(&raw mut guard);
    __first2
}

#[inline]
pub unsafe fn __Cr___uninitialized_allocator_copy_impl_T_T_T_T_355_1b4fd<_In: Copy>(
    p1: allocator<_In>,
    __first1: *const _In,
    __last1: *const _In,
    __first2: *mut _In,
) -> *mut _In {
    __Cr_copy_T_T_T_128_abaf9::<_In>(__first1, __last1, __first2)
}

#[inline]
pub unsafe fn __Cr___uninitialized_allocator_copy_impl_T_T_T_T_355_3ed1d<_In: Copy>(
    p1: allocator<_In>,
    __first1: *const _In,
    __last1: *const _In,
    __first2: *mut _In,
) -> *mut _In {
    __Cr_copy_T_T_T_128_ab743::<_In>(__first1, __last1, __first2)
}

#[inline]
pub unsafe fn __Cr___uninitialized_allocator_copy_impl_T_T_T_T_355_b5c97<_In: Copy>(
    p1: allocator<_In>,
    __first1: *const _In,
    __last1: *const _In,
    __first2: *mut _In,
) -> *mut _In {
    __Cr_copy_T_T_T_128_2080f::<_In>(__first1, __last1, __first2)
}

#[inline]
pub unsafe fn __Cr___uninitialized_allocator_copy_impl_T_T_T_T_355_acb0f<_In: Copy>(
    p1: allocator<_In>,
    __first1: *mut _In,
    __last1: *mut _In,
    __first2: *mut _In,
) -> *mut _In {
    __Cr_copy_T_T_T_128_8e2cf::<_In>(__first1, __last1, __first2)
}

#[inline]
pub unsafe fn __Cr___uninitialized_allocator_copy_impl_T_T_T_T_355_94e95<_In: Copy, const N: usize>(
    p1: allocator<_In>,
    __first1: *const _In,
    __last1: *const _In,
    __first2: *mut _In,
) -> *mut _In {
    __Cr_copy_T_T_T_128_a1e0f::<_In, N>(__first1, __last1, __first2)
}

#[inline]
pub unsafe fn __Cr___uninitialized_allocator_copy_impl_T_T_T_T_355_b6c3f(
    p1: allocator<u8>,
    __first1: *mut u8,
    __last1: *mut u8,
    __first2: *mut u8,
) -> *mut u8 {
    __Cr_copy_T_T_T_128_8e529(__first1, __last1, __first2)
}

#[inline]
pub unsafe fn __Cr___uninitialized_allocator_copy_T_T_T_T_370_4c5fd<T: Copy>(
    __alloc: allocator<T>,
    __first1: *const T,
    __last1: *const T,
    __first2: *mut T,
) -> *mut T {
    let unwrapped_range = __Cr___unwrap_range_T_T_35_8c377::<*const T>(__first1, __last1);
    let result = __Cr___uninitialized_allocator_copy_impl_T_T_T_T_355_1b4fd::<T>(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __Cr___unwrap_iter_T_62_5a597::<*mut T>(__first2),
    );
    __Cr___rewrap_iter_T_T_75_3dc93::<T>(__first2, result)
}

#[inline]
pub unsafe fn __Cr___uninitialized_allocator_copy_T_T_T_T_370_39eed<T: Copy>(
    __alloc: *mut allocator<T>,
    __first1: *const T,
    __last1: *const T,
    __first2: *mut T,
) -> *mut T {
    let unwrapped_range = __Cr___unwrap_range_T_T_35_8c377::<*const T>(__first1, __last1);
    let result = __Cr___uninitialized_allocator_copy_impl_T_T_T_T_328_6a809::<T>(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __Cr___unwrap_iter_T_62_5a597::<*mut T>(__first2),
    );
    __Cr___rewrap_iter_T_T_75_3dc93::<T>(__first2, result)
}

#[inline]
pub unsafe fn __Cr___uninitialized_allocator_copy_T_T_T_T_370_435e3<T: Copy>(
    __alloc: allocator<T>,
    __first1: *const T,
    __last1: *const T,
    __first2: *mut T,
) -> *mut T {
    let unwrapped_range = __Cr___unwrap_range_T_T_35_8c377::<*const T>(__first1, __last1);
    let result = __Cr___uninitialized_allocator_copy_impl_T_T_T_T_355_3ed1d::<T>(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __Cr___unwrap_iter_T_62_5a597::<*mut T>(__first2),
    );
    __Cr___rewrap_iter_T_T_75_3dc93::<T>(__first2, result)
}

#[inline]
pub unsafe fn __Cr___uninitialized_allocator_copy_T_T_T_T_370_02f2f<T: Copy>(
    __alloc: allocator<T>,
    __first1: *const T,
    __last1: *const T,
    __first2: *mut T,
) -> *mut T {
    let unwrapped_range: pair<*const T, *const T> = __Cr___unwrap_range_T_T_35_8c377::<*const T>(__first1, __last1);
    let result: *mut T = __Cr___uninitialized_allocator_copy_impl_T_T_T_T_355_b5c97::<T>(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __Cr___unwrap_iter_T_62_5a597::<*mut T>(__first2),
    );
    __Cr___rewrap_iter_T_T_75_3dc93::<T>(__first2, result)
}

#[inline]
pub unsafe fn __Cr___uninitialized_allocator_copy_T_T_T_T_370_58785<T: Copy>(
    __alloc: *mut allocator<T>,
    __first1: __hash_const_iterator<*mut __hash_node<T, T>>,
    __last1: __hash_const_iterator<*mut __hash_node<T, T>>,
    __first2: *mut T,
) -> *mut T {
    let unwrapped_range =
        __Cr___unwrap_range_T_T_35_8a49b::<__hash_const_iterator<*mut __hash_node<T, T>>>(__first1, __last1);
    let result = __Cr___uninitialized_allocator_copy_impl_T_T_T_T_328_3d143::<T>(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __Cr___unwrap_iter_T_62_5a597::<*mut T>(__first2),
    );
    __Cr___rewrap_iter_T_T_75_3dc93::<T>(__first2, result)
}

#[inline]
pub unsafe fn __Cr___uninitialized_allocator_copy_T_T_T_T_370_ca7af<T: Copy>(
    __alloc: allocator<T>,
    __first1: __wrap_iter<*mut T>,
    __last1: __wrap_iter<*mut T>,
    __first2: *mut T,
) -> *mut T {
    let unwrapped_range = __Cr___unwrap_range_T_T_35_4158b::<*mut T>(__first1, __last1);
    let result = __Cr___uninitialized_allocator_copy_impl_T_T_T_T_355_acb0f::<T>(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __Cr___unwrap_iter_T_62_5a597::<*mut T>(__first2),
    );
    __Cr___rewrap_iter_T_T_75_3dc93::<T>(__first2, result)
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn __Cr___uninitialized_allocator_copy_T_iterator_iterator_T_370_8f58f<T: Copy>(
    __alloc: *mut allocator<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>,
    __first1: container_internal_raw_hash_set_iterator_4711d<
        FlatHashSetPolicy<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>,
        DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
    >,
    __last1: container_internal_raw_hash_set_iterator_4711d<
        FlatHashSetPolicy<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>,
        DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
    >,
    __first2: *mut DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
) -> *mut DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>
where
    vector__ConstructTransaction<T, allocator<T>, __Cr_vector_a38e9<T, allocator<T>>>: rt::Destroy,
{
    let unwrapped_range = __Cr___unwrap_range_T_T_35_8a49b::<
        container_internal_raw_hash_set_iterator_4711d<
            FlatHashSetPolicy<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>,
            DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
        >,
    >(__first1, __last1);
    let result = __Cr___uninitialized_allocator_copy_impl_T_iterator_iterator_T_328_f4b93::<T>(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __Cr___unwrap_iter_T_62_5a597::<*mut DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>(__first2),
    );
    __Cr___rewrap_iter_T_T_75_3dc93::<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>(__first2, result)
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn __Cr___uninitialized_allocator_copy_T_T_T_T_370_50ef7<T: Copy>(
    __alloc: *mut allocator<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>,
    __first1: *const DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
    __last1: *const DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
    __first2: *mut DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
) -> *mut DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>
where
    vector__ConstructTransaction<T, allocator<T>, __Cr_vector_a38e9<T, allocator<T>>>: rt::Destroy,
{
    let unwrapped_range = __Cr___unwrap_range_T_T_35_8c377::<*const DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>(
        __first1, __last1,
    );
    let result = __Cr___uninitialized_allocator_copy_impl_T_T_T_T_328_a26c9::<T>(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __Cr___unwrap_iter_T_62_5a597::<*mut DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>(__first2),
    );
    __Cr___rewrap_iter_T_T_75_3dc93::<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>(__first2, result)
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn __Cr___uninitialized_allocator_copy_T_T_T_T_370_bab19<T: Copy>(
    __alloc: *mut allocator<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>,
    __first1: __wrap_iter<*const DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>,
    __last1: __wrap_iter<*const DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>,
    __first2: *mut DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
) -> *mut DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>
where
    vector__ConstructTransaction<T, allocator<T>, __Cr_vector_a38e9<T, allocator<T>>>: rt::Destroy,
{
    let unwrapped_range = __Cr___unwrap_range_T_T_35_4158b::<*const DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>(
        __first1, __last1,
    );
    let result = __Cr___uninitialized_allocator_copy_impl_T_T_T_T_328_a26c9::<T>(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __Cr___unwrap_iter_T_62_5a597::<*mut DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>(__first2),
    );
    __Cr___rewrap_iter_T_T_75_3dc93::<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>(__first2, result)
}

#[inline]
pub unsafe fn __Cr___uninitialized_allocator_copy_T_T_T_T_370_19faf<T: Copy>(
    __alloc: allocator<T>,
    __first1: *mut T,
    __last1: *mut T,
    __first2: *mut T,
) -> *mut T {
    let unwrapped_range = __Cr___unwrap_range_T_T_35_8c377::<*mut T>(__first1, __last1);
    let result = __Cr___uninitialized_allocator_copy_impl_T_T_T_T_355_acb0f::<T>(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __Cr___unwrap_iter_T_62_5a597::<*mut T>(__first2),
    );
    __Cr___rewrap_iter_T_T_75_3dc93::<T>(__first2, result)
}

#[inline]
pub unsafe fn __Cr___uninitialized_allocator_copy_T_T_T_T_370_ec447<T: Copy>(
    __alloc: allocator<T>,
    __first1: __wrap_iter<*const T>,
    __last1: __wrap_iter<*const T>,
    __first2: *mut T,
) -> *mut T {
    let unwrapped_range = __Cr___unwrap_range_T_T_35_4158b::<*const T>(__first1, __last1);
    let result = __Cr___uninitialized_allocator_copy_impl_T_T_T_T_355_1b4fd::<T>(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __Cr___unwrap_iter_T_62_5a597::<*mut T>(__first2),
    );
    __Cr___rewrap_iter_T_T_75_3dc93::<T>(__first2, result)
}

#[inline]
pub unsafe fn __Cr___uninitialized_allocator_copy_T_T_T_T_370_eca37<T: Copy, const N: usize>(
    __alloc: allocator<T>,
    __first1: *const T,
    __last1: *const T,
    __first2: *mut T,
) -> *mut T {
    let unwrapped_range = __Cr___unwrap_range_T_T_35_8c377::<*const T>(__first1, __last1);
    let result = __Cr___uninitialized_allocator_copy_impl_T_T_T_T_355_94e95::<T, N>(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __Cr___unwrap_iter_T_62_5a597::<*mut T>(__first2),
    );
    __Cr___rewrap_iter_T_T_75_3dc93::<T>(__first2, result)
}

#[inline]
pub unsafe fn __Cr___uninitialized_allocator_copy_T_T_T_T_370_b5289(
    __alloc: allocator<u8>,
    __first1: __wrap_iter<*mut u8>,
    __last1: __wrap_iter<*mut u8>,
    __first2: *mut u8,
) -> *mut u8 {
    let unwrapped_range = __Cr___unwrap_range_T_T_35_4158b::<*mut u8>(__first1, __last1);
    let result = __Cr___uninitialized_allocator_copy_impl_T_T_T_T_355_b6c3f(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __Cr___unwrap_iter_T_62_5a597::<*mut u8>(__first2),
    );
    __Cr___rewrap_iter_T_T_75_3dc93::<u8>(__first2, result)
}

#[inline]
pub unsafe fn __Cr___uninitialized_allocator_copy_T_T_T_T_370_652e5<T: Copy>(
    __alloc: *mut allocator<T>,
    __first1: *const T,
    __last1: *const T,
    __first2: *mut T,
) -> *mut T {
    let unwrapped_range = __Cr___unwrap_range_T_T_35_8c377::<*const T>(__first1, __last1);
    let result = __Cr___uninitialized_allocator_copy_impl_T_T_T_T_328_e917b::<T>(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __Cr___unwrap_iter_T_62_5a597::<*mut T>(__first2),
    );
    __Cr___rewrap_iter_T_T_75_3dc93::<T>(__first2, result)
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn __Cr___uninitialized_allocator_copy_T_T_T_T_370_7b045<T: Copy>(
    __alloc: *mut allocator<__Cr_list_f801f<T, allocator<T>>>,
    __first1: *const __Cr_list_f801f<T, allocator<T>>,
    __last1: *const __Cr_list_f801f<T, allocator<T>>,
    __first2: *mut __Cr_list_f801f<T, allocator<T>>,
) -> *mut __Cr_list_f801f<T, allocator<T>>
where
    __allocation_guard<allocator<__list_node<T>>, __list_node<T>>: rt::Destroy,
{
    let unwrapped_range =
        __Cr___unwrap_range_T_T_35_8c377::<*const __Cr_list_f801f<T, allocator<T>>>(__first1, __last1);
    let result = __Cr___uninitialized_allocator_copy_impl_T_T_T_T_328_2a62f::<T>(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __Cr___unwrap_iter_T_62_5a597::<*mut __Cr_list_f801f<T, allocator<T>>>(__first2),
    );
    __Cr___rewrap_iter_T_T_75_3dc93::<__Cr_list_f801f<T, allocator<T>>>(__first2, result)
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn __Cr___uninitialized_allocator_copy_T_T_T_T_370_7b49b<T: Copy>(
    __alloc: *mut allocator<__Cr_list_f801f<T, allocator<T>>>,
    __first1: *const __Cr_list_f801f<T, allocator<T>>,
    __last1: *const __Cr_list_f801f<T, allocator<T>>,
    __first2: *mut __Cr_list_f801f<T, allocator<T>>,
) -> *mut __Cr_list_f801f<T, allocator<T>>
where
    __allocation_guard<allocator<__list_node<T>>, __list_node<T>>: rt::Destroy,
{
    let unwrapped_range =
        __Cr___unwrap_range_T_T_35_8c377::<*const __Cr_list_f801f<T, allocator<T>>>(__first1, __last1);
    let result = __Cr___uninitialized_allocator_copy_impl_T_T_T_T_328_e37a3::<T>(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __Cr___unwrap_iter_T_62_5a597::<*mut __Cr_list_f801f<T, allocator<T>>>(__first2),
    );
    __Cr___rewrap_iter_T_T_75_3dc93::<__Cr_list_f801f<T, allocator<T>>>(__first2, result)
}

#[inline]
pub unsafe fn __Cr___uninitialized_allocator_copy_T_T_T_T_370_6eba7<T: Copy>(
    __alloc: *mut allocator<pair<basic_string<i8>, T>>,
    __first1: *const pair<basic_string<i8>, T>,
    __last1: *const pair<basic_string<i8>, T>,
    __first2: *mut pair<basic_string<i8>, T>,
) -> *mut pair<basic_string<i8>, T> {
    let unwrapped_range = __Cr___unwrap_range_T_T_35_8c377::<*const pair<basic_string<i8>, T>>(__first1, __last1);
    let result = __Cr___uninitialized_allocator_copy_impl_T_T_T_T_328_6048f::<T>(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __Cr___unwrap_iter_T_62_5a597::<*mut pair<basic_string<i8>, T>>(__first2),
    );
    __Cr___rewrap_iter_T_T_75_3dc93::<pair<basic_string<i8>, T>>(__first2, result)
}

#[inline]
pub unsafe fn __Cr___uninitialized_allocator_copy_T_T_T_T_370_3dee3<T: Copy, U: Copy>(
    __alloc: *mut allocator<shared_ptr<T, U>>,
    __first1: *const shared_ptr<T, U>,
    __last1: *const shared_ptr<T, U>,
    __first2: *mut shared_ptr<T, U>,
) -> *mut shared_ptr<T, U> {
    let unwrapped_range = __Cr___unwrap_range_T_T_35_8c377::<*const shared_ptr<T, U>>(__first1, __last1);
    let result = __Cr___uninitialized_allocator_copy_impl_T_T_T_T_328_dc01d::<T, U>(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __Cr___unwrap_iter_T_62_5a597::<*mut shared_ptr<T, U>>(__first2),
    );
    __Cr___rewrap_iter_T_T_75_3dc93::<shared_ptr<T, U>>(__first2, result)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr___uninitialized_allocator_copy_T_T_T_T_370_09ec1<T: Copy>(
    __alloc: *mut allocator<__Cr_vector_a38e9<T, allocator<T>>>,
    __first1: *const __Cr_vector_a38e9<T, allocator<T>>,
    __last1: *const __Cr_vector_a38e9<T, allocator<T>>,
    __first2: *mut __Cr_vector_a38e9<T, allocator<T>>,
) -> *mut __Cr_vector_a38e9<T, allocator<T>>
where
    vector__ConstructTransaction<T, allocator<T>, __Cr_vector_a38e9<T, allocator<T>>>: rt::Destroy,
{
    let unwrapped_range =
        __Cr___unwrap_range_T_T_35_8c377::<*const __Cr_vector_a38e9<T, allocator<T>>>(__first1, __last1);
    let result = __Cr___uninitialized_allocator_copy_impl_T_T_T_T_328_3cfb5::<T>(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __Cr___unwrap_iter_T_62_5a597::<*mut __Cr_vector_a38e9<T, allocator<T>>>(__first2),
    );
    __Cr___rewrap_iter_T_T_75_3dc93::<__Cr_vector_a38e9<T, allocator<T>>>(__first2, result)
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn __Cr___uninitialized_allocator_copy_T_iterator_iterator_T_370_4426f<T: Copy>(
    __alloc: *mut allocator<T>,
    __first1: container_internal_raw_hash_set_iterator_4711d<FlatHashSetPolicy<T>, T>,
    __last1: container_internal_raw_hash_set_iterator_4711d<FlatHashSetPolicy<T>, T>,
    __first2: *mut T,
) -> *mut T {
    let unwrapped_range = __Cr___unwrap_range_T_T_35_8a49b::<
        container_internal_raw_hash_set_iterator_4711d<FlatHashSetPolicy<T>, T>,
    >(__first1, __last1);
    let result = __Cr___uninitialized_allocator_copy_impl_T_iterator_iterator_T_328_ee9f9::<T>(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __Cr___unwrap_iter_T_62_5a597::<*mut T>(__first2),
    );
    __Cr___rewrap_iter_T_T_75_3dc93::<T>(__first2, result)
}

#[inline]
pub unsafe fn __Cr___uninitialized_allocator_copy_T_T_T_T_370_08dd9<T: Copy>(
    __alloc: allocator<T>,
    __first1: __wrap_iter<*const T>,
    __last1: __wrap_iter<*const T>,
    __first2: *mut T,
) -> *mut T {
    let unwrapped_range = __Cr___unwrap_range_T_T_35_4158b::<*const T>(__first1, __last1);
    let result = __Cr___uninitialized_allocator_copy_impl_T_T_T_T_355_3ed1d::<T>(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __Cr___unwrap_iter_T_62_5a597::<*mut T>(__first2),
    );
    __Cr___rewrap_iter_T_T_75_3dc93::<T>(__first2, result)
}

/// __uninitialized_allocator_relocate relocates the objects in [__first, __last) into __result.
/// Relocation means that the objects in [__first, __last) are placed into __result as-if by move-construct and destroy,
/// except that the move constructor and destructor may never be called if they are known to be equivalent to a memcpy.
///
/// Preconditions:  __result doesn't contain any objects and [__first, __last) contains objects
/// Postconditions: __result contains the objects from [__first, __last) and
///                 [__first, __last) doesn't contain any objects
///
/// The strong exception guarantee is provided if any of the following are true:
/// - is_nothrow_move_constructible<_ValueType>
/// - is_copy_constructible<_ValueType>
/// - __is_trivially_relocatable_v<_ValueType>
#[inline]
pub unsafe fn __Cr___uninitialized_allocator_relocate_T_T_T_T_402_f3133<_Alloc: Copy, T: Copy>(
    __alloc: *mut _Alloc,
    __first: *mut T,
    __last: *mut T,
    __result: *mut T,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __result as *mut rt::c_void,
        __first as *const rt::c_void,
        size_of::<T>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __Cr___uninitialized_allocator_relocate_T_T_T_T_402_bff0f<T: Copy>(
    __alloc: *mut allocator<T>,
    __first: *mut T,
    __last: *mut T,
    __result: *mut T,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __result as *mut rt::c_void,
        __first as *const rt::c_void,
        size_of::<T>() * rt::ptr_diff(__last, __first) as usize,
    );
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn __Cr___uninitialized_allocator_relocate_T_T_T_T_402_1a4a9<T: Copy>(
    __alloc: *mut allocator<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>,
    __first: *mut DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
    __last: *mut DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
    mut __result: *mut DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room::<
            __exception_guard_noexceptions<
                _AllocatorDestroyRangeReverse<
                    allocator<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>,
                    *mut DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
                >,
            >,
        >();
        __Cr___make_exception_guard_T_135_366b1::<
            _AllocatorDestroyRangeReverse<
                allocator<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>,
                *mut DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
            >,
        >(
            &raw mut guard,
            _AllocatorDestroyRangeReverse::<
                allocator<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>,
                *mut DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
            >::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits::<allocator<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>>::__Cr_construct_T_T_T_361_2ab55(*__alloc, __result, iter);
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions::<
            _AllocatorDestroyRangeReverse<
                allocator<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>,
                *mut DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
            >,
        >::__complete(&raw mut guard);
        __Cr___allocator_destroy_T_T_T_48_aa3d3::<T>(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __Cr___uninitialized_allocator_relocate_T_T_T_T_402_9d3c7<T: Copy>(
    __alloc: *mut allocator<T>,
    __first: *mut T,
    __last: *mut T,
    mut __result: *mut T,
) {
    {
        let mut destruct_first = __result;
        let mut guard =
            rt::room::<__exception_guard_noexceptions<_AllocatorDestroyRangeReverse<allocator<T>, *mut T>>>();
        __Cr___make_exception_guard_T_135_366b1::<_AllocatorDestroyRangeReverse<allocator<T>, *mut T>>(
            &raw mut guard,
            _AllocatorDestroyRangeReverse::<allocator<T>, *mut T>::new(
                __alloc,
                &raw mut destruct_first,
                &raw mut __result,
            ),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits::<allocator<T>>::__Cr_construct_T_T_T_361_5c3b5::<allocator<T>, T>(
                *__alloc, __result, iter,
            );
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions::<_AllocatorDestroyRangeReverse<allocator<T>, *mut T>>::__complete(
            &raw mut guard,
        );
    }
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn __Cr___uninitialized_allocator_relocate_T_T_T_T_402_e3093<T: Copy>(
    __alloc: *mut allocator<__Cr_list_f801f<T, allocator<T>>>,
    __first: *mut __Cr_list_f801f<T, allocator<T>>,
    __last: *mut __Cr_list_f801f<T, allocator<T>>,
    mut __result: *mut __Cr_list_f801f<T, allocator<T>>,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room::<
            __exception_guard_noexceptions<
                _AllocatorDestroyRangeReverse<
                    allocator<__Cr_list_f801f<T, allocator<T>>>,
                    *mut __Cr_list_f801f<T, allocator<T>>,
                >,
            >,
        >();
        __Cr___make_exception_guard_T_135_366b1::<
            _AllocatorDestroyRangeReverse<
                allocator<__Cr_list_f801f<T, allocator<T>>>,
                *mut __Cr_list_f801f<T, allocator<T>>,
            >,
        >(
            &raw mut guard,
            _AllocatorDestroyRangeReverse::<
                allocator<__Cr_list_f801f<T, allocator<T>>>,
                *mut __Cr_list_f801f<T, allocator<T>>,
            >::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits::<allocator<__Cr_list_f801f<T, allocator<T>>>>::__Cr_construct_T_T_T_361_71571(
                *__alloc, __result, iter,
            );
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions::<
            _AllocatorDestroyRangeReverse<
                allocator<__Cr_list_f801f<T, allocator<T>>>,
                *mut __Cr_list_f801f<T, allocator<T>>,
            >,
        >::__complete(&raw mut guard);
        __Cr___allocator_destroy_T_T_T_48_48745::<T>(__alloc, __first, __last);
    }
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn __uninitialized_allocator_relocate_allocator_InstantiationInfo_ref<T: Copy, U: Copy>(
    __alloc: *mut allocator<ParameterizedTestSuiteInfo_InstantiationInfo<T, U>>,
    __first: *mut ParameterizedTestSuiteInfo_InstantiationInfo<T, U>,
    __last: *mut ParameterizedTestSuiteInfo_InstantiationInfo<T, U>,
    mut __result: *mut ParameterizedTestSuiteInfo_InstantiationInfo<T, U>,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room::<
            __exception_guard_noexceptions<
                _AllocatorDestroyRangeReverse<
                    allocator<ParameterizedTestSuiteInfo_InstantiationInfo<T, U>>,
                    *mut ParameterizedTestSuiteInfo_InstantiationInfo<T, U>,
                >,
            >,
        >();
        __Cr___make_exception_guard_T_135_366b1::<
            _AllocatorDestroyRangeReverse<
                allocator<ParameterizedTestSuiteInfo_InstantiationInfo<T, U>>,
                *mut ParameterizedTestSuiteInfo_InstantiationInfo<T, U>,
            >,
        >(
            &raw mut guard,
            _AllocatorDestroyRangeReverse::<
                allocator<ParameterizedTestSuiteInfo_InstantiationInfo<T, U>>,
                *mut ParameterizedTestSuiteInfo_InstantiationInfo<T, U>,
            >::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits::<allocator<ParameterizedTestSuiteInfo_InstantiationInfo<T, U>>>::__Cr_construct_allocator_InstantiationInfo_ref_InstantiationIn_5c453(*__alloc, __result, iter);
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions::<
            _AllocatorDestroyRangeReverse<
                allocator<ParameterizedTestSuiteInfo_InstantiationInfo<T, U>>,
                *mut ParameterizedTestSuiteInfo_InstantiationInfo<T, U>,
            >,
        >::__complete(&raw mut guard);
        __allocator_destroy_allocator_InstantiationInfo_ref::<T, U>(__alloc, __first, __last);
    }
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr___uninitialized_allocator_relocate_T_T_T_T_402_90275<T: Copy>(
    __alloc: *mut allocator<Global<T>>,
    __first: *mut Global<T>,
    __last: *mut Global<T>,
    mut __result: *mut Global<T>,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room::<
            __exception_guard_noexceptions<_AllocatorDestroyRangeReverse<allocator<Global<T>>, *mut Global<T>>>,
        >();
        __Cr___make_exception_guard_T_135_366b1::<_AllocatorDestroyRangeReverse<allocator<Global<T>>, *mut Global<T>>>(
            &raw mut guard,
            _AllocatorDestroyRangeReverse::<allocator<Global<T>>, *mut Global<T>>::new(
                __alloc,
                &raw mut destruct_first,
                &raw mut __result,
            ),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits::<allocator<Global<T>>>::__Cr_construct_T_T_T_361_bebeb(*__alloc, __result, iter);
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions::<_AllocatorDestroyRangeReverse<allocator<Global<T>>, *mut Global<T>>>::__complete(&raw mut guard);
        __Cr___allocator_destroy_T_T_T_48_f5db3::<T>(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_921f(
    __alloc: *mut allocator<OS_SharedLibraryAddress>,
    __first: *mut OS_SharedLibraryAddress,
    __last: *mut OS_SharedLibraryAddress,
    mut __result: *mut OS_SharedLibraryAddress,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions<_AllocatorDestroyRangeReverse_184e>);
        __Cr___make_exception_guard_T_135_366b1::<_AllocatorDestroyRangeReverse_184e>(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_184e::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits::<allocator<OS_SharedLibraryAddress>>::construct_1d10(*__alloc, __result, iter);
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions::<_AllocatorDestroyRangeReverse_184e>::__complete(&raw mut guard);
        __allocator_destroy_b468(__alloc, __first, __last);
    }
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr___uninitialized_allocator_relocate_allocator_Chunk_ref_Chunk_ptr_Chunk_ptr_Chunk_p_6fdbd<T: Copy>(
    __alloc: *mut allocator<ChunkedStream_Chunk<T>>,
    __first: *mut ChunkedStream_Chunk<T>,
    __last: *mut ChunkedStream_Chunk<T>,
    mut __result: *mut ChunkedStream_Chunk<T>,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room::<
            __exception_guard_noexceptions<
                _AllocatorDestroyRangeReverse<allocator<ChunkedStream_Chunk<T>>, *mut ChunkedStream_Chunk<T>>,
            >,
        >();
        __Cr___make_exception_guard_T_135_366b1::<
            _AllocatorDestroyRangeReverse<allocator<ChunkedStream_Chunk<T>>, *mut ChunkedStream_Chunk<T>>,
        >(
            &raw mut guard,
            _AllocatorDestroyRangeReverse::<allocator<ChunkedStream_Chunk<T>>, *mut ChunkedStream_Chunk<T>>::new(
                __alloc,
                &raw mut destruct_first,
                &raw mut __result,
            ),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits::<allocator<ChunkedStream_Chunk<T>>>::__Cr_construct_allocator_Chunk_ref_Chunk_ptr_Chunk_ref_361_1c269(*__alloc, __result, iter);
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions::<
            _AllocatorDestroyRangeReverse<allocator<ChunkedStream_Chunk<T>>, *mut ChunkedStream_Chunk<T>>,
        >::__complete(&raw mut guard);
        __Cr___allocator_destroy_allocator_Chunk_ref_Chunk_ptr_Chunk_ptr_48_7352f::<T>(__alloc, __first, __last);
    }
}

#[cfg(feature = "tests")]
#[inline]
pub unsafe fn __Cr___uninitialized_allocator_relocate_allocator_Chunk_ref_Chunk_ptr_Chunk_ptr_Chunk_p_263cd<T: Copy>(
    __alloc: *mut allocator<Collector_Chunk<T>>,
    __first: *mut Collector_Chunk<T>,
    __last: *mut Collector_Chunk<T>,
    mut __result: *mut Collector_Chunk<T>,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room::<
            __exception_guard_noexceptions<
                _AllocatorDestroyRangeReverse<allocator<Collector_Chunk<T>>, *mut Collector_Chunk<T>>,
            >,
        >();
        __Cr___make_exception_guard_T_135_366b1::<
            _AllocatorDestroyRangeReverse<allocator<Collector_Chunk<T>>, *mut Collector_Chunk<T>>,
        >(
            &raw mut guard,
            _AllocatorDestroyRangeReverse::<allocator<Collector_Chunk<T>>, *mut Collector_Chunk<T>>::new(
                __alloc,
                &raw mut destruct_first,
                &raw mut __result,
            ),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits::<allocator<Collector_Chunk<T>>>::__Cr_construct_allocator_Chunk_ref_Chunk_ptr_Chunk_ref_361_90981(*__alloc, __result, iter);
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions::<
            _AllocatorDestroyRangeReverse<allocator<Collector_Chunk<T>>, *mut Collector_Chunk<T>>,
        >::__complete(&raw mut guard);
        __Cr___allocator_destroy_allocator_Chunk_ref_Chunk_ptr_Chunk_ptr_48_074a9::<T>(__alloc, __first, __last);
    }
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __uninitialized_allocator_relocate_allocator_JsonContinuation_ref<T: Copy>(
    __alloc: *mut allocator<JsonParser_JsonContinuation<T>>,
    __first: *mut JsonParser_JsonContinuation<T>,
    __last: *mut JsonParser_JsonContinuation<T>,
    mut __result: *mut JsonParser_JsonContinuation<T>,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room::<
            __exception_guard_noexceptions<
                _AllocatorDestroyRangeReverse<
                    allocator<JsonParser_JsonContinuation<T>>,
                    *mut JsonParser_JsonContinuation<T>,
                >,
            >,
        >();
        __Cr___make_exception_guard_T_135_366b1::<
            _AllocatorDestroyRangeReverse<
                allocator<JsonParser_JsonContinuation<T>>,
                *mut JsonParser_JsonContinuation<T>,
            >,
        >(
            &raw mut guard,
            _AllocatorDestroyRangeReverse::<
                allocator<JsonParser_JsonContinuation<T>>,
                *mut JsonParser_JsonContinuation<T>,
            >::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits::<allocator<JsonParser_JsonContinuation<T>>>::construct_allocator_JsonContinuation_ref(
                *__alloc, __result, iter,
            );
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions::<
            _AllocatorDestroyRangeReverse<
                allocator<JsonParser_JsonContinuation<T>>,
                *mut JsonParser_JsonContinuation<T>,
            >,
        >::__complete(&raw mut guard);
        __allocator_destroy_allocator_JsonContinuation_ref::<T>(__alloc, __first, __last);
    }
}
