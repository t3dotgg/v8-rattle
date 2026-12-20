//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__vector/layout.h

use crate::include::v8_internal::StrongRootAllocator;
use crate::lib::__iterator::wrap_iter::__wrap_iter;
use crate::lib::__memory::allocator::{
    allocator, allocator_1e21, allocator_419f, allocator_Flags, allocator_array_f32_16, allocator_array_f32_8,
    allocator_array_f64_8, allocator_array_i16_16, allocator_array_i32_4, allocator_array_i8_16, allocator_array_i8_32,
    allocator_array_u16_16, allocator_array_u8_16, allocator_array_u8_32, allocator_array_usize_12,
    allocator_array_usize_4, allocator_array_usize_8, allocator_pair_const_UseCounterFeature_i32,
    allocator_pair_const_i32_i32, allocator_pair_const_i8_ptr_const_i8_ptr, allocator_pair_const_i8_ptr_i32,
    allocator_pair_const_usize_i32, allocator_pair_f64_usize, allocator_pair_i32_usize, allocator_pair_i8_i8,
    allocator_pair_isize_isize, allocator_pair_string_f64, allocator_pair_string_string, allocator_pair_string_usize,
    allocator_pair_u32_f64, allocator_pair_u32_string, allocator_pair_u32_u32, allocator_pair_u32_u8,
    allocator_pair_usize_const_i8_ptr, allocator_pair_usize_u32, allocator_pair_usize_usize,
    allocator_pair_vector_i32_vector_i32, allocator_span_const_i8, allocator_string_view,
};
use crate::lib::__memory::shared_ptr::{shared_ptr, weak_ptr};
use crate::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_Task_abff1, unique_ptr_i8_array, unique_ptr_u32, unique_ptr_u8_array,
};
use crate::lib::__optional::optional::{__Cr_optional_15d95, __Cr_optional_695cf};
use crate::lib::__split_buffer::{
    __Cr___split_buffer_03b59, __Cr___split_buffer_70ae5, __Cr___split_buffer_size_layout_1fc79,
    __Cr___split_buffer_size_layout_e9f3f, __split_buffer_size_layout_4cbd,
};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__utility::exchange::{__Cr___exchange_T_mutrtcvoid_ref_32_ca139, __exchange_usize_ref};
use crate::lib::__utility::pair::{
    __Cr_pair_fn_void_ptr_0232b, pair, pair_const_string_view_i32, pair_span_const_u8_member,
    pair_span_const_u8_span_const_u8, pair_string_view_bool, pair_string_view_string_view,
};
use crate::lib::__utility::swap::__Cr_swap_T_T_41_4e003;
use crate::lib::__vector::vector::{
    __Cr_vector_a38e9, vector_BigO, vector_ElementOfImplCorpusType, vector_JsType, vector_f64, vector_i32,
    vector_isize, vector_string, vector_u16,
};
use crate::lib::array::__Cr_array_b7f31;
use crate::lib::list::{__Cr_list_f801f, list_ElementOfImplCorpusType, list_i32, list_tuple_i8};
use crate::lib::map::{__map_const_iterator, __map_iterator, map_i32_i32};
use crate::lib::set::set_i32;
use crate::lib::span::__Cr_span_af3c9;
use crate::lib::string::string;
use crate::lib::string_view::basic_string_view;
use crate::lib::third_party::icu::source::common::unicode::locid::Locale;
use crate::lib::third_party::icu::source::common::unicode::unistr::UnicodeString;
use crate::lib::tuple::{__Cr_tuple_273e7, __Cr_tuple_39ed7, tuple_array_i32_4};
use crate::opaque::{JSDispatchHandleAliasTag, SharedFlagTag};
use crate::src::base::address_region::AddressRegion;
use crate::src::base::flags::Flags;
use crate::src::base::platform::platform::OS_SharedLibraryAddress;
use crate::src::base::platform::platform_linux::MemoryRegion;
use crate::src::base::thread_id::ThreadId;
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
use crate::test_::cctest::test_api_interceptors::DefineNamedOwnICInterceptorConfig;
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
use crate::experimental::redline::commands::roundtrip_command::FileResult;
#[cfg(feature = "redline")]
use crate::experimental::redline::commands::selftest_selection::FakeComponent;
#[cfg(feature = "redline")]
use crate::experimental::redline::core_::builder::{Builder_MemberSlot, Builder_Slot, Variable};
#[cfg(feature = "redline")]
use crate::experimental::redline::core_::component::Component;
#[cfg(feature = "redline")]
use crate::experimental::redline::core_::environment::{
    ArgSpec, BuiltinFunction, BuiltinGlobal, BuiltinType, DiscoveredApi, DiscoveredMember, EnumList,
    Environment_DiscoveredSignatureEntry, NativeFunction, OptionKey, OptionsBag,
};
#[cfg(feature = "redline")]
use crate::experimental::redline::core_::program::Program;
#[cfg(feature = "redline")]
use crate::experimental::redline::core_::selection::ParamSpec;
#[cfg(feature = "redline")]
use crate::experimental::redline::core_::tunable::Tunable;
#[cfg(feature = "redline")]
use crate::experimental::redline::corpus::corpus::RarityState_Entry;
#[cfg(feature = "redline")]
use crate::experimental::redline::engine::amplifier::{AmplifyStrategyInfo, Rule};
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
use crate::experimental::redline::generators::api_generators::{ApiGenerator, HostObject, Param};
#[cfg(feature = "redline")]
use crate::experimental::redline::generators::codegen::CodeGen_BooleanMethodCall_Candidate;
#[cfg(feature = "redline")]
use crate::experimental::redline::generators::generator::{GenContext, Generator};
#[cfg(feature = "redline")]
use crate::experimental::redline::generators::generators::{GenReturnOverride_Accessor, GenReturnOverride_Receiver};
#[cfg(feature = "redline")]
use crate::experimental::redline::generators::members::ClassMemberPlan_Member;
#[cfg(feature = "redline")]
use crate::experimental::redline::generators::shapes_generators::ShapesGenerator;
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
use crate::lib::__memory::allocator::{
    __Cr_allocator_pair_string_JsonValue_bb81d, allocator_ProgramPtr, allocator_ab0e, allocator_pair_Slot_Statement_ptr,
};
#[cfg(feature = "redline")]
use crate::lib::__memory::unique_ptr::{unique_ptr_Generator, unique_ptr_Mutator, unique_ptr_Reducer, unique_ptr_Worker};
#[cfg(feature = "redline")]
use crate::lib::__utility::pair::pair_string_view_Expression_ptr;
#[cfg(feature = "redline")]
use crate::lib::__vector::vector::{__Cr_vector_Expression_ptr_1a37f, __Cr_vector_Statement_ptr_35b77};
#[cfg(feature = "shell")]
use crate::lib::__memory::allocator::{allocator_pair_string_Counter_ptr, allocator_shared_ptr_AsyncHooksWrap};
#[cfg(feature = "shell")]
use crate::lib::__memory::unique_ptr::unique_ptr_SerializationData;
#[cfg(feature = "shell")]
use crate::lib::__tree::__tree_iterator_c53f;
#[cfg(feature = "shell")]
use crate::lib::__utility::pair::pair_Global_String__Global_Module;
#[cfg(feature = "shell")]
use crate::lib::third_party::partition_alloc::src::partition_alloc::internal_allocator_forward::InternalAllocator;
#[cfg(feature = "shell")]
use crate::lib::third_party::partition_alloc::src::partition_alloc::scheduler_loop_quarantine::SchedulerLoopQuarantineBranch_QuarantineSlot;
#[cfg(feature = "shell")]
use crate::lib::tuple::tuple_Global_Promise_67ea;
#[cfg(feature = "shell")]
use crate::src::d8::async_hooks_wrapper::AsyncHooksWrap;
#[cfg(feature = "shell")]
use crate::src::d8::d8::{BundlePart, Counter, Realm, TryExecuteBundle_ExecutionItem};
#[cfg(feature = "testing")]
use crate::lib::__filesystem::path::path;
#[cfg(feature = "testing")]
use crate::lib::__memory::allocator::{allocator_pair_WasmValue_WasmValue, allocator_shared_ptr_ExpectationBase};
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
use crate::test_::common::collector::Collector_Chunk;
#[cfg(feature = "torque_base")]
use crate::lib::__memory::allocator::{
    __Cr_allocator_pair_string_JsonValue_033b7, allocator_6962, allocator_pair_GenericCallable_ptr_string,
    allocator_pair_TorqueMacro_ptr_SourceId,
};
#[cfg(feature = "torque_base")]
use crate::lib::__memory::unique_ptr::{
    unique_ptr_AggregateType, unique_ptr_AstNode, unique_ptr_Binding_LocalLabel, unique_ptr_Binding_LocalValue,
    unique_ptr_BitFieldStructType, unique_ptr_Declarable, unique_ptr_InstanceTypeTree, unique_ptr_Namespace,
    unique_ptr_Rule, unique_ptr_Symbol, unique_ptr_Type,
};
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
use crate::src::torque::cpp_builder::{Function_Parameter, TemplateParameter};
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
use crate::src::torque::torque_compiler::TorqueCompilationUnit;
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
use crate::experimental::fuzztests::modules_fuzztest::{
    DriverActionSpec, EdgeSpec, ModuleGraphSpec, SourceModuleSpec, StmtSpec, ThenExportSpec,
};
#[cfg(feature = "unittests")]
use crate::include::cppgc::member::BasicMember_const_GCed_a77d;
#[cfg(feature = "unittests")]
use crate::include::cppgc::persistent::{
    BasicPersistent_GCed_131072_161b, BasicPersistent_GCed_240_StrongPersistentPolicy,
    BasicPersistent_GCed_8_StrongPersistentPolicy,
};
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
    __Cr_allocator_InstantiationInfo_f7089, __Cr_allocator_StackEntry_3462a, allocator_0420, allocator_375c,
    allocator_39d9, allocator_3db1, allocator_75ea, allocator_77ff, allocator_AnyInvocable_fn,
    allocator_Matcher_BasicBlock_ptr_ref, allocator_Matcher_Node_ptr, allocator_Matcher_u16_ref,
    allocator_Matcher_u32_ref, allocator_Matcher_u8_ref, allocator_SharedFlag, allocator_Tagged_FixedArray,
    allocator_array_Simd128_2, allocator_array_Simd128_3, allocator_array_Simd128_4, allocator_ce71,
    allocator_pair_HeapObjectHeader_ptr_bool, allocator_pair_string_Regexp_ptr, allocator_pair_string_Value,
    allocator_tuple_CopyableAny_CopyableAny, allocator_tuple_tuple_CopyableAny,
    allocator_tuple_u8_ElementOfImplCorpusType,
};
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
use crate::lib::__memory::unique_ptr::{
    unique_ptr_6b6d, unique_ptr_9903, unique_ptr_ConcurrentAllocationThread, unique_ptr_DeserializeThread,
    unique_ptr_IdentityMapOnClientThread, unique_ptr_InfiniteLooperThread, unique_ptr_IsolateAllocatingThread,
    unique_ptr_MergeThread, unique_ptr_MutexTestThread, unique_ptr_SharedFixedArrayAllocationThread,
    unique_ptr_SharedMapSpaceAllocationThread, unique_ptr_SharedOldSpaceAllocationThread,
    unique_ptr_TestingAssemblerBuffer, unique_ptr_b3bc, unique_ptr_c1d7, unique_ptr_c5fa,
};
#[cfg(feature = "unittests")]
use crate::lib::__optional::optional::__optional_move_base_ASTNode_0;
#[cfg(feature = "unittests")]
use crate::lib::__utility::pair::{pair_3bd7, pair_fn_const_void_ptr, pair_span_const_u8_9d38, pair_string_ByteSize};
#[cfg(feature = "unittests")]
use crate::lib::__vector::vector::{
    __Cr_vector_Edge_d92ad, __Cr_vector_Value_e452e, vector_DriverActionSpec, vector_EdgeSpec, vector_FieldType,
    vector_FuzzBinopOp, vector_LastEdgeAndCounter, vector_Module, vector_RecursionGroup, vector_SourceModuleSpec,
    vector_StmtSpec, vector_SubType, vector_ValType,
};
#[cfg(feature = "unittests")]
use crate::lib::json::value::Value;
#[cfg(feature = "unittests")]
use crate::lib::list::{
    list_6dd3, list_98dd, list_CopyableAny, list_c7b7, list_c801, list_db77, list_ff33,
    list_tuple_ElementOfImplCorpusType_u8, list_tuple_string_CopyableAny, list_tuple_u8_ElementOfImplCorpusType,
};
#[cfg(feature = "unittests")]
use crate::lib::map::map_string_Value;
#[cfg(feature = "unittests")]
use crate::lib::third_party::abseil_cpp::absl::flags::parse::UnrecognizedFlag;
#[cfg(feature = "unittests")]
use crate::lib::third_party::abseil_cpp::absl::functional::any_invocable::AnyInvocable;
#[cfg(feature = "unittests")]
use crate::lib::third_party::abseil_cpp::absl::functional::internal::any_invocable::{CoreImpl_0_void_ce91, Impl};
#[cfg(feature = "unittests")]
use crate::lib::tuple::{
    tuple_1705, tuple_225c, tuple_292b, tuple_4b37, tuple_59c5, tuple_5abf, tuple_5bd2, tuple_7018, tuple_7caf,
    tuple_8356, tuple_8723, tuple_ASTNode_CopyableAny_CopyableAny, tuple_CopyableAny_7dda, tuple_CopyableAny_aefe,
    tuple_ElementOfImplCorpusType_u8, tuple_ParameterType_i32, tuple_ValueType_SharedFlag,
    tuple_ValueType_bool_SharedFlag, tuple_WasmOpcode_25df, tuple_WasmOpcode_7741, tuple_WasmOpcode_913c,
    tuple_WasmOpcode_Float32, tuple_WasmOpcode_Float32_Float32, tuple_WasmOpcode_ca5a, tuple_array_Simd128_4_a123,
    tuple_b38f, tuple_bool_bool, tuple_c20e, tuple_ce01, tuple_cefd, tuple_const_i8_ptr_i32, tuple_d5eb, tuple_d73d,
    tuple_f893, tuple_fff1, tuple_i32_TestCaseData, tuple_i32_i32_tuple_i32, tuple_i32_i32_vector_u8,
    tuple_i32_i32_vector_u8_bool, tuple_list_i32_list_i32, tuple_set_i32_set_i32, tuple_string_CopyableAny,
    tuple_string_Flags_vector_u16, tuple_string_Flags_vector_u8, tuple_string_string, tuple_vector_i32_i32,
};
#[cfg(feature = "unittests")]
use crate::lib::variant::{
    variant_00fe, variant_CopyableAny_dc04, variant_CopyableAny_f486, variant_FunctionType_a37b, variant_d3fa,
    variant_e1d0, variant_ede0,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::base::logging_unittest::TestClass1;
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
use crate::test_::unittests::compiler::x64::turboshaft_instruction_selector_x64_unittest::{
    AddOrSub128, ArchShuffle, BinaryOperation, LoadWithToInt64Extension, MachInst2, MemoryAccess, OverflowBinopOp,
    ShuffleWithZeroInput, SwizzleConstants,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::lib::list::list_24c3;
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::lib::tuple::{__tuple_impl_2842, __tuple_impl_d752};
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::lib::variant::{variant_09ab, variant_1f78, variant_NumType_RefType};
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
use crate::test_::unittests::heap::heap_unittest::{
    HeapTest_ExpectedGenerationLimitsForPhysicalMemory_Test_TestBody_OldLimit,
    HeapTest_ExpectedGenerationLimitsForPhysicalMemory_Test_TestBody_YoungLimit,
    Heap_GenerationSizesFromHeapSize_Test_TestBody_GenerationLimit,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::inner_pointer_resolution_unittest::InnerPointerResolutionTest_ObjectRequest;
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::safepoint_unittest::{ParkedThread, RunningThread};
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::strong_root_allocator_unittest::StrongRootAllocatorTest_VectorOfStructNotRetained_Test_TestBody_Wrapped;
#[cfg(feature = "unittests")]
use crate::test_::unittests::interpreter::bytecode_generator_unittest::{BytecodeGeneratorTest, GoldenCase};
#[cfg(feature = "unittests")]
use crate::test_::unittests::interpreter::bytecode_register_optimizer_unittest::BytecodeRegisterOptimizerTest_RegisterTransfer;
#[cfg(feature = "unittests")]
use crate::test_::unittests::interpreter::source_positions_unittest::{SourcePositionTest, TestCaseData};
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
use crate::test_::unittests::wasm::simd_cross_compiler_determinism_fuzztest::{FuzzBinopOp, FuzzExtMulPairwiseTree};
#[cfg(feature = "unittests")]
use crate::test_::unittests::wasm::trap_handler_native_unittest::{TrapHandlerStyle, TrapHandlerTest};
#[cfg(feature = "unittests")]
use crate::test_::unittests::wasm::type_canonicalization_fuzztest::{
    ArrayType, FieldType, FunctionType, NumType, RecursionGroup, RefType, StructType, SubType, ValType,
};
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
    RegexpDFA_Edge, RegexpDFA_FindPathWithinLengthDFS_LastEdgeAndCounter, RegexpDFA_State,
    RegexpDFA_State_StateTransition,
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
use crate::third_party::re2::src::re2::parse::{Frame, Splice};
#[cfg(feature = "unittests")]
use crate::third_party::re2::src::re2::prefilter::Prefilter;
#[cfg(feature = "unittests")]
use crate::third_party::re2::src::re2::prefilter_tree::PrefilterTree_Entry;
#[cfg(feature = "unittests")]
use crate::third_party::re2::src::re2::prog::Prog_Inst;
#[cfg(feature = "unittests")]
use crate::third_party::re2::src::re2::re2::RE2;
#[cfg(feature = "unittests")]
use crate::third_party::re2::src::re2::regexp::{Regexp, RuneRange};
#[cfg(feature = "v8")]
use crate::experimental::redline::core_::builder::{KnownKey, PrivateName};
#[cfg(feature = "v8")]
use crate::gen_::src::inspector::protocol::Protocol::{DictionaryValue, ValueParserHandler_ContainerState};
#[cfg(feature = "v8")]
use crate::include::cppgc::cross_thread_persistent::BasicCrossThreadPersistent;
#[cfg(feature = "v8")]
use crate::include::cppgc::custom_space::CustomSpaceIndex;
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
use crate::include::v8_debug::{StackTrace_ScriptData, StackTrace_ScriptIdAndContext};
#[cfg(feature = "v8")]
use crate::include::v8_function::Function;
#[cfg(feature = "v8")]
use crate::include::v8_inspector::{V8StackFrame, V8StackTraceId, V8URLBreakpoint};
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
    CpuProfileDeoptInfo, CpuProfileNode, CpuProfileNode_LineTick, HeapStatsUpdate,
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
use crate::lib::__memory::allocator::{
    __Cr_allocator_Declaration_6afc9, __Cr_allocator_Declaration_7de0e, __Cr_allocator_Segment_030b8,
    __Cr_allocator_Segment_15938, __Cr_allocator_Segment_396e8, __Cr_allocator_Segment_87a5c,
    __Cr_allocator_StackEntry_e0a67, allocator_1ee2, allocator_772a, allocator_9892, allocator_JSDispatchHandle,
    allocator_Local, allocator_TaggedImpl_1_usize, allocator_Tagged_Context, allocator_Tagged_SharedFunctionInfo,
    allocator_Tagged_WeakArrayList, allocator_UniqueArray_i8, allocator_Variable_ptr, allocator_a281,
    allocator_pair_OpIndex_Type, allocator_pair_VariableProxy_ptr_i32, allocator_pair_Variable_ptr_Variable_ptr,
    allocator_pair_i32_Label_ptr, allocator_pair_i32_String16, allocator_pair_i32_ValueNode_ptr,
    allocator_pair_u32_CallTargetVector, allocator_pair_usize_NormalPage_ptr, allocator_shared_ptr_AsyncStackTrace,
    allocator_shared_ptr_BackingStore, allocator_shared_ptr_NativeModule, allocator_shared_ptr_SectionBuffer,
    allocator_shared_ptr_StackFrame, allocator_shared_ptr_V8DebuggerScript, allocator_ssub_match,
};
#[cfg(feature = "v8")]
use crate::lib::__memory::shared_ptr::shared_ptr_Global_Value;
#[cfg(feature = "v8")]
use crate::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_CallFrame_2b440, __Cr_unique_ptr_CallFrame_bd9ae, __Cr_unique_ptr_Domain_886c1,
    __Cr_unique_ptr_Domain_c2cac, __Cr_unique_ptr_Inspectable_231ba, __Cr_unique_ptr_PropertyDescriptor_dfb65,
    __Cr_unique_ptr_RemoteObject_46b3c, __Cr_unique_ptr_SearchMatch_25ae3, __Cr_unique_ptr_SearchMatch_f5056,
    unique_ptr_AsyncCompileJob, unique_ptr_BaseSpace, unique_ptr_BlockVector, unique_ptr_BreakLocation,
    unique_ptr_CachedData, unique_ptr_CallArgument, unique_ptr_CollectGarbageCallback,
    unique_ptr_CompilationEventCallback, unique_ptr_ConsumeCodeCacheTask, unique_ptr_CoverageRange,
    unique_ptr_CpuProfile, unique_ptr_CustomSpaceBase, unique_ptr_DebugSymbols, unique_ptr_DictionaryValue,
    unique_ptr_EntryPreview, unique_ptr_Evacuator, unique_ptr_FunctionCoverage, unique_ptr_HeapSnapshot,
    unique_ptr_InternalPropertyDescriptor, unique_ptr_Location, unique_ptr_LocationRange, unique_ptr_Node,
    unique_ptr_ParallelItem, unique_ptr_PositionTickInfo, unique_ptr_PrivatePropertyDescriptor, unique_ptr_ProfileNode,
    unique_ptr_PropertyPreview, unique_ptr_QueueImpl, unique_ptr_ResolvedBreakpoint,
    unique_ptr_SamplingHeapProfileNode, unique_ptr_SamplingHeapProfileSample, unique_ptr_Scavenger, unique_ptr_Scope,
    unique_ptr_ScriptCoverage, unique_ptr_ScriptPosition, unique_ptr_StackMemory, unique_ptr_TaskState,
    unique_ptr_TraceBufferChunk, unique_ptr_TurbofanCompilationJob, unique_ptr_UpdatingItem,
    unique_ptr_V8DebuggerScript, unique_ptr_Value, unique_ptr_WasmCode, unique_ptr_WorkerThread,
    unique_ptr_array_PersistentNode_256,
};
#[cfg(feature = "v8")]
use crate::lib::__thread::thread::thread;
#[cfg(feature = "v8")]
use crate::lib::__tree::{__tree_const_iterator_19bc, __tree_const_iterator_d5e7};
#[cfg(feature = "v8")]
use crate::lib::__utility::pair::{
    __Cr_pair_fn_void_ptr_77475, __Cr_pair_fn_void_ptr_b2c61, __Cr_pair_u32_UnresolvedForwardRef_55b09,
    __Cr_pair_u32_UnresolvedForwardRef_a616e, pair_1640, pair_41d9, pair_9527, pair_Global_Context_const_i8_ptr,
    pair_Handle_Object_Handle_Object, pair_JSDispatchHandle_u16, pair_Literal_ptr_7e99, pair_Literal_ptr_f5fa,
    pair_a11d, pair_shared_ptr_NativeModule_bool, pair_span_const_u8_f2cd,
};
#[cfg(feature = "v8")]
use crate::lib::__vector::vector::{__Cr_vector_Node_ptr_6063a, vector_Part, vector_ValueType};
#[cfg(feature = "v8")]
use crate::lib::__vector::vector_bool::vector_bool;
#[cfg(feature = "v8")]
use crate::lib::regex::{__state_i8, sub_match};
#[cfg(feature = "v8")]
use crate::lib::third_party::icu::source::i18n::unicode::measunit::MeasureUnit;
#[cfg(feature = "v8")]
use crate::lib::tuple::{
    tuple_Flag_ptr_Flag_ptr, tuple_Tagged_HeapObject_SlotType_usize, tuple_const_i8_ptr_0dbc, tuple_const_i8_ptr_601b,
    tuple_u32_u32_u32,
};
#[cfg(feature = "v8")]
use crate::lib::unordered_map::unordered_map_9342;
#[cfg(feature = "v8")]
use crate::lib::variant::{
    __Cr_variant_38731, __union_0_0_ElementOfImplCorpusType_i32, variant_ElementOfImplCorpusType_u32,
    variant_ExitCodeT_SignalT, variant_GenericKind_u32, variant_HistogramUpdate_4b84, variant_WasmValue_PrintSymbol,
    variant_i32_string, variant_i8_ElementOfImplCorpusType,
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
use crate::src::base::small_vector::{CallTargetVector, SmallVector_OpIndex_2};
#[cfg(feature = "v8")]
use crate::src::base::strong_alias::StrongAlias;
#[cfg(feature = "v8")]
use crate::src::base::unique_array::UniqueArray;
#[cfg(feature = "v8")]
use crate::src::base::vector::base_Vector_d161b;
#[cfg(feature = "v8")]
use crate::src::baseline::baseline_batch_compiler::BaselineCompilerTask;
#[cfg(feature = "v8")]
use crate::src::codegen::assembler::JumpOptimizationInfo_JumpInfo;
#[cfg(feature = "v8")]
use crate::src::codegen::background_merge_task::BackgroundMergeTask_NewCompiledDataForCachedSfi;
#[cfg(feature = "v8")]
use crate::src::codegen::code_comments::CodeCommentEntry;
#[cfg(feature = "v8")]
use crate::src::codegen::compiler::{DeferredFinalizationJobData, FinalizeUnoptimizedCompilationData};
#[cfg(feature = "v8")]
use crate::src::codegen::jump_table_info::JumpTableInfoEntry;
#[cfg(feature = "v8")]
use crate::src::codegen::label::Label;
#[cfg(feature = "v8")]
use crate::src::codegen::machine_type::MachineType;
#[cfg(feature = "v8")]
use crate::src::codegen::optimized_compilation_info::OptimizedCompilationInfo_InlinedFunctionHolder;
#[cfg(feature = "v8")]
use crate::src::codegen::source_position::SourcePositionInfo;
#[cfg(feature = "v8")]
use crate::src::codegen::source_position_table::PositionTableEntry;
#[cfg(feature = "v8")]
use crate::src::codegen::x64::register_x64::{Register, XMMRegister};
#[cfg(feature = "v8")]
use crate::src::common::simd128::Simd128;
#[cfg(feature = "v8")]
use crate::src::compiler::backend::instruction::{
    AllocatedOperand, ConstantOperand, InstructionOperand, LocationOperand, MoveOperands,
};
#[cfg(feature = "v8")]
use crate::src::compiler::backend::instruction_selector_impl::CaseInfo;
#[cfg(feature = "v8")]
use crate::src::compiler::code_assembler::{CodeAssemblerExceptionHandlerLabel, CodeAssemblerLabel};
#[cfg(feature = "v8")]
use crate::src::compiler::compilation_dependencies::CompilationDependency;
#[cfg(feature = "v8")]
use crate::src::compiler::feedback_source::FeedbackSource;
#[cfg(feature = "v8")]
use crate::src::compiler::node::Edge;
#[cfg(feature = "v8")]
use crate::src::compiler::operator::Operator;
#[cfg(feature = "v8")]
use crate::src::compiler::persistent_map::PersistentMap_i32_i32;
#[cfg(feature = "v8")]
use crate::src::compiler::raw_machine_assembler::RawMachineAssembler_MakeReschedulable_LoopHeader;
#[cfg(feature = "v8")]
use crate::src::compiler::schedule::BasicBlock;
#[cfg(feature = "v8")]
use crate::src::compiler::simplified_operator::ElementAccess;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::index::OpIndex;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::turbolev_graph_builder::GraphBuildingNodeProcessor_GeneratorSplitEdge;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::types::{FloatType, WordType};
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
use crate::src::diagnostics::gdb_jit::MaglevVariableInfo;
#[cfg(feature = "v8")]
use crate::src::diagnostics::objects_printer::StackTraceDebugDetails;
#[cfg(feature = "v8")]
use crate::src::execution::isolate::Isolate;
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
use crate::src::handles::maybe_handles::MaybeObjectHandle;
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
use crate::src::heap::cppgc_internal::sweeper::{
    Sweeper_SweepingOnMutatorThreadObserver, SweepingState, SweepingState_SweptPageState,
};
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
use crate::src::ic::ic_stats::ICInfo;
#[cfg(feature = "v8")]
use crate::src::inspector::string_16::String16;
#[cfg(feature = "v8")]
use crate::src::inspector::v8_debugger_agent_impl::DisassemblyChunk;
#[cfg(feature = "v8")]
use crate::src::inspector::v8_debugger_script::V8DebuggerScript;
#[cfg(feature = "v8")]
use crate::src::inspector::v8_heap_profiler_agent_impl::V8HeapProfilerAgentImpl_HeapSnapshotTask;
#[cfg(feature = "v8")]
use crate::src::inspector::v8_profiler_agent_impl::V8ProfilerAgentImpl_ProfileDescriptor;
#[cfg(feature = "v8")]
use crate::src::inspector::v8_stack_trace_impl::{AsyncStackTrace, StackFrame};
#[cfg(feature = "v8")]
use crate::src::inspector::value_mirror::{EntryMirror, InternalPropertyMirror, PrivatePropertyMirror, PropertyMirror};
#[cfg(feature = "v8")]
use crate::src::json::json_parser::JsonParser_JsonContinuation;
#[cfg(feature = "v8")]
use crate::src::libplatform::default_foreground_task_runner::DefaultForegroundTaskRunner_DelayedEntry;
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
use crate::src::maglev::maglev_graph_builder::{MaglevGraphBuilder, MaglevGraphBuilder_MaglevSubGraphBuilder};
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_ir::{EagerDeoptInfo, LazyDeoptInfo, NodeBase, ValueNode, VirtualObject};
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_pre_regalloc_codegen_processors::LiveRangeAndNextUseProcessor_LoopUsedNodes;
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_range::Range;
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_reducer::SubgraphBase_Variable;
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_regalloc::StraightForwardRegisterAllocator_SpillSlotInfo;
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
use crate::src::objects::js_date_time_format::{PatternData, PatternItem, PatternMap};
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
use crate::src::objects::name::Name;
#[cfg(feature = "v8")]
use crate::src::objects::property_descriptor::PropertyDescriptor;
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
use crate::src::objects::swiss_name_dictionary::SwissNameDictionary_Rehash_Entry;
#[cfg(feature = "v8")]
use crate::src::objects::tagged::{Tagged_HeapObject, Tagged_Object, internal_Tagged_c3d49};
#[cfg(feature = "v8")]
use crate::src::objects::tagged_impl::TaggedImpl;
#[cfg(feature = "v8")]
use crate::src::objects::templates::FunctionTemplateInfo;
#[cfg(feature = "v8")]
use crate::src::objects::trusted_object::ExposedTrustedObject;
#[cfg(feature = "v8")]
use crate::src::objects::union::Union_JSObject_bc8a;
#[cfg(feature = "v8")]
use crate::src::parsing::parser::Parser;
#[cfg(feature = "v8")]
use crate::src::parsing::parser_base::ParserBase_DeclarationParsingResult_Declaration;
#[cfg(feature = "v8")]
use crate::src::parsing::preparser::{PreParser, PreParserExpression};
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
    CodeEntry, CodeEntryAndPosition, Position, ProfileNode, SourcePositionTable_SourcePositionTuple,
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
use crate::src::snapshot::embedded::embedded_data::{EmbeddedData_BuiltinLookupEntry, EmbeddedData_LayoutDescription};
#[cfg(feature = "v8")]
use crate::src::snapshot::embedded::embedded_file_writer_interface::LabelInfo;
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
use crate::src::utils::boxed_float::Float32;
#[cfg(feature = "v8")]
use crate::src::utils::utils::FeedbackSlot;
#[cfg(feature = "v8")]
use crate::src::wasm::baseline::liftoff_compiler::DebugSideTableBuilder_EntryBuilder;
#[cfg(feature = "v8")]
use crate::src::wasm::baseline::liftoff_varstate::LiftoffVarState;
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
use crate::src::wasm::string_builder_multiline::MultiLineStringBuilder_Line;
#[cfg(feature = "v8")]
use crate::src::wasm::value_type::{CanonicalTypeIndex, ModuleTypeIndex, Nullability, ValueType};
#[cfg(feature = "v8")]
use crate::src::wasm::wasm_code_coverage::WasmCodeRange;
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
use crate::src::zone::zone_allocator::{RecyclingZoneAllocator, ZoneAllocator};
#[cfg(feature = "v8")]
use crate::src::zone::zone_segment::Segment;
#[cfg(feature = "v8")]
use crate::third_party::google_benchmark_chrome::src::include::benchmark::statistics::Statistics;
#[cfg(feature = "v8")]
use crate::third_party::inspector_protocol::crdtp::cbor::EnvelopeEncoder;
#[cfg(feature = "v8")]
use crate::third_party::inspector_protocol::crdtp::error_support::ErrorSupport_Segment;

/// Defines `std::vector`'s storage layout and any operations that are affected by a change in the
/// layout.
///
/// `std::vector` can be represented in a variety of ways. Each representation strongly influences
/// the codegen when calling vector operations, which can significantly impact runtime performance
/// and memory utilisation. libc++ provides two alternative layouts for `std::vector`, although only
/// one can be active for an entire binary:
///
///   * pointer-based layout (stable ABI default)
///   * size-based layout (unstable ABI alternative)
///
/// We describe these layouts below. All vector representations have a pointer that points to where
/// the memory is allocated (called `__begin_`).
///
/// **Pointer-based layout**
///
/// The pointer-based layout uses two more pointers in addition to `__begin_`. The second pointer
/// (called `__end_`) points past the end of the part of the buffer that holds valid elements.
/// Another pointer (called `__capacity_`) points past the end of the allocated buffer. The original
/// libc++ `std::vector` implementation only provided the pointer-based layout. libc++ continues to
/// use the pointer-based layout, by default, in order to maintain binary compatibility with
/// existing software.
///
/// The `__end_` pointer has three primary use-cases:
///   * to compute the size of the vector; and
///   * to construct the past-the-end iterator; and
///   * to indicate where the next element should be appended.
///
/// The `__capacity_` is used to compute the capacity of the vector, which lets the vector know how
/// many elements can be added to the vector before a reallocation is necessary.
///
///    __begin_ = 0xE4FD0, __end_ = 0xE4FF0, __capacity_ = 0xE5000
///                 0xE4FD0                             0xE4FF0           0xE5000
///                    v                                   v                 v
///    +---------------+--------+--------+--------+--------+--------+--------+---------------------+
///    | ????????????? |   3174 |   5656 |    648 |    489 | ------ | ------ | ??????????????????? |
///    +---------------+--------+--------+--------+--------+--------+--------+---------------------+
///                    ^                                   ^                 ^
///                __begin_                             __end_          __capacity_
///
///    Figure 1: A visual representation of a pointer-based `std::vector<short>`. This vector has
///    four elements, with the capacity to store six. Boxes with numbers are valid elements within
///    the vector, and boxes with `xx` have been allocated, but aren't being used as elements right
///    now.
///
/// This is the default layout for libc++.
///
/// **Size-based layout**
///
/// The size-based layout uses integers to track its size and capacity, and computes pointers to
/// past-the-end of the valid range and the whole buffer only when it's necessary. Programs using
/// the size-based layout have been measured to yield improved compute and memory performance over
/// the pointer-based layout. Despite these promising measurements, the size-based layout is opt-in,
/// to preserve ABI compatibility with prebuilt binaries. Given the improved performance, we
/// recommend preferring the size-based layout in the absence of such ABI constraints.
///
///    __begin_ = 0xE4FD0, __size_ = 4, __capacity_ = 6
///                 0xE4FD0
///                    v
///    +---------------+--------+--------+--------+--------+--------+--------+---------------------+
///    | ????????????? |   3174 |   5656 |    648 |    489 | ------ | ------ | ??????????????????? |
///    +---------------+--------+--------+--------+--------+--------+--------+---------------------+
///                    ^
///                __begin_
///
///    Figure 2: A visual representation of this a size-based layout. Blank boxes are not a part
///    of the vector's allocated buffer.
///
/// **Class design**
///
/// __vector_layout was designed with the following goals:
///    1. to abstractly represent the buffer's boundaries; and
///    2. to limit the number of `#ifdef` blocks that a reader needs to pass through; and
///    3. given (1) and (2), to have no logically identical components in multiple `#ifdef` clauses.
///
/// To facilitate these goals, there is a single `__vector_layout` definition. Users must choose
/// their vector's layout when libc++ is being configured, so there is no need to manage multiple
/// vector layout types (e.g. `__vector_size_layout`, `__vector_pointer_layout`, etc.). In doing so,
/// we reduce a significant portion of duplicate code.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___vector_layout_98835<_Tp, _Allocator> {
    pub __begin_: *mut _Tp,
    pub __size_: usize,
    pub __capacity_: usize,
    pub _of: std::marker::PhantomData<_Allocator>,
}

#[cfg(feature = "unittests")]
pub type __Cr___vector_layout_Chunk_allocator_Chunk_b9287 =
    __Cr___vector_layout_98835<ChunkSource_Chunk, allocator<ChunkSource_Chunk>>;

#[cfg(feature = "cctest")]
pub type __vector_layout_1010 =
    __Cr___vector_layout_98835<DefineNamedOwnICInterceptorConfig, allocator<DefineNamedOwnICInterceptorConfig>>;

#[cfg(feature = "redline")]
pub type __vector_layout_Accessor_allocator_Accessor =
    __Cr___vector_layout_98835<GenReturnOverride_Accessor, allocator<GenReturnOverride_Accessor>>;

#[cfg(feature = "redline")]
pub type __vector_layout_Candidate_allocator_Candidate =
    __Cr___vector_layout_98835<CodeGen_BooleanMethodCall_Candidate, allocator<CodeGen_BooleanMethodCall_Candidate>>;

#[cfg(feature = "cctest")]
pub type __vector_layout_f4aa =
    __Cr___vector_layout_98835<DynamicScriptCompiledEvent, allocator<DynamicScriptCompiledEvent>>;

#[cfg(feature = "v8")]
pub type __Cr___vector_layout_Entry_allocator_Entry_bb092 = __Cr___vector_layout_98835<
    SwissNameDictionary_Rehash_Entry<LocalIsolate>,
    allocator<SwissNameDictionary_Rehash_Entry<LocalIsolate>>,
>;

#[cfg(feature = "v8")]
pub type __Cr___vector_layout_Entry_allocator_Entry_ff133 =
    __Cr___vector_layout_98835<FastIterateArray_Entry, allocator<FastIterateArray_Entry>>;

#[cfg(feature = "v8")]
pub type __Cr___vector_layout_Entry_allocator_Entry_186ed = __Cr___vector_layout_98835<
    SwissNameDictionary_Rehash_Entry<Isolate>,
    allocator<SwissNameDictionary_Rehash_Entry<Isolate>>,
>;

#[cfg(feature = "shell")]
pub type __vector_layout_ExecutionItem_c1da =
    __Cr___vector_layout_98835<TryExecuteBundle_ExecutionItem, allocator<TryExecuteBundle_ExecutionItem>>;

#[cfg(feature = "unittests")]
pub type __vector_layout_GenerationLimit_ae11 = __Cr___vector_layout_98835<
    Heap_GenerationSizesFromHeapSize_Test_TestBody_GenerationLimit,
    allocator<Heap_GenerationSizesFromHeapSize_Test_TestBody_GenerationLimit>,
>;

#[cfg(feature = "unittests")]
pub type __Cr___vector_layout_Value_allocator_Value_6e8a4 = __Cr___vector_layout_98835<Value, allocator<Value>>;

#[cfg(feature = "unittests")]
pub type __vector_layout_a3d8 = __Cr___vector_layout_98835<
    RegexpDFA_FindPathWithinLengthDFS_LastEdgeAndCounter,
    allocator<RegexpDFA_FindPathWithinLengthDFS_LastEdgeAndCounter>,
>;

#[cfg(feature = "v8")]
pub type __vector_layout_LoopHeader_allocator_LoopHeader = __Cr___vector_layout_98835<
    RawMachineAssembler_MakeReschedulable_LoopHeader,
    allocator<RawMachineAssembler_MakeReschedulable_LoopHeader>,
>;

#[cfg(feature = "unittests")]
pub type __vector_layout_OldLimit_allocator_OldLimit = __Cr___vector_layout_98835<
    HeapTest_ExpectedGenerationLimitsForPhysicalMemory_Test_TestBody_OldLimit,
    allocator<HeapTest_ExpectedGenerationLimitsForPhysicalMemory_Test_TestBody_OldLimit>,
>;

#[cfg(feature = "cctest")]
pub type __vector_layout_b097 = __Cr___vector_layout_98835<PersistentScriptData, allocator<PersistentScriptData>>;

#[cfg(feature = "redline")]
pub type __vector_layout_Receiver_allocator_Receiver =
    __Cr___vector_layout_98835<GenReturnOverride_Receiver, allocator<GenReturnOverride_Receiver>>;

#[cfg(feature = "unittests")]
pub type __Cr___vector_layout_TestCase_allocator_TestCase_5cd98 = __Cr___vector_layout_98835<
    EncodeDecodeString8Test_ErrorCases_Test_TestBody_TestCase,
    allocator<EncodeDecodeString8Test_ErrorCases_Test_TestBody_TestCase>,
>;

#[cfg(feature = "unittests")]
pub type __Cr___vector_layout_TestCase_allocator_TestCase_69eda = __Cr___vector_layout_98835<
    EncodeDecodeString16Test_ErrorCases_Test_TestBody_TestCase,
    allocator<EncodeDecodeString16Test_ErrorCases_Test_TestBody_TestCase>,
>;

#[cfg(feature = "unittests")]
pub type __Cr___vector_layout_TestCase_allocator_TestCase_64e17 = __Cr___vector_layout_98835<
    EncodeDecodeBinaryTest_ErrorCases_Test_TestBody_TestCase,
    allocator<EncodeDecodeBinaryTest_ErrorCases_Test_TestBody_TestCase>,
>;

#[cfg(feature = "unittests")]
pub type __Cr___vector_layout_TestCase_allocator_TestCase_4c2ca = __Cr___vector_layout_98835<
    EncodeDecodeInt32Test_DecodeErrorCases_Test_TestBody_TestCase,
    allocator<EncodeDecodeInt32Test_DecodeErrorCases_Test_TestBody_TestCase>,
>;

#[cfg(feature = "unittests")]
pub type __vector_layout_Wrapped_b0e8 = __Cr___vector_layout_98835<
    StrongRootAllocatorTest_VectorOfStructNotRetained_Test_TestBody_Wrapped,
    StrongRootAllocator<StrongRootAllocatorTest_VectorOfStructNotRetained_Test_TestBody_Wrapped>,
>;

#[cfg(feature = "unittests")]
pub type __vector_layout_YoungLimit_allocator_YoungLimit = __Cr___vector_layout_98835<
    HeapTest_ExpectedGenerationLimitsForPhysicalMemory_Test_TestBody_YoungLimit,
    allocator<HeapTest_ExpectedGenerationLimitsForPhysicalMemory_Test_TestBody_YoungLimit>,
>;

#[cfg(feature = "v8")]
pub type __vector_layout_6d66 = __Cr___vector_layout_98835<StackTraceDebugDetails, allocator<StackTraceDebugDetails>>;

#[cfg(feature = "unittests")]
pub type __vector_layout_AnyInvocable_fn_92e9 =
    __Cr___vector_layout_98835<AnyInvocable<Impl<CoreImpl_0_void_ce91>>, allocator_AnyInvocable_fn>;

#[cfg(feature = "unittests")]
pub type __vector_layout_UnrecognizedFlag_d747 =
    __Cr___vector_layout_98835<UnrecognizedFlag, allocator<UnrecognizedFlag>>;

#[cfg(feature = "benchmarks")]
pub type __vector_layout_Run_allocator_Run =
    __Cr___vector_layout_98835<BenchmarkReporter_Run, allocator<BenchmarkReporter_Run>>;

pub type __vector_layout_BigO_allocator_BigO = __Cr___vector_layout_98835<u32, allocator<u32>>;

#[cfg(feature = "benchmarks")]
pub type __vector_layout_CacheInfo_allocator_CacheInfo =
    __Cr___vector_layout_98835<CPUInfo_CacheInfo, allocator<CPUInfo_CacheInfo>>;

#[cfg(feature = "benchmarks")]
pub type __vector_layout_3d6f = __Cr___vector_layout_98835<BenchmarkInstance, allocator<BenchmarkInstance>>;

#[cfg(feature = "benchmarks")]
pub type __vector_layout_BenchmarkRunner_13a6 = __Cr___vector_layout_98835<BenchmarkRunner, allocator<BenchmarkRunner>>;

#[cfg(feature = "benchmarks")]
pub type __vector_layout_Statistics_allocator_Statistics =
    __Cr___vector_layout_98835<Statistics, allocator<Statistics>>;

pub type __vector_layout_i8_ptr_allocator_i8_ptr = __Cr___vector_layout_98835<*mut i8, allocator<*mut i8>>;

pub type __vector_layout_i8_allocator_i8 = __Cr___vector_layout_98835<i8, allocator<i8>>;

pub type __vector_layout_u16_allocator_u16 = __Cr___vector_layout_98835<u16, allocator<u16>>;

#[cfg(feature = "cctest")]
pub type __vector_layout_8646 =
    __Cr___vector_layout_98835<*const RegisterThreadedTest, allocator<*const RegisterThreadedTest>>;

pub type __vector_layout_const_i8_ptr_6c5a = __Cr___vector_layout_98835<*const i8, allocator<*const i8>>;

#[cfg(feature = "v8")]
pub type __vector_layout_b715 = __Cr___vector_layout_98835<*const HeapObjectHeader, allocator<*const HeapObjectHeader>>;

#[cfg(feature = "redline")]
pub type __vector_layout_012a = __Cr___vector_layout_98835<*const ViewInfo, allocator<*const ViewInfo>>;

#[cfg(feature = "redline")]
pub type __vector_layout_8fb2 = __Cr___vector_layout_98835<*const BuiltinGlobal, allocator<*const BuiltinGlobal>>;

#[cfg(feature = "redline")]
pub type __vector_layout_180f = __Cr___vector_layout_98835<*const Component, allocator<*const Component>>;

#[cfg(feature = "redline")]
pub type __vector_layout_e31c = __Cr___vector_layout_98835<*const KnownKey, allocator<*const KnownKey>>;

#[cfg(feature = "redline")]
pub type __vector_layout_3f56 = __Cr___vector_layout_98835<*const PrivateName, allocator<*const PrivateName>>;

#[cfg(feature = "redline")]
pub type __vector_layout_71cc = __Cr___vector_layout_98835<*const Program, allocator<*const Program>>;

#[cfg(feature = "redline")]
pub type __vector_layout_cd4a = __Cr___vector_layout_98835<*const Tunable, allocator<*const Tunable>>;

#[cfg(feature = "redline")]
pub type __vector_layout_c4ba = __Cr___vector_layout_98835<*const Variable, allocator<*const Variable>>;

#[cfg(feature = "torque_base")]
pub type __vector_layout_251d = __Cr___vector_layout_98835<*const JsonObject, allocator<*const JsonObject>>;

pub type __vector_layout_const_string_ptr_a9de = __Cr___vector_layout_98835<*const string, allocator<*const string>>;

#[cfg(feature = "testing")]
pub type __vector_layout_9320 =
    __Cr___vector_layout_98835<*const MatcherDescriberInterface, allocator<*const MatcherDescriberInterface>>;

#[cfg(feature = "unittests")]
pub type __vector_layout_2a77 = __Cr___vector_layout_98835<*const TestInfo, allocator<*const TestInfo>>;

#[cfg(feature = "testing")]
pub type __vector_layout_3f63 = __Cr___vector_layout_98835<*const ExpectationBase, allocator<*const ExpectationBase>>;

#[cfg(feature = "v8")]
pub type __vector_layout_9116 = __Cr___vector_layout_98835<*const CpuProfileNode, allocator<*const CpuProfileNode>>;

#[cfg(feature = "v8")]
pub type __vector_layout_b029 =
    __Cr___vector_layout_98835<*const TemplateHashMapEntry_d008, allocator<*const TemplateHashMapEntry_d008>>;

#[cfg(feature = "unittests")]
pub type __vector_layout_be66 =
    __Cr___vector_layout_98835<*const SnapshotSourceScopeData, allocator<*const SnapshotSourceScopeData>>;

#[cfg(feature = "unittests")]
pub type __vector_layout_b8c8 = __Cr___vector_layout_98835<*const HeapGraphEdge, allocator<*const HeapGraphEdge>>;

#[cfg(feature = "v8")]
pub type __vector_layout_0532 = __Cr___vector_layout_98835<*const ProfileNode, allocator<*const ProfileNode>>;

#[cfg(feature = "v8")]
pub type __vector_layout_eddb =
    __Cr___vector_layout_98835<*const CompilationDependency, allocator<*const CompilationDependency>>;

#[cfg(feature = "unittests")]
pub type __vector_layout_689e = __Cr___vector_layout_98835<*const Operator, allocator<*const Operator>>;

#[cfg(feature = "v8")]
pub type __vector_layout_2190 = __Cr___vector_layout_98835<*const NodeBase, allocator<*const NodeBase>>;

#[cfg(feature = "v8")]
pub type __vector_layout_9b44 = __Cr___vector_layout_98835<*const VirtualObject, allocator<*const VirtualObject>>;

#[cfg(feature = "torque_base")]
pub type __vector_layout_952e = __Cr___vector_layout_98835<*const AggregateType, allocator<*const AggregateType>>;

#[cfg(feature = "torque_base")]
pub type __vector_layout_56dd =
    __Cr___vector_layout_98835<*const BuiltinPointerType, allocator<*const BuiltinPointerType>>;

#[cfg(feature = "torque_base")]
pub type __vector_layout_bd6f = __Cr___vector_layout_98835<*const ClassType, allocator<*const ClassType>>;

#[cfg(feature = "torque_base")]
pub type __vector_layout_808d = __Cr___vector_layout_98835<*const ExternMacro, allocator<*const ExternMacro>>;

#[cfg(feature = "torque_base")]
pub type __vector_layout_const_Item_ptr_b7bd = __Cr___vector_layout_98835<*const Item, allocator<*const Item>>;

#[cfg(feature = "torque_base")]
pub type __vector_layout_const_Type_ptr_081d = __Cr___vector_layout_98835<*const Type, allocator<*const Type>>;

#[cfg(feature = "unittests")]
pub type __vector_layout_a890 = __Cr___vector_layout_98835<*const SubType, allocator<*const SubType>>;

pub type __vector_layout_const_void_ptr_6d95 =
    __Cr___vector_layout_98835<*const rt::c_void, allocator<*const rt::c_void>>;

#[cfg(feature = "v8")]
pub type __vector_layout_CustomSpaceIndex_af8f =
    __Cr___vector_layout_98835<CustomSpaceIndex, allocator<CustomSpaceIndex>>;

#[cfg(feature = "v8")]
pub type __vector_layout_ObjectStatsEntry_58e6 =
    __Cr___vector_layout_98835<HeapStatistics_ObjectStatsEntry, allocator<HeapStatistics_ObjectStatsEntry>>;

#[cfg(feature = "v8")]
pub type __vector_layout_PageStatistics_4102 =
    __Cr___vector_layout_98835<HeapStatistics_PageStatistics, allocator<HeapStatistics_PageStatistics>>;

#[cfg(feature = "v8")]
pub type __vector_layout_SpaceStatistics_cb4d =
    __Cr___vector_layout_98835<HeapStatistics_SpaceStatistics, allocator<HeapStatistics_SpaceStatistics>>;

#[cfg(feature = "unittests")]
pub type __Cr___vector_layout_Block_allocator_Block_d7422 = __Cr___vector_layout_98835<Block, allocator<Block>>;

#[cfg(feature = "v8")]
pub type __vector_layout_SweepingState_6bb8 = __Cr___vector_layout_98835<SweepingState, allocator<SweepingState>>;

#[cfg(feature = "v8")]
pub type __vector_layout_SweptPageState_5d72 =
    __Cr___vector_layout_98835<SweepingState_SweptPageState, allocator<SweepingState_SweptPageState>>;

#[cfg(feature = "unittests")]
pub type __Cr___vector_layout_Allocation_allocator_Allocation_eb3d0 =
    __Cr___vector_layout_98835<TestAllocationSampler_Allocation, allocator<TestAllocationSampler_Allocation>>;

#[cfg(feature = "v8")]
pub type __vector_layout_BasePage_ptr_b435 = __Cr___vector_layout_98835<*mut BasePage, allocator<*mut BasePage>>;

#[cfg(feature = "unittests")]
pub type __vector_layout_ec0e =
    __Cr___vector_layout_98835<BasicCrossThreadPersistent<GCed, StrongCrossThreadPersistentPolicy>, allocator_375c>;

#[cfg(feature = "unittests")]
pub type __vector_layout_b12d =
    __Cr___vector_layout_98835<BasicCrossThreadPersistent<GCed, WeakCrossThreadPersistentPolicy>, allocator_3db1>;

#[cfg(feature = "unittests")]
pub type __vector_layout_bbaa =
    __Cr___vector_layout_98835<BasicMember_const_GCed_a77d, allocator<BasicMember_const_GCed_a77d>>;

#[cfg(feature = "unittests")]
pub type __vector_layout_5ac8 =
    __Cr___vector_layout_98835<BasicPersistent<GCed, StrongPersistentPolicy>, allocator_ce71>;

#[cfg(feature = "unittests")]
pub type __vector_layout_5516 = __Cr___vector_layout_98835<BasicPersistent<GCed, WeakPersistentPolicy>, allocator_75ea>;

#[cfg(feature = "unittests")]
pub type __vector_layout_efc6 =
    __Cr___vector_layout_98835<BasicPersistent_GCed_131072_161b, allocator<BasicPersistent_GCed_131072_161b>>;

#[cfg(feature = "unittests")]
pub type __Cr___vector_layout_f97a_4f97a = __Cr___vector_layout_98835<
    BasicPersistent_GCed_240_StrongPersistentPolicy,
    allocator<BasicPersistent_GCed_240_StrongPersistentPolicy>,
>;

#[cfg(feature = "unittests")]
pub type __vector_layout_9532 = __Cr___vector_layout_98835<
    BasicPersistent_GCed_8_StrongPersistentPolicy,
    allocator<BasicPersistent_GCed_8_StrongPersistentPolicy>,
>;

#[cfg(feature = "unittests")]
pub type __vector_layout_4efa =
    __Cr___vector_layout_98835<BasicPersistent<EphemeronKey, StrongPersistentPolicy>, allocator_77ff>;

#[cfg(feature = "v8")]
pub type __vector_layout_9db3 =
    __Cr___vector_layout_98835<BasicPersistent<MicrotaskQueue, WeakPersistentPolicy>, allocator_1ee2>;

#[cfg(feature = "v8")]
pub type __Cr___vector_layout_Block_allocator_Block_055a9 =
    __Cr___vector_layout_98835<FreeList_Block, allocator<FreeList_Block>>;

#[cfg(feature = "v8")]
pub type __vector_layout_HeapBase_ptr_3bf1 = __Cr___vector_layout_98835<*mut HeapBase, allocator<*mut HeapBase>>;

#[cfg(feature = "unittests")]
pub type __vector_layout_3bdb = __Cr___vector_layout_98835<*mut HeapObjectHeader, allocator<*mut HeapObjectHeader>>;

#[cfg(feature = "v8")]
pub type __vector_layout_MoveListener_ptr_f2c1 =
    __Cr___vector_layout_98835<*mut MoveListener, allocator<*mut MoveListener>>;

#[cfg(feature = "v8")]
pub type __vector_layout_NormalPage_ptr_903e = __Cr___vector_layout_98835<*mut NormalPage, allocator<*mut NormalPage>>;

#[cfg(feature = "v8")]
pub type __vector_layout_c813 = __Cr___vector_layout_98835<*mut NormalPageSpace, allocator<*mut NormalPageSpace>>;

#[cfg(feature = "v8")]
pub type __vector_layout_b634 = __Cr___vector_layout_98835<*mut PageMemoryRegion, allocator<*mut PageMemoryRegion>>;

#[cfg(feature = "v8")]
pub type __vector_layout_PreFinalizer_c1bc = __Cr___vector_layout_98835<PreFinalizer, allocator<PreFinalizer>>;

#[cfg(feature = "v8")]
pub type __vector_layout_712d = __Cr___vector_layout_98835<
    *mut StatsCollector_AllocationObserver,
    allocator<*mut StatsCollector_AllocationObserver>,
>;

#[cfg(feature = "v8")]
pub type __vector_layout_e818 = __Cr___vector_layout_98835<
    *mut Sweeper_SweepingOnMutatorThreadObserver,
    allocator<*mut Sweeper_SweepingOnMutatorThreadObserver>,
>;

pub type __vector_layout_f64_allocator_f64 = __Cr___vector_layout_98835<f64, allocator<f64>>;

pub type __vector_layout_f32_allocator_f32 = __Cr___vector_layout_98835<f32, allocator<f32>>;

#[cfg(feature = "unittests")]
pub type __vector_layout_CopyableAny_ef50 = __Cr___vector_layout_98835<CopyableAny, allocator<CopyableAny>>;

#[cfg(feature = "unittests")]
pub type __vector_layout_6c29 = __Cr___vector_layout_98835<DictionaryEntry<string>, allocator<DictionaryEntry<string>>>;

#[cfg(feature = "unittests")]
pub type __vector_layout_ff65 =
    __Cr___vector_layout_98835<DictionaryEntry<vector_i32>, allocator<DictionaryEntry<vector_i32>>>;

#[cfg(feature = "unittests")]
pub type __vector_layout_7250 =
    __Cr___vector_layout_98835<DictionaryEntry<vector_JsType>, allocator<DictionaryEntry<vector_JsType>>>;

#[cfg(feature = "unittests")]
pub type __vector_layout_2954 =
    __Cr___vector_layout_98835<DictionaryEntry<vector_u16>, allocator<DictionaryEntry<vector_u16>>>;

pub type __vector_layout_0051 = __Cr___vector_layout_98835<usize, allocator<usize>>;

#[cfg(feature = "unittests")]
pub type __vector_layout_FilePathAndData_c6a3 = __Cr___vector_layout_98835<FilePathAndData, allocator<FilePathAndData>>;

#[cfg(feature = "unittests")]
pub type __vector_layout_Input_allocator_Input =
    __Cr___vector_layout_98835<FuzzTestFuzzerImpl_Input, allocator<FuzzTestFuzzerImpl_Input>>;

#[cfg(feature = "unittests")]
pub type __Cr___vector_layout_Edge_allocator_Edge_a0a95 =
    __Cr___vector_layout_98835<RegexpDFA_Edge, allocator<RegexpDFA_Edge>>;

#[cfg(feature = "unittests")]
pub type __vector_layout_State_allocator_State =
    __Cr___vector_layout_98835<RegexpDFA_State, allocator<RegexpDFA_State>>;

#[cfg(feature = "unittests")]
pub type __vector_layout_StateTransition_41f1 =
    __Cr___vector_layout_98835<RegexpDFA_State_StateTransition, allocator<RegexpDFA_State_StateTransition>>;

#[cfg(feature = "unittests")]
pub type __vector_layout_ASTNode_ptr_62f9 = __Cr___vector_layout_98835<*mut ASTNode, allocator<*mut ASTNode>>;

#[cfg(feature = "unittests")]
pub type __vector_layout_ASTNode_allocator_ASTNode = __Cr___vector_layout_98835<ASTNode, allocator<ASTNode>>;

#[cfg(feature = "unittests")]
pub type __vector_layout_IRObject_allocator_IRObject = __Cr___vector_layout_98835<IRObject, allocator<IRObject>>;

#[cfg(feature = "v8")]
pub type __vector_layout_Local_allocator_Local =
    __Cr___vector_layout_98835<Worklist_Local<Tagged_HeapObject, 64>, allocator_Local>;

pub type __vector_layout_Locale_allocator_Locale = __Cr___vector_layout_98835<Locale, allocator<Locale>>;

#[cfg(feature = "v8")]
pub type __vector_layout_MeasureUnit_399a = __Cr___vector_layout_98835<MeasureUnit, allocator<MeasureUnit>>;

pub type __vector_layout_UnicodeString_02e3 = __Cr___vector_layout_98835<UnicodeString, allocator<UnicodeString>>;

pub type __vector_layout_i32_allocator_i32 = __Cr___vector_layout_98835<i32, allocator<i32>>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___vector_layout_a0653<_Tp, _Allocator> {
    pub __begin_: *mut _Tp,
    pub __size_: usize,
    pub __capacity_: usize,
    pub __alloc_: _Allocator,
}

#[cfg(feature = "unittests")]
pub type __vector_layout_i32_RecyclingZoneAllocator_i32 = __Cr___vector_layout_a0653<i32, RecyclingZoneAllocator<i32>>;

#[cfg(feature = "unittests")]
pub type __vector_layout_i32_ZoneIntAllocator = __Cr___vector_layout_a0653<i32, ZoneAllocator<i32>>;

pub type __vector_layout_isize_allocator_isize = __Cr___vector_layout_98835<isize, allocator<isize>>;

#[cfg(feature = "shell")]
pub type __vector_layout_QuarantineSlot_b253 = __Cr___vector_layout_98835<
    SchedulerLoopQuarantineBranch_QuarantineSlot<0>,
    InternalAllocator<SchedulerLoopQuarantineBranch_QuarantineSlot<0>>,
>;

#[cfg(feature = "shell")]
pub type __vector_layout_QuarantineSlot_9a10 = __Cr___vector_layout_98835<
    SchedulerLoopQuarantineBranch_QuarantineSlot<1>,
    InternalAllocator<SchedulerLoopQuarantineBranch_QuarantineSlot<1>>,
>;

#[cfg(feature = "unittests")]
pub type __vector_layout_Frame_allocator_Frame = __Cr___vector_layout_98835<Frame, allocator<Frame>>;

#[cfg(feature = "unittests")]
pub type __vector_layout_Prefilter_ptr_b4a0 = __Cr___vector_layout_98835<*mut Prefilter, allocator<*mut Prefilter>>;

#[cfg(feature = "unittests")]
pub type __Cr___vector_layout_Entry_allocator_Entry_b2dff =
    __Cr___vector_layout_98835<PrefilterTree_Entry, allocator<PrefilterTree_Entry>>;

#[cfg(feature = "unittests")]
pub type __vector_layout_Inst_allocator_Inst = __Cr___vector_layout_98835<Prog_Inst, allocator<Prog_Inst>>;

#[cfg(feature = "unittests")]
pub type __vector_layout_RE2_ptr_allocator_RE2_ptr = __Cr___vector_layout_98835<*mut RE2, allocator<*mut RE2>>;

#[cfg(feature = "unittests")]
pub type __vector_layout_Regexp_ptr_allocator_Regexp_ptr =
    __Cr___vector_layout_98835<*mut Regexp, allocator<*mut Regexp>>;

#[cfg(feature = "unittests")]
pub type __vector_layout_RuneRange_allocator_RuneRange = __Cr___vector_layout_98835<RuneRange, allocator<RuneRange>>;

#[cfg(feature = "unittests")]
pub type __vector_layout_Splice_allocator_Splice = __Cr___vector_layout_98835<Splice, allocator<Splice>>;

#[cfg(feature = "redline")]
pub type __Cr___vector_layout_Slot_allocator_Slot_6966e =
    __Cr___vector_layout_98835<ExpressionSimplifier_Slot, allocator<ExpressionSimplifier_Slot>>;

#[cfg(feature = "redline")]
pub type __vector_layout_1049 = __Cr___vector_layout_98835<*mut FakeComponent, allocator<*mut FakeComponent>>;

#[cfg(feature = "redline")]
pub type __vector_layout_FileResult_allocator_FileResult =
    __Cr___vector_layout_98835<FileResult, allocator<FileResult>>;

#[cfg(feature = "redline")]
pub type __vector_layout_Hit_allocator_Hit = __Cr___vector_layout_98835<Hit, allocator<Hit>>;

#[cfg(feature = "redline")]
pub type __vector_layout_HostObject_allocator_HostObject =
    __Cr___vector_layout_98835<HostObject, allocator<HostObject>>;

#[cfg(feature = "redline")]
pub type __vector_layout_Param_allocator_Param = __Cr___vector_layout_98835<Param, allocator<Param>>;

#[cfg(feature = "redline")]
pub type __Cr___vector_layout_Entry_allocator_Entry_d0e91 =
    __Cr___vector_layout_98835<RarityState_Entry, allocator<RarityState_Entry>>;

#[cfg(feature = "redline")]
pub type __vector_layout_Rule_allocator_Rule = __Cr___vector_layout_98835<Rule, allocator<Rule>>;

#[cfg(feature = "redline")]
pub type __vector_layout_ViewInfo_allocator_ViewInfo = __Cr___vector_layout_98835<ViewInfo, allocator<ViewInfo>>;

#[cfg(feature = "redline")]
pub type __vector_layout_Global_allocator_Global =
    __Cr___vector_layout_98835<WasmBuilder_Global, allocator<WasmBuilder_Global>>;

#[cfg(feature = "redline")]
pub type __vector_layout_6a1d = __Cr___vector_layout_98835<AmplifyStrategyInfo, allocator<AmplifyStrategyInfo>>;

#[cfg(feature = "redline")]
pub type __vector_layout_ApiGenerator_6f78 = __Cr___vector_layout_98835<ApiGenerator, allocator<ApiGenerator>>;

#[cfg(feature = "redline")]
pub type __vector_layout_ArgSpec_allocator_ArgSpec = __Cr___vector_layout_98835<ArgSpec, allocator<ArgSpec>>;

#[cfg(feature = "redline")]
pub type __vector_layout_MemberSlot_allocator_MemberSlot =
    __Cr___vector_layout_98835<Builder_MemberSlot, allocator<Builder_MemberSlot>>;

#[cfg(feature = "redline")]
pub type __Cr___vector_layout_Slot_allocator_Slot_03589 =
    __Cr___vector_layout_98835<Builder_Slot, allocator<Builder_Slot>>;

#[cfg(feature = "redline")]
pub type __vector_layout_BuiltinFunction_9335 = __Cr___vector_layout_98835<BuiltinFunction, allocator<BuiltinFunction>>;

#[cfg(feature = "redline")]
pub type __vector_layout_BuiltinGlobal_9739 = __Cr___vector_layout_98835<BuiltinGlobal, allocator<BuiltinGlobal>>;

#[cfg(feature = "redline")]
pub type __vector_layout_BuiltinType_e2de = __Cr___vector_layout_98835<BuiltinType, allocator<BuiltinType>>;

#[cfg(feature = "redline")]
pub type __vector_layout_Member_allocator_Member =
    __Cr___vector_layout_98835<ClassMemberPlan_Member, allocator<ClassMemberPlan_Member>>;

#[cfg(feature = "redline")]
pub type __vector_layout_Region_allocator_Region =
    __Cr___vector_layout_98835<CoverageMap_Region, allocator<CoverageMap_Region>>;

#[cfg(feature = "redline")]
pub type __vector_layout_WatchRun_allocator_WatchRun =
    __Cr___vector_layout_98835<CoverageMap_WatchRun, allocator<CoverageMap_WatchRun>>;

#[cfg(feature = "redline")]
pub type __vector_layout_DiscoveredApi_aced = __Cr___vector_layout_98835<DiscoveredApi, allocator<DiscoveredApi>>;

#[cfg(feature = "redline")]
pub type __vector_layout_DiscoveredMember_52f7 =
    __Cr___vector_layout_98835<DiscoveredMember, allocator<DiscoveredMember>>;

#[cfg(feature = "redline")]
pub type __vector_layout_EnumList_allocator_EnumList = __Cr___vector_layout_98835<EnumList, allocator<EnumList>>;

#[cfg(feature = "redline")]
pub type __vector_layout_ac5f =
    __Cr___vector_layout_98835<Environment_DiscoveredSignatureEntry, allocator<Environment_DiscoveredSignatureEntry>>;

#[cfg(feature = "redline")]
pub type __vector_layout_ExploreArg_allocator_ExploreArg =
    __Cr___vector_layout_98835<ExploreArg, allocator<ExploreArg>>;

#[cfg(feature = "redline")]
pub type __vector_layout_ExploreProbe_8cef = __Cr___vector_layout_98835<ExploreProbe, allocator<ExploreProbe>>;

#[cfg(feature = "redline")]
pub type __vector_layout_TargetFlagEntry_5bc5 =
    __Cr___vector_layout_98835<Fuzzer_TargetFlagEntry, allocator<Fuzzer_TargetFlagEntry>>;

#[cfg(feature = "redline")]
pub type __vector_layout_GenContext_allocator_GenContext =
    __Cr___vector_layout_98835<GenContext, allocator<GenContext>>;

#[cfg(feature = "redline")]
pub type __vector_layout_Generator_ptr_9aaf = __Cr___vector_layout_98835<*mut Generator, allocator<*mut Generator>>;

pub type __vector_layout_JsType_allocator_JsType = __Cr___vector_layout_98835<u8, allocator<u8>>;

#[cfg(feature = "redline")]
pub type __Cr___vector_layout_JsonValue_allocator_JsonValue_2dbfa =
    __Cr___vector_layout_98835<JsonValue, allocator<JsonValue>>;

#[cfg(feature = "redline")]
pub type __vector_layout_KnownKey_allocator_KnownKey = __Cr___vector_layout_98835<KnownKey, allocator<KnownKey>>;

#[cfg(feature = "redline")]
pub type __vector_layout_Mutator_ptr_3fe1 = __Cr___vector_layout_98835<*mut Mutator, allocator<*mut Mutator>>;

#[cfg(feature = "redline")]
pub type __vector_layout_NativeFunction_a7d1 = __Cr___vector_layout_98835<NativeFunction, allocator<NativeFunction>>;

#[cfg(feature = "redline")]
pub type __vector_layout_OptionKey_allocator_OptionKey = __Cr___vector_layout_98835<OptionKey, allocator<OptionKey>>;

#[cfg(feature = "redline")]
pub type __vector_layout_OptionsBag_allocator_OptionsBag =
    __Cr___vector_layout_98835<OptionsBag, allocator<OptionsBag>>;

#[cfg(feature = "redline")]
pub type __vector_layout_ParamSpec_allocator_ParamSpec = __Cr___vector_layout_98835<ParamSpec, allocator<ParamSpec>>;

#[cfg(feature = "redline")]
pub type __vector_layout_PrivateName_32e1 = __Cr___vector_layout_98835<PrivateName, allocator<PrivateName>>;

#[cfg(feature = "redline")]
pub type __vector_layout_Reducer_ptr_5e4c = __Cr___vector_layout_98835<*mut Reducer, allocator<*mut Reducer>>;

#[cfg(feature = "redline")]
pub type __vector_layout_ShapesGenerator_5727 = __Cr___vector_layout_98835<ShapesGenerator, allocator<ShapesGenerator>>;

#[cfg(feature = "redline")]
pub type __vector_layout_Tunable_ptr_5f25 = __Cr___vector_layout_98835<*mut Tunable, allocator<*mut Tunable>>;

#[cfg(feature = "redline")]
pub type __vector_layout_Variable_allocator_Variable = __Cr___vector_layout_98835<Variable, allocator<Variable>>;

#[cfg(feature = "redline")]
pub type __vector_layout_WasmSignature_46ea = __Cr___vector_layout_98835<WasmSignature, allocator<WasmSignature>>;

#[cfg(feature = "redline")]
pub type __vector_layout_Destructor_allocator_Destructor =
    __Cr___vector_layout_98835<Arena_Destructor, allocator<Arena_Destructor>>;

#[cfg(feature = "redline")]
pub type __Cr___vector_layout_Segment_allocator_Segment_ee0cd =
    __Cr___vector_layout_98835<Arena_Segment, allocator<Arena_Segment>>;

#[cfg(feature = "redline")]
pub type __vector_layout_Binding_ptr_c1ff = __Cr___vector_layout_98835<*mut Binding, allocator<*mut Binding>>;

#[cfg(feature = "redline")]
pub type __vector_layout_Expression_ptr_59df = __Cr___vector_layout_98835<*mut Expression, allocator<*mut Expression>>;

#[cfg(feature = "redline")]
pub type __vector_layout_Identifier_ptr_6396 = __Cr___vector_layout_98835<*mut Identifier, allocator<*mut Identifier>>;

#[cfg(feature = "redline")]
pub type __Cr___vector_layout_Node_ptr_allocator_Node_ptr_e86bb =
    __Cr___vector_layout_98835<*mut Node, allocator<*mut Node>>;

#[cfg(feature = "redline")]
pub type __vector_layout_NodeSpan_allocator_NodeSpan = __Cr___vector_layout_98835<NodeSpan, allocator<NodeSpan>>;

#[cfg(feature = "redline")]
pub type __vector_layout_FunctionState_da08 =
    __Cr___vector_layout_98835<Parser_FunctionState, allocator<Parser_FunctionState>>;

#[cfg(feature = "redline")]
pub type __Cr___vector_layout_Scope_ptr_allocator_Scope_ptr_abb37 =
    __Cr___vector_layout_98835<*mut Scope, allocator<*mut Scope>>;

#[cfg(feature = "redline")]
pub type __vector_layout_AnnexBFunction_8f8b =
    __Cr___vector_layout_98835<ScopeBuilder_AnnexBFunction, allocator<ScopeBuilder_AnnexBFunction>>;

#[cfg(feature = "redline")]
pub type __vector_layout_PendingReference_57c8 =
    __Cr___vector_layout_98835<ScopeBuilder_PendingReference, allocator<ScopeBuilder_PendingReference>>;

#[cfg(feature = "redline")]
pub type __vector_layout_Statement_ptr_9d74 = __Cr___vector_layout_98835<*mut Statement, allocator<*mut Statement>>;

#[cfg(feature = "redline")]
pub type __vector_layout_SwitchCase_ptr_df8a = __Cr___vector_layout_98835<*mut SwitchCase, allocator<*mut SwitchCase>>;

#[cfg(feature = "redline")]
pub type __vector_layout_8427 = __Cr___vector_layout_98835<*mut TemplateElement, allocator<*mut TemplateElement>>;

#[cfg(feature = "redline")]
pub type __vector_layout_5062 = __Cr___vector_layout_98835<*mut VariableDeclarator, allocator<*mut VariableDeclarator>>;

pub type __vector_layout_i16_allocator_i16 = __Cr___vector_layout_98835<i16, allocator<i16>>;

#[cfg(feature = "v8")]
pub type __vector_layout_1438 = __Cr___vector_layout_98835<
    __map_const_iterator<__tree_const_iterator_19bc>,
    allocator<__map_const_iterator<__tree_const_iterator_19bc>>,
>;

#[cfg(feature = "v8")]
pub type __vector_layout_2dab = __Cr___vector_layout_98835<
    __map_const_iterator<__tree_const_iterator_d5e7>,
    allocator<__map_const_iterator<__tree_const_iterator_d5e7>>,
>;

#[cfg(feature = "shell")]
pub type __vector_layout_77d9 =
    __Cr___vector_layout_98835<__map_iterator<__tree_iterator_c53f>, allocator<__map_iterator<__tree_iterator_c53f>>>;

#[cfg(feature = "v8")]
pub type __vector_layout___state_i8_allocator___state_i8 =
    __Cr___vector_layout_98835<__state_i8, allocator<__state_i8>>;

pub type __vector_layout_array_f64_8_5439 = __Cr___vector_layout_98835<__Cr_array_b7f31<f64, 8>, allocator_array_f64_8>;

pub type __vector_layout_array_f32_16_998c =
    __Cr___vector_layout_98835<__Cr_array_b7f31<f32, 16>, allocator_array_f32_16>;

pub type __vector_layout_array_f32_8_1dbd = __Cr___vector_layout_98835<__Cr_array_b7f31<f32, 8>, allocator_array_f32_8>;

pub type __vector_layout_array_i32_4_30f4 = __Cr___vector_layout_98835<__Cr_array_b7f31<i32, 4>, allocator_array_i32_4>;

pub type __vector_layout_array_i16_16_eadc =
    __Cr___vector_layout_98835<__Cr_array_b7f31<i16, 16>, allocator_array_i16_16>;

pub type __vector_layout_array_i8_16_c74b = __Cr___vector_layout_98835<__Cr_array_b7f31<i8, 16>, allocator_array_i8_16>;

pub type __vector_layout_array_i8_32_48bf = __Cr___vector_layout_98835<__Cr_array_b7f31<i8, 32>, allocator_array_i8_32>;

pub type __vector_layout_array_u8_16_d3ce = __Cr___vector_layout_98835<__Cr_array_b7f31<u8, 16>, allocator_array_u8_16>;

pub type __vector_layout_array_u8_32_653a = __Cr___vector_layout_98835<__Cr_array_b7f31<u8, 32>, allocator_array_u8_32>;

pub type __vector_layout_array_usize_12_d49d =
    __Cr___vector_layout_98835<__Cr_array_b7f31<usize, 12>, allocator_array_usize_12>;

pub type __vector_layout_array_usize_4_5fd2 =
    __Cr___vector_layout_98835<__Cr_array_b7f31<usize, 4>, allocator_array_usize_4>;

pub type __vector_layout_array_usize_8_7b37 =
    __Cr___vector_layout_98835<__Cr_array_b7f31<usize, 8>, allocator_array_usize_8>;

pub type __vector_layout_array_u16_16_df8f =
    __Cr___vector_layout_98835<__Cr_array_b7f31<u16, 16>, allocator_array_u16_16>;

#[cfg(feature = "unittests")]
pub type __vector_layout_array_Simd128_2_ff4b =
    __Cr___vector_layout_98835<__Cr_array_b7f31<Simd128, 2>, allocator_array_Simd128_2>;

#[cfg(feature = "unittests")]
pub type __vector_layout_array_Simd128_3_3b4a =
    __Cr___vector_layout_98835<__Cr_array_b7f31<Simd128, 3>, allocator_array_Simd128_3>;

#[cfg(feature = "unittests")]
pub type __vector_layout_array_Simd128_4_2133 =
    __Cr___vector_layout_98835<__Cr_array_b7f31<Simd128, 4>, allocator_array_Simd128_4>;

#[cfg(feature = "v8")]
pub type __vector_layout_csub_match_allocator_csub_match =
    __Cr___vector_layout_98835<sub_match<*const i8>, allocator<sub_match<*const i8>>>;

#[cfg(feature = "testing")]
pub type __vector_layout_path_allocator_path = __Cr___vector_layout_98835<path, allocator<path>>;

#[cfg(feature = "unittests")]
pub type __vector_layout_list_CopyableAny_fc8e =
    __Cr___vector_layout_98835<list_CopyableAny, allocator<list_CopyableAny>>;

pub type __vector_layout_f549 =
    __Cr___vector_layout_98835<list_ElementOfImplCorpusType, allocator<list_ElementOfImplCorpusType>>;

pub type __vector_layout_list_i32_allocator_list_i32 = __Cr___vector_layout_98835<list_i32, allocator<list_i32>>;

pub type __vector_layout_list_tuple_i8_eea1 = __Cr___vector_layout_98835<list_tuple_i8, allocator<list_tuple_i8>>;

#[cfg(feature = "unittests")]
pub type __vector_layout_05e7 = __Cr___vector_layout_98835<list_db77, allocator<list_db77>>;

#[cfg(feature = "unittests")]
pub type __vector_layout_5281 =
    __Cr___vector_layout_98835<list_tuple_ElementOfImplCorpusType_u8, allocator<list_tuple_ElementOfImplCorpusType_u8>>;

#[cfg(feature = "unittests")]
pub type __vector_layout_d141 = __Cr___vector_layout_98835<list_6dd3, allocator<list_6dd3>>;

#[cfg(feature = "unittests")]
pub type __vector_layout_0fc1 =
    __Cr___vector_layout_98835<list_tuple_string_CopyableAny, allocator<list_tuple_string_CopyableAny>>;

#[cfg(feature = "unittests")]
pub type __vector_layout_013e = __Cr___vector_layout_98835<list_ff33, allocator<list_ff33>>;

#[cfg(feature = "unittests")]
pub type __vector_layout_9ec7 = __Cr___vector_layout_98835<list_98dd, allocator<list_98dd>>;

#[cfg(feature = "unittests")]
pub type __vector_layout_05a5 = __Cr___vector_layout_98835<list_c7b7, allocator<list_c7b7>>;

#[cfg(feature = "unittests")]
pub type __vector_layout_5c76 = __Cr___vector_layout_98835<list_c801, allocator<list_c801>>;

#[cfg(feature = "unittests")]
pub type __vector_layout_8983 =
    __Cr___vector_layout_98835<list_tuple_u8_ElementOfImplCorpusType, allocator<list_tuple_u8_ElementOfImplCorpusType>>;

#[cfg(feature = "unittests")]
pub type __vector_layout_d879 = __Cr___vector_layout_98835<list_24c3, allocator<list_24c3>>;

pub type __vector_layout_map_i32_i32_2a6f = __Cr___vector_layout_98835<map_i32_i32, allocator<map_i32_i32>>;

#[cfg(feature = "unittests")]
pub type __vector_layout_map_string_Value_36c4 =
    __Cr___vector_layout_98835<map_string_Value, allocator<map_string_Value>>;

#[cfg(feature = "torque_base")]
pub type __vector_layout_af7d =
    __Cr___vector_layout_98835<__Cr_optional_15d95<*const Type>, allocator<__Cr_optional_15d95<*const Type>>>;

#[cfg(feature = "unittests")]
pub type __vector_layout_optional_ASTNode_bbc6 = __Cr___vector_layout_98835<
    __Cr_optional_695cf<ASTNode, __optional_move_base_ASTNode_0>,
    allocator<__Cr_optional_695cf<ASTNode, __optional_move_base_ASTNode_0>>,
>;

pub type __vector_layout_optional_i32_0a83 =
    __Cr___vector_layout_98835<__Cr_optional_15d95<i32>, allocator<__Cr_optional_15d95<i32>>>;

pub type __vector_layout_pair_i8_i8_allocator_pair_i8_i8 =
    __Cr___vector_layout_98835<pair<i8, i8>, allocator_pair_i8_i8>;

pub type __vector_layout_166c =
    __Cr___vector_layout_98835<pair<*const i8, *const i8>, allocator_pair_const_i8_ptr_const_i8_ptr>;

pub type __vector_layout_f3cc = __Cr___vector_layout_98835<pair<*const i8, i32>, allocator_pair_const_i8_ptr_i32>;

#[cfg(feature = "redline")]
pub type __vector_layout_d818 =
    __Cr___vector_layout_98835<pair<*const BuiltinGlobal, *const BuiltinFunction>, allocator_ab0e>;

pub type __vector_layout_be4e = __Cr___vector_layout_98835<pair<u32, i32>, allocator_pair_const_UseCounterFeature_i32>;

pub type __vector_layout_f496 = __Cr___vector_layout_98835<pair<*const rt::c_void, *const rt::c_void>, allocator_1e21>;

#[cfg(feature = "unittests")]
pub type __vector_layout_c105 =
    __Cr___vector_layout_98835<pair<*mut HeapObjectHeader, bool>, allocator_pair_HeapObjectHeader_ptr_bool>;

pub type __vector_layout_pair_f64_usize_ad51 = __Cr___vector_layout_98835<pair<f64, usize>, allocator_pair_f64_usize>;

pub type __vector_layout_pair_i32_i32_a9c3 = __Cr___vector_layout_98835<pair<i32, i32>, allocator_pair_const_i32_i32>;

pub type __vector_layout_pair_i32_usize_3b2a = __Cr___vector_layout_98835<pair<i32, usize>, allocator_pair_i32_usize>;

#[cfg(feature = "v8")]
pub type __vector_layout_6a25 = __Cr___vector_layout_98835<pair<i32, *mut Label>, allocator_pair_i32_Label_ptr>;

#[cfg(feature = "v8")]
pub type __vector_layout_f02c = __Cr___vector_layout_98835<pair<i32, *mut ValueNode>, allocator_pair_i32_ValueNode_ptr>;

#[cfg(feature = "v8")]
pub type __vector_layout_6b70 = __Cr___vector_layout_98835<pair<i32, String16>, allocator_pair_i32_String16>;

pub type __vector_layout_pair_isize_isize_8c42 =
    __Cr___vector_layout_98835<pair<isize, isize>, allocator_pair_isize_isize>;

#[cfg(feature = "redline")]
pub type __vector_layout_27ac =
    __Cr___vector_layout_98835<pair<Builder_Slot, *mut Statement>, allocator_pair_Slot_Statement_ptr>;

#[cfg(feature = "v8")]
pub type __vector_layout_880d = __Cr___vector_layout_98835<pair_9527, allocator<pair_9527>>;

#[cfg(feature = "v8")]
pub type __vector_layout_e24e =
    __Cr___vector_layout_98835<pair_shared_ptr_NativeModule_bool, allocator<pair_shared_ptr_NativeModule_bool>>;

pub type __vector_layout_91cb =
    __Cr___vector_layout_98835<pair_span_const_u8_span_const_u8, allocator<pair_span_const_u8_span_const_u8>>;

#[cfg(feature = "unittests")]
pub type __vector_layout_678f = __Cr___vector_layout_98835<pair_span_const_u8_9d38, allocator<pair_span_const_u8_9d38>>;

#[cfg(feature = "v8")]
pub type __vector_layout_034c = __Cr___vector_layout_98835<pair_span_const_u8_f2cd, allocator<pair_span_const_u8_f2cd>>;

pub type __vector_layout_b211 =
    __Cr___vector_layout_98835<pair_span_const_u8_member, allocator<pair_span_const_u8_member>>;

#[cfg(feature = "unittests")]
pub type __vector_layout_ab17 = __Cr___vector_layout_98835<pair<string, Value>, allocator_pair_string_Value>;

pub type __vector_layout_pair_string_f64_63a3 =
    __Cr___vector_layout_98835<pair<string, f64>, allocator_pair_string_f64>;

#[cfg(feature = "unittests")]
pub type __vector_layout_fa06 = __Cr___vector_layout_98835<pair<string, *mut Regexp>, allocator_pair_string_Regexp_ptr>;

#[cfg(feature = "redline")]
pub type __vector_layout_d615 =
    __Cr___vector_layout_98835<pair<string, JsonValue>, __Cr_allocator_pair_string_JsonValue_bb81d>;

pub type __vector_layout_3c0c = __Cr___vector_layout_98835<pair<string, string>, allocator_pair_string_string>;

pub type __vector_layout_6c69 = __Cr___vector_layout_98835<pair<string, usize>, allocator_pair_string_usize>;

#[cfg(feature = "shell")]
pub type __vector_layout_f39e =
    __Cr___vector_layout_98835<pair<string, *mut Counter>, allocator_pair_string_Counter_ptr>;

#[cfg(feature = "unittests")]
pub type __vector_layout_96e0 = __Cr___vector_layout_98835<pair_string_ByteSize, allocator<pair_string_ByteSize>>;

#[cfg(feature = "torque_base")]
pub type __vector_layout_e20e = __Cr___vector_layout_98835<
    pair<string, crate::src::torque::ls::json::JsonValue>,
    __Cr_allocator_pair_string_JsonValue_033b7,
>;

pub type __vector_layout_8c04 = __Cr___vector_layout_98835<pair_string_view_bool, allocator<pair_string_view_bool>>;

pub type __vector_layout_2400 =
    __Cr___vector_layout_98835<pair_const_string_view_i32, allocator<pair_const_string_view_i32>>;

#[cfg(feature = "redline")]
pub type __vector_layout_c168 =
    __Cr___vector_layout_98835<pair_string_view_Expression_ptr, allocator<pair_string_view_Expression_ptr>>;

pub type __vector_layout_ec89 =
    __Cr___vector_layout_98835<pair_string_view_string_view, allocator<pair_string_view_string_view>>;

pub type __vector_layout_f6aa =
    __Cr___vector_layout_98835<pair<vector_i32, vector_i32>, allocator_pair_vector_i32_vector_i32>;

#[cfg(feature = "unittests")]
pub type __vector_layout_89a4 = __Cr___vector_layout_98835<pair_3bd7, allocator<pair_3bd7>>;

pub type __vector_layout_pair_u32_f64_08a3 = __Cr___vector_layout_98835<pair<u32, f64>, allocator_pair_u32_f64>;

pub type __vector_layout_pair_u32_string_dd1e =
    __Cr___vector_layout_98835<pair<u32, string>, allocator_pair_u32_string>;

pub type __vector_layout_pair_u32_u8_a5b6 = __Cr___vector_layout_98835<pair<u32, u8>, allocator_pair_u32_u8>;

pub type __vector_layout_pair_u32_u32_a58c = __Cr___vector_layout_98835<pair<u32, u32>, allocator_pair_u32_u32>;

#[cfg(feature = "v8")]
pub type __vector_layout_391c =
    __Cr___vector_layout_98835<pair<u32, CallTargetVector>, allocator_pair_u32_CallTargetVector>;

#[cfg(feature = "v8")]
pub type __vector_layout_f6cd = __Cr___vector_layout_98835<
    __Cr_pair_u32_UnresolvedForwardRef_55b09,
    allocator<__Cr_pair_u32_UnresolvedForwardRef_55b09>,
>;

#[cfg(feature = "v8")]
pub type __vector_layout_eeb6 = __Cr___vector_layout_98835<
    __Cr_pair_u32_UnresolvedForwardRef_a616e,
    allocator<__Cr_pair_u32_UnresolvedForwardRef_a616e>,
>;

pub type __vector_layout_pair_fn_void_ptr_e213 =
    __Cr___vector_layout_98835<__Cr_pair_fn_void_ptr_0232b, allocator<__Cr_pair_fn_void_ptr_0232b>>;

pub type __vector_layout_7752 = __Cr___vector_layout_98835<pair<usize, *const i8>, allocator_pair_usize_const_i8_ptr>;

pub type __vector_layout_pair_usize_i32_cea2 =
    __Cr___vector_layout_98835<pair<usize, i32>, allocator_pair_const_usize_i32>;

pub type __vector_layout_pair_usize_u32_e359 = __Cr___vector_layout_98835<pair<usize, u32>, allocator_pair_usize_u32>;

pub type __vector_layout_pair_usize_usize_8f97 =
    __Cr___vector_layout_98835<pair<usize, usize>, allocator_pair_usize_usize>;

#[cfg(feature = "v8")]
pub type __vector_layout_414e = __Cr___vector_layout_98835<
    pair<usize, *mut crate::src::heap::normal_page::NormalPage>,
    allocator_pair_usize_NormalPage_ptr,
>;

#[cfg(feature = "v8")]
pub type __vector_layout_c4ec =
    __Cr___vector_layout_98835<pair_Global_Context_const_i8_ptr, allocator<pair_Global_Context_const_i8_ptr>>;

#[cfg(feature = "shell")]
pub type __vector_layout_fd03 =
    __Cr___vector_layout_98835<pair_Global_String__Global_Module, allocator<pair_Global_String__Global_Module>>;

#[cfg(feature = "v8")]
pub type __vector_layout_01e9 =
    __Cr___vector_layout_98835<pair_JSDispatchHandle_u16, allocator<pair_JSDispatchHandle_u16>>;

#[cfg(feature = "v8")]
pub type __vector_layout_026b =
    __Cr___vector_layout_98835<pair<*mut GlobalHandles_Node, GlobalHandles_PendingPhantomCallback>, allocator_a281>;

#[cfg(feature = "v8")]
pub type __vector_layout_a48a = __Cr___vector_layout_98835<pair_41d9, allocator<pair_41d9>>;

#[cfg(feature = "v8")]
pub type __vector_layout_aebd =
    __Cr___vector_layout_98835<pair_Handle_Object_Handle_Object, allocator<pair_Handle_Object_Handle_Object>>;

#[cfg(feature = "v8")]
pub type __vector_layout_aac8 = __Cr___vector_layout_98835<pair_a11d, allocator<pair_a11d>>;

#[cfg(feature = "v8")]
pub type __vector_layout_007f = __Cr___vector_layout_98835<pair_1640, allocator<pair_1640>>;

#[cfg(feature = "v8")]
pub type __vector_layout_edee = __Cr___vector_layout_98835<pair_Literal_ptr_f5fa, allocator<pair_Literal_ptr_f5fa>>;

#[cfg(feature = "v8")]
pub type __vector_layout_e6de = __Cr___vector_layout_98835<pair_Literal_ptr_7e99, allocator<pair_Literal_ptr_7e99>>;

#[cfg(feature = "v8")]
pub type __vector_layout_759e = __Cr___vector_layout_98835<pair<ParallelWorkItem, *mut MutablePage>, allocator_9892>;

#[cfg(feature = "v8")]
pub type __vector_layout_9897 = __Cr___vector_layout_98835<
    pair<*mut crate::src::ast::variables::Variable, *mut crate::src::ast::variables::Variable>,
    allocator_pair_Variable_ptr_Variable_ptr,
>;

#[cfg(feature = "v8")]
pub type __vector_layout_afb2 =
    __Cr___vector_layout_98835<pair<*mut VariableProxy, i32>, allocator_pair_VariableProxy_ptr_i32>;

#[cfg(feature = "unittests")]
pub type __vector_layout_04df = __Cr___vector_layout_98835<pair<LocationOperand, LocationOperand>, allocator_0420>;

#[cfg(feature = "v8")]
pub type __vector_layout_b8d3 = __Cr___vector_layout_98835<
    pair<OpIndex, crate::src::compiler::turboshaft::types::Type>,
    allocator_pair_OpIndex_Type,
>;

#[cfg(feature = "torque_base")]
pub type __vector_layout_9387 =
    __Cr___vector_layout_98835<pair<*mut GenericCallable, string>, allocator_pair_GenericCallable_ptr_string>;

#[cfg(feature = "torque_base")]
pub type __vector_layout_3114 = __Cr___vector_layout_98835<pair<SourcePosition, SourcePosition>, allocator_6962>;

#[cfg(feature = "torque_base")]
pub type __vector_layout_0be7 =
    __Cr___vector_layout_98835<pair<*mut TorqueMacro, SourceId>, allocator_pair_TorqueMacro_ptr_SourceId>;

#[cfg(feature = "testing")]
pub type __Cr___vector_layout_67a1_c67a1 =
    __Cr___vector_layout_98835<pair<WasmValue, WasmValue>, allocator_pair_WasmValue_WasmValue>;

#[cfg(feature = "v8")]
pub type __vector_layout_5424 = __Cr___vector_layout_98835<pair<String16, unique_ptr_DictionaryValue>, allocator_772a>;

#[cfg(feature = "unittests")]
pub type __vector_layout_05c6 = __Cr___vector_layout_98835<pair_fn_const_void_ptr, allocator<pair_fn_const_void_ptr>>;

#[cfg(feature = "v8")]
pub type __vector_layout_pair_fn_void_ptr_3bda =
    __Cr___vector_layout_98835<__Cr_pair_fn_void_ptr_b2c61, allocator<__Cr_pair_fn_void_ptr_b2c61>>;

#[cfg(feature = "v8")]
pub type __vector_layout_pair_fn_void_ptr_62b3 =
    __Cr___vector_layout_98835<__Cr_pair_fn_void_ptr_77475, allocator<__Cr_pair_fn_void_ptr_77475>>;

pub type __vector_layout_set_i32_allocator_set_i32 = __Cr___vector_layout_98835<set_i32, allocator<set_i32>>;

#[cfg(feature = "redline")]
pub type __vector_layout_ProgramPtr_allocator_ProgramPtr =
    __Cr___vector_layout_98835<shared_ptr<Program, *const Program>, allocator_ProgramPtr>;

#[cfg(feature = "testing")]
pub type __vector_layout_71b6 =
    __Cr___vector_layout_98835<shared_ptr<ExpectationBase, *mut ExpectationBase>, allocator_shared_ptr_ExpectationBase>;

#[cfg(feature = "unittests")]
pub type __vector_layout_faff =
    __Cr___vector_layout_98835<__Cr_shared_ptr_TestInfo_32115, allocator<__Cr_shared_ptr_TestInfo_32115>>;

#[cfg(feature = "unittests")]
pub type __vector_layout_18be =
    __Cr___vector_layout_98835<__Cr_shared_ptr_TestInfo_48e9b, allocator<__Cr_shared_ptr_TestInfo_48e9b>>;

#[cfg(feature = "unittests")]
pub type __vector_layout_8012 =
    __Cr___vector_layout_98835<__Cr_shared_ptr_TestInfo_a4087, allocator<__Cr_shared_ptr_TestInfo_a4087>>;

#[cfg(feature = "unittests")]
pub type __vector_layout_932c =
    __Cr___vector_layout_98835<__Cr_shared_ptr_TestInfo_ace03, allocator<__Cr_shared_ptr_TestInfo_ace03>>;

#[cfg(feature = "unittests")]
pub type __vector_layout_c247 =
    __Cr___vector_layout_98835<__Cr_shared_ptr_TestInfo_e1c50, allocator<__Cr_shared_ptr_TestInfo_e1c50>>;

#[cfg(feature = "unittests")]
pub type __vector_layout_11b1 =
    __Cr___vector_layout_98835<__Cr_shared_ptr_TestInfo_e090a, allocator<__Cr_shared_ptr_TestInfo_e090a>>;

#[cfg(feature = "unittests")]
pub type __vector_layout_9bf1 =
    __Cr___vector_layout_98835<__Cr_shared_ptr_TestInfo_70141, allocator<__Cr_shared_ptr_TestInfo_70141>>;

#[cfg(feature = "unittests")]
pub type __vector_layout_8678 =
    __Cr___vector_layout_98835<__Cr_shared_ptr_TestInfo_d1edd, allocator<__Cr_shared_ptr_TestInfo_d1edd>>;

#[cfg(feature = "unittests")]
pub type __vector_layout_52a1 =
    __Cr___vector_layout_98835<__Cr_shared_ptr_TestInfo_dd7a5, allocator<__Cr_shared_ptr_TestInfo_dd7a5>>;

#[cfg(feature = "unittests")]
pub type __vector_layout_a6ec =
    __Cr___vector_layout_98835<__Cr_shared_ptr_TestInfo_292c7, allocator<__Cr_shared_ptr_TestInfo_292c7>>;

#[cfg(feature = "unittests")]
pub type __vector_layout_1d68 =
    __Cr___vector_layout_98835<__Cr_shared_ptr_TestInfo_b1149, allocator<__Cr_shared_ptr_TestInfo_b1149>>;

#[cfg(feature = "unittests")]
pub type __vector_layout_8bf8 =
    __Cr___vector_layout_98835<__Cr_shared_ptr_TestInfo_58c94, allocator<__Cr_shared_ptr_TestInfo_58c94>>;

#[cfg(feature = "unittests")]
pub type __vector_layout_8205 =
    __Cr___vector_layout_98835<__Cr_shared_ptr_TestInfo_47978, allocator<__Cr_shared_ptr_TestInfo_47978>>;

#[cfg(feature = "unittests")]
pub type __vector_layout_4002 =
    __Cr___vector_layout_98835<__Cr_shared_ptr_TestInfo_a4fb9, allocator<__Cr_shared_ptr_TestInfo_a4fb9>>;

#[cfg(feature = "unittests")]
pub type __vector_layout_bd9b =
    __Cr___vector_layout_98835<__Cr_shared_ptr_TestInfo_8fbc1, allocator<__Cr_shared_ptr_TestInfo_8fbc1>>;

#[cfg(feature = "unittests")]
pub type __vector_layout_ef49 =
    __Cr___vector_layout_98835<__Cr_shared_ptr_TestInfo_acf37, allocator<__Cr_shared_ptr_TestInfo_acf37>>;

#[cfg(feature = "unittests")]
pub type __vector_layout_1a30 =
    __Cr___vector_layout_98835<__Cr_shared_ptr_TestInfo_e733f, allocator<__Cr_shared_ptr_TestInfo_e733f>>;

#[cfg(feature = "unittests")]
pub type __vector_layout_22b8 =
    __Cr___vector_layout_98835<__Cr_shared_ptr_TestInfo_906d9, allocator<__Cr_shared_ptr_TestInfo_906d9>>;

#[cfg(feature = "unittests")]
pub type __vector_layout_b008 =
    __Cr___vector_layout_98835<__Cr_shared_ptr_TestInfo_36875, allocator<__Cr_shared_ptr_TestInfo_36875>>;

#[cfg(feature = "unittests")]
pub type __vector_layout_d855 =
    __Cr___vector_layout_98835<__Cr_shared_ptr_TestInfo_ac99e, allocator<__Cr_shared_ptr_TestInfo_ac99e>>;

#[cfg(feature = "unittests")]
pub type __vector_layout_49bc =
    __Cr___vector_layout_98835<__Cr_shared_ptr_TestInfo_d00de, allocator<__Cr_shared_ptr_TestInfo_d00de>>;

#[cfg(feature = "unittests")]
pub type __vector_layout_afad =
    __Cr___vector_layout_98835<__Cr_shared_ptr_TestInfo_03b8b, allocator<__Cr_shared_ptr_TestInfo_03b8b>>;

#[cfg(feature = "unittests")]
pub type __vector_layout_5dbe =
    __Cr___vector_layout_98835<__Cr_shared_ptr_TestInfo_f29e3, allocator<__Cr_shared_ptr_TestInfo_f29e3>>;

#[cfg(feature = "unittests")]
pub type __vector_layout_8528 =
    __Cr___vector_layout_98835<__Cr_shared_ptr_TestInfo_01db1, allocator<__Cr_shared_ptr_TestInfo_01db1>>;

#[cfg(feature = "unittests")]
pub type __vector_layout_7355 =
    __Cr___vector_layout_98835<__Cr_shared_ptr_TestInfo_26190, allocator<__Cr_shared_ptr_TestInfo_26190>>;

#[cfg(feature = "unittests")]
pub type __vector_layout_adb2 =
    __Cr___vector_layout_98835<__Cr_shared_ptr_TestInfo_99cfa, allocator<__Cr_shared_ptr_TestInfo_99cfa>>;

#[cfg(feature = "unittests")]
pub type __vector_layout_3615 =
    __Cr___vector_layout_98835<__Cr_shared_ptr_TestInfo_9a36f, allocator<__Cr_shared_ptr_TestInfo_9a36f>>;

#[cfg(feature = "unittests")]
pub type __vector_layout_d738 =
    __Cr___vector_layout_98835<__Cr_shared_ptr_TestInfo_89a4d, allocator<__Cr_shared_ptr_TestInfo_89a4d>>;

#[cfg(feature = "unittests")]
pub type __vector_layout_d223 =
    __Cr___vector_layout_98835<__Cr_shared_ptr_TestInfo_22a01, allocator<__Cr_shared_ptr_TestInfo_22a01>>;

#[cfg(feature = "unittests")]
pub type __vector_layout_b696 =
    __Cr___vector_layout_98835<__Cr_shared_ptr_TestInfo_b693c, allocator<__Cr_shared_ptr_TestInfo_b693c>>;

#[cfg(feature = "unittests")]
pub type __vector_layout_76a9 =
    __Cr___vector_layout_98835<__Cr_shared_ptr_TestInfo_42626, allocator<__Cr_shared_ptr_TestInfo_42626>>;

#[cfg(feature = "unittests")]
pub type __vector_layout_fadb =
    __Cr___vector_layout_98835<__Cr_shared_ptr_TestInfo_4a05c, allocator<__Cr_shared_ptr_TestInfo_4a05c>>;

#[cfg(feature = "unittests")]
pub type __vector_layout_9a60 =
    __Cr___vector_layout_98835<__Cr_shared_ptr_TestInfo_012c5, allocator<__Cr_shared_ptr_TestInfo_012c5>>;

#[cfg(feature = "shell")]
pub type __vector_layout_a774 =
    __Cr___vector_layout_98835<shared_ptr<AsyncHooksWrap, *mut AsyncHooksWrap>, allocator_shared_ptr_AsyncHooksWrap>;

#[cfg(feature = "v8")]
pub type __vector_layout_66e9 =
    __Cr___vector_layout_98835<shared_ptr<BackingStore, *mut BackingStore>, allocator_shared_ptr_BackingStore>;

#[cfg(feature = "v8")]
pub type __vector_layout_820b = __Cr___vector_layout_98835<shared_ptr_Global_Value, allocator<shared_ptr_Global_Value>>;

#[cfg(feature = "v8")]
pub type __vector_layout_2e41 = __Cr___vector_layout_98835<
    shared_ptr<crate::src::objects::backing_store::BackingStore, *mut crate::src::objects::backing_store::BackingStore>,
    allocator<
        shared_ptr<
            crate::src::objects::backing_store::BackingStore,
            *mut crate::src::objects::backing_store::BackingStore,
        >,
    >,
>;

#[cfg(feature = "v8")]
pub type __vector_layout_b5ea =
    __Cr___vector_layout_98835<shared_ptr<NativeModule, *mut NativeModule>, allocator_shared_ptr_NativeModule>;

#[cfg(feature = "v8")]
pub type __vector_layout_2441 = __Cr___vector_layout_98835<
    shared_ptr<StreamingDecoder_SectionBuffer, *mut StreamingDecoder_SectionBuffer>,
    allocator_shared_ptr_SectionBuffer,
>;

#[cfg(feature = "v8")]
pub type __vector_layout_2b9a =
    __Cr___vector_layout_98835<shared_ptr<AsyncStackTrace, *mut AsyncStackTrace>, allocator_shared_ptr_AsyncStackTrace>;

#[cfg(feature = "v8")]
pub type __vector_layout_0592 =
    __Cr___vector_layout_98835<shared_ptr<StackFrame, *mut StackFrame>, allocator_shared_ptr_StackFrame>;

#[cfg(feature = "v8")]
pub type __vector_layout_5092 = __Cr___vector_layout_98835<
    shared_ptr<V8DebuggerScript, *mut V8DebuggerScript>,
    allocator_shared_ptr_V8DebuggerScript,
>;

pub type __vector_layout_span_const_i8_e2e4 =
    __Cr___vector_layout_98835<__Cr_span_af3c9<i8, *const i8>, allocator_span_const_i8>;

#[cfg(feature = "v8")]
pub type __vector_layout_ssub_match_allocator_ssub_match =
    __Cr___vector_layout_98835<sub_match<__wrap_iter<*const i8>>, allocator_ssub_match>;

pub type __vector_layout_string_allocator_string = __Cr___vector_layout_98835<string, allocator<string>>;

pub type __vector_layout_string_view_eb05 =
    __Cr___vector_layout_98835<basic_string_view<i8, char_traits_i8>, allocator_string_view>;

#[cfg(feature = "v8")]
pub type __vector_layout_thread_allocator_thread = __Cr___vector_layout_98835<thread, allocator<thread>>;

pub type __vector_layout_tuple_bool_allocator_tuple_bool =
    __Cr___vector_layout_98835<__Cr_tuple_39ed7<bool>, allocator<__Cr_tuple_39ed7<bool>>>;

pub type __vector_layout_tuple_i8_allocator_tuple_i8 =
    __Cr___vector_layout_98835<__Cr_tuple_39ed7<i8>, allocator<__Cr_tuple_39ed7<i8>>>;

#[cfg(feature = "unittests")]
pub type __vector_layout_b9ba = __Cr___vector_layout_98835<tuple_const_i8_ptr_i32, allocator<tuple_const_i8_ptr_i32>>;

#[cfg(feature = "v8")]
pub type __vector_layout_d451 = __Cr___vector_layout_98835<tuple_const_i8_ptr_601b, allocator<tuple_const_i8_ptr_601b>>;

#[cfg(feature = "v8")]
pub type __vector_layout_cfb4 = __Cr___vector_layout_98835<tuple_const_i8_ptr_0dbc, allocator<tuple_const_i8_ptr_0dbc>>;

pub type __vector_layout_tuple_f64_allocator_tuple_f64 =
    __Cr___vector_layout_98835<__Cr_tuple_39ed7<f64>, allocator<__Cr_tuple_39ed7<f64>>>;

#[cfg(feature = "unittests")]
pub type __vector_layout_b27f = __Cr___vector_layout_98835<tuple_CopyableAny_7dda, allocator<tuple_CopyableAny_7dda>>;

#[cfg(feature = "unittests")]
pub type __vector_layout_ba69 = __Cr___vector_layout_98835<tuple_CopyableAny_aefe, allocator<tuple_CopyableAny_aefe>>;

#[cfg(feature = "unittests")]
pub type __vector_layout_49ae = __Cr___vector_layout_98835<
    __Cr_tuple_273e7<CopyableAny, CopyableAny, __tuple_impl_d752>,
    allocator_tuple_CopyableAny_CopyableAny,
>;

#[cfg(feature = "unittests")]
pub type __vector_layout_3d99 =
    __Cr___vector_layout_98835<__Cr_tuple_39ed7<CopyableAny>, allocator<__Cr_tuple_39ed7<CopyableAny>>>;

#[cfg(feature = "unittests")]
pub type __vector_layout_f54d = __Cr___vector_layout_98835<tuple_b38f, allocator<tuple_b38f>>;

#[cfg(feature = "unittests")]
pub type __vector_layout_5672 = __Cr___vector_layout_98835<tuple_1705, allocator<tuple_1705>>;

#[cfg(feature = "unittests")]
pub type __vector_layout_8cf9 = __Cr___vector_layout_98835<tuple_c20e, allocator<tuple_c20e>>;

#[cfg(feature = "unittests")]
pub type __vector_layout_6d17 = __Cr___vector_layout_98835<tuple_5abf, allocator<tuple_5abf>>;

#[cfg(feature = "unittests")]
pub type __vector_layout_080f = __Cr___vector_layout_98835<tuple_8723, allocator<tuple_8723>>;

#[cfg(feature = "unittests")]
pub type __vector_layout_ece0 = __Cr___vector_layout_98835<tuple_59c5, allocator<tuple_59c5>>;

#[cfg(feature = "unittests")]
pub type __vector_layout_075d = __Cr___vector_layout_98835<tuple_cefd, allocator<tuple_cefd>>;

#[cfg(feature = "unittests")]
pub type __vector_layout_6508 = __Cr___vector_layout_98835<tuple_225c, allocator<tuple_225c>>;

#[cfg(feature = "unittests")]
pub type __vector_layout_ad12 = __Cr___vector_layout_98835<tuple_292b, allocator<tuple_292b>>;

#[cfg(feature = "unittests")]
pub type __vector_layout_d318 =
    __Cr___vector_layout_98835<tuple_ElementOfImplCorpusType_u8, allocator<tuple_ElementOfImplCorpusType_u8>>;

pub type __vector_layout_101e = __Cr___vector_layout_98835<__Cr_tuple_39ed7<usize>, allocator<__Cr_tuple_39ed7<usize>>>;

#[cfg(feature = "unittests")]
pub type __vector_layout_0a6e =
    __Cr___vector_layout_98835<tuple_ASTNode_CopyableAny_CopyableAny, allocator<tuple_ASTNode_CopyableAny_CopyableAny>>;

#[cfg(feature = "unittests")]
pub type __vector_layout_6603 = __Cr___vector_layout_98835<tuple_i32_i32_tuple_i32, allocator<tuple_i32_i32_tuple_i32>>;

#[cfg(feature = "unittests")]
pub type __vector_layout_0a5a =
    __Cr___vector_layout_98835<tuple_i32_i32_vector_u8_bool, allocator<tuple_i32_i32_vector_u8_bool>>;

#[cfg(feature = "unittests")]
pub type __vector_layout_fdc6 = __Cr___vector_layout_98835<tuple_i32_i32_vector_u8, allocator<tuple_i32_i32_vector_u8>>;

pub type __vector_layout_tuple_i32_allocator_tuple_i32 =
    __Cr___vector_layout_98835<__Cr_tuple_39ed7<i32>, allocator<__Cr_tuple_39ed7<i32>>>;

pub type __vector_layout_ef8f = __Cr___vector_layout_98835<tuple_array_i32_4, allocator<tuple_array_i32_4>>;

#[cfg(feature = "unittests")]
pub type __vector_layout_e266 =
    __Cr___vector_layout_98835<tuple_array_Simd128_4_a123, allocator<tuple_array_Simd128_4_a123>>;

#[cfg(feature = "unittests")]
pub type __vector_layout_c39f =
    __Cr___vector_layout_98835<__Cr_tuple_39ed7<list_CopyableAny>, allocator<__Cr_tuple_39ed7<list_CopyableAny>>>;

#[cfg(feature = "unittests")]
pub type __vector_layout_9e5d = __Cr___vector_layout_98835<tuple_list_i32_list_i32, allocator<tuple_list_i32_list_i32>>;

#[cfg(feature = "unittests")]
pub type __vector_layout_5f8e = __Cr___vector_layout_98835<tuple_fff1, allocator<tuple_fff1>>;

#[cfg(feature = "unittests")]
pub type __vector_layout_fc1e = __Cr___vector_layout_98835<
    __Cr_tuple_39ed7<list_tuple_string_CopyableAny>,
    allocator<__Cr_tuple_39ed7<list_tuple_string_CopyableAny>>,
>;

#[cfg(feature = "unittests")]
pub type __vector_layout_dc70 = __Cr___vector_layout_98835<tuple_4b37, allocator<tuple_4b37>>;

#[cfg(feature = "unittests")]
pub type __vector_layout_e0a2 = __Cr___vector_layout_98835<tuple_7018, allocator<tuple_7018>>;

#[cfg(feature = "unittests")]
pub type __vector_layout_f623 =
    __Cr___vector_layout_98835<__Cr_tuple_39ed7<list_c801>, allocator<__Cr_tuple_39ed7<list_c801>>>;

#[cfg(feature = "unittests")]
pub type __vector_layout_7064 = __Cr___vector_layout_98835<tuple_5bd2, allocator<tuple_5bd2>>;

#[cfg(feature = "unittests")]
pub type __vector_layout_33cf =
    __Cr___vector_layout_98835<__Cr_tuple_39ed7<list_24c3>, allocator<__Cr_tuple_39ed7<list_24c3>>>;

#[cfg(feature = "unittests")]
pub type __vector_layout_3d43 = __Cr___vector_layout_98835<tuple_set_i32_set_i32, allocator<tuple_set_i32_set_i32>>;

#[cfg(feature = "unittests")]
pub type __vector_layout_5826 =
    __Cr___vector_layout_98835<tuple_string_CopyableAny, allocator<tuple_string_CopyableAny>>;

#[cfg(feature = "unittests")]
pub type __vector_layout_774e = __Cr___vector_layout_98835<tuple_string_string, allocator<tuple_string_string>>;

#[cfg(feature = "unittests")]
pub type __vector_layout_9be6 =
    __Cr___vector_layout_98835<tuple_string_Flags_vector_u8, allocator<tuple_string_Flags_vector_u8>>;

#[cfg(feature = "unittests")]
pub type __vector_layout_e58b =
    __Cr___vector_layout_98835<tuple_string_Flags_vector_u16, allocator<tuple_string_Flags_vector_u16>>;

pub type __vector_layout_tuple_string_404c =
    __Cr___vector_layout_98835<__Cr_tuple_39ed7<string>, allocator<__Cr_tuple_39ed7<string>>>;

#[cfg(feature = "unittests")]
pub type __vector_layout_e9a9 = __Cr___vector_layout_98835<tuple_8356, allocator<tuple_8356>>;

#[cfg(feature = "unittests")]
pub type __vector_layout_4751 =
    __Cr___vector_layout_98835<__Cr_tuple_39ed7<__Cr_tuple_39ed7<CopyableAny>>, allocator_tuple_tuple_CopyableAny>;

pub type __Cr___vector_layout_67a1_867a1 =
    __Cr___vector_layout_98835<__Cr_tuple_39ed7<__Cr_tuple_39ed7<usize>>, allocator_419f>;

#[cfg(feature = "unittests")]
pub type __vector_layout_f1e1 =
    __Cr___vector_layout_98835<__Cr_tuple_39ed7<tuple_fff1>, allocator<__Cr_tuple_39ed7<tuple_fff1>>>;

#[cfg(feature = "unittests")]
pub type __vector_layout_e935 =
    __Cr___vector_layout_98835<__Cr_tuple_39ed7<tuple_f893>, allocator<__Cr_tuple_39ed7<tuple_f893>>>;

#[cfg(feature = "unittests")]
pub type __vector_layout_380d = __Cr___vector_layout_98835<
    __Cr_tuple_39ed7<variant_i8_ElementOfImplCorpusType>,
    allocator<__Cr_tuple_39ed7<variant_i8_ElementOfImplCorpusType>>,
>;

#[cfg(feature = "unittests")]
pub type __vector_layout_44b4 = __Cr___vector_layout_98835<tuple_7caf, allocator<tuple_7caf>>;

#[cfg(feature = "unittests")]
pub type __vector_layout_7845 =
    __Cr___vector_layout_98835<__Cr_tuple_39ed7<variant_09ab>, allocator<__Cr_tuple_39ed7<variant_09ab>>>;

#[cfg(feature = "unittests")]
pub type __vector_layout_57ab = __Cr___vector_layout_98835<tuple_d73d, allocator<tuple_d73d>>;

#[cfg(feature = "unittests")]
pub type __vector_layout_3e7e = __Cr___vector_layout_98835<tuple_f893, allocator<tuple_f893>>;

#[cfg(feature = "unittests")]
pub type __vector_layout_ae04 = __Cr___vector_layout_98835<
    __Cr_tuple_39ed7<variant_ExitCodeT_SignalT>,
    allocator<__Cr_tuple_39ed7<variant_ExitCodeT_SignalT>>,
>;

#[cfg(feature = "unittests")]
pub type __vector_layout_6127 = __Cr___vector_layout_98835<tuple_vector_i32_i32, allocator<tuple_vector_i32_i32>>;

#[cfg(feature = "unittests")]
pub type __vector_layout_8b74 =
    __Cr___vector_layout_98835<__Cr_tuple_39ed7<vector_Module>, allocator<__Cr_tuple_39ed7<vector_Module>>>;

#[cfg(feature = "unittests")]
pub type __vector_layout_89c6 = __Cr___vector_layout_98835<
    __Cr_tuple_273e7<u8, ElementOfImplCorpusType, __tuple_impl_2842>,
    allocator_tuple_u8_ElementOfImplCorpusType,
>;

#[cfg(feature = "v8")]
pub type __vector_layout_a270 = __Cr___vector_layout_98835<tuple_u32_u32_u32, allocator<tuple_u32_u32_u32>>;

pub type __vector_layout_tuple_u32_allocator_tuple_u32 =
    __Cr___vector_layout_98835<__Cr_tuple_39ed7<u32>, allocator<__Cr_tuple_39ed7<u32>>>;

#[cfg(feature = "unittests")]
pub type __vector_layout_1455 =
    __Cr___vector_layout_98835<__Cr_tuple_39ed7<ModuleGraphSpec>, allocator<__Cr_tuple_39ed7<ModuleGraphSpec>>>;

#[cfg(feature = "shell")]
pub type __vector_layout_e631 =
    __Cr___vector_layout_98835<tuple_Global_Promise_67ea, allocator<tuple_Global_Promise_67ea>>;

#[cfg(feature = "v8")]
pub type __vector_layout_3608 = __Cr___vector_layout_98835<tuple_Flag_ptr_Flag_ptr, allocator<tuple_Flag_ptr_Flag_ptr>>;

#[cfg(feature = "v8")]
pub type __vector_layout_f8e9 = __Cr___vector_layout_98835<
    tuple_Tagged_HeapObject_SlotType_usize,
    allocator<tuple_Tagged_HeapObject_SlotType_usize>,
>;

#[cfg(feature = "unittests")]
pub type __vector_layout_8aea = __Cr___vector_layout_98835<tuple_WasmOpcode_7741, allocator<tuple_WasmOpcode_7741>>;

#[cfg(feature = "unittests")]
pub type __vector_layout_f939 =
    __Cr___vector_layout_98835<tuple_WasmOpcode_Float32_Float32, allocator<tuple_WasmOpcode_Float32_Float32>>;

#[cfg(feature = "unittests")]
pub type __vector_layout_99bd =
    __Cr___vector_layout_98835<tuple_WasmOpcode_Float32, allocator<tuple_WasmOpcode_Float32>>;

#[cfg(feature = "unittests")]
pub type __vector_layout_644d = __Cr___vector_layout_98835<tuple_WasmOpcode_ca5a, allocator<tuple_WasmOpcode_ca5a>>;

#[cfg(feature = "unittests")]
pub type __vector_layout_7c29 = __Cr___vector_layout_98835<tuple_WasmOpcode_913c, allocator<tuple_WasmOpcode_913c>>;

#[cfg(feature = "unittests")]
pub type __vector_layout_8041 = __Cr___vector_layout_98835<tuple_WasmOpcode_25df, allocator<tuple_WasmOpcode_25df>>;

#[cfg(feature = "cctest")]
pub type __vector_layout_4b69 =
    __Cr___vector_layout_98835<unique_ptr_MockTraceObject, allocator<unique_ptr_MockTraceObject>>;

#[cfg(feature = "cctest")]
pub type __vector_layout_28da =
    __Cr___vector_layout_98835<unique_ptr_ApiTestFuzzer, allocator<unique_ptr_ApiTestFuzzer>>;

#[cfg(feature = "unittests")]
pub type __vector_layout_b95a =
    __Cr___vector_layout_98835<unique_ptr_MutexTestThread, allocator<unique_ptr_MutexTestThread>>;

#[cfg(feature = "benchmarks")]
pub type __vector_layout_f05f = __Cr___vector_layout_98835<unique_ptr_Benchmark, allocator<unique_ptr_Benchmark>>;

pub type __vector_layout_eb48 = __Cr___vector_layout_98835<unique_ptr_i8_array, allocator<unique_ptr_i8_array>>;

#[cfg(feature = "v8")]
pub type __vector_layout_d93b =
    __Cr___vector_layout_98835<unique_ptr_CustomSpaceBase, allocator<unique_ptr_CustomSpaceBase>>;

#[cfg(feature = "v8")]
pub type __vector_layout_ff46 = __Cr___vector_layout_98835<unique_ptr_BaseSpace, allocator<unique_ptr_BaseSpace>>;

#[cfg(feature = "redline")]
pub type __vector_layout_4da7 = __Cr___vector_layout_98835<unique_ptr_Generator, allocator<unique_ptr_Generator>>;

#[cfg(feature = "redline")]
pub type __vector_layout_7e36 = __Cr___vector_layout_98835<unique_ptr_Mutator, allocator<unique_ptr_Mutator>>;

#[cfg(feature = "redline")]
pub type __vector_layout_8281 = __Cr___vector_layout_98835<unique_ptr_Reducer, allocator<unique_ptr_Reducer>>;

#[cfg(feature = "redline")]
pub type __vector_layout_0178 = __Cr___vector_layout_98835<unique_ptr_Worker, allocator<unique_ptr_Worker>>;

#[cfg(feature = "v8")]
pub type __vector_layout_308a =
    __Cr___vector_layout_98835<unique_ptr_array_PersistentNode_256, allocator<unique_ptr_array_PersistentNode_256>>;

pub type __vector_layout_dd29 = __Cr___vector_layout_98835<unique_ptr_u8_array, allocator<unique_ptr_u8_array>>;

pub type __vector_layout_unique_ptr_u32_9a8c = __Cr___vector_layout_98835<unique_ptr_u32, allocator<unique_ptr_u32>>;

#[cfg(feature = "unittests")]
pub type __vector_layout_fcff =
    __Cr___vector_layout_98835<unique_ptr_DeserializeThread, allocator<unique_ptr_DeserializeThread>>;

#[cfg(feature = "v8")]
pub type __vector_layout_unique_ptr_Node_6575 = __Cr___vector_layout_98835<unique_ptr_Node, allocator<unique_ptr_Node>>;

#[cfg(feature = "unittests")]
pub type __vector_layout_e2c5 = __Cr___vector_layout_98835<unique_ptr_MergeThread, allocator<unique_ptr_MergeThread>>;

#[cfg(feature = "unittests")]
pub type __vector_layout_1b1b = __Cr___vector_layout_98835<unique_ptr_CachedData, allocator<unique_ptr_CachedData>>;

#[cfg(feature = "unittests")]
pub type __vector_layout_b51d =
    __Cr___vector_layout_98835<unique_ptr_ConsumeCodeCacheTask, allocator<unique_ptr_ConsumeCodeCacheTask>>;

#[cfg(feature = "shell")]
pub type __vector_layout_7820 =
    __Cr___vector_layout_98835<unique_ptr_SerializationData, allocator<unique_ptr_SerializationData>>;

pub type __vector_layout_unique_ptr_Task_c3c6 =
    __Cr___vector_layout_98835<__Cr_unique_ptr_Task_abff1, allocator<__Cr_unique_ptr_Task_abff1>>;

#[cfg(feature = "unittests")]
pub type __vector_layout_a4b5 =
    __Cr___vector_layout_98835<unique_ptr_ConcurrentAllocationThread, allocator<unique_ptr_ConcurrentAllocationThread>>;

#[cfg(feature = "unittests")]
pub type __vector_layout_f581 =
    __Cr___vector_layout_98835<unique_ptr_IdentityMapOnClientThread, allocator<unique_ptr_IdentityMapOnClientThread>>;

#[cfg(feature = "unittests")]
pub type __vector_layout_639c =
    __Cr___vector_layout_98835<unique_ptr_InfiniteLooperThread, allocator<unique_ptr_InfiniteLooperThread>>;

#[cfg(feature = "unittests")]
pub type __vector_layout_a551 = __Cr___vector_layout_98835<unique_ptr_9903, allocator<unique_ptr_9903>>;

#[cfg(feature = "v8")]
pub type __vector_layout_4060 = __Cr___vector_layout_98835<unique_ptr_ParallelItem, allocator<unique_ptr_ParallelItem>>;

#[cfg(feature = "unittests")]
pub type __vector_layout_ef12 = __Cr___vector_layout_98835<
    unique_ptr_SharedFixedArrayAllocationThread,
    allocator<unique_ptr_SharedFixedArrayAllocationThread>,
>;

#[cfg(feature = "unittests")]
pub type __vector_layout_d07f = __Cr___vector_layout_98835<unique_ptr_c5fa, allocator<unique_ptr_c5fa>>;

#[cfg(feature = "unittests")]
pub type __vector_layout_3852 = __Cr___vector_layout_98835<
    unique_ptr_SharedMapSpaceAllocationThread,
    allocator<unique_ptr_SharedMapSpaceAllocationThread>,
>;

#[cfg(feature = "unittests")]
pub type __vector_layout_c4cb = __Cr___vector_layout_98835<
    unique_ptr_SharedOldSpaceAllocationThread,
    allocator<unique_ptr_SharedOldSpaceAllocationThread>,
>;

#[cfg(feature = "unittests")]
pub type __vector_layout_1ff6 = __Cr___vector_layout_98835<unique_ptr_6b6d, allocator<unique_ptr_6b6d>>;

#[cfg(feature = "unittests")]
pub type __vector_layout_bf37 = __Cr___vector_layout_98835<unique_ptr_c1d7, allocator<unique_ptr_c1d7>>;

#[cfg(feature = "unittests")]
pub type __vector_layout_de2b = __Cr___vector_layout_98835<unique_ptr_b3bc, allocator<unique_ptr_b3bc>>;

#[cfg(feature = "v8")]
pub type __vector_layout_cc9d = __Cr___vector_layout_98835<unique_ptr_TaskState, allocator<unique_ptr_TaskState>>;

#[cfg(feature = "v8")]
pub type __vector_layout_a4d0 = __Cr___vector_layout_98835<unique_ptr_CpuProfile, allocator<unique_ptr_CpuProfile>>;

#[cfg(feature = "v8")]
pub type __vector_layout_6dcf = __Cr___vector_layout_98835<unique_ptr_Evacuator, allocator<unique_ptr_Evacuator>>;

#[cfg(feature = "v8")]
pub type __vector_layout_bb1f = __Cr___vector_layout_98835<unique_ptr_HeapSnapshot, allocator<unique_ptr_HeapSnapshot>>;

#[cfg(feature = "testing")]
pub type __vector_layout_0ef9 =
    __Cr___vector_layout_98835<unique_ptr_SetupGlobalTask, allocator<unique_ptr_SetupGlobalTask>>;

#[cfg(feature = "v8")]
pub type __vector_layout_0b6c = __Cr___vector_layout_98835<unique_ptr_Scavenger, allocator<unique_ptr_Scavenger>>;

#[cfg(feature = "v8")]
pub type __vector_layout_15cb = __Cr___vector_layout_98835<unique_ptr_BlockVector, allocator<unique_ptr_BlockVector>>;

#[cfg(feature = "unittests")]
pub type __vector_layout_12f9 =
    __Cr___vector_layout_98835<unique_ptr_TestingAssemblerBuffer, allocator<unique_ptr_TestingAssemblerBuffer>>;

#[cfg(feature = "v8")]
pub type __vector_layout_8ac0 =
    __Cr___vector_layout_98835<unique_ptr_TurbofanCompilationJob, allocator<unique_ptr_TurbofanCompilationJob>>;

#[cfg(feature = "v8")]
pub type __vector_layout_d445 = __Cr___vector_layout_98835<unique_ptr_UpdatingItem, allocator<unique_ptr_UpdatingItem>>;

#[cfg(feature = "builtins")]
pub type __vector_layout_6c8f =
    __Cr___vector_layout_98835<unique_ptr_CodeAssemblerLabel, allocator<unique_ptr_CodeAssemblerLabel>>;

#[cfg(feature = "debug_helper")]
pub type __vector_layout_f68f =
    __Cr___vector_layout_98835<unique_ptr_ObjectProperty, allocator<unique_ptr_ObjectProperty>>;

#[cfg(feature = "debug_helper")]
pub type __vector_layout_20c7 =
    __Cr___vector_layout_98835<unique_ptr_StructProperty, allocator<unique_ptr_StructProperty>>;

#[cfg(feature = "unittests")]
pub type __vector_layout_3f16 =
    __Cr___vector_layout_98835<unique_ptr_IsolateAllocatingThread, allocator<unique_ptr_IsolateAllocatingThread>>;

#[cfg(feature = "torque_base")]
pub type __vector_layout_cefe =
    __Cr___vector_layout_98835<unique_ptr_InstanceTypeTree, allocator<unique_ptr_InstanceTypeTree>>;

#[cfg(feature = "torque_base")]
pub type __vector_layout_aea8 =
    __Cr___vector_layout_98835<unique_ptr_AggregateType, allocator<unique_ptr_AggregateType>>;

#[cfg(feature = "torque_base")]
pub type __vector_layout_ff80 = __Cr___vector_layout_98835<unique_ptr_AstNode, allocator<unique_ptr_AstNode>>;

#[cfg(feature = "torque_base")]
pub type __vector_layout_dc1c =
    __Cr___vector_layout_98835<unique_ptr_Binding_LocalLabel, allocator<unique_ptr_Binding_LocalLabel>>;

#[cfg(feature = "torque_base")]
pub type __vector_layout_abed =
    __Cr___vector_layout_98835<unique_ptr_Binding_LocalValue, allocator<unique_ptr_Binding_LocalValue>>;

#[cfg(feature = "torque_base")]
pub type __vector_layout_a736 =
    __Cr___vector_layout_98835<unique_ptr_BitFieldStructType, allocator<unique_ptr_BitFieldStructType>>;

#[cfg(feature = "torque_base")]
pub type __vector_layout_7e5b = __Cr___vector_layout_98835<unique_ptr_Declarable, allocator<unique_ptr_Declarable>>;

#[cfg(feature = "torque_base")]
pub type __vector_layout_1780 = __Cr___vector_layout_98835<unique_ptr_Namespace, allocator<unique_ptr_Namespace>>;

#[cfg(feature = "torque_base")]
pub type __vector_layout_unique_ptr_Rule_f1fb = __Cr___vector_layout_98835<unique_ptr_Rule, allocator<unique_ptr_Rule>>;

#[cfg(feature = "torque_base")]
pub type __vector_layout_5157 = __Cr___vector_layout_98835<unique_ptr_Symbol, allocator<unique_ptr_Symbol>>;

#[cfg(feature = "torque_base")]
pub type __vector_layout_unique_ptr_Type_a47b = __Cr___vector_layout_98835<unique_ptr_Type, allocator<unique_ptr_Type>>;

#[cfg(feature = "builtins")]
pub type __vector_layout_unique_ptr_Block_90da =
    __Cr___vector_layout_98835<__Cr_unique_ptr_Block_484a5, allocator<__Cr_unique_ptr_Block_484a5>>;

#[cfg(feature = "builtins")]
pub type __vector_layout_0ac3 = __Cr___vector_layout_98835<unique_ptr_Handler, allocator<unique_ptr_Handler>>;

#[cfg(feature = "v8")]
pub type __vector_layout_1f9d = __Cr___vector_layout_98835<unique_ptr_QueueImpl, allocator<unique_ptr_QueueImpl>>;

#[cfg(feature = "v8")]
pub type __vector_layout_92cf =
    __Cr___vector_layout_98835<unique_ptr_AsyncCompileJob, allocator<unique_ptr_AsyncCompileJob>>;

#[cfg(feature = "v8")]
pub type __vector_layout_ab1f =
    __Cr___vector_layout_98835<unique_ptr_CompilationEventCallback, allocator<unique_ptr_CompilationEventCallback>>;

#[cfg(feature = "v8")]
pub type __vector_layout_884b = __Cr___vector_layout_98835<unique_ptr_StackMemory, allocator<unique_ptr_StackMemory>>;

#[cfg(feature = "v8")]
pub type __vector_layout_d986 = __Cr___vector_layout_98835<unique_ptr_WasmCode, allocator<unique_ptr_WasmCode>>;

#[cfg(feature = "testing")]
pub type __vector_layout_dcd4 =
    __Cr___vector_layout_98835<unique_ptr_WasmFunctionCompiler, allocator<unique_ptr_WasmFunctionCompiler>>;

#[cfg(feature = "v8")]
pub type __vector_layout_7742 = __Cr___vector_layout_98835<unique_ptr_WorkerThread, allocator<unique_ptr_WorkerThread>>;

#[cfg(feature = "v8")]
pub type __vector_layout_5d24 =
    __Cr___vector_layout_98835<unique_ptr_TraceBufferChunk, allocator<unique_ptr_TraceBufferChunk>>;

#[cfg(feature = "v8")]
pub type __vector_layout_6ef3 =
    __Cr___vector_layout_98835<unique_ptr_V8DebuggerScript, allocator<unique_ptr_V8DebuggerScript>>;

#[cfg(feature = "v8")]
pub type __vector_layout_072c =
    __Cr___vector_layout_98835<__Cr_unique_ptr_Inspectable_231ba, allocator<__Cr_unique_ptr_Inspectable_231ba>>;

#[cfg(feature = "v8")]
pub type __vector_layout_9820 =
    __Cr___vector_layout_98835<__Cr_unique_ptr_SearchMatch_25ae3, allocator<__Cr_unique_ptr_SearchMatch_25ae3>>;

#[cfg(feature = "v8")]
pub type __vector_layout_ee36 =
    __Cr___vector_layout_98835<unique_ptr_BreakLocation, allocator<unique_ptr_BreakLocation>>;

#[cfg(feature = "v8")]
pub type __vector_layout_fc34 =
    __Cr___vector_layout_98835<__Cr_unique_ptr_CallFrame_bd9ae, allocator<__Cr_unique_ptr_CallFrame_bd9ae>>;

#[cfg(feature = "v8")]
pub type __vector_layout_cdc7 = __Cr___vector_layout_98835<unique_ptr_DebugSymbols, allocator<unique_ptr_DebugSymbols>>;

#[cfg(feature = "v8")]
pub type __vector_layout_c352 = __Cr___vector_layout_98835<unique_ptr_Location, allocator<unique_ptr_Location>>;

#[cfg(feature = "v8")]
pub type __vector_layout_ec5d =
    __Cr___vector_layout_98835<unique_ptr_LocationRange, allocator<unique_ptr_LocationRange>>;

#[cfg(feature = "v8")]
pub type __vector_layout_e0e9 =
    __Cr___vector_layout_98835<unique_ptr_ResolvedBreakpoint, allocator<unique_ptr_ResolvedBreakpoint>>;

#[cfg(feature = "v8")]
pub type __vector_layout_unique_ptr_Scope_e60c =
    __Cr___vector_layout_98835<unique_ptr_Scope, allocator<unique_ptr_Scope>>;

#[cfg(feature = "v8")]
pub type __vector_layout_21dc =
    __Cr___vector_layout_98835<unique_ptr_ScriptPosition, allocator<unique_ptr_ScriptPosition>>;

#[cfg(feature = "v8")]
pub type __vector_layout_a5d9 =
    __Cr___vector_layout_98835<__Cr_unique_ptr_SearchMatch_f5056, allocator<__Cr_unique_ptr_SearchMatch_f5056>>;

#[cfg(feature = "v8")]
pub type __vector_layout_8b18 =
    __Cr___vector_layout_98835<unique_ptr_CollectGarbageCallback, allocator<unique_ptr_CollectGarbageCallback>>;

#[cfg(feature = "v8")]
pub type __vector_layout_e031 =
    __Cr___vector_layout_98835<unique_ptr_SamplingHeapProfileNode, allocator<unique_ptr_SamplingHeapProfileNode>>;

#[cfg(feature = "v8")]
pub type __vector_layout_dc12 =
    __Cr___vector_layout_98835<unique_ptr_SamplingHeapProfileSample, allocator<unique_ptr_SamplingHeapProfileSample>>;

#[cfg(feature = "v8")]
pub type __vector_layout_d34d =
    __Cr___vector_layout_98835<unique_ptr_CoverageRange, allocator<unique_ptr_CoverageRange>>;

#[cfg(feature = "v8")]
pub type __vector_layout_178c =
    __Cr___vector_layout_98835<unique_ptr_FunctionCoverage, allocator<unique_ptr_FunctionCoverage>>;

#[cfg(feature = "v8")]
pub type __vector_layout_d105 =
    __Cr___vector_layout_98835<unique_ptr_PositionTickInfo, allocator<unique_ptr_PositionTickInfo>>;

#[cfg(feature = "v8")]
pub type __vector_layout_b73d = __Cr___vector_layout_98835<unique_ptr_ProfileNode, allocator<unique_ptr_ProfileNode>>;

#[cfg(feature = "v8")]
pub type __vector_layout_8d21 =
    __Cr___vector_layout_98835<unique_ptr_ScriptCoverage, allocator<unique_ptr_ScriptCoverage>>;

#[cfg(feature = "v8")]
pub type __vector_layout_9eeb = __Cr___vector_layout_98835<unique_ptr_CallArgument, allocator<unique_ptr_CallArgument>>;

#[cfg(feature = "v8")]
pub type __vector_layout_5718 =
    __Cr___vector_layout_98835<__Cr_unique_ptr_CallFrame_2b440, allocator<__Cr_unique_ptr_CallFrame_2b440>>;

#[cfg(feature = "v8")]
pub type __vector_layout_b31f = __Cr___vector_layout_98835<unique_ptr_EntryPreview, allocator<unique_ptr_EntryPreview>>;

#[cfg(feature = "v8")]
pub type __vector_layout_ea59 =
    __Cr___vector_layout_98835<unique_ptr_InternalPropertyDescriptor, allocator<unique_ptr_InternalPropertyDescriptor>>;

#[cfg(feature = "v8")]
pub type __vector_layout_edca =
    __Cr___vector_layout_98835<unique_ptr_PrivatePropertyDescriptor, allocator<unique_ptr_PrivatePropertyDescriptor>>;

#[cfg(feature = "v8")]
pub type __vector_layout_efbe = __Cr___vector_layout_98835<
    __Cr_unique_ptr_PropertyDescriptor_dfb65,
    allocator<__Cr_unique_ptr_PropertyDescriptor_dfb65>,
>;

#[cfg(feature = "v8")]
pub type __vector_layout_57db =
    __Cr___vector_layout_98835<unique_ptr_PropertyPreview, allocator<unique_ptr_PropertyPreview>>;

#[cfg(feature = "v8")]
pub type __vector_layout_4832 =
    __Cr___vector_layout_98835<__Cr_unique_ptr_RemoteObject_46b3c, allocator<__Cr_unique_ptr_RemoteObject_46b3c>>;

#[cfg(feature = "v8")]
pub type __vector_layout_ad87 =
    __Cr___vector_layout_98835<__Cr_unique_ptr_Domain_c2cac, allocator<__Cr_unique_ptr_Domain_c2cac>>;

#[cfg(feature = "v8")]
pub type __vector_layout_9458 =
    __Cr___vector_layout_98835<__Cr_unique_ptr_Domain_886c1, allocator<__Cr_unique_ptr_Domain_886c1>>;

#[cfg(feature = "v8")]
pub type __vector_layout_unique_ptr_Value_85ba =
    __Cr___vector_layout_98835<unique_ptr_Value, allocator<unique_ptr_Value>>;

#[cfg(feature = "v8")]
pub type __vector_layout_be8e = __Cr___vector_layout_98835<unordered_map_9342, allocator<unordered_map_9342>>;

#[cfg(feature = "unittests")]
pub type __vector_layout_6511 =
    __Cr___vector_layout_98835<variant_i8_ElementOfImplCorpusType, allocator<variant_i8_ElementOfImplCorpusType>>;

#[cfg(feature = "unittests")]
pub type __vector_layout_8606 =
    __Cr___vector_layout_98835<variant_CopyableAny_dc04, allocator<variant_CopyableAny_dc04>>;

#[cfg(feature = "unittests")]
pub type __vector_layout_3d20 =
    __Cr___vector_layout_98835<variant_CopyableAny_f486, allocator<variant_CopyableAny_f486>>;

#[cfg(feature = "unittests")]
pub type __vector_layout_cb5b = __Cr___vector_layout_98835<variant_ede0, allocator<variant_ede0>>;

#[cfg(feature = "unittests")]
pub type __vector_layout_bdd6 = __Cr___vector_layout_98835<
    __Cr_variant_38731<ElementOfImplCorpusType, i32, __union_0_0_ElementOfImplCorpusType_i32>,
    allocator_39d9,
>;

#[cfg(feature = "unittests")]
pub type __vector_layout_9015 = __Cr___vector_layout_98835<variant_d3fa, allocator<variant_d3fa>>;

#[cfg(feature = "unittests")]
pub type __vector_layout_0cd9 = __Cr___vector_layout_98835<variant_e1d0, allocator<variant_e1d0>>;

#[cfg(feature = "unittests")]
pub type __vector_layout_a244 =
    __Cr___vector_layout_98835<variant_ElementOfImplCorpusType_u32, allocator<variant_ElementOfImplCorpusType_u32>>;

#[cfg(feature = "fuzzers")]
pub type __vector_layout_fd13 = __Cr___vector_layout_98835<variant_i32_string, allocator<variant_i32_string>>;

#[cfg(feature = "unittests")]
pub type __vector_layout_1c97 = __Cr___vector_layout_98835<variant_09ab, allocator<variant_09ab>>;

#[cfg(feature = "unittests")]
pub type __vector_layout_43a6 = __Cr___vector_layout_98835<variant_00fe, allocator<variant_00fe>>;

#[cfg(feature = "unittests")]
pub type __vector_layout_9078 = __Cr___vector_layout_98835<variant_1f78, allocator<variant_1f78>>;

#[cfg(feature = "v8")]
pub type __vector_layout_628c =
    __Cr___vector_layout_98835<variant_HistogramUpdate_4b84, allocator<variant_HistogramUpdate_4b84>>;

#[cfg(feature = "unittests")]
pub type __vector_layout_cd85 =
    __Cr___vector_layout_98835<variant_ExitCodeT_SignalT, allocator<variant_ExitCodeT_SignalT>>;

#[cfg(feature = "unittests")]
pub type __vector_layout_7aa7 = __Cr___vector_layout_98835<variant_GenericKind_u32, allocator<variant_GenericKind_u32>>;

#[cfg(feature = "testing")]
pub type __vector_layout_10d5 =
    __Cr___vector_layout_98835<variant_WasmValue_PrintSymbol, allocator<variant_WasmValue_PrintSymbol>>;

#[cfg(feature = "unittests")]
pub type __vector_layout_6355 =
    __Cr___vector_layout_98835<variant_FunctionType_a37b, allocator<variant_FunctionType_a37b>>;

#[cfg(feature = "unittests")]
pub type __vector_layout_37e7 = __Cr___vector_layout_98835<variant_NumType_RefType, allocator<variant_NumType_RefType>>;

#[cfg(feature = "unittests")]
pub type __vector_layout_vector_Value_3c1e =
    __Cr___vector_layout_98835<__Cr_vector_Value_e452e, allocator<__Cr_vector_Value_e452e>>;

#[cfg(feature = "unittests")]
pub type __vector_layout_0deb =
    __Cr___vector_layout_98835<vector_LastEdgeAndCounter, allocator<vector_LastEdgeAndCounter>>;

#[cfg(feature = "unittests")]
pub type __vector_layout_vector_bool_8fdb = __Cr___vector_layout_98835<vector_bool, allocator<vector_bool>>;

pub type __vector_layout_vector_f64_allocator_vector_f64 =
    __Cr___vector_layout_98835<vector_f64, allocator<vector_f64>>;

#[cfg(feature = "unittests")]
pub type __vector_layout_vector_Edge_374e =
    __Cr___vector_layout_98835<__Cr_vector_Edge_d92ad, allocator<__Cr_vector_Edge_d92ad>>;

pub type __vector_layout_vector_i32_allocator_vector_i32 =
    __Cr___vector_layout_98835<vector_i32, allocator<vector_i32>>;

pub type __vector_layout_vector_isize_11af = __Cr___vector_layout_98835<vector_isize, allocator<vector_isize>>;

#[cfg(feature = "redline")]
pub type __Cr___vector_layout_b587_fb587 =
    __Cr___vector_layout_98835<__Cr_vector_Expression_ptr_1a37f, allocator<__Cr_vector_Expression_ptr_1a37f>>;

#[cfg(feature = "redline")]
pub type __vector_layout_49ad =
    __Cr___vector_layout_98835<*mut __Cr_vector_Statement_ptr_35b77, allocator<*mut __Cr_vector_Statement_ptr_35b77>>;

#[cfg(feature = "redline")]
pub type __vector_layout_81c2 =
    __Cr___vector_layout_98835<__Cr_vector_Statement_ptr_35b77, allocator<__Cr_vector_Statement_ptr_35b77>>;

pub type __vector_layout_vector_string_789a = __Cr___vector_layout_98835<vector_string, allocator<vector_string>>;

pub type __vector_layout_vector_EditType_b2d1 = __Cr___vector_layout_98835<vector_BigO, allocator<vector_BigO>>;

pub type __vector_layout_vector_u8_allocator_vector_u8 =
    __Cr___vector_layout_98835<vector_JsType, allocator<vector_JsType>>;

pub type __vector_layout_vector_usize_b3ff =
    __Cr___vector_layout_98835<vector_ElementOfImplCorpusType, allocator<vector_ElementOfImplCorpusType>>;

pub type __vector_layout_vector_u16_allocator_vector_u16 =
    __Cr___vector_layout_98835<vector_u16, allocator<vector_u16>>;

#[cfg(feature = "unittests")]
pub type __vector_layout_9508 = __Cr___vector_layout_98835<vector_DriverActionSpec, allocator<vector_DriverActionSpec>>;

#[cfg(feature = "unittests")]
pub type __vector_layout_vector_EdgeSpec_0926 = __Cr___vector_layout_98835<vector_EdgeSpec, allocator<vector_EdgeSpec>>;

#[cfg(feature = "unittests")]
pub type __vector_layout_4341 = __Cr___vector_layout_98835<vector_SourceModuleSpec, allocator<vector_SourceModuleSpec>>;

#[cfg(feature = "unittests")]
pub type __vector_layout_vector_StmtSpec_005d = __Cr___vector_layout_98835<vector_StmtSpec, allocator<vector_StmtSpec>>;

#[cfg(feature = "v8")]
pub type __vector_layout_vector_Part_a95a = __Cr___vector_layout_98835<vector_Part, allocator<vector_Part>>;

#[cfg(feature = "v8")]
pub type __vector_layout_vector_Node_ptr_cd03 =
    __Cr___vector_layout_98835<__Cr_vector_Node_ptr_6063a, allocator<__Cr_vector_Node_ptr_6063a>>;

#[cfg(feature = "torque_base")]
pub type __vector_layout_a7c9 = __Cr___vector_layout_98835<vector_Declaration_ptr, allocator<vector_Declaration_ptr>>;

#[cfg(feature = "unittests")]
pub type __vector_layout_5703 = __Cr___vector_layout_98835<vector_FuzzBinopOp, allocator<vector_FuzzBinopOp>>;

#[cfg(feature = "v8")]
pub type __vector_layout_vector_ValueType_5738 =
    __Cr___vector_layout_98835<vector_ValueType, allocator<vector_ValueType>>;

#[cfg(feature = "unittests")]
pub type __vector_layout_vector_FieldType_c61e =
    __Cr___vector_layout_98835<vector_FieldType, allocator<vector_FieldType>>;

#[cfg(feature = "unittests")]
pub type __vector_layout_vector_Module_a9f9 = __Cr___vector_layout_98835<vector_Module, allocator<vector_Module>>;

#[cfg(feature = "unittests")]
pub type __vector_layout_2f73 = __Cr___vector_layout_98835<vector_RecursionGroup, allocator<vector_RecursionGroup>>;

#[cfg(feature = "unittests")]
pub type __vector_layout_vector_SubType_0da3 = __Cr___vector_layout_98835<vector_SubType, allocator<vector_SubType>>;

#[cfg(feature = "unittests")]
pub type __vector_layout_vector_ValType_9e18 = __Cr___vector_layout_98835<vector_ValType, allocator<vector_ValType>>;

#[cfg(feature = "v8")]
pub type __vector_layout_4244 = __Cr___vector_layout_98835<weak_ptr<NativeModule>, allocator<weak_ptr<NativeModule>>>;

#[cfg(feature = "testing")]
pub type __vector_layout_Environment_ptr_8859 =
    __Cr___vector_layout_98835<*mut Environment, allocator<*mut Environment>>;

#[cfg(feature = "unittests")]
pub type __vector_layout_Matcher_i32_ref_97a0 = __Cr___vector_layout_98835<Matcher_i32_ref, allocator<Matcher_i32_ref>>;

#[cfg(feature = "unittests")]
pub type __vector_layout_4f4e = __Cr___vector_layout_98835<Matcher_f37d, allocator<Matcher_f37d>>;

#[cfg(feature = "unittests")]
pub type __vector_layout_b7d3 = __Cr___vector_layout_98835<Matcher_string_ref, allocator<Matcher_string_ref>>;

#[cfg(feature = "unittests")]
pub type __vector_layout_Matcher_u8_ref_6220 =
    __Cr___vector_layout_98835<Matcher<*const u8, u8>, allocator_Matcher_u8_ref>;

#[cfg(feature = "unittests")]
pub type __vector_layout_Matcher_u32_ref_c0bf =
    __Cr___vector_layout_98835<Matcher<*const u32, u32>, allocator_Matcher_u32_ref>;

#[cfg(feature = "unittests")]
pub type __vector_layout_Matcher_u16_ref_18e0 =
    __Cr___vector_layout_98835<Matcher<*const u16, u16>, allocator_Matcher_u16_ref>;

#[cfg(feature = "unittests")]
pub type __vector_layout_f46c =
    __Cr___vector_layout_98835<Matcher_TryAbortResult_ref, allocator<Matcher_TryAbortResult_ref>>;

#[cfg(feature = "unittests")]
pub type __vector_layout_b1be =
    __Cr___vector_layout_98835<Matcher<*const *mut BasicBlock, *mut BasicBlock>, allocator_Matcher_BasicBlock_ptr_ref>;

#[cfg(feature = "unittests")]
pub type __vector_layout_Matcher_Node_ptr_18a0 = __Cr___vector_layout_98835<
    Matcher<*mut crate::src::compiler::node::Node, *mut crate::src::compiler::node::Node>,
    allocator_Matcher_Node_ptr,
>;

#[cfg(feature = "unittests")]
pub type __vector_layout_fa22 = __Cr___vector_layout_98835<
    Matcher<*const *mut crate::src::compiler::node::Node, *mut crate::src::compiler::node::Node>,
    allocator<Matcher<*const *mut crate::src::compiler::node::Node, *mut crate::src::compiler::node::Node>>,
>;

#[cfg(feature = "testing")]
pub type __vector_layout_4809 = __Cr___vector_layout_98835<*mut TestEventListener, allocator<*mut TestEventListener>>;

#[cfg(feature = "testing")]
pub type __vector_layout_TestInfo_ptr_7931 = __Cr___vector_layout_98835<*mut TestInfo, allocator<*mut TestInfo>>;

#[cfg(feature = "testing")]
pub type __vector_layout_TestPartResult_2622 = __Cr___vector_layout_98835<TestPartResult, allocator<TestPartResult>>;

#[cfg(feature = "testing")]
pub type __vector_layout_TestProperty_a912 = __Cr___vector_layout_98835<TestProperty, allocator<TestProperty>>;

#[cfg(feature = "testing")]
pub type __vector_layout_TestSuite_ptr_2896 = __Cr___vector_layout_98835<*mut TestSuite, allocator<*mut TestSuite>>;

#[cfg(feature = "testing")]
pub type __vector_layout_1546 = __Cr___vector_layout_98835<*mut ExpectationBase, allocator<*mut ExpectationBase>>;

#[cfg(feature = "unittests")]
pub type __Cr___vector_layout_f97a_af97a = __Cr___vector_layout_98835<
    ParameterizedTestSuiteInfo_InstantiationInfo<RandomNumberGeneratorTest, i32>,
    __Cr_allocator_InstantiationInfo_1058b,
>;

#[cfg(feature = "unittests")]
pub type __vector_layout_aac7 = __Cr___vector_layout_98835<
    ParameterizedTestSuiteInfo_InstantiationInfo<BytecodeVerifierForbiddenRuntimeFunctionTest, Runtime_FunctionId>,
    __Cr_allocator_InstantiationInfo_f7089,
>;

#[cfg(feature = "unittests")]
pub type __vector_layout_5929 = __Cr___vector_layout_98835<
    ParameterizedTestSuiteInfo_InstantiationInfo<ExperimentalFlagImplicationTest, FlagAndName>,
    __Cr_allocator_InstantiationInfo_c6a93,
>;

#[cfg(feature = "unittests")]
pub type __vector_layout_bb2e = __Cr___vector_layout_98835<
    ParameterizedTestSuiteInfo_InstantiationInfo<MicrotaskQueueTest, MicrotaskQueueTestConfig>,
    __Cr_allocator_InstantiationInfo_4c001,
>;

#[cfg(feature = "unittests")]
pub type __vector_layout_d591 = __Cr___vector_layout_98835<
    ParameterizedTestSuiteInfo_InstantiationInfo<SlotConstraintTest, tuple_ParameterType_i32>,
    __Cr_allocator_InstantiationInfo_d342d,
>;

#[cfg(feature = "unittests")]
pub type __vector_layout_a8f4 = __Cr___vector_layout_98835<
    ParameterizedTestSuiteInfo_InstantiationInfo<CommonSharedOperatorTest, SharedOperator>,
    __Cr_allocator_InstantiationInfo_a0773,
>;

#[cfg(feature = "unittests")]
pub type __vector_layout_a338 = __Cr___vector_layout_98835<
    ParameterizedTestSuiteInfo_InstantiationInfo<
        JSSharedOperatorTest,
        crate::test_::unittests::compiler::js_operator_unittest::SharedOperator,
    >,
    __Cr_allocator_InstantiationInfo_4d724,
>;

#[cfg(feature = "unittests")]
pub type __vector_layout_fd8d = __Cr___vector_layout_98835<
    ParameterizedTestSuiteInfo_InstantiationInfo<MachineLoadOperatorTest, tuple_ce01>,
    __Cr_allocator_InstantiationInfo_77d43,
>;

#[cfg(feature = "unittests")]
pub type __vector_layout_c9d4 = __Cr___vector_layout_98835<
    ParameterizedTestSuiteInfo_InstantiationInfo<MachineStoreOperatorTest, tuple_d5eb>,
    __Cr_allocator_InstantiationInfo_4a470,
>;

#[cfg(feature = "unittests")]
pub type __vector_layout_cf8c = __Cr___vector_layout_98835<
    ParameterizedTestSuiteInfo_InstantiationInfo<SimplifiedElementAccessOperatorTest, ElementAccess>,
    __Cr_allocator_InstantiationInfo_d04da,
>;

#[cfg(feature = "unittests")]
pub type __vector_layout_b4f0 = __Cr___vector_layout_98835<
    ParameterizedTestSuiteInfo_InstantiationInfo<SimplifiedPureOperatorTest, PureOperator>,
    __Cr_allocator_InstantiationInfo_4c1fc,
>;

#[cfg(feature = "unittests")]
pub type __vector_layout_c888 = __Cr___vector_layout_98835<
    ParameterizedTestSuiteInfo_InstantiationInfo<LoopUnrollingAnalyzerSmallLoopTest, BoundedLoop>,
    __Cr_allocator_InstantiationInfo_c19dc,
>;

#[cfg(feature = "unittests")]
pub type __vector_layout_e446 = __Cr___vector_layout_98835<
    ParameterizedTestSuiteInfo_InstantiationInfo<LoopUnrollingAnalyzerPartialUnrollTest, BoundedPartialLoop>,
    __Cr_allocator_InstantiationInfo_c462e,
>;

#[cfg(feature = "unittests")]
pub type __vector_layout_eed2 = __Cr___vector_layout_98835<
    ParameterizedTestSuiteInfo_InstantiationInfo<TurboshaftInstructionSelectorTestWithParam_MachineType, MachineType>,
    __Cr_allocator_InstantiationInfo_c37ff,
>;

#[cfg(feature = "unittests")]
pub type __vector_layout_a422 = __Cr___vector_layout_98835<
    ParameterizedTestSuiteInfo_InstantiationInfo<
        TurboshaftInstructionSelectorChangeUint32ToUint64Test,
        BinaryOperation,
    >,
    __Cr_allocator_InstantiationInfo_b4e96,
>;

#[cfg(feature = "unittests")]
pub type __vector_layout_82b7 = __Cr___vector_layout_98835<
    ParameterizedTestSuiteInfo_InstantiationInfo<
        TurboshaftInstructionSelectorChangeInt32ToInt64Test,
        LoadWithToInt64Extension,
    >,
    __Cr_allocator_InstantiationInfo_1c79e,
>;

#[cfg(feature = "unittests")]
pub type __vector_layout_1179 = __Cr___vector_layout_98835<
    ParameterizedTestSuiteInfo_InstantiationInfo<
        TurboshaftInstructionSelectorElidedChangeUint32ToUint64Test,
        MachInst2,
    >,
    __Cr_allocator_InstantiationInfo_57bc6,
>;

#[cfg(feature = "unittests")]
pub type __vector_layout_d2ae = __Cr___vector_layout_98835<
    ParameterizedTestSuiteInfo_InstantiationInfo<TurboshaftInstructionSelectorMemoryAccessTest, MemoryAccess>,
    __Cr_allocator_InstantiationInfo_6feea,
>;

#[cfg(feature = "unittests")]
pub type __vector_layout_fa57 = __Cr___vector_layout_98835<
    ParameterizedTestSuiteInfo_InstantiationInfo<TurboshaftInstructionSelectorAddSub128Test, AddOrSub128>,
    __Cr_allocator_InstantiationInfo_8782a,
>;

#[cfg(feature = "unittests")]
pub type __vector_layout_2e9e = __Cr___vector_layout_98835<
    ParameterizedTestSuiteInfo_InstantiationInfo<TurboshaftInstructionSelectorSIMDArchShuffleTest, ArchShuffle>,
    __Cr_allocator_InstantiationInfo_e7b66,
>;

#[cfg(feature = "unittests")]
pub type __vector_layout_2f60 = __Cr___vector_layout_98835<
    ParameterizedTestSuiteInfo_InstantiationInfo<TurboshaftInstructionSelectorBranchIfOverflowTest, OverflowBinopOp>,
    __Cr_allocator_InstantiationInfo_272bc,
>;

#[cfg(feature = "unittests")]
pub type __vector_layout_569d = __Cr___vector_layout_98835<
    ParameterizedTestSuiteInfo_InstantiationInfo<
        TurboshaftInstructionSelectorSIMDShuffleWithZeroInputTest,
        ShuffleWithZeroInput,
    >,
    __Cr_allocator_InstantiationInfo_c0681,
>;

#[cfg(feature = "unittests")]
pub type __vector_layout_0bae = __Cr___vector_layout_98835<
    ParameterizedTestSuiteInfo_InstantiationInfo<
        TurboshaftInstructionSelectorSIMDSwizzleConstantTest,
        SwizzleConstants,
    >,
    __Cr_allocator_InstantiationInfo_2ca35,
>;

#[cfg(feature = "unittests")]
pub type __vector_layout_3e32 = __Cr___vector_layout_98835<
    ParameterizedTestSuiteInfo_InstantiationInfo<BytecodeGeneratorTest, path>,
    __Cr_allocator_InstantiationInfo_b09ba,
>;

#[cfg(feature = "unittests")]
pub type __vector_layout_af23 = __Cr___vector_layout_98835<
    ParameterizedTestSuiteInfo_InstantiationInfo<SourcePositionTest, tuple_i32_TestCaseData>,
    __Cr_allocator_InstantiationInfo_2600a,
>;

#[cfg(feature = "unittests")]
pub type __vector_layout_0adf = __Cr___vector_layout_98835<
    ParameterizedTestSuiteInfo_InstantiationInfo<FunctionBodyDecoderTestAtomicInvalid, tuple_ValueType_bool_SharedFlag>,
    __Cr_allocator_InstantiationInfo_ccda7,
>;

#[cfg(feature = "unittests")]
pub type __vector_layout_a153 = __Cr___vector_layout_98835<
    ParameterizedTestSuiteInfo_InstantiationInfo<
        FunctionBodyDecoderTestAtomicInvalidPacked,
        tuple_ValueType_SharedFlag,
    >,
    __Cr_allocator_InstantiationInfo_9bea0,
>;

#[cfg(feature = "unittests")]
pub type __vector_layout_ce51 = __Cr___vector_layout_98835<
    ParameterizedTestSuiteInfo_InstantiationInfo<
        FunctionBodyDecoderTestAtomicRMWInvalid,
        tuple_ValueType_bool_SharedFlag,
    >,
    __Cr_allocator_InstantiationInfo_4cebd,
>;

#[cfg(feature = "unittests")]
pub type __vector_layout_725e = __Cr___vector_layout_98835<
    ParameterizedTestSuiteInfo_InstantiationInfo<FunctionBodyDecoderTestOnBothMemoryTypes, AddressType>,
    __Cr_allocator_InstantiationInfo_6e622,
>;

#[cfg(feature = "unittests")]
pub type __vector_layout_696d = __Cr___vector_layout_98835<
    ParameterizedTestSuiteInfo_InstantiationInfo<FunctionBodyDecoderTestTable64, AddressType>,
    __Cr_allocator_InstantiationInfo_60d85,
>;

#[cfg(feature = "unittests")]
pub type __vector_layout_8370 = __Cr___vector_layout_98835<
    ParameterizedTestSuiteInfo_InstantiationInfo<ParameterizedMemoryProtectionTestWithSignalHandling, tuple_bool_bool>,
    __Cr_allocator_InstantiationInfo_e6f6c,
>;

#[cfg(feature = "unittests")]
pub type __vector_layout_70f7 = __Cr___vector_layout_98835<
    ParameterizedTestSuiteInfo_InstantiationInfo<TrapHandlerTest, TrapHandlerStyle>,
    __Cr_allocator_InstantiationInfo_4e9d8,
>;

#[cfg(feature = "unittests")]
pub type __vector_layout_47ed = __Cr___vector_layout_98835<
    ParameterizedTestSuiteInfo_InstantiationInfo<WasmUseCounterTest, CompileType>,
    __Cr_allocator_InstantiationInfo_43040,
>;

#[cfg(feature = "testing")]
pub type __vector_layout_db6b =
    __Cr___vector_layout_98835<*mut ParameterizedTestSuiteInfoBase, allocator<*mut ParameterizedTestSuiteInfoBase>>;

#[cfg(feature = "testing")]
pub type __vector_layout_TraceInfo_allocator_TraceInfo = __Cr___vector_layout_98835<TraceInfo, allocator<TraceInfo>>;

pub type __vector_layout_usize_ptr_allocator_usize_ptr = __Cr___vector_layout_98835<*mut usize, allocator<*mut usize>>;

#[cfg(feature = "unittests")]
pub type __vector_layout_DriverActionSpec_4de3 =
    __Cr___vector_layout_98835<DriverActionSpec, allocator<DriverActionSpec>>;

#[cfg(feature = "unittests")]
pub type __vector_layout_EdgeSpec_allocator_EdgeSpec = __Cr___vector_layout_98835<EdgeSpec, allocator<EdgeSpec>>;

#[cfg(feature = "unittests")]
pub type __vector_layout_ModuleGraphSpec_d10f = __Cr___vector_layout_98835<ModuleGraphSpec, allocator<ModuleGraphSpec>>;

#[cfg(feature = "unittests")]
pub type __vector_layout_SourceModuleSpec_9c22 =
    __Cr___vector_layout_98835<SourceModuleSpec, allocator<SourceModuleSpec>>;

#[cfg(feature = "unittests")]
pub type __vector_layout_StmtSpec_allocator_StmtSpec = __Cr___vector_layout_98835<StmtSpec, allocator<StmtSpec>>;

#[cfg(feature = "unittests")]
pub type __vector_layout_ThenExportSpec_092e = __Cr___vector_layout_98835<ThenExportSpec, allocator<ThenExportSpec>>;

#[cfg(feature = "v8")]
pub type __Cr___vector_layout_Allocation_allocator_Allocation_4a9f2 =
    __Cr___vector_layout_98835<AllocationProfile_Allocation, allocator<AllocationProfile_Allocation>>;

#[cfg(feature = "v8")]
pub type __Cr___vector_layout_Node_ptr_allocator_Node_ptr_71166 =
    __Cr___vector_layout_98835<*mut AllocationProfile_Node, allocator<*mut AllocationProfile_Node>>;

#[cfg(feature = "v8")]
pub type __vector_layout_Sample_allocator_Sample =
    __Cr___vector_layout_98835<AllocationProfile_Sample, allocator<AllocationProfile_Sample>>;

#[cfg(feature = "shell")]
pub type __vector_layout_BundlePart_allocator_BundlePart =
    __Cr___vector_layout_98835<BundlePart, allocator<BundlePart>>;

#[cfg(feature = "v8")]
pub type __vector_layout_0198 = __Cr___vector_layout_98835<CompiledWasmModule, allocator<CompiledWasmModule>>;

#[cfg(feature = "v8")]
pub type __vector_layout_aedd = __Cr___vector_layout_98835<CpuProfileDeoptFrame, allocator<CpuProfileDeoptFrame>>;

#[cfg(feature = "v8")]
pub type __vector_layout_8254 = __Cr___vector_layout_98835<CpuProfileDeoptInfo, allocator<CpuProfileDeoptInfo>>;

#[cfg(feature = "v8")]
pub type __vector_layout_LineTick_allocator_LineTick =
    __Cr___vector_layout_98835<CpuProfileNode_LineTick, allocator<CpuProfileNode_LineTick>>;

#[cfg(feature = "v8")]
pub type __vector_layout_fd44 = __Cr___vector_layout_98835<Global<ArrayBuffer>, allocator<Global<ArrayBuffer>>>;

#[cfg(feature = "testing")]
pub type __vector_layout_Global_Context_b81b = __Cr___vector_layout_98835<Global<Context>, allocator<Global<Context>>>;

#[cfg(feature = "unittests")]
pub type __vector_layout_Global_Function_29bd =
    __Cr___vector_layout_98835<Global<Function>, allocator<Global<Function>>>;

#[cfg(feature = "unittests")]
pub type __vector_layout_Global_Module_ebac = __Cr___vector_layout_98835<Global<Module>, allocator<Global<Module>>>;

#[cfg(feature = "v8")]
pub type __vector_layout_Global_Object_2e10 = __Cr___vector_layout_98835<Global<Object>, allocator<Global<Object>>>;

#[cfg(feature = "shell")]
pub type __vector_layout_4ddb =
    __Cr___vector_layout_98835<Global<SharedArrayBuffer>, allocator<Global<SharedArrayBuffer>>>;

#[cfg(feature = "v8")]
pub type __vector_layout_Global_String__6eb3 = __Cr___vector_layout_98835<Global<String_>, allocator<Global<String_>>>;

#[cfg(feature = "shell")]
pub type __vector_layout_4fcc =
    __Cr___vector_layout_98835<Global<WasmModuleObject>, allocator<Global<WasmModuleObject>>>;

#[cfg(feature = "v8")]
pub type __vector_layout_Global_Script_0027 = __Cr___vector_layout_98835<Global<Script>, allocator<Global<Script>>>;

#[cfg(feature = "v8")]
pub type __vector_layout_HeapStatsUpdate_86bd = __Cr___vector_layout_98835<HeapStatsUpdate, allocator<HeapStatsUpdate>>;

#[cfg(feature = "unittests")]
pub type __vector_layout_Isolate_ptr_46ad = __Cr___vector_layout_98835<
    *mut crate::include::v8_isolate::Isolate,
    allocator<*mut crate::include::v8_isolate::Isolate>,
>;

#[cfg(feature = "v8")]
pub type __vector_layout_line_info_t_6217 =
    __Cr___vector_layout_98835<JitCodeEvent_line_info_t, allocator<JitCodeEvent_line_info_t>>;

#[cfg(feature = "unittests")]
pub type __vector_layout_Local_String__b7a8 = __Cr___vector_layout_98835<Local<String_>, allocator<Local<String_>>>;

#[cfg(feature = "v8")]
pub type __vector_layout_Local_Value_4b29 = __Cr___vector_layout_98835<
    Local<crate::include::v8_value::Value>,
    allocator<Local<crate::include::v8_value::Value>>,
>;

#[cfg(feature = "v8")]
pub type __vector_layout_MemoryRange_a858 = __Cr___vector_layout_98835<MemoryRange, allocator<MemoryRange>>;

#[cfg(feature = "shell")]
pub type __vector_layout_Realm_allocator_Realm = __Cr___vector_layout_98835<Realm, allocator<Realm>>;

#[cfg(feature = "v8")]
pub type __Cr___vector_layout_Chunk_allocator_Chunk_7a068 = __Cr___vector_layout_98835<
    ScriptCompiler_FlexibleExternalSourceStream_Chunk,
    allocator<ScriptCompiler_FlexibleExternalSourceStream_Chunk>,
>;

#[cfg(feature = "cctest")]
pub type __vector_layout_ScriptData_allocator_ScriptData =
    __Cr___vector_layout_98835<StackTrace_ScriptData, allocator<StackTrace_ScriptData>>;

#[cfg(feature = "cctest")]
pub type __vector_layout_4c18 =
    __Cr___vector_layout_98835<StackTrace_ScriptIdAndContext, allocator<StackTrace_ScriptIdAndContext>>;

#[cfg(feature = "v8")]
pub type __vector_layout_StartupData_8619 = __Cr___vector_layout_98835<StartupData, allocator<StartupData>>;

#[cfg(feature = "unittests")]
pub type __vector_layout_6824 = __Cr___vector_layout_98835<TracedReference<Object>, allocator<TracedReference<Object>>>;

pub type __vector_layout_AddressRegion_f771 = __Cr___vector_layout_98835<AddressRegion, allocator<AddressRegion>>;

#[cfg(feature = "v8")]
pub type __vector_layout_8292 = __Cr___vector_layout_98835<DiscriminatedUnion_f0d8, allocator<DiscriminatedUnion_f0d8>>;

pub type __vector_layout_Flags_allocator_Flags = __Cr___vector_layout_98835<Flags<i32, i32>, allocator_Flags>;

pub type __vector_layout_MemoryRegion_e210 = __Cr___vector_layout_98835<MemoryRegion, allocator<MemoryRegion>>;

pub type __Cr___vector_layout_b587_cb587 =
    __Cr___vector_layout_98835<OS_SharedLibraryAddress, allocator<OS_SharedLibraryAddress>>;

#[cfg(feature = "v8")]
pub type __vector_layout_baca = __Cr___vector_layout_98835<SmallVector_OpIndex_2, allocator<SmallVector_OpIndex_2>>;

#[cfg(feature = "v8")]
pub type __vector_layout_JSDispatchHandle_b465 =
    __Cr___vector_layout_98835<StrongAlias<JSDispatchHandleAliasTag, u32>, allocator_JSDispatchHandle>;

#[cfg(feature = "unittests")]
pub type __vector_layout_SharedFlag_allocator_SharedFlag =
    __Cr___vector_layout_98835<StrongAlias<SharedFlagTag, bool>, allocator_SharedFlag>;

pub type __vector_layout_ThreadId_allocator_ThreadId = __Cr___vector_layout_98835<ThreadId, allocator<ThreadId>>;

#[cfg(feature = "v8")]
pub type __vector_layout_UniqueArray_i8_783f =
    __Cr___vector_layout_98835<UniqueArray<i8, *mut i8>, allocator_UniqueArray_i8>;

#[cfg(feature = "v8")]
pub type __vector_layout_Vector_const_i8_7d3d =
    __Cr___vector_layout_98835<base_Vector_d161b<i8>, allocator<base_Vector_d161b<i8>>>;

#[cfg(feature = "unittests")]
pub type __vector_layout_TestClass1_allocator_TestClass1 =
    __Cr___vector_layout_98835<TestClass1, allocator<TestClass1>>;

#[cfg(feature = "v8")]
pub type __vector_layout_BreakLocation_c8ca = __Cr___vector_layout_98835<BreakLocation, allocator<BreakLocation>>;

#[cfg(feature = "unittests")]
pub type __vector_layout_Location_allocator_Location = __Cr___vector_layout_98835<Location, allocator<Location>>;

#[cfg(feature = "v8")]
pub type __vector_layout_DebugSymbols_b628 =
    __Cr___vector_layout_98835<WasmScript_DebugSymbols, allocator<WasmScript_DebugSymbols>>;

#[cfg(feature = "debug_helper")]
pub type __vector_layout_b478 = __Cr___vector_layout_98835<*mut ObjectProperty, allocator<*mut ObjectProperty>>;

#[cfg(feature = "debug_helper")]
pub type __vector_layout_eb90 = __Cr___vector_layout_98835<*mut StructProperty, allocator<*mut StructProperty>>;

#[cfg(feature = "unittests")]
pub type __vector_layout_ObjectRequest_4517 = __Cr___vector_layout_98835<
    InnerPointerResolutionTest_ObjectRequest,
    allocator<InnerPointerResolutionTest_ObjectRequest>,
>;

#[cfg(feature = "v8")]
pub type __vector_layout_ParallelItem_ptr_4146 =
    __Cr___vector_layout_98835<*mut ParallelItem, allocator<*mut ParallelItem>>;

#[cfg(feature = "v8")]
pub type __vector_layout_Part_allocator_Part = __Cr___vector_layout_98835<Part, allocator<Part>>;

#[cfg(feature = "v8")]
pub type __vector_layout_PatternData_a42f = __Cr___vector_layout_98835<PatternData, allocator<PatternData>>;

#[cfg(feature = "v8")]
pub type __vector_layout_PatternItem_e832 = __Cr___vector_layout_98835<PatternItem, allocator<PatternItem>>;

#[cfg(feature = "v8")]
pub type __vector_layout_PatternMap_allocator_PatternMap =
    __Cr___vector_layout_98835<PatternMap, allocator<PatternMap>>;

#[cfg(feature = "v8")]
pub type __vector_layout_b2e8 =
    __Cr___vector_layout_98835<SharedFunctionInfoAndCount, allocator<SharedFunctionInfoAndCount>>;

#[cfg(feature = "unittests")]
pub type __vector_layout_SnapshotScopeId_1170 = __Cr___vector_layout_98835<SnapshotScopeId, allocator<SnapshotScopeId>>;

#[cfg(feature = "unittests")]
pub type __vector_layout_4d9c =
    __Cr___vector_layout_98835<*mut SnapshotSourceScopeData, allocator<*mut SnapshotSourceScopeData>>;

#[cfg(feature = "unittests")]
pub type __vector_layout_a0bf = __Cr___vector_layout_98835<SnapshotSourceScopeData, allocator<SnapshotSourceScopeData>>;

#[cfg(feature = "unittests")]
pub type __vector_layout_17a7 =
    __Cr___vector_layout_98835<*mut TracedReferenceWrapper, allocator<*mut TracedReferenceWrapper>>;

#[cfg(feature = "unittests")]
pub type __vector_layout_91fb = __Cr___vector_layout_98835<VariableDefinition, allocator<VariableDefinition>>;

#[cfg(feature = "v8")]
pub type __vector_layout_d164 = __Cr___vector_layout_98835<
    AllocationCounter_AllocationObserverCounter,
    allocator<AllocationCounter_AllocationObserverCounter>,
>;

#[cfg(feature = "v8")]
pub type __vector_layout_4798 =
    __Cr___vector_layout_98835<*mut AllocationTraceNode, allocator<*mut AllocationTraceNode>>;

#[cfg(feature = "v8")]
pub type __vector_layout_FunctionInfo_ptr_5c7a =
    __Cr___vector_layout_98835<*mut AllocationTracker_FunctionInfo, allocator<*mut AllocationTracker_FunctionInfo>>;

#[cfg(feature = "v8")]
pub type __vector_layout_a56c = __Cr___vector_layout_98835<
    BackgroundMergeTask_NewCompiledDataForCachedSfi,
    allocator<BackgroundMergeTask_NewCompiledDataForCachedSfi>,
>;

#[cfg(feature = "v8")]
pub type __vector_layout_BreakLocation_01be = __Cr___vector_layout_98835<
    crate::src::debug::debug::BreakLocation,
    allocator<crate::src::debug::debug::BreakLocation>,
>;

#[cfg(feature = "v8")]
pub type __vector_layout_218b =
    __Cr___vector_layout_98835<BuiltinsSorter_BuiltinDensitySlot, allocator<BuiltinsSorter_BuiltinDensitySlot>>;

#[cfg(feature = "v8")]
pub type __Cr___vector_layout_Chunk_allocator_Chunk_ecc1a =
    __Cr___vector_layout_98835<ChunkedStream_Chunk<u8>, allocator<ChunkedStream_Chunk<u8>>>;

#[cfg(feature = "v8")]
pub type __Cr___vector_layout_Chunk_allocator_Chunk_22afc =
    __Cr___vector_layout_98835<ChunkedStream_Chunk<u16>, allocator<ChunkedStream_Chunk<u16>>>;

#[cfg(feature = "v8")]
pub type __vector_layout_Cluster_ptr_24e7 = __Cr___vector_layout_98835<*mut Cluster, allocator<*mut Cluster>>;

#[cfg(feature = "v8")]
pub type __vector_layout_CodeCommentEntry_ca72 =
    __Cr___vector_layout_98835<CodeCommentEntry, allocator<CodeCommentEntry>>;

#[cfg(feature = "v8")]
pub type __vector_layout_CodeEntry_ptr_4619 = __Cr___vector_layout_98835<*mut CodeEntry, allocator<*mut CodeEntry>>;

#[cfg(feature = "v8")]
pub type __vector_layout_7dac = __Cr___vector_layout_98835<CodeEntryAndPosition, allocator<CodeEntryAndPosition>>;

#[cfg(feature = "tests")]
pub type __Cr___vector_layout_Chunk_allocator_Chunk_22df6 =
    __Cr___vector_layout_98835<Collector_Chunk<i8>, allocator<Collector_Chunk<i8>>>;

#[cfg(feature = "unittests")]
pub type __Cr___vector_layout_Chunk_allocator_Chunk_ffe17 =
    __Cr___vector_layout_98835<Collector_Chunk<i32>, allocator<Collector_Chunk<i32>>>;

#[cfg(feature = "v8")]
pub type __vector_layout_b829 = __Cr___vector_layout_98835<ContextWorklistPair, allocator<ContextWorklistPair>>;

#[cfg(feature = "v8")]
pub type __vector_layout_CoverageBlock_ddf2 = __Cr___vector_layout_98835<CoverageBlock, allocator<CoverageBlock>>;

#[cfg(feature = "v8")]
pub type __vector_layout_CoverageFunction_b168 =
    __Cr___vector_layout_98835<CoverageFunction, allocator<CoverageFunction>>;

#[cfg(feature = "v8")]
pub type __vector_layout_CoverageScript_bc35 = __Cr___vector_layout_98835<CoverageScript, allocator<CoverageScript>>;

#[cfg(feature = "v8")]
pub type __vector_layout_f9b4 = __Cr___vector_layout_98835<
    DebugEvaluate_ContextBuilder_ContextChainElement,
    allocator<DebugEvaluate_ContextBuilder_ContextChainElement>,
>;

#[cfg(feature = "v8")]
pub type __vector_layout_e55f =
    __Cr___vector_layout_98835<DeferredFinalizationJobData, allocator<DeferredFinalizationJobData>>;

#[cfg(feature = "v8")]
pub type __vector_layout_4b24 = __Cr___vector_layout_98835<DeoptimizationLiteral, allocator<DeoptimizationLiteral>>;

#[cfg(feature = "v8")]
pub type __vector_layout_0dcb =
    __Cr___vector_layout_98835<Deoptimizer_ValueToMaterialize, allocator<Deoptimizer_ValueToMaterialize>>;

#[cfg(feature = "v8")]
pub type __vector_layout_4190 = __Cr___vector_layout_98835<
    Deserializer_UnresolvedForwardRef<Isolate>,
    allocator<Deserializer_UnresolvedForwardRef<Isolate>>,
>;

#[cfg(feature = "v8")]
pub type __vector_layout_7df1 = __Cr___vector_layout_98835<
    Deserializer_UnresolvedForwardRef<LocalIsolate>,
    allocator<Deserializer_UnresolvedForwardRef<LocalIsolate>>,
>;

#[cfg(feature = "v8")]
pub type __vector_layout_b504 =
    __Cr___vector_layout_98835<DirectHandleUnchecked<AccessorInfo>, allocator<DirectHandleUnchecked<AccessorInfo>>>;

#[cfg(feature = "v8")]
pub type __vector_layout_fd9d =
    __Cr___vector_layout_98835<DirectHandleUnchecked<AccessorPair>, allocator<DirectHandleUnchecked<AccessorPair>>>;

#[cfg(feature = "v8")]
pub type __vector_layout_6d01 =
    __Cr___vector_layout_98835<DirectHandleUnchecked<BigInt>, allocator<DirectHandleUnchecked<BigInt>>>;

#[cfg(feature = "v8")]
pub type __vector_layout_6c2b = __Cr___vector_layout_98835<
    DirectHandleUnchecked<ExposedTrustedObject>,
    allocator<DirectHandleUnchecked<ExposedTrustedObject>>,
>;

#[cfg(feature = "v8")]
pub type __vector_layout_6571 =
    __Cr___vector_layout_98835<DirectHandleUnchecked<FeedbackCell>, allocator<DirectHandleUnchecked<FeedbackCell>>>;

#[cfg(feature = "v8")]
pub type __vector_layout_0afb =
    __Cr___vector_layout_98835<DirectHandleUnchecked<FeedbackVector>, allocator<DirectHandleUnchecked<FeedbackVector>>>;

#[cfg(feature = "cctest")]
pub type __vector_layout_e3ad =
    __Cr___vector_layout_98835<DirectHandleUnchecked<FixedArray>, allocator<DirectHandleUnchecked<FixedArray>>>;

#[cfg(feature = "v8")]
pub type __vector_layout_a550 = __Cr___vector_layout_98835<
    DirectHandleUnchecked<FunctionTemplateInfo>,
    allocator<DirectHandleUnchecked<FunctionTemplateInfo>>,
>;

#[cfg(feature = "unittests")]
pub type __vector_layout_174d =
    __Cr___vector_layout_98835<DirectHandleUnchecked<HeapNumber>, allocator<DirectHandleUnchecked<HeapNumber>>>;

#[cfg(feature = "v8")]
pub type __vector_layout_0c69 =
    __Cr___vector_layout_98835<DirectHandleUnchecked<HeapObject>, allocator<DirectHandleUnchecked<HeapObject>>>;

#[cfg(feature = "v8")]
pub type __vector_layout_e025 = __Cr___vector_layout_98835<
    DirectHandleUnchecked<InstructionStream>,
    allocator<DirectHandleUnchecked<InstructionStream>>,
>;

#[cfg(feature = "v8")]
pub type __vector_layout_77fc = __Cr___vector_layout_98835<
    DirectHandleUnchecked<InterceptorInfo>,
    allocator<DirectHandleUnchecked<InterceptorInfo>>,
>;

#[cfg(feature = "v8")]
pub type __vector_layout_f444 = __Cr___vector_layout_98835<
    DirectHandleUnchecked<InternalizedString>,
    allocator<DirectHandleUnchecked<InternalizedString>>,
>;

#[cfg(feature = "testing")]
pub type __vector_layout_1e46 =
    __Cr___vector_layout_98835<DirectHandleUnchecked<JSFunction>, allocator<DirectHandleUnchecked<JSFunction>>>;

#[cfg(feature = "v8")]
pub type __vector_layout_8669 = __Cr___vector_layout_98835<
    DirectHandleUnchecked<JSMessageObject>,
    allocator<DirectHandleUnchecked<JSMessageObject>>,
>;

#[cfg(feature = "unittests")]
pub type __vector_layout_5b80 =
    __Cr___vector_layout_98835<DirectHandleUnchecked<JSObject>, allocator<DirectHandleUnchecked<JSObject>>>;

#[cfg(feature = "v8")]
pub type __vector_layout_e420 =
    __Cr___vector_layout_98835<DirectHandleUnchecked<JSPromise>, allocator<DirectHandleUnchecked<JSPromise>>>;

#[cfg(feature = "v8")]
pub type __vector_layout_60cb =
    __Cr___vector_layout_98835<DirectHandleUnchecked<JSReceiver>, allocator<DirectHandleUnchecked<JSReceiver>>>;

#[cfg(feature = "v8")]
pub type __vector_layout_ce68 =
    __Cr___vector_layout_98835<DirectHandleUnchecked<Map>, allocator<DirectHandleUnchecked<Map>>>;

#[cfg(feature = "v8")]
pub type __vector_layout_c692 = __Cr___vector_layout_98835<
    DirectHandleUnchecked<crate::src::objects::objects::Object>,
    allocator<DirectHandleUnchecked<crate::src::objects::objects::Object>>,
>;

#[cfg(feature = "v8")]
pub type __vector_layout_e7e8 = __Cr___vector_layout_98835<
    DirectHandleUnchecked<crate::src::objects::script::Script>,
    allocator<DirectHandleUnchecked<crate::src::objects::script::Script>>,
>;

#[cfg(feature = "v8")]
pub type __vector_layout_0215 = __Cr___vector_layout_98835<
    DirectHandleUnchecked<SourceTextModule>,
    allocator<DirectHandleUnchecked<SourceTextModule>>,
>;

#[cfg(feature = "v8")]
pub type __vector_layout_9f4b = __Cr___vector_layout_98835<
    DirectHandleUnchecked<crate::src::objects::string::String_>,
    allocator<DirectHandleUnchecked<crate::src::objects::string::String_>>,
>;

#[cfg(feature = "v8")]
pub type __vector_layout_e70a = __Cr___vector_layout_98835<
    DirectHandleUnchecked<crate::src::wasm::wasm_objects::WasmModuleObject>,
    allocator<DirectHandleUnchecked<crate::src::wasm::wasm_objects::WasmModuleObject>>,
>;

#[cfg(feature = "v8")]
pub type __vector_layout_30d9 =
    __Cr___vector_layout_98835<DirectHandleUnchecked<WasmTagObject>, allocator<DirectHandleUnchecked<WasmTagObject>>>;

#[cfg(feature = "v8")]
pub type __vector_layout_6711 =
    __Cr___vector_layout_98835<EmbeddedData_BuiltinLookupEntry, allocator<EmbeddedData_BuiltinLookupEntry>>;

#[cfg(feature = "v8")]
pub type __vector_layout_e7c6 =
    __Cr___vector_layout_98835<EmbeddedData_LayoutDescription, allocator<EmbeddedData_LayoutDescription>>;

#[cfg(feature = "v8")]
pub type __Cr___vector_layout_Edge_allocator_Edge_3875e =
    __Cr___vector_layout_98835<EmbedderGraphImpl_Edge, allocator<EmbedderGraphImpl_Edge>>;

#[cfg(feature = "v8")]
pub type __vector_layout_b074 = __Cr___vector_layout_98835<EntrySourceLocation, allocator<EntrySourceLocation>>;

#[cfg(feature = "v8")]
pub type __vector_layout_0df9 = __Cr___vector_layout_98835<ExternalPointerSlot, allocator<ExternalPointerSlot>>;

#[cfg(feature = "unittests")]
pub type __vector_layout_FeedbackSlot_23a9 = __Cr___vector_layout_98835<FeedbackSlot, allocator<FeedbackSlot>>;

#[cfg(feature = "v8")]
pub type __vector_layout_4664 =
    __Cr___vector_layout_98835<FinalizeUnoptimizedCompilationData, allocator<FinalizeUnoptimizedCompilationData>>;

#[cfg(feature = "v8")]
pub type __vector_layout_Flag_ptr_allocator_Flag_ptr = __Cr___vector_layout_98835<*mut Flag, allocator<*mut Flag>>;

#[cfg(feature = "v8")]
pub type __vector_layout_Flag_allocator_Flag = __Cr___vector_layout_98835<Flag, allocator<Flag>>;

#[cfg(feature = "unittests")]
pub type __vector_layout_FlagAndName_f2ff = __Cr___vector_layout_98835<FlagAndName, allocator<FlagAndName>>;

#[cfg(feature = "unittests")]
pub type __vector_layout_Float32_allocator_Float32 = __Cr___vector_layout_98835<Float32, allocator<Float32>>;

#[cfg(feature = "v8")]
pub type __vector_layout_e170 = __Cr___vector_layout_98835<*mut FunctionLiteral, allocator<*mut FunctionLiteral>>;

#[cfg(feature = "v8")]
pub type __vector_layout_CallbackData_8fed =
    __Cr___vector_layout_98835<GCCallbacks_CallbackData, allocator<GCCallbacks_CallbackData>>;

#[cfg(feature = "v8")]
pub type __vector_layout_CallbackData_2651 =
    __Cr___vector_layout_98835<GCCallbacksInSafepoint_CallbackData, allocator<GCCallbacksInSafepoint_CallbackData>>;

#[cfg(feature = "v8")]
pub type __Cr___vector_layout_Node_ptr_allocator_Node_ptr_87fb6 =
    __Cr___vector_layout_98835<*mut GlobalHandles_Node, allocator<*mut GlobalHandles_Node>>;

#[cfg(feature = "v8")]
pub type __vector_layout_8ead =
    __Cr___vector_layout_98835<GlobalHandles_PendingPhantomCallback, allocator<GlobalHandles_PendingPhantomCallback>>;

#[cfg(feature = "v8")]
pub type __vector_layout_90be = __Cr___vector_layout_98835<Handle<BytecodeArray>, allocator<Handle<BytecodeArray>>>;

#[cfg(feature = "v8")]
pub type __vector_layout_Handle_Code_57c3 = __Cr___vector_layout_98835<Handle<Code>, allocator<Handle<Code>>>;

#[cfg(feature = "unittests")]
pub type __vector_layout_1de2 = __Cr___vector_layout_98835<Handle<FixedArray>, allocator<Handle<FixedArray>>>;

#[cfg(feature = "unittests")]
pub type __vector_layout_f007 = __Cr___vector_layout_98835<Handle<HeapNumber>, allocator<Handle<HeapNumber>>>;

#[cfg(feature = "v8")]
pub type __vector_layout_a961 = __Cr___vector_layout_98835<Handle<HeapObject>, allocator<Handle<HeapObject>>>;

#[cfg(feature = "unittests")]
pub type __vector_layout_Handle_JSArray_1954 = __Cr___vector_layout_98835<Handle<JSArray>, allocator<Handle<JSArray>>>;

#[cfg(feature = "v8")]
pub type __vector_layout_43e3 = __Cr___vector_layout_98835<Handle<JSFunction>, allocator<Handle<JSFunction>>>;

#[cfg(feature = "v8")]
pub type __vector_layout_Handle_JSObject_ae24 =
    __Cr___vector_layout_98835<Handle<JSObject>, allocator<Handle<JSObject>>>;

#[cfg(feature = "v8")]
pub type __vector_layout_028b = __Cr___vector_layout_98835<Handle<JSTypedArray>, allocator<Handle<JSTypedArray>>>;

#[cfg(feature = "unittests")]
pub type __vector_layout_Handle_Map_allocator_Handle_Map =
    __Cr___vector_layout_98835<Handle<Map>, allocator<Handle<Map>>>;

#[cfg(feature = "tests")]
pub type __vector_layout_Handle_Name_fedb = __Cr___vector_layout_98835<Handle<Name>, allocator<Handle<Name>>>;

#[cfg(feature = "v8")]
pub type __vector_layout_b8f6 = __Cr___vector_layout_98835<Handle<NativeContext>, allocator<Handle<NativeContext>>>;

#[cfg(feature = "v8")]
pub type __vector_layout_Handle_Object_091b = __Cr___vector_layout_98835<
    Handle<crate::src::objects::objects::Object>,
    allocator<Handle<crate::src::objects::objects::Object>>,
>;

#[cfg(feature = "v8")]
pub type __vector_layout_c76b = __Cr___vector_layout_98835<Handle<PrototypeInfo>, allocator<Handle<PrototypeInfo>>>;

#[cfg(feature = "v8")]
pub type __vector_layout_Handle_ScopeInfo_015c =
    __Cr___vector_layout_98835<Handle<ScopeInfo>, allocator<Handle<ScopeInfo>>>;

#[cfg(feature = "v8")]
pub type __vector_layout_Handle_Script_6290 = __Cr___vector_layout_98835<
    Handle<crate::src::objects::script::Script>,
    allocator<Handle<crate::src::objects::script::Script>>,
>;

#[cfg(feature = "v8")]
pub type __vector_layout_79d6 =
    __Cr___vector_layout_98835<Handle<SharedFunctionInfo>, allocator<Handle<SharedFunctionInfo>>>;

#[cfg(feature = "unittests")]
pub type __vector_layout_Handle_String__8d92 = __Cr___vector_layout_98835<
    Handle<crate::src::objects::string::String_>,
    allocator<Handle<crate::src::objects::string::String_>>,
>;

#[cfg(feature = "v8")]
pub type __vector_layout_d4cb =
    __Cr___vector_layout_98835<Handle<Union_JSObject_bc8a>, allocator<Handle<Union_JSObject_bc8a>>>;

#[cfg(feature = "unittests")]
pub type __vector_layout_06bf =
    __Cr___vector_layout_98835<Handle<WasmExportedFunction>, allocator<Handle<WasmExportedFunction>>>;

#[cfg(feature = "tests")]
pub type __vector_layout_HeapEntry_ptr_2de6 = __Cr___vector_layout_98835<*mut HeapEntry, allocator<*mut HeapEntry>>;

#[cfg(feature = "v8")]
pub type __vector_layout_e805 = __Cr___vector_layout_98835<*mut HeapGraphEdge, allocator<*mut HeapGraphEdge>>;

#[cfg(feature = "v8")]
pub type __vector_layout_12e4 =
    __Cr___vector_layout_98835<*mut HeapObjectAllocationTracker, allocator<*mut HeapObjectAllocationTracker>>;

#[cfg(feature = "v8")]
pub type __vector_layout_EntryInfo_allocator_EntryInfo =
    __Cr___vector_layout_98835<HeapObjectsMap_EntryInfo, allocator<HeapObjectsMap_EntryInfo>>;

#[cfg(feature = "v8")]
pub type __vector_layout_TimeInterval_b44d =
    __Cr___vector_layout_98835<HeapObjectsMap_TimeInterval, allocator<HeapObjectsMap_TimeInterval>>;

#[cfg(feature = "v8")]
pub type __vector_layout_ICInfo_allocator_ICInfo = __Cr___vector_layout_98835<ICInfo, allocator<ICInfo>>;

#[cfg(feature = "v8")]
pub type __vector_layout_IsCompiledScope_4cd7 = __Cr___vector_layout_98835<IsCompiledScope, allocator<IsCompiledScope>>;

#[cfg(feature = "v8")]
pub type __vector_layout_Isolate_ptr_451c = __Cr___vector_layout_98835<*mut Isolate, allocator<*mut Isolate>>;

#[cfg(feature = "v8")]
pub type __vector_layout_JsonContinuation_406d =
    __Cr___vector_layout_98835<JsonParser_JsonContinuation<u8>, allocator<JsonParser_JsonContinuation<u8>>>;

#[cfg(feature = "v8")]
pub type __vector_layout_JsonContinuation_6ad2 =
    __Cr___vector_layout_98835<JsonParser_JsonContinuation<u16>, allocator<JsonParser_JsonContinuation<u16>>>;

#[cfg(feature = "v8")]
pub type __vector_layout_JumpInfo_allocator_JumpInfo =
    __Cr___vector_layout_98835<JumpOptimizationInfo_JumpInfo, allocator<JumpOptimizationInfo_JumpInfo>>;

#[cfg(feature = "v8")]
pub type __vector_layout_5184 = __Cr___vector_layout_98835<JumpTableInfoEntry, allocator<JumpTableInfoEntry>>;

#[cfg(feature = "mksnapshot")]
pub type __Cr___vector_layout_LabelInfo_allocator_LabelInfo_0e6c6 =
    __Cr___vector_layout_98835<LabelInfo, allocator<LabelInfo>>;

#[cfg(feature = "v8")]
pub type __vector_layout_LargePage_ptr_db14 = __Cr___vector_layout_98835<*mut LargePage, allocator<*mut LargePage>>;

#[cfg(feature = "v8")]
pub type __vector_layout_Job_ptr_allocator_Job_ptr =
    __Cr___vector_layout_98835<*mut LazyCompileDispatcher_Job, allocator<*mut LazyCompileDispatcher_Job>>;

#[cfg(feature = "v8")]
pub type __vector_layout_630a = __Cr___vector_layout_98835<LocalUnchecked<Array>, allocator<LocalUnchecked<Array>>>;

#[cfg(feature = "v8")]
pub type __vector_layout_b2b2 = __Cr___vector_layout_98835<LocalUnchecked<Context>, allocator<LocalUnchecked<Context>>>;

#[cfg(feature = "unittests")]
pub type __vector_layout_c974 = __Cr___vector_layout_98835<
    LocalUnchecked<crate::include::v8_data::FixedArray>,
    allocator<LocalUnchecked<crate::include::v8_data::FixedArray>>,
>;

#[cfg(feature = "v8")]
pub type __vector_layout_59b4 = __Cr___vector_layout_98835<LocalUnchecked<Message>, allocator<LocalUnchecked<Message>>>;

#[cfg(feature = "v8")]
pub type __vector_layout_8f6e = __Cr___vector_layout_98835<LocalUnchecked<Module>, allocator<LocalUnchecked<Module>>>;

#[cfg(feature = "v8")]
pub type __vector_layout_8e62 = __Cr___vector_layout_98835<
    LocalUnchecked<crate::include::v8_primitive::Name>,
    allocator<LocalUnchecked<crate::include::v8_primitive::Name>>,
>;

#[cfg(feature = "v8")]
pub type __vector_layout_13d1 = __Cr___vector_layout_98835<LocalUnchecked<Object>, allocator<LocalUnchecked<Object>>>;

#[cfg(feature = "v8")]
pub type __vector_layout_855b = __Cr___vector_layout_98835<
    LocalUnchecked<crate::include::v8_value::Value>,
    allocator<LocalUnchecked<crate::include::v8_value::Value>>,
>;

#[cfg(feature = "v8")]
pub type __vector_layout_6ab0 = __Cr___vector_layout_98835<*mut LogEventListener, allocator<*mut LogEventListener>>;

#[cfg(feature = "v8")]
pub type __vector_layout_MachineType_c7ed = __Cr___vector_layout_98835<MachineType, allocator<MachineType>>;

#[cfg(feature = "v8")]
pub type __vector_layout_a3c3 = __Cr___vector_layout_98835<MaybeObjectHandle, allocator<MaybeObjectHandle>>;

#[cfg(feature = "v8")]
pub type __vector_layout_8573 =
    __Cr___vector_layout_98835<MemoryPool_PooledVirtualMemory, allocator<MemoryPool_PooledVirtualMemory>>;

#[cfg(feature = "unittests")]
pub type __vector_layout_5b66 =
    __Cr___vector_layout_98835<MicrotaskQueueTestConfig, allocator<MicrotaskQueueTestConfig>>;

#[cfg(feature = "v8")]
pub type __vector_layout_0c07 = __Cr___vector_layout_98835<*mut MigrationObserver, allocator<*mut MigrationObserver>>;

#[cfg(feature = "v8")]
pub type __vector_layout_MutablePage_ptr_bcde =
    __Cr___vector_layout_98835<*mut MutablePage, allocator<*mut MutablePage>>;

#[cfg(feature = "v8")]
pub type __vector_layout_NormalPage_ptr_7f89 = __Cr___vector_layout_98835<
    *mut crate::src::heap::normal_page::NormalPage,
    allocator<*mut crate::src::heap::normal_page::NormalPage>,
>;

#[cfg(feature = "v8")]
pub type __vector_layout_NumberFormatSpan_fe15 =
    __Cr___vector_layout_98835<NumberFormatSpan, allocator<NumberFormatSpan>>;

#[cfg(feature = "v8")]
pub type __vector_layout_ObjectData_allocator_ObjectData =
    __Cr___vector_layout_98835<ObjectStats_ObjectData, allocator<ObjectStats_ObjectData>>;

#[cfg(feature = "v8")]
pub type __vector_layout_f08e = __Cr___vector_layout_98835<
    OptimizedCompilationInfo_InlinedFunctionHolder,
    allocator<OptimizedCompilationInfo_InlinedFunctionHolder>,
>;

#[cfg(feature = "unittests")]
pub type __vector_layout_ParkedThread_ptr_0003 =
    __Cr___vector_layout_98835<*mut ParkedThread, allocator<*mut ParkedThread>>;

#[cfg(feature = "v8")]
pub type __vector_layout_Declaration_1c61 = __Cr___vector_layout_98835<
    ParserBase_DeclarationParsingResult_Declaration<Parser, *mut crate::src::ast::ast::Expression>,
    __Cr_allocator_Declaration_7de0e,
>;

#[cfg(feature = "v8")]
pub type __vector_layout_Declaration_100f = __Cr___vector_layout_98835<
    ParserBase_DeclarationParsingResult_Declaration<PreParser, PreParserExpression>,
    __Cr_allocator_Declaration_6afc9,
>;

#[cfg(feature = "v8")]
pub type __vector_layout_21a0 = __Cr___vector_layout_98835<PerClientSafepointData, allocator<PerClientSafepointData>>;

#[cfg(feature = "v8")]
pub type __vector_layout_6aff = __Cr___vector_layout_98835<PinnedObjectEntry, allocator<PinnedObjectEntry>>;

#[cfg(feature = "v8")]
pub type __vector_layout_PooledPage_allocator_PooledPage =
    __Cr___vector_layout_98835<PooledPage, allocator<PooledPage>>;

#[cfg(feature = "v8")]
pub type __vector_layout_Position_allocator_Position = __Cr___vector_layout_98835<Position, allocator<Position>>;

#[cfg(feature = "unittests")]
pub type __vector_layout_0998 = __Cr___vector_layout_98835<PositionTableEntry, allocator<PositionTableEntry>>;

#[cfg(feature = "v8")]
pub type __vector_layout_PrivateMember_85ae = __Cr___vector_layout_98835<PrivateMember, allocator<PrivateMember>>;

#[cfg(feature = "v8")]
pub type __vector_layout_ProfileNode_ptr_0432 =
    __Cr___vector_layout_98835<*mut ProfileNode, allocator<*mut ProfileNode>>;

#[cfg(feature = "v8")]
pub type __vector_layout_68b4 = __Cr___vector_layout_98835<PropertyDescriptor, allocator<PropertyDescriptor>>;

#[cfg(feature = "unittests")]
pub type __vector_layout_PropertyDetails_002f = __Cr___vector_layout_98835<PropertyDetails, allocator<PropertyDetails>>;

#[cfg(feature = "v8")]
pub type __vector_layout_10aa = __Cr___vector_layout_98835<
    ReadOnlyArtifacts_ExternalPointerRegistryEntry,
    allocator<ReadOnlyArtifacts_ExternalPointerRegistryEntry>,
>;

#[cfg(feature = "v8")]
pub type __vector_layout_c757 = __Cr___vector_layout_98835<
    ReadOnlyArtifacts_TrustedPointerRegistryEntry,
    allocator<ReadOnlyArtifacts_TrustedPointerRegistryEntry>,
>;

#[cfg(feature = "v8")]
pub type __vector_layout_ReadOnlyPage_ptr_9150 =
    __Cr___vector_layout_98835<*mut ReadOnlyPage, allocator<*mut ReadOnlyPage>>;

#[cfg(feature = "cctest")]
pub type __vector_layout_SymbolVectorElem_3c05 =
    __Cr___vector_layout_98835<RegexParser_SymbolVectorElem, allocator<RegexParser_SymbolVectorElem>>;

#[cfg(feature = "unittests")]
pub type __vector_layout_Register_allocator_Register = __Cr___vector_layout_98835<Register, allocator<Register>>;

#[cfg(feature = "unittests")]
pub type __vector_layout_790f = __Cr___vector_layout_98835<*mut RunningThread, allocator<*mut RunningThread>>;

#[cfg(feature = "v8")]
pub type __Cr___vector_layout_Scope_ptr_allocator_Scope_ptr_5890c =
    __Cr___vector_layout_98835<*mut crate::src::ast::scopes::Scope, allocator<*mut crate::src::ast::scopes::Scope>>;

#[cfg(feature = "unittests")]
pub type __vector_layout_Segment_ptr_9327 = __Cr___vector_layout_98835<*mut Segment, allocator<*mut Segment>>;

#[cfg(feature = "v8")]
pub type __Cr___vector_layout_Segment_allocator_Segment_148af = __Cr___vector_layout_98835<
    SegmentedTable_Segment<CppHeapPointerTableEntry, 536870912>,
    __Cr_allocator_Segment_396e8,
>;

#[cfg(feature = "v8")]
pub type __Cr___vector_layout_Segment_allocator_Segment_80dfc = __Cr___vector_layout_98835<
    SegmentedTable_Segment<ExternalPointerTableEntry, 536870912>,
    __Cr_allocator_Segment_030b8,
>;

#[cfg(feature = "v8")]
pub type __Cr___vector_layout_Segment_allocator_Segment_04b95 =
    __Cr___vector_layout_98835<SegmentedTable_Segment<JSDispatchEntry, 536870912>, __Cr_allocator_Segment_87a5c>;

#[cfg(feature = "v8")]
pub type __Cr___vector_layout_Segment_allocator_Segment_eedb0 = __Cr___vector_layout_98835<
    SegmentedTable_Segment<TrustedPointerTableEntry, 67108864>,
    __Cr_allocator_Segment_15938,
>;

#[cfg(feature = "unittests")]
pub type __vector_layout_SegmentBase_6766 =
    __Cr___vector_layout_98835<SegmentedTableBase_SegmentBase, allocator<SegmentedTableBase_SegmentBase>>;

#[cfg(feature = "v8")]
pub type __vector_layout_Stream_allocator_Stream = __Cr___vector_layout_98835<
    SegmentsIterator_Segment_CompactionResult_Stream,
    allocator<SegmentsIterator_Segment_CompactionResult_Stream>,
>;

#[cfg(feature = "v8")]
pub type __vector_layout_aeb4 =
    __Cr___vector_layout_98835<SerializeEmbedderFieldsCallback, allocator<SerializeEmbedderFieldsCallback>>;

#[cfg(feature = "v8")]
pub type __vector_layout_BackrefLocation_c275 =
    __Cr___vector_layout_98835<Serializer_BackrefLocation, allocator<Serializer_BackrefLocation>>;

#[cfg(feature = "unittests")]
pub type __vector_layout_Simd128_allocator_Simd128 = __Cr___vector_layout_98835<Simd128, allocator<Simd128>>;

#[cfg(feature = "v8")]
pub type __vector_layout_68ef = __Cr___vector_layout_98835<
    SnapshotCreatorImpl_SerializableContext,
    allocator<SnapshotCreatorImpl_SerializableContext>,
>;

#[cfg(feature = "v8")]
pub type __vector_layout_SnapshotData_ptr_4cdf =
    __Cr___vector_layout_98835<*mut SnapshotData, allocator<*mut SnapshotData>>;

#[cfg(feature = "v8")]
pub type __vector_layout_5223 = __Cr___vector_layout_98835<SourcePositionInfo, allocator<SourcePositionInfo>>;

#[cfg(feature = "v8")]
pub type __vector_layout_1156 = __Cr___vector_layout_98835<
    SourcePositionTable_SourcePositionTuple,
    allocator<SourcePositionTable_SourcePositionTuple>,
>;

#[cfg(feature = "v8")]
pub type __vector_layout_SourceScopeInfo_e623 = __Cr___vector_layout_98835<SourceScopeInfo, allocator<SourceScopeInfo>>;

#[cfg(feature = "v8")]
pub type __vector_layout_SourceScopeUse_2ddf = __Cr___vector_layout_98835<SourceScopeUse, allocator<SourceScopeUse>>;

#[cfg(feature = "v8")]
pub type __vector_layout_fe6c =
    __Cr___vector_layout_98835<Sweeper_ConcurrentMajorSweeper, allocator<Sweeper_ConcurrentMajorSweeper>>;

#[cfg(feature = "v8")]
pub type __vector_layout_83ee =
    __Cr___vector_layout_98835<Sweeper_ConcurrentMinorSweeper, allocator<Sweeper_ConcurrentMinorSweeper>>;

#[cfg(feature = "v8")]
pub type __vector_layout_Tagged_Context_8a06 = __Cr___vector_layout_98835<
    internal_Tagged_c3d49<crate::src::objects::contexts::Context, Tagged_HeapObject>,
    allocator_Tagged_Context,
>;

#[cfg(feature = "unittests")]
pub type __vector_layout_3f38 =
    __Cr___vector_layout_98835<internal_Tagged_c3d49<FixedArray, Tagged_HeapObject>, allocator_Tagged_FixedArray>;

#[cfg(feature = "v8")]
pub type __vector_layout_868b = __Cr___vector_layout_98835<Tagged_HeapObject, allocator<Tagged_HeapObject>>;

#[cfg(feature = "v8")]
pub type __vector_layout_Tagged_Object_7187 = __Cr___vector_layout_98835<Tagged_Object, allocator<Tagged_Object>>;

#[cfg(feature = "v8")]
pub type __vector_layout_109d = __Cr___vector_layout_98835<
    internal_Tagged_c3d49<SharedFunctionInfo, Tagged_HeapObject>,
    allocator_Tagged_SharedFunctionInfo,
>;

#[cfg(feature = "v8")]
pub type __vector_layout_a60f =
    __Cr___vector_layout_98835<internal_Tagged_c3d49<WeakArrayList, Tagged_HeapObject>, allocator_Tagged_WeakArrayList>;

#[cfg(feature = "v8")]
pub type __vector_layout_bd08 = __Cr___vector_layout_98835<TaggedImpl<1, usize>, allocator_TaggedImpl_1_usize>;

#[cfg(feature = "v8")]
pub type __vector_layout_5f6f = __Cr___vector_layout_98835<*mut TracedNodeBlock, allocator<*mut TracedNodeBlock>>;

#[cfg(feature = "v8")]
pub type __vector_layout_iterator_allocator_iterator =
    __Cr___vector_layout_98835<TranslatedFrame_iterator, allocator<TranslatedFrame_iterator>>;

#[cfg(feature = "v8")]
pub type __vector_layout_ObjectPosition_4ca0 =
    __Cr___vector_layout_98835<TranslatedState_ObjectPosition, allocator<TranslatedState_ObjectPosition>>;

#[cfg(feature = "v8")]
pub type __vector_layout_8791 =
    __Cr___vector_layout_98835<*mut TrustedPointerTableEntry, allocator<*mut TrustedPointerTableEntry>>;

#[cfg(feature = "v8")]
pub type __vector_layout_TypedSlot_allocator_TypedSlot =
    __Cr___vector_layout_98835<TypedSlots_TypedSlot, allocator<TypedSlots_TypedSlot>>;

#[cfg(feature = "v8")]
pub type __Cr___vector_layout_Chunk_allocator_Chunk_71fcd =
    __Cr___vector_layout_98835<Utf8ExternalStreamingStream_Chunk, allocator<Utf8ExternalStreamingStream_Chunk>>;

#[cfg(feature = "v8")]
pub type __vector_layout_Variable_ptr_13f5 = __Cr___vector_layout_98835<
    *mut crate::src::ast::variables::Variable,
    allocator<*mut crate::src::ast::variables::Variable>,
>;

#[cfg(feature = "v8")]
pub type __vector_layout_VirtualMemory_62da = __Cr___vector_layout_98835<VirtualMemory, allocator<VirtualMemory>>;

pub type __vector_layout_WasmCodePointer_c906 = __Cr___vector_layout_98835<WasmCodePointer, allocator<WasmCodePointer>>;

#[cfg(feature = "unittests")]
pub type __vector_layout_XMMRegister_82af = __Cr___vector_layout_98835<XMMRegister, allocator<XMMRegister>>;

#[cfg(feature = "v8")]
pub type __vector_layout_MarkingItem_bf17 = __Cr___vector_layout_98835<
    YoungGenerationRememberedSetsMarkingWorklist_MarkingItem,
    allocator<YoungGenerationRememberedSetsMarkingWorklist_MarkingItem>,
>;

#[cfg(feature = "v8")]
pub type __vector_layout_Zone_ptr_allocator_Zone_ptr = __Cr___vector_layout_98835<*mut Zone, allocator<*mut Zone>>;

#[cfg(feature = "v8")]
pub type __vector_layout_14b8 = __Cr___vector_layout_98835<BaselineCompilerTask, allocator<BaselineCompilerTask>>;

#[cfg(feature = "unittests")]
pub type __vector_layout_AllocatedOperand_c250 =
    __Cr___vector_layout_98835<AllocatedOperand, allocator<AllocatedOperand>>;

#[cfg(feature = "v8")]
pub type __vector_layout_BasicBlock_ptr_54f5 = __Cr___vector_layout_98835<*mut BasicBlock, allocator<*mut BasicBlock>>;

#[cfg(feature = "v8")]
pub type __vector_layout_CaseInfo_allocator_CaseInfo = __Cr___vector_layout_98835<CaseInfo, allocator<CaseInfo>>;

#[cfg(feature = "builtins")]
pub type __vector_layout_1819 = __Cr___vector_layout_98835<*mut CodeAssemblerLabel, allocator<*mut CodeAssemblerLabel>>;

#[cfg(feature = "v8")]
pub type __vector_layout_a1ed = __Cr___vector_layout_98835<
    *mut CodeAssemblerExceptionHandlerLabel,
    allocator<*mut CodeAssemblerExceptionHandlerLabel>,
>;

#[cfg(feature = "unittests")]
pub type __vector_layout_ConstantOperand_adf6 = __Cr___vector_layout_98835<ConstantOperand, allocator<ConstantOperand>>;

#[cfg(feature = "v8")]
pub type __Cr___vector_layout_Edge_allocator_Edge_90d46 = __Cr___vector_layout_98835<Edge, allocator<Edge>>;

#[cfg(feature = "unittests")]
pub type __vector_layout_ElementAccess_a1e6 = __Cr___vector_layout_98835<ElementAccess, allocator<ElementAccess>>;

#[cfg(feature = "unittests")]
pub type __vector_layout_FeedbackSource_ab6a = __Cr___vector_layout_98835<FeedbackSource, allocator<FeedbackSource>>;

#[cfg(feature = "unittests")]
pub type __vector_layout_1374 = __Cr___vector_layout_98835<InstructionOperand, allocator<InstructionOperand>>;

#[cfg(feature = "unittests")]
pub type __vector_layout_BlockCompletion_69ab = __Cr___vector_layout_98835<
    InstructionSequenceTest_BlockCompletion,
    allocator<InstructionSequenceTest_BlockCompletion>,
>;

#[cfg(feature = "unittests")]
pub type __vector_layout_LoopData_allocator_LoopData =
    __Cr___vector_layout_98835<InstructionSequenceTest_LoopData, allocator<InstructionSequenceTest_LoopData>>;

#[cfg(feature = "v8")]
pub type __vector_layout_MoveOperands_ptr_b037 =
    __Cr___vector_layout_98835<*mut MoveOperands, allocator<*mut MoveOperands>>;

#[cfg(feature = "v8")]
pub type __Cr___vector_layout_Node_ptr_allocator_Node_ptr_d5dc8 =
    __Cr___vector_layout_98835<*mut crate::src::compiler::node::Node, allocator<*mut crate::src::compiler::node::Node>>;

#[cfg(feature = "unittests")]
pub type __vector_layout_e5cb = __Cr___vector_layout_98835<PersistentMap_i32_i32, allocator<PersistentMap_i32_i32>>;

#[cfg(feature = "v8")]
pub type __vector_layout_Type_allocator_Type = __Cr___vector_layout_98835<
    crate::src::compiler::turbofan_types::Type,
    allocator<crate::src::compiler::turbofan_types::Type>,
>;

#[cfg(feature = "v8")]
pub type __vector_layout_StatsScope_ptr_e94d =
    __Cr___vector_layout_98835<*mut ZoneStats_StatsScope, allocator<*mut ZoneStats_StatsScope>>;

#[cfg(feature = "unittests")]
pub type __vector_layout_SharedOperator_c0fc = __Cr___vector_layout_98835<SharedOperator, allocator<SharedOperator>>;

#[cfg(feature = "unittests")]
pub type __vector_layout_SharedOperator_cad2 = __Cr___vector_layout_98835<
    crate::test_::unittests::compiler::js_operator_unittest::SharedOperator,
    allocator<crate::test_::unittests::compiler::js_operator_unittest::SharedOperator>,
>;

#[cfg(feature = "unittests")]
pub type __vector_layout_PureOperator_cc6d = __Cr___vector_layout_98835<PureOperator, allocator<PureOperator>>;

#[cfg(feature = "unittests")]
pub type __vector_layout_BinaryOperation_cc4a = __Cr___vector_layout_98835<BinaryOperation, allocator<BinaryOperation>>;

#[cfg(feature = "unittests")]
pub type __vector_layout_a4d5 =
    __Cr___vector_layout_98835<LoadWithToInt64Extension, allocator<LoadWithToInt64Extension>>;

#[cfg(feature = "unittests")]
pub type __vector_layout_MachInst2_allocator_MachInst2 = __Cr___vector_layout_98835<MachInst2, allocator<MachInst2>>;

#[cfg(feature = "unittests")]
pub type __vector_layout_MemoryAccess_b273 = __Cr___vector_layout_98835<MemoryAccess, allocator<MemoryAccess>>;

#[cfg(feature = "unittests")]
pub type __vector_layout_AddOrSub128_95d7 = __Cr___vector_layout_98835<AddOrSub128, allocator<AddOrSub128>>;

#[cfg(feature = "unittests")]
pub type __vector_layout_ArchShuffle_4de7 = __Cr___vector_layout_98835<ArchShuffle, allocator<ArchShuffle>>;

#[cfg(feature = "unittests")]
pub type __Cr___vector_layout_Block_ptr_allocator_Block_ptr_21da1 = __Cr___vector_layout_98835<
    *mut crate::src::compiler::turboshaft::graph::Block,
    allocator<*mut crate::src::compiler::turboshaft::graph::Block>,
>;

#[cfg(feature = "unittests")]
pub type __vector_layout_BoundedLoop_a9eb = __Cr___vector_layout_98835<BoundedLoop, allocator<BoundedLoop>>;

#[cfg(feature = "unittests")]
pub type __vector_layout_50de = __Cr___vector_layout_98835<BoundedPartialLoop, allocator<BoundedPartialLoop>>;

#[cfg(feature = "unittests")]
pub type __vector_layout_Float32Type_b10c = __Cr___vector_layout_98835<FloatType<32>, allocator<FloatType<32>>>;

#[cfg(feature = "unittests")]
pub type __vector_layout_Float64Type_6e1d = __Cr___vector_layout_98835<FloatType<64>, allocator<FloatType<64>>>;

#[cfg(feature = "v8")]
pub type __vector_layout_2ee3 = __Cr___vector_layout_98835<
    GraphBuildingNodeProcessor_GeneratorSplitEdge,
    allocator<GraphBuildingNodeProcessor_GeneratorSplitEdge>,
>;

#[cfg(feature = "unittests")]
pub type __vector_layout_OverflowBinopOp_789e = __Cr___vector_layout_98835<OverflowBinopOp, allocator<OverflowBinopOp>>;

#[cfg(feature = "unittests")]
pub type __vector_layout_faa3 = __Cr___vector_layout_98835<ShuffleWithZeroInput, allocator<ShuffleWithZeroInput>>;

#[cfg(feature = "unittests")]
pub type __vector_layout_SwizzleConstants_09b2 =
    __Cr___vector_layout_98835<SwizzleConstants, allocator<SwizzleConstants>>;

#[cfg(feature = "unittests")]
pub type __vector_layout_Word32Type_allocator_Word32Type =
    __Cr___vector_layout_98835<WordType<32>, allocator<WordType<32>>>;

#[cfg(feature = "unittests")]
pub type __vector_layout_Word64Type_allocator_Word64Type =
    __Cr___vector_layout_98835<WordType<64>, allocator<WordType<64>>>;

#[cfg(feature = "debug_helper")]
pub type __vector_layout_TypedObject_9409 = __Cr___vector_layout_98835<TypedObject, allocator<TypedObject>>;

#[cfg(feature = "unittests")]
pub type __vector_layout_RegisterTransfer_65aa = __Cr___vector_layout_98835<
    BytecodeRegisterOptimizerTest_RegisterTransfer,
    allocator<BytecodeRegisterOptimizerTest_RegisterTransfer>,
>;

#[cfg(feature = "unittests")]
pub type __vector_layout_GoldenCase_allocator_GoldenCase =
    __Cr___vector_layout_98835<GoldenCase, allocator<GoldenCase>>;

#[cfg(feature = "unittests")]
pub type __vector_layout_TestCaseData_9b6d = __Cr___vector_layout_98835<TestCaseData, allocator<TestCaseData>>;

#[cfg(feature = "v8")]
pub type __vector_layout_BasicBlock_ptr_012e = __Cr___vector_layout_98835<
    *mut crate::src::maglev::maglev_basic_block::BasicBlock,
    allocator<*mut crate::src::maglev::maglev_basic_block::BasicBlock>,
>;

#[cfg(feature = "v8")]
pub type __vector_layout_3bbc = __Cr___vector_layout_98835<*mut DeferredCodeInfo, allocator<*mut DeferredCodeInfo>>;

#[cfg(feature = "v8")]
pub type __vector_layout_1f78 = __Cr___vector_layout_98835<*mut EagerDeoptInfo, allocator<*mut EagerDeoptInfo>>;

#[cfg(feature = "unittests")]
pub type __Cr___vector_layout_StackEntry_allocator_StackEntry_5f428 =
    __Cr___vector_layout_98835<HAMT_Iterator__StackEntry<i32, i32>, __Cr_allocator_StackEntry_3462a>;

#[cfg(feature = "v8")]
pub type __Cr___vector_layout_StackEntry_allocator_StackEntry_d3641 =
    __Cr___vector_layout_98835<HAMT_Iterator__StackEntry<*mut ValueNode, Range>, __Cr_allocator_StackEntry_e0a67>;

#[cfg(feature = "v8")]
pub type __vector_layout_b99e = __Cr___vector_layout_98835<*mut LazyDeoptInfo, allocator<*mut LazyDeoptInfo>>;

#[cfg(feature = "v8")]
pub type __vector_layout_LoopUsedNodes_b945 = __Cr___vector_layout_98835<
    LiveRangeAndNextUseProcessor_LoopUsedNodes,
    allocator<LiveRangeAndNextUseProcessor_LoopUsedNodes>,
>;

#[cfg(feature = "v8")]
pub type __vector_layout_43b4 = __Cr___vector_layout_98835<MaglevVariableInfo, allocator<MaglevVariableInfo>>;

#[cfg(feature = "v8")]
pub type __Cr___vector_layout_Node_ptr_allocator_Node_ptr_6ad3d = __Cr___vector_layout_98835<
    *mut crate::src::maglev::maglev_ir::Node,
    allocator<*mut crate::src::maglev::maglev_ir::Node>,
>;

#[cfg(feature = "v8")]
pub type __vector_layout_NodeBase_ptr_dd46 = __Cr___vector_layout_98835<*mut NodeBase, allocator<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type __vector_layout_SpillSlotInfo_b428 = __Cr___vector_layout_98835<
    StraightForwardRegisterAllocator_SpillSlotInfo,
    allocator<StraightForwardRegisterAllocator_SpillSlotInfo>,
>;

#[cfg(feature = "v8")]
pub type __vector_layout_Variable_ptr_4ee0 = __Cr___vector_layout_98835<
    *mut SubgraphBase_Variable<MaglevGraphBuilder_MaglevSubGraphBuilder, MaglevGraphBuilder>,
    allocator_Variable_ptr,
>;

#[cfg(feature = "v8")]
pub type __vector_layout_b54c = __Cr___vector_layout_98835<*mut VirtualObject, allocator<*mut VirtualObject>>;

#[cfg(feature = "v8")]
pub type __vector_layout_BytecodeArgument_c8e7 =
    __Cr___vector_layout_98835<BytecodeArgument, allocator<BytecodeArgument>>;

#[cfg(feature = "v8")]
pub type __vector_layout_eb30 = __Cr___vector_layout_98835<BytecodeArgumentCheck, allocator<BytecodeArgumentCheck>>;

#[cfg(feature = "v8")]
pub type __vector_layout_4cd7 = __Cr___vector_layout_98835<BytecodeArgumentMapping, allocator<BytecodeArgumentMapping>>;

#[cfg(feature = "unittests")]
pub type __Cr___vector_layout_Node_ptr_allocator_Node_ptr_a3899 = __Cr___vector_layout_98835<
    *mut crate::src::regexp::regexp_nodes::Node,
    allocator<*mut crate::src::regexp::regexp_nodes::Node>,
>;

#[cfg(feature = "unittests")]
pub type __vector_layout_e465 = __Cr___vector_layout_98835<*mut InternalFieldData, allocator<*mut InternalFieldData>>;

#[cfg(feature = "unittests")]
pub type __vector_layout_8f48 = __Cr___vector_layout_98835<*mut OneByteResource, allocator<*mut OneByteResource>>;

#[cfg(feature = "unittests")]
pub type __vector_layout_ab85 = __Cr___vector_layout_98835<*mut TwoByteResource, allocator<*mut TwoByteResource>>;

#[cfg(feature = "cctest")]
pub type __vector_layout_ca6a = __Cr___vector_layout_98835<*mut JoinableThread, allocator<*mut JoinableThread>>;

#[cfg(feature = "torque_base")]
pub type __vector_layout_Annotation_allocator_Annotation =
    __Cr___vector_layout_98835<Annotation, allocator<Annotation>>;

#[cfg(feature = "torque_base")]
pub type __vector_layout_c905 = __Cr___vector_layout_98835<
    *mut crate::src::torque::implementation_visitor::Binding<LocalLabel>,
    allocator<*mut crate::src::torque::implementation_visitor::Binding<LocalLabel>>,
>;

#[cfg(feature = "torque_base")]
pub type __vector_layout_BitField_allocator_BitField = __Cr___vector_layout_98835<BitField, allocator<BitField>>;

#[cfg(feature = "torque_base")]
pub type __vector_layout_a2f2 = __Cr___vector_layout_98835<BitFieldDeclaration, allocator<BitFieldDeclaration>>;

#[cfg(feature = "torque_base")]
pub type __Cr___vector_layout_Block_ptr_allocator_Block_ptr_14d1d =
    __Cr___vector_layout_98835<*mut crate::src::torque::cfg::Block, allocator<*mut crate::src::torque::cfg::Block>>;

#[cfg(feature = "torque_base")]
pub type __vector_layout_Builtin_ptr_c74d = __Cr___vector_layout_98835<*mut Builtin, allocator<*mut Builtin>>;

#[cfg(feature = "torque_base")]
pub type __vector_layout_cee8 = __Cr___vector_layout_98835<ClassFieldExpression, allocator<ClassFieldExpression>>;

#[cfg(feature = "torque_base")]
pub type __vector_layout_f4ac = __Cr___vector_layout_98835<ConditionalAnnotation, allocator<ConditionalAnnotation>>;

#[cfg(feature = "torque_base")]
pub type __vector_layout_Declarable_ptr_84af = __Cr___vector_layout_98835<*mut Declarable, allocator<*mut Declarable>>;

#[cfg(feature = "torque_base")]
pub type __vector_layout_Declaration_ptr_888a =
    __Cr___vector_layout_98835<*mut Declaration, allocator<*mut Declaration>>;

#[cfg(feature = "torque_base")]
pub type __vector_layout_3f6a = __Cr___vector_layout_98835<DefinitionLocation, allocator<DefinitionLocation>>;

#[cfg(feature = "torque_base")]
pub type __vector_layout_EnumDescription_4920 = __Cr___vector_layout_98835<EnumDescription, allocator<EnumDescription>>;

#[cfg(feature = "torque_base")]
pub type __Cr___vector_layout_Entry_allocator_Entry_db9b2 =
    __Cr___vector_layout_98835<EnumDescription_Entry, allocator<EnumDescription_Entry>>;

#[cfg(feature = "torque_base")]
pub type __vector_layout_EnumEntry_allocator_EnumEntry = __Cr___vector_layout_98835<EnumEntry, allocator<EnumEntry>>;

#[cfg(feature = "torque_base")]
pub type __vector_layout_Expression_ptr_4f0a = __Cr___vector_layout_98835<
    *mut crate::src::torque::ast::Expression,
    allocator<*mut crate::src::torque::ast::Expression>,
>;

#[cfg(feature = "torque_base")]
pub type __vector_layout_Field_allocator_Field = __Cr___vector_layout_98835<Field, allocator<Field>>;

#[cfg(feature = "torque_base")]
pub type __vector_layout_bf04 = __Cr___vector_layout_98835<*mut GenericCallable, allocator<*mut GenericCallable>>;

#[cfg(feature = "torque_base")]
pub type __vector_layout_GenericParameter_d0dc =
    __Cr___vector_layout_98835<GenericParameter, allocator<GenericParameter>>;

#[cfg(feature = "torque_base")]
pub type __vector_layout_GenericType_ptr_bca7 =
    __Cr___vector_layout_98835<*mut GenericType, allocator<*mut GenericType>>;

#[cfg(feature = "torque_base")]
pub type __vector_layout_52c1 =
    __Cr___vector_layout_98835<GlobalContext_KytheInlineMetadata, allocator<GlobalContext_KytheInlineMetadata>>;

#[cfg(feature = "torque_base")]
pub type __vector_layout_Identifier_ptr_0b73 = __Cr___vector_layout_98835<
    *mut crate::src::torque::ast::Identifier,
    allocator<*mut crate::src::torque::ast::Identifier>,
>;

#[cfg(feature = "torque_base")]
pub type __vector_layout_Instruction_cd50 = __Cr___vector_layout_98835<Instruction, allocator<Instruction>>;

#[cfg(feature = "torque_base")]
pub type __vector_layout_Item_allocator_Item = __Cr___vector_layout_98835<Item, allocator<Item>>;

#[cfg(feature = "torque_base")]
pub type __vector_layout_LabelAndTypes_b7e7 = __Cr___vector_layout_98835<LabelAndTypes, allocator<LabelAndTypes>>;

#[cfg(feature = "torque_base")]
pub type __vector_layout_LabelDeclaration_7336 =
    __Cr___vector_layout_98835<LabelDeclaration, allocator<LabelDeclaration>>;

#[cfg(feature = "torque_base")]
pub type __vector_layout_Macro_ptr_allocator_Macro_ptr = __Cr___vector_layout_98835<*mut Macro, allocator<*mut Macro>>;

#[cfg(feature = "torque_base")]
pub type __vector_layout_MatchedInput_8f2b = __Cr___vector_layout_98835<MatchedInput, allocator<MatchedInput>>;

#[cfg(feature = "torque_base")]
pub type __vector_layout_Method_ptr_allocator_Method_ptr =
    __Cr___vector_layout_98835<*mut Method, allocator<*mut Method>>;

#[cfg(feature = "torque_base")]
pub type __vector_layout_496e = __Cr___vector_layout_98835<NameAndExpression, allocator<NameAndExpression>>;

#[cfg(feature = "torque_base")]
pub type __vector_layout_323d = __Cr___vector_layout_98835<NameAndTypeExpression, allocator<NameAndTypeExpression>>;

#[cfg(feature = "torque_base")]
pub type __vector_layout_Namespace_ptr_3cd9 = __Cr___vector_layout_98835<*mut Namespace, allocator<*mut Namespace>>;

#[cfg(feature = "torque_base")]
pub type __vector_layout_ParseResult_6e89 = __Cr___vector_layout_98835<ParseResult, allocator<ParseResult>>;

#[cfg(feature = "torque_base")]
pub type __vector_layout_ce57 = __Cr___vector_layout_98835<*mut RuntimeFunction, allocator<*mut RuntimeFunction>>;

#[cfg(feature = "torque_base")]
pub type __vector_layout_Signature_allocator_Signature = __Cr___vector_layout_98835<Signature, allocator<Signature>>;

#[cfg(feature = "torque_base")]
pub type __vector_layout_SourceId_allocator_SourceId = __Cr___vector_layout_98835<SourceId, allocator<SourceId>>;

#[cfg(feature = "torque_base")]
pub type __vector_layout_SourcePosition_f78b = __Cr___vector_layout_98835<SourcePosition, allocator<SourcePosition>>;

#[cfg(feature = "torque_base")]
pub type __vector_layout_Statement_ptr_6a9b = __Cr___vector_layout_98835<
    *mut crate::src::torque::ast::Statement,
    allocator<*mut crate::src::torque::ast::Statement>,
>;

#[cfg(feature = "torque_base")]
pub type __vector_layout_d928 = __Cr___vector_layout_98835<StructFieldExpression, allocator<StructFieldExpression>>;

#[cfg(feature = "torque_base")]
pub type __vector_layout_Symbol_ptr_allocator_Symbol_ptr =
    __Cr___vector_layout_98835<*mut Symbol, allocator<*mut Symbol>>;

#[cfg(feature = "torque_base")]
pub type __vector_layout_dc01 = __Cr___vector_layout_98835<TorqueCompilationUnit, allocator<TorqueCompilationUnit>>;

#[cfg(feature = "torque_base")]
pub type __vector_layout_TorqueMessage_b263 = __Cr___vector_layout_98835<TorqueMessage, allocator<TorqueMessage>>;

#[cfg(feature = "torque_base")]
pub type __vector_layout_TryHandler_ptr_c719 = __Cr___vector_layout_98835<*mut TryHandler, allocator<*mut TryHandler>>;

#[cfg(feature = "torque_base")]
pub type __vector_layout_TypeAlias_ptr_5e10 = __Cr___vector_layout_98835<*mut TypeAlias, allocator<*mut TypeAlias>>;

#[cfg(feature = "torque_base")]
pub type __vector_layout_TypeChecker_8518 = __Cr___vector_layout_98835<TypeChecker, allocator<TypeChecker>>;

#[cfg(feature = "torque_base")]
pub type __vector_layout_TypeConstraint_fb73 = __Cr___vector_layout_98835<TypeConstraint, allocator<TypeConstraint>>;

#[cfg(feature = "torque_base")]
pub type __vector_layout_619a = __Cr___vector_layout_98835<*mut TypeExpression, allocator<*mut TypeExpression>>;

#[cfg(feature = "torque_base")]
pub type __vector_layout_TypeswitchCase_3a98 = __Cr___vector_layout_98835<TypeswitchCase, allocator<TypeswitchCase>>;

#[cfg(feature = "torque_base")]
pub type __vector_layout_Value_ptr_allocator_Value_ptr = __Cr___vector_layout_98835<
    *mut crate::src::torque::declarable::Value,
    allocator<*mut crate::src::torque::declarable::Value>,
>;

#[cfg(feature = "torque_base")]
pub type __vector_layout_VisitResult_736a = __Cr___vector_layout_98835<VisitResult, allocator<VisitResult>>;

#[cfg(feature = "torque_base")]
pub type __vector_layout_Parameter_allocator_Parameter =
    __Cr___vector_layout_98835<Function_Parameter, allocator<Function_Parameter>>;

#[cfg(feature = "torque_base")]
pub type __vector_layout_a871 = __Cr___vector_layout_98835<TemplateParameter, allocator<TemplateParameter>>;

#[cfg(feature = "torque_base")]
pub type __Cr___vector_layout_JsonValue_allocator_JsonValue_4297e = __Cr___vector_layout_98835<
    crate::src::torque::ls::json::JsonValue,
    allocator<crate::src::torque::ls::json::JsonValue>,
>;

#[cfg(feature = "unittests")]
pub type __vector_layout_BreakPoint_allocator_BreakPoint =
    __Cr___vector_layout_98835<BreakHandler_BreakPoint, allocator<BreakHandler_BreakPoint>>;

#[cfg(feature = "unittests")]
pub type __vector_layout_BreakpointValues_2879 = __Cr___vector_layout_98835<
    CollectValuesBreakHandler_BreakpointValues,
    allocator<CollectValuesBreakHandler_BreakpointValues>,
>;

#[cfg(feature = "v8")]
pub type __vector_layout_BigUnit_allocator_BigUnit =
    __Cr___vector_layout_98835<CompilationUnitQueues_BigUnit, allocator<CompilationUnitQueues_BigUnit>>;

#[cfg(feature = "v8")]
pub type __vector_layout_f121 = __Cr___vector_layout_98835<
    CompilationUnitQueues_NonblockingPriorityUnit,
    allocator<CompilationUnitQueues_NonblockingPriorityUnit>,
>;

#[cfg(feature = "v8")]
pub type __vector_layout_EntryBuilder_891b =
    __Cr___vector_layout_98835<DebugSideTableBuilder_EntryBuilder, allocator<DebugSideTableBuilder_EntryBuilder>>;

#[cfg(feature = "unittests")]
pub type __vector_layout_2a6d = __Cr___vector_layout_98835<DebugSideTableEntry, allocator<DebugSideTableEntry>>;

#[cfg(feature = "v8")]
pub type __vector_layout_WeakScriptHandle_006c =
    __Cr___vector_layout_98835<WeakScriptHandle, allocator<WeakScriptHandle>>;

#[cfg(feature = "v8")]
pub type __vector_layout_NameMap_allocator_NameMap =
    __Cr___vector_layout_98835<AdaptiveMap<WireBytesRef>, allocator<AdaptiveMap<WireBytesRef>>>;

#[cfg(feature = "v8")]
pub type __vector_layout_570a = __Cr___vector_layout_98835<CanonicalTypeIndex, allocator<CanonicalTypeIndex>>;

#[cfg(feature = "v8")]
pub type __vector_layout_3130 = __Cr___vector_layout_98835<CustomSectionOffset, allocator<CustomSectionOffset>>;

#[cfg(feature = "v8")]
pub type __vector_layout_8b47 =
    __Cr___vector_layout_98835<DebugInfoImpl_CachedDebuggingCode, allocator<DebugInfoImpl_CachedDebuggingCode>>;

#[cfg(feature = "v8")]
pub type __Cr___vector_layout_Entry_allocator_Entry_94db6 =
    __Cr___vector_layout_98835<DebugSideTable_Entry, allocator<DebugSideTable_Entry>>;

#[cfg(feature = "v8")]
pub type __Cr___vector_layout_Value_allocator_Value_a21db =
    __Cr___vector_layout_98835<DebugSideTable_Entry_Value, allocator<DebugSideTable_Entry_Value>>;

#[cfg(feature = "v8")]
pub type __vector_layout_a831 = __Cr___vector_layout_98835<DeserializationUnit, allocator<DeserializationUnit>>;

#[cfg(feature = "unittests")]
pub type __vector_layout_FuzzBinopOp_c644 = __Cr___vector_layout_98835<FuzzBinopOp, allocator<FuzzBinopOp>>;

#[cfg(feature = "unittests")]
pub type __vector_layout_c545 = __Cr___vector_layout_98835<FuzzExtMulPairwiseTree, allocator<FuzzExtMulPairwiseTree>>;

#[cfg(feature = "v8")]
pub type __vector_layout_GlobalTraceEntry_813c =
    __Cr___vector_layout_98835<GlobalTraceEntry, allocator<GlobalTraceEntry>>;

#[cfg(feature = "v8")]
pub type __vector_layout_InliningTree_ptr_9341 =
    __Cr___vector_layout_98835<*mut InliningTree, allocator<*mut InliningTree>>;

#[cfg(feature = "testing")]
pub type __Cr___vector_layout_Entry_allocator_Entry_b7032 =
    __Cr___vector_layout_98835<InstructionStatistics_Entry, allocator<InstructionStatistics_Entry>>;

#[cfg(feature = "v8")]
pub type __Cr___vector_layout_LabelInfo_allocator_LabelInfo_a5f7c = __Cr___vector_layout_98835<
    crate::src::wasm::string_builder_multiline::LabelInfo,
    allocator<crate::src::wasm::string_builder_multiline::LabelInfo>,
>;

#[cfg(feature = "v8")]
pub type __vector_layout_LiftoffVarState_71f9 = __Cr___vector_layout_98835<LiftoffVarState, allocator<LiftoffVarState>>;

#[cfg(feature = "v8")]
pub type __vector_layout_MemoryTraceEntry_2cb3 =
    __Cr___vector_layout_98835<MemoryTraceEntry, allocator<MemoryTraceEntry>>;

#[cfg(feature = "v8")]
pub type __vector_layout_ModuleTypeIndex_a062 = __Cr___vector_layout_98835<ModuleTypeIndex, allocator<ModuleTypeIndex>>;

#[cfg(feature = "v8")]
pub type __vector_layout_Line_allocator_Line =
    __Cr___vector_layout_98835<MultiLineStringBuilder_Line, allocator<MultiLineStringBuilder_Line>>;

#[cfg(feature = "v8")]
pub type __vector_layout_CodeSpaceData_bd50 =
    __Cr___vector_layout_98835<NativeModule_CodeSpaceData, allocator<NativeModule_CodeSpaceData>>;

#[cfg(feature = "unittests")]
pub type __vector_layout_Nullability_7c7c = __Cr___vector_layout_98835<Nullability, allocator<bool>>;

#[cfg(feature = "v8")]
pub type __vector_layout_RecGroup_allocator_RecGroup =
    __Cr___vector_layout_98835<OffsetsProvider_RecGroup, allocator<OffsetsProvider_RecGroup>>;

#[cfg(feature = "v8")]
pub type __vector_layout_TypeDefinition_c199 = __Cr___vector_layout_98835<TypeDefinition, allocator<TypeDefinition>>;

#[cfg(feature = "v8")]
pub type __vector_layout_0e0f = __Cr___vector_layout_98835<UnpublishedWasmCode, allocator<UnpublishedWasmCode>>;

#[cfg(feature = "v8")]
pub type __vector_layout_ValueType_allocator_ValueType = __Cr___vector_layout_98835<ValueType, allocator<ValueType>>;

#[cfg(feature = "v8")]
pub type __vector_layout_WasmCode_ptr_aa85 = __Cr___vector_layout_98835<*mut WasmCode, allocator<*mut WasmCode>>;

#[cfg(feature = "unittests")]
pub type __vector_layout_WasmCodeRange_0b5f = __Cr___vector_layout_98835<WasmCodeRange, allocator<WasmCodeRange>>;

#[cfg(feature = "v8")]
pub type __vector_layout_a394 = __Cr___vector_layout_98835<WasmCompilationResult, allocator<WasmCompilationResult>>;

#[cfg(feature = "v8")]
pub type __vector_layout_a1e8 = __Cr___vector_layout_98835<WasmCompilationUnit, allocator<WasmCompilationUnit>>;

#[cfg(feature = "v8")]
pub type __vector_layout_WasmDataSegment_3388 = __Cr___vector_layout_98835<WasmDataSegment, allocator<WasmDataSegment>>;

#[cfg(feature = "v8")]
pub type __vector_layout_WasmElemSegment_d448 = __Cr___vector_layout_98835<WasmElemSegment, allocator<WasmElemSegment>>;

#[cfg(feature = "v8")]
pub type __vector_layout_WasmExport_allocator_WasmExport =
    __Cr___vector_layout_98835<WasmExport, allocator<WasmExport>>;

#[cfg(feature = "v8")]
pub type __vector_layout_WasmFunction_c549 = __Cr___vector_layout_98835<WasmFunction, allocator<WasmFunction>>;

#[cfg(feature = "v8")]
pub type __vector_layout_a0e6 =
    __Cr___vector_layout_98835<*mut WasmFunctionBuilder, allocator<*mut WasmFunctionBuilder>>;

#[cfg(feature = "v8")]
pub type __vector_layout_WasmGlobal_allocator_WasmGlobal =
    __Cr___vector_layout_98835<WasmGlobal, allocator<WasmGlobal>>;

#[cfg(feature = "v8")]
pub type __vector_layout_WasmImport_allocator_WasmImport =
    __Cr___vector_layout_98835<WasmImport, allocator<WasmImport>>;

#[cfg(feature = "v8")]
pub type __vector_layout_WasmInitExpr_d467 = __Cr___vector_layout_98835<WasmInitExpr, allocator<WasmInitExpr>>;

#[cfg(feature = "v8")]
pub type __vector_layout_WasmMemory_allocator_WasmMemory =
    __Cr___vector_layout_98835<WasmMemory, allocator<WasmMemory>>;

#[cfg(feature = "v8")]
pub type __vector_layout_5de4 = __Cr___vector_layout_98835<WasmStringRefLiteral, allocator<WasmStringRefLiteral>>;

#[cfg(feature = "v8")]
pub type __vector_layout_WasmTable_allocator_WasmTable = __Cr___vector_layout_98835<WasmTable, allocator<WasmTable>>;

#[cfg(feature = "v8")]
pub type __vector_layout_WasmTag_allocator_WasmTag = __Cr___vector_layout_98835<WasmTag, allocator<WasmTag>>;

#[cfg(feature = "unittests")]
pub type __vector_layout_WasmValue_allocator_WasmValue = __Cr___vector_layout_98835<WasmValue, allocator<WasmValue>>;

#[cfg(feature = "v8")]
pub type __vector_layout_WireBytesRef_fe5a = __Cr___vector_layout_98835<WireBytesRef, allocator<WireBytesRef>>;

#[cfg(feature = "v8")]
pub type __vector_layout_ExportData_allocator_ExportData =
    __Cr___vector_layout_98835<ExportData, allocator<ExportData>>;

#[cfg(feature = "unittests")]
pub type __vector_layout_ArrayType_allocator_ArrayType = __Cr___vector_layout_98835<ArrayType, allocator<ArrayType>>;

#[cfg(feature = "unittests")]
pub type __vector_layout_FieldType_allocator_FieldType = __Cr___vector_layout_98835<FieldType, allocator<FieldType>>;

#[cfg(feature = "unittests")]
pub type __vector_layout_FunctionType_0beb = __Cr___vector_layout_98835<FunctionType, allocator<FunctionType>>;

#[cfg(feature = "unittests")]
pub type __vector_layout_Module_allocator_Module = __Cr___vector_layout_98835<
    crate::test_::unittests::wasm::type_canonicalization_fuzztest::Module,
    allocator<crate::test_::unittests::wasm::type_canonicalization_fuzztest::Module>,
>;

#[cfg(feature = "unittests")]
pub type __vector_layout_NumType_allocator_NumType = __Cr___vector_layout_98835<NumType, allocator<NumType>>;

#[cfg(feature = "unittests")]
pub type __vector_layout_RecursionGroup_f360 = __Cr___vector_layout_98835<RecursionGroup, allocator<RecursionGroup>>;

#[cfg(feature = "unittests")]
pub type __vector_layout_RefType_allocator_RefType = __Cr___vector_layout_98835<RefType, allocator<RefType>>;

#[cfg(feature = "unittests")]
pub type __vector_layout_StructType_allocator_StructType =
    __Cr___vector_layout_98835<StructType, allocator<StructType>>;

#[cfg(feature = "unittests")]
pub type __vector_layout_SubType_allocator_SubType = __Cr___vector_layout_98835<SubType, allocator<SubType>>;

#[cfg(feature = "unittests")]
pub type __vector_layout_ValType_allocator_ValType = __Cr___vector_layout_98835<ValType, allocator<ValType>>;

#[cfg(feature = "v8")]
pub type __vector_layout_0bdc = __Cr___vector_layout_98835<
    GarbageCollectionFullMainThreadIncrementalMark,
    allocator<GarbageCollectionFullMainThreadIncrementalMark>,
>;

#[cfg(feature = "v8")]
pub type __vector_layout_1ce9 = __Cr___vector_layout_98835<
    GarbageCollectionFullMainThreadIncrementalSweep,
    allocator<GarbageCollectionFullMainThreadIncrementalSweep>,
>;

#[cfg(feature = "cctest")]
pub type __vector_layout_ContextId_allocator_ContextId =
    __Cr___vector_layout_98835<Recorder_ContextId, allocator<Recorder_ContextId>>;

#[cfg(feature = "unittests")]
pub type __vector_layout_b7dd = __Cr___vector_layout_98835<WasmModuleCompiled, allocator<WasmModuleCompiled>>;

#[cfg(feature = "unittests")]
pub type __vector_layout_b6be = __Cr___vector_layout_98835<WasmModuleDecoded, allocator<WasmModuleDecoded>>;

#[cfg(feature = "unittests")]
pub type __vector_layout_8a2d = __Cr___vector_layout_98835<WasmModuleInstantiated, allocator<WasmModuleInstantiated>>;

#[cfg(feature = "v8")]
pub type __vector_layout_DelayedEntry_d287 = __Cr___vector_layout_98835<
    DefaultForegroundTaskRunner_DelayedEntry,
    allocator<DefaultForegroundTaskRunner_DelayedEntry>,
>;

#[cfg(feature = "v8")]
pub type __vector_layout_WorkerThread_ptr_c49a = __Cr___vector_layout_98835<
    *mut DefaultWorkerThreadsTaskRunner_WorkerThread,
    allocator<*mut DefaultWorkerThreadsTaskRunner_WorkerThread>,
>;

#[cfg(feature = "v8")]
pub type __vector_layout_Sampler_ptr_5e8a = __Cr___vector_layout_98835<*mut Sampler, allocator<*mut Sampler>>;

#[cfg(feature = "v8")]
pub type __Cr___vector_layout_Segment_allocator_Segment_8534a =
    __Cr___vector_layout_98835<ErrorSupport_Segment, allocator<ErrorSupport_Segment>>;

#[cfg(feature = "v8")]
pub type __vector_layout_EnvelopeEncoder_8400 = __Cr___vector_layout_98835<EnvelopeEncoder, allocator<EnvelopeEncoder>>;

#[cfg(feature = "v8")]
pub type __vector_layout_EntryMirror_bd7b = __Cr___vector_layout_98835<EntryMirror, allocator<EntryMirror>>;

#[cfg(feature = "v8")]
pub type __vector_layout_DisassemblyChunk_562c =
    __Cr___vector_layout_98835<DisassemblyChunk, allocator<DisassemblyChunk>>;

#[cfg(feature = "v8")]
pub type __vector_layout_102d = __Cr___vector_layout_98835<InternalPropertyMirror, allocator<InternalPropertyMirror>>;

#[cfg(feature = "v8")]
pub type __vector_layout_6f61 = __Cr___vector_layout_98835<PrivatePropertyMirror, allocator<PrivatePropertyMirror>>;

#[cfg(feature = "v8")]
pub type __vector_layout_PropertyMirror_6d54 = __Cr___vector_layout_98835<PropertyMirror, allocator<PropertyMirror>>;

#[cfg(feature = "v8")]
pub type __vector_layout_String16_allocator_String16 = __Cr___vector_layout_98835<String16, allocator<String16>>;

#[cfg(feature = "v8")]
pub type __vector_layout_5346 = __Cr___vector_layout_98835<
    *mut V8HeapProfilerAgentImpl_HeapSnapshotTask,
    allocator<*mut V8HeapProfilerAgentImpl_HeapSnapshotTask>,
>;

#[cfg(feature = "v8")]
pub type __vector_layout_b7fc =
    __Cr___vector_layout_98835<V8ProfilerAgentImpl_ProfileDescriptor, allocator<V8ProfilerAgentImpl_ProfileDescriptor>>;

#[cfg(feature = "v8")]
pub type __vector_layout_V8StackFrame_ef1f = __Cr___vector_layout_98835<V8StackFrame, allocator<V8StackFrame>>;

#[cfg(feature = "v8")]
pub type __vector_layout_V8StackTraceId_c064 = __Cr___vector_layout_98835<V8StackTraceId, allocator<V8StackTraceId>>;

#[cfg(feature = "v8")]
pub type __vector_layout_V8URLBreakpoint_7452 = __Cr___vector_layout_98835<V8URLBreakpoint, allocator<V8URLBreakpoint>>;

#[cfg(feature = "v8")]
pub type __vector_layout_ContainerState_7c89 =
    __Cr___vector_layout_98835<ValueParserHandler_ContainerState, allocator<ValueParserHandler_ContainerState>>;

#[cfg(feature = "v8")]
pub type __vector_layout_bb9b = __Cr___vector_layout_98835<*mut DictionaryValue, allocator<*mut DictionaryValue>>;

#[cfg(feature = "v8")]
pub type __vector_layout_fn_allocator_fn = __Cr___vector_layout_98835<
    Option<unsafe fn(*mut crate::include::v8_isolate::Isolate)>,
    allocator<Option<unsafe fn(*mut crate::include::v8_isolate::Isolate)>>,
>;

pub type __vector_layout_void_ptr_allocator_void_ptr =
    __Cr___vector_layout_98835<*mut rt::c_void, allocator<*mut rt::c_void>>;

impl<_Tp: Copy> __Cr___vector_layout_98835<_Tp, allocator<_Tp>> {
    /// Cannot be defaulted, since `_LIBCPP_COMPRESSED_PAIR` isn't an aggregate before C++14.
    #[inline]
    pub unsafe fn new() -> Self {
        Self { __begin_: std::ptr::null_mut::<_Tp>(), __size_: 0, __capacity_: 0, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn __Cr_new_T_3ed6f(__a: allocator<_Tp>) -> Self {
        Self { __begin_: std::ptr::null_mut::<_Tp>(), __size_: 0, __capacity_: 0, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn __begin_ptr_const(this: *const Self) -> *const _Tp { (*this).__begin_ }

    /// Returns a built-in pointer to the beginning of the buffer.
    #[inline]
    pub unsafe fn __data(this: *mut Self) -> *mut _Tp { (*this).__begin_ }

    #[inline]
    pub unsafe fn __data_const(this: *const Self) -> *const _Tp { (*this).__begin_ }

    /// Tells how many elements are there now that weren't, or with a negative number how many are gone.
    #[inline]
    pub unsafe fn __change_size(this: *mut Self, __more: isize) {
        (*this).__size_ = (*this).__size_.wrapping_add(__more as usize);
    }

    #[inline]
    pub unsafe fn __Cr_new_T_8d9bd(__other: *mut Self) -> Self {
        Self {
            __begin_: __Cr___exchange_T_mutrtcvoid_ref_32_ca139::<_Tp>(
                &raw mut (*__other).__begin_,
                &mut std::ptr::null_mut::<rt::c_void>(),
            ),
            __size_: __exchange_usize_ref(&raw mut (*__other).__size_, 0),
            __capacity_: __exchange_usize_ref(&raw mut (*__other).__capacity_, 0),
            _of: std::marker::PhantomData,
        }
    }

    /// Returns how many elements can be added before a reallocation occurs.
    #[inline]
    pub unsafe fn __remaining_capacity(this: *const Self) -> usize { (*this).__capacity_.wrapping_sub((*this).__size_) }

    #[inline]
    pub unsafe fn __reset_without_allocator(this: *mut Self) {
        (*this).__begin_ = std::ptr::null_mut::<_Tp>();
        (*this).__size_ = 0;
        (*this).__capacity_ = 0;
    }

    #[inline]
    pub unsafe fn __swap(this: *mut Self, __other: *mut Self) {
        __Cr_swap_T_T_41_4e003::<*mut _Tp>(&raw mut (*this).__begin_, &raw mut (*__other).__begin_);
        __Cr_swap_T_T_41_4e003::<usize>(&raw mut (*this).__size_, &raw mut (*__other).__size_);
        __Cr_swap_T_T_41_4e003::<usize>(&raw mut (*this).__capacity_, &raw mut (*__other).__capacity_);
    }

    #[inline]
    pub unsafe fn __move_assign_without_allocator(this: *mut Self, __other: *mut Self) {
        (*this).__begin_ = (*__other).__begin_;
        (*this).__size_ = (*__other).__size_;
        (*this).__capacity_ = (*__other).__capacity_;
        Self::__reset_without_allocator(__other);
    }

    #[inline]
    pub unsafe fn __Cr___relocate_T_1d32f<T: Copy>(this: *mut Self, __buffer: *mut T) {
        __Cr___split_buffer_size_layout_1fc79::<T, _Tp>::__Cr___relocate_T_usize_ref_usize_ref_5dc39(
            __buffer as *mut __Cr___split_buffer_size_layout_1fc79<T, _Tp>,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }

    #[inline]
    pub unsafe fn __Cr___relocate_T_f0ad9(this: *mut Self, __buffer: *mut __Cr___split_buffer_03b59<_Tp>) {
        __Cr___split_buffer_size_layout_1fc79::<__Cr___split_buffer_03b59<_Tp>, _Tp>::__Cr___relocate_T_usize_ref_usize_ref_05849(__buffer as *mut __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<_Tp>, _Tp>, &raw mut (*this).__begin_, &raw mut (*this).__size_, &raw mut (*this).__capacity_);
    }

    #[inline]
    pub unsafe fn __Cr___relocate_with_pivot_T_T_a74f3<T: Copy>(
        this: *mut Self,
        __buffer: *mut T,
        __pivot: *mut _Tp,
    ) -> *mut _Tp {
        let result =
            __Cr___split_buffer_size_layout_1fc79::<T, _Tp>::__Cr___relocate_with_pivot_T_T_usize_ref_usize_ref_e070b(
                __buffer as *mut __Cr___split_buffer_size_layout_1fc79<T, _Tp>,
                __pivot,
                &raw mut (*this).__begin_,
                &raw mut (*this).__size_,
                &raw mut (*this).__capacity_,
            );
        result
    }

    #[inline]
    pub unsafe fn __Cr___relocate_with_pivot_T_T_81e75(
        this: *mut Self,
        __buffer: *mut __Cr___split_buffer_03b59<_Tp>,
        __pivot: *mut _Tp,
    ) -> *mut _Tp {
        let result: *mut _Tp = __Cr___split_buffer_size_layout_1fc79::<__Cr___split_buffer_03b59<_Tp>, _Tp>::__Cr___relocate_with_pivot_T_T_usize_ref_usize_ref_e070b(__buffer as *mut __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<_Tp>, _Tp>, __pivot, &raw mut (*this).__begin_, &raw mut (*this).__size_, &raw mut (*this).__capacity_);
        result
    }

    #[inline]
    pub unsafe fn __empty(this: *const Self) -> bool { (*this).__size_ == 0 }

    #[inline]
    pub unsafe fn __end_ptr_const(this: *const Self) -> *const _Tp { (*this).__begin_.add((*this).__size_) }
}

impl<_Tp: Copy, _Allocator: Copy> __Cr___vector_layout_98835<_Tp, _Allocator> {
    #[inline]
    pub unsafe fn __Cr_new_T_762a9(__a: _Allocator) -> Self {
        Self { __begin_: std::ptr::null_mut::<_Tp>(), __size_: 0, __capacity_: 0, _of: std::marker::PhantomData }
    }

    /// Returns a reference to the stored allocator.
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut _Allocator { this as *mut _Allocator }

    #[inline]
    pub unsafe fn __alloc_const(this: *const Self) -> *const _Allocator { this as *const _Allocator }

    /// Returns a pointer to the beginning of the buffer.
    ///
    /// `__begin_ptr()` is not called `data()` because `vector::data()` returns `T*`, but `__begin_`
    /// is allowed to be a fancy pointer.
    #[inline]
    pub unsafe fn __begin_ptr(this: *mut Self) -> *mut _Tp { (*this).__begin_ }

    /// Sets the member pointing to the first element in the vector to `__new_begin`, the member used
    /// to obtain the vector's bound to the equivalent of `__new_size`, and the member that represents
    /// the vector's capacity to the equivalent to `__new_capacity`.
    #[inline]
    pub unsafe fn __set_layout(this: *mut Self, __new_begin: *mut _Tp, __new_size: usize, __new_capacity: usize) {
        (*this).__begin_ = __new_begin;
        (*this).__size_ = __new_size;
        (*this).__capacity_ = __new_capacity;
    }

    /// Sets the member used to obtain the vector's bound to the equivalent of `__ptr`.
    #[inline]
    pub unsafe fn __set_bound_using_pointer(this: *mut Self, __ptr: *mut _Tp) {
        (*this).__size_ = rt::ptr_diff(__ptr, (*this).__begin_) as usize;
    }

    #[inline]
    pub unsafe fn __size(this: *const Self) -> usize { (*this).__size_ }

    #[inline]
    pub unsafe fn __capacity(this: *const Self) -> usize { (*this).__capacity_ }

    #[inline]
    pub unsafe fn __end_ptr(this: *mut Self) -> *mut _Tp { (*this).__begin_.add((*this).__size_) }
}

impl<_Tp: Copy, _Allocator: Copy> __Cr___vector_layout_a0653<_Tp, _Allocator> {
    #[inline]
    pub unsafe fn new(__a: _Allocator) -> Self {
        Self { __begin_: std::ptr::null_mut::<_Tp>(), __size_: 0, __capacity_: 0, __alloc_: __a }
    }

    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut _Allocator { &raw mut (*this).__alloc_ }

    #[inline]
    pub unsafe fn __alloc_const(this: *const Self) -> *const _Allocator { &raw const (*this).__alloc_ }

    #[inline]
    pub unsafe fn __begin_ptr(this: *mut Self) -> *mut _Tp { (*this).__begin_ }

    #[inline]
    pub unsafe fn __change_size(this: *mut Self, __more: isize) {
        (*this).__size_ = (*this).__size_.wrapping_add(__more as usize);
    }

    #[inline]
    pub unsafe fn __set_layout(this: *mut Self, __new_begin: *mut _Tp, __new_size: usize, __new_capacity: usize) {
        (*this).__begin_ = __new_begin;
        (*this).__size_ = __new_size;
        (*this).__capacity_ = __new_capacity;
    }

    #[inline]
    pub unsafe fn __set_bound_using_pointer(this: *mut Self, __ptr: *mut _Tp) {
        (*this).__size_ = rt::ptr_diff(__ptr, (*this).__begin_) as usize;
    }

    #[inline]
    pub unsafe fn __relocate(this: *mut Self, __buffer: *mut __Cr___split_buffer_70ae5<_Tp, _Allocator>) {
        __Cr___split_buffer_size_layout_e9f3f::<_Tp, _Allocator>::__relocate(
            __buffer as *mut __Cr___split_buffer_size_layout_e9f3f<_Tp, _Allocator>,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }

    #[inline]
    pub unsafe fn __size(this: *const Self) -> usize { (*this).__size_ }

    #[inline]
    pub unsafe fn __capacity(this: *const Self) -> usize { (*this).__capacity_ }

    #[inline]
    pub unsafe fn __end_ptr(this: *mut Self) -> *mut _Tp { (*this).__begin_.add((*this).__size_) }
}

#[cfg(feature = "unittests")]
impl<T: Copy>
    __Cr___vector_layout_98835<
        DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
        allocator<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>,
    >
{
    #[inline]
    pub unsafe fn __Cr___relocate_T_7a3e7(
        this: *mut Self,
        __buffer: *mut __Cr___split_buffer_03b59<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>,
    ) {
        __Cr___split_buffer_size_layout_1fc79::<
            __Cr___split_buffer_03b59<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>,
            DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
        >::__Cr___relocate_T_usize_ref_usize_ref_ca197(
            __buffer
                as *mut __Cr___split_buffer_size_layout_1fc79<
                    __Cr___split_buffer_03b59<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>,
                    DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
                >,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }

    #[inline]
    pub unsafe fn __Cr___relocate_with_pivot_T_T_a6d11(
        this: *mut Self,
        __buffer: *mut __Cr___split_buffer_03b59<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>,
        __pivot: *mut DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
    ) -> *mut DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>> {
        let result = __Cr___split_buffer_size_layout_1fc79::<
            __Cr___split_buffer_03b59<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>,
            DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
        >::__Cr___relocate_with_pivot_T_T_usize_ref_usize_ref_b02dd(
            __buffer
                as *mut __Cr___split_buffer_size_layout_1fc79<
                    __Cr___split_buffer_03b59<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>,
                    DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
                >,
            __pivot,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
        result
    }
}

impl<T: Copy>
    __Cr___vector_layout_98835<__Cr_list_f801f<T, allocator<T>>, allocator<__Cr_list_f801f<T, allocator<T>>>>
{
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn __Cr___relocate_T_33c2d(
        this: *mut Self,
        __buffer: *mut __Cr___split_buffer_03b59<__Cr_list_f801f<T, allocator<T>>>,
    ) {
        __Cr___split_buffer_size_layout_1fc79::<
            __Cr___split_buffer_03b59<__Cr_list_f801f<T, allocator<T>>>,
            __Cr_list_f801f<T, allocator<T>>,
        >::__Cr___relocate_T_usize_ref_usize_ref_c5b79(
            __buffer
                as *mut __Cr___split_buffer_size_layout_1fc79<
                    __Cr___split_buffer_03b59<__Cr_list_f801f<T, allocator<T>>>,
                    __Cr_list_f801f<T, allocator<T>>,
                >,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

#[cfg(feature = "testing")]
impl<T: Copy, U: Copy>
    __Cr___vector_layout_98835<
        ParameterizedTestSuiteInfo_InstantiationInfo<T, U>,
        allocator<ParameterizedTestSuiteInfo_InstantiationInfo<T, U>>,
    >
{
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn __Cr___relocate_T_37545(
        this: *mut Self,
        __buffer: *mut __Cr___split_buffer_03b59<ParameterizedTestSuiteInfo_InstantiationInfo<T, U>>,
    ) {
        __Cr___split_buffer_size_layout_1fc79::<
            __Cr___split_buffer_03b59<ParameterizedTestSuiteInfo_InstantiationInfo<T, U>>,
            ParameterizedTestSuiteInfo_InstantiationInfo<T, U>,
        >::__relocate_InstantiationInfo_ptr_ref(
            __buffer
                as *mut __Cr___split_buffer_size_layout_1fc79<
                    __Cr___split_buffer_03b59<ParameterizedTestSuiteInfo_InstantiationInfo<T, U>>,
                    ParameterizedTestSuiteInfo_InstantiationInfo<T, U>,
                >,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> __Cr___vector_layout_98835<Global<T>, allocator<Global<T>>> {
    #[inline]
    pub unsafe fn __Cr___relocate_T_bdc1f(this: *mut Self, __buffer: *mut __Cr___split_buffer_03b59<Global<T>>) {
        __Cr___split_buffer_size_layout_1fc79::<__Cr___split_buffer_03b59<Global<T>>, Global<T>>::__Cr___relocate_T_usize_ref_usize_ref_69663(__buffer as *mut __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<Global<T>>, Global<T>>, &raw mut (*this).__begin_, &raw mut (*this).__size_, &raw mut (*this).__capacity_);
    }
}

impl __Cr___vector_layout_b587_cb587 {
    #[inline]
    pub unsafe fn __relocate___split_buffer_42a4_ref(
        this: *mut Self,
        __buffer: *mut __Cr___split_buffer_03b59<OS_SharedLibraryAddress>,
    ) {
        __split_buffer_size_layout_4cbd::__relocate_SharedLibraryAddress_ptr_ref(
            __buffer as *mut __split_buffer_size_layout_4cbd,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> __Cr___vector_layout_98835<ChunkedStream_Chunk<T>, allocator<ChunkedStream_Chunk<T>>> {
    #[inline]
    pub unsafe fn __Cr___relocate_T_465dd(
        this: *mut Self,
        __buffer: *mut __Cr___split_buffer_03b59<ChunkedStream_Chunk<T>>,
    ) {
        __Cr___split_buffer_size_layout_1fc79::<
            __Cr___split_buffer_03b59<ChunkedStream_Chunk<T>>,
            ChunkedStream_Chunk<T>,
        >::__Cr___relocate_Chunk_ptr_ref_usize_ref_usize_ref_5cbf9(
            __buffer
                as *mut __Cr___split_buffer_size_layout_1fc79<
                    __Cr___split_buffer_03b59<ChunkedStream_Chunk<T>>,
                    ChunkedStream_Chunk<T>,
                >,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

#[cfg(feature = "tests")]
impl<T: Copy> __Cr___vector_layout_98835<Collector_Chunk<T>, allocator<Collector_Chunk<T>>> {
    #[inline]
    pub unsafe fn __Cr___relocate_T_98609(
        this: *mut Self,
        __buffer: *mut __Cr___split_buffer_03b59<Collector_Chunk<T>>,
    ) {
        __Cr___split_buffer_size_layout_1fc79::<__Cr___split_buffer_03b59<Collector_Chunk<T>>, Collector_Chunk<T>>::__Cr___relocate_Chunk_ptr_ref_usize_ref_usize_ref_59ec3(__buffer as *mut __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<Collector_Chunk<T>>, Collector_Chunk<T>>, &raw mut (*this).__begin_, &raw mut (*this).__size_, &raw mut (*this).__capacity_);
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> __Cr___vector_layout_98835<JsonParser_JsonContinuation<T>, allocator<JsonParser_JsonContinuation<T>>> {
    #[inline]
    pub unsafe fn __Cr___relocate_T_ebe2b(
        this: *mut Self,
        __buffer: *mut __Cr___split_buffer_03b59<JsonParser_JsonContinuation<T>>,
    ) {
        __Cr___split_buffer_size_layout_1fc79::<
            __Cr___split_buffer_03b59<JsonParser_JsonContinuation<T>>,
            JsonParser_JsonContinuation<T>,
        >::__relocate_JsonContinuation_ptr_ref(
            __buffer
                as *mut __Cr___split_buffer_size_layout_1fc79<
                    __Cr___split_buffer_03b59<JsonParser_JsonContinuation<T>>,
                    JsonParser_JsonContinuation<T>,
                >,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}
