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

use crate::lib::__algorithm::move_::{
    __Cr_move__T_T_T_118_aa873, __Cr_move__T_T_T_118_e2d17, __Cr_move__T_T_T_118_f980f, __Cr_move__T_T_T_118_fe517,
};
use crate::lib::__algorithm::move_backward::{__Cr_move_backward_T_T_T_128_95c83, __Cr_move_backward_T_T_T_128_c8c41};
use crate::lib::__iterator::distance::__Cr_distance_T_T_73_400bf;
use crate::lib::__iterator::move_iterator::move_iterator;
use crate::lib::__iterator::wrap_iter::__wrap_iter;
use crate::lib::__memory::allocate_at_least::{
    __Cr___allocate_at_least_T_usize_45_7b1e9, __Cr___allocate_at_least_T_usize_45_a23df,
    __Cr___allocate_at_least_T_usize_45_d375d, __allocation_result,
};
use crate::lib::__memory::allocator::{
    allocator, allocator_pair_usize_const_i8_ptr, allocator_pair_usize_usize_ptr, allocator_string_view,
};
use crate::lib::__memory::allocator_traits::{allocator_traits, allocator_traits_allocator_string};
use crate::lib::__memory::shared_ptr::{shared_ptr, weak_ptr};
use crate::lib::__memory::uninitialized_algorithms::{
    __Cr___uninitialized_allocator_relocate_T_T_T_T_402_9d3c7,
    __Cr___uninitialized_allocator_relocate_T_T_T_T_402_bff0f,
    __Cr___uninitialized_allocator_relocate_T_T_T_T_402_f3133, __uninitialized_allocator_relocate_921f,
};
use crate::lib::__memory::unique_ptr::{
    __Cr_default_delete_b7b17, __Cr_unique_ptr_3dab3, __Cr_unique_ptr_80a71, __Cr_unique_ptr_Task_abff1,
    unique_ptr_IdleTask, unique_ptr_i8_array, unique_ptr_u32, unique_ptr_u8_array,
};
use crate::lib::__optional::optional::{__Cr_optional_15d95, __Cr_optional_695cf};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__type_traits::integral_constant::integral_constant;
use crate::lib::__utility::pair::{
    __Cr_pair_fn_void_ptr_0232b, pair, pair_const_string_const_string, pair_const_string_f64,
    pair_const_string_view_i32, pair_const_u32_string, pair_span_const_u8_span_const_u8, pair_string_view_bool,
};
use crate::lib::__utility::swap::__Cr_swap_T_T_41_4e003;
use crate::lib::__vector::vector::{
    __Cr_vector_a38e9, vector_ElementOfImplCorpusType, vector_JsType, vector__ConstructTransaction, vector_i32,
    vector_isize, vector_string, vector_u16,
};
use crate::lib::array::__Cr_array_b7f31;
use crate::lib::list::{__Cr_list_f801f, list_ElementOfImplCorpusType, list_i32, list_tuple_i8};
use crate::lib::map::{__map_iterator, map_i32_i32};
use crate::lib::span::__Cr_span_af3c9;
use crate::lib::string::basic_string;
use crate::lib::string_view::basic_string_view;
use crate::lib::third_party::icu::source::common::unicode::locid::Locale;
use crate::lib::third_party::icu::source::common::unicode::unistr::UnicodeString;
use crate::lib::tuple::{__Cr_tuple_39ed7, tuple_array_i32_4};
use crate::opaque::JSDispatchHandleAliasTag;
use crate::src::base::address_region::AddressRegion;
use crate::src::base::platform::platform::OS_SharedLibraryAddress;
use crate::src::base::platform::platform_linux::MemoryRegion;
use crate::src::common::globals::WasmCodePointer;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::element_of_impl::ElementOfImplCorpusType;
#[cfg(feature = "benchmarks")]
use crate::lib::__memory::unique_ptr::unique_ptr_Benchmark;
#[cfg(feature = "benchmarks")]
use crate::third_party::google_benchmark_chrome::src::include::benchmark::reporter::BenchmarkReporter_Run;
#[cfg(feature = "benchmarks")]
use crate::third_party::google_benchmark_chrome::src::include::benchmark::sysinfo::CPUInfo_CacheInfo;
#[cfg(feature = "benchmarks")]
use crate::third_party::google_benchmark_chrome::src::src::benchmark_api_internal::BenchmarkInstance;
#[cfg(feature = "benchmarks")]
use crate::third_party::google_benchmark_chrome::src::src::benchmark_runner::BenchmarkRunner;
#[cfg(feature = "builtins")]
use crate::lib::__memory::unique_ptr::{__Cr_unique_ptr_Block_484a5, unique_ptr_CodeAssemblerLabel, unique_ptr_Handler};
#[cfg(feature = "cctest")]
use crate::lib::__memory::unique_ptr::{unique_ptr_ApiTestFuzzer, unique_ptr_MockTraceObject};
#[cfg(feature = "cctest")]
use crate::test_::cctest::cctest::RegisterThreadedTest;
#[cfg(feature = "cctest")]
use crate::test_::cctest::test_api_stack_traces::{DynamicScriptCompiledEvent, PersistentScriptData};
#[cfg(feature = "cctest")]
use crate::test_::cctest::test_disasm_regex_helper::RegexParser_SymbolVectorElem;
#[cfg(feature = "cctest")]
use crate::test_::cctest::test_lockers::JoinableThread;
#[cfg(feature = "debug_helper")]
use crate::lib::__memory::unique_ptr::{unique_ptr_ObjectProperty, unique_ptr_StructProperty};
#[cfg(feature = "debug_helper")]
use crate::tools::debug_helper::debug_helper::{ObjectProperty, StructProperty};
#[cfg(feature = "debug_helper")]
use crate::tools::debug_helper::get_object_properties::TypedObject;
#[cfg(feature = "redline")]
use crate::experimental::redline::base::json_parser::JsonValue;
#[cfg(feature = "redline")]
use crate::experimental::redline::core_::builder::{Builder_MemberSlot, Builder_Slot, Variable};
#[cfg(feature = "redline")]
use crate::experimental::redline::core_::component::Component;
#[cfg(feature = "redline")]
use crate::experimental::redline::core_::environment::{
    BuiltinFunction, BuiltinGlobal, BuiltinType, DiscoveredApi, DiscoveredMember, EnumList,
    Environment_DiscoveredSignatureEntry, OptionsBag,
};
#[cfg(feature = "redline")]
use crate::experimental::redline::core_::program::Program;
#[cfg(feature = "redline")]
use crate::experimental::redline::core_::tunable::Tunable;
#[cfg(feature = "redline")]
use crate::experimental::redline::corpus::corpus::RarityState_Entry;
#[cfg(feature = "redline")]
use crate::experimental::redline::engine::amplifier::Rule;
#[cfg(feature = "redline")]
use crate::experimental::redline::engine::fuzzer::Fuzzer_TargetFlagEntry;
#[cfg(feature = "redline")]
use crate::experimental::redline::exec::coverage::{CoverageMap_Region, CoverageMap_WatchRun};
#[cfg(feature = "redline")]
use crate::experimental::redline::fast::arena::{Arena_Destructor, Arena_Segment};
#[cfg(feature = "redline")]
use crate::experimental::redline::fast::ast::{
    Expression, Identifier, Node, Statement, SwitchCase, TemplateElement, VariableDeclarator,
};
#[cfg(feature = "redline")]
use crate::experimental::redline::fast::parser::Parser_FunctionState;
#[cfg(feature = "redline")]
use crate::experimental::redline::fast::printer::NodeSpan;
#[cfg(feature = "redline")]
use crate::experimental::redline::fast::scope::{
    Binding, Scope, ScopeBuilder_AnnexBFunction, ScopeBuilder_PendingReference,
};
#[cfg(feature = "redline")]
use crate::experimental::redline::generators::api_generators::{HostObject, Param};
#[cfg(feature = "redline")]
use crate::experimental::redline::generators::codegen::CodeGen_BooleanMethodCall_Candidate;
#[cfg(feature = "redline")]
use crate::experimental::redline::generators::generator::{GenContext, Generator};
#[cfg(feature = "redline")]
use crate::experimental::redline::generators::generators::{GenReturnOverride_Accessor, GenReturnOverride_Receiver};
#[cfg(feature = "redline")]
use crate::experimental::redline::generators::members::ClassMemberPlan_Member;
#[cfg(feature = "redline")]
use crate::experimental::redline::generators::values_generators::ViewInfo;
#[cfg(feature = "redline")]
use crate::experimental::redline::generators::wasm_module::{WasmBuilder_Global, WasmSignature};
#[cfg(feature = "redline")]
use crate::experimental::redline::minimizer::minimizer::{ExpressionSimplifier_Slot, Reducer};
#[cfg(feature = "redline")]
use crate::experimental::redline::mutators::explore::{ExploreArg, ExploreProbe};
#[cfg(feature = "redline")]
use crate::experimental::redline::mutators::mutator::Mutator;
#[cfg(feature = "redline")]
use crate::experimental::redline::mutators::probing::Hit;
#[cfg(feature = "redline")]
use crate::lib::__memory::unique_ptr::{unique_ptr_Generator, unique_ptr_Mutator, unique_ptr_Reducer, unique_ptr_Worker};
#[cfg(feature = "redline")]
use crate::lib::__utility::pair::{pair_string_JsonValue, pair_string_view_Expression_ptr};
#[cfg(feature = "redline")]
use crate::lib::__vector::vector::{__Cr_vector_Expression_ptr_1a37f, __Cr_vector_Statement_ptr_35b77, vector_ArgSpec};
#[cfg(feature = "shell")]
use crate::lib::__memory::unique_ptr::unique_ptr_SerializationData;
#[cfg(feature = "shell")]
use crate::lib::__tree::__tree_iterator_c53f;
#[cfg(feature = "shell")]
use crate::lib::__utility::pair::pair_Global_String__Global_Module;
#[cfg(feature = "shell")]
use crate::lib::tuple::tuple_Global_Promise_67ea;
#[cfg(feature = "shell")]
use crate::src::d8::async_hooks_wrapper::{AsyncContext, AsyncHooksWrap};
#[cfg(feature = "shell")]
use crate::src::d8::d8::{BundlePart, Realm, TryExecuteBundle_ExecutionItem};
#[cfg(feature = "testing")]
use crate::lib::__filesystem::path::path;
#[cfg(feature = "testing")]
use crate::lib::__memory::unique_ptr::{unique_ptr_SetupGlobalTask, unique_ptr_WasmFunctionCompiler};
#[cfg(feature = "testing")]
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_spec_builders::ExpectationBase;
#[cfg(feature = "testing")]
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Environment, TestEventListener, TestInfo, TestProperty, TestSuite,
};
#[cfg(feature = "testing")]
use crate::third_party::googletest::src::googletest::include::gtest::gtest_matchers::{
    Matcher, MatcherDescriberInterface, Matcher_f37d, Matcher_string_ref,
};
#[cfg(feature = "testing")]
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResult;
#[cfg(feature = "testing")]
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_param_util::{
    ParameterizedTestSuiteInfoBase, ParameterizedTestSuiteInfo_InstantiationInfo,
};
#[cfg(feature = "testing")]
use crate::third_party::googletest::src::googletest::src::gtest_internal::TraceInfo;
#[cfg(feature = "testing")]
use crate::tools::wasm::module_inspector::InstructionStatistics_Entry;
#[cfg(feature = "tests")]
use crate::lib::__memory::uninitialized_algorithms::__Cr___uninitialized_allocator_relocate_allocator_Chunk_ref_Chunk_ptr_Chunk_ptr_Chunk_p_263cd;
#[cfg(feature = "tests")]
use crate::test_::common::collector::Collector_Chunk;
#[cfg(feature = "torque_base")]
use crate::lib::__memory::unique_ptr::{
    unique_ptr_AggregateType, unique_ptr_AstNode, unique_ptr_Binding_LocalLabel, unique_ptr_Binding_LocalValue,
    unique_ptr_BitFieldStructType, unique_ptr_Declarable, unique_ptr_InstanceTypeTree, unique_ptr_Namespace,
    unique_ptr_Rule, unique_ptr_Symbol, unique_ptr_Type,
};
#[cfg(feature = "torque_base")]
use crate::lib::__utility::pair::{pair_GenericCallable_ptr_string, pair_const_string_JsonValue};
#[cfg(feature = "torque_base")]
use crate::lib::__vector::vector::vector_Declaration_ptr;
#[cfg(feature = "torque_base")]
use crate::lib::map::JsonObject;
#[cfg(feature = "torque_base")]
use crate::src::torque::ast::{
    Annotation, BitFieldDeclaration, ClassFieldExpression, ConditionalAnnotation, Declaration, EnumDescription,
    EnumDescription_Entry, GenericParameter, LabelAndTypes, NameAndExpression, NameAndTypeExpression,
    StructFieldExpression, TryHandler, TypeExpression, TypeswitchCase,
};
#[cfg(feature = "torque_base")]
use crate::src::torque::cpp_builder::Function_Parameter;
#[cfg(feature = "torque_base")]
use crate::src::torque::declarable::{
    Builtin, Declarable, ExternMacro, GenericCallable, GenericType, Macro, Method, Namespace, RuntimeFunction,
    TorqueMacro, TypeAlias, TypeConstraint,
};
#[cfg(feature = "torque_base")]
use crate::src::torque::earley_parser::{Item, MatchedInput, ParseResult, Symbol};
#[cfg(feature = "torque_base")]
use crate::src::torque::global_context::GlobalContext_KytheInlineMetadata;
#[cfg(feature = "torque_base")]
use crate::src::torque::implementation_visitor::LocalLabel;
#[cfg(feature = "torque_base")]
use crate::src::torque::instructions::{DefinitionLocation, Instruction};
#[cfg(feature = "torque_base")]
use crate::src::torque::source_positions::{SourceId, SourcePosition};
#[cfg(feature = "torque_base")]
use crate::src::torque::torque_parser::EnumEntry;
#[cfg(feature = "torque_base")]
use crate::src::torque::types::{
    AggregateType, BitField, BuiltinPointerType, ClassType, Field, LabelDeclaration, Signature, Type, TypeChecker,
    VisitResult,
};
#[cfg(feature = "torque_base")]
use crate::src::torque::utils::TorqueMessage;
#[cfg(feature = "unittests")]
use crate::experimental::fuzztests::modules_fuzztest::{DriverActionSpec, EdgeSpec, SourceModuleSpec, StmtSpec};
#[cfg(feature = "unittests")]
use crate::include::cppgc::member::BasicMember_const_GCed_a77d;
#[cfg(feature = "unittests")]
use crate::include::cppgc::persistent::BasicPersistent_GCed_240_StrongPersistentPolicy;
#[cfg(feature = "unittests")]
use crate::lib::__memory::allocator::allocator_DictionaryEntry_string;
#[cfg(feature = "unittests")]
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
#[cfg(feature = "unittests")]
use crate::lib::__memory::uninitialized_algorithms::{
    __Cr___uninitialized_allocator_relocate_T_T_T_T_402_1a4a9,
    __Cr___uninitialized_allocator_relocate_T_T_T_T_402_e3093,
    __uninitialized_allocator_relocate_allocator_InstantiationInfo_ref,
};
#[cfg(feature = "unittests")]
use crate::lib::__memory::unique_ptr::{
    unique_ptr_6b6d, unique_ptr_9903, unique_ptr_ConcurrentAllocationThread, unique_ptr_DeserializeThread,
    unique_ptr_IdentityMapOnClientThread, unique_ptr_InfiniteLooperThread, unique_ptr_IsolateAllocatingThread,
    unique_ptr_MergeThread, unique_ptr_SharedFixedArrayAllocationThread, unique_ptr_SharedMapSpaceAllocationThread,
    unique_ptr_SharedOldSpaceAllocationThread, unique_ptr_b3bc, unique_ptr_c1d7, unique_ptr_c5fa,
};
#[cfg(feature = "unittests")]
use crate::lib::__optional::optional::__optional_move_base_ASTNode_0;
#[cfg(feature = "unittests")]
use crate::lib::__utility::pair::{pair_fn_const_void_ptr, pair_span_const_u8_9d38, pair_string_Regexp_ptr};
#[cfg(feature = "unittests")]
use crate::lib::__vector::vector::__Cr_vector_Edge_d92ad;
#[cfg(feature = "unittests")]
use crate::lib::json::value::Value;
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
    tuple_cefd, tuple_d5eb, tuple_d73d, tuple_f893, tuple_fff1, tuple_i32_TestCaseData, tuple_i32_i32_tuple_i32,
    tuple_i32_i32_vector_u8, tuple_i32_i32_vector_u8_bool, tuple_list_i32_list_i32, tuple_string_CopyableAny,
    tuple_string_string, tuple_u8_ElementOfImplCorpusType, tuple_vector_i32_i32,
};
#[cfg(feature = "unittests")]
use crate::lib::variant::{
    variant_00fe, variant_37e9, variant_CopyableAny_dc04, variant_CopyableAny_f486, variant_d3fa, variant_e1d0,
    variant_ede0,
};
#[cfg(feature = "unittests")]
use crate::src::zone::zone_allocator::{
    RecyclingZoneAllocator_SnapshotTableEntry_i32_Data_ptr, RecyclingZoneAllocator_d769,
    internal_RecyclingZoneAllocator_SnapshotData_ptr_2a861, internal_RecyclingZoneAllocator_SnapshotData_ptr_bb3a5,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::base::utils::random_number_generator_unittest::RandomNumberGeneratorTest;
#[cfg(feature = "unittests")]
use crate::test_::unittests::compiler::backend::instruction_sequence_unittest::{
    InstructionSequenceTest_BlockCompletion, InstructionSequenceTest_LoopData,
};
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
use crate::test_::unittests::compiler::turboshaft::snapshot_table_unittest::{
    SnapshotTableTest_ChangeTrackingSnapshotTable_Test_TestBody_KeyData, SnapshotTableTest_KeyData_Test_TestBody_Data,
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
use crate::test_::unittests::heap::cppgc::allocation_unittest::TestAllocationSampler_Allocation;
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc::free_list_unittest::Block;
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc::persistent_family_unittest::GCed;
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc_js::unified_heap_snapshot_unittest::EphemeronKey;
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::global_handles_unittest::TracedReferenceWrapper;
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::inner_pointer_resolution_unittest::InnerPointerResolutionTest_ObjectRequest;
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::safepoint_unittest::{ParkedThread, RunningThread};
#[cfg(feature = "unittests")]
use crate::test_::unittests::interpreter::bytecode_generator_unittest::{BytecodeGeneratorTest, GoldenCase};
#[cfg(feature = "unittests")]
use crate::test_::unittests::interpreter::bytecode_register_optimizer_unittest::BytecodeRegisterOptimizerTest_RegisterTransfer;
#[cfg(feature = "unittests")]
use crate::test_::unittests::interpreter::source_positions_unittest::SourcePositionTest;
#[cfg(feature = "unittests")]
use crate::test_::unittests::parser::scanner_streams_unittest::ChunkSource_Chunk;
#[cfg(feature = "unittests")]
use crate::test_::unittests::profiler::heap_snapshot_scopes_unittest::{
    SnapshotScopeId, SnapshotSourceScopeData, VariableDefinition,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::sandbox::bytecode_verifier_unittest::BytecodeVerifierForbiddenRuntimeFunctionTest;
#[cfg(feature = "unittests")]
use crate::test_::unittests::snapshot::serialize_unittest::InternalFieldData;
#[cfg(feature = "unittests")]
use crate::test_::unittests::strings::shared_strings_unittest::{OneByteResource, TwoByteResource};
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
use crate::test_::unittests::wasm::simd_cross_compiler_determinism_fuzztest::FuzzBinopOp;
#[cfg(feature = "unittests")]
use crate::test_::unittests::wasm::trap_handler_native_unittest::{TrapHandlerStyle, TrapHandlerTest};
#[cfg(feature = "unittests")]
use crate::test_::unittests::wasm::type_canonicalization_fuzztest::{FieldType, RecursionGroup, SubType, ValType};
#[cfg(feature = "unittests")]
use crate::test_::unittests::wasm::wasm_usecounters::{CompileType, WasmUseCounterTest};
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::any::CopyableAny;
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::domains::in_grammar_impl::ASTNode;
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::domains::regexp_dfa::{
    RegexpDFA_Edge, RegexpDFA_State, RegexpDFA_State_StateTransition,
};
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::io::FilePathAndData;
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::runtime::{FuzzTest, FuzzTestFuzzerImpl_Input};
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::serialization::IRObject;
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::table_of_recent_compares::DictionaryEntry;
#[cfg(feature = "unittests")]
use crate::third_party::re2::src::re2::compile::Frag;
#[cfg(feature = "unittests")]
use crate::third_party::re2::src::re2::dfa::DFA_State;
#[cfg(feature = "unittests")]
use crate::third_party::re2::src::re2::nfa::NFA_Thread;
#[cfg(feature = "unittests")]
use crate::third_party::re2::src::re2::parse::{Frame, Splice};
#[cfg(feature = "unittests")]
use crate::third_party::re2::src::re2::prefilter::{Prefilter, Prefilter_Info};
#[cfg(feature = "unittests")]
use crate::third_party::re2::src::re2::prefilter_tree::PrefilterTree_Entry;
#[cfg(feature = "unittests")]
use crate::third_party::re2::src::re2::prog::Prog_Inst;
#[cfg(feature = "unittests")]
use crate::third_party::re2::src::re2::re2::RE2;
#[cfg(feature = "unittests")]
use crate::third_party::re2::src::re2::regexp::{Regexp, RuneRange};
#[cfg(feature = "unittests")]
use crate::third_party::re2::src::re2::walker::WalkState;
#[cfg(feature = "v8")]
use crate::experimental::redline::core_::builder::{KnownKey, PrivateName};
#[cfg(feature = "v8")]
use crate::gen_::src::inspector::protocol::Protocol::{DictionaryValue, ValueParserHandler_ContainerState};
#[cfg(feature = "v8")]
use crate::include::cppgc::cross_thread_persistent::BasicCrossThreadPersistent;
#[cfg(feature = "v8")]
use crate::include::cppgc::heap_statistics::{
    HeapStatistics_ObjectStatsEntry, HeapStatistics_PageStatistics, HeapStatistics_SpaceStatistics,
};
#[cfg(feature = "v8")]
use crate::include::cppgc::internal::pointer_policies::{
    StrongCrossThreadPersistentPolicy, StrongPersistentPolicy, WeakCrossThreadPersistentPolicy, WeakPersistentPolicy,
};
#[cfg(feature = "v8")]
use crate::include::cppgc::persistent::BasicPersistent;
#[cfg(feature = "v8")]
use crate::include::v8_array_buffer::{ArrayBuffer, BackingStore, SharedArrayBuffer};
#[cfg(feature = "v8")]
use crate::include::v8_callbacks::JitCodeEvent_line_info_t;
#[cfg(feature = "v8")]
use crate::include::v8_container::Array;
#[cfg(feature = "v8")]
use crate::include::v8_context::Context;
#[cfg(feature = "v8")]
use crate::include::v8_inspector::{V8StackFrame, V8StackTraceId, V8URLBreakpoint};
#[cfg(feature = "v8")]
use crate::include::v8_isolate::Isolate;
#[cfg(feature = "v8")]
use crate::include::v8_local_handle::{Local, LocalUnchecked};
#[cfg(feature = "v8")]
use crate::include::v8_message::Message;
#[cfg(feature = "v8")]
use crate::include::v8_metrics::{
    GarbageCollectionFullMainThreadIncrementalMark, GarbageCollectionFullMainThreadIncrementalSweep,
    Recorder_ContextId, WasmModuleCompiled, WasmModuleDecoded, WasmModuleInstantiated,
};
#[cfg(feature = "v8")]
use crate::include::v8_object::Object;
#[cfg(feature = "v8")]
use crate::include::v8_persistent_handle::Global;
#[cfg(feature = "v8")]
use crate::include::v8_primitive::String_;
#[cfg(feature = "v8")]
use crate::include::v8_profiler::{
    AllocationProfile_Allocation, AllocationProfile_Node, AllocationProfile_Sample, CpuProfileDeoptFrame,
    CpuProfileDeoptInfo, CpuProfileNode, HeapStatsUpdate,
};
#[cfg(feature = "v8")]
use crate::include::v8_script::{Module, ScriptCompiler_FlexibleExternalSourceStream_Chunk};
#[cfg(feature = "v8")]
use crate::include::v8_snapshot::StartupData;
#[cfg(feature = "v8")]
use crate::include::v8_traced_handle::TracedReference;
#[cfg(feature = "v8")]
use crate::include::v8_unwinder::MemoryRange;
#[cfg(feature = "v8")]
use crate::include::v8_wasm::{CompiledWasmModule, WasmModuleObject};
#[cfg(feature = "v8")]
use crate::lib::__memory::allocate_at_least::__Cr___allocate_at_least_T_usize_45_a6fd3;
#[cfg(feature = "v8")]
use crate::lib::__memory::allocator::{
    allocator_JSDispatchHandle, allocator_TaggedImpl_1_usize, allocator_de5c, allocator_pair_VariableProxy_ptr_i32,
    allocator_pair_i32_V8StackTraceId_ptr, allocator_ssub_match,
};
#[cfg(feature = "v8")]
use crate::lib::__memory::uninitialized_algorithms::{
    __Cr___uninitialized_allocator_relocate_T_T_T_T_402_90275,
    __Cr___uninitialized_allocator_relocate_allocator_Chunk_ref_Chunk_ptr_Chunk_ptr_Chunk_p_6fdbd,
    __uninitialized_allocator_relocate_allocator_JsonContinuation_ref,
};
#[cfg(feature = "v8")]
use crate::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_CallFrame_2b440, __Cr_unique_ptr_CallFrame_bd9ae, __Cr_unique_ptr_Domain_886c1,
    __Cr_unique_ptr_Domain_c2cac, __Cr_unique_ptr_Inspectable_231ba, __Cr_unique_ptr_PropertyDescriptor_dfb65,
    __Cr_unique_ptr_RemoteObject_46b3c, __Cr_unique_ptr_SearchMatch_25ae3, __Cr_unique_ptr_SearchMatch_f5056,
    unique_ptr_AsyncCompileJob, unique_ptr_BaseSpace, unique_ptr_BlockVector, unique_ptr_BreakLocation,
    unique_ptr_CachedData, unique_ptr_CallArgument, unique_ptr_CollectGarbageCallback,
    unique_ptr_CompilationEventCallback, unique_ptr_ConsumeCodeCacheTask, unique_ptr_CoverageRange,
    unique_ptr_CpuProfile, unique_ptr_CustomSpaceBase, unique_ptr_DebugSymbols, unique_ptr_DelayedEventBase,
    unique_ptr_DictionaryValue, unique_ptr_EntryPreview, unique_ptr_Evacuator, unique_ptr_FunctionCoverage,
    unique_ptr_HeapSnapshot, unique_ptr_InternalPropertyDescriptor, unique_ptr_Location, unique_ptr_LocationRange,
    unique_ptr_Node, unique_ptr_ParallelItem, unique_ptr_PositionTickInfo, unique_ptr_PrivatePropertyDescriptor,
    unique_ptr_ProfileNode, unique_ptr_PropertyPreview, unique_ptr_QueueImpl, unique_ptr_ResolvedBreakpoint,
    unique_ptr_SamplingHeapProfileNode, unique_ptr_SamplingHeapProfileSample, unique_ptr_Scavenger, unique_ptr_Scope,
    unique_ptr_ScriptCoverage, unique_ptr_ScriptPosition, unique_ptr_StackMemory, unique_ptr_TaskState,
    unique_ptr_TraceBufferChunk, unique_ptr_TurbofanCompilationJob, unique_ptr_UpdatingItem,
    unique_ptr_V8ConsoleMessage, unique_ptr_V8DebuggerScript, unique_ptr_Value, unique_ptr_WasmCode,
    unique_ptr_WorkerThread, unique_ptr_array_PersistentNode_256,
};
#[cfg(feature = "v8")]
use crate::lib::__thread::thread::thread;
#[cfg(feature = "v8")]
use crate::lib::__utility::pair::{
    __Cr_pair_fn_void_ptr_77475, __Cr_pair_fn_void_ptr_b2c61, __Cr_pair_u32_UnresolvedForwardRef_55b09,
    __Cr_pair_u32_UnresolvedForwardRef_a616e, pair_1640, pair_41d9, pair_9527, pair_Global_Context_const_i8_ptr,
    pair_Handle_Object_Handle_Object, pair_JSDispatchHandle_u16, pair_Literal_ptr_7e99, pair_Literal_ptr_f5fa,
    pair_Tagged_String__i32, pair_a11d, pair_shared_ptr_NativeModule_bool, pair_span_const_u8_f2cd,
    pair_u32_CallTargetVector,
};
#[cfg(feature = "v8")]
use crate::lib::__vector::vector::{vector_DeserializationUnit, vector_Part, vector_ValueType};
#[cfg(feature = "v8")]
use crate::lib::regex::{__state_i8, sub_match};
#[cfg(feature = "v8")]
use crate::lib::tuple::{tuple_Flag_ptr_Flag_ptr, tuple_Tagged_HeapObject_SlotType_usize, tuple_u32_u32_u32};
#[cfg(feature = "v8")]
use crate::lib::unordered_map::unordered_map_9342;
#[cfg(feature = "v8")]
use crate::lib::variant::{
    variant_ElementOfImplCorpusType_i32, variant_ElementOfImplCorpusType_u32, variant_ExitCodeT_SignalT,
    variant_HistogramUpdate_4b84, variant_WasmValue_PrintSymbol, variant_i32_string,
    variant_i8_ElementOfImplCorpusType,
};
#[cfg(feature = "v8")]
use crate::src::api::api::FastIterateArray_Entry;
#[cfg(feature = "v8")]
use crate::src::ast::ast::{FunctionLiteral, VariableProxy};
#[cfg(feature = "v8")]
use crate::src::base::discriminated_union::DiscriminatedUnion_f0d8;
#[cfg(feature = "v8")]
use crate::src::base::hashmap_entry::TemplateHashMapEntry_d008;
#[cfg(feature = "v8")]
use crate::src::base::strong_alias::StrongAlias;
#[cfg(feature = "v8")]
use crate::src::base::unique_array::UniqueArray;
#[cfg(feature = "v8")]
use crate::src::base::vector::base_Vector_d161b;
#[cfg(feature = "v8")]
use crate::src::baseline::baseline_batch_compiler::BaselineCompilerTask;
#[cfg(feature = "v8")]
use crate::src::builtins::builtins_console::Formatter_State;
#[cfg(feature = "v8")]
use crate::src::codegen::assembler::JumpOptimizationInfo_JumpInfo;
#[cfg(feature = "v8")]
use crate::src::codegen::background_merge_task::BackgroundMergeTask_NewCompiledDataForCachedSfi;
#[cfg(feature = "v8")]
use crate::src::codegen::code_comments::CodeCommentEntry;
#[cfg(feature = "v8")]
use crate::src::codegen::compiler::{
    DeferredFinalizationJobData, FinalizeUnoptimizedCompilationData, TurbofanCompilationJob,
};
#[cfg(feature = "v8")]
use crate::src::codegen::jump_table_info::JumpTableInfoEntry;
#[cfg(feature = "v8")]
use crate::src::codegen::label::Label;
#[cfg(feature = "v8")]
use crate::src::codegen::machine_type::MachineType;
#[cfg(feature = "v8")]
use crate::src::codegen::optimized_compilation_info::OptimizedCompilationInfo_InlinedFunctionHolder;
#[cfg(feature = "v8")]
use crate::src::codegen::safepoint_table::SafepointTableBuilder_CompressedEntry;
#[cfg(feature = "v8")]
use crate::src::codegen::source_position::SourcePositionInfo;
#[cfg(feature = "v8")]
use crate::src::codegen::source_position_table::PositionTableEntry;
#[cfg(feature = "v8")]
use crate::src::codegen::x64::register_x64::{Register, XMMRegister};
#[cfg(feature = "v8")]
use crate::src::compiler::backend::code_generator_impl::DeoptimizationExit;
#[cfg(feature = "v8")]
use crate::src::compiler::backend::instruction::{
    AllocatedOperand, ConstantOperand, FrameStateDescriptor, InstructionOperand, LocationOperand, MoveOperands,
    RpoNumber,
};
#[cfg(feature = "v8")]
use crate::src::compiler::backend::register_allocator_verifier::PendingAssessment;
#[cfg(feature = "v8")]
use crate::src::compiler::bytecode_analysis::BytecodeAnalysis_BytecodeAnalysisImpl_LoopStackEntry;
#[cfg(feature = "v8")]
use crate::src::compiler::bytecode_graph_builder::{
    BytecodeGraphBuilder_ExceptionHandler, BytecodeGraphBuilder_OsrIteratorState_IteratorsStates,
};
#[cfg(feature = "v8")]
use crate::src::compiler::code_assembler::{CodeAssemblerExceptionHandlerLabel, CodeAssemblerLabel};
#[cfg(feature = "v8")]
use crate::src::compiler::control_equivalence::ControlEquivalence_DFSStackEntry;
#[cfg(feature = "v8")]
use crate::src::compiler::escape_analysis::EffectGraphReducer_NodeState;
#[cfg(feature = "v8")]
use crate::src::compiler::feedback_source::FeedbackSource;
#[cfg(feature = "v8")]
use crate::src::compiler::graph_reducer::GraphReducer_NodeState;
#[cfg(feature = "v8")]
use crate::src::compiler::node::Edge;
#[cfg(feature = "v8")]
use crate::src::compiler::operator::Operator;
#[cfg(feature = "v8")]
use crate::src::compiler::persistent_map::compiler_PersistentMap_7814f;
#[cfg(feature = "v8")]
use crate::src::compiler::raw_machine_assembler::RawMachineAssembler_MakeReschedulable_LoopHeader;
#[cfg(feature = "v8")]
use crate::src::compiler::schedule::BasicBlock;
#[cfg(feature = "v8")]
use crate::src::compiler::simplified_lowering::RepresentationSelector_NodeState;
#[cfg(feature = "v8")]
use crate::src::compiler::simplified_operator::ElementAccess;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::index::OpIndex;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::late_load_elimination_reducer::{KeyData, MapMaskAndOr};
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::operations::VariableData;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::snapshot_table::{
    SnapshotTable_SnapshotData, turboshaft_SnapshotTableEntry_0c7b9, turboshaft_SnapshotTableEntry_13633,
};
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::store_store_elimination_reducer::{MaybeRedundantStoresKeyData, StoreObservability};
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::turbolev_graph_builder::GraphBuildingNodeProcessor_GeneratorSplitEdge;
#[cfg(feature = "v8")]
use crate::src::compiler::zone_stats::ZoneStats_StatsScope;
#[cfg(feature = "v8")]
use crate::src::compiler_dispatcher::lazy_compile_dispatcher::LazyCompileDispatcher_Job;
#[cfg(feature = "v8")]
use crate::src::debug::debug_coverage::{CoverageBlock, CoverageFunction, CoverageScript, SharedFunctionInfoAndCount};
#[cfg(feature = "v8")]
use crate::src::debug::debug_evaluate::DebugEvaluate_ContextBuilder_ContextChainElement;
#[cfg(feature = "v8")]
use crate::src::debug::debug_interface::{Script, WasmScript_DebugSymbols};
#[cfg(feature = "v8")]
use crate::src::debug::interface_types::{BreakLocation, Location};
#[cfg(feature = "v8")]
use crate::src::deoptimizer::deoptimizer::Deoptimizer_ValueToMaterialize;
#[cfg(feature = "v8")]
use crate::src::deoptimizer::translated_state::{TranslatedFrame_iterator, TranslatedState_ObjectPosition};
#[cfg(feature = "v8")]
use crate::src::diagnostics::objects_printer::StackTraceDebugDetails;
#[cfg(feature = "v8")]
use crate::src::execution::local_isolate::LocalIsolate;
#[cfg(feature = "v8")]
use crate::src::execution::microtask_queue::MicrotaskQueue;
#[cfg(feature = "v8")]
use crate::src::flags::flags_impl::Flag;
#[cfg(feature = "v8")]
use crate::src::handles::global_handles::{GlobalHandles_Node, GlobalHandles_PendingPhantomCallback};
#[cfg(feature = "v8")]
use crate::src::handles::handles::{DirectHandleUnchecked, Handle};
#[cfg(feature = "v8")]
use crate::src::handles::traced_handles::TracedNodeBlock;
#[cfg(feature = "v8")]
use crate::src::heap::allocation_observer::AllocationCounter_AllocationObserverCounter;
#[cfg(feature = "v8")]
use crate::src::heap::base::worklist::Worklist_Local;
#[cfg(feature = "v8")]
use crate::src::heap::cppgc_internal::free_list::FreeList_Block;
#[cfg(feature = "v8")]
use crate::src::heap::cppgc_internal::heap_base::{HeapBase, MoveListener};
#[cfg(feature = "v8")]
use crate::src::heap::cppgc_internal::heap_object_header::HeapObjectHeader;
#[cfg(feature = "v8")]
use crate::src::heap::cppgc_internal::heap_page::{BasePage, NormalPage};
#[cfg(feature = "v8")]
use crate::src::heap::cppgc_internal::heap_space::NormalPageSpace;
#[cfg(feature = "v8")]
use crate::src::heap::cppgc_internal::page_memory::PageMemoryRegion;
#[cfg(feature = "v8")]
use crate::src::heap::cppgc_internal::prefinalizer_handler::PreFinalizer;
#[cfg(feature = "v8")]
use crate::src::heap::cppgc_internal::stats_collector::StatsCollector_AllocationObserver;
#[cfg(feature = "v8")]
use crate::src::heap::cppgc_internal::sweeper::{Sweeper_SweepingOnMutatorThreadObserver, SweepingState_SweptPageState};
#[cfg(feature = "v8")]
use crate::src::heap::gc_callbacks::{GCCallbacksInSafepoint_CallbackData, GCCallbacks_CallbackData};
#[cfg(feature = "v8")]
use crate::src::heap::heap::HeapObjectAllocationTracker;
#[cfg(feature = "v8")]
use crate::src::heap::large_page::LargePage;
#[cfg(feature = "v8")]
use crate::src::heap::mark_compact::{MigrationObserver, ParallelItem};
#[cfg(feature = "v8")]
use crate::src::heap::marking_worklist::ContextWorklistPair;
#[cfg(feature = "v8")]
use crate::src::heap::memory_pool::{MemoryPool_PooledVirtualMemory, PooledPage};
#[cfg(feature = "v8")]
use crate::src::heap::minor_mark_sweep::YoungGenerationRememberedSetsMarkingWorklist_MarkingItem;
#[cfg(feature = "v8")]
use crate::src::heap::mutable_page::MutablePage;
#[cfg(feature = "v8")]
use crate::src::heap::object_stats::ObjectStats_ObjectData;
#[cfg(feature = "v8")]
use crate::src::heap::parallel_work_item::ParallelWorkItem;
#[cfg(feature = "v8")]
use crate::src::heap::read_only_spaces::{
    ReadOnlyArtifacts_ExternalPointerRegistryEntry, ReadOnlyArtifacts_TrustedPointerRegistryEntry, ReadOnlyPage,
};
#[cfg(feature = "v8")]
use crate::src::heap::safepoint::PerClientSafepointData;
#[cfg(feature = "v8")]
use crate::src::heap::scavenger::PinnedObjectEntry;
#[cfg(feature = "v8")]
use crate::src::heap::slot_set::TypedSlots_TypedSlot;
#[cfg(feature = "v8")]
use crate::src::heap::sweeper::{Sweeper_ConcurrentMajorSweeper, Sweeper_ConcurrentMinorSweeper};
#[cfg(feature = "v8")]
use crate::src::inspector::string_16::String16;
#[cfg(feature = "v8")]
use crate::src::inspector::v8_debugger_agent_impl::{DisassemblyChunk, V8DebuggerAgentImpl_CachedScript};
#[cfg(feature = "v8")]
use crate::src::inspector::v8_debugger_script::V8DebuggerScript;
#[cfg(feature = "v8")]
use crate::src::inspector::v8_heap_profiler_agent_impl::V8HeapProfilerAgentImpl_HeapSnapshotTask;
#[cfg(feature = "v8")]
use crate::src::inspector::v8_profiler_agent_impl::V8ProfilerAgentImpl_ProfileDescriptor;
#[cfg(feature = "v8")]
use crate::src::inspector::v8_stack_trace_impl::AsyncStackTrace;
#[cfg(feature = "v8")]
use crate::src::inspector::value_mirror::{EntryMirror, InternalPropertyMirror, PrivatePropertyMirror, PropertyMirror};
#[cfg(feature = "v8")]
use crate::src::interpreter::bytecode_register_optimizer::BytecodeRegisterOptimizer_RegisterInfo;
#[cfg(feature = "v8")]
use crate::src::json::json_parser::JsonParser_JsonContinuation;
#[cfg(feature = "v8")]
use crate::src::libplatform::default_foreground_task_runner::{
    DefaultForegroundTaskRunner_DelayedEntry, DefaultForegroundTaskRunner_Nestability,
};
#[cfg(feature = "v8")]
use crate::src::libplatform::default_worker_threads_task_runner::DefaultWorkerThreadsTaskRunner_WorkerThread;
#[cfg(feature = "v8")]
use crate::src::libsampler::sampler::Sampler;
#[cfg(feature = "v8")]
use crate::src::logging::code_events::LogEventListener;
#[cfg(feature = "v8")]
use crate::src::maglev::hamt::HAMT_Iterator__StackEntry;
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_code_gen_state::DeferredCodeInfo;
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_graph_builder::MaglevGraphBuilder_HandlerTableEntry;
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_interpreter_frame_state::LoopEffects;
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_ir::{EagerDeoptInfo, LazyDeoptInfo, NodeBase, ValueNode, VirtualObject};
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_pre_regalloc_codegen_processors::LiveRangeAndNextUseProcessor_LoopUsedNodes;
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_range::Range;
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_regalloc::StraightForwardRegisterAllocator_SpillSlotInfo;
#[cfg(feature = "v8")]
use crate::src::maglev::turbolev_escape_analysis::ObjectField;
#[cfg(feature = "v8")]
use crate::src::objects::api_callbacks::{AccessorInfo, InterceptorInfo};
#[cfg(feature = "v8")]
use crate::src::objects::bigint::BigInt;
#[cfg(feature = "v8")]
use crate::src::objects::bytecode_array::BytecodeArray;
#[cfg(feature = "v8")]
use crate::src::objects::code::Code;
#[cfg(feature = "v8")]
use crate::src::objects::contexts::NativeContext;
#[cfg(feature = "v8")]
use crate::src::objects::deoptimization_data::DeoptimizationLiteral;
#[cfg(feature = "v8")]
use crate::src::objects::feedback_cell::FeedbackCell;
#[cfg(feature = "v8")]
use crate::src::objects::feedback_vector::FeedbackVector;
#[cfg(feature = "v8")]
use crate::src::objects::fixed_array::{FixedArray, WeakArrayList};
#[cfg(feature = "v8")]
use crate::src::objects::heap_number::HeapNumber;
#[cfg(feature = "v8")]
use crate::src::objects::heap_object::HeapObject;
#[cfg(feature = "v8")]
use crate::src::objects::instruction_stream::InstructionStream;
#[cfg(feature = "v8")]
use crate::src::objects::intl_objects::NumberFormatSpan;
#[cfg(feature = "v8")]
use crate::src::objects::js_array::JSArray;
#[cfg(feature = "v8")]
use crate::src::objects::js_array_buffer::JSTypedArray;
#[cfg(feature = "v8")]
use crate::src::objects::js_date_time_format::{PatternData, PatternItem};
#[cfg(feature = "v8")]
use crate::src::objects::js_duration_format::Part;
#[cfg(feature = "v8")]
use crate::src::objects::js_function::JSFunction;
#[cfg(feature = "v8")]
use crate::src::objects::js_objects::{JSMessageObject, JSObject, JSReceiver};
#[cfg(feature = "v8")]
use crate::src::objects::js_promise::JSPromise;
#[cfg(feature = "v8")]
use crate::src::objects::map::Map;
#[cfg(feature = "v8")]
use crate::src::objects::module::Module_InState_SourceTextModule_5_6;
#[cfg(feature = "v8")]
use crate::src::objects::name::Name;
#[cfg(feature = "v8")]
use crate::src::objects::property_details::PropertyDetails;
#[cfg(feature = "v8")]
use crate::src::objects::prototype_info::PrototypeInfo;
#[cfg(feature = "v8")]
use crate::src::objects::scope_info::ScopeInfo;
#[cfg(feature = "v8")]
use crate::src::objects::shared_function_info::{IsCompiledScope, SharedFunctionInfo};
#[cfg(feature = "v8")]
use crate::src::objects::slots::ExternalPointerSlot;
#[cfg(feature = "v8")]
use crate::src::objects::source_text_module::SourceTextModule;
#[cfg(feature = "v8")]
use crate::src::objects::string::InternalizedString;
#[cfg(feature = "v8")]
use crate::src::objects::struct_::AccessorPair;
#[cfg(feature = "v8")]
use crate::src::objects::tagged::{Tagged_HeapObject, Tagged_Object, internal_Tagged_c3d49};
#[cfg(feature = "v8")]
use crate::src::objects::tagged_impl::TaggedImpl;
#[cfg(feature = "v8")]
use crate::src::objects::templates::FunctionTemplateInfo;
#[cfg(feature = "v8")]
use crate::src::objects::trusted_object::{ExposedTrustedObject, TrustedObject};
#[cfg(feature = "v8")]
use crate::src::objects::union::Union_JSObject_bc8a;
#[cfg(feature = "v8")]
use crate::src::parsing::parser::Parser;
#[cfg(feature = "v8")]
use crate::src::parsing::parser_base::ParserBase_DeclarationParsingResult_Declaration;
#[cfg(feature = "v8")]
use crate::src::parsing::preparser::PreParser;
#[cfg(feature = "v8")]
use crate::src::parsing::scanner_character_streams::{ChunkedStream_Chunk, Utf8ExternalStreamingStream_Chunk};
#[cfg(feature = "v8")]
use crate::src::profiler::allocation_tracker::{AllocationTraceNode, AllocationTracker_FunctionInfo};
#[cfg(feature = "v8")]
use crate::src::profiler::heap_snapshot_generator::{
    EmbedderGraphImpl_Edge, EntrySourceLocation, HeapEntry, HeapGraphEdge, HeapObjectsMap_EntryInfo,
    HeapObjectsMap_TimeInterval, SourceScopeInfo, SourceScopeUse,
};
#[cfg(feature = "v8")]
use crate::src::profiler::profile_generator::{
    CodeEntry, CodeEntryAndPosition, CpuProfile_SampleInfo, Position, ProfileNode,
    SourcePositionTable_SourcePositionTuple,
};
#[cfg(feature = "v8")]
use crate::src::regexp::regexp_bytecode_peephole::{BytecodeArgument, BytecodeArgumentCheck, BytecodeArgumentMapping};
#[cfg(feature = "v8")]
use crate::src::runtime::runtime::Runtime_FunctionId;
#[cfg(feature = "v8")]
use crate::src::runtime::runtime_object::PrivateMember;
#[cfg(feature = "v8")]
use crate::src::sandbox::cppheap_pointer_table::CppHeapPointerTableEntry;
#[cfg(feature = "v8")]
use crate::src::sandbox::external_pointer_table::{
    ExternalPointerTableEntry, SegmentsIterator_Segment_CompactionResult_Stream,
};
#[cfg(feature = "v8")]
use crate::src::sandbox::js_dispatch_table::JSDispatchEntry;
#[cfg(feature = "v8")]
use crate::src::sandbox::segmented_table::{SegmentedTableBase_SegmentBase, SegmentedTable_Segment};
#[cfg(feature = "v8")]
use crate::src::sandbox::trusted_pointer_table::TrustedPointerTableEntry;
#[cfg(feature = "v8")]
use crate::src::snapshot::deserializer::Deserializer_UnresolvedForwardRef;
#[cfg(feature = "v8")]
use crate::src::snapshot::serializer::Serializer_BackrefLocation;
#[cfg(feature = "v8")]
use crate::src::snapshot::serializer_deserializer::SerializeEmbedderFieldsCallback;
#[cfg(feature = "v8")]
use crate::src::snapshot::snapshot::SnapshotCreatorImpl_SerializableContext;
#[cfg(feature = "v8")]
use crate::src::snapshot::snapshot_data::SnapshotData;
#[cfg(feature = "v8")]
use crate::src::snapshot::sort_builtins::{BuiltinsSorter_BuiltinDensitySlot, Cluster};
#[cfg(feature = "v8")]
use crate::src::utils::allocation::VirtualMemory;
#[cfg(feature = "v8")]
use crate::src::utils::utils::FeedbackSlot;
#[cfg(feature = "v8")]
use crate::src::wasm::baseline::liftoff_compiler::DebugSideTableBuilder_EntryBuilder;
#[cfg(feature = "v8")]
use crate::src::wasm::function_compiler::{WasmCompilationResult, WasmCompilationUnit};
#[cfg(feature = "v8")]
use crate::src::wasm::fuzzing::random_module_generation::ExportData;
#[cfg(feature = "v8")]
use crate::src::wasm::inlining_tree::InliningTree;
#[cfg(feature = "v8")]
use crate::src::wasm::module_compiler::{CompilationUnitQueues_BigUnit, CompilationUnitQueues_NonblockingPriorityUnit};
#[cfg(feature = "v8")]
use crate::src::wasm::module_decoder::CustomSectionOffset;
#[cfg(feature = "v8")]
use crate::src::wasm::streaming_decoder::StreamingDecoder_SectionBuffer;
#[cfg(feature = "v8")]
use crate::src::wasm::string_builder_multiline::{LabelInfo, MultiLineStringBuilder_Line};
#[cfg(feature = "v8")]
use crate::src::wasm::value_type::{CanonicalTypeIndex, ModuleTypeIndex, ValueType};
#[cfg(feature = "v8")]
use crate::src::wasm::wasm_code_manager::{NativeModule, NativeModule_CodeSpaceData, UnpublishedWasmCode, WasmCode};
#[cfg(feature = "v8")]
use crate::src::wasm::wasm_debug::{DebugInfoImpl_CachedDebuggingCode, DebugSideTable_Entry, DebugSideTable_Entry_Value};
#[cfg(feature = "v8")]
use crate::src::wasm::wasm_disassembler_impl::OffsetsProvider_RecGroup;
#[cfg(feature = "v8")]
use crate::src::wasm::wasm_engine::WeakScriptHandle;
#[cfg(feature = "v8")]
use crate::src::wasm::wasm_init_expr::WasmInitExpr;
#[cfg(feature = "v8")]
use crate::src::wasm::wasm_module::{
    AdaptiveMap, AddressType, TypeDefinition, WasmDataSegment, WasmElemSegment, WasmExport, WasmFunction, WasmGlobal,
    WasmImport, WasmMemory, WasmStringRefLiteral, WasmTable, WasmTag, WireBytesRef,
};
#[cfg(feature = "v8")]
use crate::src::wasm::wasm_module_builder::WasmFunctionBuilder;
#[cfg(feature = "v8")]
use crate::src::wasm::wasm_objects::{WasmExportedFunction, WasmTagObject};
#[cfg(feature = "v8")]
use crate::src::wasm::wasm_serialization::DeserializationUnit;
#[cfg(feature = "v8")]
use crate::src::wasm::wasm_tracing::{GlobalTraceEntry, MemoryTraceEntry};
#[cfg(feature = "v8")]
use crate::src::wasm::wasm_value::WasmValue;
#[cfg(feature = "v8")]
use crate::src::zone::zone::Zone;
#[cfg(feature = "v8")]
use crate::src::zone::zone_allocator::{
    RecyclingZoneAllocator, RecyclingZoneAllocator_016b, RecyclingZoneAllocator_5840, RecyclingZoneAllocator_7aae,
    RecyclingZoneAllocator_9cb8, RecyclingZoneAllocator_c265, RecyclingZoneAllocator_e18e, ZoneAllocator,
    internal_RecyclingZoneAllocator_SnapshotData_ptr_24568, internal_RecyclingZoneAllocator_SnapshotData_ptr_26d2d,
    internal_RecyclingZoneAllocator_SnapshotData_ptr_2f5c0, internal_RecyclingZoneAllocator_SnapshotData_ptr_6a9c1,
    internal_RecyclingZoneAllocator_SnapshotData_ptr_9183e,
};
#[cfg(feature = "v8")]
use crate::src::zone::zone_segment::Segment;
#[cfg(feature = "v8")]
use crate::third_party::google_benchmark_chrome::src::include::benchmark::statistics::Statistics;
#[cfg(feature = "v8")]
use crate::third_party::inspector_protocol::crdtp::cbor::EnvelopeEncoder;
#[cfg(feature = "v8")]
use crate::third_party::inspector_protocol::crdtp::error_support::ErrorSupport_Segment;
#[cfg(feature = "v8")]
use crate::third_party::inspector_protocol::crdtp::json::State;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___split_buffer_pointer_layout_dd893<_Tp> {
    pub __front_cap_: *mut _Tp,
    pub __begin_: *mut _Tp,
    pub __end_: *mut _Tp,
    pub __back_cap_: *mut _Tp,
}

#[cfg(feature = "v8")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___split_buffer_pointer_layout_422cf<_Tp> {
    pub __front_cap_: *mut _Tp,
    pub __begin_: *mut _Tp,
    pub __end_: *mut _Tp,
    pub __back_cap_: *mut _Tp,
    pub __alloc_: RecyclingZoneAllocator<_Tp>,
}

#[cfg(feature = "v8")]
pub type __split_buffer_pointer_layout_777b =
    __Cr___split_buffer_pointer_layout_422cf<*mut pair<*const PendingAssessment, i32>>;

#[cfg(feature = "v8")]
pub type __split_buffer_pointer_layout_d864 = __Cr___split_buffer_pointer_layout_dd893<*mut pair<i32, V8StackTraceId>>;

pub type __split_buffer_pointer_layout_92ad = __Cr___split_buffer_pointer_layout_dd893<*mut pair<usize, usize>>;

#[cfg(feature = "v8")]
pub type __split_buffer_pointer_layout_7054 = __Cr___split_buffer_pointer_layout_dd893<
    *mut pair<DefaultForegroundTaskRunner_Nestability, __Cr_unique_ptr_Task_abff1>,
>;

#[cfg(feature = "unittests")]
pub type __split_buffer_pointer_layout_b24e = __Cr___split_buffer_pointer_layout_422cf<
    *mut SnapshotTable_SnapshotData<bool, SnapshotTableTest_ChangeTrackingSnapshotTable_Test_TestBody_KeyData>,
>;

#[cfg(feature = "unittests")]
pub type __split_buffer_pointer_layout_daee = __Cr___split_buffer_pointer_layout_422cf<
    *mut SnapshotTable_SnapshotData<i32, SnapshotTableTest_KeyData_Test_TestBody_Data>,
>;

#[cfg(feature = "v8")]
pub type __split_buffer_pointer_layout_456d =
    __Cr___split_buffer_pointer_layout_422cf<*mut SnapshotTable_SnapshotData<OpIndex, KeyData>>;

#[cfg(feature = "v8")]
pub type __split_buffer_pointer_layout_bc73 =
    __Cr___split_buffer_pointer_layout_422cf<*mut SnapshotTable_SnapshotData<OpIndex, VariableData>>;

#[cfg(feature = "v8")]
pub type __split_buffer_pointer_layout_e2ba = __Cr___split_buffer_pointer_layout_422cf<
    *mut SnapshotTable_SnapshotData<OpIndex, crate::src::compiler::turboshaft::wasm_load_elimination_reducer::KeyData>,
>;

#[cfg(feature = "v8")]
pub type __split_buffer_pointer_layout_51dd = __Cr___split_buffer_pointer_layout_422cf<
    *mut SnapshotTable_SnapshotData<StoreObservability, MaybeRedundantStoresKeyData>,
>;

#[cfg(feature = "v8")]
pub type __split_buffer_pointer_layout_84dc =
    __Cr___split_buffer_pointer_layout_422cf<*mut SnapshotTable_SnapshotData<*mut ValueNode, ObjectField>>;

#[cfg(feature = "unittests")]
pub type __split_buffer_pointer_layout_0d72 = __Cr___split_buffer_pointer_layout_422cf<
    *mut turboshaft_SnapshotTableEntry_13633<bool, SnapshotTableTest_ChangeTrackingSnapshotTable_Test_TestBody_KeyData>,
>;

#[cfg(feature = "unittests")]
pub type __split_buffer_pointer_layout_9c7c = __Cr___split_buffer_pointer_layout_422cf<
    *mut turboshaft_SnapshotTableEntry_13633<i32, SnapshotTableTest_KeyData_Test_TestBody_Data>,
>;

#[cfg(feature = "v8")]
pub type __split_buffer_pointer_layout_5280 =
    __Cr___split_buffer_pointer_layout_422cf<*mut turboshaft_SnapshotTableEntry_13633<OpIndex, KeyData>>;

#[cfg(feature = "v8")]
pub type __split_buffer_pointer_layout_e726 =
    __Cr___split_buffer_pointer_layout_422cf<*mut turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>>;

#[cfg(feature = "v8")]
pub type __split_buffer_pointer_layout_4230 = __Cr___split_buffer_pointer_layout_422cf<
    *mut turboshaft_SnapshotTableEntry_13633<
        OpIndex,
        crate::src::compiler::turboshaft::wasm_load_elimination_reducer::KeyData,
    >,
>;

#[cfg(feature = "v8")]
pub type __split_buffer_pointer_layout_1787 = __Cr___split_buffer_pointer_layout_422cf<
    *mut turboshaft_SnapshotTableEntry_13633<StoreObservability, MaybeRedundantStoresKeyData>,
>;

#[cfg(feature = "v8")]
pub type __split_buffer_pointer_layout_583a =
    __Cr___split_buffer_pointer_layout_422cf<*mut turboshaft_SnapshotTableEntry_13633<*mut ValueNode, ObjectField>>;

impl<T: Copy> __Cr___split_buffer_pointer_layout_dd893<*mut T> {
    /// Can't be defaulted due to _LIBCPP_COMPRESSED_PAIR not being an aggregate in C++03 and C++11.
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            __front_cap_: std::ptr::null_mut::<*mut T>(),
            __begin_: std::ptr::null_mut::<*mut T>(),
            __end_: std::ptr::null_mut::<*mut T>(),
            __back_cap_: std::ptr::null_mut::<*mut T>(),
        }
    }

    #[inline]
    pub unsafe fn new_T(__alloc: allocator<*mut T>) -> Self {
        Self {
            __front_cap_: std::ptr::null_mut::<*mut T>(),
            __begin_: std::ptr::null_mut::<*mut T>(),
            __end_: std::ptr::null_mut::<*mut T>(),
            __back_cap_: std::ptr::null_mut::<*mut T>(),
        }
    }

    #[inline]
    pub unsafe fn __front_cap(this: *mut Self) -> *mut *mut T { (*this).__front_cap_ }

    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut *mut T { (*this).__begin_ }

    #[inline]
    pub unsafe fn begin_const(this: *const Self) -> *const *mut T { (*this).__begin_ }

    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut *mut T { (*this).__end_ }

    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { rt::ptr_diff((*this).__end_, (*this).__begin_) as usize }

    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { (*this).__begin_ == (*this).__end_ }

    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize {
        rt::ptr_diff((*this).__back_cap_, (*this).__front_cap_) as usize
    }

    #[inline]
    pub unsafe fn __get_allocator(this: *mut Self) -> *mut allocator<*mut T> {
        &raw mut (*this).__front_cap_ as *mut allocator<*mut T>
    }

    #[inline]
    pub unsafe fn __set_data(this: *mut Self, __new_first: *mut *mut T) { (*this).__front_cap_ = __new_first; }

    #[inline]
    pub unsafe fn __set_valid_range(this: *mut Self, __new_begin: *mut *mut T, __new_end: *mut *mut T) {
        (*this).__begin_ = __new_begin;
        (*this).__end_ = __new_end;
    }

    #[inline]
    pub unsafe fn __set_valid_range_usize(this: *mut Self, __new_begin: *mut *mut T, __new_size: usize) {
        (*this).__begin_ = __new_begin;
        (*this).__end_ = (*this).__begin_.add(__new_size);
    }

    #[inline]
    pub unsafe fn __set_sentinel(this: *mut Self, __new_end: *mut *mut T) { (*this).__end_ = __new_end; }

    #[inline]
    pub unsafe fn __set_capacity(this: *mut Self, __new_capacity: usize) {
        (*this).__back_cap_ = (*this).__front_cap_.add(__new_capacity);
    }

    #[inline]
    pub unsafe fn __front_spare(this: *const Self) -> usize {
        rt::ptr_diff((*this).__begin_, (*this).__front_cap_) as usize
    }

    #[inline]
    pub unsafe fn __back_spare(this: *const Self) -> usize {
        rt::ptr_diff((*this).__back_cap_, (*this).__end_) as usize
    }

    #[inline]
    pub unsafe fn back(this: *mut Self) -> *mut *mut T { (*this).__end_.sub(1) }

    #[inline]
    pub unsafe fn __swap_without_allocator(this: *mut Self, __other: *mut Self) {
        __Cr_swap_T_T_41_4e003::<*mut *mut T>(&raw mut (*this).__front_cap_, &raw mut (*__other).__front_cap_);
        __Cr_swap_T_T_41_4e003::<*mut *mut T>(&raw mut (*this).__begin_, &raw mut (*__other).__begin_);
        __Cr_swap_T_T_41_4e003::<*mut *mut T>(&raw mut (*this).__back_cap_, &raw mut (*__other).__back_cap_);
        __Cr_swap_T_T_41_4e003::<*mut *mut T>(&raw mut (*this).__end_, &raw mut (*__other).__end_);
    }

    #[inline]
    pub unsafe fn swap(this: *mut Self, __other: *mut Self) {
        __Cr_swap_T_T_41_4e003::<*mut *mut T>(&raw mut (*this).__front_cap_, &raw mut (*__other).__front_cap_);
        __Cr_swap_T_T_41_4e003::<*mut *mut T>(&raw mut (*this).__begin_, &raw mut (*__other).__begin_);
        __Cr_swap_T_T_41_4e003::<*mut *mut T>(&raw mut (*this).__back_cap_, &raw mut (*__other).__back_cap_);
        __Cr_swap_T_T_41_4e003::<*mut *mut T>(&raw mut (*this).__end_, &raw mut (*__other).__end_);
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> __Cr___split_buffer_pointer_layout_422cf<*mut T> {
    #[inline]
    pub unsafe fn new(__alloc: RecyclingZoneAllocator<*mut T>) -> Self {
        Self {
            __front_cap_: std::ptr::null_mut::<*mut T>(),
            __begin_: std::ptr::null_mut::<*mut T>(),
            __end_: std::ptr::null_mut::<*mut T>(),
            __back_cap_: std::ptr::null_mut::<*mut T>(),
            __alloc_: __alloc,
        }
    }

    #[inline]
    pub unsafe fn __front_cap(this: *mut Self) -> *mut *mut T { (*this).__front_cap_ }

    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut *mut T { (*this).__begin_ }

    #[inline]
    pub unsafe fn begin_const(this: *const Self) -> *const *mut T { (*this).__begin_ }

    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut *mut T { (*this).__end_ }

    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { rt::ptr_diff((*this).__end_, (*this).__begin_) as usize }

    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { (*this).__begin_ == (*this).__end_ }

    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize {
        rt::ptr_diff((*this).__back_cap_, (*this).__front_cap_) as usize
    }

    #[inline]
    pub unsafe fn __get_allocator(this: *mut Self) -> *mut RecyclingZoneAllocator<*mut T> { &raw mut (*this).__alloc_ }

    #[inline]
    pub unsafe fn __set_data(this: *mut Self, __new_first: *mut *mut T) { (*this).__front_cap_ = __new_first; }

    #[inline]
    pub unsafe fn __set_valid_range(this: *mut Self, __new_begin: *mut *mut T, __new_end: *mut *mut T) {
        (*this).__begin_ = __new_begin;
        (*this).__end_ = __new_end;
    }

    #[inline]
    pub unsafe fn __set_valid_range_usize(this: *mut Self, __new_begin: *mut *mut T, __new_size: usize) {
        (*this).__begin_ = __new_begin;
        (*this).__end_ = (*this).__begin_.add(__new_size);
    }

    #[inline]
    pub unsafe fn __set_sentinel(this: *mut Self, __new_end: *mut *mut T) { (*this).__end_ = __new_end; }

    #[inline]
    pub unsafe fn __set_capacity(this: *mut Self, __new_capacity: usize) {
        (*this).__back_cap_ = (*this).__front_cap_.add(__new_capacity);
    }

    #[inline]
    pub unsafe fn __front_spare(this: *const Self) -> usize {
        rt::ptr_diff((*this).__begin_, (*this).__front_cap_) as usize
    }

    #[inline]
    pub unsafe fn __back_spare(this: *const Self) -> usize {
        rt::ptr_diff((*this).__back_cap_, (*this).__end_) as usize
    }

    #[inline]
    pub unsafe fn back(this: *mut Self) -> *mut *mut T { (*this).__end_.sub(1) }

    #[inline]
    pub unsafe fn __swap_without_allocator(this: *mut Self, __other: *mut Self) {
        __Cr_swap_T_T_41_4e003::<*mut *mut T>(&raw mut (*this).__front_cap_, &raw mut (*__other).__front_cap_);
        __Cr_swap_T_T_41_4e003::<*mut *mut T>(&raw mut (*this).__begin_, &raw mut (*__other).__begin_);
        __Cr_swap_T_T_41_4e003::<*mut *mut T>(&raw mut (*this).__back_cap_, &raw mut (*__other).__back_cap_);
        __Cr_swap_T_T_41_4e003::<*mut *mut T>(&raw mut (*this).__end_, &raw mut (*__other).__end_);
    }

    #[inline]
    pub unsafe fn __reset(this: *mut Self) {
        (*this).__front_cap_ = std::ptr::null_mut::<*mut T>();
        (*this).__begin_ = std::ptr::null_mut::<*mut T>();
        (*this).__end_ = std::ptr::null_mut::<*mut T>();
        (*this).__back_cap_ = std::ptr::null_mut::<*mut T>();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___split_buffer_size_layout_1fc79<_SplitBuffer, _Tp> {
    pub __front_cap_: *mut _Tp,
    pub __begin_: *mut _Tp,
    pub __size_: usize,
    pub __cap_: usize,
    pub _of: std::marker::PhantomData<_SplitBuffer>,
}

#[cfg(feature = "unittests")]
pub type __split_buffer_size_layout_0c3f =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<ChunkSource_Chunk>, ChunkSource_Chunk>;

#[cfg(feature = "redline")]
pub type __split_buffer_size_layout_0531 = __Cr___split_buffer_size_layout_1fc79<
    __Cr___split_buffer_03b59<GenReturnOverride_Accessor>,
    GenReturnOverride_Accessor,
>;

#[cfg(feature = "redline")]
pub type __split_buffer_size_layout_d14b = __Cr___split_buffer_size_layout_1fc79<
    __Cr___split_buffer_03b59<CodeGen_BooleanMethodCall_Candidate>,
    CodeGen_BooleanMethodCall_Candidate,
>;

#[cfg(feature = "cctest")]
pub type __split_buffer_size_layout_71aa = __Cr___split_buffer_size_layout_1fc79<
    __Cr___split_buffer_03b59<DynamicScriptCompiledEvent>,
    DynamicScriptCompiledEvent,
>;

#[cfg(feature = "v8")]
pub type __split_buffer_size_layout_1bee =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<FastIterateArray_Entry>, FastIterateArray_Entry>;

#[cfg(feature = "shell")]
pub type __split_buffer_size_layout_5f7f = __Cr___split_buffer_size_layout_1fc79<
    __Cr___split_buffer_03b59<TryExecuteBundle_ExecutionItem>,
    TryExecuteBundle_ExecutionItem,
>;

#[cfg(feature = "unittests")]
pub type __split_buffer_size_layout_1a1e =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<Value>, Value>;

#[cfg(feature = "v8")]
pub type __split_buffer_size_layout_2132 = __Cr___split_buffer_size_layout_1fc79<
    __Cr___split_buffer_03b59<RawMachineAssembler_MakeReschedulable_LoopHeader>,
    RawMachineAssembler_MakeReschedulable_LoopHeader,
>;

#[cfg(feature = "cctest")]
pub type __split_buffer_size_layout_ccc5 =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<PersistentScriptData>, PersistentScriptData>;

#[cfg(feature = "redline")]
pub type __split_buffer_size_layout_88dc = __Cr___split_buffer_size_layout_1fc79<
    __Cr___split_buffer_03b59<GenReturnOverride_Receiver>,
    GenReturnOverride_Receiver,
>;

#[cfg(feature = "v8")]
pub type __split_buffer_size_layout_7df4 =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<StackTraceDebugDetails>, StackTraceDebugDetails>;

#[cfg(feature = "unittests")]
pub type __split_buffer_size_layout_859b = __Cr___split_buffer_size_layout_1fc79<
    __split_buffer_AnyInvocable_fn_7b9a,
    AnyInvocable<Impl<CoreImpl_0_void_ce91>>,
>;

#[cfg(feature = "benchmarks")]
pub type __split_buffer_size_layout_e946 =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<BenchmarkReporter_Run>, BenchmarkReporter_Run>;

#[cfg(feature = "benchmarks")]
pub type __split_buffer_size_layout_3c49 =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<CPUInfo_CacheInfo>, CPUInfo_CacheInfo>;

#[cfg(feature = "benchmarks")]
pub type __split_buffer_size_layout_ba6f =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<BenchmarkInstance>, BenchmarkInstance>;

#[cfg(feature = "benchmarks")]
pub type __split_buffer_size_layout_76f2 =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<BenchmarkRunner>, BenchmarkRunner>;

#[cfg(feature = "benchmarks")]
pub type __split_buffer_size_layout_47fd =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<Statistics>, Statistics>;

pub type __split_buffer_size_layout_f19f =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<*mut i8>, *mut i8>;

pub type __split_buffer_size_layout_2035 = __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<i8>, i8>;

pub type __split_buffer_size_layout_2a19 = __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<u16>, u16>;

#[cfg(feature = "cctest")]
pub type __split_buffer_size_layout_8108 = __Cr___split_buffer_size_layout_1fc79<
    __Cr___split_buffer_03b59<*const RegisterThreadedTest>,
    *const RegisterThreadedTest,
>;

pub type __split_buffer_size_layout_fcf3 =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<*const i8>, *const i8>;

#[cfg(feature = "v8")]
pub type __split_buffer_size_layout_19cb =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<*const HeapObjectHeader>, *const HeapObjectHeader>;

#[cfg(feature = "redline")]
pub type __split_buffer_size_layout_cc84 =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<*const ViewInfo>, *const ViewInfo>;

#[cfg(feature = "redline")]
pub type __split_buffer_size_layout_010d =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<*const BuiltinGlobal>, *const BuiltinGlobal>;

#[cfg(feature = "redline")]
pub type __split_buffer_size_layout_9627 =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<*const Component>, *const Component>;

#[cfg(feature = "redline")]
pub type __split_buffer_size_layout_9da5 =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<*const KnownKey>, *const KnownKey>;

#[cfg(feature = "redline")]
pub type __split_buffer_size_layout_1db3 =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<*const PrivateName>, *const PrivateName>;

#[cfg(feature = "redline")]
pub type __split_buffer_size_layout_285a =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<*const Program>, *const Program>;

#[cfg(feature = "redline")]
pub type __split_buffer_size_layout_66ed =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<*const Variable>, *const Variable>;

#[cfg(feature = "torque_base")]
pub type __split_buffer_size_layout_465a =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<*const JsonObject>, *const JsonObject>;

pub type __split_buffer_size_layout_f0f5 =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<*const basic_string<i8>>, *const basic_string<i8>>;

#[cfg(feature = "unittests")]
pub type __split_buffer_size_layout_d9a9 = __Cr___split_buffer_size_layout_1fc79<
    __Cr___split_buffer_03b59<*const MatcherDescriberInterface>,
    *const MatcherDescriberInterface,
>;

#[cfg(feature = "unittests")]
pub type __split_buffer_size_layout_3754 =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<*const TestInfo>, *const TestInfo>;

#[cfg(feature = "testing")]
pub type __split_buffer_size_layout_3311 =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<*const ExpectationBase>, *const ExpectationBase>;

#[cfg(feature = "v8")]
pub type __split_buffer_size_layout_7102 =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<*const CpuProfileNode>, *const CpuProfileNode>;

#[cfg(feature = "v8")]
pub type __split_buffer_size_layout_49f7 = __Cr___split_buffer_size_layout_1fc79<
    __Cr___split_buffer_03b59<*const TemplateHashMapEntry_d008>,
    *const TemplateHashMapEntry_d008,
>;

#[cfg(feature = "unittests")]
pub type __split_buffer_size_layout_e90c = __Cr___split_buffer_size_layout_1fc79<
    __Cr___split_buffer_03b59<*const SnapshotSourceScopeData>,
    *const SnapshotSourceScopeData,
>;

#[cfg(feature = "unittests")]
pub type __split_buffer_size_layout_92e2 =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<*const HeapGraphEdge>, *const HeapGraphEdge>;

#[cfg(feature = "v8")]
pub type __split_buffer_size_layout_cb8c =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<*const ProfileNode>, *const ProfileNode>;

#[cfg(feature = "unittests")]
pub type __split_buffer_size_layout_9182 =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<*const Operator>, *const Operator>;

#[cfg(feature = "v8")]
pub type __split_buffer_size_layout_c4fb =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<*const NodeBase>, *const NodeBase>;

#[cfg(feature = "v8")]
pub type __split_buffer_size_layout_0743 =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<*const VirtualObject>, *const VirtualObject>;

#[cfg(feature = "torque_base")]
pub type __split_buffer_size_layout_3733 =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<*const AggregateType>, *const AggregateType>;

#[cfg(feature = "torque_base")]
pub type __split_buffer_size_layout_81de = __Cr___split_buffer_size_layout_1fc79<
    __Cr___split_buffer_03b59<*const BuiltinPointerType>,
    *const BuiltinPointerType,
>;

#[cfg(feature = "torque_base")]
pub type __split_buffer_size_layout_78c4 =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<*const ClassType>, *const ClassType>;

#[cfg(feature = "torque_base")]
pub type __split_buffer_size_layout_269e =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<*const ExternMacro>, *const ExternMacro>;

#[cfg(feature = "torque_base")]
pub type __split_buffer_size_layout_84e5 =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<*const Item>, *const Item>;

#[cfg(feature = "torque_base")]
pub type __split_buffer_size_layout_1c0f =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<*const Type>, *const Type>;

#[cfg(feature = "unittests")]
pub type __split_buffer_size_layout_1eee =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<*const SubType>, *const SubType>;

pub type __split_buffer_size_layout_4503 =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<*const rt::c_void>, *const rt::c_void>;

#[cfg(feature = "v8")]
pub type __split_buffer_size_layout_0e50 = __Cr___split_buffer_size_layout_1fc79<
    __Cr___split_buffer_03b59<HeapStatistics_ObjectStatsEntry>,
    HeapStatistics_ObjectStatsEntry,
>;

#[cfg(feature = "v8")]
pub type __split_buffer_size_layout_3d76 = __Cr___split_buffer_size_layout_1fc79<
    __Cr___split_buffer_03b59<HeapStatistics_PageStatistics>,
    HeapStatistics_PageStatistics,
>;

#[cfg(feature = "v8")]
pub type __split_buffer_size_layout_0e92 = __Cr___split_buffer_size_layout_1fc79<
    __Cr___split_buffer_03b59<HeapStatistics_SpaceStatistics>,
    HeapStatistics_SpaceStatistics,
>;

#[cfg(feature = "unittests")]
pub type __split_buffer_size_layout_d011 =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<Block>, Block>;

#[cfg(feature = "v8")]
pub type __split_buffer_size_layout_33ce = __Cr___split_buffer_size_layout_1fc79<
    __Cr___split_buffer_03b59<SweepingState_SweptPageState>,
    SweepingState_SweptPageState,
>;

#[cfg(feature = "unittests")]
pub type __split_buffer_size_layout_61d5 = __Cr___split_buffer_size_layout_1fc79<
    __Cr___split_buffer_03b59<TestAllocationSampler_Allocation>,
    TestAllocationSampler_Allocation,
>;

#[cfg(feature = "v8")]
pub type __split_buffer_size_layout_85b7 =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<*mut BasePage>, *mut BasePage>;

#[cfg(feature = "unittests")]
pub type __split_buffer_size_layout_0e77 = __Cr___split_buffer_size_layout_1fc79<
    __split_buffer_7d83,
    BasicCrossThreadPersistent<GCed, StrongCrossThreadPersistentPolicy>,
>;

#[cfg(feature = "unittests")]
pub type __split_buffer_size_layout_7942 = __Cr___split_buffer_size_layout_1fc79<
    __split_buffer_e277,
    BasicCrossThreadPersistent<GCed, WeakCrossThreadPersistentPolicy>,
>;

#[cfg(feature = "unittests")]
pub type __split_buffer_size_layout_0956 = __Cr___split_buffer_size_layout_1fc79<
    __Cr___split_buffer_03b59<BasicMember_const_GCed_a77d>,
    BasicMember_const_GCed_a77d,
>;

#[cfg(feature = "unittests")]
pub type __split_buffer_size_layout_bcc0 =
    __Cr___split_buffer_size_layout_1fc79<__split_buffer_cea7, BasicPersistent<GCed, StrongPersistentPolicy>>;

#[cfg(feature = "unittests")]
pub type __split_buffer_size_layout_7f58 =
    __Cr___split_buffer_size_layout_1fc79<__split_buffer_8334, BasicPersistent<GCed, WeakPersistentPolicy>>;

#[cfg(feature = "unittests")]
pub type __split_buffer_size_layout_00ca = __Cr___split_buffer_size_layout_1fc79<
    __Cr___split_buffer_03b59<BasicPersistent_GCed_240_StrongPersistentPolicy>,
    BasicPersistent_GCed_240_StrongPersistentPolicy,
>;

#[cfg(feature = "unittests")]
pub type __split_buffer_size_layout_358c =
    __Cr___split_buffer_size_layout_1fc79<__split_buffer_5b4d, BasicPersistent<EphemeronKey, StrongPersistentPolicy>>;

#[cfg(feature = "v8")]
pub type __split_buffer_size_layout_2cb1 =
    __Cr___split_buffer_size_layout_1fc79<__split_buffer_4cba, BasicPersistent<MicrotaskQueue, WeakPersistentPolicy>>;

#[cfg(feature = "v8")]
pub type __Cr___split_buffer_size_layout_1afc_f1afc =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<FreeList_Block>, FreeList_Block>;

#[cfg(feature = "v8")]
pub type __split_buffer_size_layout_7e48 =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<*mut HeapBase>, *mut HeapBase>;

#[cfg(feature = "unittests")]
pub type __split_buffer_size_layout_bc3c =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<*mut HeapObjectHeader>, *mut HeapObjectHeader>;

#[cfg(feature = "v8")]
pub type __split_buffer_size_layout_0269 =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<*mut MoveListener>, *mut MoveListener>;

#[cfg(feature = "v8")]
pub type __split_buffer_size_layout_c5e6 =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<*mut NormalPage>, *mut NormalPage>;

#[cfg(feature = "v8")]
pub type __split_buffer_size_layout_84c4 =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<*mut NormalPageSpace>, *mut NormalPageSpace>;

#[cfg(feature = "v8")]
pub type __split_buffer_size_layout_38bc =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<*mut PageMemoryRegion>, *mut PageMemoryRegion>;

#[cfg(feature = "v8")]
pub type __split_buffer_size_layout_6a50 =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<PreFinalizer>, PreFinalizer>;

#[cfg(feature = "v8")]
pub type __split_buffer_size_layout_a48e = __Cr___split_buffer_size_layout_1fc79<
    __Cr___split_buffer_03b59<*mut StatsCollector_AllocationObserver>,
    *mut StatsCollector_AllocationObserver,
>;

#[cfg(feature = "v8")]
pub type __split_buffer_size_layout_7f7c = __Cr___split_buffer_size_layout_1fc79<
    __Cr___split_buffer_03b59<*mut Sweeper_SweepingOnMutatorThreadObserver>,
    *mut Sweeper_SweepingOnMutatorThreadObserver,
>;

pub type __split_buffer_size_layout_67a5 = __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<f64>, f64>;

pub type __split_buffer_size_layout_dffe = __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<f32>, f32>;

#[cfg(feature = "unittests")]
pub type __split_buffer_size_layout_833f =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<CopyableAny>, CopyableAny>;

#[cfg(feature = "unittests")]
pub type __split_buffer_size_layout_150c =
    __Cr___split_buffer_size_layout_1fc79<__split_buffer_e7e6, DictionaryEntry<basic_string<i8>>>;

#[cfg(feature = "unittests")]
pub type __split_buffer_size_layout_400d = __Cr___split_buffer_size_layout_1fc79<
    __Cr___split_buffer_03b59<DictionaryEntry<vector_i32>>,
    DictionaryEntry<vector_i32>,
>;

#[cfg(feature = "unittests")]
pub type __split_buffer_size_layout_7a2b = __Cr___split_buffer_size_layout_1fc79<
    __Cr___split_buffer_03b59<DictionaryEntry<vector_JsType>>,
    DictionaryEntry<vector_JsType>,
>;

#[cfg(feature = "unittests")]
pub type __split_buffer_size_layout_98db = __Cr___split_buffer_size_layout_1fc79<
    __Cr___split_buffer_03b59<DictionaryEntry<vector_u16>>,
    DictionaryEntry<vector_u16>,
>;

pub type __split_buffer_size_layout_8005 =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<ElementOfImplCorpusType>, ElementOfImplCorpusType>;

#[cfg(feature = "unittests")]
pub type __split_buffer_size_layout_59b6 =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<FilePathAndData>, FilePathAndData>;

#[cfg(feature = "unittests")]
pub type __split_buffer_size_layout_8913 = __Cr___split_buffer_size_layout_1fc79<
    __Cr___split_buffer_03b59<FuzzTestFuzzerImpl_Input>,
    FuzzTestFuzzerImpl_Input,
>;

#[cfg(feature = "unittests")]
pub type __split_buffer_size_layout_7399 =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<RegexpDFA_Edge>, RegexpDFA_Edge>;

#[cfg(feature = "unittests")]
pub type __split_buffer_size_layout_0b0b =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<RegexpDFA_State>, RegexpDFA_State>;

#[cfg(feature = "unittests")]
pub type __split_buffer_size_layout_e6d6 = __Cr___split_buffer_size_layout_1fc79<
    __Cr___split_buffer_03b59<RegexpDFA_State_StateTransition>,
    RegexpDFA_State_StateTransition,
>;

#[cfg(feature = "unittests")]
pub type __split_buffer_size_layout_6709 =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<*mut ASTNode>, *mut ASTNode>;

#[cfg(feature = "unittests")]
pub type __split_buffer_size_layout_3a03 =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<ASTNode>, ASTNode>;

#[cfg(feature = "unittests")]
pub type __split_buffer_size_layout_cb77 =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<IRObject>, IRObject>;

#[cfg(feature = "v8")]
pub type __split_buffer_size_layout_e476 =
    __Cr___split_buffer_size_layout_1fc79<__split_buffer_Local_fcd1, Worklist_Local<Tagged_HeapObject, 64>>;

pub type __split_buffer_size_layout_e656 =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<Locale>, Locale>;

pub type __split_buffer_size_layout_4c94 =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<UnicodeString>, UnicodeString>;

pub type __split_buffer_size_layout_409a = __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<i32>, i32>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___split_buffer_size_layout_e9f3f<_Tp, _Allocator> {
    pub __front_cap_: *mut _Tp,
    pub __begin_: *mut _Tp,
    pub __size_: usize,
    pub __cap_: usize,
    pub __alloc_: _Allocator,
}

#[cfg(feature = "unittests")]
pub type __split_buffer_size_layout_88fd = __Cr___split_buffer_size_layout_e9f3f<i32, RecyclingZoneAllocator<i32>>;

#[cfg(feature = "unittests")]
pub type __split_buffer_size_layout_a6f0 = __Cr___split_buffer_size_layout_e9f3f<i32, ZoneAllocator<i32>>;

pub type __split_buffer_size_layout_8740 =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<isize>, isize>;

#[cfg(feature = "unittests")]
pub type __split_buffer_size_layout_7c22 =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<Frame>, Frame>;

#[cfg(feature = "unittests")]
pub type __split_buffer_size_layout_146f =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<*mut Prefilter>, *mut Prefilter>;

#[cfg(feature = "unittests")]
pub type __split_buffer_size_layout_ee0d =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<PrefilterTree_Entry>, PrefilterTree_Entry>;

#[cfg(feature = "unittests")]
pub type __split_buffer_size_layout_3581 =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<Prog_Inst>, Prog_Inst>;

#[cfg(feature = "unittests")]
pub type __split_buffer_size_layout_d976 =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<*mut RE2>, *mut RE2>;

#[cfg(feature = "unittests")]
pub type __split_buffer_size_layout_9f2b =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<*mut Regexp>, *mut Regexp>;

#[cfg(feature = "unittests")]
pub type __split_buffer_size_layout_d126 =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<RuneRange>, RuneRange>;

#[cfg(feature = "unittests")]
pub type __split_buffer_size_layout_e0d3 =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<Splice>, Splice>;

#[cfg(feature = "redline")]
pub type __split_buffer_size_layout_5c62 = __Cr___split_buffer_size_layout_1fc79<
    __Cr___split_buffer_03b59<ExpressionSimplifier_Slot>,
    ExpressionSimplifier_Slot,
>;

#[cfg(feature = "redline")]
pub type __split_buffer_size_layout_54be = __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<Hit>, Hit>;

#[cfg(feature = "redline")]
pub type __split_buffer_size_layout_9cc0 =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<HostObject>, HostObject>;

#[cfg(feature = "redline")]
pub type __split_buffer_size_layout_d8f2 =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<Param>, Param>;

#[cfg(feature = "redline")]
pub type __split_buffer_size_layout_916b =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<RarityState_Entry>, RarityState_Entry>;

#[cfg(feature = "redline")]
pub type __split_buffer_size_layout_adc0 = __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<Rule>, Rule>;

#[cfg(feature = "redline")]
pub type __split_buffer_size_layout_a088 =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<ViewInfo>, ViewInfo>;

#[cfg(feature = "redline")]
pub type __split_buffer_size_layout_c23a =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<WasmBuilder_Global>, WasmBuilder_Global>;

#[cfg(feature = "redline")]
pub type __split_buffer_size_layout_74ff =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<Builder_MemberSlot>, Builder_MemberSlot>;

#[cfg(feature = "redline")]
pub type __split_buffer_size_layout_2d31 =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<Builder_Slot>, Builder_Slot>;

#[cfg(feature = "redline")]
pub type __split_buffer_size_layout_ece6 =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<BuiltinFunction>, BuiltinFunction>;

#[cfg(feature = "redline")]
pub type __split_buffer_size_layout_ac33 =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<BuiltinGlobal>, BuiltinGlobal>;

#[cfg(feature = "redline")]
pub type __split_buffer_size_layout_7f9a =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<BuiltinType>, BuiltinType>;

#[cfg(feature = "redline")]
pub type __split_buffer_size_layout_e214 =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<ClassMemberPlan_Member>, ClassMemberPlan_Member>;

#[cfg(feature = "redline")]
pub type __split_buffer_size_layout_8802 =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<CoverageMap_Region>, CoverageMap_Region>;

#[cfg(feature = "redline")]
pub type __split_buffer_size_layout_14d6 =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<CoverageMap_WatchRun>, CoverageMap_WatchRun>;

#[cfg(feature = "redline")]
pub type __split_buffer_size_layout_5f45 =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<DiscoveredApi>, DiscoveredApi>;

#[cfg(feature = "redline")]
pub type __split_buffer_size_layout_eda0 =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<DiscoveredMember>, DiscoveredMember>;

#[cfg(feature = "redline")]
pub type __split_buffer_size_layout_fee3 =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<EnumList>, EnumList>;

#[cfg(feature = "redline")]
pub type __split_buffer_size_layout_4d7e = __Cr___split_buffer_size_layout_1fc79<
    __Cr___split_buffer_03b59<Environment_DiscoveredSignatureEntry>,
    Environment_DiscoveredSignatureEntry,
>;

#[cfg(feature = "redline")]
pub type __split_buffer_size_layout_6685 =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<ExploreArg>, ExploreArg>;

#[cfg(feature = "redline")]
pub type __split_buffer_size_layout_42d0 =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<ExploreProbe>, ExploreProbe>;

#[cfg(feature = "redline")]
pub type __split_buffer_size_layout_750e =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<Fuzzer_TargetFlagEntry>, Fuzzer_TargetFlagEntry>;

#[cfg(feature = "redline")]
pub type __split_buffer_size_layout_4347 =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<GenContext>, GenContext>;

#[cfg(feature = "redline")]
pub type __split_buffer_size_layout_0377 =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<*mut Generator>, *mut Generator>;

pub type __split_buffer_size_layout_344a = __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<u8>, u8>;

#[cfg(feature = "redline")]
pub type __split_buffer_size_layout_9c88 =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<JsonValue>, JsonValue>;

#[cfg(feature = "redline")]
pub type __split_buffer_size_layout_a836 =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<KnownKey>, KnownKey>;

#[cfg(feature = "redline")]
pub type __split_buffer_size_layout_f287 =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<*mut Mutator>, *mut Mutator>;

#[cfg(feature = "redline")]
pub type __split_buffer_size_layout_dd37 =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<OptionsBag>, OptionsBag>;

#[cfg(feature = "redline")]
pub type __split_buffer_size_layout_d69d =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<PrivateName>, PrivateName>;

#[cfg(feature = "redline")]
pub type __split_buffer_size_layout_f472 =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<*mut Reducer>, *mut Reducer>;

#[cfg(feature = "redline")]
pub type __split_buffer_size_layout_993c =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<*mut Tunable>, *mut Tunable>;

#[cfg(feature = "redline")]
pub type __split_buffer_size_layout_87be =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<Variable>, Variable>;

#[cfg(feature = "redline")]
pub type __split_buffer_size_layout_66af =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<WasmSignature>, WasmSignature>;

#[cfg(feature = "redline")]
pub type __split_buffer_size_layout_8a17 =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<Arena_Destructor>, Arena_Destructor>;

#[cfg(feature = "redline")]
pub type __split_buffer_size_layout_c989 =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<Arena_Segment>, Arena_Segment>;

#[cfg(feature = "redline")]
pub type __split_buffer_size_layout_ad73 =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<*mut Binding>, *mut Binding>;

#[cfg(feature = "redline")]
pub type __split_buffer_size_layout_5f25 =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<*mut Expression>, *mut Expression>;

#[cfg(feature = "redline")]
pub type __split_buffer_size_layout_d97b =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<*mut Identifier>, *mut Identifier>;

#[cfg(feature = "redline")]
pub type __split_buffer_size_layout_bb28 =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<*mut Node>, *mut Node>;

#[cfg(feature = "redline")]
pub type __split_buffer_size_layout_82e6 =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<NodeSpan>, NodeSpan>;

#[cfg(feature = "redline")]
pub type __split_buffer_size_layout_0d99 =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<Parser_FunctionState>, Parser_FunctionState>;

#[cfg(feature = "redline")]
pub type __split_buffer_size_layout_4457 =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<*mut Scope>, *mut Scope>;

#[cfg(feature = "redline")]
pub type __split_buffer_size_layout_4b4a = __Cr___split_buffer_size_layout_1fc79<
    __Cr___split_buffer_03b59<ScopeBuilder_AnnexBFunction>,
    ScopeBuilder_AnnexBFunction,
>;

#[cfg(feature = "redline")]
pub type __split_buffer_size_layout_8968 = __Cr___split_buffer_size_layout_1fc79<
    __Cr___split_buffer_03b59<ScopeBuilder_PendingReference>,
    ScopeBuilder_PendingReference,
>;

#[cfg(feature = "redline")]
pub type __split_buffer_size_layout_7e84 =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<*mut Statement>, *mut Statement>;

#[cfg(feature = "redline")]
pub type __split_buffer_size_layout_cb09 =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<*mut SwitchCase>, *mut SwitchCase>;

#[cfg(feature = "redline")]
pub type __split_buffer_size_layout_ebe3 =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<*mut TemplateElement>, *mut TemplateElement>;

#[cfg(feature = "redline")]
pub type __split_buffer_size_layout_cfdf =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<*mut VariableDeclarator>, *mut VariableDeclarator>;

pub type __split_buffer_size_layout_9a89 = __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<i16>, i16>;

#[cfg(feature = "shell")]
pub type __split_buffer_size_layout_88ca = __Cr___split_buffer_size_layout_1fc79<
    __Cr___split_buffer_03b59<__map_iterator<__tree_iterator_c53f>>,
    __map_iterator<__tree_iterator_c53f>,
>;

#[cfg(feature = "v8")]
pub type __split_buffer_size_layout_f6fb =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<__state_i8>, __state_i8>;

pub type __split_buffer_size_layout_09f1 =
    __Cr___split_buffer_size_layout_1fc79<__split_buffer_array_i32_4_bb3b, __Cr_array_b7f31<i32, 4>>;

pub type __split_buffer_size_layout_5979 =
    __Cr___split_buffer_size_layout_1fc79<__split_buffer_array_u8_16_a329, __Cr_array_b7f31<u8, 16>>;

#[cfg(feature = "v8")]
pub type __split_buffer_size_layout_3279 =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<sub_match<*const i8>>, sub_match<*const i8>>;

#[cfg(feature = "testing")]
pub type __split_buffer_size_layout_61b9 = __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<path>, path>;

#[cfg(feature = "unittests")]
pub type __split_buffer_size_layout_37cc =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<list_CopyableAny>, list_CopyableAny>;

pub type __split_buffer_size_layout_c481 = __Cr___split_buffer_size_layout_1fc79<
    __Cr___split_buffer_03b59<list_ElementOfImplCorpusType>,
    list_ElementOfImplCorpusType,
>;

pub type __split_buffer_size_layout_2097 =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<list_i32>, list_i32>;

pub type __split_buffer_size_layout_28af =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<list_tuple_i8>, list_tuple_i8>;

#[cfg(feature = "unittests")]
pub type __split_buffer_size_layout_6d29 =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<list_db77>, list_db77>;

#[cfg(feature = "unittests")]
pub type __split_buffer_size_layout_818d = __Cr___split_buffer_size_layout_1fc79<
    __Cr___split_buffer_03b59<list_tuple_ElementOfImplCorpusType_u8>,
    list_tuple_ElementOfImplCorpusType_u8,
>;

#[cfg(feature = "unittests")]
pub type __split_buffer_size_layout_1d76 =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<list_6dd3>, list_6dd3>;

#[cfg(feature = "unittests")]
pub type __split_buffer_size_layout_5240 = __Cr___split_buffer_size_layout_1fc79<
    __Cr___split_buffer_03b59<list_tuple_string_CopyableAny>,
    list_tuple_string_CopyableAny,
>;

#[cfg(feature = "unittests")]
pub type __split_buffer_size_layout_29c7 =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<list_ff33>, list_ff33>;

#[cfg(feature = "unittests")]
pub type __split_buffer_size_layout_e58d =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<list_98dd>, list_98dd>;

#[cfg(feature = "unittests")]
pub type __split_buffer_size_layout_1e35 =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<list_c7b7>, list_c7b7>;

#[cfg(feature = "unittests")]
pub type __split_buffer_size_layout_19d9 =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<list_c801>, list_c801>;

#[cfg(feature = "unittests")]
pub type __split_buffer_size_layout_262c = __Cr___split_buffer_size_layout_1fc79<
    __Cr___split_buffer_03b59<list_tuple_u8_ElementOfImplCorpusType>,
    list_tuple_u8_ElementOfImplCorpusType,
>;

#[cfg(feature = "unittests")]
pub type __split_buffer_size_layout_3c82 =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<list_24c3>, list_24c3>;

pub type __split_buffer_size_layout_b6c5 =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<map_i32_i32>, map_i32_i32>;

#[cfg(feature = "torque_base")]
pub type __split_buffer_size_layout_3066 = __Cr___split_buffer_size_layout_1fc79<
    __Cr___split_buffer_03b59<__Cr_optional_15d95<*const Type>>,
    __Cr_optional_15d95<*const Type>,
>;

#[cfg(feature = "unittests")]
pub type __split_buffer_size_layout_aec3 = __Cr___split_buffer_size_layout_1fc79<
    __split_buffer_optional_ASTNode_dbb1,
    __Cr_optional_695cf<ASTNode, __optional_move_base_ASTNode_0>,
>;

pub type __split_buffer_size_layout_9f3f =
    __Cr___split_buffer_size_layout_1fc79<__split_buffer_pair_i8_i8_2acf, pair<i8, i8>>;

pub type __split_buffer_size_layout_e455 =
    __Cr___split_buffer_size_layout_1fc79<__split_buffer_7e35, pair<*const i8, i32>>;

#[cfg(feature = "redline")]
pub type __split_buffer_size_layout_331a =
    __Cr___split_buffer_size_layout_1fc79<__split_buffer_c31a, pair<*const BuiltinGlobal, *const BuiltinFunction>>;

pub type __split_buffer_size_layout_53d4 =
    __Cr___split_buffer_size_layout_1fc79<__split_buffer_deef, pair<*const rt::c_void, *const rt::c_void>>;

#[cfg(feature = "unittests")]
pub type __split_buffer_size_layout_bd69 =
    __Cr___split_buffer_size_layout_1fc79<__split_buffer_c6b7, pair<*mut HeapObjectHeader, bool>>;

pub type __split_buffer_size_layout_52ae =
    __Cr___split_buffer_size_layout_1fc79<__split_buffer_pair_f64_usize_4792, pair<f64, usize>>;

pub type __split_buffer_size_layout_c733 =
    __Cr___split_buffer_size_layout_1fc79<__split_buffer_pair_i32_i32_c30a, pair<i32, i32>>;

pub type __split_buffer_size_layout_c5ef =
    __Cr___split_buffer_size_layout_1fc79<__split_buffer_pair_i32_usize_e340, pair<i32, usize>>;

#[cfg(feature = "v8")]
pub type __split_buffer_size_layout_6a5f =
    __Cr___split_buffer_size_layout_1fc79<__split_buffer_bd57, pair<i32, *mut Label>>;

#[cfg(feature = "v8")]
pub type __split_buffer_size_layout_21f1 =
    __Cr___split_buffer_size_layout_1fc79<__split_buffer_1bda, pair<i32, *mut ValueNode>>;

#[cfg(feature = "v8")]
pub type __split_buffer_size_layout_9778 =
    __Cr___split_buffer_size_layout_1fc79<__split_buffer_abb0, pair<i32, String16>>;

#[cfg(feature = "redline")]
pub type __split_buffer_size_layout_7087 =
    __Cr___split_buffer_size_layout_1fc79<__split_buffer_51ae, pair<Builder_Slot, *mut Statement>>;

#[cfg(feature = "v8")]
pub type __split_buffer_size_layout_3e0c =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<pair_9527>, pair_9527>;

#[cfg(feature = "v8")]
pub type __split_buffer_size_layout_9c90 = __Cr___split_buffer_size_layout_1fc79<
    __Cr___split_buffer_03b59<pair_shared_ptr_NativeModule_bool>,
    pair_shared_ptr_NativeModule_bool,
>;

pub type __split_buffer_size_layout_bec3 = __Cr___split_buffer_size_layout_1fc79<
    __Cr___split_buffer_03b59<pair_span_const_u8_span_const_u8>,
    pair_span_const_u8_span_const_u8,
>;

#[cfg(feature = "unittests")]
pub type __split_buffer_size_layout_0d63 =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<pair_span_const_u8_9d38>, pair_span_const_u8_9d38>;

#[cfg(feature = "v8")]
pub type __split_buffer_size_layout_c8dc =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<pair_span_const_u8_f2cd>, pair_span_const_u8_f2cd>;

pub type __split_buffer_size_layout_3bb9 =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<pair_const_string_f64>, pair_const_string_f64>;

#[cfg(feature = "unittests")]
pub type __split_buffer_size_layout_f339 =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<pair_string_Regexp_ptr>, pair_string_Regexp_ptr>;

#[cfg(feature = "redline")]
pub type __split_buffer_size_layout_b612 =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<pair_string_JsonValue>, pair_string_JsonValue>;

pub type __split_buffer_size_layout_a64d = __Cr___split_buffer_size_layout_1fc79<
    __Cr___split_buffer_03b59<pair_const_string_const_string>,
    pair_const_string_const_string,
>;

#[cfg(feature = "torque_base")]
pub type __split_buffer_size_layout_2232 = __Cr___split_buffer_size_layout_1fc79<
    __Cr___split_buffer_03b59<pair_const_string_JsonValue>,
    pair_const_string_JsonValue,
>;

pub type __split_buffer_size_layout_982e =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<pair_string_view_bool>, pair_string_view_bool>;

pub type __split_buffer_size_layout_5696 = __Cr___split_buffer_size_layout_1fc79<
    __Cr___split_buffer_03b59<pair_const_string_view_i32>,
    pair_const_string_view_i32,
>;

#[cfg(feature = "redline")]
pub type __split_buffer_size_layout_7290 = __Cr___split_buffer_size_layout_1fc79<
    __Cr___split_buffer_03b59<pair_string_view_Expression_ptr>,
    pair_string_view_Expression_ptr,
>;

pub type __split_buffer_size_layout_0165 =
    __Cr___split_buffer_size_layout_1fc79<__split_buffer_pair_u32_f64_9e20, pair<u32, f64>>;

pub type __split_buffer_size_layout_89d5 =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<pair_const_u32_string>, pair_const_u32_string>;

pub type __split_buffer_size_layout_f156 =
    __Cr___split_buffer_size_layout_1fc79<__split_buffer_pair_u32_u8_cbd1, pair<u32, u8>>;

pub type __split_buffer_size_layout_d024 =
    __Cr___split_buffer_size_layout_1fc79<__split_buffer_pair_u32_u32_7662, pair<u32, u32>>;

#[cfg(feature = "v8")]
pub type __split_buffer_size_layout_ddd7 = __Cr___split_buffer_size_layout_1fc79<
    __Cr___split_buffer_03b59<pair_u32_CallTargetVector>,
    pair_u32_CallTargetVector,
>;

#[cfg(feature = "v8")]
pub type __split_buffer_size_layout_082a = __Cr___split_buffer_size_layout_1fc79<
    __Cr___split_buffer_03b59<__Cr_pair_u32_UnresolvedForwardRef_55b09>,
    __Cr_pair_u32_UnresolvedForwardRef_55b09,
>;

#[cfg(feature = "v8")]
pub type __split_buffer_size_layout_79a5 = __Cr___split_buffer_size_layout_1fc79<
    __Cr___split_buffer_03b59<__Cr_pair_u32_UnresolvedForwardRef_a616e>,
    __Cr_pair_u32_UnresolvedForwardRef_a616e,
>;

pub type __split_buffer_size_layout_cfbd = __Cr___split_buffer_size_layout_1fc79<
    __Cr___split_buffer_03b59<__Cr_pair_fn_void_ptr_0232b>,
    __Cr_pair_fn_void_ptr_0232b,
>;

pub type __split_buffer_size_layout_795c =
    __Cr___split_buffer_size_layout_1fc79<__split_buffer_3058, pair<usize, *const i8>>;

pub type __split_buffer_size_layout_0e7d =
    __Cr___split_buffer_size_layout_1fc79<__split_buffer_pair_usize_i32_0156, pair<usize, i32>>;

pub type __split_buffer_size_layout_43c0 =
    __Cr___split_buffer_size_layout_1fc79<__split_buffer_pair_usize_u32_714f, pair<usize, u32>>;

pub type __split_buffer_size_layout_5824 =
    __Cr___split_buffer_size_layout_1fc79<__split_buffer_pair_usize_usize_1f82, pair<usize, usize>>;

#[cfg(feature = "v8")]
pub type __split_buffer_size_layout_c5d1 = __Cr___split_buffer_size_layout_1fc79<
    __split_buffer_a552,
    pair<usize, *mut crate::src::heap::normal_page::NormalPage>,
>;

#[cfg(feature = "v8")]
pub type __split_buffer_size_layout_cd2b = __Cr___split_buffer_size_layout_1fc79<
    __Cr___split_buffer_03b59<pair_Global_Context_const_i8_ptr>,
    pair_Global_Context_const_i8_ptr,
>;

#[cfg(feature = "shell")]
pub type __split_buffer_size_layout_89b6 = __Cr___split_buffer_size_layout_1fc79<
    __Cr___split_buffer_03b59<pair_Global_String__Global_Module>,
    pair_Global_String__Global_Module,
>;

#[cfg(feature = "v8")]
pub type __split_buffer_size_layout_0c9d = __Cr___split_buffer_size_layout_1fc79<
    __Cr___split_buffer_03b59<pair_JSDispatchHandle_u16>,
    pair_JSDispatchHandle_u16,
>;

#[cfg(feature = "v8")]
pub type __split_buffer_size_layout_245e = __Cr___split_buffer_size_layout_1fc79<
    __split_buffer_eb1c,
    pair<*mut GlobalHandles_Node, GlobalHandles_PendingPhantomCallback>,
>;

#[cfg(feature = "v8")]
pub type __split_buffer_size_layout_5de7 =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<pair_41d9>, pair_41d9>;

#[cfg(feature = "v8")]
pub type __split_buffer_size_layout_79b6 = __Cr___split_buffer_size_layout_1fc79<
    __Cr___split_buffer_03b59<pair_Handle_Object_Handle_Object>,
    pair_Handle_Object_Handle_Object,
>;

#[cfg(feature = "v8")]
pub type __split_buffer_size_layout_199e =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<pair_a11d>, pair_a11d>;

#[cfg(feature = "v8")]
pub type __split_buffer_size_layout_3b34 =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<pair_1640>, pair_1640>;

#[cfg(feature = "v8")]
pub type __split_buffer_size_layout_fb54 =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<pair_Literal_ptr_f5fa>, pair_Literal_ptr_f5fa>;

#[cfg(feature = "v8")]
pub type __split_buffer_size_layout_cbb7 =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<pair_Literal_ptr_7e99>, pair_Literal_ptr_7e99>;

#[cfg(feature = "v8")]
pub type __split_buffer_size_layout_031f =
    __Cr___split_buffer_size_layout_1fc79<__split_buffer_5486, pair<ParallelWorkItem, *mut MutablePage>>;

#[cfg(feature = "v8")]
pub type __split_buffer_size_layout_d0b3 = __Cr___split_buffer_size_layout_1fc79<
    __split_buffer_3247,
    pair<*mut crate::src::ast::variables::Variable, *mut crate::src::ast::variables::Variable>,
>;

#[cfg(feature = "v8")]
pub type __split_buffer_size_layout_f7dc =
    __Cr___split_buffer_size_layout_1fc79<__split_buffer_6c13, pair<*mut VariableProxy, i32>>;

#[cfg(feature = "unittests")]
pub type __split_buffer_size_layout_0962 =
    __Cr___split_buffer_size_layout_1fc79<__split_buffer_48de, pair<LocationOperand, LocationOperand>>;

#[cfg(feature = "torque_base")]
pub type __split_buffer_size_layout_5661 = __Cr___split_buffer_size_layout_1fc79<
    __Cr___split_buffer_03b59<pair_GenericCallable_ptr_string>,
    pair_GenericCallable_ptr_string,
>;

#[cfg(feature = "torque_base")]
pub type __split_buffer_size_layout_47fb =
    __Cr___split_buffer_size_layout_1fc79<__split_buffer_c685, pair<SourcePosition, SourcePosition>>;

#[cfg(feature = "torque_base")]
pub type __split_buffer_size_layout_bb55 =
    __Cr___split_buffer_size_layout_1fc79<__split_buffer_3112, pair<*mut TorqueMacro, SourceId>>;

#[cfg(feature = "testing")]
pub type __split_buffer_size_layout_4e20 =
    __Cr___split_buffer_size_layout_1fc79<__split_buffer_b02f, pair<WasmValue, WasmValue>>;

#[cfg(feature = "v8")]
pub type __split_buffer_size_layout_4203 =
    __Cr___split_buffer_size_layout_1fc79<__split_buffer_42a7, pair<String16, unique_ptr_DictionaryValue>>;

#[cfg(feature = "unittests")]
pub type __split_buffer_size_layout_ee3b =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<pair_fn_const_void_ptr>, pair_fn_const_void_ptr>;

#[cfg(feature = "v8")]
pub type __split_buffer_size_layout_adbe = __Cr___split_buffer_size_layout_1fc79<
    __Cr___split_buffer_03b59<__Cr_pair_fn_void_ptr_b2c61>,
    __Cr_pair_fn_void_ptr_b2c61,
>;

#[cfg(feature = "v8")]
pub type __split_buffer_size_layout_3467 = __Cr___split_buffer_size_layout_1fc79<
    __Cr___split_buffer_03b59<__Cr_pair_fn_void_ptr_77475>,
    __Cr_pair_fn_void_ptr_77475,
>;

#[cfg(feature = "redline")]
pub type __split_buffer_size_layout_8845 =
    __Cr___split_buffer_size_layout_1fc79<__split_buffer_ProgramPtr_bd7f, shared_ptr<Program, *const Program>>;

#[cfg(feature = "unittests")]
pub type __split_buffer_size_layout_5d44 = __Cr___split_buffer_size_layout_1fc79<
    __Cr___split_buffer_03b59<shared_ptr<ExpectationBase>>,
    shared_ptr<ExpectationBase>,
>;

#[cfg(feature = "unittests")]
pub type __split_buffer_size_layout_3f42 = __Cr___split_buffer_size_layout_1fc79<
    __Cr___split_buffer_03b59<__Cr_shared_ptr_TestInfo_32115>,
    __Cr_shared_ptr_TestInfo_32115,
>;

#[cfg(feature = "unittests")]
pub type __split_buffer_size_layout_132c = __Cr___split_buffer_size_layout_1fc79<
    __Cr___split_buffer_03b59<__Cr_shared_ptr_TestInfo_48e9b>,
    __Cr_shared_ptr_TestInfo_48e9b,
>;

#[cfg(feature = "unittests")]
pub type __split_buffer_size_layout_970a = __Cr___split_buffer_size_layout_1fc79<
    __Cr___split_buffer_03b59<__Cr_shared_ptr_TestInfo_a4087>,
    __Cr_shared_ptr_TestInfo_a4087,
>;

#[cfg(feature = "unittests")]
pub type __split_buffer_size_layout_e274 = __Cr___split_buffer_size_layout_1fc79<
    __Cr___split_buffer_03b59<__Cr_shared_ptr_TestInfo_ace03>,
    __Cr_shared_ptr_TestInfo_ace03,
>;

#[cfg(feature = "unittests")]
pub type __split_buffer_size_layout_e543 = __Cr___split_buffer_size_layout_1fc79<
    __Cr___split_buffer_03b59<__Cr_shared_ptr_TestInfo_e1c50>,
    __Cr_shared_ptr_TestInfo_e1c50,
>;

#[cfg(feature = "unittests")]
pub type __split_buffer_size_layout_0036 = __Cr___split_buffer_size_layout_1fc79<
    __Cr___split_buffer_03b59<__Cr_shared_ptr_TestInfo_e090a>,
    __Cr_shared_ptr_TestInfo_e090a,
>;

#[cfg(feature = "unittests")]
pub type __split_buffer_size_layout_1376 = __Cr___split_buffer_size_layout_1fc79<
    __Cr___split_buffer_03b59<__Cr_shared_ptr_TestInfo_70141>,
    __Cr_shared_ptr_TestInfo_70141,
>;

#[cfg(feature = "unittests")]
pub type __split_buffer_size_layout_f39a = __Cr___split_buffer_size_layout_1fc79<
    __Cr___split_buffer_03b59<__Cr_shared_ptr_TestInfo_d1edd>,
    __Cr_shared_ptr_TestInfo_d1edd,
>;

#[cfg(feature = "unittests")]
pub type __split_buffer_size_layout_6309 = __Cr___split_buffer_size_layout_1fc79<
    __Cr___split_buffer_03b59<__Cr_shared_ptr_TestInfo_dd7a5>,
    __Cr_shared_ptr_TestInfo_dd7a5,
>;

#[cfg(feature = "unittests")]
pub type __split_buffer_size_layout_acea = __Cr___split_buffer_size_layout_1fc79<
    __Cr___split_buffer_03b59<__Cr_shared_ptr_TestInfo_292c7>,
    __Cr_shared_ptr_TestInfo_292c7,
>;

#[cfg(feature = "unittests")]
pub type __split_buffer_size_layout_b465 = __Cr___split_buffer_size_layout_1fc79<
    __Cr___split_buffer_03b59<__Cr_shared_ptr_TestInfo_b1149>,
    __Cr_shared_ptr_TestInfo_b1149,
>;

#[cfg(feature = "unittests")]
pub type __split_buffer_size_layout_0ae7 = __Cr___split_buffer_size_layout_1fc79<
    __Cr___split_buffer_03b59<__Cr_shared_ptr_TestInfo_58c94>,
    __Cr_shared_ptr_TestInfo_58c94,
>;

#[cfg(feature = "unittests")]
pub type __split_buffer_size_layout_5f43 = __Cr___split_buffer_size_layout_1fc79<
    __Cr___split_buffer_03b59<__Cr_shared_ptr_TestInfo_47978>,
    __Cr_shared_ptr_TestInfo_47978,
>;

#[cfg(feature = "unittests")]
pub type __split_buffer_size_layout_5e5d = __Cr___split_buffer_size_layout_1fc79<
    __Cr___split_buffer_03b59<__Cr_shared_ptr_TestInfo_a4fb9>,
    __Cr_shared_ptr_TestInfo_a4fb9,
>;

#[cfg(feature = "unittests")]
pub type __split_buffer_size_layout_6c23 = __Cr___split_buffer_size_layout_1fc79<
    __Cr___split_buffer_03b59<__Cr_shared_ptr_TestInfo_8fbc1>,
    __Cr_shared_ptr_TestInfo_8fbc1,
>;

#[cfg(feature = "unittests")]
pub type __split_buffer_size_layout_9c10 = __Cr___split_buffer_size_layout_1fc79<
    __Cr___split_buffer_03b59<__Cr_shared_ptr_TestInfo_acf37>,
    __Cr_shared_ptr_TestInfo_acf37,
>;

#[cfg(feature = "unittests")]
pub type __split_buffer_size_layout_be65 = __Cr___split_buffer_size_layout_1fc79<
    __Cr___split_buffer_03b59<__Cr_shared_ptr_TestInfo_e733f>,
    __Cr_shared_ptr_TestInfo_e733f,
>;

#[cfg(feature = "unittests")]
pub type __split_buffer_size_layout_a5ba = __Cr___split_buffer_size_layout_1fc79<
    __Cr___split_buffer_03b59<__Cr_shared_ptr_TestInfo_906d9>,
    __Cr_shared_ptr_TestInfo_906d9,
>;

#[cfg(feature = "unittests")]
pub type __split_buffer_size_layout_d331 = __Cr___split_buffer_size_layout_1fc79<
    __Cr___split_buffer_03b59<__Cr_shared_ptr_TestInfo_36875>,
    __Cr_shared_ptr_TestInfo_36875,
>;

#[cfg(feature = "unittests")]
pub type __split_buffer_size_layout_49ad = __Cr___split_buffer_size_layout_1fc79<
    __Cr___split_buffer_03b59<__Cr_shared_ptr_TestInfo_ac99e>,
    __Cr_shared_ptr_TestInfo_ac99e,
>;

#[cfg(feature = "unittests")]
pub type __split_buffer_size_layout_1af0 = __Cr___split_buffer_size_layout_1fc79<
    __Cr___split_buffer_03b59<__Cr_shared_ptr_TestInfo_d00de>,
    __Cr_shared_ptr_TestInfo_d00de,
>;

#[cfg(feature = "unittests")]
pub type __split_buffer_size_layout_b279 = __Cr___split_buffer_size_layout_1fc79<
    __Cr___split_buffer_03b59<__Cr_shared_ptr_TestInfo_03b8b>,
    __Cr_shared_ptr_TestInfo_03b8b,
>;

#[cfg(feature = "unittests")]
pub type __split_buffer_size_layout_b136 = __Cr___split_buffer_size_layout_1fc79<
    __Cr___split_buffer_03b59<__Cr_shared_ptr_TestInfo_f29e3>,
    __Cr_shared_ptr_TestInfo_f29e3,
>;

#[cfg(feature = "unittests")]
pub type __split_buffer_size_layout_513d = __Cr___split_buffer_size_layout_1fc79<
    __Cr___split_buffer_03b59<__Cr_shared_ptr_TestInfo_01db1>,
    __Cr_shared_ptr_TestInfo_01db1,
>;

#[cfg(feature = "unittests")]
pub type __split_buffer_size_layout_edc7 = __Cr___split_buffer_size_layout_1fc79<
    __Cr___split_buffer_03b59<__Cr_shared_ptr_TestInfo_26190>,
    __Cr_shared_ptr_TestInfo_26190,
>;

#[cfg(feature = "unittests")]
pub type __split_buffer_size_layout_c93e = __Cr___split_buffer_size_layout_1fc79<
    __Cr___split_buffer_03b59<__Cr_shared_ptr_TestInfo_99cfa>,
    __Cr_shared_ptr_TestInfo_99cfa,
>;

#[cfg(feature = "unittests")]
pub type __split_buffer_size_layout_3da7 = __Cr___split_buffer_size_layout_1fc79<
    __Cr___split_buffer_03b59<__Cr_shared_ptr_TestInfo_9a36f>,
    __Cr_shared_ptr_TestInfo_9a36f,
>;

#[cfg(feature = "unittests")]
pub type __split_buffer_size_layout_b25a = __Cr___split_buffer_size_layout_1fc79<
    __Cr___split_buffer_03b59<__Cr_shared_ptr_TestInfo_89a4d>,
    __Cr_shared_ptr_TestInfo_89a4d,
>;

#[cfg(feature = "unittests")]
pub type __split_buffer_size_layout_5876 = __Cr___split_buffer_size_layout_1fc79<
    __Cr___split_buffer_03b59<__Cr_shared_ptr_TestInfo_22a01>,
    __Cr_shared_ptr_TestInfo_22a01,
>;

#[cfg(feature = "unittests")]
pub type __split_buffer_size_layout_20fc = __Cr___split_buffer_size_layout_1fc79<
    __Cr___split_buffer_03b59<__Cr_shared_ptr_TestInfo_b693c>,
    __Cr_shared_ptr_TestInfo_b693c,
>;

#[cfg(feature = "unittests")]
pub type __split_buffer_size_layout_0491 = __Cr___split_buffer_size_layout_1fc79<
    __Cr___split_buffer_03b59<__Cr_shared_ptr_TestInfo_42626>,
    __Cr_shared_ptr_TestInfo_42626,
>;

#[cfg(feature = "unittests")]
pub type __split_buffer_size_layout_27cb = __Cr___split_buffer_size_layout_1fc79<
    __Cr___split_buffer_03b59<__Cr_shared_ptr_TestInfo_4a05c>,
    __Cr_shared_ptr_TestInfo_4a05c,
>;

#[cfg(feature = "unittests")]
pub type __split_buffer_size_layout_cc04 = __Cr___split_buffer_size_layout_1fc79<
    __Cr___split_buffer_03b59<__Cr_shared_ptr_TestInfo_012c5>,
    __Cr_shared_ptr_TestInfo_012c5,
>;

#[cfg(feature = "shell")]
pub type __split_buffer_size_layout_86a2 = __Cr___split_buffer_size_layout_1fc79<
    __Cr___split_buffer_03b59<shared_ptr<AsyncHooksWrap>>,
    shared_ptr<AsyncHooksWrap>,
>;

#[cfg(feature = "v8")]
pub type __split_buffer_size_layout_a6e4 = __Cr___split_buffer_size_layout_1fc79<
    __Cr___split_buffer_03b59<shared_ptr<BackingStore>>,
    shared_ptr<BackingStore>,
>;

#[cfg(feature = "v8")]
pub type __split_buffer_size_layout_df5e =
    __Cr___split_buffer_size_layout_1fc79<__split_buffer_be6a, shared_ptr<Global<crate::include::v8_value::Value>>>;

#[cfg(feature = "v8")]
pub type __split_buffer_size_layout_51e0 = __Cr___split_buffer_size_layout_1fc79<
    __Cr___split_buffer_03b59<shared_ptr<crate::src::objects::backing_store::BackingStore>>,
    shared_ptr<crate::src::objects::backing_store::BackingStore>,
>;

#[cfg(feature = "v8")]
pub type __split_buffer_size_layout_58ea = __Cr___split_buffer_size_layout_1fc79<
    __Cr___split_buffer_03b59<shared_ptr<NativeModule>>,
    shared_ptr<NativeModule>,
>;

#[cfg(feature = "v8")]
pub type __split_buffer_size_layout_dc66 = __Cr___split_buffer_size_layout_1fc79<
    __Cr___split_buffer_03b59<shared_ptr<StreamingDecoder_SectionBuffer>>,
    shared_ptr<StreamingDecoder_SectionBuffer>,
>;

#[cfg(feature = "v8")]
pub type __split_buffer_size_layout_a9b6 = __Cr___split_buffer_size_layout_1fc79<
    __Cr___split_buffer_03b59<shared_ptr<AsyncStackTrace>>,
    shared_ptr<AsyncStackTrace>,
>;

#[cfg(feature = "v8")]
pub type __split_buffer_size_layout_a23c = __Cr___split_buffer_size_layout_1fc79<
    __Cr___split_buffer_03b59<shared_ptr<V8DebuggerScript>>,
    shared_ptr<V8DebuggerScript>,
>;

pub type __split_buffer_size_layout_dbfc =
    __Cr___split_buffer_size_layout_1fc79<__split_buffer_span_const_i8_c8cd, __Cr_span_af3c9<i8, *const i8>>;

#[cfg(feature = "v8")]
pub type __split_buffer_size_layout_8244 =
    __Cr___split_buffer_size_layout_1fc79<__split_buffer_ssub_match_35cc, sub_match<__wrap_iter<*const i8>>>;

pub type __split_buffer_size_layout_fe78 =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<basic_string<i8>>, basic_string<i8>>;

pub type __Cr___split_buffer_size_layout_e771_0e771 =
    __Cr___split_buffer_size_layout_1fc79<__split_buffer_string_view_d355, basic_string_view<i8, char_traits_i8>>;

#[cfg(feature = "redline")]
pub type __split_buffer_size_layout_b7b8 =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<thread>, thread>;

pub type __split_buffer_size_layout_de46 =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<__Cr_tuple_39ed7<bool>>, __Cr_tuple_39ed7<bool>>;

pub type __split_buffer_size_layout_cbe5 =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<__Cr_tuple_39ed7<i8>>, __Cr_tuple_39ed7<i8>>;

pub type __split_buffer_size_layout_9e1b =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<__Cr_tuple_39ed7<f64>>, __Cr_tuple_39ed7<f64>>;

#[cfg(feature = "unittests")]
pub type __split_buffer_size_layout_5781 =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<tuple_CopyableAny_7dda>, tuple_CopyableAny_7dda>;

#[cfg(feature = "unittests")]
pub type __Cr___split_buffer_size_layout_4213_34213 =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<tuple_CopyableAny_aefe>, tuple_CopyableAny_aefe>;

#[cfg(feature = "unittests")]
pub type __split_buffer_size_layout_35f7 = __Cr___split_buffer_size_layout_1fc79<
    __Cr___split_buffer_03b59<tuple_CopyableAny_CopyableAny>,
    tuple_CopyableAny_CopyableAny,
>;

#[cfg(feature = "unittests")]
pub type __split_buffer_size_layout_f8b9 = __Cr___split_buffer_size_layout_1fc79<
    __Cr___split_buffer_03b59<__Cr_tuple_39ed7<CopyableAny>>,
    __Cr_tuple_39ed7<CopyableAny>,
>;

#[cfg(feature = "unittests")]
pub type __split_buffer_size_layout_09b0 =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<tuple_b38f>, tuple_b38f>;

#[cfg(feature = "unittests")]
pub type __split_buffer_size_layout_19de =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<tuple_1705>, tuple_1705>;

#[cfg(feature = "unittests")]
pub type __split_buffer_size_layout_c786 =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<tuple_c20e>, tuple_c20e>;

#[cfg(feature = "unittests")]
pub type __split_buffer_size_layout_4496 =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<tuple_5abf>, tuple_5abf>;

#[cfg(feature = "unittests")]
pub type __split_buffer_size_layout_e71c =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<tuple_8723>, tuple_8723>;

#[cfg(feature = "unittests")]
pub type __split_buffer_size_layout_3502 =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<tuple_59c5>, tuple_59c5>;

#[cfg(feature = "unittests")]
pub type __split_buffer_size_layout_f8e1 =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<tuple_cefd>, tuple_cefd>;

#[cfg(feature = "unittests")]
pub type __split_buffer_size_layout_0b23 =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<tuple_225c>, tuple_225c>;

#[cfg(feature = "unittests")]
pub type __split_buffer_size_layout_76c1 =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<tuple_292b>, tuple_292b>;

#[cfg(feature = "unittests")]
pub type __split_buffer_size_layout_11a5 = __Cr___split_buffer_size_layout_1fc79<
    __Cr___split_buffer_03b59<tuple_ElementOfImplCorpusType_u8>,
    tuple_ElementOfImplCorpusType_u8,
>;

pub type __split_buffer_size_layout_5474 =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<__Cr_tuple_39ed7<usize>>, __Cr_tuple_39ed7<usize>>;

#[cfg(feature = "unittests")]
pub type __split_buffer_size_layout_7243 = __Cr___split_buffer_size_layout_1fc79<
    __Cr___split_buffer_03b59<tuple_ASTNode_CopyableAny_CopyableAny>,
    tuple_ASTNode_CopyableAny_CopyableAny,
>;

#[cfg(feature = "unittests")]
pub type __split_buffer_size_layout_ca5a =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<tuple_i32_i32_tuple_i32>, tuple_i32_i32_tuple_i32>;

#[cfg(feature = "unittests")]
pub type __split_buffer_size_layout_6aae = __Cr___split_buffer_size_layout_1fc79<
    __Cr___split_buffer_03b59<tuple_i32_i32_vector_u8_bool>,
    tuple_i32_i32_vector_u8_bool,
>;

#[cfg(feature = "unittests")]
pub type __split_buffer_size_layout_5212 =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<tuple_i32_i32_vector_u8>, tuple_i32_i32_vector_u8>;

pub type __split_buffer_size_layout_4893 =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<__Cr_tuple_39ed7<i32>>, __Cr_tuple_39ed7<i32>>;

pub type __split_buffer_size_layout_5d14 =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<tuple_array_i32_4>, tuple_array_i32_4>;

#[cfg(feature = "unittests")]
pub type __split_buffer_size_layout_04d8 = __Cr___split_buffer_size_layout_1fc79<
    __Cr___split_buffer_03b59<__Cr_tuple_39ed7<list_CopyableAny>>,
    __Cr_tuple_39ed7<list_CopyableAny>,
>;

#[cfg(feature = "unittests")]
pub type __split_buffer_size_layout_659c =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<tuple_list_i32_list_i32>, tuple_list_i32_list_i32>;

#[cfg(feature = "unittests")]
pub type __split_buffer_size_layout_2beb =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<tuple_fff1>, tuple_fff1>;

#[cfg(feature = "unittests")]
pub type __split_buffer_size_layout_a643 = __Cr___split_buffer_size_layout_1fc79<
    __Cr___split_buffer_03b59<__Cr_tuple_39ed7<list_tuple_string_CopyableAny>>,
    __Cr_tuple_39ed7<list_tuple_string_CopyableAny>,
>;

#[cfg(feature = "unittests")]
pub type __split_buffer_size_layout_6fe3 =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<tuple_4b37>, tuple_4b37>;

#[cfg(feature = "unittests")]
pub type __split_buffer_size_layout_04e4 =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<tuple_7018>, tuple_7018>;

#[cfg(feature = "unittests")]
pub type __split_buffer_size_layout_cf28 = __Cr___split_buffer_size_layout_1fc79<
    __Cr___split_buffer_03b59<__Cr_tuple_39ed7<list_c801>>,
    __Cr_tuple_39ed7<list_c801>,
>;

#[cfg(feature = "unittests")]
pub type __split_buffer_size_layout_2271 =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<tuple_5bd2>, tuple_5bd2>;

#[cfg(feature = "unittests")]
pub type __split_buffer_size_layout_cc22 = __Cr___split_buffer_size_layout_1fc79<
    __Cr___split_buffer_03b59<__Cr_tuple_39ed7<list_24c3>>,
    __Cr_tuple_39ed7<list_24c3>,
>;

#[cfg(feature = "unittests")]
pub type __split_buffer_size_layout_e911 = __Cr___split_buffer_size_layout_1fc79<
    __Cr___split_buffer_03b59<tuple_string_CopyableAny>,
    tuple_string_CopyableAny,
>;

#[cfg(feature = "unittests")]
pub type __split_buffer_size_layout_52c6 =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<tuple_string_string>, tuple_string_string>;

pub type __split_buffer_size_layout_4a94 =
    __Cr___split_buffer_size_layout_1fc79<__split_buffer_tuple_string_6d62, __Cr_tuple_39ed7<basic_string<i8>>>;

#[cfg(feature = "unittests")]
pub type __split_buffer_size_layout_43cb =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<tuple_8356>, tuple_8356>;

#[cfg(feature = "unittests")]
pub type __split_buffer_size_layout_0d47 =
    __Cr___split_buffer_size_layout_1fc79<__split_buffer_21ff, __Cr_tuple_39ed7<__Cr_tuple_39ed7<CopyableAny>>>;

pub type __split_buffer_size_layout_8f05 =
    __Cr___split_buffer_size_layout_1fc79<__split_buffer_9206, __Cr_tuple_39ed7<__Cr_tuple_39ed7<usize>>>;

#[cfg(feature = "unittests")]
pub type __split_buffer_size_layout_5663 = __Cr___split_buffer_size_layout_1fc79<
    __Cr___split_buffer_03b59<__Cr_tuple_39ed7<tuple_fff1>>,
    __Cr_tuple_39ed7<tuple_fff1>,
>;

#[cfg(feature = "unittests")]
pub type __split_buffer_size_layout_9c2e = __Cr___split_buffer_size_layout_1fc79<
    __Cr___split_buffer_03b59<__Cr_tuple_39ed7<tuple_f893>>,
    __Cr_tuple_39ed7<tuple_f893>,
>;

#[cfg(feature = "unittests")]
pub type __split_buffer_size_layout_2081 = __Cr___split_buffer_size_layout_1fc79<
    __Cr___split_buffer_03b59<__Cr_tuple_39ed7<variant_i8_ElementOfImplCorpusType>>,
    __Cr_tuple_39ed7<variant_i8_ElementOfImplCorpusType>,
>;

#[cfg(feature = "unittests")]
pub type __split_buffer_size_layout_b7c8 =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<tuple_7caf>, tuple_7caf>;

#[cfg(feature = "unittests")]
pub type __split_buffer_size_layout_742f = __Cr___split_buffer_size_layout_1fc79<
    __Cr___split_buffer_03b59<__Cr_tuple_39ed7<variant_09ab>>,
    __Cr_tuple_39ed7<variant_09ab>,
>;

#[cfg(feature = "unittests")]
pub type __split_buffer_size_layout_fa19 =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<tuple_d73d>, tuple_d73d>;

#[cfg(feature = "unittests")]
pub type __split_buffer_size_layout_be96 =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<tuple_f893>, tuple_f893>;

#[cfg(feature = "unittests")]
pub type __split_buffer_size_layout_7e1a = __Cr___split_buffer_size_layout_1fc79<
    __Cr___split_buffer_03b59<__Cr_tuple_39ed7<variant_ExitCodeT_SignalT>>,
    __Cr_tuple_39ed7<variant_ExitCodeT_SignalT>,
>;

#[cfg(feature = "unittests")]
pub type __split_buffer_size_layout_c5dc =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<tuple_vector_i32_i32>, tuple_vector_i32_i32>;

#[cfg(feature = "unittests")]
pub type __split_buffer_size_layout_605d = __Cr___split_buffer_size_layout_1fc79<
    __Cr___split_buffer_03b59<tuple_u8_ElementOfImplCorpusType>,
    tuple_u8_ElementOfImplCorpusType,
>;

#[cfg(feature = "v8")]
pub type __split_buffer_size_layout_df39 =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<tuple_u32_u32_u32>, tuple_u32_u32_u32>;

pub type __split_buffer_size_layout_d9a3 =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<__Cr_tuple_39ed7<u32>>, __Cr_tuple_39ed7<u32>>;

#[cfg(feature = "shell")]
pub type __split_buffer_size_layout_7a5a = __Cr___split_buffer_size_layout_1fc79<
    __Cr___split_buffer_03b59<tuple_Global_Promise_67ea>,
    tuple_Global_Promise_67ea,
>;

#[cfg(feature = "v8")]
pub type __split_buffer_size_layout_de2e =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<tuple_Flag_ptr_Flag_ptr>, tuple_Flag_ptr_Flag_ptr>;

#[cfg(feature = "v8")]
pub type __split_buffer_size_layout_4751 = __Cr___split_buffer_size_layout_1fc79<
    __Cr___split_buffer_03b59<tuple_Tagged_HeapObject_SlotType_usize>,
    tuple_Tagged_HeapObject_SlotType_usize,
>;

#[cfg(feature = "cctest")]
pub type __split_buffer_size_layout_04b5 = __Cr___split_buffer_size_layout_1fc79<
    __Cr___split_buffer_03b59<unique_ptr_MockTraceObject>,
    unique_ptr_MockTraceObject,
>;

#[cfg(feature = "cctest")]
pub type __split_buffer_size_layout_c3e0 = __Cr___split_buffer_size_layout_1fc79<
    __Cr___split_buffer_03b59<unique_ptr_ApiTestFuzzer>,
    unique_ptr_ApiTestFuzzer,
>;

#[cfg(feature = "benchmarks")]
pub type __split_buffer_size_layout_8809 =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<unique_ptr_Benchmark>, unique_ptr_Benchmark>;

pub type __split_buffer_size_layout_17f4 =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<unique_ptr_i8_array>, unique_ptr_i8_array>;

#[cfg(feature = "unittests")]
pub type __Cr___split_buffer_size_layout_7ae8_d7ae8 = __Cr___split_buffer_size_layout_1fc79<
    __Cr___split_buffer_03b59<unique_ptr_CustomSpaceBase>,
    unique_ptr_CustomSpaceBase,
>;

#[cfg(feature = "v8")]
pub type __split_buffer_size_layout_3411 =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<unique_ptr_BaseSpace>, unique_ptr_BaseSpace>;

#[cfg(feature = "redline")]
pub type __split_buffer_size_layout_29ac =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<unique_ptr_Generator>, unique_ptr_Generator>;

#[cfg(feature = "redline")]
pub type __Cr___split_buffer_size_layout_e771_9e771 =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<unique_ptr_Mutator>, unique_ptr_Mutator>;

#[cfg(feature = "redline")]
pub type __split_buffer_size_layout_2a23 =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<unique_ptr_Reducer>, unique_ptr_Reducer>;

#[cfg(feature = "redline")]
pub type __split_buffer_size_layout_c8be =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<unique_ptr_Worker>, unique_ptr_Worker>;

#[cfg(feature = "v8")]
pub type __split_buffer_size_layout_c7a7 = __Cr___split_buffer_size_layout_1fc79<
    __Cr___split_buffer_03b59<unique_ptr_array_PersistentNode_256>,
    unique_ptr_array_PersistentNode_256,
>;

pub type __split_buffer_size_layout_90e8 =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<unique_ptr_u8_array>, unique_ptr_u8_array>;

pub type __split_buffer_size_layout_dada =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<unique_ptr_u32>, unique_ptr_u32>;

#[cfg(feature = "unittests")]
pub type __split_buffer_size_layout_3161 = __Cr___split_buffer_size_layout_1fc79<
    __Cr___split_buffer_03b59<unique_ptr_DeserializeThread>,
    unique_ptr_DeserializeThread,
>;

#[cfg(feature = "v8")]
pub type __split_buffer_size_layout_e634 =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<unique_ptr_Node>, unique_ptr_Node>;

#[cfg(feature = "unittests")]
pub type __split_buffer_size_layout_ef52 =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<unique_ptr_MergeThread>, unique_ptr_MergeThread>;

#[cfg(feature = "unittests")]
pub type __split_buffer_size_layout_2103 =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<unique_ptr_CachedData>, unique_ptr_CachedData>;

#[cfg(feature = "unittests")]
pub type __split_buffer_size_layout_b780 = __Cr___split_buffer_size_layout_1fc79<
    __Cr___split_buffer_03b59<unique_ptr_ConsumeCodeCacheTask>,
    unique_ptr_ConsumeCodeCacheTask,
>;

#[cfg(feature = "shell")]
pub type __split_buffer_size_layout_03ac = __Cr___split_buffer_size_layout_1fc79<
    __Cr___split_buffer_03b59<unique_ptr_SerializationData>,
    unique_ptr_SerializationData,
>;

pub type __split_buffer_size_layout_d05c = __Cr___split_buffer_size_layout_1fc79<
    __Cr___split_buffer_03b59<__Cr_unique_ptr_Task_abff1>,
    __Cr_unique_ptr_Task_abff1,
>;

#[cfg(feature = "unittests")]
pub type __split_buffer_size_layout_6f53 = __Cr___split_buffer_size_layout_1fc79<
    __Cr___split_buffer_03b59<unique_ptr_ConcurrentAllocationThread>,
    unique_ptr_ConcurrentAllocationThread,
>;

#[cfg(feature = "unittests")]
pub type __split_buffer_size_layout_28ac = __Cr___split_buffer_size_layout_1fc79<
    __Cr___split_buffer_03b59<unique_ptr_IdentityMapOnClientThread>,
    unique_ptr_IdentityMapOnClientThread,
>;

#[cfg(feature = "unittests")]
pub type __split_buffer_size_layout_7065 = __Cr___split_buffer_size_layout_1fc79<
    __Cr___split_buffer_03b59<unique_ptr_InfiniteLooperThread>,
    unique_ptr_InfiniteLooperThread,
>;

#[cfg(feature = "unittests")]
pub type __split_buffer_size_layout_d1de =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<unique_ptr_9903>, unique_ptr_9903>;

#[cfg(feature = "v8")]
pub type __split_buffer_size_layout_5af1 =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<unique_ptr_ParallelItem>, unique_ptr_ParallelItem>;

#[cfg(feature = "unittests")]
pub type __split_buffer_size_layout_a7af = __Cr___split_buffer_size_layout_1fc79<
    __Cr___split_buffer_03b59<unique_ptr_SharedFixedArrayAllocationThread>,
    unique_ptr_SharedFixedArrayAllocationThread,
>;

#[cfg(feature = "unittests")]
pub type __split_buffer_size_layout_38be =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<unique_ptr_c5fa>, unique_ptr_c5fa>;

#[cfg(feature = "unittests")]
pub type __split_buffer_size_layout_2d4d = __Cr___split_buffer_size_layout_1fc79<
    __Cr___split_buffer_03b59<unique_ptr_SharedMapSpaceAllocationThread>,
    unique_ptr_SharedMapSpaceAllocationThread,
>;

#[cfg(feature = "unittests")]
pub type __split_buffer_size_layout_9215 = __Cr___split_buffer_size_layout_1fc79<
    __Cr___split_buffer_03b59<unique_ptr_SharedOldSpaceAllocationThread>,
    unique_ptr_SharedOldSpaceAllocationThread,
>;

#[cfg(feature = "unittests")]
pub type __split_buffer_size_layout_5bb4 =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<unique_ptr_6b6d>, unique_ptr_6b6d>;

#[cfg(feature = "unittests")]
pub type __split_buffer_size_layout_2e64 =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<unique_ptr_c1d7>, unique_ptr_c1d7>;

#[cfg(feature = "unittests")]
pub type __split_buffer_size_layout_9b9d =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<unique_ptr_b3bc>, unique_ptr_b3bc>;

#[cfg(feature = "v8")]
pub type __split_buffer_size_layout_c992 =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<unique_ptr_TaskState>, unique_ptr_TaskState>;

#[cfg(feature = "v8")]
pub type __split_buffer_size_layout_309d =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<unique_ptr_CpuProfile>, unique_ptr_CpuProfile>;

#[cfg(feature = "v8")]
pub type __split_buffer_size_layout_9903 =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<unique_ptr_Evacuator>, unique_ptr_Evacuator>;

#[cfg(feature = "v8")]
pub type __split_buffer_size_layout_7091 =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<unique_ptr_HeapSnapshot>, unique_ptr_HeapSnapshot>;

#[cfg(feature = "testing")]
pub type __split_buffer_size_layout_1cef = __Cr___split_buffer_size_layout_1fc79<
    __Cr___split_buffer_03b59<unique_ptr_SetupGlobalTask>,
    unique_ptr_SetupGlobalTask,
>;

#[cfg(feature = "v8")]
pub type __split_buffer_size_layout_1fb6 =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<unique_ptr_Scavenger>, unique_ptr_Scavenger>;

#[cfg(feature = "v8")]
pub type __split_buffer_size_layout_366c =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<unique_ptr_BlockVector>, unique_ptr_BlockVector>;

#[cfg(feature = "v8")]
pub type __split_buffer_size_layout_b18d = __Cr___split_buffer_size_layout_1fc79<
    __Cr___split_buffer_03b59<unique_ptr_TurbofanCompilationJob>,
    unique_ptr_TurbofanCompilationJob,
>;

#[cfg(feature = "v8")]
pub type __split_buffer_size_layout_24d9 =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<unique_ptr_UpdatingItem>, unique_ptr_UpdatingItem>;

#[cfg(feature = "builtins")]
pub type __split_buffer_size_layout_dc73 = __Cr___split_buffer_size_layout_1fc79<
    __Cr___split_buffer_03b59<unique_ptr_CodeAssemblerLabel>,
    unique_ptr_CodeAssemblerLabel,
>;

#[cfg(feature = "debug_helper")]
pub type __split_buffer_size_layout_1534 = __Cr___split_buffer_size_layout_1fc79<
    __Cr___split_buffer_03b59<unique_ptr_ObjectProperty>,
    unique_ptr_ObjectProperty,
>;

#[cfg(feature = "debug_helper")]
pub type __split_buffer_size_layout_ecee = __Cr___split_buffer_size_layout_1fc79<
    __Cr___split_buffer_03b59<unique_ptr_StructProperty>,
    unique_ptr_StructProperty,
>;

#[cfg(feature = "unittests")]
pub type __split_buffer_size_layout_7afe = __Cr___split_buffer_size_layout_1fc79<
    __Cr___split_buffer_03b59<unique_ptr_IsolateAllocatingThread>,
    unique_ptr_IsolateAllocatingThread,
>;

#[cfg(feature = "torque_base")]
pub type __split_buffer_size_layout_6b53 = __Cr___split_buffer_size_layout_1fc79<
    __Cr___split_buffer_03b59<unique_ptr_InstanceTypeTree>,
    unique_ptr_InstanceTypeTree,
>;

#[cfg(feature = "torque_base")]
pub type __split_buffer_size_layout_84d2 = __Cr___split_buffer_size_layout_1fc79<
    __Cr___split_buffer_03b59<unique_ptr_AggregateType>,
    unique_ptr_AggregateType,
>;

#[cfg(feature = "torque_base")]
pub type __split_buffer_size_layout_d7f5 =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<unique_ptr_AstNode>, unique_ptr_AstNode>;

#[cfg(feature = "torque_base")]
pub type __split_buffer_size_layout_0fa1 = __Cr___split_buffer_size_layout_1fc79<
    __Cr___split_buffer_03b59<unique_ptr_Binding_LocalLabel>,
    unique_ptr_Binding_LocalLabel,
>;

#[cfg(feature = "torque_base")]
pub type __split_buffer_size_layout_e019 = __Cr___split_buffer_size_layout_1fc79<
    __Cr___split_buffer_03b59<unique_ptr_Binding_LocalValue>,
    unique_ptr_Binding_LocalValue,
>;

#[cfg(feature = "torque_base")]
pub type __split_buffer_size_layout_a633 = __Cr___split_buffer_size_layout_1fc79<
    __Cr___split_buffer_03b59<unique_ptr_BitFieldStructType>,
    unique_ptr_BitFieldStructType,
>;

#[cfg(feature = "torque_base")]
pub type __split_buffer_size_layout_c04d =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<unique_ptr_Declarable>, unique_ptr_Declarable>;

#[cfg(feature = "torque_base")]
pub type __split_buffer_size_layout_c008 =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<unique_ptr_Namespace>, unique_ptr_Namespace>;

#[cfg(feature = "torque_base")]
pub type __split_buffer_size_layout_ac24 =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<unique_ptr_Rule>, unique_ptr_Rule>;

#[cfg(feature = "torque_base")]
pub type __split_buffer_size_layout_0e43 =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<unique_ptr_Symbol>, unique_ptr_Symbol>;

#[cfg(feature = "torque_base")]
pub type __split_buffer_size_layout_cafb =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<unique_ptr_Type>, unique_ptr_Type>;

#[cfg(feature = "builtins")]
pub type __split_buffer_size_layout_83ff = __Cr___split_buffer_size_layout_1fc79<
    __Cr___split_buffer_03b59<__Cr_unique_ptr_Block_484a5>,
    __Cr_unique_ptr_Block_484a5,
>;

#[cfg(feature = "builtins")]
pub type __split_buffer_size_layout_8604 =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<unique_ptr_Handler>, unique_ptr_Handler>;

#[cfg(feature = "v8")]
pub type __split_buffer_size_layout_c993 =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<unique_ptr_QueueImpl>, unique_ptr_QueueImpl>;

#[cfg(feature = "v8")]
pub type __split_buffer_size_layout_e33e = __Cr___split_buffer_size_layout_1fc79<
    __Cr___split_buffer_03b59<unique_ptr_AsyncCompileJob>,
    unique_ptr_AsyncCompileJob,
>;

#[cfg(feature = "v8")]
pub type __split_buffer_size_layout_2557 = __Cr___split_buffer_size_layout_1fc79<
    __Cr___split_buffer_03b59<unique_ptr_CompilationEventCallback>,
    unique_ptr_CompilationEventCallback,
>;

#[cfg(feature = "v8")]
pub type __split_buffer_size_layout_6951 =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<unique_ptr_StackMemory>, unique_ptr_StackMemory>;

#[cfg(feature = "v8")]
pub type __split_buffer_size_layout_618e =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<unique_ptr_WasmCode>, unique_ptr_WasmCode>;

#[cfg(feature = "tests")]
pub type __split_buffer_size_layout_acf2 = __Cr___split_buffer_size_layout_1fc79<
    __Cr___split_buffer_03b59<unique_ptr_WasmFunctionCompiler>,
    unique_ptr_WasmFunctionCompiler,
>;

#[cfg(feature = "v8")]
pub type __split_buffer_size_layout_8be5 =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<unique_ptr_WorkerThread>, unique_ptr_WorkerThread>;

#[cfg(feature = "v8")]
pub type __split_buffer_size_layout_708d = __Cr___split_buffer_size_layout_1fc79<
    __Cr___split_buffer_03b59<unique_ptr_TraceBufferChunk>,
    unique_ptr_TraceBufferChunk,
>;

#[cfg(feature = "v8")]
pub type __split_buffer_size_layout_8435 = __Cr___split_buffer_size_layout_1fc79<
    __Cr___split_buffer_03b59<unique_ptr_V8DebuggerScript>,
    unique_ptr_V8DebuggerScript,
>;

#[cfg(feature = "v8")]
pub type __split_buffer_size_layout_3238 = __Cr___split_buffer_size_layout_1fc79<
    __Cr___split_buffer_03b59<__Cr_unique_ptr_Inspectable_231ba>,
    __Cr_unique_ptr_Inspectable_231ba,
>;

#[cfg(feature = "v8")]
pub type __split_buffer_size_layout_956d = __Cr___split_buffer_size_layout_1fc79<
    __Cr___split_buffer_03b59<__Cr_unique_ptr_SearchMatch_25ae3>,
    __Cr_unique_ptr_SearchMatch_25ae3,
>;

#[cfg(feature = "v8")]
pub type __split_buffer_size_layout_3e67 = __Cr___split_buffer_size_layout_1fc79<
    __Cr___split_buffer_03b59<unique_ptr_BreakLocation>,
    unique_ptr_BreakLocation,
>;

#[cfg(feature = "v8")]
pub type __split_buffer_size_layout_ce4a = __Cr___split_buffer_size_layout_1fc79<
    __Cr___split_buffer_03b59<__Cr_unique_ptr_CallFrame_bd9ae>,
    __Cr_unique_ptr_CallFrame_bd9ae,
>;

#[cfg(feature = "v8")]
pub type __split_buffer_size_layout_b34e =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<unique_ptr_DebugSymbols>, unique_ptr_DebugSymbols>;

#[cfg(feature = "v8")]
pub type __split_buffer_size_layout_1f4c =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<unique_ptr_Location>, unique_ptr_Location>;

#[cfg(feature = "v8")]
pub type __split_buffer_size_layout_b5d0 = __Cr___split_buffer_size_layout_1fc79<
    __Cr___split_buffer_03b59<unique_ptr_LocationRange>,
    unique_ptr_LocationRange,
>;

#[cfg(feature = "v8")]
pub type __split_buffer_size_layout_fdc1 = __Cr___split_buffer_size_layout_1fc79<
    __Cr___split_buffer_03b59<unique_ptr_ResolvedBreakpoint>,
    unique_ptr_ResolvedBreakpoint,
>;

#[cfg(feature = "v8")]
pub type __split_buffer_size_layout_cd1d =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<unique_ptr_Scope>, unique_ptr_Scope>;

#[cfg(feature = "v8")]
pub type __split_buffer_size_layout_a57d = __Cr___split_buffer_size_layout_1fc79<
    __Cr___split_buffer_03b59<unique_ptr_ScriptPosition>,
    unique_ptr_ScriptPosition,
>;

#[cfg(feature = "v8")]
pub type __split_buffer_size_layout_452b = __Cr___split_buffer_size_layout_1fc79<
    __Cr___split_buffer_03b59<__Cr_unique_ptr_SearchMatch_f5056>,
    __Cr_unique_ptr_SearchMatch_f5056,
>;

#[cfg(feature = "v8")]
pub type __split_buffer_size_layout_0247 = __Cr___split_buffer_size_layout_1fc79<
    __Cr___split_buffer_03b59<unique_ptr_CollectGarbageCallback>,
    unique_ptr_CollectGarbageCallback,
>;

#[cfg(feature = "v8")]
pub type __split_buffer_size_layout_5e40 = __Cr___split_buffer_size_layout_1fc79<
    __Cr___split_buffer_03b59<unique_ptr_SamplingHeapProfileNode>,
    unique_ptr_SamplingHeapProfileNode,
>;

#[cfg(feature = "v8")]
pub type __split_buffer_size_layout_8050 = __Cr___split_buffer_size_layout_1fc79<
    __Cr___split_buffer_03b59<unique_ptr_SamplingHeapProfileSample>,
    unique_ptr_SamplingHeapProfileSample,
>;

#[cfg(feature = "v8")]
pub type __split_buffer_size_layout_1509 = __Cr___split_buffer_size_layout_1fc79<
    __Cr___split_buffer_03b59<unique_ptr_CoverageRange>,
    unique_ptr_CoverageRange,
>;

#[cfg(feature = "v8")]
pub type __split_buffer_size_layout_40af = __Cr___split_buffer_size_layout_1fc79<
    __Cr___split_buffer_03b59<unique_ptr_FunctionCoverage>,
    unique_ptr_FunctionCoverage,
>;

#[cfg(feature = "v8")]
pub type __Cr___split_buffer_size_layout_1e79_01e79 = __Cr___split_buffer_size_layout_1fc79<
    __Cr___split_buffer_03b59<unique_ptr_PositionTickInfo>,
    unique_ptr_PositionTickInfo,
>;

#[cfg(feature = "v8")]
pub type __split_buffer_size_layout_1d4a =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<unique_ptr_ProfileNode>, unique_ptr_ProfileNode>;

#[cfg(feature = "v8")]
pub type __split_buffer_size_layout_7eaf = __Cr___split_buffer_size_layout_1fc79<
    __Cr___split_buffer_03b59<unique_ptr_ScriptCoverage>,
    unique_ptr_ScriptCoverage,
>;

#[cfg(feature = "v8")]
pub type __split_buffer_size_layout_718b =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<unique_ptr_CallArgument>, unique_ptr_CallArgument>;

#[cfg(feature = "v8")]
pub type __split_buffer_size_layout_8d53 = __Cr___split_buffer_size_layout_1fc79<
    __Cr___split_buffer_03b59<__Cr_unique_ptr_CallFrame_2b440>,
    __Cr_unique_ptr_CallFrame_2b440,
>;

#[cfg(feature = "v8")]
pub type __split_buffer_size_layout_e0aa =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<unique_ptr_EntryPreview>, unique_ptr_EntryPreview>;

#[cfg(feature = "v8")]
pub type __split_buffer_size_layout_33f1 = __Cr___split_buffer_size_layout_1fc79<
    __Cr___split_buffer_03b59<unique_ptr_InternalPropertyDescriptor>,
    unique_ptr_InternalPropertyDescriptor,
>;

#[cfg(feature = "v8")]
pub type __split_buffer_size_layout_ab6d = __Cr___split_buffer_size_layout_1fc79<
    __Cr___split_buffer_03b59<unique_ptr_PrivatePropertyDescriptor>,
    unique_ptr_PrivatePropertyDescriptor,
>;

#[cfg(feature = "v8")]
pub type __split_buffer_size_layout_0c6d = __Cr___split_buffer_size_layout_1fc79<
    __Cr___split_buffer_03b59<__Cr_unique_ptr_PropertyDescriptor_dfb65>,
    __Cr_unique_ptr_PropertyDescriptor_dfb65,
>;

#[cfg(feature = "v8")]
pub type __split_buffer_size_layout_f466 = __Cr___split_buffer_size_layout_1fc79<
    __Cr___split_buffer_03b59<unique_ptr_PropertyPreview>,
    unique_ptr_PropertyPreview,
>;

#[cfg(feature = "v8")]
pub type __split_buffer_size_layout_1ecf = __Cr___split_buffer_size_layout_1fc79<
    __Cr___split_buffer_03b59<__Cr_unique_ptr_RemoteObject_46b3c>,
    __Cr_unique_ptr_RemoteObject_46b3c,
>;

#[cfg(feature = "v8")]
pub type __split_buffer_size_layout_3871 = __Cr___split_buffer_size_layout_1fc79<
    __Cr___split_buffer_03b59<__Cr_unique_ptr_Domain_c2cac>,
    __Cr_unique_ptr_Domain_c2cac,
>;

#[cfg(feature = "v8")]
pub type __split_buffer_size_layout_fb77 = __Cr___split_buffer_size_layout_1fc79<
    __Cr___split_buffer_03b59<__Cr_unique_ptr_Domain_886c1>,
    __Cr_unique_ptr_Domain_886c1,
>;

#[cfg(feature = "v8")]
pub type __split_buffer_size_layout_2e8a =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<unique_ptr_Value>, unique_ptr_Value>;

#[cfg(feature = "v8")]
pub type __split_buffer_size_layout_0989 =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<unordered_map_9342>, unordered_map_9342>;

#[cfg(feature = "unittests")]
pub type __split_buffer_size_layout_34b6 = __Cr___split_buffer_size_layout_1fc79<
    __Cr___split_buffer_03b59<variant_i8_ElementOfImplCorpusType>,
    variant_i8_ElementOfImplCorpusType,
>;

#[cfg(feature = "unittests")]
pub type __split_buffer_size_layout_d37c = __Cr___split_buffer_size_layout_1fc79<
    __Cr___split_buffer_03b59<variant_CopyableAny_dc04>,
    variant_CopyableAny_dc04,
>;

#[cfg(feature = "unittests")]
pub type __split_buffer_size_layout_1403 = __Cr___split_buffer_size_layout_1fc79<
    __Cr___split_buffer_03b59<variant_CopyableAny_f486>,
    variant_CopyableAny_f486,
>;

#[cfg(feature = "unittests")]
pub type __split_buffer_size_layout_c4d7 =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<variant_ede0>, variant_ede0>;

#[cfg(feature = "unittests")]
pub type __split_buffer_size_layout_7caa = __Cr___split_buffer_size_layout_1fc79<
    __Cr___split_buffer_03b59<variant_ElementOfImplCorpusType_i32>,
    variant_ElementOfImplCorpusType_i32,
>;

#[cfg(feature = "unittests")]
pub type __split_buffer_size_layout_c930 =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<variant_d3fa>, variant_d3fa>;

#[cfg(feature = "unittests")]
pub type __split_buffer_size_layout_7195 =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<variant_e1d0>, variant_e1d0>;

#[cfg(feature = "unittests")]
pub type __split_buffer_size_layout_a755 = __Cr___split_buffer_size_layout_1fc79<
    __Cr___split_buffer_03b59<variant_ElementOfImplCorpusType_u32>,
    variant_ElementOfImplCorpusType_u32,
>;

#[cfg(feature = "fuzzers")]
pub type __split_buffer_size_layout_5d90 =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<variant_i32_string>, variant_i32_string>;

#[cfg(feature = "unittests")]
pub type __split_buffer_size_layout_803b =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<variant_09ab>, variant_09ab>;

#[cfg(feature = "unittests")]
pub type __split_buffer_size_layout_1e9b =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<variant_00fe>, variant_00fe>;

#[cfg(feature = "unittests")]
pub type __split_buffer_size_layout_6c02 =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<variant_37e9>, variant_37e9>;

#[cfg(feature = "unittests")]
pub type __split_buffer_size_layout_3b58 =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<variant_1f78>, variant_1f78>;

#[cfg(feature = "v8")]
pub type __split_buffer_size_layout_0bd5 = __Cr___split_buffer_size_layout_1fc79<
    __Cr___split_buffer_03b59<variant_HistogramUpdate_4b84>,
    variant_HistogramUpdate_4b84,
>;

#[cfg(feature = "unittests")]
pub type __split_buffer_size_layout_a66b = __Cr___split_buffer_size_layout_1fc79<
    __Cr___split_buffer_03b59<variant_ExitCodeT_SignalT>,
    variant_ExitCodeT_SignalT,
>;

#[cfg(feature = "testing")]
pub type __split_buffer_size_layout_6d6d = __Cr___split_buffer_size_layout_1fc79<
    __Cr___split_buffer_03b59<variant_WasmValue_PrintSymbol>,
    variant_WasmValue_PrintSymbol,
>;

#[cfg(feature = "unittests")]
pub type __split_buffer_size_layout_845b =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<__Cr_vector_Edge_d92ad>, __Cr_vector_Edge_d92ad>;

pub type __split_buffer_size_layout_2541 =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<vector_i32>, vector_i32>;

pub type __split_buffer_size_layout_a31b =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<vector_isize>, vector_isize>;

#[cfg(feature = "redline")]
pub type __split_buffer_size_layout_7b72 = __Cr___split_buffer_size_layout_1fc79<
    __Cr___split_buffer_03b59<__Cr_vector_Expression_ptr_1a37f>,
    __Cr_vector_Expression_ptr_1a37f,
>;

#[cfg(feature = "redline")]
pub type __Cr___split_buffer_size_layout_114d_bb091e2fb8ca114d = __Cr___split_buffer_size_layout_1fc79<
    __Cr___split_buffer_03b59<*mut __Cr_vector_Statement_ptr_35b77>,
    *mut __Cr_vector_Statement_ptr_35b77,
>;

#[cfg(feature = "redline")]
pub type __split_buffer_size_layout_5900 = __Cr___split_buffer_size_layout_1fc79<
    __Cr___split_buffer_03b59<__Cr_vector_Statement_ptr_35b77>,
    __Cr_vector_Statement_ptr_35b77,
>;

pub type __split_buffer_size_layout_b95a =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<vector_string>, vector_string>;

pub type __split_buffer_size_layout_1e8c =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<vector_JsType>, vector_JsType>;

pub type __split_buffer_size_layout_41bc = __Cr___split_buffer_size_layout_1fc79<
    __Cr___split_buffer_03b59<vector_ElementOfImplCorpusType>,
    vector_ElementOfImplCorpusType,
>;

pub type __split_buffer_size_layout_affa =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<vector_u16>, vector_u16>;

#[cfg(feature = "v8")]
pub type __split_buffer_size_layout_dae2 =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<vector_Part>, vector_Part>;

#[cfg(feature = "torque_base")]
pub type __split_buffer_size_layout_93f9 =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<vector_Declaration_ptr>, vector_Declaration_ptr>;

#[cfg(feature = "v8")]
pub type __split_buffer_size_layout_f910 =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<vector_ValueType>, vector_ValueType>;

#[cfg(feature = "v8")]
pub type __split_buffer_size_layout_5b47 =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<weak_ptr<NativeModule>>, weak_ptr<NativeModule>>;

#[cfg(feature = "testing")]
pub type __split_buffer_size_layout_7588 =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<*mut Environment>, *mut Environment>;

#[cfg(feature = "unittests")]
pub type __split_buffer_size_layout_18e9 =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<Matcher_i32_ref>, Matcher_i32_ref>;

#[cfg(feature = "unittests")]
pub type __split_buffer_size_layout_f398 =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<Matcher_f37d>, Matcher_f37d>;

#[cfg(feature = "unittests")]
pub type __split_buffer_size_layout_6846 =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<Matcher_string_ref>, Matcher_string_ref>;

#[cfg(feature = "unittests")]
pub type __split_buffer_size_layout_3f8c =
    __Cr___split_buffer_size_layout_1fc79<__split_buffer_Matcher_u8_ref_4f84, Matcher<*const u8, u8>>;

#[cfg(feature = "unittests")]
pub type __split_buffer_size_layout_d05d =
    __Cr___split_buffer_size_layout_1fc79<__split_buffer_Matcher_u32_ref_1a64, Matcher<*const u32, u32>>;

#[cfg(feature = "unittests")]
pub type __split_buffer_size_layout_4445 =
    __Cr___split_buffer_size_layout_1fc79<__split_buffer_Matcher_u16_ref_0fb9, Matcher<*const u16, u16>>;

#[cfg(feature = "unittests")]
pub type __split_buffer_size_layout_ebae = __Cr___split_buffer_size_layout_1fc79<
    __Cr___split_buffer_03b59<Matcher_TryAbortResult_ref>,
    Matcher_TryAbortResult_ref,
>;

#[cfg(feature = "unittests")]
pub type __split_buffer_size_layout_ae08 =
    __Cr___split_buffer_size_layout_1fc79<__split_buffer_fe6c, Matcher<*const *mut BasicBlock, *mut BasicBlock>>;

#[cfg(feature = "unittests")]
pub type __split_buffer_size_layout_39e2 = __Cr___split_buffer_size_layout_1fc79<
    __Cr___split_buffer_03b59<Matcher<*mut crate::src::compiler::node::Node>>,
    Matcher<*mut crate::src::compiler::node::Node>,
>;

#[cfg(feature = "unittests")]
pub type __split_buffer_size_layout_64df = __Cr___split_buffer_size_layout_1fc79<
    __split_buffer_b19e,
    Matcher<*const *mut crate::src::compiler::node::Node, *mut crate::src::compiler::node::Node>,
>;

#[cfg(feature = "testing")]
pub type __split_buffer_size_layout_8acc =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<*mut TestEventListener>, *mut TestEventListener>;

#[cfg(feature = "testing")]
pub type __split_buffer_size_layout_7e8f =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<*mut TestInfo>, *mut TestInfo>;

#[cfg(feature = "testing")]
pub type __split_buffer_size_layout_b65a =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<TestPartResult>, TestPartResult>;

#[cfg(feature = "testing")]
pub type __split_buffer_size_layout_8155 =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<TestProperty>, TestProperty>;

#[cfg(feature = "testing")]
pub type __split_buffer_size_layout_21e4 =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<*mut TestSuite>, *mut TestSuite>;

#[cfg(feature = "testing")]
pub type __split_buffer_size_layout_ac8c =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<*mut ExpectationBase>, *mut ExpectationBase>;

#[cfg(feature = "unittests")]
pub type __split_buffer_size_layout_8f31 = __Cr___split_buffer_size_layout_1fc79<
    __split_buffer_2248,
    ParameterizedTestSuiteInfo_InstantiationInfo<RandomNumberGeneratorTest, i32>,
>;

#[cfg(feature = "unittests")]
pub type __split_buffer_size_layout_34f6 = __Cr___split_buffer_size_layout_1fc79<
    __split_buffer_e32f,
    ParameterizedTestSuiteInfo_InstantiationInfo<BytecodeVerifierForbiddenRuntimeFunctionTest, Runtime_FunctionId>,
>;

#[cfg(feature = "unittests")]
pub type __split_buffer_size_layout_13b9 = __Cr___split_buffer_size_layout_1fc79<
    __split_buffer_4126,
    ParameterizedTestSuiteInfo_InstantiationInfo<ExperimentalFlagImplicationTest, FlagAndName>,
>;

#[cfg(feature = "unittests")]
pub type __split_buffer_size_layout_4d4d = __Cr___split_buffer_size_layout_1fc79<
    __split_buffer_1124,
    ParameterizedTestSuiteInfo_InstantiationInfo<MicrotaskQueueTest, MicrotaskQueueTestConfig>,
>;

#[cfg(feature = "unittests")]
pub type __split_buffer_size_layout_4c3e = __Cr___split_buffer_size_layout_1fc79<
    __split_buffer_9465,
    ParameterizedTestSuiteInfo_InstantiationInfo<SlotConstraintTest, tuple_ParameterType_i32>,
>;

#[cfg(feature = "unittests")]
pub type __split_buffer_size_layout_b1c4 = __Cr___split_buffer_size_layout_1fc79<
    __split_buffer_19a6,
    ParameterizedTestSuiteInfo_InstantiationInfo<CommonSharedOperatorTest, SharedOperator>,
>;

#[cfg(feature = "unittests")]
pub type __split_buffer_size_layout_c64e = __Cr___split_buffer_size_layout_1fc79<
    __split_buffer_542d,
    ParameterizedTestSuiteInfo_InstantiationInfo<
        JSSharedOperatorTest,
        crate::test_::unittests::compiler::js_operator_unittest::SharedOperator,
    >,
>;

#[cfg(feature = "unittests")]
pub type __split_buffer_size_layout_73b8 = __Cr___split_buffer_size_layout_1fc79<
    __split_buffer_3f36,
    ParameterizedTestSuiteInfo_InstantiationInfo<MachineLoadOperatorTest, tuple_ce01>,
>;

#[cfg(feature = "unittests")]
pub type __split_buffer_size_layout_cf52 = __Cr___split_buffer_size_layout_1fc79<
    __split_buffer_58e8,
    ParameterizedTestSuiteInfo_InstantiationInfo<MachineStoreOperatorTest, tuple_d5eb>,
>;

#[cfg(feature = "unittests")]
pub type __split_buffer_size_layout_f528 = __Cr___split_buffer_size_layout_1fc79<
    __split_buffer_9666,
    ParameterizedTestSuiteInfo_InstantiationInfo<SimplifiedElementAccessOperatorTest, ElementAccess>,
>;

#[cfg(feature = "unittests")]
pub type __split_buffer_size_layout_bb33 = __Cr___split_buffer_size_layout_1fc79<
    __split_buffer_320a,
    ParameterizedTestSuiteInfo_InstantiationInfo<SimplifiedPureOperatorTest, PureOperator>,
>;

#[cfg(feature = "unittests")]
pub type __split_buffer_size_layout_47ef = __Cr___split_buffer_size_layout_1fc79<
    __split_buffer_45cf,
    ParameterizedTestSuiteInfo_InstantiationInfo<LoopUnrollingAnalyzerSmallLoopTest, BoundedLoop>,
>;

#[cfg(feature = "unittests")]
pub type __split_buffer_size_layout_b13b = __Cr___split_buffer_size_layout_1fc79<
    __split_buffer_4169,
    ParameterizedTestSuiteInfo_InstantiationInfo<LoopUnrollingAnalyzerPartialUnrollTest, BoundedPartialLoop>,
>;

#[cfg(feature = "unittests")]
pub type __split_buffer_size_layout_0ab5 = __Cr___split_buffer_size_layout_1fc79<
    __split_buffer_ba90,
    ParameterizedTestSuiteInfo_InstantiationInfo<TurboshaftInstructionSelectorTestWithParam_MachineType, MachineType>,
>;

#[cfg(feature = "unittests")]
pub type __split_buffer_size_layout_9c37 = __Cr___split_buffer_size_layout_1fc79<
    __split_buffer_7ca7,
    ParameterizedTestSuiteInfo_InstantiationInfo<
        TurboshaftInstructionSelectorChangeUint32ToUint64Test,
        BinaryOperation,
    >,
>;

#[cfg(feature = "unittests")]
pub type __split_buffer_size_layout_8cc6 = __Cr___split_buffer_size_layout_1fc79<
    __split_buffer_46fb,
    ParameterizedTestSuiteInfo_InstantiationInfo<
        TurboshaftInstructionSelectorChangeInt32ToInt64Test,
        LoadWithToInt64Extension,
    >,
>;

#[cfg(feature = "unittests")]
pub type __split_buffer_size_layout_8e87 = __Cr___split_buffer_size_layout_1fc79<
    __split_buffer_08cd,
    ParameterizedTestSuiteInfo_InstantiationInfo<
        TurboshaftInstructionSelectorElidedChangeUint32ToUint64Test,
        MachInst2,
    >,
>;

#[cfg(feature = "unittests")]
pub type __split_buffer_size_layout_7cc1 = __Cr___split_buffer_size_layout_1fc79<
    __split_buffer_932d,
    ParameterizedTestSuiteInfo_InstantiationInfo<TurboshaftInstructionSelectorMemoryAccessTest, MemoryAccess>,
>;

#[cfg(feature = "unittests")]
pub type __split_buffer_size_layout_2c12 = __Cr___split_buffer_size_layout_1fc79<
    __split_buffer_005b,
    ParameterizedTestSuiteInfo_InstantiationInfo<TurboshaftInstructionSelectorAddSub128Test, AddOrSub128>,
>;

#[cfg(feature = "unittests")]
pub type __split_buffer_size_layout_06b4 = __Cr___split_buffer_size_layout_1fc79<
    __split_buffer_7d6a,
    ParameterizedTestSuiteInfo_InstantiationInfo<TurboshaftInstructionSelectorSIMDArchShuffleTest, ArchShuffle>,
>;

#[cfg(feature = "unittests")]
pub type __split_buffer_size_layout_5f03 = __Cr___split_buffer_size_layout_1fc79<
    __split_buffer_6496,
    ParameterizedTestSuiteInfo_InstantiationInfo<TurboshaftInstructionSelectorBranchIfOverflowTest, OverflowBinopOp>,
>;

#[cfg(feature = "unittests")]
pub type __split_buffer_size_layout_5d84 = __Cr___split_buffer_size_layout_1fc79<
    __split_buffer_2fc5,
    ParameterizedTestSuiteInfo_InstantiationInfo<
        TurboshaftInstructionSelectorSIMDShuffleWithZeroInputTest,
        ShuffleWithZeroInput,
    >,
>;

#[cfg(feature = "unittests")]
pub type __split_buffer_size_layout_bfb9 = __Cr___split_buffer_size_layout_1fc79<
    __split_buffer_451a,
    ParameterizedTestSuiteInfo_InstantiationInfo<
        TurboshaftInstructionSelectorSIMDSwizzleConstantTest,
        SwizzleConstants,
    >,
>;

#[cfg(feature = "unittests")]
pub type __split_buffer_size_layout_6a2a = __Cr___split_buffer_size_layout_1fc79<
    __split_buffer_05e1,
    ParameterizedTestSuiteInfo_InstantiationInfo<BytecodeGeneratorTest, path>,
>;

#[cfg(feature = "unittests")]
pub type __split_buffer_size_layout_75c8 = __Cr___split_buffer_size_layout_1fc79<
    __split_buffer_fc3a,
    ParameterizedTestSuiteInfo_InstantiationInfo<SourcePositionTest, tuple_i32_TestCaseData>,
>;

#[cfg(feature = "unittests")]
pub type __split_buffer_size_layout_c917 = __Cr___split_buffer_size_layout_1fc79<
    __split_buffer_09b4,
    ParameterizedTestSuiteInfo_InstantiationInfo<FunctionBodyDecoderTestAtomicInvalid, tuple_ValueType_bool_SharedFlag>,
>;

#[cfg(feature = "unittests")]
pub type __split_buffer_size_layout_0f54 = __Cr___split_buffer_size_layout_1fc79<
    __split_buffer_2795,
    ParameterizedTestSuiteInfo_InstantiationInfo<
        FunctionBodyDecoderTestAtomicInvalidPacked,
        tuple_ValueType_SharedFlag,
    >,
>;

#[cfg(feature = "unittests")]
pub type __split_buffer_size_layout_e420 = __Cr___split_buffer_size_layout_1fc79<
    __split_buffer_48a6,
    ParameterizedTestSuiteInfo_InstantiationInfo<
        FunctionBodyDecoderTestAtomicRMWInvalid,
        tuple_ValueType_bool_SharedFlag,
    >,
>;

#[cfg(feature = "unittests")]
pub type __split_buffer_size_layout_0ed5 = __Cr___split_buffer_size_layout_1fc79<
    __split_buffer_bccc,
    ParameterizedTestSuiteInfo_InstantiationInfo<FunctionBodyDecoderTestOnBothMemoryTypes, AddressType>,
>;

#[cfg(feature = "unittests")]
pub type __split_buffer_size_layout_ba60 = __Cr___split_buffer_size_layout_1fc79<
    __split_buffer_96a5,
    ParameterizedTestSuiteInfo_InstantiationInfo<FunctionBodyDecoderTestTable64, AddressType>,
>;

#[cfg(feature = "unittests")]
pub type __split_buffer_size_layout_6452 = __Cr___split_buffer_size_layout_1fc79<
    __split_buffer_511d,
    ParameterizedTestSuiteInfo_InstantiationInfo<ParameterizedMemoryProtectionTestWithSignalHandling, tuple_bool_bool>,
>;

#[cfg(feature = "unittests")]
pub type __split_buffer_size_layout_772c = __Cr___split_buffer_size_layout_1fc79<
    __split_buffer_2a21,
    ParameterizedTestSuiteInfo_InstantiationInfo<TrapHandlerTest, TrapHandlerStyle>,
>;

#[cfg(feature = "unittests")]
pub type __split_buffer_size_layout_6091 = __Cr___split_buffer_size_layout_1fc79<
    __split_buffer_079c,
    ParameterizedTestSuiteInfo_InstantiationInfo<WasmUseCounterTest, CompileType>,
>;

#[cfg(feature = "unittests")]
pub type __split_buffer_size_layout_f829 = __Cr___split_buffer_size_layout_1fc79<
    __Cr___split_buffer_03b59<*mut ParameterizedTestSuiteInfoBase>,
    *mut ParameterizedTestSuiteInfoBase,
>;

#[cfg(feature = "testing")]
pub type __split_buffer_size_layout_d2d1 =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<TraceInfo>, TraceInfo>;

pub type __split_buffer_size_layout_fbce = __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<u32>, u32>;

pub type __split_buffer_size_layout_c2fc =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<*mut usize>, *mut usize>;

#[cfg(feature = "unittests")]
pub type __split_buffer_size_layout_1395 =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<DriverActionSpec>, DriverActionSpec>;

#[cfg(feature = "unittests")]
pub type __split_buffer_size_layout_7dc2 =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<EdgeSpec>, EdgeSpec>;

#[cfg(feature = "unittests")]
pub type __split_buffer_size_layout_745d =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<SourceModuleSpec>, SourceModuleSpec>;

#[cfg(feature = "unittests")]
pub type __split_buffer_size_layout_1bad =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<StmtSpec>, StmtSpec>;

#[cfg(feature = "v8")]
pub type __split_buffer_size_layout_a513 = __Cr___split_buffer_size_layout_1fc79<
    __Cr___split_buffer_03b59<AllocationProfile_Allocation>,
    AllocationProfile_Allocation,
>;

#[cfg(feature = "v8")]
pub type __split_buffer_size_layout_c29b = __Cr___split_buffer_size_layout_1fc79<
    __Cr___split_buffer_03b59<*mut AllocationProfile_Node>,
    *mut AllocationProfile_Node,
>;

#[cfg(feature = "v8")]
pub type __split_buffer_size_layout_c5f1 = __Cr___split_buffer_size_layout_1fc79<
    __Cr___split_buffer_03b59<AllocationProfile_Sample>,
    AllocationProfile_Sample,
>;

#[cfg(feature = "shell")]
pub type __split_buffer_size_layout_a3cf =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<BundlePart>, BundlePart>;

#[cfg(feature = "v8")]
pub type __split_buffer_size_layout_f651 =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<CompiledWasmModule>, CompiledWasmModule>;

#[cfg(feature = "v8")]
pub type __split_buffer_size_layout_b1c7 =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<CpuProfileDeoptFrame>, CpuProfileDeoptFrame>;

#[cfg(feature = "v8")]
pub type __split_buffer_size_layout_2e5a =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<CpuProfileDeoptInfo>, CpuProfileDeoptInfo>;

#[cfg(feature = "v8")]
pub type __split_buffer_size_layout_86cf =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<Global<ArrayBuffer>>, Global<ArrayBuffer>>;

#[cfg(feature = "testing")]
pub type __split_buffer_size_layout_f5c7 =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<Global<Context>>, Global<Context>>;

#[cfg(feature = "unittests")]
pub type __split_buffer_size_layout_6a87 =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<Global<Module>>, Global<Module>>;

#[cfg(feature = "v8")]
pub type __split_buffer_size_layout_f782 =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<Global<Object>>, Global<Object>>;

#[cfg(feature = "shell")]
pub type __split_buffer_size_layout_4337 = __Cr___split_buffer_size_layout_1fc79<
    __Cr___split_buffer_03b59<Global<SharedArrayBuffer>>,
    Global<SharedArrayBuffer>,
>;

#[cfg(feature = "v8")]
pub type __split_buffer_size_layout_cc61 =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<Global<String_>>, Global<String_>>;

#[cfg(feature = "shell")]
pub type __split_buffer_size_layout_6982 = __Cr___split_buffer_size_layout_1fc79<
    __Cr___split_buffer_03b59<Global<WasmModuleObject>>,
    Global<WasmModuleObject>,
>;

#[cfg(feature = "v8")]
pub type __split_buffer_size_layout_bdee =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<Global<Script>>, Global<Script>>;

#[cfg(feature = "v8")]
pub type __split_buffer_size_layout_3820 =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<HeapStatsUpdate>, HeapStatsUpdate>;

#[cfg(feature = "unittests")]
pub type __split_buffer_size_layout_c105 =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<*mut Isolate>, *mut Isolate>;

#[cfg(feature = "v8")]
pub type __Cr___split_buffer_size_layout_bd5b_1bd5b = __Cr___split_buffer_size_layout_1fc79<
    __Cr___split_buffer_03b59<JitCodeEvent_line_info_t>,
    JitCodeEvent_line_info_t,
>;

#[cfg(feature = "unittests")]
pub type __split_buffer_size_layout_3d37 =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<Local<String_>>, Local<String_>>;

#[cfg(feature = "v8")]
pub type __split_buffer_size_layout_2a17 = __Cr___split_buffer_size_layout_1fc79<
    __Cr___split_buffer_03b59<Local<crate::include::v8_value::Value>>,
    Local<crate::include::v8_value::Value>,
>;

#[cfg(feature = "v8")]
pub type __split_buffer_size_layout_0ff1 =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<MemoryRange>, MemoryRange>;

#[cfg(feature = "shell")]
pub type __split_buffer_size_layout_d764 =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<Realm>, Realm>;

#[cfg(feature = "v8")]
pub type __split_buffer_size_layout_ed68 = __Cr___split_buffer_size_layout_1fc79<
    __Cr___split_buffer_03b59<ScriptCompiler_FlexibleExternalSourceStream_Chunk>,
    ScriptCompiler_FlexibleExternalSourceStream_Chunk,
>;

#[cfg(feature = "v8")]
pub type __split_buffer_size_layout_b987 =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<StartupData>, StartupData>;

#[cfg(feature = "unittests")]
pub type __split_buffer_size_layout_a065 =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<TracedReference<Object>>, TracedReference<Object>>;

pub type __split_buffer_size_layout_dbde =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<AddressRegion>, AddressRegion>;

#[cfg(feature = "v8")]
pub type __split_buffer_size_layout_5f93 =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<DiscriminatedUnion_f0d8>, DiscriminatedUnion_f0d8>;

pub type __Cr___split_buffer_size_layout_1e79_b1e79 =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<MemoryRegion>, MemoryRegion>;

pub type __split_buffer_size_layout_4cbd =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<OS_SharedLibraryAddress>, OS_SharedLibraryAddress>;

#[cfg(feature = "v8")]
pub type __split_buffer_size_layout_088a = __Cr___split_buffer_size_layout_1fc79<
    __split_buffer_JSDispatchHandle_885b,
    StrongAlias<JSDispatchHandleAliasTag, u32>,
>;

#[cfg(feature = "v8")]
pub type __split_buffer_size_layout_9a64 =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<UniqueArray<i8>>, UniqueArray<i8>>;

#[cfg(feature = "v8")]
pub type __split_buffer_size_layout_c381 =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<base_Vector_d161b<i8>>, base_Vector_d161b<i8>>;

#[cfg(feature = "v8")]
pub type __split_buffer_size_layout_7626 =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<BreakLocation>, BreakLocation>;

#[cfg(feature = "unittests")]
pub type __split_buffer_size_layout_7d25 =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<Location>, Location>;

#[cfg(feature = "v8")]
pub type __split_buffer_size_layout_fa8f =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<WasmScript_DebugSymbols>, WasmScript_DebugSymbols>;

#[cfg(feature = "debug_helper")]
pub type __split_buffer_size_layout_d70c =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<*mut ObjectProperty>, *mut ObjectProperty>;

#[cfg(feature = "debug_helper")]
pub type __split_buffer_size_layout_2839 =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<*mut StructProperty>, *mut StructProperty>;

#[cfg(feature = "unittests")]
pub type __split_buffer_size_layout_69d1 = __Cr___split_buffer_size_layout_1fc79<
    __Cr___split_buffer_03b59<InnerPointerResolutionTest_ObjectRequest>,
    InnerPointerResolutionTest_ObjectRequest,
>;

#[cfg(feature = "v8")]
pub type __split_buffer_size_layout_9579 =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<*mut ParallelItem>, *mut ParallelItem>;

#[cfg(feature = "v8")]
pub type __Cr___split_buffer_size_layout_bd5b_0bd5b =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<Part>, Part>;

#[cfg(feature = "v8")]
pub type __split_buffer_size_layout_4d16 =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<PatternData>, PatternData>;

#[cfg(feature = "v8")]
pub type __split_buffer_size_layout_a7ff =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<PatternItem>, PatternItem>;

#[cfg(feature = "v8")]
pub type __split_buffer_size_layout_2bdd = __Cr___split_buffer_size_layout_1fc79<
    __Cr___split_buffer_03b59<SharedFunctionInfoAndCount>,
    SharedFunctionInfoAndCount,
>;

#[cfg(feature = "unittests")]
pub type __split_buffer_size_layout_7362 =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<SnapshotScopeId>, SnapshotScopeId>;

#[cfg(feature = "unittests")]
pub type __split_buffer_size_layout_2dcd = __Cr___split_buffer_size_layout_1fc79<
    __Cr___split_buffer_03b59<*mut SnapshotSourceScopeData>,
    *mut SnapshotSourceScopeData,
>;

#[cfg(feature = "unittests")]
pub type __split_buffer_size_layout_bdf2 =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<SnapshotSourceScopeData>, SnapshotSourceScopeData>;

#[cfg(feature = "unittests")]
pub type __split_buffer_size_layout_4754 = __Cr___split_buffer_size_layout_1fc79<
    __Cr___split_buffer_03b59<*mut TracedReferenceWrapper>,
    *mut TracedReferenceWrapper,
>;

#[cfg(feature = "unittests")]
pub type __split_buffer_size_layout_6d1e =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<VariableDefinition>, VariableDefinition>;

#[cfg(feature = "v8")]
pub type __split_buffer_size_layout_6043 = __Cr___split_buffer_size_layout_1fc79<
    __Cr___split_buffer_03b59<AllocationCounter_AllocationObserverCounter>,
    AllocationCounter_AllocationObserverCounter,
>;

#[cfg(feature = "v8")]
pub type __split_buffer_size_layout_5f41 = __Cr___split_buffer_size_layout_1fc79<
    __Cr___split_buffer_03b59<*mut AllocationTraceNode>,
    *mut AllocationTraceNode,
>;

#[cfg(feature = "v8")]
pub type __split_buffer_size_layout_184a = __Cr___split_buffer_size_layout_1fc79<
    __Cr___split_buffer_03b59<*mut AllocationTracker_FunctionInfo>,
    *mut AllocationTracker_FunctionInfo,
>;

#[cfg(feature = "v8")]
pub type __split_buffer_size_layout_2e63 = __Cr___split_buffer_size_layout_1fc79<
    __Cr___split_buffer_03b59<BackgroundMergeTask_NewCompiledDataForCachedSfi>,
    BackgroundMergeTask_NewCompiledDataForCachedSfi,
>;

#[cfg(feature = "v8")]
pub type __split_buffer_size_layout_6886 = __Cr___split_buffer_size_layout_1fc79<
    __Cr___split_buffer_03b59<crate::src::debug::debug::BreakLocation>,
    crate::src::debug::debug::BreakLocation,
>;

#[cfg(feature = "v8")]
pub type __split_buffer_size_layout_0d88 = __Cr___split_buffer_size_layout_1fc79<
    __Cr___split_buffer_03b59<BuiltinsSorter_BuiltinDensitySlot>,
    BuiltinsSorter_BuiltinDensitySlot,
>;

#[cfg(feature = "v8")]
pub type __split_buffer_size_layout_61ab =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<ChunkedStream_Chunk<u8>>, ChunkedStream_Chunk<u8>>;

#[cfg(feature = "v8")]
pub type __split_buffer_size_layout_c320 = __Cr___split_buffer_size_layout_1fc79<
    __Cr___split_buffer_03b59<ChunkedStream_Chunk<u16>>,
    ChunkedStream_Chunk<u16>,
>;

#[cfg(feature = "v8")]
pub type __Cr___split_buffer_size_layout_2422_99c780a8f9142422 =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<*mut Cluster>, *mut Cluster>;

#[cfg(feature = "v8")]
pub type __split_buffer_size_layout_afac =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<CodeCommentEntry>, CodeCommentEntry>;

#[cfg(feature = "v8")]
pub type __split_buffer_size_layout_a1cf =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<*mut CodeEntry>, *mut CodeEntry>;

#[cfg(feature = "v8")]
pub type __split_buffer_size_layout_6c28 =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<CodeEntryAndPosition>, CodeEntryAndPosition>;

#[cfg(feature = "tests")]
pub type __split_buffer_size_layout_7621 =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<Collector_Chunk<i8>>, Collector_Chunk<i8>>;

#[cfg(feature = "unittests")]
pub type __split_buffer_size_layout_d4ec =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<Collector_Chunk<i32>>, Collector_Chunk<i32>>;

#[cfg(feature = "v8")]
pub type __split_buffer_size_layout_809e =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<ContextWorklistPair>, ContextWorklistPair>;

#[cfg(feature = "v8")]
pub type __split_buffer_size_layout_794f =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<CoverageBlock>, CoverageBlock>;

#[cfg(feature = "v8")]
pub type __split_buffer_size_layout_1c9b =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<CoverageFunction>, CoverageFunction>;

#[cfg(feature = "v8")]
pub type __split_buffer_size_layout_9810 =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<CoverageScript>, CoverageScript>;

#[cfg(feature = "v8")]
pub type __split_buffer_size_layout_3e7f = __Cr___split_buffer_size_layout_1fc79<
    __Cr___split_buffer_03b59<DebugEvaluate_ContextBuilder_ContextChainElement>,
    DebugEvaluate_ContextBuilder_ContextChainElement,
>;

#[cfg(feature = "v8")]
pub type __split_buffer_size_layout_a6a0 = __Cr___split_buffer_size_layout_1fc79<
    __Cr___split_buffer_03b59<DeferredFinalizationJobData>,
    DeferredFinalizationJobData,
>;

#[cfg(feature = "v8")]
pub type __split_buffer_size_layout_27b2 = __Cr___split_buffer_size_layout_1fc79<
    __Cr___split_buffer_03b59<Deoptimizer_ValueToMaterialize>,
    Deoptimizer_ValueToMaterialize,
>;

#[cfg(feature = "v8")]
pub type __split_buffer_size_layout_2cb7 = __Cr___split_buffer_size_layout_1fc79<
    __Cr___split_buffer_03b59<Deserializer_UnresolvedForwardRef<crate::src::execution::isolate::Isolate>>,
    Deserializer_UnresolvedForwardRef<crate::src::execution::isolate::Isolate>,
>;

#[cfg(feature = "v8")]
pub type __Cr___split_buffer_size_layout_114d_262739bba0ea114d = __Cr___split_buffer_size_layout_1fc79<
    __Cr___split_buffer_03b59<Deserializer_UnresolvedForwardRef<LocalIsolate>>,
    Deserializer_UnresolvedForwardRef<LocalIsolate>,
>;

#[cfg(feature = "v8")]
pub type __split_buffer_size_layout_7f4f = __Cr___split_buffer_size_layout_1fc79<
    __Cr___split_buffer_03b59<DirectHandleUnchecked<AccessorInfo>>,
    DirectHandleUnchecked<AccessorInfo>,
>;

#[cfg(feature = "v8")]
pub type __split_buffer_size_layout_ce0b = __Cr___split_buffer_size_layout_1fc79<
    __Cr___split_buffer_03b59<DirectHandleUnchecked<AccessorPair>>,
    DirectHandleUnchecked<AccessorPair>,
>;

#[cfg(feature = "v8")]
pub type __split_buffer_size_layout_ecd5 = __Cr___split_buffer_size_layout_1fc79<
    __Cr___split_buffer_03b59<DirectHandleUnchecked<BigInt>>,
    DirectHandleUnchecked<BigInt>,
>;

#[cfg(feature = "v8")]
pub type __split_buffer_size_layout_6b17 = __Cr___split_buffer_size_layout_1fc79<
    __Cr___split_buffer_03b59<DirectHandleUnchecked<ExposedTrustedObject>>,
    DirectHandleUnchecked<ExposedTrustedObject>,
>;

#[cfg(feature = "v8")]
pub type __split_buffer_size_layout_049a = __Cr___split_buffer_size_layout_1fc79<
    __Cr___split_buffer_03b59<DirectHandleUnchecked<FeedbackCell>>,
    DirectHandleUnchecked<FeedbackCell>,
>;

#[cfg(feature = "v8")]
pub type __split_buffer_size_layout_98b1 = __Cr___split_buffer_size_layout_1fc79<
    __Cr___split_buffer_03b59<DirectHandleUnchecked<FeedbackVector>>,
    DirectHandleUnchecked<FeedbackVector>,
>;

#[cfg(feature = "cctest")]
pub type __split_buffer_size_layout_0711 = __Cr___split_buffer_size_layout_1fc79<
    __Cr___split_buffer_03b59<DirectHandleUnchecked<FixedArray>>,
    DirectHandleUnchecked<FixedArray>,
>;

#[cfg(feature = "v8")]
pub type __split_buffer_size_layout_93fb = __Cr___split_buffer_size_layout_1fc79<
    __Cr___split_buffer_03b59<DirectHandleUnchecked<FunctionTemplateInfo>>,
    DirectHandleUnchecked<FunctionTemplateInfo>,
>;

#[cfg(feature = "unittests")]
pub type __split_buffer_size_layout_738f = __Cr___split_buffer_size_layout_1fc79<
    __Cr___split_buffer_03b59<DirectHandleUnchecked<HeapNumber>>,
    DirectHandleUnchecked<HeapNumber>,
>;

#[cfg(feature = "v8")]
pub type __split_buffer_size_layout_a93f = __Cr___split_buffer_size_layout_1fc79<
    __Cr___split_buffer_03b59<DirectHandleUnchecked<HeapObject>>,
    DirectHandleUnchecked<HeapObject>,
>;

#[cfg(feature = "v8")]
pub type __split_buffer_size_layout_12a3 = __Cr___split_buffer_size_layout_1fc79<
    __Cr___split_buffer_03b59<DirectHandleUnchecked<InstructionStream>>,
    DirectHandleUnchecked<InstructionStream>,
>;

#[cfg(feature = "v8")]
pub type __split_buffer_size_layout_f4b5 = __Cr___split_buffer_size_layout_1fc79<
    __Cr___split_buffer_03b59<DirectHandleUnchecked<InterceptorInfo>>,
    DirectHandleUnchecked<InterceptorInfo>,
>;

#[cfg(feature = "v8")]
pub type __split_buffer_size_layout_d3e8 = __Cr___split_buffer_size_layout_1fc79<
    __Cr___split_buffer_03b59<DirectHandleUnchecked<InternalizedString>>,
    DirectHandleUnchecked<InternalizedString>,
>;

#[cfg(feature = "tests")]
pub type __split_buffer_size_layout_be50 = __Cr___split_buffer_size_layout_1fc79<
    __Cr___split_buffer_03b59<DirectHandleUnchecked<JSFunction>>,
    DirectHandleUnchecked<JSFunction>,
>;

#[cfg(feature = "v8")]
pub type __split_buffer_size_layout_64cb = __Cr___split_buffer_size_layout_1fc79<
    __Cr___split_buffer_03b59<DirectHandleUnchecked<JSMessageObject>>,
    DirectHandleUnchecked<JSMessageObject>,
>;

#[cfg(feature = "unittests")]
pub type __split_buffer_size_layout_927f = __Cr___split_buffer_size_layout_1fc79<
    __Cr___split_buffer_03b59<DirectHandleUnchecked<JSObject>>,
    DirectHandleUnchecked<JSObject>,
>;

#[cfg(feature = "v8")]
pub type __split_buffer_size_layout_f028 = __Cr___split_buffer_size_layout_1fc79<
    __Cr___split_buffer_03b59<DirectHandleUnchecked<JSPromise>>,
    DirectHandleUnchecked<JSPromise>,
>;

#[cfg(feature = "v8")]
pub type __split_buffer_size_layout_3d04 = __Cr___split_buffer_size_layout_1fc79<
    __Cr___split_buffer_03b59<DirectHandleUnchecked<JSReceiver>>,
    DirectHandleUnchecked<JSReceiver>,
>;

#[cfg(feature = "v8")]
pub type __split_buffer_size_layout_e80a = __Cr___split_buffer_size_layout_1fc79<
    __Cr___split_buffer_03b59<DirectHandleUnchecked<Map>>,
    DirectHandleUnchecked<Map>,
>;

#[cfg(feature = "v8")]
pub type __split_buffer_size_layout_2b1a = __Cr___split_buffer_size_layout_1fc79<
    __Cr___split_buffer_03b59<DirectHandleUnchecked<crate::src::objects::objects::Object>>,
    DirectHandleUnchecked<crate::src::objects::objects::Object>,
>;

#[cfg(feature = "v8")]
pub type __split_buffer_size_layout_9c8d = __Cr___split_buffer_size_layout_1fc79<
    __Cr___split_buffer_03b59<DirectHandleUnchecked<crate::src::objects::script::Script>>,
    DirectHandleUnchecked<crate::src::objects::script::Script>,
>;

#[cfg(feature = "v8")]
pub type __split_buffer_size_layout_18fa = __Cr___split_buffer_size_layout_1fc79<
    __Cr___split_buffer_03b59<DirectHandleUnchecked<SourceTextModule>>,
    DirectHandleUnchecked<SourceTextModule>,
>;

#[cfg(feature = "v8")]
pub type __split_buffer_size_layout_d873 = __Cr___split_buffer_size_layout_1fc79<
    __Cr___split_buffer_03b59<DirectHandleUnchecked<crate::src::objects::string::String_>>,
    DirectHandleUnchecked<crate::src::objects::string::String_>,
>;

#[cfg(feature = "v8")]
pub type __split_buffer_size_layout_d513 = __Cr___split_buffer_size_layout_1fc79<
    __Cr___split_buffer_03b59<DirectHandleUnchecked<crate::src::wasm::wasm_objects::WasmModuleObject>>,
    DirectHandleUnchecked<crate::src::wasm::wasm_objects::WasmModuleObject>,
>;

#[cfg(feature = "v8")]
pub type __split_buffer_size_layout_30be = __Cr___split_buffer_size_layout_1fc79<
    __Cr___split_buffer_03b59<DirectHandleUnchecked<WasmTagObject>>,
    DirectHandleUnchecked<WasmTagObject>,
>;

#[cfg(feature = "v8")]
pub type __split_buffer_size_layout_1300 =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<EmbedderGraphImpl_Edge>, EmbedderGraphImpl_Edge>;

#[cfg(feature = "v8")]
pub type __split_buffer_size_layout_b7f9 =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<EntrySourceLocation>, EntrySourceLocation>;

#[cfg(feature = "v8")]
pub type __split_buffer_size_layout_4dcb =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<ExternalPointerSlot>, ExternalPointerSlot>;

#[cfg(feature = "unittests")]
pub type __split_buffer_size_layout_cb60 =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<FeedbackSlot>, FeedbackSlot>;

#[cfg(feature = "v8")]
pub type __split_buffer_size_layout_d167 = __Cr___split_buffer_size_layout_1fc79<
    __Cr___split_buffer_03b59<FinalizeUnoptimizedCompilationData>,
    FinalizeUnoptimizedCompilationData,
>;

#[cfg(feature = "v8")]
pub type __split_buffer_size_layout_583b =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<*mut Flag>, *mut Flag>;

#[cfg(feature = "v8")]
pub type __split_buffer_size_layout_00e1 =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<*mut FunctionLiteral>, *mut FunctionLiteral>;

#[cfg(feature = "v8")]
pub type __split_buffer_size_layout_8191 = __Cr___split_buffer_size_layout_1fc79<
    __Cr___split_buffer_03b59<GCCallbacks_CallbackData>,
    GCCallbacks_CallbackData,
>;

#[cfg(feature = "v8")]
pub type __split_buffer_size_layout_75ed = __Cr___split_buffer_size_layout_1fc79<
    __Cr___split_buffer_03b59<GCCallbacksInSafepoint_CallbackData>,
    GCCallbacksInSafepoint_CallbackData,
>;

#[cfg(feature = "v8")]
pub type __split_buffer_size_layout_221d =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<*mut GlobalHandles_Node>, *mut GlobalHandles_Node>;

#[cfg(feature = "v8")]
pub type __split_buffer_size_layout_123e = __Cr___split_buffer_size_layout_1fc79<
    __Cr___split_buffer_03b59<GlobalHandles_PendingPhantomCallback>,
    GlobalHandles_PendingPhantomCallback,
>;

#[cfg(feature = "v8")]
pub type __split_buffer_size_layout_acc6 =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<Handle<BytecodeArray>>, Handle<BytecodeArray>>;

#[cfg(feature = "v8")]
pub type __split_buffer_size_layout_ca6c =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<Handle<Code>>, Handle<Code>>;

#[cfg(feature = "unittests")]
pub type __split_buffer_size_layout_a6eb =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<Handle<FixedArray>>, Handle<FixedArray>>;

#[cfg(feature = "unittests")]
pub type __split_buffer_size_layout_5530 =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<Handle<HeapNumber>>, Handle<HeapNumber>>;

#[cfg(feature = "v8")]
pub type __split_buffer_size_layout_2cc4 =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<Handle<HeapObject>>, Handle<HeapObject>>;

#[cfg(feature = "unittests")]
pub type __split_buffer_size_layout_1a94 =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<Handle<JSArray>>, Handle<JSArray>>;

#[cfg(feature = "v8")]
pub type __split_buffer_size_layout_f31d =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<Handle<JSFunction>>, Handle<JSFunction>>;

#[cfg(feature = "v8")]
pub type __split_buffer_size_layout_ca5e =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<Handle<JSObject>>, Handle<JSObject>>;

#[cfg(feature = "v8")]
pub type __split_buffer_size_layout_a53a =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<Handle<JSTypedArray>>, Handle<JSTypedArray>>;

#[cfg(feature = "unittests")]
pub type __split_buffer_size_layout_0587 =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<Handle<Map>>, Handle<Map>>;

#[cfg(feature = "tests")]
pub type __split_buffer_size_layout_beca =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<Handle<Name>>, Handle<Name>>;

#[cfg(feature = "v8")]
pub type __split_buffer_size_layout_843e =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<Handle<NativeContext>>, Handle<NativeContext>>;

#[cfg(feature = "v8")]
pub type __split_buffer_size_layout_9159 = __Cr___split_buffer_size_layout_1fc79<
    __Cr___split_buffer_03b59<Handle<crate::src::objects::objects::Object>>,
    Handle<crate::src::objects::objects::Object>,
>;

#[cfg(feature = "v8")]
pub type __split_buffer_size_layout_a6c8 =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<Handle<PrototypeInfo>>, Handle<PrototypeInfo>>;

#[cfg(feature = "v8")]
pub type __split_buffer_size_layout_777a =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<Handle<ScopeInfo>>, Handle<ScopeInfo>>;

#[cfg(feature = "v8")]
pub type __split_buffer_size_layout_930a = __Cr___split_buffer_size_layout_1fc79<
    __Cr___split_buffer_03b59<Handle<crate::src::objects::script::Script>>,
    Handle<crate::src::objects::script::Script>,
>;

#[cfg(feature = "v8")]
pub type __split_buffer_size_layout_e17d = __Cr___split_buffer_size_layout_1fc79<
    __Cr___split_buffer_03b59<Handle<SharedFunctionInfo>>,
    Handle<SharedFunctionInfo>,
>;

#[cfg(feature = "unittests")]
pub type __split_buffer_size_layout_390a = __Cr___split_buffer_size_layout_1fc79<
    __Cr___split_buffer_03b59<Handle<crate::src::objects::string::String_>>,
    Handle<crate::src::objects::string::String_>,
>;

#[cfg(feature = "v8")]
pub type __split_buffer_size_layout_b42a = __Cr___split_buffer_size_layout_1fc79<
    __Cr___split_buffer_03b59<Handle<Union_JSObject_bc8a>>,
    Handle<Union_JSObject_bc8a>,
>;

#[cfg(feature = "unittests")]
pub type __split_buffer_size_layout_4b14 = __Cr___split_buffer_size_layout_1fc79<
    __Cr___split_buffer_03b59<Handle<WasmExportedFunction>>,
    Handle<WasmExportedFunction>,
>;

#[cfg(feature = "tests")]
pub type __split_buffer_size_layout_7807 =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<*mut HeapEntry>, *mut HeapEntry>;

#[cfg(feature = "v8")]
pub type __split_buffer_size_layout_dc44 =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<*mut HeapGraphEdge>, *mut HeapGraphEdge>;

#[cfg(feature = "v8")]
pub type __split_buffer_size_layout_e99c = __Cr___split_buffer_size_layout_1fc79<
    __Cr___split_buffer_03b59<*mut HeapObjectAllocationTracker>,
    *mut HeapObjectAllocationTracker,
>;

#[cfg(feature = "v8")]
pub type __split_buffer_size_layout_4952 = __Cr___split_buffer_size_layout_1fc79<
    __Cr___split_buffer_03b59<HeapObjectsMap_EntryInfo>,
    HeapObjectsMap_EntryInfo,
>;

#[cfg(feature = "v8")]
pub type __split_buffer_size_layout_2954 = __Cr___split_buffer_size_layout_1fc79<
    __Cr___split_buffer_03b59<HeapObjectsMap_TimeInterval>,
    HeapObjectsMap_TimeInterval,
>;

#[cfg(feature = "v8")]
pub type __split_buffer_size_layout_7383 =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<IsCompiledScope>, IsCompiledScope>;

#[cfg(feature = "v8")]
pub type __split_buffer_size_layout_e29d = __Cr___split_buffer_size_layout_1fc79<
    __Cr___split_buffer_03b59<*mut crate::src::execution::isolate::Isolate>,
    *mut crate::src::execution::isolate::Isolate,
>;

#[cfg(feature = "v8")]
pub type __split_buffer_size_layout_8782 = __Cr___split_buffer_size_layout_1fc79<
    __Cr___split_buffer_03b59<JsonParser_JsonContinuation<u8>>,
    JsonParser_JsonContinuation<u8>,
>;

#[cfg(feature = "v8")]
pub type __Cr___split_buffer_size_layout_1afc_c1afc = __Cr___split_buffer_size_layout_1fc79<
    __Cr___split_buffer_03b59<JsonParser_JsonContinuation<u16>>,
    JsonParser_JsonContinuation<u16>,
>;

#[cfg(feature = "v8")]
pub type __split_buffer_size_layout_671e = __Cr___split_buffer_size_layout_1fc79<
    __Cr___split_buffer_03b59<JumpOptimizationInfo_JumpInfo>,
    JumpOptimizationInfo_JumpInfo,
>;

#[cfg(feature = "v8")]
pub type __split_buffer_size_layout_df0a =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<JumpTableInfoEntry>, JumpTableInfoEntry>;

#[cfg(feature = "v8")]
pub type __split_buffer_size_layout_3628 =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<*mut LargePage>, *mut LargePage>;

#[cfg(feature = "v8")]
pub type __split_buffer_size_layout_9cbf = __Cr___split_buffer_size_layout_1fc79<
    __Cr___split_buffer_03b59<*mut LazyCompileDispatcher_Job>,
    *mut LazyCompileDispatcher_Job,
>;

#[cfg(feature = "v8")]
pub type __split_buffer_size_layout_0886 =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<LocalUnchecked<Array>>, LocalUnchecked<Array>>;

#[cfg(feature = "v8")]
pub type __split_buffer_size_layout_230f =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<LocalUnchecked<Context>>, LocalUnchecked<Context>>;

#[cfg(feature = "v8")]
pub type __split_buffer_size_layout_d8a4 =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<LocalUnchecked<Message>>, LocalUnchecked<Message>>;

#[cfg(feature = "v8")]
pub type __split_buffer_size_layout_f43a =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<LocalUnchecked<Module>>, LocalUnchecked<Module>>;

#[cfg(feature = "v8")]
pub type __split_buffer_size_layout_5792 = __Cr___split_buffer_size_layout_1fc79<
    __Cr___split_buffer_03b59<LocalUnchecked<crate::include::v8_primitive::Name>>,
    LocalUnchecked<crate::include::v8_primitive::Name>,
>;

#[cfg(feature = "cctest")]
pub type __split_buffer_size_layout_aca2 =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<LocalUnchecked<Object>>, LocalUnchecked<Object>>;

#[cfg(feature = "v8")]
pub type __split_buffer_size_layout_a1db = __Cr___split_buffer_size_layout_1fc79<
    __Cr___split_buffer_03b59<LocalUnchecked<crate::include::v8_value::Value>>,
    LocalUnchecked<crate::include::v8_value::Value>,
>;

#[cfg(feature = "v8")]
pub type __split_buffer_size_layout_3164 =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<*mut LogEventListener>, *mut LogEventListener>;

#[cfg(feature = "v8")]
pub type __split_buffer_size_layout_34e3 =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<MachineType>, MachineType>;

#[cfg(feature = "v8")]
pub type __split_buffer_size_layout_0763 = __Cr___split_buffer_size_layout_1fc79<
    __Cr___split_buffer_03b59<MemoryPool_PooledVirtualMemory>,
    MemoryPool_PooledVirtualMemory,
>;

#[cfg(feature = "v8")]
pub type __split_buffer_size_layout_c5d3 =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<*mut MigrationObserver>, *mut MigrationObserver>;

#[cfg(feature = "v8")]
pub type __split_buffer_size_layout_201f =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<*mut MutablePage>, *mut MutablePage>;

#[cfg(feature = "v8")]
pub type __split_buffer_size_layout_29b9 = __Cr___split_buffer_size_layout_1fc79<
    __Cr___split_buffer_03b59<*mut crate::src::heap::normal_page::NormalPage>,
    *mut crate::src::heap::normal_page::NormalPage,
>;

#[cfg(feature = "v8")]
pub type __split_buffer_size_layout_eea1 =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<NumberFormatSpan>, NumberFormatSpan>;

#[cfg(feature = "v8")]
pub type __split_buffer_size_layout_4384 =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<ObjectStats_ObjectData>, ObjectStats_ObjectData>;

#[cfg(feature = "v8")]
pub type __split_buffer_size_layout_bfcd = __Cr___split_buffer_size_layout_1fc79<
    __Cr___split_buffer_03b59<OptimizedCompilationInfo_InlinedFunctionHolder>,
    OptimizedCompilationInfo_InlinedFunctionHolder,
>;

#[cfg(feature = "unittests")]
pub type __split_buffer_size_layout_b973 =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<*mut ParkedThread>, *mut ParkedThread>;

#[cfg(feature = "v8")]
pub type __split_buffer_size_layout_9e2a = __Cr___split_buffer_size_layout_1fc79<
    __split_buffer_Declaration_0ba8,
    ParserBase_DeclarationParsingResult_Declaration<Parser, *mut crate::src::ast::ast::Expression>,
>;

#[cfg(feature = "v8")]
pub type __split_buffer_size_layout_f5d4 = __Cr___split_buffer_size_layout_1fc79<
    __Cr___split_buffer_03b59<ParserBase_DeclarationParsingResult_Declaration<PreParser>>,
    ParserBase_DeclarationParsingResult_Declaration<PreParser>,
>;

#[cfg(feature = "v8")]
pub type __split_buffer_size_layout_289c =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<PerClientSafepointData>, PerClientSafepointData>;

#[cfg(feature = "v8")]
pub type __split_buffer_size_layout_2f7a =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<PinnedObjectEntry>, PinnedObjectEntry>;

#[cfg(feature = "v8")]
pub type __split_buffer_size_layout_3a54 =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<PooledPage>, PooledPage>;

#[cfg(feature = "v8")]
pub type __split_buffer_size_layout_2531 =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<Position>, Position>;

#[cfg(feature = "unittests")]
pub type __split_buffer_size_layout_2236 =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<PositionTableEntry>, PositionTableEntry>;

#[cfg(feature = "v8")]
pub type __split_buffer_size_layout_210a =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<PrivateMember>, PrivateMember>;

#[cfg(feature = "v8")]
pub type __split_buffer_size_layout_6300 =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<*mut ProfileNode>, *mut ProfileNode>;

#[cfg(feature = "unittests")]
pub type __split_buffer_size_layout_27e8 =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<PropertyDetails>, PropertyDetails>;

#[cfg(feature = "v8")]
pub type __split_buffer_size_layout_3d75 = __Cr___split_buffer_size_layout_1fc79<
    __Cr___split_buffer_03b59<ReadOnlyArtifacts_ExternalPointerRegistryEntry>,
    ReadOnlyArtifacts_ExternalPointerRegistryEntry,
>;

#[cfg(feature = "v8")]
pub type __split_buffer_size_layout_c979 = __Cr___split_buffer_size_layout_1fc79<
    __Cr___split_buffer_03b59<ReadOnlyArtifacts_TrustedPointerRegistryEntry>,
    ReadOnlyArtifacts_TrustedPointerRegistryEntry,
>;

#[cfg(feature = "v8")]
pub type __split_buffer_size_layout_f471 =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<*mut ReadOnlyPage>, *mut ReadOnlyPage>;

#[cfg(feature = "cctest")]
pub type __split_buffer_size_layout_9ff2 = __Cr___split_buffer_size_layout_1fc79<
    __Cr___split_buffer_03b59<RegexParser_SymbolVectorElem>,
    RegexParser_SymbolVectorElem,
>;

#[cfg(feature = "unittests")]
pub type __split_buffer_size_layout_9f30 =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<Register>, Register>;

#[cfg(feature = "unittests")]
pub type __split_buffer_size_layout_4560 =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<*mut RunningThread>, *mut RunningThread>;

#[cfg(feature = "v8")]
pub type __split_buffer_size_layout_14b1 = __Cr___split_buffer_size_layout_1fc79<
    __Cr___split_buffer_03b59<*mut crate::src::ast::scopes::Scope>,
    *mut crate::src::ast::scopes::Scope,
>;

#[cfg(feature = "unittests")]
pub type __split_buffer_size_layout_9d61 =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<*mut Segment>, *mut Segment>;

#[cfg(feature = "v8")]
pub type __split_buffer_size_layout_8fbc = __Cr___split_buffer_size_layout_1fc79<
    __split_buffer_Segment_9d24,
    SegmentedTable_Segment<CppHeapPointerTableEntry, 536870912>,
>;

#[cfg(feature = "v8")]
pub type __split_buffer_size_layout_d38b = __Cr___split_buffer_size_layout_1fc79<
    __split_buffer_Segment_9e3d,
    SegmentedTable_Segment<ExternalPointerTableEntry, 536870912>,
>;

#[cfg(feature = "v8")]
pub type __split_buffer_size_layout_d963 = __Cr___split_buffer_size_layout_1fc79<
    __split_buffer_Segment_3544,
    SegmentedTable_Segment<JSDispatchEntry, 536870912>,
>;

#[cfg(feature = "v8")]
pub type __split_buffer_size_layout_d290 = __Cr___split_buffer_size_layout_1fc79<
    __split_buffer_Segment_9092,
    SegmentedTable_Segment<TrustedPointerTableEntry, 67108864>,
>;

#[cfg(feature = "unittests")]
pub type __split_buffer_size_layout_9ac4 = __Cr___split_buffer_size_layout_1fc79<
    __Cr___split_buffer_03b59<SegmentedTableBase_SegmentBase>,
    SegmentedTableBase_SegmentBase,
>;

#[cfg(feature = "v8")]
pub type __split_buffer_size_layout_44d4 = __Cr___split_buffer_size_layout_1fc79<
    __Cr___split_buffer_03b59<SegmentsIterator_Segment_CompactionResult_Stream>,
    SegmentsIterator_Segment_CompactionResult_Stream,
>;

#[cfg(feature = "v8")]
pub type __split_buffer_size_layout_1882 = __Cr___split_buffer_size_layout_1fc79<
    __Cr___split_buffer_03b59<SerializeEmbedderFieldsCallback>,
    SerializeEmbedderFieldsCallback,
>;

#[cfg(feature = "v8")]
pub type __split_buffer_size_layout_bc47 = __Cr___split_buffer_size_layout_1fc79<
    __Cr___split_buffer_03b59<Serializer_BackrefLocation>,
    Serializer_BackrefLocation,
>;

#[cfg(feature = "v8")]
pub type __split_buffer_size_layout_4fec = __Cr___split_buffer_size_layout_1fc79<
    __Cr___split_buffer_03b59<SnapshotCreatorImpl_SerializableContext>,
    SnapshotCreatorImpl_SerializableContext,
>;

#[cfg(feature = "v8")]
pub type __split_buffer_size_layout_b001 =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<*mut SnapshotData>, *mut SnapshotData>;

#[cfg(feature = "v8")]
pub type __split_buffer_size_layout_ee5f =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<SourcePositionInfo>, SourcePositionInfo>;

#[cfg(feature = "v8")]
pub type __split_buffer_size_layout_fda7 = __Cr___split_buffer_size_layout_1fc79<
    __Cr___split_buffer_03b59<SourcePositionTable_SourcePositionTuple>,
    SourcePositionTable_SourcePositionTuple,
>;

#[cfg(feature = "v8")]
pub type __split_buffer_size_layout_5862 =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<SourceScopeInfo>, SourceScopeInfo>;

#[cfg(feature = "v8")]
pub type __split_buffer_size_layout_19c9 =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<SourceScopeUse>, SourceScopeUse>;

#[cfg(feature = "v8")]
pub type __split_buffer_size_layout_7f32 = __Cr___split_buffer_size_layout_1fc79<
    __Cr___split_buffer_03b59<Sweeper_ConcurrentMajorSweeper>,
    Sweeper_ConcurrentMajorSweeper,
>;

#[cfg(feature = "v8")]
pub type __split_buffer_size_layout_4648 = __Cr___split_buffer_size_layout_1fc79<
    __Cr___split_buffer_03b59<Sweeper_ConcurrentMinorSweeper>,
    Sweeper_ConcurrentMinorSweeper,
>;

#[cfg(feature = "v8")]
pub type __split_buffer_size_layout_73c2 = __Cr___split_buffer_size_layout_1fc79<
    __Cr___split_buffer_03b59<internal_Tagged_c3d49<crate::src::objects::contexts::Context>>,
    internal_Tagged_c3d49<crate::src::objects::contexts::Context>,
>;

#[cfg(feature = "unittests")]
pub type __split_buffer_size_layout_aa94 = __Cr___split_buffer_size_layout_1fc79<
    __Cr___split_buffer_03b59<internal_Tagged_c3d49<FixedArray>>,
    internal_Tagged_c3d49<FixedArray>,
>;

#[cfg(feature = "v8")]
pub type __split_buffer_size_layout_6c4e =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<Tagged_HeapObject>, Tagged_HeapObject>;

#[cfg(feature = "v8")]
pub type __split_buffer_size_layout_edf0 =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<Tagged_Object>, Tagged_Object>;

#[cfg(feature = "v8")]
pub type __split_buffer_size_layout_90aa = __Cr___split_buffer_size_layout_1fc79<
    __Cr___split_buffer_03b59<internal_Tagged_c3d49<SharedFunctionInfo>>,
    internal_Tagged_c3d49<SharedFunctionInfo>,
>;

#[cfg(feature = "v8")]
pub type __split_buffer_size_layout_c280 = __Cr___split_buffer_size_layout_1fc79<
    __Cr___split_buffer_03b59<internal_Tagged_c3d49<WeakArrayList>>,
    internal_Tagged_c3d49<WeakArrayList>,
>;

#[cfg(feature = "v8")]
pub type __split_buffer_size_layout_bc26 =
    __Cr___split_buffer_size_layout_1fc79<__split_buffer_c23f, TaggedImpl<1, usize>>;

#[cfg(feature = "v8")]
pub type __split_buffer_size_layout_ca16 =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<*mut TracedNodeBlock>, *mut TracedNodeBlock>;

#[cfg(feature = "v8")]
pub type __split_buffer_size_layout_31a1 = __Cr___split_buffer_size_layout_1fc79<
    __Cr___split_buffer_03b59<TranslatedFrame_iterator>,
    TranslatedFrame_iterator,
>;

#[cfg(feature = "v8")]
pub type __split_buffer_size_layout_9bc5 = __Cr___split_buffer_size_layout_1fc79<
    __Cr___split_buffer_03b59<TranslatedState_ObjectPosition>,
    TranslatedState_ObjectPosition,
>;

#[cfg(feature = "v8")]
pub type __split_buffer_size_layout_6b3c = __Cr___split_buffer_size_layout_1fc79<
    __Cr___split_buffer_03b59<*mut TrustedPointerTableEntry>,
    *mut TrustedPointerTableEntry,
>;

#[cfg(feature = "v8")]
pub type __split_buffer_size_layout_eefd =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<TypedSlots_TypedSlot>, TypedSlots_TypedSlot>;

#[cfg(feature = "v8")]
pub type __split_buffer_size_layout_e3e8 = __Cr___split_buffer_size_layout_1fc79<
    __Cr___split_buffer_03b59<Utf8ExternalStreamingStream_Chunk>,
    Utf8ExternalStreamingStream_Chunk,
>;

#[cfg(feature = "v8")]
pub type __split_buffer_size_layout_a695 = __Cr___split_buffer_size_layout_1fc79<
    __Cr___split_buffer_03b59<*mut crate::src::ast::variables::Variable>,
    *mut crate::src::ast::variables::Variable,
>;

#[cfg(feature = "v8")]
pub type __split_buffer_size_layout_125b =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<VirtualMemory>, VirtualMemory>;

pub type __split_buffer_size_layout_1794 =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<WasmCodePointer>, WasmCodePointer>;

#[cfg(feature = "unittests")]
pub type __split_buffer_size_layout_0fd1 =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<XMMRegister>, XMMRegister>;

#[cfg(feature = "v8")]
pub type __split_buffer_size_layout_c755 = __Cr___split_buffer_size_layout_1fc79<
    __Cr___split_buffer_03b59<YoungGenerationRememberedSetsMarkingWorklist_MarkingItem>,
    YoungGenerationRememberedSetsMarkingWorklist_MarkingItem,
>;

#[cfg(feature = "v8")]
pub type __split_buffer_size_layout_b640 =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<*mut Zone>, *mut Zone>;

#[cfg(feature = "v8")]
pub type __split_buffer_size_layout_8547 =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<BaselineCompilerTask>, BaselineCompilerTask>;

#[cfg(feature = "unittests")]
pub type __split_buffer_size_layout_d1d8 =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<AllocatedOperand>, AllocatedOperand>;

#[cfg(feature = "v8")]
pub type __split_buffer_size_layout_3b22 =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<*mut BasicBlock>, *mut BasicBlock>;

#[cfg(feature = "builtins")]
pub type __split_buffer_size_layout_e0ff =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<*mut CodeAssemblerLabel>, *mut CodeAssemblerLabel>;

#[cfg(feature = "v8")]
pub type __split_buffer_size_layout_dd6e = __Cr___split_buffer_size_layout_1fc79<
    __Cr___split_buffer_03b59<*mut CodeAssemblerExceptionHandlerLabel>,
    *mut CodeAssemblerExceptionHandlerLabel,
>;

#[cfg(feature = "unittests")]
pub type __split_buffer_size_layout_ff35 =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<ConstantOperand>, ConstantOperand>;

#[cfg(feature = "v8")]
pub type __split_buffer_size_layout_8464 = __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<Edge>, Edge>;

#[cfg(feature = "unittests")]
pub type __split_buffer_size_layout_bb81 =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<FeedbackSource>, FeedbackSource>;

#[cfg(feature = "unittests")]
pub type __split_buffer_size_layout_fff0 =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<InstructionOperand>, InstructionOperand>;

#[cfg(feature = "unittests")]
pub type __split_buffer_size_layout_2856 = __Cr___split_buffer_size_layout_1fc79<
    __Cr___split_buffer_03b59<InstructionSequenceTest_BlockCompletion>,
    InstructionSequenceTest_BlockCompletion,
>;

#[cfg(feature = "unittests")]
pub type __split_buffer_size_layout_b4ff = __Cr___split_buffer_size_layout_1fc79<
    __Cr___split_buffer_03b59<InstructionSequenceTest_LoopData>,
    InstructionSequenceTest_LoopData,
>;

#[cfg(feature = "v8")]
pub type __split_buffer_size_layout_9fa8 =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<*mut MoveOperands>, *mut MoveOperands>;

#[cfg(feature = "v8")]
pub type __split_buffer_size_layout_322b = __Cr___split_buffer_size_layout_1fc79<
    __Cr___split_buffer_03b59<*mut crate::src::compiler::node::Node>,
    *mut crate::src::compiler::node::Node,
>;

#[cfg(feature = "unittests")]
pub type __split_buffer_size_layout_e74d = __Cr___split_buffer_size_layout_1fc79<
    __Cr___split_buffer_03b59<compiler_PersistentMap_7814f<i32>>,
    compiler_PersistentMap_7814f<i32>,
>;

#[cfg(feature = "unittests")]
pub type __split_buffer_size_layout_dacd = __Cr___split_buffer_size_layout_1fc79<
    __Cr___split_buffer_03b59<crate::src::compiler::turbofan_types::Type>,
    crate::src::compiler::turbofan_types::Type,
>;

#[cfg(feature = "v8")]
pub type __split_buffer_size_layout_44c2 = __Cr___split_buffer_size_layout_1fc79<
    __Cr___split_buffer_03b59<*mut ZoneStats_StatsScope>,
    *mut ZoneStats_StatsScope,
>;

#[cfg(feature = "unittests")]
pub type __split_buffer_size_layout_e840 = __Cr___split_buffer_size_layout_1fc79<
    __Cr___split_buffer_03b59<*mut crate::src::compiler::turboshaft::graph::Block>,
    *mut crate::src::compiler::turboshaft::graph::Block,
>;

#[cfg(feature = "v8")]
pub type __split_buffer_size_layout_f91c = __Cr___split_buffer_size_layout_1fc79<
    __Cr___split_buffer_03b59<GraphBuildingNodeProcessor_GeneratorSplitEdge>,
    GraphBuildingNodeProcessor_GeneratorSplitEdge,
>;

#[cfg(feature = "debug_helper")]
pub type __split_buffer_size_layout_95c8 =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<TypedObject>, TypedObject>;

#[cfg(feature = "unittests")]
pub type __split_buffer_size_layout_5e35 = __Cr___split_buffer_size_layout_1fc79<
    __Cr___split_buffer_03b59<BytecodeRegisterOptimizerTest_RegisterTransfer>,
    BytecodeRegisterOptimizerTest_RegisterTransfer,
>;

#[cfg(feature = "unittests")]
pub type __split_buffer_size_layout_7163 =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<GoldenCase>, GoldenCase>;

#[cfg(feature = "v8")]
pub type __split_buffer_size_layout_e548 = __Cr___split_buffer_size_layout_1fc79<
    __Cr___split_buffer_03b59<*mut crate::src::maglev::maglev_basic_block::BasicBlock>,
    *mut crate::src::maglev::maglev_basic_block::BasicBlock,
>;

#[cfg(feature = "v8")]
pub type __split_buffer_size_layout_988f =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<*mut DeferredCodeInfo>, *mut DeferredCodeInfo>;

#[cfg(feature = "v8")]
pub type __split_buffer_size_layout_a9da =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<*mut EagerDeoptInfo>, *mut EagerDeoptInfo>;

#[cfg(feature = "unittests")]
pub type __split_buffer_size_layout_adf1 =
    __Cr___split_buffer_size_layout_1fc79<__split_buffer_StackEntry_097f, HAMT_Iterator__StackEntry<i32, i32>>;

#[cfg(feature = "v8")]
pub type __split_buffer_size_layout_8878 = __Cr___split_buffer_size_layout_1fc79<
    __split_buffer_StackEntry_aaf7,
    HAMT_Iterator__StackEntry<*mut ValueNode, Range>,
>;

#[cfg(feature = "v8")]
pub type __split_buffer_size_layout_7783 =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<*mut LazyDeoptInfo>, *mut LazyDeoptInfo>;

#[cfg(feature = "v8")]
pub type __split_buffer_size_layout_53b2 = __Cr___split_buffer_size_layout_1fc79<
    __Cr___split_buffer_03b59<LiveRangeAndNextUseProcessor_LoopUsedNodes>,
    LiveRangeAndNextUseProcessor_LoopUsedNodes,
>;

#[cfg(feature = "v8")]
pub type __split_buffer_size_layout_c245 = __Cr___split_buffer_size_layout_1fc79<
    __Cr___split_buffer_03b59<*mut crate::src::maglev::maglev_ir::Node>,
    *mut crate::src::maglev::maglev_ir::Node,
>;

#[cfg(feature = "v8")]
pub type __split_buffer_size_layout_de47 =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<*mut NodeBase>, *mut NodeBase>;

#[cfg(feature = "v8")]
pub type __split_buffer_size_layout_97c0 = __Cr___split_buffer_size_layout_1fc79<
    __Cr___split_buffer_03b59<StraightForwardRegisterAllocator_SpillSlotInfo>,
    StraightForwardRegisterAllocator_SpillSlotInfo,
>;

#[cfg(feature = "v8")]
pub type __split_buffer_size_layout_0bfe =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<*mut VirtualObject>, *mut VirtualObject>;

#[cfg(feature = "v8")]
pub type __split_buffer_size_layout_2a57 =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<BytecodeArgument>, BytecodeArgument>;

#[cfg(feature = "v8")]
pub type __split_buffer_size_layout_c038 =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<BytecodeArgumentCheck>, BytecodeArgumentCheck>;

#[cfg(feature = "v8")]
pub type __split_buffer_size_layout_5e80 =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<BytecodeArgumentMapping>, BytecodeArgumentMapping>;

#[cfg(feature = "unittests")]
pub type __split_buffer_size_layout_b2ff = __Cr___split_buffer_size_layout_1fc79<
    __Cr___split_buffer_03b59<*mut crate::src::regexp::regexp_nodes::Node>,
    *mut crate::src::regexp::regexp_nodes::Node,
>;

#[cfg(feature = "unittests")]
pub type __split_buffer_size_layout_1864 =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<*mut InternalFieldData>, *mut InternalFieldData>;

#[cfg(feature = "unittests")]
pub type __split_buffer_size_layout_a8b8 =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<*mut OneByteResource>, *mut OneByteResource>;

#[cfg(feature = "unittests")]
pub type __split_buffer_size_layout_d0b8 =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<*mut TwoByteResource>, *mut TwoByteResource>;

#[cfg(feature = "cctest")]
pub type __split_buffer_size_layout_0c3b =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<*mut JoinableThread>, *mut JoinableThread>;

#[cfg(feature = "torque_base")]
pub type __split_buffer_size_layout_3f83 =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<Annotation>, Annotation>;

#[cfg(feature = "torque_base")]
pub type __split_buffer_size_layout_eb8b = __Cr___split_buffer_size_layout_1fc79<
    __Cr___split_buffer_03b59<*mut crate::src::torque::implementation_visitor::Binding<LocalLabel>>,
    *mut crate::src::torque::implementation_visitor::Binding<LocalLabel>,
>;

#[cfg(feature = "torque_base")]
pub type __split_buffer_size_layout_97b6 =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<BitField>, BitField>;

#[cfg(feature = "torque_base")]
pub type __split_buffer_size_layout_de63 =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<BitFieldDeclaration>, BitFieldDeclaration>;

#[cfg(feature = "torque_base")]
pub type __split_buffer_size_layout_6196 = __Cr___split_buffer_size_layout_1fc79<
    __Cr___split_buffer_03b59<*mut crate::src::torque::cfg::Block>,
    *mut crate::src::torque::cfg::Block,
>;

#[cfg(feature = "torque_base")]
pub type __split_buffer_size_layout_3a46 =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<*mut Builtin>, *mut Builtin>;

#[cfg(feature = "torque_base")]
pub type __split_buffer_size_layout_1150 =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<ClassFieldExpression>, ClassFieldExpression>;

#[cfg(feature = "torque_base")]
pub type __split_buffer_size_layout_5929 =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<ConditionalAnnotation>, ConditionalAnnotation>;

#[cfg(feature = "torque_base")]
pub type __split_buffer_size_layout_39ae =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<*mut Declarable>, *mut Declarable>;

#[cfg(feature = "torque_base")]
pub type __split_buffer_size_layout_caff =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<*mut Declaration>, *mut Declaration>;

#[cfg(feature = "torque_base")]
pub type __split_buffer_size_layout_1092 =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<DefinitionLocation>, DefinitionLocation>;

#[cfg(feature = "torque_base")]
pub type __split_buffer_size_layout_05c1 =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<EnumDescription>, EnumDescription>;

#[cfg(feature = "torque_base")]
pub type __split_buffer_size_layout_662f =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<EnumDescription_Entry>, EnumDescription_Entry>;

#[cfg(feature = "torque_base")]
pub type __split_buffer_size_layout_56bd =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<EnumEntry>, EnumEntry>;

#[cfg(feature = "torque_base")]
pub type __split_buffer_size_layout_f717 = __Cr___split_buffer_size_layout_1fc79<
    __Cr___split_buffer_03b59<*mut crate::src::torque::ast::Expression>,
    *mut crate::src::torque::ast::Expression,
>;

#[cfg(feature = "torque_base")]
pub type __split_buffer_size_layout_d14c =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<Field>, Field>;

#[cfg(feature = "torque_base")]
pub type __split_buffer_size_layout_5860 =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<*mut GenericCallable>, *mut GenericCallable>;

#[cfg(feature = "torque_base")]
pub type __split_buffer_size_layout_726a =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<GenericParameter>, GenericParameter>;

#[cfg(feature = "torque_base")]
pub type __split_buffer_size_layout_0eff =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<*mut GenericType>, *mut GenericType>;

#[cfg(feature = "torque_base")]
pub type __split_buffer_size_layout_0254 = __Cr___split_buffer_size_layout_1fc79<
    __Cr___split_buffer_03b59<GlobalContext_KytheInlineMetadata>,
    GlobalContext_KytheInlineMetadata,
>;

#[cfg(feature = "torque_base")]
pub type __split_buffer_size_layout_e357 = __Cr___split_buffer_size_layout_1fc79<
    __Cr___split_buffer_03b59<*mut crate::src::torque::ast::Identifier>,
    *mut crate::src::torque::ast::Identifier,
>;

#[cfg(feature = "torque_base")]
pub type __split_buffer_size_layout_5ad0 =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<Instruction>, Instruction>;

#[cfg(feature = "torque_base")]
pub type __split_buffer_size_layout_76cd = __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<Item>, Item>;

#[cfg(feature = "torque_base")]
pub type __split_buffer_size_layout_7aaa =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<LabelAndTypes>, LabelAndTypes>;

#[cfg(feature = "torque_base")]
pub type __split_buffer_size_layout_2ffe =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<LabelDeclaration>, LabelDeclaration>;

#[cfg(feature = "torque_base")]
pub type __split_buffer_size_layout_39a3 =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<*mut Macro>, *mut Macro>;

#[cfg(feature = "torque_base")]
pub type __split_buffer_size_layout_794c =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<MatchedInput>, MatchedInput>;

#[cfg(feature = "torque_base")]
pub type __split_buffer_size_layout_c292 =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<*mut Method>, *mut Method>;

#[cfg(feature = "torque_base")]
pub type __split_buffer_size_layout_776f =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<NameAndExpression>, NameAndExpression>;

#[cfg(feature = "torque_base")]
pub type __split_buffer_size_layout_5e94 =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<NameAndTypeExpression>, NameAndTypeExpression>;

#[cfg(feature = "torque_base")]
pub type __split_buffer_size_layout_8e14 =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<*mut Namespace>, *mut Namespace>;

#[cfg(feature = "torque_base")]
pub type __Cr___split_buffer_size_layout_7fc1_07fc1 =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<ParseResult>, ParseResult>;

#[cfg(feature = "torque_base")]
pub type __split_buffer_size_layout_f30a =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<*mut RuntimeFunction>, *mut RuntimeFunction>;

#[cfg(feature = "torque_base")]
pub type __split_buffer_size_layout_5f2e =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<Signature>, Signature>;

#[cfg(feature = "torque_base")]
pub type __split_buffer_size_layout_b18e =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<SourceId>, SourceId>;

#[cfg(feature = "torque_base")]
pub type __Cr___split_buffer_size_layout_7ae8_f7ae8 =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<SourcePosition>, SourcePosition>;

#[cfg(feature = "torque_base")]
pub type __split_buffer_size_layout_6971 = __Cr___split_buffer_size_layout_1fc79<
    __Cr___split_buffer_03b59<*mut crate::src::torque::ast::Statement>,
    *mut crate::src::torque::ast::Statement,
>;

#[cfg(feature = "torque_base")]
pub type __split_buffer_size_layout_ec21 =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<StructFieldExpression>, StructFieldExpression>;

#[cfg(feature = "torque_base")]
pub type __split_buffer_size_layout_b8d1 =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<*mut Symbol>, *mut Symbol>;

#[cfg(feature = "torque_base")]
pub type __split_buffer_size_layout_b980 =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<TorqueMessage>, TorqueMessage>;

#[cfg(feature = "torque_base")]
pub type __split_buffer_size_layout_7b2c =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<*mut TryHandler>, *mut TryHandler>;

#[cfg(feature = "torque_base")]
pub type __split_buffer_size_layout_9b46 =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<*mut TypeAlias>, *mut TypeAlias>;

#[cfg(feature = "torque_base")]
pub type __split_buffer_size_layout_6238 =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<TypeChecker>, TypeChecker>;

#[cfg(feature = "torque_base")]
pub type __split_buffer_size_layout_9fdb =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<TypeConstraint>, TypeConstraint>;

#[cfg(feature = "torque_base")]
pub type __split_buffer_size_layout_839c =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<*mut TypeExpression>, *mut TypeExpression>;

#[cfg(feature = "torque_base")]
pub type __split_buffer_size_layout_3087 =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<TypeswitchCase>, TypeswitchCase>;

#[cfg(feature = "torque_base")]
pub type __split_buffer_size_layout_c901 = __Cr___split_buffer_size_layout_1fc79<
    __Cr___split_buffer_03b59<*mut crate::src::torque::declarable::Value>,
    *mut crate::src::torque::declarable::Value,
>;

#[cfg(feature = "torque_base")]
pub type __split_buffer_size_layout_a00d =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<VisitResult>, VisitResult>;

#[cfg(feature = "torque_base")]
pub type __split_buffer_size_layout_ce14 =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<Function_Parameter>, Function_Parameter>;

#[cfg(feature = "torque_base")]
pub type __split_buffer_size_layout_f3d5 = __Cr___split_buffer_size_layout_1fc79<
    __Cr___split_buffer_03b59<crate::src::torque::ls::json::JsonValue>,
    crate::src::torque::ls::json::JsonValue,
>;

#[cfg(feature = "v8")]
pub type __split_buffer_size_layout_ad6c = __Cr___split_buffer_size_layout_1fc79<
    __Cr___split_buffer_03b59<CompilationUnitQueues_BigUnit>,
    CompilationUnitQueues_BigUnit,
>;

#[cfg(feature = "v8")]
pub type __split_buffer_size_layout_89f2 = __Cr___split_buffer_size_layout_1fc79<
    __Cr___split_buffer_03b59<CompilationUnitQueues_NonblockingPriorityUnit>,
    CompilationUnitQueues_NonblockingPriorityUnit,
>;

#[cfg(feature = "v8")]
pub type __split_buffer_size_layout_3df8 = __Cr___split_buffer_size_layout_1fc79<
    __Cr___split_buffer_03b59<DebugSideTableBuilder_EntryBuilder>,
    DebugSideTableBuilder_EntryBuilder,
>;

#[cfg(feature = "unittests")]
pub type __split_buffer_size_layout_cd98 =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<DebugSideTableEntry>, DebugSideTableEntry>;

#[cfg(feature = "v8")]
pub type __split_buffer_size_layout_b226 =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<WeakScriptHandle>, WeakScriptHandle>;

#[cfg(feature = "v8")]
pub type __split_buffer_size_layout_9ef1 = __Cr___split_buffer_size_layout_1fc79<
    __Cr___split_buffer_03b59<AdaptiveMap<WireBytesRef>>,
    AdaptiveMap<WireBytesRef>,
>;

#[cfg(feature = "v8")]
pub type __split_buffer_size_layout_f9c7 =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<CanonicalTypeIndex>, CanonicalTypeIndex>;

#[cfg(feature = "v8")]
pub type __split_buffer_size_layout_396e =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<CustomSectionOffset>, CustomSectionOffset>;

#[cfg(feature = "v8")]
pub type __split_buffer_size_layout_f3c9 = __Cr___split_buffer_size_layout_1fc79<
    __Cr___split_buffer_03b59<DebugInfoImpl_CachedDebuggingCode>,
    DebugInfoImpl_CachedDebuggingCode,
>;

#[cfg(feature = "v8")]
pub type __split_buffer_size_layout_04bf =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<DebugSideTable_Entry>, DebugSideTable_Entry>;

#[cfg(feature = "v8")]
pub type __split_buffer_size_layout_28b0 = __Cr___split_buffer_size_layout_1fc79<
    __Cr___split_buffer_03b59<DebugSideTable_Entry_Value>,
    DebugSideTable_Entry_Value,
>;

#[cfg(feature = "v8")]
pub type __split_buffer_size_layout_5ee9 =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<DeserializationUnit>, DeserializationUnit>;

#[cfg(feature = "unittests")]
pub type __split_buffer_size_layout_227f =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<FuzzBinopOp>, FuzzBinopOp>;

#[cfg(feature = "v8")]
pub type __split_buffer_size_layout_c69a =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<GlobalTraceEntry>, GlobalTraceEntry>;

#[cfg(feature = "v8")]
pub type __split_buffer_size_layout_baf2 =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<*mut InliningTree>, *mut InliningTree>;

#[cfg(feature = "testing")]
pub type __split_buffer_size_layout_a9dd = __Cr___split_buffer_size_layout_1fc79<
    __Cr___split_buffer_03b59<InstructionStatistics_Entry>,
    InstructionStatistics_Entry,
>;

#[cfg(feature = "v8")]
pub type __split_buffer_size_layout_d89d =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<LabelInfo>, LabelInfo>;

#[cfg(feature = "v8")]
pub type __split_buffer_size_layout_60a4 =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<MemoryTraceEntry>, MemoryTraceEntry>;

#[cfg(feature = "v8")]
pub type __split_buffer_size_layout_bd6a =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<ModuleTypeIndex>, ModuleTypeIndex>;

#[cfg(feature = "v8")]
pub type __split_buffer_size_layout_3f28 = __Cr___split_buffer_size_layout_1fc79<
    __Cr___split_buffer_03b59<MultiLineStringBuilder_Line>,
    MultiLineStringBuilder_Line,
>;

#[cfg(feature = "v8")]
pub type __split_buffer_size_layout_778a = __Cr___split_buffer_size_layout_1fc79<
    __Cr___split_buffer_03b59<NativeModule_CodeSpaceData>,
    NativeModule_CodeSpaceData,
>;

#[cfg(feature = "v8")]
pub type __split_buffer_size_layout_2479 = __Cr___split_buffer_size_layout_1fc79<
    __Cr___split_buffer_03b59<OffsetsProvider_RecGroup>,
    OffsetsProvider_RecGroup,
>;

#[cfg(feature = "v8")]
pub type __split_buffer_size_layout_68b8 =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<TypeDefinition>, TypeDefinition>;

#[cfg(feature = "v8")]
pub type __split_buffer_size_layout_3769 =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<UnpublishedWasmCode>, UnpublishedWasmCode>;

#[cfg(feature = "v8")]
pub type __split_buffer_size_layout_2eb9 =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<ValueType>, ValueType>;

#[cfg(feature = "v8")]
pub type __split_buffer_size_layout_30a8 =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<*mut WasmCode>, *mut WasmCode>;

#[cfg(feature = "v8")]
pub type __split_buffer_size_layout_04cf =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<WasmCompilationResult>, WasmCompilationResult>;

#[cfg(feature = "v8")]
pub type __split_buffer_size_layout_463d =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<WasmCompilationUnit>, WasmCompilationUnit>;

#[cfg(feature = "v8")]
pub type __split_buffer_size_layout_a902 =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<WasmDataSegment>, WasmDataSegment>;

#[cfg(feature = "v8")]
pub type __split_buffer_size_layout_02cb =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<WasmElemSegment>, WasmElemSegment>;

#[cfg(feature = "v8")]
pub type __split_buffer_size_layout_4909 =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<WasmExport>, WasmExport>;

#[cfg(feature = "v8")]
pub type __split_buffer_size_layout_e44f =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<WasmFunction>, WasmFunction>;

#[cfg(feature = "v8")]
pub type __split_buffer_size_layout_4084 = __Cr___split_buffer_size_layout_1fc79<
    __Cr___split_buffer_03b59<*mut WasmFunctionBuilder>,
    *mut WasmFunctionBuilder,
>;

#[cfg(feature = "v8")]
pub type __split_buffer_size_layout_f1cd =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<WasmGlobal>, WasmGlobal>;

#[cfg(feature = "v8")]
pub type __split_buffer_size_layout_f3e8 =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<WasmImport>, WasmImport>;

#[cfg(feature = "v8")]
pub type __split_buffer_size_layout_8cb9 =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<WasmInitExpr>, WasmInitExpr>;

#[cfg(feature = "v8")]
pub type __split_buffer_size_layout_f65f =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<WasmMemory>, WasmMemory>;

#[cfg(feature = "v8")]
pub type __split_buffer_size_layout_a075 =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<WasmStringRefLiteral>, WasmStringRefLiteral>;

#[cfg(feature = "v8")]
pub type __split_buffer_size_layout_ae24 =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<WasmTable>, WasmTable>;

#[cfg(feature = "v8")]
pub type __split_buffer_size_layout_c7cd =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<WasmTag>, WasmTag>;

#[cfg(feature = "v8")]
pub type __split_buffer_size_layout_8dd8 =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<WireBytesRef>, WireBytesRef>;

#[cfg(feature = "v8")]
pub type __split_buffer_size_layout_bfaa =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<ExportData>, ExportData>;

#[cfg(feature = "unittests")]
pub type __split_buffer_size_layout_acc1 =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<FieldType>, FieldType>;

#[cfg(feature = "unittests")]
pub type __Cr___split_buffer_size_layout_7fc1_47fc1 = __Cr___split_buffer_size_layout_1fc79<
    __Cr___split_buffer_03b59<crate::test_::unittests::wasm::type_canonicalization_fuzztest::Module>,
    crate::test_::unittests::wasm::type_canonicalization_fuzztest::Module,
>;

#[cfg(feature = "unittests")]
pub type __split_buffer_size_layout_79ff =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<RecursionGroup>, RecursionGroup>;

#[cfg(feature = "unittests")]
pub type __split_buffer_size_layout_0fa5 =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<SubType>, SubType>;

#[cfg(feature = "unittests")]
pub type __split_buffer_size_layout_6751 =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<ValType>, ValType>;

#[cfg(feature = "v8")]
pub type __split_buffer_size_layout_8212 = __Cr___split_buffer_size_layout_1fc79<
    __Cr___split_buffer_03b59<GarbageCollectionFullMainThreadIncrementalMark>,
    GarbageCollectionFullMainThreadIncrementalMark,
>;

#[cfg(feature = "v8")]
pub type __split_buffer_size_layout_d526 = __Cr___split_buffer_size_layout_1fc79<
    __Cr___split_buffer_03b59<GarbageCollectionFullMainThreadIncrementalSweep>,
    GarbageCollectionFullMainThreadIncrementalSweep,
>;

#[cfg(feature = "cctest")]
pub type __split_buffer_size_layout_4536 =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<Recorder_ContextId>, Recorder_ContextId>;

#[cfg(feature = "unittests")]
pub type __split_buffer_size_layout_d88f =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<WasmModuleCompiled>, WasmModuleCompiled>;

#[cfg(feature = "unittests")]
pub type __split_buffer_size_layout_43fc =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<WasmModuleDecoded>, WasmModuleDecoded>;

#[cfg(feature = "unittests")]
pub type __split_buffer_size_layout_c7cf =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<WasmModuleInstantiated>, WasmModuleInstantiated>;

#[cfg(feature = "v8")]
pub type __split_buffer_size_layout_99f0 = __Cr___split_buffer_size_layout_1fc79<
    __Cr___split_buffer_03b59<DefaultForegroundTaskRunner_DelayedEntry>,
    DefaultForegroundTaskRunner_DelayedEntry,
>;

#[cfg(feature = "v8")]
pub type __split_buffer_size_layout_29ed = __Cr___split_buffer_size_layout_1fc79<
    __Cr___split_buffer_03b59<*mut DefaultWorkerThreadsTaskRunner_WorkerThread>,
    *mut DefaultWorkerThreadsTaskRunner_WorkerThread,
>;

#[cfg(feature = "v8")]
pub type __split_buffer_size_layout_ca32 =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<*mut Sampler>, *mut Sampler>;

#[cfg(feature = "v8")]
pub type __split_buffer_size_layout_015d =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<ErrorSupport_Segment>, ErrorSupport_Segment>;

#[cfg(feature = "v8")]
pub type __split_buffer_size_layout_5241 =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<EnvelopeEncoder>, EnvelopeEncoder>;

#[cfg(feature = "v8")]
pub type __split_buffer_size_layout_8d36 =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<EntryMirror>, EntryMirror>;

#[cfg(feature = "v8")]
pub type __Cr___split_buffer_size_layout_2422_b58d1fcbf3b42422 =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<DisassemblyChunk>, DisassemblyChunk>;

#[cfg(feature = "v8")]
pub type __split_buffer_size_layout_036c =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<InternalPropertyMirror>, InternalPropertyMirror>;

#[cfg(feature = "v8")]
pub type __Cr___split_buffer_size_layout_4213_b4213 =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<PrivatePropertyMirror>, PrivatePropertyMirror>;

#[cfg(feature = "v8")]
pub type __split_buffer_size_layout_54b1 =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<PropertyMirror>, PropertyMirror>;

#[cfg(feature = "v8")]
pub type __split_buffer_size_layout_4428 =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<String16>, String16>;

#[cfg(feature = "v8")]
pub type __split_buffer_size_layout_b8d2 = __Cr___split_buffer_size_layout_1fc79<
    __Cr___split_buffer_03b59<*mut V8HeapProfilerAgentImpl_HeapSnapshotTask>,
    *mut V8HeapProfilerAgentImpl_HeapSnapshotTask,
>;

#[cfg(feature = "v8")]
pub type __split_buffer_size_layout_20a4 = __Cr___split_buffer_size_layout_1fc79<
    __Cr___split_buffer_03b59<V8ProfilerAgentImpl_ProfileDescriptor>,
    V8ProfilerAgentImpl_ProfileDescriptor,
>;

#[cfg(feature = "v8")]
pub type __split_buffer_size_layout_c3e2 =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<V8StackFrame>, V8StackFrame>;

#[cfg(feature = "v8")]
pub type __split_buffer_size_layout_119c =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<V8StackTraceId>, V8StackTraceId>;

#[cfg(feature = "testing")]
pub type __split_buffer_size_layout_123a =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<V8URLBreakpoint>, V8URLBreakpoint>;

#[cfg(feature = "v8")]
pub type __split_buffer_size_layout_991f = __Cr___split_buffer_size_layout_1fc79<
    __Cr___split_buffer_03b59<ValueParserHandler_ContainerState>,
    ValueParserHandler_ContainerState,
>;

#[cfg(feature = "v8")]
pub type __split_buffer_size_layout_0a84 =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<*mut DictionaryValue>, *mut DictionaryValue>;

#[cfg(feature = "v8")]
pub type __split_buffer_size_layout_2127 = __Cr___split_buffer_size_layout_1fc79<
    __Cr___split_buffer_03b59<Option<unsafe fn(*mut Isolate)>>,
    Option<unsafe fn(*mut Isolate)>,
>;

pub type __split_buffer_size_layout_2fe3 =
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<*mut rt::c_void>, *mut rt::c_void>;

impl<_SplitBuffer: Copy, _Tp: Copy> __Cr___split_buffer_size_layout_1fc79<_SplitBuffer, _Tp> {
    #[inline]
    pub unsafe fn new(__alloc: allocator<_Tp>) -> Self {
        Self {
            __front_cap_: std::ptr::null_mut::<_Tp>(),
            __begin_: std::ptr::null_mut::<_Tp>(),
            __size_: 0,
            __cap_: 0,
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn __front_cap(this: *mut Self) -> *mut _Tp { (*this).__front_cap_ }

    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut _Tp { (*this).__begin_ }

    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut _Tp { (*this).__begin_.add((*this).__size_) }

    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize { (*this).__cap_ }

    #[inline]
    pub unsafe fn __get_allocator(this: *mut Self) -> *mut allocator<_Tp> {
        &raw mut (*this).__front_cap_ as *mut allocator<_Tp>
    }

    #[inline]
    pub unsafe fn __set_data(this: *mut Self, __new_first: *mut _Tp) { (*this).__front_cap_ = __new_first; }

    #[inline]
    pub unsafe fn __set_valid_range(this: *mut Self, __new_begin: *mut _Tp, __new_end: *mut _Tp) {
        (*this).__begin_ = __new_begin;
        Self::__set_sentinel(this, __new_end);
    }

    #[inline]
    pub unsafe fn __set_sentinel(this: *mut Self, __new_end: *mut _Tp) {
        (*this).__size_ = rt::ptr_diff(__new_end, (*this).__begin_) as usize;
    }

    #[inline]
    pub unsafe fn __set_capacity(this: *mut Self, __new_capacity: usize) { (*this).__cap_ = __new_capacity; }

    #[inline]
    pub unsafe fn __front_spare(this: *const Self) -> usize {
        rt::ptr_diff((*this).__begin_, (*this).__front_cap_) as usize
    }

    #[inline]
    pub unsafe fn __back_spare(this: *const Self) -> usize {
        // `__cap_ - __end_` tells us the total number of spares when in size-mode. We need to remove
        // the __front_spare from the count.
        (*this).__cap_.wrapping_sub((*this).__size_).wrapping_sub(Self::__front_spare(this))
    }

    #[inline]
    pub unsafe fn __swap_without_allocator(this: *mut Self, __other: *mut Self) {
        __Cr_swap_T_T_41_4e003::<*mut _Tp>(&raw mut (*this).__front_cap_, &raw mut (*__other).__front_cap_);
        __Cr_swap_T_T_41_4e003::<*mut _Tp>(&raw mut (*this).__begin_, &raw mut (*__other).__begin_);
        __Cr_swap_T_T_41_4e003::<usize>(&raw mut (*this).__cap_, &raw mut (*__other).__cap_);
        __Cr_swap_T_T_41_4e003::<usize>(&raw mut (*this).__size_, &raw mut (*__other).__size_);
    }

    #[inline]
    pub unsafe fn __swap_layouts(this: *mut Self, __begin: *mut *mut _Tp, __size: *mut usize, __capacity: *mut usize) {
        __Cr_swap_T_T_41_4e003::<*mut _Tp>(&raw mut (*this).__begin_, __begin);
        __Cr_swap_T_T_41_4e003::<usize>(&raw mut (*this).__size_, __size);
        __Cr_swap_T_T_41_4e003::<usize>(&raw mut (*this).__cap_, __capacity);
    }

    /// Relocates the objects in the range `[__first, __first + __n)` to the front of the buffer, then
    /// swaps `__first`, `__n`, and `__capacity` with `__begin_`, `__size_`, and `__capacity_`,
    /// respectively.
    ///
    /// Precondition: `__front_spare() == __n`.
    /// Exceptions: This function has a strong exception guarantee.
    #[inline]
    pub unsafe fn __Cr___relocate_T_usize_ref_usize_ref_5dc39(
        this: *mut Self,
        __first: *mut *mut _Tp,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last = (*__first).add(*__n);
        __Cr___uninitialized_allocator_relocate_T_T_T_T_402_f3133::<allocator<_Tp>, _Tp>(
            &raw mut (*this).__front_cap_ as *mut allocator<_Tp>,
            *__first,
            last,
            new_begin,
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }

    #[inline]
    pub unsafe fn __Cr___relocate_T_usize_ref_usize_ref_79977(
        this: *mut Self,
        __first: *mut *mut _Tp,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last = (*__first).add(*__n);
        __Cr___uninitialized_allocator_relocate_T_T_T_T_402_bff0f::<_Tp>(
            &raw mut (*this).__front_cap_ as *mut allocator<_Tp>,
            *__first,
            last,
            new_begin,
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }

    /// Relocates the objects in the range `[__first, __pivot)` to the front of the buffer, the
    /// objects in `[__pivot, __first + __n)` to the back of the buffer, then swaps `__first`, `__n`,
    /// and `__capacity` with `__begin_`, `__size_`, and `__capacity_`, respectively.
    ///
    /// Preconditions:
    ///   * `__front_spare() == __pivot - __first`
    ///   * `__back_spare() == __last - __pivot`
    /// Exceptions: This function has a strong exception guarantee if `__first == __pivot` or
    /// `__first + __n == __pivot`.
    #[inline]
    pub unsafe fn __Cr___relocate_with_pivot_T_T_usize_ref_usize_ref_e070b(
        this: *mut Self,
        __pivot: *mut _Tp,
        __first: *mut *mut _Tp,
        __n: *mut usize,
        __capacity: *mut usize,
    ) -> *mut _Tp {
        let result = (*this).__begin_;
        let last = (*__first).add(*__n);
        // We relocate elements in reverse order to ensure that a throwing relocation operation leaves the
        // buffer in a valid state.
        __Cr___uninitialized_allocator_relocate_T_T_T_T_402_f3133::<allocator<_Tp>, _Tp>(
            &raw mut (*this).__front_cap_ as *mut allocator<_Tp>,
            __pivot,
            last,
            Self::end(this),
        );
        let relocated_so_far: isize = rt::ptr_diff(last, __pivot);
        (*this).__size_ = (*this).__size_.wrapping_add(relocated_so_far as usize);
        *__n = (*__n).wrapping_sub(relocated_so_far as usize); // The objects in [__pivot, __last) have been destroyed by relocating them.
        let new_begin = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        __Cr___uninitialized_allocator_relocate_T_T_T_T_402_f3133::<allocator<_Tp>, _Tp>(
            &raw mut (*this).__front_cap_ as *mut allocator<_Tp>,
            *__first,
            __pivot,
            new_begin,
        );
        (*this).__begin_ = new_begin;
        (*this).__size_ = (*this).__size_.wrapping_add(*__n);
        *__n = 0; // All the objects have been destroyed by relocating them.
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
        result
    }
}

impl<_Tp: Copy, _Allocator: Copy> __Cr___split_buffer_size_layout_e9f3f<_Tp, _Allocator> {
    #[inline]
    pub unsafe fn new(__alloc: _Allocator) -> Self {
        Self {
            __front_cap_: std::ptr::null_mut::<_Tp>(),
            __begin_: std::ptr::null_mut::<_Tp>(),
            __size_: 0,
            __cap_: 0,
            __alloc_: __alloc,
        }
    }

    #[inline]
    pub unsafe fn __front_cap(this: *mut Self) -> *mut _Tp { (*this).__front_cap_ }

    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut _Tp { (*this).__begin_ }

    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut _Tp { (*this).__begin_.add((*this).__size_) }

    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize { (*this).__cap_ }

    #[inline]
    pub unsafe fn __get_allocator(this: *mut Self) -> *mut _Allocator { &raw mut (*this).__alloc_ }

    #[inline]
    pub unsafe fn __set_data(this: *mut Self, __new_first: *mut _Tp) { (*this).__front_cap_ = __new_first; }

    #[inline]
    pub unsafe fn __set_valid_range(this: *mut Self, __new_begin: *mut _Tp, __new_end: *mut _Tp) {
        (*this).__begin_ = __new_begin;
        Self::__set_sentinel(this, __new_end);
    }

    #[inline]
    pub unsafe fn __set_sentinel(this: *mut Self, __new_end: *mut _Tp) {
        (*this).__size_ = rt::ptr_diff(__new_end, (*this).__begin_) as usize;
    }

    #[inline]
    pub unsafe fn __set_capacity(this: *mut Self, __new_capacity: usize) { (*this).__cap_ = __new_capacity; }

    #[inline]
    pub unsafe fn __swap_layouts(this: *mut Self, __begin: *mut *mut _Tp, __size: *mut usize, __capacity: *mut usize) {
        __Cr_swap_T_T_41_4e003::<*mut _Tp>(&raw mut (*this).__begin_, __begin);
        __Cr_swap_T_T_41_4e003::<usize>(&raw mut (*this).__size_, __size);
        __Cr_swap_T_T_41_4e003::<usize>(&raw mut (*this).__cap_, __capacity);
    }

    #[inline]
    pub unsafe fn __relocate(this: *mut Self, __first: *mut *mut _Tp, __n: *mut usize, __capacity: *mut usize) {
        let new_begin = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last = (*__first).add(*__n);
        __Cr___uninitialized_allocator_relocate_T_T_T_T_402_f3133::<_Allocator, _Tp>(
            &raw mut (*this).__alloc_,
            *__first,
            last,
            new_begin,
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy>
    __Cr___split_buffer_size_layout_1fc79<
        __Cr___split_buffer_03b59<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>,
        DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
    >
{
    #[inline]
    pub unsafe fn __Cr___relocate_T_usize_ref_usize_ref_ca197(
        this: *mut Self,
        __first: *mut *mut DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last = (*__first).add(*__n);
        __Cr___uninitialized_allocator_relocate_T_T_T_T_402_1a4a9::<T>(
            &raw mut (*this).__front_cap_ as *mut allocator<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>,
            *__first,
            last,
            new_begin,
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }

    #[inline]
    pub unsafe fn __Cr___relocate_with_pivot_T_T_usize_ref_usize_ref_b02dd(
        this: *mut Self,
        __pivot: *mut DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
        __first: *mut *mut DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
        __n: *mut usize,
        __capacity: *mut usize,
    ) -> *mut DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>> {
        let result = (*this).__begin_;
        let last = (*__first).add(*__n);
        // We relocate elements in reverse order to ensure that a throwing relocation operation leaves the
        // buffer in a valid state.
        __Cr___uninitialized_allocator_relocate_T_T_T_T_402_1a4a9::<T>(
            &raw mut (*this).__front_cap_ as *mut allocator<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>,
            __pivot,
            last,
            Self::end(this),
        );
        let relocated_so_far: isize = rt::ptr_diff(last, __pivot);
        (*this).__size_ = (*this).__size_.wrapping_add(relocated_so_far as usize);
        *__n = (*__n).wrapping_sub(relocated_so_far as usize); // The objects in [__pivot, __last) have been destroyed by relocating them.
        let new_begin = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        __Cr___uninitialized_allocator_relocate_T_T_T_T_402_1a4a9::<T>(
            &raw mut (*this).__front_cap_ as *mut allocator<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>,
            *__first,
            __pivot,
            new_begin,
        );
        (*this).__begin_ = new_begin;
        (*this).__size_ = (*this).__size_.wrapping_add(*__n);
        *__n = 0; // All the objects have been destroyed by relocating them.
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
        result
    }
}

impl<_Tp: Copy> __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<_Tp>, _Tp> {
    #[inline]
    pub unsafe fn __Cr___relocate_T_usize_ref_usize_ref_05849(
        this: *mut Self,
        __first: *mut *mut _Tp,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last = (*__first).add(*__n);
        __Cr___uninitialized_allocator_relocate_T_T_T_T_402_9d3c7::<_Tp>(
            &raw mut (*this).__front_cap_ as *mut allocator<_Tp>,
            *__first,
            last,
            new_begin,
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

impl<T: Copy>
    __Cr___split_buffer_size_layout_1fc79<
        __Cr___split_buffer_03b59<__Cr_list_f801f<T, allocator<T>>>,
        __Cr_list_f801f<T, allocator<T>>,
    >
{
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn __Cr___relocate_T_usize_ref_usize_ref_c5b79(
        this: *mut Self,
        __first: *mut *mut __Cr_list_f801f<T, allocator<T>>,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last = (*__first).add(*__n);
        __Cr___uninitialized_allocator_relocate_T_T_T_T_402_e3093::<T>(
            &raw mut (*this).__front_cap_ as *mut allocator<__Cr_list_f801f<T, allocator<T>>>,
            *__first,
            last,
            new_begin,
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

#[cfg(feature = "testing")]
impl<T: Copy, U: Copy>
    __Cr___split_buffer_size_layout_1fc79<
        __Cr___split_buffer_03b59<ParameterizedTestSuiteInfo_InstantiationInfo<T, U>>,
        ParameterizedTestSuiteInfo_InstantiationInfo<T, U>,
    >
{
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn __relocate_InstantiationInfo_ptr_ref(
        this: *mut Self,
        __first: *mut *mut ParameterizedTestSuiteInfo_InstantiationInfo<T, U>,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last = (*__first).add(*__n);
        __uninitialized_allocator_relocate_allocator_InstantiationInfo_ref::<T, U>(
            &raw mut (*this).__front_cap_ as *mut allocator<ParameterizedTestSuiteInfo_InstantiationInfo<T, U>>,
            *__first,
            last,
            new_begin,
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<Global<T>>, Global<T>> {
    #[inline]
    pub unsafe fn __Cr___relocate_T_usize_ref_usize_ref_69663(
        this: *mut Self,
        __first: *mut *mut Global<T>,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last = (*__first).add(*__n);
        __Cr___uninitialized_allocator_relocate_T_T_T_T_402_90275::<T>(
            &raw mut (*this).__front_cap_ as *mut allocator<Global<T>>,
            *__first,
            last,
            new_begin,
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

impl __split_buffer_size_layout_4cbd {
    #[inline]
    pub unsafe fn __relocate_SharedLibraryAddress_ptr_ref(
        this: *mut Self,
        __first: *mut *mut OS_SharedLibraryAddress,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last = (*__first).add(*__n);
        __uninitialized_allocator_relocate_921f(
            &raw mut (*this).__front_cap_ as *mut allocator<OS_SharedLibraryAddress>,
            *__first,
            last,
            new_begin,
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

#[cfg(feature = "v8")]
impl<T: Copy>
    __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<ChunkedStream_Chunk<T>>, ChunkedStream_Chunk<T>>
{
    #[inline]
    pub unsafe fn __Cr___relocate_Chunk_ptr_ref_usize_ref_usize_ref_5cbf9(
        this: *mut Self,
        __first: *mut *mut ChunkedStream_Chunk<T>,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last = (*__first).add(*__n);
        __Cr___uninitialized_allocator_relocate_allocator_Chunk_ref_Chunk_ptr_Chunk_ptr_Chunk_p_6fdbd::<T>(
            &raw mut (*this).__front_cap_ as *mut allocator<ChunkedStream_Chunk<T>>,
            *__first,
            last,
            new_begin,
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

#[cfg(feature = "tests")]
impl<T: Copy> __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<Collector_Chunk<T>>, Collector_Chunk<T>> {
    #[inline]
    pub unsafe fn __Cr___relocate_Chunk_ptr_ref_usize_ref_usize_ref_59ec3(
        this: *mut Self,
        __first: *mut *mut Collector_Chunk<T>,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last = (*__first).add(*__n);
        __Cr___uninitialized_allocator_relocate_allocator_Chunk_ref_Chunk_ptr_Chunk_ptr_Chunk_p_263cd::<T>(
            &raw mut (*this).__front_cap_ as *mut allocator<Collector_Chunk<T>>,
            *__first,
            last,
            new_begin,
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

#[cfg(feature = "v8")]
impl<T: Copy>
    __Cr___split_buffer_size_layout_1fc79<
        __Cr___split_buffer_03b59<JsonParser_JsonContinuation<T>>,
        JsonParser_JsonContinuation<T>,
    >
{
    #[inline]
    pub unsafe fn __relocate_JsonContinuation_ptr_ref(
        this: *mut Self,
        __first: *mut *mut JsonParser_JsonContinuation<T>,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last = (*__first).add(*__n);
        __uninitialized_allocator_relocate_allocator_JsonContinuation_ref::<T>(
            &raw mut (*this).__front_cap_ as *mut allocator<JsonParser_JsonContinuation<T>>,
            *__first,
            last,
            new_begin,
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

impl __split_buffer_size_layout_344a {
    #[inline]
    pub unsafe fn __Cr___relocate_with_pivot_T_T_usize_ref_usize_ref_d50b9(
        this: *mut Self,
        __pivot: *mut u8,
        __first: *mut *mut u8,
        __n: *mut usize,
        __capacity: *mut usize,
    ) -> *mut u8 {
        let result = (*this).__begin_;
        let last = (*__first).add(*__n);
        // We relocate elements in reverse order to ensure that a throwing relocation operation leaves the
        // buffer in a valid state.
        __Cr___uninitialized_allocator_relocate_T_T_T_T_402_bff0f::<u8>(
            &raw mut (*this).__front_cap_ as *mut allocator<u8>,
            __pivot,
            last,
            Self::end(this),
        );
        let relocated_so_far: isize = rt::ptr_diff(last, __pivot);
        (*this).__size_ = (*this).__size_.wrapping_add(relocated_so_far as usize);
        *__n = (*__n).wrapping_sub(relocated_so_far as usize); // The objects in [__pivot, __last) have been destroyed by relocating them.
        let new_begin = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        __Cr___uninitialized_allocator_relocate_T_T_T_T_402_bff0f::<u8>(
            &raw mut (*this).__front_cap_ as *mut allocator<u8>,
            *__first,
            __pivot,
            new_begin,
        );
        (*this).__begin_ = new_begin;
        (*this).__size_ = (*this).__size_.wrapping_add(*__n);
        *__n = 0; // All the objects have been destroyed by relocating them.
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
        result
    }
}

/// `__split_buffer` is a contiguous array data structure. It may hold spare capacity at both ends of
/// the sequence. This allows for a `__split_buffer` to grow from both the front and the back without
/// relocating its contents until it runs out of room. This characteristic sets it apart from
/// `std::vector`, which only holds spare capacity at its end. As such, `__split_buffer` is useful
/// for implementing both `std::vector` and `std::deque`.
///
/// The sequence is stored as a contiguous chunk of memory delimited by the following "pointers" (`o` denotes
/// uninitialized memory and `x` denotes a valid object):
///
///     |oooooooooooooooooooxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxoooooooooooooooooooooooo|
///      ^                  ^                                    ^                       ^
///  __front_cap_        __begin_                              __end_               __back_cap_
///
/// The range [__front_cap_, __begin_) contains uninitialized memory. It is referred to as the "front spare capacity".
/// The range [__begin_, __end_) contains valid objects. It is referred to as the "valid range".
/// The range [__end_, __back_cap_) contains uninitialized memory. It is referred to as the "back spare capacity".
///
/// The layout of `__split_buffer` is determined by the `_Layout` template template parameter. This
/// `_Layout` allows the above pointers to be stored as different representations, such as integer
/// offsets. A layout class template must provide the following interface:
///
///    template<class _Tp, class _Allocator, class _Layout>
///    class __layout {
///    protected:
///      using value_type                     = _Tp;
///      using allocator_type                 = _Allocator;
///      using __alloc_traits                 = allocator_traits<allocator_type>;
///      using reference                      = value_type&;
///      using const_reference                = const value_type&;
///      using size_type                      = typename __alloc_traits::size_type;
///      using difference_type                = typename __alloc_traits::difference_type;
///      using pointer                        = typename __alloc_traits::pointer;
///      using const_pointer                  = typename __alloc_traits::const_pointer;
///      using iterator                       = pointer;
///      using const_iterator                 = const_pointer;
///      using __sentinel_type                = /* type that represents the layout's sentinel */;
///
///    public:
///      __layout() = default;
///      explicit __layout(const allocator_type&);
///
///      pointer __front_cap();
///      const_pointer __front_cap() const;
///
///      pointer begin();
///      const_pointer begin() const;
///
///      pointer end();
///      pointer end() const;
///
///      size_type size() const;
///      bool empty() const;
///      size_type capacity() const;
///
///      allocator_type& __get_allocator();
///      allocator_type const& __get_allocator() const;
///
///      __sentinel_type __raw_sentinel() const;
///      __sentinel_type __raw_capacity() const;
///
///      void __set_data(pointer);
///      void __set_valid_range(pointer __begin, pointer __end);
///      void __set_valid_range(pointer __begin, size_type __size);
///      void __set_sentinel(pointer __end);
///      void __set_sentinel(size_type __size);
///
///      void __set_capacity(size_type __capacity);
///      void __set_capacity(pointer __capacity);
///
///      size_type __front_spare() const;
///      size_type __back_spare() const;
///
///      reference back();
///      const_reference back() const;
///
///      template<class _OtherLayout>
///      void __swap_without_allocator(_OtherLayout&);
///      void swap(__layout&);
///
///      void __reset();
///      void __copy_without_alloc(__layout const&);
///    };
///
#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___split_buffer_03b59<_Tp> {
    pub base: __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<_Tp>, _Tp>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___split_buffer_1b0b7<_Tp> {
    pub base: __Cr___split_buffer_pointer_layout_dd893<_Tp>,
}

#[cfg(feature = "unittests")]
pub type __split_buffer_AnyInvocable_fn_7b9a = __Cr___split_buffer_03b59<AnyInvocable<Impl<CoreImpl_0_void_ce91>>>;

#[cfg(feature = "unittests")]
pub type __split_buffer_7d83 =
    __Cr___split_buffer_03b59<BasicCrossThreadPersistent<GCed, StrongCrossThreadPersistentPolicy>>;

#[cfg(feature = "unittests")]
pub type __split_buffer_e277 =
    __Cr___split_buffer_03b59<BasicCrossThreadPersistent<GCed, WeakCrossThreadPersistentPolicy>>;

#[cfg(feature = "unittests")]
pub type __split_buffer_cea7 = __Cr___split_buffer_03b59<BasicPersistent<GCed, StrongPersistentPolicy>>;

#[cfg(feature = "unittests")]
pub type __split_buffer_8334 = __Cr___split_buffer_03b59<BasicPersistent<GCed, WeakPersistentPolicy>>;

#[cfg(feature = "unittests")]
pub type __split_buffer_5b4d = __Cr___split_buffer_03b59<BasicPersistent<EphemeronKey, StrongPersistentPolicy>>;

#[cfg(feature = "v8")]
pub type __split_buffer_4cba = __Cr___split_buffer_03b59<BasicPersistent<MicrotaskQueue, WeakPersistentPolicy>>;

#[cfg(feature = "unittests")]
pub type __split_buffer_e7e6 = __Cr___split_buffer_03b59<DictionaryEntry<basic_string<i8>>>;

#[cfg(feature = "v8")]
pub type __split_buffer_Local_fcd1 = __Cr___split_buffer_03b59<Worklist_Local<Tagged_HeapObject, 64>>;

#[cfg(feature = "v8")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___split_buffer_f8d29<_Tp> {
    pub base: __Cr___split_buffer_pointer_layout_422cf<_Tp>,
}

#[cfg(feature = "v8")]
impl<T: Copy> rt::Destroy for __Cr___split_buffer_f8d29<*mut T> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_f8d29<*mut T>) { __Cr___split_buffer_f8d29::<*mut T>::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___split_buffer_70ae5<_Tp, _Allocator> {
    pub base: __Cr___split_buffer_size_layout_e9f3f<_Tp, _Allocator>,
}

#[cfg(feature = "unittests")]
pub type __split_buffer_i32_1aae = __Cr___split_buffer_70ae5<i32, RecyclingZoneAllocator<i32>>;

#[cfg(feature = "unittests")]
pub type __split_buffer_i32_9647 = __Cr___split_buffer_70ae5<i32, ZoneAllocator<i32>>;

pub type __split_buffer_array_i32_4_bb3b = __Cr___split_buffer_03b59<__Cr_array_b7f31<i32, 4>>;

pub type __split_buffer_array_u8_16_a329 = __Cr___split_buffer_03b59<__Cr_array_b7f31<u8, 16>>;

#[cfg(feature = "unittests")]
pub type __split_buffer_optional_ASTNode_dbb1 =
    __Cr___split_buffer_03b59<__Cr_optional_695cf<ASTNode, __optional_move_base_ASTNode_0>>;

pub type __split_buffer_pair_i8_i8_2acf = __Cr___split_buffer_03b59<pair<i8, i8>>;

pub type __split_buffer_7e35 = __Cr___split_buffer_03b59<pair<*const i8, i32>>;

#[cfg(feature = "redline")]
pub type __split_buffer_c31a = __Cr___split_buffer_03b59<pair<*const BuiltinGlobal, *const BuiltinFunction>>;

#[cfg(feature = "v8")]
pub type __split_buffer_fc4a = __Cr___split_buffer_f8d29<*mut pair<*const PendingAssessment, i32>>;

pub type __split_buffer_deef = __Cr___split_buffer_03b59<pair<*const rt::c_void, *const rt::c_void>>;

#[cfg(feature = "unittests")]
pub type __split_buffer_c6b7 = __Cr___split_buffer_03b59<pair<*mut HeapObjectHeader, bool>>;

pub type __split_buffer_pair_f64_usize_4792 = __Cr___split_buffer_03b59<pair<f64, usize>>;

pub type __split_buffer_pair_i32_i32_c30a = __Cr___split_buffer_03b59<pair<i32, i32>>;

pub type __split_buffer_pair_i32_usize_e340 = __Cr___split_buffer_03b59<pair<i32, usize>>;

#[cfg(feature = "v8")]
pub type __split_buffer_bd57 = __Cr___split_buffer_03b59<pair<i32, *mut Label>>;

#[cfg(feature = "v8")]
pub type __split_buffer_1bda = __Cr___split_buffer_03b59<pair<i32, *mut ValueNode>>;

#[cfg(feature = "v8")]
pub type __split_buffer_abb0 = __Cr___split_buffer_03b59<pair<i32, String16>>;

#[cfg(feature = "v8")]
pub type __split_buffer_46fe = __Cr___split_buffer_1b0b7<*mut pair<i32, V8StackTraceId>>;

#[cfg(feature = "redline")]
pub type __split_buffer_51ae = __Cr___split_buffer_03b59<pair<Builder_Slot, *mut Statement>>;

impl rt::Destroy for __Cr___split_buffer_03b59<pair_const_string_const_string> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<pair_const_string_const_string>) {
        __Cr___split_buffer_03b59::<pair_const_string_const_string>::__Cr_dtor_9e5c4(this)
    }
}

pub type __split_buffer_pair_u32_f64_9e20 = __Cr___split_buffer_03b59<pair<u32, f64>>;

pub type __split_buffer_pair_u32_u8_cbd1 = __Cr___split_buffer_03b59<pair<u32, u8>>;

pub type __split_buffer_pair_u32_u32_7662 = __Cr___split_buffer_03b59<pair<u32, u32>>;

pub type __split_buffer_3058 = __Cr___split_buffer_03b59<pair<usize, *const i8>>;

pub type __split_buffer_pair_usize_i32_0156 = __Cr___split_buffer_03b59<pair<usize, i32>>;

pub type __split_buffer_pair_usize_u32_714f = __Cr___split_buffer_03b59<pair<usize, u32>>;

pub type __split_buffer_4b9f = __Cr___split_buffer_1b0b7<*mut pair<usize, usize>>;

pub type __split_buffer_pair_usize_usize_1f82 = __Cr___split_buffer_03b59<pair<usize, usize>>;

#[cfg(feature = "v8")]
pub type __split_buffer_a552 = __Cr___split_buffer_03b59<pair<usize, *mut crate::src::heap::normal_page::NormalPage>>;

#[cfg(feature = "v8")]
pub type __split_buffer_eb1c =
    __Cr___split_buffer_03b59<pair<*mut GlobalHandles_Node, GlobalHandles_PendingPhantomCallback>>;

#[cfg(feature = "v8")]
pub type __split_buffer_5486 = __Cr___split_buffer_03b59<pair<ParallelWorkItem, *mut MutablePage>>;

#[cfg(feature = "v8")]
pub type __split_buffer_3247 = __Cr___split_buffer_03b59<
    pair<*mut crate::src::ast::variables::Variable, *mut crate::src::ast::variables::Variable>,
>;

#[cfg(feature = "v8")]
pub type __split_buffer_6c13 = __Cr___split_buffer_03b59<pair<*mut VariableProxy, i32>>;

#[cfg(feature = "unittests")]
pub type __split_buffer_48de = __Cr___split_buffer_03b59<pair<LocationOperand, LocationOperand>>;

#[cfg(feature = "torque_base")]
pub type __split_buffer_c685 = __Cr___split_buffer_03b59<pair<SourcePosition, SourcePosition>>;

#[cfg(feature = "torque_base")]
pub type __split_buffer_3112 = __Cr___split_buffer_03b59<pair<*mut TorqueMacro, SourceId>>;

#[cfg(feature = "testing")]
pub type __split_buffer_b02f = __Cr___split_buffer_03b59<pair<WasmValue, WasmValue>>;

#[cfg(feature = "v8")]
pub type __split_buffer_9d88 =
    __Cr___split_buffer_1b0b7<*mut pair<DefaultForegroundTaskRunner_Nestability, __Cr_unique_ptr_Task_abff1>>;

#[cfg(feature = "v8")]
pub type __split_buffer_42a7 = __Cr___split_buffer_03b59<pair<String16, unique_ptr_DictionaryValue>>;

#[cfg(feature = "redline")]
pub type __split_buffer_ProgramPtr_bd7f = __Cr___split_buffer_03b59<shared_ptr<Program, *const Program>>;

#[cfg(feature = "v8")]
pub type __split_buffer_be6a = __Cr___split_buffer_03b59<shared_ptr<Global<crate::include::v8_value::Value>>>;

pub type __split_buffer_span_const_i8_c8cd = __Cr___split_buffer_03b59<__Cr_span_af3c9<i8, *const i8>>;

#[cfg(feature = "v8")]
pub type __split_buffer_ssub_match_35cc = __Cr___split_buffer_03b59<sub_match<__wrap_iter<*const i8>>>;

impl rt::Destroy for __Cr___split_buffer_1b0b7<*mut basic_string<i8>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_1b0b7<*mut basic_string<i8>>) {
        __Cr___split_buffer_1b0b7::<*mut basic_string<i8>>::__Cr_dtor_483f1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<basic_string<i8>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<basic_string<i8>>) {
        __Cr___split_buffer_03b59::<basic_string<i8>>::__Cr_dtor_bee85(this)
    }
}

pub type __split_buffer_string_view_d355 = __Cr___split_buffer_03b59<basic_string_view<i8, char_traits_i8>>;

pub type __split_buffer_tuple_string_6d62 = __Cr___split_buffer_03b59<__Cr_tuple_39ed7<basic_string<i8>>>;

#[cfg(feature = "unittests")]
pub type __split_buffer_21ff = __Cr___split_buffer_03b59<__Cr_tuple_39ed7<__Cr_tuple_39ed7<CopyableAny>>>;

pub type __split_buffer_9206 = __Cr___split_buffer_03b59<__Cr_tuple_39ed7<__Cr_tuple_39ed7<usize>>>;

#[cfg(feature = "unittests")]
pub type __split_buffer_Matcher_u8_ref_4f84 = __Cr___split_buffer_03b59<Matcher<*const u8, u8>>;

#[cfg(feature = "unittests")]
pub type __split_buffer_Matcher_u32_ref_1a64 = __Cr___split_buffer_03b59<Matcher<*const u32, u32>>;

#[cfg(feature = "unittests")]
pub type __split_buffer_Matcher_u16_ref_0fb9 = __Cr___split_buffer_03b59<Matcher<*const u16, u16>>;

#[cfg(feature = "unittests")]
pub type __split_buffer_fe6c = __Cr___split_buffer_03b59<Matcher<*const *mut BasicBlock, *mut BasicBlock>>;

#[cfg(feature = "unittests")]
pub type __split_buffer_b19e = __Cr___split_buffer_03b59<
    Matcher<*const *mut crate::src::compiler::node::Node, *mut crate::src::compiler::node::Node>,
>;

#[cfg(feature = "unittests")]
pub type __split_buffer_2248 =
    __Cr___split_buffer_03b59<ParameterizedTestSuiteInfo_InstantiationInfo<RandomNumberGeneratorTest, i32>>;

#[cfg(feature = "unittests")]
pub type __split_buffer_e32f = __Cr___split_buffer_03b59<
    ParameterizedTestSuiteInfo_InstantiationInfo<BytecodeVerifierForbiddenRuntimeFunctionTest, Runtime_FunctionId>,
>;

#[cfg(feature = "unittests")]
pub type __split_buffer_4126 = __Cr___split_buffer_03b59<
    ParameterizedTestSuiteInfo_InstantiationInfo<ExperimentalFlagImplicationTest, FlagAndName>,
>;

#[cfg(feature = "unittests")]
pub type __split_buffer_1124 = __Cr___split_buffer_03b59<
    ParameterizedTestSuiteInfo_InstantiationInfo<MicrotaskQueueTest, MicrotaskQueueTestConfig>,
>;

#[cfg(feature = "unittests")]
pub type __split_buffer_9465 = __Cr___split_buffer_03b59<
    ParameterizedTestSuiteInfo_InstantiationInfo<SlotConstraintTest, tuple_ParameterType_i32>,
>;

#[cfg(feature = "unittests")]
pub type __split_buffer_19a6 =
    __Cr___split_buffer_03b59<ParameterizedTestSuiteInfo_InstantiationInfo<CommonSharedOperatorTest, SharedOperator>>;

#[cfg(feature = "unittests")]
pub type __split_buffer_542d = __Cr___split_buffer_03b59<
    ParameterizedTestSuiteInfo_InstantiationInfo<
        JSSharedOperatorTest,
        crate::test_::unittests::compiler::js_operator_unittest::SharedOperator,
    >,
>;

#[cfg(feature = "unittests")]
pub type __split_buffer_3f36 =
    __Cr___split_buffer_03b59<ParameterizedTestSuiteInfo_InstantiationInfo<MachineLoadOperatorTest, tuple_ce01>>;

#[cfg(feature = "unittests")]
pub type __split_buffer_58e8 =
    __Cr___split_buffer_03b59<ParameterizedTestSuiteInfo_InstantiationInfo<MachineStoreOperatorTest, tuple_d5eb>>;

#[cfg(feature = "unittests")]
pub type __split_buffer_9666 = __Cr___split_buffer_03b59<
    ParameterizedTestSuiteInfo_InstantiationInfo<SimplifiedElementAccessOperatorTest, ElementAccess>,
>;

#[cfg(feature = "unittests")]
pub type __split_buffer_320a =
    __Cr___split_buffer_03b59<ParameterizedTestSuiteInfo_InstantiationInfo<SimplifiedPureOperatorTest, PureOperator>>;

#[cfg(feature = "unittests")]
pub type __split_buffer_45cf = __Cr___split_buffer_03b59<
    ParameterizedTestSuiteInfo_InstantiationInfo<LoopUnrollingAnalyzerSmallLoopTest, BoundedLoop>,
>;

#[cfg(feature = "unittests")]
pub type __split_buffer_4169 = __Cr___split_buffer_03b59<
    ParameterizedTestSuiteInfo_InstantiationInfo<LoopUnrollingAnalyzerPartialUnrollTest, BoundedPartialLoop>,
>;

#[cfg(feature = "unittests")]
pub type __split_buffer_ba90 = __Cr___split_buffer_03b59<
    ParameterizedTestSuiteInfo_InstantiationInfo<TurboshaftInstructionSelectorTestWithParam_MachineType, MachineType>,
>;

#[cfg(feature = "unittests")]
pub type __split_buffer_7ca7 = __Cr___split_buffer_03b59<
    ParameterizedTestSuiteInfo_InstantiationInfo<
        TurboshaftInstructionSelectorChangeUint32ToUint64Test,
        BinaryOperation,
    >,
>;

#[cfg(feature = "unittests")]
pub type __split_buffer_46fb = __Cr___split_buffer_03b59<
    ParameterizedTestSuiteInfo_InstantiationInfo<
        TurboshaftInstructionSelectorChangeInt32ToInt64Test,
        LoadWithToInt64Extension,
    >,
>;

#[cfg(feature = "unittests")]
pub type __split_buffer_08cd = __Cr___split_buffer_03b59<
    ParameterizedTestSuiteInfo_InstantiationInfo<
        TurboshaftInstructionSelectorElidedChangeUint32ToUint64Test,
        MachInst2,
    >,
>;

#[cfg(feature = "unittests")]
pub type __split_buffer_932d = __Cr___split_buffer_03b59<
    ParameterizedTestSuiteInfo_InstantiationInfo<TurboshaftInstructionSelectorMemoryAccessTest, MemoryAccess>,
>;

#[cfg(feature = "unittests")]
pub type __split_buffer_005b = __Cr___split_buffer_03b59<
    ParameterizedTestSuiteInfo_InstantiationInfo<TurboshaftInstructionSelectorAddSub128Test, AddOrSub128>,
>;

#[cfg(feature = "unittests")]
pub type __split_buffer_7d6a = __Cr___split_buffer_03b59<
    ParameterizedTestSuiteInfo_InstantiationInfo<TurboshaftInstructionSelectorSIMDArchShuffleTest, ArchShuffle>,
>;

#[cfg(feature = "unittests")]
pub type __split_buffer_6496 = __Cr___split_buffer_03b59<
    ParameterizedTestSuiteInfo_InstantiationInfo<TurboshaftInstructionSelectorBranchIfOverflowTest, OverflowBinopOp>,
>;

#[cfg(feature = "unittests")]
pub type __split_buffer_2fc5 = __Cr___split_buffer_03b59<
    ParameterizedTestSuiteInfo_InstantiationInfo<
        TurboshaftInstructionSelectorSIMDShuffleWithZeroInputTest,
        ShuffleWithZeroInput,
    >,
>;

#[cfg(feature = "unittests")]
pub type __split_buffer_451a = __Cr___split_buffer_03b59<
    ParameterizedTestSuiteInfo_InstantiationInfo<
        TurboshaftInstructionSelectorSIMDSwizzleConstantTest,
        SwizzleConstants,
    >,
>;

#[cfg(feature = "unittests")]
pub type __split_buffer_05e1 =
    __Cr___split_buffer_03b59<ParameterizedTestSuiteInfo_InstantiationInfo<BytecodeGeneratorTest, path>>;

#[cfg(feature = "unittests")]
pub type __split_buffer_fc3a =
    __Cr___split_buffer_03b59<ParameterizedTestSuiteInfo_InstantiationInfo<SourcePositionTest, tuple_i32_TestCaseData>>;

#[cfg(feature = "unittests")]
pub type __split_buffer_09b4 = __Cr___split_buffer_03b59<
    ParameterizedTestSuiteInfo_InstantiationInfo<FunctionBodyDecoderTestAtomicInvalid, tuple_ValueType_bool_SharedFlag>,
>;

#[cfg(feature = "unittests")]
pub type __split_buffer_2795 = __Cr___split_buffer_03b59<
    ParameterizedTestSuiteInfo_InstantiationInfo<
        FunctionBodyDecoderTestAtomicInvalidPacked,
        tuple_ValueType_SharedFlag,
    >,
>;

#[cfg(feature = "unittests")]
pub type __split_buffer_48a6 = __Cr___split_buffer_03b59<
    ParameterizedTestSuiteInfo_InstantiationInfo<
        FunctionBodyDecoderTestAtomicRMWInvalid,
        tuple_ValueType_bool_SharedFlag,
    >,
>;

#[cfg(feature = "unittests")]
pub type __split_buffer_bccc = __Cr___split_buffer_03b59<
    ParameterizedTestSuiteInfo_InstantiationInfo<FunctionBodyDecoderTestOnBothMemoryTypes, AddressType>,
>;

#[cfg(feature = "unittests")]
pub type __split_buffer_96a5 = __Cr___split_buffer_03b59<
    ParameterizedTestSuiteInfo_InstantiationInfo<FunctionBodyDecoderTestTable64, AddressType>,
>;

#[cfg(feature = "unittests")]
pub type __split_buffer_511d = __Cr___split_buffer_03b59<
    ParameterizedTestSuiteInfo_InstantiationInfo<ParameterizedMemoryProtectionTestWithSignalHandling, tuple_bool_bool>,
>;

#[cfg(feature = "unittests")]
pub type __split_buffer_2a21 =
    __Cr___split_buffer_03b59<ParameterizedTestSuiteInfo_InstantiationInfo<TrapHandlerTest, TrapHandlerStyle>>;

#[cfg(feature = "unittests")]
pub type __split_buffer_079c =
    __Cr___split_buffer_03b59<ParameterizedTestSuiteInfo_InstantiationInfo<WasmUseCounterTest, CompileType>>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_usize_3b9e {
    pub base: __Cr___split_buffer_size_layout_1fc79<__split_buffer_usize_3b9e, usize>,
}

impl rt::Destroy for __split_buffer_usize_3b9e {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_usize_3b9e) { __split_buffer_usize_3b9e::dtor(this) }
}

impl rt::Destroy for __Cr___split_buffer_03b59<MemoryRegion> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<MemoryRegion>) {
        __Cr___split_buffer_03b59::<MemoryRegion>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<OS_SharedLibraryAddress> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<OS_SharedLibraryAddress>) {
        __Cr___split_buffer_03b59::<OS_SharedLibraryAddress>::__Cr_dtor_a82c3(this)
    }
}

#[cfg(feature = "v8")]
pub type __split_buffer_JSDispatchHandle_885b = __Cr___split_buffer_03b59<StrongAlias<JSDispatchHandleAliasTag, u32>>;

#[cfg(feature = "v8")]
pub type __split_buffer_Declaration_0ba8 = __Cr___split_buffer_03b59<
    ParserBase_DeclarationParsingResult_Declaration<Parser, *mut crate::src::ast::ast::Expression>,
>;

#[cfg(feature = "v8")]
pub type __split_buffer_Segment_9d24 =
    __Cr___split_buffer_03b59<SegmentedTable_Segment<CppHeapPointerTableEntry, 536870912>>;

#[cfg(feature = "v8")]
pub type __split_buffer_Segment_9e3d =
    __Cr___split_buffer_03b59<SegmentedTable_Segment<ExternalPointerTableEntry, 536870912>>;

#[cfg(feature = "v8")]
pub type __split_buffer_Segment_3544 = __Cr___split_buffer_03b59<SegmentedTable_Segment<JSDispatchEntry, 536870912>>;

#[cfg(feature = "v8")]
pub type __split_buffer_Segment_9092 =
    __Cr___split_buffer_03b59<SegmentedTable_Segment<TrustedPointerTableEntry, 67108864>>;

#[cfg(feature = "v8")]
pub type __split_buffer_c23f = __Cr___split_buffer_03b59<TaggedImpl<1, usize>>;

#[cfg(feature = "unittests")]
pub type __split_buffer_SnapshotData_ptr_2d31 = __Cr___split_buffer_f8d29<
    *mut SnapshotTable_SnapshotData<bool, SnapshotTableTest_ChangeTrackingSnapshotTable_Test_TestBody_KeyData>,
>;

#[cfg(feature = "unittests")]
pub type __split_buffer_SnapshotData_ptr_a65f =
    __Cr___split_buffer_f8d29<*mut SnapshotTable_SnapshotData<i32, SnapshotTableTest_KeyData_Test_TestBody_Data>>;

#[cfg(feature = "v8")]
pub type __split_buffer_SnapshotData_ptr_2f62 =
    __Cr___split_buffer_f8d29<*mut SnapshotTable_SnapshotData<OpIndex, KeyData>>;

#[cfg(feature = "v8")]
pub type __split_buffer_SnapshotData_ptr_f82f =
    __Cr___split_buffer_f8d29<*mut SnapshotTable_SnapshotData<OpIndex, VariableData>>;

#[cfg(feature = "v8")]
pub type __split_buffer_SnapshotData_ptr_63be = __Cr___split_buffer_f8d29<
    *mut SnapshotTable_SnapshotData<OpIndex, crate::src::compiler::turboshaft::wasm_load_elimination_reducer::KeyData>,
>;

#[cfg(feature = "v8")]
pub type __split_buffer_SnapshotData_ptr_5413 =
    __Cr___split_buffer_f8d29<*mut SnapshotTable_SnapshotData<StoreObservability, MaybeRedundantStoresKeyData>>;

#[cfg(feature = "v8")]
pub type __split_buffer_SnapshotData_ptr_601f =
    __Cr___split_buffer_f8d29<*mut SnapshotTable_SnapshotData<*mut ValueNode, ObjectField>>;

#[cfg(feature = "unittests")]
pub type __split_buffer_0eb8 = __Cr___split_buffer_f8d29<
    *mut turboshaft_SnapshotTableEntry_13633<bool, SnapshotTableTest_ChangeTrackingSnapshotTable_Test_TestBody_KeyData>,
>;

#[cfg(feature = "unittests")]
pub type __split_buffer_365d = __Cr___split_buffer_f8d29<
    *mut turboshaft_SnapshotTableEntry_13633<i32, SnapshotTableTest_KeyData_Test_TestBody_Data>,
>;

#[cfg(feature = "v8")]
pub type __split_buffer_e577 = __Cr___split_buffer_f8d29<*mut turboshaft_SnapshotTableEntry_13633<OpIndex, KeyData>>;

#[cfg(feature = "v8")]
pub type __split_buffer_977a =
    __Cr___split_buffer_f8d29<*mut turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>>;

#[cfg(feature = "v8")]
pub type __split_buffer_cb75 = __Cr___split_buffer_f8d29<
    *mut turboshaft_SnapshotTableEntry_13633<
        OpIndex,
        crate::src::compiler::turboshaft::wasm_load_elimination_reducer::KeyData,
    >,
>;

#[cfg(feature = "v8")]
pub type __split_buffer_bb1b = __Cr___split_buffer_f8d29<
    *mut turboshaft_SnapshotTableEntry_13633<StoreObservability, MaybeRedundantStoresKeyData>,
>;

#[cfg(feature = "v8")]
pub type __split_buffer_5e05 =
    __Cr___split_buffer_f8d29<*mut turboshaft_SnapshotTableEntry_13633<*mut ValueNode, ObjectField>>;

#[cfg(feature = "unittests")]
pub type __split_buffer_StackEntry_097f = __Cr___split_buffer_03b59<HAMT_Iterator__StackEntry<i32, i32>>;

#[cfg(feature = "v8")]
pub type __split_buffer_StackEntry_aaf7 = __Cr___split_buffer_03b59<HAMT_Iterator__StackEntry<*mut ValueNode, Range>>;

impl<T: Copy> __Cr___split_buffer_1b0b7<*mut T> {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __Cr___split_buffer_pointer_layout_dd893::<*mut T>::new() } }

    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        Self::__destruct_at_end(
            this,
            __Cr___split_buffer_pointer_layout_dd893::<*mut T>::begin(
                this as *mut __Cr___split_buffer_pointer_layout_dd893<*mut T>,
            ),
        );
    }

    #[inline]
    pub unsafe fn front(this: *mut Self) -> *mut *mut T {
        __Cr___split_buffer_pointer_layout_dd893::<*mut T>::begin(
            this as *mut __Cr___split_buffer_pointer_layout_dd893<*mut T>,
        )
    }

    #[inline]
    pub unsafe fn pop_front(this: *mut Self) {
        Self::__destruct_at_begin(
            this,
            __Cr___split_buffer_pointer_layout_dd893::<*mut T>::begin(
                this as *mut __Cr___split_buffer_pointer_layout_dd893<*mut T>,
            )
            .add(1),
        );
    }

    #[inline]
    pub unsafe fn pop_back(this: *mut Self) {
        Self::__destruct_at_end(
            this,
            __Cr___split_buffer_pointer_layout_dd893::<*mut T>::end(
                this as *mut __Cr___split_buffer_pointer_layout_dd893<*mut T>,
            )
            .sub(1),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_begin(this: *mut Self, __new_begin: *mut *mut T) {
        Self::__destruct_at_begin_true_type(
            this,
            __new_begin,
            integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData },
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end(this: *mut Self, __new_last: *mut *mut T) {
        Self::__destruct_at_end_false_type(this, __new_last, rt::zeroed!(integral_constant<bool>));
    }

    #[inline]
    pub unsafe fn __swap_without_allocator(this: *mut Self, __other: *mut Self) {
        __Cr___split_buffer_pointer_layout_dd893::<*mut T>::__swap_without_allocator(
            this as *mut __Cr___split_buffer_pointer_layout_dd893<*mut T>,
            &raw mut (*__other).base,
        );
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __Cr___construct_at_end_T_T_789_a0615(
        this: *mut Self,
        __first: move_iterator<*mut *mut T>,
        __last: move_iterator<*mut *mut T>,
    ) where
        __split_buffer__ConstructTransaction<*mut T, allocator<*mut T>, __Cr___split_buffer_1b0b7<*mut T>>: rt::Destroy,
    {
        Self::__Cr___construct_at_end_with_size_T_usize_796_56621(
            this,
            __first,
            __Cr_distance_T_T_73_400bf::<*mut T>(__first, __last) as usize,
        );
    }

    #[inline]
    pub unsafe fn __Cr___construct_at_end_T_T_789_aa01f(
        this: *mut Self,
        __first: move_iterator<*mut *mut T>,
        __last: move_iterator<*mut *mut T>,
    ) where
        __split_buffer__ConstructTransaction<*mut T, allocator<*mut T>, __Cr___split_buffer_1b0b7<*mut T>>: rt::Destroy,
    {
        Self::__Cr___construct_at_end_with_size_T_usize_796_f3c39(
            this,
            __first,
            __Cr_distance_T_T_73_400bf::<*mut T>(__first, __last) as usize,
        );
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __Cr___construct_at_end_with_size_T_usize_796_56621(
        this: *mut Self,
        mut __first: move_iterator<*mut *mut T>,
        __n: usize,
    ) where
        __split_buffer__ConstructTransaction<*mut T, allocator<*mut T>, __Cr___split_buffer_1b0b7<*mut T>>: rt::Destroy,
    {
        let mut tx =
            __split_buffer__ConstructTransaction::<*mut T, allocator<*mut T>, __Cr___split_buffer_1b0b7<*mut T>>::new(
                this,
                __Cr___split_buffer_pointer_layout_dd893::<*mut T>::end(
                    this as *mut __Cr___split_buffer_pointer_layout_dd893<*mut T>,
                ),
                __n,
            );
        let _tx = rt::guard(&raw mut tx);
        while tx.__pos_ != tx.__end_ {
            allocator_traits::<allocator<*mut T>>::__Cr_construct_T_T_T_361_17111::<allocator<*mut T>, *mut T>(
                *__Cr___split_buffer_pointer_layout_dd893::<*mut T>::__get_allocator(
                    this as *mut __Cr___split_buffer_pointer_layout_dd893<*mut T>,
                ),
                tx.__pos_,
                *move_iterator::<*mut *mut T>::__Cr_op_deref_const_990fd(&raw const __first),
            );
            tx.__pos_ = tx.__pos_.add(1);
            move_iterator::<*mut *mut T>::__Cr_op_inc_4a153(&raw mut __first);
        }
    }

    #[inline]
    pub unsafe fn __Cr___construct_at_end_with_size_T_usize_796_f3c39(
        this: *mut Self,
        mut __first: move_iterator<*mut *mut T>,
        __n: usize,
    ) where
        __split_buffer__ConstructTransaction<*mut T, allocator<*mut T>, __Cr___split_buffer_1b0b7<*mut T>>: rt::Destroy,
    {
        let mut tx: __split_buffer__ConstructTransaction<*mut T, allocator<*mut T>, Self> =
            __split_buffer__ConstructTransaction::<*mut T, allocator<*mut T>, __Cr___split_buffer_1b0b7<*mut T>>::new(
                this,
                __Cr___split_buffer_pointer_layout_dd893::<*mut T>::end(
                    this as *mut __Cr___split_buffer_pointer_layout_dd893<*mut T>,
                ),
                __n,
            );
        let _tx = rt::guard(&raw mut tx);
        while tx.__pos_ != tx.__end_ {
            allocator_traits::<allocator<*mut T>>::__Cr_construct_T_T_T_361_39e6f::<*mut T>(
                *__Cr___split_buffer_pointer_layout_dd893::<*mut T>::__get_allocator(
                    this as *mut __Cr___split_buffer_pointer_layout_dd893<*mut T>,
                ),
                tx.__pos_,
                *move_iterator::<*mut *mut T>::__Cr_op_deref_const_990fd(&raw const __first),
            );
            tx.__pos_ = tx.__pos_.add(1);
            move_iterator::<*mut *mut T>::__Cr_op_inc_4a153(&raw mut __first);
        }
    }

    #[inline]
    pub unsafe fn __destruct_at_begin_true_type(
        this: *mut Self,
        __new_begin: *mut *mut T,
        p2: integral_constant<bool>,
    ) {
        __Cr___split_buffer_pointer_layout_dd893::<*mut T>::__set_valid_range(
            this as *mut __Cr___split_buffer_pointer_layout_dd893<*mut T>,
            __new_begin,
            __Cr___split_buffer_pointer_layout_dd893::<*mut T>::end(
                this as *mut __Cr___split_buffer_pointer_layout_dd893<*mut T>,
            ),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_false_type(this: *mut Self, __new_last: *mut *mut T, p2: integral_constant<bool>) {
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        let end = __new_last;
        __Cr___split_buffer_pointer_layout_dd893::<*mut T>::__set_sentinel(
            this as *mut __Cr___split_buffer_pointer_layout_dd893<*mut T>,
            end,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_usize_usize_T_facd5(
        this: *mut Self,
        mut __cap: usize,
        __start: usize,
        __a: allocator<*mut T>,
    ) {
        *(this as *mut __Cr___split_buffer_pointer_layout_dd893<*mut T>) =
            __Cr___split_buffer_pointer_layout_dd893::<*mut T>::new_T(__a);
        if __cap > 0 {
            let allocation = __Cr___allocate_at_least_T_usize_45_d375d::<*mut T>(
                __Cr___split_buffer_pointer_layout_dd893::<*mut T>::__get_allocator(
                    this as *mut __Cr___split_buffer_pointer_layout_dd893<*mut T>,
                ),
                __cap,
            );
            __Cr___split_buffer_pointer_layout_dd893::<*mut T>::__set_data(
                this as *mut __Cr___split_buffer_pointer_layout_dd893<*mut T>,
                allocation.ptr,
            );
            __cap = allocation.count;
        }
        let begin = __Cr___split_buffer_pointer_layout_dd893::<*mut T>::__front_cap(
            this as *mut __Cr___split_buffer_pointer_layout_dd893<*mut T>,
        )
        .add(__start);
        __Cr___split_buffer_pointer_layout_dd893::<*mut T>::__set_valid_range(
            this as *mut __Cr___split_buffer_pointer_layout_dd893<*mut T>,
            begin,
            begin,
        );
        __Cr___split_buffer_pointer_layout_dd893::<*mut T>::__set_capacity(
            this as *mut __Cr___split_buffer_pointer_layout_dd893<*mut T>,
            __cap,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_usize_usize_T_769f1(
        this: *mut Self,
        mut __cap: usize,
        __start: usize,
        __a: allocator<*mut T>,
    ) {
        *(this as *mut __Cr___split_buffer_pointer_layout_dd893<*mut T>) =
            __Cr___split_buffer_pointer_layout_dd893::<*mut T>::new_T(__a);
        if __cap > 0 {
            let allocation: __allocation_result<*mut *mut T> = __Cr___allocate_at_least_T_usize_45_a23df::<*mut T>(
                __Cr___split_buffer_pointer_layout_dd893::<*mut T>::__get_allocator(
                    this as *mut __Cr___split_buffer_pointer_layout_dd893<*mut T>,
                ),
                __cap,
            );
            __Cr___split_buffer_pointer_layout_dd893::<*mut T>::__set_data(
                this as *mut __Cr___split_buffer_pointer_layout_dd893<*mut T>,
                allocation.ptr,
            );
            __cap = allocation.count;
        }
        let begin: *mut *mut T = __Cr___split_buffer_pointer_layout_dd893::<*mut T>::__front_cap(
            this as *mut __Cr___split_buffer_pointer_layout_dd893<*mut T>,
        )
        .add(__start);
        __Cr___split_buffer_pointer_layout_dd893::<*mut T>::__set_valid_range(
            this as *mut __Cr___split_buffer_pointer_layout_dd893<*mut T>,
            begin,
            begin,
        );
        __Cr___split_buffer_pointer_layout_dd893::<*mut T>::__set_capacity(
            this as *mut __Cr___split_buffer_pointer_layout_dd893<*mut T>,
            __cap,
        );
    }

    #[inline]
    pub unsafe fn __Cr_dtor_2dbef(this: *mut Self) {
        Self::clear(this);
        if !__Cr___split_buffer_pointer_layout_dd893::<*mut T>::__front_cap(
            this as *mut __Cr___split_buffer_pointer_layout_dd893<*mut T>,
        )
        .is_null()
        {
            allocator_traits::<allocator<*mut T>>::__Cr_deallocate_T_T_usize_3a201(
                __Cr___split_buffer_pointer_layout_dd893::<*mut T>::__get_allocator(
                    this as *mut __Cr___split_buffer_pointer_layout_dd893<*mut T>,
                ),
                __Cr___split_buffer_pointer_layout_dd893::<*mut T>::__front_cap(
                    this as *mut __Cr___split_buffer_pointer_layout_dd893<*mut T>,
                ),
                __Cr___split_buffer_pointer_layout_dd893::<*mut T>::capacity(
                    this as *const __Cr___split_buffer_pointer_layout_dd893<*mut T>,
                ),
            );
        }
    }

    #[inline]
    pub unsafe fn __Cr_dtor_483f1(this: *mut Self) {
        Self::clear(this);
        if !__Cr___split_buffer_pointer_layout_dd893::<*mut T>::__front_cap(
            this as *mut __Cr___split_buffer_pointer_layout_dd893<*mut T>,
        )
        .is_null()
        {
            allocator_traits::<allocator<*mut T>>::__Cr_deallocate_T_T_usize_80f13(
                __Cr___split_buffer_pointer_layout_dd893::<*mut T>::__get_allocator(
                    this as *mut __Cr___split_buffer_pointer_layout_dd893<*mut T>,
                ),
                __Cr___split_buffer_pointer_layout_dd893::<*mut T>::__front_cap(
                    this as *mut __Cr___split_buffer_pointer_layout_dd893<*mut T>,
                ),
                __Cr___split_buffer_pointer_layout_dd893::<*mut T>::capacity(
                    this as *const __Cr___split_buffer_pointer_layout_dd893<*mut T>,
                ),
            );
        }
    }

    #[inline]
    pub unsafe fn swap(this: *mut Self, __x: *mut Self) {
        __Cr___split_buffer_pointer_layout_dd893::<*mut T>::swap(
            this as *mut __Cr___split_buffer_pointer_layout_dd893<*mut T>,
            __x as *mut __Cr___split_buffer_pointer_layout_dd893<*mut T>,
        );
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __Cr_emplace_front_T_919_f8ecf(this: *mut Self, __args: *mut *mut T)
    where
        __split_buffer__ConstructTransaction<*mut T, allocator<*mut T>, __Cr___split_buffer_1b0b7<*mut T>>: rt::Destroy,
        __Cr___split_buffer_1b0b7<*mut T>: rt::Destroy,
    {
        if __Cr___split_buffer_pointer_layout_dd893::<*mut T>::__front_spare(
            this as *const __Cr___split_buffer_pointer_layout_dd893<*mut T>,
        ) == 0
        {
            let end = __Cr___split_buffer_pointer_layout_dd893::<*mut T>::end(
                this as *mut __Cr___split_buffer_pointer_layout_dd893<*mut T>,
            );
            if __Cr___split_buffer_pointer_layout_dd893::<*mut T>::__back_spare(
                this as *const __Cr___split_buffer_pointer_layout_dd893<*mut T>,
            ) > 0
            {
                // The elements are pressed up against the front of the buffer: we need to move them back a
                // little bit to make `emplace_front` have amortised O(1) complexity.
                let mut d = __Cr___split_buffer_pointer_layout_dd893::<*mut T>::__back_spare(
                    this as *const __Cr___split_buffer_pointer_layout_dd893<*mut T>,
                ) as isize;
                d = d.wrapping_add(1) / 2;
                let new_end = end.offset(d);
                __Cr___split_buffer_pointer_layout_dd893::<*mut T>::__set_valid_range(
                    this as *mut __Cr___split_buffer_pointer_layout_dd893<*mut T>,
                    __Cr_move_backward_T_T_T_128_95c83::<*mut T>(
                        __Cr___split_buffer_pointer_layout_dd893::<*mut T>::begin(
                            this as *mut __Cr___split_buffer_pointer_layout_dd893<*mut T>,
                        ),
                        end,
                        new_end,
                    ),
                    new_end,
                );
            } else {
                let c: usize = 2usize
                    .wrapping_mul(__Cr___split_buffer_pointer_layout_dd893::<*mut T>::capacity(
                        this as *const __Cr___split_buffer_pointer_layout_dd893<*mut T>,
                    ))
                    .max(1);
                rt::local!(t, Self);
                Self::__Cr_ctor_usize_usize_T_facd5(
                    t,
                    c,
                    c.wrapping_add(3) / 4,
                    *__Cr___split_buffer_pointer_layout_dd893::<*mut T>::__get_allocator(
                        this as *mut __Cr___split_buffer_pointer_layout_dd893<*mut T>,
                    ),
                );
                let _t = rt::guard(t);
                Self::__Cr___construct_at_end_T_T_789_a0615(
                    t,
                    move_iterator::<*mut *mut T>::new(__Cr___split_buffer_pointer_layout_dd893::<*mut T>::begin(
                        this as *mut __Cr___split_buffer_pointer_layout_dd893<*mut T>,
                    )),
                    move_iterator::<*mut *mut T>::new(end),
                );
                __Cr___split_buffer_pointer_layout_dd893::<*mut T>::__swap_without_allocator(
                    this as *mut __Cr___split_buffer_pointer_layout_dd893<*mut T>,
                    t as *mut __Cr___split_buffer_pointer_layout_dd893<*mut T>,
                );
            }
        }
        allocator_traits::<allocator<*mut T>>::__Cr_construct_T_T_T_361_17111::<allocator<*mut T>, *mut T>(
            *__Cr___split_buffer_pointer_layout_dd893::<*mut T>::__get_allocator(
                this as *mut __Cr___split_buffer_pointer_layout_dd893<*mut T>,
            ),
            __Cr___split_buffer_pointer_layout_dd893::<*mut T>::begin(
                this as *mut __Cr___split_buffer_pointer_layout_dd893<*mut T>,
            )
            .sub(1),
            *__args,
        );
        __Cr___split_buffer_pointer_layout_dd893::<*mut T>::__set_valid_range_usize(
            this as *mut __Cr___split_buffer_pointer_layout_dd893<*mut T>,
            __Cr___split_buffer_pointer_layout_dd893::<*mut T>::begin(
                this as *mut __Cr___split_buffer_pointer_layout_dd893<*mut T>,
            )
            .sub(1),
            __Cr___split_buffer_pointer_layout_dd893::<*mut T>::size(
                this as *const __Cr___split_buffer_pointer_layout_dd893<*mut T>,
            )
            .wrapping_add(1),
        );
    }

    #[inline]
    pub unsafe fn __Cr_emplace_front_T_919_05d1d(this: *mut Self, __args: *mut *mut T)
    where
        __split_buffer__ConstructTransaction<*mut T, allocator<*mut T>, __Cr___split_buffer_1b0b7<*mut T>>: rt::Destroy,
        __Cr___split_buffer_1b0b7<*mut T>: rt::Destroy,
    {
        if __Cr___split_buffer_pointer_layout_dd893::<*mut T>::__front_spare(
            this as *const __Cr___split_buffer_pointer_layout_dd893<*mut T>,
        ) == 0
        {
            let end: *mut *mut T = __Cr___split_buffer_pointer_layout_dd893::<*mut T>::end(
                this as *mut __Cr___split_buffer_pointer_layout_dd893<*mut T>,
            );
            if __Cr___split_buffer_pointer_layout_dd893::<*mut T>::__back_spare(
                this as *const __Cr___split_buffer_pointer_layout_dd893<*mut T>,
            ) > 0
            {
                // The elements are pressed up against the front of the buffer: we need to move them back a
                // little bit to make `emplace_front` have amortised O(1) complexity.
                let mut d = __Cr___split_buffer_pointer_layout_dd893::<*mut T>::__back_spare(
                    this as *const __Cr___split_buffer_pointer_layout_dd893<*mut T>,
                ) as isize;
                d = d.wrapping_add(1) / 2;
                let new_end = end.offset(d);
                __Cr___split_buffer_pointer_layout_dd893::<*mut T>::__set_valid_range(
                    this as *mut __Cr___split_buffer_pointer_layout_dd893<*mut T>,
                    __Cr_move_backward_T_T_T_128_c8c41::<*mut T>(
                        __Cr___split_buffer_pointer_layout_dd893::<*mut T>::begin(
                            this as *mut __Cr___split_buffer_pointer_layout_dd893<*mut T>,
                        ),
                        end,
                        new_end,
                    ),
                    new_end,
                );
            } else {
                let c: usize = 2usize
                    .wrapping_mul(__Cr___split_buffer_pointer_layout_dd893::<*mut T>::capacity(
                        this as *const __Cr___split_buffer_pointer_layout_dd893<*mut T>,
                    ))
                    .max(1);
                rt::local!(t, Self);
                Self::__Cr_ctor_usize_usize_T_769f1(
                    t,
                    c,
                    c.wrapping_add(3) / 4,
                    *__Cr___split_buffer_pointer_layout_dd893::<*mut T>::__get_allocator(
                        this as *mut __Cr___split_buffer_pointer_layout_dd893<*mut T>,
                    ),
                );
                let _t = rt::guard(t);
                Self::__Cr___construct_at_end_T_T_789_aa01f(
                    t,
                    move_iterator::<*mut *mut T>::new(__Cr___split_buffer_pointer_layout_dd893::<*mut T>::begin(
                        this as *mut __Cr___split_buffer_pointer_layout_dd893<*mut T>,
                    )),
                    move_iterator::<*mut *mut T>::new(end),
                );
                __Cr___split_buffer_pointer_layout_dd893::<*mut T>::__swap_without_allocator(
                    this as *mut __Cr___split_buffer_pointer_layout_dd893<*mut T>,
                    t as *mut __Cr___split_buffer_pointer_layout_dd893<*mut T>,
                );
            }
        }
        allocator_traits::<allocator<*mut T>>::__Cr_construct_T_T_T_361_39e6f::<*mut T>(
            *__Cr___split_buffer_pointer_layout_dd893::<*mut T>::__get_allocator(
                this as *mut __Cr___split_buffer_pointer_layout_dd893<*mut T>,
            ),
            __Cr___split_buffer_pointer_layout_dd893::<*mut T>::begin(
                this as *mut __Cr___split_buffer_pointer_layout_dd893<*mut T>,
            )
            .sub(1),
            *__args,
        );
        __Cr___split_buffer_pointer_layout_dd893::<*mut T>::__set_valid_range_usize(
            this as *mut __Cr___split_buffer_pointer_layout_dd893<*mut T>,
            __Cr___split_buffer_pointer_layout_dd893::<*mut T>::begin(
                this as *mut __Cr___split_buffer_pointer_layout_dd893<*mut T>,
            )
            .sub(1),
            __Cr___split_buffer_pointer_layout_dd893::<*mut T>::size(
                this as *const __Cr___split_buffer_pointer_layout_dd893<*mut T>,
            )
            .wrapping_add(1),
        );
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __Cr_emplace_back_T_943_48ad5(this: *mut Self, __args: *mut *mut T)
    where
        __split_buffer__ConstructTransaction<*mut T, allocator<*mut T>, __Cr___split_buffer_1b0b7<*mut T>>: rt::Destroy,
        __Cr___split_buffer_1b0b7<*mut T>: rt::Destroy,
    {
        let mut end = __Cr___split_buffer_pointer_layout_dd893::<*mut T>::end(
            this as *mut __Cr___split_buffer_pointer_layout_dd893<*mut T>,
        );
        if __Cr___split_buffer_pointer_layout_dd893::<*mut T>::__back_spare(
            this as *const __Cr___split_buffer_pointer_layout_dd893<*mut T>,
        ) == 0
        {
            if __Cr___split_buffer_pointer_layout_dd893::<*mut T>::__front_spare(
                this as *const __Cr___split_buffer_pointer_layout_dd893<*mut T>,
            ) > 0
            {
                let mut d = __Cr___split_buffer_pointer_layout_dd893::<*mut T>::__front_spare(
                    this as *const __Cr___split_buffer_pointer_layout_dd893<*mut T>,
                ) as isize;
                d = d.wrapping_add(1) / 2;
                end = __Cr_move__T_T_T_118_aa873::<*mut T>(
                    __Cr___split_buffer_pointer_layout_dd893::<*mut T>::begin(
                        this as *mut __Cr___split_buffer_pointer_layout_dd893<*mut T>,
                    ),
                    end,
                    __Cr___split_buffer_pointer_layout_dd893::<*mut T>::begin(
                        this as *mut __Cr___split_buffer_pointer_layout_dd893<*mut T>,
                    )
                    .offset(d.wrapping_neg()),
                );
                __Cr___split_buffer_pointer_layout_dd893::<*mut T>::__set_valid_range(
                    this as *mut __Cr___split_buffer_pointer_layout_dd893<*mut T>,
                    __Cr___split_buffer_pointer_layout_dd893::<*mut T>::begin(
                        this as *mut __Cr___split_buffer_pointer_layout_dd893<*mut T>,
                    )
                    .offset(d.wrapping_neg()),
                    end,
                );
            } else {
                let c: usize = 2usize
                    .wrapping_mul(__Cr___split_buffer_pointer_layout_dd893::<*mut T>::capacity(
                        this as *const __Cr___split_buffer_pointer_layout_dd893<*mut T>,
                    ))
                    .max(1);
                rt::local!(t, Self);
                Self::__Cr_ctor_usize_usize_T_facd5(
                    t,
                    c,
                    c / 4,
                    *__Cr___split_buffer_pointer_layout_dd893::<*mut T>::__get_allocator(
                        this as *mut __Cr___split_buffer_pointer_layout_dd893<*mut T>,
                    ),
                );
                let _t = rt::guard(t);
                Self::__Cr___construct_at_end_T_T_789_a0615(
                    t,
                    move_iterator::<*mut *mut T>::new(__Cr___split_buffer_pointer_layout_dd893::<*mut T>::begin(
                        this as *mut __Cr___split_buffer_pointer_layout_dd893<*mut T>,
                    )),
                    move_iterator::<*mut *mut T>::new(end),
                );
                __Cr___split_buffer_pointer_layout_dd893::<*mut T>::__swap_without_allocator(
                    this as *mut __Cr___split_buffer_pointer_layout_dd893<*mut T>,
                    t as *mut __Cr___split_buffer_pointer_layout_dd893<*mut T>,
                );
            }
        }
        allocator_traits::<allocator<*mut T>>::__Cr_construct_T_T_T_361_17111::<allocator<*mut T>, *mut T>(
            *__Cr___split_buffer_pointer_layout_dd893::<*mut T>::__get_allocator(
                this as *mut __Cr___split_buffer_pointer_layout_dd893<*mut T>,
            ),
            end,
            *__args,
        );
        end = end.add(1);
        __Cr___split_buffer_pointer_layout_dd893::<*mut T>::__set_sentinel(
            this as *mut __Cr___split_buffer_pointer_layout_dd893<*mut T>,
            end,
        );
    }

    #[inline]
    pub unsafe fn __Cr_emplace_back_T_943_54143(this: *mut Self, __args: *mut *mut T)
    where
        __split_buffer__ConstructTransaction<*mut T, allocator<*mut T>, __Cr___split_buffer_1b0b7<*mut T>>: rt::Destroy,
        __Cr___split_buffer_1b0b7<*mut T>: rt::Destroy,
    {
        let mut end: *mut *mut T = __Cr___split_buffer_pointer_layout_dd893::<*mut T>::end(
            this as *mut __Cr___split_buffer_pointer_layout_dd893<*mut T>,
        );
        if __Cr___split_buffer_pointer_layout_dd893::<*mut T>::__back_spare(
            this as *const __Cr___split_buffer_pointer_layout_dd893<*mut T>,
        ) == 0
        {
            if __Cr___split_buffer_pointer_layout_dd893::<*mut T>::__front_spare(
                this as *const __Cr___split_buffer_pointer_layout_dd893<*mut T>,
            ) > 0
            {
                let mut d = __Cr___split_buffer_pointer_layout_dd893::<*mut T>::__front_spare(
                    this as *const __Cr___split_buffer_pointer_layout_dd893<*mut T>,
                ) as isize;
                d = d.wrapping_add(1) / 2;
                end = __Cr_move__T_T_T_118_f980f::<*mut T>(
                    __Cr___split_buffer_pointer_layout_dd893::<*mut T>::begin(
                        this as *mut __Cr___split_buffer_pointer_layout_dd893<*mut T>,
                    ),
                    end,
                    __Cr___split_buffer_pointer_layout_dd893::<*mut T>::begin(
                        this as *mut __Cr___split_buffer_pointer_layout_dd893<*mut T>,
                    )
                    .offset(d.wrapping_neg()),
                );
                __Cr___split_buffer_pointer_layout_dd893::<*mut T>::__set_valid_range(
                    this as *mut __Cr___split_buffer_pointer_layout_dd893<*mut T>,
                    __Cr___split_buffer_pointer_layout_dd893::<*mut T>::begin(
                        this as *mut __Cr___split_buffer_pointer_layout_dd893<*mut T>,
                    )
                    .offset(d.wrapping_neg()),
                    end,
                );
            } else {
                let c: usize = 2usize
                    .wrapping_mul(__Cr___split_buffer_pointer_layout_dd893::<*mut T>::capacity(
                        this as *const __Cr___split_buffer_pointer_layout_dd893<*mut T>,
                    ))
                    .max(1);
                rt::local!(t, Self);
                Self::__Cr_ctor_usize_usize_T_769f1(
                    t,
                    c,
                    c / 4,
                    *__Cr___split_buffer_pointer_layout_dd893::<*mut T>::__get_allocator(
                        this as *mut __Cr___split_buffer_pointer_layout_dd893<*mut T>,
                    ),
                );
                let _t = rt::guard(t);
                Self::__Cr___construct_at_end_T_T_789_aa01f(
                    t,
                    move_iterator::<*mut *mut T>::new(__Cr___split_buffer_pointer_layout_dd893::<*mut T>::begin(
                        this as *mut __Cr___split_buffer_pointer_layout_dd893<*mut T>,
                    )),
                    move_iterator::<*mut *mut T>::new(end),
                );
                __Cr___split_buffer_pointer_layout_dd893::<*mut T>::__swap_without_allocator(
                    this as *mut __Cr___split_buffer_pointer_layout_dd893<*mut T>,
                    t as *mut __Cr___split_buffer_pointer_layout_dd893<*mut T>,
                );
            }
        }
        allocator_traits::<allocator<*mut T>>::__Cr_construct_T_T_T_361_39e6f::<*mut T>(
            *__Cr___split_buffer_pointer_layout_dd893::<*mut T>::__get_allocator(
                this as *mut __Cr___split_buffer_pointer_layout_dd893<*mut T>,
            ),
            end,
            *__args,
        );
        end = end.add(1);
        __Cr___split_buffer_pointer_layout_dd893::<*mut T>::__set_sentinel(
            this as *mut __Cr___split_buffer_pointer_layout_dd893<*mut T>,
            end,
        );
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> __Cr___split_buffer_f8d29<*mut T> {
    #[inline]
    pub unsafe fn __Cr_new_T_640af(__a: RecyclingZoneAllocator<*mut T>) -> Self {
        Self { base: __Cr___split_buffer_pointer_layout_422cf::<*mut T>::new(__a) }
    }

    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        Self::__destruct_at_end(
            this,
            __Cr___split_buffer_pointer_layout_422cf::<*mut T>::begin(
                this as *mut __Cr___split_buffer_pointer_layout_422cf<*mut T>,
            ),
        );
    }

    #[inline]
    pub unsafe fn front(this: *mut Self) -> *mut *mut T {
        __Cr___split_buffer_pointer_layout_422cf::<*mut T>::begin(
            this as *mut __Cr___split_buffer_pointer_layout_422cf<*mut T>,
        )
    }

    #[inline]
    pub unsafe fn pop_front(this: *mut Self) {
        Self::__destruct_at_begin(
            this,
            __Cr___split_buffer_pointer_layout_422cf::<*mut T>::begin(
                this as *mut __Cr___split_buffer_pointer_layout_422cf<*mut T>,
            )
            .add(1),
        );
    }

    #[inline]
    pub unsafe fn pop_back(this: *mut Self) {
        Self::__destruct_at_end(
            this,
            __Cr___split_buffer_pointer_layout_422cf::<*mut T>::end(
                this as *mut __Cr___split_buffer_pointer_layout_422cf<*mut T>,
            )
            .sub(1),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_begin(this: *mut Self, __new_begin: *mut *mut T) {
        Self::__destruct_at_begin_true_type(
            this,
            __new_begin,
            integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData },
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end(this: *mut Self, __new_last: *mut *mut T) {
        Self::__destruct_at_end_false_type(this, __new_last, rt::zeroed!(integral_constant<bool>));
    }

    #[inline]
    pub unsafe fn __swap_without_allocator(this: *mut Self, __other: *mut Self) {
        __Cr___split_buffer_pointer_layout_422cf::<*mut T>::__swap_without_allocator(
            this as *mut __Cr___split_buffer_pointer_layout_422cf<*mut T>,
            &raw mut (*__other).base,
        );
    }

    #[inline]
    pub unsafe fn __construct_at_end(
        this: *mut Self,
        __first: move_iterator<*mut *mut T>,
        __last: move_iterator<*mut *mut T>,
    ) where
        __split_buffer__ConstructTransaction<*mut T, RecyclingZoneAllocator<*mut T>, __Cr___split_buffer_f8d29<*mut T>>:
            rt::Destroy,
    {
        Self::__construct_at_end_with_size(
            this,
            __first,
            __Cr_distance_T_T_73_400bf::<*mut T>(__first, __last) as usize,
        );
    }

    #[inline]
    pub unsafe fn __construct_at_end_with_size(this: *mut Self, mut __first: move_iterator<*mut *mut T>, __n: usize)
    where
        __split_buffer__ConstructTransaction<*mut T, RecyclingZoneAllocator<*mut T>, __Cr___split_buffer_f8d29<*mut T>>:
            rt::Destroy,
    {
        let mut tx = __split_buffer__ConstructTransaction::<
            *mut T,
            RecyclingZoneAllocator<*mut T>,
            __Cr___split_buffer_f8d29<*mut T>,
        >::new(
            this,
            __Cr___split_buffer_pointer_layout_422cf::<*mut T>::end(
                this as *mut __Cr___split_buffer_pointer_layout_422cf<*mut T>,
            ),
            __n,
        );
        let _tx = rt::guard(&raw mut tx);
        while tx.__pos_ != tx.__end_ {
            allocator_traits::<RecyclingZoneAllocator<*mut T>>::__Cr_construct_T_T_T_361_17111::<
                *mut RecyclingZoneAllocator<*mut T>,
                *mut T,
            >(
                __Cr___split_buffer_pointer_layout_422cf::<*mut T>::__get_allocator(
                    this as *mut __Cr___split_buffer_pointer_layout_422cf<*mut T>,
                ),
                tx.__pos_,
                *move_iterator::<*mut *mut T>::__Cr_op_deref_const_990fd(&raw const __first),
            );
            tx.__pos_ = tx.__pos_.add(1);
            move_iterator::<*mut *mut T>::__Cr_op_inc_4a153(&raw mut __first);
        }
    }

    #[inline]
    pub unsafe fn __destruct_at_begin_true_type(
        this: *mut Self,
        __new_begin: *mut *mut T,
        p2: integral_constant<bool>,
    ) {
        __Cr___split_buffer_pointer_layout_422cf::<*mut T>::__set_valid_range(
            this as *mut __Cr___split_buffer_pointer_layout_422cf<*mut T>,
            __new_begin,
            __Cr___split_buffer_pointer_layout_422cf::<*mut T>::end(
                this as *mut __Cr___split_buffer_pointer_layout_422cf<*mut T>,
            ),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_false_type(this: *mut Self, __new_last: *mut *mut T, p2: integral_constant<bool>) {
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        let end = __new_last;
        __Cr___split_buffer_pointer_layout_422cf::<*mut T>::__set_sentinel(
            this as *mut __Cr___split_buffer_pointer_layout_422cf<*mut T>,
            end,
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, mut __cap: usize, __start: usize, __a: RecyclingZoneAllocator<*mut T>) {
        *(this as *mut __Cr___split_buffer_pointer_layout_422cf<*mut T>) =
            __Cr___split_buffer_pointer_layout_422cf::<*mut T>::new(__a);
        if __cap > 0 {
            let allocation = __Cr___allocate_at_least_T_usize_45_a6fd3::<*mut T>(
                __Cr___split_buffer_pointer_layout_422cf::<*mut T>::__get_allocator(
                    this as *mut __Cr___split_buffer_pointer_layout_422cf<*mut T>,
                ),
                __cap,
            );
            __Cr___split_buffer_pointer_layout_422cf::<*mut T>::__set_data(
                this as *mut __Cr___split_buffer_pointer_layout_422cf<*mut T>,
                allocation.ptr,
            );
            __cap = allocation.count;
        }
        let begin = __Cr___split_buffer_pointer_layout_422cf::<*mut T>::__front_cap(
            this as *mut __Cr___split_buffer_pointer_layout_422cf<*mut T>,
        )
        .add(__start);
        __Cr___split_buffer_pointer_layout_422cf::<*mut T>::__set_valid_range(
            this as *mut __Cr___split_buffer_pointer_layout_422cf<*mut T>,
            begin,
            begin,
        );
        __Cr___split_buffer_pointer_layout_422cf::<*mut T>::__set_capacity(
            this as *mut __Cr___split_buffer_pointer_layout_422cf<*mut T>,
            __cap,
        );
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::clear(this);
        if !__Cr___split_buffer_pointer_layout_422cf::<*mut T>::__front_cap(
            this as *mut __Cr___split_buffer_pointer_layout_422cf<*mut T>,
        )
        .is_null()
        {
            allocator_traits::<RecyclingZoneAllocator<*mut T>>::__Cr_deallocate_T_T_usize_8f731(
                __Cr___split_buffer_pointer_layout_422cf::<*mut T>::__get_allocator(
                    this as *mut __Cr___split_buffer_pointer_layout_422cf<*mut T>,
                ),
                __Cr___split_buffer_pointer_layout_422cf::<*mut T>::__front_cap(
                    this as *mut __Cr___split_buffer_pointer_layout_422cf<*mut T>,
                ),
                __Cr___split_buffer_pointer_layout_422cf::<*mut T>::capacity(
                    this as *const __Cr___split_buffer_pointer_layout_422cf<*mut T>,
                ),
            );
        }
    }

    #[inline]
    pub unsafe fn __Cr_new_T_a1085(__c: *mut Self) -> Self {
        let this = Self { base: (*__c).base };
        __Cr___split_buffer_pointer_layout_422cf::<*mut T>::__reset(
            __c as *mut __Cr___split_buffer_pointer_layout_422cf<*mut T>,
        );
        this
    }

    #[inline]
    pub unsafe fn emplace_front(this: *mut Self, __args: *mut *mut T)
    where
        __split_buffer__ConstructTransaction<*mut T, RecyclingZoneAllocator<*mut T>, __Cr___split_buffer_f8d29<*mut T>>:
            rt::Destroy,
    {
        if __Cr___split_buffer_pointer_layout_422cf::<*mut T>::__front_spare(
            this as *const __Cr___split_buffer_pointer_layout_422cf<*mut T>,
        ) == 0
        {
            let end = __Cr___split_buffer_pointer_layout_422cf::<*mut T>::end(
                this as *mut __Cr___split_buffer_pointer_layout_422cf<*mut T>,
            );
            if __Cr___split_buffer_pointer_layout_422cf::<*mut T>::__back_spare(
                this as *const __Cr___split_buffer_pointer_layout_422cf<*mut T>,
            ) > 0
            {
                // The elements are pressed up against the front of the buffer: we need to move them back a
                // little bit to make `emplace_front` have amortised O(1) complexity.
                let mut d = __Cr___split_buffer_pointer_layout_422cf::<*mut T>::__back_spare(
                    this as *const __Cr___split_buffer_pointer_layout_422cf<*mut T>,
                ) as isize;
                d = d.wrapping_add(1) / 2;
                let new_end = end.offset(d);
                __Cr___split_buffer_pointer_layout_422cf::<*mut T>::__set_valid_range(
                    this as *mut __Cr___split_buffer_pointer_layout_422cf<*mut T>,
                    __Cr_move_backward_T_T_T_128_95c83::<*mut T>(
                        __Cr___split_buffer_pointer_layout_422cf::<*mut T>::begin(
                            this as *mut __Cr___split_buffer_pointer_layout_422cf<*mut T>,
                        ),
                        end,
                        new_end,
                    ),
                    new_end,
                );
            } else {
                let c: usize = 2usize
                    .wrapping_mul(__Cr___split_buffer_pointer_layout_422cf::<*mut T>::capacity(
                        this as *const __Cr___split_buffer_pointer_layout_422cf<*mut T>,
                    ))
                    .max(1);
                rt::local!(t, Self);
                Self::ctor(
                    t,
                    c,
                    c.wrapping_add(3) / 4,
                    *__Cr___split_buffer_pointer_layout_422cf::<*mut T>::__get_allocator(
                        this as *mut __Cr___split_buffer_pointer_layout_422cf<*mut T>,
                    ),
                );
                let _t = rt::guard(t);
                Self::__construct_at_end(
                    t,
                    move_iterator::<*mut *mut T>::new(__Cr___split_buffer_pointer_layout_422cf::<*mut T>::begin(
                        this as *mut __Cr___split_buffer_pointer_layout_422cf<*mut T>,
                    )),
                    move_iterator::<*mut *mut T>::new(end),
                );
                __Cr___split_buffer_pointer_layout_422cf::<*mut T>::__swap_without_allocator(
                    this as *mut __Cr___split_buffer_pointer_layout_422cf<*mut T>,
                    t as *mut __Cr___split_buffer_pointer_layout_422cf<*mut T>,
                );
            }
        }
        allocator_traits::<RecyclingZoneAllocator<*mut T>>::__Cr_construct_T_T_T_361_17111::<
            *mut RecyclingZoneAllocator<*mut T>,
            *mut T,
        >(
            __Cr___split_buffer_pointer_layout_422cf::<*mut T>::__get_allocator(
                this as *mut __Cr___split_buffer_pointer_layout_422cf<*mut T>,
            ),
            __Cr___split_buffer_pointer_layout_422cf::<*mut T>::begin(
                this as *mut __Cr___split_buffer_pointer_layout_422cf<*mut T>,
            )
            .sub(1),
            *__args,
        );
        __Cr___split_buffer_pointer_layout_422cf::<*mut T>::__set_valid_range_usize(
            this as *mut __Cr___split_buffer_pointer_layout_422cf<*mut T>,
            __Cr___split_buffer_pointer_layout_422cf::<*mut T>::begin(
                this as *mut __Cr___split_buffer_pointer_layout_422cf<*mut T>,
            )
            .sub(1),
            __Cr___split_buffer_pointer_layout_422cf::<*mut T>::size(
                this as *const __Cr___split_buffer_pointer_layout_422cf<*mut T>,
            )
            .wrapping_add(1),
        );
    }

    #[inline]
    pub unsafe fn emplace_back(this: *mut Self, __args: *mut *mut T)
    where
        __split_buffer__ConstructTransaction<*mut T, RecyclingZoneAllocator<*mut T>, __Cr___split_buffer_f8d29<*mut T>>:
            rt::Destroy,
    {
        let mut end = __Cr___split_buffer_pointer_layout_422cf::<*mut T>::end(
            this as *mut __Cr___split_buffer_pointer_layout_422cf<*mut T>,
        );
        if __Cr___split_buffer_pointer_layout_422cf::<*mut T>::__back_spare(
            this as *const __Cr___split_buffer_pointer_layout_422cf<*mut T>,
        ) == 0
        {
            if __Cr___split_buffer_pointer_layout_422cf::<*mut T>::__front_spare(
                this as *const __Cr___split_buffer_pointer_layout_422cf<*mut T>,
            ) > 0
            {
                let mut d = __Cr___split_buffer_pointer_layout_422cf::<*mut T>::__front_spare(
                    this as *const __Cr___split_buffer_pointer_layout_422cf<*mut T>,
                ) as isize;
                d = d.wrapping_add(1) / 2;
                end = __Cr_move__T_T_T_118_aa873::<*mut T>(
                    __Cr___split_buffer_pointer_layout_422cf::<*mut T>::begin(
                        this as *mut __Cr___split_buffer_pointer_layout_422cf<*mut T>,
                    ),
                    end,
                    __Cr___split_buffer_pointer_layout_422cf::<*mut T>::begin(
                        this as *mut __Cr___split_buffer_pointer_layout_422cf<*mut T>,
                    )
                    .offset(d.wrapping_neg()),
                );
                __Cr___split_buffer_pointer_layout_422cf::<*mut T>::__set_valid_range(
                    this as *mut __Cr___split_buffer_pointer_layout_422cf<*mut T>,
                    __Cr___split_buffer_pointer_layout_422cf::<*mut T>::begin(
                        this as *mut __Cr___split_buffer_pointer_layout_422cf<*mut T>,
                    )
                    .offset(d.wrapping_neg()),
                    end,
                );
            } else {
                let c: usize = 2usize
                    .wrapping_mul(__Cr___split_buffer_pointer_layout_422cf::<*mut T>::capacity(
                        this as *const __Cr___split_buffer_pointer_layout_422cf<*mut T>,
                    ))
                    .max(1);
                rt::local!(t, Self);
                Self::ctor(
                    t,
                    c,
                    c / 4,
                    *__Cr___split_buffer_pointer_layout_422cf::<*mut T>::__get_allocator(
                        this as *mut __Cr___split_buffer_pointer_layout_422cf<*mut T>,
                    ),
                );
                let _t = rt::guard(t);
                Self::__construct_at_end(
                    t,
                    move_iterator::<*mut *mut T>::new(__Cr___split_buffer_pointer_layout_422cf::<*mut T>::begin(
                        this as *mut __Cr___split_buffer_pointer_layout_422cf<*mut T>,
                    )),
                    move_iterator::<*mut *mut T>::new(end),
                );
                __Cr___split_buffer_pointer_layout_422cf::<*mut T>::__swap_without_allocator(
                    this as *mut __Cr___split_buffer_pointer_layout_422cf<*mut T>,
                    t as *mut __Cr___split_buffer_pointer_layout_422cf<*mut T>,
                );
            }
        }
        allocator_traits::<RecyclingZoneAllocator<*mut T>>::__Cr_construct_T_T_T_361_17111::<
            *mut RecyclingZoneAllocator<*mut T>,
            *mut T,
        >(
            __Cr___split_buffer_pointer_layout_422cf::<*mut T>::__get_allocator(
                this as *mut __Cr___split_buffer_pointer_layout_422cf<*mut T>,
            ),
            end,
            *__args,
        );
        end = end.add(1);
        __Cr___split_buffer_pointer_layout_422cf::<*mut T>::__set_sentinel(
            this as *mut __Cr___split_buffer_pointer_layout_422cf<*mut T>,
            end,
        );
    }
}

impl<_Tp: Copy> __Cr___split_buffer_03b59<_Tp> {
    #[inline]
    pub unsafe fn __Cr_clear_0fb45(this: *mut Self) {
        Self::__Cr___destruct_at_end_T_f5f93(
            this,
            __Cr___split_buffer_size_layout_1fc79::<__Cr___split_buffer_03b59<_Tp>, _Tp>::begin(
                this as *mut __Cr___split_buffer_size_layout_1fc79<Self, _Tp>,
            ),
        );
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn __Cr_clear_45099<T: Copy>(this: *mut Self) {
        Self::__Cr___destruct_at_end_T_7be03::<T>(
            this,
            __Cr___split_buffer_size_layout_1fc79::<__Cr___split_buffer_03b59<_Tp>, _Tp>::begin(
                this as *mut __Cr___split_buffer_size_layout_1fc79<Self, _Tp>,
            ),
        );
    }

    #[inline]
    pub unsafe fn __Cr___destruct_at_end_T_f5f93(this: *mut Self, __new_last: *mut _Tp) {
        Self::__Cr___destruct_at_end_T_false_type_7f609(this, __new_last, rt::zeroed!(integral_constant<bool>));
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn __Cr___destruct_at_end_T_7be03<T: Copy>(this: *mut Self, __new_last: *mut _Tp) {
        Self::__Cr___destruct_at_end_T_false_type_4797f::<T>(this, __new_last, rt::zeroed!(integral_constant<bool>));
    }

    ///  Default constructs __n objects starting at `end()`
    ///  throws if construction throws
    ///  Precondition:  __n > 0
    ///  Precondition:  size() + __n <= capacity()
    ///  Postcondition:  size() == size() + __n
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __Cr___construct_at_end_usize_3c2b9(this: *mut Self, __n: usize)
    where
        __split_buffer__ConstructTransaction<_Tp, allocator<_Tp>, __Cr___split_buffer_03b59<_Tp>>: rt::Destroy,
    {
        let mut tx = __split_buffer__ConstructTransaction::<_Tp, allocator<_Tp>, __Cr___split_buffer_03b59<_Tp>>::new(
            this,
            __Cr___split_buffer_size_layout_1fc79::<__Cr___split_buffer_03b59<_Tp>, _Tp>::end(
                this as *mut __Cr___split_buffer_size_layout_1fc79<Self, _Tp>,
            ),
            __n,
        );
        let _tx = rt::guard(&raw mut tx);
        while tx.__pos_ != tx.__end_ {
            allocator_traits::<allocator<_Tp>>::__Cr_construct_T_T_361_564e9::<_Tp>(
                *__Cr___split_buffer_size_layout_1fc79::<__Cr___split_buffer_03b59<_Tp>, _Tp>::__get_allocator(
                    this as *mut __Cr___split_buffer_size_layout_1fc79<Self, _Tp>,
                ),
                tx.__pos_,
            );
            tx.__pos_ = tx.__pos_.add(1);
        }
    }

    ///  Copy constructs __n objects starting at `end()` from __x
    ///  throws if construction throws
    ///  Precondition:  __n > 0
    ///  Precondition:  size() + __n <= capacity()
    ///  Postcondition:  size() == old size() + __n
    ///  Postcondition:  [i] == __x for all i in [size() - __n, __n)
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __construct_at_end_usize_T(this: *mut Self, __n: usize, __x: *const _Tp)
    where
        __split_buffer__ConstructTransaction<_Tp, allocator<_Tp>, __Cr___split_buffer_03b59<_Tp>>: rt::Destroy,
    {
        let mut tx = __split_buffer__ConstructTransaction::<_Tp, allocator<_Tp>, __Cr___split_buffer_03b59<_Tp>>::new(
            this,
            __Cr___split_buffer_size_layout_1fc79::<__Cr___split_buffer_03b59<_Tp>, _Tp>::end(
                this as *mut __Cr___split_buffer_size_layout_1fc79<Self, _Tp>,
            ),
            __n,
        );
        let _tx = rt::guard(&raw mut tx);
        while tx.__pos_ != tx.__end_ {
            allocator_traits::<allocator<_Tp>>::__Cr_construct_T_T_T_361_17111::<allocator<_Tp>, _Tp>(
                *__Cr___split_buffer_size_layout_1fc79::<__Cr___split_buffer_03b59<_Tp>, _Tp>::__get_allocator(
                    this as *mut __Cr___split_buffer_size_layout_1fc79<Self, _Tp>,
                ),
                tx.__pos_,
                *__x,
            );
            tx.__pos_ = tx.__pos_.add(1);
        }
    }

    #[cfg(feature = "torque_base")]
    #[inline]
    pub unsafe fn __Cr___construct_at_end_T_T_789_3c8f1(
        this: *mut Self,
        __first: move_iterator<*mut _Tp>,
        __last: move_iterator<*mut _Tp>,
    ) where
        __split_buffer__ConstructTransaction<_Tp, allocator<_Tp>, __Cr___split_buffer_03b59<_Tp>>: rt::Destroy,
    {
        Self::__Cr___construct_at_end_with_size_T_usize_796_0fdb1(
            this,
            __first,
            __Cr_distance_T_T_73_400bf::<_Tp>(__first, __last) as usize,
        );
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __Cr___construct_at_end_T_T_789_ff967(
        this: *mut Self,
        __first: move_iterator<*mut _Tp>,
        __last: move_iterator<*mut _Tp>,
    ) where
        __split_buffer__ConstructTransaction<_Tp, allocator<_Tp>, __Cr___split_buffer_03b59<_Tp>>: rt::Destroy,
    {
        Self::__Cr___construct_at_end_with_size_T_usize_796_8a18f(
            this,
            __first,
            __Cr_distance_T_T_73_400bf::<_Tp>(__first, __last) as usize,
        );
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __Cr___construct_at_end_T_T_789_23a3b(
        this: *mut Self,
        __first: move_iterator<*mut _Tp>,
        __last: move_iterator<*mut _Tp>,
    ) where
        __split_buffer__ConstructTransaction<_Tp, allocator<_Tp>, __Cr___split_buffer_03b59<_Tp>>: rt::Destroy,
    {
        Self::__Cr___construct_at_end_with_size_T_usize_796_2a09d(
            this,
            __first,
            __Cr_distance_T_T_73_400bf::<_Tp>(__first, __last) as usize,
        );
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __Cr___construct_at_end_with_size_T_usize_796_e75c9(
        this: *mut Self,
        mut __first: *const _Tp,
        __n: usize,
    ) where
        __split_buffer__ConstructTransaction<_Tp, allocator<_Tp>, __Cr___split_buffer_03b59<_Tp>>: rt::Destroy,
    {
        let mut tx = __split_buffer__ConstructTransaction::<_Tp, allocator<_Tp>, __Cr___split_buffer_03b59<_Tp>>::new(
            this,
            __Cr___split_buffer_size_layout_1fc79::<__Cr___split_buffer_03b59<_Tp>, _Tp>::end(
                this as *mut __Cr___split_buffer_size_layout_1fc79<Self, _Tp>,
            ),
            __n,
        );
        let _tx = rt::guard(&raw mut tx);
        while tx.__pos_ != tx.__end_ {
            allocator_traits::<allocator<_Tp>>::__Cr_construct_T_T_T_361_17111::<allocator<_Tp>, _Tp>(
                *__Cr___split_buffer_size_layout_1fc79::<__Cr___split_buffer_03b59<_Tp>, _Tp>::__get_allocator(
                    this as *mut __Cr___split_buffer_size_layout_1fc79<Self, _Tp>,
                ),
                tx.__pos_,
                *__first,
            );
            tx.__pos_ = tx.__pos_.add(1);
            __first = __first.add(1);
        }
    }

    #[cfg(feature = "torque_base")]
    #[inline]
    pub unsafe fn __Cr___construct_at_end_with_size_T_usize_796_0fdb1(
        this: *mut Self,
        mut __first: move_iterator<*mut _Tp>,
        __n: usize,
    ) where
        __split_buffer__ConstructTransaction<_Tp, allocator<_Tp>, __Cr___split_buffer_03b59<_Tp>>: rt::Destroy,
    {
        let mut tx: __split_buffer__ConstructTransaction<_Tp, allocator<_Tp>, Self> =
            __split_buffer__ConstructTransaction::<_Tp, allocator<_Tp>, __Cr___split_buffer_03b59<_Tp>>::new(
                this,
                __Cr___split_buffer_size_layout_1fc79::<__Cr___split_buffer_03b59<_Tp>, _Tp>::end(
                    this as *mut __Cr___split_buffer_size_layout_1fc79<Self, _Tp>,
                ),
                __n,
            );
        let _tx = rt::guard(&raw mut tx);
        while tx.__pos_ != tx.__end_ {
            allocator_traits::<allocator<_Tp>>::__Cr_construct_T_T_T_361_39e6f::<_Tp>(
                *__Cr___split_buffer_size_layout_1fc79::<__Cr___split_buffer_03b59<_Tp>, _Tp>::__get_allocator(
                    this as *mut __Cr___split_buffer_size_layout_1fc79<Self, _Tp>,
                ),
                tx.__pos_,
                *move_iterator::<*mut _Tp>::__Cr_op_deref_const_990fd(&raw const __first),
            );
            tx.__pos_ = tx.__pos_.add(1);
            move_iterator::<*mut _Tp>::__Cr_op_inc_4a153(&raw mut __first);
        }
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __Cr___construct_at_end_with_size_T_usize_796_9a187(
        this: *mut Self,
        mut __first: __wrap_iter<*mut _Tp>,
        __n: usize,
    ) where
        __split_buffer__ConstructTransaction<_Tp, allocator<_Tp>, __Cr___split_buffer_03b59<_Tp>>: rt::Destroy,
    {
        let mut tx = __split_buffer__ConstructTransaction::<_Tp, allocator<_Tp>, __Cr___split_buffer_03b59<_Tp>>::new(
            this,
            __Cr___split_buffer_size_layout_1fc79::<__Cr___split_buffer_03b59<_Tp>, _Tp>::end(
                this as *mut __Cr___split_buffer_size_layout_1fc79<Self, _Tp>,
            ),
            __n,
        );
        let _tx = rt::guard(&raw mut tx);
        while tx.__pos_ != tx.__end_ {
            allocator_traits::<allocator<_Tp>>::__Cr_construct_T_T_T_361_17111::<allocator<_Tp>, _Tp>(
                *__Cr___split_buffer_size_layout_1fc79::<__Cr___split_buffer_03b59<_Tp>, _Tp>::__get_allocator(
                    this as *mut __Cr___split_buffer_size_layout_1fc79<Self, _Tp>,
                ),
                tx.__pos_,
                *__first.op_deref(),
            );
            tx.__pos_ = tx.__pos_.add(1);
            __wrap_iter::<*mut _Tp>::__Cr_op_inc_0be8d(&raw mut __first);
        }
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __Cr___construct_at_end_with_size_T_usize_796_f6c97(
        this: *mut Self,
        mut __first: __wrap_iter<*const _Tp>,
        __n: usize,
    ) where
        __split_buffer__ConstructTransaction<_Tp, allocator<_Tp>, __Cr___split_buffer_03b59<_Tp>>: rt::Destroy,
    {
        let mut tx = __split_buffer__ConstructTransaction::<_Tp, allocator<_Tp>, __Cr___split_buffer_03b59<_Tp>>::new(
            this,
            __Cr___split_buffer_size_layout_1fc79::<__Cr___split_buffer_03b59<_Tp>, _Tp>::end(
                this as *mut __Cr___split_buffer_size_layout_1fc79<Self, _Tp>,
            ),
            __n,
        );
        let _tx = rt::guard(&raw mut tx);
        while tx.__pos_ != tx.__end_ {
            allocator_traits::<allocator<_Tp>>::__Cr_construct_T_T_T_361_17111::<allocator<_Tp>, _Tp>(
                *__Cr___split_buffer_size_layout_1fc79::<__Cr___split_buffer_03b59<_Tp>, _Tp>::__get_allocator(
                    this as *mut __Cr___split_buffer_size_layout_1fc79<Self, _Tp>,
                ),
                tx.__pos_,
                *__first.op_deref(),
            );
            tx.__pos_ = tx.__pos_.add(1);
            __wrap_iter::<*const _Tp>::__Cr_op_inc_9f5ff(&raw mut __first);
        }
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __Cr___construct_at_end_with_size_T_usize_796_8a18f(
        this: *mut Self,
        mut __first: move_iterator<*mut _Tp>,
        __n: usize,
    ) where
        __split_buffer__ConstructTransaction<_Tp, allocator<_Tp>, __Cr___split_buffer_03b59<_Tp>>: rt::Destroy,
    {
        let mut tx = __split_buffer__ConstructTransaction::<_Tp, allocator<_Tp>, __Cr___split_buffer_03b59<_Tp>>::new(
            this,
            __Cr___split_buffer_size_layout_1fc79::<__Cr___split_buffer_03b59<_Tp>, _Tp>::end(
                this as *mut __Cr___split_buffer_size_layout_1fc79<Self, _Tp>,
            ),
            __n,
        );
        let _tx = rt::guard(&raw mut tx);
        while tx.__pos_ != tx.__end_ {
            allocator_traits::<allocator<_Tp>>::__Cr_construct_T_T_T_361_17111::<allocator<_Tp>, _Tp>(
                *__Cr___split_buffer_size_layout_1fc79::<__Cr___split_buffer_03b59<_Tp>, _Tp>::__get_allocator(
                    this as *mut __Cr___split_buffer_size_layout_1fc79<Self, _Tp>,
                ),
                tx.__pos_,
                *move_iterator::<*mut _Tp>::__Cr_op_deref_const_990fd(&raw const __first),
            );
            tx.__pos_ = tx.__pos_.add(1);
            move_iterator::<*mut _Tp>::__Cr_op_inc_4a153(&raw mut __first);
        }
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __Cr___construct_at_end_with_size_T_usize_796_2a09d(
        this: *mut Self,
        mut __first: move_iterator<*mut _Tp>,
        __n: usize,
    ) where
        __split_buffer__ConstructTransaction<_Tp, allocator<_Tp>, __Cr___split_buffer_03b59<_Tp>>: rt::Destroy,
    {
        let mut tx = __split_buffer__ConstructTransaction::<_Tp, allocator<_Tp>, __Cr___split_buffer_03b59<_Tp>>::new(
            this,
            __Cr___split_buffer_size_layout_1fc79::<__Cr___split_buffer_03b59<_Tp>, _Tp>::end(
                this as *mut __Cr___split_buffer_size_layout_1fc79<Self, _Tp>,
            ),
            __n,
        );
        let _tx = rt::guard(&raw mut tx);
        while tx.__pos_ != tx.__end_ {
            allocator_traits::<allocator<_Tp>>::__Cr_construct_T_T_T_361_5c3b5::<allocator<_Tp>, _Tp>(
                *__Cr___split_buffer_size_layout_1fc79::<__Cr___split_buffer_03b59<_Tp>, _Tp>::__get_allocator(
                    this as *mut __Cr___split_buffer_size_layout_1fc79<Self, _Tp>,
                ),
                tx.__pos_,
                move_iterator::<*mut _Tp>::__Cr_op_deref_const_990fd(&raw const __first),
            );
            tx.__pos_ = tx.__pos_.add(1);
            move_iterator::<*mut _Tp>::__Cr_op_inc_4a153(&raw mut __first);
        }
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __Cr___construct_at_end_with_size_T_usize_796_a380b(
        this: *mut Self,
        mut __first: __wrap_iter<*const _Tp>,
        __n: usize,
    ) where
        __split_buffer__ConstructTransaction<_Tp, allocator<_Tp>, __Cr___split_buffer_03b59<_Tp>>: rt::Destroy,
    {
        let mut tx = __split_buffer__ConstructTransaction::<_Tp, allocator<_Tp>, __Cr___split_buffer_03b59<_Tp>>::new(
            this,
            __Cr___split_buffer_size_layout_1fc79::<__Cr___split_buffer_03b59<_Tp>, _Tp>::end(
                this as *mut __Cr___split_buffer_size_layout_1fc79<Self, _Tp>,
            ),
            __n,
        );
        let _tx = rt::guard(&raw mut tx);
        while tx.__pos_ != tx.__end_ {
            allocator_traits::<allocator<_Tp>>::__Cr_construct_T_T_T_361_6f243::<allocator<_Tp>, _Tp>(
                *__Cr___split_buffer_size_layout_1fc79::<__Cr___split_buffer_03b59<_Tp>, _Tp>::__get_allocator(
                    this as *mut __Cr___split_buffer_size_layout_1fc79<Self, _Tp>,
                ),
                tx.__pos_,
                __first.op_deref(),
            );
            tx.__pos_ = tx.__pos_.add(1);
            __wrap_iter::<*const _Tp>::__Cr_op_inc_9f5ff(&raw mut __first);
        }
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __Cr___construct_at_end_with_size_T_usize_796_c55c3(
        this: *mut Self,
        mut __first: *mut _Tp,
        __n: usize,
    ) where
        __split_buffer__ConstructTransaction<_Tp, allocator<_Tp>, __Cr___split_buffer_03b59<_Tp>>: rt::Destroy,
    {
        let mut tx = __split_buffer__ConstructTransaction::<_Tp, allocator<_Tp>, __Cr___split_buffer_03b59<_Tp>>::new(
            this,
            __Cr___split_buffer_size_layout_1fc79::<__Cr___split_buffer_03b59<_Tp>, _Tp>::end(
                this as *mut __Cr___split_buffer_size_layout_1fc79<Self, _Tp>,
            ),
            __n,
        );
        let _tx = rt::guard(&raw mut tx);
        while tx.__pos_ != tx.__end_ {
            allocator_traits::<allocator<_Tp>>::__Cr_construct_T_T_T_361_17111::<allocator<_Tp>, _Tp>(
                *__Cr___split_buffer_size_layout_1fc79::<__Cr___split_buffer_03b59<_Tp>, _Tp>::__get_allocator(
                    this as *mut __Cr___split_buffer_size_layout_1fc79<Self, _Tp>,
                ),
                tx.__pos_,
                *__first,
            );
            tx.__pos_ = tx.__pos_.add(1);
            __first = __first.add(1);
        }
    }

    #[inline]
    pub unsafe fn __Cr___destruct_at_end_T_false_type_7f609(
        this: *mut Self,
        __new_last: *mut _Tp,
        p2: integral_constant<bool>,
    ) {
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        let end = __new_last;
        __Cr___split_buffer_size_layout_1fc79::<__Cr___split_buffer_03b59<_Tp>, _Tp>::__set_sentinel(
            this as *mut __Cr___split_buffer_size_layout_1fc79<Self, _Tp>,
            end,
        );
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn __Cr___destruct_at_end_T_false_type_4797f<T: Copy>(
        this: *mut Self,
        __new_last: *mut _Tp,
        p2: integral_constant<bool>,
    ) {
        let mut end = __Cr___split_buffer_size_layout_1fc79::<__Cr___split_buffer_03b59<_Tp>, _Tp>::end(
            this as *mut __Cr___split_buffer_size_layout_1fc79<Self, _Tp>,
        );
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits::<allocator<_Tp>>::__Cr_destroy_T_T_372_58823::<T>(
                *__Cr___split_buffer_size_layout_1fc79::<__Cr___split_buffer_03b59<_Tp>, _Tp>::__get_allocator(
                    this as *mut __Cr___split_buffer_size_layout_1fc79<Self, _Tp>,
                ),
                end,
            );
        }
        __Cr___split_buffer_size_layout_1fc79::<__Cr___split_buffer_03b59<_Tp>, _Tp>::__set_sentinel(
            this as *mut __Cr___split_buffer_size_layout_1fc79<Self, _Tp>,
            end,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_usize_usize_T_32af3(
        this: *mut Self,
        mut __cap: usize,
        __start: usize,
        __a: allocator<_Tp>,
    ) {
        *(this as *mut __Cr___split_buffer_size_layout_1fc79<Self, _Tp>) =
            __Cr___split_buffer_size_layout_1fc79::<__Cr___split_buffer_03b59<_Tp>, _Tp>::new(__a);
        if __cap > 0 {
            let allocation = __Cr___allocate_at_least_T_usize_45_d375d::<_Tp>(
                __Cr___split_buffer_size_layout_1fc79::<__Cr___split_buffer_03b59<_Tp>, _Tp>::__get_allocator(
                    this as *mut __Cr___split_buffer_size_layout_1fc79<Self, _Tp>,
                ),
                __cap,
            );
            __Cr___split_buffer_size_layout_1fc79::<__Cr___split_buffer_03b59<_Tp>, _Tp>::__set_data(
                this as *mut __Cr___split_buffer_size_layout_1fc79<Self, _Tp>,
                allocation.ptr,
            );
            __cap = allocation.count;
        }
        let begin = __Cr___split_buffer_size_layout_1fc79::<__Cr___split_buffer_03b59<_Tp>, _Tp>::__front_cap(
            this as *mut __Cr___split_buffer_size_layout_1fc79<Self, _Tp>,
        )
        .add(__start);
        __Cr___split_buffer_size_layout_1fc79::<__Cr___split_buffer_03b59<_Tp>, _Tp>::__set_valid_range(
            this as *mut __Cr___split_buffer_size_layout_1fc79<Self, _Tp>,
            begin,
            begin,
        );
        __Cr___split_buffer_size_layout_1fc79::<__Cr___split_buffer_03b59<_Tp>, _Tp>::__set_capacity(
            this as *mut __Cr___split_buffer_size_layout_1fc79<Self, _Tp>,
            __cap,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_usize_usize_T_7c5bb(
        this: *mut Self,
        mut __cap: usize,
        __start: usize,
        __a: allocator<_Tp>,
    ) {
        *(this as *mut __Cr___split_buffer_size_layout_1fc79<Self, _Tp>) =
            __Cr___split_buffer_size_layout_1fc79::<__Cr___split_buffer_03b59<_Tp>, _Tp>::new(__a);
        if __cap > 0 {
            let allocation = __Cr___allocate_at_least_T_usize_45_7b1e9::<_Tp>(
                __Cr___split_buffer_size_layout_1fc79::<__Cr___split_buffer_03b59<_Tp>, _Tp>::__get_allocator(
                    this as *mut __Cr___split_buffer_size_layout_1fc79<Self, _Tp>,
                ),
                __cap,
            );
            __Cr___split_buffer_size_layout_1fc79::<__Cr___split_buffer_03b59<_Tp>, _Tp>::__set_data(
                this as *mut __Cr___split_buffer_size_layout_1fc79<Self, _Tp>,
                allocation.ptr,
            );
            __cap = allocation.count;
        }
        let begin = __Cr___split_buffer_size_layout_1fc79::<__Cr___split_buffer_03b59<_Tp>, _Tp>::__front_cap(
            this as *mut __Cr___split_buffer_size_layout_1fc79<Self, _Tp>,
        )
        .add(__start);
        __Cr___split_buffer_size_layout_1fc79::<__Cr___split_buffer_03b59<_Tp>, _Tp>::__set_valid_range(
            this as *mut __Cr___split_buffer_size_layout_1fc79<Self, _Tp>,
            begin,
            begin,
        );
        __Cr___split_buffer_size_layout_1fc79::<__Cr___split_buffer_03b59<_Tp>, _Tp>::__set_capacity(
            this as *mut __Cr___split_buffer_size_layout_1fc79<Self, _Tp>,
            __cap,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_usize_usize_T_95699(
        this: *mut Self,
        mut __cap: usize,
        __start: usize,
        __a: allocator<_Tp>,
    ) {
        *(this as *mut __Cr___split_buffer_size_layout_1fc79<Self, _Tp>) =
            __Cr___split_buffer_size_layout_1fc79::<__Cr___split_buffer_03b59<_Tp>, _Tp>::new(__a);
        if __cap > 0 {
            let allocation: __allocation_result<*mut _Tp> = __Cr___allocate_at_least_T_usize_45_a23df::<_Tp>(
                __Cr___split_buffer_size_layout_1fc79::<__Cr___split_buffer_03b59<_Tp>, _Tp>::__get_allocator(
                    this as *mut __Cr___split_buffer_size_layout_1fc79<Self, _Tp>,
                ),
                __cap,
            );
            __Cr___split_buffer_size_layout_1fc79::<__Cr___split_buffer_03b59<_Tp>, _Tp>::__set_data(
                this as *mut __Cr___split_buffer_size_layout_1fc79<Self, _Tp>,
                allocation.ptr,
            );
            __cap = allocation.count;
        }
        let begin: *mut _Tp =
            __Cr___split_buffer_size_layout_1fc79::<__Cr___split_buffer_03b59<_Tp>, _Tp>::__front_cap(
                this as *mut __Cr___split_buffer_size_layout_1fc79<Self, _Tp>,
            )
            .add(__start);
        __Cr___split_buffer_size_layout_1fc79::<__Cr___split_buffer_03b59<_Tp>, _Tp>::__set_valid_range(
            this as *mut __Cr___split_buffer_size_layout_1fc79<Self, _Tp>,
            begin,
            begin,
        );
        __Cr___split_buffer_size_layout_1fc79::<__Cr___split_buffer_03b59<_Tp>, _Tp>::__set_capacity(
            this as *mut __Cr___split_buffer_size_layout_1fc79<Self, _Tp>,
            __cap,
        );
    }

    #[inline]
    pub unsafe fn __Cr_dtor_ac4b1(this: *mut Self) {
        Self::__Cr_clear_0fb45(this);
        if !__Cr___split_buffer_size_layout_1fc79::<__Cr___split_buffer_03b59<_Tp>, _Tp>::__front_cap(
            this as *mut __Cr___split_buffer_size_layout_1fc79<Self, _Tp>,
        )
        .is_null()
        {
            allocator_traits::<allocator<_Tp>>::__Cr_deallocate_T_T_usize_3a201(
                __Cr___split_buffer_size_layout_1fc79::<__Cr___split_buffer_03b59<_Tp>, _Tp>::__get_allocator(
                    this as *mut __Cr___split_buffer_size_layout_1fc79<Self, _Tp>,
                ),
                __Cr___split_buffer_size_layout_1fc79::<__Cr___split_buffer_03b59<_Tp>, _Tp>::__front_cap(
                    this as *mut __Cr___split_buffer_size_layout_1fc79<Self, _Tp>,
                ),
                __Cr___split_buffer_size_layout_1fc79::<__Cr___split_buffer_03b59<_Tp>, _Tp>::capacity(
                    this as *const __Cr___split_buffer_size_layout_1fc79<Self, _Tp>,
                ),
            );
        }
    }

    #[inline]
    pub unsafe fn __Cr_dtor_16539(this: *mut Self) {
        Self::__Cr_clear_0fb45(this);
        if !__Cr___split_buffer_size_layout_1fc79::<__Cr___split_buffer_03b59<_Tp>, _Tp>::__front_cap(
            this as *mut __Cr___split_buffer_size_layout_1fc79<Self, _Tp>,
        )
        .is_null()
        {
            allocator_traits::<allocator<_Tp>>::__Cr_deallocate_T_T_usize_80f13(
                __Cr___split_buffer_size_layout_1fc79::<__Cr___split_buffer_03b59<_Tp>, _Tp>::__get_allocator(
                    this as *mut __Cr___split_buffer_size_layout_1fc79<Self, _Tp>,
                ),
                __Cr___split_buffer_size_layout_1fc79::<__Cr___split_buffer_03b59<_Tp>, _Tp>::__front_cap(
                    this as *mut __Cr___split_buffer_size_layout_1fc79<Self, _Tp>,
                ),
                __Cr___split_buffer_size_layout_1fc79::<__Cr___split_buffer_03b59<_Tp>, _Tp>::capacity(
                    this as *const __Cr___split_buffer_size_layout_1fc79<Self, _Tp>,
                ),
            );
        }
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn __Cr_dtor_5a249<T: Copy>(this: *mut Self) {
        Self::__Cr_clear_45099::<T>(this);
        if !__Cr___split_buffer_size_layout_1fc79::<__Cr___split_buffer_03b59<_Tp>, _Tp>::__front_cap(
            this as *mut __Cr___split_buffer_size_layout_1fc79<Self, _Tp>,
        )
        .is_null()
        {
            allocator_traits::<allocator<_Tp>>::__Cr_deallocate_T_T_usize_3a201(
                __Cr___split_buffer_size_layout_1fc79::<__Cr___split_buffer_03b59<_Tp>, _Tp>::__get_allocator(
                    this as *mut __Cr___split_buffer_size_layout_1fc79<Self, _Tp>,
                ),
                __Cr___split_buffer_size_layout_1fc79::<__Cr___split_buffer_03b59<_Tp>, _Tp>::__front_cap(
                    this as *mut __Cr___split_buffer_size_layout_1fc79<Self, _Tp>,
                ),
                __Cr___split_buffer_size_layout_1fc79::<__Cr___split_buffer_03b59<_Tp>, _Tp>::capacity(
                    this as *const __Cr___split_buffer_size_layout_1fc79<Self, _Tp>,
                ),
            );
        }
    }

    #[cfg(feature = "torque_base")]
    #[inline]
    pub unsafe fn __Cr_emplace_back_T_943_0e60b(this: *mut Self, __args: *mut _Tp)
    where
        __split_buffer__ConstructTransaction<_Tp, allocator<_Tp>, __Cr___split_buffer_03b59<_Tp>>: rt::Destroy,
        __Cr___split_buffer_03b59<_Tp>: rt::Destroy,
    {
        let mut end: *mut _Tp = __Cr___split_buffer_size_layout_1fc79::<__Cr___split_buffer_03b59<_Tp>, _Tp>::end(
            this as *mut __Cr___split_buffer_size_layout_1fc79<Self, _Tp>,
        );
        if __Cr___split_buffer_size_layout_1fc79::<__Cr___split_buffer_03b59<_Tp>, _Tp>::__back_spare(
            this as *const __Cr___split_buffer_size_layout_1fc79<Self, _Tp>,
        ) == 0
        {
            if __Cr___split_buffer_size_layout_1fc79::<__Cr___split_buffer_03b59<_Tp>, _Tp>::__front_spare(
                this as *const __Cr___split_buffer_size_layout_1fc79<Self, _Tp>,
            ) > 0
            {
                let mut d = __Cr___split_buffer_size_layout_1fc79::<__Cr___split_buffer_03b59<_Tp>, _Tp>::__front_spare(
                    this as *const __Cr___split_buffer_size_layout_1fc79<Self, _Tp>,
                ) as isize;
                d = d.wrapping_add(1) / 2;
                end = __Cr_move__T_T_T_118_f980f::<_Tp>(
                    __Cr___split_buffer_size_layout_1fc79::<__Cr___split_buffer_03b59<_Tp>, _Tp>::begin(
                        this as *mut __Cr___split_buffer_size_layout_1fc79<Self, _Tp>,
                    ),
                    end,
                    __Cr___split_buffer_size_layout_1fc79::<__Cr___split_buffer_03b59<_Tp>, _Tp>::begin(
                        this as *mut __Cr___split_buffer_size_layout_1fc79<Self, _Tp>,
                    )
                    .offset(d.wrapping_neg()),
                );
                __Cr___split_buffer_size_layout_1fc79::<__Cr___split_buffer_03b59<_Tp>, _Tp>::__set_valid_range(
                    this as *mut __Cr___split_buffer_size_layout_1fc79<Self, _Tp>,
                    __Cr___split_buffer_size_layout_1fc79::<__Cr___split_buffer_03b59<_Tp>, _Tp>::begin(
                        this as *mut __Cr___split_buffer_size_layout_1fc79<Self, _Tp>,
                    )
                    .offset(d.wrapping_neg()),
                    end,
                );
            } else {
                let c: usize = 2usize
                    .wrapping_mul(
                        __Cr___split_buffer_size_layout_1fc79::<__Cr___split_buffer_03b59<_Tp>, _Tp>::capacity(
                            this as *const __Cr___split_buffer_size_layout_1fc79<Self, _Tp>,
                        ),
                    )
                    .max(1);
                rt::local!(t, Self);
                Self::__Cr_ctor_usize_usize_T_95699(
                    t,
                    c,
                    c / 4,
                    *__Cr___split_buffer_size_layout_1fc79::<__Cr___split_buffer_03b59<_Tp>, _Tp>::__get_allocator(
                        this as *mut __Cr___split_buffer_size_layout_1fc79<Self, _Tp>,
                    ),
                );
                let _t = rt::guard(t);
                Self::__Cr___construct_at_end_T_T_789_3c8f1(
                    t,
                    move_iterator::<*mut _Tp>::new(__Cr___split_buffer_size_layout_1fc79::<
                        __Cr___split_buffer_03b59<_Tp>,
                        _Tp,
                    >::begin(
                        this as *mut __Cr___split_buffer_size_layout_1fc79<Self, _Tp>
                    )),
                    move_iterator::<*mut _Tp>::new(end),
                );
                __Cr___split_buffer_size_layout_1fc79::<__Cr___split_buffer_03b59<_Tp>, _Tp>::__swap_without_allocator(
                    this as *mut __Cr___split_buffer_size_layout_1fc79<Self, _Tp>,
                    t as *mut __Cr___split_buffer_size_layout_1fc79<Self, _Tp>,
                );
            }
        }
        allocator_traits::<allocator<_Tp>>::__Cr_construct_T_T_T_361_39e6f::<_Tp>(
            *__Cr___split_buffer_size_layout_1fc79::<__Cr___split_buffer_03b59<_Tp>, _Tp>::__get_allocator(
                this as *mut __Cr___split_buffer_size_layout_1fc79<Self, _Tp>,
            ),
            end,
            *__args,
        );
        end = end.add(1);
        __Cr___split_buffer_size_layout_1fc79::<__Cr___split_buffer_03b59<_Tp>, _Tp>::__set_sentinel(
            this as *mut __Cr___split_buffer_size_layout_1fc79<Self, _Tp>,
            end,
        );
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __Cr_emplace_back_T_943_6e033(this: *mut Self, __args: *const _Tp)
    where
        __split_buffer__ConstructTransaction<_Tp, allocator<_Tp>, __Cr___split_buffer_03b59<_Tp>>: rt::Destroy,
        __Cr___split_buffer_03b59<_Tp>: rt::Destroy,
    {
        let mut end = __Cr___split_buffer_size_layout_1fc79::<__Cr___split_buffer_03b59<_Tp>, _Tp>::end(
            this as *mut __Cr___split_buffer_size_layout_1fc79<Self, _Tp>,
        );
        if __Cr___split_buffer_size_layout_1fc79::<__Cr___split_buffer_03b59<_Tp>, _Tp>::__back_spare(
            this as *const __Cr___split_buffer_size_layout_1fc79<Self, _Tp>,
        ) == 0
        {
            if __Cr___split_buffer_size_layout_1fc79::<__Cr___split_buffer_03b59<_Tp>, _Tp>::__front_spare(
                this as *const __Cr___split_buffer_size_layout_1fc79<Self, _Tp>,
            ) > 0
            {
                let mut d = __Cr___split_buffer_size_layout_1fc79::<__Cr___split_buffer_03b59<_Tp>, _Tp>::__front_spare(
                    this as *const __Cr___split_buffer_size_layout_1fc79<Self, _Tp>,
                ) as isize;
                d = d.wrapping_add(1) / 2;
                end = __Cr_move__T_T_T_118_aa873::<_Tp>(
                    __Cr___split_buffer_size_layout_1fc79::<__Cr___split_buffer_03b59<_Tp>, _Tp>::begin(
                        this as *mut __Cr___split_buffer_size_layout_1fc79<Self, _Tp>,
                    ),
                    end,
                    __Cr___split_buffer_size_layout_1fc79::<__Cr___split_buffer_03b59<_Tp>, _Tp>::begin(
                        this as *mut __Cr___split_buffer_size_layout_1fc79<Self, _Tp>,
                    )
                    .offset(d.wrapping_neg()),
                );
                __Cr___split_buffer_size_layout_1fc79::<__Cr___split_buffer_03b59<_Tp>, _Tp>::__set_valid_range(
                    this as *mut __Cr___split_buffer_size_layout_1fc79<Self, _Tp>,
                    __Cr___split_buffer_size_layout_1fc79::<__Cr___split_buffer_03b59<_Tp>, _Tp>::begin(
                        this as *mut __Cr___split_buffer_size_layout_1fc79<Self, _Tp>,
                    )
                    .offset(d.wrapping_neg()),
                    end,
                );
            } else {
                let c: usize = 2usize
                    .wrapping_mul(
                        __Cr___split_buffer_size_layout_1fc79::<__Cr___split_buffer_03b59<_Tp>, _Tp>::capacity(
                            this as *const __Cr___split_buffer_size_layout_1fc79<Self, _Tp>,
                        ),
                    )
                    .max(1);
                rt::local!(t, Self);
                Self::__Cr_ctor_usize_usize_T_32af3(
                    t,
                    c,
                    c / 4,
                    *__Cr___split_buffer_size_layout_1fc79::<__Cr___split_buffer_03b59<_Tp>, _Tp>::__get_allocator(
                        this as *mut __Cr___split_buffer_size_layout_1fc79<Self, _Tp>,
                    ),
                );
                let _t = rt::guard(t);
                Self::__Cr___construct_at_end_T_T_789_ff967(
                    t,
                    move_iterator::<*mut _Tp>::new(__Cr___split_buffer_size_layout_1fc79::<
                        __Cr___split_buffer_03b59<_Tp>,
                        _Tp,
                    >::begin(
                        this as *mut __Cr___split_buffer_size_layout_1fc79<Self, _Tp>
                    )),
                    move_iterator::<*mut _Tp>::new(end),
                );
                __Cr___split_buffer_size_layout_1fc79::<__Cr___split_buffer_03b59<_Tp>, _Tp>::__swap_without_allocator(
                    this as *mut __Cr___split_buffer_size_layout_1fc79<Self, _Tp>,
                    t as *mut __Cr___split_buffer_size_layout_1fc79<Self, _Tp>,
                );
            }
        }
        allocator_traits::<allocator<_Tp>>::__Cr_construct_T_T_T_361_17111::<allocator<_Tp>, _Tp>(
            *__Cr___split_buffer_size_layout_1fc79::<__Cr___split_buffer_03b59<_Tp>, _Tp>::__get_allocator(
                this as *mut __Cr___split_buffer_size_layout_1fc79<Self, _Tp>,
            ),
            end,
            *__args,
        );
        end = end.add(1);
        __Cr___split_buffer_size_layout_1fc79::<__Cr___split_buffer_03b59<_Tp>, _Tp>::__set_sentinel(
            this as *mut __Cr___split_buffer_size_layout_1fc79<Self, _Tp>,
            end,
        );
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __Cr_emplace_back_T_943_4a6d1(this: *mut Self, __args: *mut _Tp)
    where
        __split_buffer__ConstructTransaction<_Tp, allocator<_Tp>, __Cr___split_buffer_03b59<_Tp>>: rt::Destroy,
        __Cr___split_buffer_03b59<_Tp>: rt::Destroy,
    {
        let mut end = __Cr___split_buffer_size_layout_1fc79::<__Cr___split_buffer_03b59<_Tp>, _Tp>::end(
            this as *mut __Cr___split_buffer_size_layout_1fc79<Self, _Tp>,
        );
        if __Cr___split_buffer_size_layout_1fc79::<__Cr___split_buffer_03b59<_Tp>, _Tp>::__back_spare(
            this as *const __Cr___split_buffer_size_layout_1fc79<Self, _Tp>,
        ) == 0
        {
            if __Cr___split_buffer_size_layout_1fc79::<__Cr___split_buffer_03b59<_Tp>, _Tp>::__front_spare(
                this as *const __Cr___split_buffer_size_layout_1fc79<Self, _Tp>,
            ) > 0
            {
                let mut d = __Cr___split_buffer_size_layout_1fc79::<__Cr___split_buffer_03b59<_Tp>, _Tp>::__front_spare(
                    this as *const __Cr___split_buffer_size_layout_1fc79<Self, _Tp>,
                ) as isize;
                d = d.wrapping_add(1) / 2;
                end = __Cr_move__T_T_T_118_aa873::<_Tp>(
                    __Cr___split_buffer_size_layout_1fc79::<__Cr___split_buffer_03b59<_Tp>, _Tp>::begin(
                        this as *mut __Cr___split_buffer_size_layout_1fc79<Self, _Tp>,
                    ),
                    end,
                    __Cr___split_buffer_size_layout_1fc79::<__Cr___split_buffer_03b59<_Tp>, _Tp>::begin(
                        this as *mut __Cr___split_buffer_size_layout_1fc79<Self, _Tp>,
                    )
                    .offset(d.wrapping_neg()),
                );
                __Cr___split_buffer_size_layout_1fc79::<__Cr___split_buffer_03b59<_Tp>, _Tp>::__set_valid_range(
                    this as *mut __Cr___split_buffer_size_layout_1fc79<Self, _Tp>,
                    __Cr___split_buffer_size_layout_1fc79::<__Cr___split_buffer_03b59<_Tp>, _Tp>::begin(
                        this as *mut __Cr___split_buffer_size_layout_1fc79<Self, _Tp>,
                    )
                    .offset(d.wrapping_neg()),
                    end,
                );
            } else {
                let c: usize = 2usize
                    .wrapping_mul(
                        __Cr___split_buffer_size_layout_1fc79::<__Cr___split_buffer_03b59<_Tp>, _Tp>::capacity(
                            this as *const __Cr___split_buffer_size_layout_1fc79<Self, _Tp>,
                        ),
                    )
                    .max(1);
                rt::local!(t, Self);
                Self::__Cr_ctor_usize_usize_T_32af3(
                    t,
                    c,
                    c / 4,
                    *__Cr___split_buffer_size_layout_1fc79::<__Cr___split_buffer_03b59<_Tp>, _Tp>::__get_allocator(
                        this as *mut __Cr___split_buffer_size_layout_1fc79<Self, _Tp>,
                    ),
                );
                let _t = rt::guard(t);
                Self::__Cr___construct_at_end_T_T_789_ff967(
                    t,
                    move_iterator::<*mut _Tp>::new(__Cr___split_buffer_size_layout_1fc79::<
                        __Cr___split_buffer_03b59<_Tp>,
                        _Tp,
                    >::begin(
                        this as *mut __Cr___split_buffer_size_layout_1fc79<Self, _Tp>
                    )),
                    move_iterator::<*mut _Tp>::new(end),
                );
                __Cr___split_buffer_size_layout_1fc79::<__Cr___split_buffer_03b59<_Tp>, _Tp>::__swap_without_allocator(
                    this as *mut __Cr___split_buffer_size_layout_1fc79<Self, _Tp>,
                    t as *mut __Cr___split_buffer_size_layout_1fc79<Self, _Tp>,
                );
            }
        }
        allocator_traits::<allocator<_Tp>>::__Cr_construct_T_T_T_361_17111::<allocator<_Tp>, _Tp>(
            *__Cr___split_buffer_size_layout_1fc79::<__Cr___split_buffer_03b59<_Tp>, _Tp>::__get_allocator(
                this as *mut __Cr___split_buffer_size_layout_1fc79<Self, _Tp>,
            ),
            end,
            *__args,
        );
        end = end.add(1);
        __Cr___split_buffer_size_layout_1fc79::<__Cr___split_buffer_03b59<_Tp>, _Tp>::__set_sentinel(
            this as *mut __Cr___split_buffer_size_layout_1fc79<Self, _Tp>,
            end,
        );
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __Cr_emplace_back_T_943_f74d5<const N: usize>(this: *mut Self, __args: *mut _Tp)
    where
        __split_buffer__ConstructTransaction<_Tp, allocator<_Tp>, __Cr___split_buffer_03b59<_Tp>>: rt::Destroy,
        __Cr___split_buffer_03b59<_Tp>: rt::Destroy,
    {
        let mut end = __Cr___split_buffer_size_layout_1fc79::<__Cr___split_buffer_03b59<_Tp>, _Tp>::end(
            this as *mut __Cr___split_buffer_size_layout_1fc79<Self, _Tp>,
        );
        if __Cr___split_buffer_size_layout_1fc79::<__Cr___split_buffer_03b59<_Tp>, _Tp>::__back_spare(
            this as *const __Cr___split_buffer_size_layout_1fc79<Self, _Tp>,
        ) == 0
        {
            if __Cr___split_buffer_size_layout_1fc79::<__Cr___split_buffer_03b59<_Tp>, _Tp>::__front_spare(
                this as *const __Cr___split_buffer_size_layout_1fc79<Self, _Tp>,
            ) > 0
            {
                let mut d = __Cr___split_buffer_size_layout_1fc79::<__Cr___split_buffer_03b59<_Tp>, _Tp>::__front_spare(
                    this as *const __Cr___split_buffer_size_layout_1fc79<Self, _Tp>,
                ) as isize;
                d = d.wrapping_add(1) / 2;
                end = __Cr_move__T_T_T_118_e2d17::<_Tp, N>(
                    __Cr___split_buffer_size_layout_1fc79::<__Cr___split_buffer_03b59<_Tp>, _Tp>::begin(
                        this as *mut __Cr___split_buffer_size_layout_1fc79<Self, _Tp>,
                    ),
                    end,
                    __Cr___split_buffer_size_layout_1fc79::<__Cr___split_buffer_03b59<_Tp>, _Tp>::begin(
                        this as *mut __Cr___split_buffer_size_layout_1fc79<Self, _Tp>,
                    )
                    .offset(d.wrapping_neg()),
                );
                __Cr___split_buffer_size_layout_1fc79::<__Cr___split_buffer_03b59<_Tp>, _Tp>::__set_valid_range(
                    this as *mut __Cr___split_buffer_size_layout_1fc79<Self, _Tp>,
                    __Cr___split_buffer_size_layout_1fc79::<__Cr___split_buffer_03b59<_Tp>, _Tp>::begin(
                        this as *mut __Cr___split_buffer_size_layout_1fc79<Self, _Tp>,
                    )
                    .offset(d.wrapping_neg()),
                    end,
                );
            } else {
                let c: usize = 2usize
                    .wrapping_mul(
                        __Cr___split_buffer_size_layout_1fc79::<__Cr___split_buffer_03b59<_Tp>, _Tp>::capacity(
                            this as *const __Cr___split_buffer_size_layout_1fc79<Self, _Tp>,
                        ),
                    )
                    .max(1);
                rt::local!(t, Self);
                Self::__Cr_ctor_usize_usize_T_32af3(
                    t,
                    c,
                    c / 4,
                    *__Cr___split_buffer_size_layout_1fc79::<__Cr___split_buffer_03b59<_Tp>, _Tp>::__get_allocator(
                        this as *mut __Cr___split_buffer_size_layout_1fc79<Self, _Tp>,
                    ),
                );
                let _t = rt::guard(t);
                Self::__Cr___construct_at_end_T_T_789_23a3b(
                    t,
                    move_iterator::<*mut _Tp>::new(__Cr___split_buffer_size_layout_1fc79::<
                        __Cr___split_buffer_03b59<_Tp>,
                        _Tp,
                    >::begin(
                        this as *mut __Cr___split_buffer_size_layout_1fc79<Self, _Tp>
                    )),
                    move_iterator::<*mut _Tp>::new(end),
                );
                __Cr___split_buffer_size_layout_1fc79::<__Cr___split_buffer_03b59<_Tp>, _Tp>::__swap_without_allocator(
                    this as *mut __Cr___split_buffer_size_layout_1fc79<Self, _Tp>,
                    t as *mut __Cr___split_buffer_size_layout_1fc79<Self, _Tp>,
                );
            }
        }
        allocator_traits::<allocator<_Tp>>::__Cr_construct_T_T_T_361_5c3b5::<allocator<_Tp>, _Tp>(
            *__Cr___split_buffer_size_layout_1fc79::<__Cr___split_buffer_03b59<_Tp>, _Tp>::__get_allocator(
                this as *mut __Cr___split_buffer_size_layout_1fc79<Self, _Tp>,
            ),
            end,
            __args,
        );
        end = end.add(1);
        __Cr___split_buffer_size_layout_1fc79::<__Cr___split_buffer_03b59<_Tp>, _Tp>::__set_sentinel(
            this as *mut __Cr___split_buffer_size_layout_1fc79<Self, _Tp>,
            end,
        );
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> __Cr___split_buffer_03b59<BasicPersistent<T, StrongPersistentPolicy>> {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn __Cr_clear_550c3(this: *mut Self) {
        Self::__Cr___destruct_at_end_T_fbc6b(
            this,
            __Cr___split_buffer_size_layout_1fc79::<
                __Cr___split_buffer_03b59<BasicPersistent<T, StrongPersistentPolicy>>,
                BasicPersistent<T, StrongPersistentPolicy>,
            >::begin(
                this as *mut __Cr___split_buffer_size_layout_1fc79<Self, BasicPersistent<T, StrongPersistentPolicy>>,
            ),
        );
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn __Cr___destruct_at_end_T_fbc6b(
        this: *mut Self,
        __new_last: *mut BasicPersistent<T, StrongPersistentPolicy>,
    ) {
        Self::__Cr___destruct_at_end_T_false_type_e7687(this, __new_last, rt::zeroed!(integral_constant<bool>));
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn __Cr___destruct_at_end_T_false_type_e7687(
        this: *mut Self,
        __new_last: *mut BasicPersistent<T, StrongPersistentPolicy>,
        p2: integral_constant<bool>,
    ) {
        let mut end = __Cr___split_buffer_size_layout_1fc79::<
            __Cr___split_buffer_03b59<BasicPersistent<T, StrongPersistentPolicy>>,
            BasicPersistent<T, StrongPersistentPolicy>,
        >::end(
            this as *mut __Cr___split_buffer_size_layout_1fc79<Self, BasicPersistent<T, StrongPersistentPolicy>>,
        );
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits::<allocator<BasicPersistent<T, StrongPersistentPolicy>>>::__Cr_destroy_T_T_372_d053b(
                *__Cr___split_buffer_size_layout_1fc79::<
                    __Cr___split_buffer_03b59<BasicPersistent<T, StrongPersistentPolicy>>,
                    BasicPersistent<T, StrongPersistentPolicy>,
                >::__get_allocator(
                    this as *mut __Cr___split_buffer_size_layout_1fc79<
                        Self,
                        BasicPersistent<T, StrongPersistentPolicy>,
                    >,
                ),
                end,
            );
        }
        __Cr___split_buffer_size_layout_1fc79::<
            __Cr___split_buffer_03b59<BasicPersistent<T, StrongPersistentPolicy>>,
            BasicPersistent<T, StrongPersistentPolicy>,
        >::__set_sentinel(
            this as *mut __Cr___split_buffer_size_layout_1fc79<Self, BasicPersistent<T, StrongPersistentPolicy>>,
            end,
        );
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn __Cr_dtor_51527(this: *mut Self) {
        Self::__Cr_clear_550c3(this);
        if !__Cr___split_buffer_size_layout_1fc79::<
            __Cr___split_buffer_03b59<BasicPersistent<T, StrongPersistentPolicy>>,
            BasicPersistent<T, StrongPersistentPolicy>,
        >::__front_cap(
            this as *mut __Cr___split_buffer_size_layout_1fc79<Self, BasicPersistent<T, StrongPersistentPolicy>>,
        )
        .is_null()
        {
            allocator_traits::<allocator<BasicPersistent<T, StrongPersistentPolicy>>>::__Cr_deallocate_T_T_usize_3a201(
                __Cr___split_buffer_size_layout_1fc79::<
                    __Cr___split_buffer_03b59<BasicPersistent<T, StrongPersistentPolicy>>,
                    BasicPersistent<T, StrongPersistentPolicy>,
                >::__get_allocator(
                    this as *mut __Cr___split_buffer_size_layout_1fc79<
                        Self,
                        BasicPersistent<T, StrongPersistentPolicy>,
                    >,
                ),
                __Cr___split_buffer_size_layout_1fc79::<
                    __Cr___split_buffer_03b59<BasicPersistent<T, StrongPersistentPolicy>>,
                    BasicPersistent<T, StrongPersistentPolicy>,
                >::__front_cap(
                    this as *mut __Cr___split_buffer_size_layout_1fc79<
                        Self,
                        BasicPersistent<T, StrongPersistentPolicy>,
                    >,
                ),
                __Cr___split_buffer_size_layout_1fc79::<
                    __Cr___split_buffer_03b59<BasicPersistent<T, StrongPersistentPolicy>>,
                    BasicPersistent<T, StrongPersistentPolicy>,
                >::capacity(
                    this as *const __Cr___split_buffer_size_layout_1fc79<
                        Self,
                        BasicPersistent<T, StrongPersistentPolicy>,
                    >,
                ),
            );
        }
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> __Cr___split_buffer_03b59<BasicPersistent<T, WeakPersistentPolicy>> {
    #[inline]
    pub unsafe fn __Cr_clear_52a29(this: *mut Self) {
        Self::__Cr___destruct_at_end_T_a28cf(
            this,
            __Cr___split_buffer_size_layout_1fc79::<
                __Cr___split_buffer_03b59<BasicPersistent<T, WeakPersistentPolicy>>,
                BasicPersistent<T, WeakPersistentPolicy>,
            >::begin(
                this as *mut __Cr___split_buffer_size_layout_1fc79<Self, BasicPersistent<T, WeakPersistentPolicy>>,
            ),
        );
    }

    #[inline]
    pub unsafe fn __Cr___destruct_at_end_T_a28cf(
        this: *mut Self,
        __new_last: *mut BasicPersistent<T, WeakPersistentPolicy>,
    ) {
        Self::__Cr___destruct_at_end_T_false_type_327a3(this, __new_last, rt::zeroed!(integral_constant<bool>));
    }

    #[inline]
    pub unsafe fn __Cr___destruct_at_end_T_false_type_327a3(
        this: *mut Self,
        __new_last: *mut BasicPersistent<T, WeakPersistentPolicy>,
        p2: integral_constant<bool>,
    ) {
        let mut end = __Cr___split_buffer_size_layout_1fc79::<
            __Cr___split_buffer_03b59<BasicPersistent<T, WeakPersistentPolicy>>,
            BasicPersistent<T, WeakPersistentPolicy>,
        >::end(
            this as *mut __Cr___split_buffer_size_layout_1fc79<Self, BasicPersistent<T, WeakPersistentPolicy>>,
        );
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits::<allocator<BasicPersistent<T, WeakPersistentPolicy>>>::__Cr_destroy_T_T_372_fc82f(
                *__Cr___split_buffer_size_layout_1fc79::<
                    __Cr___split_buffer_03b59<BasicPersistent<T, WeakPersistentPolicy>>,
                    BasicPersistent<T, WeakPersistentPolicy>,
                >::__get_allocator(
                    this as *mut __Cr___split_buffer_size_layout_1fc79<Self, BasicPersistent<T, WeakPersistentPolicy>>,
                ),
                end,
            );
        }
        __Cr___split_buffer_size_layout_1fc79::<
            __Cr___split_buffer_03b59<BasicPersistent<T, WeakPersistentPolicy>>,
            BasicPersistent<T, WeakPersistentPolicy>,
        >::__set_sentinel(
            this as *mut __Cr___split_buffer_size_layout_1fc79<Self, BasicPersistent<T, WeakPersistentPolicy>>,
            end,
        );
    }

    #[inline]
    pub unsafe fn __Cr_dtor_f4ee5(this: *mut Self) {
        Self::__Cr_clear_52a29(this);
        if !__Cr___split_buffer_size_layout_1fc79::<
            __Cr___split_buffer_03b59<BasicPersistent<T, WeakPersistentPolicy>>,
            BasicPersistent<T, WeakPersistentPolicy>,
        >::__front_cap(
            this as *mut __Cr___split_buffer_size_layout_1fc79<Self, BasicPersistent<T, WeakPersistentPolicy>>,
        )
        .is_null()
        {
            allocator_traits::<allocator<BasicPersistent<T, WeakPersistentPolicy>>>::__Cr_deallocate_T_T_usize_3a201(
                __Cr___split_buffer_size_layout_1fc79::<
                    __Cr___split_buffer_03b59<BasicPersistent<T, WeakPersistentPolicy>>,
                    BasicPersistent<T, WeakPersistentPolicy>,
                >::__get_allocator(
                    this as *mut __Cr___split_buffer_size_layout_1fc79<Self, BasicPersistent<T, WeakPersistentPolicy>>,
                ),
                __Cr___split_buffer_size_layout_1fc79::<
                    __Cr___split_buffer_03b59<BasicPersistent<T, WeakPersistentPolicy>>,
                    BasicPersistent<T, WeakPersistentPolicy>,
                >::__front_cap(
                    this as *mut __Cr___split_buffer_size_layout_1fc79<Self, BasicPersistent<T, WeakPersistentPolicy>>,
                ),
                __Cr___split_buffer_size_layout_1fc79::<
                    __Cr___split_buffer_03b59<BasicPersistent<T, WeakPersistentPolicy>>,
                    BasicPersistent<T, WeakPersistentPolicy>,
                >::capacity(
                    this as *const __Cr___split_buffer_size_layout_1fc79<
                        Self,
                        BasicPersistent<T, WeakPersistentPolicy>,
                    >,
                ),
            );
        }
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy> __Cr___split_buffer_03b59<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>> {
    #[inline]
    pub unsafe fn __Cr_clear_cf7d1(this: *mut Self) {
        Self::__Cr___destruct_at_end_T_572d9(
            this,
            __Cr___split_buffer_size_layout_1fc79::<
                __Cr___split_buffer_03b59<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>,
                DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
            >::begin(
                this as *mut __Cr___split_buffer_size_layout_1fc79<
                    Self,
                    DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
                >,
            ),
        );
    }

    #[inline]
    pub unsafe fn __Cr___destruct_at_end_T_572d9(
        this: *mut Self,
        __new_last: *mut DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
    ) {
        Self::__Cr___destruct_at_end_T_false_type_86ebd(this, __new_last, rt::zeroed!(integral_constant<bool>));
    }

    #[inline]
    pub unsafe fn __Cr___construct_at_end_with_size_T_usize_796_ff545(
        this: *mut Self,
        mut __first: __wrap_iter<*const DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>,
        __n: usize,
    ) where
        __split_buffer__ConstructTransaction<
            DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
            allocator<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>,
            __Cr___split_buffer_03b59<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>,
        >: rt::Destroy,
        vector__ConstructTransaction<T, allocator<T>, __Cr_vector_a38e9<T, allocator<T>>>: rt::Destroy,
    {
        let mut tx = __split_buffer__ConstructTransaction::<
            DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
            allocator<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>,
            __Cr___split_buffer_03b59<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>,
        >::new(
            this,
            __Cr___split_buffer_size_layout_1fc79::<
                __Cr___split_buffer_03b59<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>,
                DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
            >::end(
                this as *mut __Cr___split_buffer_size_layout_1fc79<
                    Self,
                    DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
                >,
            ),
            __n,
        );
        let _tx = rt::guard(&raw mut tx);
        while tx.__pos_ != tx.__end_ {
            allocator_traits::<allocator<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>>::__Cr_construct_T_T_T_361_63c33(*__Cr___split_buffer_size_layout_1fc79::<__Cr___split_buffer_03b59<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>, DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>::__get_allocator(this as *mut __Cr___split_buffer_size_layout_1fc79<Self, DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>), tx.__pos_, __first.op_deref());
            tx.__pos_ = tx.__pos_.add(1);
            __wrap_iter::<*const DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>::__Cr_op_inc_9f5ff(
                &raw mut __first,
            );
        }
    }

    #[inline]
    pub unsafe fn __Cr___destruct_at_end_T_false_type_86ebd(
        this: *mut Self,
        __new_last: *mut DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
        p2: integral_constant<bool>,
    ) {
        let mut end = __Cr___split_buffer_size_layout_1fc79::<
            __Cr___split_buffer_03b59<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>,
            DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
        >::end(
            this as *mut __Cr___split_buffer_size_layout_1fc79<
                Self,
                DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
            >,
        );
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits::<allocator<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>>::__Cr_destroy_T_T_372_6c20b(*__Cr___split_buffer_size_layout_1fc79::<__Cr___split_buffer_03b59<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>, DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>::__get_allocator(this as *mut __Cr___split_buffer_size_layout_1fc79<Self, DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>), end);
        }
        __Cr___split_buffer_size_layout_1fc79::<
            __Cr___split_buffer_03b59<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>,
            DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
        >::__set_sentinel(
            this as *mut __Cr___split_buffer_size_layout_1fc79<
                Self,
                DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
            >,
            end,
        );
    }

    #[inline]
    pub unsafe fn __Cr_dtor_3ba09(this: *mut Self) {
        Self::__Cr_clear_cf7d1(this);
        if !__Cr___split_buffer_size_layout_1fc79::<
            __Cr___split_buffer_03b59<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>,
            DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
        >::__front_cap(
            this as *mut __Cr___split_buffer_size_layout_1fc79<
                Self,
                DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
            >,
        )
        .is_null()
        {
            allocator_traits::<allocator<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>>::__Cr_deallocate_T_T_usize_3a201(__Cr___split_buffer_size_layout_1fc79::<__Cr___split_buffer_03b59<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>, DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>::__get_allocator(this as *mut __Cr___split_buffer_size_layout_1fc79<Self, DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>), __Cr___split_buffer_size_layout_1fc79::<__Cr___split_buffer_03b59<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>, DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>::__front_cap(this as *mut __Cr___split_buffer_size_layout_1fc79<Self, DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>), __Cr___split_buffer_size_layout_1fc79::<__Cr___split_buffer_03b59<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>, DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>::capacity(this as *const __Cr___split_buffer_size_layout_1fc79<Self, DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>));
        }
    }
}

impl<_Tp: Copy, _Allocator: Copy> __Cr___split_buffer_70ae5<_Tp, _Allocator> {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        Self::__destruct_at_end(
            this,
            __Cr___split_buffer_size_layout_e9f3f::<_Tp, _Allocator>::begin(
                this as *mut __Cr___split_buffer_size_layout_e9f3f<_Tp, _Allocator>,
            ),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end(this: *mut Self, __new_last: *mut _Tp) {
        Self::__destruct_at_end_false_type(this, __new_last, rt::zeroed!(integral_constant<bool>));
    }

    #[inline]
    pub unsafe fn __destruct_at_end_false_type(this: *mut Self, __new_last: *mut _Tp, p2: integral_constant<bool>) {
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        let end = __new_last;
        __Cr___split_buffer_size_layout_e9f3f::<_Tp, _Allocator>::__set_sentinel(
            this as *mut __Cr___split_buffer_size_layout_e9f3f<_Tp, _Allocator>,
            end,
        );
    }
}

impl<T: Copy> __Cr___split_buffer_03b59<__Cr_list_f801f<T, allocator<T>>> {
    #[inline]
    pub unsafe fn __Cr_clear_f72cd(this: *mut Self) {
        Self::__Cr___destruct_at_end_T_9f8eb(
            this,
            __Cr___split_buffer_size_layout_1fc79::<
                __Cr___split_buffer_03b59<__Cr_list_f801f<T, allocator<T>>>,
                __Cr_list_f801f<T, allocator<T>>,
            >::begin(
                this as *mut __Cr___split_buffer_size_layout_1fc79<Self, __Cr_list_f801f<T, allocator<T>>>
            ),
        );
    }

    #[inline]
    pub unsafe fn __Cr___destruct_at_end_T_9f8eb(this: *mut Self, __new_last: *mut __Cr_list_f801f<T, allocator<T>>) {
        Self::__Cr___destruct_at_end_T_false_type_58cf5(this, __new_last, rt::zeroed!(integral_constant<bool>));
    }

    #[inline]
    pub unsafe fn __Cr___destruct_at_end_T_false_type_58cf5(
        this: *mut Self,
        __new_last: *mut __Cr_list_f801f<T, allocator<T>>,
        p2: integral_constant<bool>,
    ) {
        let mut end = __Cr___split_buffer_size_layout_1fc79::<
            __Cr___split_buffer_03b59<__Cr_list_f801f<T, allocator<T>>>,
            __Cr_list_f801f<T, allocator<T>>,
        >::end(
            this as *mut __Cr___split_buffer_size_layout_1fc79<Self, __Cr_list_f801f<T, allocator<T>>>
        );
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits::<allocator<__Cr_list_f801f<T, allocator<T>>>>::__Cr_destroy_T_T_372_ffbc1(
                *__Cr___split_buffer_size_layout_1fc79::<
                    __Cr___split_buffer_03b59<__Cr_list_f801f<T, allocator<T>>>,
                    __Cr_list_f801f<T, allocator<T>>,
                >::__get_allocator(
                    this as *mut __Cr___split_buffer_size_layout_1fc79<Self, __Cr_list_f801f<T, allocator<T>>>,
                ),
                end,
            );
        }
        __Cr___split_buffer_size_layout_1fc79::<
            __Cr___split_buffer_03b59<__Cr_list_f801f<T, allocator<T>>>,
            __Cr_list_f801f<T, allocator<T>>,
        >::__set_sentinel(
            this as *mut __Cr___split_buffer_size_layout_1fc79<Self, __Cr_list_f801f<T, allocator<T>>>,
            end,
        );
    }

    #[inline]
    pub unsafe fn __Cr_dtor_00bdb(this: *mut Self) {
        Self::__Cr_clear_f72cd(this);
        if !__Cr___split_buffer_size_layout_1fc79::<
            __Cr___split_buffer_03b59<__Cr_list_f801f<T, allocator<T>>>,
            __Cr_list_f801f<T, allocator<T>>,
        >::__front_cap(
            this as *mut __Cr___split_buffer_size_layout_1fc79<Self, __Cr_list_f801f<T, allocator<T>>>
        )
        .is_null()
        {
            allocator_traits::<allocator<__Cr_list_f801f<T, allocator<T>>>>::__Cr_deallocate_T_T_usize_3a201(
                __Cr___split_buffer_size_layout_1fc79::<
                    __Cr___split_buffer_03b59<__Cr_list_f801f<T, allocator<T>>>,
                    __Cr_list_f801f<T, allocator<T>>,
                >::__get_allocator(
                    this as *mut __Cr___split_buffer_size_layout_1fc79<Self, __Cr_list_f801f<T, allocator<T>>>,
                ),
                __Cr___split_buffer_size_layout_1fc79::<
                    __Cr___split_buffer_03b59<__Cr_list_f801f<T, allocator<T>>>,
                    __Cr_list_f801f<T, allocator<T>>,
                >::__front_cap(
                    this as *mut __Cr___split_buffer_size_layout_1fc79<Self, __Cr_list_f801f<T, allocator<T>>>,
                ),
                __Cr___split_buffer_size_layout_1fc79::<
                    __Cr___split_buffer_03b59<__Cr_list_f801f<T, allocator<T>>>,
                    __Cr_list_f801f<T, allocator<T>>,
                >::capacity(
                    this as *const __Cr___split_buffer_size_layout_1fc79<Self, __Cr_list_f801f<T, allocator<T>>>,
                ),
            );
        }
    }
}

impl<T: Copy> __Cr___split_buffer_03b59<pair<basic_string<i8>, T>> {
    #[inline]
    pub unsafe fn __Cr_clear_f365d(this: *mut Self) {
        Self::__Cr___destruct_at_end_T_e22ad(
            this,
            __Cr___split_buffer_size_layout_1fc79::<
                __Cr___split_buffer_03b59<pair<basic_string<i8>, T>>,
                pair<basic_string<i8>, T>,
            >::begin(this as *mut __Cr___split_buffer_size_layout_1fc79<Self, pair<basic_string<i8>, T>>),
        );
    }

    #[inline]
    pub unsafe fn __Cr___destruct_at_end_T_e22ad(this: *mut Self, __new_last: *mut pair<basic_string<i8>, T>) {
        Self::__Cr___destruct_at_end_T_false_type_57473(this, __new_last, rt::zeroed!(integral_constant<bool>));
    }

    #[inline]
    pub unsafe fn __Cr___destruct_at_end_T_false_type_57473(
        this: *mut Self,
        __new_last: *mut pair<basic_string<i8>, T>,
        p2: integral_constant<bool>,
    ) {
        let mut end =
            __Cr___split_buffer_size_layout_1fc79::<
                __Cr___split_buffer_03b59<pair<basic_string<i8>, T>>,
                pair<basic_string<i8>, T>,
            >::end(this as *mut __Cr___split_buffer_size_layout_1fc79<Self, pair<basic_string<i8>, T>>);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits::<allocator<pair<basic_string<i8>, T>>>::__Cr_destroy_T_T_372_52f8b::<T>(
                *__Cr___split_buffer_size_layout_1fc79::<
                    __Cr___split_buffer_03b59<pair<basic_string<i8>, T>>,
                    pair<basic_string<i8>, T>,
                >::__get_allocator(
                    this as *mut __Cr___split_buffer_size_layout_1fc79<Self, pair<basic_string<i8>, T>>
                ),
                end,
            );
        }
        __Cr___split_buffer_size_layout_1fc79::<
            __Cr___split_buffer_03b59<pair<basic_string<i8>, T>>,
            pair<basic_string<i8>, T>,
        >::__set_sentinel(
            this as *mut __Cr___split_buffer_size_layout_1fc79<Self, pair<basic_string<i8>, T>>, end
        );
    }

    #[inline]
    pub unsafe fn __Cr_dtor_63f4f(this: *mut Self) {
        Self::__Cr_clear_f365d(this);
        if !__Cr___split_buffer_size_layout_1fc79::<
            __Cr___split_buffer_03b59<pair<basic_string<i8>, T>>,
            pair<basic_string<i8>, T>,
        >::__front_cap(this as *mut __Cr___split_buffer_size_layout_1fc79<Self, pair<basic_string<i8>, T>>)
        .is_null()
        {
            allocator_traits::<allocator<pair<basic_string<i8>, T>>>::__Cr_deallocate_T_T_usize_3a201(
                __Cr___split_buffer_size_layout_1fc79::<
                    __Cr___split_buffer_03b59<pair<basic_string<i8>, T>>,
                    pair<basic_string<i8>, T>,
                >::__get_allocator(
                    this as *mut __Cr___split_buffer_size_layout_1fc79<Self, pair<basic_string<i8>, T>>
                ),
                __Cr___split_buffer_size_layout_1fc79::<
                    __Cr___split_buffer_03b59<pair<basic_string<i8>, T>>,
                    pair<basic_string<i8>, T>,
                >::__front_cap(
                    this as *mut __Cr___split_buffer_size_layout_1fc79<Self, pair<basic_string<i8>, T>>
                ),
                __Cr___split_buffer_size_layout_1fc79::<
                    __Cr___split_buffer_03b59<pair<basic_string<i8>, T>>,
                    pair<basic_string<i8>, T>,
                >::capacity(
                    this as *const __Cr___split_buffer_size_layout_1fc79<Self, pair<basic_string<i8>, T>>
                ),
            );
        }
    }
}

impl __Cr___split_buffer_03b59<pair_const_string_const_string> {
    #[inline]
    pub unsafe fn __Cr_clear_2bb72(this: *mut Self) {
        Self::__destruct_at_end_pair_string_string_ptr(
            this,
            __split_buffer_size_layout_a64d::begin(this as *mut __split_buffer_size_layout_a64d),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_pair_string_string_ptr(
        this: *mut Self,
        __new_last: *mut pair_const_string_const_string,
    ) {
        Self::__destruct_at_end_pair_string_string_ptr_false_type(
            this,
            __new_last,
            rt::zeroed!(integral_constant<bool>),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_pair_string_string_ptr_false_type(
        this: *mut Self,
        __new_last: *mut pair_const_string_const_string,
        p2: integral_constant<bool>,
    ) {
        let mut end: *mut pair_const_string_const_string =
            __split_buffer_size_layout_a64d::end(this as *mut __split_buffer_size_layout_a64d);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits::<allocator<pair_const_string_const_string>>::__Cr_destroy_T_T_372_41fd7(
                *__split_buffer_size_layout_a64d::__get_allocator(this as *mut __split_buffer_size_layout_a64d),
                end,
            );
        }
        __split_buffer_size_layout_a64d::__set_sentinel(this as *mut __split_buffer_size_layout_a64d, end);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_9e5c4(this: *mut Self) {
        Self::__Cr_clear_2bb72(this);
        if !__split_buffer_size_layout_a64d::__front_cap(this as *mut __split_buffer_size_layout_a64d).is_null() {
            allocator_traits::<allocator<pair_const_string_const_string>>::__Cr_deallocate_T_T_usize_80f13(
                __split_buffer_size_layout_a64d::__get_allocator(this as *mut __split_buffer_size_layout_a64d),
                __split_buffer_size_layout_a64d::__front_cap(this as *mut __split_buffer_size_layout_a64d),
                __split_buffer_size_layout_a64d::capacity(this as *const __split_buffer_size_layout_a64d),
            );
        }
    }
}

impl<T: Copy, U: Copy> __Cr___split_buffer_03b59<shared_ptr<T, U>> {
    #[inline]
    pub unsafe fn __Cr_clear_a9389(this: *mut Self) {
        Self::__Cr___destruct_at_end_T_b974f(this, __Cr___split_buffer_size_layout_1fc79::<__Cr___split_buffer_03b59<shared_ptr<T, U>>, shared_ptr<T, U>>::begin(this as *mut __Cr___split_buffer_size_layout_1fc79<Self, shared_ptr<T, U>>));
    }

    #[inline]
    pub unsafe fn __Cr___destruct_at_end_T_b974f(this: *mut Self, __new_last: *mut shared_ptr<T, U>) {
        Self::__Cr___destruct_at_end_T_false_type_99717(this, __new_last, rt::zeroed!(integral_constant<bool>));
    }

    #[inline]
    pub unsafe fn __Cr___destruct_at_end_T_false_type_99717(
        this: *mut Self,
        __new_last: *mut shared_ptr<T, U>,
        p2: integral_constant<bool>,
    ) {
        let mut end = __Cr___split_buffer_size_layout_1fc79::<
            __Cr___split_buffer_03b59<shared_ptr<T, U>>,
            shared_ptr<T, U>,
        >::end(this as *mut __Cr___split_buffer_size_layout_1fc79<Self, shared_ptr<T, U>>);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits::<allocator<shared_ptr<T, U>>>::__Cr_destroy_T_T_372_d99d5::<T, U>(*__Cr___split_buffer_size_layout_1fc79::<__Cr___split_buffer_03b59<shared_ptr<T, U>>, shared_ptr<T, U>>::__get_allocator(this as *mut __Cr___split_buffer_size_layout_1fc79<Self, shared_ptr<T, U>>), end);
        }
        __Cr___split_buffer_size_layout_1fc79::<__Cr___split_buffer_03b59<shared_ptr<T, U>>, shared_ptr<T, U>>::__set_sentinel(this as *mut __Cr___split_buffer_size_layout_1fc79<Self, shared_ptr<T, U>>, end);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_f1385(this: *mut Self) {
        Self::__Cr_clear_a9389(this);
        if !__Cr___split_buffer_size_layout_1fc79::<__Cr___split_buffer_03b59<shared_ptr<T, U>>, shared_ptr<T, U>>::__front_cap(this as *mut __Cr___split_buffer_size_layout_1fc79<Self, shared_ptr<T, U>>).is_null() {
            allocator_traits::<allocator<shared_ptr<T, U>>>::__Cr_deallocate_T_T_usize_3a201(__Cr___split_buffer_size_layout_1fc79::<__Cr___split_buffer_03b59<shared_ptr<T, U>>, shared_ptr<T, U>>::__get_allocator(this as *mut __Cr___split_buffer_size_layout_1fc79<Self, shared_ptr<T, U>>), __Cr___split_buffer_size_layout_1fc79::<__Cr___split_buffer_03b59<shared_ptr<T, U>>, shared_ptr<T, U>>::__front_cap(this as *mut __Cr___split_buffer_size_layout_1fc79<Self, shared_ptr<T, U>>), __Cr___split_buffer_size_layout_1fc79::<__Cr___split_buffer_03b59<shared_ptr<T, U>>, shared_ptr<T, U>>::capacity(this as *const __Cr___split_buffer_size_layout_1fc79<Self, shared_ptr<T, U>>));
        }
    }
}

impl __Cr___split_buffer_03b59<basic_string<i8>> {
    #[inline]
    pub unsafe fn __Cr_clear_e068b(this: *mut Self) {
        Self::__destruct_at_end_string_ptr(
            this,
            __split_buffer_size_layout_fe78::begin(this as *mut __split_buffer_size_layout_fe78),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_string_ptr(this: *mut Self, __new_last: *mut basic_string<i8>) {
        Self::__destruct_at_end_string_ptr_false_type(this, __new_last, rt::zeroed!(integral_constant<bool>));
    }

    #[inline]
    pub unsafe fn __destruct_at_end_string_ptr_false_type(
        this: *mut Self,
        __new_last: *mut basic_string<i8>,
        p2: integral_constant<bool>,
    ) {
        let mut end: *mut basic_string<i8> =
            __split_buffer_size_layout_fe78::end(this as *mut __split_buffer_size_layout_fe78);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits_allocator_string::destroy_string_ptr(
                *__split_buffer_size_layout_fe78::__get_allocator(this as *mut __split_buffer_size_layout_fe78),
                end,
            );
        }
        __split_buffer_size_layout_fe78::__set_sentinel(this as *mut __split_buffer_size_layout_fe78, end);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_bee85(this: *mut Self) {
        Self::__Cr_clear_e068b(this);
        if !__split_buffer_size_layout_fe78::__front_cap(this as *mut __split_buffer_size_layout_fe78).is_null() {
            allocator_traits_allocator_string::__Cr_deallocate_T_T_usize_80f13(
                __split_buffer_size_layout_fe78::__get_allocator(this as *mut __split_buffer_size_layout_fe78),
                __split_buffer_size_layout_fe78::__front_cap(this as *mut __split_buffer_size_layout_fe78),
                __split_buffer_size_layout_fe78::capacity(this as *const __split_buffer_size_layout_fe78),
            );
        }
    }
}

impl<T: Copy> __Cr___split_buffer_03b59<__Cr_unique_ptr_80a71<[T; 0], *mut T>> {
    #[inline]
    pub unsafe fn __Cr_clear_c8ea7(this: *mut Self) {
        Self::__Cr___destruct_at_end_T_8f205(
            this,
            __Cr___split_buffer_size_layout_1fc79::<
                __Cr___split_buffer_03b59<__Cr_unique_ptr_80a71<[T; 0], *mut T>>,
                __Cr_unique_ptr_80a71<[T; 0], *mut T>,
            >::begin(
                this as *mut __Cr___split_buffer_size_layout_1fc79<Self, __Cr_unique_ptr_80a71<[T; 0], *mut T>>
            ),
        );
    }

    #[inline]
    pub unsafe fn __Cr___destruct_at_end_T_8f205(
        this: *mut Self,
        __new_last: *mut __Cr_unique_ptr_80a71<[T; 0], *mut T>,
    ) {
        Self::__Cr___destruct_at_end_T_false_type_1386d(this, __new_last, rt::zeroed!(integral_constant<bool>));
    }

    #[inline]
    pub unsafe fn __Cr___destruct_at_end_T_false_type_1386d(
        this: *mut Self,
        __new_last: *mut __Cr_unique_ptr_80a71<[T; 0], *mut T>,
        p2: integral_constant<bool>,
    ) {
        let mut end = __Cr___split_buffer_size_layout_1fc79::<
            __Cr___split_buffer_03b59<__Cr_unique_ptr_80a71<[T; 0], *mut T>>,
            __Cr_unique_ptr_80a71<[T; 0], *mut T>,
        >::end(
            this as *mut __Cr___split_buffer_size_layout_1fc79<Self, __Cr_unique_ptr_80a71<[T; 0], *mut T>>
        );
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits::<allocator<__Cr_unique_ptr_80a71<[T; 0], *mut T>>>::__Cr_destroy_T_T_372_252f3(
                *__Cr___split_buffer_size_layout_1fc79::<
                    __Cr___split_buffer_03b59<__Cr_unique_ptr_80a71<[T; 0], *mut T>>,
                    __Cr_unique_ptr_80a71<[T; 0], *mut T>,
                >::__get_allocator(
                    this as *mut __Cr___split_buffer_size_layout_1fc79<Self, __Cr_unique_ptr_80a71<[T; 0], *mut T>>,
                ),
                end,
            );
        }
        __Cr___split_buffer_size_layout_1fc79::<
            __Cr___split_buffer_03b59<__Cr_unique_ptr_80a71<[T; 0], *mut T>>,
            __Cr_unique_ptr_80a71<[T; 0], *mut T>,
        >::__set_sentinel(
            this as *mut __Cr___split_buffer_size_layout_1fc79<Self, __Cr_unique_ptr_80a71<[T; 0], *mut T>>,
            end,
        );
    }

    #[inline]
    pub unsafe fn __Cr_dtor_27a2f(this: *mut Self) {
        Self::__Cr_clear_c8ea7(this);
        if !__Cr___split_buffer_size_layout_1fc79::<
            __Cr___split_buffer_03b59<__Cr_unique_ptr_80a71<[T; 0], *mut T>>,
            __Cr_unique_ptr_80a71<[T; 0], *mut T>,
        >::__front_cap(
            this as *mut __Cr___split_buffer_size_layout_1fc79<Self, __Cr_unique_ptr_80a71<[T; 0], *mut T>>
        )
        .is_null()
        {
            allocator_traits::<allocator<__Cr_unique_ptr_80a71<[T; 0], *mut T>>>::__Cr_deallocate_T_T_usize_3a201(
                __Cr___split_buffer_size_layout_1fc79::<
                    __Cr___split_buffer_03b59<__Cr_unique_ptr_80a71<[T; 0], *mut T>>,
                    __Cr_unique_ptr_80a71<[T; 0], *mut T>,
                >::__get_allocator(
                    this as *mut __Cr___split_buffer_size_layout_1fc79<Self, __Cr_unique_ptr_80a71<[T; 0], *mut T>>,
                ),
                __Cr___split_buffer_size_layout_1fc79::<
                    __Cr___split_buffer_03b59<__Cr_unique_ptr_80a71<[T; 0], *mut T>>,
                    __Cr_unique_ptr_80a71<[T; 0], *mut T>,
                >::__front_cap(
                    this as *mut __Cr___split_buffer_size_layout_1fc79<Self, __Cr_unique_ptr_80a71<[T; 0], *mut T>>,
                ),
                __Cr___split_buffer_size_layout_1fc79::<
                    __Cr___split_buffer_03b59<__Cr_unique_ptr_80a71<[T; 0], *mut T>>,
                    __Cr_unique_ptr_80a71<[T; 0], *mut T>,
                >::capacity(
                    this as *const __Cr___split_buffer_size_layout_1fc79<Self, __Cr_unique_ptr_80a71<[T; 0], *mut T>>,
                ),
            );
        }
    }
}

impl<T: Copy> __Cr___split_buffer_03b59<__Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>> {
    #[inline]
    pub unsafe fn __Cr_clear_ddcdf(this: *mut Self) {
        Self::__Cr___destruct_at_end_T_7b749(
            this,
            __Cr___split_buffer_size_layout_1fc79::<
                __Cr___split_buffer_03b59<__Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
                __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>,
            >::begin(
                this as *mut __Cr___split_buffer_size_layout_1fc79<
                    Self,
                    __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>,
                >,
            ),
        );
    }

    #[inline]
    pub unsafe fn __Cr___destruct_at_end_T_7b749(
        this: *mut Self,
        __new_last: *mut __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>,
    ) {
        Self::__Cr___destruct_at_end_T_false_type_58815(this, __new_last, rt::zeroed!(integral_constant<bool>));
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __Cr___construct_at_end_usize_daae1(this: *mut Self, __n: usize)
    where
        __split_buffer__ConstructTransaction<
            __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>,
            allocator<__Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
            __Cr___split_buffer_03b59<__Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
        >: rt::Destroy,
    {
        let mut tx = __split_buffer__ConstructTransaction::<
            __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>,
            allocator<__Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
            __Cr___split_buffer_03b59<__Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
        >::new(
            this,
            __Cr___split_buffer_size_layout_1fc79::<
                __Cr___split_buffer_03b59<__Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
                __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>,
            >::end(
                this as *mut __Cr___split_buffer_size_layout_1fc79<
                    Self,
                    __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>,
                >,
            ),
            __n,
        );
        let _tx = rt::guard(&raw mut tx);
        while tx.__pos_ != tx.__end_ {
            allocator_traits::<allocator<__Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>>::__Cr_construct_T_T_361_6709d(*__Cr___split_buffer_size_layout_1fc79::<__Cr___split_buffer_03b59<__Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>::__get_allocator(this as *mut __Cr___split_buffer_size_layout_1fc79<Self, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>), tx.__pos_);
            tx.__pos_ = tx.__pos_.add(1);
        }
    }

    #[inline]
    pub unsafe fn __Cr___destruct_at_end_T_false_type_58815(
        this: *mut Self,
        __new_last: *mut __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>,
        p2: integral_constant<bool>,
    ) {
        let mut end = __Cr___split_buffer_size_layout_1fc79::<
            __Cr___split_buffer_03b59<__Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
            __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>,
        >::end(
            this as *mut __Cr___split_buffer_size_layout_1fc79<
                Self,
                __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>,
            >,
        );
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits::<allocator<__Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>>::__Cr_destroy_T_T_372_62c25(*__Cr___split_buffer_size_layout_1fc79::<__Cr___split_buffer_03b59<__Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>::__get_allocator(this as *mut __Cr___split_buffer_size_layout_1fc79<Self, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>), end);
        }
        __Cr___split_buffer_size_layout_1fc79::<
            __Cr___split_buffer_03b59<__Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
            __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>,
        >::__set_sentinel(
            this as *mut __Cr___split_buffer_size_layout_1fc79<
                Self,
                __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>,
            >,
            end,
        );
    }

    #[inline]
    pub unsafe fn __Cr_dtor_07d8d(this: *mut Self) {
        Self::__Cr_clear_ddcdf(this);
        if !__Cr___split_buffer_size_layout_1fc79::<
            __Cr___split_buffer_03b59<__Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
            __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>,
        >::__front_cap(
            this as *mut __Cr___split_buffer_size_layout_1fc79<
                Self,
                __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>,
            >,
        )
        .is_null()
        {
            allocator_traits::<allocator<__Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>>::__Cr_deallocate_T_T_usize_3a201(__Cr___split_buffer_size_layout_1fc79::<__Cr___split_buffer_03b59<__Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>::__get_allocator(this as *mut __Cr___split_buffer_size_layout_1fc79<Self, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>), __Cr___split_buffer_size_layout_1fc79::<__Cr___split_buffer_03b59<__Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>::__front_cap(this as *mut __Cr___split_buffer_size_layout_1fc79<Self, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>), __Cr___split_buffer_size_layout_1fc79::<__Cr___split_buffer_03b59<__Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>::capacity(this as *const __Cr___split_buffer_size_layout_1fc79<Self, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>));
        }
    }
}

impl<T: Copy> __Cr___split_buffer_03b59<__Cr_vector_a38e9<T, allocator<T>>> {
    #[inline]
    pub unsafe fn __Cr_clear_b4579(this: *mut Self) {
        Self::__Cr___destruct_at_end_T_40e9d(
            this,
            __Cr___split_buffer_size_layout_1fc79::<
                __Cr___split_buffer_03b59<__Cr_vector_a38e9<T, allocator<T>>>,
                __Cr_vector_a38e9<T, allocator<T>>,
            >::begin(
                this as *mut __Cr___split_buffer_size_layout_1fc79<Self, __Cr_vector_a38e9<T, allocator<T>>>
            ),
        );
    }

    #[inline]
    pub unsafe fn __Cr___destruct_at_end_T_40e9d(this: *mut Self, __new_last: *mut __Cr_vector_a38e9<T, allocator<T>>) {
        Self::__Cr___destruct_at_end_T_false_type_3aff7(this, __new_last, rt::zeroed!(integral_constant<bool>));
    }

    #[inline]
    pub unsafe fn __Cr___destruct_at_end_T_false_type_3aff7(
        this: *mut Self,
        __new_last: *mut __Cr_vector_a38e9<T, allocator<T>>,
        p2: integral_constant<bool>,
    ) {
        let mut end = __Cr___split_buffer_size_layout_1fc79::<
            __Cr___split_buffer_03b59<__Cr_vector_a38e9<T, allocator<T>>>,
            __Cr_vector_a38e9<T, allocator<T>>,
        >::end(
            this as *mut __Cr___split_buffer_size_layout_1fc79<Self, __Cr_vector_a38e9<T, allocator<T>>>
        );
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits::<allocator<__Cr_vector_a38e9<T, allocator<T>>>>::__Cr_destroy_T_T_372_1c663::<T>(
                *__Cr___split_buffer_size_layout_1fc79::<
                    __Cr___split_buffer_03b59<__Cr_vector_a38e9<T, allocator<T>>>,
                    __Cr_vector_a38e9<T, allocator<T>>,
                >::__get_allocator(
                    this as *mut __Cr___split_buffer_size_layout_1fc79<Self, __Cr_vector_a38e9<T, allocator<T>>>,
                ),
                end,
            );
        }
        __Cr___split_buffer_size_layout_1fc79::<
            __Cr___split_buffer_03b59<__Cr_vector_a38e9<T, allocator<T>>>,
            __Cr_vector_a38e9<T, allocator<T>>,
        >::__set_sentinel(
            this as *mut __Cr___split_buffer_size_layout_1fc79<Self, __Cr_vector_a38e9<T, allocator<T>>>,
            end,
        );
    }

    #[inline]
    pub unsafe fn __Cr_dtor_625b7(this: *mut Self) {
        Self::__Cr_clear_b4579(this);
        if !__Cr___split_buffer_size_layout_1fc79::<
            __Cr___split_buffer_03b59<__Cr_vector_a38e9<T, allocator<T>>>,
            __Cr_vector_a38e9<T, allocator<T>>,
        >::__front_cap(
            this as *mut __Cr___split_buffer_size_layout_1fc79<Self, __Cr_vector_a38e9<T, allocator<T>>>
        )
        .is_null()
        {
            allocator_traits::<allocator<__Cr_vector_a38e9<T, allocator<T>>>>::__Cr_deallocate_T_T_usize_3a201(
                __Cr___split_buffer_size_layout_1fc79::<
                    __Cr___split_buffer_03b59<__Cr_vector_a38e9<T, allocator<T>>>,
                    __Cr_vector_a38e9<T, allocator<T>>,
                >::__get_allocator(
                    this as *mut __Cr___split_buffer_size_layout_1fc79<Self, __Cr_vector_a38e9<T, allocator<T>>>,
                ),
                __Cr___split_buffer_size_layout_1fc79::<
                    __Cr___split_buffer_03b59<__Cr_vector_a38e9<T, allocator<T>>>,
                    __Cr_vector_a38e9<T, allocator<T>>,
                >::__front_cap(
                    this as *mut __Cr___split_buffer_size_layout_1fc79<Self, __Cr_vector_a38e9<T, allocator<T>>>,
                ),
                __Cr___split_buffer_size_layout_1fc79::<
                    __Cr___split_buffer_03b59<__Cr_vector_a38e9<T, allocator<T>>>,
                    __Cr_vector_a38e9<T, allocator<T>>,
                >::capacity(
                    this as *const __Cr___split_buffer_size_layout_1fc79<Self, __Cr_vector_a38e9<T, allocator<T>>>,
                ),
            );
        }
    }
}

#[cfg(feature = "testing")]
impl<T: Copy, U: Copy> __Cr___split_buffer_03b59<ParameterizedTestSuiteInfo_InstantiationInfo<T, U>> {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn __Cr_clear_46d65(this: *mut Self) {
        Self::__destruct_at_end_InstantiationInfo_ptr(
            this,
            __Cr___split_buffer_size_layout_1fc79::<
                __Cr___split_buffer_03b59<ParameterizedTestSuiteInfo_InstantiationInfo<T, U>>,
                ParameterizedTestSuiteInfo_InstantiationInfo<T, U>,
            >::begin(
                this as *mut __Cr___split_buffer_size_layout_1fc79<
                    Self,
                    ParameterizedTestSuiteInfo_InstantiationInfo<T, U>,
                >,
            ),
        );
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn __destruct_at_end_InstantiationInfo_ptr(
        this: *mut Self,
        __new_last: *mut ParameterizedTestSuiteInfo_InstantiationInfo<T, U>,
    ) {
        Self::__destruct_at_end_InstantiationInfo_ptr_false_type(
            this,
            __new_last,
            rt::zeroed!(integral_constant<bool>),
        );
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn __destruct_at_end_InstantiationInfo_ptr_false_type(
        this: *mut Self,
        __new_last: *mut ParameterizedTestSuiteInfo_InstantiationInfo<T, U>,
        p2: integral_constant<bool>,
    ) {
        let mut end = __Cr___split_buffer_size_layout_1fc79::<
            __Cr___split_buffer_03b59<ParameterizedTestSuiteInfo_InstantiationInfo<T, U>>,
            ParameterizedTestSuiteInfo_InstantiationInfo<T, U>,
        >::end(
            this as *mut __Cr___split_buffer_size_layout_1fc79<
                Self,
                ParameterizedTestSuiteInfo_InstantiationInfo<T, U>,
            >,
        );
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits::<allocator<ParameterizedTestSuiteInfo_InstantiationInfo<T, U>>>::destroy_allocator_InstantiationInfo_ref(*__Cr___split_buffer_size_layout_1fc79::<__Cr___split_buffer_03b59<ParameterizedTestSuiteInfo_InstantiationInfo<T, U>>, ParameterizedTestSuiteInfo_InstantiationInfo<T, U>>::__get_allocator(this as *mut __Cr___split_buffer_size_layout_1fc79<Self, ParameterizedTestSuiteInfo_InstantiationInfo<T, U>>), end);
        }
        __Cr___split_buffer_size_layout_1fc79::<
            __Cr___split_buffer_03b59<ParameterizedTestSuiteInfo_InstantiationInfo<T, U>>,
            ParameterizedTestSuiteInfo_InstantiationInfo<T, U>,
        >::__set_sentinel(
            this as *mut __Cr___split_buffer_size_layout_1fc79<
                Self,
                ParameterizedTestSuiteInfo_InstantiationInfo<T, U>,
            >,
            end,
        );
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn __Cr_dtor_3d097(this: *mut Self) {
        Self::__Cr_clear_46d65(this);
        if !__Cr___split_buffer_size_layout_1fc79::<
            __Cr___split_buffer_03b59<ParameterizedTestSuiteInfo_InstantiationInfo<T, U>>,
            ParameterizedTestSuiteInfo_InstantiationInfo<T, U>,
        >::__front_cap(
            this as *mut __Cr___split_buffer_size_layout_1fc79<
                Self,
                ParameterizedTestSuiteInfo_InstantiationInfo<T, U>,
            >,
        )
        .is_null()
        {
            allocator_traits::<allocator<ParameterizedTestSuiteInfo_InstantiationInfo<T, U>>>::__Cr_deallocate_T_T_usize_3a201(__Cr___split_buffer_size_layout_1fc79::<__Cr___split_buffer_03b59<ParameterizedTestSuiteInfo_InstantiationInfo<T, U>>, ParameterizedTestSuiteInfo_InstantiationInfo<T, U>>::__get_allocator(this as *mut __Cr___split_buffer_size_layout_1fc79<Self, ParameterizedTestSuiteInfo_InstantiationInfo<T, U>>), __Cr___split_buffer_size_layout_1fc79::<__Cr___split_buffer_03b59<ParameterizedTestSuiteInfo_InstantiationInfo<T, U>>, ParameterizedTestSuiteInfo_InstantiationInfo<T, U>>::__front_cap(this as *mut __Cr___split_buffer_size_layout_1fc79<Self, ParameterizedTestSuiteInfo_InstantiationInfo<T, U>>), __Cr___split_buffer_size_layout_1fc79::<__Cr___split_buffer_03b59<ParameterizedTestSuiteInfo_InstantiationInfo<T, U>>, ParameterizedTestSuiteInfo_InstantiationInfo<T, U>>::capacity(this as *const __Cr___split_buffer_size_layout_1fc79<Self, ParameterizedTestSuiteInfo_InstantiationInfo<T, U>>));
        }
    }
}

impl __split_buffer_usize_3b9e {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        Self::__destruct_at_end(
            this,
            __Cr___split_buffer_size_layout_1fc79::<Self, usize>::begin(
                this as *mut __Cr___split_buffer_size_layout_1fc79<Self, usize>,
            ),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end(this: *mut Self, __new_last: *mut usize) {
        Self::__destruct_at_end_false_type(this, __new_last, rt::zeroed!(integral_constant<bool>));
    }

    #[inline]
    pub unsafe fn __destruct_at_end_false_type(this: *mut Self, __new_last: *mut usize, p2: integral_constant<bool>) {
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        let end = __new_last;
        __Cr___split_buffer_size_layout_1fc79::<Self, usize>::__set_sentinel(
            this as *mut __Cr___split_buffer_size_layout_1fc79<Self, usize>,
            end,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_usize_usize_allocator_usize_ref_0f961(
        this: *mut Self,
        mut __cap: usize,
        __start: usize,
        __a: allocator<usize>,
    ) {
        *(this as *mut __Cr___split_buffer_size_layout_1fc79<Self, usize>) =
            __Cr___split_buffer_size_layout_1fc79::<Self, usize>::new(__a);
        if __cap > 0 {
            let allocation = __Cr___allocate_at_least_T_usize_45_d375d::<usize>(
                __Cr___split_buffer_size_layout_1fc79::<Self, usize>::__get_allocator(
                    this as *mut __Cr___split_buffer_size_layout_1fc79<Self, usize>,
                ),
                __cap,
            );
            __Cr___split_buffer_size_layout_1fc79::<Self, usize>::__set_data(
                this as *mut __Cr___split_buffer_size_layout_1fc79<Self, usize>,
                allocation.ptr,
            );
            __cap = allocation.count;
        }
        let begin = __Cr___split_buffer_size_layout_1fc79::<Self, usize>::__front_cap(
            this as *mut __Cr___split_buffer_size_layout_1fc79<Self, usize>,
        )
        .add(__start);
        __Cr___split_buffer_size_layout_1fc79::<Self, usize>::__set_valid_range(
            this as *mut __Cr___split_buffer_size_layout_1fc79<Self, usize>,
            begin,
            begin,
        );
        __Cr___split_buffer_size_layout_1fc79::<Self, usize>::__set_capacity(
            this as *mut __Cr___split_buffer_size_layout_1fc79<Self, usize>,
            __cap,
        );
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::clear(this);
        if !__Cr___split_buffer_size_layout_1fc79::<Self, usize>::__front_cap(
            this as *mut __Cr___split_buffer_size_layout_1fc79<Self, usize>,
        )
        .is_null()
        {
            allocator_traits::<allocator<usize>>::__Cr_deallocate_T_T_usize_80f13(
                __Cr___split_buffer_size_layout_1fc79::<Self, usize>::__get_allocator(
                    this as *mut __Cr___split_buffer_size_layout_1fc79<Self, usize>,
                ),
                __Cr___split_buffer_size_layout_1fc79::<Self, usize>::__front_cap(
                    this as *mut __Cr___split_buffer_size_layout_1fc79<Self, usize>,
                ),
                __Cr___split_buffer_size_layout_1fc79::<Self, usize>::capacity(
                    this as *const __Cr___split_buffer_size_layout_1fc79<Self, usize>,
                ),
            );
        }
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> __Cr___split_buffer_03b59<Global<T>> {
    #[inline]
    pub unsafe fn __Cr_clear_e2d6b(this: *mut Self) {
        Self::__Cr___destruct_at_end_T_0b6cb(
            this,
            __Cr___split_buffer_size_layout_1fc79::<__Cr___split_buffer_03b59<Global<T>>, Global<T>>::begin(
                this as *mut __Cr___split_buffer_size_layout_1fc79<Self, Global<T>>,
            ),
        );
    }

    #[inline]
    pub unsafe fn __Cr___destruct_at_end_T_0b6cb(this: *mut Self, __new_last: *mut Global<T>) {
        Self::__Cr___destruct_at_end_T_false_type_6ae93(this, __new_last, rt::zeroed!(integral_constant<bool>));
    }

    #[inline]
    pub unsafe fn __Cr___destruct_at_end_T_false_type_6ae93(
        this: *mut Self,
        __new_last: *mut Global<T>,
        p2: integral_constant<bool>,
    ) {
        let mut end = __Cr___split_buffer_size_layout_1fc79::<__Cr___split_buffer_03b59<Global<T>>, Global<T>>::end(
            this as *mut __Cr___split_buffer_size_layout_1fc79<Self, Global<T>>,
        );
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits::<allocator<Global<T>>>::__Cr_destroy_T_T_372_58101(*__Cr___split_buffer_size_layout_1fc79::<__Cr___split_buffer_03b59<Global<T>>, Global<T>>::__get_allocator(this as *mut __Cr___split_buffer_size_layout_1fc79<Self, Global<T>>), end);
        }
        __Cr___split_buffer_size_layout_1fc79::<__Cr___split_buffer_03b59<Global<T>>, Global<T>>::__set_sentinel(
            this as *mut __Cr___split_buffer_size_layout_1fc79<Self, Global<T>>,
            end,
        );
    }

    #[inline]
    pub unsafe fn __Cr_dtor_79863(this: *mut Self) {
        Self::__Cr_clear_e2d6b(this);
        if !__Cr___split_buffer_size_layout_1fc79::<__Cr___split_buffer_03b59<Global<T>>, Global<T>>::__front_cap(
            this as *mut __Cr___split_buffer_size_layout_1fc79<Self, Global<T>>,
        )
        .is_null()
        {
            allocator_traits::<allocator<Global<T>>>::__Cr_deallocate_T_T_usize_3a201(__Cr___split_buffer_size_layout_1fc79::<__Cr___split_buffer_03b59<Global<T>>, Global<T>>::__get_allocator(this as *mut __Cr___split_buffer_size_layout_1fc79<Self, Global<T>>), __Cr___split_buffer_size_layout_1fc79::<__Cr___split_buffer_03b59<Global<T>>, Global<T>>::__front_cap(this as *mut __Cr___split_buffer_size_layout_1fc79<Self, Global<T>>), __Cr___split_buffer_size_layout_1fc79::<__Cr___split_buffer_03b59<Global<T>>, Global<T>>::capacity(this as *const __Cr___split_buffer_size_layout_1fc79<Self, Global<T>>));
        }
    }
}

impl __Cr___split_buffer_03b59<OS_SharedLibraryAddress> {
    #[inline]
    pub unsafe fn __Cr_clear_74681(this: *mut Self) {
        Self::__destruct_at_end_SharedLibraryAddress_ptr(
            this,
            __split_buffer_size_layout_4cbd::begin(this as *mut __split_buffer_size_layout_4cbd),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_SharedLibraryAddress_ptr(
        this: *mut Self,
        __new_last: *mut OS_SharedLibraryAddress,
    ) {
        Self::__destruct_at_end_SharedLibraryAddress_ptr_false_type(
            this,
            __new_last,
            rt::zeroed!(integral_constant<bool>),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_SharedLibraryAddress_ptr_false_type(
        this: *mut Self,
        __new_last: *mut OS_SharedLibraryAddress,
        p2: integral_constant<bool>,
    ) {
        let mut end = __split_buffer_size_layout_4cbd::end(this as *mut __split_buffer_size_layout_4cbd);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits::<allocator<OS_SharedLibraryAddress>>::destroy_SharedLibraryAddress_0(
                *__split_buffer_size_layout_4cbd::__get_allocator(this as *mut __split_buffer_size_layout_4cbd),
                end,
            );
        }
        __split_buffer_size_layout_4cbd::__set_sentinel(this as *mut __split_buffer_size_layout_4cbd, end);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_a82c3(this: *mut Self) {
        Self::__Cr_clear_74681(this);
        if !__split_buffer_size_layout_4cbd::__front_cap(this as *mut __split_buffer_size_layout_4cbd).is_null() {
            allocator_traits::<allocator<OS_SharedLibraryAddress>>::__Cr_deallocate_T_T_usize_3a201(
                __split_buffer_size_layout_4cbd::__get_allocator(this as *mut __split_buffer_size_layout_4cbd),
                __split_buffer_size_layout_4cbd::__front_cap(this as *mut __split_buffer_size_layout_4cbd),
                __split_buffer_size_layout_4cbd::capacity(this as *const __split_buffer_size_layout_4cbd),
            );
        }
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> __Cr___split_buffer_03b59<ChunkedStream_Chunk<T>> {
    #[inline]
    pub unsafe fn __Cr_clear_8b4a3(this: *mut Self) {
        Self::__Cr___destruct_at_end_Chunk_ptr_d7b83(
            this,
            __Cr___split_buffer_size_layout_1fc79::<
                __Cr___split_buffer_03b59<ChunkedStream_Chunk<T>>,
                ChunkedStream_Chunk<T>,
            >::begin(this as *mut __Cr___split_buffer_size_layout_1fc79<Self, ChunkedStream_Chunk<T>>),
        );
    }

    #[inline]
    pub unsafe fn __Cr___destruct_at_end_Chunk_ptr_d7b83(this: *mut Self, __new_last: *mut ChunkedStream_Chunk<T>) {
        Self::__Cr___destruct_at_end_Chunk_ptr_false_type_4239f(this, __new_last, rt::zeroed!(integral_constant<bool>));
    }

    #[inline]
    pub unsafe fn __Cr___destruct_at_end_Chunk_ptr_false_type_4239f(
        this: *mut Self,
        __new_last: *mut ChunkedStream_Chunk<T>,
        p2: integral_constant<bool>,
    ) {
        let mut end = __Cr___split_buffer_size_layout_1fc79::<
            __Cr___split_buffer_03b59<ChunkedStream_Chunk<T>>,
            ChunkedStream_Chunk<T>,
        >::end(this as *mut __Cr___split_buffer_size_layout_1fc79<Self, ChunkedStream_Chunk<T>>);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits::<allocator<ChunkedStream_Chunk<T>>>::__Cr_destroy_allocator_Chunk_ref_Chunk_ptr_372_ed6bd(
                *__Cr___split_buffer_size_layout_1fc79::<
                    __Cr___split_buffer_03b59<ChunkedStream_Chunk<T>>,
                    ChunkedStream_Chunk<T>,
                >::__get_allocator(
                    this as *mut __Cr___split_buffer_size_layout_1fc79<Self, ChunkedStream_Chunk<T>>
                ),
                end,
            );
        }
        __Cr___split_buffer_size_layout_1fc79::<
            __Cr___split_buffer_03b59<ChunkedStream_Chunk<T>>,
            ChunkedStream_Chunk<T>,
        >::__set_sentinel(this as *mut __Cr___split_buffer_size_layout_1fc79<Self, ChunkedStream_Chunk<T>>, end);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_d83ef(this: *mut Self) {
        Self::__Cr_clear_8b4a3(this);
        if !__Cr___split_buffer_size_layout_1fc79::<
            __Cr___split_buffer_03b59<ChunkedStream_Chunk<T>>,
            ChunkedStream_Chunk<T>,
        >::__front_cap(this as *mut __Cr___split_buffer_size_layout_1fc79<Self, ChunkedStream_Chunk<T>>)
        .is_null()
        {
            allocator_traits::<allocator<ChunkedStream_Chunk<T>>>::__Cr_deallocate_T_T_usize_3a201(
                __Cr___split_buffer_size_layout_1fc79::<
                    __Cr___split_buffer_03b59<ChunkedStream_Chunk<T>>,
                    ChunkedStream_Chunk<T>,
                >::__get_allocator(
                    this as *mut __Cr___split_buffer_size_layout_1fc79<Self, ChunkedStream_Chunk<T>>
                ),
                __Cr___split_buffer_size_layout_1fc79::<
                    __Cr___split_buffer_03b59<ChunkedStream_Chunk<T>>,
                    ChunkedStream_Chunk<T>,
                >::__front_cap(
                    this as *mut __Cr___split_buffer_size_layout_1fc79<Self, ChunkedStream_Chunk<T>>
                ),
                __Cr___split_buffer_size_layout_1fc79::<
                    __Cr___split_buffer_03b59<ChunkedStream_Chunk<T>>,
                    ChunkedStream_Chunk<T>,
                >::capacity(
                    this as *const __Cr___split_buffer_size_layout_1fc79<Self, ChunkedStream_Chunk<T>>
                ),
            );
        }
    }
}

#[cfg(feature = "tests")]
impl<T: Copy> __Cr___split_buffer_03b59<Collector_Chunk<T>> {
    #[inline]
    pub unsafe fn __Cr_clear_6591b(this: *mut Self) {
        Self::__Cr___destruct_at_end_Chunk_ptr_5abc7(this, __Cr___split_buffer_size_layout_1fc79::<__Cr___split_buffer_03b59<Collector_Chunk<T>>, Collector_Chunk<T>>::begin(this as *mut __Cr___split_buffer_size_layout_1fc79<Self, Collector_Chunk<T>>));
    }

    #[inline]
    pub unsafe fn __Cr___destruct_at_end_Chunk_ptr_5abc7(this: *mut Self, __new_last: *mut Collector_Chunk<T>) {
        Self::__Cr___destruct_at_end_Chunk_ptr_false_type_6bd79(this, __new_last, rt::zeroed!(integral_constant<bool>));
    }

    #[inline]
    pub unsafe fn __Cr___destruct_at_end_Chunk_ptr_false_type_6bd79(
        this: *mut Self,
        __new_last: *mut Collector_Chunk<T>,
        p2: integral_constant<bool>,
    ) {
        let mut end = __Cr___split_buffer_size_layout_1fc79::<
            __Cr___split_buffer_03b59<Collector_Chunk<T>>,
            Collector_Chunk<T>,
        >::end(this as *mut __Cr___split_buffer_size_layout_1fc79<Self, Collector_Chunk<T>>);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits::<allocator<Collector_Chunk<T>>>::__Cr_destroy_allocator_Chunk_ref_Chunk_ptr_372_0e275(
                *__Cr___split_buffer_size_layout_1fc79::<
                    __Cr___split_buffer_03b59<Collector_Chunk<T>>,
                    Collector_Chunk<T>,
                >::__get_allocator(
                    this as *mut __Cr___split_buffer_size_layout_1fc79<Self, Collector_Chunk<T>>
                ),
                end,
            );
        }
        __Cr___split_buffer_size_layout_1fc79::<__Cr___split_buffer_03b59<Collector_Chunk<T>>, Collector_Chunk<T>>::__set_sentinel(this as *mut __Cr___split_buffer_size_layout_1fc79<Self, Collector_Chunk<T>>, end);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_5ca1f(this: *mut Self) {
        Self::__Cr_clear_6591b(this);
        if !__Cr___split_buffer_size_layout_1fc79::<__Cr___split_buffer_03b59<Collector_Chunk<T>>, Collector_Chunk<T>>::__front_cap(this as *mut __Cr___split_buffer_size_layout_1fc79<Self, Collector_Chunk<T>>).is_null() {
            allocator_traits::<allocator<Collector_Chunk<T>>>::__Cr_deallocate_T_T_usize_3a201(__Cr___split_buffer_size_layout_1fc79::<__Cr___split_buffer_03b59<Collector_Chunk<T>>, Collector_Chunk<T>>::__get_allocator(this as *mut __Cr___split_buffer_size_layout_1fc79<Self, Collector_Chunk<T>>), __Cr___split_buffer_size_layout_1fc79::<__Cr___split_buffer_03b59<Collector_Chunk<T>>, Collector_Chunk<T>>::__front_cap(this as *mut __Cr___split_buffer_size_layout_1fc79<Self, Collector_Chunk<T>>), __Cr___split_buffer_size_layout_1fc79::<__Cr___split_buffer_03b59<Collector_Chunk<T>>, Collector_Chunk<T>>::capacity(this as *const __Cr___split_buffer_size_layout_1fc79<Self, Collector_Chunk<T>>));
        }
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> __Cr___split_buffer_03b59<JsonParser_JsonContinuation<T>> {
    #[inline]
    pub unsafe fn __Cr_clear_d150f(this: *mut Self) {
        Self::__destruct_at_end_JsonContinuation_ptr(
            this,
            __Cr___split_buffer_size_layout_1fc79::<
                __Cr___split_buffer_03b59<JsonParser_JsonContinuation<T>>,
                JsonParser_JsonContinuation<T>,
            >::begin(
                this as *mut __Cr___split_buffer_size_layout_1fc79<Self, JsonParser_JsonContinuation<T>>
            ),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_JsonContinuation_ptr(
        this: *mut Self,
        __new_last: *mut JsonParser_JsonContinuation<T>,
    ) {
        Self::__destruct_at_end_JsonContinuation_ptr_false_type(this, __new_last, rt::zeroed!(integral_constant<bool>));
    }

    #[inline]
    pub unsafe fn __destruct_at_end_JsonContinuation_ptr_false_type(
        this: *mut Self,
        __new_last: *mut JsonParser_JsonContinuation<T>,
        p2: integral_constant<bool>,
    ) {
        let mut end =
            __Cr___split_buffer_size_layout_1fc79::<
                __Cr___split_buffer_03b59<JsonParser_JsonContinuation<T>>,
                JsonParser_JsonContinuation<T>,
            >::end(this as *mut __Cr___split_buffer_size_layout_1fc79<Self, JsonParser_JsonContinuation<T>>);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits::<allocator<JsonParser_JsonContinuation<T>>>::destroy_allocator_JsonContinuation_ref(
                *__Cr___split_buffer_size_layout_1fc79::<
                    __Cr___split_buffer_03b59<JsonParser_JsonContinuation<T>>,
                    JsonParser_JsonContinuation<T>,
                >::__get_allocator(
                    this as *mut __Cr___split_buffer_size_layout_1fc79<Self, JsonParser_JsonContinuation<T>>,
                ),
                end,
            );
        }
        __Cr___split_buffer_size_layout_1fc79::<
            __Cr___split_buffer_03b59<JsonParser_JsonContinuation<T>>,
            JsonParser_JsonContinuation<T>,
        >::__set_sentinel(
            this as *mut __Cr___split_buffer_size_layout_1fc79<Self, JsonParser_JsonContinuation<T>>,
            end,
        );
    }

    #[inline]
    pub unsafe fn __Cr_dtor_eb71b(this: *mut Self) {
        Self::__Cr_clear_d150f(this);
        if !__Cr___split_buffer_size_layout_1fc79::<
            __Cr___split_buffer_03b59<JsonParser_JsonContinuation<T>>,
            JsonParser_JsonContinuation<T>,
        >::__front_cap(
            this as *mut __Cr___split_buffer_size_layout_1fc79<Self, JsonParser_JsonContinuation<T>>
        )
        .is_null()
        {
            allocator_traits::<allocator<JsonParser_JsonContinuation<T>>>::__Cr_deallocate_T_T_usize_3a201(
                __Cr___split_buffer_size_layout_1fc79::<
                    __Cr___split_buffer_03b59<JsonParser_JsonContinuation<T>>,
                    JsonParser_JsonContinuation<T>,
                >::__get_allocator(
                    this as *mut __Cr___split_buffer_size_layout_1fc79<Self, JsonParser_JsonContinuation<T>>,
                ),
                __Cr___split_buffer_size_layout_1fc79::<
                    __Cr___split_buffer_03b59<JsonParser_JsonContinuation<T>>,
                    JsonParser_JsonContinuation<T>,
                >::__front_cap(
                    this as *mut __Cr___split_buffer_size_layout_1fc79<Self, JsonParser_JsonContinuation<T>>,
                ),
                __Cr___split_buffer_size_layout_1fc79::<
                    __Cr___split_buffer_03b59<JsonParser_JsonContinuation<T>>,
                    JsonParser_JsonContinuation<T>,
                >::capacity(
                    this as *const __Cr___split_buffer_size_layout_1fc79<Self, JsonParser_JsonContinuation<T>>
                ),
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer__ConstructTransaction<_Tp, _Allocator, T> {
    pub __pos_: *mut _Tp,
    pub __end_: *mut _Tp,
    pub __parent_: *mut T,
    pub _of: std::marker::PhantomData<_Allocator>,
}

#[cfg(feature = "unittests")]
pub type __split_buffer_Value_cf02__ConstructTransaction =
    __split_buffer__ConstructTransaction<Value, allocator<Value>, __Cr___split_buffer_03b59<Value>>;

#[cfg(feature = "v8")]
pub type __split_buffer_State_ptr_3c27__ConstructTransaction = __split_buffer__ConstructTransaction<
    *mut Formatter_State,
    allocator<*mut Formatter_State>,
    __Cr___split_buffer_1b0b7<*mut Formatter_State>,
>;

#[cfg(feature = "benchmarks")]
pub type __split_buffer_Run_1acd__ConstructTransaction = __split_buffer__ConstructTransaction<
    BenchmarkReporter_Run,
    allocator<BenchmarkReporter_Run>,
    __Cr___split_buffer_03b59<BenchmarkReporter_Run>,
>;

pub type __split_buffer_i8_ptr_50b9__ConstructTransaction =
    __split_buffer__ConstructTransaction<*mut i8, allocator<*mut i8>, __Cr___split_buffer_03b59<*mut i8>>;

pub type __split_buffer_u16_2842__ConstructTransaction =
    __split_buffer__ConstructTransaction<u16, allocator<u16>, __Cr___split_buffer_03b59<u16>>;

#[cfg(feature = "torque_base")]
pub type __split_buffer_d41d__ConstructTransaction = __split_buffer__ConstructTransaction<
    *const JsonObject,
    allocator<*const JsonObject>,
    __Cr___split_buffer_03b59<*const JsonObject>,
>;

#[cfg(feature = "torque_base")]
pub type __split_buffer_const_Type_ptr_ef15__ConstructTransaction =
    __split_buffer__ConstructTransaction<*const Type, allocator<*const Type>, __Cr___split_buffer_03b59<*const Type>>;

#[cfg(feature = "v8")]
pub type __split_buffer_ObjectStatsEntry_210a__ConstructTransaction = __split_buffer__ConstructTransaction<
    HeapStatistics_ObjectStatsEntry,
    allocator<HeapStatistics_ObjectStatsEntry>,
    __Cr___split_buffer_03b59<HeapStatistics_ObjectStatsEntry>,
>;

#[cfg(feature = "v8")]
pub type __split_buffer_BasePage_ptr_29e2__ConstructTransaction = __split_buffer__ConstructTransaction<
    *mut BasePage,
    allocator<*mut BasePage>,
    __Cr___split_buffer_03b59<*mut BasePage>,
>;

pub type __split_buffer_f64_6d1d__ConstructTransaction =
    __split_buffer__ConstructTransaction<f64, allocator<f64>, __Cr___split_buffer_03b59<f64>>;

#[cfg(feature = "unittests")]
pub type __split_buffer_CopyableAny_08cf__ConstructTransaction =
    __split_buffer__ConstructTransaction<CopyableAny, allocator<CopyableAny>, __Cr___split_buffer_03b59<CopyableAny>>;

#[cfg(feature = "unittests")]
pub type __split_buffer_e7e6__ConstructTransaction = __split_buffer__ConstructTransaction<
    DictionaryEntry<basic_string<i8>>,
    allocator_DictionaryEntry_string,
    __split_buffer_e7e6,
>;

#[cfg(feature = "unittests")]
pub type __split_buffer_f6c1__ConstructTransaction = __split_buffer__ConstructTransaction<
    DictionaryEntry<vector_i32>,
    allocator<DictionaryEntry<vector_i32>>,
    __Cr___split_buffer_03b59<DictionaryEntry<vector_i32>>,
>;

#[cfg(feature = "unittests")]
pub type __split_buffer_dc67__ConstructTransaction = __split_buffer__ConstructTransaction<
    DictionaryEntry<vector_JsType>,
    allocator<DictionaryEntry<vector_JsType>>,
    __Cr___split_buffer_03b59<DictionaryEntry<vector_JsType>>,
>;

#[cfg(feature = "unittests")]
pub type __split_buffer_1f7b__ConstructTransaction = __split_buffer__ConstructTransaction<
    DictionaryEntry<vector_u16>,
    allocator<DictionaryEntry<vector_u16>>,
    __Cr___split_buffer_03b59<DictionaryEntry<vector_u16>>,
>;

#[cfg(feature = "unittests")]
pub type __split_buffer_FuzzTest_ptr_7525__ConstructTransaction = __split_buffer__ConstructTransaction<
    *mut FuzzTest,
    allocator<*mut FuzzTest>,
    __Cr___split_buffer_1b0b7<*mut FuzzTest>,
>;

#[cfg(feature = "unittests")]
pub type __split_buffer_Input_ptr_0606__ConstructTransaction = __split_buffer__ConstructTransaction<
    *mut FuzzTestFuzzerImpl_Input,
    allocator<*mut FuzzTestFuzzerImpl_Input>,
    __Cr___split_buffer_1b0b7<*mut FuzzTestFuzzerImpl_Input>,
>;

#[cfg(feature = "unittests")]
pub type __split_buffer_Edge_bd7a__ConstructTransaction = __split_buffer__ConstructTransaction<
    RegexpDFA_Edge,
    allocator<RegexpDFA_Edge>,
    __Cr___split_buffer_03b59<RegexpDFA_Edge>,
>;

#[cfg(feature = "unittests")]
pub type __split_buffer_State_b0d2__ConstructTransaction = __split_buffer__ConstructTransaction<
    RegexpDFA_State,
    allocator<RegexpDFA_State>,
    __Cr___split_buffer_03b59<RegexpDFA_State>,
>;

pub type __split_buffer_i32_ptr_8d4e__ConstructTransaction =
    __split_buffer__ConstructTransaction<*mut i32, allocator<*mut i32>, __Cr___split_buffer_1b0b7<*mut i32>>;

#[cfg(feature = "v8")]
pub type __split_buffer_i32_ptr_1938__ConstructTransaction = __split_buffer__ConstructTransaction<
    *mut i32,
    RecyclingZoneAllocator<*mut i32>,
    __Cr___split_buffer_f8d29<*mut i32>,
>;

pub type __split_buffer_i32_263d__ConstructTransaction =
    __split_buffer__ConstructTransaction<i32, allocator<i32>, __Cr___split_buffer_03b59<i32>>;

#[cfg(feature = "unittests")]
pub type __split_buffer_State_ptr_ptr_ad53__ConstructTransaction = __split_buffer__ConstructTransaction<
    *mut *mut DFA_State,
    allocator<*mut *mut DFA_State>,
    __Cr___split_buffer_1b0b7<*mut *mut DFA_State>,
>;

#[cfg(feature = "unittests")]
pub type __split_buffer_Thread_ptr_c500__ConstructTransaction = __split_buffer__ConstructTransaction<
    *mut NFA_Thread,
    allocator<*mut NFA_Thread>,
    __Cr___split_buffer_1b0b7<*mut NFA_Thread>,
>;

#[cfg(feature = "unittests")]
pub type __split_buffer_Prefilter_ptr_8b48__ConstructTransaction = __split_buffer__ConstructTransaction<
    *mut Prefilter,
    allocator<*mut Prefilter>,
    __Cr___split_buffer_03b59<*mut Prefilter>,
>;

#[cfg(feature = "unittests")]
pub type __split_buffer_Entry_ca08__ConstructTransaction = __split_buffer__ConstructTransaction<
    PrefilterTree_Entry,
    allocator<PrefilterTree_Entry>,
    __Cr___split_buffer_03b59<PrefilterTree_Entry>,
>;

#[cfg(feature = "unittests")]
pub type __split_buffer_Regexp_ptr_dc73__ConstructTransaction =
    __split_buffer__ConstructTransaction<*mut Regexp, allocator<*mut Regexp>, __Cr___split_buffer_03b59<*mut Regexp>>;

#[cfg(feature = "unittests")]
pub type __split_buffer_a5e9__ConstructTransaction = __split_buffer__ConstructTransaction<
    *mut WalkState<bool>,
    allocator<*mut WalkState<bool>>,
    __Cr___split_buffer_1b0b7<*mut WalkState<bool>>,
>;

#[cfg(feature = "unittests")]
pub type __split_buffer_f77b__ConstructTransaction = __split_buffer__ConstructTransaction<
    *mut WalkState<i32>,
    allocator<*mut WalkState<i32>>,
    __Cr___split_buffer_1b0b7<*mut WalkState<i32>>,
>;

#[cfg(feature = "unittests")]
pub type __split_buffer_5282__ConstructTransaction = __split_buffer__ConstructTransaction<
    *mut WalkState<Frag>,
    allocator<*mut WalkState<Frag>>,
    __Cr___split_buffer_1b0b7<*mut WalkState<Frag>>,
>;

#[cfg(feature = "unittests")]
pub type __split_buffer_9531__ConstructTransaction = __split_buffer__ConstructTransaction<
    *mut WalkState<*mut Prefilter_Info>,
    allocator<*mut WalkState<*mut Prefilter_Info>>,
    __Cr___split_buffer_1b0b7<*mut WalkState<*mut Prefilter_Info>>,
>;

#[cfg(feature = "unittests")]
pub type __split_buffer_9ecf__ConstructTransaction = __split_buffer__ConstructTransaction<
    *mut WalkState<*mut Regexp>,
    allocator<*mut WalkState<*mut Regexp>>,
    __Cr___split_buffer_1b0b7<*mut WalkState<*mut Regexp>>,
>;

pub type __split_buffer_JsType_b5a1__ConstructTransaction =
    __split_buffer__ConstructTransaction<u8, allocator<u8>, __Cr___split_buffer_03b59<u8>>;

#[cfg(feature = "redline")]
pub type __split_buffer_Variable_e2cb__ConstructTransaction =
    __split_buffer__ConstructTransaction<Variable, allocator<Variable>, __Cr___split_buffer_03b59<Variable>>;

#[cfg(feature = "redline")]
pub type __split_buffer_Binding_ptr_da25__ConstructTransaction = __split_buffer__ConstructTransaction<
    *mut Binding,
    allocator<*mut Binding>,
    __Cr___split_buffer_1b0b7<*mut Binding>,
>;

#[cfg(feature = "redline")]
pub type __split_buffer_Binding_ptr_04d1__ConstructTransaction = __split_buffer__ConstructTransaction<
    *mut Binding,
    allocator<*mut Binding>,
    __Cr___split_buffer_03b59<*mut Binding>,
>;

#[cfg(feature = "redline")]
pub type __split_buffer_Expression_ptr_fe4e__ConstructTransaction = __split_buffer__ConstructTransaction<
    *mut Expression,
    allocator<*mut Expression>,
    __Cr___split_buffer_03b59<*mut Expression>,
>;

#[cfg(feature = "redline")]
pub type __split_buffer_Node_ptr_19c8__ConstructTransaction =
    __split_buffer__ConstructTransaction<*mut Node, allocator<*mut Node>, __Cr___split_buffer_03b59<*mut Node>>;

#[cfg(feature = "redline")]
pub type __split_buffer_Scope_ptr_1b29__ConstructTransaction =
    __split_buffer__ConstructTransaction<*mut Scope, allocator<*mut Scope>, __Cr___split_buffer_1b0b7<*mut Scope>>;

#[cfg(feature = "redline")]
pub type __split_buffer_Scope_ptr_f980__ConstructTransaction =
    __split_buffer__ConstructTransaction<*mut Scope, allocator<*mut Scope>, __Cr___split_buffer_03b59<*mut Scope>>;

#[cfg(feature = "redline")]
pub type __split_buffer_Statement_ptr_0980__ConstructTransaction = __split_buffer__ConstructTransaction<
    *mut Statement,
    allocator<*mut Statement>,
    __Cr___split_buffer_03b59<*mut Statement>,
>;

#[cfg(feature = "redline")]
pub type __split_buffer_SwitchCase_ptr_0ac0__ConstructTransaction = __split_buffer__ConstructTransaction<
    *mut SwitchCase,
    allocator<*mut SwitchCase>,
    __Cr___split_buffer_03b59<*mut SwitchCase>,
>;

#[cfg(feature = "redline")]
pub type __split_buffer_90fa__ConstructTransaction = __split_buffer__ConstructTransaction<
    *mut VariableDeclarator,
    allocator<*mut VariableDeclarator>,
    __Cr___split_buffer_03b59<*mut VariableDeclarator>,
>;

pub type __split_buffer_i16_cca8__ConstructTransaction =
    __split_buffer__ConstructTransaction<i16, allocator<i16>, __Cr___split_buffer_03b59<i16>>;

#[cfg(feature = "v8")]
pub type __split_buffer___state_i8_ptr_c319__ConstructTransaction = __split_buffer__ConstructTransaction<
    *mut __state_i8,
    allocator<*mut __state_i8>,
    __Cr___split_buffer_1b0b7<*mut __state_i8>,
>;

#[cfg(feature = "v8")]
pub type __split_buffer_csub_match_1106__ConstructTransaction = __split_buffer__ConstructTransaction<
    sub_match<*const i8>,
    allocator<sub_match<*const i8>>,
    __Cr___split_buffer_03b59<sub_match<*const i8>>,
>;

#[cfg(feature = "v8")]
pub type __split_buffer_fc4a__ConstructTransaction = __split_buffer__ConstructTransaction<
    *mut pair<*const PendingAssessment, i32>,
    RecyclingZoneAllocator_9cb8,
    __split_buffer_fc4a,
>;

#[cfg(feature = "v8")]
pub type __split_buffer_46fe__ConstructTransaction = __split_buffer__ConstructTransaction<
    *mut pair<i32, V8StackTraceId>,
    allocator_pair_i32_V8StackTraceId_ptr,
    __split_buffer_46fe,
>;

pub type __split_buffer_e5a7__ConstructTransaction = __split_buffer__ConstructTransaction<
    pair_span_const_u8_span_const_u8,
    allocator<pair_span_const_u8_span_const_u8>,
    __Cr___split_buffer_03b59<pair_span_const_u8_span_const_u8>,
>;

#[cfg(feature = "v8")]
pub type __split_buffer_e2b7__ConstructTransaction = __split_buffer__ConstructTransaction<
    pair_span_const_u8_f2cd,
    allocator<pair_span_const_u8_f2cd>,
    __Cr___split_buffer_03b59<pair_span_const_u8_f2cd>,
>;

pub type __split_buffer_3058__ConstructTransaction = __split_buffer__ConstructTransaction<
    pair<usize, *const i8>,
    allocator_pair_usize_const_i8_ptr,
    __split_buffer_3058,
>;

pub type __split_buffer_4b9f__ConstructTransaction =
    __split_buffer__ConstructTransaction<*mut pair<usize, usize>, allocator_pair_usize_usize_ptr, __split_buffer_4b9f>;

#[cfg(feature = "v8")]
pub type __split_buffer_4b14__ConstructTransaction = __split_buffer__ConstructTransaction<
    *mut pair_Tagged_String__i32,
    allocator<*mut pair_Tagged_String__i32>,
    __Cr___split_buffer_1b0b7<*mut pair_Tagged_String__i32>,
>;

#[cfg(feature = "v8")]
pub type __split_buffer_6c13__ConstructTransaction = __split_buffer__ConstructTransaction<
    pair<*mut VariableProxy, i32>,
    allocator_pair_VariableProxy_ptr_i32,
    __split_buffer_6c13,
>;

#[cfg(feature = "v8")]
pub type __split_buffer_9d88__ConstructTransaction = __split_buffer__ConstructTransaction<
    *mut pair<DefaultForegroundTaskRunner_Nestability, __Cr_unique_ptr_Task_abff1>,
    allocator_de5c,
    __split_buffer_9d88,
>;

#[cfg(feature = "v8")]
pub type __split_buffer_e6cb__ConstructTransaction = __split_buffer__ConstructTransaction<
    *mut __Cr_pair_fn_void_ptr_77475,
    allocator<*mut __Cr_pair_fn_void_ptr_77475>,
    __Cr___split_buffer_1b0b7<*mut __Cr_pair_fn_void_ptr_77475>,
>;

#[cfg(feature = "v8")]
pub type __split_buffer_ssub_match_35cc__ConstructTransaction = __split_buffer__ConstructTransaction<
    sub_match<__wrap_iter<*const i8>>,
    allocator_ssub_match,
    __split_buffer_ssub_match_35cc,
>;

pub type __split_buffer_string_ptr_3201__ConstructTransaction = __split_buffer__ConstructTransaction<
    *mut basic_string<i8>,
    allocator<*mut basic_string<i8>>,
    __Cr___split_buffer_1b0b7<*mut basic_string<i8>>,
>;

impl rt::Destroy for __split_buffer_string_ptr_3201__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_string_ptr_3201__ConstructTransaction) {
        __split_buffer_string_ptr_3201__ConstructTransaction::__Cr_dtor_9a5ad(this)
    }
}

pub type __split_buffer_string_a8b6__ConstructTransaction = __split_buffer__ConstructTransaction<
    basic_string<i8>,
    allocator<basic_string<i8>>,
    __Cr___split_buffer_03b59<basic_string<i8>>,
>;

impl rt::Destroy for __split_buffer_string_a8b6__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_string_a8b6__ConstructTransaction) {
        __split_buffer_string_a8b6__ConstructTransaction::__Cr_dtor_dc869(this)
    }
}

pub type __split_buffer_string_view_d355__ConstructTransaction = __split_buffer__ConstructTransaction<
    basic_string_view<i8, char_traits_i8>,
    allocator_string_view,
    __split_buffer_string_view_d355,
>;

pub type __split_buffer_100a__ConstructTransaction = __split_buffer__ConstructTransaction<
    *mut unique_ptr_IdleTask,
    allocator<*mut unique_ptr_IdleTask>,
    __Cr___split_buffer_1b0b7<*mut unique_ptr_IdleTask>,
>;

pub type __split_buffer_6380__ConstructTransaction = __split_buffer__ConstructTransaction<
    *mut __Cr_unique_ptr_Task_abff1,
    allocator<*mut __Cr_unique_ptr_Task_abff1>,
    __Cr___split_buffer_1b0b7<*mut __Cr_unique_ptr_Task_abff1>,
>;

pub type __split_buffer_unique_ptr_Task_ba3d__ConstructTransaction = __split_buffer__ConstructTransaction<
    __Cr_unique_ptr_Task_abff1,
    allocator<__Cr_unique_ptr_Task_abff1>,
    __Cr___split_buffer_03b59<__Cr_unique_ptr_Task_abff1>,
>;

#[cfg(feature = "v8")]
pub type __split_buffer_1a8e__ConstructTransaction = __split_buffer__ConstructTransaction<
    *mut unique_ptr_TurbofanCompilationJob,
    allocator<*mut unique_ptr_TurbofanCompilationJob>,
    __Cr___split_buffer_1b0b7<*mut unique_ptr_TurbofanCompilationJob>,
>;

#[cfg(feature = "v8")]
pub type __split_buffer_d258__ConstructTransaction = __split_buffer__ConstructTransaction<
    *mut unique_ptr_DelayedEventBase,
    allocator<*mut unique_ptr_DelayedEventBase>,
    __Cr___split_buffer_1b0b7<*mut unique_ptr_DelayedEventBase>,
>;

#[cfg(feature = "v8")]
pub type __split_buffer_cff2__ConstructTransaction = __split_buffer__ConstructTransaction<
    unique_ptr_TraceBufferChunk,
    allocator<unique_ptr_TraceBufferChunk>,
    __Cr___split_buffer_03b59<unique_ptr_TraceBufferChunk>,
>;

#[cfg(feature = "v8")]
pub type __split_buffer_e572__ConstructTransaction = __split_buffer__ConstructTransaction<
    *mut unique_ptr_V8ConsoleMessage,
    allocator<*mut unique_ptr_V8ConsoleMessage>,
    __Cr___split_buffer_1b0b7<*mut unique_ptr_V8ConsoleMessage>,
>;

#[cfg(feature = "v8")]
pub type __split_buffer_b6f7__ConstructTransaction = __split_buffer__ConstructTransaction<
    __Cr_unique_ptr_Inspectable_231ba,
    allocator<__Cr_unique_ptr_Inspectable_231ba>,
    __Cr___split_buffer_03b59<__Cr_unique_ptr_Inspectable_231ba>,
>;

#[cfg(feature = "v8")]
pub type __split_buffer_a9cb__ConstructTransaction = __split_buffer__ConstructTransaction<
    variant_HistogramUpdate_4b84,
    allocator<variant_HistogramUpdate_4b84>,
    __Cr___split_buffer_03b59<variant_HistogramUpdate_4b84>,
>;

#[cfg(feature = "redline")]
pub type __split_buffer_055f__ConstructTransaction = __split_buffer__ConstructTransaction<
    *mut vector_ArgSpec,
    allocator<*mut vector_ArgSpec>,
    __Cr___split_buffer_1b0b7<*mut vector_ArgSpec>,
>;

#[cfg(feature = "v8")]
pub type __split_buffer_d53f__ConstructTransaction = __split_buffer__ConstructTransaction<
    *mut vector_DeserializationUnit,
    allocator<*mut vector_DeserializationUnit>,
    __Cr___split_buffer_1b0b7<*mut vector_DeserializationUnit>,
>;

#[cfg(feature = "testing")]
pub type __split_buffer_TestSuite_ptr_357c__ConstructTransaction = __split_buffer__ConstructTransaction<
    *mut TestSuite,
    allocator<*mut TestSuite>,
    __Cr___split_buffer_03b59<*mut TestSuite>,
>;

pub type __split_buffer_u32_a8d9__ConstructTransaction =
    __split_buffer__ConstructTransaction<u32, allocator<u32>, __Cr___split_buffer_03b59<u32>>;

#[cfg(feature = "v8")]
pub type __split_buffer_usize_ptr_67df__ConstructTransaction = __split_buffer__ConstructTransaction<
    *mut usize,
    RecyclingZoneAllocator<*mut usize>,
    __Cr___split_buffer_f8d29<*mut usize>,
>;

pub type __split_buffer_usize_3b9e__ConstructTransaction =
    __split_buffer__ConstructTransaction<usize, allocator<usize>, __split_buffer_usize_3b9e>;

#[cfg(feature = "unittests")]
pub type __split_buffer_DriverActionSpec_4953__ConstructTransaction = __split_buffer__ConstructTransaction<
    DriverActionSpec,
    allocator<DriverActionSpec>,
    __Cr___split_buffer_03b59<DriverActionSpec>,
>;

#[cfg(feature = "unittests")]
pub type __split_buffer_EdgeSpec_a423__ConstructTransaction =
    __split_buffer__ConstructTransaction<EdgeSpec, allocator<EdgeSpec>, __Cr___split_buffer_03b59<EdgeSpec>>;

#[cfg(feature = "unittests")]
pub type __split_buffer_SourceModuleSpec_ebf9__ConstructTransaction = __split_buffer__ConstructTransaction<
    SourceModuleSpec,
    allocator<SourceModuleSpec>,
    __Cr___split_buffer_03b59<SourceModuleSpec>,
>;

#[cfg(feature = "unittests")]
pub type __split_buffer_StmtSpec_df92__ConstructTransaction =
    __split_buffer__ConstructTransaction<StmtSpec, allocator<StmtSpec>, __Cr___split_buffer_03b59<StmtSpec>>;

#[cfg(feature = "v8")]
pub type __split_buffer_Node_ptr_b42b__ConstructTransaction = __split_buffer__ConstructTransaction<
    *mut AllocationProfile_Node,
    allocator<*mut AllocationProfile_Node>,
    __Cr___split_buffer_1b0b7<*mut AllocationProfile_Node>,
>;

#[cfg(feature = "cctest")]
pub type __split_buffer_Node_ptr_9a6d__ConstructTransaction = __split_buffer__ConstructTransaction<
    *mut AllocationProfile_Node,
    allocator<*mut AllocationProfile_Node>,
    __Cr___split_buffer_03b59<*mut AllocationProfile_Node>,
>;

#[cfg(feature = "shell")]
pub type __split_buffer_AsyncContext_ptr_ba26__ConstructTransaction = __split_buffer__ConstructTransaction<
    *mut AsyncContext,
    allocator<*mut AsyncContext>,
    __Cr___split_buffer_1b0b7<*mut AsyncContext>,
>;

pub type __split_buffer_AddressRegion_461d__ConstructTransaction = __split_buffer__ConstructTransaction<
    AddressRegion,
    allocator<AddressRegion>,
    __Cr___split_buffer_03b59<AddressRegion>,
>;

#[cfg(feature = "v8")]
pub type __split_buffer_JSDispatchHandle_885b__ConstructTransaction = __split_buffer__ConstructTransaction<
    StrongAlias<JSDispatchHandleAliasTag, u32>,
    allocator_JSDispatchHandle,
    __split_buffer_JSDispatchHandle_885b,
>;

#[cfg(feature = "v8")]
pub type __split_buffer_UniqueArray_i8_63a7__ConstructTransaction = __split_buffer__ConstructTransaction<
    UniqueArray<i8>,
    allocator<UniqueArray<i8>>,
    __Cr___split_buffer_03b59<UniqueArray<i8>>,
>;

#[cfg(feature = "v8")]
pub type __split_buffer_CoverageBlock_2cad__ConstructTransaction = __split_buffer__ConstructTransaction<
    CoverageBlock,
    allocator<CoverageBlock>,
    __Cr___split_buffer_03b59<CoverageBlock>,
>;

#[cfg(feature = "v8")]
pub type __split_buffer_SampleInfo_ptr_bb7d__ConstructTransaction = __split_buffer__ConstructTransaction<
    *mut CpuProfile_SampleInfo,
    allocator<*mut CpuProfile_SampleInfo>,
    __Cr___split_buffer_1b0b7<*mut CpuProfile_SampleInfo>,
>;

#[cfg(feature = "v8")]
pub type __split_buffer_8363__ConstructTransaction = __split_buffer__ConstructTransaction<
    *mut DeoptimizationLiteral,
    RecyclingZoneAllocator<*mut DeoptimizationLiteral>,
    __Cr___split_buffer_f8d29<*mut DeoptimizationLiteral>,
>;

#[cfg(feature = "tests")]
pub type __split_buffer_4f96__ConstructTransaction = __split_buffer__ConstructTransaction<
    DirectHandleUnchecked<JSFunction>,
    allocator<DirectHandleUnchecked<JSFunction>>,
    __Cr___split_buffer_03b59<DirectHandleUnchecked<JSFunction>>,
>;

#[cfg(feature = "v8")]
pub type __split_buffer_4cee__ConstructTransaction = __split_buffer__ConstructTransaction<
    DirectHandleUnchecked<crate::src::objects::objects::Object>,
    allocator<DirectHandleUnchecked<crate::src::objects::objects::Object>>,
    __Cr___split_buffer_03b59<DirectHandleUnchecked<crate::src::objects::objects::Object>>,
>;

#[cfg(feature = "v8")]
pub type __split_buffer_2638__ConstructTransaction = __split_buffer__ConstructTransaction<
    DirectHandleUnchecked<WasmTagObject>,
    allocator<DirectHandleUnchecked<WasmTagObject>>,
    __Cr___split_buffer_03b59<DirectHandleUnchecked<WasmTagObject>>,
>;

#[cfg(feature = "v8")]
pub type __split_buffer_c7a8__ConstructTransaction = __split_buffer__ConstructTransaction<
    *mut FunctionLiteral,
    allocator<*mut FunctionLiteral>,
    __Cr___split_buffer_03b59<*mut FunctionLiteral>,
>;

#[cfg(feature = "v8")]
pub type __split_buffer_Node_ptr_bb01__ConstructTransaction = __split_buffer__ConstructTransaction<
    *mut GlobalHandles_Node,
    allocator<*mut GlobalHandles_Node>,
    __Cr___split_buffer_03b59<*mut GlobalHandles_Node>,
>;

#[cfg(feature = "unittests")]
pub type __split_buffer_cd79__ConstructTransaction = __split_buffer__ConstructTransaction<
    Handle<FixedArray>,
    allocator<Handle<FixedArray>>,
    __Cr___split_buffer_03b59<Handle<FixedArray>>,
>;

#[cfg(feature = "v8")]
pub type __split_buffer_9c99__ConstructTransaction = __split_buffer__ConstructTransaction<
    *mut Handle<Module_InState_SourceTextModule_5_6>,
    RecyclingZoneAllocator<*mut Handle<Module_InState_SourceTextModule_5_6>>,
    __Cr___split_buffer_f8d29<*mut Handle<Module_InState_SourceTextModule_5_6>>,
>;

#[cfg(feature = "v8")]
pub type __split_buffer_Handle_Object_ae8b__ConstructTransaction = __split_buffer__ConstructTransaction<
    Handle<crate::src::objects::objects::Object>,
    allocator<Handle<crate::src::objects::objects::Object>>,
    __Cr___split_buffer_03b59<Handle<crate::src::objects::objects::Object>>,
>;

#[cfg(feature = "v8")]
pub type __split_buffer_7559__ConstructTransaction = __split_buffer__ConstructTransaction<
    *mut Handle<TrustedObject>,
    RecyclingZoneAllocator<*mut Handle<TrustedObject>>,
    __Cr___split_buffer_f8d29<*mut Handle<TrustedObject>>,
>;

#[cfg(feature = "v8")]
pub type __split_buffer_HeapEntry_ptr_dcd5__ConstructTransaction = __split_buffer__ConstructTransaction<
    *mut HeapEntry,
    allocator<*mut HeapEntry>,
    __Cr___split_buffer_1b0b7<*mut HeapEntry>,
>;

#[cfg(feature = "v8")]
pub type __split_buffer_49cb__ConstructTransaction = __split_buffer__ConstructTransaction<
    *mut HeapGraphEdge,
    allocator<*mut HeapGraphEdge>,
    __Cr___split_buffer_1b0b7<*mut HeapGraphEdge>,
>;

#[cfg(feature = "v8")]
pub type __split_buffer_3618__ConstructTransaction = __split_buffer__ConstructTransaction<
    *mut HeapGraphEdge,
    allocator<*mut HeapGraphEdge>,
    __Cr___split_buffer_03b59<*mut HeapGraphEdge>,
>;

#[cfg(feature = "v8")]
pub type __split_buffer_118e__ConstructTransaction = __split_buffer__ConstructTransaction<
    LocalUnchecked<crate::include::v8_value::Value>,
    allocator<LocalUnchecked<crate::include::v8_value::Value>>,
    __Cr___split_buffer_03b59<LocalUnchecked<crate::include::v8_value::Value>>,
>;

#[cfg(feature = "v8")]
pub type __split_buffer_1b45__ConstructTransaction = __split_buffer__ConstructTransaction<
    MemoryPool_PooledVirtualMemory,
    allocator<MemoryPool_PooledVirtualMemory>,
    __Cr___split_buffer_03b59<MemoryPool_PooledVirtualMemory>,
>;

#[cfg(feature = "v8")]
pub type __split_buffer_PooledPage_0b7f__ConstructTransaction =
    __split_buffer__ConstructTransaction<PooledPage, allocator<PooledPage>, __Cr___split_buffer_03b59<PooledPage>>;

#[cfg(feature = "unittests")]
pub type __split_buffer_c69c__ConstructTransaction = __split_buffer__ConstructTransaction<
    PositionTableEntry,
    allocator<PositionTableEntry>,
    __Cr___split_buffer_03b59<PositionTableEntry>,
>;

#[cfg(feature = "v8")]
pub type __split_buffer_219a__ConstructTransaction = __split_buffer__ConstructTransaction<
    *mut SafepointTableBuilder_CompressedEntry,
    RecyclingZoneAllocator<*mut SafepointTableBuilder_CompressedEntry>,
    __Cr___split_buffer_f8d29<*mut SafepointTableBuilder_CompressedEntry>,
>;

#[cfg(feature = "v8")]
pub type __split_buffer_0ffc__ConstructTransaction = __split_buffer__ConstructTransaction<
    Tagged_HeapObject,
    allocator<Tagged_HeapObject>,
    __Cr___split_buffer_03b59<Tagged_HeapObject>,
>;

#[cfg(feature = "v8")]
pub type __split_buffer_c23f__ConstructTransaction =
    __split_buffer__ConstructTransaction<TaggedImpl<1, usize>, allocator_TaggedImpl_1_usize, __split_buffer_c23f>;

#[cfg(feature = "v8")]
pub type __split_buffer_27a8__ConstructTransaction = __split_buffer__ConstructTransaction<
    *mut TracedNodeBlock,
    allocator<*mut TracedNodeBlock>,
    __Cr___split_buffer_03b59<*mut TracedNodeBlock>,
>;

#[cfg(feature = "v8")]
pub type __split_buffer_iterator_44e1__ConstructTransaction = __split_buffer__ConstructTransaction<
    TranslatedFrame_iterator,
    allocator<TranslatedFrame_iterator>,
    __Cr___split_buffer_03b59<TranslatedFrame_iterator>,
>;

#[cfg(feature = "v8")]
pub type __split_buffer_0893__ConstructTransaction = __split_buffer__ConstructTransaction<
    *mut *mut TurbofanCompilationJob,
    allocator<*mut *mut TurbofanCompilationJob>,
    __Cr___split_buffer_1b0b7<*mut *mut TurbofanCompilationJob>,
>;

#[cfg(feature = "v8")]
pub type __split_buffer_47f9__ConstructTransaction = __split_buffer__ConstructTransaction<
    *mut *mut BasicBlock,
    RecyclingZoneAllocator<*mut *mut BasicBlock>,
    __Cr___split_buffer_f8d29<*mut *mut BasicBlock>,
>;

#[cfg(feature = "v8")]
pub type __split_buffer_3d08__ConstructTransaction = __split_buffer__ConstructTransaction<
    *mut BytecodeAnalysis_BytecodeAnalysisImpl_LoopStackEntry,
    RecyclingZoneAllocator<*mut BytecodeAnalysis_BytecodeAnalysisImpl_LoopStackEntry>,
    __Cr___split_buffer_f8d29<*mut BytecodeAnalysis_BytecodeAnalysisImpl_LoopStackEntry>,
>;

#[cfg(feature = "v8")]
pub type __split_buffer_e853__ConstructTransaction = __split_buffer__ConstructTransaction<
    *mut BytecodeGraphBuilder_ExceptionHandler,
    RecyclingZoneAllocator<*mut BytecodeGraphBuilder_ExceptionHandler>,
    __Cr___split_buffer_f8d29<*mut BytecodeGraphBuilder_ExceptionHandler>,
>;

#[cfg(feature = "v8")]
pub type __split_buffer_e74c__ConstructTransaction = __split_buffer__ConstructTransaction<
    *mut BytecodeGraphBuilder_OsrIteratorState_IteratorsStates,
    RecyclingZoneAllocator<*mut BytecodeGraphBuilder_OsrIteratorState_IteratorsStates>,
    __Cr___split_buffer_f8d29<*mut BytecodeGraphBuilder_OsrIteratorState_IteratorsStates>,
>;

#[cfg(feature = "v8")]
pub type __split_buffer_64ef__ConstructTransaction = __split_buffer__ConstructTransaction<
    *mut ControlEquivalence_DFSStackEntry,
    RecyclingZoneAllocator<*mut ControlEquivalence_DFSStackEntry>,
    __Cr___split_buffer_f8d29<*mut ControlEquivalence_DFSStackEntry>,
>;

#[cfg(feature = "v8")]
pub type __split_buffer_60c3__ConstructTransaction = __split_buffer__ConstructTransaction<
    *mut *mut DeoptimizationExit,
    RecyclingZoneAllocator<*mut *mut DeoptimizationExit>,
    __Cr___split_buffer_f8d29<*mut *mut DeoptimizationExit>,
>;

#[cfg(feature = "v8")]
pub type __split_buffer_NodeState_ptr_5ec3__ConstructTransaction = __split_buffer__ConstructTransaction<
    *mut EffectGraphReducer_NodeState,
    RecyclingZoneAllocator<*mut EffectGraphReducer_NodeState>,
    __Cr___split_buffer_f8d29<*mut EffectGraphReducer_NodeState>,
>;

#[cfg(feature = "unittests")]
pub type __split_buffer_e804__ConstructTransaction = __split_buffer__ConstructTransaction<
    *mut *mut FrameStateDescriptor,
    allocator<*mut *mut FrameStateDescriptor>,
    __Cr___split_buffer_1b0b7<*mut *mut FrameStateDescriptor>,
>;

#[cfg(feature = "v8")]
pub type __split_buffer_NodeState_ptr_145e__ConstructTransaction = __split_buffer__ConstructTransaction<
    *mut GraphReducer_NodeState,
    RecyclingZoneAllocator<*mut GraphReducer_NodeState>,
    __Cr___split_buffer_f8d29<*mut GraphReducer_NodeState>,
>;

#[cfg(feature = "unittests")]
pub type __split_buffer_30b5__ConstructTransaction = __split_buffer__ConstructTransaction<
    *mut *mut crate::src::compiler::backend::instruction::Instruction,
    allocator<*mut *mut crate::src::compiler::backend::instruction::Instruction>,
    __Cr___split_buffer_1b0b7<*mut *mut crate::src::compiler::backend::instruction::Instruction>,
>;

#[cfg(feature = "v8")]
pub type __split_buffer_Node_ptr_ptr_ac34__ConstructTransaction = __split_buffer__ConstructTransaction<
    *mut *mut crate::src::compiler::node::Node,
    allocator<*mut *mut crate::src::compiler::node::Node>,
    __Cr___split_buffer_1b0b7<*mut *mut crate::src::compiler::node::Node>,
>;

#[cfg(feature = "v8")]
pub type __split_buffer_Node_ptr_ptr_0258__ConstructTransaction = __split_buffer__ConstructTransaction<
    *mut *mut crate::src::compiler::node::Node,
    RecyclingZoneAllocator<*mut *mut crate::src::compiler::node::Node>,
    __Cr___split_buffer_f8d29<*mut *mut crate::src::compiler::node::Node>,
>;

#[cfg(feature = "v8")]
pub type __split_buffer_NodeState_ptr_ddc8__ConstructTransaction = __split_buffer__ConstructTransaction<
    *mut RepresentationSelector_NodeState,
    RecyclingZoneAllocator<*mut RepresentationSelector_NodeState>,
    __Cr___split_buffer_f8d29<*mut RepresentationSelector_NodeState>,
>;

#[cfg(feature = "v8")]
pub type __split_buffer_RpoNumber_ptr_736d__ConstructTransaction = __split_buffer__ConstructTransaction<
    *mut RpoNumber,
    RecyclingZoneAllocator<*mut RpoNumber>,
    __Cr___split_buffer_f8d29<*mut RpoNumber>,
>;

#[cfg(feature = "v8")]
pub type __split_buffer_OpIndex_ptr_6958__ConstructTransaction = __split_buffer__ConstructTransaction<
    *mut OpIndex,
    RecyclingZoneAllocator<*mut OpIndex>,
    __Cr___split_buffer_f8d29<*mut OpIndex>,
>;

#[cfg(feature = "unittests")]
pub type __split_buffer_SnapshotData_ptr_2d31__ConstructTransaction = __split_buffer__ConstructTransaction<
    *mut SnapshotTable_SnapshotData<bool, SnapshotTableTest_ChangeTrackingSnapshotTable_Test_TestBody_KeyData>,
    internal_RecyclingZoneAllocator_SnapshotData_ptr_2a861,
    __split_buffer_SnapshotData_ptr_2d31,
>;

#[cfg(feature = "v8")]
pub type __split_buffer_SnapshotData_ptr_b84f__ConstructTransaction = __split_buffer__ConstructTransaction<
    *mut SnapshotTable_SnapshotData<bool>,
    RecyclingZoneAllocator<*mut SnapshotTable_SnapshotData<bool>>,
    __Cr___split_buffer_f8d29<*mut SnapshotTable_SnapshotData<bool>>,
>;

#[cfg(feature = "v8")]
pub type __split_buffer_SnapshotData_ptr_a8cb__ConstructTransaction = __split_buffer__ConstructTransaction<
    *mut SnapshotTable_SnapshotData<*const ValueNode>,
    RecyclingZoneAllocator<*mut SnapshotTable_SnapshotData<*const ValueNode>>,
    __Cr___split_buffer_f8d29<*mut SnapshotTable_SnapshotData<*const ValueNode>>,
>;

#[cfg(feature = "unittests")]
pub type __split_buffer_SnapshotData_ptr_a65f__ConstructTransaction = __split_buffer__ConstructTransaction<
    *mut SnapshotTable_SnapshotData<i32, SnapshotTableTest_KeyData_Test_TestBody_Data>,
    internal_RecyclingZoneAllocator_SnapshotData_ptr_bb3a5,
    __split_buffer_SnapshotData_ptr_a65f,
>;

#[cfg(feature = "unittests")]
pub type __split_buffer_SnapshotData_ptr_c39b__ConstructTransaction = __split_buffer__ConstructTransaction<
    *mut SnapshotTable_SnapshotData<i32>,
    RecyclingZoneAllocator<*mut SnapshotTable_SnapshotData<i32>>,
    __Cr___split_buffer_f8d29<*mut SnapshotTable_SnapshotData<i32>>,
>;

#[cfg(feature = "v8")]
pub type __split_buffer_SnapshotData_ptr_0346__ConstructTransaction = __split_buffer__ConstructTransaction<
    *mut SnapshotTable_SnapshotData<MapMaskAndOr>,
    RecyclingZoneAllocator<*mut SnapshotTable_SnapshotData<MapMaskAndOr>>,
    __Cr___split_buffer_f8d29<*mut SnapshotTable_SnapshotData<MapMaskAndOr>>,
>;

#[cfg(feature = "v8")]
pub type __split_buffer_SnapshotData_ptr_2f62__ConstructTransaction = __split_buffer__ConstructTransaction<
    *mut SnapshotTable_SnapshotData<OpIndex, KeyData>,
    internal_RecyclingZoneAllocator_SnapshotData_ptr_24568,
    __split_buffer_SnapshotData_ptr_2f62,
>;

#[cfg(feature = "v8")]
pub type __split_buffer_SnapshotData_ptr_f82f__ConstructTransaction = __split_buffer__ConstructTransaction<
    *mut SnapshotTable_SnapshotData<OpIndex, VariableData>,
    internal_RecyclingZoneAllocator_SnapshotData_ptr_2f5c0,
    __split_buffer_SnapshotData_ptr_f82f,
>;

#[cfg(feature = "v8")]
pub type __split_buffer_SnapshotData_ptr_63be__ConstructTransaction = __split_buffer__ConstructTransaction<
    *mut SnapshotTable_SnapshotData<OpIndex, crate::src::compiler::turboshaft::wasm_load_elimination_reducer::KeyData>,
    internal_RecyclingZoneAllocator_SnapshotData_ptr_6a9c1,
    __split_buffer_SnapshotData_ptr_63be,
>;

#[cfg(feature = "v8")]
pub type __split_buffer_SnapshotData_ptr_5413__ConstructTransaction = __split_buffer__ConstructTransaction<
    *mut SnapshotTable_SnapshotData<StoreObservability, MaybeRedundantStoresKeyData>,
    internal_RecyclingZoneAllocator_SnapshotData_ptr_9183e,
    __split_buffer_SnapshotData_ptr_5413,
>;

#[cfg(feature = "v8")]
pub type __split_buffer_SnapshotData_ptr_b219__ConstructTransaction = __split_buffer__ConstructTransaction<
    *mut SnapshotTable_SnapshotData<crate::src::compiler::turboshaft::types::Type>,
    RecyclingZoneAllocator<*mut SnapshotTable_SnapshotData<crate::src::compiler::turboshaft::types::Type>>,
    __Cr___split_buffer_f8d29<*mut SnapshotTable_SnapshotData<crate::src::compiler::turboshaft::types::Type>>,
>;

#[cfg(feature = "v8")]
pub type __split_buffer_SnapshotData_ptr_0cc3__ConstructTransaction = __split_buffer__ConstructTransaction<
    *mut SnapshotTable_SnapshotData<*mut ValueNode>,
    RecyclingZoneAllocator<*mut SnapshotTable_SnapshotData<*mut ValueNode>>,
    __Cr___split_buffer_f8d29<*mut SnapshotTable_SnapshotData<*mut ValueNode>>,
>;

#[cfg(feature = "v8")]
pub type __split_buffer_SnapshotData_ptr_601f__ConstructTransaction = __split_buffer__ConstructTransaction<
    *mut SnapshotTable_SnapshotData<*mut ValueNode, ObjectField>,
    internal_RecyclingZoneAllocator_SnapshotData_ptr_26d2d,
    __split_buffer_SnapshotData_ptr_601f,
>;

#[cfg(feature = "v8")]
pub type __split_buffer_SnapshotData_ptr_4044__ConstructTransaction = __split_buffer__ConstructTransaction<
    *mut SnapshotTable_SnapshotData<ValueType>,
    RecyclingZoneAllocator<*mut SnapshotTable_SnapshotData<ValueType>>,
    __Cr___split_buffer_f8d29<*mut SnapshotTable_SnapshotData<ValueType>>,
>;

#[cfg(feature = "unittests")]
pub type __split_buffer_0eb8__ConstructTransaction = __split_buffer__ConstructTransaction<
    *mut turboshaft_SnapshotTableEntry_13633<bool, SnapshotTableTest_ChangeTrackingSnapshotTable_Test_TestBody_KeyData>,
    RecyclingZoneAllocator_d769,
    __split_buffer_0eb8,
>;

#[cfg(feature = "v8")]
pub type __split_buffer_203a__ConstructTransaction = __split_buffer__ConstructTransaction<
    *mut turboshaft_SnapshotTableEntry_0c7b9<bool>,
    RecyclingZoneAllocator<*mut turboshaft_SnapshotTableEntry_0c7b9<bool>>,
    __Cr___split_buffer_f8d29<*mut turboshaft_SnapshotTableEntry_0c7b9<bool>>,
>;

#[cfg(feature = "v8")]
pub type __split_buffer_96f6__ConstructTransaction = __split_buffer__ConstructTransaction<
    *mut turboshaft_SnapshotTableEntry_0c7b9<*const ValueNode>,
    RecyclingZoneAllocator<*mut turboshaft_SnapshotTableEntry_0c7b9<*const ValueNode>>,
    __Cr___split_buffer_f8d29<*mut turboshaft_SnapshotTableEntry_0c7b9<*const ValueNode>>,
>;

#[cfg(feature = "unittests")]
pub type __split_buffer_365d__ConstructTransaction = __split_buffer__ConstructTransaction<
    *mut turboshaft_SnapshotTableEntry_13633<i32, SnapshotTableTest_KeyData_Test_TestBody_Data>,
    RecyclingZoneAllocator_SnapshotTableEntry_i32_Data_ptr,
    __split_buffer_365d,
>;

#[cfg(feature = "unittests")]
pub type __split_buffer_9bdb__ConstructTransaction = __split_buffer__ConstructTransaction<
    *mut turboshaft_SnapshotTableEntry_0c7b9<i32>,
    RecyclingZoneAllocator<*mut turboshaft_SnapshotTableEntry_0c7b9<i32>>,
    __Cr___split_buffer_f8d29<*mut turboshaft_SnapshotTableEntry_0c7b9<i32>>,
>;

#[cfg(feature = "v8")]
pub type __split_buffer_fdea__ConstructTransaction = __split_buffer__ConstructTransaction<
    *mut turboshaft_SnapshotTableEntry_0c7b9<MapMaskAndOr>,
    RecyclingZoneAllocator<*mut turboshaft_SnapshotTableEntry_0c7b9<MapMaskAndOr>>,
    __Cr___split_buffer_f8d29<*mut turboshaft_SnapshotTableEntry_0c7b9<MapMaskAndOr>>,
>;

#[cfg(feature = "v8")]
pub type __split_buffer_e577__ConstructTransaction = __split_buffer__ConstructTransaction<
    *mut turboshaft_SnapshotTableEntry_13633<OpIndex, KeyData>,
    RecyclingZoneAllocator_7aae,
    __split_buffer_e577,
>;

#[cfg(feature = "v8")]
pub type __split_buffer_977a__ConstructTransaction = __split_buffer__ConstructTransaction<
    *mut turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>,
    RecyclingZoneAllocator_e18e,
    __split_buffer_977a,
>;

#[cfg(feature = "v8")]
pub type __split_buffer_cb75__ConstructTransaction = __split_buffer__ConstructTransaction<
    *mut turboshaft_SnapshotTableEntry_13633<
        OpIndex,
        crate::src::compiler::turboshaft::wasm_load_elimination_reducer::KeyData,
    >,
    RecyclingZoneAllocator_c265,
    __split_buffer_cb75,
>;

#[cfg(feature = "v8")]
pub type __split_buffer_bb1b__ConstructTransaction = __split_buffer__ConstructTransaction<
    *mut turboshaft_SnapshotTableEntry_13633<StoreObservability, MaybeRedundantStoresKeyData>,
    RecyclingZoneAllocator_5840,
    __split_buffer_bb1b,
>;

#[cfg(feature = "v8")]
pub type __split_buffer_db35__ConstructTransaction = __split_buffer__ConstructTransaction<
    *mut turboshaft_SnapshotTableEntry_0c7b9<crate::src::compiler::turboshaft::types::Type>,
    RecyclingZoneAllocator<*mut turboshaft_SnapshotTableEntry_0c7b9<crate::src::compiler::turboshaft::types::Type>>,
    __Cr___split_buffer_f8d29<*mut turboshaft_SnapshotTableEntry_0c7b9<crate::src::compiler::turboshaft::types::Type>>,
>;

#[cfg(feature = "v8")]
pub type __split_buffer_7f05__ConstructTransaction = __split_buffer__ConstructTransaction<
    *mut turboshaft_SnapshotTableEntry_0c7b9<*mut ValueNode>,
    RecyclingZoneAllocator<*mut turboshaft_SnapshotTableEntry_0c7b9<*mut ValueNode>>,
    __Cr___split_buffer_f8d29<*mut turboshaft_SnapshotTableEntry_0c7b9<*mut ValueNode>>,
>;

#[cfg(feature = "v8")]
pub type __split_buffer_5e05__ConstructTransaction = __split_buffer__ConstructTransaction<
    *mut turboshaft_SnapshotTableEntry_13633<*mut ValueNode, ObjectField>,
    RecyclingZoneAllocator_016b,
    __split_buffer_5e05,
>;

#[cfg(feature = "v8")]
pub type __split_buffer_6139__ConstructTransaction = __split_buffer__ConstructTransaction<
    *mut turboshaft_SnapshotTableEntry_0c7b9<ValueType>,
    RecyclingZoneAllocator<*mut turboshaft_SnapshotTableEntry_0c7b9<ValueType>>,
    __Cr___split_buffer_f8d29<*mut turboshaft_SnapshotTableEntry_0c7b9<ValueType>>,
>;

#[cfg(feature = "v8")]
pub type __split_buffer_26db__ConstructTransaction = __split_buffer__ConstructTransaction<
    *mut *mut BytecodeRegisterOptimizer_RegisterInfo,
    RecyclingZoneAllocator<*mut *mut BytecodeRegisterOptimizer_RegisterInfo>,
    __Cr___split_buffer_f8d29<*mut *mut BytecodeRegisterOptimizer_RegisterInfo>,
>;

#[cfg(feature = "v8")]
pub type __split_buffer_f7d2__ConstructTransaction = __split_buffer__ConstructTransaction<
    *mut *mut LoopEffects,
    RecyclingZoneAllocator<*mut *mut LoopEffects>,
    __Cr___split_buffer_f8d29<*mut *mut LoopEffects>,
>;

#[cfg(feature = "v8")]
pub type __split_buffer_52f6__ConstructTransaction = __split_buffer__ConstructTransaction<
    *mut MaglevGraphBuilder_HandlerTableEntry,
    RecyclingZoneAllocator<*mut MaglevGraphBuilder_HandlerTableEntry>,
    __Cr___split_buffer_f8d29<*mut MaglevGraphBuilder_HandlerTableEntry>,
>;

#[cfg(feature = "torque_base")]
pub type __split_buffer_Block_ptr_ptr_7b24__ConstructTransaction = __split_buffer__ConstructTransaction<
    *mut *mut crate::src::torque::cfg::Block,
    allocator<*mut *mut crate::src::torque::cfg::Block>,
    __Cr___split_buffer_1b0b7<*mut *mut crate::src::torque::cfg::Block>,
>;

#[cfg(feature = "torque_base")]
pub type __split_buffer_Declaration_ptr_b1fd__ConstructTransaction = __split_buffer__ConstructTransaction<
    *mut Declaration,
    allocator<*mut Declaration>,
    __Cr___split_buffer_03b59<*mut Declaration>,
>;

#[cfg(feature = "torque_base")]
pub type __split_buffer_9e25__ConstructTransaction = __split_buffer__ConstructTransaction<
    DefinitionLocation,
    allocator<DefinitionLocation>,
    __Cr___split_buffer_03b59<DefinitionLocation>,
>;

#[cfg(feature = "torque_base")]
pub type __split_buffer_Field_3beb__ConstructTransaction =
    __split_buffer__ConstructTransaction<Field, allocator<Field>, __Cr___split_buffer_03b59<Field>>;

#[cfg(feature = "torque_base")]
pub type __split_buffer_Identifier_ptr_2308__ConstructTransaction = __split_buffer__ConstructTransaction<
    *mut crate::src::torque::ast::Identifier,
    allocator<*mut crate::src::torque::ast::Identifier>,
    __Cr___split_buffer_03b59<*mut crate::src::torque::ast::Identifier>,
>;

#[cfg(feature = "torque_base")]
pub type __split_buffer_Instruction_d9f4__ConstructTransaction =
    __split_buffer__ConstructTransaction<Instruction, allocator<Instruction>, __Cr___split_buffer_03b59<Instruction>>;

#[cfg(feature = "torque_base")]
pub type __split_buffer_SourcePosition_145a__ConstructTransaction = __split_buffer__ConstructTransaction<
    SourcePosition,
    allocator<SourcePosition>,
    __Cr___split_buffer_03b59<SourcePosition>,
>;

#[cfg(feature = "torque_base")]
pub type __split_buffer_TypeChecker_c211__ConstructTransaction =
    __split_buffer__ConstructTransaction<TypeChecker, allocator<TypeChecker>, __Cr___split_buffer_03b59<TypeChecker>>;

#[cfg(feature = "torque_base")]
pub type __split_buffer_VisitResult_f7bc__ConstructTransaction =
    __split_buffer__ConstructTransaction<VisitResult, allocator<VisitResult>, __Cr___split_buffer_03b59<VisitResult>>;

#[cfg(feature = "v8")]
pub type __split_buffer_NameMap_f284__ConstructTransaction = __split_buffer__ConstructTransaction<
    AdaptiveMap<WireBytesRef>,
    allocator<AdaptiveMap<WireBytesRef>>,
    __Cr___split_buffer_03b59<AdaptiveMap<WireBytesRef>>,
>;

#[cfg(feature = "v8")]
pub type __split_buffer_04c9__ConstructTransaction = __split_buffer__ConstructTransaction<
    CanonicalTypeIndex,
    allocator<CanonicalTypeIndex>,
    __Cr___split_buffer_03b59<CanonicalTypeIndex>,
>;

#[cfg(feature = "v8")]
pub type __split_buffer_f9c1__ConstructTransaction = __split_buffer__ConstructTransaction<
    DebugInfoImpl_CachedDebuggingCode,
    allocator<DebugInfoImpl_CachedDebuggingCode>,
    __Cr___split_buffer_03b59<DebugInfoImpl_CachedDebuggingCode>,
>;

#[cfg(feature = "v8")]
pub type __split_buffer_Value_69ee__ConstructTransaction = __split_buffer__ConstructTransaction<
    DebugSideTable_Entry_Value,
    allocator<DebugSideTable_Entry_Value>,
    __Cr___split_buffer_03b59<DebugSideTable_Entry_Value>,
>;

#[cfg(feature = "v8")]
pub type __split_buffer_f156__ConstructTransaction = __split_buffer__ConstructTransaction<
    DeserializationUnit,
    allocator<DeserializationUnit>,
    __Cr___split_buffer_03b59<DeserializationUnit>,
>;

#[cfg(feature = "unittests")]
pub type __split_buffer_FuzzBinopOp_7e6b__ConstructTransaction =
    __split_buffer__ConstructTransaction<FuzzBinopOp, allocator<FuzzBinopOp>, __Cr___split_buffer_03b59<FuzzBinopOp>>;

#[cfg(feature = "v8")]
pub type __split_buffer_TypeDefinition_cd49__ConstructTransaction = __split_buffer__ConstructTransaction<
    TypeDefinition,
    allocator<TypeDefinition>,
    __Cr___split_buffer_03b59<TypeDefinition>,
>;

#[cfg(feature = "v8")]
pub type __split_buffer_f2d4__ConstructTransaction = __split_buffer__ConstructTransaction<
    UnpublishedWasmCode,
    allocator<UnpublishedWasmCode>,
    __Cr___split_buffer_03b59<UnpublishedWasmCode>,
>;

#[cfg(feature = "v8")]
pub type __split_buffer_ValueType_8885__ConstructTransaction =
    __split_buffer__ConstructTransaction<ValueType, allocator<ValueType>, __Cr___split_buffer_03b59<ValueType>>;

#[cfg(feature = "v8")]
pub type __split_buffer_WasmCode_ptr_3a7c__ConstructTransaction = __split_buffer__ConstructTransaction<
    *mut WasmCode,
    allocator<*mut WasmCode>,
    __Cr___split_buffer_03b59<*mut WasmCode>,
>;

#[cfg(feature = "v8")]
pub type __split_buffer_cbba__ConstructTransaction = __split_buffer__ConstructTransaction<
    WasmCompilationUnit,
    allocator<WasmCompilationUnit>,
    __Cr___split_buffer_03b59<WasmCompilationUnit>,
>;

#[cfg(feature = "v8")]
pub type __split_buffer_WasmFunction_e879__ConstructTransaction = __split_buffer__ConstructTransaction<
    WasmFunction,
    allocator<WasmFunction>,
    __Cr___split_buffer_03b59<WasmFunction>,
>;

#[cfg(feature = "v8")]
pub type __split_buffer_WasmMemory_09d6__ConstructTransaction =
    __split_buffer__ConstructTransaction<WasmMemory, allocator<WasmMemory>, __Cr___split_buffer_03b59<WasmMemory>>;

#[cfg(feature = "v8")]
pub type __split_buffer_WireBytesRef_dde2__ConstructTransaction = __split_buffer__ConstructTransaction<
    WireBytesRef,
    allocator<WireBytesRef>,
    __Cr___split_buffer_03b59<WireBytesRef>,
>;

#[cfg(feature = "unittests")]
pub type __split_buffer_FieldType_db25__ConstructTransaction =
    __split_buffer__ConstructTransaction<FieldType, allocator<FieldType>, __Cr___split_buffer_03b59<FieldType>>;

#[cfg(feature = "unittests")]
pub type __split_buffer_Module_6210__ConstructTransaction = __split_buffer__ConstructTransaction<
    crate::test_::unittests::wasm::type_canonicalization_fuzztest::Module,
    allocator<crate::test_::unittests::wasm::type_canonicalization_fuzztest::Module>,
    __Cr___split_buffer_03b59<crate::test_::unittests::wasm::type_canonicalization_fuzztest::Module>,
>;

#[cfg(feature = "unittests")]
pub type __split_buffer_RecursionGroup_aaa8__ConstructTransaction = __split_buffer__ConstructTransaction<
    RecursionGroup,
    allocator<RecursionGroup>,
    __Cr___split_buffer_03b59<RecursionGroup>,
>;

#[cfg(feature = "unittests")]
pub type __split_buffer_SubType_0904__ConstructTransaction =
    __split_buffer__ConstructTransaction<SubType, allocator<SubType>, __Cr___split_buffer_03b59<SubType>>;

#[cfg(feature = "unittests")]
pub type __split_buffer_ValType_7f4e__ConstructTransaction =
    __split_buffer__ConstructTransaction<ValType, allocator<ValType>, __Cr___split_buffer_03b59<ValType>>;

#[cfg(feature = "v8")]
pub type __split_buffer_State_ptr_be46__ConstructTransaction =
    __split_buffer__ConstructTransaction<*mut State, allocator<*mut State>, __Cr___split_buffer_1b0b7<*mut State>>;

#[cfg(feature = "v8")]
pub type __split_buffer_DisassemblyChunk_2e23__ConstructTransaction = __split_buffer__ConstructTransaction<
    DisassemblyChunk,
    allocator<DisassemblyChunk>,
    __Cr___split_buffer_03b59<DisassemblyChunk>,
>;

#[cfg(feature = "v8")]
pub type __split_buffer_CachedScript_ptr_eda2__ConstructTransaction = __split_buffer__ConstructTransaction<
    *mut V8DebuggerAgentImpl_CachedScript,
    allocator<*mut V8DebuggerAgentImpl_CachedScript>,
    __Cr___split_buffer_1b0b7<*mut V8DebuggerAgentImpl_CachedScript>,
>;

pub type __split_buffer_void_ptr_74c1__ConstructTransaction = __split_buffer__ConstructTransaction<
    *mut rt::c_void,
    allocator<*mut rt::c_void>,
    __Cr___split_buffer_03b59<*mut rt::c_void>,
>;

impl<_Tp: Copy, _Allocator: Copy, T: Copy> __split_buffer__ConstructTransaction<_Tp, _Allocator, T> {
    #[inline]
    pub unsafe fn new(__parent: *mut T, __p: *mut _Tp, __n: usize) -> Self {
        Self { __pos_: __p, __end_: __p.add(__n), __parent_: __parent, _of: std::marker::PhantomData }
    }
}

impl<_Tp: Copy, T: Copy> __split_buffer__ConstructTransaction<_Tp, allocator<_Tp>, T> {
    #[inline]
    pub unsafe fn __Cr_dtor_dc869(this: *mut Self) {
        __Cr___split_buffer_size_layout_1fc79::<T, _Tp>::__set_sentinel(
            (*this).__parent_ as *mut __Cr___split_buffer_size_layout_1fc79<T, _Tp>,
            (*this).__pos_,
        );
    }
}

impl<T: Copy> __split_buffer__ConstructTransaction<*mut T, allocator<*mut T>, __Cr___split_buffer_1b0b7<*mut T>> {
    #[inline]
    pub unsafe fn __Cr_dtor_9a5ad(this: *mut Self) {
        __Cr___split_buffer_pointer_layout_dd893::<*mut T>::__set_sentinel(
            (*this).__parent_ as *mut __Cr___split_buffer_pointer_layout_dd893<*mut T>,
            (*this).__pos_,
        );
    }
}

#[cfg(feature = "v8")]
impl<T: Copy>
    __split_buffer__ConstructTransaction<*mut T, RecyclingZoneAllocator<*mut T>, __Cr___split_buffer_f8d29<*mut T>>
{
    #[inline]
    pub unsafe fn __Cr_dtor_810c9(this: *mut Self) {
        __Cr___split_buffer_pointer_layout_422cf::<*mut T>::__set_sentinel(
            (*this).__parent_ as *mut __Cr___split_buffer_pointer_layout_422cf<*mut T>,
            (*this).__pos_,
        );
    }
}

impl<T: Copy> __Cr___split_buffer_03b59<*mut T> {
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __Cr___construct_at_end_usize_b7de5(this: *mut Self, __n: usize)
    where
        __split_buffer__ConstructTransaction<*mut T, allocator<*mut T>, __Cr___split_buffer_03b59<*mut T>>: rt::Destroy,
    {
        let mut tx =
            __split_buffer__ConstructTransaction::<*mut T, allocator<*mut T>, __Cr___split_buffer_03b59<*mut T>>::new(
                this,
                __Cr___split_buffer_size_layout_1fc79::<__Cr___split_buffer_03b59<*mut T>, *mut T>::end(
                    this as *mut __Cr___split_buffer_size_layout_1fc79<Self, *mut T>,
                ),
                __n,
            );
        let _tx = rt::guard(&raw mut tx);
        while tx.__pos_ != tx.__end_ {
            allocator_traits::<allocator<*mut T>>::__Cr_construct_T_T_361_ed5b5(
                *__Cr___split_buffer_size_layout_1fc79::<__Cr___split_buffer_03b59<*mut T>, *mut T>::__get_allocator(
                    this as *mut __Cr___split_buffer_size_layout_1fc79<Self, *mut T>,
                ),
                tx.__pos_,
            );
            tx.__pos_ = tx.__pos_.add(1);
        }
    }
}

impl __Cr___split_buffer_03b59<u8> {
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __Cr___construct_at_end_usize_ae2cd(this: *mut Self, __n: usize) {
        let mut tx = __split_buffer_JsType_b5a1__ConstructTransaction::new(
            this,
            __split_buffer_size_layout_344a::end(this as *mut __split_buffer_size_layout_344a),
            __n,
        );
        let _tx = rt::guard(&raw mut tx);
        while tx.__pos_ != tx.__end_ {
            allocator_traits::<allocator<u8>>::__Cr_construct_T_T_361_f9853(
                *__split_buffer_size_layout_344a::__get_allocator(this as *mut __split_buffer_size_layout_344a),
                tx.__pos_,
            );
            tx.__pos_ = tx.__pos_.add(1);
        }
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn __Cr_emplace_back_T_943_77523(this: *mut Self, __args: *mut u8) {
        let mut end = __split_buffer_size_layout_344a::end(this as *mut __split_buffer_size_layout_344a);
        if __split_buffer_size_layout_344a::__back_spare(this as *const __split_buffer_size_layout_344a) == 0 {
            if __split_buffer_size_layout_344a::__front_spare(this as *const __split_buffer_size_layout_344a) > 0 {
                let mut d =
                    __split_buffer_size_layout_344a::__front_spare(this as *const __split_buffer_size_layout_344a)
                        as isize;
                d = d.wrapping_add(1) / 2;
                end = __Cr_move__T_T_T_118_fe517(
                    __split_buffer_size_layout_344a::begin(this as *mut __split_buffer_size_layout_344a),
                    end,
                    __split_buffer_size_layout_344a::begin(this as *mut __split_buffer_size_layout_344a)
                        .offset(d.wrapping_neg()),
                );
                __split_buffer_size_layout_344a::__set_valid_range(
                    this as *mut __split_buffer_size_layout_344a,
                    __split_buffer_size_layout_344a::begin(this as *mut __split_buffer_size_layout_344a)
                        .offset(d.wrapping_neg()),
                    end,
                );
            } else {
                let c: usize = 2usize
                    .wrapping_mul(__split_buffer_size_layout_344a::capacity(
                        this as *const __split_buffer_size_layout_344a,
                    ))
                    .max(1);
                rt::local!(t, Self);
                Self::__Cr_ctor_usize_usize_T_7c5bb(
                    t,
                    c,
                    c / 4,
                    *__split_buffer_size_layout_344a::__get_allocator(this as *mut __split_buffer_size_layout_344a),
                );
                let _t = rt::guard(t);
                Self::__Cr___construct_at_end_T_T_789_ff967(
                    t,
                    move_iterator::<*mut u8>::new(__split_buffer_size_layout_344a::begin(
                        this as *mut __split_buffer_size_layout_344a,
                    )),
                    move_iterator::<*mut u8>::new(end),
                );
                __split_buffer_size_layout_344a::__swap_without_allocator(
                    this as *mut __split_buffer_size_layout_344a,
                    t as *mut __split_buffer_size_layout_344a,
                );
            }
        }
        allocator_traits::<allocator<u8>>::__Cr_construct_T_T_T_361_17111::<allocator<u8>, u8>(
            *__split_buffer_size_layout_344a::__get_allocator(this as *mut __split_buffer_size_layout_344a),
            end,
            *__args,
        );
        end = end.add(1);
        __split_buffer_size_layout_344a::__set_sentinel(this as *mut __split_buffer_size_layout_344a, end);
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> __Cr___split_buffer_03b59<DirectHandleUnchecked<T>> {
    #[inline]
    pub unsafe fn __Cr___construct_at_end_usize_adb45(this: *mut Self, __n: usize)
    where
        __split_buffer__ConstructTransaction<
            DirectHandleUnchecked<T>,
            allocator<DirectHandleUnchecked<T>>,
            __Cr___split_buffer_03b59<DirectHandleUnchecked<T>>,
        >: rt::Destroy,
    {
        let mut tx = __split_buffer__ConstructTransaction::<
            DirectHandleUnchecked<T>,
            allocator<DirectHandleUnchecked<T>>,
            __Cr___split_buffer_03b59<DirectHandleUnchecked<T>>,
        >::new(
            this,
            __Cr___split_buffer_size_layout_1fc79::<
                __Cr___split_buffer_03b59<DirectHandleUnchecked<T>>,
                DirectHandleUnchecked<T>,
            >::end(this as *mut __Cr___split_buffer_size_layout_1fc79<Self, DirectHandleUnchecked<T>>),
            __n,
        );
        let _tx = rt::guard(&raw mut tx);
        while tx.__pos_ != tx.__end_ {
            allocator_traits::<allocator<DirectHandleUnchecked<T>>>::__Cr_construct_T_T_361_448c3(
                *__Cr___split_buffer_size_layout_1fc79::<
                    __Cr___split_buffer_03b59<DirectHandleUnchecked<T>>,
                    DirectHandleUnchecked<T>,
                >::__get_allocator(
                    this as *mut __Cr___split_buffer_size_layout_1fc79<Self, DirectHandleUnchecked<T>>
                ),
                tx.__pos_,
            );
            tx.__pos_ = tx.__pos_.add(1);
        }
    }
}
