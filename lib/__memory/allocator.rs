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

use crate::include::v8_platform::TracingController_TraceStateObserver;
use crate::lib::__hash_table::__hash_node;
use crate::lib::__iterator::wrap_iter::__wrap_iter;
use crate::lib::__memory::allocator_traits::{allocation_result, allocator_traits};
use crate::lib::__memory::shared_ptr::{__shared_ptr_emplace, shared_ptr};
use crate::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_Task_abff1, unique_ptr_SyncPointState, unique_ptr_i8_array, unique_ptr_vector_i32,
};
use crate::lib::__new::allocate::{
    __Cr___libcpp_allocate___element_count_usize_35_15d85, __Cr___libcpp_allocate___element_count_usize_35_e5a2f,
    __Cr___libcpp_deallocate_T___element_count_usize_53_28483,
    __Cr___libcpp_deallocate_T___element_count_usize_53_4db17,
};
use crate::lib::__new::exceptions::__throw_bad_array_new_length;
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__tree::{__Cr___tree_node_51565, __Cr___tree_node_c55ed};
use crate::lib::__utility::pair::{
    pair, pair_const_pair_i32_i32_i32, pair_const_pair_isize_isize_i32, pair_const_pair_usize_usize_bool,
    pair_const_pair_usize_usize_u32, pair_const_string_pair_usize_usize, pair_const_string_view_i32,
};
use crate::lib::__vector::vector::{
    vector_BigO, vector_ElementOfImplCorpusType, vector_JsType, vector_i32, vector_pair_i32_i32, vector_pair_u32_u8,
    vector_pair_usize_usize,
};
use crate::lib::array::__Cr_array_b7f31;
use crate::lib::list::__list_node;
use crate::lib::map::{map_i32_u32, map_string_usize};
use crate::lib::set::set_i32;
use crate::lib::span::__Cr_span_af3c9;
use crate::lib::string::string;
use crate::lib::string_view::basic_string_view;
use crate::lib::third_party::abseil_cpp::absl::time::time::Duration;
use crate::lib::tuple::{__Cr_tuple_273e7, __Cr_tuple_39ed7};
use crate::lib::unordered_map::{unordered_map_i32_set_Builtin, unordered_map_string_i32};
use crate::lib::unordered_set::unordered_set_i32;
use crate::opaque::{
    JSDispatchHandleAliasTag, SharedFlagTag, __hash_value_type_pair_i32_i32_i32, __value_type_pair_isize_isize_i32,
    __value_type_pair_usize_usize_bool, __value_type_pair_usize_usize_u32, __value_type_string_pair_usize_usize,
    __value_type_string_view_i32,
};
use crate::src::base::address_region::AddressRegion;
use crate::src::base::flags::Flags;
use crate::src::base::platform::time::TimeTicks;
use crate::src::base::region_allocator::RegionAllocator_Region;
use crate::src::base::thread_id::ThreadId;
use crate::src::common::globals::WasmCodePointer;
use crate::third_party::abseil_cpp::absl::container::internal::container_memory::AlignedType;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::element_of_impl::ElementOfImplCorpusType;
#[cfg(feature = "benchmarks")]
use crate::lib::__utility::pair::pair_6126;
#[cfg(feature = "benchmarks")]
use crate::opaque::__value_type_d5ee;
#[cfg(feature = "benchmarks")]
use crate::third_party::google_benchmark_chrome::src::include::benchmark::counter::Counter;
#[cfg(feature = "benchmarks")]
use crate::third_party::google_benchmark_chrome::src::include::benchmark::reporter::BenchmarkReporter_PerFamilyRunReports;
#[cfg(feature = "benchmarks")]
use crate::third_party::google_benchmark_chrome::src::src::statistics::ComputeStats_CounterStat;
#[cfg(feature = "cctest")]
use crate::test_::cctest::cctest::CcTest;
#[cfg(feature = "cctest")]
use crate::test_::cctest::test_api::{
    CustomInSandboxAllocator, MetricsRecorder, TestWasmAbortStreamingAfterContextDisposal_Resolver,
};
#[cfg(feature = "cctest")]
use crate::test_::cctest::test_api_array_buffer::{DummyAllocator, NullptrAllocator};
#[cfg(feature = "cctest")]
use crate::test_::cctest::test_disasm_regex_helper::RegexParser_SymbolInfo;
#[cfg(feature = "cctest")]
use crate::test_::cctest::test_sampler_api::SamplingTestHelper_CodeEventEntry;
#[cfg(feature = "fuzzers")]
use crate::test_::fuzzer::wasm::async_::AsyncFuzzerResolver;
#[cfg(feature = "mksnapshot")]
use crate::lib::list::list_RootIndex;
#[cfg(feature = "redline")]
use crate::experimental::redline::base::json_parser::JsonValue;
#[cfg(feature = "redline")]
use crate::experimental::redline::core_::builder::Builder_Slot;
#[cfg(feature = "redline")]
use crate::experimental::redline::core_::environment::{BuiltinFunction, BuiltinGlobal};
#[cfg(feature = "redline")]
use crate::experimental::redline::core_::program::Program;
#[cfg(feature = "redline")]
use crate::experimental::redline::corpus::corpus::RarityState;
#[cfg(feature = "redline")]
use crate::experimental::redline::engine::fuzzer::Fuzzer_SignatureInfo;
#[cfg(feature = "redline")]
use crate::experimental::redline::fast::ast::{Identifier, Statement};
#[cfg(feature = "redline")]
use crate::experimental::redline::fast::scope::Scope;
#[cfg(feature = "redline")]
use crate::experimental::redline::mutators::explore::Action;
#[cfg(feature = "redline")]
use crate::lib::__utility::pair::{
    __Cr_pair_const_string_Entry_2a43b, __Cr_pair_const_string_Entry_90ce0, __Cr_pair_const_string_Entry_cdd78,
    pair_const_string_view_BindingInfo,
};
#[cfg(feature = "redline")]
use crate::lib::__vector::vector::{__Cr_vector_Statement_ptr_35b77, vector_Hit};
#[cfg(feature = "redline")]
use crate::opaque::{
    __Cr___value_type_string_Entry_88e92, __Cr___value_type_string_Entry_94c25, __Cr___value_type_string_Entry_b9584,
    __hash_value_type_string_view_BindingInfo,
};
#[cfg(feature = "shell")]
use crate::lib::__utility::pair::{
    pair_4c43, pair_9589, pair_Global_Function_Global_Context, pair_b085, pair_const_Global_Module_string, pair_ef31,
    pair_f574,
};
#[cfg(feature = "shell")]
use crate::opaque::{
    __hash_value_type_Global_Module_string, __hash_value_type_TaskRunner_ptr_c9b3, __value_type_0e08,
    __value_type_1711, __value_type_4569, __value_type_73d7,
};
#[cfg(feature = "shell")]
use crate::src::d8::async_hooks_wrapper::AsyncHooksWrap;
#[cfg(feature = "shell")]
use crate::src::d8::d8::{DynamicImportData, ModuleEmbedderData, Worker};
#[cfg(feature = "shell")]
use crate::src::d8::d8_platforms::DelayedTasksPlatform_DelayedTaskRunner;
#[cfg(feature = "testing")]
use crate::lib::__filesystem::path::path;
#[cfg(feature = "testing")]
use crate::lib::__utility::pair::{pair_const_i32_deb7, pair_const_vector_u16_Global_Module};
#[cfg(feature = "testing")]
use crate::lib::__vector::vector::vector_Global_Context;
#[cfg(feature = "testing")]
use crate::opaque::{__value_type_i32_fd3b, __value_type_vector_u16_Global_Module};
#[cfg(feature = "testing")]
use crate::src::wasm::c_api::{FuncData, ManagedData};
#[cfg(feature = "testing")]
use crate::test_::inspector::frontend_channel::FrontendChannelImpl;
#[cfg(feature = "testing")]
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_spec_builders::{
    Expectation, ExpectationBase, UntypedFunctionMockerBase,
};
#[cfg(feature = "testing")]
use crate::third_party::googletest::src::googlemock::src::gmock_spec_builders::MockObjectState;
#[cfg(feature = "testing")]
use crate::third_party::googletest::src::googletest::include::gtest::gtest::TestSuite;
#[cfg(feature = "testing")]
use crate::third_party::googletest::src::googletest::include::gtest::gtest_matchers::Matcher;
#[cfg(feature = "testing")]
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_param_util::{
    ParameterizedTestSuiteInfo_InstantiationInfo, ParameterizedTestSuiteInfo_TestInfo,
    TypeParameterizedTestSuiteRegistry_TypeParameterizedTestSuiteInfo,
};
#[cfg(feature = "testing")]
use crate::tools::wasm::module_inspector::InstructionStatistics_Entry;
#[cfg(feature = "tests")]
use crate::test_::unittests::heap::cppgc::test_platform::TestPlatform;
#[cfg(feature = "torque_base")]
use crate::lib::__memory::unique_ptr::unique_ptr_InstanceTypeTree;
#[cfg(feature = "torque_base")]
use crate::lib::__utility::pair::{
    pair_const_SourceId_4ea1, pair_const_fn_Symbol, pair_const_string_0af9, pair_const_string_5287,
    pair_const_string_ab2a,
};
#[cfg(feature = "torque_base")]
use crate::lib::__vector::vector::{
    vector_Declarable_ptr, vector_c912, vector_const_ExternMacro_ptr, vector_const_Type_ptr,
};
#[cfg(feature = "torque_base")]
use crate::lib::map::{JsonObject, map_string_SourcePosition};
#[cfg(feature = "torque_base")]
use crate::lib::set::{set_SourceId, set_SourcePosition};
#[cfg(feature = "torque_base")]
use crate::opaque::{
    __hash_value_type_string_0be9, __hash_value_type_string_9645, __value_type_SourceId_e699, __value_type_fn_Symbol,
    __value_type_string_5731,
};
#[cfg(feature = "torque_base")]
use crate::src::torque::ast::{BitFieldStructDeclaration, Expression};
#[cfg(feature = "torque_base")]
use crate::src::torque::cfg::Block;
#[cfg(feature = "torque_base")]
use crate::src::torque::declarable::{Callable, Declarable, ExternMacro, GenericCallable, Macro, TorqueMacro};
#[cfg(feature = "torque_base")]
use crate::src::torque::earley_parser::{Item, Symbol};
#[cfg(feature = "torque_base")]
use crate::src::torque::global_context::{CppInclude, GlobalContext_PerFileStreams};
#[cfg(feature = "torque_base")]
use crate::src::torque::implementation_visitor::{LocalValue, LocationReference};
#[cfg(feature = "torque_base")]
use crate::src::torque::instance_type_generator::InstanceTypeTree;
#[cfg(feature = "torque_base")]
use crate::src::torque::instructions::DefinitionLocation;
#[cfg(feature = "torque_base")]
use crate::src::torque::source_positions::{SourceId, SourcePosition};
#[cfg(feature = "torque_base")]
use crate::src::torque::types::{AggregateType, BuiltinPointerType, ClassType, Field, Type, UnionType, VisitResult};
#[cfg(feature = "unittests")]
use crate::experimental::fuzztests::modules_fuzztest::ModuleGraphTest_ExportSnapshot;
#[cfg(feature = "unittests")]
use crate::lib::__memory::unique_ptr::{unique_ptr_Entry, unique_ptr_GcHistogram, unique_ptr_MoveOnlyAny};
#[cfg(feature = "unittests")]
use crate::lib::__utility::pair::{
    pair_const_ShuffleKey_6bb4, pair_const_i32_MoveOnlyType_i32, pair_const_string_Global_Module,
    pair_const_usize_MoveOnlyType_usize,
};
#[cfg(feature = "unittests")]
use crate::lib::__vector::vector::{vector_ASTNode_ptr, vector_AllocatedOperand, vector_ConstantOperand};
#[cfg(feature = "unittests")]
use crate::lib::json::value::{Value, Value_CZString};
#[cfg(feature = "unittests")]
use crate::lib::third_party::abseil_cpp::absl::flags::internal::flag::{
    flags_internal_FlagOps_AlignedSpace_897_7221b, flags_internal_FlagOps_AlignedSpace_897_8158b,
};
#[cfg(feature = "unittests")]
use crate::lib::third_party::abseil_cpp::absl::functional::any_invocable::AnyInvocable;
#[cfg(feature = "unittests")]
use crate::lib::third_party::abseil_cpp::absl::functional::internal::any_invocable::{CoreImpl_0_void_ce91, Impl};
#[cfg(feature = "unittests")]
use crate::lib::tuple::{
    tuple_016c, tuple_ParameterType_i32, tuple_ValueType_SharedFlag, tuple_ValueType_bool_SharedFlag, tuple_bool_bool,
    tuple_ce01, tuple_d5eb, tuple_i32_TestCaseData,
};
#[cfg(feature = "unittests")]
use crate::opaque::{
    __value_type_ShuffleKey_const_array_i8_16, __value_type_i32_MoveOnlyType_i32, __value_type_string_Global_Module,
    __value_type_usize_MoveOnlyType_usize,
};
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
use crate::test_::unittests::compiler::gap_resolver_unittest::InterpreterState_Key;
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
use crate::test_::unittests::compiler::turboshaft::reducer_test::TestInstance_CapturedOperation;
#[cfg(feature = "unittests")]
use crate::test_::unittests::compiler::x64::turboshaft_instruction_selector_x64_unittest::{
    AddOrSub128, ArchShuffle, BinaryOperation, LoadWithToInt64Extension, MachInst2, MemoryAccess, OverflowBinopOp,
    ShuffleWithZeroInput, SwizzleConstants,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::compiler_dispatcher::compiler_dispatcher_unittest::MockPlatform_MockForegroundTaskRunner;
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::lib::tuple::{__tuple_impl_2842, __tuple_impl_d752};
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::lib::variant::variant_09ab;
#[cfg(feature = "unittests")]
use crate::test_::unittests::execution::microtask_queue_unittest::{MicrotaskQueueTest, MicrotaskQueueTestConfig};
#[cfg(feature = "unittests")]
use crate::test_::unittests::flags::flag_definitions_unittest::{ExperimentalFlagImplicationTest, FlagAndName};
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc::persistent_family_unittest::GCed;
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc_js::unified_heap_snapshot_unittest::EphemeronKey;
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::heap_unittest::DeleteNative;
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::memory_measurement_unittest::MockTaskRunner;
#[cfg(feature = "unittests")]
use crate::test_::unittests::interpreter::bytecode_generator_unittest::BytecodeGeneratorTest;
#[cfg(feature = "unittests")]
use crate::test_::unittests::interpreter::source_positions_unittest::SourcePositionTest;
#[cfg(feature = "unittests")]
use crate::test_::unittests::libplatform::default_platform_unittest::DefaultPlatformTest_PumpMessageLoopNested_Test_TestBody_Lambda;
#[cfg(feature = "unittests")]
use crate::test_::unittests::objects::managed_unittest::{DeleteCounter, WithSharedManagedTag};
#[cfg(feature = "unittests")]
use crate::test_::unittests::objects::swiss_name_dictionary_infra::CachedKey;
#[cfg(feature = "unittests")]
use crate::test_::unittests::objects::value_serializer_unittest::{
    ValueSerializerTestWithHostArrayBufferView_RoundTripUint8ArrayInput_Test_TestBody_Lambda_3439,
    ValueSerializerTestWithHostArrayBufferView_RoundTripUint8ArrayInput_Test_TestBody_Lambda_3445,
    ValueSerializerTestWithHostObject_RoundTripHostJSErrorObject_Test_TestBody_Lambda_3392,
    ValueSerializerTestWithHostObject_RoundTripHostJSErrorObject_Test_TestBody_Lambda_3400,
    ValueSerializerTestWithHostObject_RoundTripHostJSErrorObject_Test_TestBody_Lambda_3406,
    ValueSerializerTestWithHostObject_RoundTripHostJSObjectWithoutCustomHostObject_Test_TestBody_Lambda,
    ValueSerializerTestWithHostObject_RoundTripHostJSObject_Test_TestBody_Lambda_3335,
    ValueSerializerTestWithHostObject_RoundTripHostJSObject_Test_TestBody_Lambda_3343,
    ValueSerializerTestWithHostObject_RoundTripHostJSObject_Test_TestBody_Lambda_3349,
    ValueSerializerTestWithHostObject_RoundTripJSErrorObject_Test_TestBody_Lambda_3367,
    ValueSerializerTestWithHostObject_RoundTripSameObject_Test_TestBody_Lambda_3293,
    ValueSerializerTestWithHostObject_RoundTripSameObject_Test_TestBody_Lambda_3298,
    ValueSerializerTestWithSharedArrayBufferClone_SharedArrayBufferCloneErrorCanInvokeApiConstructor_Test_TestBody_Lambda,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::profiler::heap_snapshot_scopes_unittest::{SnapshotScopeId, SnapshotSourceScopeData};
#[cfg(feature = "unittests")]
use crate::test_::unittests::sandbox::bytecode_verifier_unittest::BytecodeVerifierForbiddenRuntimeFunctionTest;
#[cfg(feature = "unittests")]
use crate::test_::unittests::wasm::function_body_decoder_unittest::{
    FunctionBodyDecoderTestAtomicInvalid, FunctionBodyDecoderTestAtomicInvalidPacked,
    FunctionBodyDecoderTestAtomicRMWInvalid, FunctionBodyDecoderTestOnBothMemoryTypes, FunctionBodyDecoderTestTable64,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::wasm::memory_protection_unittest::ParameterizedMemoryProtectionTestWithSignalHandling;
#[cfg(feature = "unittests")]
use crate::test_::unittests::wasm::streaming_compilation_unittest::{MockPlatform_MockJobHandle, TestResolver};
#[cfg(feature = "unittests")]
use crate::test_::unittests::wasm::streaming_decoder_unittest::EmptyResolver;
#[cfg(feature = "unittests")]
use crate::test_::unittests::wasm::trap_handler_native_unittest::{TrapHandlerStyle, TrapHandlerTest};
#[cfg(feature = "unittests")]
use crate::test_::unittests::wasm::wasm_compile_module::WasmCompileHelper_TestResolver;
#[cfg(feature = "unittests")]
use crate::test_::unittests::wasm::wasm_metrics_unittest::{CompileResolver, MockPlatform_MockTaskRunner};
#[cfg(feature = "unittests")]
use crate::test_::unittests::wasm::wasm_usecounters::{CompileType, WasmUseCounterTest};
#[cfg(feature = "unittests")]
use crate::test_::unittests::zone::zone_vector_unittest::{CopyAssignable, MoveAssignable, NotAssignable};
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::any::CopyableAny;
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::configuration::TimeBudgetType;
#[cfg(feature = "unittests")]
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_actions::{
    OnceAction_fn_IgnoreIncomingArguments_OnceImpl_Reduction, ReturnAction_Impl_State, ReturnAction_OnceImpl,
    testing_OnceAction_fn_a9deb, testing_OnceAction_fn_b5201,
};
#[cfg(feature = "unittests")]
use crate::third_party::re2::src::re2::dfa::DFA_State;
#[cfg(feature = "unittests")]
use crate::third_party::re2::src::re2::regexp::{Regexp, RuneRange};
#[cfg(feature = "v8")]
use crate::gen_::src::inspector::protocol::Runtime::PropertyPreview;
#[cfg(feature = "v8")]
use crate::include::cppgc::cross_thread_persistent::BasicCrossThreadPersistent;
#[cfg(feature = "v8")]
use crate::include::cppgc::default_platform::DefaultPlatform;
#[cfg(feature = "v8")]
use crate::include::cppgc::internal::pointer_policies::{
    StrongCrossThreadPersistentPolicy, StrongPersistentPolicy, WeakCrossThreadPersistentPolicy, WeakPersistentPolicy,
};
#[cfg(feature = "v8")]
use crate::include::cppgc::persistent::BasicPersistent;
#[cfg(feature = "v8")]
use crate::include::cppgc::trace_trait::TraceDescriptor;
#[cfg(feature = "v8")]
use crate::include::v8_array_buffer::BackingStore;
#[cfg(feature = "v8")]
use crate::include::v8_inspector::V8StackTraceId;
#[cfg(feature = "v8")]
use crate::include::v8_wasm::WasmStreaming;
#[cfg(feature = "v8")]
use crate::lib::__memory::unique_ptr::{
    unique_ptr_4834, unique_ptr_AllocationNode, unique_ptr_AsyncCompileJob, unique_ptr_BytecodeSequenceNode,
    unique_ptr_Calendar, unique_ptr_DateTimePatternGenerator, unique_ptr_DebugSideTable, unique_ptr_DictionaryValue,
    unique_ptr_DisassemblyCollectorImpl, unique_ptr_Global_Script, unique_ptr_IsolateInfo, unique_ptr_Location,
    unique_ptr_NativeModuleInfo, unique_ptr_PageMemoryRegion, unique_ptr_ProtocolPromiseHandler, unique_ptr_Sample,
    unique_ptr_SimpleDateFormat, unique_ptr_TypedSlots, unique_ptr_V8ConsoleMessageStorage, unique_ptr_Value,
    unique_ptr_WasmCode, unique_ptr_b4f2,
};
#[cfg(feature = "v8")]
use crate::lib::__optional::optional::optional_weak_ptr_NativeModule;
#[cfg(feature = "v8")]
use crate::lib::__utility::pair::{
    pair_0cf4, pair_3afd, pair_90cb, pair_9265, pair_Isolate_ptr_3e0a, pair_b12d, pair_const_Handle_HeapObject_usize,
    pair_const_JSDispatchHandle_u32, pair_const_String16_041c, pair_const_Tagged_Map_7408, pair_const_i32_3936,
    pair_const_i32_3b35, pair_const_i32_534b, pair_const_i32_6dc7, pair_const_i32_Global_Value,
    pair_const_i32_Handle_Object, pair_const_i32_Handle_ScopeInfo, pair_const_i32_Handle_Script,
    pair_const_i32_Tagged_ScopeInfo, pair_const_i32_f71e, pair_const_pair_i32_String16_f64,
    pair_const_pair_i32_String16_i32, pair_const_u32_NameMap, pair_const_usize_0dee, pair_const_usize_418c,
    pair_const_usize_Global_Context, pair_const_void_ptr_43a2, pair_const_void_ptr_c98d, pair_d290, pair_d8d8,
};
#[cfg(feature = "v8")]
use crate::lib::__vector::vector::{
    ProfileStackTrace, __Cr_vector_Chunk_72ce0, __Cr_vector_Chunk_9d677, __Cr_vector_Chunk_a85c2,
    __Cr_vector_Chunk_c13ac, __Cr_vector_Node_ptr_6063a, vector_Flag_ptr, vector_GeneratorSplitEdge, vector_PooledPage,
    vector_PooledVirtualMemory, vector_Sampler_ptr, vector_UniqueArray_i8, vector_WasmCode_ptr,
    vector_WeakScriptHandle, vector_const_NodeBase_ptr, vector_pair_u32_CallTargetVector,
};
#[cfg(feature = "v8")]
use crate::lib::map::map_i32_V8InspectorSessionImpl_ptr;
#[cfg(feature = "v8")]
use crate::lib::regex::sub_match;
#[cfg(feature = "v8")]
use crate::lib::third_party::icu::source::i18n::unicode::measunit::MeasureUnit;
#[cfg(feature = "v8")]
use crate::lib::third_party::icu::source::i18n::unicode::numberformatter::LocalizedNumberFormatter;
#[cfg(feature = "v8")]
use crate::lib::third_party::icu::source::i18n::unicode::reldatefmt::RelativeDateTimeFormatter;
#[cfg(feature = "v8")]
use crate::lib::unordered_map::CallProbabilities;
#[cfg(feature = "v8")]
use crate::lib::variant::{__Cr_variant_38731, __union_0_0_ElementOfImplCorpusType_i32, variant_i8_ElementOfImplCorpusType};
#[cfg(feature = "v8")]
use crate::opaque::{
    __hash_value_type_9ecf, __hash_value_type_Handle_HeapObject_usize, __hash_value_type_JSDispatchHandle_u32,
    __hash_value_type_String16_716b, __hash_value_type_Tagged_HeapObject_Tagged_Map,
    __hash_value_type_Tagged_Map_JSObjectFieldStats, __hash_value_type_a458, __hash_value_type_c768,
    __hash_value_type_const_void_ptr_38e5, __hash_value_type_ebdf, __hash_value_type_eca0,
    __hash_value_type_i32_Global_Value, __hash_value_type_i32_Handle_Object, __hash_value_type_i32_Handle_ScopeInfo,
    __hash_value_type_i32_Tagged_ScopeInfo, __hash_value_type_i32_shared_ptr_InjectedScript,
    __hash_value_type_i32_shared_ptr_InspectedContext, __hash_value_type_i32_shared_ptr_WasmWrapperHandle,
    __hash_value_type_i32_weak_ptr_AsyncStackTrace, __hash_value_type_i32_weak_ptr_V8DebuggerBarrier,
    __hash_value_type_usize_Global_Context, __hash_value_type_usize_weak_ptr_AsyncStackTrace,
    __hash_value_type_void_ptr_106d, __value_type_Isolate_ptr_b0c6, __value_type_i32_Handle_Script,
    __value_type_pair_i32_String16_f64, __value_type_pair_i32_String16_i32, __value_type_u32_NameMap,
    __value_type_usize_f017,
};
#[cfg(feature = "v8")]
use crate::src::ast::ast::{CaseClause, VariableProxy};
#[cfg(feature = "v8")]
use crate::src::ast::variables::Variable;
#[cfg(feature = "v8")]
use crate::src::base::small_map::SmallMap_map_OpIndex_OpIndex_4_equal_key;
#[cfg(feature = "v8")]
use crate::src::base::small_vector::{
    CallTargetVector, SmallVector_Tagged_HeapObject_1, SmallVector_i32_32, SmallVector_u8_8,
};
#[cfg(feature = "v8")]
use crate::src::base::strong_alias::StrongAlias;
#[cfg(feature = "v8")]
use crate::src::base::unique_array::UniqueArray;
#[cfg(feature = "v8")]
use crate::src::builtins::builtins::Builtin;
#[cfg(feature = "v8")]
use crate::src::builtins::profile_data_reader::ProfileDataFromFileInternal;
#[cfg(feature = "v8")]
use crate::src::codegen::assembler::JumpOptimizationInfo_JumpInfo;
#[cfg(feature = "v8")]
use crate::src::codegen::label::Label;
#[cfg(feature = "v8")]
use crate::src::codegen::machine_type::{MachineRepresentation, MachineType};
#[cfg(feature = "v8")]
use crate::src::codegen::source_position_table::PositionTableEntry;
#[cfg(feature = "v8")]
use crate::src::common::simd128::Simd128;
#[cfg(feature = "v8")]
use crate::src::compiler::backend::instruction::{Constant, Instruction, InstructionOperand, LocationOperand, RpoNumber};
#[cfg(feature = "v8")]
use crate::src::compiler::code_assembler::CodeAssemblerVariable_Impl;
#[cfg(feature = "v8")]
use crate::src::compiler::heap_refs::MapRef;
#[cfg(feature = "v8")]
use crate::src::compiler::node::Node;
#[cfg(feature = "v8")]
use crate::src::compiler::osr::OsrHelper;
#[cfg(feature = "v8")]
use crate::src::compiler::simplified_operator::ElementAccess;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::index::{FloatWithBits, OpIndex, V, WordWithBits};
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::operations::PhiOp;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::snapshot_table::{NoKeyData, SnapshotTable_Snapshot};
#[cfg(feature = "v8")]
use crate::src::diagnostics::compilation_statistics::{
    CompilationStatistics_OrderedStats, CompilationStatistics_PhaseStats,
};
#[cfg(feature = "v8")]
use crate::src::execution::futex_emulation::{FutexManagedObjectWaitList, FutexWaitList_HeadAndTail};
#[cfg(feature = "v8")]
use crate::src::execution::isolate::{Isolate, Isolate_PerIsolateThreadData};
#[cfg(feature = "v8")]
use crate::src::execution::microtask_queue::MicrotaskQueue;
#[cfg(feature = "v8")]
use crate::src::handles::global_handles::{GlobalHandles_Node, GlobalHandles_PendingPhantomCallback};
#[cfg(feature = "v8")]
use crate::src::heap::allocation_observer::AllocationObserver;
#[cfg(feature = "v8")]
use crate::src::heap::base::stack::Stack_Segment;
#[cfg(feature = "v8")]
use crate::src::heap::base::worklist::Worklist_Local;
#[cfg(feature = "v8")]
use crate::src::heap::cppgc_internal::heap_object_header::HeapObjectHeader;
#[cfg(feature = "v8")]
use crate::src::heap::cppgc_internal::heap_page::BasePage;
#[cfg(feature = "v8")]
use crate::src::heap::cppgc_internal::marking_worklists::MarkingWorklists_WeakCallbackItem;
#[cfg(feature = "v8")]
use crate::src::heap::cppgc_internal::page_memory::PageMemoryRegion;
#[cfg(feature = "v8")]
use crate::src::heap::cppgc_js::cpp_heap::CppgcPlatformAdapter;
#[cfg(feature = "v8")]
use crate::src::heap::cppgc_js::cpp_snapshot::CppGraphBuilderImpl_WrapperInfo;
#[cfg(feature = "v8")]
use crate::src::heap::memory_chunk::MemoryChunk;
#[cfg(feature = "v8")]
use crate::src::heap::mutable_page::MutablePage;
#[cfg(feature = "v8")]
use crate::src::heap::normal_page::NormalPage;
#[cfg(feature = "v8")]
use crate::src::heap::parallel_work_item::ParallelWorkItem;
#[cfg(feature = "v8")]
use crate::src::inspector::injected_script::{EvaluateCallback, InjectedScript};
#[cfg(feature = "v8")]
use crate::src::inspector::string_16::String16;
#[cfg(feature = "v8")]
use crate::src::inspector::v8_console_message::V8ConsoleMessageStorage_PerContextData;
#[cfg(feature = "v8")]
use crate::src::inspector::v8_debugger_agent_impl::{V8DebuggerAgentImpl, V8DebuggerAgentImpl_BreakpointInfo};
#[cfg(feature = "v8")]
use crate::src::inspector::v8_debugger_barrier::V8DebuggerBarrier;
#[cfg(feature = "v8")]
use crate::src::inspector::v8_debugger_id::V8DebuggerId;
#[cfg(feature = "v8")]
use crate::src::inspector::v8_debugger_script::V8DebuggerScript;
#[cfg(feature = "v8")]
use crate::src::inspector::v8_heap_profiler_agent_impl::V8HeapProfilerAgentImpl_AsyncCallbacks;
#[cfg(feature = "v8")]
use crate::src::inspector::v8_inspector_session_impl::V8InspectorSessionImpl;
#[cfg(feature = "v8")]
use crate::src::inspector::v8_runtime_agent_impl::V8RuntimeAgentImpl;
#[cfg(feature = "v8")]
use crate::src::inspector::v8_stack_trace_impl::{AsyncStackTrace, StackFrame};
#[cfg(feature = "v8")]
use crate::src::libplatform::default_foreground_task_runner::{
    DefaultForegroundTaskRunner, DefaultForegroundTaskRunner_Nestability,
};
#[cfg(feature = "v8")]
use crate::src::libplatform::default_job::DefaultJobState;
#[cfg(feature = "v8")]
use crate::src::libplatform::default_worker_threads_task_runner::DefaultWorkerThreadsTaskRunner;
#[cfg(feature = "v8")]
use crate::src::logging::counters::Counters;
#[cfg(feature = "v8")]
use crate::src::logging::metrics::Recorder;
#[cfg(feature = "v8")]
use crate::src::maglev::hamt::HAMT_Iterator__StackEntry;
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_basic_block::BasicBlock;
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_code_generator::ParallelMoveResolver_Register_1_GapMoveTargets;
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_graph_builder::{MaglevGraphBuilder, MaglevGraphBuilder_MaglevSubGraphBuilder};
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_graph_labeller::MaglevGraphLabeller_NodeInfo;
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_ir::{DeoptFrame, NodeBase, ValueNode, VirtualObject};
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_pre_regalloc_codegen_processors::LiveRangeAndNextUseProcessor_NodeUse;
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_range::Range;
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_reducer::SubgraphBase_Variable;
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_regalloc::RegallocBlockInfo_RegallocLoopInfo;
#[cfg(feature = "v8")]
use crate::src::maglev::turbolev_escape_analysis::ObjectField;
#[cfg(feature = "v8")]
use crate::src::objects::contexts::{Context, NativeContext};
#[cfg(feature = "v8")]
use crate::src::objects::fixed_array::{FixedArray, WeakArrayList};
#[cfg(feature = "v8")]
use crate::src::objects::instance_type::InstanceType;
#[cfg(feature = "v8")]
use crate::src::objects::intl_objects::IcuBreakIteratorWithText;
#[cfg(feature = "v8")]
use crate::src::objects::shared_function_info::SharedFunctionInfo;
#[cfg(feature = "v8")]
use crate::src::objects::struct_::AccessorPair;
#[cfg(feature = "v8")]
use crate::src::objects::tagged::{
    Tagged_HeapObject, Tagged_Object, Tagged_Smi, internal_Tagged_351e1, internal_Tagged_c3d49,
};
#[cfg(feature = "v8")]
use crate::src::objects::tagged_impl::TaggedImpl;
#[cfg(feature = "v8")]
use crate::src::objects::union::Union_JSObject_bc8a;
#[cfg(feature = "v8")]
use crate::src::parsing::parser::Parser;
#[cfg(feature = "v8")]
use crate::src::parsing::parser_base::ParserBase_DeclarationParsingResult_Declaration;
#[cfg(feature = "v8")]
use crate::src::parsing::preparser::{PreParser, PreParserExpression};
#[cfg(feature = "v8")]
use crate::src::profiler::allocation_tracker::{AddressToTraceMap_RangeStack, AllocationTracker_ScriptData};
#[cfg(feature = "v8")]
use crate::src::profiler::cpu_profiler::CpuProfiler;
#[cfg(feature = "v8")]
use crate::src::profiler::heap_snapshot_generator::{HeapEntry, V8HeapExplorer_NativeContextTagInfo};
#[cfg(feature = "v8")]
use crate::src::profiler::profile_generator::{
    CodeEntry, CodeEntryAndPosition, InstructionStreamMap_CodeEntryMapInfo, ProfileNode,
};
#[cfg(feature = "v8")]
use crate::src::profiler::sampling_heap_profiler::SamplingHeapProfiler_Sample;
#[cfg(feature = "v8")]
use crate::src::regexp::regexp_bytecodes::Bytecode;
#[cfg(feature = "v8")]
use crate::src::runtime::runtime::Runtime_FunctionId;
#[cfg(feature = "v8")]
use crate::src::runtime::runtime_test::CodeCacheForTesting;
#[cfg(feature = "v8")]
use crate::src::runtime::runtime_test_wasm::WasmCompileControls;
#[cfg(feature = "v8")]
use crate::src::sandbox::cppheap_pointer_table::CppHeapPointerTableEntry;
#[cfg(feature = "v8")]
use crate::src::sandbox::external_pointer_table::ExternalPointerTableEntry;
#[cfg(feature = "v8")]
use crate::src::sandbox::js_dispatch_table::JSDispatchEntry;
#[cfg(feature = "v8")]
use crate::src::sandbox::sandbox::DefaultInSandboxAllocator;
#[cfg(feature = "v8")]
use crate::src::sandbox::segmented_table::SegmentedTable_Segment;
#[cfg(feature = "v8")]
use crate::src::sandbox::trusted_pointer_table::TrustedPointerTableEntry;
#[cfg(feature = "v8")]
use crate::src::snapshot::references::SerializerReference;
#[cfg(feature = "v8")]
use crate::src::snapshot::sort_builtins::{CallProbability, Cluster};
#[cfg(feature = "v8")]
use crate::src::tasks::cancelable_task::Cancelable;
#[cfg(feature = "v8")]
use crate::src::tasks::operations_barrier::OperationsBarrier;
#[cfg(feature = "v8")]
use crate::src::wasm::branch_hint_map::BranchHintMap;
#[cfg(feature = "v8")]
use crate::src::wasm::canonical_types::{TypeCanonicalizer_CanonicalGroup, TypeCanonicalizer_CanonicalSingletonGroup};
#[cfg(feature = "v8")]
use crate::src::wasm::module_compiler::AsyncCompileJob;
#[cfg(feature = "v8")]
use crate::src::wasm::streaming_decoder::StreamingDecoder_SectionBuffer;
#[cfg(feature = "v8")]
use crate::src::wasm::value_type::{CanonicalTypeIndex, ValueType};
#[cfg(feature = "v8")]
use crate::src::wasm::wasm_code_coverage::WasmModuleCoverageData;
#[cfg(feature = "v8")]
use crate::src::wasm::wasm_code_manager::{NativeModule, NativeModuleWireBytesStorage, WasmCode};
#[cfg(feature = "v8")]
use crate::src::wasm::wasm_debug::DebugInfoImpl_PerIsolateDebugData;
#[cfg(feature = "v8")]
use crate::src::wasm::wasm_engine::{
    NativeModuleCache_Key, WasmEngine_IsolateInfo_CodeToLogPerModule, WasmGCForegroundTask,
};
#[cfg(feature = "v8")]
use crate::src::wasm::wasm_js::{
    AsyncCompilationResolver, AsyncInstantiateCompileResultResolver, WasmModuleCompilation_Impl_Resolver,
};
#[cfg(feature = "v8")]
use crate::src::wasm::wasm_module::{AddressType, CompilationPriority, FunctionTypeFeedback, WasmModule, WireBytesRef};
#[cfg(feature = "v8")]
use crate::src::wasm::wasm_objects::WasmDispatchTableData;
#[cfg(feature = "v8")]
use crate::src::wasm::wasm_opcodes::WasmOpcode;
#[cfg(feature = "v8")]
use crate::src::wasm::wasm_value::WasmValue;
#[cfg(feature = "v8")]
use crate::src::wasm::wasm_wrapper_cache::WasmWrapperHandle;
#[cfg(feature = "v8")]
use crate::src::zone::zone::Zone;
#[cfg(feature = "v8")]
use crate::third_party::abseil_cpp::absl::container::flat_hash_set::flat_hash_set_string_view_8258;
#[cfg(feature = "v8")]
use crate::third_party::inspector_protocol::crdtp::dispatch::DomainDispatcher_WeakPtr;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator<_Tp> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<_Tp>,
}

#[cfg(feature = "unittests")]
pub type __Cr_allocator_AlignedSpace_f7226 = allocator<flags_internal_FlagOps_AlignedSpace_897_8158b<usize, 8>>;

#[cfg(feature = "unittests")]
pub type __Cr_allocator_AlignedSpace_a841a = allocator<flags_internal_FlagOps_AlignedSpace_897_7221b<bool, 1>>;

#[cfg(feature = "unittests")]
pub type __Cr_allocator_AlignedSpace_0f074 =
    allocator<flags_internal_FlagOps_AlignedSpace_897_7221b<TimeBudgetType, 4>>;

#[cfg(feature = "unittests")]
pub type __Cr_allocator_AlignedSpace_3cb66 = allocator<flags_internal_FlagOps_AlignedSpace_897_8158b<string, 24>>;

#[cfg(feature = "unittests")]
pub type __Cr_allocator_AlignedSpace_0b67f = allocator<flags_internal_FlagOps_AlignedSpace_897_7221b<Duration, 12>>;

#[cfg(feature = "unittests")]
pub type allocator_AnyInvocable_fn = allocator<AnyInvocable<Impl<CoreImpl_0_void_ce91>>>;

pub type allocator_AlignedType_1 = allocator<AlignedType<1, i8>>;

pub type allocator_AlignedType_8 = allocator<AlignedType<8, *mut rt::c_void>>;

#[cfg(feature = "unittests")]
pub type allocator_375c = allocator<BasicCrossThreadPersistent<GCed, StrongCrossThreadPersistentPolicy>>;

#[cfg(feature = "unittests")]
pub type allocator_3db1 = allocator<BasicCrossThreadPersistent<GCed, WeakCrossThreadPersistentPolicy>>;

#[cfg(feature = "unittests")]
pub type allocator_ce71 = allocator<BasicPersistent<GCed, StrongPersistentPolicy>>;

#[cfg(feature = "unittests")]
pub type allocator_75ea = allocator<BasicPersistent<GCed, WeakPersistentPolicy>>;

#[cfg(feature = "unittests")]
pub type allocator_77ff = allocator<BasicPersistent<EphemeronKey, StrongPersistentPolicy>>;

#[cfg(feature = "v8")]
pub type allocator_1ee2 = allocator<BasicPersistent<MicrotaskQueue, WeakPersistentPolicy>>;

#[cfg(feature = "v8")]
pub type allocator_Local = allocator<Worklist_Local<Tagged_HeapObject, 64>>;

pub type allocator_3ee4 = allocator<__hash_node<*const i8, *const i8>>;

#[cfg(feature = "redline")]
pub type allocator_2a07 = allocator<__hash_node<*const Identifier, *const Identifier>>;

#[cfg(feature = "unittests")]
pub type allocator_c995 = allocator<__hash_node<*const HeapEntry, *const HeapEntry>>;

#[cfg(feature = "v8")]
pub type allocator_0e29 = allocator<__hash_node<*const MemoryChunk, *const MemoryChunk>>;

#[cfg(feature = "v8")]
pub type allocator_1141 = allocator<__hash_node<*const Zone, *const Zone>>;

#[cfg(feature = "v8")]
pub type allocator_94f0 = allocator<__hash_node<*const BasicBlock, *const BasicBlock>>;

#[cfg(feature = "v8")]
pub type allocator_8d95 = allocator<__hash_node<*const DeoptFrame, *const DeoptFrame>>;

#[cfg(feature = "v8")]
pub type allocator_fc6c = allocator<__hash_node<*const VirtualObject, *const VirtualObject>>;

#[cfg(feature = "torque_base")]
pub type allocator_5322 = allocator<__hash_node<*const ClassType, *const ClassType>>;

#[cfg(feature = "torque_base")]
pub type allocator_aeae = allocator<__hash_node<*const Macro, *const Macro>>;

pub type allocator___hash_node_i32_ptr_void_ptr = allocator<__hash_node<*mut i32, *mut i32>>;

pub type allocator___hash_node_i32_void_ptr = allocator<__hash_node<i32, i32>>;

pub type allocator___hash_node_isize_void_ptr = allocator<__hash_node<isize, isize>>;

#[cfg(feature = "redline")]
pub type allocator_a2b0 = allocator<__hash_node<*mut Statement, *mut Statement>>;

#[cfg(feature = "v8")]
pub type allocator_6b4e = allocator<__hash_node<__hash_value_type_a458, pair_3afd>>;

#[cfg(feature = "v8")]
pub type allocator_86cf = allocator<__hash_node<__hash_value_type_const_void_ptr_38e5, pair_const_void_ptr_c98d>>;

#[cfg(feature = "v8")]
pub type allocator_3772 =
    allocator<__hash_node<__hash_value_type_i32_shared_ptr_WasmWrapperHandle, pair_const_i32_f71e>>;

#[cfg(feature = "v8")]
pub type allocator_edc7 = allocator<__hash_node<__hash_value_type_i32_shared_ptr_InjectedScript, pair_const_i32_3936>>;

#[cfg(feature = "v8")]
pub type allocator_0145 =
    allocator<__hash_node<__hash_value_type_i32_shared_ptr_InspectedContext, pair_const_i32_6dc7>>;

#[cfg(feature = "v8")]
pub type allocator_602c = allocator<__hash_node<__hash_value_type_i32_weak_ptr_AsyncStackTrace, pair_const_i32_3b35>>;

#[cfg(feature = "v8")]
pub type allocator_ac9b = allocator<__hash_node<__hash_value_type_i32_weak_ptr_V8DebuggerBarrier, pair_const_i32_534b>>;

#[cfg(feature = "v8")]
pub type allocator_fb1f = allocator<__hash_node<__hash_value_type_i32_Global_Value, pair_const_i32_Global_Value>>;

#[cfg(feature = "v8")]
pub type allocator_d2d2 = allocator<__hash_node<__hash_value_type_i32_Handle_Object, pair_const_i32_Handle_Object>>;

#[cfg(feature = "v8")]
pub type allocator_8a49 =
    allocator<__hash_node<__hash_value_type_i32_Handle_ScopeInfo, pair_const_i32_Handle_ScopeInfo>>;

#[cfg(feature = "v8")]
pub type allocator_fe2d =
    allocator<__hash_node<__hash_value_type_i32_Tagged_ScopeInfo, pair_const_i32_Tagged_ScopeInfo>>;

pub type allocator_adf0 = allocator<__hash_node<__hash_value_type_pair_i32_i32_i32, pair_const_pair_i32_i32_i32>>;

#[cfg(feature = "torque_base")]
pub type allocator_617b = allocator<__hash_node<__hash_value_type_string_9645, pair_const_string_5287>>;

#[cfg(feature = "torque_base")]
pub type allocator_e4eb = allocator<__hash_node<__hash_value_type_string_0be9, pair_const_string_0af9>>;

#[cfg(feature = "redline")]
pub type allocator_5b20 =
    allocator<__hash_node<__hash_value_type_string_view_BindingInfo, pair_const_string_view_BindingInfo>>;

#[cfg(feature = "v8")]
pub type allocator_2c80 =
    allocator<__hash_node<__hash_value_type_usize_weak_ptr_AsyncStackTrace, pair_const_usize_418c>>;

#[cfg(feature = "v8")]
pub type allocator_2b16 =
    allocator<__hash_node<__hash_value_type_usize_Global_Context, pair_const_usize_Global_Context>>;

#[cfg(feature = "shell")]
pub type allocator_c5a5 =
    allocator<__hash_node<__hash_value_type_Global_Module_string, pair_const_Global_Module_string>>;

#[cfg(feature = "shell")]
pub type allocator_dd20 = allocator<__hash_node<__hash_value_type_TaskRunner_ptr_c9b3, pair_b085>>;

#[cfg(feature = "v8")]
pub type allocator_ce01 =
    allocator<__hash_node<__hash_value_type_JSDispatchHandle_u32, pair_const_JSDispatchHandle_u32>>;

#[cfg(feature = "v8")]
pub type allocator_de0f =
    allocator<__hash_node<__hash_value_type_Handle_HeapObject_usize, pair_const_Handle_HeapObject_usize>>;

#[cfg(feature = "v8")]
pub type allocator_fc35 = allocator<__hash_node<__hash_value_type_c768, pair_0cf4>>;

#[cfg(feature = "v8")]
pub type allocator_929f = allocator<__hash_node<__hash_value_type_Tagged_HeapObject_Tagged_Map, pair_b12d>>;

#[cfg(feature = "v8")]
pub type allocator_723c =
    allocator<__hash_node<__hash_value_type_Tagged_Map_JSObjectFieldStats, pair_const_Tagged_Map_7408>>;

#[cfg(feature = "v8")]
pub type allocator_c8f4 = allocator<__hash_node<__hash_value_type_9ecf, pair_9265>>;

#[cfg(feature = "v8")]
pub type allocator_1a66 = allocator<__hash_node<__hash_value_type_eca0, pair_90cb>>;

#[cfg(feature = "v8")]
pub type allocator_6c1c = allocator<__hash_node<__hash_value_type_String16_716b, pair_const_String16_041c>>;

#[cfg(feature = "v8")]
pub type allocator_c69d = allocator<__hash_node<__hash_value_type_ebdf, pair_d8d8>>;

#[cfg(feature = "v8")]
pub type allocator_8da9 = allocator<__hash_node<__hash_value_type_void_ptr_106d, pair_const_void_ptr_43a2>>;

#[cfg(feature = "v8")]
pub type allocator_15da = allocator<__hash_node<pair_d290, pair_d290>>;

pub type allocator___hash_node_string_void_ptr = allocator<__hash_node<string, string>>;

#[cfg(feature = "redline")]
pub type allocator_2a91 =
    allocator<__hash_node<*mut __Cr_vector_Statement_ptr_35b77, *mut __Cr_vector_Statement_ptr_35b77>>;

pub type allocator___hash_node_u32_void_ptr = allocator<__hash_node<u32, u32>>;

pub type allocator___hash_node_usize_void_ptr = allocator<__hash_node<usize, usize>>;

#[cfg(feature = "shell")]
pub type allocator_3778 = allocator<__hash_node<*mut DynamicImportData, *mut DynamicImportData>>;

pub type allocator_5811 =
    allocator<__hash_node<*mut TracingController_TraceStateObserver, *mut TracingController_TraceStateObserver>>;

#[cfg(feature = "v8")]
pub type allocator_b665 = allocator<__hash_node<*mut AllocationObserver, *mut AllocationObserver>>;

#[cfg(feature = "v8")]
pub type allocator_0606 = allocator<__hash_node<*mut CodeEntry, *mut CodeEntry>>;

#[cfg(feature = "v8")]
pub type allocator___hash_node_Isolate_ptr_void_ptr = allocator<__hash_node<*mut Isolate, *mut Isolate>>;

#[cfg(feature = "v8")]
pub type allocator_3048 = allocator<__hash_node<Tagged_HeapObject, Tagged_HeapObject>>;

#[cfg(feature = "v8")]
pub type allocator_a487 = allocator<__hash_node<Tagged_Object, Tagged_Object>>;

#[cfg(feature = "v8")]
pub type allocator___hash_node_Node_ptr_void_ptr = allocator<__hash_node<*mut Node, *mut Node>>;

#[cfg(feature = "unittests")]
pub type allocator___hash_node_OpIndex_void_ptr = allocator<__hash_node<OpIndex, OpIndex>>;

#[cfg(feature = "torque_base")]
pub type allocator___hash_node_Block_ptr_void_ptr = allocator<__hash_node<*mut Block, *mut Block>>;

#[cfg(feature = "torque_base")]
pub type allocator_9202 = allocator<__hash_node<BuiltinPointerType, BuiltinPointerType>>;

#[cfg(feature = "torque_base")]
pub type allocator___hash_node_UnionType_void_ptr = allocator<__hash_node<UnionType, UnionType>>;

#[cfg(feature = "unittests")]
pub type allocator_bf54 = allocator<__hash_node<*mut MockPlatform_MockJobHandle, *mut MockPlatform_MockJobHandle>>;

#[cfg(feature = "unittests")]
pub type allocator_e69c = allocator<
    __hash_node<
        *mut crate::test_::unittests::wasm::wasm_metrics_unittest::MockPlatform_MockJobHandle,
        *mut crate::test_::unittests::wasm::wasm_metrics_unittest::MockPlatform_MockJobHandle,
    >,
>;

#[cfg(feature = "unittests")]
pub type allocator_29d9 = allocator<__hash_node<CanonicalTypeIndex, CanonicalTypeIndex>>;

#[cfg(feature = "v8")]
pub type allocator_780a = allocator<__hash_node<*mut NativeModule, *mut NativeModule>>;

#[cfg(feature = "v8")]
pub type allocator_7c32 = allocator<__hash_node<TypeCanonicalizer_CanonicalGroup, TypeCanonicalizer_CanonicalGroup>>;

#[cfg(feature = "v8")]
pub type allocator_f04b =
    allocator<__hash_node<TypeCanonicalizer_CanonicalSingletonGroup, TypeCanonicalizer_CanonicalSingletonGroup>>;

#[cfg(feature = "v8")]
pub type allocator_f69e = allocator<__hash_node<*mut WasmCode, *mut WasmCode>>;

#[cfg(feature = "v8")]
pub type allocator___hash_node_WeakPtr_ptr_void_ptr =
    allocator<__hash_node<*mut DomainDispatcher_WeakPtr, *mut DomainDispatcher_WeakPtr>>;

#[cfg(feature = "v8")]
pub type allocator___hash_node_String16_void_ptr = allocator<__hash_node<String16, String16>>;

pub type allocator___hash_node_void_ptr_void_ptr = allocator<__hash_node<*mut rt::c_void, *mut rt::c_void>>;

pub type allocator___list_node_tuple_i8_void_ptr = allocator<__list_node<__Cr_tuple_39ed7<i8>>>;

#[cfg(feature = "unittests")]
pub type allocator_822b = allocator<__list_node<__Cr_tuple_39ed7<variant_i8_ElementOfImplCorpusType>>>;

#[cfg(feature = "unittests")]
pub type allocator_0b87 = allocator<__list_node<__Cr_tuple_39ed7<variant_09ab>>>;

#[cfg(feature = "cctest")]
pub type allocator_7ea1 = allocator<__shared_ptr_emplace<MetricsRecorder, 40>>;

#[cfg(feature = "unittests")]
pub type allocator_5460 =
    allocator<__shared_ptr_emplace<DefaultPlatformTest_PumpMessageLoopNested_Test_TestBody_Lambda, 8>>;

#[cfg(feature = "unittests")]
pub type allocator_9aa3 = allocator<__shared_ptr_emplace<ValueSerializerTestWithSharedArrayBufferClone_SharedArrayBufferCloneErrorCanInvokeApiConstructor_Test_TestBody_Lambda, 8>>;

#[cfg(feature = "unittests")]
pub type allocator_2638 =
    allocator<__shared_ptr_emplace<ValueSerializerTestWithHostObject_RoundTripSameObject_Test_TestBody_Lambda_3293, 8>>;

#[cfg(feature = "unittests")]
pub type allocator_9c8f =
    allocator<__shared_ptr_emplace<ValueSerializerTestWithHostObject_RoundTripSameObject_Test_TestBody_Lambda_3298, 8>>;

#[cfg(feature = "unittests")]
pub type allocator_d865 = allocator<
    __shared_ptr_emplace<
        ValueSerializerTestWithHostObject_RoundTripHostJSObjectWithoutCustomHostObject_Test_TestBody_Lambda,
        1,
    >,
>;

#[cfg(feature = "unittests")]
pub type allocator_af17 = allocator<
    __shared_ptr_emplace<ValueSerializerTestWithHostObject_RoundTripHostJSObject_Test_TestBody_Lambda_3335, 1>,
>;

#[cfg(feature = "unittests")]
pub type allocator_f0f8 = allocator<
    __shared_ptr_emplace<ValueSerializerTestWithHostObject_RoundTripHostJSObject_Test_TestBody_Lambda_3343, 8>,
>;

#[cfg(feature = "unittests")]
pub type allocator_2d86 = allocator<
    __shared_ptr_emplace<ValueSerializerTestWithHostObject_RoundTripHostJSObject_Test_TestBody_Lambda_3349, 8>,
>;

#[cfg(feature = "unittests")]
pub type allocator_df2f = allocator<
    __shared_ptr_emplace<ValueSerializerTestWithHostObject_RoundTripJSErrorObject_Test_TestBody_Lambda_3367, 1>,
>;

#[cfg(feature = "unittests")]
pub type allocator_d2f0 = allocator<
    __shared_ptr_emplace<ValueSerializerTestWithHostObject_RoundTripHostJSErrorObject_Test_TestBody_Lambda_3392, 1>,
>;

#[cfg(feature = "unittests")]
pub type allocator_2245 = allocator<
    __shared_ptr_emplace<ValueSerializerTestWithHostObject_RoundTripHostJSErrorObject_Test_TestBody_Lambda_3400, 8>,
>;

#[cfg(feature = "unittests")]
pub type allocator_3b40 = allocator<
    __shared_ptr_emplace<ValueSerializerTestWithHostObject_RoundTripHostJSErrorObject_Test_TestBody_Lambda_3406, 8>,
>;

#[cfg(feature = "unittests")]
pub type allocator_1d39 = allocator<
    __shared_ptr_emplace<
        ValueSerializerTestWithHostArrayBufferView_RoundTripUint8ArrayInput_Test_TestBody_Lambda_3439,
        8,
    >,
>;

#[cfg(feature = "unittests")]
pub type allocator_a283 = allocator<
    __shared_ptr_emplace<
        ValueSerializerTestWithHostArrayBufferView_RoundTripUint8ArrayInput_Test_TestBody_Lambda_3445,
        8,
    >,
>;

#[cfg(feature = "cctest")]
pub type allocator_b803 = allocator<__shared_ptr_emplace<CustomInSandboxAllocator, 24>>;

#[cfg(feature = "cctest")]
pub type allocator_cd3f = allocator<__shared_ptr_emplace<DummyAllocator, 24>>;

#[cfg(feature = "cctest")]
pub type allocator_3a3d = allocator<__shared_ptr_emplace<NullptrAllocator, 8>>;

#[cfg(feature = "cctest")]
pub type allocator_62a5 = allocator<__shared_ptr_emplace<TestWasmAbortStreamingAfterContextDisposal_Resolver, 8>>;

pub type allocator_50cb = allocator<__shared_ptr_emplace<bool, 1>>;

#[cfg(feature = "samples")]
pub type allocator_51e4 = allocator<__shared_ptr_emplace<DefaultPlatform, 16>>;

#[cfg(feature = "tests")]
pub type allocator_9b4c = allocator<__shared_ptr_emplace<TestPlatform, 24>>;

#[cfg(feature = "v8")]
pub type allocator_b354 = allocator<__shared_ptr_emplace<RelativeDateTimeFormatter, 88>>;

#[cfg(feature = "v8")]
pub type allocator_f154 = allocator<__shared_ptr_emplace<LocalizedNumberFormatter, 312>>;

#[cfg(feature = "redline")]
pub type allocator_44b7 = allocator<__shared_ptr_emplace<RarityState, 288>>;

pub type allocator_44fc = allocator<__shared_ptr_emplace<string, 24>>;

#[cfg(feature = "unittests")]
pub type allocator_17cc = allocator<__shared_ptr_emplace<tuple_bool_bool, 2>>;

#[cfg(feature = "unittests")]
pub type allocator_208e = allocator<__shared_ptr_emplace<tuple_i32_TestCaseData, 32>>;

#[cfg(feature = "unittests")]
pub type allocator_baf7 = allocator<__shared_ptr_emplace<tuple_d5eb, 3>>;

#[cfg(feature = "unittests")]
pub type allocator_c6eb = allocator<__shared_ptr_emplace<tuple_ce01, 3>>;

#[cfg(feature = "unittests")]
pub type allocator_be62 = allocator<__shared_ptr_emplace<tuple_016c, 2>>;

#[cfg(feature = "unittests")]
pub type allocator_0c7a = allocator<__shared_ptr_emplace<tuple_ParameterType_i32, 8>>;

#[cfg(feature = "unittests")]
pub type allocator_4abd = allocator<__shared_ptr_emplace<tuple_ValueType_bool_SharedFlag, 8>>;

#[cfg(feature = "unittests")]
pub type allocator_6aba = allocator<__shared_ptr_emplace<tuple_ValueType_SharedFlag, 8>>;

pub type allocator_3f30 = allocator<__shared_ptr_emplace<vector_JsType, 24>>;

#[cfg(feature = "v8")]
pub type allocator_2e0e = allocator<__shared_ptr_emplace<__Cr_vector_Chunk_9d677, 24>>;

#[cfg(feature = "v8")]
pub type allocator_c614 = allocator<__shared_ptr_emplace<__Cr_vector_Chunk_a85c2, 24>>;

#[cfg(feature = "v8")]
pub type allocator_a978 = allocator<__shared_ptr_emplace<__Cr_vector_Chunk_72ce0, 24>>;

#[cfg(feature = "v8")]
pub type allocator_f76d = allocator<__shared_ptr_emplace<__Cr_vector_Chunk_c13ac, 24>>;

#[cfg(feature = "unittests")]
pub type allocator_046f = allocator<__shared_ptr_emplace<testing_OnceAction_fn_b5201, 32>>;

#[cfg(feature = "unittests")]
pub type allocator_b5bf = allocator<__shared_ptr_emplace<testing_OnceAction_fn_a9deb, 32>>;

#[cfg(feature = "unittests")]
pub type allocator_767c = allocator<__shared_ptr_emplace<OnceAction_fn_IgnoreIncomingArguments_OnceImpl_Reduction, 16>>;

pub type allocator_db56 = allocator<__shared_ptr_emplace<usize, 8>>;

#[cfg(feature = "shell")]
pub type allocator_44cb = allocator<__shared_ptr_emplace<ModuleEmbedderData, 176>>;

#[cfg(feature = "shell")]
pub type allocator_c19e = allocator<__shared_ptr_emplace<AsyncHooksWrap, 48>>;

#[cfg(feature = "shell")]
pub type allocator_15ed = allocator<__shared_ptr_emplace<DelayedTasksPlatform_DelayedTaskRunner, 32>>;

#[cfg(feature = "v8")]
pub type allocator_c63d = allocator<__shared_ptr_emplace<WasmModuleCompilation_Impl_Resolver, 40>>;

#[cfg(feature = "v8")]
pub type allocator_997b = allocator<__shared_ptr_emplace<WasmStreaming, 8>>;

#[cfg(feature = "shell")]
pub type allocator_985a = allocator<__shared_ptr_emplace<Worker, 208>>;

#[cfg(feature = "v8")]
pub type allocator_843f = allocator<__shared_ptr_emplace<AsyncCompilationResolver, 40>>;

#[cfg(feature = "v8")]
pub type allocator_ec29 = allocator<__shared_ptr_emplace<AsyncInstantiateCompileResultResolver, 48>>;

#[cfg(feature = "v8")]
pub type allocator_a7c2 = allocator<__shared_ptr_emplace<CodeCacheForTesting, 48>>;

#[cfg(feature = "v8")]
pub type allocator_cfcd = allocator<__shared_ptr_emplace<CppgcPlatformAdapter, 40>>;

#[cfg(feature = "v8")]
pub type allocator_877d = allocator<__shared_ptr_emplace<DefaultInSandboxAllocator, 40>>;

#[cfg(feature = "unittests")]
pub type allocator_3cba = allocator<__shared_ptr_emplace<DeleteNative, 1>>;

#[cfg(feature = "unittests")]
pub type allocator_fdb8 = allocator<__shared_ptr_emplace<MockPlatform_MockForegroundTaskRunner, 16>>;

#[cfg(feature = "unittests")]
pub type allocator_5bcc = allocator<__shared_ptr_emplace<MockTaskRunner, 24>>;

#[cfg(feature = "v8")]
pub type allocator_c998 = allocator<__shared_ptr_emplace<Counters, 8944>>;

#[cfg(feature = "unittests")]
pub type allocator_b431 = allocator<__shared_ptr_emplace<DeleteCounter, 8>>;

#[cfg(feature = "testing")]
pub type allocator_a1d9 = allocator<__shared_ptr_emplace<FrontendChannelImpl, 48>>;

#[cfg(feature = "v8")]
pub type allocator_511a = allocator<__shared_ptr_emplace<FutexManagedObjectWaitList, 16>>;

#[cfg(feature = "v8")]
pub type allocator_02c1 = allocator<__shared_ptr_emplace<IcuBreakIteratorWithText, 16>>;

#[cfg(feature = "v8")]
pub type allocator_e2d2 = allocator<__shared_ptr_emplace<OperationsBarrier, 32>>;

#[cfg(feature = "v8")]
pub type allocator_7e11 = allocator<__shared_ptr_emplace<WasmDispatchTableData, 40>>;

#[cfg(feature = "unittests")]
pub type allocator_45a4 = allocator<__shared_ptr_emplace<WithSharedManagedTag, 4>>;

#[cfg(feature = "v8")]
pub type allocator_6eef = allocator<__shared_ptr_emplace<OsrHelper, 16>>;

#[cfg(feature = "unittests")]
pub type allocator_b53f =
    allocator<__shared_ptr_emplace<crate::test_::unittests::heap::memory_reducer_unittest::MockTaskRunner, 24>>;

#[cfg(feature = "v8")]
pub type allocator_76a3 = allocator<__shared_ptr_emplace<Recorder, 104>>;

#[cfg(feature = "torque_base")]
pub type allocator_de51 = allocator<__shared_ptr_emplace<LocationReference, 528>>;

#[cfg(feature = "unittests")]
pub type allocator_f212 = allocator<__shared_ptr_emplace<CompileResolver, 40>>;

#[cfg(feature = "unittests")]
pub type allocator_9669 = allocator<__shared_ptr_emplace<MockPlatform_MockTaskRunner, 64>>;

#[cfg(feature = "unittests")]
pub type allocator_f5e3 = allocator<
    __shared_ptr_emplace<
        crate::test_::unittests::wasm::streaming_compilation_unittest::MockPlatform_MockTaskRunner,
        136,
    >,
>;

#[cfg(feature = "v8")]
pub type allocator_d242 = allocator<__shared_ptr_emplace<NativeModuleWireBytesStorage, 24>>;

#[cfg(feature = "unittests")]
pub type allocator_1844 = allocator<__shared_ptr_emplace<TestResolver, 40>>;

#[cfg(feature = "unittests")]
pub type allocator_2191 =
    allocator<__shared_ptr_emplace<crate::test_::unittests::wasm::compilation_cache_unittest::TestResolver, 32>>;

#[cfg(feature = "unittests")]
pub type allocator_c329 = allocator<__shared_ptr_emplace<EmptyResolver, 8>>;

#[cfg(feature = "unittests")]
pub type allocator_8335 =
    allocator<__shared_ptr_emplace<crate::test_::unittests::wasm::wasm_metrics_unittest::MetricsRecorder, 80>>;

#[cfg(feature = "v8")]
pub type allocator_6724 = allocator<__shared_ptr_emplace<StreamingDecoder_SectionBuffer, 40>>;

#[cfg(feature = "unittests")]
pub type allocator_6712 = allocator<__shared_ptr_emplace<WasmCompileHelper_TestResolver, 16>>;

#[cfg(feature = "v8")]
pub type allocator_511b = allocator<__shared_ptr_emplace<WasmModule, 824>>;

#[cfg(feature = "v8")]
pub type allocator_f236 = allocator<__shared_ptr_emplace<WasmModuleCoverageData, 24>>;

#[cfg(feature = "v8")]
pub type allocator_5b0f = allocator<__shared_ptr_emplace<WasmWrapperHandle, 16>>;

#[cfg(feature = "fuzzers")]
pub type allocator_f4e8 = allocator<__shared_ptr_emplace<AsyncFuzzerResolver, 32>>;

#[cfg(feature = "fuzzers")]
pub type allocator_1f49 = allocator<__shared_ptr_emplace<crate::test_::fuzzer::wasm::streaming::TestResolver, 64>>;

#[cfg(feature = "v8")]
pub type allocator_c25c = allocator<__shared_ptr_emplace<DefaultForegroundTaskRunner, 184>>;

#[cfg(feature = "v8")]
pub type allocator_5f48 = allocator<__shared_ptr_emplace<DefaultJobState, 104>>;

#[cfg(feature = "v8")]
pub type allocator_813b = allocator<__shared_ptr_emplace<DefaultWorkerThreadsTaskRunner, 216>>;

#[cfg(feature = "v8")]
pub type allocator_d93c = allocator<__shared_ptr_emplace<InjectedScript, 208>>;

#[cfg(feature = "v8")]
pub type allocator_2c5c = allocator<__shared_ptr_emplace<StackFrame, 88>>;

#[cfg(feature = "v8")]
pub type allocator_9dd9 = allocator<__shared_ptr_emplace<V8DebuggerBarrier, 16>>;

#[cfg(feature = "v8")]
pub type allocator_3911 = allocator<__shared_ptr_emplace<V8HeapProfilerAgentImpl_AsyncCallbacks, 64>>;

#[cfg(feature = "testing")]
pub type allocator_5014 = allocator<__shared_ptr_emplace<FuncData, 48>>;

#[cfg(feature = "testing")]
pub type allocator_7bf0 = allocator<__shared_ptr_emplace<ManagedData, 16>>;

pub type allocator___tree_node_u16_void_ptr = allocator<__Cr___tree_node_51565<u16, u16>>;

#[cfg(feature = "unittests")]
pub type allocator_7a9c = allocator<__Cr___tree_node_c55ed<*const CopyAssignable, *const CopyAssignable>>;

#[cfg(feature = "v8")]
pub type allocator_c189 = allocator<__Cr___tree_node_c55ed<*const MemoryChunk, *const MemoryChunk>>;

#[cfg(feature = "unittests")]
pub type allocator_154b = allocator<__Cr___tree_node_c55ed<*const MoveAssignable, *const MoveAssignable>>;

#[cfg(feature = "unittests")]
pub type allocator_0d14 = allocator<__Cr___tree_node_c55ed<*const NotAssignable, *const NotAssignable>>;

#[cfg(feature = "torque_base")]
pub type allocator_299f = allocator<__Cr___tree_node_c55ed<*const Item, *const Item>>;

#[cfg(feature = "torque_base")]
pub type allocator_cbad = allocator<__Cr___tree_node_c55ed<*const Type, *const Type>>;

#[cfg(feature = "unittests")]
pub type allocator_1c61 = allocator<__Cr___tree_node_c55ed<*mut BasePage, *mut BasePage>>;

#[cfg(feature = "v8")]
pub type allocator_8d01 = allocator<__Cr___tree_node_c55ed<*mut HeapObjectHeader, *mut HeapObjectHeader>>;

#[cfg(feature = "v8")]
pub type allocator_9dc1 =
    allocator<__Cr___tree_node_c55ed<MarkingWorklists_WeakCallbackItem, MarkingWorklists_WeakCallbackItem>>;

pub type allocator___tree_node_f64_void_ptr = allocator<__Cr___tree_node_c55ed<f64, f64>>;

pub type allocator___tree_node_f32_void_ptr = allocator<__Cr___tree_node_51565<f32, f32>>;

pub type allocator___tree_node_i32_void_ptr = allocator<__Cr___tree_node_51565<i32, i32>>;

pub type allocator___tree_node_i64_void_ptr = allocator<__Cr___tree_node_c55ed<i64, i64>>;

pub type allocator___tree_node_isize_void_ptr = allocator<__Cr___tree_node_c55ed<isize, isize>>;

#[cfg(feature = "unittests")]
pub type allocator___tree_node_RuneRange_void_ptr = allocator<__Cr___tree_node_51565<RuneRange, RuneRange>>;

pub type allocator___tree_node_i16_void_ptr = allocator<__Cr___tree_node_51565<i16, i16>>;

pub type allocator___tree_node_i8_void_ptr = allocator<__Cr___tree_node_51565<i8, i8>>;

#[cfg(feature = "benchmarks")]
pub type allocator_e322 = allocator<__Cr___tree_node_c55ed<__value_type_d5ee, pair_6126>>;

#[cfg(feature = "torque_base")]
pub type allocator_574c = allocator<__Cr___tree_node_c55ed<__value_type_fn_Symbol, pair_const_fn_Symbol>>;

#[cfg(feature = "testing")]
pub type allocator_a564 = allocator<__Cr___tree_node_c55ed<__value_type_i32_fd3b, pair_const_i32_deb7>>;

#[cfg(feature = "unittests")]
pub type allocator_e7c9 =
    allocator<__Cr___tree_node_51565<__value_type_i32_MoveOnlyType_i32, pair_const_i32_MoveOnlyType_i32>>;

#[cfg(feature = "v8")]
pub type allocator_e916 =
    allocator<__Cr___tree_node_c55ed<__value_type_i32_Handle_Script, pair_const_i32_Handle_Script>>;

#[cfg(feature = "v8")]
pub type allocator_c2e5 =
    allocator<__Cr___tree_node_c55ed<__value_type_pair_i32_String16_f64, pair_const_pair_i32_String16_f64>>;

#[cfg(feature = "v8")]
pub type allocator_55cf =
    allocator<__Cr___tree_node_c55ed<__value_type_pair_i32_String16_i32, pair_const_pair_i32_String16_i32>>;

pub type allocator_954f =
    allocator<__Cr___tree_node_c55ed<__value_type_pair_isize_isize_i32, pair_const_pair_isize_isize_i32>>;

#[cfg(feature = "shell")]
pub type allocator_ebb0 = allocator<__Cr___tree_node_c55ed<__value_type_73d7, pair_9589>>;

#[cfg(feature = "shell")]
pub type allocator_d320 = allocator<__Cr___tree_node_c55ed<__value_type_0e08, pair_4c43>>;

#[cfg(feature = "shell")]
pub type allocator_6ad8 = allocator<__Cr___tree_node_c55ed<__value_type_4569, pair_f574>>;

pub type allocator_88ad =
    allocator<__Cr___tree_node_c55ed<__value_type_pair_usize_usize_bool, pair_const_pair_usize_usize_bool>>;

pub type allocator_9b4d =
    allocator<__Cr___tree_node_c55ed<__value_type_pair_usize_usize_u32, pair_const_pair_usize_usize_u32>>;

#[cfg(feature = "shell")]
pub type allocator_1706 = allocator<__Cr___tree_node_c55ed<__value_type_1711, pair_ef31>>;

#[cfg(feature = "redline")]
pub type allocator_4725 =
    allocator<__Cr___tree_node_c55ed<__Cr___value_type_string_Entry_b9584, __Cr_pair_const_string_Entry_2a43b>>;

#[cfg(feature = "redline")]
pub type allocator_6a3b =
    allocator<__Cr___tree_node_c55ed<__Cr___value_type_string_Entry_94c25, __Cr_pair_const_string_Entry_cdd78>>;

#[cfg(feature = "redline")]
pub type allocator_2a65 =
    allocator<__Cr___tree_node_c55ed<__Cr___value_type_string_Entry_88e92, __Cr_pair_const_string_Entry_90ce0>>;

pub type allocator_ce6d =
    allocator<__Cr___tree_node_c55ed<__value_type_string_pair_usize_usize, pair_const_string_pair_usize_usize>>;

#[cfg(feature = "torque_base")]
pub type allocator_9929 = allocator<__Cr___tree_node_c55ed<__value_type_string_5731, pair_const_string_ab2a>>;

#[cfg(feature = "unittests")]
pub type allocator_5891 =
    allocator<__Cr___tree_node_c55ed<__value_type_string_Global_Module, pair_const_string_Global_Module>>;

pub type allocator_ae49 = allocator<__Cr___tree_node_c55ed<__value_type_string_view_i32, pair_const_string_view_i32>>;

#[cfg(feature = "testing")]
pub type allocator_ce09 =
    allocator<__Cr___tree_node_c55ed<__value_type_vector_u16_Global_Module, pair_const_vector_u16_Global_Module>>;

#[cfg(feature = "v8")]
pub type allocator_4deb = allocator<__Cr___tree_node_c55ed<__value_type_u32_NameMap, pair_const_u32_NameMap>>;

#[cfg(feature = "v8")]
pub type allocator_ac0c = allocator<__Cr___tree_node_c55ed<__value_type_usize_f017, pair_const_usize_0dee>>;

#[cfg(feature = "unittests")]
pub type allocator_94d0 =
    allocator<__Cr___tree_node_c55ed<__value_type_usize_MoveOnlyType_usize, pair_const_usize_MoveOnlyType_usize>>;

#[cfg(feature = "v8")]
pub type allocator_f4fb = allocator<__Cr___tree_node_c55ed<__value_type_Isolate_ptr_b0c6, pair_Isolate_ptr_3e0a>>;

#[cfg(feature = "torque_base")]
pub type allocator_3a15 = allocator<__Cr___tree_node_c55ed<__value_type_SourceId_e699, pair_const_SourceId_4ea1>>;

#[cfg(feature = "unittests")]
pub type allocator_e324 =
    allocator<__Cr___tree_node_51565<__value_type_ShuffleKey_const_array_i8_16, pair_const_ShuffleKey_6bb4>>;

pub type allocator___tree_node_string_void_ptr = allocator<__Cr___tree_node_c55ed<string, string>>;

#[cfg(feature = "testing")]
pub type allocator___tree_node_Expectation_void_ptr = allocator<__Cr___tree_node_c55ed<Expectation, Expectation>>;

#[cfg(feature = "testing")]
pub type allocator_1d31 =
    allocator<__Cr___tree_node_c55ed<*mut UntypedFunctionMockerBase, *mut UntypedFunctionMockerBase>>;

pub type allocator___tree_node_u8_void_ptr = allocator<__Cr___tree_node_51565<u8, u8>>;

pub type allocator___tree_node_u32_void_ptr = allocator<__Cr___tree_node_51565<u32, u32>>;

pub type allocator___tree_node_u64_void_ptr = allocator<__Cr___tree_node_c55ed<u64, u64>>;

pub type allocator___tree_node_usize_void_ptr = allocator<__Cr___tree_node_c55ed<usize, usize>>;

pub type allocator_67ed = allocator<__Cr___tree_node_c55ed<AddressRegion, AddressRegion>>;

pub type allocator___tree_node_Region_ptr_void_ptr =
    allocator<__Cr___tree_node_c55ed<*mut RegionAllocator_Region, *mut RegionAllocator_Region>>;

#[cfg(feature = "unittests")]
pub type allocator_b59d = allocator<__Cr___tree_node_c55ed<*mut NormalPage, *mut NormalPage>>;

#[cfg(feature = "unittests")]
pub type allocator_b7cd = allocator<__Cr___tree_node_c55ed<PositionTableEntry, PositionTableEntry>>;

#[cfg(feature = "unittests")]
pub type allocator___tree_node_Tagged_Smi_void_ptr = allocator<__Cr___tree_node_c55ed<Tagged_Smi, Tagged_Smi>>;

#[cfg(feature = "v8")]
pub type allocator_b5d0 = allocator<__Cr___tree_node_c55ed<*mut Variable, *mut Variable>>;

#[cfg(feature = "unittests")]
pub type allocator_570f = allocator<__Cr___tree_node_c55ed<InstructionOperand, InstructionOperand>>;

#[cfg(feature = "v8")]
pub type __Cr_allocator___tree_node_Node_ptr_void_ptr_26553 = allocator<__Cr___tree_node_c55ed<*mut Node, *mut Node>>;

#[cfg(feature = "v8")]
pub type allocator___tree_node_RpoNumber_void_ptr = allocator<__Cr___tree_node_51565<RpoNumber, RpoNumber>>;

#[cfg(feature = "unittests")]
pub type allocator___tree_node_OpIndex_void_ptr = allocator<__Cr___tree_node_51565<OpIndex, OpIndex>>;

#[cfg(feature = "v8")]
pub type allocator_38c6 = allocator<__Cr___tree_node_c55ed<*mut BasicBlock, *mut BasicBlock>>;

#[cfg(feature = "unittests")]
pub type __Cr_allocator___tree_node_Node_ptr_void_ptr_9bac4 = allocator<
    __Cr___tree_node_c55ed<*mut crate::src::regexp::regexp_nodes::Node, *mut crate::src::regexp::regexp_nodes::Node>,
>;

#[cfg(feature = "torque_base")]
pub type allocator___tree_node_CppInclude_void_ptr = allocator<__Cr___tree_node_c55ed<CppInclude, CppInclude>>;

#[cfg(feature = "torque_base")]
pub type allocator___tree_node_SourceId_void_ptr = allocator<__Cr___tree_node_51565<SourceId, SourceId>>;

#[cfg(feature = "torque_base")]
pub type allocator_e41d = allocator<__Cr___tree_node_51565<SourcePosition, SourcePosition>>;

#[cfg(feature = "v8")]
pub type allocator___tree_node_String16_void_ptr = allocator<__Cr___tree_node_c55ed<String16, String16>>;

pub type allocator___tree_node_void_ptr_void_ptr = allocator<__Cr___tree_node_c55ed<*mut rt::c_void, *mut rt::c_void>>;

pub type allocator_array_f64_8 = allocator<__Cr_array_b7f31<f64, 8>>;

pub type allocator_array_f32_16 = allocator<__Cr_array_b7f31<f32, 16>>;

pub type allocator_array_f32_8 = allocator<__Cr_array_b7f31<f32, 8>>;

pub type allocator_array_i32_4 = allocator<__Cr_array_b7f31<i32, 4>>;

pub type allocator_array_i16_16 = allocator<__Cr_array_b7f31<i16, 16>>;

pub type allocator_array_i8_16 = allocator<__Cr_array_b7f31<i8, 16>>;

pub type allocator_array_i8_32 = allocator<__Cr_array_b7f31<i8, 32>>;

pub type allocator_array_u8_16 = allocator<__Cr_array_b7f31<u8, 16>>;

pub type allocator_array_u8_32 = allocator<__Cr_array_b7f31<u8, 32>>;

pub type allocator_array_usize_12 = allocator<__Cr_array_b7f31<usize, 12>>;

pub type allocator_array_usize_4 = allocator<__Cr_array_b7f31<usize, 4>>;

pub type allocator_array_usize_8 = allocator<__Cr_array_b7f31<usize, 8>>;

pub type allocator_array_u16_16 = allocator<__Cr_array_b7f31<u16, 16>>;

#[cfg(feature = "unittests")]
pub type allocator_array_Simd128_2 = allocator<__Cr_array_b7f31<Simd128, 2>>;

#[cfg(feature = "unittests")]
pub type allocator_array_Simd128_3 = allocator<__Cr_array_b7f31<Simd128, 3>>;

#[cfg(feature = "unittests")]
pub type allocator_array_Simd128_4 = allocator<__Cr_array_b7f31<Simd128, 4>>;

pub type allocator_pair_i8_i8 = allocator<pair<i8, i8>>;

pub type allocator_pair_i8_const_i8_ptr = allocator<pair<i8, *const i8>>;

#[cfg(feature = "unittests")]
pub type allocator_pair_const_CZString_Value = allocator<pair<Value_CZString, Value>>;

pub type allocator_pair_const_i8_ptr_const_i8_ptr = allocator<pair<*const i8, *const i8>>;

pub type allocator_pair_const_i8_ptr_i32 = allocator<pair<*const i8, i32>>;

#[cfg(feature = "v8")]
pub type allocator_8e21 = allocator<pair<*const HeapObjectHeader, TraceDescriptor>>;

#[cfg(feature = "v8")]
pub type allocator_1ef3 = allocator<pair<*const HeapObjectHeader, CppGraphBuilderImpl_WrapperInfo>>;

#[cfg(feature = "v8")]
pub type allocator_d3c4 = allocator<pair<*const HeapObjectHeader, *mut HeapEntry>>;

pub type allocator_pair_const_f64_unique_ptr_Task = allocator<pair<f64, __Cr_unique_ptr_Task_abff1>>;

#[cfg(feature = "benchmarks")]
pub type allocator_c381 = allocator<pair<i32, BenchmarkReporter_PerFamilyRunReports>>;

#[cfg(feature = "unittests")]
pub type allocator_1d6e = allocator<pair<i32, *const Instruction>>;

#[cfg(feature = "v8")]
pub type allocator_pair_const_i32_Segment = allocator<pair<i32, Stack_Segment>>;

pub type allocator_pair_const_i32_i32 = allocator<pair<i32, i32>>;

#[cfg(feature = "v8")]
pub type allocator_8678 = allocator<pair<i32, map_i32_V8InspectorSessionImpl_ptr>>;

pub type allocator_pair_const_i32_set_Builtin = allocator<pair<i32, set_i32>>;

pub type allocator_pair_const_i32_string = allocator<pair<i32, string>>;

#[cfg(feature = "v8")]
pub type allocator_67d2 = allocator<pair<i32, unique_ptr_b4f2>>;

#[cfg(feature = "torque_base")]
pub type allocator_a583 = allocator<pair<i32, unique_ptr_InstanceTypeTree>>;

#[cfg(feature = "v8")]
pub type allocator_56b4 = allocator<pair<i32, unique_ptr_V8ConsoleMessageStorage>>;

pub type allocator_pair_const_i32_unordered_set_i32 = allocator<pair<i32, unordered_set_i32>>;

#[cfg(feature = "unittests")]
pub type allocator_84fc = allocator<pair<i32, vector_ASTNode_ptr>>;

pub type allocator_pair_const_i32_vector_i32 = allocator<pair<i32, vector_i32>>;

#[cfg(feature = "testing")]
pub type allocator_4919 = allocator<pair<i32, vector_Global_Context>>;

#[cfg(feature = "v8")]
pub type allocator_pair_const_i32_ProfileStackTrace = allocator<pair<i32, ProfileStackTrace>>;

#[cfg(feature = "v8")]
pub type allocator_0262 = allocator<pair<i32, vector_Sampler_ptr>>;

pub type allocator_pair_const_i32_u32 = allocator<pair<i32, u32>>;

#[cfg(feature = "v8")]
pub type allocator_88f0 = allocator<pair<i32, SmallVector_i32_32>>;

#[cfg(feature = "v8")]
pub type allocator_pair_const_i32_ScriptData = allocator<pair<i32, AllocationTracker_ScriptData>>;

#[cfg(feature = "v8")]
pub type allocator_pair_const_i32_CaseClause_ptr = allocator<pair<i32, *mut CaseClause>>;

#[cfg(feature = "v8")]
pub type allocator_pair_const_i32_HeapEntry_ptr = allocator<pair<i32, *mut HeapEntry>>;

#[cfg(feature = "v8")]
pub type allocator_pair_const_i32_JumpInfo = allocator<pair<i32, JumpOptimizationInfo_JumpInfo>>;

#[cfg(feature = "unittests")]
pub type allocator_pair_const_i32_MutablePage_ptr = allocator<pair<i32, *mut MutablePage>>;

#[cfg(feature = "unittests")]
pub type allocator_pair_const_i32_Constant = allocator<pair<i32, Constant>>;

#[cfg(feature = "unittests")]
pub type allocator_pair_const_i32_Block_ptr = allocator<pair<i32, *mut crate::src::compiler::turboshaft::graph::Block>>;

#[cfg(feature = "v8")]
pub type allocator_pair_const_i32_GapMoveTargets = allocator<pair<i32, ParallelMoveResolver_Register_1_GapMoveTargets>>;

#[cfg(feature = "v8")]
pub type allocator_pair_const_i32_PerContextData = allocator<pair<i32, V8ConsoleMessageStorage_PerContextData>>;

#[cfg(feature = "v8")]
pub type allocator_d8a7 = allocator<pair<i32, *mut V8InspectorSessionImpl>>;

#[cfg(feature = "v8")]
pub type allocator_pair_const_i32_V8DebuggerId = allocator<pair<i32, V8DebuggerId>>;

#[cfg(feature = "v8")]
pub type allocator_2a22 = allocator<pair<isize, unique_ptr_ProtocolPromiseHandler>>;

#[cfg(feature = "redline")]
pub type allocator_ab0e = allocator<pair<*const BuiltinGlobal, *const BuiltinFunction>>;

#[cfg(feature = "redline")]
pub type allocator_pair_const_Node_ptr_Node_ptr = allocator<
    pair<*const crate::experimental::redline::fast::ast::Node, *mut crate::experimental::redline::fast::ast::Node>,
>;

#[cfg(feature = "cctest")]
pub type allocator_pair_const_string_CcTest_ptr = allocator<pair<string, *mut CcTest>>;

#[cfg(feature = "benchmarks")]
pub type allocator_pair_const_string_CounterStat = allocator<pair<string, ComputeStats_CounterStat>>;

#[cfg(feature = "benchmarks")]
pub type allocator_pair_const_string_Counter = allocator<pair<string, Counter>>;

pub type allocator_pair_const_string_bool = allocator<pair<string, bool>>;

#[cfg(feature = "torque_base")]
pub type allocator_b523 = allocator<pair<string, *const JsonObject>>;

#[cfg(feature = "torque_base")]
pub type allocator_def4 = allocator<pair<string, *const AggregateType>>;

#[cfg(feature = "torque_base")]
pub type allocator_6b78 = allocator<pair<string, *const ClassType>>;

#[cfg(feature = "v8")]
pub type allocator_pair_const_string_MeasureUnit = allocator<pair<string, MeasureUnit>>;

pub type allocator_pair_const_string_i32 = allocator<pair<string, i32>>;

#[cfg(feature = "redline")]
pub type allocator_pair_const_string_Action = allocator<pair<string, Action>>;

pub type allocator_9481 = allocator<pair<string, map_string_usize>>;

#[cfg(feature = "torque_base")]
pub type allocator_6805 = allocator<pair<string, map_string_SourcePosition>>;

#[cfg(feature = "unittests")]
pub type allocator_8405 = allocator<pair<string, unique_ptr_MoveOnlyAny>>;

#[cfg(feature = "v8")]
pub type allocator_e661 = allocator<pair<string, unique_ptr_Calendar>>;

#[cfg(feature = "v8")]
pub type allocator_afdc = allocator<pair<string, unique_ptr_DateTimePatternGenerator>>;

#[cfg(feature = "v8")]
pub type allocator_135b = allocator<pair<string, unique_ptr_SimpleDateFormat>>;

pub type allocator_575c = allocator<pair<string, unique_ptr_vector_i32>>;

pub type allocator_a894 = allocator<pair<string, unique_ptr_SyncPointState>>;

#[cfg(feature = "unittests")]
pub type allocator_0bf4 = allocator<pair<string, unique_ptr_Entry>>;

#[cfg(feature = "unittests")]
pub type allocator_b913 = allocator<pair<string, unique_ptr_GcHistogram>>;

#[cfg(feature = "torque_base")]
pub type allocator_7973 = allocator<pair<string, vector_const_ExternMacro_ptr>>;

#[cfg(feature = "redline")]
pub type allocator_pair_const_string_vector_Hit = allocator<pair<string, vector_Hit>>;

#[cfg(feature = "v8")]
pub type allocator_2556 = allocator<pair<string, vector_Flag_ptr>>;

#[cfg(feature = "torque_base")]
pub type allocator_2a79 = allocator<pair<string, vector_Declarable_ptr>>;

#[cfg(feature = "testing")]
pub type allocator_pair_const_string_TestSuite_ptr = allocator<pair<string, *mut TestSuite>>;

#[cfg(feature = "testing")]
pub type allocator_652d = allocator<pair<string, TypeParameterizedTestSuiteRegistry_TypeParameterizedTestSuiteInfo>>;

#[cfg(feature = "unittests")]
pub type allocator_pair_const_string_ExportSnapshot = allocator<pair<string, ModuleGraphTest_ExportSnapshot>>;

pub type allocator_pair_const_string_TimeTicks = allocator<pair<string, TimeTicks>>;

#[cfg(feature = "builtins")]
pub type allocator_6451 = allocator<pair<string, ProfileDataFromFileInternal>>;

#[cfg(feature = "v8")]
pub type allocator_pair_const_string_OrderedStats = allocator<pair<string, CompilationStatistics_OrderedStats>>;

#[cfg(feature = "v8")]
pub type allocator_pair_const_string_PhaseStats = allocator<pair<string, CompilationStatistics_PhaseStats>>;

#[cfg(feature = "v8")]
pub type allocator_pair_const_string_HeapEntry_ptr = allocator<pair<string, *mut HeapEntry>>;

#[cfg(feature = "v8")]
pub type allocator_pair_const_string_InstanceType = allocator<pair<string, InstanceType>>;

#[cfg(feature = "cctest")]
pub type allocator_pair_const_string_SymbolInfo = allocator<pair<string, RegexParser_SymbolInfo>>;

#[cfg(feature = "unittests")]
pub type allocator_e6f1 = allocator<pair<string, TestInstance_CapturedOperation>>;

#[cfg(feature = "unittests")]
pub type allocator_pair_const_string_CachedKey = allocator<pair<string, CachedKey>>;

#[cfg(feature = "torque_base")]
pub type allocator_4b6e = allocator<pair<string, *mut BitFieldStructDeclaration>>;

#[cfg(feature = "torque_base")]
pub type allocator_pair_const_string_LocalValue = allocator<pair<string, LocalValue>>;

#[cfg(feature = "torque_base")]
pub type allocator_pair_const_string_SourceId = allocator<pair<string, SourceId>>;

#[cfg(feature = "torque_base")]
pub type allocator_pair_const_string_SourcePosition = allocator<pair<string, SourcePosition>>;

#[cfg(feature = "torque_base")]
pub type allocator_pair_const_string_Symbol = allocator<pair<string, Symbol>>;

#[cfg(feature = "torque_base")]
pub type allocator_pair_const_string_VisitResult = allocator<pair<string, VisitResult>>;

#[cfg(feature = "unittests")]
pub type allocator_a0c4 = allocator<pair<string, CanonicalTypeIndex>>;

#[cfg(feature = "torque_base")]
pub type allocator_df85 = allocator<pair<vector_const_Type_ptr, *const Type>>;

#[cfg(feature = "torque_base")]
pub type allocator_fcc7 = allocator<pair<vector_const_Type_ptr, *mut Callable>>;

#[cfg(feature = "v8")]
pub type allocator_455b = allocator<pair<*const u8, *mut PageMemoryRegion>>;

pub type allocator_pair_const_u8_u8 = allocator<pair<u8, u8>>;

#[cfg(feature = "mksnapshot")]
pub type allocator_pair_const_u32_list_RootIndex = allocator<pair<u32, list_RootIndex>>;

pub type allocator_c24d = allocator<pair<u32, vector_pair_u32_u8>>;

#[cfg(feature = "v8")]
pub type allocator_0447 = allocator<pair<u32, vector_pair_u32_CallTargetVector>>;

pub type allocator_pair_const_u32_vector_u32 = allocator<pair<u32, vector_BigO>>;

pub type allocator_pair_const_u32_vector_usize = allocator<pair<u32, vector_ElementOfImplCorpusType>>;

#[cfg(feature = "v8")]
pub type allocator_83dc = allocator<pair<u32, vector_UniqueArray_i8>>;

pub type allocator_pair_const_u32_usize_ptr = allocator<pair<u32, *mut usize>>;

#[cfg(feature = "v8")]
pub type allocator_pair_const_u32_SmallVector_u8_8 = allocator<pair<u32, SmallVector_u8_8>>;

#[cfg(feature = "v8")]
pub type allocator_pair_const_u32_HeapEntry_ptr = allocator<pair<u32, *mut HeapEntry>>;

#[cfg(feature = "v8")]
pub type allocator_pair_const_u32_RegallocLoopInfo = allocator<pair<u32, RegallocBlockInfo_RegallocLoopInfo>>;

#[cfg(feature = "v8")]
pub type allocator_pair_const_u32_BranchHintMap = allocator<pair<u32, BranchHintMap>>;

#[cfg(feature = "v8")]
pub type allocator_1505 = allocator<pair<u32, CompilationPriority>>;

#[cfg(feature = "v8")]
pub type allocator_8424 = allocator<pair<u32, FunctionTypeFeedback>>;

#[cfg(feature = "v8")]
pub type allocator_pair_const_u32_WireBytesRef = allocator<pair<u32, WireBytesRef>>;

pub type allocator_pair_const_usize_bool = allocator<pair<usize, bool>>;

pub type allocator_pair_const_usize_const_u8_ptr = allocator<pair<usize, *const u8>>;

pub type allocator_pair_const_usize_const_u16_ptr = allocator<pair<usize, *const u16>>;

pub type allocator_pair_const_usize_i32 = allocator<pair<usize, i32>>;

#[cfg(feature = "redline")]
pub type allocator_pair_const_usize_SignatureInfo = allocator<pair<usize, Fuzzer_SignatureInfo>>;

pub type allocator_pair_const_usize_string = allocator<pair<usize, string>>;

pub type allocator_c448 = allocator<pair<usize, unique_ptr_i8_array>>;

#[cfg(feature = "v8")]
pub type allocator_141b = allocator<pair<usize, unique_ptr_AllocationNode>>;

#[cfg(feature = "v8")]
pub type allocator_462d = allocator<pair<usize, unique_ptr_WasmCode>>;

pub type allocator_pair_const_usize_vector_usize = allocator<pair<usize, vector_ElementOfImplCorpusType>>;

#[cfg(feature = "v8")]
pub type allocator_pair_const_usize_RangeStack = allocator<pair<usize, AddressToTraceMap_RangeStack>>;

#[cfg(feature = "v8")]
pub type allocator_pair_const_usize_Cancelable_ptr = allocator<pair<usize, *mut Cancelable>>;

#[cfg(feature = "v8")]
pub type allocator_bbba = allocator<pair<usize, InstructionStreamMap_CodeEntryMapInfo>>;

pub type allocator_pair_const_usize_WasmCodePointer = allocator<pair<usize, WasmCodePointer>>;

#[cfg(feature = "v8")]
pub type allocator_pair_const_usize_WasmCode_ptr = allocator<pair<usize, *mut WasmCode>>;

pub type allocator_pair_const_usize_void_ptr = allocator<pair<usize, *mut rt::c_void>>;

pub type allocator_pair_const_UseCounterFeature_i32 = allocator<pair<u32, i32>>;

#[cfg(feature = "v8")]
pub type allocator_8323 = allocator<pair<ThreadId, *mut Isolate_PerIsolateThreadData>>;

#[cfg(feature = "unittests")]
pub type allocator_2d65 = allocator<pair<SnapshotScopeId, *mut SnapshotSourceScopeData>>;

#[cfg(feature = "v8")]
pub type allocator_790f = allocator<pair<Builtin, unordered_map_i32_set_Builtin>>;

#[cfg(feature = "v8")]
pub type allocator_a47a = allocator<pair<Builtin, CallProbabilities>>;

#[cfg(feature = "v8")]
pub type allocator_8e36 = allocator<pair<Builtin, CallProbability>>;

#[cfg(feature = "v8")]
pub type allocator_pair_const_Builtin_Cluster_ptr = allocator<pair<Builtin, *mut Cluster>>;

#[cfg(feature = "v8")]
pub type allocator_865b = allocator<pair<CodeEntryAndPosition, *mut ProfileNode>>;

#[cfg(feature = "v8")]
pub type allocator_791e = allocator<pair<InstanceType, unordered_map_string_i32>>;

pub type allocator_5b04 = allocator<pair<u8, i32>>;

#[cfg(feature = "unittests")]
pub type allocator_8265 = allocator<pair<MachineRepresentation, vector_AllocatedOperand>>;

#[cfg(feature = "unittests")]
pub type allocator_9f65 = allocator<pair<MachineRepresentation, vector_ConstantOperand>>;

#[cfg(feature = "v8")]
pub type allocator_2f98 = allocator<pair<Tagged_HeapObject, *const i8>>;

#[cfg(feature = "v8")]
pub type allocator_5983 = allocator<pair<Tagged_HeapObject, SmallVector_Tagged_HeapObject_1>>;

#[cfg(feature = "v8")]
pub type allocator_0cf5 = allocator<pair<Tagged_HeapObject, Tagged_HeapObject>>;

#[cfg(feature = "v8")]
pub type allocator_02e6 = allocator<pair<Tagged_HeapObject, V8HeapExplorer_NativeContextTagInfo>>;

pub type allocator_pair_const_WasmCodePointer_u32 = allocator<pair<WasmCodePointer, u32>>;

#[cfg(feature = "unittests")]
pub type allocator_4f5d = allocator<pair<InstructionOperand, u8>>;

#[cfg(feature = "unittests")]
pub type allocator_pair_const_Key_Key = allocator<pair<InterpreterState_Key, InterpreterState_Key>>;

#[cfg(feature = "v8")]
pub type allocator_4b68 = allocator<pair<OpIndex, SmallMap_map_OpIndex_OpIndex_4_equal_key>>;

#[cfg(feature = "v8")]
pub type allocator_pair_const_OpIndex_OpIndex = allocator<pair<OpIndex, OpIndex>>;

#[cfg(feature = "v8")]
pub type allocator_8dc3 = allocator<pair<*const PhiOp, OpIndex>>;

#[cfg(feature = "v8")]
pub type allocator_5e86 = allocator<pair<*const BasicBlock, *const BasicBlock>>;

#[cfg(feature = "v8")]
pub type allocator_effc = allocator<pair<*const BasicBlock, vector_const_NodeBase_ptr>>;

#[cfg(feature = "v8")]
pub type allocator_5690 = allocator<pair<*const BasicBlock, vector_GeneratorSplitEdge>>;

#[cfg(feature = "v8")]
pub type allocator_pair_const_DeoptFrame_ptr_i32 = allocator<pair<*const DeoptFrame, i32>>;

#[cfg(feature = "v8")]
pub type allocator_1594 = allocator<pair<*const NodeBase, *const BasicBlock>>;

#[cfg(feature = "v8")]
pub type allocator_pair_const_NodeBase_ptr_NodeInfo = allocator<pair<*const NodeBase, MaglevGraphLabeller_NodeInfo>>;

#[cfg(feature = "v8")]
pub type allocator_pair_const_VirtualObject_ptr_i32 = allocator<pair<*const VirtualObject, i32>>;

#[cfg(feature = "v8")]
pub type allocator_1cc5 = allocator<pair<Bytecode, unique_ptr_BytecodeSequenceNode>>;

#[cfg(feature = "torque_base")]
pub type allocator_c7a8 = allocator<pair<*const ClassType, *mut InstanceTypeTree>>;

#[cfg(feature = "torque_base")]
pub type allocator_pair_const_Declarable_ptr_usize = allocator<pair<*const Declarable, usize>>;

#[cfg(feature = "torque_base")]
pub type allocator_9663 = allocator<pair<DefinitionLocation, string>>;

#[cfg(feature = "torque_base")]
pub type allocator_a63d = allocator<pair<*const Expression, *const crate::src::torque::ast::Identifier>>;

#[cfg(feature = "torque_base")]
pub type allocator_3871 = allocator<pair<*const ExternMacro, string>>;

#[cfg(feature = "torque_base")]
pub type allocator_6814 = allocator<pair<*const Field, set_SourcePosition>>;

#[cfg(feature = "torque_base")]
pub type allocator_pair_const_Field_ptr_usize = allocator<pair<*const Field, usize>>;

#[cfg(feature = "torque_base")]
pub type allocator_pair_const_SourceId_set_SourceId = allocator<pair<SourceId, set_SourceId>>;

#[cfg(feature = "torque_base")]
pub type allocator_6246 = allocator<pair<SourceId, vector_c912>>;

#[cfg(feature = "torque_base")]
pub type allocator_1ce7 = allocator<pair<SourceId, vector_Declarable_ptr>>;

#[cfg(feature = "torque_base")]
pub type allocator_f5fd = allocator<pair<SourceId, GlobalContext_PerFileStreams>>;

#[cfg(feature = "torque_base")]
pub type allocator_pair_const_Value_ptr_usize = allocator<pair<*const crate::src::torque::declarable::Value, usize>>;

#[cfg(feature = "v8")]
pub type allocator_34ab = allocator<pair<NativeModuleCache_Key, optional_weak_ptr_NativeModule>>;

#[cfg(feature = "v8")]
pub type allocator_dfe6 = allocator<pair<*const WasmCode, unique_ptr_DebugSideTable>>;

#[cfg(feature = "testing")]
pub type allocator_2eb9 = allocator<pair<WasmOpcode, map_i32_u32>>;

#[cfg(feature = "testing")]
pub type allocator_pair_const_WasmOpcode_Entry = allocator<pair<WasmOpcode, InstructionStatistics_Entry>>;

#[cfg(feature = "v8")]
pub type allocator_bcc2 = allocator<pair<String16, unique_ptr_Global_Script>>;

#[cfg(feature = "v8")]
pub type allocator_b09b = allocator<pair<String16, unique_ptr_DisassemblyCollectorImpl>>;

#[cfg(feature = "v8")]
pub type allocator_2a41 = allocator<pair<String16, unique_ptr_Location>>;

#[cfg(feature = "v8")]
pub type allocator_9684 = allocator<pair<String16, unique_ptr_Value>>;

#[cfg(feature = "v8")]
pub type allocator_5ddb = allocator<pair<String16, unordered_set_i32>>;

#[cfg(feature = "v8")]
pub type allocator_pair_const_String16_vector_i32 = allocator<pair<String16, vector_i32>>;

#[cfg(feature = "v8")]
pub type allocator_6513 = allocator<pair<String16, vector_pair_i32_i32>>;

#[cfg(feature = "v8")]
pub type allocator_7eba = allocator<pair<String16, V8DebuggerAgentImpl_BreakpointInfo>>;

#[cfg(feature = "v8")]
pub type allocator_ec6d = allocator<pair<String16, *mut PropertyPreview>>;

pub type allocator_pair_const_void_ptr_ptr_u8_ptr = allocator<pair<*mut *const rt::c_void, *mut u8>>;

pub type allocator_1e21 = allocator<pair<*const rt::c_void, *const rt::c_void>>;

#[cfg(feature = "cctest")]
pub type allocator_98af = allocator<pair<*const rt::c_void, SamplingTestHelper_CodeEventEntry>>;

pub type allocator_pair_const_void_ptr_void_ptr_ptr = allocator<pair<*const rt::c_void, *mut *const rt::c_void>>;

#[cfg(feature = "testing")]
pub type allocator_c7ce = allocator<pair<*const rt::c_void, MockObjectState>>;

pub type __Cr_allocator_pair_const_void_ptr_usize_3f022 = allocator<pair<*const rt::c_void, usize>>;

#[cfg(feature = "v8")]
pub type allocator_pair_const_BasePage_ptr_isize = allocator<pair<*mut BasePage, isize>>;

#[cfg(feature = "unittests")]
pub type allocator_pair_HeapObjectHeader_ptr_bool = allocator<pair<*mut HeapObjectHeader, bool>>;

#[cfg(feature = "v8")]
pub type allocator_7305 = allocator<pair<*mut PageMemoryRegion, unique_ptr_PageMemoryRegion>>;

pub type allocator_pair_f64_usize = allocator<pair<f64, usize>>;

pub type allocator_pair_i32_usize = allocator<pair<i32, usize>>;

#[cfg(feature = "v8")]
pub type allocator_pair_i32_Label_ptr = allocator<pair<i32, *mut Label>>;

#[cfg(feature = "v8")]
pub type allocator_pair_i32_ValueNode_ptr = allocator<pair<i32, *mut ValueNode>>;

#[cfg(feature = "v8")]
pub type allocator_pair_i32_String16 = allocator<pair<i32, String16>>;

#[cfg(feature = "v8")]
pub type allocator_pair_i32_V8StackTraceId_ptr = allocator<*mut pair<i32, V8StackTraceId>>;

#[cfg(feature = "v8")]
pub type allocator_pair_i32_V8StackTraceId = allocator<pair<i32, V8StackTraceId>>;

pub type allocator_pair_isize_isize = allocator<pair<isize, isize>>;

#[cfg(feature = "unittests")]
pub type allocator_pair_const_State_ptr_i32 = allocator<pair<*mut DFA_State, i32>>;

#[cfg(feature = "unittests")]
pub type allocator_pair_const_Regexp_ptr_i32 = allocator<pair<*mut Regexp, i32>>;

#[cfg(feature = "redline")]
pub type allocator_pair_Slot_Statement_ptr = allocator<pair<Builder_Slot, *mut Statement>>;

#[cfg(feature = "redline")]
pub type allocator_8b30 = allocator<pair<*mut Scope, flat_hash_set_string_view_8258>>;

#[cfg(feature = "unittests")]
pub type allocator_pair_string_Value = allocator<pair<string, Value>>;

pub type allocator_pair_string_f64 = allocator<pair<string, f64>>;

#[cfg(feature = "unittests")]
pub type allocator_pair_string_Regexp_ptr = allocator<pair<string, *mut Regexp>>;

#[cfg(feature = "redline")]
pub type __Cr_allocator_pair_string_JsonValue_bb81d = allocator<pair<string, JsonValue>>;

pub type allocator_pair_string_string = allocator<pair<string, string>>;

pub type allocator_pair_string_usize = allocator<pair<string, usize>>;

#[cfg(feature = "shell")]
pub type allocator_pair_string_Counter_ptr = allocator<pair<string, *mut crate::src::d8::d8::Counter>>;

#[cfg(feature = "torque_base")]
pub type __Cr_allocator_pair_string_JsonValue_033b7 = allocator<pair<string, crate::src::torque::ls::json::JsonValue>>;

pub type allocator_pair_unique_ptr_Task_TimeTicks = allocator<pair<__Cr_unique_ptr_Task_abff1, TimeTicks>>;

pub type allocator_pair_vector_i32_vector_i32 = allocator<pair<vector_i32, vector_i32>>;

pub type allocator_pair_u32_f64 = allocator<pair<u32, f64>>;

pub type allocator_pair_u32_string = allocator<pair<u32, string>>;

pub type allocator_pair_u32_u8 = allocator<pair<u32, u8>>;

pub type allocator_pair_u32_u32 = allocator<pair<u32, u32>>;

#[cfg(feature = "v8")]
pub type allocator_pair_u32_CallTargetVector = allocator<pair<u32, CallTargetVector>>;

pub type allocator_pair_usize_const_i8_ptr = allocator<pair<usize, *const i8>>;

pub type allocator_pair_usize_u32 = allocator<pair<usize, u32>>;

pub type allocator_pair_usize_usize_ptr = allocator<*mut pair<usize, usize>>;

pub type allocator_pair_usize_usize = allocator<pair<usize, usize>>;

#[cfg(feature = "v8")]
pub type allocator_pair_usize_NormalPage_ptr = allocator<pair<usize, *mut NormalPage>>;

#[cfg(feature = "shell")]
pub type allocator_df80 =
    allocator<pair<*mut crate::include::v8_isolate::Isolate, pair_Global_Function_Global_Context>>;

#[cfg(feature = "v8")]
pub type allocator_34ca = allocator<pair<*mut crate::include::v8_isolate::Isolate, WasmCompileControls>>;

#[cfg(feature = "v8")]
pub type allocator_8969 = allocator<pair<*mut crate::src::heap::base_page::BasePage, unique_ptr_4834>>;

#[cfg(feature = "v8")]
pub type allocator_a281 = allocator<pair<*mut GlobalHandles_Node, GlobalHandles_PendingPhantomCallback>>;

#[cfg(feature = "v8")]
pub type allocator_pair_InstanceType_MapRef = allocator<pair<InstanceType, MapRef>>;

#[cfg(feature = "v8")]
pub type allocator_005d = allocator<pair<*mut Isolate, unique_ptr_IsolateInfo>>;

#[cfg(feature = "v8")]
pub type allocator_1d69 = allocator<pair<*mut Isolate, vector_PooledVirtualMemory>>;

#[cfg(feature = "v8")]
pub type allocator_4abe = allocator<pair<*mut Isolate, vector_PooledPage>>;

#[cfg(feature = "v8")]
pub type allocator_d3ae = allocator<pair<*mut Isolate, *mut CpuProfiler>>;

#[cfg(feature = "v8")]
pub type allocator_43e5 = allocator<pair<*mut Isolate, FutexWaitList_HeadAndTail>>;

#[cfg(feature = "v8")]
pub type allocator_5343 = allocator<pair<*mut Isolate, *mut WasmGCForegroundTask>>;

#[cfg(feature = "v8")]
pub type allocator_426d = allocator<pair<*mut Isolate, DebugInfoImpl_PerIsolateDebugData>>;

#[cfg(feature = "v8")]
pub type allocator_pair_const_Label_ptr_vector_i32 = allocator<pair<*mut Label, vector_i32>>;

#[cfg(feature = "v8")]
pub type allocator_198e = allocator<pair<*mut MemoryChunk, vector_pair_usize_usize>>;

#[cfg(feature = "v8")]
pub type allocator_pair_const_MutablePage_ptr_isize = allocator<pair<*mut MutablePage, isize>>;

#[cfg(feature = "v8")]
pub type allocator_bcf2 = allocator<pair<*mut MutablePage, unique_ptr_TypedSlots>>;

#[cfg(feature = "v8")]
pub type allocator_9892 = allocator<pair<ParallelWorkItem, *mut MutablePage>>;

#[cfg(feature = "v8")]
pub type allocator_066e = allocator<pair<*mut SamplingHeapProfiler_Sample, unique_ptr_Sample>>;

#[cfg(feature = "v8")]
pub type allocator_pair_const_Scope_ptr_i32 = allocator<pair<*mut crate::src::ast::scopes::Scope, i32>>;

#[cfg(feature = "v8")]
pub type allocator_pair_Variable_ptr_Variable_ptr = allocator<pair<*mut Variable, *mut Variable>>;

#[cfg(feature = "v8")]
pub type allocator_pair_VariableProxy_ptr_i32 = allocator<pair<*mut VariableProxy, i32>>;

#[cfg(feature = "v8")]
pub type allocator_pair_const_Zone_ptr_usize = allocator<pair<*mut Zone, usize>>;

#[cfg(feature = "v8")]
pub type allocator_b69c = allocator<pair<*mut CodeAssemblerVariable_Impl, __Cr_vector_Node_ptr_6063a>>;

#[cfg(feature = "v8")]
pub type allocator_pair_const_Impl_ptr_Node_ptr = allocator<pair<*mut CodeAssemblerVariable_Impl, *mut Node>>;

#[cfg(feature = "unittests")]
pub type allocator_0420 = allocator<pair<LocationOperand, LocationOperand>>;

#[cfg(feature = "v8")]
pub type allocator_pair_OpIndex_Type = allocator<pair<OpIndex, crate::src::compiler::turboshaft::types::Type>>;

#[cfg(feature = "v8")]
pub type allocator_pair_const_ValueNode_ptr_NodeUse =
    allocator<pair<*mut ValueNode, LiveRangeAndNextUseProcessor_NodeUse>>;

#[cfg(feature = "v8")]
pub type allocator_41f3 = allocator<pair<*mut ValueNode, *mut VirtualObject>>;

#[cfg(feature = "torque_base")]
pub type allocator_22d6 = allocator<pair<*mut InstanceTypeTree, unique_ptr_InstanceTypeTree>>;

#[cfg(feature = "torque_base")]
pub type allocator_pair_const_Callable_ptr_usize = allocator<pair<*mut Callable, usize>>;

#[cfg(feature = "torque_base")]
pub type allocator_pair_GenericCallable_ptr_string = allocator<pair<*mut GenericCallable, string>>;

#[cfg(feature = "torque_base")]
pub type allocator_6962 = allocator<pair<SourcePosition, SourcePosition>>;

#[cfg(feature = "torque_base")]
pub type allocator_pair_TorqueMacro_ptr_SourceId = allocator<pair<*mut TorqueMacro, SourceId>>;

#[cfg(feature = "v8")]
pub type allocator_d30f = allocator<pair<*mut AsyncCompileJob, unique_ptr_AsyncCompileJob>>;

#[cfg(feature = "v8")]
pub type allocator_aed3 = allocator<pair<*mut NativeModule, unique_ptr_NativeModuleInfo>>;

#[cfg(feature = "v8")]
pub type allocator_ebca = allocator<pair<*mut NativeModule, vector_WeakScriptHandle>>;

#[cfg(feature = "v8")]
pub type allocator_dc2c = allocator<pair<*mut NativeModule, vector_WasmCode_ptr>>;

#[cfg(feature = "v8")]
pub type allocator_f120 = allocator<pair<*mut NativeModule, WasmEngine_IsolateInfo_CodeToLogPerModule>>;

#[cfg(feature = "testing")]
pub type allocator_pair_WasmValue_WasmValue = allocator<pair<WasmValue, WasmValue>>;

#[cfg(feature = "v8")]
pub type allocator_de5c = allocator<*mut pair<DefaultForegroundTaskRunner_Nestability, __Cr_unique_ptr_Task_abff1>>;

#[cfg(feature = "v8")]
pub type allocator_pair_Nestability_unique_ptr_Task =
    allocator<pair<DefaultForegroundTaskRunner_Nestability, __Cr_unique_ptr_Task_abff1>>;

#[cfg(feature = "v8")]
pub type allocator_772a = allocator<pair<String16, unique_ptr_DictionaryValue>>;

#[cfg(feature = "v8")]
pub type allocator_1a09 = allocator<pair<*mut V8DebuggerAgentImpl, i32>>;

#[cfg(feature = "v8")]
pub type allocator_5ccd = allocator<pair<*mut V8RuntimeAgentImpl, i32>>;

pub type __Cr_allocator_pair_const_void_ptr_usize_a1f45 = allocator<pair<*mut rt::c_void, usize>>;

#[cfg(feature = "v8")]
pub type allocator_pair_const_void_ptr_HeadAndTail = allocator<pair<*mut rt::c_void, FutexWaitList_HeadAndTail>>;

#[cfg(feature = "v8")]
pub type allocator_7eb1 = allocator<pair<*mut rt::c_void, SerializerReference>>;

pub type allocator_pair_const_void_ptr_void_ptr = allocator<pair<*mut rt::c_void, *mut rt::c_void>>;

#[cfg(feature = "redline")]
pub type allocator_ProgramPtr = allocator<shared_ptr<Program, *const Program>>;

#[cfg(feature = "testing")]
pub type allocator_shared_ptr_ExpectationBase = allocator<shared_ptr<ExpectationBase, *mut ExpectationBase>>;

#[cfg(feature = "shell")]
pub type allocator_shared_ptr_AsyncHooksWrap = allocator<shared_ptr<AsyncHooksWrap, *mut AsyncHooksWrap>>;

#[cfg(feature = "v8")]
pub type allocator_shared_ptr_BackingStore = allocator<shared_ptr<BackingStore, *mut BackingStore>>;

#[cfg(feature = "shell")]
pub type allocator_shared_ptr_Worker = allocator<shared_ptr<Worker, *mut Worker>>;

#[cfg(feature = "v8")]
pub type allocator_shared_ptr_NativeModule = allocator<shared_ptr<NativeModule, *mut NativeModule>>;

#[cfg(feature = "v8")]
pub type allocator_shared_ptr_SectionBuffer =
    allocator<shared_ptr<StreamingDecoder_SectionBuffer, *mut StreamingDecoder_SectionBuffer>>;

#[cfg(feature = "v8")]
pub type allocator_shared_ptr_WasmWrapperHandle = allocator<shared_ptr<WasmWrapperHandle, *mut WasmWrapperHandle>>;

#[cfg(feature = "v8")]
pub type allocator_shared_ptr_AsyncStackTrace = allocator<shared_ptr<AsyncStackTrace, *mut AsyncStackTrace>>;

#[cfg(feature = "v8")]
pub type allocator_shared_ptr_EvaluateCallback = allocator<shared_ptr<EvaluateCallback, *mut EvaluateCallback>>;

#[cfg(feature = "v8")]
pub type allocator_shared_ptr_StackFrame = allocator<shared_ptr<StackFrame, *mut StackFrame>>;

#[cfg(feature = "v8")]
pub type allocator_shared_ptr_V8DebuggerScript = allocator<shared_ptr<V8DebuggerScript, *mut V8DebuggerScript>>;

pub type allocator_span_const_i8 = allocator<__Cr_span_af3c9<i8, *const i8>>;

#[cfg(feature = "v8")]
pub type allocator_ssub_match = allocator<sub_match<__wrap_iter<*const i8>>>;

pub type allocator_string_view = allocator<basic_string_view<i8, char_traits_i8>>;

#[cfg(feature = "unittests")]
pub type allocator_tuple_CopyableAny_CopyableAny =
    allocator<__Cr_tuple_273e7<CopyableAny, CopyableAny, __tuple_impl_d752>>;

#[cfg(feature = "unittests")]
pub type allocator_tuple_tuple_CopyableAny = allocator<__Cr_tuple_39ed7<__Cr_tuple_39ed7<CopyableAny>>>;

pub type allocator_419f = allocator<__Cr_tuple_39ed7<__Cr_tuple_39ed7<usize>>>;

#[cfg(feature = "unittests")]
pub type allocator_tuple_u8_ElementOfImplCorpusType =
    allocator<__Cr_tuple_273e7<u8, ElementOfImplCorpusType, __tuple_impl_2842>>;

#[cfg(feature = "unittests")]
pub type allocator_39d9 =
    allocator<__Cr_variant_38731<ElementOfImplCorpusType, i32, __union_0_0_ElementOfImplCorpusType_i32>>;

#[cfg(feature = "unittests")]
pub type allocator_Matcher_u8_ref = allocator<Matcher<*const u8, u8>>;

#[cfg(feature = "unittests")]
pub type allocator_Matcher_u32_ref = allocator<Matcher<*const u32, u32>>;

#[cfg(feature = "unittests")]
pub type allocator_Matcher_u16_ref = allocator<Matcher<*const u16, u16>>;

#[cfg(feature = "unittests")]
pub type allocator_Matcher_BasicBlock_ptr_ref = allocator<
    Matcher<*const *mut crate::src::compiler::schedule::BasicBlock, *mut crate::src::compiler::schedule::BasicBlock>,
>;

#[cfg(feature = "unittests")]
pub type allocator_Matcher_Node_ptr = allocator<Matcher<*mut Node, *mut Node>>;

#[cfg(feature = "unittests")]
pub type __Cr_allocator_InstantiationInfo_1058b =
    allocator<ParameterizedTestSuiteInfo_InstantiationInfo<RandomNumberGeneratorTest, i32>>;

#[cfg(feature = "unittests")]
pub type __Cr_allocator_TestInfo_2a370 = allocator<ParameterizedTestSuiteInfo_TestInfo<RandomNumberGeneratorTest, i32>>;

#[cfg(feature = "unittests")]
pub type __Cr_allocator_InstantiationInfo_f7089 = allocator<
    ParameterizedTestSuiteInfo_InstantiationInfo<BytecodeVerifierForbiddenRuntimeFunctionTest, Runtime_FunctionId>,
>;

#[cfg(feature = "unittests")]
pub type __Cr_allocator_TestInfo_02f6d =
    allocator<ParameterizedTestSuiteInfo_TestInfo<BytecodeVerifierForbiddenRuntimeFunctionTest, Runtime_FunctionId>>;

#[cfg(feature = "unittests")]
pub type __Cr_allocator_InstantiationInfo_c6a93 =
    allocator<ParameterizedTestSuiteInfo_InstantiationInfo<ExperimentalFlagImplicationTest, FlagAndName>>;

#[cfg(feature = "unittests")]
pub type __Cr_allocator_TestInfo_8421e =
    allocator<ParameterizedTestSuiteInfo_TestInfo<ExperimentalFlagImplicationTest, FlagAndName>>;

#[cfg(feature = "unittests")]
pub type __Cr_allocator_InstantiationInfo_4c001 =
    allocator<ParameterizedTestSuiteInfo_InstantiationInfo<MicrotaskQueueTest, MicrotaskQueueTestConfig>>;

#[cfg(feature = "unittests")]
pub type __Cr_allocator_TestInfo_5a27d =
    allocator<ParameterizedTestSuiteInfo_TestInfo<MicrotaskQueueTest, MicrotaskQueueTestConfig>>;

#[cfg(feature = "unittests")]
pub type __Cr_allocator_InstantiationInfo_d342d =
    allocator<ParameterizedTestSuiteInfo_InstantiationInfo<SlotConstraintTest, tuple_ParameterType_i32>>;

#[cfg(feature = "unittests")]
pub type __Cr_allocator_TestInfo_f7635 =
    allocator<ParameterizedTestSuiteInfo_TestInfo<SlotConstraintTest, tuple_ParameterType_i32>>;

#[cfg(feature = "unittests")]
pub type __Cr_allocator_InstantiationInfo_a0773 =
    allocator<ParameterizedTestSuiteInfo_InstantiationInfo<CommonSharedOperatorTest, SharedOperator>>;

#[cfg(feature = "unittests")]
pub type __Cr_allocator_TestInfo_e8c84 =
    allocator<ParameterizedTestSuiteInfo_TestInfo<CommonSharedOperatorTest, SharedOperator>>;

#[cfg(feature = "unittests")]
pub type __Cr_allocator_InstantiationInfo_4d724 = allocator<
    ParameterizedTestSuiteInfo_InstantiationInfo<
        JSSharedOperatorTest,
        crate::test_::unittests::compiler::js_operator_unittest::SharedOperator,
    >,
>;

#[cfg(feature = "unittests")]
pub type __Cr_allocator_TestInfo_c1c24 = allocator<
    ParameterizedTestSuiteInfo_TestInfo<
        JSSharedOperatorTest,
        crate::test_::unittests::compiler::js_operator_unittest::SharedOperator,
    >,
>;

#[cfg(feature = "unittests")]
pub type __Cr_allocator_InstantiationInfo_77d43 =
    allocator<ParameterizedTestSuiteInfo_InstantiationInfo<MachineLoadOperatorTest, tuple_ce01>>;

#[cfg(feature = "unittests")]
pub type __Cr_allocator_TestInfo_03725 =
    allocator<ParameterizedTestSuiteInfo_TestInfo<MachineLoadOperatorTest, tuple_ce01>>;

#[cfg(feature = "unittests")]
pub type __Cr_allocator_InstantiationInfo_4a470 =
    allocator<ParameterizedTestSuiteInfo_InstantiationInfo<MachineStoreOperatorTest, tuple_d5eb>>;

#[cfg(feature = "unittests")]
pub type __Cr_allocator_TestInfo_2e4cc =
    allocator<ParameterizedTestSuiteInfo_TestInfo<MachineStoreOperatorTest, tuple_d5eb>>;

#[cfg(feature = "unittests")]
pub type __Cr_allocator_InstantiationInfo_d04da =
    allocator<ParameterizedTestSuiteInfo_InstantiationInfo<SimplifiedElementAccessOperatorTest, ElementAccess>>;

#[cfg(feature = "unittests")]
pub type __Cr_allocator_TestInfo_68337 =
    allocator<ParameterizedTestSuiteInfo_TestInfo<SimplifiedElementAccessOperatorTest, ElementAccess>>;

#[cfg(feature = "unittests")]
pub type __Cr_allocator_InstantiationInfo_4c1fc =
    allocator<ParameterizedTestSuiteInfo_InstantiationInfo<SimplifiedPureOperatorTest, PureOperator>>;

#[cfg(feature = "unittests")]
pub type __Cr_allocator_TestInfo_ca397 =
    allocator<ParameterizedTestSuiteInfo_TestInfo<SimplifiedPureOperatorTest, PureOperator>>;

#[cfg(feature = "unittests")]
pub type __Cr_allocator_InstantiationInfo_c19dc =
    allocator<ParameterizedTestSuiteInfo_InstantiationInfo<LoopUnrollingAnalyzerSmallLoopTest, BoundedLoop>>;

#[cfg(feature = "unittests")]
pub type __Cr_allocator_TestInfo_ef386 =
    allocator<ParameterizedTestSuiteInfo_TestInfo<LoopUnrollingAnalyzerSmallLoopTest, BoundedLoop>>;

#[cfg(feature = "unittests")]
pub type __Cr_allocator_InstantiationInfo_c462e =
    allocator<ParameterizedTestSuiteInfo_InstantiationInfo<LoopUnrollingAnalyzerPartialUnrollTest, BoundedPartialLoop>>;

#[cfg(feature = "unittests")]
pub type __Cr_allocator_TestInfo_03bda =
    allocator<ParameterizedTestSuiteInfo_TestInfo<LoopUnrollingAnalyzerPartialUnrollTest, BoundedPartialLoop>>;

#[cfg(feature = "unittests")]
pub type __Cr_allocator_InstantiationInfo_c37ff = allocator<
    ParameterizedTestSuiteInfo_InstantiationInfo<TurboshaftInstructionSelectorTestWithParam_MachineType, MachineType>,
>;

#[cfg(feature = "unittests")]
pub type __Cr_allocator_TestInfo_a1017 =
    allocator<ParameterizedTestSuiteInfo_TestInfo<TurboshaftInstructionSelectorTestWithParam_MachineType, MachineType>>;

#[cfg(feature = "unittests")]
pub type __Cr_allocator_InstantiationInfo_b4e96 = allocator<
    ParameterizedTestSuiteInfo_InstantiationInfo<
        TurboshaftInstructionSelectorChangeUint32ToUint64Test,
        BinaryOperation,
    >,
>;

#[cfg(feature = "unittests")]
pub type __Cr_allocator_TestInfo_4c84b = allocator<
    ParameterizedTestSuiteInfo_TestInfo<TurboshaftInstructionSelectorChangeUint32ToUint64Test, BinaryOperation>,
>;

#[cfg(feature = "unittests")]
pub type __Cr_allocator_InstantiationInfo_1c79e = allocator<
    ParameterizedTestSuiteInfo_InstantiationInfo<
        TurboshaftInstructionSelectorChangeInt32ToInt64Test,
        LoadWithToInt64Extension,
    >,
>;

#[cfg(feature = "unittests")]
pub type __Cr_allocator_TestInfo_7b14f = allocator<
    ParameterizedTestSuiteInfo_TestInfo<TurboshaftInstructionSelectorChangeInt32ToInt64Test, LoadWithToInt64Extension>,
>;

#[cfg(feature = "unittests")]
pub type __Cr_allocator_InstantiationInfo_57bc6 = allocator<
    ParameterizedTestSuiteInfo_InstantiationInfo<
        TurboshaftInstructionSelectorElidedChangeUint32ToUint64Test,
        MachInst2,
    >,
>;

#[cfg(feature = "unittests")]
pub type __Cr_allocator_TestInfo_6ec58 = allocator<
    ParameterizedTestSuiteInfo_TestInfo<TurboshaftInstructionSelectorElidedChangeUint32ToUint64Test, MachInst2>,
>;

#[cfg(feature = "unittests")]
pub type __Cr_allocator_InstantiationInfo_6feea = allocator<
    ParameterizedTestSuiteInfo_InstantiationInfo<TurboshaftInstructionSelectorMemoryAccessTest, MemoryAccess>,
>;

#[cfg(feature = "unittests")]
pub type __Cr_allocator_TestInfo_f2e39 =
    allocator<ParameterizedTestSuiteInfo_TestInfo<TurboshaftInstructionSelectorMemoryAccessTest, MemoryAccess>>;

#[cfg(feature = "unittests")]
pub type __Cr_allocator_InstantiationInfo_8782a =
    allocator<ParameterizedTestSuiteInfo_InstantiationInfo<TurboshaftInstructionSelectorAddSub128Test, AddOrSub128>>;

#[cfg(feature = "unittests")]
pub type __Cr_allocator_TestInfo_a8881 =
    allocator<ParameterizedTestSuiteInfo_TestInfo<TurboshaftInstructionSelectorAddSub128Test, AddOrSub128>>;

#[cfg(feature = "unittests")]
pub type __Cr_allocator_InstantiationInfo_e7b66 = allocator<
    ParameterizedTestSuiteInfo_InstantiationInfo<TurboshaftInstructionSelectorSIMDArchShuffleTest, ArchShuffle>,
>;

#[cfg(feature = "unittests")]
pub type __Cr_allocator_TestInfo_08381 =
    allocator<ParameterizedTestSuiteInfo_TestInfo<TurboshaftInstructionSelectorSIMDArchShuffleTest, ArchShuffle>>;

#[cfg(feature = "unittests")]
pub type __Cr_allocator_InstantiationInfo_272bc = allocator<
    ParameterizedTestSuiteInfo_InstantiationInfo<TurboshaftInstructionSelectorBranchIfOverflowTest, OverflowBinopOp>,
>;

#[cfg(feature = "unittests")]
pub type __Cr_allocator_TestInfo_e2b66 =
    allocator<ParameterizedTestSuiteInfo_TestInfo<TurboshaftInstructionSelectorBranchIfOverflowTest, OverflowBinopOp>>;

#[cfg(feature = "unittests")]
pub type __Cr_allocator_InstantiationInfo_c0681 = allocator<
    ParameterizedTestSuiteInfo_InstantiationInfo<
        TurboshaftInstructionSelectorSIMDShuffleWithZeroInputTest,
        ShuffleWithZeroInput,
    >,
>;

#[cfg(feature = "unittests")]
pub type __Cr_allocator_TestInfo_29417 = allocator<
    ParameterizedTestSuiteInfo_TestInfo<
        TurboshaftInstructionSelectorSIMDShuffleWithZeroInputTest,
        ShuffleWithZeroInput,
    >,
>;

#[cfg(feature = "unittests")]
pub type __Cr_allocator_InstantiationInfo_2ca35 = allocator<
    ParameterizedTestSuiteInfo_InstantiationInfo<
        TurboshaftInstructionSelectorSIMDSwizzleConstantTest,
        SwizzleConstants,
    >,
>;

#[cfg(feature = "unittests")]
pub type __Cr_allocator_TestInfo_852db = allocator<
    ParameterizedTestSuiteInfo_TestInfo<TurboshaftInstructionSelectorSIMDSwizzleConstantTest, SwizzleConstants>,
>;

#[cfg(feature = "unittests")]
pub type __Cr_allocator_InstantiationInfo_b09ba =
    allocator<ParameterizedTestSuiteInfo_InstantiationInfo<BytecodeGeneratorTest, path>>;

#[cfg(feature = "unittests")]
pub type __Cr_allocator_TestInfo_1baa7 = allocator<ParameterizedTestSuiteInfo_TestInfo<BytecodeGeneratorTest, path>>;

#[cfg(feature = "unittests")]
pub type __Cr_allocator_InstantiationInfo_2600a =
    allocator<ParameterizedTestSuiteInfo_InstantiationInfo<SourcePositionTest, tuple_i32_TestCaseData>>;

#[cfg(feature = "unittests")]
pub type __Cr_allocator_TestInfo_16fe0 =
    allocator<ParameterizedTestSuiteInfo_TestInfo<SourcePositionTest, tuple_i32_TestCaseData>>;

#[cfg(feature = "unittests")]
pub type __Cr_allocator_InstantiationInfo_ccda7 = allocator<
    ParameterizedTestSuiteInfo_InstantiationInfo<FunctionBodyDecoderTestAtomicInvalid, tuple_ValueType_bool_SharedFlag>,
>;

#[cfg(feature = "unittests")]
pub type __Cr_allocator_TestInfo_aa4be = allocator<
    ParameterizedTestSuiteInfo_TestInfo<FunctionBodyDecoderTestAtomicInvalid, tuple_ValueType_bool_SharedFlag>,
>;

#[cfg(feature = "unittests")]
pub type __Cr_allocator_InstantiationInfo_9bea0 = allocator<
    ParameterizedTestSuiteInfo_InstantiationInfo<
        FunctionBodyDecoderTestAtomicInvalidPacked,
        tuple_ValueType_SharedFlag,
    >,
>;

#[cfg(feature = "unittests")]
pub type __Cr_allocator_TestInfo_48c29 = allocator<
    ParameterizedTestSuiteInfo_TestInfo<FunctionBodyDecoderTestAtomicInvalidPacked, tuple_ValueType_SharedFlag>,
>;

#[cfg(feature = "unittests")]
pub type __Cr_allocator_InstantiationInfo_4cebd = allocator<
    ParameterizedTestSuiteInfo_InstantiationInfo<
        FunctionBodyDecoderTestAtomicRMWInvalid,
        tuple_ValueType_bool_SharedFlag,
    >,
>;

#[cfg(feature = "unittests")]
pub type __Cr_allocator_TestInfo_57a7f = allocator<
    ParameterizedTestSuiteInfo_TestInfo<FunctionBodyDecoderTestAtomicRMWInvalid, tuple_ValueType_bool_SharedFlag>,
>;

#[cfg(feature = "unittests")]
pub type __Cr_allocator_InstantiationInfo_6e622 =
    allocator<ParameterizedTestSuiteInfo_InstantiationInfo<FunctionBodyDecoderTestOnBothMemoryTypes, AddressType>>;

#[cfg(feature = "unittests")]
pub type __Cr_allocator_TestInfo_2bc8e =
    allocator<ParameterizedTestSuiteInfo_TestInfo<FunctionBodyDecoderTestOnBothMemoryTypes, AddressType>>;

#[cfg(feature = "unittests")]
pub type __Cr_allocator_InstantiationInfo_60d85 =
    allocator<ParameterizedTestSuiteInfo_InstantiationInfo<FunctionBodyDecoderTestTable64, AddressType>>;

#[cfg(feature = "unittests")]
pub type __Cr_allocator_TestInfo_2769f =
    allocator<ParameterizedTestSuiteInfo_TestInfo<FunctionBodyDecoderTestTable64, AddressType>>;

#[cfg(feature = "unittests")]
pub type __Cr_allocator_InstantiationInfo_e6f6c = allocator<
    ParameterizedTestSuiteInfo_InstantiationInfo<ParameterizedMemoryProtectionTestWithSignalHandling, tuple_bool_bool>,
>;

#[cfg(feature = "unittests")]
pub type __Cr_allocator_TestInfo_d9e41 = allocator<
    ParameterizedTestSuiteInfo_TestInfo<ParameterizedMemoryProtectionTestWithSignalHandling, tuple_bool_bool>,
>;

#[cfg(feature = "unittests")]
pub type __Cr_allocator_InstantiationInfo_4e9d8 =
    allocator<ParameterizedTestSuiteInfo_InstantiationInfo<TrapHandlerTest, TrapHandlerStyle>>;

#[cfg(feature = "unittests")]
pub type __Cr_allocator_TestInfo_3aea8 =
    allocator<ParameterizedTestSuiteInfo_TestInfo<TrapHandlerTest, TrapHandlerStyle>>;

#[cfg(feature = "unittests")]
pub type __Cr_allocator_InstantiationInfo_43040 =
    allocator<ParameterizedTestSuiteInfo_InstantiationInfo<WasmUseCounterTest, CompileType>>;

#[cfg(feature = "unittests")]
pub type __Cr_allocator_TestInfo_69acc =
    allocator<ParameterizedTestSuiteInfo_TestInfo<WasmUseCounterTest, CompileType>>;

#[cfg(feature = "unittests")]
pub type allocator_State = allocator<ReturnAction_Impl_State<i32, usize>>;

#[cfg(feature = "unittests")]
pub type allocator_OnceImpl_usize = allocator<ReturnAction_OnceImpl<i32, usize>>;

pub type allocator_Flags = allocator<Flags<i32, i32>>;

#[cfg(feature = "v8")]
pub type allocator_JSDispatchHandle = allocator<StrongAlias<JSDispatchHandleAliasTag, u32>>;

#[cfg(feature = "unittests")]
pub type allocator_SharedFlag = allocator<StrongAlias<SharedFlagTag, bool>>;

#[cfg(feature = "v8")]
pub type allocator_UniqueArray_i8 = allocator<UniqueArray<i8, *mut i8>>;

#[cfg(feature = "v8")]
pub type allocator_UniqueArray_const_u8 = allocator<UniqueArray<u8, *const u8>>;

#[cfg(feature = "v8")]
pub type __Cr_allocator_Declaration_7de0e =
    allocator<ParserBase_DeclarationParsingResult_Declaration<Parser, *mut crate::src::ast::ast::Expression>>;

#[cfg(feature = "v8")]
pub type __Cr_allocator_Declaration_6afc9 =
    allocator<ParserBase_DeclarationParsingResult_Declaration<PreParser, PreParserExpression>>;

#[cfg(feature = "v8")]
pub type __Cr_allocator_Segment_396e8 = allocator<SegmentedTable_Segment<CppHeapPointerTableEntry, 536870912>>;

#[cfg(feature = "v8")]
pub type __Cr_allocator_Segment_030b8 = allocator<SegmentedTable_Segment<ExternalPointerTableEntry, 536870912>>;

#[cfg(feature = "v8")]
pub type __Cr_allocator_Segment_87a5c = allocator<SegmentedTable_Segment<JSDispatchEntry, 536870912>>;

#[cfg(feature = "v8")]
pub type __Cr_allocator_Segment_15938 = allocator<SegmentedTable_Segment<TrustedPointerTableEntry, 67108864>>;

#[cfg(feature = "v8")]
pub type allocator_Tagged_AccessorPair = allocator<internal_Tagged_c3d49<AccessorPair, Tagged_HeapObject>>;

#[cfg(feature = "v8")]
pub type allocator_Tagged_Context = allocator<internal_Tagged_c3d49<Context, Tagged_HeapObject>>;

#[cfg(feature = "unittests")]
pub type allocator_Tagged_FixedArray = allocator<internal_Tagged_c3d49<FixedArray, Tagged_HeapObject>>;

#[cfg(feature = "v8")]
pub type allocator_Tagged_NativeContext = allocator<internal_Tagged_c3d49<NativeContext, Tagged_HeapObject>>;

#[cfg(feature = "v8")]
pub type allocator_Tagged_SharedFunctionInfo = allocator<internal_Tagged_c3d49<SharedFunctionInfo, Tagged_HeapObject>>;

#[cfg(feature = "v8")]
pub type allocator_9bdd = allocator<internal_Tagged_351e1<Union_JSObject_bc8a, Tagged_HeapObject>>;

#[cfg(feature = "v8")]
pub type allocator_Tagged_WeakArrayList = allocator<internal_Tagged_c3d49<WeakArrayList, Tagged_HeapObject>>;

#[cfg(feature = "v8")]
pub type allocator_TaggedImpl_1_usize = allocator<TaggedImpl<1, usize>>;

#[cfg(feature = "v8")]
pub type __Cr_allocator_Snapshot_1e65d = allocator<SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>;

#[cfg(feature = "v8")]
pub type __Cr_allocator_Snapshot_f2109 = allocator<SnapshotTable_Snapshot<ValueType, NoKeyData>>;

#[cfg(feature = "v8")]
pub type allocator_V_Float64 = allocator<V<FloatWithBits<64>>>;

#[cfg(feature = "v8")]
pub type allocator_V_Word32 = allocator<V<WordWithBits<32>>>;

#[cfg(feature = "v8")]
pub type allocator_V_Word64 = allocator<V<WordWithBits<64>>>;

#[cfg(feature = "unittests")]
pub type __Cr_allocator_StackEntry_3462a = allocator<HAMT_Iterator__StackEntry<i32, i32>>;

#[cfg(feature = "v8")]
pub type __Cr_allocator_StackEntry_e0a67 = allocator<HAMT_Iterator__StackEntry<*mut ValueNode, Range>>;

#[cfg(feature = "v8")]
pub type allocator_Variable_ptr =
    allocator<*mut SubgraphBase_Variable<MaglevGraphBuilder_MaglevSubGraphBuilder, MaglevGraphBuilder>>;

impl<_Tp: Copy> allocator<_Tp> {
    #[inline]
    pub unsafe fn new<_Up: Copy>(p1: allocator<_Up>) -> Self { Self { _empty: 0, _of: std::marker::PhantomData } }

    #[inline]
    pub unsafe fn __Cr_allocate_usize_4c8a3(this: *mut Self, __n: usize) -> *mut _Tp {
        if __n > allocator_traits::<allocator<_Tp>>::max_size::<allocator<_Tp>, _Tp>(*this) {
            __throw_bad_array_new_length();
        }
        __Cr___libcpp_allocate___element_count_usize_35_e5a2f::<_Tp>(__n, align_of::<_Tp>())
    }

    #[inline]
    pub unsafe fn __Cr_allocate_usize_a82e9(this: *mut Self, __n: usize) -> *mut _Tp {
        if __n > allocator_traits::<allocator<_Tp>>::max_size::<allocator<_Tp>, _Tp>(*this) {
            {
                __throw_bad_array_new_length();
                return rt::nothing();
            };
        }
        __Cr___libcpp_allocate___element_count_usize_35_15d85::<_Tp>(__n, align_of::<_Tp>())
    }

    #[inline]
    pub unsafe fn __Cr_deallocate_T_usize_9d1a1(this: *mut Self, __p: *mut _Tp, __n: usize) {
        __Cr___libcpp_deallocate_T___element_count_usize_53_4db17::<_Tp>(__p, __n, align_of::<_Tp>());
    }

    #[inline]
    pub unsafe fn __Cr_deallocate_T_usize_30ed9(this: *mut Self, __p: *mut _Tp, __n: usize) {
        __Cr___libcpp_deallocate_T___element_count_usize_53_28483::<_Tp>(__p, __n, align_of::<_Tp>());
    }
}

impl allocator<i8> {
    #[inline]
    pub unsafe fn __Cr_allocate_at_least_usize_79d8c(this: *mut Self, __n: usize) -> allocation_result<*mut i8> {
        allocation_result::<*mut i8> { ptr: rt::ok!(Self::__Cr_allocate_usize_a82e9(this, __n)), count: __n }
    }
}

impl allocator<i32> {
    #[inline]
    pub unsafe fn __Cr_allocate_at_least_usize_f9dfd(this: *mut Self, __n: usize) -> allocation_result<*mut i32> {
        allocation_result::<*mut i32> { ptr: Self::__Cr_allocate_usize_a82e9(this, __n), count: __n }
    }
}

#[inline]
pub unsafe fn op_eq<_Tp: Copy>(p1: allocator<_Tp>, p2: allocator<_Tp>) -> bool { true }
