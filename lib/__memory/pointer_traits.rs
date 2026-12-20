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

use crate::lib::__iterator::wrap_iter::__wrap_iter;
use crate::lib::__memory::shared_ptr::__shared_ptr_emplace;
use crate::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_Task_abff1, unique_ptr_SyncPointState, unique_ptr_i8_array, unique_ptr_vector_i32,
};
use crate::lib::__tree::{__Cr___tree_node_51565, __Cr___tree_node_c55ed};
use crate::lib::__utility::pair::{
    pair, pair_const_pair_isize_isize_i32, pair_const_pair_usize_usize_bool, pair_const_pair_usize_usize_u32,
    pair_const_string_pair_usize_usize, pair_const_string_view_i32,
};
use crate::lib::__vector::vector::{
    vector_BigO, vector_ElementOfImplCorpusType, vector_JsType, vector_i32, vector_pair_i32_i32, vector_pair_u32_u8,
    vector_pair_usize_usize,
};
use crate::lib::list::{__list_node, __list_node_base};
use crate::lib::map::{map_i32_u32, map_string_usize};
use crate::lib::set::set_i32;
use crate::lib::string::string;
use crate::lib::tuple::__Cr_tuple_39ed7;
use crate::lib::unordered_map::{unordered_map_i32_set_Builtin, unordered_map_string_i32};
use crate::lib::unordered_set::unordered_set_i32;
use crate::opaque::{
    __value_type_pair_isize_isize_i32, __value_type_pair_usize_usize_bool, __value_type_pair_usize_usize_u32,
    __value_type_string_pair_usize_usize, __value_type_string_view_i32,
};
use crate::src::base::address_region::AddressRegion;
use crate::src::base::platform::time::TimeTicks;
use crate::src::base::region_allocator::RegionAllocator_Region;
use crate::src::base::thread_id::ThreadId;
use crate::src::common::globals::WasmCodePointer;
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
use crate::experimental::redline::corpus::corpus::RarityState;
#[cfg(feature = "redline")]
use crate::experimental::redline::engine::fuzzer::Fuzzer_SignatureInfo;
#[cfg(feature = "redline")]
use crate::experimental::redline::mutators::explore::Action;
#[cfg(feature = "redline")]
use crate::lib::__utility::pair::{
    __Cr_pair_const_string_Entry_2a43b, __Cr_pair_const_string_Entry_90ce0, __Cr_pair_const_string_Entry_cdd78,
};
#[cfg(feature = "redline")]
use crate::lib::__vector::vector::vector_Hit;
#[cfg(feature = "redline")]
use crate::opaque::{
    __Cr___value_type_string_Entry_88e92, __Cr___value_type_string_Entry_94c25, __Cr___value_type_string_Entry_b9584,
};
#[cfg(feature = "shell")]
use crate::lib::__utility::pair::{pair_4c43, pair_9589, pair_Global_Function_Global_Context, pair_ef31, pair_f574};
#[cfg(feature = "shell")]
use crate::opaque::{__value_type_0e08, __value_type_1711, __value_type_4569, __value_type_73d7};
#[cfg(feature = "shell")]
use crate::src::d8::async_hooks_wrapper::AsyncHooksWrap;
#[cfg(feature = "shell")]
use crate::src::d8::d8::{ModuleEmbedderData, Worker};
#[cfg(feature = "shell")]
use crate::src::d8::d8_platforms::DelayedTasksPlatform_DelayedTaskRunner;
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
    Expectation, UntypedFunctionMockerBase,
};
#[cfg(feature = "testing")]
use crate::third_party::googletest::src::googlemock::src::gmock_spec_builders::MockObjectState;
#[cfg(feature = "testing")]
use crate::third_party::googletest::src::googletest::include::gtest::gtest::TestSuite;
#[cfg(feature = "testing")]
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_param_util::TypeParameterizedTestSuiteRegistry_TypeParameterizedTestSuiteInfo;
#[cfg(feature = "testing")]
use crate::tools::wasm::module_inspector::InstructionStatistics_Entry;
#[cfg(feature = "tests")]
use crate::test_::unittests::heap::cppgc::test_platform::TestPlatform;
#[cfg(feature = "torque_base")]
use crate::lib::__memory::unique_ptr::unique_ptr_InstanceTypeTree;
#[cfg(feature = "torque_base")]
use crate::lib::__utility::pair::{pair_const_SourceId_4ea1, pair_const_fn_Symbol, pair_const_string_ab2a};
#[cfg(feature = "torque_base")]
use crate::lib::__vector::vector::{
    vector_Declarable_ptr, vector_c912, vector_const_ExternMacro_ptr, vector_const_Type_ptr,
};
#[cfg(feature = "torque_base")]
use crate::lib::map::{JsonObject, map_string_SourcePosition};
#[cfg(feature = "torque_base")]
use crate::lib::set::set_SourceId;
#[cfg(feature = "torque_base")]
use crate::opaque::{__value_type_SourceId_e699, __value_type_fn_Symbol, __value_type_string_5731};
#[cfg(feature = "torque_base")]
use crate::src::torque::ast::{BitFieldStructDeclaration, Expression, Identifier};
#[cfg(feature = "torque_base")]
use crate::src::torque::declarable::{Callable, Declarable, ExternMacro, Value};
#[cfg(feature = "torque_base")]
use crate::src::torque::earley_parser::{Item, Symbol};
#[cfg(feature = "torque_base")]
use crate::src::torque::global_context::{CppInclude, GlobalContext_PerFileStreams};
#[cfg(feature = "torque_base")]
use crate::src::torque::implementation_visitor::LocationReference;
#[cfg(feature = "torque_base")]
use crate::src::torque::instance_type_generator::InstanceTypeTree;
#[cfg(feature = "torque_base")]
use crate::src::torque::instructions::DefinitionLocation;
#[cfg(feature = "torque_base")]
use crate::src::torque::ls::json::JsonValue;
#[cfg(feature = "torque_base")]
use crate::src::torque::source_positions::{SourceId, SourcePosition};
#[cfg(feature = "torque_base")]
use crate::src::torque::types::{AggregateType, ClassType, Field, Type, VisitResult};
#[cfg(feature = "unittests")]
use crate::experimental::fuzztests::modules_fuzztest::ModuleGraphTest_ExportSnapshot;
#[cfg(feature = "unittests")]
use crate::lib::__memory::unique_ptr::{unique_ptr_Entry, unique_ptr_GcHistogram};
#[cfg(feature = "unittests")]
use crate::lib::__utility::pair::{
    pair_const_ShuffleKey_6bb4, pair_const_i32_MoveOnlyType_i32, pair_const_string_Global_Module,
    pair_const_usize_MoveOnlyType_usize,
};
#[cfg(feature = "unittests")]
use crate::lib::__vector::vector::{vector_AllocatedOperand, vector_ConstantOperand};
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
use crate::test_::unittests::compiler::gap_resolver_unittest::InterpreterState_Key;
#[cfg(feature = "unittests")]
use crate::test_::unittests::compiler::turboshaft::reducer_test::TestInstance_CapturedOperation;
#[cfg(feature = "unittests")]
use crate::test_::unittests::compiler_dispatcher::compiler_dispatcher_unittest::MockPlatform_MockForegroundTaskRunner;
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::lib::variant::variant_09ab;
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::heap_unittest::DeleteNative;
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::memory_measurement_unittest::MockTaskRunner;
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
use crate::test_::unittests::wasm::compilation_cache_unittest::TestResolver;
#[cfg(feature = "unittests")]
use crate::test_::unittests::wasm::streaming_compilation_unittest::MockPlatform_MockTaskRunner;
#[cfg(feature = "unittests")]
use crate::test_::unittests::wasm::streaming_decoder_unittest::EmptyResolver;
#[cfg(feature = "unittests")]
use crate::test_::unittests::wasm::wasm_compile_module::WasmCompileHelper_TestResolver;
#[cfg(feature = "unittests")]
use crate::test_::unittests::wasm::wasm_metrics_unittest::CompileResolver;
#[cfg(feature = "unittests")]
use crate::test_::unittests::zone::zone_vector_unittest::{CopyAssignable, MoveAssignable, NotAssignable};
#[cfg(feature = "unittests")]
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_actions::{
    OnceAction_fn_IgnoreIncomingArguments_OnceImpl_Reduction, testing_OnceAction_fn_a9deb, testing_OnceAction_fn_b5201,
};
#[cfg(feature = "unittests")]
use crate::third_party::re2::src::re2::regexp::RuneRange;
#[cfg(feature = "v8")]
use crate::gen_::src::inspector::protocol::Runtime::PropertyPreview;
#[cfg(feature = "v8")]
use crate::include::cppgc::default_platform::DefaultPlatform;
#[cfg(feature = "v8")]
use crate::include::v8_isolate::Isolate;
#[cfg(feature = "v8")]
use crate::include::v8_wasm::WasmStreaming;
#[cfg(feature = "v8")]
use crate::lib::__memory::unique_ptr::{
    unique_ptr_4834, unique_ptr_AllocationNode, unique_ptr_AsyncCompileJob, unique_ptr_BytecodeSequenceNode,
    unique_ptr_Calendar, unique_ptr_DateTimePatternGenerator, unique_ptr_DebugSideTable,
    unique_ptr_DisassemblyCollectorImpl, unique_ptr_Global_Script, unique_ptr_IsolateInfo, unique_ptr_NativeModuleInfo,
    unique_ptr_ProtocolPromiseHandler, unique_ptr_SimpleDateFormat, unique_ptr_TypedSlots,
    unique_ptr_V8ConsoleMessageStorage, unique_ptr_Value, unique_ptr_WasmCode, unique_ptr_b4f2,
};
#[cfg(feature = "v8")]
use crate::lib::__optional::optional::optional_weak_ptr_NativeModule;
#[cfg(feature = "v8")]
use crate::lib::__utility::pair::{
    pair_265f, pair_6a94, pair_Isolate_ptr_3e0a, pair_Node_ptr_ZoneCompactSet_MapRef, pair_Node_ptr_b17a,
    pair_Node_ptr_d203, pair_a2f2, pair_const_MapRef_ZoneVector_MapRef, pair_const_Node_ptr_e8ba,
    pair_const_Vector_const_u32_Tree_ptr, pair_const_i32_Handle_Script, pair_const_i32_cecd,
    pair_const_pair_i32_String16_f64, pair_const_pair_i32_String16_i32, pair_const_u32_4915, pair_const_u32_NameMap,
    pair_const_u32_e47d, pair_const_usize_0dee, pair_e2bc, pair_fa6c,
};
#[cfg(feature = "v8")]
use crate::lib::__vector::vector::{
    ProfileStackTrace, __Cr_vector_Chunk_72ce0, __Cr_vector_Chunk_9d677, __Cr_vector_Chunk_a85c2,
    __Cr_vector_Chunk_c13ac, __Cr_vector_Node_ptr_6063a, vector_Flag_ptr, vector_GeneratorSplitEdge,
    vector_Sampler_ptr, vector_UniqueArray_i8, vector_WasmCode_ptr, vector_WeakScriptHandle, vector_const_NodeBase_ptr,
    vector_pair_u32_CallTargetVector,
};
#[cfg(feature = "v8")]
use crate::lib::forward_list::{__forward_begin_node, __forward_list_node};
#[cfg(feature = "v8")]
use crate::lib::map::map_i32_V8InspectorSessionImpl_ptr;
#[cfg(feature = "v8")]
use crate::lib::third_party::icu::source::i18n::unicode::measunit::MeasureUnit;
#[cfg(feature = "v8")]
use crate::lib::third_party::icu::source::i18n::unicode::numberformatter::LocalizedNumberFormatter;
#[cfg(feature = "v8")]
use crate::lib::third_party::icu::source::i18n::unicode::reldatefmt::RelativeDateTimeFormatter;
#[cfg(feature = "v8")]
use crate::lib::tuple::{tuple_SlotKind_i32_const_void_ptr, tuple_ValueNode_ptr_i32};
#[cfg(feature = "v8")]
use crate::lib::unordered_map::CallProbabilities;
#[cfg(feature = "v8")]
use crate::lib::variant::variant_i8_ElementOfImplCorpusType;
#[cfg(feature = "v8")]
use crate::opaque::{
    __value_type_5775, __value_type_9c3c, __value_type_Capture_ptr_ZoneList_i32_ptr, __value_type_Isolate_ptr_b0c6,
    __value_type_MapRef_ZoneVector_MapRef, __value_type_Node_ptr_1ca8, __value_type_Node_ptr_ZoneCompactSet_MapRef,
    __value_type_Node_ptr_ZoneVector_Node_ptr, __value_type_Node_ptr_ebf7, __value_type_Vector_const_u32_Tree_ptr,
    __value_type_a3a9, __value_type_i32_216e, __value_type_i32_Handle_Script,
    __value_type_pair_Node_ptr_usize_NodeWithType, __value_type_pair_i32_String16_f64,
    __value_type_pair_i32_String16_i32, __value_type_u32_NameMap, __value_type_u32_Vector_InliningTree_ptr,
    __value_type_u32_f1ab, __value_type_usize_f017,
};
#[cfg(feature = "v8")]
use crate::src::ast::ast::CaseClause;
#[cfg(feature = "v8")]
use crate::src::ast::ast_source_ranges::AstNodeSourceRanges;
#[cfg(feature = "v8")]
use crate::src::ast::ast_value_factory::AstRawString;
#[cfg(feature = "v8")]
use crate::src::ast::modules::{SourceTextModuleDescriptor_AstModuleRequest, SourceTextModuleDescriptor_Entry};
#[cfg(feature = "v8")]
use crate::src::ast::scopes::Scope;
#[cfg(feature = "v8")]
use crate::src::base::small_map::SmallMap_map_OpIndex_OpIndex_4_equal_key;
#[cfg(feature = "v8")]
use crate::src::base::small_vector::SmallVector_i32_32;
#[cfg(feature = "v8")]
use crate::src::builtins::builtins::Builtin;
#[cfg(feature = "v8")]
use crate::src::builtins::profile_data_reader::ProfileDataFromFileInternal;
#[cfg(feature = "v8")]
use crate::src::codegen::assembler::{HeapNumberRequest, JumpOptimizationInfo_JumpInfo};
#[cfg(feature = "v8")]
use crate::src::codegen::label::Label;
#[cfg(feature = "v8")]
use crate::src::codegen::machine_type::MachineRepresentation;
#[cfg(feature = "v8")]
use crate::src::codegen::source_position_table::PositionTableEntry;
#[cfg(feature = "v8")]
use crate::src::common::code_memory_access::{ThreadIsolation_JitAllocation, ThreadIsolation_JitPage};
#[cfg(feature = "v8")]
use crate::src::compiler::access_info::PropertyAccessInfo;
#[cfg(feature = "v8")]
use crate::src::compiler::backend::instruction::{AllocatedOperand, Constant, InstructionOperand, RpoNumber};
#[cfg(feature = "v8")]
use crate::src::compiler::backend::instruction_scheduler::InstructionScheduler_ScheduleGraphNode;
#[cfg(feature = "v8")]
use crate::src::compiler::backend::move_optimizer::MoveKey;
#[cfg(feature = "v8")]
use crate::src::compiler::backend::register_allocator::{
    LinearScanAllocator_ComputeStateFromManyPredecessors_Vote, LiveRange, RegisterAllocationData_PhiMapValue,
    TopLevelLiveRange, UsePosition,
};
#[cfg(feature = "v8")]
use crate::src::compiler::backend::register_allocator_verifier::{
    Assessment, BlockAssessments, RegisterAllocatorVerifier_DelayedAssessments,
};
#[cfg(feature = "v8")]
use crate::src::compiler::bytecode_graph_builder::BytecodeGraphBuilder_Environment;
#[cfg(feature = "v8")]
use crate::src::compiler::code_assembler::CodeAssemblerVariable_Impl;
#[cfg(feature = "v8")]
use crate::src::compiler::csa_load_elimination::CsaLoadElimination_FieldInfo;
#[cfg(feature = "v8")]
use crate::src::compiler::escape_analysis::{Variable, VariableTracker_State, VirtualObject};
#[cfg(feature = "v8")]
use crate::src::compiler::feedback_source::FeedbackSource;
#[cfg(feature = "v8")]
use crate::src::compiler::heap_refs::HeapObjectRef;
#[cfg(feature = "v8")]
use crate::src::compiler::js_heap_broker::PropertyAccessTarget;
#[cfg(feature = "v8")]
use crate::src::compiler::js_inlining_heuristic::JSInliningHeuristic_Candidate;
#[cfg(feature = "v8")]
use crate::src::compiler::load_elimination::LoadElimination_FieldInfo;
#[cfg(feature = "v8")]
use crate::src::compiler::loop_variable_optimizer::InductionVariable;
#[cfg(feature = "v8")]
use crate::src::compiler::node::Node;
#[cfg(feature = "v8")]
use crate::src::compiler::node_observer::NodeObservation;
#[cfg(feature = "v8")]
use crate::src::compiler::osr::OsrHelper;
#[cfg(feature = "v8")]
use crate::src::compiler::processed_feedback::ProcessedFeedback;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::graph::Block;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::index::OpIndex;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::loop_finder::LoopFinder_LoopInfo;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::loop_unrolling_reducer::IterationCount;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::operations::{LoadOp, Simd128ReplaceLaneOp};
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::snapshot_table::{
    SnapshotTableKey_const_ValueNode_ptr_NoKeyData, turboshaft_SnapshotTableKey_OpIndex_KeyData_dc0a6,
};
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::wasm_load_elimination_reducer::{BaseData, WasmMemoryAddress};
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::wasm_revec_reducer::PackNode;
#[cfg(feature = "v8")]
use crate::src::compiler::wasm_load_elimination::WasmLoadElimination_FieldOrElementValue;
#[cfg(feature = "v8")]
use crate::src::diagnostics::compilation_statistics::{
    CompilationStatistics_OrderedStats, CompilationStatistics_PhaseStats,
};
#[cfg(feature = "v8")]
use crate::src::execution::futex_emulation::{FutexManagedObjectWaitList, FutexWaitList_HeadAndTail};
#[cfg(feature = "v8")]
use crate::src::execution::isolate::Isolate_PerIsolateThreadData;
#[cfg(feature = "v8")]
use crate::src::handles::handles::{
    Handle_FixedUInt16Array, Handle_InState_SourceTextModule_2, Handle_InState_SourceTextModule_4,
};
#[cfg(feature = "v8")]
use crate::src::heap::base::stack::Stack_Segment;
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
use crate::src::heap::memory_chunk::MemoryChunk;
#[cfg(feature = "v8")]
use crate::src::heap::mutable_page::MutablePage;
#[cfg(feature = "v8")]
use crate::src::heap::normal_page::NormalPage;
#[cfg(feature = "v8")]
use crate::src::inspector::injected_script::InjectedScript;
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
use crate::src::inspector::v8_heap_profiler_agent_impl::V8HeapProfilerAgentImpl_AsyncCallbacks;
#[cfg(feature = "v8")]
use crate::src::inspector::v8_inspector_session_impl::V8InspectorSessionImpl;
#[cfg(feature = "v8")]
use crate::src::inspector::v8_runtime_agent_impl::V8RuntimeAgentImpl;
#[cfg(feature = "v8")]
use crate::src::inspector::v8_stack_trace_impl::StackFrame;
#[cfg(feature = "v8")]
use crate::src::libplatform::default_foreground_task_runner::DefaultForegroundTaskRunner;
#[cfg(feature = "v8")]
use crate::src::libplatform::default_job::DefaultJobState;
#[cfg(feature = "v8")]
use crate::src::libplatform::default_worker_threads_task_runner::DefaultWorkerThreadsTaskRunner;
#[cfg(feature = "v8")]
use crate::src::logging::counters::Counters;
#[cfg(feature = "v8")]
use crate::src::logging::metrics::Recorder;
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_basic_block::BasicBlock;
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_compilation_unit::ContextScopeInfo;
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_graph_builder::MaglevGraphBuilder_OsrPrewalk_OsrScopeState;
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_ir::{
    DeoptFrame, Float64Constant, HeapConstant, HoleyFloat64Constant, InlinedAllocation, Int32Constant, IntPtrConstant,
    NodeBase, PropertyKey, RootConstant, SmiConstant, TaggedIndexConstant, TrustedConstant, Uint32Constant, ValueNode,
};
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_post_hoc_optimizations_processors::BoundsCheckEliminationProcessor_BoundsCheckInfo;
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_pre_regalloc_codegen_processors::LiveRangeAndNextUseProcessor_NodeUse;
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_range::Range;
#[cfg(feature = "v8")]
use crate::src::objects::instance_type::InstanceType;
#[cfg(feature = "v8")]
use crate::src::objects::intl_objects::IcuBreakIteratorWithText;
#[cfg(feature = "v8")]
use crate::src::objects::tagged::{Tagged_HeapObject, Tagged_Smi};
#[cfg(feature = "v8")]
use crate::src::parsing::pending_compilation_error_handler::PendingCompilationErrorHandler_MessageDetails;
#[cfg(feature = "v8")]
use crate::src::profiler::allocation_tracker::{AddressToTraceMap_RangeStack, AllocationTracker_ScriptData};
#[cfg(feature = "v8")]
use crate::src::profiler::cpu_profiler::CpuProfiler;
#[cfg(feature = "v8")]
use crate::src::profiler::heap_snapshot_generator::V8HeapExplorer_NativeContextTagInfo;
#[cfg(feature = "v8")]
use crate::src::profiler::profile_generator::{CodeEntryAndPosition, InstructionStreamMap_CodeEntryMapInfo, ProfileNode};
#[cfg(feature = "v8")]
use crate::src::regexp::regexp_bytecodes::Bytecode;
#[cfg(feature = "v8")]
use crate::src::roots::roots::RootIndex;
#[cfg(feature = "v8")]
use crate::src::runtime::runtime_test::CodeCacheForTesting;
#[cfg(feature = "v8")]
use crate::src::runtime::runtime_test_wasm::WasmCompileControls;
#[cfg(feature = "v8")]
use crate::src::sandbox::sandbox::DefaultInSandboxAllocator;
#[cfg(feature = "v8")]
use crate::src::snapshot::references::SerializerReference;
#[cfg(feature = "v8")]
use crate::src::snapshot::sort_builtins::{CallProbability, Cluster};
#[cfg(feature = "v8")]
use crate::src::tasks::cancelable_task::Cancelable;
#[cfg(feature = "v8")]
use crate::src::tasks::operations_barrier::OperationsBarrier;
#[cfg(feature = "v8")]
use crate::src::wasm::baseline::liftoff_compiler::MovableLabel;
#[cfg(feature = "v8")]
use crate::src::wasm::branch_hint_map::BranchHintMap;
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
use crate::src::wasm::wasm_module::{CompilationPriority, FunctionTypeFeedback, WasmModule, WireBytesRef};
#[cfg(feature = "v8")]
use crate::src::wasm::wasm_objects::WasmDispatchTableData;
#[cfg(feature = "v8")]
use crate::src::wasm::wasm_opcodes::WasmOpcode;
#[cfg(feature = "v8")]
use crate::src::wasm::wasm_wrapper_cache::WasmWrapperHandle;
#[cfg(feature = "v8")]
use crate::src::zone::zone::{Zone, ZoneObject};
#[cfg(feature = "v8")]
use crate::src::zone::zone_containers::{
    SmallZoneVector_InlinedAllocation_ptr_2, ZoneMap_i32_BasicBlock_ptr, ZoneUnorderedSet_InlinedAllocation_ptr,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits<_Ptr> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<_Ptr>,
}

pub type pointer_traits_const_pair_i8_const_i8_ptr_ptr = pointer_traits<*const pair<i8, *const i8>>;

pub type pointer_traits_const_pair_const_i32_i32_ptr = pointer_traits<*const pair<i32, i32>>;

pub type pointer_traits_0256 = pointer_traits<*const pair<i32, set_i32>>;

#[cfg(feature = "v8")]
pub type pointer_traits_6d72 = pointer_traits<*const pair<i32, unique_ptr_b4f2>>;

pub type pointer_traits_const_pair_const_i32_u32_ptr = pointer_traits<*const pair<i32, u32>>;

#[cfg(feature = "v8")]
pub type pointer_traits_97d3 = pointer_traits<*const pair<i32, *mut CaseClause>>;

#[cfg(feature = "v8")]
pub type pointer_traits_65db = pointer_traits<*const pair<i32, Constant>>;

#[cfg(feature = "v8")]
pub type pointer_traits_73ac = pointer_traits<*const pair<i32, *mut InductionVariable>>;

#[cfg(feature = "v8")]
pub type pointer_traits_e074 = pointer_traits<*const pair<i32, String16>>;

#[cfg(feature = "v8")]
pub type pointer_traits_98b6 = pointer_traits<*const pair<isize, unique_ptr_ProtocolPromiseHandler>>;

#[cfg(feature = "cctest")]
pub type pointer_traits_ac1f = pointer_traits<*const pair<string, *mut CcTest>>;

#[cfg(feature = "benchmarks")]
pub type pointer_traits_bee3 = pointer_traits<*const pair<string, Counter>>;

#[cfg(feature = "torque_base")]
pub type pointer_traits_0d6c = pointer_traits<*const pair<string, *const JsonObject>>;

pub type pointer_traits_2739 = pointer_traits<*const pair<string, string>>;

#[cfg(feature = "unittests")]
pub type pointer_traits_f3dc = pointer_traits<*const pair<string, unique_ptr_Entry>>;

pub type pointer_traits_8bf8 = pointer_traits<*const pair<string, usize>>;

#[cfg(feature = "builtins")]
pub type pointer_traits_126a = pointer_traits<*const pair<string, ProfileDataFromFileInternal>>;

#[cfg(feature = "v8")]
pub type pointer_traits_d5cf = pointer_traits<*const pair<string, CompilationStatistics_OrderedStats>>;

#[cfg(feature = "v8")]
pub type pointer_traits_988c = pointer_traits<*const pair<string, CompilationStatistics_PhaseStats>>;

#[cfg(feature = "cctest")]
pub type pointer_traits_c6bc = pointer_traits<*const pair<string, RegexParser_SymbolInfo>>;

#[cfg(feature = "unittests")]
pub type pointer_traits_ebf6 = pointer_traits<*const pair<string, TestInstance_CapturedOperation>>;

#[cfg(feature = "torque_base")]
pub type pointer_traits_28f5 = pointer_traits<*const pair<string, VisitResult>>;

#[cfg(feature = "torque_base")]
pub type pointer_traits_3259 = pointer_traits<*const pair<string, JsonValue>>;

#[cfg(feature = "v8")]
pub type pointer_traits_90ac = pointer_traits<*const pair<tuple_SlotKind_i32_const_void_ptr, i32>>;

#[cfg(feature = "torque_base")]
pub type pointer_traits_a4c3 = pointer_traits<*const pair<vector_const_Type_ptr, *const Type>>;

#[cfg(feature = "torque_base")]
pub type pointer_traits_47b4 = pointer_traits<*const pair<vector_const_Type_ptr, *mut Callable>>;

#[cfg(feature = "v8")]
pub type pointer_traits_7b72 = pointer_traits<*const pair<*const u8, *mut PageMemoryRegion>>;

pub type pointer_traits_const_pair_const_u8_u8_ptr = pointer_traits<*const pair<u8, u8>>;

pub type pointer_traits_const_pair_const_u32_i32_ptr = pointer_traits<*const pair<u32, i32>>;

#[cfg(feature = "mksnapshot")]
pub type pointer_traits_27dd = pointer_traits<*const pair<u32, list_RootIndex>>;

pub type pointer_traits_7401 = pointer_traits<*const pair<u32, vector_pair_u32_u8>>;

#[cfg(feature = "v8")]
pub type pointer_traits_208d = pointer_traits<*const pair<u32, vector_pair_u32_CallTargetVector>>;

pub type pointer_traits_0102 = pointer_traits<*const pair<u32, vector_ElementOfImplCorpusType>>;

pub type pointer_traits_const_pair_const_u32_u32_ptr = pointer_traits<*const pair<u32, u32>>;

pub type pointer_traits_56c9 = pointer_traits<*const pair<u32, *mut usize>>;

pub type pointer_traits_e541 = pointer_traits<*const pair<u32, u8>>;

#[cfg(feature = "v8")]
pub type pointer_traits_const_pair_const_u32_State_ptr = pointer_traits<*const pair<u32, VariableTracker_State>>;

#[cfg(feature = "v8")]
pub type pointer_traits_0216 = pointer_traits<*const pair<u32, *mut VirtualObject>>;

#[cfg(feature = "v8")]
pub type pointer_traits_fb16 = pointer_traits<*const pair<u32, BranchHintMap>>;

#[cfg(feature = "v8")]
pub type pointer_traits_db77 = pointer_traits<*const pair<u32, CompilationPriority>>;

#[cfg(feature = "v8")]
pub type pointer_traits_cd44 = pointer_traits<*const pair<u32, FunctionTypeFeedback>>;

pub type pointer_traits_const_pair_const_usize_u32_ptr = pointer_traits<*const pair<usize, u32>>;

pub type pointer_traits_const_pair_const_usize_usize_ptr = pointer_traits<*const pair<usize, usize>>;

#[cfg(feature = "v8")]
pub type pointer_traits_e5ab = pointer_traits<*const pair<usize, AddressToTraceMap_RangeStack>>;

#[cfg(feature = "v8")]
pub type pointer_traits_8390 = pointer_traits<*const pair<usize, ThreadIsolation_JitAllocation>>;

#[cfg(feature = "v8")]
pub type pointer_traits_0390 = pointer_traits<*const pair<usize, *mut ThreadIsolation_JitPage>>;

#[cfg(feature = "v8")]
pub type pointer_traits_73a2 = pointer_traits<*const pair<usize, *mut WasmCode>>;

#[cfg(feature = "v8")]
pub type pointer_traits_447c = pointer_traits<*const pair<*const AstRawString, *mut SourceTextModuleDescriptor_Entry>>;

#[cfg(feature = "v8")]
pub type pointer_traits_93c0 = pointer_traits<*const pair<Builtin, CallProbability>>;

#[cfg(feature = "v8")]
pub type pointer_traits_2331 = pointer_traits<*const pair<Tagged_HeapObject, Tagged_HeapObject>>;

#[cfg(feature = "v8")]
pub type pointer_traits_dfea = pointer_traits<*const pair<FeedbackSource, *const ProcessedFeedback>>;

#[cfg(feature = "v8")]
pub type __Cr_pointer_traits_4ce1_84ce1 = pointer_traits<*const pair<InstructionOperand, *mut Assessment>>;

#[cfg(feature = "v8")]
pub type pointer_traits_6860 = pointer_traits<*const pair<Variable, *mut Node>>;

#[cfg(feature = "unittests")]
pub type pointer_traits_const_pair_const_Key_Key_ptr =
    pointer_traits<*const pair<InterpreterState_Key, InterpreterState_Key>>;

#[cfg(feature = "v8")]
pub type pointer_traits_c405 = pointer_traits<*const pair<*const Block, IterationCount>>;

#[cfg(feature = "v8")]
pub type pointer_traits_a73a = pointer_traits<*const pair<*const Block, LoopFinder_LoopInfo>>;

#[cfg(feature = "v8")]
pub type pointer_traits_81e5 = pointer_traits<*const pair<OpIndex, ValueType>>;

#[cfg(feature = "v8")]
pub type pointer_traits_0a64 = pointer_traits<*const pair<Bytecode, unique_ptr_BytecodeSequenceNode>>;

#[cfg(feature = "torque_base")]
pub type pointer_traits_4d51 = pointer_traits<*const pair<*const Expression, *const Identifier>>;

#[cfg(feature = "v8")]
pub type pointer_traits_6097 = pointer_traits<*const pair<*const WasmCode, unique_ptr_DebugSideTable>>;

#[cfg(feature = "v8")]
pub type pointer_traits_19d4 = pointer_traits<*const pair<String16, unique_ptr_Value>>;

#[cfg(feature = "cctest")]
pub type pointer_traits_8c9e = pointer_traits<*const pair<*const rt::c_void, SamplingTestHelper_CodeEventEntry>>;

#[cfg(feature = "testing")]
pub type pointer_traits_c1df = pointer_traits<*const pair<*const rt::c_void, MockObjectState>>;

#[cfg(feature = "v8")]
pub type pointer_traits_05c5 = pointer_traits<*const pair<*mut Node, CsaLoadElimination_FieldInfo>>;

#[cfg(feature = "v8")]
pub type pointer_traits_20eb = pointer_traits<*const pair<*mut Node, LoadElimination_FieldInfo>>;

#[cfg(feature = "v8")]
pub type pointer_traits_d71d = pointer_traits<*const pair<*mut Node, WasmLoadElimination_FieldOrElementValue>>;

#[cfg(feature = "v8")]
pub type pointer_traits_548c =
    pointer_traits<*const pair<*mut ValueNode, *mut crate::src::maglev::maglev_ir::VirtualObject>>;

#[cfg(feature = "v8")]
pub type pointer_traits_19c3 = pointer_traits<*const pair<*mut rt::c_void, SerializerReference>>;

#[cfg(feature = "v8")]
pub type pointer_traits_b7b7 = pointer_traits<*mut __forward_begin_node<*mut __forward_list_node<*const AstRawString>>>;

#[cfg(feature = "v8")]
pub type pointer_traits_c478 =
    pointer_traits<*mut __forward_begin_node<*mut __forward_list_node<Handle_InState_SourceTextModule_4>>>;

#[cfg(feature = "v8")]
pub type pointer_traits_8956 =
    pointer_traits<*mut __forward_begin_node<*mut __forward_list_node<Handle_InState_SourceTextModule_2>>>;

#[cfg(feature = "v8")]
pub type pointer_traits_406f = pointer_traits<*mut __forward_begin_node<*mut __forward_list_node<HeapNumberRequest>>>;

#[cfg(feature = "v8")]
pub type pointer_traits_3c31 =
    pointer_traits<*mut __forward_begin_node<*mut __forward_list_node<PendingCompilationErrorHandler_MessageDetails>>>;

pub type pointer_traits_5dfe = pointer_traits<*mut __list_node<__Cr_tuple_39ed7<i8>>>;

#[cfg(feature = "unittests")]
pub type pointer_traits_2a38 = pointer_traits<*mut __list_node<__Cr_tuple_39ed7<variant_i8_ElementOfImplCorpusType>>>;

#[cfg(feature = "unittests")]
pub type pointer_traits_8f99 = pointer_traits<*mut __list_node<__Cr_tuple_39ed7<variant_09ab>>>;

pub type pointer_traits_989d = pointer_traits<*mut __list_node_base<__Cr_tuple_39ed7<i8>>>;

#[cfg(feature = "unittests")]
pub type pointer_traits_e2d5 =
    pointer_traits<*mut __list_node_base<__Cr_tuple_39ed7<variant_i8_ElementOfImplCorpusType>>>;

#[cfg(feature = "unittests")]
pub type pointer_traits_909d = pointer_traits<*mut __list_node_base<__Cr_tuple_39ed7<variant_09ab>>>;

#[cfg(feature = "cctest")]
pub type pointer_traits_8d42 = pointer_traits<*mut __shared_ptr_emplace<MetricsRecorder, 40>>;

#[cfg(feature = "unittests")]
pub type pointer_traits_b85f =
    pointer_traits<*mut __shared_ptr_emplace<DefaultPlatformTest_PumpMessageLoopNested_Test_TestBody_Lambda, 8>>;

#[cfg(feature = "unittests")]
pub type pointer_traits_f0a6 = pointer_traits<*mut __shared_ptr_emplace<ValueSerializerTestWithSharedArrayBufferClone_SharedArrayBufferCloneErrorCanInvokeApiConstructor_Test_TestBody_Lambda, 8>>;

#[cfg(feature = "unittests")]
pub type pointer_traits_c5cd = pointer_traits<
    *mut __shared_ptr_emplace<ValueSerializerTestWithHostObject_RoundTripSameObject_Test_TestBody_Lambda_3293, 8>,
>;

#[cfg(feature = "unittests")]
pub type pointer_traits_ba52 = pointer_traits<
    *mut __shared_ptr_emplace<ValueSerializerTestWithHostObject_RoundTripSameObject_Test_TestBody_Lambda_3298, 8>,
>;

#[cfg(feature = "unittests")]
pub type pointer_traits_ccdc = pointer_traits<
    *mut __shared_ptr_emplace<
        ValueSerializerTestWithHostObject_RoundTripHostJSObjectWithoutCustomHostObject_Test_TestBody_Lambda,
        1,
    >,
>;

#[cfg(feature = "unittests")]
pub type pointer_traits_2e52 = pointer_traits<
    *mut __shared_ptr_emplace<ValueSerializerTestWithHostObject_RoundTripHostJSObject_Test_TestBody_Lambda_3335, 1>,
>;

#[cfg(feature = "unittests")]
pub type pointer_traits_c0e9 = pointer_traits<
    *mut __shared_ptr_emplace<ValueSerializerTestWithHostObject_RoundTripHostJSObject_Test_TestBody_Lambda_3343, 8>,
>;

#[cfg(feature = "unittests")]
pub type pointer_traits_cf9f = pointer_traits<
    *mut __shared_ptr_emplace<ValueSerializerTestWithHostObject_RoundTripHostJSObject_Test_TestBody_Lambda_3349, 8>,
>;

#[cfg(feature = "unittests")]
pub type pointer_traits_8c7e = pointer_traits<
    *mut __shared_ptr_emplace<ValueSerializerTestWithHostObject_RoundTripJSErrorObject_Test_TestBody_Lambda_3367, 1>,
>;

#[cfg(feature = "unittests")]
pub type pointer_traits_61c1 = pointer_traits<
    *mut __shared_ptr_emplace<
        ValueSerializerTestWithHostObject_RoundTripHostJSErrorObject_Test_TestBody_Lambda_3392,
        1,
    >,
>;

#[cfg(feature = "unittests")]
pub type pointer_traits_90b7 = pointer_traits<
    *mut __shared_ptr_emplace<
        ValueSerializerTestWithHostObject_RoundTripHostJSErrorObject_Test_TestBody_Lambda_3400,
        8,
    >,
>;

#[cfg(feature = "unittests")]
pub type pointer_traits_332e = pointer_traits<
    *mut __shared_ptr_emplace<
        ValueSerializerTestWithHostObject_RoundTripHostJSErrorObject_Test_TestBody_Lambda_3406,
        8,
    >,
>;

#[cfg(feature = "unittests")]
pub type pointer_traits_bc26 = pointer_traits<
    *mut __shared_ptr_emplace<
        ValueSerializerTestWithHostArrayBufferView_RoundTripUint8ArrayInput_Test_TestBody_Lambda_3439,
        8,
    >,
>;

#[cfg(feature = "unittests")]
pub type pointer_traits_0973 = pointer_traits<
    *mut __shared_ptr_emplace<
        ValueSerializerTestWithHostArrayBufferView_RoundTripUint8ArrayInput_Test_TestBody_Lambda_3445,
        8,
    >,
>;

#[cfg(feature = "cctest")]
pub type pointer_traits_626f = pointer_traits<*mut __shared_ptr_emplace<CustomInSandboxAllocator, 24>>;

#[cfg(feature = "cctest")]
pub type pointer_traits_9923 = pointer_traits<*mut __shared_ptr_emplace<DummyAllocator, 24>>;

#[cfg(feature = "cctest")]
pub type pointer_traits_7033 = pointer_traits<*mut __shared_ptr_emplace<NullptrAllocator, 8>>;

#[cfg(feature = "cctest")]
pub type pointer_traits_58c0 =
    pointer_traits<*mut __shared_ptr_emplace<TestWasmAbortStreamingAfterContextDisposal_Resolver, 8>>;

pub type pointer_traits_c7bc = pointer_traits<*mut __shared_ptr_emplace<bool, 1>>;

#[cfg(feature = "samples")]
pub type pointer_traits_4e5c = pointer_traits<*mut __shared_ptr_emplace<DefaultPlatform, 16>>;

#[cfg(feature = "tests")]
pub type pointer_traits_ae17 = pointer_traits<*mut __shared_ptr_emplace<TestPlatform, 24>>;

#[cfg(feature = "v8")]
pub type pointer_traits_35c8 = pointer_traits<*mut __shared_ptr_emplace<RelativeDateTimeFormatter, 88>>;

#[cfg(feature = "v8")]
pub type pointer_traits_f42f = pointer_traits<*mut __shared_ptr_emplace<LocalizedNumberFormatter, 312>>;

#[cfg(feature = "redline")]
pub type pointer_traits_a5e7 = pointer_traits<*mut __shared_ptr_emplace<RarityState, 288>>;

pub type pointer_traits_384a = pointer_traits<*mut __shared_ptr_emplace<string, 24>>;

#[cfg(feature = "unittests")]
pub type pointer_traits_0335 = pointer_traits<*mut __shared_ptr_emplace<tuple_bool_bool, 2>>;

#[cfg(feature = "unittests")]
pub type pointer_traits_0b74 = pointer_traits<*mut __shared_ptr_emplace<tuple_i32_TestCaseData, 32>>;

#[cfg(feature = "unittests")]
pub type pointer_traits_f890 = pointer_traits<*mut __shared_ptr_emplace<tuple_d5eb, 3>>;

#[cfg(feature = "unittests")]
pub type pointer_traits_8180 = pointer_traits<*mut __shared_ptr_emplace<tuple_ce01, 3>>;

#[cfg(feature = "unittests")]
pub type pointer_traits_85dd = pointer_traits<*mut __shared_ptr_emplace<tuple_016c, 2>>;

#[cfg(feature = "unittests")]
pub type pointer_traits_73e9 = pointer_traits<*mut __shared_ptr_emplace<tuple_ParameterType_i32, 8>>;

#[cfg(feature = "unittests")]
pub type pointer_traits_5e57 = pointer_traits<*mut __shared_ptr_emplace<tuple_ValueType_bool_SharedFlag, 8>>;

#[cfg(feature = "unittests")]
pub type pointer_traits_f53a = pointer_traits<*mut __shared_ptr_emplace<tuple_ValueType_SharedFlag, 8>>;

pub type pointer_traits_2fee = pointer_traits<*mut __shared_ptr_emplace<vector_JsType, 24>>;

#[cfg(feature = "v8")]
pub type pointer_traits_7eba = pointer_traits<*mut __shared_ptr_emplace<__Cr_vector_Chunk_9d677, 24>>;

#[cfg(feature = "v8")]
pub type pointer_traits_cf59 = pointer_traits<*mut __shared_ptr_emplace<__Cr_vector_Chunk_a85c2, 24>>;

#[cfg(feature = "v8")]
pub type pointer_traits_99f3 = pointer_traits<*mut __shared_ptr_emplace<__Cr_vector_Chunk_72ce0, 24>>;

#[cfg(feature = "v8")]
pub type pointer_traits_453d = pointer_traits<*mut __shared_ptr_emplace<__Cr_vector_Chunk_c13ac, 24>>;

#[cfg(feature = "unittests")]
pub type pointer_traits_5094 = pointer_traits<*mut __shared_ptr_emplace<testing_OnceAction_fn_b5201, 32>>;

#[cfg(feature = "unittests")]
pub type pointer_traits_aec8 = pointer_traits<*mut __shared_ptr_emplace<testing_OnceAction_fn_a9deb, 32>>;

#[cfg(feature = "unittests")]
pub type pointer_traits_14c2 =
    pointer_traits<*mut __shared_ptr_emplace<OnceAction_fn_IgnoreIncomingArguments_OnceImpl_Reduction, 16>>;

pub type pointer_traits_a3fd = pointer_traits<*mut __shared_ptr_emplace<usize, 8>>;

#[cfg(feature = "shell")]
pub type pointer_traits_8055 = pointer_traits<*mut __shared_ptr_emplace<ModuleEmbedderData, 176>>;

#[cfg(feature = "shell")]
pub type pointer_traits_ac65 = pointer_traits<*mut __shared_ptr_emplace<AsyncHooksWrap, 48>>;

#[cfg(feature = "shell")]
pub type pointer_traits_b316 = pointer_traits<*mut __shared_ptr_emplace<DelayedTasksPlatform_DelayedTaskRunner, 32>>;

#[cfg(feature = "v8")]
pub type pointer_traits_5e18 = pointer_traits<*mut __shared_ptr_emplace<WasmModuleCompilation_Impl_Resolver, 40>>;

#[cfg(feature = "v8")]
pub type pointer_traits_7085 = pointer_traits<*mut __shared_ptr_emplace<WasmStreaming, 8>>;

#[cfg(feature = "shell")]
pub type pointer_traits_a391 = pointer_traits<*mut __shared_ptr_emplace<Worker, 208>>;

#[cfg(feature = "v8")]
pub type pointer_traits_b769 = pointer_traits<*mut __shared_ptr_emplace<AsyncCompilationResolver, 40>>;

#[cfg(feature = "v8")]
pub type pointer_traits_1d2c = pointer_traits<*mut __shared_ptr_emplace<AsyncInstantiateCompileResultResolver, 48>>;

#[cfg(feature = "v8")]
pub type pointer_traits_f077 = pointer_traits<*mut __shared_ptr_emplace<CodeCacheForTesting, 48>>;

#[cfg(feature = "v8")]
pub type pointer_traits_e37e = pointer_traits<*mut __shared_ptr_emplace<CppgcPlatformAdapter, 40>>;

#[cfg(feature = "v8")]
pub type pointer_traits_efa7 = pointer_traits<*mut __shared_ptr_emplace<DefaultInSandboxAllocator, 40>>;

#[cfg(feature = "unittests")]
pub type pointer_traits_992a = pointer_traits<*mut __shared_ptr_emplace<DeleteNative, 1>>;

#[cfg(feature = "unittests")]
pub type pointer_traits_1d07 = pointer_traits<*mut __shared_ptr_emplace<MockPlatform_MockForegroundTaskRunner, 16>>;

#[cfg(feature = "unittests")]
pub type pointer_traits_5d96 = pointer_traits<*mut __shared_ptr_emplace<MockTaskRunner, 24>>;

#[cfg(feature = "v8")]
pub type pointer_traits_fa35 = pointer_traits<*mut __shared_ptr_emplace<Counters, 8944>>;

#[cfg(feature = "unittests")]
pub type pointer_traits_1069 = pointer_traits<*mut __shared_ptr_emplace<DeleteCounter, 8>>;

#[cfg(feature = "testing")]
pub type pointer_traits_af34 = pointer_traits<*mut __shared_ptr_emplace<FrontendChannelImpl, 48>>;

#[cfg(feature = "v8")]
pub type pointer_traits_6a5e = pointer_traits<*mut __shared_ptr_emplace<FutexManagedObjectWaitList, 16>>;

#[cfg(feature = "v8")]
pub type pointer_traits_6052 = pointer_traits<*mut __shared_ptr_emplace<IcuBreakIteratorWithText, 16>>;

#[cfg(feature = "v8")]
pub type pointer_traits_a307 = pointer_traits<*mut __shared_ptr_emplace<OperationsBarrier, 32>>;

#[cfg(feature = "v8")]
pub type pointer_traits_3f71 = pointer_traits<*mut __shared_ptr_emplace<WasmDispatchTableData, 40>>;

#[cfg(feature = "unittests")]
pub type pointer_traits_9ede = pointer_traits<*mut __shared_ptr_emplace<WithSharedManagedTag, 4>>;

#[cfg(feature = "v8")]
pub type pointer_traits_f358 = pointer_traits<*mut __shared_ptr_emplace<OsrHelper, 16>>;

#[cfg(feature = "unittests")]
pub type pointer_traits_297b = pointer_traits<
    *mut __shared_ptr_emplace<crate::test_::unittests::heap::memory_reducer_unittest::MockTaskRunner, 24>,
>;

#[cfg(feature = "v8")]
pub type pointer_traits_f78f = pointer_traits<*mut __shared_ptr_emplace<Recorder, 104>>;

#[cfg(feature = "torque_base")]
pub type pointer_traits_67ed = pointer_traits<*mut __shared_ptr_emplace<LocationReference, 528>>;

#[cfg(feature = "unittests")]
pub type pointer_traits_94c2 = pointer_traits<*mut __shared_ptr_emplace<CompileResolver, 40>>;

#[cfg(feature = "unittests")]
pub type pointer_traits_1ddb = pointer_traits<*mut __shared_ptr_emplace<MockPlatform_MockTaskRunner, 136>>;

#[cfg(feature = "unittests")]
pub type pointer_traits_793c = pointer_traits<
    *mut __shared_ptr_emplace<crate::test_::unittests::wasm::wasm_metrics_unittest::MockPlatform_MockTaskRunner, 64>,
>;

#[cfg(feature = "v8")]
pub type pointer_traits_edf9 = pointer_traits<*mut __shared_ptr_emplace<NativeModuleWireBytesStorage, 24>>;

#[cfg(feature = "unittests")]
pub type pointer_traits_b9dc = pointer_traits<*mut __shared_ptr_emplace<TestResolver, 32>>;

#[cfg(feature = "unittests")]
pub type pointer_traits_13ef = pointer_traits<
    *mut __shared_ptr_emplace<crate::test_::unittests::wasm::streaming_compilation_unittest::TestResolver, 40>,
>;

#[cfg(feature = "unittests")]
pub type pointer_traits_649c = pointer_traits<*mut __shared_ptr_emplace<EmptyResolver, 8>>;

#[cfg(feature = "unittests")]
pub type pointer_traits_46ba = pointer_traits<
    *mut __shared_ptr_emplace<crate::test_::unittests::wasm::wasm_metrics_unittest::MetricsRecorder, 80>,
>;

#[cfg(feature = "v8")]
pub type pointer_traits_2a64 = pointer_traits<*mut __shared_ptr_emplace<StreamingDecoder_SectionBuffer, 40>>;

#[cfg(feature = "unittests")]
pub type pointer_traits_35ad = pointer_traits<*mut __shared_ptr_emplace<WasmCompileHelper_TestResolver, 16>>;

#[cfg(feature = "v8")]
pub type pointer_traits_2708 = pointer_traits<*mut __shared_ptr_emplace<WasmModule, 824>>;

#[cfg(feature = "v8")]
pub type pointer_traits_39b2 = pointer_traits<*mut __shared_ptr_emplace<WasmModuleCoverageData, 24>>;

#[cfg(feature = "v8")]
pub type pointer_traits_cfb2 = pointer_traits<*mut __shared_ptr_emplace<WasmWrapperHandle, 16>>;

#[cfg(feature = "fuzzers")]
pub type pointer_traits_f2e3 = pointer_traits<*mut __shared_ptr_emplace<AsyncFuzzerResolver, 32>>;

#[cfg(feature = "fuzzers")]
pub type pointer_traits_45c8 =
    pointer_traits<*mut __shared_ptr_emplace<crate::test_::fuzzer::wasm::streaming::TestResolver, 64>>;

#[cfg(feature = "v8")]
pub type __Cr_pointer_traits_6895_16895 = pointer_traits<*mut __shared_ptr_emplace<DefaultForegroundTaskRunner, 184>>;

#[cfg(feature = "v8")]
pub type pointer_traits_92ee = pointer_traits<*mut __shared_ptr_emplace<DefaultJobState, 104>>;

#[cfg(feature = "v8")]
pub type pointer_traits_6e95 = pointer_traits<*mut __shared_ptr_emplace<DefaultWorkerThreadsTaskRunner, 216>>;

#[cfg(feature = "v8")]
pub type pointer_traits_7a9f = pointer_traits<*mut __shared_ptr_emplace<InjectedScript, 208>>;

#[cfg(feature = "v8")]
pub type pointer_traits_30de = pointer_traits<*mut __shared_ptr_emplace<StackFrame, 88>>;

#[cfg(feature = "v8")]
pub type pointer_traits_9763 = pointer_traits<*mut __shared_ptr_emplace<V8DebuggerBarrier, 16>>;

#[cfg(feature = "v8")]
pub type pointer_traits_043f = pointer_traits<*mut __shared_ptr_emplace<V8HeapProfilerAgentImpl_AsyncCallbacks, 64>>;

#[cfg(feature = "testing")]
pub type pointer_traits_c78a = pointer_traits<*mut __shared_ptr_emplace<FuncData, 48>>;

#[cfg(feature = "testing")]
pub type pointer_traits_3537 = pointer_traits<*mut __shared_ptr_emplace<ManagedData, 16>>;

pub type pointer_traits___tree_node_u16_void_ptr_ptr = pointer_traits<*mut __Cr___tree_node_51565<u16, u16>>;

#[cfg(feature = "unittests")]
pub type pointer_traits_e920 =
    pointer_traits<*mut __Cr___tree_node_c55ed<*const CopyAssignable, *const CopyAssignable>>;

#[cfg(feature = "v8")]
pub type pointer_traits_d724 = pointer_traits<*mut __Cr___tree_node_c55ed<*const MemoryChunk, *const MemoryChunk>>;

#[cfg(feature = "unittests")]
pub type pointer_traits_c0ca =
    pointer_traits<*mut __Cr___tree_node_c55ed<*const MoveAssignable, *const MoveAssignable>>;

#[cfg(feature = "unittests")]
pub type pointer_traits_ed45 = pointer_traits<*mut __Cr___tree_node_c55ed<*const NotAssignable, *const NotAssignable>>;

#[cfg(feature = "v8")]
pub type pointer_traits_62cf = pointer_traits<
    *mut __Cr___tree_node_c55ed<
        *const SourceTextModuleDescriptor_AstModuleRequest,
        *const SourceTextModuleDescriptor_AstModuleRequest,
    >,
>;

#[cfg(feature = "v8")]
pub type pointer_traits_0941 = pointer_traits<*mut __Cr___tree_node_c55ed<*const Block, *const Block>>;

#[cfg(feature = "torque_base")]
pub type pointer_traits_b7fa = pointer_traits<*mut __Cr___tree_node_c55ed<*const Item, *const Item>>;

#[cfg(feature = "torque_base")]
pub type pointer_traits_adae = pointer_traits<*mut __Cr___tree_node_c55ed<*const Type, *const Type>>;

#[cfg(feature = "unittests")]
pub type pointer_traits_eb97 = pointer_traits<*mut __Cr___tree_node_c55ed<*mut BasePage, *mut BasePage>>;

#[cfg(feature = "v8")]
pub type pointer_traits_8395 =
    pointer_traits<*mut __Cr___tree_node_c55ed<*mut HeapObjectHeader, *mut HeapObjectHeader>>;

#[cfg(feature = "v8")]
pub type pointer_traits_9a39 =
    pointer_traits<*mut __Cr___tree_node_c55ed<MarkingWorklists_WeakCallbackItem, MarkingWorklists_WeakCallbackItem>>;

pub type pointer_traits___tree_node_f64_void_ptr_ptr = pointer_traits<*mut __Cr___tree_node_c55ed<f64, f64>>;

pub type pointer_traits___tree_node_f32_void_ptr_ptr = pointer_traits<*mut __Cr___tree_node_51565<f32, f32>>;

pub type pointer_traits___tree_node_i32_void_ptr_ptr = pointer_traits<*mut __Cr___tree_node_51565<i32, i32>>;

pub type pointer_traits___tree_node_i64_void_ptr_ptr = pointer_traits<*mut __Cr___tree_node_c55ed<i64, i64>>;

pub type pointer_traits___tree_node_isize_void_ptr_ptr = pointer_traits<*mut __Cr___tree_node_c55ed<isize, isize>>;

#[cfg(feature = "unittests")]
pub type pointer_traits_b2ba = pointer_traits<*mut __Cr___tree_node_51565<RuneRange, RuneRange>>;

pub type pointer_traits___tree_node_i16_void_ptr_ptr = pointer_traits<*mut __Cr___tree_node_51565<i16, i16>>;

pub type pointer_traits___tree_node_i8_void_ptr_ptr = pointer_traits<*mut __Cr___tree_node_51565<i8, i8>>;

#[cfg(feature = "benchmarks")]
pub type pointer_traits_d3d1 = pointer_traits<*mut __Cr___tree_node_c55ed<__value_type_d5ee, pair_6126>>;

#[cfg(feature = "torque_base")]
pub type pointer_traits_a55b =
    pointer_traits<*mut __Cr___tree_node_c55ed<__value_type_fn_Symbol, pair_const_fn_Symbol>>;

#[cfg(feature = "v8")]
pub type pointer_traits_49f1 = pointer_traits<*mut __Cr___tree_node_c55ed<__value_type_9c3c, pair_e2bc>>;

#[cfg(feature = "testing")]
pub type pointer_traits_6b82 = pointer_traits<*mut __Cr___tree_node_c55ed<__value_type_i32_fd3b, pair_const_i32_deb7>>;

#[cfg(feature = "unittests")]
pub type pointer_traits_fdd8 =
    pointer_traits<*mut __Cr___tree_node_51565<__value_type_i32_MoveOnlyType_i32, pair_const_i32_MoveOnlyType_i32>>;

#[cfg(feature = "v8")]
pub type pointer_traits_9576 =
    pointer_traits<*mut __Cr___tree_node_c55ed<__value_type_i32_Handle_Script, pair_const_i32_Handle_Script>>;

#[cfg(feature = "v8")]
pub type pointer_traits_f1ce = pointer_traits<*mut __Cr___tree_node_c55ed<__value_type_i32_216e, pair_const_i32_cecd>>;

#[cfg(feature = "v8")]
pub type pointer_traits_7f42 =
    pointer_traits<*mut __Cr___tree_node_c55ed<__value_type_pair_i32_String16_f64, pair_const_pair_i32_String16_f64>>;

#[cfg(feature = "v8")]
pub type pointer_traits_e107 =
    pointer_traits<*mut __Cr___tree_node_c55ed<__value_type_pair_i32_String16_i32, pair_const_pair_i32_String16_i32>>;

pub type pointer_traits_9b7d =
    pointer_traits<*mut __Cr___tree_node_c55ed<__value_type_pair_isize_isize_i32, pair_const_pair_isize_isize_i32>>;

#[cfg(feature = "shell")]
pub type pointer_traits_a776 = pointer_traits<*mut __Cr___tree_node_c55ed<__value_type_73d7, pair_9589>>;

#[cfg(feature = "shell")]
pub type pointer_traits_7862 = pointer_traits<*mut __Cr___tree_node_c55ed<__value_type_0e08, pair_4c43>>;

#[cfg(feature = "shell")]
pub type pointer_traits_e04e = pointer_traits<*mut __Cr___tree_node_c55ed<__value_type_4569, pair_f574>>;

pub type pointer_traits_fe5d =
    pointer_traits<*mut __Cr___tree_node_c55ed<__value_type_pair_usize_usize_bool, pair_const_pair_usize_usize_bool>>;

pub type pointer_traits_b7c1 =
    pointer_traits<*mut __Cr___tree_node_c55ed<__value_type_pair_usize_usize_u32, pair_const_pair_usize_usize_u32>>;

#[cfg(feature = "v8")]
pub type pointer_traits_2d7d = pointer_traits<*mut __Cr___tree_node_c55ed<__value_type_a3a9, pair_265f>>;

#[cfg(feature = "v8")]
pub type pointer_traits_b347 =
    pointer_traits<*mut __Cr___tree_node_c55ed<__value_type_pair_Node_ptr_usize_NodeWithType, pair_a2f2>>;

#[cfg(feature = "v8")]
pub type pointer_traits_4f9e = pointer_traits<*mut __Cr___tree_node_c55ed<__value_type_5775, pair_fa6c>>;

#[cfg(feature = "shell")]
pub type pointer_traits_b8f1 = pointer_traits<*mut __Cr___tree_node_c55ed<__value_type_1711, pair_ef31>>;

#[cfg(feature = "redline")]
pub type pointer_traits_2a4d = pointer_traits<
    *mut __Cr___tree_node_c55ed<__Cr___value_type_string_Entry_b9584, __Cr_pair_const_string_Entry_2a43b>,
>;

#[cfg(feature = "redline")]
pub type pointer_traits_f5e3 = pointer_traits<
    *mut __Cr___tree_node_c55ed<__Cr___value_type_string_Entry_94c25, __Cr_pair_const_string_Entry_cdd78>,
>;

#[cfg(feature = "redline")]
pub type pointer_traits_a7cf = pointer_traits<
    *mut __Cr___tree_node_c55ed<__Cr___value_type_string_Entry_88e92, __Cr_pair_const_string_Entry_90ce0>,
>;

pub type pointer_traits_3a87 = pointer_traits<
    *mut __Cr___tree_node_c55ed<__value_type_string_pair_usize_usize, pair_const_string_pair_usize_usize>,
>;

#[cfg(feature = "torque_base")]
pub type pointer_traits_1e13 =
    pointer_traits<*mut __Cr___tree_node_c55ed<__value_type_string_5731, pair_const_string_ab2a>>;

#[cfg(feature = "unittests")]
pub type pointer_traits_4222 =
    pointer_traits<*mut __Cr___tree_node_c55ed<__value_type_string_Global_Module, pair_const_string_Global_Module>>;

pub type pointer_traits_c034 =
    pointer_traits<*mut __Cr___tree_node_c55ed<__value_type_string_view_i32, pair_const_string_view_i32>>;

#[cfg(feature = "testing")]
pub type pointer_traits_c0bc = pointer_traits<
    *mut __Cr___tree_node_c55ed<__value_type_vector_u16_Global_Module, pair_const_vector_u16_Global_Module>,
>;

#[cfg(feature = "v8")]
pub type pointer_traits_5202 =
    pointer_traits<*mut __Cr___tree_node_c55ed<__value_type_u32_Vector_InliningTree_ptr, pair_const_u32_e47d>>;

#[cfg(feature = "v8")]
pub type pointer_traits_7d8c = pointer_traits<*mut __Cr___tree_node_c55ed<__value_type_u32_f1ab, pair_const_u32_4915>>;

#[cfg(feature = "v8")]
pub type __Cr_pointer_traits_e6a3_fe6a3 =
    pointer_traits<*mut __Cr___tree_node_c55ed<__value_type_u32_NameMap, pair_const_u32_NameMap>>;

#[cfg(feature = "v8")]
pub type pointer_traits_a8d1 =
    pointer_traits<*mut __Cr___tree_node_c55ed<__value_type_usize_f017, pair_const_usize_0dee>>;

#[cfg(feature = "unittests")]
pub type pointer_traits_6c50 = pointer_traits<
    *mut __Cr___tree_node_c55ed<__value_type_usize_MoveOnlyType_usize, pair_const_usize_MoveOnlyType_usize>,
>;

#[cfg(feature = "v8")]
pub type pointer_traits_bcd6 =
    pointer_traits<*mut __Cr___tree_node_c55ed<__value_type_Isolate_ptr_b0c6, pair_Isolate_ptr_3e0a>>;

#[cfg(feature = "v8")]
pub type pointer_traits_bd24 = pointer_traits<
    *mut __Cr___tree_node_c55ed<__value_type_Vector_const_u32_Tree_ptr, pair_const_Vector_const_u32_Tree_ptr>,
>;

#[cfg(feature = "v8")]
pub type pointer_traits_869c = pointer_traits<
    *mut __Cr___tree_node_c55ed<__value_type_MapRef_ZoneVector_MapRef, pair_const_MapRef_ZoneVector_MapRef>,
>;

#[cfg(feature = "v8")]
pub type __Cr_pointer_traits_6895_46895 = pointer_traits<
    *mut __Cr___tree_node_c55ed<__value_type_Node_ptr_ZoneCompactSet_MapRef, pair_Node_ptr_ZoneCompactSet_MapRef>,
>;

#[cfg(feature = "v8")]
pub type pointer_traits_da47 =
    pointer_traits<*mut __Cr___tree_node_c55ed<__value_type_Node_ptr_ZoneVector_Node_ptr, pair_const_Node_ptr_e8ba>>;

#[cfg(feature = "v8")]
pub type pointer_traits_522b =
    pointer_traits<*mut __Cr___tree_node_c55ed<__value_type_Node_ptr_1ca8, pair_Node_ptr_b17a>>;

#[cfg(feature = "v8")]
pub type pointer_traits_e2ef =
    pointer_traits<*mut __Cr___tree_node_c55ed<__value_type_Node_ptr_ebf7, pair_Node_ptr_d203>>;

#[cfg(feature = "v8")]
pub type pointer_traits_f8f2 =
    pointer_traits<*mut __Cr___tree_node_c55ed<__value_type_Capture_ptr_ZoneList_i32_ptr, pair_6a94>>;

#[cfg(feature = "torque_base")]
pub type __Cr_pointer_traits_4ce1_24ce1 =
    pointer_traits<*mut __Cr___tree_node_c55ed<__value_type_SourceId_e699, pair_const_SourceId_4ea1>>;

#[cfg(feature = "unittests")]
pub type pointer_traits_660c =
    pointer_traits<*mut __Cr___tree_node_51565<__value_type_ShuffleKey_const_array_i8_16, pair_const_ShuffleKey_6bb4>>;

pub type pointer_traits___tree_node_string_void_ptr_ptr = pointer_traits<*mut __Cr___tree_node_c55ed<string, string>>;

#[cfg(feature = "v8")]
pub type pointer_traits_7918 =
    pointer_traits<*mut __Cr___tree_node_c55ed<tuple_ValueNode_ptr_i32, tuple_ValueNode_ptr_i32>>;

#[cfg(feature = "testing")]
pub type pointer_traits_2ee1 = pointer_traits<*mut __Cr___tree_node_c55ed<Expectation, Expectation>>;

#[cfg(feature = "testing")]
pub type pointer_traits_f2e4 =
    pointer_traits<*mut __Cr___tree_node_c55ed<*mut UntypedFunctionMockerBase, *mut UntypedFunctionMockerBase>>;

pub type pointer_traits___tree_node_u8_void_ptr_ptr = pointer_traits<*mut __Cr___tree_node_51565<u8, u8>>;

pub type pointer_traits___tree_node_u32_void_ptr_ptr = pointer_traits<*mut __Cr___tree_node_51565<u32, u32>>;

pub type pointer_traits___tree_node_u64_void_ptr_ptr = pointer_traits<*mut __Cr___tree_node_c55ed<u64, u64>>;

pub type pointer_traits___tree_node_usize_void_ptr_ptr = pointer_traits<*mut __Cr___tree_node_c55ed<usize, usize>>;

pub type pointer_traits_42b8 = pointer_traits<*mut __Cr___tree_node_c55ed<AddressRegion, AddressRegion>>;

pub type pointer_traits_8990 =
    pointer_traits<*mut __Cr___tree_node_c55ed<*mut RegionAllocator_Region, *mut RegionAllocator_Region>>;

#[cfg(feature = "unittests")]
pub type pointer_traits_9a18 = pointer_traits<*mut __Cr___tree_node_c55ed<*mut NormalPage, *mut NormalPage>>;

#[cfg(feature = "unittests")]
pub type pointer_traits_f582 = pointer_traits<*mut __Cr___tree_node_c55ed<PositionTableEntry, PositionTableEntry>>;

#[cfg(feature = "unittests")]
pub type pointer_traits_591f = pointer_traits<*mut __Cr___tree_node_c55ed<Tagged_Smi, Tagged_Smi>>;

#[cfg(feature = "v8")]
pub type pointer_traits_38ee = pointer_traits<
    *mut __Cr___tree_node_c55ed<*mut crate::src::ast::variables::Variable, *mut crate::src::ast::variables::Variable>,
>;

#[cfg(feature = "v8")]
pub type pointer_traits_3a61 =
    pointer_traits<*mut __Cr___tree_node_c55ed<*mut CodeAssemblerVariable_Impl, *mut CodeAssemblerVariable_Impl>>;

#[cfg(feature = "v8")]
pub type pointer_traits_a789 = pointer_traits<*mut __Cr___tree_node_c55ed<InstructionOperand, InstructionOperand>>;

#[cfg(feature = "v8")]
pub type pointer_traits_3932 =
    pointer_traits<*mut __Cr___tree_node_c55ed<JSInliningHeuristic_Candidate, JSInliningHeuristic_Candidate>>;

#[cfg(feature = "v8")]
pub type pointer_traits_57f8 = pointer_traits<*mut __Cr___tree_node_c55ed<*mut LiveRange, *mut LiveRange>>;

#[cfg(feature = "v8")]
pub type pointer_traits_fb41 = pointer_traits<*mut __Cr___tree_node_c55ed<*mut Node, *mut Node>>;

#[cfg(feature = "v8")]
pub type pointer_traits_8b9e = pointer_traits<*mut __Cr___tree_node_51565<RpoNumber, RpoNumber>>;

#[cfg(feature = "v8")]
pub type pointer_traits___tree_node_OpIndex_void_ptr_ptr =
    pointer_traits<*mut __Cr___tree_node_51565<OpIndex, OpIndex>>;

#[cfg(feature = "v8")]
pub type pointer_traits_3042 = pointer_traits<*mut __Cr___tree_node_c55ed<*mut BasicBlock, *mut BasicBlock>>;

#[cfg(feature = "v8")]
pub type pointer_traits_58da =
    pointer_traits<*mut __Cr___tree_node_c55ed<*mut InlinedAllocation, *mut InlinedAllocation>>;

#[cfg(feature = "v8")]
pub type pointer_traits_4e04 = pointer_traits<*mut __Cr___tree_node_c55ed<PropertyKey, PropertyKey>>;

#[cfg(feature = "v8")]
pub type pointer_traits_d6d9 = pointer_traits<*mut __Cr___tree_node_c55ed<*mut ValueNode, *mut ValueNode>>;

#[cfg(feature = "unittests")]
pub type pointer_traits_87b1 = pointer_traits<
    *mut __Cr___tree_node_c55ed<
        *mut crate::src::regexp::regexp_nodes::Node,
        *mut crate::src::regexp::regexp_nodes::Node,
    >,
>;

#[cfg(feature = "torque_base")]
pub type pointer_traits_5f65 = pointer_traits<*mut __Cr___tree_node_c55ed<CppInclude, CppInclude>>;

#[cfg(feature = "torque_base")]
pub type pointer_traits_666e = pointer_traits<*mut __Cr___tree_node_51565<SourceId, SourceId>>;

#[cfg(feature = "torque_base")]
pub type pointer_traits_bdc6 = pointer_traits<*mut __Cr___tree_node_51565<SourcePosition, SourcePosition>>;

#[cfg(feature = "v8")]
pub type pointer_traits_b9f2 = pointer_traits<*mut __Cr___tree_node_c55ed<String16, String16>>;

pub type pointer_traits_f2d2 = pointer_traits<*mut __Cr___tree_node_c55ed<*mut rt::c_void, *mut rt::c_void>>;

pub type pointer_traits_d245 = pointer_traits<*mut pair<f64, __Cr_unique_ptr_Task_abff1>>;

pub type pointer_traits_pair_const_f64_u32_ptr = pointer_traits<*mut pair<f64, u32>>;

#[cfg(feature = "v8")]
pub type pointer_traits_pair_const_i32_OsrScopeState_ptr =
    pointer_traits<*mut pair<i32, MaglevGraphBuilder_OsrPrewalk_OsrScopeState>>;

#[cfg(feature = "benchmarks")]
pub type pointer_traits_6d06 = pointer_traits<*mut pair<i32, BenchmarkReporter_PerFamilyRunReports>>;

#[cfg(feature = "v8")]
pub type pointer_traits_pair_const_i32_Segment_ptr = pointer_traits<*mut pair<i32, Stack_Segment>>;

pub type pointer_traits_pair_const_i32_i32_ptr = pointer_traits<*mut pair<i32, i32>>;

#[cfg(feature = "v8")]
pub type pointer_traits_b455 = pointer_traits<*mut pair<i32, map_i32_V8InspectorSessionImpl_ptr>>;

pub type pointer_traits_pair_const_i32_set_Builtin_ptr = pointer_traits<*mut pair<i32, set_i32>>;

pub type pointer_traits_pair_const_i32_string_ptr = pointer_traits<*mut pair<i32, string>>;

#[cfg(feature = "v8")]
pub type pointer_traits_c4eb = pointer_traits<*mut pair<i32, unique_ptr_b4f2>>;

#[cfg(feature = "v8")]
pub type pointer_traits_9704 = pointer_traits<*mut pair<i32, unique_ptr_V8ConsoleMessageStorage>>;

pub type pointer_traits_d24f = pointer_traits<*mut pair<i32, unordered_set_i32>>;

pub type pointer_traits_pair_const_i32_vector_i32_ptr = pointer_traits<*mut pair<i32, vector_i32>>;

#[cfg(feature = "testing")]
pub type pointer_traits_a603 = pointer_traits<*mut pair<i32, vector_Global_Context>>;

#[cfg(feature = "v8")]
pub type pointer_traits_47f4 = pointer_traits<*mut pair<i32, ProfileStackTrace>>;

#[cfg(feature = "v8")]
pub type pointer_traits_00ae = pointer_traits<*mut pair<i32, vector_Sampler_ptr>>;

pub type pointer_traits_pair_const_i32_u32_ptr = pointer_traits<*mut pair<i32, u32>>;

pub type pointer_traits_pair_const_i32_usize_ptr = pointer_traits<*mut pair<i32, usize>>;

#[cfg(feature = "v8")]
pub type pointer_traits_08e1 = pointer_traits<*mut pair<i32, SmallVector_i32_32>>;

#[cfg(feature = "v8")]
pub type pointer_traits_pair_const_i32_ScriptData_ptr = pointer_traits<*mut pair<i32, AllocationTracker_ScriptData>>;

#[cfg(feature = "v8")]
pub type pointer_traits_pair_const_i32_JumpInfo_ptr = pointer_traits<*mut pair<i32, JumpOptimizationInfo_JumpInfo>>;

#[cfg(feature = "unittests")]
pub type __Cr_pointer_traits_e6a3_3e6a3 = pointer_traits<*mut pair<i32, *mut MutablePage>>;

#[cfg(feature = "v8")]
pub type pointer_traits_5d69 = pointer_traits<*mut pair<i32, *mut ZoneMap_i32_BasicBlock_ptr>>;

#[cfg(feature = "v8")]
pub type pointer_traits_6bb0 = pointer_traits<*mut pair<i32, *mut crate::src::compiler::schedule::BasicBlock>>;

#[cfg(feature = "v8")]
pub type pointer_traits_0c45 = pointer_traits<*mut pair<i32, *mut BytecodeGraphBuilder_Environment>>;

#[cfg(feature = "v8")]
pub type pointer_traits_c978 = pointer_traits<*mut pair<i32, *mut InductionVariable>>;

#[cfg(feature = "v8")]
pub type pointer_traits_89f2 = pointer_traits<*mut pair<i32, *mut InstructionScheduler_ScheduleGraphNode>>;

#[cfg(feature = "v8")]
pub type pointer_traits_pair_const_i32_Node_ptr_ptr = pointer_traits<*mut pair<i32, *mut Node>>;

#[cfg(feature = "v8")]
pub type pointer_traits_276b = pointer_traits<*mut pair<i32, *mut RegisterAllocationData_PhiMapValue>>;

#[cfg(feature = "unittests")]
pub type pointer_traits_pair_const_i32_Block_ptr_ptr = pointer_traits<*mut pair<i32, *mut Block>>;

#[cfg(feature = "v8")]
pub type pointer_traits_e4ce = pointer_traits<*mut pair<i32, SnapshotTableKey_const_ValueNode_ptr_NoKeyData>>;

#[cfg(feature = "v8")]
pub type pointer_traits_801a = pointer_traits<*mut pair<i32, ContextScopeInfo>>;

#[cfg(feature = "v8")]
pub type pointer_traits_b801 = pointer_traits<*mut pair<i32, *mut Int32Constant>>;

#[cfg(feature = "v8")]
pub type pointer_traits_06f5 = pointer_traits<*mut pair<i32, *mut SmiConstant>>;

#[cfg(feature = "v8")]
pub type pointer_traits_1e1b = pointer_traits<*mut pair<i32, *mut TaggedIndexConstant>>;

#[cfg(feature = "v8")]
pub type pointer_traits_pair_const_i32_String16_ptr = pointer_traits<*mut pair<i32, String16>>;

#[cfg(feature = "v8")]
pub type pointer_traits_d39c = pointer_traits<*mut pair<i32, V8ConsoleMessageStorage_PerContextData>>;

#[cfg(feature = "v8")]
pub type pointer_traits_c583 = pointer_traits<*mut pair<i32, *mut V8InspectorSessionImpl>>;

#[cfg(feature = "v8")]
pub type pointer_traits_pair_const_i32_V8DebuggerId_ptr = pointer_traits<*mut pair<i32, V8DebuggerId>>;

#[cfg(feature = "v8")]
pub type pointer_traits_219c = pointer_traits<*mut pair<isize, unique_ptr_ProtocolPromiseHandler>>;

#[cfg(feature = "v8")]
pub type pointer_traits_pair_const_isize_Node_ptr_ptr = pointer_traits<*mut pair<isize, *mut Node>>;

#[cfg(feature = "v8")]
pub type pointer_traits_3424 = pointer_traits<*mut pair<isize, *mut IntPtrConstant>>;

#[cfg(feature = "benchmarks")]
pub type pointer_traits_bea7 = pointer_traits<*mut pair<string, ComputeStats_CounterStat>>;

#[cfg(feature = "benchmarks")]
pub type pointer_traits_pair_const_string_Counter_ptr = pointer_traits<*mut pair<string, Counter>>;

pub type pointer_traits_pair_const_string_bool_ptr = pointer_traits<*mut pair<string, bool>>;

#[cfg(feature = "torque_base")]
pub type pointer_traits_9534 = pointer_traits<*mut pair<string, *const JsonObject>>;

#[cfg(feature = "torque_base")]
pub type pointer_traits_60ef = pointer_traits<*mut pair<string, *const AggregateType>>;

#[cfg(feature = "torque_base")]
pub type pointer_traits_e354 = pointer_traits<*mut pair<string, *const ClassType>>;

pub type pointer_traits_pair_const_string_f64_ptr = pointer_traits<*mut pair<string, f64>>;

#[cfg(feature = "v8")]
pub type pointer_traits_36c6 = pointer_traits<*mut pair<string, MeasureUnit>>;

pub type pointer_traits_pair_const_string_i32_ptr = pointer_traits<*mut pair<string, i32>>;

#[cfg(feature = "redline")]
pub type pointer_traits_pair_const_string_Action_ptr = pointer_traits<*mut pair<string, Action>>;

pub type pointer_traits_17cc = pointer_traits<*mut pair<string, map_string_usize>>;

#[cfg(feature = "torque_base")]
pub type pointer_traits_b08f = pointer_traits<*mut pair<string, map_string_SourcePosition>>;

pub type pointer_traits_pair_const_string_string_ptr = pointer_traits<*mut pair<string, string>>;

#[cfg(feature = "v8")]
pub type pointer_traits_420f = pointer_traits<*mut pair<string, unique_ptr_Calendar>>;

#[cfg(feature = "v8")]
pub type pointer_traits_6d9a = pointer_traits<*mut pair<string, unique_ptr_DateTimePatternGenerator>>;

#[cfg(feature = "v8")]
pub type pointer_traits_cdf7 = pointer_traits<*mut pair<string, unique_ptr_SimpleDateFormat>>;

pub type pointer_traits_13d8 = pointer_traits<*mut pair<string, unique_ptr_vector_i32>>;

pub type pointer_traits_1d14 = pointer_traits<*mut pair<string, unique_ptr_SyncPointState>>;

#[cfg(feature = "unittests")]
pub type pointer_traits_be4b = pointer_traits<*mut pair<string, unique_ptr_Entry>>;

#[cfg(feature = "unittests")]
pub type pointer_traits_993d = pointer_traits<*mut pair<string, unique_ptr_GcHistogram>>;

#[cfg(feature = "torque_base")]
pub type pointer_traits_3084 = pointer_traits<*mut pair<string, vector_const_ExternMacro_ptr>>;

#[cfg(feature = "redline")]
pub type pointer_traits_pair_const_string_vector_Hit_ptr = pointer_traits<*mut pair<string, vector_Hit>>;

#[cfg(feature = "v8")]
pub type pointer_traits_2679 = pointer_traits<*mut pair<string, vector_Flag_ptr>>;

#[cfg(feature = "torque_base")]
pub type pointer_traits_03db = pointer_traits<*mut pair<string, vector_Declarable_ptr>>;

#[cfg(feature = "testing")]
pub type pointer_traits_24e4 = pointer_traits<*mut pair<string, *mut TestSuite>>;

#[cfg(feature = "testing")]
pub type __Cr_pointer_traits_b754_fb754 =
    pointer_traits<*mut pair<string, TypeParameterizedTestSuiteRegistry_TypeParameterizedTestSuiteInfo>>;

pub type pointer_traits_pair_const_string_usize_ptr = pointer_traits<*mut pair<string, usize>>;

#[cfg(feature = "unittests")]
pub type pointer_traits_f1da = pointer_traits<*mut pair<string, ModuleGraphTest_ExportSnapshot>>;

#[cfg(feature = "shell")]
pub type pointer_traits_5244 = pointer_traits<*mut pair<string, *mut crate::src::d8::d8::Counter>>;

pub type pointer_traits_pair_const_string_TimeTicks_ptr = pointer_traits<*mut pair<string, TimeTicks>>;

#[cfg(feature = "builtins")]
pub type pointer_traits_1cac = pointer_traits<*mut pair<string, ProfileDataFromFileInternal>>;

#[cfg(feature = "v8")]
pub type pointer_traits_6044 = pointer_traits<*mut pair<string, CompilationStatistics_OrderedStats>>;

#[cfg(feature = "v8")]
pub type pointer_traits_pair_const_string_PhaseStats_ptr =
    pointer_traits<*mut pair<string, CompilationStatistics_PhaseStats>>;

#[cfg(feature = "v8")]
pub type pointer_traits_d263 = pointer_traits<*mut pair<string, InstanceType>>;

#[cfg(feature = "unittests")]
pub type pointer_traits_e316 = pointer_traits<*mut pair<string, TestInstance_CapturedOperation>>;

#[cfg(feature = "unittests")]
pub type pointer_traits_pair_const_string_CachedKey_ptr = pointer_traits<*mut pair<string, CachedKey>>;

#[cfg(feature = "torque_base")]
pub type pointer_traits_4e57 = pointer_traits<*mut pair<string, *mut BitFieldStructDeclaration>>;

#[cfg(feature = "torque_base")]
pub type pointer_traits_pair_const_string_SourceId_ptr = pointer_traits<*mut pair<string, SourceId>>;

#[cfg(feature = "torque_base")]
pub type pointer_traits_3e43 = pointer_traits<*mut pair<string, SourcePosition>>;

#[cfg(feature = "torque_base")]
pub type pointer_traits_pair_const_string_Symbol_ptr = pointer_traits<*mut pair<string, Symbol>>;

#[cfg(feature = "torque_base")]
pub type pointer_traits_e27a = pointer_traits<*mut pair<string, VisitResult>>;

#[cfg(feature = "torque_base")]
pub type pointer_traits_pair_const_string_JsonValue_ptr = pointer_traits<*mut pair<string, JsonValue>>;

#[cfg(feature = "unittests")]
pub type pointer_traits_2cc1 = pointer_traits<*mut pair<string, CanonicalTypeIndex>>;

#[cfg(feature = "v8")]
pub type pointer_traits_a694 =
    pointer_traits<*mut pair<tuple_ValueNode_ptr_i32, *mut crate::src::maglev::maglev_ir::Node>>;

#[cfg(feature = "torque_base")]
pub type pointer_traits_f1a9 = pointer_traits<*mut pair<vector_const_Type_ptr, *const Type>>;

#[cfg(feature = "torque_base")]
pub type pointer_traits_201e = pointer_traits<*mut pair<vector_const_Type_ptr, *mut Callable>>;

pub type pointer_traits_pair_const_u32_bool_ptr = pointer_traits<*mut pair<u32, bool>>;

pub type pointer_traits_pair_const_u32_i32_ptr = pointer_traits<*mut pair<u32, i32>>;

#[cfg(feature = "mksnapshot")]
pub type pointer_traits_dec0 = pointer_traits<*mut pair<u32, list_RootIndex>>;

pub type pointer_traits_pair_const_u32_string_ptr = pointer_traits<*mut pair<u32, string>>;

pub type pointer_traits_5918 = pointer_traits<*mut pair<u32, vector_pair_u32_u8>>;

#[cfg(feature = "v8")]
pub type pointer_traits_c60e = pointer_traits<*mut pair<u32, vector_pair_u32_CallTargetVector>>;

pub type pointer_traits_pair_const_u32_vector_u32_ptr = pointer_traits<*mut pair<u32, vector_BigO>>;

pub type pointer_traits_pair_const_u32_vector_usize_ptr =
    pointer_traits<*mut pair<u32, vector_ElementOfImplCorpusType>>;

#[cfg(feature = "v8")]
pub type pointer_traits_0667 = pointer_traits<*mut pair<u32, vector_UniqueArray_i8>>;

pub type pointer_traits_pair_const_u32_u32_ptr = pointer_traits<*mut pair<u32, u32>>;

pub type pointer_traits_pair_const_u32_usize_ptr_ptr = pointer_traits<*mut pair<u32, *mut usize>>;

#[cfg(feature = "v8")]
pub type pointer_traits_dbc4 = pointer_traits<*mut pair<u32, Handle_FixedUInt16Array>>;

#[cfg(feature = "v8")]
pub type pointer_traits_4951 = pointer_traits<*mut pair<u32, *mut NodeObservation>>;

#[cfg(feature = "v8")]
pub type pointer_traits_pair_const_u32_State_ptr = pointer_traits<*mut pair<u32, VariableTracker_State>>;

#[cfg(feature = "v8")]
pub type pointer_traits_8c7c = pointer_traits<*mut pair<u32, *mut VirtualObject>>;

#[cfg(feature = "v8")]
pub type pointer_traits_8555 = pointer_traits<*mut pair<u32, *mut Uint32Constant>>;

#[cfg(feature = "v8")]
pub type pointer_traits_pair_const_u32_MovableLabel_ptr = pointer_traits<*mut pair<u32, MovableLabel>>;

#[cfg(feature = "unittests")]
pub type pointer_traits_pair_const_u32_BranchHintMap_ptr = pointer_traits<*mut pair<u32, BranchHintMap>>;

#[cfg(feature = "unittests")]
pub type pointer_traits_223c = pointer_traits<*mut pair<u32, CompilationPriority>>;

#[cfg(feature = "v8")]
pub type pointer_traits_7886 = pointer_traits<*mut pair<u32, FunctionTypeFeedback>>;

#[cfg(feature = "v8")]
pub type pointer_traits_pair_const_u32_WireBytesRef_ptr = pointer_traits<*mut pair<u32, WireBytesRef>>;

pub type pointer_traits_pair_const_usize_bool_ptr = pointer_traits<*mut pair<usize, bool>>;

pub type pointer_traits_651d = pointer_traits<*mut pair<usize, *const u8>>;

pub type pointer_traits_036e = pointer_traits<*mut pair<usize, *const u16>>;

pub type pointer_traits_pair_const_usize_i32_ptr = pointer_traits<*mut pair<usize, i32>>;

#[cfg(feature = "redline")]
pub type pointer_traits_5248 = pointer_traits<*mut pair<usize, Fuzzer_SignatureInfo>>;

pub type pointer_traits_pair_const_usize_string_ptr = pointer_traits<*mut pair<usize, string>>;

pub type pointer_traits_584f = pointer_traits<*mut pair<usize, unique_ptr_i8_array>>;

#[cfg(feature = "v8")]
pub type pointer_traits_6e43 = pointer_traits<*mut pair<usize, unique_ptr_AllocationNode>>;

#[cfg(feature = "v8")]
pub type pointer_traits_9bdd = pointer_traits<*mut pair<usize, unique_ptr_WasmCode>>;

pub type pointer_traits_08fd = pointer_traits<*mut pair<usize, vector_ElementOfImplCorpusType>>;

pub type pointer_traits_59e4 = pointer_traits<*mut pair<usize, u32>>;

pub type pointer_traits_pair_const_usize_usize_ptr = pointer_traits<*mut pair<usize, usize>>;

#[cfg(feature = "v8")]
pub type pointer_traits_pair_const_usize_RangeStack_ptr =
    pointer_traits<*mut pair<usize, AddressToTraceMap_RangeStack>>;

#[cfg(feature = "v8")]
pub type pointer_traits_42a9 = pointer_traits<*mut pair<usize, *mut Cancelable>>;

#[cfg(feature = "v8")]
pub type pointer_traits_d6c0 = pointer_traits<*mut pair<usize, InstructionStreamMap_CodeEntryMapInfo>>;

#[cfg(feature = "v8")]
pub type pointer_traits_547c = pointer_traits<*mut pair<usize, ThreadIsolation_JitAllocation>>;

#[cfg(feature = "v8")]
pub type pointer_traits_pair_const_usize_JitPage_ptr_ptr =
    pointer_traits<*mut pair<usize, *mut ThreadIsolation_JitPage>>;

pub type pointer_traits_7765 = pointer_traits<*mut pair<usize, WasmCodePointer>>;

#[cfg(feature = "v8")]
pub type pointer_traits_c651 = pointer_traits<*mut pair<usize, *mut Float64Constant>>;

#[cfg(feature = "v8")]
pub type pointer_traits_ae64 = pointer_traits<*mut pair<usize, *mut HeapConstant>>;

#[cfg(feature = "v8")]
pub type pointer_traits_aa3e = pointer_traits<*mut pair<usize, *mut HoleyFloat64Constant>>;

pub type pointer_traits_pair_const_usize_void_ptr_ptr = pointer_traits<*mut pair<usize, *mut rt::c_void>>;

#[cfg(feature = "v8")]
pub type pointer_traits_3f21 = pointer_traits<*mut pair<ThreadId, *mut Isolate_PerIsolateThreadData>>;

#[cfg(feature = "v8")]
pub type pointer_traits_7dc9 = pointer_traits<*mut pair<*const AstRawString, *const SourceTextModuleDescriptor_Entry>>;

#[cfg(feature = "v8")]
pub type pointer_traits_d94a = pointer_traits<*mut pair<*const AstRawString, *mut SourceTextModuleDescriptor_Entry>>;

#[cfg(feature = "v8")]
pub type pointer_traits_53da = pointer_traits<*mut pair<Builtin, unordered_map_i32_set_Builtin>>;

#[cfg(feature = "v8")]
pub type pointer_traits_fa3b = pointer_traits<*mut pair<Builtin, CallProbabilities>>;

#[cfg(feature = "v8")]
pub type pointer_traits_39fa = pointer_traits<*mut pair<Builtin, *mut Cluster>>;

#[cfg(feature = "v8")]
pub type pointer_traits_9e1c = pointer_traits<*mut pair<CodeEntryAndPosition, *mut ProfileNode>>;

#[cfg(feature = "v8")]
pub type pointer_traits_923f = pointer_traits<*mut pair<InstanceType, unordered_map_string_i32>>;

pub type pointer_traits_4f1c = pointer_traits<*mut pair<u8, i32>>;

#[cfg(feature = "unittests")]
pub type pointer_traits_96b0 = pointer_traits<*mut pair<MachineRepresentation, vector_AllocatedOperand>>;

#[cfg(feature = "unittests")]
pub type pointer_traits_f17e = pointer_traits<*mut pair<MachineRepresentation, vector_ConstantOperand>>;

#[cfg(feature = "v8")]
pub type pointer_traits_0143 = pointer_traits<*mut pair<RootIndex, *mut RootConstant>>;

#[cfg(feature = "v8")]
pub type pointer_traits_a3e1 = pointer_traits<*mut pair<Tagged_HeapObject, *const i8>>;

#[cfg(feature = "v8")]
pub type pointer_traits_f71e = pointer_traits<*mut pair<Tagged_HeapObject, V8HeapExplorer_NativeContextTagInfo>>;

#[cfg(feature = "v8")]
pub type pointer_traits_pair_const_Tagged_Smi_u32_ptr = pointer_traits<*mut pair<Tagged_Smi, u32>>;

#[cfg(feature = "v8")]
pub type pointer_traits_pair_const_MoveKey_usize_ptr = pointer_traits<*mut pair<MoveKey, usize>>;

#[cfg(feature = "v8")]
pub type pointer_traits_b36a = pointer_traits<*mut pair<HeapObjectRef, *mut HeapConstant>>;

#[cfg(feature = "v8")]
pub type pointer_traits_de2c = pointer_traits<*mut pair<HeapObjectRef, *mut TrustedConstant>>;

#[cfg(feature = "v8")]
pub type pointer_traits_33bd = pointer_traits<*mut pair<InstructionOperand, i32>>;

#[cfg(feature = "unittests")]
pub type pointer_traits_d092 = pointer_traits<*mut pair<InstructionOperand, u8>>;

#[cfg(feature = "v8")]
pub type pointer_traits_d5ab = pointer_traits<*mut pair<InstructionOperand, *mut Assessment>>;

#[cfg(feature = "v8")]
pub type pointer_traits_43ae = pointer_traits<*mut pair<PropertyAccessTarget, PropertyAccessInfo>>;

#[cfg(feature = "v8")]
pub type pointer_traits_2527 = pointer_traits<*mut pair<RpoNumber, *mut BlockAssessments>>;

#[cfg(feature = "v8")]
pub type pointer_traits_2110 = pointer_traits<*mut pair<RpoNumber, *mut RegisterAllocatorVerifier_DelayedAssessments>>;

#[cfg(feature = "unittests")]
pub type pointer_traits_pair_const_Key_Key_ptr = pointer_traits<*mut pair<InterpreterState_Key, InterpreterState_Key>>;

#[cfg(feature = "v8")]
pub type pointer_traits_f713 = pointer_traits<*mut pair<*const LoadOp, *const Simd128ReplaceLaneOp>>;

#[cfg(feature = "v8")]
pub type pointer_traits_pair_const_OpIndex_usize_ptr = pointer_traits<*mut pair<OpIndex, usize>>;

#[cfg(feature = "v8")]
pub type pointer_traits_fca2 = pointer_traits<*mut pair<OpIndex, SmallMap_map_OpIndex_OpIndex_4_equal_key>>;

#[cfg(feature = "v8")]
pub type pointer_traits_pair_const_OpIndex_OpIndex_ptr = pointer_traits<*mut pair<OpIndex, OpIndex>>;

#[cfg(feature = "v8")]
pub type pointer_traits_3a96 = pointer_traits<*mut pair<OpIndex, *mut PackNode>>;

#[cfg(feature = "v8")]
pub type pointer_traits_pair_const_OpIndex_BaseData_ptr = pointer_traits<*mut pair<OpIndex, BaseData>>;

#[cfg(feature = "v8")]
pub type pointer_traits_pair_const_OpIndex_ValueType_ptr = pointer_traits<*mut pair<OpIndex, ValueType>>;

#[cfg(feature = "v8")]
pub type pointer_traits_02be = pointer_traits<*mut pair<*const Simd128ReplaceLaneOp, OpIndex>>;

#[cfg(feature = "v8")]
pub type pointer_traits_8898 =
    pointer_traits<*mut pair<WasmMemoryAddress, turboshaft_SnapshotTableKey_OpIndex_KeyData_dc0a6>>;

#[cfg(feature = "v8")]
pub type pointer_traits_a106 = pointer_traits<*mut pair<*const BasicBlock, *const BasicBlock>>;

#[cfg(feature = "v8")]
pub type pointer_traits_513a = pointer_traits<*mut pair<*const BasicBlock, vector_const_NodeBase_ptr>>;

#[cfg(feature = "v8")]
pub type pointer_traits_1bb8 = pointer_traits<*mut pair<*const BasicBlock, vector_GeneratorSplitEdge>>;

#[cfg(feature = "v8")]
pub type pointer_traits_f85e = pointer_traits<*mut pair<*const BasicBlock, *mut Block>>;

#[cfg(feature = "v8")]
pub type pointer_traits_3951 = pointer_traits<*mut pair<*const DeoptFrame, i32>>;

#[cfg(feature = "v8")]
pub type pointer_traits_8f97 = pointer_traits<*mut pair<*const NodeBase, *const BasicBlock>>;

#[cfg(feature = "v8")]
pub type pointer_traits_00ca = pointer_traits<*mut pair<*const NodeBase, OpIndex>>;

#[cfg(feature = "v8")]
pub type pointer_traits_9604 = pointer_traits<*mut pair<*const crate::src::maglev::maglev_ir::VirtualObject, i32>>;

#[cfg(feature = "v8")]
pub type pointer_traits_b632 = pointer_traits<*mut pair<Bytecode, unique_ptr_BytecodeSequenceNode>>;

#[cfg(feature = "torque_base")]
pub type pointer_traits_d248 = pointer_traits<*mut pair<*const ClassType, *mut InstanceTypeTree>>;

#[cfg(feature = "torque_base")]
pub type pointer_traits_1109 = pointer_traits<*mut pair<*const Declarable, usize>>;

#[cfg(feature = "torque_base")]
pub type pointer_traits_d5df = pointer_traits<*mut pair<DefinitionLocation, string>>;

#[cfg(feature = "torque_base")]
pub type pointer_traits_bd81 = pointer_traits<*mut pair<*const Expression, *const Identifier>>;

#[cfg(feature = "torque_base")]
pub type pointer_traits_4cbd = pointer_traits<*mut pair<*const ExternMacro, string>>;

#[cfg(feature = "torque_base")]
pub type pointer_traits_pair_const_Field_ptr_usize_ptr = pointer_traits<*mut pair<*const Field, usize>>;

#[cfg(feature = "torque_base")]
pub type pointer_traits_dfa7 = pointer_traits<*mut pair<SourceId, set_SourceId>>;

#[cfg(feature = "torque_base")]
pub type pointer_traits_87c5 = pointer_traits<*mut pair<SourceId, vector_c912>>;

#[cfg(feature = "torque_base")]
pub type pointer_traits_e786 = pointer_traits<*mut pair<SourceId, vector_Declarable_ptr>>;

#[cfg(feature = "torque_base")]
pub type pointer_traits_c089 = pointer_traits<*mut pair<SourceId, GlobalContext_PerFileStreams>>;

#[cfg(feature = "torque_base")]
pub type pointer_traits_pair_const_Value_ptr_usize_ptr = pointer_traits<*mut pair<*const Value, usize>>;

#[cfg(feature = "v8")]
pub type pointer_traits_e26d = pointer_traits<*mut pair<NativeModuleCache_Key, optional_weak_ptr_NativeModule>>;

#[cfg(feature = "v8")]
pub type pointer_traits_62cd = pointer_traits<*mut pair<*const WasmCode, unique_ptr_DebugSideTable>>;

#[cfg(feature = "testing")]
pub type pointer_traits_0759 = pointer_traits<*mut pair<WasmOpcode, map_i32_u32>>;

#[cfg(feature = "testing")]
pub type pointer_traits_pair_const_WasmOpcode_Entry_ptr =
    pointer_traits<*mut pair<WasmOpcode, InstructionStatistics_Entry>>;

#[cfg(feature = "v8")]
pub type __Cr_pointer_traits_b754_ab754 = pointer_traits<*mut pair<String16, unique_ptr_Global_Script>>;

#[cfg(feature = "v8")]
pub type pointer_traits_3cc4 = pointer_traits<*mut pair<String16, unique_ptr_DisassemblyCollectorImpl>>;

#[cfg(feature = "v8")]
pub type pointer_traits_422f = pointer_traits<*mut pair<String16, unique_ptr_Value>>;

#[cfg(feature = "v8")]
pub type pointer_traits_f8ca = pointer_traits<*mut pair<String16, unordered_set_i32>>;

#[cfg(feature = "v8")]
pub type pointer_traits_b77b = pointer_traits<*mut pair<String16, vector_i32>>;

#[cfg(feature = "v8")]
pub type pointer_traits_fffc = pointer_traits<*mut pair<String16, vector_pair_i32_i32>>;

#[cfg(feature = "v8")]
pub type pointer_traits_2ef7 = pointer_traits<*mut pair<String16, V8DebuggerAgentImpl_BreakpointInfo>>;

#[cfg(feature = "v8")]
pub type pointer_traits_dd51 = pointer_traits<*mut pair<String16, *mut PropertyPreview>>;

pub type pointer_traits_0160 = pointer_traits<*mut pair<*mut *const rt::c_void, *mut u8>>;

pub type pointer_traits_d782 = pointer_traits<*mut pair<*const rt::c_void, *mut *const rt::c_void>>;

#[cfg(feature = "testing")]
pub type pointer_traits_9184 = pointer_traits<*mut pair<*const rt::c_void, MockObjectState>>;

pub type __Cr_pointer_traits_pair_const_void_ptr_usize_ptr_3be3e = pointer_traits<*mut pair<*const rt::c_void, usize>>;

pub type pointer_traits_3b44 = pointer_traits<*mut pair<__Cr_unique_ptr_Task_abff1, TimeTicks>>;

#[cfg(feature = "shell")]
pub type pointer_traits_7e71 = pointer_traits<*mut pair<*mut Isolate, pair_Global_Function_Global_Context>>;

#[cfg(feature = "v8")]
pub type pointer_traits_0531 = pointer_traits<*mut pair<*mut Isolate, WasmCompileControls>>;

#[cfg(feature = "v8")]
pub type pointer_traits_66c4 = pointer_traits<*mut pair<*mut crate::src::heap::base_page::BasePage, unique_ptr_4834>>;

#[cfg(feature = "v8")]
pub type pointer_traits_b336 =
    pointer_traits<*mut pair<*mut crate::src::execution::isolate::Isolate, unique_ptr_IsolateInfo>>;

#[cfg(feature = "v8")]
pub type pointer_traits_3eda =
    pointer_traits<*mut pair<*mut crate::src::execution::isolate::Isolate, *mut CpuProfiler>>;

#[cfg(feature = "v8")]
pub type pointer_traits_9042 =
    pointer_traits<*mut pair<*mut crate::src::execution::isolate::Isolate, FutexWaitList_HeadAndTail>>;

#[cfg(feature = "v8")]
pub type pointer_traits_34e1 =
    pointer_traits<*mut pair<*mut crate::src::execution::isolate::Isolate, *mut WasmGCForegroundTask>>;

#[cfg(feature = "v8")]
pub type pointer_traits_a7b0 =
    pointer_traits<*mut pair<*mut crate::src::execution::isolate::Isolate, DebugInfoImpl_PerIsolateDebugData>>;

#[cfg(feature = "v8")]
pub type pointer_traits_7fdc = pointer_traits<*mut pair<*mut Label, vector_i32>>;

#[cfg(feature = "v8")]
pub type pointer_traits_527a = pointer_traits<*mut pair<*mut MemoryChunk, vector_pair_usize_usize>>;

#[cfg(feature = "v8")]
pub type pointer_traits_a2d5 = pointer_traits<*mut pair<*mut MutablePage, isize>>;

#[cfg(feature = "v8")]
pub type pointer_traits_2f56 = pointer_traits<*mut pair<*mut MutablePage, unique_ptr_TypedSlots>>;

#[cfg(feature = "v8")]
pub type pointer_traits_pair_const_Scope_ptr_i32_ptr = pointer_traits<*mut pair<*mut Scope, i32>>;

#[cfg(feature = "v8")]
pub type pointer_traits_pair_const_Zone_ptr_usize_ptr = pointer_traits<*mut pair<*mut Zone, usize>>;

#[cfg(feature = "v8")]
pub type pointer_traits_cd20 = pointer_traits<*mut pair<*mut ZoneObject, *mut AstNodeSourceRanges>>;

#[cfg(feature = "v8")]
pub type pointer_traits_603b = pointer_traits<*mut pair<*mut crate::src::compiler::schedule::BasicBlock, *mut Node>>;

#[cfg(feature = "v8")]
pub type pointer_traits_6981 = pointer_traits<*mut pair<*mut CodeAssemblerVariable_Impl, __Cr_vector_Node_ptr_6063a>>;

#[cfg(feature = "v8")]
pub type pointer_traits_pair_const_Impl_ptr_Node_ptr_ptr =
    pointer_traits<*mut pair<*mut CodeAssemblerVariable_Impl, *mut Node>>;

#[cfg(feature = "v8")]
pub type pointer_traits_a52d = pointer_traits<*mut pair<*mut InstructionOperand, *mut UsePosition>>;

#[cfg(feature = "v8")]
pub type pointer_traits_pair_const_Node_ptr_bool_ptr = pointer_traits<*mut pair<*mut Node, bool>>;

#[cfg(feature = "v8")]
pub type pointer_traits_pair_const_Node_ptr_i32_ptr = pointer_traits<*mut pair<*mut Node, i32>>;

#[cfg(feature = "v8")]
pub type pointer_traits_a62d = pointer_traits<*mut pair<*mut Node, LoadElimination_FieldInfo>>;

#[cfg(feature = "v8")]
pub type pointer_traits_77be =
    pointer_traits<*mut pair<*mut TopLevelLiveRange, LinearScanAllocator_ComputeStateFromManyPredecessors_Vote>>;

#[cfg(feature = "v8")]
pub type pointer_traits_831a = pointer_traits<*mut pair<*mut TopLevelLiveRange, i32>>;

#[cfg(feature = "v8")]
pub type pointer_traits_2422 = pointer_traits<*mut pair<*mut TopLevelLiveRange, *mut AllocatedOperand>>;

#[cfg(feature = "v8")]
pub type pointer_traits_213d =
    pointer_traits<*mut pair<*mut InlinedAllocation, SmallZoneVector_InlinedAllocation_ptr_2>>;

#[cfg(feature = "v8")]
pub type pointer_traits_b268 =
    pointer_traits<*mut pair<*mut InlinedAllocation, *mut ZoneUnorderedSet_InlinedAllocation_ptr>>;

#[cfg(feature = "v8")]
pub type pointer_traits_a913 =
    pointer_traits<*mut pair<*mut ValueNode, BoundsCheckEliminationProcessor_BoundsCheckInfo>>;

#[cfg(feature = "v8")]
pub type pointer_traits_fc00 = pointer_traits<*mut pair<*mut ValueNode, LiveRangeAndNextUseProcessor_NodeUse>>;

#[cfg(feature = "v8")]
pub type pointer_traits_e307 = pointer_traits<*mut pair<*mut ValueNode, Range>>;

#[cfg(feature = "v8")]
pub type pointer_traits_a319 =
    pointer_traits<*mut pair<*mut ValueNode, *mut crate::src::maglev::maglev_ir::VirtualObject>>;

#[cfg(feature = "torque_base")]
pub type pointer_traits_d62c = pointer_traits<*mut pair<*mut InstanceTypeTree, unique_ptr_InstanceTypeTree>>;

#[cfg(feature = "torque_base")]
pub type pointer_traits_59fd = pointer_traits<*mut pair<*mut Callable, usize>>;

#[cfg(feature = "v8")]
pub type pointer_traits_616d = pointer_traits<*mut pair<*mut AsyncCompileJob, unique_ptr_AsyncCompileJob>>;

#[cfg(feature = "v8")]
pub type pointer_traits_795a = pointer_traits<*mut pair<*mut NativeModule, unique_ptr_NativeModuleInfo>>;

#[cfg(feature = "v8")]
pub type pointer_traits_ee9a = pointer_traits<*mut pair<*mut NativeModule, vector_WeakScriptHandle>>;

#[cfg(feature = "v8")]
pub type pointer_traits_4034 = pointer_traits<*mut pair<*mut NativeModule, vector_WasmCode_ptr>>;

#[cfg(feature = "v8")]
pub type pointer_traits_3abd = pointer_traits<*mut pair<*mut NativeModule, WasmEngine_IsolateInfo_CodeToLogPerModule>>;

#[cfg(feature = "v8")]
pub type pointer_traits_5e7c = pointer_traits<*mut pair<*mut V8DebuggerAgentImpl, i32>>;

#[cfg(feature = "v8")]
pub type pointer_traits_d6f0 = pointer_traits<*mut pair<*mut V8RuntimeAgentImpl, i32>>;

pub type __Cr_pointer_traits_pair_const_void_ptr_usize_ptr_f8a7a = pointer_traits<*mut pair<*mut rt::c_void, usize>>;

#[cfg(feature = "v8")]
pub type pointer_traits_0029 = pointer_traits<*mut pair<*mut rt::c_void, FutexWaitList_HeadAndTail>>;

pub type pointer_traits_pair_const_void_ptr_void_ptr_ptr = pointer_traits<*mut pair<*mut rt::c_void, *mut rt::c_void>>;

impl<_Ptr: Copy> pointer_traits<_Ptr> {
    #[inline]
    pub unsafe fn pointer_to(__r: _Ptr) -> _Ptr { __r }
}

#[inline]
pub unsafe fn __to_address<T: Copy>(__p: __wrap_iter<T>) -> T { __p.op_arrow() }

#[inline]
pub unsafe fn to_address<T: Copy>(__p: __wrap_iter<T>) -> T { __to_address::<T>(__p) }

/// This function ensures safe conversions between fancy pointers at compile-time, where we avoid casts from/to
/// `__void_pointer` by obtaining the underlying raw pointer from the fancy pointer using `std::to_address`,
/// then dereferencing it to retrieve the pointed-to object, and finally constructing the target fancy pointer
/// to that object using the `std::pointer_traits<>::pointer_to` function.
#[inline]
pub unsafe fn __Cr___static_fancy_pointer_cast_T_245_164bf<T: Copy, U: Copy>(__p: *mut T) -> *mut U {
    if !__p.is_null() { pointer_traits::<*mut U>::pointer_to(__p as *mut U) } else { std::ptr::null_mut::<U>() }
}

#[inline]
pub unsafe fn __Cr___static_fancy_pointer_cast_T_245_ec713<T: Copy>(__p: *mut T) -> *mut T {
    if !__p.is_null() { pointer_traits::<*mut T>::pointer_to(__p) } else { std::ptr::null_mut::<T>() }
}
