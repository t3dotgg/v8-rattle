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

use crate::include::v8_maybe::{AssignMove, Destroy, New, NewWithZone};
use crate::include::v8_platform::{IdleTask, Task};
use crate::lib::memory;
use crate::lib::absl::memory::memory::Construct;
use crate::lib::algorithm::{move_, move__2, move__3, move_backward, move_backward_ptr, move_ptr};
use crate::lib::array::array;
use crate::lib::iterator::{__wrap_iter, distance, move_iterator};
use crate::lib::list::{DeleteNode, __list_imp, list};
use crate::lib::memory::{
    UniquePtrArray_2, __allocate_at_least_mut, __allocate_at_least_mut_allocator, __allocate_at_least_mut_allocator_2,
    __allocation_result, __uninitialized_allocator_relocate, __uninitialized_allocator_relocate_allocator,
    __uninitialized_allocator_relocate_allocator_10, __uninitialized_allocator_relocate_allocator_2,
    __uninitialized_allocator_relocate_allocator_3, __uninitialized_allocator_relocate_allocator_6,
    __uninitialized_allocator_relocate_allocator_7, __uninitialized_allocator_relocate_allocator_8,
    __uninitialized_allocator_relocate_allocator_9, __uninitialized_allocator_relocate_list,
    __uninitialized_allocator_relocate_list_2, __uninitialized_allocator_relocate_pair, allocator, allocator_traits,
    default_delete, shared_ptr, unique_ptr, weak_ptr,
};
use crate::lib::span::span;
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::lib::tuple::{TupleArray, TupleListList, TupleTuple, tuple, tuple_13, tuple_1_3, tuple_1_4, tuple_2, tuple_4};
use crate::lib::type_traits::false_type;
use crate::lib::utility::{PairU8SpanU8, pair, swap_mut};
use crate::lib::vector::{ConstructAtEndWithSize, EmplaceBack, vector};
use crate::src::base::address_region::AddressRegion;
use crate::src::base::growing_circular_queue::{Allocate, Deallocate};
use crate::src::base::platform::platform::SharedLibraryAddress;
use crate::src::base::platform::platform_linux::MemoryRegion;
use crate::src::base::unique_array::UniqueArray;
use crate::src::common::globals::HeapObjectReferenceType;
use crate::src::handles::handles::{DirectHandleUnchecked, Handle};
use crate::src::heap::memory_pool::ConstructMove;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::element_of_impl::ElementOfImplCorpusType;
#[cfg(feature = "benchmarks")]
use crate::third_party::google_benchmark_chrome::src::include::benchmark::benchmark_api::Benchmark;
#[cfg(feature = "benchmarks")]
use crate::third_party::google_benchmark_chrome::src::include::benchmark::reporter::BenchmarkReporterRun;
#[cfg(feature = "builtins")]
use crate::src::builtins::torque_runtime::{Block, Handler};
#[cfg(feature = "cctest")]
use crate::test_::cctest::cctest::ApiTestFuzzer;
#[cfg(feature = "cctest")]
use crate::test_::cctest::test_trace_event::MockTraceObject;
#[cfg(feature = "debug_helper")]
use crate::tools::debug_helper::debug_helper_internal::{ObjectProperty, StructProperty};
#[cfg(feature = "redline")]
use crate::experimental::redline::base::json_parser::JsonValue;
#[cfg(feature = "redline")]
use crate::experimental::redline::core_::builder;
#[cfg(feature = "redline")]
use crate::experimental::redline::core_::builder::{BuilderSlot, JsType};
#[cfg(feature = "redline")]
use crate::experimental::redline::core_::environment::{ArgSpec, BuiltinFunction, BuiltinGlobal};
#[cfg(feature = "redline")]
use crate::experimental::redline::engine::fuzzer::Worker;
#[cfg(feature = "redline")]
use crate::experimental::redline::fast::scope;
#[cfg(feature = "redline")]
use crate::experimental::redline::fast::ast::{Expression, Statement, SwitchCase, VariableDeclarator};
#[cfg(feature = "redline")]
use crate::experimental::redline::generators::generator::Generator;
#[cfg(feature = "redline")]
use crate::experimental::redline::minimizer::minimizer::Reducer;
#[cfg(feature = "redline")]
use crate::experimental::redline::mutators::mutator::Mutator;
#[cfg(feature = "shell")]
use crate::src::d8::async_hooks_wrapper::{AsyncContext, AsyncHooksWrap};
#[cfg(feature = "shell")]
use crate::src::d8::d8::SerializationData;
#[cfg(feature = "testing")]
use crate::lib::filesystem::path;
#[cfg(feature = "testing")]
use crate::lib::variant::UnionWasmValuePrintSymbol;
#[cfg(feature = "testing")]
use crate::test_::common::wasm::fuzzer_common::PrintSymbol;
#[cfg(feature = "testing")]
use crate::test_::common::wasm::wasm_run_utils::WasmFunctionCompiler;
#[cfg(feature = "testing")]
use crate::test_::inspector::isolate_data::SetupGlobalTask;
#[cfg(feature = "testing")]
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_spec_builders::ExpectationBase;
#[cfg(feature = "testing")]
use crate::third_party::googletest::src::googletest::include::gtest::gtest::TestSuite;
#[cfg(feature = "testing")]
use crate::third_party::googletest::src::googletest::include::gtest::gtest_matchers::Matcher;
#[cfg(feature = "testing")]
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_param_util::{
    InstantiationInfo, ParameterizedTestSuiteInfoTestInfo,
};
#[cfg(feature = "tests")]
use crate::test_::common::collector::CollectorChunk;
#[cfg(feature = "torque_base")]
use crate::lib::map::JsonObject;
#[cfg(feature = "torque_base")]
use crate::lib::memory::{__uninitialized_allocator_relocate_allocator_4, __uninitialized_allocator_relocate_allocator_5};
#[cfg(feature = "torque_base")]
use crate::src::torque::{cfg, instructions};
#[cfg(feature = "torque_base")]
use crate::src::torque::ast::{AstNode, Declaration, Identifier};
#[cfg(feature = "torque_base")]
use crate::src::torque::declarable::{Declarable, GenericCallable, Namespace, TorqueMacro};
#[cfg(feature = "torque_base")]
use crate::src::torque::earley_parser::{Rule, Symbol};
#[cfg(feature = "torque_base")]
use crate::src::torque::implementation_visitor::{Binding, LocalLabel};
#[cfg(feature = "torque_base")]
use crate::src::torque::instance_type_generator::InstanceTypeTree;
#[cfg(feature = "torque_base")]
use crate::src::torque::instructions::DefinitionLocation;
#[cfg(feature = "torque_base")]
use crate::src::torque::ls::json;
#[cfg(feature = "torque_base")]
use crate::src::torque::source_positions::{SourceId, SourcePosition};
#[cfg(feature = "torque_base")]
use crate::src::torque::types::{AggregateType, BitFieldStructType, Field, Type, TypeChecker, VisitResult};
#[cfg(feature = "unittests")]
use crate::experimental::fuzztests::modules_fuzztest::{
    DriverActionSpec, EdgeSpec, SourceModuleSpec, StmtSpec, SyntheticModuleKind,
};
#[cfg(feature = "unittests")]
use crate::lib::json::value;
#[cfg(feature = "unittests")]
use crate::lib::memory::{AllocatorI32DictionaryEntry, AllocatorU16DictionaryEntry, AllocatorU8DictionaryEntry};
#[cfg(feature = "unittests")]
use crate::lib::tuple::{TupleElementOfImplCorpusTypeVariantList, TupleI8Variant, TupleU8ListU8};
#[cfg(feature = "unittests")]
use crate::lib::variant::{
    CopyAssignmentElementOfImplCorpusType, CopyAssignmentElementOfImplCorpusTypeTuple, CopyConstructorStringTuple,
    TraitsString, VariantVariant,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::base::utils::random_number_generator_unittest::RandomNumberGeneratorTest;
#[cfg(feature = "unittests")]
use crate::test_::unittests::common::ptr_compr_cage_unittest::IsolateAllocatingThread;
#[cfg(feature = "unittests")]
use crate::test_::unittests::compiler::js_operator_unittest;
#[cfg(feature = "unittests")]
use crate::test_::unittests::compiler::backend::turboshaft_instruction_selector_unittest::{
    TurboshaftInstructionSelectorAddSub128Test, TurboshaftInstructionSelectorBranchIfOverflowTest,
    TurboshaftInstructionSelectorChangeInt32ToInt64Test, TurboshaftInstructionSelectorChangeUint32ToUint64Test,
    TurboshaftInstructionSelectorElidedChangeUint32ToUint64Test, TurboshaftInstructionSelectorMemoryAccessTest,
    TurboshaftInstructionSelectorSIMDArchShuffleTest, TurboshaftInstructionSelectorSIMDShuffleWithZeroInputTest,
    TurboshaftInstructionSelectorSIMDSwizzleConstantTest, TurboshaftInstructionSelectorTestWithParam,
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
    SnapshotTableTestKeyDataTestTestBodyData, TestBodyKeyData,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::compiler::x64::turboshaft_instruction_selector_x64_unittest::{
    AddOrSub128, ArchShuffle, BinaryOperation, LoadWithToInt64Extension, MachInst2, MemoryAccess, OverflowBinopOp,
    ShuffleWithZeroInput, SwizzleConstants,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::lib::tuple::{
    TupleBoolBool, TupleCopyableAny, TupleElementOfImplCorpusTypeU8, TupleElementOfImplCorpusTypeVariant,
    TupleElementOfImplCorpusTypeVariantVariant, TupleI32TestCaseData, TupleI8,
    TupleMachineRepresentationMachineRepresentation, TupleMachineRepresentationMachineType, TupleParameterType,
    TupleStringBasicStringCopyableAny, TupleU8ElementOfImplCorpusType, TupleValueTypeSharedFlagSharedFlagTag,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::execution::microtask_queue_unittest::{MicrotaskQueueTest, MicrotaskQueueTestConfig};
#[cfg(feature = "unittests")]
use crate::test_::unittests::flags::flag_definitions_unittest::{ExperimentalFlagImplicationTest, FlagAndName};
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::concurrent_allocation_unittest::{
    ConcurrentAllocationThread, LargeObjectConcurrentAllocationThread,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc::{member_unittest, sweeper_unittest};
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc::persistent_family_unittest::GCed;
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc_js::unified_heap_snapshot_unittest::EphemeronKey;
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::global_safepoint_unittest::InfiniteLooperThread;
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::shared_heap_unittest::{
    SharedFixedArrayAllocationThread, SharedLargeOldSpaceAllocationThread, SharedMapSpaceAllocationThread,
    SharedOldSpaceAllocationThread, SharedTrustedLargeObjectSpaceAllocationThread, SharedTrustedSpaceAllocationThread,
    TrustedToSharedTrustedPointerOnClient,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::interpreter::bytecode_generator_unittest::BytecodeGeneratorTest;
#[cfg(feature = "unittests")]
use crate::test_::unittests::interpreter::source_positions_unittest::SourcePositionTest;
#[cfg(feature = "unittests")]
use crate::test_::unittests::sandbox::bytecode_verifier_unittest::BytecodeVerifierForbiddenRuntimeFunctionTest;
#[cfg(feature = "unittests")]
use crate::test_::unittests::utils::identity_map_unittest::IdentityMapOnClientThread;
#[cfg(feature = "unittests")]
use crate::test_::unittests::wasm::type_canonicalization_fuzztest;
#[cfg(feature = "unittests")]
use crate::test_::unittests::wasm::function_body_decoder_unittest::{
    FunctionBodyDecoderTestAtomicInvalidPacked, FunctionBodyDecoderTestOnBothMemoryTypes,
    FunctionBodyDecoderTestTable64,
};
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
use crate::third_party::fuzztest::src::fuzztest::internal::domains::regexp_dfa::{RegexpDFAEdge, RegexpDFAState};
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::runtime::{FuzzTest, FuzzTestFuzzerImplInput};
#[cfg(feature = "unittests")]
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_param_util::{
    ParameterizedTestSuiteInfoTestInfoFunctionBodyDecoderTestAtomicInvalid,
    ParameterizedTestSuiteInfoTestInfoFunctionBodyDecoderTestAtomicRMWInvalid,
};
#[cfg(feature = "unittests")]
use crate::third_party::re2::src::re2::compile::Frag;
#[cfg(feature = "unittests")]
use crate::third_party::re2::src::re2::dfa::DFAState;
#[cfg(feature = "unittests")]
use crate::third_party::re2::src::re2::nfa::NFAThread;
#[cfg(feature = "unittests")]
use crate::third_party::re2::src::re2::prefilter::{Prefilter, PrefilterInfo};
#[cfg(feature = "unittests")]
use crate::third_party::re2::src::re2::prefilter_tree::PrefilterTreeEntry;
#[cfg(feature = "unittests")]
use crate::third_party::re2::src::re2::regexp::Regexp;
#[cfg(feature = "unittests")]
use crate::third_party::re2::src::re2::walker::WalkState;
#[cfg(feature = "v8")]
use crate::gen_::include::inspector::Debugger::SearchMatch;
#[cfg(feature = "v8")]
use crate::gen_::include::inspector::Schema::Domain;
#[cfg(feature = "v8")]
use crate::gen_::src::inspector::protocol::{Debugger, Protocol, Runtime, Schema};
#[cfg(feature = "v8")]
use crate::gen_::src::inspector::protocol::Debugger::{
    BreakLocation, CallFrame, DebugSymbols, Location, LocationRange, ResolvedBreakpoint, Scope, ScriptPosition,
};
#[cfg(feature = "v8")]
use crate::gen_::src::inspector::protocol::HeapProfiler::{
    CollectGarbageCallback, SamplingHeapProfileNode, SamplingHeapProfileSample,
};
#[cfg(feature = "v8")]
use crate::gen_::src::inspector::protocol::Profiler::{
    CoverageRange, FunctionCoverage, PositionTickInfo, ProfileNode, ScriptCoverage,
};
#[cfg(feature = "v8")]
use crate::gen_::src::inspector::protocol::Runtime::{
    CallArgument, EntryPreview, InternalPropertyDescriptor, PrivatePropertyDescriptor, PropertyDescriptor,
    PropertyPreview, RemoteObject,
};
#[cfg(feature = "v8")]
use crate::include::{v8_isolate, v8_object, v8_primitive};
#[cfg(feature = "v8")]
use crate::include::cppgc::heap_statistics::ObjectStatsEntry;
#[cfg(feature = "v8")]
use crate::include::cppgc::internal::pointer_policies::WeakPersistentPolicy;
#[cfg(feature = "v8")]
use crate::include::cppgc::persistent::BasicPersistent;
#[cfg(feature = "v8")]
use crate::include::libplatform::v8_tracing::TraceBufferChunk;
#[cfg(feature = "v8")]
use crate::include::v8_array_buffer::{ArrayBuffer, BackingStore};
#[cfg(feature = "v8")]
use crate::include::v8_container::Array;
#[cfg(feature = "v8")]
use crate::include::v8_context::Context;
#[cfg(feature = "v8")]
use crate::include::v8_inspector::{V8InspectorSessionInspectable, V8StackTraceId};
#[cfg(feature = "v8")]
use crate::include::v8_local_handle::{Local, LocalUnchecked};
#[cfg(feature = "v8")]
use crate::include::v8_message::Message;
#[cfg(feature = "v8")]
use crate::include::v8_persistent_handle::Global;
#[cfg(feature = "v8")]
use crate::include::v8_primitive::String;
#[cfg(feature = "v8")]
use crate::include::v8_profiler::{AllocationProfileNode, EmbedderGraph, EmbedderGraphNode};
#[cfg(feature = "v8")]
use crate::include::v8_script::Module;
#[cfg(feature = "v8")]
use crate::include::v8_value::Value;
#[cfg(feature = "v8")]
use crate::include::v8_wasm::WasmModuleObject;
#[cfg(feature = "v8")]
use crate::lib::regex::{__state, csub_match, ssub_match};
#[cfg(feature = "v8")]
use crate::lib::utility::{PairDefaultForegroundTaskRunnerNestability, PairU8SpanDomainDispatcher};
#[cfg(feature = "v8")]
use crate::lib::variant::VariantStatsCounterUpdate;
#[cfg(feature = "v8")]
use crate::src::ast::ast;
#[cfg(feature = "v8")]
use crate::src::ast::ast::{ClassLiteralProperty, FunctionLiteral, Literal, ObjectLiteralProperty, VariableProxy};
#[cfg(feature = "v8")]
use crate::src::ast::variables::Variable;
#[cfg(feature = "v8")]
use crate::src::base::small_vector::CallTargetVector;
#[cfg(feature = "v8")]
use crate::src::base::strong_alias::JSDispatchHandle;
#[cfg(feature = "v8")]
use crate::src::base::vector::ConstVector;
#[cfg(feature = "v8")]
use crate::src::builtins::builtins_console::FormatterState;
#[cfg(feature = "v8")]
use crate::src::codegen::compiler::TurbofanCompilationJob;
#[cfg(feature = "v8")]
use crate::src::codegen::label::Label;
#[cfg(feature = "v8")]
use crate::src::codegen::safepoint_table::CompressedEntry;
#[cfg(feature = "v8")]
use crate::src::compiler::backend::code_generator_impl::DeoptimizationExit;
#[cfg(feature = "v8")]
use crate::src::compiler::backend::instruction::RpoNumber;
#[cfg(feature = "v8")]
use crate::src::compiler::backend::register_allocator_verifier::PendingAssessment;
#[cfg(feature = "v8")]
use crate::src::compiler::bytecode_analysis::LoopStackEntry;
#[cfg(feature = "v8")]
use crate::src::compiler::bytecode_graph_builder::{ExceptionHandler, IteratorsStates};
#[cfg(feature = "v8")]
use crate::src::compiler::control_equivalence::DFSStackEntry;
#[cfg(feature = "v8")]
use crate::src::compiler::escape_analysis::EffectGraphReducerNodeState;
#[cfg(feature = "v8")]
use crate::src::compiler::graph_reducer::GraphReducerNodeState;
#[cfg(feature = "v8")]
use crate::src::compiler::node::Node;
#[cfg(feature = "v8")]
use crate::src::compiler::schedule::BasicBlock;
#[cfg(feature = "v8")]
use crate::src::compiler::simplified_lowering::RepresentationSelectorNodeState;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::{types, wasm_load_elimination_reducer};
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::index::OpIndex;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::late_load_elimination_reducer::{KeyData, MapMaskAndOr};
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::operations::VariableData;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::snapshot_table::{
    SnapshotTableEntry, SnapshotTableEntryNoKeyData, SnapshotTableSnapshotData,
};
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::store_store_elimination_reducer::{MaybeRedundantStoresKeyData, StoreObservability};
#[cfg(feature = "v8")]
use crate::src::debug::debug_coverage::CoverageBlock;
#[cfg(feature = "v8")]
use crate::src::debug::debug_interface::Script;
#[cfg(feature = "v8")]
use crate::src::deoptimizer::translated_state::TranslatedFrameIterator;
#[cfg(feature = "v8")]
use crate::src::execution::isolate::Isolate;
#[cfg(feature = "v8")]
use crate::src::execution::local_isolate::LocalIsolate;
#[cfg(feature = "v8")]
use crate::src::execution::microtask_queue::MicrotaskQueue;
#[cfg(feature = "v8")]
use crate::src::flags::flags_impl::Flag;
#[cfg(feature = "v8")]
use crate::src::handles::global_handles::{GlobalHandlesNode, PendingPhantomCallback};
#[cfg(feature = "v8")]
use crate::src::handles::traced_handles::TracedNodeBlock;
#[cfg(feature = "v8")]
use crate::src::heap::base::worklist::WorklistLocal;
#[cfg(feature = "v8")]
use crate::src::heap::concurrent_marking::TaskState;
#[cfg(feature = "v8")]
use crate::src::heap::cppgc_internal::heap_page::BasePage;
#[cfg(feature = "v8")]
use crate::src::heap::cppgc_internal::heap_space::BaseSpace;
#[cfg(feature = "v8")]
use crate::src::heap::mark_compact::{Evacuator, ParallelItem, UpdatingItem};
#[cfg(feature = "v8")]
use crate::src::heap::memory_pool::{PooledPage, PooledVirtualMemory};
#[cfg(feature = "v8")]
use crate::src::heap::mutable_page::MutablePage;
#[cfg(feature = "v8")]
use crate::src::heap::normal_page::NormalPage;
#[cfg(feature = "v8")]
use crate::src::heap::parallel_work_item::ParallelWorkItem;
#[cfg(feature = "v8")]
use crate::src::heap::scavenger::Scavenger;
#[cfg(feature = "v8")]
use crate::src::heap::slot_set::SlotType;
#[cfg(feature = "v8")]
use crate::src::inspector::string_16::String16;
#[cfg(feature = "v8")]
use crate::src::inspector::v8_console_message::V8ConsoleMessage;
#[cfg(feature = "v8")]
use crate::src::inspector::v8_debugger_agent_impl::{CachedScript, DisassemblyChunk};
#[cfg(feature = "v8")]
use crate::src::inspector::v8_debugger_script::V8DebuggerScript;
#[cfg(feature = "v8")]
use crate::src::inspector::v8_stack_trace_impl::AsyncStackTrace;
#[cfg(feature = "v8")]
use crate::src::interpreter::bytecode_generator::Accessors;
#[cfg(feature = "v8")]
use crate::src::interpreter::bytecode_register_optimizer::RegisterInfo;
#[cfg(feature = "v8")]
use crate::src::json::json_parser::JsonContinuation;
#[cfg(feature = "v8")]
use crate::src::libplatform::default_worker_threads_task_runner::DefaultWorkerThreadsTaskRunnerWorkerThread;
#[cfg(feature = "v8")]
use crate::src::logging::metrics::DelayedEventBase;
#[cfg(feature = "v8")]
use crate::src::maglev::hamt::IteratorStackEntry;
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_graph_builder::HandlerTableEntry;
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_interpreter_frame_state::LoopEffects;
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_ir::ValueNode;
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_range::Range;
#[cfg(feature = "v8")]
use crate::src::maglev::turbolev_escape_analysis::ObjectField;
#[cfg(feature = "v8")]
use crate::src::objects::{backing_store, contexts, script};
#[cfg(feature = "v8")]
use crate::src::objects::abstract_code::AbstractCode;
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
use crate::src::objects::fixed_array::WeakArrayList;
#[cfg(feature = "v8")]
use crate::src::objects::heap_object::HeapObject;
#[cfg(feature = "v8")]
use crate::src::objects::instruction_stream::InstructionStream;
#[cfg(feature = "v8")]
use crate::src::objects::js_array_buffer::JSTypedArray;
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
use crate::src::objects::module::{InState2, ModuleStatus};
#[cfg(feature = "v8")]
use crate::src::objects::name::Name;
#[cfg(feature = "v8")]
use crate::src::objects::objects::Object;
#[cfg(feature = "v8")]
use crate::src::objects::prototype_info::PrototypeInfo;
#[cfg(feature = "v8")]
use crate::src::objects::scope_info::ScopeInfo;
#[cfg(feature = "v8")]
use crate::src::objects::shared_function_info::SharedFunctionInfo;
#[cfg(feature = "v8")]
use crate::src::objects::source_text_module::SourceTextModule;
#[cfg(feature = "v8")]
use crate::src::objects::string::InternalizedString;
#[cfg(feature = "v8")]
use crate::src::objects::string_forwarding_table::BlockVector;
#[cfg(feature = "v8")]
use crate::src::objects::struct_::AccessorPair;
#[cfg(feature = "v8")]
use crate::src::objects::tagged::{Tagged, TaggedHeapObject};
#[cfg(feature = "v8")]
use crate::src::objects::tagged_impl::TaggedImpl;
#[cfg(feature = "v8")]
use crate::src::objects::templates::FunctionTemplateInfo;
#[cfg(feature = "v8")]
use crate::src::objects::trusted_object::{ExposedTrustedObject, TrustedObject};
#[cfg(feature = "v8")]
use crate::src::objects::union::UnionCppGCManagedBase;
#[cfg(feature = "v8")]
use crate::src::parsing::parser::Parser;
#[cfg(feature = "v8")]
use crate::src::parsing::parser_base::DeclarationParsingResultDeclaration;
#[cfg(feature = "v8")]
use crate::src::parsing::preparser::PreParser;
#[cfg(feature = "v8")]
use crate::src::parsing::scanner_character_streams::ChunkedStreamChunk;
#[cfg(feature = "v8")]
use crate::src::profiler::heap_snapshot_generator::{HeapEntry, HeapGraphEdge, HeapSnapshot};
#[cfg(feature = "v8")]
use crate::src::profiler::profile_generator::{CpuProfile, CpuProfileSampleInfo};
#[cfg(feature = "v8")]
use crate::src::sandbox::cppheap_pointer_table::CppHeapPointerTableEntry;
#[cfg(feature = "v8")]
use crate::src::sandbox::external_pointer_table::ExternalPointerTableEntry;
#[cfg(feature = "v8")]
use crate::src::sandbox::js_dispatch_table::JSDispatchEntry;
#[cfg(feature = "v8")]
use crate::src::sandbox::segmented_table::SegmentedTableSegment;
#[cfg(feature = "v8")]
use crate::src::sandbox::trusted_pointer_table::TrustedPointerTableEntry;
#[cfg(feature = "v8")]
use crate::src::snapshot::deserializer::UnresolvedForwardRef;
#[cfg(feature = "v8")]
use crate::src::wasm::wasm_objects;
#[cfg(feature = "v8")]
use crate::src::wasm::compilation_environment::CompilationEventCallback;
#[cfg(feature = "v8")]
use crate::src::wasm::function_compiler::WasmCompilationUnit;
#[cfg(feature = "v8")]
use crate::src::wasm::module_compiler::{AsyncCompileJob, QueueImpl};
#[cfg(feature = "v8")]
use crate::src::wasm::stacks::StackMemory;
#[cfg(feature = "v8")]
use crate::src::wasm::streaming_decoder::SectionBuffer;
#[cfg(feature = "v8")]
use crate::src::wasm::value_type::{CanonicalTypeIndex, RefTypeKind, ValueType};
#[cfg(feature = "v8")]
use crate::src::wasm::wasm_code_manager::{NativeModule, UnpublishedWasmCode, WasmCode};
#[cfg(feature = "v8")]
use crate::src::wasm::wasm_debug::{CachedDebuggingCode, EntryValue};
#[cfg(feature = "v8")]
use crate::src::wasm::wasm_module::{NameMap, TypeDefinition, WasmFunction, WasmMemory, WireBytesRef};
#[cfg(feature = "v8")]
use crate::src::wasm::wasm_objects::WasmTagObject;
#[cfg(feature = "v8")]
use crate::src::wasm::wasm_serialization::DeserializationUnit;
#[cfg(feature = "v8")]
use crate::src::wasm::well_known_imports::WellKnownImport;
#[cfg(feature = "v8")]
use crate::src::zone::zone_allocator::{RecyclingZoneAllocator, RecyclingZoneAllocatorPtr};
#[cfg(feature = "v8")]
use crate::third_party::inspector_protocol::crdtp::json::State;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::algorithm::move__4;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::memory::AllocatorDestroyRangeReverse;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::optional::optional;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::tuple::TupleList;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::utility::__exception_guard_exceptions;
#[cfg(not(feature = "libv8.so"))]
use crate::opaque::UntracedMemberTag;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::include::cppgc::cross_thread_persistent::BasicCrossThreadPersistent;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::include::cppgc::custom_space::CustomSpaceBase;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::include::cppgc::internal::pointer_policies::{
    NoWriteBarrierPolicy, StrongCrossThreadPersistentPolicy, StrongPersistentPolicy, WeakCrossThreadPersistentPolicy,
};
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::include::cppgc::liveness_broker::LivenessBroker;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::include::cppgc::member::BasicMember;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::include::v8_array_buffer::SharedArrayBuffer;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::include::v8_script::{CachedData, ConsumeCodeCacheTask};
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::include::v8_traced_handle::TracedReference;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::lib::variant::{
    CopyConstructorElementOfImplCorpusType, TraitsElementOfImplCorpusType, UnionElementOfImplCorpusTypeI32,
    UnionElementOfImplCorpusTypeU32, UnionFlag, UnionI8, __traits_2, variant, variant_2, variant_3,
};
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::codegen::machine_type::MachineType;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::codegen::source_position_table::PositionTableEntry;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::compiler::backend::instruction::{FrameStateDescriptor, Instruction, LocationOperand};
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::compiler::code_assembler::CodeAssemblerLabel;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::compiler::persistent_map::PersistentMapI32;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::compiler::simplified_operator::ElementAccess;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::heap::cppgc_internal::heap_object_header::HeapObjectHeader;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::objects::fixed_array::FixedArray;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::objects::heap_number::HeapNumber;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::objects::js_array::JSArray;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::regexp::regexp_flags;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::runtime::runtime::FunctionId;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::tasks::cancelable_task::TryAbortResult;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::wasm::wasm_module::AddressType;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::wasm::wasm_objects::WasmExportedFunction;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::wasm::wasm_value::WasmValue;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::test_::unittests::api::deserialize_unittest::{DeserializeThread, MergeThread};
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::third_party::fuzztest::src::fuzztest::internal::table_of_recent_compares::DictionaryEntry;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_pointer_layout<_Tp> {
    pub __front_cap: *mut _Tp,
    pub __begin: *mut _Tp,
    pub __end: *mut _Tp,
    pub __back_cap: *mut _Tp,
}

#[cfg(feature = "v8")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SplitBufferPointerLayoutPtrRecyclingZoneAllocator<_Tp> {
    pub __front_cap: *mut _Tp,
    pub __begin: *mut _Tp,
    pub __end: *mut _Tp,
    pub __back_cap: *mut _Tp,
    pub __alloc: RecyclingZoneAllocator<_Tp>,
}

#[cfg(feature = "v8")]
pub type SplitBufferPointerLayoutSourceTextModule = SplitBufferPointerLayoutPtrRecyclingZoneAllocator<
    *mut Handle<
        InState2<SourceTextModule, { ModuleStatus::EvaluatingAsync as i32 }, { ModuleStatus::Evaluated as i32 }>,
    >,
>;

impl<T: Copy> __split_buffer_pointer_layout<*mut T> {
    /// Can't be defaulted due to _LIBCPP_COMPRESSED_PAIR not being an aggregate in C++03 and C++11.
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            __front_cap: std::ptr::null_mut::<*mut T>(),
            __begin: std::ptr::null_mut::<*mut T>(),
            __end: std::ptr::null_mut::<*mut T>(),
            __back_cap: std::ptr::null_mut::<*mut T>(),
        }
    }

    #[inline]
    pub unsafe fn with_alloc(__alloc: allocator<*mut T>) -> Self {
        Self {
            __front_cap: std::ptr::null_mut::<*mut T>(),
            __begin: std::ptr::null_mut::<*mut T>(),
            __end: std::ptr::null_mut::<*mut T>(),
            __back_cap: std::ptr::null_mut::<*mut T>(),
        }
    }

    #[inline]
    pub unsafe fn __front_cap(this: *mut Self) -> *mut *mut T { (*this).__front_cap }

    #[inline]
    pub unsafe fn begin_mut(this: *mut Self) -> *mut *mut T { (*this).__begin }

    #[inline]
    pub unsafe fn begin(this: *const Self) -> *const *mut T { (*this).__begin }

    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut *mut T { (*this).__end }

    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { rt::ptr_diff((*this).__end, (*this).__begin) as usize }

    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { (*this).__begin == (*this).__end }

    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize {
        rt::ptr_diff((*this).__back_cap, (*this).__front_cap) as usize
    }

    #[inline]
    pub unsafe fn __get_allocator(this: *mut Self) -> *mut allocator<*mut T> {
        &raw mut (*this).__front_cap as *mut allocator<*mut T>
    }

    #[inline]
    pub unsafe fn __set_data(this: *mut Self, __new_first: *mut *mut T) { (*this).__front_cap = __new_first; }

    #[inline]
    pub unsafe fn __set_valid_range(this: *mut Self, __new_begin: *mut *mut T, __new_end: *mut *mut T) {
        (*this).__begin = __new_begin;
        (*this).__end = __new_end;
    }

    #[inline]
    pub unsafe fn __set_valid_range_usize(this: *mut Self, __new_begin: *mut *mut T, __new_size: usize) {
        (*this).__begin = __new_begin;
        (*this).__end = (*this).__begin.add(__new_size);
    }

    #[inline]
    pub unsafe fn __set_sentinel(this: *mut Self, __new_end: *mut *mut T) { (*this).__end = __new_end; }

    #[inline]
    pub unsafe fn __set_capacity(this: *mut Self, __new_capacity: usize) {
        (*this).__back_cap = (*this).__front_cap.add(__new_capacity);
    }

    #[inline]
    pub unsafe fn __front_spare(this: *const Self) -> usize {
        rt::ptr_diff((*this).__begin, (*this).__front_cap) as usize
    }

    #[inline]
    pub unsafe fn __back_spare(this: *const Self) -> usize { rt::ptr_diff((*this).__back_cap, (*this).__end) as usize }

    #[inline]
    pub unsafe fn back(this: *mut Self) -> *mut *mut T { (*this).__end.sub(1) }

    #[inline]
    pub unsafe fn __swap_without_allocator(this: *mut Self, __other: *mut Self) {
        swap_mut::<*mut *mut T>(&raw mut (*this).__front_cap, &raw mut (*__other).__front_cap);
        swap_mut::<*mut *mut T>(&raw mut (*this).__begin, &raw mut (*__other).__begin);
        swap_mut::<*mut *mut T>(&raw mut (*this).__back_cap, &raw mut (*__other).__back_cap);
        swap_mut::<*mut *mut T>(&raw mut (*this).__end, &raw mut (*__other).__end);
    }

    #[inline]
    pub unsafe fn swap(this: *mut Self, __other: *mut Self) {
        swap_mut::<*mut *mut T>(&raw mut (*this).__front_cap, &raw mut (*__other).__front_cap);
        swap_mut::<*mut *mut T>(&raw mut (*this).__begin, &raw mut (*__other).__begin);
        swap_mut::<*mut *mut T>(&raw mut (*this).__back_cap, &raw mut (*__other).__back_cap);
        swap_mut::<*mut *mut T>(&raw mut (*this).__end, &raw mut (*__other).__end);
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> SplitBufferPointerLayoutPtrRecyclingZoneAllocator<*mut T> {
    #[inline]
    pub unsafe fn new(__alloc: RecyclingZoneAllocator<*mut T>) -> Self {
        Self {
            __front_cap: std::ptr::null_mut::<*mut T>(),
            __begin: std::ptr::null_mut::<*mut T>(),
            __end: std::ptr::null_mut::<*mut T>(),
            __back_cap: std::ptr::null_mut::<*mut T>(),
            __alloc,
        }
    }

    #[inline]
    pub unsafe fn __front_cap(this: *mut Self) -> *mut *mut T { (*this).__front_cap }

    #[inline]
    pub unsafe fn begin_mut(this: *mut Self) -> *mut *mut T { (*this).__begin }

    #[inline]
    pub unsafe fn begin(this: *const Self) -> *const *mut T { (*this).__begin }

    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut *mut T { (*this).__end }

    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { rt::ptr_diff((*this).__end, (*this).__begin) as usize }

    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { (*this).__begin == (*this).__end }

    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize {
        rt::ptr_diff((*this).__back_cap, (*this).__front_cap) as usize
    }

    #[inline]
    pub unsafe fn __get_allocator(this: *mut Self) -> *mut RecyclingZoneAllocator<*mut T> { &raw mut (*this).__alloc }

    #[inline]
    pub unsafe fn __set_data(this: *mut Self, __new_first: *mut *mut T) { (*this).__front_cap = __new_first; }

    #[inline]
    pub unsafe fn __set_valid_range(this: *mut Self, __new_begin: *mut *mut T, __new_end: *mut *mut T) {
        (*this).__begin = __new_begin;
        (*this).__end = __new_end;
    }

    #[inline]
    pub unsafe fn __set_valid_range_usize(this: *mut Self, __new_begin: *mut *mut T, __new_size: usize) {
        (*this).__begin = __new_begin;
        (*this).__end = (*this).__begin.add(__new_size);
    }

    #[inline]
    pub unsafe fn __set_sentinel(this: *mut Self, __new_end: *mut *mut T) { (*this).__end = __new_end; }

    #[inline]
    pub unsafe fn __set_capacity(this: *mut Self, __new_capacity: usize) {
        (*this).__back_cap = (*this).__front_cap.add(__new_capacity);
    }

    #[inline]
    pub unsafe fn __front_spare(this: *const Self) -> usize {
        rt::ptr_diff((*this).__begin, (*this).__front_cap) as usize
    }

    #[inline]
    pub unsafe fn __back_spare(this: *const Self) -> usize { rt::ptr_diff((*this).__back_cap, (*this).__end) as usize }

    #[inline]
    pub unsafe fn back(this: *mut Self) -> *mut *mut T { (*this).__end.sub(1) }

    #[inline]
    pub unsafe fn __swap_without_allocator(this: *mut Self, __other: *mut Self) {
        swap_mut::<*mut *mut T>(&raw mut (*this).__front_cap, &raw mut (*__other).__front_cap);
        swap_mut::<*mut *mut T>(&raw mut (*this).__begin, &raw mut (*__other).__begin);
        swap_mut::<*mut *mut T>(&raw mut (*this).__back_cap, &raw mut (*__other).__back_cap);
        swap_mut::<*mut *mut T>(&raw mut (*this).__end, &raw mut (*__other).__end);
    }

    #[inline]
    pub unsafe fn __reset(this: *mut Self) {
        (*this).__front_cap = std::ptr::null_mut::<*mut T>();
        (*this).__begin = std::ptr::null_mut::<*mut T>();
        (*this).__end = std::ptr::null_mut::<*mut T>();
        (*this).__back_cap = std::ptr::null_mut::<*mut T>();
    }
}

impl<T: Copy> SetSentinel<*mut T> for __split_buffer_pointer_layout<*mut T> {
    #[inline(always)]
    unsafe fn __set_sentinel(this: *mut Self, __new_end: *mut *mut T) {
        __split_buffer_pointer_layout::<*mut T>::__set_sentinel(this, __new_end)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> SetSentinel<*mut T> for SplitBufferPointerLayoutPtrRecyclingZoneAllocator<*mut T> {
    #[inline(always)]
    unsafe fn __set_sentinel(this: *mut Self, __new_end: *mut *mut T) {
        SplitBufferPointerLayoutPtrRecyclingZoneAllocator::<*mut T>::__set_sentinel(this, __new_end)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_size_layout<_SplitBuffer, _Tp> {
    pub __front_cap: *mut _Tp,
    pub __begin: *mut _Tp,
    pub __size: usize,
    pub __cap: usize,
    pub _of: std::marker::PhantomData<_SplitBuffer>,
}

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutGCedBasicCrossThreadPersistentStrongCrossThreadPersistentPolicy =
    __split_buffer_size_layout<
        __split_buffer<BasicCrossThreadPersistent<GCed, StrongCrossThreadPersistentPolicy>>,
        BasicCrossThreadPersistent<GCed, StrongCrossThreadPersistentPolicy>,
    >;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutGCedBasicCrossThreadPersistentWeakCrossThreadPersistentPolicy =
    __split_buffer_size_layout<
        __split_buffer<BasicCrossThreadPersistent<GCed, WeakCrossThreadPersistentPolicy>>,
        BasicCrossThreadPersistent<GCed, WeakCrossThreadPersistentPolicy>,
    >;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutGCedBasicMember = __split_buffer_size_layout<
    __split_buffer<BasicMember<member_unittest::GCed, UntracedMemberTag, NoWriteBarrierPolicy>>,
    BasicMember<member_unittest::GCed, UntracedMemberTag, NoWriteBarrierPolicy>,
>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutGCedBasicPersistentStrongPersistentPolicy = __split_buffer_size_layout<
    __split_buffer<BasicPersistent<GCed, StrongPersistentPolicy>>,
    BasicPersistent<GCed, StrongPersistentPolicy>,
>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutGCedBasicPersistentWeakPersistentPolicy = __split_buffer_size_layout<
    __split_buffer<BasicPersistent<GCed, WeakPersistentPolicy>>,
    BasicPersistent<GCed, WeakPersistentPolicy>,
>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutGCedBasicPersistentGCed = __split_buffer_size_layout<
    __split_buffer<BasicPersistent<sweeper_unittest::GCed<240>, StrongPersistentPolicy>>,
    BasicPersistent<sweeper_unittest::GCed<240>, StrongPersistentPolicy>,
>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutEphemeronKey = __split_buffer_size_layout<
    __split_buffer<BasicPersistent<EphemeronKey, StrongPersistentPolicy>>,
    BasicPersistent<EphemeronKey, StrongPersistentPolicy>,
>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutMicrotaskQueue = __split_buffer_size_layout<
    __split_buffer<BasicPersistent<MicrotaskQueue, WeakPersistentPolicy>>,
    BasicPersistent<MicrotaskQueue, WeakPersistentPolicy>,
>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutStringDictionaryEntry =
    __split_buffer_size_layout<__split_buffer<DictionaryEntry<string>>, DictionaryEntry<string>>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutI32DictionaryEntry =
    __split_buffer_size_layout<SplitBufferI32Vector, DictionaryEntry<vector<i32, allocator<i32>>>>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutU8DictionaryEntry =
    __split_buffer_size_layout<SplitBufferU8, DictionaryEntry<vector<u8, allocator<u8>>>>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutU16DictionaryEntry =
    __split_buffer_size_layout<SplitBufferU16, DictionaryEntry<vector<u16, allocator<u16>>>>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutWorklistLocal = __split_buffer_size_layout<
    __split_buffer<WorklistLocal<TaggedHeapObject, 64>>,
    WorklistLocal<TaggedHeapObject, 64>,
>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_size_layout_2<_Tp, _Allocator> {
    pub __front_cap: *mut _Tp,
    pub __begin: *mut _Tp,
    pub __size: usize,
    pub __cap: usize,
    pub __alloc: _Allocator,
}

pub type SplitBufferSizeLayoutI32Array = __split_buffer_size_layout<__split_buffer<array<i32, 4>>, array<i32, 4>>;

pub type SplitBufferSizeLayoutU8Array = __split_buffer_size_layout<__split_buffer<array<u8, 16>>, array<u8, 16>>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutCopyableAnyListAllocator = __split_buffer_size_layout<
    __split_buffer<list<CopyableAny, allocator<CopyableAny>>>,
    list<CopyableAny, allocator<CopyableAny>>,
>;

pub type SplitBufferSizeLayoutElementOfImplCorpusTypeAllocatorList = __split_buffer_size_layout<
    __split_buffer<list<ElementOfImplCorpusType, allocator<usize>>>,
    list<ElementOfImplCorpusType, allocator<usize>>,
>;

pub type SplitBufferSizeLayoutI32List =
    __split_buffer_size_layout<__split_buffer<list<i32, allocator<i32>>>, list<i32, allocator<i32>>>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutI8Tuple =
    __split_buffer_size_layout<__split_buffer<list<TupleI8, allocator<TupleI8>>>, list<TupleI8, allocator<TupleI8>>>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutElementOfImplCorpusTypeList = __split_buffer_size_layout<
    __split_buffer<list<TupleElementOfImplCorpusTypeU8, allocator<TupleElementOfImplCorpusTypeU8>>>,
    list<TupleElementOfImplCorpusTypeU8, allocator<TupleElementOfImplCorpusTypeU8>>,
>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutU8ListTuple = __split_buffer_size_layout<
    __split_buffer<list<TupleU8ListU8, allocator<TupleU8ListU8>>>,
    list<TupleU8ListU8, allocator<TupleU8ListU8>>,
>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutStringList = __split_buffer_size_layout<
    __split_buffer<list<TupleStringBasicStringCopyableAny, allocator<TupleStringBasicStringCopyableAny>>>,
    list<TupleStringBasicStringCopyableAny, allocator<TupleStringBasicStringCopyableAny>>,
>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutI8VariantTuple = __split_buffer_size_layout<
    __split_buffer<list<TupleI8Variant, allocator<TupleI8Variant>>>,
    list<TupleI8Variant, allocator<TupleI8Variant>>,
>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutElementOfImplCorpusTypeVariantList = __split_buffer_size_layout<
    __split_buffer<list<TupleElementOfImplCorpusTypeVariant, allocator<TupleElementOfImplCorpusTypeVariant>>>,
    list<TupleElementOfImplCorpusTypeVariant, allocator<TupleElementOfImplCorpusTypeVariant>>,
>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutTupleListTuple = __split_buffer_size_layout<
    __split_buffer<list<TupleElementOfImplCorpusTypeVariantList, allocator<TupleElementOfImplCorpusTypeVariantList>>>,
    list<TupleElementOfImplCorpusTypeVariantList, allocator<TupleElementOfImplCorpusTypeVariantList>>,
>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutTupleVariant = __split_buffer_size_layout<
    __split_buffer<
        list<TupleElementOfImplCorpusTypeVariantVariant, allocator<TupleElementOfImplCorpusTypeVariantVariant>>,
    >,
    list<TupleElementOfImplCorpusTypeVariantVariant, allocator<TupleElementOfImplCorpusTypeVariantVariant>>,
>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutU8ListAllocator = __split_buffer_size_layout<
    __split_buffer<list<TupleU8ElementOfImplCorpusType, allocator<TupleU8ElementOfImplCorpusType>>>,
    list<TupleU8ElementOfImplCorpusType, allocator<TupleU8ElementOfImplCorpusType>>,
>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutVariantList = __split_buffer_size_layout<
    __split_buffer<list<VariantVariant, allocator<VariantVariant>>>,
    list<VariantVariant, allocator<VariantVariant>>,
>;

#[cfg(feature = "torque_base")]
pub type SplitBufferSizeLayoutTypePtr =
    __split_buffer_size_layout<__split_buffer<optional<*const Type>>, optional<*const Type>>;

pub type SplitBufferSizeLayoutI8Pair = __split_buffer_size_layout<__split_buffer<pair<i8, i8>>, pair<i8, i8>>;

pub type SplitBufferSizeLayoutStr =
    __split_buffer_size_layout<__split_buffer<pair<*const i8, i32>>, pair<*const i8, i32>>;

#[cfg(feature = "redline")]
pub type SplitBufferSizeLayoutBuiltinGlobal = __split_buffer_size_layout<
    __split_buffer<pair<*const BuiltinGlobal, *const BuiltinFunction>>,
    pair<*const BuiltinGlobal, *const BuiltinFunction>,
>;

pub type SplitBufferSizeLayoutVoid = __split_buffer_size_layout<
    __split_buffer<pair<*const rt::c_void, *const rt::c_void>>,
    pair<*const rt::c_void, *const rt::c_void>,
>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutHeapObjectHeader =
    __split_buffer_size_layout<__split_buffer<pair<*mut HeapObjectHeader, bool>>, pair<*mut HeapObjectHeader, bool>>;

pub type SplitBufferSizeLayoutF64 = __split_buffer_size_layout<__split_buffer<pair<f64, usize>>, pair<f64, usize>>;

pub type SplitBufferSizeLayoutI32PairI32 = __split_buffer_size_layout<__split_buffer<pair<i32, i32>>, pair<i32, i32>>;

pub type SplitBufferSizeLayoutI32PairUsize =
    __split_buffer_size_layout<__split_buffer<pair<i32, usize>>, pair<i32, usize>>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutI32PairLabel =
    __split_buffer_size_layout<__split_buffer<pair<i32, *mut Label>>, pair<i32, *mut Label>>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutI32PairValueNode =
    __split_buffer_size_layout<__split_buffer<pair<i32, *mut ValueNode>>, pair<i32, *mut ValueNode>>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutI32PairString16 =
    __split_buffer_size_layout<__split_buffer<pair<i32, String16>>, pair<i32, String16>>;

#[cfg(feature = "redline")]
pub type SplitBufferSizeLayoutBuilderSlot =
    __split_buffer_size_layout<__split_buffer<pair<BuilderSlot, *mut Statement>>, pair<BuilderSlot, *mut Statement>>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutNativeModulePair = __split_buffer_size_layout<
    __split_buffer<pair<shared_ptr<NativeModule>, bool>>,
    pair<shared_ptr<NativeModule>, bool>,
>;

pub type SplitBufferSizeLayoutStringPairF64 =
    __split_buffer_size_layout<__split_buffer<pair<string, f64>>, pair<string, f64>>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutStringPairRegexp =
    __split_buffer_size_layout<__split_buffer<pair<string, *mut Regexp>>, pair<string, *mut Regexp>>;

#[cfg(feature = "redline")]
pub type SplitBufferSizeLayoutStringPairJsonValue =
    __split_buffer_size_layout<__split_buffer<pair<string, JsonValue>>, pair<string, JsonValue>>;

pub type SplitBufferSizeLayoutStringPairString =
    __split_buffer_size_layout<__split_buffer<pair<string, string>>, pair<string, string>>;

#[cfg(feature = "torque_base")]
pub type SplitBufferSizeLayoutStringPairJsonValue_2 =
    __split_buffer_size_layout<__split_buffer<pair<string, json::JsonValue>>, pair<string, json::JsonValue>>;

pub type SplitBufferSizeLayoutStringViewBool =
    __split_buffer_size_layout<__split_buffer<pair<string_view, bool>>, pair<string_view, bool>>;

pub type SplitBufferSizeLayoutStringViewI32 =
    __split_buffer_size_layout<__split_buffer<pair<string_view, i32>>, pair<string_view, i32>>;

#[cfg(feature = "redline")]
pub type SplitBufferSizeLayoutStringViewExpression =
    __split_buffer_size_layout<__split_buffer<pair<string_view, *mut Expression>>, pair<string_view, *mut Expression>>;

pub type SplitBufferSizeLayoutU32PairF64 = __split_buffer_size_layout<__split_buffer<pair<u32, f64>>, pair<u32, f64>>;

pub type SplitBufferSizeLayoutU32PairString =
    __split_buffer_size_layout<__split_buffer<pair<u32, string>>, pair<u32, string>>;

pub type SplitBufferSizeLayoutU32PairU8 = __split_buffer_size_layout<__split_buffer<pair<u32, u8>>, pair<u32, u8>>;

pub type SplitBufferSizeLayoutU32PairU32 = __split_buffer_size_layout<__split_buffer<pair<u32, u32>>, pair<u32, u32>>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutU32PairCallTargetVector =
    __split_buffer_size_layout<__split_buffer<pair<u32, CallTargetVector>>, pair<u32, CallTargetVector>>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutU32PairUnresolvedForwardRef = __split_buffer_size_layout<
    __split_buffer<pair<u32, UnresolvedForwardRef<Isolate>>>,
    pair<u32, UnresolvedForwardRef<Isolate>>,
>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutU32PairUnresolvedForwardRef_2 = __split_buffer_size_layout<
    __split_buffer<pair<u32, UnresolvedForwardRef<LocalIsolate>>>,
    pair<u32, UnresolvedForwardRef<LocalIsolate>>,
>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutU32PairWellKnownImport =
    __split_buffer_size_layout<__split_buffer<pair<u32, WellKnownImport>>, pair<u32, WellKnownImport>>;

pub type SplitBufferSizeLayoutUsizePairStr =
    __split_buffer_size_layout<__split_buffer<pair<usize, *const i8>>, pair<usize, *const i8>>;

pub type SplitBufferSizeLayoutUsizePairI32 =
    __split_buffer_size_layout<__split_buffer<pair<usize, i32>>, pair<usize, i32>>;

pub type SplitBufferSizeLayoutUsizePairU32 =
    __split_buffer_size_layout<__split_buffer<pair<usize, u32>>, pair<usize, u32>>;

pub type SplitBufferSizeLayoutUsizePairUsize =
    __split_buffer_size_layout<__split_buffer<pair<usize, usize>>, pair<usize, usize>>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutUsizePairNormalPage =
    __split_buffer_size_layout<__split_buffer<pair<usize, *mut NormalPage>>, pair<usize, *mut NormalPage>>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutContextPair =
    __split_buffer_size_layout<__split_buffer<pair<Global<Context>, *const i8>>, pair<Global<Context>, *const i8>>;

#[cfg(feature = "shell")]
pub type SplitBufferSizeLayoutStringPairGlobal =
    __split_buffer_size_layout<SplitBufferStringGlobal, pair<Global<String>, Global<Module>>>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutJSDispatchHandle =
    __split_buffer_size_layout<__split_buffer<pair<JSDispatchHandle, u16>>, pair<JSDispatchHandle, u16>>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutGlobalHandlesNode = __split_buffer_size_layout<
    __split_buffer<pair<*mut GlobalHandlesNode, PendingPhantomCallback>>,
    pair<*mut GlobalHandlesNode, PendingPhantomCallback>,
>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutAccessorPairHandle =
    __split_buffer_size_layout<SplitBufferAccessorPair, pair<Handle<AccessorPair>, Handle<NativeContext>>>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutObjectPair =
    __split_buffer_size_layout<SplitBufferObject, pair<Handle<Object>, Handle<Object>>>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutSharedFunctionInfoPair =
    __split_buffer_size_layout<SplitBufferSharedFunctionInfo, pair<Handle<SharedFunctionInfo>, Handle<AbstractCode>>>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutStringPairHandle = __split_buffer_size_layout<
    SplitBufferStringHandle,
    pair<Handle<crate::src::objects::string::String>, Handle<Object>>,
>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutLiteralClassLiteralProperty = __split_buffer_size_layout<
    __split_buffer<pair<*mut Literal, *mut Accessors<ClassLiteralProperty>>>,
    pair<*mut Literal, *mut Accessors<ClassLiteralProperty>>,
>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutLiteralObjectLiteralProperty = __split_buffer_size_layout<
    __split_buffer<pair<*mut Literal, *mut Accessors<ObjectLiteralProperty>>>,
    pair<*mut Literal, *mut Accessors<ObjectLiteralProperty>>,
>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutParallelWorkItem = __split_buffer_size_layout<
    __split_buffer<pair<ParallelWorkItem, *mut MutablePage>>,
    pair<ParallelWorkItem, *mut MutablePage>,
>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutVariable =
    __split_buffer_size_layout<__split_buffer<pair<*mut Variable, *mut Variable>>, pair<*mut Variable, *mut Variable>>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutVariableProxy =
    __split_buffer_size_layout<__split_buffer<pair<*mut VariableProxy, i32>>, pair<*mut VariableProxy, i32>>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutLocationOperand = __split_buffer_size_layout<
    __split_buffer<pair<LocationOperand, LocationOperand>>,
    pair<LocationOperand, LocationOperand>,
>;

#[cfg(feature = "torque_base")]
pub type SplitBufferSizeLayoutGenericCallable =
    __split_buffer_size_layout<__split_buffer<pair<*mut GenericCallable, string>>, pair<*mut GenericCallable, string>>;

#[cfg(feature = "torque_base")]
pub type SplitBufferSizeLayoutSourcePosition = __split_buffer_size_layout<
    __split_buffer<pair<SourcePosition, SourcePosition>>,
    pair<SourcePosition, SourcePosition>,
>;

#[cfg(feature = "torque_base")]
pub type SplitBufferSizeLayoutTorqueMacro =
    __split_buffer_size_layout<__split_buffer<pair<*mut TorqueMacro, SourceId>>, pair<*mut TorqueMacro, SourceId>>;

#[cfg(feature = "testing")]
pub type SplitBufferSizeLayoutWasmValuePair =
    __split_buffer_size_layout<__split_buffer<pair<WasmValue, WasmValue>>, pair<WasmValue, WasmValue>>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutFn = __split_buffer_size_layout<
    __split_buffer<pair<Option<unsafe fn(*const LivenessBroker, *const rt::c_void)>, *const rt::c_void>>,
    pair<Option<unsafe fn(*const LivenessBroker, *const rt::c_void)>, *const rt::c_void>,
>;

#[cfg(not(feature = "libv8.so"))]
#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutFn_2 = __split_buffer_size_layout<
    SplitBufferFn,
    pair<Option<unsafe fn(*mut v8_isolate::Isolate, *mut EmbedderGraph, *mut rt::c_void)>, *mut rt::c_void>,
>;

#[cfg(not(feature = "libv8.so"))]
#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutFn_3 = __split_buffer_size_layout<
    __split_buffer<pair<Option<unsafe fn(*mut v8_isolate::Isolate, *mut rt::c_void)>, *mut rt::c_void>>,
    pair<Option<unsafe fn(*mut v8_isolate::Isolate, *mut rt::c_void)>, *mut rt::c_void>,
>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutExpectationBase =
    __split_buffer_size_layout<__split_buffer<shared_ptr<ExpectationBase>>, shared_ptr<ExpectationBase>>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutTestInfo = __split_buffer_size_layout<
    __split_buffer<shared_ptr<ParameterizedTestSuiteInfoTestInfo<RandomNumberGeneratorTest, i32>>>,
    shared_ptr<ParameterizedTestSuiteInfoTestInfo<RandomNumberGeneratorTest, i32>>,
>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutTestInfo_2 = __split_buffer_size_layout<
    __split_buffer<
        shared_ptr<ParameterizedTestSuiteInfoTestInfo<BytecodeVerifierForbiddenRuntimeFunctionTest, FunctionId>>,
    >,
    shared_ptr<ParameterizedTestSuiteInfoTestInfo<BytecodeVerifierForbiddenRuntimeFunctionTest, FunctionId>>,
>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutTestInfo_3 = __split_buffer_size_layout<
    __split_buffer<shared_ptr<ParameterizedTestSuiteInfoTestInfo<ExperimentalFlagImplicationTest, FlagAndName>>>,
    shared_ptr<ParameterizedTestSuiteInfoTestInfo<ExperimentalFlagImplicationTest, FlagAndName>>,
>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutTestInfo_4 = __split_buffer_size_layout<
    __split_buffer<shared_ptr<ParameterizedTestSuiteInfoTestInfo<MicrotaskQueueTest, MicrotaskQueueTestConfig>>>,
    shared_ptr<ParameterizedTestSuiteInfoTestInfo<MicrotaskQueueTest, MicrotaskQueueTestConfig>>,
>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutTestInfo_5 = __split_buffer_size_layout<
    __split_buffer<shared_ptr<ParameterizedTestSuiteInfoTestInfo<SlotConstraintTest, TupleParameterType>>>,
    shared_ptr<ParameterizedTestSuiteInfoTestInfo<SlotConstraintTest, TupleParameterType>>,
>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutTestInfo_6 = __split_buffer_size_layout<
    __split_buffer<shared_ptr<ParameterizedTestSuiteInfoTestInfo<CommonSharedOperatorTest, SharedOperator>>>,
    shared_ptr<ParameterizedTestSuiteInfoTestInfo<CommonSharedOperatorTest, SharedOperator>>,
>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutTestInfo_7 = __split_buffer_size_layout<
    __split_buffer<
        shared_ptr<ParameterizedTestSuiteInfoTestInfo<JSSharedOperatorTest, js_operator_unittest::SharedOperator>>,
    >,
    shared_ptr<ParameterizedTestSuiteInfoTestInfo<JSSharedOperatorTest, js_operator_unittest::SharedOperator>>,
>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutTestInfo_8 = __split_buffer_size_layout<
    __split_buffer<
        shared_ptr<ParameterizedTestSuiteInfoTestInfo<MachineLoadOperatorTest, TupleMachineRepresentationMachineType>>,
    >,
    shared_ptr<ParameterizedTestSuiteInfoTestInfo<MachineLoadOperatorTest, TupleMachineRepresentationMachineType>>,
>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutTestInfo_9 = __split_buffer_size_layout<
    __split_buffer<
        shared_ptr<
            ParameterizedTestSuiteInfoTestInfo<
                MachineStoreOperatorTest,
                TupleMachineRepresentationMachineRepresentation,
            >,
        >,
    >,
    shared_ptr<
        ParameterizedTestSuiteInfoTestInfo<MachineStoreOperatorTest, TupleMachineRepresentationMachineRepresentation>,
    >,
>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutTestInfo_10 = __split_buffer_size_layout<
    __split_buffer<shared_ptr<ParameterizedTestSuiteInfoTestInfo<SimplifiedElementAccessOperatorTest, ElementAccess>>>,
    shared_ptr<ParameterizedTestSuiteInfoTestInfo<SimplifiedElementAccessOperatorTest, ElementAccess>>,
>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutTestInfo_11 = __split_buffer_size_layout<
    __split_buffer<shared_ptr<ParameterizedTestSuiteInfoTestInfo<SimplifiedPureOperatorTest, PureOperator>>>,
    shared_ptr<ParameterizedTestSuiteInfoTestInfo<SimplifiedPureOperatorTest, PureOperator>>,
>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutTestInfo_12 = __split_buffer_size_layout<
    __split_buffer<shared_ptr<ParameterizedTestSuiteInfoTestInfo<LoopUnrollingAnalyzerSmallLoopTest, BoundedLoop>>>,
    shared_ptr<ParameterizedTestSuiteInfoTestInfo<LoopUnrollingAnalyzerSmallLoopTest, BoundedLoop>>,
>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutTestInfo_13 = __split_buffer_size_layout<
    __split_buffer<
        shared_ptr<ParameterizedTestSuiteInfoTestInfo<LoopUnrollingAnalyzerPartialUnrollTest, BoundedPartialLoop>>,
    >,
    shared_ptr<ParameterizedTestSuiteInfoTestInfo<LoopUnrollingAnalyzerPartialUnrollTest, BoundedPartialLoop>>,
>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutTestInfo_14 = __split_buffer_size_layout<
    SplitBufferTestInfo,
    shared_ptr<
        ParameterizedTestSuiteInfoTestInfo<TurboshaftInstructionSelectorTestWithParam<MachineType>, MachineType>,
    >,
>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutTestInfo_15 = __split_buffer_size_layout<
    __split_buffer<
        shared_ptr<
            ParameterizedTestSuiteInfoTestInfo<TurboshaftInstructionSelectorChangeUint32ToUint64Test, BinaryOperation>,
        >,
    >,
    shared_ptr<
        ParameterizedTestSuiteInfoTestInfo<TurboshaftInstructionSelectorChangeUint32ToUint64Test, BinaryOperation>,
    >,
>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutTestInfo_16 = __split_buffer_size_layout<
    __split_buffer<
        shared_ptr<
            ParameterizedTestSuiteInfoTestInfo<
                TurboshaftInstructionSelectorChangeInt32ToInt64Test,
                LoadWithToInt64Extension,
            >,
        >,
    >,
    shared_ptr<
        ParameterizedTestSuiteInfoTestInfo<
            TurboshaftInstructionSelectorChangeInt32ToInt64Test,
            LoadWithToInt64Extension,
        >,
    >,
>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutTestInfo_17 = __split_buffer_size_layout<
    __split_buffer<
        shared_ptr<
            ParameterizedTestSuiteInfoTestInfo<TurboshaftInstructionSelectorElidedChangeUint32ToUint64Test, MachInst2>,
        >,
    >,
    shared_ptr<
        ParameterizedTestSuiteInfoTestInfo<TurboshaftInstructionSelectorElidedChangeUint32ToUint64Test, MachInst2>,
    >,
>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutTestInfo_18 = __split_buffer_size_layout<
    __split_buffer<
        shared_ptr<ParameterizedTestSuiteInfoTestInfo<TurboshaftInstructionSelectorMemoryAccessTest, MemoryAccess>>,
    >,
    shared_ptr<ParameterizedTestSuiteInfoTestInfo<TurboshaftInstructionSelectorMemoryAccessTest, MemoryAccess>>,
>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutTestInfo_19 = __split_buffer_size_layout<
    __split_buffer<
        shared_ptr<ParameterizedTestSuiteInfoTestInfo<TurboshaftInstructionSelectorAddSub128Test, AddOrSub128>>,
    >,
    shared_ptr<ParameterizedTestSuiteInfoTestInfo<TurboshaftInstructionSelectorAddSub128Test, AddOrSub128>>,
>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutTestInfo_20 = __split_buffer_size_layout<
    __split_buffer<
        shared_ptr<ParameterizedTestSuiteInfoTestInfo<TurboshaftInstructionSelectorSIMDArchShuffleTest, ArchShuffle>>,
    >,
    shared_ptr<ParameterizedTestSuiteInfoTestInfo<TurboshaftInstructionSelectorSIMDArchShuffleTest, ArchShuffle>>,
>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutTestInfo_21 = __split_buffer_size_layout<
    __split_buffer<
        shared_ptr<
            ParameterizedTestSuiteInfoTestInfo<TurboshaftInstructionSelectorBranchIfOverflowTest, OverflowBinopOp>,
        >,
    >,
    shared_ptr<ParameterizedTestSuiteInfoTestInfo<TurboshaftInstructionSelectorBranchIfOverflowTest, OverflowBinopOp>>,
>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutTestInfo_22 = __split_buffer_size_layout<
    __split_buffer<
        shared_ptr<
            ParameterizedTestSuiteInfoTestInfo<
                TurboshaftInstructionSelectorSIMDShuffleWithZeroInputTest,
                ShuffleWithZeroInput,
            >,
        >,
    >,
    shared_ptr<
        ParameterizedTestSuiteInfoTestInfo<
            TurboshaftInstructionSelectorSIMDShuffleWithZeroInputTest,
            ShuffleWithZeroInput,
        >,
    >,
>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutTestInfo_23 = __split_buffer_size_layout<
    __split_buffer<
        shared_ptr<
            ParameterizedTestSuiteInfoTestInfo<TurboshaftInstructionSelectorSIMDSwizzleConstantTest, SwizzleConstants>,
        >,
    >,
    shared_ptr<
        ParameterizedTestSuiteInfoTestInfo<TurboshaftInstructionSelectorSIMDSwizzleConstantTest, SwizzleConstants>,
    >,
>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutTestInfo_24 = __split_buffer_size_layout<
    __split_buffer<shared_ptr<ParameterizedTestSuiteInfoTestInfo<BytecodeGeneratorTest, path>>>,
    shared_ptr<ParameterizedTestSuiteInfoTestInfo<BytecodeGeneratorTest, path>>,
>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutTestInfo_25 = __split_buffer_size_layout<
    __split_buffer<shared_ptr<ParameterizedTestSuiteInfoTestInfo<SourcePositionTest, TupleI32TestCaseData>>>,
    shared_ptr<ParameterizedTestSuiteInfoTestInfo<SourcePositionTest, TupleI32TestCaseData>>,
>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutTestInfo_26 = __split_buffer_size_layout<
    __split_buffer<shared_ptr<ParameterizedTestSuiteInfoTestInfoFunctionBodyDecoderTestAtomicInvalid>>,
    shared_ptr<ParameterizedTestSuiteInfoTestInfoFunctionBodyDecoderTestAtomicInvalid>,
>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutTestInfo_27 = __split_buffer_size_layout<
    __split_buffer<
        shared_ptr<
            ParameterizedTestSuiteInfoTestInfo<
                FunctionBodyDecoderTestAtomicInvalidPacked,
                TupleValueTypeSharedFlagSharedFlagTag,
            >,
        >,
    >,
    shared_ptr<
        ParameterizedTestSuiteInfoTestInfo<
            FunctionBodyDecoderTestAtomicInvalidPacked,
            TupleValueTypeSharedFlagSharedFlagTag,
        >,
    >,
>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutTestInfo_28 = __split_buffer_size_layout<
    __split_buffer<shared_ptr<ParameterizedTestSuiteInfoTestInfoFunctionBodyDecoderTestAtomicRMWInvalid>>,
    shared_ptr<ParameterizedTestSuiteInfoTestInfoFunctionBodyDecoderTestAtomicRMWInvalid>,
>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutTestInfo_29 = __split_buffer_size_layout<
    __split_buffer<
        shared_ptr<ParameterizedTestSuiteInfoTestInfo<FunctionBodyDecoderTestOnBothMemoryTypes, AddressType>>,
    >,
    shared_ptr<ParameterizedTestSuiteInfoTestInfo<FunctionBodyDecoderTestOnBothMemoryTypes, AddressType>>,
>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutTestInfo_30 = __split_buffer_size_layout<
    __split_buffer<shared_ptr<ParameterizedTestSuiteInfoTestInfo<FunctionBodyDecoderTestTable64, AddressType>>>,
    shared_ptr<ParameterizedTestSuiteInfoTestInfo<FunctionBodyDecoderTestTable64, AddressType>>,
>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutTestInfo_31 = __split_buffer_size_layout<
    __split_buffer<
        shared_ptr<
            ParameterizedTestSuiteInfoTestInfo<ParameterizedMemoryProtectionTestWithSignalHandling, TupleBoolBool>,
        >,
    >,
    shared_ptr<ParameterizedTestSuiteInfoTestInfo<ParameterizedMemoryProtectionTestWithSignalHandling, TupleBoolBool>>,
>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutTestInfo_32 = __split_buffer_size_layout<
    __split_buffer<shared_ptr<ParameterizedTestSuiteInfoTestInfo<TrapHandlerTest, TrapHandlerStyle>>>,
    shared_ptr<ParameterizedTestSuiteInfoTestInfo<TrapHandlerTest, TrapHandlerStyle>>,
>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutTestInfo_33 = __split_buffer_size_layout<
    __split_buffer<shared_ptr<ParameterizedTestSuiteInfoTestInfo<WasmUseCounterTest, CompileType>>>,
    shared_ptr<ParameterizedTestSuiteInfoTestInfo<WasmUseCounterTest, CompileType>>,
>;

#[cfg(feature = "shell")]
pub type SplitBufferSizeLayoutAsyncHooksWrap =
    __split_buffer_size_layout<__split_buffer<shared_ptr<AsyncHooksWrap>>, shared_ptr<AsyncHooksWrap>>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutBackingStore =
    __split_buffer_size_layout<__split_buffer<shared_ptr<BackingStore>>, shared_ptr<BackingStore>>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutValueGlobal =
    __split_buffer_size_layout<__split_buffer<shared_ptr<Global<Value>>>, shared_ptr<Global<Value>>>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutBackingStore_2 = __split_buffer_size_layout<
    __split_buffer<shared_ptr<backing_store::BackingStore>>,
    shared_ptr<backing_store::BackingStore>,
>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutNativeModuleSharedPtr =
    __split_buffer_size_layout<__split_buffer<shared_ptr<NativeModule>>, shared_ptr<NativeModule>>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutSectionBuffer =
    __split_buffer_size_layout<__split_buffer<shared_ptr<SectionBuffer>>, shared_ptr<SectionBuffer>>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutAsyncStackTrace =
    __split_buffer_size_layout<__split_buffer<shared_ptr<AsyncStackTrace>>, shared_ptr<AsyncStackTrace>>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutV8DebuggerScriptSharedPtr =
    __split_buffer_size_layout<__split_buffer<shared_ptr<V8DebuggerScript>>, shared_ptr<V8DebuggerScript>>;

pub type SplitBufferSizeLayoutI8Span =
    __split_buffer_size_layout<__split_buffer<span<i8, *const i8>>, span<i8, *const i8>>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutCopyableAnyTupleAllocator = __split_buffer_size_layout<
    SplitBufferCopyableAnyTuple,
    tuple_4<CopyableAny, CopyableAny, CopyableAny, CopyableAny>,
>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutCopyableAnyTupleAllocatorTuple = __split_buffer_size_layout<
    __split_buffer<tuple<CopyableAny, CopyableAny, CopyableAny>>,
    tuple<CopyableAny, CopyableAny, CopyableAny>,
>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutElementOfImplCorpusTypeAllocatorTupleElementOfImplCorpusTypeTupleCopyableAny =
    __split_buffer_size_layout<
        __split_buffer<tuple<ElementOfImplCorpusType, CopyableAny, CopyableAny>>,
        tuple<ElementOfImplCorpusType, CopyableAny, CopyableAny>,
    >;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutElementOfImplCorpusTypeAllocatorTupleCopyableAny = __split_buffer_size_layout<
    SplitBufferElementOfImplCorpusTypeTupleAllocatorCopyableAny,
    tuple_4<ElementOfImplCorpusType, ElementOfImplCorpusType, CopyableAny, CopyableAny>,
>;

pub type SplitBufferSizeLayoutElementOfImplCorpusTypeAllocatorTupleElementOfImplCorpusType = __split_buffer_size_layout<
    SplitBufferElementOfImplCorpusTypeTupleAllocatorElementOfImplCorpusType,
    tuple_4<ElementOfImplCorpusType, ElementOfImplCorpusType, ElementOfImplCorpusType, u8>,
>;

pub type SplitBufferSizeLayoutElementOfImplCorpusTypeAllocatorTupleU8 = __split_buffer_size_layout<
    __split_buffer<tuple_13<ElementOfImplCorpusType, u8, bool>>,
    tuple_13<ElementOfImplCorpusType, u8, bool>,
>;

pub type SplitBufferSizeLayoutElementOfImplCorpusTypeAllocatorTupleElementOfImplCorpusTypeTupleElementOfImplCorpusType =
    __split_buffer_size_layout<
        __split_buffer<tuple<ElementOfImplCorpusType, ElementOfImplCorpusType, u8>>,
        tuple<ElementOfImplCorpusType, ElementOfImplCorpusType, u8>,
    >;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutASTNode = __split_buffer_size_layout<
    __split_buffer<tuple<ASTNode, CopyableAny, CopyableAny>>,
    tuple<ASTNode, CopyableAny, CopyableAny>,
>;

pub type SplitBufferSizeLayoutI32TupleTuple =
    __split_buffer_size_layout<__split_buffer<tuple<i32, i32, tuple_1_3>>, tuple<i32, i32, tuple_1_3>>;

pub type SplitBufferSizeLayoutI32TupleArray =
    __split_buffer_size_layout<__split_buffer<TupleArray<array<i32, 4>>>, TupleArray<array<i32, 4>>>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutCopyableAnyListTuple =
    __split_buffer_size_layout<SplitBufferCopyableAnyList, TupleList<list<CopyableAny, allocator<CopyableAny>>>>;

pub type SplitBufferSizeLayoutI32TupleList =
    __split_buffer_size_layout<SplitBufferI32List, TupleListList<list<i32, allocator<i32>>>>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutStringTuple = __split_buffer_size_layout<
    SplitBufferString,
    TupleList<list<TupleStringBasicStringCopyableAny, allocator<TupleStringBasicStringCopyableAny>>>,
>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutElementOfImplCorpusTypeVariantList_2 = __split_buffer_size_layout<
    SplitBufferElementOfImplCorpusTypeTupleVariant,
    TupleListList<list<TupleElementOfImplCorpusTypeVariant, allocator<TupleElementOfImplCorpusTypeVariant>>>,
>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutVariantVariant = __split_buffer_size_layout<
    SplitBufferVariant,
    TupleList<list<TupleElementOfImplCorpusTypeVariantVariant, allocator<TupleElementOfImplCorpusTypeVariantVariant>>>,
>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutTupleListList =
    __split_buffer_size_layout<SplitBufferTuple, TupleList<list<VariantVariant, allocator<VariantVariant>>>>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutCopyableAnyTupleTuple =
    __split_buffer_size_layout<__split_buffer<TupleTuple<TupleCopyableAny>>, TupleTuple<TupleCopyableAny>>;

pub type SplitBufferSizeLayoutElementOfImplCorpusTypeTuple =
    __split_buffer_size_layout<__split_buffer<TupleTuple<tuple_1_4>>, TupleTuple<tuple_1_4>>;

pub type SplitBufferSizeLayoutU32Tuple =
    __split_buffer_size_layout<__split_buffer<tuple<u32, u32, u32>>, tuple<u32, u32, u32>>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutFlagPtr =
    __split_buffer_size_layout<__split_buffer<tuple_2<*mut Flag, *mut Flag>>, tuple_2<*mut Flag, *mut Flag>>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutHeapObjectTagged = __split_buffer_size_layout<
    __split_buffer<tuple<TaggedHeapObject, SlotType, usize>>,
    tuple<TaggedHeapObject, SlotType, usize>,
>;

#[cfg(feature = "cctest")]
pub type SplitBufferSizeLayoutMockTraceObject = __split_buffer_size_layout<
    __split_buffer<unique_ptr<MockTraceObject, default_delete<MockTraceObject>>>,
    unique_ptr<MockTraceObject, default_delete<MockTraceObject>>,
>;

#[cfg(feature = "cctest")]
pub type SplitBufferSizeLayoutApiTestFuzzer = __split_buffer_size_layout<
    __split_buffer<unique_ptr<ApiTestFuzzer, default_delete<ApiTestFuzzer>>>,
    unique_ptr<ApiTestFuzzer, default_delete<ApiTestFuzzer>>,
>;

#[cfg(feature = "benchmarks")]
pub type SplitBufferSizeLayoutBenchmark = __split_buffer_size_layout<
    __split_buffer<unique_ptr<Benchmark, default_delete<Benchmark>>>,
    unique_ptr<Benchmark, default_delete<Benchmark>>,
>;

pub type SplitBufferSizeLayoutI8Array =
    __split_buffer_size_layout<__split_buffer<UniquePtrArray_2<[i8; 0], *mut i8>>, UniquePtrArray_2<[i8; 0], *mut i8>>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutCustomSpaceBase = __split_buffer_size_layout<
    __split_buffer<unique_ptr<CustomSpaceBase, default_delete<CustomSpaceBase>>>,
    unique_ptr<CustomSpaceBase, default_delete<CustomSpaceBase>>,
>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutBaseSpace = __split_buffer_size_layout<
    __split_buffer<unique_ptr<BaseSpace, default_delete<BaseSpace>>>,
    unique_ptr<BaseSpace, default_delete<BaseSpace>>,
>;

#[cfg(feature = "redline")]
pub type SplitBufferSizeLayoutGenerator = __split_buffer_size_layout<
    __split_buffer<unique_ptr<Generator, default_delete<Generator>>>,
    unique_ptr<Generator, default_delete<Generator>>,
>;

#[cfg(feature = "redline")]
pub type SplitBufferSizeLayoutMutator = __split_buffer_size_layout<
    __split_buffer<unique_ptr<Mutator, default_delete<Mutator>>>,
    unique_ptr<Mutator, default_delete<Mutator>>,
>;

#[cfg(feature = "redline")]
pub type SplitBufferSizeLayoutReducer = __split_buffer_size_layout<
    __split_buffer<unique_ptr<Reducer, default_delete<Reducer>>>,
    unique_ptr<Reducer, default_delete<Reducer>>,
>;

#[cfg(feature = "redline")]
pub type SplitBufferSizeLayoutWorker = __split_buffer_size_layout<
    __split_buffer<unique_ptr<Worker, default_delete<Worker>>>,
    unique_ptr<Worker, default_delete<Worker>>,
>;

pub type SplitBufferSizeLayoutU8UniquePtr =
    __split_buffer_size_layout<__split_buffer<UniquePtrArray_2<[u8; 0], *mut u8>>, UniquePtrArray_2<[u8; 0], *mut u8>>;

pub type SplitBufferSizeLayoutU32UniquePtr = __split_buffer_size_layout<
    __split_buffer<unique_ptr<u32, default_delete<u32>>>,
    unique_ptr<u32, default_delete<u32>>,
>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutDeserializeThread = __split_buffer_size_layout<
    __split_buffer<unique_ptr<DeserializeThread, default_delete<DeserializeThread>>>,
    unique_ptr<DeserializeThread, default_delete<DeserializeThread>>,
>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutEmbedderGraphNode = __split_buffer_size_layout<
    __split_buffer<unique_ptr<EmbedderGraphNode, default_delete<EmbedderGraphNode>>>,
    unique_ptr<EmbedderGraphNode, default_delete<EmbedderGraphNode>>,
>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutMergeThread = __split_buffer_size_layout<
    __split_buffer<unique_ptr<MergeThread, default_delete<MergeThread>>>,
    unique_ptr<MergeThread, default_delete<MergeThread>>,
>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutCachedData = __split_buffer_size_layout<
    __split_buffer<unique_ptr<CachedData, default_delete<CachedData>>>,
    unique_ptr<CachedData, default_delete<CachedData>>,
>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutConsumeCodeCacheTask = __split_buffer_size_layout<
    __split_buffer<unique_ptr<ConsumeCodeCacheTask, default_delete<ConsumeCodeCacheTask>>>,
    unique_ptr<ConsumeCodeCacheTask, default_delete<ConsumeCodeCacheTask>>,
>;

#[cfg(feature = "shell")]
pub type SplitBufferSizeLayoutSerializationData = __split_buffer_size_layout<
    __split_buffer<unique_ptr<SerializationData, default_delete<SerializationData>>>,
    unique_ptr<SerializationData, default_delete<SerializationData>>,
>;

pub type SplitBufferSizeLayoutTask = __split_buffer_size_layout<
    __split_buffer<unique_ptr<Task, default_delete<Task>>>,
    unique_ptr<Task, default_delete<Task>>,
>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutConcurrentAllocationThread = __split_buffer_size_layout<
    __split_buffer<unique_ptr<ConcurrentAllocationThread, default_delete<ConcurrentAllocationThread>>>,
    unique_ptr<ConcurrentAllocationThread, default_delete<ConcurrentAllocationThread>>,
>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutIdentityMapOnClientThread = __split_buffer_size_layout<
    __split_buffer<unique_ptr<IdentityMapOnClientThread, default_delete<IdentityMapOnClientThread>>>,
    unique_ptr<IdentityMapOnClientThread, default_delete<IdentityMapOnClientThread>>,
>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutInfiniteLooperThread = __split_buffer_size_layout<
    __split_buffer<unique_ptr<InfiniteLooperThread, default_delete<InfiniteLooperThread>>>,
    unique_ptr<InfiniteLooperThread, default_delete<InfiniteLooperThread>>,
>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutLargeObjectConcurrentAllocationThread = __split_buffer_size_layout<
    __split_buffer<
        unique_ptr<LargeObjectConcurrentAllocationThread, default_delete<LargeObjectConcurrentAllocationThread>>,
    >,
    unique_ptr<LargeObjectConcurrentAllocationThread, default_delete<LargeObjectConcurrentAllocationThread>>,
>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutParallelItem = __split_buffer_size_layout<
    __split_buffer<unique_ptr<ParallelItem, default_delete<ParallelItem>>>,
    unique_ptr<ParallelItem, default_delete<ParallelItem>>,
>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutSharedFixedArrayAllocationThread = __split_buffer_size_layout<
    __split_buffer<unique_ptr<SharedFixedArrayAllocationThread, default_delete<SharedFixedArrayAllocationThread>>>,
    unique_ptr<SharedFixedArrayAllocationThread, default_delete<SharedFixedArrayAllocationThread>>,
>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutSharedLargeOldSpaceAllocationThread = __split_buffer_size_layout<
    __split_buffer<
        unique_ptr<SharedLargeOldSpaceAllocationThread, default_delete<SharedLargeOldSpaceAllocationThread>>,
    >,
    unique_ptr<SharedLargeOldSpaceAllocationThread, default_delete<SharedLargeOldSpaceAllocationThread>>,
>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutSharedMapSpaceAllocationThread = __split_buffer_size_layout<
    __split_buffer<unique_ptr<SharedMapSpaceAllocationThread, default_delete<SharedMapSpaceAllocationThread>>>,
    unique_ptr<SharedMapSpaceAllocationThread, default_delete<SharedMapSpaceAllocationThread>>,
>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutSharedOldSpaceAllocationThread = __split_buffer_size_layout<
    __split_buffer<unique_ptr<SharedOldSpaceAllocationThread, default_delete<SharedOldSpaceAllocationThread>>>,
    unique_ptr<SharedOldSpaceAllocationThread, default_delete<SharedOldSpaceAllocationThread>>,
>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutSharedTrustedLargeObjectSpaceAllocationThread = __split_buffer_size_layout<
    __split_buffer<
        unique_ptr<
            SharedTrustedLargeObjectSpaceAllocationThread,
            default_delete<SharedTrustedLargeObjectSpaceAllocationThread>,
        >,
    >,
    unique_ptr<
        SharedTrustedLargeObjectSpaceAllocationThread,
        default_delete<SharedTrustedLargeObjectSpaceAllocationThread>,
    >,
>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutSharedTrustedSpaceAllocationThread = __split_buffer_size_layout<
    __split_buffer<unique_ptr<SharedTrustedSpaceAllocationThread, default_delete<SharedTrustedSpaceAllocationThread>>>,
    unique_ptr<SharedTrustedSpaceAllocationThread, default_delete<SharedTrustedSpaceAllocationThread>>,
>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutTrustedToSharedTrustedPointerOnClient = __split_buffer_size_layout<
    __split_buffer<
        unique_ptr<TrustedToSharedTrustedPointerOnClient, default_delete<TrustedToSharedTrustedPointerOnClient>>,
    >,
    unique_ptr<TrustedToSharedTrustedPointerOnClient, default_delete<TrustedToSharedTrustedPointerOnClient>>,
>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutTaskState = __split_buffer_size_layout<
    __split_buffer<unique_ptr<TaskState, default_delete<TaskState>>>,
    unique_ptr<TaskState, default_delete<TaskState>>,
>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutCpuProfile = __split_buffer_size_layout<
    __split_buffer<unique_ptr<CpuProfile, default_delete<CpuProfile>>>,
    unique_ptr<CpuProfile, default_delete<CpuProfile>>,
>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutEvacuator = __split_buffer_size_layout<
    __split_buffer<unique_ptr<Evacuator, default_delete<Evacuator>>>,
    unique_ptr<Evacuator, default_delete<Evacuator>>,
>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutHeapSnapshot = __split_buffer_size_layout<
    __split_buffer<unique_ptr<HeapSnapshot, default_delete<HeapSnapshot>>>,
    unique_ptr<HeapSnapshot, default_delete<HeapSnapshot>>,
>;

#[cfg(feature = "testing")]
pub type SplitBufferSizeLayoutSetupGlobalTask = __split_buffer_size_layout<
    __split_buffer<unique_ptr<SetupGlobalTask, default_delete<SetupGlobalTask>>>,
    unique_ptr<SetupGlobalTask, default_delete<SetupGlobalTask>>,
>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutScavenger = __split_buffer_size_layout<
    __split_buffer<unique_ptr<Scavenger, default_delete<Scavenger>>>,
    unique_ptr<Scavenger, default_delete<Scavenger>>,
>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutBlockVector = __split_buffer_size_layout<
    __split_buffer<unique_ptr<BlockVector, default_delete<BlockVector>>>,
    unique_ptr<BlockVector, default_delete<BlockVector>>,
>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutTurbofanCompilationJob = __split_buffer_size_layout<
    __split_buffer<unique_ptr<TurbofanCompilationJob, default_delete<TurbofanCompilationJob>>>,
    unique_ptr<TurbofanCompilationJob, default_delete<TurbofanCompilationJob>>,
>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutUpdatingItem = __split_buffer_size_layout<
    __split_buffer<unique_ptr<UpdatingItem, default_delete<UpdatingItem>>>,
    unique_ptr<UpdatingItem, default_delete<UpdatingItem>>,
>;

#[cfg(feature = "builtins")]
pub type SplitBufferSizeLayoutCodeAssemblerLabel = __split_buffer_size_layout<
    __split_buffer<unique_ptr<CodeAssemblerLabel, default_delete<CodeAssemblerLabel>>>,
    unique_ptr<CodeAssemblerLabel, default_delete<CodeAssemblerLabel>>,
>;

#[cfg(feature = "debug_helper")]
pub type SplitBufferSizeLayoutObjectProperty = __split_buffer_size_layout<
    __split_buffer<unique_ptr<ObjectProperty, default_delete<ObjectProperty>>>,
    unique_ptr<ObjectProperty, default_delete<ObjectProperty>>,
>;

#[cfg(feature = "debug_helper")]
pub type SplitBufferSizeLayoutStructProperty = __split_buffer_size_layout<
    __split_buffer<unique_ptr<StructProperty, default_delete<StructProperty>>>,
    unique_ptr<StructProperty, default_delete<StructProperty>>,
>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutIsolateAllocatingThread = __split_buffer_size_layout<
    __split_buffer<unique_ptr<IsolateAllocatingThread, default_delete<IsolateAllocatingThread>>>,
    unique_ptr<IsolateAllocatingThread, default_delete<IsolateAllocatingThread>>,
>;

#[cfg(feature = "torque_base")]
pub type SplitBufferSizeLayoutInstanceTypeTree = __split_buffer_size_layout<
    __split_buffer<unique_ptr<InstanceTypeTree, default_delete<InstanceTypeTree>>>,
    unique_ptr<InstanceTypeTree, default_delete<InstanceTypeTree>>,
>;

#[cfg(feature = "torque_base")]
pub type SplitBufferSizeLayoutAggregateType = __split_buffer_size_layout<
    __split_buffer<unique_ptr<AggregateType, default_delete<AggregateType>>>,
    unique_ptr<AggregateType, default_delete<AggregateType>>,
>;

#[cfg(feature = "torque_base")]
pub type SplitBufferSizeLayoutAstNode = __split_buffer_size_layout<
    __split_buffer<unique_ptr<AstNode, default_delete<AstNode>>>,
    unique_ptr<AstNode, default_delete<AstNode>>,
>;

#[cfg(feature = "torque_base")]
pub type SplitBufferSizeLayoutBitFieldStructType = __split_buffer_size_layout<
    __split_buffer<unique_ptr<BitFieldStructType, default_delete<BitFieldStructType>>>,
    unique_ptr<BitFieldStructType, default_delete<BitFieldStructType>>,
>;

#[cfg(feature = "torque_base")]
pub type SplitBufferSizeLayoutDeclarable = __split_buffer_size_layout<
    __split_buffer<unique_ptr<Declarable, default_delete<Declarable>>>,
    unique_ptr<Declarable, default_delete<Declarable>>,
>;

#[cfg(feature = "torque_base")]
pub type SplitBufferSizeLayoutNamespace = __split_buffer_size_layout<
    __split_buffer<unique_ptr<Namespace, default_delete<Namespace>>>,
    unique_ptr<Namespace, default_delete<Namespace>>,
>;

#[cfg(feature = "torque_base")]
pub type SplitBufferSizeLayoutRule = __split_buffer_size_layout<
    __split_buffer<unique_ptr<Rule, default_delete<Rule>>>,
    unique_ptr<Rule, default_delete<Rule>>,
>;

#[cfg(feature = "torque_base")]
pub type SplitBufferSizeLayoutSymbol = __split_buffer_size_layout<
    __split_buffer<unique_ptr<Symbol, default_delete<Symbol>>>,
    unique_ptr<Symbol, default_delete<Symbol>>,
>;

#[cfg(feature = "torque_base")]
pub type SplitBufferSizeLayoutTypeUniquePtr = __split_buffer_size_layout<
    __split_buffer<unique_ptr<Type, default_delete<Type>>>,
    unique_ptr<Type, default_delete<Type>>,
>;

#[cfg(feature = "builtins")]
pub type SplitBufferSizeLayoutBlock = __split_buffer_size_layout<
    __split_buffer<unique_ptr<Block, default_delete<Block>>>,
    unique_ptr<Block, default_delete<Block>>,
>;

#[cfg(feature = "builtins")]
pub type SplitBufferSizeLayoutHandler = __split_buffer_size_layout<
    __split_buffer<unique_ptr<Handler, default_delete<Handler>>>,
    unique_ptr<Handler, default_delete<Handler>>,
>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutQueueImpl = __split_buffer_size_layout<
    __split_buffer<unique_ptr<QueueImpl, default_delete<QueueImpl>>>,
    unique_ptr<QueueImpl, default_delete<QueueImpl>>,
>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutAsyncCompileJob = __split_buffer_size_layout<
    __split_buffer<unique_ptr<AsyncCompileJob, default_delete<AsyncCompileJob>>>,
    unique_ptr<AsyncCompileJob, default_delete<AsyncCompileJob>>,
>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutCompilationEventCallback = __split_buffer_size_layout<
    __split_buffer<unique_ptr<CompilationEventCallback, default_delete<CompilationEventCallback>>>,
    unique_ptr<CompilationEventCallback, default_delete<CompilationEventCallback>>,
>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutStackMemory = __split_buffer_size_layout<
    __split_buffer<unique_ptr<StackMemory, default_delete<StackMemory>>>,
    unique_ptr<StackMemory, default_delete<StackMemory>>,
>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutWasmCode = __split_buffer_size_layout<
    __split_buffer<unique_ptr<WasmCode, default_delete<WasmCode>>>,
    unique_ptr<WasmCode, default_delete<WasmCode>>,
>;

#[cfg(feature = "tests")]
pub type SplitBufferSizeLayoutWasmFunctionCompiler = __split_buffer_size_layout<
    __split_buffer<unique_ptr<WasmFunctionCompiler, default_delete<WasmFunctionCompiler>>>,
    unique_ptr<WasmFunctionCompiler, default_delete<WasmFunctionCompiler>>,
>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutWorkerThread = __split_buffer_size_layout<
    __split_buffer<
        unique_ptr<
            DefaultWorkerThreadsTaskRunnerWorkerThread,
            default_delete<DefaultWorkerThreadsTaskRunnerWorkerThread>,
        >,
    >,
    unique_ptr<DefaultWorkerThreadsTaskRunnerWorkerThread, default_delete<DefaultWorkerThreadsTaskRunnerWorkerThread>>,
>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutTraceBufferChunk = __split_buffer_size_layout<
    __split_buffer<unique_ptr<TraceBufferChunk, default_delete<TraceBufferChunk>>>,
    unique_ptr<TraceBufferChunk, default_delete<TraceBufferChunk>>,
>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutV8DebuggerScriptUniquePtr = __split_buffer_size_layout<
    __split_buffer<unique_ptr<V8DebuggerScript, default_delete<V8DebuggerScript>>>,
    unique_ptr<V8DebuggerScript, default_delete<V8DebuggerScript>>,
>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutV8InspectorSessionInspectable = __split_buffer_size_layout<
    __split_buffer<unique_ptr<V8InspectorSessionInspectable, default_delete<V8InspectorSessionInspectable>>>,
    unique_ptr<V8InspectorSessionInspectable, default_delete<V8InspectorSessionInspectable>>,
>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutSearchMatch = __split_buffer_size_layout<
    __split_buffer<unique_ptr<SearchMatch, default_delete<SearchMatch>>>,
    unique_ptr<SearchMatch, default_delete<SearchMatch>>,
>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutBreakLocation = __split_buffer_size_layout<
    __split_buffer<unique_ptr<BreakLocation, default_delete<BreakLocation>>>,
    unique_ptr<BreakLocation, default_delete<BreakLocation>>,
>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutCallFrame = __split_buffer_size_layout<
    __split_buffer<unique_ptr<CallFrame, default_delete<CallFrame>>>,
    unique_ptr<CallFrame, default_delete<CallFrame>>,
>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutDebugSymbols = __split_buffer_size_layout<
    __split_buffer<unique_ptr<DebugSymbols, default_delete<DebugSymbols>>>,
    unique_ptr<DebugSymbols, default_delete<DebugSymbols>>,
>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutLocation = __split_buffer_size_layout<
    __split_buffer<unique_ptr<Location, default_delete<Location>>>,
    unique_ptr<Location, default_delete<Location>>,
>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutLocationRange = __split_buffer_size_layout<
    __split_buffer<unique_ptr<LocationRange, default_delete<LocationRange>>>,
    unique_ptr<LocationRange, default_delete<LocationRange>>,
>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutResolvedBreakpoint = __split_buffer_size_layout<
    __split_buffer<unique_ptr<ResolvedBreakpoint, default_delete<ResolvedBreakpoint>>>,
    unique_ptr<ResolvedBreakpoint, default_delete<ResolvedBreakpoint>>,
>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutScope = __split_buffer_size_layout<
    __split_buffer<unique_ptr<Scope, default_delete<Scope>>>,
    unique_ptr<Scope, default_delete<Scope>>,
>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutScriptPosition = __split_buffer_size_layout<
    __split_buffer<unique_ptr<ScriptPosition, default_delete<ScriptPosition>>>,
    unique_ptr<ScriptPosition, default_delete<ScriptPosition>>,
>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutSearchMatch_2 = __split_buffer_size_layout<
    __split_buffer<unique_ptr<Debugger::SearchMatch, default_delete<Debugger::SearchMatch>>>,
    unique_ptr<Debugger::SearchMatch, default_delete<Debugger::SearchMatch>>,
>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutCollectGarbageCallback = __split_buffer_size_layout<
    __split_buffer<unique_ptr<CollectGarbageCallback, default_delete<CollectGarbageCallback>>>,
    unique_ptr<CollectGarbageCallback, default_delete<CollectGarbageCallback>>,
>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutSamplingHeapProfileNode = __split_buffer_size_layout<
    __split_buffer<unique_ptr<SamplingHeapProfileNode, default_delete<SamplingHeapProfileNode>>>,
    unique_ptr<SamplingHeapProfileNode, default_delete<SamplingHeapProfileNode>>,
>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutSamplingHeapProfileSample = __split_buffer_size_layout<
    __split_buffer<unique_ptr<SamplingHeapProfileSample, default_delete<SamplingHeapProfileSample>>>,
    unique_ptr<SamplingHeapProfileSample, default_delete<SamplingHeapProfileSample>>,
>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutCoverageRange = __split_buffer_size_layout<
    __split_buffer<unique_ptr<CoverageRange, default_delete<CoverageRange>>>,
    unique_ptr<CoverageRange, default_delete<CoverageRange>>,
>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutFunctionCoverage = __split_buffer_size_layout<
    __split_buffer<unique_ptr<FunctionCoverage, default_delete<FunctionCoverage>>>,
    unique_ptr<FunctionCoverage, default_delete<FunctionCoverage>>,
>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutPositionTickInfo = __split_buffer_size_layout<
    __split_buffer<unique_ptr<PositionTickInfo, default_delete<PositionTickInfo>>>,
    unique_ptr<PositionTickInfo, default_delete<PositionTickInfo>>,
>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutProfileNode = __split_buffer_size_layout<
    __split_buffer<unique_ptr<ProfileNode, default_delete<ProfileNode>>>,
    unique_ptr<ProfileNode, default_delete<ProfileNode>>,
>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutScriptCoverage = __split_buffer_size_layout<
    __split_buffer<unique_ptr<ScriptCoverage, default_delete<ScriptCoverage>>>,
    unique_ptr<ScriptCoverage, default_delete<ScriptCoverage>>,
>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutCallArgument = __split_buffer_size_layout<
    __split_buffer<unique_ptr<CallArgument, default_delete<CallArgument>>>,
    unique_ptr<CallArgument, default_delete<CallArgument>>,
>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutCallFrame_2 = __split_buffer_size_layout<
    __split_buffer<unique_ptr<Runtime::CallFrame, default_delete<Runtime::CallFrame>>>,
    unique_ptr<Runtime::CallFrame, default_delete<Runtime::CallFrame>>,
>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutEntryPreview = __split_buffer_size_layout<
    __split_buffer<unique_ptr<EntryPreview, default_delete<EntryPreview>>>,
    unique_ptr<EntryPreview, default_delete<EntryPreview>>,
>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutInternalPropertyDescriptor = __split_buffer_size_layout<
    __split_buffer<unique_ptr<InternalPropertyDescriptor, default_delete<InternalPropertyDescriptor>>>,
    unique_ptr<InternalPropertyDescriptor, default_delete<InternalPropertyDescriptor>>,
>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutPrivatePropertyDescriptor = __split_buffer_size_layout<
    __split_buffer<unique_ptr<PrivatePropertyDescriptor, default_delete<PrivatePropertyDescriptor>>>,
    unique_ptr<PrivatePropertyDescriptor, default_delete<PrivatePropertyDescriptor>>,
>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutPropertyDescriptor = __split_buffer_size_layout<
    __split_buffer<unique_ptr<PropertyDescriptor, default_delete<PropertyDescriptor>>>,
    unique_ptr<PropertyDescriptor, default_delete<PropertyDescriptor>>,
>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutPropertyPreview = __split_buffer_size_layout<
    __split_buffer<unique_ptr<PropertyPreview, default_delete<PropertyPreview>>>,
    unique_ptr<PropertyPreview, default_delete<PropertyPreview>>,
>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutRemoteObject = __split_buffer_size_layout<
    __split_buffer<unique_ptr<RemoteObject, default_delete<RemoteObject>>>,
    unique_ptr<RemoteObject, default_delete<RemoteObject>>,
>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutDomain = __split_buffer_size_layout<
    __split_buffer<unique_ptr<Domain, default_delete<Domain>>>,
    unique_ptr<Domain, default_delete<Domain>>,
>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutDomain_2 = __split_buffer_size_layout<
    __split_buffer<unique_ptr<Schema::Domain, default_delete<Schema::Domain>>>,
    unique_ptr<Schema::Domain, default_delete<Schema::Domain>>,
>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutValueUniquePtr = __split_buffer_size_layout<
    __split_buffer<unique_ptr<Protocol::Value, default_delete<Protocol::Value>>>,
    unique_ptr<Protocol::Value, default_delete<Protocol::Value>>,
>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutI8VariantAllocator =
    __split_buffer_size_layout<SplitBufferI8, variant_2<__traits_2<i8, ElementOfImplCorpusType>, UnionI8>>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutCopyableAnyVariant = __split_buffer_size_layout<
    __split_buffer<variant<TraitsString, CopyConstructorStringTuple>>,
    variant<TraitsString, CopyConstructorStringTuple>,
>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutElementOfImplCorpusTypeAllocatorVariantElementOfImplCorpusType =
    __split_buffer_size_layout<
        __split_buffer<variant<TraitsElementOfImplCorpusType, CopyConstructorElementOfImplCorpusType>>,
        variant<TraitsElementOfImplCorpusType, CopyConstructorElementOfImplCorpusType>,
    >;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutElementOfImplCorpusTypeAllocatorVariantI32 = __split_buffer_size_layout<
    SplitBufferElementOfImplCorpusTypeVariantI32,
    variant_2<__traits_2<ElementOfImplCorpusType, i32>, UnionElementOfImplCorpusTypeI32>,
>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutElementOfImplCorpusTypeAllocatorVariantU32 = __split_buffer_size_layout<
    SplitBufferElementOfImplCorpusTypeVariantU32,
    variant_2<__traits_2<ElementOfImplCorpusType, u32>, UnionElementOfImplCorpusTypeU32>,
>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutElementOfImplCorpusTypeVariant = __split_buffer_size_layout<
    __split_buffer<variant_3<8, CopyAssignmentElementOfImplCorpusType>>,
    variant_3<8, CopyAssignmentElementOfImplCorpusType>,
>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutElementOfImplCorpusTypeVariantVariant = __split_buffer_size_layout<
    __split_buffer<variant_3<8, CopyAssignmentElementOfImplCorpusTypeTuple>>,
    variant_3<8, CopyAssignmentElementOfImplCorpusTypeTuple>,
>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutFlagVariant = __split_buffer_size_layout<
    SplitBufferFlag,
    variant_2<__traits_2<regexp_flags::Flag, regexp_flags::Flag>, UnionFlag>,
>;

#[cfg(feature = "testing")]
pub type SplitBufferSizeLayoutWasmValueVariant = __split_buffer_size_layout<
    SplitBufferWasmValue,
    variant_2<__traits_2<WasmValue, PrintSymbol>, UnionWasmValuePrintSymbol>,
>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutRegexpDFAEdge = __split_buffer_size_layout<
    __split_buffer<vector<RegexpDFAEdge, allocator<RegexpDFAEdge>>>,
    vector<RegexpDFAEdge, allocator<RegexpDFAEdge>>,
>;

pub type SplitBufferSizeLayoutI32Vector =
    __split_buffer_size_layout<__split_buffer<vector<i32, allocator<i32>>>, vector<i32, allocator<i32>>>;

pub type SplitBufferSizeLayoutIsize =
    __split_buffer_size_layout<__split_buffer<vector<isize, allocator<isize>>>, vector<isize, allocator<isize>>>;

#[cfg(feature = "redline")]
pub type SplitBufferSizeLayoutExpression = __split_buffer_size_layout<
    __split_buffer<vector<*mut Expression, allocator<*mut Expression>>>,
    vector<*mut Expression, allocator<*mut Expression>>,
>;

#[cfg(feature = "redline")]
pub type SplitBufferSizeLayoutStatementPtr = __split_buffer_size_layout<
    __split_buffer<*mut vector<*mut Statement, allocator<*mut Statement>>>,
    *mut vector<*mut Statement, allocator<*mut Statement>>,
>;

#[cfg(feature = "redline")]
pub type SplitBufferSizeLayoutStatementAllocator = __split_buffer_size_layout<
    __split_buffer<vector<*mut Statement, allocator<*mut Statement>>>,
    vector<*mut Statement, allocator<*mut Statement>>,
>;

pub type SplitBufferSizeLayoutStringVector =
    __split_buffer_size_layout<__split_buffer<vector<string, allocator<string>>>, vector<string, allocator<string>>>;

pub type SplitBufferSizeLayoutU8Vector =
    __split_buffer_size_layout<__split_buffer<vector<u8, allocator<u8>>>, vector<u8, allocator<u8>>>;

pub type SplitBufferSizeLayoutUsizeVector =
    __split_buffer_size_layout<__split_buffer<vector<usize, allocator<usize>>>, vector<usize, allocator<usize>>>;

pub type SplitBufferSizeLayoutU16Vector =
    __split_buffer_size_layout<__split_buffer<vector<u16, allocator<u16>>>, vector<u16, allocator<u16>>>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutPart =
    __split_buffer_size_layout<__split_buffer<vector<Part, allocator<Part>>>, vector<Part, allocator<Part>>>;

#[cfg(feature = "torque_base")]
pub type SplitBufferSizeLayoutDeclaration = __split_buffer_size_layout<
    __split_buffer<vector<*mut Declaration, allocator<*mut Declaration>>>,
    vector<*mut Declaration, allocator<*mut Declaration>>,
>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutValueType = __split_buffer_size_layout<
    __split_buffer<vector<ValueType, allocator<ValueType>>>,
    vector<ValueType, allocator<ValueType>>,
>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutNativeModuleWeakPtr =
    __split_buffer_size_layout<__split_buffer<weak_ptr<NativeModule>>, weak_ptr<NativeModule>>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutI32Matcher =
    __split_buffer_size_layout<__split_buffer<Matcher<*const i32, i32>>, Matcher<*const i32, i32>>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutU8Matcher =
    __split_buffer_size_layout<__split_buffer<Matcher<*const u8, u8>>, Matcher<*const u8, u8>>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutU32Matcher =
    __split_buffer_size_layout<__split_buffer<Matcher<*const u32, u32>>, Matcher<*const u32, u32>>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutU16Matcher =
    __split_buffer_size_layout<__split_buffer<Matcher<*const u16, u16>>, Matcher<*const u16, u16>>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutTryAbortResult = __split_buffer_size_layout<
    __split_buffer<Matcher<*const TryAbortResult, TryAbortResult>>,
    Matcher<*const TryAbortResult, TryAbortResult>,
>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutBasicBlock = __split_buffer_size_layout<
    __split_buffer<Matcher<*const *mut BasicBlock, *mut BasicBlock>>,
    Matcher<*const *mut BasicBlock, *mut BasicBlock>,
>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutNode = __split_buffer_size_layout<__split_buffer<Matcher<*mut Node>>, Matcher<*mut Node>>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutNode_2 = __split_buffer_size_layout<
    __split_buffer<Matcher<*const *mut Node, *mut Node>>,
    Matcher<*const *mut Node, *mut Node>,
>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutInstantiationInfo = __split_buffer_size_layout<
    __split_buffer<InstantiationInfo<RandomNumberGeneratorTest, i32>>,
    InstantiationInfo<RandomNumberGeneratorTest, i32>,
>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutInstantiationInfo_2 = __split_buffer_size_layout<
    __split_buffer<InstantiationInfo<BytecodeVerifierForbiddenRuntimeFunctionTest, FunctionId>>,
    InstantiationInfo<BytecodeVerifierForbiddenRuntimeFunctionTest, FunctionId>,
>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutInstantiationInfo_3 = __split_buffer_size_layout<
    __split_buffer<InstantiationInfo<ExperimentalFlagImplicationTest, FlagAndName>>,
    InstantiationInfo<ExperimentalFlagImplicationTest, FlagAndName>,
>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutInstantiationInfo_4 = __split_buffer_size_layout<
    __split_buffer<InstantiationInfo<MicrotaskQueueTest, MicrotaskQueueTestConfig>>,
    InstantiationInfo<MicrotaskQueueTest, MicrotaskQueueTestConfig>,
>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutInstantiationInfo_5 = __split_buffer_size_layout<
    __split_buffer<InstantiationInfo<SlotConstraintTest, TupleParameterType>>,
    InstantiationInfo<SlotConstraintTest, TupleParameterType>,
>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutInstantiationInfo_6 = __split_buffer_size_layout<
    __split_buffer<InstantiationInfo<CommonSharedOperatorTest, SharedOperator>>,
    InstantiationInfo<CommonSharedOperatorTest, SharedOperator>,
>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutInstantiationInfo_7 = __split_buffer_size_layout<
    __split_buffer<InstantiationInfo<JSSharedOperatorTest, js_operator_unittest::SharedOperator>>,
    InstantiationInfo<JSSharedOperatorTest, js_operator_unittest::SharedOperator>,
>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutInstantiationInfo_8 = __split_buffer_size_layout<
    __split_buffer<InstantiationInfo<MachineLoadOperatorTest, TupleMachineRepresentationMachineType>>,
    InstantiationInfo<MachineLoadOperatorTest, TupleMachineRepresentationMachineType>,
>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutInstantiationInfo_9 = __split_buffer_size_layout<
    __split_buffer<InstantiationInfo<MachineStoreOperatorTest, TupleMachineRepresentationMachineRepresentation>>,
    InstantiationInfo<MachineStoreOperatorTest, TupleMachineRepresentationMachineRepresentation>,
>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutInstantiationInfo_10 = __split_buffer_size_layout<
    __split_buffer<InstantiationInfo<SimplifiedElementAccessOperatorTest, ElementAccess>>,
    InstantiationInfo<SimplifiedElementAccessOperatorTest, ElementAccess>,
>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutInstantiationInfo_11 = __split_buffer_size_layout<
    __split_buffer<InstantiationInfo<SimplifiedPureOperatorTest, PureOperator>>,
    InstantiationInfo<SimplifiedPureOperatorTest, PureOperator>,
>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutInstantiationInfo_12 = __split_buffer_size_layout<
    __split_buffer<InstantiationInfo<LoopUnrollingAnalyzerSmallLoopTest, BoundedLoop>>,
    InstantiationInfo<LoopUnrollingAnalyzerSmallLoopTest, BoundedLoop>,
>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutInstantiationInfo_13 = __split_buffer_size_layout<
    __split_buffer<InstantiationInfo<LoopUnrollingAnalyzerPartialUnrollTest, BoundedPartialLoop>>,
    InstantiationInfo<LoopUnrollingAnalyzerPartialUnrollTest, BoundedPartialLoop>,
>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutInstantiationInfo_14 = __split_buffer_size_layout<
    __split_buffer<InstantiationInfo<TurboshaftInstructionSelectorTestWithParam<MachineType>, MachineType>>,
    InstantiationInfo<TurboshaftInstructionSelectorTestWithParam<MachineType>, MachineType>,
>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutInstantiationInfo_15 = __split_buffer_size_layout<
    __split_buffer<InstantiationInfo<TurboshaftInstructionSelectorChangeUint32ToUint64Test, BinaryOperation>>,
    InstantiationInfo<TurboshaftInstructionSelectorChangeUint32ToUint64Test, BinaryOperation>,
>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutInstantiationInfo_16 = __split_buffer_size_layout<
    __split_buffer<InstantiationInfo<TurboshaftInstructionSelectorChangeInt32ToInt64Test, LoadWithToInt64Extension>>,
    InstantiationInfo<TurboshaftInstructionSelectorChangeInt32ToInt64Test, LoadWithToInt64Extension>,
>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutInstantiationInfo_17 = __split_buffer_size_layout<
    __split_buffer<InstantiationInfo<TurboshaftInstructionSelectorElidedChangeUint32ToUint64Test, MachInst2>>,
    InstantiationInfo<TurboshaftInstructionSelectorElidedChangeUint32ToUint64Test, MachInst2>,
>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutInstantiationInfo_18 = __split_buffer_size_layout<
    __split_buffer<InstantiationInfo<TurboshaftInstructionSelectorMemoryAccessTest, MemoryAccess>>,
    InstantiationInfo<TurboshaftInstructionSelectorMemoryAccessTest, MemoryAccess>,
>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutInstantiationInfo_19 = __split_buffer_size_layout<
    __split_buffer<InstantiationInfo<TurboshaftInstructionSelectorAddSub128Test, AddOrSub128>>,
    InstantiationInfo<TurboshaftInstructionSelectorAddSub128Test, AddOrSub128>,
>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutInstantiationInfo_20 = __split_buffer_size_layout<
    __split_buffer<InstantiationInfo<TurboshaftInstructionSelectorSIMDArchShuffleTest, ArchShuffle>>,
    InstantiationInfo<TurboshaftInstructionSelectorSIMDArchShuffleTest, ArchShuffle>,
>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutInstantiationInfo_21 = __split_buffer_size_layout<
    __split_buffer<InstantiationInfo<TurboshaftInstructionSelectorBranchIfOverflowTest, OverflowBinopOp>>,
    InstantiationInfo<TurboshaftInstructionSelectorBranchIfOverflowTest, OverflowBinopOp>,
>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutInstantiationInfo_22 = __split_buffer_size_layout<
    __split_buffer<InstantiationInfo<TurboshaftInstructionSelectorSIMDShuffleWithZeroInputTest, ShuffleWithZeroInput>>,
    InstantiationInfo<TurboshaftInstructionSelectorSIMDShuffleWithZeroInputTest, ShuffleWithZeroInput>,
>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutInstantiationInfo_23 = __split_buffer_size_layout<
    __split_buffer<InstantiationInfo<TurboshaftInstructionSelectorSIMDSwizzleConstantTest, SwizzleConstants>>,
    InstantiationInfo<TurboshaftInstructionSelectorSIMDSwizzleConstantTest, SwizzleConstants>,
>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutInstantiationInfo_24 = __split_buffer_size_layout<
    __split_buffer<InstantiationInfo<BytecodeGeneratorTest, path>>,
    InstantiationInfo<BytecodeGeneratorTest, path>,
>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutInstantiationInfo_25 = __split_buffer_size_layout<
    __split_buffer<InstantiationInfo<SourcePositionTest, TupleI32TestCaseData>>,
    InstantiationInfo<SourcePositionTest, TupleI32TestCaseData>,
>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutInstantiationInfo_26 = __split_buffer_size_layout<
    __split_buffer<
        InstantiationInfo<FunctionBodyDecoderTestAtomicInvalidPacked, TupleValueTypeSharedFlagSharedFlagTag>,
    >,
    InstantiationInfo<FunctionBodyDecoderTestAtomicInvalidPacked, TupleValueTypeSharedFlagSharedFlagTag>,
>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutInstantiationInfo_27 = __split_buffer_size_layout<
    __split_buffer<InstantiationInfo<FunctionBodyDecoderTestOnBothMemoryTypes, AddressType>>,
    InstantiationInfo<FunctionBodyDecoderTestOnBothMemoryTypes, AddressType>,
>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutInstantiationInfo_28 = __split_buffer_size_layout<
    __split_buffer<InstantiationInfo<FunctionBodyDecoderTestTable64, AddressType>>,
    InstantiationInfo<FunctionBodyDecoderTestTable64, AddressType>,
>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutInstantiationInfo_29 = __split_buffer_size_layout<
    __split_buffer<InstantiationInfo<ParameterizedMemoryProtectionTestWithSignalHandling, TupleBoolBool>>,
    InstantiationInfo<ParameterizedMemoryProtectionTestWithSignalHandling, TupleBoolBool>,
>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutInstantiationInfo_30 = __split_buffer_size_layout<
    __split_buffer<InstantiationInfo<TrapHandlerTest, TrapHandlerStyle>>,
    InstantiationInfo<TrapHandlerTest, TrapHandlerStyle>,
>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutInstantiationInfo_31 = __split_buffer_size_layout<
    __split_buffer<InstantiationInfo<WasmUseCounterTest, CompileType>>,
    InstantiationInfo<WasmUseCounterTest, CompileType>,
>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutArrayBuffer =
    __split_buffer_size_layout<__split_buffer<Global<ArrayBuffer>>, Global<ArrayBuffer>>;

#[cfg(feature = "testing")]
pub type SplitBufferSizeLayoutContextGlobal =
    __split_buffer_size_layout<__split_buffer<Global<Context>>, Global<Context>>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutModuleGlobal = __split_buffer_size_layout<__split_buffer<Global<Module>>, Global<Module>>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutObjectGlobal =
    __split_buffer_size_layout<__split_buffer<Global<v8_object::Object>>, Global<v8_object::Object>>;

#[cfg(feature = "shell")]
pub type SplitBufferSizeLayoutSharedArrayBuffer =
    __split_buffer_size_layout<__split_buffer<Global<SharedArrayBuffer>>, Global<SharedArrayBuffer>>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutStringGlobal = __split_buffer_size_layout<__split_buffer<Global<String>>, Global<String>>;

#[cfg(feature = "shell")]
pub type SplitBufferSizeLayoutWasmModuleObjectGlobal =
    __split_buffer_size_layout<__split_buffer<Global<WasmModuleObject>>, Global<WasmModuleObject>>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutScriptGlobal = __split_buffer_size_layout<__split_buffer<Global<Script>>, Global<Script>>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutStringLocal = __split_buffer_size_layout<__split_buffer<Local<String>>, Local<String>>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutValueLocal = __split_buffer_size_layout<__split_buffer<Local<Value>>, Local<Value>>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutObjectTracedReference =
    __split_buffer_size_layout<__split_buffer<TracedReference<v8_object::Object>>, TracedReference<v8_object::Object>>;

pub type SplitBufferSizeLayoutI8UniqueArray =
    __split_buffer_size_layout<__split_buffer<UniqueArray<i8>>, UniqueArray<i8>>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutI8Vector = __split_buffer_size_layout<__split_buffer<ConstVector<i8>>, ConstVector<i8>>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutChunkedStreamChunk =
    __split_buffer_size_layout<__split_buffer<ChunkedStreamChunk<u8>>, ChunkedStreamChunk<u8>>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutChunkedStreamChunk_2 =
    __split_buffer_size_layout<__split_buffer<ChunkedStreamChunk<u16>>, ChunkedStreamChunk<u16>>;

#[cfg(feature = "tests")]
pub type SplitBufferSizeLayoutCollectorChunk =
    __split_buffer_size_layout<__split_buffer<CollectorChunk<i8>>, CollectorChunk<i8>>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutCollectorChunk_2 =
    __split_buffer_size_layout<__split_buffer<CollectorChunk<i32>>, CollectorChunk<i32>>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutUnresolvedForwardRef =
    __split_buffer_size_layout<__split_buffer<UnresolvedForwardRef<Isolate>>, UnresolvedForwardRef<Isolate>>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutUnresolvedForwardRef_2 =
    __split_buffer_size_layout<__split_buffer<UnresolvedForwardRef<LocalIsolate>>, UnresolvedForwardRef<LocalIsolate>>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutAccessorInfo = __split_buffer_size_layout<
    __split_buffer<DirectHandleUnchecked<AccessorInfo>>,
    DirectHandleUnchecked<AccessorInfo>,
>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutAccessorPairDirectHandleUnchecked = __split_buffer_size_layout<
    __split_buffer<DirectHandleUnchecked<AccessorPair>>,
    DirectHandleUnchecked<AccessorPair>,
>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutBigInt =
    __split_buffer_size_layout<__split_buffer<DirectHandleUnchecked<BigInt>>, DirectHandleUnchecked<BigInt>>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutExposedTrustedObject = __split_buffer_size_layout<
    __split_buffer<DirectHandleUnchecked<ExposedTrustedObject>>,
    DirectHandleUnchecked<ExposedTrustedObject>,
>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutFeedbackCell = __split_buffer_size_layout<
    __split_buffer<DirectHandleUnchecked<FeedbackCell>>,
    DirectHandleUnchecked<FeedbackCell>,
>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutFeedbackVector = __split_buffer_size_layout<
    __split_buffer<DirectHandleUnchecked<FeedbackVector>>,
    DirectHandleUnchecked<FeedbackVector>,
>;

#[cfg(feature = "cctest")]
pub type SplitBufferSizeLayoutFixedArrayDirectHandleUnchecked =
    __split_buffer_size_layout<__split_buffer<DirectHandleUnchecked<FixedArray>>, DirectHandleUnchecked<FixedArray>>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutFunctionTemplateInfo = __split_buffer_size_layout<
    __split_buffer<DirectHandleUnchecked<FunctionTemplateInfo>>,
    DirectHandleUnchecked<FunctionTemplateInfo>,
>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutHeapNumberDirectHandleUnchecked =
    __split_buffer_size_layout<__split_buffer<DirectHandleUnchecked<HeapNumber>>, DirectHandleUnchecked<HeapNumber>>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutHeapObjectDirectHandleUnchecked =
    __split_buffer_size_layout<__split_buffer<DirectHandleUnchecked<HeapObject>>, DirectHandleUnchecked<HeapObject>>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutInstructionStream = __split_buffer_size_layout<
    __split_buffer<DirectHandleUnchecked<InstructionStream>>,
    DirectHandleUnchecked<InstructionStream>,
>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutInterceptorInfo = __split_buffer_size_layout<
    __split_buffer<DirectHandleUnchecked<InterceptorInfo>>,
    DirectHandleUnchecked<InterceptorInfo>,
>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutInternalizedString = __split_buffer_size_layout<
    __split_buffer<DirectHandleUnchecked<InternalizedString>>,
    DirectHandleUnchecked<InternalizedString>,
>;

#[cfg(feature = "tests")]
pub type SplitBufferSizeLayoutJSFunctionDirectHandleUnchecked =
    __split_buffer_size_layout<__split_buffer<DirectHandleUnchecked<JSFunction>>, DirectHandleUnchecked<JSFunction>>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutJSMessageObject = __split_buffer_size_layout<
    __split_buffer<DirectHandleUnchecked<JSMessageObject>>,
    DirectHandleUnchecked<JSMessageObject>,
>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutJSObjectDirectHandleUnchecked =
    __split_buffer_size_layout<__split_buffer<DirectHandleUnchecked<JSObject>>, DirectHandleUnchecked<JSObject>>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutJSPromise =
    __split_buffer_size_layout<__split_buffer<DirectHandleUnchecked<JSPromise>>, DirectHandleUnchecked<JSPromise>>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutJSReceiver =
    __split_buffer_size_layout<__split_buffer<DirectHandleUnchecked<JSReceiver>>, DirectHandleUnchecked<JSReceiver>>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutMapDirectHandleUnchecked =
    __split_buffer_size_layout<__split_buffer<DirectHandleUnchecked<Map>>, DirectHandleUnchecked<Map>>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutObjectDirectHandleUnchecked =
    __split_buffer_size_layout<__split_buffer<DirectHandleUnchecked<Object>>, DirectHandleUnchecked<Object>>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutScriptDirectHandleUnchecked = __split_buffer_size_layout<
    __split_buffer<DirectHandleUnchecked<script::Script>>,
    DirectHandleUnchecked<script::Script>,
>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutSourceTextModule = __split_buffer_size_layout<
    __split_buffer<DirectHandleUnchecked<SourceTextModule>>,
    DirectHandleUnchecked<SourceTextModule>,
>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutStringDirectHandleUnchecked = __split_buffer_size_layout<
    __split_buffer<DirectHandleUnchecked<crate::src::objects::string::String>>,
    DirectHandleUnchecked<crate::src::objects::string::String>,
>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutWasmModuleObjectDirectHandleUnchecked = __split_buffer_size_layout<
    __split_buffer<DirectHandleUnchecked<wasm_objects::WasmModuleObject>>,
    DirectHandleUnchecked<wasm_objects::WasmModuleObject>,
>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutWasmTagObject = __split_buffer_size_layout<
    __split_buffer<DirectHandleUnchecked<WasmTagObject>>,
    DirectHandleUnchecked<WasmTagObject>,
>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutBytecodeArray =
    __split_buffer_size_layout<__split_buffer<Handle<BytecodeArray>>, Handle<BytecodeArray>>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutCode = __split_buffer_size_layout<__split_buffer<Handle<Code>>, Handle<Code>>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutFixedArrayHandle =
    __split_buffer_size_layout<__split_buffer<Handle<FixedArray>>, Handle<FixedArray>>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutHeapNumberHandle =
    __split_buffer_size_layout<__split_buffer<Handle<HeapNumber>>, Handle<HeapNumber>>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutHeapObjectHandle =
    __split_buffer_size_layout<__split_buffer<Handle<HeapObject>>, Handle<HeapObject>>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutJSArray = __split_buffer_size_layout<__split_buffer<Handle<JSArray>>, Handle<JSArray>>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutJSFunctionHandle =
    __split_buffer_size_layout<__split_buffer<Handle<JSFunction>>, Handle<JSFunction>>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutJSObjectHandle =
    __split_buffer_size_layout<__split_buffer<Handle<JSObject>>, Handle<JSObject>>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutJSTypedArray =
    __split_buffer_size_layout<__split_buffer<Handle<JSTypedArray>>, Handle<JSTypedArray>>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutMapHandle = __split_buffer_size_layout<__split_buffer<Handle<Map>>, Handle<Map>>;

#[cfg(feature = "tests")]
pub type SplitBufferSizeLayoutNameHandle = __split_buffer_size_layout<__split_buffer<Handle<Name>>, Handle<Name>>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutNativeContext =
    __split_buffer_size_layout<__split_buffer<Handle<NativeContext>>, Handle<NativeContext>>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutObjectHandle = __split_buffer_size_layout<__split_buffer<Handle<Object>>, Handle<Object>>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutPrototypeInfo =
    __split_buffer_size_layout<__split_buffer<Handle<PrototypeInfo>>, Handle<PrototypeInfo>>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutScopeInfo =
    __split_buffer_size_layout<__split_buffer<Handle<ScopeInfo>>, Handle<ScopeInfo>>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutScriptHandle =
    __split_buffer_size_layout<__split_buffer<Handle<script::Script>>, Handle<script::Script>>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutSharedFunctionInfoHandle =
    __split_buffer_size_layout<__split_buffer<Handle<SharedFunctionInfo>>, Handle<SharedFunctionInfo>>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutStringHandle = __split_buffer_size_layout<
    __split_buffer<Handle<crate::src::objects::string::String>>,
    Handle<crate::src::objects::string::String>,
>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutJSObjectUnion =
    __split_buffer_size_layout<__split_buffer<Handle<UnionCppGCManagedBase>>, Handle<UnionCppGCManagedBase>>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutWasmExportedFunction =
    __split_buffer_size_layout<__split_buffer<Handle<WasmExportedFunction>>, Handle<WasmExportedFunction>>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutJsonContinuation =
    __split_buffer_size_layout<__split_buffer<JsonContinuation<u8>>, JsonContinuation<u8>>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutJsonContinuation_2 =
    __split_buffer_size_layout<__split_buffer<JsonContinuation<u16>>, JsonContinuation<u16>>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutArray =
    __split_buffer_size_layout<__split_buffer<LocalUnchecked<Array>>, LocalUnchecked<Array>>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutContextLocalUnchecked =
    __split_buffer_size_layout<__split_buffer<LocalUnchecked<Context>>, LocalUnchecked<Context>>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutMessage =
    __split_buffer_size_layout<__split_buffer<LocalUnchecked<Message>>, LocalUnchecked<Message>>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutModuleLocalUnchecked =
    __split_buffer_size_layout<__split_buffer<LocalUnchecked<Module>>, LocalUnchecked<Module>>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutNameLocalUnchecked =
    __split_buffer_size_layout<__split_buffer<LocalUnchecked<v8_primitive::Name>>, LocalUnchecked<v8_primitive::Name>>;

#[cfg(feature = "cctest")]
pub type SplitBufferSizeLayoutObjectLocalUnchecked =
    __split_buffer_size_layout<__split_buffer<LocalUnchecked<v8_object::Object>>, LocalUnchecked<v8_object::Object>>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutValueLocalUnchecked =
    __split_buffer_size_layout<__split_buffer<LocalUnchecked<Value>>, LocalUnchecked<Value>>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutDeclarationParsingResultDeclaration = __split_buffer_size_layout<
    __split_buffer<DeclarationParsingResultDeclaration<Parser, *mut ast::Expression>>,
    DeclarationParsingResultDeclaration<Parser, *mut ast::Expression>,
>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutDeclarationParsingResultDeclaration_2 = __split_buffer_size_layout<
    __split_buffer<DeclarationParsingResultDeclaration<PreParser>>,
    DeclarationParsingResultDeclaration<PreParser>,
>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutSegmentedTableSegment = __split_buffer_size_layout<
    __split_buffer<SegmentedTableSegment<CppHeapPointerTableEntry, 536870912>>,
    SegmentedTableSegment<CppHeapPointerTableEntry, 536870912>,
>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutSegmentedTableSegment_2 = __split_buffer_size_layout<
    __split_buffer<SegmentedTableSegment<ExternalPointerTableEntry, 536870912>>,
    SegmentedTableSegment<ExternalPointerTableEntry, 536870912>,
>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutSegmentedTableSegment_3 = __split_buffer_size_layout<
    __split_buffer<SegmentedTableSegment<JSDispatchEntry, 536870912>>,
    SegmentedTableSegment<JSDispatchEntry, 536870912>,
>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutSegmentedTableSegment_4 = __split_buffer_size_layout<
    __split_buffer<SegmentedTableSegment<TrustedPointerTableEntry, 67108864>>,
    SegmentedTableSegment<TrustedPointerTableEntry, 67108864>,
>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutContextTagged =
    __split_buffer_size_layout<__split_buffer<Tagged<contexts::Context>>, Tagged<contexts::Context>>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutFixedArrayTagged =
    __split_buffer_size_layout<__split_buffer<Tagged<FixedArray>>, Tagged<FixedArray>>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutSharedFunctionInfoTagged =
    __split_buffer_size_layout<__split_buffer<Tagged<SharedFunctionInfo>>, Tagged<SharedFunctionInfo>>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutWeakArrayList =
    __split_buffer_size_layout<__split_buffer<Tagged<WeakArrayList>>, Tagged<WeakArrayList>>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutTaggedImpl = __split_buffer_size_layout<
    __split_buffer<TaggedImpl<{ HeapObjectReferenceType::STRONG as i32 }, usize>>,
    TaggedImpl<{ HeapObjectReferenceType::STRONG as i32 }, usize>,
>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutI32PersistentMap =
    __split_buffer_size_layout<__split_buffer<PersistentMapI32<i32>>, PersistentMapI32<i32>>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutStackEntry =
    __split_buffer_size_layout<__split_buffer<IteratorStackEntry<i32, i32>>, IteratorStackEntry<i32, i32>>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutStackEntry_2 = __split_buffer_size_layout<
    __split_buffer<IteratorStackEntry<*mut ValueNode, Range>>,
    IteratorStackEntry<*mut ValueNode, Range>,
>;

#[cfg(feature = "torque_base")]
pub type SplitBufferSizeLayoutLocalLabel =
    __split_buffer_size_layout<__split_buffer<*mut Binding<LocalLabel>>, *mut Binding<LocalLabel>>;

impl<_SplitBuffer: Copy, _Tp: Copy> __split_buffer_size_layout<_SplitBuffer, _Tp> {
    #[inline]
    pub unsafe fn new(__alloc: allocator<_Tp>) -> Self {
        Self {
            __front_cap: std::ptr::null_mut::<_Tp>(),
            __begin: std::ptr::null_mut::<_Tp>(),
            __size: 0,
            __cap: 0,
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn __front_cap(this: *mut Self) -> *mut _Tp { (*this).__front_cap }

    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut _Tp { (*this).__begin }

    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut _Tp { (*this).__begin.add((*this).__size) }

    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize { (*this).__cap }

    #[inline]
    pub unsafe fn __get_allocator(this: *mut Self) -> *mut allocator<_Tp> {
        &raw mut (*this).__front_cap as *mut allocator<_Tp>
    }

    #[inline]
    pub unsafe fn __set_data(this: *mut Self, __new_first: *mut _Tp) { (*this).__front_cap = __new_first; }

    #[inline]
    pub unsafe fn __set_valid_range(this: *mut Self, __new_begin: *mut _Tp, __new_end: *mut _Tp) {
        (*this).__begin = __new_begin;
        Self::__set_sentinel(this, __new_end);
    }

    #[inline]
    pub unsafe fn __set_sentinel(this: *mut Self, __new_end: *mut _Tp) {
        (*this).__size = rt::ptr_diff(__new_end, (*this).__begin) as usize;
    }

    #[inline]
    pub unsafe fn __set_capacity(this: *mut Self, __new_capacity: usize) { (*this).__cap = __new_capacity; }

    #[inline]
    pub unsafe fn __front_spare(this: *const Self) -> usize {
        rt::ptr_diff((*this).__begin, (*this).__front_cap) as usize
    }

    #[inline]
    pub unsafe fn __back_spare(this: *const Self) -> usize {
        // `__cap_ - __end_` tells us the total number of spares when in size-mode. We need to remove
        // the __front_spare from the count.
        (*this).__cap.wrapping_sub((*this).__size).wrapping_sub(Self::__front_spare(this))
    }

    #[inline]
    pub unsafe fn __swap_without_allocator(this: *mut Self, __other: *mut Self) {
        swap_mut::<*mut _Tp>(&raw mut (*this).__front_cap, &raw mut (*__other).__front_cap);
        swap_mut::<*mut _Tp>(&raw mut (*this).__begin, &raw mut (*__other).__begin);
        swap_mut::<usize>(&raw mut (*this).__cap, &raw mut (*__other).__cap);
        swap_mut::<usize>(&raw mut (*this).__size, &raw mut (*__other).__size);
    }

    #[inline]
    pub unsafe fn __swap_layouts(this: *mut Self, __begin: *mut *mut _Tp, __size: *mut usize, __capacity: *mut usize) {
        swap_mut::<*mut _Tp>(&raw mut (*this).__begin, __begin);
        swap_mut::<usize>(&raw mut (*this).__size, __size);
        swap_mut::<usize>(&raw mut (*this).__cap, __capacity);
    }

    /// Relocates the objects in the range `[__first, __first + __n)` to the front of the buffer, then
    /// swaps `__first`, `__n`, and `__capacity` with `__begin_`, `__size_`, and `__capacity_`,
    /// respectively.
    ///
    /// Precondition: `__front_spare() == __n`.
    /// Exceptions: This function has a strong exception guarantee.
    #[inline]
    pub unsafe fn __relocate(this: *mut Self, __first: *mut *mut _Tp, __n: *mut usize, __capacity: *mut usize) {
        let new_begin = (*this).__begin.offset((*__n as isize).wrapping_neg());
        let last = (*__first).add(*__n);
        __uninitialized_allocator_relocate::<allocator<_Tp>, _Tp>(
            &raw mut (*this).__front_cap as *mut allocator<_Tp>,
            *__first,
            last,
            new_begin,
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap = (*this).__begin;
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
    pub unsafe fn __relocate_with_pivot(
        this: *mut Self,
        __pivot: *mut _Tp,
        __first: *mut *mut _Tp,
        __n: *mut usize,
        __capacity: *mut usize,
    ) -> *mut _Tp {
        let result = (*this).__begin;
        let last = (*__first).add(*__n);
        // We relocate elements in reverse order to ensure that a throwing relocation operation leaves the
        // buffer in a valid state.
        __uninitialized_allocator_relocate::<allocator<_Tp>, _Tp>(
            &raw mut (*this).__front_cap as *mut allocator<_Tp>,
            __pivot,
            last,
            Self::end(this),
        );
        let relocated_so_far: isize = rt::ptr_diff(last, __pivot);
        (*this).__size = (*this).__size.wrapping_add(relocated_so_far as usize);
        *__n = (*__n).wrapping_sub(relocated_so_far as usize); // The objects in [__pivot, __last) have been destroyed by relocating them.
        let new_begin = (*this).__begin.offset((*__n as isize).wrapping_neg());
        __uninitialized_allocator_relocate::<allocator<_Tp>, _Tp>(
            &raw mut (*this).__front_cap as *mut allocator<_Tp>,
            *__first,
            __pivot,
            new_begin,
        );
        (*this).__begin = new_begin;
        (*this).__size = (*this).__size.wrapping_add(*__n);
        *__n = 0; // All the objects have been destroyed by relocating them.
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap = (*this).__begin;
        result
    }
}

impl<_Tp: Copy, _Allocator: Copy> __split_buffer_size_layout_2<_Tp, _Allocator> {
    #[inline]
    pub unsafe fn new(__alloc: _Allocator) -> Self {
        Self {
            __front_cap: std::ptr::null_mut::<_Tp>(),
            __begin: std::ptr::null_mut::<_Tp>(),
            __size: 0,
            __cap: 0,
            __alloc,
        }
    }

    #[inline]
    pub unsafe fn __front_cap(this: *mut Self) -> *mut _Tp { (*this).__front_cap }

    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut _Tp { (*this).__begin }

    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut _Tp { (*this).__begin.add((*this).__size) }

    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize { (*this).__cap }

    #[inline]
    pub unsafe fn __get_allocator(this: *mut Self) -> *mut _Allocator { &raw mut (*this).__alloc }

    #[inline]
    pub unsafe fn __set_data(this: *mut Self, __new_first: *mut _Tp) { (*this).__front_cap = __new_first; }

    #[inline]
    pub unsafe fn __set_valid_range(this: *mut Self, __new_begin: *mut _Tp, __new_end: *mut _Tp) {
        (*this).__begin = __new_begin;
        Self::__set_sentinel(this, __new_end);
    }

    #[inline]
    pub unsafe fn __set_sentinel(this: *mut Self, __new_end: *mut _Tp) {
        (*this).__size = rt::ptr_diff(__new_end, (*this).__begin) as usize;
    }

    #[inline]
    pub unsafe fn __set_capacity(this: *mut Self, __new_capacity: usize) { (*this).__cap = __new_capacity; }

    #[inline]
    pub unsafe fn __swap_layouts(this: *mut Self, __begin: *mut *mut _Tp, __size: *mut usize, __capacity: *mut usize) {
        swap_mut::<*mut _Tp>(&raw mut (*this).__begin, __begin);
        swap_mut::<usize>(&raw mut (*this).__size, __size);
        swap_mut::<usize>(&raw mut (*this).__cap, __capacity);
    }

    #[inline]
    pub unsafe fn __relocate(this: *mut Self, __first: *mut *mut _Tp, __n: *mut usize, __capacity: *mut usize) {
        let new_begin = (*this).__begin.offset((*__n as isize).wrapping_neg());
        let last = (*__first).add(*__n);
        __uninitialized_allocator_relocate::<_Allocator, _Tp>(&raw mut (*this).__alloc, *__first, last, new_begin);
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap = (*this).__begin;
    }
}

impl<_Tp: Copy> __split_buffer_size_layout<__split_buffer<_Tp>, _Tp> {
    #[inline]
    pub unsafe fn __relocate_ptr_2(this: *mut Self, __first: *mut *mut _Tp, __n: *mut usize, __capacity: *mut usize)
    where
        _Tp: Destroy<(), (), (), 0, 0, 0> + ConstructMove<*mut _Tp, 0, (), (), (), (), (), (), (), (), (), ()>,
    {
        let new_begin = (*this).__begin.offset((*__n as isize).wrapping_neg());
        let last = (*__first).add(*__n);
        __uninitialized_allocator_relocate_allocator_2::<_Tp>(
            &raw mut (*this).__front_cap as *mut allocator<_Tp>,
            *__first,
            last,
            new_begin,
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap = (*this).__begin;
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn __relocate_ptr(this: *mut Self, __first: *mut *mut _Tp, __n: *mut usize, __capacity: *mut usize)
    where
        _Tp: NewWithZone<*mut _Tp, (), false, (), (), false> + Destroy<(), (), (), 0, 0, 0>,
    {
        let new_begin = (*this).__begin.offset((*__n as isize).wrapping_neg());
        let last = (*__first).add(*__n);
        __uninitialized_allocator_relocate_allocator::<_Tp>(
            &raw mut (*this).__front_cap as *mut allocator<_Tp>,
            *__first,
            last,
            new_begin,
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap = (*this).__begin;
    }

    #[inline]
    pub unsafe fn __relocate_ptr_3(this: *mut Self, __first: *mut *mut _Tp, __n: *mut usize, __capacity: *mut usize) {
        let new_begin = (*this).__begin.offset((*__n as isize).wrapping_neg());
        let last = (*__first).add(*__n);
        __uninitialized_allocator_relocate_allocator_3::<_Tp>(
            &raw mut (*this).__front_cap as *mut allocator<_Tp>,
            *__first,
            last,
            new_begin,
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap = (*this).__begin;
    }

    #[inline]
    pub unsafe fn __relocate_ptr_6(this: *mut Self, __first: *mut *mut _Tp, __n: *mut usize, __capacity: *mut usize)
    where
        _Tp: ConstructMove<*mut _Tp, 0, (), (), (), (), (), (), (), (), (), ()> + Destroy<(), (), (), 0, 0, 0>,
    {
        let new_begin = (*this).__begin.offset((*__n as isize).wrapping_neg());
        let last = (*__first).add(*__n);
        __uninitialized_allocator_relocate_allocator_7::<_Tp>(
            &raw mut (*this).__front_cap as *mut allocator<_Tp>,
            *__first,
            last,
            new_begin,
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap = (*this).__begin;
    }

    #[inline]
    pub unsafe fn __relocate_ptr_9(this: *mut Self, __first: *mut *mut _Tp, __n: *mut usize, __capacity: *mut usize)
    where
        _Tp: ConstructMove<*mut _Tp, 0, (), (), (), (), (), (), (), (), (), ()>,
    {
        let new_begin = (*this).__begin.offset((*__n as isize).wrapping_neg());
        let last = (*__first).add(*__n);
        __uninitialized_allocator_relocate_allocator_9::<_Tp>(
            &raw mut (*this).__front_cap as *mut allocator<_Tp>,
            *__first,
            last,
            new_begin,
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap = (*this).__begin;
    }

    #[inline]
    pub unsafe fn __relocate_ptr_5(this: *mut Self, __first: *mut *mut _Tp, __n: *mut usize, __capacity: *mut usize)
    where
        _Tp: ConstructMove<*mut _Tp, 0, (), (), (), (), (), (), (), (), (), ()> + Destroy<(), (), (), 0, 0, 0>,
    {
        let new_begin = (*this).__begin.offset((*__n as isize).wrapping_neg());
        let last = (*__first).add(*__n);
        __uninitialized_allocator_relocate_allocator_6::<_Tp>(
            &raw mut (*this).__front_cap as *mut allocator<_Tp>,
            *__first,
            last,
            new_begin,
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap = (*this).__begin;
    }

    #[inline]
    pub unsafe fn __relocate_ptr_8(this: *mut Self, __first: *mut *mut _Tp, __n: *mut usize, __capacity: *mut usize) {
        let new_begin = (*this).__begin.offset((*__n as isize).wrapping_neg());
        let last = (*__first).add(*__n);
        __uninitialized_allocator_relocate_allocator_8::<_Tp>(
            &raw mut (*this).__front_cap as *mut allocator<_Tp>,
            *__first,
            last,
            new_begin,
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap = (*this).__begin;
    }

    #[inline]
    pub unsafe fn __relocate_ptr_10<const N: usize>(
        this: *mut Self,
        __first: *mut *mut _Tp,
        __n: *mut usize,
        __capacity: *mut usize,
    ) where
        _Tp: ConstructMove<*mut _Tp, N, (), (), (), (), (), (), (), (), (), ()> + Destroy<(), (), (), 0, 0, 0>,
    {
        let new_begin = (*this).__begin.offset((*__n as isize).wrapping_neg());
        let last = (*__first).add(*__n);
        __uninitialized_allocator_relocate_allocator_10::<_Tp, N>(
            &raw mut (*this).__front_cap as *mut allocator<_Tp>,
            *__first,
            last,
            new_begin,
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap = (*this).__begin;
    }

    #[cfg(feature = "torque_base")]
    #[inline]
    pub unsafe fn __relocate_ptr_7(this: *mut Self, __first: *mut *mut _Tp, __n: *mut usize, __capacity: *mut usize)
    where
        __exception_guard_exceptions<AllocatorDestroyRangeReverse<allocator<_Tp>, *mut _Tp>>: rt::Destroy,
        _Tp: ConstructMove<*mut _Tp, 0, (), (), (), (), (), (), (), (), (), ()> + Destroy<(), (), (), 0, 0, 0>,
    {
        let new_begin = (*this).__begin.offset((*__n as isize).wrapping_neg());
        let last = (*__first).add(*__n);
        __uninitialized_allocator_relocate_allocator_5::<_Tp>(
            &raw mut (*this).__front_cap as *mut allocator<_Tp>,
            *__first,
            last,
            new_begin,
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap = (*this).__begin;
    }

    #[cfg(feature = "torque_base")]
    #[inline]
    pub unsafe fn __relocate_ptr_4(this: *mut Self, __first: *mut *mut _Tp, __n: *mut usize, __capacity: *mut usize)
    where
        __exception_guard_exceptions<AllocatorDestroyRangeReverse<allocator<_Tp>, *mut _Tp>>: rt::Destroy,
        _Tp: NewWithZone<*mut _Tp, (), false, (), (), false> + Destroy<(), (), (), 0, 0, 0>,
    {
        let new_begin = (*this).__begin.offset((*__n as isize).wrapping_neg());
        let last = (*__first).add(*__n);
        __uninitialized_allocator_relocate_allocator_4::<_Tp>(
            &raw mut (*this).__front_cap as *mut allocator<_Tp>,
            *__first,
            last,
            new_begin,
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap = (*this).__begin;
    }

    #[inline]
    pub unsafe fn __relocate_with_pivot_ptr_2(
        this: *mut Self,
        __pivot: *mut _Tp,
        __first: *mut *mut _Tp,
        __n: *mut usize,
        __capacity: *mut usize,
    ) -> *mut _Tp
    where
        _Tp: Destroy<(), (), (), 0, 0, 0> + ConstructMove<*mut _Tp, 0, (), (), (), (), (), (), (), (), (), ()>,
    {
        let result = (*this).__begin;
        let last = (*__first).add(*__n);
        // We relocate elements in reverse order to ensure that a throwing relocation operation leaves the
        // buffer in a valid state.
        __uninitialized_allocator_relocate_allocator_2::<_Tp>(
            &raw mut (*this).__front_cap as *mut allocator<_Tp>,
            __pivot,
            last,
            Self::end(this),
        );
        let relocated_so_far: isize = rt::ptr_diff(last, __pivot);
        (*this).__size = (*this).__size.wrapping_add(relocated_so_far as usize);
        *__n = (*__n).wrapping_sub(relocated_so_far as usize); // The objects in [__pivot, __last) have been destroyed by relocating them.
        let new_begin = (*this).__begin.offset((*__n as isize).wrapping_neg());
        __uninitialized_allocator_relocate_allocator_2::<_Tp>(
            &raw mut (*this).__front_cap as *mut allocator<_Tp>,
            *__first,
            __pivot,
            new_begin,
        );
        (*this).__begin = new_begin;
        (*this).__size = (*this).__size.wrapping_add(*__n);
        *__n = 0; // All the objects have been destroyed by relocating them.
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap = (*this).__begin;
        result
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn __relocate_with_pivot_ptr(
        this: *mut Self,
        __pivot: *mut _Tp,
        __first: *mut *mut _Tp,
        __n: *mut usize,
        __capacity: *mut usize,
    ) -> *mut _Tp
    where
        _Tp: NewWithZone<*mut _Tp, (), false, (), (), false> + Destroy<(), (), (), 0, 0, 0>,
    {
        let result = (*this).__begin;
        let last = (*__first).add(*__n);
        // We relocate elements in reverse order to ensure that a throwing relocation operation leaves the
        // buffer in a valid state.
        __uninitialized_allocator_relocate_allocator::<_Tp>(
            &raw mut (*this).__front_cap as *mut allocator<_Tp>,
            __pivot,
            last,
            Self::end(this),
        );
        let relocated_so_far: isize = rt::ptr_diff(last, __pivot);
        (*this).__size = (*this).__size.wrapping_add(relocated_so_far as usize);
        *__n = (*__n).wrapping_sub(relocated_so_far as usize); // The objects in [__pivot, __last) have been destroyed by relocating them.
        let new_begin = (*this).__begin.offset((*__n as isize).wrapping_neg());
        __uninitialized_allocator_relocate_allocator::<_Tp>(
            &raw mut (*this).__front_cap as *mut allocator<_Tp>,
            *__first,
            __pivot,
            new_begin,
        );
        (*this).__begin = new_begin;
        (*this).__size = (*this).__size.wrapping_add(*__n);
        *__n = 0; // All the objects have been destroyed by relocating them.
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap = (*this).__begin;
        result
    }

    #[inline]
    pub unsafe fn __relocate_with_pivot_ptr_3(
        this: *mut Self,
        __pivot: *mut _Tp,
        __first: *mut *mut _Tp,
        __n: *mut usize,
        __capacity: *mut usize,
    ) -> *mut _Tp {
        let result = (*this).__begin;
        let last = (*__first).add(*__n);
        // We relocate elements in reverse order to ensure that a throwing relocation operation leaves the
        // buffer in a valid state.
        __uninitialized_allocator_relocate_allocator_3::<_Tp>(
            &raw mut (*this).__front_cap as *mut allocator<_Tp>,
            __pivot,
            last,
            Self::end(this),
        );
        let relocated_so_far: isize = rt::ptr_diff(last, __pivot);
        (*this).__size = (*this).__size.wrapping_add(relocated_so_far as usize);
        *__n = (*__n).wrapping_sub(relocated_so_far as usize); // The objects in [__pivot, __last) have been destroyed by relocating them.
        let new_begin = (*this).__begin.offset((*__n as isize).wrapping_neg());
        __uninitialized_allocator_relocate_allocator_3::<_Tp>(
            &raw mut (*this).__front_cap as *mut allocator<_Tp>,
            *__first,
            __pivot,
            new_begin,
        );
        (*this).__begin = new_begin;
        (*this).__size = (*this).__size.wrapping_add(*__n);
        *__n = 0; // All the objects have been destroyed by relocating them.
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap = (*this).__begin;
        result
    }

    #[cfg(feature = "torque_base")]
    #[inline]
    pub unsafe fn __relocate_with_pivot_ptr_4(
        this: *mut Self,
        __pivot: *mut _Tp,
        __first: *mut *mut _Tp,
        __n: *mut usize,
        __capacity: *mut usize,
    ) -> *mut _Tp
    where
        __exception_guard_exceptions<AllocatorDestroyRangeReverse<allocator<_Tp>, *mut _Tp>>: rt::Destroy,
        _Tp: NewWithZone<*mut _Tp, (), false, (), (), false> + Destroy<(), (), (), 0, 0, 0>,
    {
        let result = (*this).__begin;
        let last = (*__first).add(*__n);
        // We relocate elements in reverse order to ensure that a throwing relocation operation leaves the
        // buffer in a valid state.
        __uninitialized_allocator_relocate_allocator_4::<_Tp>(
            &raw mut (*this).__front_cap as *mut allocator<_Tp>,
            __pivot,
            last,
            Self::end(this),
        );
        let relocated_so_far: isize = rt::ptr_diff(last, __pivot);
        (*this).__size = (*this).__size.wrapping_add(relocated_so_far as usize);
        *__n = (*__n).wrapping_sub(relocated_so_far as usize); // The objects in [__pivot, __last) have been destroyed by relocating them.
        let new_begin = (*this).__begin.offset((*__n as isize).wrapping_neg());
        __uninitialized_allocator_relocate_allocator_4::<_Tp>(
            &raw mut (*this).__front_cap as *mut allocator<_Tp>,
            *__first,
            __pivot,
            new_begin,
        );
        (*this).__begin = new_begin;
        (*this).__size = (*this).__size.wrapping_add(*__n);
        *__n = 0; // All the objects have been destroyed by relocating them.
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap = (*this).__begin;
        result
    }
}

impl<T: Copy> __split_buffer_size_layout<__split_buffer<list<T, allocator<T>>>, list<T, allocator<T>>> {
    #[inline]
    pub unsafe fn __relocate_list_2(
        this: *mut Self,
        __first: *mut *mut list<T, allocator<T>>,
        __n: *mut usize,
        __capacity: *mut usize,
    ) where
        __list_imp<T, allocator<T>>: DeleteNode<T>,
    {
        let new_begin = (*this).__begin.offset((*__n as isize).wrapping_neg());
        let last = (*__first).add(*__n);
        __uninitialized_allocator_relocate_list_2::<T>(
            &raw mut (*this).__front_cap as *mut allocator<list<T, allocator<T>>>,
            *__first,
            last,
            new_begin,
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap = (*this).__begin;
    }

    #[inline]
    pub unsafe fn __relocate_list(
        this: *mut Self,
        __first: *mut *mut list<T, allocator<T>>,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin = (*this).__begin.offset((*__n as isize).wrapping_neg());
        let last = (*__first).add(*__n);
        __uninitialized_allocator_relocate_list::<T>(
            &raw mut (*this).__front_cap as *mut allocator<list<T, allocator<T>>>,
            *__first,
            last,
            new_begin,
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap = (*this).__begin;
    }
}

impl<T: Copy, U: Copy> __split_buffer_size_layout<__split_buffer<pair<T, U>>, pair<T, U>> {
    #[inline]
    pub unsafe fn __relocate_pair(
        this: *mut Self,
        __first: *mut *mut pair<T, U>,
        __n: *mut usize,
        __capacity: *mut usize,
    ) where
        T: NewWithZone<*mut T, (), false, (), (), false> + Destroy<(), (), (), 0, 0, 0>,
        U: NewWithZone<*mut U, (), false, (), (), false> + Destroy<(), (), (), 0, 0, 0>,
    {
        let new_begin = (*this).__begin.offset((*__n as isize).wrapping_neg());
        let last = (*__first).add(*__n);
        __uninitialized_allocator_relocate_pair::<T, U>(
            &raw mut (*this).__front_cap as *mut allocator<pair<T, U>>,
            *__first,
            last,
            new_begin,
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap = (*this).__begin;
    }
}

impl<_Tp: Copy, _SplitBuffer: Copy> SetSentinel<_Tp> for __split_buffer_size_layout<_SplitBuffer, _Tp> {
    #[inline(always)]
    unsafe fn __set_sentinel(this: *mut Self, __new_end: *mut _Tp) {
        __split_buffer_size_layout::<_SplitBuffer, _Tp>::__set_sentinel(this, __new_end)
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
#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer<_Tp> {
    pub base: __split_buffer_size_layout<__split_buffer<_Tp>, _Tp>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SplitBufferAllocator<_Tp> {
    pub base: __split_buffer_pointer_layout<_Tp>,
}

#[cfg(feature = "unittests")]
pub type SplitBufferI32Vector = __split_buffer<DictionaryEntry<vector<i32, allocator<i32>>>>;

#[cfg(feature = "unittests")]
pub type SplitBufferU8 = __split_buffer<DictionaryEntry<vector<u8, allocator<u8>>>>;

#[cfg(feature = "unittests")]
pub type SplitBufferU16 = __split_buffer<DictionaryEntry<vector<u16, allocator<u16>>>>;

#[cfg(feature = "v8")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SplitBufferRecyclingZoneAllocator<_Tp> {
    pub base: SplitBufferPointerLayoutPtrRecyclingZoneAllocator<_Tp>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_2<_Tp, _Allocator> {
    pub base: __split_buffer_size_layout_2<_Tp, _Allocator>,
}

#[cfg(feature = "shell")]
pub type SplitBufferStringGlobal = __split_buffer<pair<Global<String>, Global<Module>>>;

#[cfg(feature = "v8")]
pub type SplitBufferAccessorPair = __split_buffer<pair<Handle<AccessorPair>, Handle<NativeContext>>>;

#[cfg(feature = "v8")]
pub type SplitBufferObject = __split_buffer<pair<Handle<Object>, Handle<Object>>>;

#[cfg(feature = "v8")]
pub type SplitBufferSharedFunctionInfo = __split_buffer<pair<Handle<SharedFunctionInfo>, Handle<AbstractCode>>>;

#[cfg(feature = "v8")]
pub type SplitBufferStringHandle = __split_buffer<pair<Handle<crate::src::objects::string::String>, Handle<Object>>>;

#[cfg(not(feature = "libv8.so"))]
#[cfg(feature = "v8")]
pub type SplitBufferFn = __split_buffer<
    pair<Option<unsafe fn(*mut v8_isolate::Isolate, *mut EmbedderGraph, *mut rt::c_void)>, *mut rt::c_void>,
>;

#[cfg(feature = "unittests")]
pub type SplitBufferTestInfo = __split_buffer<
    shared_ptr<
        ParameterizedTestSuiteInfoTestInfo<TurboshaftInstructionSelectorTestWithParam<MachineType>, MachineType>,
    >,
>;

#[cfg(feature = "unittests")]
pub type SplitBufferCopyableAnyTuple = __split_buffer<tuple_4<CopyableAny, CopyableAny, CopyableAny, CopyableAny>>;

#[cfg(feature = "unittests")]
pub type SplitBufferElementOfImplCorpusTypeTupleAllocatorCopyableAny =
    __split_buffer<tuple_4<ElementOfImplCorpusType, ElementOfImplCorpusType, CopyableAny, CopyableAny>>;

pub type SplitBufferElementOfImplCorpusTypeTupleAllocatorElementOfImplCorpusType =
    __split_buffer<tuple_4<ElementOfImplCorpusType, ElementOfImplCorpusType, ElementOfImplCorpusType, u8>>;

#[cfg(feature = "unittests")]
pub type SplitBufferCopyableAnyList = __split_buffer<TupleList<list<CopyableAny, allocator<CopyableAny>>>>;

pub type SplitBufferI32List = __split_buffer<TupleListList<list<i32, allocator<i32>>>>;

#[cfg(feature = "unittests")]
pub type SplitBufferString =
    __split_buffer<TupleList<list<TupleStringBasicStringCopyableAny, allocator<TupleStringBasicStringCopyableAny>>>>;

#[cfg(feature = "unittests")]
pub type SplitBufferElementOfImplCorpusTypeTupleVariant = __split_buffer<
    TupleListList<list<TupleElementOfImplCorpusTypeVariant, allocator<TupleElementOfImplCorpusTypeVariant>>>,
>;

#[cfg(feature = "unittests")]
pub type SplitBufferVariant = __split_buffer<
    TupleList<list<TupleElementOfImplCorpusTypeVariantVariant, allocator<TupleElementOfImplCorpusTypeVariantVariant>>>,
>;

#[cfg(feature = "unittests")]
pub type SplitBufferTuple = __split_buffer<TupleList<list<VariantVariant, allocator<VariantVariant>>>>;

#[cfg(feature = "unittests")]
pub type SplitBufferI8 = __split_buffer<variant_2<__traits_2<i8, ElementOfImplCorpusType>, UnionI8>>;

#[cfg(feature = "unittests")]
pub type SplitBufferElementOfImplCorpusTypeVariantI32 =
    __split_buffer<variant_2<__traits_2<ElementOfImplCorpusType, i32>, UnionElementOfImplCorpusTypeI32>>;

#[cfg(feature = "unittests")]
pub type SplitBufferElementOfImplCorpusTypeVariantU32 =
    __split_buffer<variant_2<__traits_2<ElementOfImplCorpusType, u32>, UnionElementOfImplCorpusTypeU32>>;

#[cfg(feature = "unittests")]
pub type SplitBufferFlag = __split_buffer<variant_2<__traits_2<regexp_flags::Flag, regexp_flags::Flag>, UnionFlag>>;

#[cfg(feature = "testing")]
pub type SplitBufferWasmValue =
    __split_buffer<variant_2<__traits_2<WasmValue, PrintSymbol>, UnionWasmValuePrintSymbol>>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SplitBufferUsize {
    pub base: __split_buffer_size_layout<SplitBufferUsize, usize>,
}

#[cfg(feature = "v8")]
pub type SplitBufferSourceTextModule = SplitBufferRecyclingZoneAllocator<
    *mut Handle<
        InState2<SourceTextModule, { ModuleStatus::EvaluatingAsync as i32 }, { ModuleStatus::Evaluated as i32 }>,
    >,
>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SplitBufferConstructTransaction<_Tp, _Allocator, T> {
    pub __pos: *mut _Tp,
    pub __end: *mut _Tp,
    pub __parent: *mut T,
    pub _of: std::marker::PhantomData<_Allocator>,
}

impl<_Tp: Copy, _Allocator: Copy, T: Copy> SplitBufferConstructTransaction<_Tp, _Allocator, T> {
    #[inline]
    pub unsafe fn new(__parent: *mut T, __p: *mut _Tp, __n: usize) -> Self {
        Self { __pos: __p, __end: __p.add(__n), __parent, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn destroy<U: Copy>(this: *mut Self)
    where
        U: SetSentinel<_Tp>,
    {
        <U as SetSentinel<_Tp>>::__set_sentinel((*this).__parent as *mut U, (*this).__pos);
    }
}

impl rt::Destroy for SplitBufferConstructTransactionStringPtr {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionStringPtr) {
        SplitBufferConstructTransactionStringPtr::destroy::<__split_buffer_pointer_layout<*mut string>>(this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionStringAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionStringAllocator) {
        SplitBufferConstructTransactionStringAllocator::destroy::<
            __split_buffer_size_layout<__split_buffer<string>, string>,
        >(this)
    }
}

impl<T: Copy> SplitBufferAllocator<*mut T> {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __split_buffer_pointer_layout::<*mut T>::new() } }

    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        Self::__destruct_at_end(
            this,
            __split_buffer_pointer_layout::<*mut T>::begin_mut(this as *mut __split_buffer_pointer_layout<*mut T>),
        );
    }

    #[inline]
    pub unsafe fn front(this: *mut Self) -> *mut *mut T {
        __split_buffer_pointer_layout::<*mut T>::begin_mut(this as *mut __split_buffer_pointer_layout<*mut T>)
    }

    #[inline]
    pub unsafe fn pop_front(this: *mut Self) {
        Self::__destruct_at_begin(
            this,
            __split_buffer_pointer_layout::<*mut T>::begin_mut(this as *mut __split_buffer_pointer_layout<*mut T>)
                .add(1),
        );
    }

    #[inline]
    pub unsafe fn pop_back(this: *mut Self) {
        Self::__destruct_at_end(
            this,
            __split_buffer_pointer_layout::<*mut T>::end(this as *mut __split_buffer_pointer_layout<*mut T>).sub(1),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_begin(this: *mut Self, __new_begin: *mut *mut T) {
        Self::__destruct_at_begin_with_true_type(
            this,
            __new_begin,
            false_type { _empty: 0, _of: std::marker::PhantomData },
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end(this: *mut Self, __new_last: *mut *mut T) {
        Self::__destruct_at_end_with_false_type(this, __new_last, rt::zeroed!(false_type));
    }

    #[inline]
    pub unsafe fn __swap_without_allocator(this: *mut Self, __other: *mut Self) {
        __split_buffer_pointer_layout::<*mut T>::__swap_without_allocator(
            this as *mut __split_buffer_pointer_layout<*mut T>,
            &raw mut (*__other).base,
        );
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __construct_at_end(
        this: *mut Self,
        __first: move_iterator<*mut *mut T>,
        __last: move_iterator<*mut *mut T>,
    ) where
        SplitBufferConstructTransaction<*mut T, allocator<*mut T>, Self>: rt::Destroy,
    {
        Self::__construct_at_end_with_size(
            this,
            __first,
            distance::<move_iterator<*mut *mut T>>(__first, __last) as usize,
        );
    }

    #[inline]
    pub unsafe fn __construct_at_end_2(
        this: *mut Self,
        __first: move_iterator<*mut *mut T>,
        __last: move_iterator<*mut *mut T>,
    ) where
        SplitBufferConstructTransaction<*mut T, allocator<*mut T>, Self>: rt::Destroy,
    {
        Self::__construct_at_end_with_size_2(
            this,
            __first,
            distance::<move_iterator<*mut *mut T>>(__first, __last) as usize,
        );
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __construct_at_end_with_size(this: *mut Self, mut __first: move_iterator<*mut *mut T>, __n: usize)
    where
        SplitBufferConstructTransaction<*mut T, allocator<*mut T>, Self>: rt::Destroy,
    {
        rt::scoped!(
            SplitBufferConstructTransaction<*mut T, allocator<*mut T>, Self>,
            tx = SplitBufferConstructTransaction::<*mut T, allocator<*mut T>, SplitBufferAllocator<*mut T>>::new(
                this,
                __split_buffer_pointer_layout::<*mut T>::end(this as *mut __split_buffer_pointer_layout<*mut T>),
                __n
            )
        );
        while tx.__pos != tx.__end {
            allocator_traits::<allocator<*mut T>>::construct_ref_3::<allocator<*mut T>, *mut T>(
                *__split_buffer_pointer_layout::<*mut T>::__get_allocator(
                    this as *mut __split_buffer_pointer_layout<*mut T>,
                ),
                tx.__pos,
                *move_iterator::<*mut *mut T>::deref(&raw const __first),
            );
            tx.__pos = tx.__pos.add(1);
            move_iterator::<*mut *mut T>::inc(&raw mut __first);
        }
    }

    #[inline]
    pub unsafe fn __construct_at_end_with_size_2(this: *mut Self, mut __first: move_iterator<*mut *mut T>, __n: usize)
    where
        SplitBufferConstructTransaction<*mut T, allocator<*mut T>, Self>: rt::Destroy,
    {
        rt::scoped!(
            SplitBufferConstructTransaction<*mut T, allocator<*mut T>, Self>,
            tx = SplitBufferConstructTransaction::<*mut T, allocator<*mut T>, SplitBufferAllocator<*mut T>>::new(
                this,
                __split_buffer_pointer_layout::<*mut T>::end(this as *mut __split_buffer_pointer_layout<*mut T>),
                __n
            )
        );
        while tx.__pos != tx.__end {
            allocator_traits::<allocator<*mut T>>::construct_allocator_6::<*mut T>(
                *__split_buffer_pointer_layout::<*mut T>::__get_allocator(
                    this as *mut __split_buffer_pointer_layout<*mut T>,
                ),
                tx.__pos,
                *move_iterator::<*mut *mut T>::deref(&raw const __first),
            );
            tx.__pos = tx.__pos.add(1);
            move_iterator::<*mut *mut T>::inc(&raw mut __first);
        }
    }

    #[inline]
    pub unsafe fn __destruct_at_begin_with_true_type(this: *mut Self, __new_begin: *mut *mut T, p2: false_type) {
        __split_buffer_pointer_layout::<*mut T>::__set_valid_range(
            this as *mut __split_buffer_pointer_layout<*mut T>,
            __new_begin,
            __split_buffer_pointer_layout::<*mut T>::end(this as *mut __split_buffer_pointer_layout<*mut T>),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_with_false_type(this: *mut Self, __new_last: *mut *mut T, p2: false_type) {
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        let end = __new_last;
        __split_buffer_pointer_layout::<*mut T>::__set_sentinel(
            this as *mut __split_buffer_pointer_layout<*mut T>,
            end,
        );
    }

    #[inline]
    pub unsafe fn with_cap(mut __cap: usize, __start: usize, __a: allocator<*mut T>) -> Self {
        let mut this = Self { base: __split_buffer_pointer_layout::<*mut T>::with_alloc(__a) };
        if __cap > 0 {
            let allocation = __allocate_at_least_mut::<allocator<*mut T>, *mut T>(
                __split_buffer_pointer_layout::<*mut T>::__get_allocator(
                    &raw mut this as *mut __split_buffer_pointer_layout<*mut T>,
                ),
                __cap,
            );
            __split_buffer_pointer_layout::<*mut T>::__set_data(
                &raw mut this as *mut __split_buffer_pointer_layout<*mut T>,
                allocation.ptr,
            );
            __cap = allocation.count;
        }
        let begin = __split_buffer_pointer_layout::<*mut T>::__front_cap(
            &raw mut this as *mut __split_buffer_pointer_layout<*mut T>,
        )
        .add(__start);
        __split_buffer_pointer_layout::<*mut T>::__set_valid_range(
            &raw mut this as *mut __split_buffer_pointer_layout<*mut T>,
            begin,
            begin,
        );
        __split_buffer_pointer_layout::<*mut T>::__set_capacity(
            &raw mut this as *mut __split_buffer_pointer_layout<*mut T>,
            __cap,
        );
        this
    }

    #[inline]
    pub unsafe fn with_cap_2(mut __cap: usize, __start: usize, __a: allocator<*mut T>) -> Self {
        let mut this = Self { base: __split_buffer_pointer_layout::<*mut T>::with_alloc(__a) };
        if __cap > 0 {
            let allocation: __allocation_result<*mut *mut T> = __allocate_at_least_mut_allocator::<*mut T>(
                __split_buffer_pointer_layout::<*mut T>::__get_allocator(
                    &raw mut this as *mut __split_buffer_pointer_layout<*mut T>,
                ),
                __cap,
            );
            __split_buffer_pointer_layout::<*mut T>::__set_data(
                &raw mut this as *mut __split_buffer_pointer_layout<*mut T>,
                allocation.ptr,
            );
            __cap = allocation.count;
        }
        let begin: *mut *mut T = __split_buffer_pointer_layout::<*mut T>::__front_cap(
            &raw mut this as *mut __split_buffer_pointer_layout<*mut T>,
        )
        .add(__start);
        __split_buffer_pointer_layout::<*mut T>::__set_valid_range(
            &raw mut this as *mut __split_buffer_pointer_layout<*mut T>,
            begin,
            begin,
        );
        __split_buffer_pointer_layout::<*mut T>::__set_capacity(
            &raw mut this as *mut __split_buffer_pointer_layout<*mut T>,
            __cap,
        );
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        Self::clear(this);
        if !__split_buffer_pointer_layout::<*mut T>::__front_cap(this as *mut __split_buffer_pointer_layout<*mut T>)
            .is_null()
        {
            allocator_traits::<allocator<*mut T>>::deallocate::<*mut T>(
                __split_buffer_pointer_layout::<*mut T>::__get_allocator(
                    this as *mut __split_buffer_pointer_layout<*mut T>,
                ),
                __split_buffer_pointer_layout::<*mut T>::__front_cap(
                    this as *mut __split_buffer_pointer_layout<*mut T>,
                ),
                __split_buffer_pointer_layout::<*mut T>::capacity(this as *const __split_buffer_pointer_layout<*mut T>),
            );
        }
    }

    #[inline]
    pub unsafe fn destroy_2(this: *mut Self) {
        Self::clear(this);
        if !__split_buffer_pointer_layout::<*mut T>::__front_cap(this as *mut __split_buffer_pointer_layout<*mut T>)
            .is_null()
        {
            allocator_traits::<allocator<*mut T>>::deallocate_allocator(
                __split_buffer_pointer_layout::<*mut T>::__get_allocator(
                    this as *mut __split_buffer_pointer_layout<*mut T>,
                ),
                __split_buffer_pointer_layout::<*mut T>::__front_cap(
                    this as *mut __split_buffer_pointer_layout<*mut T>,
                ),
                __split_buffer_pointer_layout::<*mut T>::capacity(this as *const __split_buffer_pointer_layout<*mut T>),
            );
        }
    }

    #[inline]
    pub unsafe fn swap(this: *mut Self, __x: *mut Self) {
        __split_buffer_pointer_layout::<*mut T>::swap(
            this as *mut __split_buffer_pointer_layout<*mut T>,
            __x as *mut __split_buffer_pointer_layout<*mut T>,
        );
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn emplace_front(this: *mut Self, __args: *mut *mut T)
    where
        SplitBufferConstructTransaction<*mut T, allocator<*mut T>, Self>: rt::Destroy,
        Self: rt::Destroy,
    {
        if __split_buffer_pointer_layout::<*mut T>::__front_spare(this as *const __split_buffer_pointer_layout<*mut T>)
            == 0
        {
            let end = __split_buffer_pointer_layout::<*mut T>::end(this as *mut __split_buffer_pointer_layout<*mut T>);
            if __split_buffer_pointer_layout::<*mut T>::__back_spare(
                this as *const __split_buffer_pointer_layout<*mut T>,
            ) > 0
            {
                // The elements are pressed up against the front of the buffer: we need to move them back a
                // little bit to make `emplace_front` have amortised O(1) complexity.
                let mut d = __split_buffer_pointer_layout::<*mut T>::__back_spare(
                    this as *const __split_buffer_pointer_layout<*mut T>,
                ) as isize;
                d = d.wrapping_add(1) / 2;
                let new_end = end.offset(d);
                __split_buffer_pointer_layout::<*mut T>::__set_valid_range(
                    this as *mut __split_buffer_pointer_layout<*mut T>,
                    move_backward::<*mut *mut T>(
                        __split_buffer_pointer_layout::<*mut T>::begin_mut(
                            this as *mut __split_buffer_pointer_layout<*mut T>,
                        ),
                        end,
                        new_end,
                    ),
                    new_end,
                );
            } else {
                let c: usize = 2usize
                    .wrapping_mul(__split_buffer_pointer_layout::<*mut T>::capacity(
                        this as *const __split_buffer_pointer_layout<*mut T>,
                    ))
                    .max(1);
                rt::scoped!(
                    Self,
                    t = Self::with_cap(
                        c,
                        c.wrapping_add(3) / 4,
                        *__split_buffer_pointer_layout::<*mut T>::__get_allocator(
                            this as *mut __split_buffer_pointer_layout<*mut T>
                        )
                    )
                );
                Self::__construct_at_end(
                    &raw mut t,
                    move_iterator::<*mut *mut T>::new(__split_buffer_pointer_layout::<*mut T>::begin_mut(
                        this as *mut __split_buffer_pointer_layout<*mut T>,
                    )),
                    move_iterator::<*mut *mut T>::new(end),
                );
                __split_buffer_pointer_layout::<*mut T>::__swap_without_allocator(
                    this as *mut __split_buffer_pointer_layout<*mut T>,
                    &raw mut t.base,
                );
            }
        }
        allocator_traits::<allocator<*mut T>>::construct_ref_3::<allocator<*mut T>, *mut T>(
            *__split_buffer_pointer_layout::<*mut T>::__get_allocator(
                this as *mut __split_buffer_pointer_layout<*mut T>,
            ),
            __split_buffer_pointer_layout::<*mut T>::begin_mut(this as *mut __split_buffer_pointer_layout<*mut T>)
                .sub(1),
            *__args,
        );
        __split_buffer_pointer_layout::<*mut T>::__set_valid_range_usize(
            this as *mut __split_buffer_pointer_layout<*mut T>,
            __split_buffer_pointer_layout::<*mut T>::begin_mut(this as *mut __split_buffer_pointer_layout<*mut T>)
                .sub(1),
            __split_buffer_pointer_layout::<*mut T>::size(this as *const __split_buffer_pointer_layout<*mut T>)
                .wrapping_add(1),
        );
    }

    #[inline]
    pub unsafe fn emplace_front_2(this: *mut Self, __args: *mut *mut T)
    where
        SplitBufferConstructTransaction<*mut T, allocator<*mut T>, Self>: rt::Destroy,
        Self: rt::Destroy,
    {
        if __split_buffer_pointer_layout::<*mut T>::__front_spare(this as *const __split_buffer_pointer_layout<*mut T>)
            == 0
        {
            let end: *mut *mut T =
                __split_buffer_pointer_layout::<*mut T>::end(this as *mut __split_buffer_pointer_layout<*mut T>);
            if __split_buffer_pointer_layout::<*mut T>::__back_spare(
                this as *const __split_buffer_pointer_layout<*mut T>,
            ) > 0
            {
                // The elements are pressed up against the front of the buffer: we need to move them back a
                // little bit to make `emplace_front` have amortised O(1) complexity.
                let mut d = __split_buffer_pointer_layout::<*mut T>::__back_spare(
                    this as *const __split_buffer_pointer_layout<*mut T>,
                ) as isize;
                d = d.wrapping_add(1) / 2;
                let new_end = end.offset(d);
                __split_buffer_pointer_layout::<*mut T>::__set_valid_range(
                    this as *mut __split_buffer_pointer_layout<*mut T>,
                    move_backward_ptr::<*mut T>(
                        __split_buffer_pointer_layout::<*mut T>::begin_mut(
                            this as *mut __split_buffer_pointer_layout<*mut T>,
                        ),
                        end,
                        new_end,
                    ),
                    new_end,
                );
            } else {
                let c: usize = 2usize
                    .wrapping_mul(__split_buffer_pointer_layout::<*mut T>::capacity(
                        this as *const __split_buffer_pointer_layout<*mut T>,
                    ))
                    .max(1);
                rt::scoped!(
                    Self,
                    t = Self::with_cap_2(
                        c,
                        c.wrapping_add(3) / 4,
                        *__split_buffer_pointer_layout::<*mut T>::__get_allocator(
                            this as *mut __split_buffer_pointer_layout<*mut T>
                        )
                    )
                );
                Self::__construct_at_end_2(
                    &raw mut t,
                    move_iterator::<*mut *mut T>::new(__split_buffer_pointer_layout::<*mut T>::begin_mut(
                        this as *mut __split_buffer_pointer_layout<*mut T>,
                    )),
                    move_iterator::<*mut *mut T>::new(end),
                );
                __split_buffer_pointer_layout::<*mut T>::__swap_without_allocator(
                    this as *mut __split_buffer_pointer_layout<*mut T>,
                    &raw mut t.base,
                );
            }
        }
        allocator_traits::<allocator<*mut T>>::construct_allocator_6::<*mut T>(
            *__split_buffer_pointer_layout::<*mut T>::__get_allocator(
                this as *mut __split_buffer_pointer_layout<*mut T>,
            ),
            __split_buffer_pointer_layout::<*mut T>::begin_mut(this as *mut __split_buffer_pointer_layout<*mut T>)
                .sub(1),
            *__args,
        );
        __split_buffer_pointer_layout::<*mut T>::__set_valid_range_usize(
            this as *mut __split_buffer_pointer_layout<*mut T>,
            __split_buffer_pointer_layout::<*mut T>::begin_mut(this as *mut __split_buffer_pointer_layout<*mut T>)
                .sub(1),
            __split_buffer_pointer_layout::<*mut T>::size(this as *const __split_buffer_pointer_layout<*mut T>)
                .wrapping_add(1),
        );
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn emplace_back(this: *mut Self, __args: *mut *mut T)
    where
        SplitBufferConstructTransaction<*mut T, allocator<*mut T>, Self>: rt::Destroy,
        Self: rt::Destroy,
    {
        let mut end = __split_buffer_pointer_layout::<*mut T>::end(this as *mut __split_buffer_pointer_layout<*mut T>);
        if __split_buffer_pointer_layout::<*mut T>::__back_spare(this as *const __split_buffer_pointer_layout<*mut T>)
            == 0
        {
            if __split_buffer_pointer_layout::<*mut T>::__front_spare(
                this as *const __split_buffer_pointer_layout<*mut T>,
            ) > 0
            {
                let mut d = __split_buffer_pointer_layout::<*mut T>::__front_spare(
                    this as *const __split_buffer_pointer_layout<*mut T>,
                ) as isize;
                d = d.wrapping_add(1) / 2;
                end = move_::<*mut *mut T, *mut *mut T>(
                    __split_buffer_pointer_layout::<*mut T>::begin_mut(
                        this as *mut __split_buffer_pointer_layout<*mut T>,
                    ),
                    end,
                    __split_buffer_pointer_layout::<*mut T>::begin_mut(
                        this as *mut __split_buffer_pointer_layout<*mut T>,
                    )
                    .offset(d.wrapping_neg()),
                );
                __split_buffer_pointer_layout::<*mut T>::__set_valid_range(
                    this as *mut __split_buffer_pointer_layout<*mut T>,
                    __split_buffer_pointer_layout::<*mut T>::begin_mut(
                        this as *mut __split_buffer_pointer_layout<*mut T>,
                    )
                    .offset(d.wrapping_neg()),
                    end,
                );
            } else {
                let c: usize = 2usize
                    .wrapping_mul(__split_buffer_pointer_layout::<*mut T>::capacity(
                        this as *const __split_buffer_pointer_layout<*mut T>,
                    ))
                    .max(1);
                rt::scoped!(
                    Self,
                    t = Self::with_cap(
                        c,
                        c / 4,
                        *__split_buffer_pointer_layout::<*mut T>::__get_allocator(
                            this as *mut __split_buffer_pointer_layout<*mut T>
                        )
                    )
                );
                Self::__construct_at_end(
                    &raw mut t,
                    move_iterator::<*mut *mut T>::new(__split_buffer_pointer_layout::<*mut T>::begin_mut(
                        this as *mut __split_buffer_pointer_layout<*mut T>,
                    )),
                    move_iterator::<*mut *mut T>::new(end),
                );
                __split_buffer_pointer_layout::<*mut T>::__swap_without_allocator(
                    this as *mut __split_buffer_pointer_layout<*mut T>,
                    &raw mut t.base,
                );
            }
        }
        allocator_traits::<allocator<*mut T>>::construct_ref_3::<allocator<*mut T>, *mut T>(
            *__split_buffer_pointer_layout::<*mut T>::__get_allocator(
                this as *mut __split_buffer_pointer_layout<*mut T>,
            ),
            end,
            *__args,
        );
        end = end.add(1);
        __split_buffer_pointer_layout::<*mut T>::__set_sentinel(
            this as *mut __split_buffer_pointer_layout<*mut T>,
            end,
        );
    }

    #[inline]
    pub unsafe fn emplace_back_2(this: *mut Self, __args: *mut *mut T)
    where
        SplitBufferConstructTransaction<*mut T, allocator<*mut T>, Self>: rt::Destroy,
        Self: rt::Destroy,
    {
        let mut end: *mut *mut T =
            __split_buffer_pointer_layout::<*mut T>::end(this as *mut __split_buffer_pointer_layout<*mut T>);
        if __split_buffer_pointer_layout::<*mut T>::__back_spare(this as *const __split_buffer_pointer_layout<*mut T>)
            == 0
        {
            if __split_buffer_pointer_layout::<*mut T>::__front_spare(
                this as *const __split_buffer_pointer_layout<*mut T>,
            ) > 0
            {
                let mut d = __split_buffer_pointer_layout::<*mut T>::__front_spare(
                    this as *const __split_buffer_pointer_layout<*mut T>,
                ) as isize;
                d = d.wrapping_add(1) / 2;
                end = move_ptr::<*mut T>(
                    __split_buffer_pointer_layout::<*mut T>::begin_mut(
                        this as *mut __split_buffer_pointer_layout<*mut T>,
                    ),
                    end,
                    __split_buffer_pointer_layout::<*mut T>::begin_mut(
                        this as *mut __split_buffer_pointer_layout<*mut T>,
                    )
                    .offset(d.wrapping_neg()),
                );
                __split_buffer_pointer_layout::<*mut T>::__set_valid_range(
                    this as *mut __split_buffer_pointer_layout<*mut T>,
                    __split_buffer_pointer_layout::<*mut T>::begin_mut(
                        this as *mut __split_buffer_pointer_layout<*mut T>,
                    )
                    .offset(d.wrapping_neg()),
                    end,
                );
            } else {
                let c: usize = 2usize
                    .wrapping_mul(__split_buffer_pointer_layout::<*mut T>::capacity(
                        this as *const __split_buffer_pointer_layout<*mut T>,
                    ))
                    .max(1);
                rt::scoped!(
                    Self,
                    t = Self::with_cap_2(
                        c,
                        c / 4,
                        *__split_buffer_pointer_layout::<*mut T>::__get_allocator(
                            this as *mut __split_buffer_pointer_layout<*mut T>
                        )
                    )
                );
                Self::__construct_at_end_2(
                    &raw mut t,
                    move_iterator::<*mut *mut T>::new(__split_buffer_pointer_layout::<*mut T>::begin_mut(
                        this as *mut __split_buffer_pointer_layout<*mut T>,
                    )),
                    move_iterator::<*mut *mut T>::new(end),
                );
                __split_buffer_pointer_layout::<*mut T>::__swap_without_allocator(
                    this as *mut __split_buffer_pointer_layout<*mut T>,
                    &raw mut t.base,
                );
            }
        }
        allocator_traits::<allocator<*mut T>>::construct_allocator_6::<*mut T>(
            *__split_buffer_pointer_layout::<*mut T>::__get_allocator(
                this as *mut __split_buffer_pointer_layout<*mut T>,
            ),
            end,
            *__args,
        );
        end = end.add(1);
        __split_buffer_pointer_layout::<*mut T>::__set_sentinel(
            this as *mut __split_buffer_pointer_layout<*mut T>,
            end,
        );
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> SplitBufferRecyclingZoneAllocator<*mut T> {
    #[inline]
    pub unsafe fn new(__a: RecyclingZoneAllocator<*mut T>) -> Self {
        Self { base: SplitBufferPointerLayoutPtrRecyclingZoneAllocator::<*mut T>::new(__a) }
    }

    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        Self::__destruct_at_end(
            this,
            SplitBufferPointerLayoutPtrRecyclingZoneAllocator::<*mut T>::begin_mut(
                this as *mut SplitBufferPointerLayoutPtrRecyclingZoneAllocator<*mut T>,
            ),
        );
    }

    #[inline]
    pub unsafe fn front(this: *mut Self) -> *mut *mut T {
        SplitBufferPointerLayoutPtrRecyclingZoneAllocator::<*mut T>::begin_mut(
            this as *mut SplitBufferPointerLayoutPtrRecyclingZoneAllocator<*mut T>,
        )
    }

    #[inline]
    pub unsafe fn pop_front(this: *mut Self) {
        Self::__destruct_at_begin(
            this,
            SplitBufferPointerLayoutPtrRecyclingZoneAllocator::<*mut T>::begin_mut(
                this as *mut SplitBufferPointerLayoutPtrRecyclingZoneAllocator<*mut T>,
            )
            .add(1),
        );
    }

    #[inline]
    pub unsafe fn pop_back(this: *mut Self) {
        Self::__destruct_at_end(
            this,
            SplitBufferPointerLayoutPtrRecyclingZoneAllocator::<*mut T>::end(
                this as *mut SplitBufferPointerLayoutPtrRecyclingZoneAllocator<*mut T>,
            )
            .sub(1),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_begin(this: *mut Self, __new_begin: *mut *mut T) {
        Self::__destruct_at_begin_with_true_type(
            this,
            __new_begin,
            false_type { _empty: 0, _of: std::marker::PhantomData },
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end(this: *mut Self, __new_last: *mut *mut T) {
        Self::__destruct_at_end_with_false_type(this, __new_last, rt::zeroed!(false_type));
    }

    #[inline]
    pub unsafe fn __swap_without_allocator(this: *mut Self, __other: *mut Self) {
        SplitBufferPointerLayoutPtrRecyclingZoneAllocator::<*mut T>::__swap_without_allocator(
            this as *mut SplitBufferPointerLayoutPtrRecyclingZoneAllocator<*mut T>,
            &raw mut (*__other).base,
        );
    }

    #[inline]
    pub unsafe fn __construct_at_end(
        this: *mut Self,
        __first: move_iterator<*mut *mut T>,
        __last: move_iterator<*mut *mut T>,
    ) where
        SplitBufferConstructTransaction<*mut T, RecyclingZoneAllocator<*mut T>, Self>: rt::Destroy,
    {
        Self::__construct_at_end_with_size(
            this,
            __first,
            distance::<move_iterator<*mut *mut T>>(__first, __last) as usize,
        );
    }

    #[inline]
    pub unsafe fn __construct_at_end_with_size(this: *mut Self, mut __first: move_iterator<*mut *mut T>, __n: usize)
    where
        SplitBufferConstructTransaction<*mut T, RecyclingZoneAllocator<*mut T>, Self>: rt::Destroy,
    {
        rt::scoped!(
            SplitBufferConstructTransaction<*mut T, RecyclingZoneAllocator<*mut T>, Self>,
            tx = SplitBufferConstructTransaction::<
                *mut T,
                RecyclingZoneAllocator<*mut T>,
                SplitBufferRecyclingZoneAllocator<*mut T>,
            >::new(
                this,
                SplitBufferPointerLayoutPtrRecyclingZoneAllocator::<*mut T>::end(
                    this as *mut SplitBufferPointerLayoutPtrRecyclingZoneAllocator<*mut T>
                ),
                __n
            )
        );
        while tx.__pos != tx.__end {
            allocator_traits::<RecyclingZoneAllocator<*mut T>>::construct_ref_3::<
                *mut RecyclingZoneAllocator<*mut T>,
                *mut T,
            >(
                SplitBufferPointerLayoutPtrRecyclingZoneAllocator::<*mut T>::__get_allocator(
                    this as *mut SplitBufferPointerLayoutPtrRecyclingZoneAllocator<*mut T>,
                ),
                tx.__pos,
                *move_iterator::<*mut *mut T>::deref(&raw const __first),
            );
            tx.__pos = tx.__pos.add(1);
            move_iterator::<*mut *mut T>::inc(&raw mut __first);
        }
    }

    #[inline]
    pub unsafe fn __destruct_at_begin_with_true_type(this: *mut Self, __new_begin: *mut *mut T, p2: false_type) {
        SplitBufferPointerLayoutPtrRecyclingZoneAllocator::<*mut T>::__set_valid_range(
            this as *mut SplitBufferPointerLayoutPtrRecyclingZoneAllocator<*mut T>,
            __new_begin,
            SplitBufferPointerLayoutPtrRecyclingZoneAllocator::<*mut T>::end(
                this as *mut SplitBufferPointerLayoutPtrRecyclingZoneAllocator<*mut T>,
            ),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_with_false_type(this: *mut Self, __new_last: *mut *mut T, p2: false_type) {
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        let end = __new_last;
        SplitBufferPointerLayoutPtrRecyclingZoneAllocator::<*mut T>::__set_sentinel(
            this as *mut SplitBufferPointerLayoutPtrRecyclingZoneAllocator<*mut T>,
            end,
        );
    }

    #[inline]
    pub unsafe fn with_cap(mut __cap: usize, __start: usize, __a: RecyclingZoneAllocator<*mut T>) -> Self {
        let mut this = Self { base: SplitBufferPointerLayoutPtrRecyclingZoneAllocator::<*mut T>::new(__a) };
        if __cap > 0 {
            let allocation = __allocate_at_least_mut::<RecyclingZoneAllocator<*mut T>, *mut T>(
                SplitBufferPointerLayoutPtrRecyclingZoneAllocator::<*mut T>::__get_allocator(
                    &raw mut this as *mut SplitBufferPointerLayoutPtrRecyclingZoneAllocator<*mut T>,
                ),
                __cap,
            );
            SplitBufferPointerLayoutPtrRecyclingZoneAllocator::<*mut T>::__set_data(
                &raw mut this as *mut SplitBufferPointerLayoutPtrRecyclingZoneAllocator<*mut T>,
                allocation.ptr,
            );
            __cap = allocation.count;
        }
        let begin = SplitBufferPointerLayoutPtrRecyclingZoneAllocator::<*mut T>::__front_cap(
            &raw mut this as *mut SplitBufferPointerLayoutPtrRecyclingZoneAllocator<*mut T>,
        )
        .add(__start);
        SplitBufferPointerLayoutPtrRecyclingZoneAllocator::<*mut T>::__set_valid_range(
            &raw mut this as *mut SplitBufferPointerLayoutPtrRecyclingZoneAllocator<*mut T>,
            begin,
            begin,
        );
        SplitBufferPointerLayoutPtrRecyclingZoneAllocator::<*mut T>::__set_capacity(
            &raw mut this as *mut SplitBufferPointerLayoutPtrRecyclingZoneAllocator<*mut T>,
            __cap,
        );
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        Self::clear(this);
        if !SplitBufferPointerLayoutPtrRecyclingZoneAllocator::<*mut T>::__front_cap(
            this as *mut SplitBufferPointerLayoutPtrRecyclingZoneAllocator<*mut T>,
        )
        .is_null()
        {
            allocator_traits::<RecyclingZoneAllocator<*mut T>>::deallocate::<*mut T>(
                SplitBufferPointerLayoutPtrRecyclingZoneAllocator::<*mut T>::__get_allocator(
                    this as *mut SplitBufferPointerLayoutPtrRecyclingZoneAllocator<*mut T>,
                ),
                SplitBufferPointerLayoutPtrRecyclingZoneAllocator::<*mut T>::__front_cap(
                    this as *mut SplitBufferPointerLayoutPtrRecyclingZoneAllocator<*mut T>,
                ),
                SplitBufferPointerLayoutPtrRecyclingZoneAllocator::<*mut T>::capacity(
                    this as *const SplitBufferPointerLayoutPtrRecyclingZoneAllocator<*mut T>,
                ),
            );
        }
    }

    #[inline]
    pub unsafe fn new_move(__c: *mut Self) -> Self {
        let this = Self { base: (*__c).base };
        SplitBufferPointerLayoutPtrRecyclingZoneAllocator::<*mut T>::__reset(
            __c as *mut SplitBufferPointerLayoutPtrRecyclingZoneAllocator<*mut T>,
        );
        this
    }

    #[inline]
    pub unsafe fn emplace_front(this: *mut Self, __args: *mut *mut T)
    where
        SplitBufferConstructTransaction<*mut T, RecyclingZoneAllocator<*mut T>, Self>: rt::Destroy,
    {
        if SplitBufferPointerLayoutPtrRecyclingZoneAllocator::<*mut T>::__front_spare(
            this as *const SplitBufferPointerLayoutPtrRecyclingZoneAllocator<*mut T>,
        ) == 0
        {
            let end = SplitBufferPointerLayoutPtrRecyclingZoneAllocator::<*mut T>::end(
                this as *mut SplitBufferPointerLayoutPtrRecyclingZoneAllocator<*mut T>,
            );
            if SplitBufferPointerLayoutPtrRecyclingZoneAllocator::<*mut T>::__back_spare(
                this as *const SplitBufferPointerLayoutPtrRecyclingZoneAllocator<*mut T>,
            ) > 0
            {
                // The elements are pressed up against the front of the buffer: we need to move them back a
                // little bit to make `emplace_front` have amortised O(1) complexity.
                let mut d = SplitBufferPointerLayoutPtrRecyclingZoneAllocator::<*mut T>::__back_spare(
                    this as *const SplitBufferPointerLayoutPtrRecyclingZoneAllocator<*mut T>,
                ) as isize;
                d = d.wrapping_add(1) / 2;
                let new_end = end.offset(d);
                SplitBufferPointerLayoutPtrRecyclingZoneAllocator::<*mut T>::__set_valid_range(
                    this as *mut SplitBufferPointerLayoutPtrRecyclingZoneAllocator<*mut T>,
                    move_backward::<*mut *mut T>(
                        SplitBufferPointerLayoutPtrRecyclingZoneAllocator::<*mut T>::begin_mut(
                            this as *mut SplitBufferPointerLayoutPtrRecyclingZoneAllocator<*mut T>,
                        ),
                        end,
                        new_end,
                    ),
                    new_end,
                );
            } else {
                let c: usize = 2usize
                    .wrapping_mul(SplitBufferPointerLayoutPtrRecyclingZoneAllocator::<*mut T>::capacity(
                        this as *const SplitBufferPointerLayoutPtrRecyclingZoneAllocator<*mut T>,
                    ))
                    .max(1);
                rt::scoped!(
                    Self,
                    t = Self::with_cap(
                        c,
                        c.wrapping_add(3) / 4,
                        *SplitBufferPointerLayoutPtrRecyclingZoneAllocator::<*mut T>::__get_allocator(
                            this as *mut SplitBufferPointerLayoutPtrRecyclingZoneAllocator<*mut T>
                        )
                    )
                );
                Self::__construct_at_end(
                    &raw mut t,
                    move_iterator::<*mut *mut T>::new(
                        SplitBufferPointerLayoutPtrRecyclingZoneAllocator::<*mut T>::begin_mut(
                            this as *mut SplitBufferPointerLayoutPtrRecyclingZoneAllocator<*mut T>,
                        ),
                    ),
                    move_iterator::<*mut *mut T>::new(end),
                );
                SplitBufferPointerLayoutPtrRecyclingZoneAllocator::<*mut T>::__swap_without_allocator(
                    this as *mut SplitBufferPointerLayoutPtrRecyclingZoneAllocator<*mut T>,
                    &raw mut t.base,
                );
            }
        }
        allocator_traits::<RecyclingZoneAllocator<*mut T>>::construct_ref_3::<
            *mut RecyclingZoneAllocator<*mut T>,
            *mut T,
        >(
            SplitBufferPointerLayoutPtrRecyclingZoneAllocator::<*mut T>::__get_allocator(
                this as *mut SplitBufferPointerLayoutPtrRecyclingZoneAllocator<*mut T>,
            ),
            SplitBufferPointerLayoutPtrRecyclingZoneAllocator::<*mut T>::begin_mut(
                this as *mut SplitBufferPointerLayoutPtrRecyclingZoneAllocator<*mut T>,
            )
            .sub(1),
            *__args,
        );
        SplitBufferPointerLayoutPtrRecyclingZoneAllocator::<*mut T>::__set_valid_range_usize(
            this as *mut SplitBufferPointerLayoutPtrRecyclingZoneAllocator<*mut T>,
            SplitBufferPointerLayoutPtrRecyclingZoneAllocator::<*mut T>::begin_mut(
                this as *mut SplitBufferPointerLayoutPtrRecyclingZoneAllocator<*mut T>,
            )
            .sub(1),
            SplitBufferPointerLayoutPtrRecyclingZoneAllocator::<*mut T>::size(
                this as *const SplitBufferPointerLayoutPtrRecyclingZoneAllocator<*mut T>,
            )
            .wrapping_add(1),
        );
    }

    #[inline]
    pub unsafe fn emplace_back(this: *mut Self, __args: *mut *mut T)
    where
        SplitBufferConstructTransaction<*mut T, RecyclingZoneAllocator<*mut T>, Self>: rt::Destroy,
    {
        let mut end = SplitBufferPointerLayoutPtrRecyclingZoneAllocator::<*mut T>::end(
            this as *mut SplitBufferPointerLayoutPtrRecyclingZoneAllocator<*mut T>,
        );
        if SplitBufferPointerLayoutPtrRecyclingZoneAllocator::<*mut T>::__back_spare(
            this as *const SplitBufferPointerLayoutPtrRecyclingZoneAllocator<*mut T>,
        ) == 0
        {
            if SplitBufferPointerLayoutPtrRecyclingZoneAllocator::<*mut T>::__front_spare(
                this as *const SplitBufferPointerLayoutPtrRecyclingZoneAllocator<*mut T>,
            ) > 0
            {
                let mut d = SplitBufferPointerLayoutPtrRecyclingZoneAllocator::<*mut T>::__front_spare(
                    this as *const SplitBufferPointerLayoutPtrRecyclingZoneAllocator<*mut T>,
                ) as isize;
                d = d.wrapping_add(1) / 2;
                end = move_::<*mut *mut T, *mut *mut T>(
                    SplitBufferPointerLayoutPtrRecyclingZoneAllocator::<*mut T>::begin_mut(
                        this as *mut SplitBufferPointerLayoutPtrRecyclingZoneAllocator<*mut T>,
                    ),
                    end,
                    SplitBufferPointerLayoutPtrRecyclingZoneAllocator::<*mut T>::begin_mut(
                        this as *mut SplitBufferPointerLayoutPtrRecyclingZoneAllocator<*mut T>,
                    )
                    .offset(d.wrapping_neg()),
                );
                SplitBufferPointerLayoutPtrRecyclingZoneAllocator::<*mut T>::__set_valid_range(
                    this as *mut SplitBufferPointerLayoutPtrRecyclingZoneAllocator<*mut T>,
                    SplitBufferPointerLayoutPtrRecyclingZoneAllocator::<*mut T>::begin_mut(
                        this as *mut SplitBufferPointerLayoutPtrRecyclingZoneAllocator<*mut T>,
                    )
                    .offset(d.wrapping_neg()),
                    end,
                );
            } else {
                let c: usize = 2usize
                    .wrapping_mul(SplitBufferPointerLayoutPtrRecyclingZoneAllocator::<*mut T>::capacity(
                        this as *const SplitBufferPointerLayoutPtrRecyclingZoneAllocator<*mut T>,
                    ))
                    .max(1);
                rt::scoped!(
                    Self,
                    t = Self::with_cap(
                        c,
                        c / 4,
                        *SplitBufferPointerLayoutPtrRecyclingZoneAllocator::<*mut T>::__get_allocator(
                            this as *mut SplitBufferPointerLayoutPtrRecyclingZoneAllocator<*mut T>
                        )
                    )
                );
                Self::__construct_at_end(
                    &raw mut t,
                    move_iterator::<*mut *mut T>::new(
                        SplitBufferPointerLayoutPtrRecyclingZoneAllocator::<*mut T>::begin_mut(
                            this as *mut SplitBufferPointerLayoutPtrRecyclingZoneAllocator<*mut T>,
                        ),
                    ),
                    move_iterator::<*mut *mut T>::new(end),
                );
                SplitBufferPointerLayoutPtrRecyclingZoneAllocator::<*mut T>::__swap_without_allocator(
                    this as *mut SplitBufferPointerLayoutPtrRecyclingZoneAllocator<*mut T>,
                    &raw mut t.base,
                );
            }
        }
        allocator_traits::<RecyclingZoneAllocator<*mut T>>::construct_ref_3::<
            *mut RecyclingZoneAllocator<*mut T>,
            *mut T,
        >(
            SplitBufferPointerLayoutPtrRecyclingZoneAllocator::<*mut T>::__get_allocator(
                this as *mut SplitBufferPointerLayoutPtrRecyclingZoneAllocator<*mut T>,
            ),
            end,
            *__args,
        );
        end = end.add(1);
        SplitBufferPointerLayoutPtrRecyclingZoneAllocator::<*mut T>::__set_sentinel(
            this as *mut SplitBufferPointerLayoutPtrRecyclingZoneAllocator<*mut T>,
            end,
        );
    }
}

impl<_Tp: Copy> __split_buffer<_Tp> {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        Self::__destruct_at_end(
            this,
            __split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::begin(
                this as *mut __split_buffer_size_layout<Self, _Tp>,
            ),
        );
    }

    #[inline]
    pub unsafe fn clear_2<T: Copy>(this: *mut Self)
    where
        _Tp: Destroy<T, (), (), 0, 0, 0>,
    {
        Self::__destruct_at_end_ptr::<T>(
            this,
            __split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::begin(
                this as *mut __split_buffer_size_layout<Self, _Tp>,
            ),
        );
    }

    #[inline]
    pub unsafe fn clear_3(this: *mut Self)
    where
        _Tp: Destroy<(), (), (), 0, 0, 0>,
    {
        Self::__destruct_at_end_ptr_2(
            this,
            __split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::begin(
                this as *mut __split_buffer_size_layout<Self, _Tp>,
            ),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end(this: *mut Self, __new_last: *mut _Tp) {
        Self::__destruct_at_end_with_false_type(this, __new_last, rt::zeroed!(false_type));
    }

    #[inline]
    pub unsafe fn __destruct_at_end_ptr<T: Copy>(this: *mut Self, __new_last: *mut _Tp)
    where
        _Tp: Destroy<T, (), (), 0, 0, 0>,
    {
        Self::__destruct_at_end_with_false_type_ptr::<T>(this, __new_last, rt::zeroed!(false_type));
    }

    #[inline]
    pub unsafe fn __destruct_at_end_ptr_2(this: *mut Self, __new_last: *mut _Tp)
    where
        _Tp: Destroy<(), (), (), 0, 0, 0>,
    {
        Self::__destruct_at_end_with_false_type_ptr_2(this, __new_last, rt::zeroed!(false_type));
    }

    ///  Default constructs __n objects starting at `end()`
    ///  throws if construction throws
    ///  Precondition:  __n > 0
    ///  Precondition:  size() + __n <= capacity()
    ///  Postcondition:  size() == size() + __n
    #[inline]
    pub unsafe fn __construct_at_end(this: *mut Self, __n: usize)
    where
        SplitBufferConstructTransaction<_Tp, allocator<_Tp>, Self>: rt::Destroy,
        allocator_traits<allocator<_Tp>>: Construct<allocator<_Tp>, _Tp>,
    {
        rt::scoped!(SplitBufferConstructTransaction<_Tp, allocator<_Tp>, Self>, tx = SplitBufferConstructTransaction::<_Tp, allocator<_Tp>, __split_buffer<_Tp>>::new(this, __split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::end(this as *mut __split_buffer_size_layout<Self, _Tp>), __n));
        while tx.__pos != tx.__end {
            <allocator_traits<allocator<_Tp>> as Construct<allocator<_Tp>, _Tp>>::construct(
                *__split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::__get_allocator(
                    this as *mut __split_buffer_size_layout<Self, _Tp>,
                ),
                tx.__pos,
            );
            tx.__pos = tx.__pos.add(1);
        }
    }

    #[inline]
    pub unsafe fn __construct_at_end_2(this: *mut Self, __n: usize)
    where
        SplitBufferConstructTransaction<_Tp, allocator<_Tp>, Self>: rt::Destroy,
        _Tp: New,
    {
        rt::scoped!(SplitBufferConstructTransaction<_Tp, allocator<_Tp>, Self>, tx = SplitBufferConstructTransaction::<_Tp, allocator<_Tp>, __split_buffer<_Tp>>::new(this, __split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::end(this as *mut __split_buffer_size_layout<Self, _Tp>), __n));
        while tx.__pos != tx.__end {
            allocator_traits::<allocator<_Tp>>::construct_allocator_4(
                *__split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::__get_allocator(
                    this as *mut __split_buffer_size_layout<Self, _Tp>,
                ),
                tx.__pos,
            );
            tx.__pos = tx.__pos.add(1);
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
    pub unsafe fn __construct_at_end_with_x(this: *mut Self, __n: usize, __x: *const _Tp)
    where
        SplitBufferConstructTransaction<_Tp, allocator<_Tp>, Self>: rt::Destroy,
    {
        rt::scoped!(SplitBufferConstructTransaction<_Tp, allocator<_Tp>, Self>, tx = SplitBufferConstructTransaction::<_Tp, allocator<_Tp>, __split_buffer<_Tp>>::new(this, __split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::end(this as *mut __split_buffer_size_layout<Self, _Tp>), __n));
        while tx.__pos != tx.__end {
            allocator_traits::<allocator<_Tp>>::construct_ref_3::<allocator<_Tp>, _Tp>(
                *__split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::__get_allocator(
                    this as *mut __split_buffer_size_layout<Self, _Tp>,
                ),
                tx.__pos,
                *__x,
            );
            tx.__pos = tx.__pos.add(1);
        }
    }

    #[cfg(feature = "torque_base")]
    #[inline]
    pub unsafe fn __construct_at_end_ptr_ptr(
        this: *mut Self,
        __first: move_iterator<*mut _Tp>,
        __last: move_iterator<*mut _Tp>,
    ) where
        SplitBufferConstructTransaction<_Tp, allocator<_Tp>, Self>: rt::Destroy,
    {
        Self::__construct_at_end_with_size_ptr_2(
            this,
            __first,
            distance::<move_iterator<*mut _Tp>>(__first, __last) as usize,
        );
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __construct_at_end_ptr(
        this: *mut Self,
        __first: move_iterator<*mut _Tp>,
        __last: move_iterator<*mut _Tp>,
    ) where
        SplitBufferConstructTransaction<_Tp, allocator<_Tp>, Self>: rt::Destroy,
    {
        Self::__construct_at_end_with_size_move_iterator_3(
            this,
            __first,
            distance::<move_iterator<*mut _Tp>>(__first, __last) as usize,
        );
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __construct_at_end_ptr_move_iterator_2(
        this: *mut Self,
        __first: move_iterator<*mut _Tp>,
        __last: move_iterator<*mut _Tp>,
    ) where
        SplitBufferConstructTransaction<_Tp, allocator<_Tp>, Self>: rt::Destroy,
    {
        Self::__construct_at_end_with_size_move_iterator_4(
            this,
            __first,
            distance::<move_iterator<*mut _Tp>>(__first, __last) as usize,
        );
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __construct_at_end_ptr_move_iterator(
        this: *mut Self,
        __first: move_iterator<*mut _Tp>,
        __last: move_iterator<*mut _Tp>,
    ) where
        SplitBufferConstructTransaction<_Tp, allocator<_Tp>, Self>: rt::Destroy,
        _Tp: NewWithZone<*mut _Tp, (), false, (), (), false>,
    {
        Self::__construct_at_end_with_size_move_iterator::<*mut _Tp>(
            this,
            __first,
            distance::<move_iterator<*mut _Tp>>(__first, __last) as usize,
        );
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __construct_at_end_ptr_move_iterator_3(
        this: *mut Self,
        __first: move_iterator<*mut _Tp>,
        __last: move_iterator<*mut _Tp>,
    ) where
        SplitBufferConstructTransaction<_Tp, allocator<_Tp>, Self>: rt::Destroy,
        _Tp: ConstructMove<*mut _Tp, 0, (), (), (), (), (), (), (), (), (), ()>,
    {
        Self::__construct_at_end_with_size_move_iterator_2::<*mut _Tp>(
            this,
            __first,
            distance::<move_iterator<*mut _Tp>>(__first, __last) as usize,
        );
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __construct_at_end_with_size(this: *mut Self, mut __first: *const _Tp, __n: usize)
    where
        SplitBufferConstructTransaction<_Tp, allocator<_Tp>, Self>: rt::Destroy,
    {
        rt::scoped!(SplitBufferConstructTransaction<_Tp, allocator<_Tp>, Self>, tx = SplitBufferConstructTransaction::<_Tp, allocator<_Tp>, __split_buffer<_Tp>>::new(this, __split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::end(this as *mut __split_buffer_size_layout<Self, _Tp>), __n));
        while tx.__pos != tx.__end {
            allocator_traits::<allocator<_Tp>>::construct_ref_3::<allocator<_Tp>, _Tp>(
                *__split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::__get_allocator(
                    this as *mut __split_buffer_size_layout<Self, _Tp>,
                ),
                tx.__pos,
                *__first,
            );
            tx.__pos = tx.__pos.add(1);
            __first = __first.add(1);
        }
    }

    #[cfg(feature = "torque_base")]
    #[inline]
    pub unsafe fn __construct_at_end_with_size_ptr_2(this: *mut Self, mut __first: move_iterator<*mut _Tp>, __n: usize)
    where
        SplitBufferConstructTransaction<_Tp, allocator<_Tp>, Self>: rt::Destroy,
    {
        rt::scoped!(SplitBufferConstructTransaction<_Tp, allocator<_Tp>, Self>, tx = SplitBufferConstructTransaction::<_Tp, allocator<_Tp>, __split_buffer<_Tp>>::new(this, __split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::end(this as *mut __split_buffer_size_layout<Self, _Tp>), __n));
        while tx.__pos != tx.__end {
            allocator_traits::<allocator<_Tp>>::construct_allocator_6::<_Tp>(
                *__split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::__get_allocator(
                    this as *mut __split_buffer_size_layout<Self, _Tp>,
                ),
                tx.__pos,
                *move_iterator::<*mut _Tp>::deref(&raw const __first),
            );
            tx.__pos = tx.__pos.add(1);
            move_iterator::<*mut _Tp>::inc(&raw mut __first);
        }
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __construct_at_end_with_size_wrap_iter_3(
        this: *mut Self,
        mut __first: __wrap_iter<*mut _Tp>,
        __n: usize,
    ) where
        SplitBufferConstructTransaction<_Tp, allocator<_Tp>, Self>: rt::Destroy,
    {
        rt::scoped!(SplitBufferConstructTransaction<_Tp, allocator<_Tp>, Self>, tx = SplitBufferConstructTransaction::<_Tp, allocator<_Tp>, __split_buffer<_Tp>>::new(this, __split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::end(this as *mut __split_buffer_size_layout<Self, _Tp>), __n));
        while tx.__pos != tx.__end {
            allocator_traits::<allocator<_Tp>>::construct_ref_3::<allocator<_Tp>, _Tp>(
                *__split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::__get_allocator(
                    this as *mut __split_buffer_size_layout<Self, _Tp>,
                ),
                tx.__pos,
                *__first.deref(),
            );
            tx.__pos = tx.__pos.add(1);
            __wrap_iter::<*mut _Tp>::inc(&raw mut __first);
        }
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __construct_at_end_with_size_wrap_iter_4(
        this: *mut Self,
        mut __first: __wrap_iter<*const _Tp>,
        __n: usize,
    ) where
        SplitBufferConstructTransaction<_Tp, allocator<_Tp>, Self>: rt::Destroy,
        _Tp: NewWithZone<*const _Tp, (), false, (), (), false>,
    {
        rt::scoped!(SplitBufferConstructTransaction<_Tp, allocator<_Tp>, Self>, tx = SplitBufferConstructTransaction::<_Tp, allocator<_Tp>, __split_buffer<_Tp>>::new(this, __split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::end(this as *mut __split_buffer_size_layout<Self, _Tp>), __n));
        while tx.__pos != tx.__end {
            allocator_traits::<allocator<_Tp>>::construct::<_Tp, *const _Tp, (), false, (), (), false>(
                *__split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::__get_allocator(
                    this as *mut __split_buffer_size_layout<Self, _Tp>,
                ),
                tx.__pos,
                __first.deref(),
            );
            tx.__pos = tx.__pos.add(1);
            __wrap_iter::<*const _Tp>::inc(&raw mut __first);
        }
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __construct_at_end_with_size_wrap_iter(
        this: *mut Self,
        mut __first: __wrap_iter<*const _Tp>,
        __n: usize,
    ) where
        SplitBufferConstructTransaction<_Tp, allocator<_Tp>, Self>: rt::Destroy,
    {
        rt::scoped!(SplitBufferConstructTransaction<_Tp, allocator<_Tp>, Self>, tx = SplitBufferConstructTransaction::<_Tp, allocator<_Tp>, __split_buffer<_Tp>>::new(this, __split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::end(this as *mut __split_buffer_size_layout<Self, _Tp>), __n));
        while tx.__pos != tx.__end {
            allocator_traits::<allocator<_Tp>>::construct_ref_3::<allocator<_Tp>, _Tp>(
                *__split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::__get_allocator(
                    this as *mut __split_buffer_size_layout<Self, _Tp>,
                ),
                tx.__pos,
                *__first.deref(),
            );
            tx.__pos = tx.__pos.add(1);
            __wrap_iter::<*const _Tp>::inc(&raw mut __first);
        }
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __construct_at_end_with_size_move_iterator_3(
        this: *mut Self,
        mut __first: move_iterator<*mut _Tp>,
        __n: usize,
    ) where
        SplitBufferConstructTransaction<_Tp, allocator<_Tp>, Self>: rt::Destroy,
    {
        rt::scoped!(SplitBufferConstructTransaction<_Tp, allocator<_Tp>, Self>, tx = SplitBufferConstructTransaction::<_Tp, allocator<_Tp>, __split_buffer<_Tp>>::new(this, __split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::end(this as *mut __split_buffer_size_layout<Self, _Tp>), __n));
        while tx.__pos != tx.__end {
            allocator_traits::<allocator<_Tp>>::construct_ref_3::<allocator<_Tp>, _Tp>(
                *__split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::__get_allocator(
                    this as *mut __split_buffer_size_layout<Self, _Tp>,
                ),
                tx.__pos,
                *move_iterator::<*mut _Tp>::deref(&raw const __first),
            );
            tx.__pos = tx.__pos.add(1);
            move_iterator::<*mut _Tp>::inc(&raw mut __first);
        }
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __construct_at_end_with_size_move_iterator_4(
        this: *mut Self,
        mut __first: move_iterator<*mut _Tp>,
        __n: usize,
    ) where
        SplitBufferConstructTransaction<_Tp, allocator<_Tp>, Self>: rt::Destroy,
    {
        rt::scoped!(SplitBufferConstructTransaction<_Tp, allocator<_Tp>, Self>, tx = SplitBufferConstructTransaction::<_Tp, allocator<_Tp>, __split_buffer<_Tp>>::new(this, __split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::end(this as *mut __split_buffer_size_layout<Self, _Tp>), __n));
        while tx.__pos != tx.__end {
            allocator_traits::<allocator<_Tp>>::construct_ref_4::<allocator<_Tp>, _Tp>(
                *__split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::__get_allocator(
                    this as *mut __split_buffer_size_layout<Self, _Tp>,
                ),
                tx.__pos,
                move_iterator::<*mut _Tp>::deref(&raw const __first),
            );
            tx.__pos = tx.__pos.add(1);
            move_iterator::<*mut _Tp>::inc(&raw mut __first);
        }
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __construct_at_end_with_size_wrap_iter_2(
        this: *mut Self,
        mut __first: __wrap_iter<*const _Tp>,
        __n: usize,
    ) where
        SplitBufferConstructTransaction<_Tp, allocator<_Tp>, Self>: rt::Destroy,
    {
        rt::scoped!(SplitBufferConstructTransaction<_Tp, allocator<_Tp>, Self>, tx = SplitBufferConstructTransaction::<_Tp, allocator<_Tp>, __split_buffer<_Tp>>::new(this, __split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::end(this as *mut __split_buffer_size_layout<Self, _Tp>), __n));
        while tx.__pos != tx.__end {
            allocator_traits::<allocator<_Tp>>::construct_ref_6::<allocator<_Tp>, _Tp>(
                *__split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::__get_allocator(
                    this as *mut __split_buffer_size_layout<Self, _Tp>,
                ),
                tx.__pos,
                __first.deref(),
            );
            tx.__pos = tx.__pos.add(1);
            __wrap_iter::<*const _Tp>::inc(&raw mut __first);
        }
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __construct_at_end_with_size_move_iterator<T: Copy>(
        this: *mut Self,
        mut __first: move_iterator<T>,
        __n: usize,
    ) where
        SplitBufferConstructTransaction<_Tp, allocator<_Tp>, Self>: rt::Destroy,
        _Tp: NewWithZone<*mut _Tp, (), false, (), (), false>,
        move_iterator<T>: Deref<_Tp> + Inc,
    {
        rt::scoped!(SplitBufferConstructTransaction<_Tp, allocator<_Tp>, Self>, tx = SplitBufferConstructTransaction::<_Tp, allocator<_Tp>, __split_buffer<_Tp>>::new(this, __split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::end(this as *mut __split_buffer_size_layout<Self, _Tp>), __n));
        while tx.__pos != tx.__end {
            allocator_traits::<allocator<_Tp>>::construct::<_Tp, *mut _Tp, (), false, (), (), false>(
                *__split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::__get_allocator(
                    this as *mut __split_buffer_size_layout<Self, _Tp>,
                ),
                tx.__pos,
                <move_iterator<T> as Deref<_Tp>>::deref(&raw const __first),
            );
            tx.__pos = tx.__pos.add(1);
            <move_iterator<T> as Inc>::inc(&raw mut __first);
        }
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __construct_at_end_with_size_ptr(this: *mut Self, mut __first: *mut _Tp, __n: usize)
    where
        SplitBufferConstructTransaction<_Tp, allocator<_Tp>, Self>: rt::Destroy,
    {
        rt::scoped!(SplitBufferConstructTransaction<_Tp, allocator<_Tp>, Self>, tx = SplitBufferConstructTransaction::<_Tp, allocator<_Tp>, __split_buffer<_Tp>>::new(this, __split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::end(this as *mut __split_buffer_size_layout<Self, _Tp>), __n));
        while tx.__pos != tx.__end {
            allocator_traits::<allocator<_Tp>>::construct_ref_3::<allocator<_Tp>, _Tp>(
                *__split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::__get_allocator(
                    this as *mut __split_buffer_size_layout<Self, _Tp>,
                ),
                tx.__pos,
                *__first,
            );
            tx.__pos = tx.__pos.add(1);
            __first = __first.add(1);
        }
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __construct_at_end_with_size_move_iterator_2<T: Copy>(
        this: *mut Self,
        mut __first: move_iterator<T>,
        __n: usize,
    ) where
        SplitBufferConstructTransaction<_Tp, allocator<_Tp>, Self>: rt::Destroy,
        move_iterator<T>: Deref<_Tp> + Inc,
        _Tp: ConstructMove<*mut _Tp, 0, (), (), (), (), (), (), (), (), (), ()>,
    {
        rt::scoped!(SplitBufferConstructTransaction<_Tp, allocator<_Tp>, Self>, tx = SplitBufferConstructTransaction::<_Tp, allocator<_Tp>, __split_buffer<_Tp>>::new(this, __split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::end(this as *mut __split_buffer_size_layout<Self, _Tp>), __n));
        while tx.__pos != tx.__end {
            allocator_traits::<allocator<_Tp>>::construct_ref_5::<allocator<_Tp>, _Tp, *mut _Tp, 0>(
                *__split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::__get_allocator(
                    this as *mut __split_buffer_size_layout<Self, _Tp>,
                ),
                tx.__pos,
                <move_iterator<T> as Deref<_Tp>>::deref(&raw const __first),
            );
            tx.__pos = tx.__pos.add(1);
            <move_iterator<T> as Inc>::inc(&raw mut __first);
        }
    }

    #[cfg(feature = "torque_base")]
    #[inline]
    pub unsafe fn __construct_at_end_with_size_wrap_iter_5(
        this: *mut Self,
        mut __first: __wrap_iter<*mut _Tp>,
        __n: usize,
    ) where
        SplitBufferConstructTransaction<_Tp, allocator<_Tp>, Self>: rt::Destroy,
        _Tp: NewWithZone<*const _Tp, (), false, (), (), false>,
    {
        rt::scoped!(SplitBufferConstructTransaction<_Tp, allocator<_Tp>, Self>, tx = SplitBufferConstructTransaction::<_Tp, allocator<_Tp>, __split_buffer<_Tp>>::new(this, __split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::end(this as *mut __split_buffer_size_layout<Self, _Tp>), __n));
        while tx.__pos != tx.__end {
            allocator_traits::<allocator<_Tp>>::construct_allocator_10(
                *__split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::__get_allocator(
                    this as *mut __split_buffer_size_layout<Self, _Tp>,
                ),
                tx.__pos,
                __first.deref(),
            );
            tx.__pos = tx.__pos.add(1);
            __wrap_iter::<*mut _Tp>::inc(&raw mut __first);
        }
    }

    #[inline]
    pub unsafe fn __destruct_at_end_with_false_type(this: *mut Self, __new_last: *mut _Tp, p2: false_type) {
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        let end = __new_last;
        __split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::__set_sentinel(
            this as *mut __split_buffer_size_layout<Self, _Tp>,
            end,
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_with_false_type_ptr<T: Copy>(this: *mut Self, __new_last: *mut _Tp, p2: false_type)
    where
        _Tp: Destroy<T, (), (), 0, 0, 0>,
    {
        let mut end = __split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::end(
            this as *mut __split_buffer_size_layout<Self, _Tp>,
        );
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits::<allocator<_Tp>>::destroy::<_Tp, T, T, 0>(
                *__split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::__get_allocator(
                    this as *mut __split_buffer_size_layout<Self, _Tp>,
                ),
                end,
            );
        }
        __split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::__set_sentinel(
            this as *mut __split_buffer_size_layout<Self, _Tp>,
            end,
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_with_false_type_ptr_2(this: *mut Self, __new_last: *mut _Tp, p2: false_type)
    where
        _Tp: Destroy<(), (), (), 0, 0, 0>,
    {
        let mut end: *mut _Tp = __split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::end(
            this as *mut __split_buffer_size_layout<Self, _Tp>,
        );
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits::<allocator<_Tp>>::destroy::<_Tp, (), (), 0>(
                *__split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::__get_allocator(
                    this as *mut __split_buffer_size_layout<Self, _Tp>,
                ),
                end,
            );
        }
        __split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::__set_sentinel(
            this as *mut __split_buffer_size_layout<Self, _Tp>,
            end,
        );
    }

    #[inline]
    pub unsafe fn new(mut __cap: usize, __start: usize, __a: allocator<_Tp>) -> Self {
        let mut this = Self { base: __split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::new(__a) };
        if __cap > 0 {
            let allocation = __allocate_at_least_mut::<allocator<_Tp>, _Tp>(
                __split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::__get_allocator(
                    &raw mut this as *mut __split_buffer_size_layout<Self, _Tp>,
                ),
                __cap,
            );
            __split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::__set_data(
                &raw mut this as *mut __split_buffer_size_layout<Self, _Tp>,
                allocation.ptr,
            );
            __cap = allocation.count;
        }
        let begin = __split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::__front_cap(
            &raw mut this as *mut __split_buffer_size_layout<Self, _Tp>,
        )
        .add(__start);
        __split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::__set_valid_range(
            &raw mut this as *mut __split_buffer_size_layout<Self, _Tp>,
            begin,
            begin,
        );
        __split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::__set_capacity(
            &raw mut this as *mut __split_buffer_size_layout<Self, _Tp>,
            __cap,
        );
        this
    }

    #[inline]
    pub unsafe fn new_usize_2(mut __cap: usize, __start: usize, __a: allocator<_Tp>) -> Self {
        let mut this = Self { base: __split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::new(__a) };
        if __cap > 0 {
            let allocation = __allocate_at_least_mut_allocator_2::<_Tp>(
                __split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::__get_allocator(
                    &raw mut this as *mut __split_buffer_size_layout<Self, _Tp>,
                ),
                __cap,
            );
            __split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::__set_data(
                &raw mut this as *mut __split_buffer_size_layout<Self, _Tp>,
                allocation.ptr,
            );
            __cap = allocation.count;
        }
        let begin = __split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::__front_cap(
            &raw mut this as *mut __split_buffer_size_layout<Self, _Tp>,
        )
        .add(__start);
        __split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::__set_valid_range(
            &raw mut this as *mut __split_buffer_size_layout<Self, _Tp>,
            begin,
            begin,
        );
        __split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::__set_capacity(
            &raw mut this as *mut __split_buffer_size_layout<Self, _Tp>,
            __cap,
        );
        this
    }

    #[inline]
    pub unsafe fn new_usize(mut __cap: usize, __start: usize, __a: allocator<_Tp>) -> Self {
        let mut this = Self { base: __split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::new(__a) };
        if __cap > 0 {
            let allocation: __allocation_result<*mut _Tp> = __allocate_at_least_mut_allocator::<_Tp>(
                __split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::__get_allocator(
                    &raw mut this as *mut __split_buffer_size_layout<Self, _Tp>,
                ),
                __cap,
            );
            __split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::__set_data(
                &raw mut this as *mut __split_buffer_size_layout<Self, _Tp>,
                allocation.ptr,
            );
            __cap = allocation.count;
        }
        let begin: *mut _Tp = __split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::__front_cap(
            &raw mut this as *mut __split_buffer_size_layout<Self, _Tp>,
        )
        .add(__start);
        __split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::__set_valid_range(
            &raw mut this as *mut __split_buffer_size_layout<Self, _Tp>,
            begin,
            begin,
        );
        __split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::__set_capacity(
            &raw mut this as *mut __split_buffer_size_layout<Self, _Tp>,
            __cap,
        );
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        Self::clear(this);
        if !__split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::__front_cap(
            this as *mut __split_buffer_size_layout<Self, _Tp>,
        )
        .is_null()
        {
            allocator_traits::<allocator<_Tp>>::deallocate::<_Tp>(
                __split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::__get_allocator(
                    this as *mut __split_buffer_size_layout<Self, _Tp>,
                ),
                __split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::__front_cap(
                    this as *mut __split_buffer_size_layout<Self, _Tp>,
                ),
                __split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::capacity(
                    this as *const __split_buffer_size_layout<Self, _Tp>,
                ),
            );
        }
    }

    #[inline]
    pub unsafe fn destroy_2<T: Copy>(this: *mut Self)
    where
        _Tp: Destroy<T, (), (), 0, 0, 0>,
    {
        Self::clear_2::<T>(this);
        if !__split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::__front_cap(
            this as *mut __split_buffer_size_layout<Self, _Tp>,
        )
        .is_null()
        {
            allocator_traits::<allocator<_Tp>>::deallocate::<_Tp>(
                __split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::__get_allocator(
                    this as *mut __split_buffer_size_layout<Self, _Tp>,
                ),
                __split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::__front_cap(
                    this as *mut __split_buffer_size_layout<Self, _Tp>,
                ),
                __split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::capacity(
                    this as *const __split_buffer_size_layout<Self, _Tp>,
                ),
            );
        }
    }

    #[inline]
    pub unsafe fn destroy_3(this: *mut Self) {
        Self::clear(this);
        if !__split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::__front_cap(
            this as *mut __split_buffer_size_layout<Self, _Tp>,
        )
        .is_null()
        {
            allocator_traits::<allocator<_Tp>>::deallocate_allocator(
                __split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::__get_allocator(
                    this as *mut __split_buffer_size_layout<Self, _Tp>,
                ),
                __split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::__front_cap(
                    this as *mut __split_buffer_size_layout<Self, _Tp>,
                ),
                __split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::capacity(
                    this as *const __split_buffer_size_layout<Self, _Tp>,
                ),
            );
        }
    }

    #[inline]
    pub unsafe fn destroy_4(this: *mut Self)
    where
        _Tp: Destroy<(), (), (), 0, 0, 0>,
    {
        Self::clear_3(this);
        if !__split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::__front_cap(
            this as *mut __split_buffer_size_layout<Self, _Tp>,
        )
        .is_null()
        {
            allocator_traits::<allocator<_Tp>>::deallocate_allocator(
                __split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::__get_allocator(
                    this as *mut __split_buffer_size_layout<Self, _Tp>,
                ),
                __split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::__front_cap(
                    this as *mut __split_buffer_size_layout<Self, _Tp>,
                ),
                __split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::capacity(
                    this as *const __split_buffer_size_layout<Self, _Tp>,
                ),
            );
        }
    }

    #[cfg(feature = "torque_base")]
    #[inline]
    pub unsafe fn emplace_back_ptr(this: *mut Self, __args: *mut _Tp)
    where
        SplitBufferConstructTransaction<_Tp, allocator<_Tp>, Self>: rt::Destroy,
        Self: rt::Destroy,
    {
        let mut end: *mut _Tp = __split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::end(
            this as *mut __split_buffer_size_layout<Self, _Tp>,
        );
        if __split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::__back_spare(
            this as *const __split_buffer_size_layout<Self, _Tp>,
        ) == 0
        {
            if __split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::__front_spare(
                this as *const __split_buffer_size_layout<Self, _Tp>,
            ) > 0
            {
                let mut d = __split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::__front_spare(
                    this as *const __split_buffer_size_layout<Self, _Tp>,
                ) as isize;
                d = d.wrapping_add(1) / 2;
                end = move_ptr::<_Tp>(
                    __split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::begin(
                        this as *mut __split_buffer_size_layout<Self, _Tp>,
                    ),
                    end,
                    __split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::begin(
                        this as *mut __split_buffer_size_layout<Self, _Tp>,
                    )
                    .offset(d.wrapping_neg()),
                );
                __split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::__set_valid_range(
                    this as *mut __split_buffer_size_layout<Self, _Tp>,
                    __split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::begin(
                        this as *mut __split_buffer_size_layout<Self, _Tp>,
                    )
                    .offset(d.wrapping_neg()),
                    end,
                );
            } else {
                let c: usize = 2usize
                    .wrapping_mul(__split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::capacity(
                        this as *const __split_buffer_size_layout<Self, _Tp>,
                    ))
                    .max(1);
                rt::scoped!(
                    Self,
                    t = Self::new_usize(
                        c,
                        c / 4,
                        *__split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::__get_allocator(
                            this as *mut __split_buffer_size_layout<Self, _Tp>
                        )
                    )
                );
                Self::__construct_at_end_ptr_ptr(
                    &raw mut t,
                    move_iterator::<*mut _Tp>::new(__split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::begin(
                        this as *mut __split_buffer_size_layout<Self, _Tp>,
                    )),
                    move_iterator::<*mut _Tp>::new(end),
                );
                __split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::__swap_without_allocator(
                    this as *mut __split_buffer_size_layout<Self, _Tp>,
                    &raw mut t.base,
                );
            }
        }
        allocator_traits::<allocator<_Tp>>::construct_allocator_6::<_Tp>(
            *__split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::__get_allocator(
                this as *mut __split_buffer_size_layout<Self, _Tp>,
            ),
            end,
            *__args,
        );
        end = end.add(1);
        __split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::__set_sentinel(
            this as *mut __split_buffer_size_layout<Self, _Tp>,
            end,
        );
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn emplace_back_2(this: *mut Self, __args: *const _Tp)
    where
        SplitBufferConstructTransaction<_Tp, allocator<_Tp>, Self>: rt::Destroy,
        Self: rt::Destroy,
    {
        let mut end = __split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::end(
            this as *mut __split_buffer_size_layout<Self, _Tp>,
        );
        if __split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::__back_spare(
            this as *const __split_buffer_size_layout<Self, _Tp>,
        ) == 0
        {
            if __split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::__front_spare(
                this as *const __split_buffer_size_layout<Self, _Tp>,
            ) > 0
            {
                let mut d = __split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::__front_spare(
                    this as *const __split_buffer_size_layout<Self, _Tp>,
                ) as isize;
                d = d.wrapping_add(1) / 2;
                end = move_::<*mut _Tp, *mut _Tp>(
                    __split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::begin(
                        this as *mut __split_buffer_size_layout<Self, _Tp>,
                    ),
                    end,
                    __split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::begin(
                        this as *mut __split_buffer_size_layout<Self, _Tp>,
                    )
                    .offset(d.wrapping_neg()),
                );
                __split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::__set_valid_range(
                    this as *mut __split_buffer_size_layout<Self, _Tp>,
                    __split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::begin(
                        this as *mut __split_buffer_size_layout<Self, _Tp>,
                    )
                    .offset(d.wrapping_neg()),
                    end,
                );
            } else {
                let c: usize = 2usize
                    .wrapping_mul(__split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::capacity(
                        this as *const __split_buffer_size_layout<Self, _Tp>,
                    ))
                    .max(1);
                rt::scoped!(
                    Self,
                    t = Self::new(
                        c,
                        c / 4,
                        *__split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::__get_allocator(
                            this as *mut __split_buffer_size_layout<Self, _Tp>
                        )
                    )
                );
                Self::__construct_at_end_ptr(
                    &raw mut t,
                    move_iterator::<*mut _Tp>::new(__split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::begin(
                        this as *mut __split_buffer_size_layout<Self, _Tp>,
                    )),
                    move_iterator::<*mut _Tp>::new(end),
                );
                __split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::__swap_without_allocator(
                    this as *mut __split_buffer_size_layout<Self, _Tp>,
                    &raw mut t.base,
                );
            }
        }
        allocator_traits::<allocator<_Tp>>::construct_ref_3::<allocator<_Tp>, _Tp>(
            *__split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::__get_allocator(
                this as *mut __split_buffer_size_layout<Self, _Tp>,
            ),
            end,
            *__args,
        );
        end = end.add(1);
        __split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::__set_sentinel(
            this as *mut __split_buffer_size_layout<Self, _Tp>,
            end,
        );
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn emplace_back_move(this: *mut Self, __args: *mut _Tp)
    where
        SplitBufferConstructTransaction<_Tp, allocator<_Tp>, Self>: rt::Destroy,
        Self: rt::Destroy,
    {
        let mut end = __split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::end(
            this as *mut __split_buffer_size_layout<Self, _Tp>,
        );
        if __split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::__back_spare(
            this as *const __split_buffer_size_layout<Self, _Tp>,
        ) == 0
        {
            if __split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::__front_spare(
                this as *const __split_buffer_size_layout<Self, _Tp>,
            ) > 0
            {
                let mut d = __split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::__front_spare(
                    this as *const __split_buffer_size_layout<Self, _Tp>,
                ) as isize;
                d = d.wrapping_add(1) / 2;
                end = move_::<*mut _Tp, *mut _Tp>(
                    __split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::begin(
                        this as *mut __split_buffer_size_layout<Self, _Tp>,
                    ),
                    end,
                    __split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::begin(
                        this as *mut __split_buffer_size_layout<Self, _Tp>,
                    )
                    .offset(d.wrapping_neg()),
                );
                __split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::__set_valid_range(
                    this as *mut __split_buffer_size_layout<Self, _Tp>,
                    __split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::begin(
                        this as *mut __split_buffer_size_layout<Self, _Tp>,
                    )
                    .offset(d.wrapping_neg()),
                    end,
                );
            } else {
                let c: usize = 2usize
                    .wrapping_mul(__split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::capacity(
                        this as *const __split_buffer_size_layout<Self, _Tp>,
                    ))
                    .max(1);
                rt::scoped!(
                    Self,
                    t = Self::new(
                        c,
                        c / 4,
                        *__split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::__get_allocator(
                            this as *mut __split_buffer_size_layout<Self, _Tp>
                        )
                    )
                );
                Self::__construct_at_end_ptr(
                    &raw mut t,
                    move_iterator::<*mut _Tp>::new(__split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::begin(
                        this as *mut __split_buffer_size_layout<Self, _Tp>,
                    )),
                    move_iterator::<*mut _Tp>::new(end),
                );
                __split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::__swap_without_allocator(
                    this as *mut __split_buffer_size_layout<Self, _Tp>,
                    &raw mut t.base,
                );
            }
        }
        allocator_traits::<allocator<_Tp>>::construct_ref_3::<allocator<_Tp>, _Tp>(
            *__split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::__get_allocator(
                this as *mut __split_buffer_size_layout<Self, _Tp>,
            ),
            end,
            *__args,
        );
        end = end.add(1);
        __split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::__set_sentinel(
            this as *mut __split_buffer_size_layout<Self, _Tp>,
            end,
        );
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn emplace_back_move_2<const N: usize>(this: *mut Self, __args: *mut _Tp)
    where
        SplitBufferConstructTransaction<_Tp, allocator<_Tp>, Self>: rt::Destroy,
        Self: rt::Destroy,
    {
        let mut end = __split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::end(
            this as *mut __split_buffer_size_layout<Self, _Tp>,
        );
        if __split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::__back_spare(
            this as *const __split_buffer_size_layout<Self, _Tp>,
        ) == 0
        {
            if __split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::__front_spare(
                this as *const __split_buffer_size_layout<Self, _Tp>,
            ) > 0
            {
                let mut d = __split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::__front_spare(
                    this as *const __split_buffer_size_layout<Self, _Tp>,
                ) as isize;
                d = d.wrapping_add(1) / 2;
                end = move__3::<_Tp, N>(
                    __split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::begin(
                        this as *mut __split_buffer_size_layout<Self, _Tp>,
                    ),
                    end,
                    __split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::begin(
                        this as *mut __split_buffer_size_layout<Self, _Tp>,
                    )
                    .offset(d.wrapping_neg()),
                );
                __split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::__set_valid_range(
                    this as *mut __split_buffer_size_layout<Self, _Tp>,
                    __split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::begin(
                        this as *mut __split_buffer_size_layout<Self, _Tp>,
                    )
                    .offset(d.wrapping_neg()),
                    end,
                );
            } else {
                let c: usize = 2usize
                    .wrapping_mul(__split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::capacity(
                        this as *const __split_buffer_size_layout<Self, _Tp>,
                    ))
                    .max(1);
                rt::scoped!(
                    Self,
                    t = Self::new(
                        c,
                        c / 4,
                        *__split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::__get_allocator(
                            this as *mut __split_buffer_size_layout<Self, _Tp>
                        )
                    )
                );
                Self::__construct_at_end_ptr_move_iterator_2(
                    &raw mut t,
                    move_iterator::<*mut _Tp>::new(__split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::begin(
                        this as *mut __split_buffer_size_layout<Self, _Tp>,
                    )),
                    move_iterator::<*mut _Tp>::new(end),
                );
                __split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::__swap_without_allocator(
                    this as *mut __split_buffer_size_layout<Self, _Tp>,
                    &raw mut t.base,
                );
            }
        }
        allocator_traits::<allocator<_Tp>>::construct_ref_4::<allocator<_Tp>, _Tp>(
            *__split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::__get_allocator(
                this as *mut __split_buffer_size_layout<Self, _Tp>,
            ),
            end,
            __args,
        );
        end = end.add(1);
        __split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::__set_sentinel(
            this as *mut __split_buffer_size_layout<Self, _Tp>,
            end,
        );
    }

    #[cfg(not(feature = "libv8.so"))]
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn emplace_back(this: *mut Self, __args: *mut _Tp)
    where
        SplitBufferConstructTransaction<_Tp, allocator<_Tp>, Self>: rt::Destroy,
        Self: rt::Destroy,
        _Tp: AssignMove<*mut _Tp, (), (), ()> + NewWithZone<*mut _Tp, (), false, (), (), false>,
    {
        let mut end = __split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::end(
            this as *mut __split_buffer_size_layout<Self, _Tp>,
        );
        if __split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::__back_spare(
            this as *const __split_buffer_size_layout<Self, _Tp>,
        ) == 0
        {
            if __split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::__front_spare(
                this as *const __split_buffer_size_layout<Self, _Tp>,
            ) > 0
            {
                let mut d = __split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::__front_spare(
                    this as *const __split_buffer_size_layout<Self, _Tp>,
                ) as isize;
                d = d.wrapping_add(1) / 2;
                end = move__2::<_Tp>(
                    __split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::begin(
                        this as *mut __split_buffer_size_layout<Self, _Tp>,
                    ),
                    end,
                    __split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::begin(
                        this as *mut __split_buffer_size_layout<Self, _Tp>,
                    )
                    .offset(d.wrapping_neg()),
                );
                __split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::__set_valid_range(
                    this as *mut __split_buffer_size_layout<Self, _Tp>,
                    __split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::begin(
                        this as *mut __split_buffer_size_layout<Self, _Tp>,
                    )
                    .offset(d.wrapping_neg()),
                    end,
                );
            } else {
                let c: usize = 2usize
                    .wrapping_mul(__split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::capacity(
                        this as *const __split_buffer_size_layout<Self, _Tp>,
                    ))
                    .max(1);
                rt::scoped!(
                    Self,
                    t = Self::new(
                        c,
                        c / 4,
                        *__split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::__get_allocator(
                            this as *mut __split_buffer_size_layout<Self, _Tp>
                        )
                    )
                );
                Self::__construct_at_end_ptr_move_iterator(
                    &raw mut t,
                    move_iterator::<*mut _Tp>::new(__split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::begin(
                        this as *mut __split_buffer_size_layout<Self, _Tp>,
                    )),
                    move_iterator::<*mut _Tp>::new(end),
                );
                __split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::__swap_without_allocator(
                    this as *mut __split_buffer_size_layout<Self, _Tp>,
                    &raw mut t.base,
                );
            }
        }
        allocator_traits::<allocator<_Tp>>::construct::<_Tp, *mut _Tp, (), false, (), (), false>(
            *__split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::__get_allocator(
                this as *mut __split_buffer_size_layout<Self, _Tp>,
            ),
            end,
            __args,
        );
        end = end.add(1);
        __split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::__set_sentinel(
            this as *mut __split_buffer_size_layout<Self, _Tp>,
            end,
        );
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn emplace_back_move_3(this: *mut Self, __args: *mut _Tp)
    where
        SplitBufferConstructTransaction<_Tp, allocator<_Tp>, Self>: rt::Destroy,
        Self: rt::Destroy,
    {
        let mut end = __split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::end(
            this as *mut __split_buffer_size_layout<Self, _Tp>,
        );
        if __split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::__back_spare(
            this as *const __split_buffer_size_layout<Self, _Tp>,
        ) == 0
        {
            if __split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::__front_spare(
                this as *const __split_buffer_size_layout<Self, _Tp>,
            ) > 0
            {
                let mut d = __split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::__front_spare(
                    this as *const __split_buffer_size_layout<Self, _Tp>,
                ) as isize;
                d = d.wrapping_add(1) / 2;
                end = move__4::<_Tp>(
                    __split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::begin(
                        this as *mut __split_buffer_size_layout<Self, _Tp>,
                    ),
                    end,
                    __split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::begin(
                        this as *mut __split_buffer_size_layout<Self, _Tp>,
                    )
                    .offset(d.wrapping_neg()),
                );
                __split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::__set_valid_range(
                    this as *mut __split_buffer_size_layout<Self, _Tp>,
                    __split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::begin(
                        this as *mut __split_buffer_size_layout<Self, _Tp>,
                    )
                    .offset(d.wrapping_neg()),
                    end,
                );
            } else {
                let c: usize = 2usize
                    .wrapping_mul(__split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::capacity(
                        this as *const __split_buffer_size_layout<Self, _Tp>,
                    ))
                    .max(1);
                rt::scoped!(
                    Self,
                    t = Self::new_usize_2(
                        c,
                        c / 4,
                        *__split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::__get_allocator(
                            this as *mut __split_buffer_size_layout<Self, _Tp>
                        )
                    )
                );
                Self::__construct_at_end_ptr(
                    &raw mut t,
                    move_iterator::<*mut _Tp>::new(__split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::begin(
                        this as *mut __split_buffer_size_layout<Self, _Tp>,
                    )),
                    move_iterator::<*mut _Tp>::new(end),
                );
                __split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::__swap_without_allocator(
                    this as *mut __split_buffer_size_layout<Self, _Tp>,
                    &raw mut t.base,
                );
            }
        }
        allocator_traits::<allocator<_Tp>>::construct_ref_3::<allocator<_Tp>, _Tp>(
            *__split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::__get_allocator(
                this as *mut __split_buffer_size_layout<Self, _Tp>,
            ),
            end,
            *__args,
        );
        end = end.add(1);
        __split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::__set_sentinel(
            this as *mut __split_buffer_size_layout<Self, _Tp>,
            end,
        );
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn emplace_back_move_4(this: *mut Self, __args: *mut _Tp)
    where
        SplitBufferConstructTransaction<_Tp, allocator<_Tp>, Self>: rt::Destroy,
        Self: rt::Destroy,
        _Tp: AssignMove<*mut _Tp, (), (), ()> + ConstructMove<*mut _Tp, 0, (), (), (), (), (), (), (), (), (), ()>,
    {
        let mut end = __split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::end(
            this as *mut __split_buffer_size_layout<Self, _Tp>,
        );
        if __split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::__back_spare(
            this as *const __split_buffer_size_layout<Self, _Tp>,
        ) == 0
        {
            if __split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::__front_spare(
                this as *const __split_buffer_size_layout<Self, _Tp>,
            ) > 0
            {
                let mut d = __split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::__front_spare(
                    this as *const __split_buffer_size_layout<Self, _Tp>,
                ) as isize;
                d = d.wrapping_add(1) / 2;
                end = move__2::<_Tp>(
                    __split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::begin(
                        this as *mut __split_buffer_size_layout<Self, _Tp>,
                    ),
                    end,
                    __split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::begin(
                        this as *mut __split_buffer_size_layout<Self, _Tp>,
                    )
                    .offset(d.wrapping_neg()),
                );
                __split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::__set_valid_range(
                    this as *mut __split_buffer_size_layout<Self, _Tp>,
                    __split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::begin(
                        this as *mut __split_buffer_size_layout<Self, _Tp>,
                    )
                    .offset(d.wrapping_neg()),
                    end,
                );
            } else {
                let c: usize = 2usize
                    .wrapping_mul(__split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::capacity(
                        this as *const __split_buffer_size_layout<Self, _Tp>,
                    ))
                    .max(1);
                rt::scoped!(
                    Self,
                    t = Self::new(
                        c,
                        c / 4,
                        *__split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::__get_allocator(
                            this as *mut __split_buffer_size_layout<Self, _Tp>
                        )
                    )
                );
                Self::__construct_at_end_ptr_move_iterator_3(
                    &raw mut t,
                    move_iterator::<*mut _Tp>::new(__split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::begin(
                        this as *mut __split_buffer_size_layout<Self, _Tp>,
                    )),
                    move_iterator::<*mut _Tp>::new(end),
                );
                __split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::__swap_without_allocator(
                    this as *mut __split_buffer_size_layout<Self, _Tp>,
                    &raw mut t.base,
                );
            }
        }
        allocator_traits::<allocator<_Tp>>::construct_ref_5::<allocator<_Tp>, _Tp, *mut _Tp, 0>(
            *__split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::__get_allocator(
                this as *mut __split_buffer_size_layout<Self, _Tp>,
            ),
            end,
            __args,
        );
        end = end.add(1);
        __split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::__set_sentinel(
            this as *mut __split_buffer_size_layout<Self, _Tp>,
            end,
        );
    }
}

impl<_Tp: Copy, _Allocator: Copy> __split_buffer_2<_Tp, _Allocator> {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        Self::__destruct_at_end(
            this,
            __split_buffer_size_layout_2::<_Tp, _Allocator>::begin(
                this as *mut __split_buffer_size_layout_2<_Tp, _Allocator>,
            ),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end(this: *mut Self, __new_last: *mut _Tp) {
        Self::__destruct_at_end_with_false_type(this, __new_last, rt::zeroed!(false_type));
    }

    #[inline]
    pub unsafe fn __destruct_at_end_with_false_type(this: *mut Self, __new_last: *mut _Tp, p2: false_type) {
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        let end = __new_last;
        __split_buffer_size_layout_2::<_Tp, _Allocator>::__set_sentinel(
            this as *mut __split_buffer_size_layout_2<_Tp, _Allocator>,
            end,
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self)
    where
        _Allocator: Deallocate<_Tp>,
    {
        Self::clear(this);
        if !__split_buffer_size_layout_2::<_Tp, _Allocator>::__front_cap(
            this as *mut __split_buffer_size_layout_2<_Tp, _Allocator>,
        )
        .is_null()
        {
            allocator_traits::<_Allocator>::deallocate::<_Tp>(
                __split_buffer_size_layout_2::<_Tp, _Allocator>::__get_allocator(
                    this as *mut __split_buffer_size_layout_2<_Tp, _Allocator>,
                ),
                __split_buffer_size_layout_2::<_Tp, _Allocator>::__front_cap(
                    this as *mut __split_buffer_size_layout_2<_Tp, _Allocator>,
                ),
                __split_buffer_size_layout_2::<_Tp, _Allocator>::capacity(
                    this as *const __split_buffer_size_layout_2<_Tp, _Allocator>,
                ),
            );
        }
    }
}

impl<T: Copy> __split_buffer<list<T, allocator<T>>> {
    #[inline]
    pub unsafe fn clear_4(this: *mut Self) {
        Self::__destruct_at_end_list(
            this,
            __split_buffer_size_layout::<__split_buffer<list<T, allocator<T>>>, list<T, allocator<T>>>::begin(
                this as *mut __split_buffer_size_layout<Self, list<T, allocator<T>>>,
            ),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_list(this: *mut Self, __new_last: *mut list<T, allocator<T>>) {
        Self::__destruct_at_end_with_false_type_list(this, __new_last, rt::zeroed!(false_type));
    }

    #[inline]
    pub unsafe fn __destruct_at_end_with_false_type_list(
        this: *mut Self,
        __new_last: *mut list<T, allocator<T>>,
        p2: false_type,
    ) {
        let mut end = __split_buffer_size_layout::<__split_buffer<list<T, allocator<T>>>, list<T, allocator<T>>>::end(
            this as *mut __split_buffer_size_layout<Self, list<T, allocator<T>>>,
        );
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits::<allocator<list<T, allocator<T>>>>::destroy_list(*__split_buffer_size_layout::<__split_buffer<list<T, allocator<T>>>, list<T, allocator<T>>>::__get_allocator(this as *mut __split_buffer_size_layout<Self, list<T, allocator<T>>>), end);
        }
        __split_buffer_size_layout::<__split_buffer<list<T, allocator<T>>>, list<T, allocator<T>>>::__set_sentinel(
            this as *mut __split_buffer_size_layout<Self, list<T, allocator<T>>>,
            end,
        );
    }

    #[inline]
    pub unsafe fn destroy_5(this: *mut Self) {
        Self::clear_4(this);
        if !__split_buffer_size_layout::<__split_buffer<list<T, allocator<T>>>, list<T, allocator<T>>>::__front_cap(
            this as *mut __split_buffer_size_layout<Self, list<T, allocator<T>>>,
        )
        .is_null()
        {
            allocator_traits::<allocator<list<T, allocator<T>>>>::deallocate::<list<T, allocator<T>>>(__split_buffer_size_layout::<__split_buffer<list<T, allocator<T>>>, list<T, allocator<T>>>::__get_allocator(this as *mut __split_buffer_size_layout<Self, list<T, allocator<T>>>), __split_buffer_size_layout::<__split_buffer<list<T, allocator<T>>>, list<T, allocator<T>>>::__front_cap(this as *mut __split_buffer_size_layout<Self, list<T, allocator<T>>>), __split_buffer_size_layout::<__split_buffer<list<T, allocator<T>>>, list<T, allocator<T>>>::capacity(this as *const __split_buffer_size_layout<Self, list<T, allocator<T>>>));
        }
    }
}

impl<T: Copy, U: Copy> __split_buffer<pair<T, U>> {
    #[inline]
    pub unsafe fn clear_4(this: *mut Self)
    where
        U: Destroy<(), (), (), 0, 0, 0>,
        T: Destroy<(), (), (), 0, 0, 0>,
    {
        Self::__destruct_at_end_pair(
            this,
            __split_buffer_size_layout::<__split_buffer<pair<T, U>>, pair<T, U>>::begin(
                this as *mut __split_buffer_size_layout<Self, pair<T, U>>,
            ),
        );
    }

    #[inline]
    pub unsafe fn clear_5(this: *mut Self)
    where
        T: Destroy<(), (), (), 0, 0, 0>,
    {
        Self::__destruct_at_end_pair_2(
            this,
            __split_buffer_size_layout::<__split_buffer<pair<T, U>>, pair<T, U>>::begin(
                this as *mut __split_buffer_size_layout<Self, pair<T, U>>,
            ),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_pair(this: *mut Self, __new_last: *mut pair<T, U>)
    where
        U: Destroy<(), (), (), 0, 0, 0>,
        T: Destroy<(), (), (), 0, 0, 0>,
    {
        Self::__destruct_at_end_with_false_type_pair(this, __new_last, rt::zeroed!(false_type));
    }

    #[inline]
    pub unsafe fn __destruct_at_end_pair_2(this: *mut Self, __new_last: *mut pair<T, U>)
    where
        T: Destroy<(), (), (), 0, 0, 0>,
    {
        Self::__destruct_at_end_with_false_type_pair_2(this, __new_last, rt::zeroed!(false_type));
    }

    #[inline]
    pub unsafe fn __destruct_at_end_with_false_type_pair(this: *mut Self, __new_last: *mut pair<T, U>, p2: false_type)
    where
        U: Destroy<(), (), (), 0, 0, 0>,
        T: Destroy<(), (), (), 0, 0, 0>,
    {
        let mut end = __split_buffer_size_layout::<__split_buffer<pair<T, U>>, pair<T, U>>::end(
            this as *mut __split_buffer_size_layout<Self, pair<T, U>>,
        );
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits::<allocator<pair<T, U>>>::destroy_pair::<T, U>(
                *__split_buffer_size_layout::<__split_buffer<pair<T, U>>, pair<T, U>>::__get_allocator(
                    this as *mut __split_buffer_size_layout<Self, pair<T, U>>,
                ),
                end,
            );
        }
        __split_buffer_size_layout::<__split_buffer<pair<T, U>>, pair<T, U>>::__set_sentinel(
            this as *mut __split_buffer_size_layout<Self, pair<T, U>>,
            end,
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_with_false_type_pair_2(this: *mut Self, __new_last: *mut pair<T, U>, p2: false_type)
    where
        T: Destroy<(), (), (), 0, 0, 0>,
    {
        let mut end = __split_buffer_size_layout::<__split_buffer<pair<T, U>>, pair<T, U>>::end(
            this as *mut __split_buffer_size_layout<Self, pair<T, U>>,
        );
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits::<allocator<pair<T, U>>>::destroy_pair_2::<T, U>(
                *__split_buffer_size_layout::<__split_buffer<pair<T, U>>, pair<T, U>>::__get_allocator(
                    this as *mut __split_buffer_size_layout<Self, pair<T, U>>,
                ),
                end,
            );
        }
        __split_buffer_size_layout::<__split_buffer<pair<T, U>>, pair<T, U>>::__set_sentinel(
            this as *mut __split_buffer_size_layout<Self, pair<T, U>>,
            end,
        );
    }

    #[inline]
    pub unsafe fn destroy_5(this: *mut Self)
    where
        U: Destroy<(), (), (), 0, 0, 0>,
        T: Destroy<(), (), (), 0, 0, 0>,
    {
        Self::clear_4(this);
        if !__split_buffer_size_layout::<__split_buffer<pair<T, U>>, pair<T, U>>::__front_cap(
            this as *mut __split_buffer_size_layout<Self, pair<T, U>>,
        )
        .is_null()
        {
            allocator_traits::<allocator<pair<T, U>>>::deallocate::<pair<T, U>>(
                __split_buffer_size_layout::<__split_buffer<pair<T, U>>, pair<T, U>>::__get_allocator(
                    this as *mut __split_buffer_size_layout<Self, pair<T, U>>,
                ),
                __split_buffer_size_layout::<__split_buffer<pair<T, U>>, pair<T, U>>::__front_cap(
                    this as *mut __split_buffer_size_layout<Self, pair<T, U>>,
                ),
                __split_buffer_size_layout::<__split_buffer<pair<T, U>>, pair<T, U>>::capacity(
                    this as *const __split_buffer_size_layout<Self, pair<T, U>>,
                ),
            );
        }
    }

    #[inline]
    pub unsafe fn destroy_6(this: *mut Self)
    where
        T: Destroy<(), (), (), 0, 0, 0>,
    {
        Self::clear_5(this);
        if !__split_buffer_size_layout::<__split_buffer<pair<T, U>>, pair<T, U>>::__front_cap(
            this as *mut __split_buffer_size_layout<Self, pair<T, U>>,
        )
        .is_null()
        {
            allocator_traits::<allocator<pair<T, U>>>::deallocate::<pair<T, U>>(
                __split_buffer_size_layout::<__split_buffer<pair<T, U>>, pair<T, U>>::__get_allocator(
                    this as *mut __split_buffer_size_layout<Self, pair<T, U>>,
                ),
                __split_buffer_size_layout::<__split_buffer<pair<T, U>>, pair<T, U>>::__front_cap(
                    this as *mut __split_buffer_size_layout<Self, pair<T, U>>,
                ),
                __split_buffer_size_layout::<__split_buffer<pair<T, U>>, pair<T, U>>::capacity(
                    this as *const __split_buffer_size_layout<Self, pair<T, U>>,
                ),
            );
        }
    }
}

impl<T: Copy> __split_buffer<pair<string, T>> {
    #[inline]
    pub unsafe fn clear_6(this: *mut Self)
    where
        T: Destroy<(), (), (), 0, 0, 0>,
    {
        Self::__destruct_at_end_string_pair(
            this,
            __split_buffer_size_layout::<__split_buffer<pair<string, T>>, pair<string, T>>::begin(
                this as *mut __split_buffer_size_layout<Self, pair<string, T>>,
            ),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_string_pair(this: *mut Self, __new_last: *mut pair<string, T>)
    where
        T: Destroy<(), (), (), 0, 0, 0>,
    {
        Self::__destruct_at_end_with_false_type_string_pair(this, __new_last, rt::zeroed!(false_type));
    }

    #[inline]
    pub unsafe fn __destruct_at_end_with_false_type_string_pair(
        this: *mut Self,
        __new_last: *mut pair<string, T>,
        p2: false_type,
    ) where
        T: Destroy<(), (), (), 0, 0, 0>,
    {
        let mut end: *mut pair<string, T> =
            __split_buffer_size_layout::<__split_buffer<pair<string, T>>, pair<string, T>>::end(
                this as *mut __split_buffer_size_layout<Self, pair<string, T>>,
            );
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits::<allocator<pair<string, T>>>::destroy_pair::<string, T>(
                *__split_buffer_size_layout::<__split_buffer<pair<string, T>>, pair<string, T>>::__get_allocator(
                    this as *mut __split_buffer_size_layout<Self, pair<string, T>>,
                ),
                end,
            );
        }
        __split_buffer_size_layout::<__split_buffer<pair<string, T>>, pair<string, T>>::__set_sentinel(
            this as *mut __split_buffer_size_layout<Self, pair<string, T>>,
            end,
        );
    }

    #[inline]
    pub unsafe fn destroy_7(this: *mut Self)
    where
        T: Destroy<(), (), (), 0, 0, 0>,
    {
        Self::clear_6(this);
        if !__split_buffer_size_layout::<__split_buffer<pair<string, T>>, pair<string, T>>::__front_cap(
            this as *mut __split_buffer_size_layout<Self, pair<string, T>>,
        )
        .is_null()
        {
            allocator_traits::<allocator<pair<string, T>>>::deallocate_allocator(
                __split_buffer_size_layout::<__split_buffer<pair<string, T>>, pair<string, T>>::__get_allocator(
                    this as *mut __split_buffer_size_layout<Self, pair<string, T>>,
                ),
                __split_buffer_size_layout::<__split_buffer<pair<string, T>>, pair<string, T>>::__front_cap(
                    this as *mut __split_buffer_size_layout<Self, pair<string, T>>,
                ),
                __split_buffer_size_layout::<__split_buffer<pair<string, T>>, pair<string, T>>::capacity(
                    this as *const __split_buffer_size_layout<Self, pair<string, T>>,
                ),
            );
        }
    }
}

impl<T: Copy, U: Copy, V: Copy> __split_buffer<tuple<T, U, V>> {
    #[inline]
    pub unsafe fn clear_4(this: *mut Self)
    where
        V: Destroy<(), (), (), 0, 0, 0>,
        U: Destroy<(), (), (), 0, 0, 0>,
        T: Destroy<(), (), (), 0, 0, 0>,
    {
        Self::__destruct_at_end_tuple(
            this,
            __split_buffer_size_layout::<__split_buffer<tuple<T, U, V>>, tuple<T, U, V>>::begin(
                this as *mut __split_buffer_size_layout<Self, tuple<T, U, V>>,
            ),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_tuple(this: *mut Self, __new_last: *mut tuple<T, U, V>)
    where
        V: Destroy<(), (), (), 0, 0, 0>,
        U: Destroy<(), (), (), 0, 0, 0>,
        T: Destroy<(), (), (), 0, 0, 0>,
    {
        Self::__destruct_at_end_with_false_type_tuple(this, __new_last, rt::zeroed!(false_type));
    }

    #[inline]
    pub unsafe fn __destruct_at_end_with_false_type_tuple(
        this: *mut Self,
        __new_last: *mut tuple<T, U, V>,
        p2: false_type,
    ) where
        V: Destroy<(), (), (), 0, 0, 0>,
        U: Destroy<(), (), (), 0, 0, 0>,
        T: Destroy<(), (), (), 0, 0, 0>,
    {
        let mut end = __split_buffer_size_layout::<__split_buffer<tuple<T, U, V>>, tuple<T, U, V>>::end(
            this as *mut __split_buffer_size_layout<Self, tuple<T, U, V>>,
        );
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits::<allocator<tuple<T, U, V>>>::destroy_tuple(
                *__split_buffer_size_layout::<__split_buffer<tuple<T, U, V>>, tuple<T, U, V>>::__get_allocator(
                    this as *mut __split_buffer_size_layout<Self, tuple<T, U, V>>,
                ),
                end,
            );
        }
        __split_buffer_size_layout::<__split_buffer<tuple<T, U, V>>, tuple<T, U, V>>::__set_sentinel(
            this as *mut __split_buffer_size_layout<Self, tuple<T, U, V>>,
            end,
        );
    }

    #[inline]
    pub unsafe fn destroy_5(this: *mut Self)
    where
        V: Destroy<(), (), (), 0, 0, 0>,
        U: Destroy<(), (), (), 0, 0, 0>,
        T: Destroy<(), (), (), 0, 0, 0>,
    {
        Self::clear_4(this);
        if !__split_buffer_size_layout::<__split_buffer<tuple<T, U, V>>, tuple<T, U, V>>::__front_cap(
            this as *mut __split_buffer_size_layout<Self, tuple<T, U, V>>,
        )
        .is_null()
        {
            allocator_traits::<allocator<tuple<T, U, V>>>::deallocate::<tuple<T, U, V>>(
                __split_buffer_size_layout::<__split_buffer<tuple<T, U, V>>, tuple<T, U, V>>::__get_allocator(
                    this as *mut __split_buffer_size_layout<Self, tuple<T, U, V>>,
                ),
                __split_buffer_size_layout::<__split_buffer<tuple<T, U, V>>, tuple<T, U, V>>::__front_cap(
                    this as *mut __split_buffer_size_layout<Self, tuple<T, U, V>>,
                ),
                __split_buffer_size_layout::<__split_buffer<tuple<T, U, V>>, tuple<T, U, V>>::capacity(
                    this as *const __split_buffer_size_layout<Self, tuple<T, U, V>>,
                ),
            );
        }
    }
}

impl<T: Copy> __split_buffer<unique_ptr<T, default_delete<T>>> {
    #[inline]
    pub unsafe fn clear_4(this: *mut Self)
    where
        T: Destroy<(), (), (), 0, 0, 0>,
    {
        Self::__destruct_at_end_unique_ptr(
            this,
            __split_buffer_size_layout::<
                __split_buffer<unique_ptr<T, default_delete<T>>>,
                unique_ptr<T, default_delete<T>>,
            >::begin(this as *mut __split_buffer_size_layout<Self, unique_ptr<T, default_delete<T>>>),
        );
    }

    #[inline]
    pub unsafe fn clear_6(this: *mut Self) {
        Self::__destruct_at_end_unique_ptr_3(
            this,
            __split_buffer_size_layout::<
                __split_buffer<unique_ptr<T, default_delete<T>>>,
                unique_ptr<T, default_delete<T>>,
            >::begin(this as *mut __split_buffer_size_layout<Self, unique_ptr<T, default_delete<T>>>),
        );
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn clear_7(this: *mut Self)
    where
        T: memory::Destroy,
    {
        Self::__destruct_at_end_unique_ptr_4(
            this,
            __split_buffer_size_layout::<
                __split_buffer<unique_ptr<T, default_delete<T>>>,
                unique_ptr<T, default_delete<T>>,
            >::begin(this as *mut __split_buffer_size_layout<Self, unique_ptr<T, default_delete<T>>>),
        );
    }

    #[inline]
    pub unsafe fn clear_5(this: *mut Self)
    where
        T: Destroy<(), (), (), 0, 0, 0>,
    {
        Self::__destruct_at_end_unique_ptr_2(
            this,
            __split_buffer_size_layout::<
                __split_buffer<unique_ptr<T, default_delete<T>>>,
                unique_ptr<T, default_delete<T>>,
            >::begin(this as *mut __split_buffer_size_layout<Self, unique_ptr<T, default_delete<T>>>),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_unique_ptr(this: *mut Self, __new_last: *mut unique_ptr<T, default_delete<T>>)
    where
        T: Destroy<(), (), (), 0, 0, 0>,
    {
        Self::__destruct_at_end_with_false_type_unique_ptr(this, __new_last, rt::zeroed!(false_type));
    }

    #[inline]
    pub unsafe fn __destruct_at_end_unique_ptr_3(this: *mut Self, __new_last: *mut unique_ptr<T, default_delete<T>>) {
        Self::__destruct_at_end_with_false_type_unique_ptr_3(this, __new_last, rt::zeroed!(false_type));
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __destruct_at_end_unique_ptr_4(this: *mut Self, __new_last: *mut unique_ptr<T, default_delete<T>>)
    where
        T: memory::Destroy,
    {
        Self::__destruct_at_end_with_false_type_unique_ptr_4(this, __new_last, rt::zeroed!(false_type));
    }

    #[inline]
    pub unsafe fn __destruct_at_end_unique_ptr_2(this: *mut Self, __new_last: *mut unique_ptr<T, default_delete<T>>)
    where
        T: Destroy<(), (), (), 0, 0, 0>,
    {
        Self::__destruct_at_end_with_false_type_unique_ptr_2(this, __new_last, rt::zeroed!(false_type));
    }

    #[inline]
    pub unsafe fn __destruct_at_end_with_false_type_unique_ptr(
        this: *mut Self,
        __new_last: *mut unique_ptr<T, default_delete<T>>,
        p2: false_type,
    ) where
        T: Destroy<(), (), (), 0, 0, 0>,
    {
        let mut end = __split_buffer_size_layout::<
            __split_buffer<unique_ptr<T, default_delete<T>>>,
            unique_ptr<T, default_delete<T>>,
        >::end(this as *mut __split_buffer_size_layout<Self, unique_ptr<T, default_delete<T>>>);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits::<allocator<unique_ptr<T, default_delete<T>>>>::destroy_unique_ptr(
                *__split_buffer_size_layout::<
                    __split_buffer<unique_ptr<T, default_delete<T>>>,
                    unique_ptr<T, default_delete<T>>,
                >::__get_allocator(
                    this as *mut __split_buffer_size_layout<Self, unique_ptr<T, default_delete<T>>>
                ),
                end,
            );
        }
        __split_buffer_size_layout::<__split_buffer<unique_ptr<T, default_delete<T>>>, unique_ptr<T, default_delete<T>>>::__set_sentinel(this as *mut __split_buffer_size_layout<Self, unique_ptr<T, default_delete<T>>>, end);
    }

    #[inline]
    pub unsafe fn __destruct_at_end_with_false_type_unique_ptr_3(
        this: *mut Self,
        __new_last: *mut unique_ptr<T, default_delete<T>>,
        p2: false_type,
    ) {
        let mut end = __split_buffer_size_layout::<
            __split_buffer<unique_ptr<T, default_delete<T>>>,
            unique_ptr<T, default_delete<T>>,
        >::end(this as *mut __split_buffer_size_layout<Self, unique_ptr<T, default_delete<T>>>);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits::<allocator<unique_ptr<T, default_delete<T>>>>::destroy_unique_ptr_3(
                *__split_buffer_size_layout::<
                    __split_buffer<unique_ptr<T, default_delete<T>>>,
                    unique_ptr<T, default_delete<T>>,
                >::__get_allocator(
                    this as *mut __split_buffer_size_layout<Self, unique_ptr<T, default_delete<T>>>
                ),
                end,
            );
        }
        __split_buffer_size_layout::<__split_buffer<unique_ptr<T, default_delete<T>>>, unique_ptr<T, default_delete<T>>>::__set_sentinel(this as *mut __split_buffer_size_layout<Self, unique_ptr<T, default_delete<T>>>, end);
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __destruct_at_end_with_false_type_unique_ptr_4(
        this: *mut Self,
        __new_last: *mut unique_ptr<T, default_delete<T>>,
        p2: false_type,
    ) where
        T: memory::Destroy,
    {
        let mut end = __split_buffer_size_layout::<
            __split_buffer<unique_ptr<T, default_delete<T>>>,
            unique_ptr<T, default_delete<T>>,
        >::end(this as *mut __split_buffer_size_layout<Self, unique_ptr<T, default_delete<T>>>);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits::<allocator<unique_ptr<T, default_delete<T>>>>::destroy_unique_ptr_2(
                *__split_buffer_size_layout::<
                    __split_buffer<unique_ptr<T, default_delete<T>>>,
                    unique_ptr<T, default_delete<T>>,
                >::__get_allocator(
                    this as *mut __split_buffer_size_layout<Self, unique_ptr<T, default_delete<T>>>
                ),
                end,
            );
        }
        __split_buffer_size_layout::<__split_buffer<unique_ptr<T, default_delete<T>>>, unique_ptr<T, default_delete<T>>>::__set_sentinel(this as *mut __split_buffer_size_layout<Self, unique_ptr<T, default_delete<T>>>, end);
    }

    #[inline]
    pub unsafe fn __destruct_at_end_with_false_type_unique_ptr_2(
        this: *mut Self,
        __new_last: *mut unique_ptr<T, default_delete<T>>,
        p2: false_type,
    ) where
        T: Destroy<(), (), (), 0, 0, 0>,
    {
        let mut end: *mut unique_ptr<T, default_delete<T>> =
            __split_buffer_size_layout::<
                __split_buffer<unique_ptr<T, default_delete<T>>>,
                unique_ptr<T, default_delete<T>>,
            >::end(this as *mut __split_buffer_size_layout<Self, unique_ptr<T, default_delete<T>>>);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits::<allocator<unique_ptr<T, default_delete<T>>>>::destroy_unique_ptr(
                *__split_buffer_size_layout::<
                    __split_buffer<unique_ptr<T, default_delete<T>>>,
                    unique_ptr<T, default_delete<T>>,
                >::__get_allocator(
                    this as *mut __split_buffer_size_layout<Self, unique_ptr<T, default_delete<T>>>
                ),
                end,
            );
        }
        __split_buffer_size_layout::<__split_buffer<unique_ptr<T, default_delete<T>>>, unique_ptr<T, default_delete<T>>>::__set_sentinel(this as *mut __split_buffer_size_layout<Self, unique_ptr<T, default_delete<T>>>, end);
    }

    #[inline]
    pub unsafe fn destroy_5(this: *mut Self)
    where
        T: Destroy<(), (), (), 0, 0, 0>,
    {
        Self::clear_4(this);
        if !__split_buffer_size_layout::<
            __split_buffer<unique_ptr<T, default_delete<T>>>,
            unique_ptr<T, default_delete<T>>,
        >::__front_cap(this as *mut __split_buffer_size_layout<Self, unique_ptr<T, default_delete<T>>>)
        .is_null()
        {
            allocator_traits::<allocator<unique_ptr<T, default_delete<T>>>>::deallocate::<
                unique_ptr<T, default_delete<T>>,
            >(
                __split_buffer_size_layout::<
                    __split_buffer<unique_ptr<T, default_delete<T>>>,
                    unique_ptr<T, default_delete<T>>,
                >::__get_allocator(
                    this as *mut __split_buffer_size_layout<Self, unique_ptr<T, default_delete<T>>>
                ),
                __split_buffer_size_layout::<
                    __split_buffer<unique_ptr<T, default_delete<T>>>,
                    unique_ptr<T, default_delete<T>>,
                >::__front_cap(
                    this as *mut __split_buffer_size_layout<Self, unique_ptr<T, default_delete<T>>>
                ),
                __split_buffer_size_layout::<
                    __split_buffer<unique_ptr<T, default_delete<T>>>,
                    unique_ptr<T, default_delete<T>>,
                >::capacity(
                    this as *const __split_buffer_size_layout<Self, unique_ptr<T, default_delete<T>>>
                ),
            );
        }
    }

    #[inline]
    pub unsafe fn destroy_7(this: *mut Self) {
        Self::clear_6(this);
        if !__split_buffer_size_layout::<
            __split_buffer<unique_ptr<T, default_delete<T>>>,
            unique_ptr<T, default_delete<T>>,
        >::__front_cap(this as *mut __split_buffer_size_layout<Self, unique_ptr<T, default_delete<T>>>)
        .is_null()
        {
            allocator_traits::<allocator<unique_ptr<T, default_delete<T>>>>::deallocate::<
                unique_ptr<T, default_delete<T>>,
            >(
                __split_buffer_size_layout::<
                    __split_buffer<unique_ptr<T, default_delete<T>>>,
                    unique_ptr<T, default_delete<T>>,
                >::__get_allocator(
                    this as *mut __split_buffer_size_layout<Self, unique_ptr<T, default_delete<T>>>
                ),
                __split_buffer_size_layout::<
                    __split_buffer<unique_ptr<T, default_delete<T>>>,
                    unique_ptr<T, default_delete<T>>,
                >::__front_cap(
                    this as *mut __split_buffer_size_layout<Self, unique_ptr<T, default_delete<T>>>
                ),
                __split_buffer_size_layout::<
                    __split_buffer<unique_ptr<T, default_delete<T>>>,
                    unique_ptr<T, default_delete<T>>,
                >::capacity(
                    this as *const __split_buffer_size_layout<Self, unique_ptr<T, default_delete<T>>>
                ),
            );
        }
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn destroy_8(this: *mut Self)
    where
        T: memory::Destroy,
    {
        Self::clear_7(this);
        if !__split_buffer_size_layout::<
            __split_buffer<unique_ptr<T, default_delete<T>>>,
            unique_ptr<T, default_delete<T>>,
        >::__front_cap(this as *mut __split_buffer_size_layout<Self, unique_ptr<T, default_delete<T>>>)
        .is_null()
        {
            allocator_traits::<allocator<unique_ptr<T, default_delete<T>>>>::deallocate::<
                unique_ptr<T, default_delete<T>>,
            >(
                __split_buffer_size_layout::<
                    __split_buffer<unique_ptr<T, default_delete<T>>>,
                    unique_ptr<T, default_delete<T>>,
                >::__get_allocator(
                    this as *mut __split_buffer_size_layout<Self, unique_ptr<T, default_delete<T>>>
                ),
                __split_buffer_size_layout::<
                    __split_buffer<unique_ptr<T, default_delete<T>>>,
                    unique_ptr<T, default_delete<T>>,
                >::__front_cap(
                    this as *mut __split_buffer_size_layout<Self, unique_ptr<T, default_delete<T>>>
                ),
                __split_buffer_size_layout::<
                    __split_buffer<unique_ptr<T, default_delete<T>>>,
                    unique_ptr<T, default_delete<T>>,
                >::capacity(
                    this as *const __split_buffer_size_layout<Self, unique_ptr<T, default_delete<T>>>
                ),
            );
        }
    }

    #[inline]
    pub unsafe fn destroy_6(this: *mut Self)
    where
        T: Destroy<(), (), (), 0, 0, 0>,
    {
        Self::clear_5(this);
        if !__split_buffer_size_layout::<
            __split_buffer<unique_ptr<T, default_delete<T>>>,
            unique_ptr<T, default_delete<T>>,
        >::__front_cap(this as *mut __split_buffer_size_layout<Self, unique_ptr<T, default_delete<T>>>)
        .is_null()
        {
            allocator_traits::<allocator<unique_ptr<T, default_delete<T>>>>::deallocate_allocator(
                __split_buffer_size_layout::<
                    __split_buffer<unique_ptr<T, default_delete<T>>>,
                    unique_ptr<T, default_delete<T>>,
                >::__get_allocator(
                    this as *mut __split_buffer_size_layout<Self, unique_ptr<T, default_delete<T>>>
                ),
                __split_buffer_size_layout::<
                    __split_buffer<unique_ptr<T, default_delete<T>>>,
                    unique_ptr<T, default_delete<T>>,
                >::__front_cap(
                    this as *mut __split_buffer_size_layout<Self, unique_ptr<T, default_delete<T>>>
                ),
                __split_buffer_size_layout::<
                    __split_buffer<unique_ptr<T, default_delete<T>>>,
                    unique_ptr<T, default_delete<T>>,
                >::capacity(
                    this as *const __split_buffer_size_layout<Self, unique_ptr<T, default_delete<T>>>
                ),
            );
        }
    }
}

impl SplitBufferUsize {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        Self::__destruct_at_end(
            this,
            __split_buffer_size_layout::<Self, usize>::begin(this as *mut __split_buffer_size_layout<Self, usize>),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end(this: *mut Self, __new_last: *mut usize) {
        Self::__destruct_at_end_with_false_type(this, __new_last, rt::zeroed!(false_type));
    }

    #[inline]
    pub unsafe fn __destruct_at_end_with_false_type(this: *mut Self, __new_last: *mut usize, p2: false_type) {
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        let end = __new_last;
        __split_buffer_size_layout::<Self, usize>::__set_sentinel(
            this as *mut __split_buffer_size_layout<Self, usize>,
            end,
        );
    }

    #[inline]
    pub unsafe fn new_2(mut __cap: usize, __start: usize, __a: allocator<usize>) -> Self {
        let mut this = Self { base: __split_buffer_size_layout::<Self, usize>::new(__a) };
        if __cap > 0 {
            let allocation = __allocate_at_least_mut::<allocator<usize>, usize>(
                __split_buffer_size_layout::<Self, usize>::__get_allocator(
                    &raw mut this as *mut __split_buffer_size_layout<Self, usize>,
                ),
                __cap,
            );
            __split_buffer_size_layout::<Self, usize>::__set_data(
                &raw mut this as *mut __split_buffer_size_layout<Self, usize>,
                allocation.ptr,
            );
            __cap = allocation.count;
        }
        let begin = __split_buffer_size_layout::<Self, usize>::__front_cap(
            &raw mut this as *mut __split_buffer_size_layout<Self, usize>,
        )
        .add(__start);
        __split_buffer_size_layout::<Self, usize>::__set_valid_range(
            &raw mut this as *mut __split_buffer_size_layout<Self, usize>,
            begin,
            begin,
        );
        __split_buffer_size_layout::<Self, usize>::__set_capacity(
            &raw mut this as *mut __split_buffer_size_layout<Self, usize>,
            __cap,
        );
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        Self::clear(this);
        if !__split_buffer_size_layout::<Self, usize>::__front_cap(this as *mut __split_buffer_size_layout<Self, usize>)
            .is_null()
        {
            allocator_traits::<allocator<usize>>::deallocate_allocator(
                __split_buffer_size_layout::<Self, usize>::__get_allocator(
                    this as *mut __split_buffer_size_layout<Self, usize>,
                ),
                __split_buffer_size_layout::<Self, usize>::__front_cap(
                    this as *mut __split_buffer_size_layout<Self, usize>,
                ),
                __split_buffer_size_layout::<Self, usize>::capacity(
                    this as *const __split_buffer_size_layout<Self, usize>,
                ),
            );
        }
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> rt::Destroy for SplitBufferRecyclingZoneAllocator<*mut T> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferRecyclingZoneAllocator<*mut T>) {
        SplitBufferRecyclingZoneAllocator::<*mut T>::destroy(this)
    }
}

impl rt::Destroy for __split_buffer<pair<string, string>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<pair<string, string>>) {
        __split_buffer::<pair<string, string>>::destroy_7(this)
    }
}

impl rt::Destroy for SplitBufferAllocator<*mut string> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferAllocator<*mut string>) {
        SplitBufferAllocator::<*mut string>::destroy_2(this)
    }
}

impl rt::Destroy for __split_buffer<string> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<string>) { __split_buffer::<string>::destroy_4(this) }
}

impl rt::Destroy for SplitBufferUsize {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferUsize) { SplitBufferUsize::destroy(this) }
}

impl rt::Destroy for __split_buffer<MemoryRegion> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<MemoryRegion>) { __split_buffer::<MemoryRegion>::destroy(this) }
}

impl rt::Destroy for __split_buffer<SharedLibraryAddress> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<SharedLibraryAddress>) {
        __split_buffer::<SharedLibraryAddress>::destroy_2::<()>(this)
    }
}

#[cfg(feature = "unittests")]
pub type SplitBufferConstructTransactionValueAllocator =
    SplitBufferConstructTransaction<value::Value, allocator<value::Value>, __split_buffer<value::Value>>;

#[cfg(feature = "v8")]
pub type SplitBufferConstructTransactionFormatterState = SplitBufferConstructTransaction<
    *mut FormatterState,
    allocator<*mut FormatterState>,
    SplitBufferAllocator<*mut FormatterState>,
>;

#[cfg(feature = "benchmarks")]
pub type SplitBufferConstructTransactionBenchmarkReporterRun = SplitBufferConstructTransaction<
    BenchmarkReporterRun,
    allocator<BenchmarkReporterRun>,
    __split_buffer<BenchmarkReporterRun>,
>;

pub type SplitBufferConstructTransactionI8Ptr =
    SplitBufferConstructTransaction<*mut i8, allocator<*mut i8>, __split_buffer<*mut i8>>;

pub type SplitBufferConstructTransactionU16Allocator =
    SplitBufferConstructTransaction<u16, allocator<u16>, __split_buffer<u16>>;

#[cfg(feature = "torque_base")]
pub type SplitBufferConstructTransactionJsonObject =
    SplitBufferConstructTransaction<*const JsonObject, allocator<*const JsonObject>, __split_buffer<*const JsonObject>>;

#[cfg(feature = "torque_base")]
pub type SplitBufferConstructTransactionTypePtr =
    SplitBufferConstructTransaction<*const Type, allocator<*const Type>, __split_buffer<*const Type>>;

#[cfg(feature = "v8")]
pub type SplitBufferConstructTransactionObjectStatsEntry =
    SplitBufferConstructTransaction<ObjectStatsEntry, allocator<ObjectStatsEntry>, __split_buffer<ObjectStatsEntry>>;

#[cfg(feature = "v8")]
pub type SplitBufferConstructTransactionBasePage =
    SplitBufferConstructTransaction<*mut BasePage, allocator<*mut BasePage>, __split_buffer<*mut BasePage>>;

pub type SplitBufferConstructTransactionF64 = SplitBufferConstructTransaction<f64, allocator<f64>, __split_buffer<f64>>;

#[cfg(feature = "unittests")]
pub type SplitBufferConstructTransactionCopyableAny =
    SplitBufferConstructTransaction<CopyableAny, allocator<CopyableAny>, __split_buffer<CopyableAny>>;

#[cfg(feature = "unittests")]
pub type SplitBufferConstructTransactionStringDictionaryEntry = SplitBufferConstructTransaction<
    DictionaryEntry<string>,
    allocator<DictionaryEntry<string>>,
    __split_buffer<DictionaryEntry<string>>,
>;

#[cfg(feature = "unittests")]
pub type SplitBufferConstructTransactionI32Vector = SplitBufferConstructTransaction<
    DictionaryEntry<vector<i32, allocator<i32>>>,
    AllocatorI32DictionaryEntry,
    SplitBufferI32Vector,
>;

#[cfg(feature = "unittests")]
pub type SplitBufferConstructTransactionU8Vector = SplitBufferConstructTransaction<
    DictionaryEntry<vector<u8, allocator<u8>>>,
    AllocatorU8DictionaryEntry,
    SplitBufferU8,
>;

#[cfg(feature = "unittests")]
pub type SplitBufferConstructTransactionU16Vector = SplitBufferConstructTransaction<
    DictionaryEntry<vector<u16, allocator<u16>>>,
    AllocatorU16DictionaryEntry,
    SplitBufferU16,
>;

#[cfg(feature = "unittests")]
pub type SplitBufferConstructTransactionFuzzTest =
    SplitBufferConstructTransaction<*mut FuzzTest, allocator<*mut FuzzTest>, SplitBufferAllocator<*mut FuzzTest>>;

#[cfg(feature = "unittests")]
pub type SplitBufferConstructTransactionFuzzTestFuzzerImplInput = SplitBufferConstructTransaction<
    *mut FuzzTestFuzzerImplInput,
    allocator<*mut FuzzTestFuzzerImplInput>,
    SplitBufferAllocator<*mut FuzzTestFuzzerImplInput>,
>;

#[cfg(feature = "unittests")]
pub type SplitBufferConstructTransactionRegexpDFAEdge =
    SplitBufferConstructTransaction<RegexpDFAEdge, allocator<RegexpDFAEdge>, __split_buffer<RegexpDFAEdge>>;

#[cfg(feature = "unittests")]
pub type SplitBufferConstructTransactionRegexpDFAState =
    SplitBufferConstructTransaction<RegexpDFAState, allocator<RegexpDFAState>, __split_buffer<RegexpDFAState>>;

pub type SplitBufferConstructTransactionI32PtrAllocator =
    SplitBufferConstructTransaction<*mut i32, allocator<*mut i32>, SplitBufferAllocator<*mut i32>>;

#[cfg(feature = "v8")]
pub type SplitBufferConstructTransactionI32PtrRecyclingZoneAllocator = SplitBufferConstructTransaction<
    *mut i32,
    RecyclingZoneAllocator<*mut i32>,
    SplitBufferRecyclingZoneAllocator<*mut i32>,
>;

pub type SplitBufferConstructTransactionI32Allocator =
    SplitBufferConstructTransaction<i32, allocator<i32>, __split_buffer<i32>>;

#[cfg(feature = "unittests")]
pub type SplitBufferConstructTransactionDFAState = SplitBufferConstructTransaction<
    *mut *mut DFAState,
    allocator<*mut *mut DFAState>,
    SplitBufferAllocator<*mut *mut DFAState>,
>;

#[cfg(feature = "unittests")]
pub type SplitBufferConstructTransactionNFAThread =
    SplitBufferConstructTransaction<*mut NFAThread, allocator<*mut NFAThread>, SplitBufferAllocator<*mut NFAThread>>;

#[cfg(feature = "unittests")]
pub type SplitBufferConstructTransactionPrefilter =
    SplitBufferConstructTransaction<*mut Prefilter, allocator<*mut Prefilter>, __split_buffer<*mut Prefilter>>;

#[cfg(feature = "unittests")]
pub type SplitBufferConstructTransactionPrefilterTreeEntry = SplitBufferConstructTransaction<
    PrefilterTreeEntry,
    allocator<PrefilterTreeEntry>,
    __split_buffer<PrefilterTreeEntry>,
>;

#[cfg(feature = "unittests")]
pub type SplitBufferConstructTransactionRegexpAllocator =
    SplitBufferConstructTransaction<*mut Regexp, allocator<*mut Regexp>, __split_buffer<*mut Regexp>>;

#[cfg(feature = "unittests")]
pub type SplitBufferConstructTransactionBoolWalkState = SplitBufferConstructTransaction<
    *mut WalkState<bool>,
    allocator<*mut WalkState<bool>>,
    SplitBufferAllocator<*mut WalkState<bool>>,
>;

#[cfg(feature = "unittests")]
pub type SplitBufferConstructTransactionI32WalkState = SplitBufferConstructTransaction<
    *mut WalkState<i32>,
    allocator<*mut WalkState<i32>>,
    SplitBufferAllocator<*mut WalkState<i32>>,
>;

#[cfg(feature = "unittests")]
pub type SplitBufferConstructTransactionFrag = SplitBufferConstructTransaction<
    *mut WalkState<Frag>,
    allocator<*mut WalkState<Frag>>,
    SplitBufferAllocator<*mut WalkState<Frag>>,
>;

#[cfg(feature = "unittests")]
pub type SplitBufferConstructTransactionPrefilterInfo = SplitBufferConstructTransaction<
    *mut WalkState<*mut PrefilterInfo>,
    allocator<*mut WalkState<*mut PrefilterInfo>>,
    SplitBufferAllocator<*mut WalkState<*mut PrefilterInfo>>,
>;

#[cfg(feature = "unittests")]
pub type SplitBufferConstructTransactionRegexpWalkState = SplitBufferConstructTransaction<
    *mut WalkState<*mut Regexp>,
    allocator<*mut WalkState<*mut Regexp>>,
    SplitBufferAllocator<*mut WalkState<*mut Regexp>>,
>;

#[cfg(feature = "redline")]
pub type SplitBufferConstructTransactionJsType =
    SplitBufferConstructTransaction<JsType, allocator<JsType>, __split_buffer<JsType>>;

#[cfg(feature = "redline")]
pub type SplitBufferConstructTransactionVariable =
    SplitBufferConstructTransaction<builder::Variable, allocator<builder::Variable>, __split_buffer<builder::Variable>>;

pub type SplitBufferConstructTransactionWasmType =
    SplitBufferConstructTransaction<u8, allocator<u8>, __split_buffer<u8>>;

#[cfg(feature = "redline")]
pub type SplitBufferConstructTransactionBindingSplitBufferPointerLayout = SplitBufferConstructTransaction<
    *mut scope::Binding,
    allocator<*mut scope::Binding>,
    SplitBufferAllocator<*mut scope::Binding>,
>;

#[cfg(feature = "redline")]
pub type SplitBufferConstructTransactionBindingSplitBufferSizeLayout = SplitBufferConstructTransaction<
    *mut scope::Binding,
    allocator<*mut scope::Binding>,
    __split_buffer<*mut scope::Binding>,
>;

#[cfg(feature = "redline")]
pub type SplitBufferConstructTransactionExpression =
    SplitBufferConstructTransaction<*mut Expression, allocator<*mut Expression>, __split_buffer<*mut Expression>>;

#[cfg(feature = "redline")]
pub type SplitBufferConstructTransactionNode = SplitBufferConstructTransaction<
    *mut crate::experimental::redline::fast::ast::Node,
    allocator<*mut crate::experimental::redline::fast::ast::Node>,
    __split_buffer<*mut crate::experimental::redline::fast::ast::Node>,
>;

#[cfg(feature = "redline")]
pub type SplitBufferConstructTransactionScopeSplitBufferPointerLayout = SplitBufferConstructTransaction<
    *mut scope::Scope,
    allocator<*mut scope::Scope>,
    SplitBufferAllocator<*mut scope::Scope>,
>;

#[cfg(feature = "redline")]
pub type SplitBufferConstructTransactionScopeSplitBufferSizeLayout =
    SplitBufferConstructTransaction<*mut scope::Scope, allocator<*mut scope::Scope>, __split_buffer<*mut scope::Scope>>;

#[cfg(feature = "redline")]
pub type SplitBufferConstructTransactionStatement =
    SplitBufferConstructTransaction<*mut Statement, allocator<*mut Statement>, __split_buffer<*mut Statement>>;

#[cfg(feature = "redline")]
pub type SplitBufferConstructTransactionSwitchCase =
    SplitBufferConstructTransaction<*mut SwitchCase, allocator<*mut SwitchCase>, __split_buffer<*mut SwitchCase>>;

#[cfg(feature = "redline")]
pub type SplitBufferConstructTransactionVariableDeclarator = SplitBufferConstructTransaction<
    *mut VariableDeclarator,
    allocator<*mut VariableDeclarator>,
    __split_buffer<*mut VariableDeclarator>,
>;

pub type SplitBufferConstructTransactionI16 = SplitBufferConstructTransaction<i16, allocator<i16>, __split_buffer<i16>>;

#[cfg(feature = "v8")]
pub type SplitBufferConstructTransactionI8State =
    SplitBufferConstructTransaction<*mut __state, allocator<*mut __state>, SplitBufferAllocator<*mut __state>>;

#[cfg(feature = "v8")]
pub type SplitBufferConstructTransactionCsubMatch =
    SplitBufferConstructTransaction<csub_match, allocator<csub_match>, __split_buffer<csub_match>>;

#[cfg(feature = "v8")]
pub type SplitBufferConstructTransactionPendingAssessment = SplitBufferConstructTransaction<
    *mut pair<*const PendingAssessment, i32>,
    RecyclingZoneAllocator<*mut pair<*const PendingAssessment, i32>>,
    SplitBufferRecyclingZoneAllocator<*mut pair<*const PendingAssessment, i32>>,
>;

#[cfg(feature = "v8")]
pub type SplitBufferConstructTransactionI32Pair = SplitBufferConstructTransaction<
    *mut pair<i32, V8StackTraceId>,
    allocator<*mut pair<i32, V8StackTraceId>>,
    SplitBufferAllocator<*mut pair<i32, V8StackTraceId>>,
>;

pub type SplitBufferConstructTransactionU8SpanU8 =
    SplitBufferConstructTransaction<PairU8SpanU8, allocator<PairU8SpanU8>, __split_buffer<PairU8SpanU8>>;

#[cfg(feature = "v8")]
pub type SplitBufferConstructTransactionU8SpanDomainDispatcher = SplitBufferConstructTransaction<
    PairU8SpanDomainDispatcher,
    allocator<PairU8SpanDomainDispatcher>,
    __split_buffer<PairU8SpanDomainDispatcher>,
>;

pub type SplitBufferConstructTransactionUsizeAllocator = SplitBufferConstructTransaction<
    pair<usize, *const i8>,
    allocator<pair<usize, *const i8>>,
    __split_buffer<pair<usize, *const i8>>,
>;

pub type SplitBufferConstructTransactionUsizePtr = SplitBufferConstructTransaction<
    *mut pair<usize, usize>,
    allocator<*mut pair<usize, usize>>,
    SplitBufferAllocator<*mut pair<usize, usize>>,
>;

#[cfg(feature = "v8")]
pub type SplitBufferConstructTransactionString = SplitBufferConstructTransaction<
    *mut pair<Tagged<crate::src::objects::string::String>, i32>,
    allocator<*mut pair<Tagged<crate::src::objects::string::String>, i32>>,
    SplitBufferAllocator<*mut pair<Tagged<crate::src::objects::string::String>, i32>>,
>;

#[cfg(feature = "v8")]
pub type SplitBufferConstructTransactionVariableProxy = SplitBufferConstructTransaction<
    pair<*mut VariableProxy, i32>,
    allocator<pair<*mut VariableProxy, i32>>,
    __split_buffer<pair<*mut VariableProxy, i32>>,
>;

#[cfg(feature = "v8")]
pub type SplitBufferConstructTransactionDefaultForegroundTaskRunnerNestability = SplitBufferConstructTransaction<
    *mut PairDefaultForegroundTaskRunnerNestability,
    allocator<*mut PairDefaultForegroundTaskRunnerNestability>,
    SplitBufferAllocator<*mut PairDefaultForegroundTaskRunnerNestability>,
>;

#[cfg(not(feature = "libv8.so"))]
#[cfg(feature = "v8")]
pub type SplitBufferConstructTransactionFn = SplitBufferConstructTransaction<
    *mut pair<Option<unsafe fn(*mut v8_isolate::Isolate, *mut rt::c_void)>, *mut rt::c_void>,
    allocator<*mut pair<Option<unsafe fn(*mut v8_isolate::Isolate, *mut rt::c_void)>, *mut rt::c_void>>,
    SplitBufferAllocator<*mut pair<Option<unsafe fn(*mut v8_isolate::Isolate, *mut rt::c_void)>, *mut rt::c_void>>,
>;

#[cfg(feature = "v8")]
pub type SplitBufferConstructTransactionSsubMatch =
    SplitBufferConstructTransaction<ssub_match, allocator<ssub_match>, __split_buffer<ssub_match>>;

pub type SplitBufferConstructTransactionStringPtr =
    SplitBufferConstructTransaction<*mut string, allocator<*mut string>, SplitBufferAllocator<*mut string>>;

pub type SplitBufferConstructTransactionStringAllocator =
    SplitBufferConstructTransaction<string, allocator<string>, __split_buffer<string>>;

pub type SplitBufferConstructTransactionStringView =
    SplitBufferConstructTransaction<string_view, allocator<string_view>, __split_buffer<string_view>>;

pub type SplitBufferConstructTransactionIdleTask = SplitBufferConstructTransaction<
    *mut unique_ptr<IdleTask, default_delete<IdleTask>>,
    allocator<*mut unique_ptr<IdleTask, default_delete<IdleTask>>>,
    SplitBufferAllocator<*mut unique_ptr<IdleTask, default_delete<IdleTask>>>,
>;

pub type SplitBufferConstructTransactionTaskPtr = SplitBufferConstructTransaction<
    *mut unique_ptr<Task, default_delete<Task>>,
    allocator<*mut unique_ptr<Task, default_delete<Task>>>,
    SplitBufferAllocator<*mut unique_ptr<Task, default_delete<Task>>>,
>;

pub type SplitBufferConstructTransactionTaskAllocator = SplitBufferConstructTransaction<
    unique_ptr<Task, default_delete<Task>>,
    allocator<unique_ptr<Task, default_delete<Task>>>,
    __split_buffer<unique_ptr<Task, default_delete<Task>>>,
>;

#[cfg(feature = "v8")]
pub type SplitBufferConstructTransactionTurbofanCompilationJobUniquePtr = SplitBufferConstructTransaction<
    *mut unique_ptr<TurbofanCompilationJob, default_delete<TurbofanCompilationJob>>,
    allocator<*mut unique_ptr<TurbofanCompilationJob, default_delete<TurbofanCompilationJob>>>,
    SplitBufferAllocator<*mut unique_ptr<TurbofanCompilationJob, default_delete<TurbofanCompilationJob>>>,
>;

#[cfg(feature = "v8")]
pub type SplitBufferConstructTransactionDelayedEventBase = SplitBufferConstructTransaction<
    *mut unique_ptr<DelayedEventBase, default_delete<DelayedEventBase>>,
    allocator<*mut unique_ptr<DelayedEventBase, default_delete<DelayedEventBase>>>,
    SplitBufferAllocator<*mut unique_ptr<DelayedEventBase, default_delete<DelayedEventBase>>>,
>;

#[cfg(feature = "v8")]
pub type SplitBufferConstructTransactionTraceBufferChunk = SplitBufferConstructTransaction<
    unique_ptr<TraceBufferChunk, default_delete<TraceBufferChunk>>,
    allocator<unique_ptr<TraceBufferChunk, default_delete<TraceBufferChunk>>>,
    __split_buffer<unique_ptr<TraceBufferChunk, default_delete<TraceBufferChunk>>>,
>;

#[cfg(feature = "v8")]
pub type SplitBufferConstructTransactionV8ConsoleMessage = SplitBufferConstructTransaction<
    *mut unique_ptr<V8ConsoleMessage, default_delete<V8ConsoleMessage>>,
    allocator<*mut unique_ptr<V8ConsoleMessage, default_delete<V8ConsoleMessage>>>,
    SplitBufferAllocator<*mut unique_ptr<V8ConsoleMessage, default_delete<V8ConsoleMessage>>>,
>;

#[cfg(feature = "v8")]
pub type SplitBufferConstructTransactionV8InspectorSessionInspectable = SplitBufferConstructTransaction<
    unique_ptr<V8InspectorSessionInspectable, default_delete<V8InspectorSessionInspectable>>,
    allocator<unique_ptr<V8InspectorSessionInspectable, default_delete<V8InspectorSessionInspectable>>>,
    __split_buffer<unique_ptr<V8InspectorSessionInspectable, default_delete<V8InspectorSessionInspectable>>>,
>;

#[cfg(feature = "v8")]
pub type SplitBufferConstructTransactionHistogramUpdate = SplitBufferConstructTransaction<
    VariantStatsCounterUpdate,
    allocator<VariantStatsCounterUpdate>,
    __split_buffer<VariantStatsCounterUpdate>,
>;

#[cfg(feature = "redline")]
pub type SplitBufferConstructTransactionArgSpec = SplitBufferConstructTransaction<
    *mut vector<ArgSpec, allocator<ArgSpec>>,
    allocator<*mut vector<ArgSpec, allocator<ArgSpec>>>,
    SplitBufferAllocator<*mut vector<ArgSpec, allocator<ArgSpec>>>,
>;

#[cfg(feature = "v8")]
pub type SplitBufferConstructTransactionDeserializationUnitVector = SplitBufferConstructTransaction<
    *mut vector<DeserializationUnit, allocator<DeserializationUnit>>,
    allocator<*mut vector<DeserializationUnit, allocator<DeserializationUnit>>>,
    SplitBufferAllocator<*mut vector<DeserializationUnit, allocator<DeserializationUnit>>>,
>;

#[cfg(feature = "testing")]
pub type SplitBufferConstructTransactionTestSuite =
    SplitBufferConstructTransaction<*mut TestSuite, allocator<*mut TestSuite>, __split_buffer<*mut TestSuite>>;

pub type SplitBufferConstructTransactionU32 = SplitBufferConstructTransaction<u32, allocator<u32>, __split_buffer<u32>>;

#[cfg(feature = "v8")]
pub type SplitBufferConstructTransactionUsizeRecyclingZoneAllocator = SplitBufferConstructTransaction<
    *mut usize,
    RecyclingZoneAllocator<*mut usize>,
    SplitBufferRecyclingZoneAllocator<*mut usize>,
>;

#[cfg(feature = "unittests")]
pub type SplitBufferConstructTransactionDriverActionSpec =
    SplitBufferConstructTransaction<DriverActionSpec, allocator<DriverActionSpec>, __split_buffer<DriverActionSpec>>;

#[cfg(feature = "unittests")]
pub type SplitBufferConstructTransactionEdgeSpec =
    SplitBufferConstructTransaction<EdgeSpec, allocator<EdgeSpec>, __split_buffer<EdgeSpec>>;

#[cfg(feature = "unittests")]
pub type SplitBufferConstructTransactionSourceModuleSpec =
    SplitBufferConstructTransaction<SourceModuleSpec, allocator<SourceModuleSpec>, __split_buffer<SourceModuleSpec>>;

#[cfg(feature = "unittests")]
pub type SplitBufferConstructTransactionStmtSpec =
    SplitBufferConstructTransaction<StmtSpec, allocator<StmtSpec>, __split_buffer<StmtSpec>>;

#[cfg(feature = "unittests")]
pub type SplitBufferConstructTransactionSyntheticModuleKind = SplitBufferConstructTransaction<
    SyntheticModuleKind,
    allocator<SyntheticModuleKind>,
    __split_buffer<SyntheticModuleKind>,
>;

#[cfg(feature = "v8")]
pub type SplitBufferConstructTransactionAllocationProfileNodeSplitBufferPointerLayout = SplitBufferConstructTransaction<
    *mut AllocationProfileNode,
    allocator<*mut AllocationProfileNode>,
    SplitBufferAllocator<*mut AllocationProfileNode>,
>;

#[cfg(feature = "cctest")]
pub type SplitBufferConstructTransactionAllocationProfileNodeSplitBufferSizeLayout = SplitBufferConstructTransaction<
    *mut AllocationProfileNode,
    allocator<*mut AllocationProfileNode>,
    __split_buffer<*mut AllocationProfileNode>,
>;

#[cfg(feature = "shell")]
pub type SplitBufferConstructTransactionAsyncContext = SplitBufferConstructTransaction<
    *mut AsyncContext,
    allocator<*mut AsyncContext>,
    SplitBufferAllocator<*mut AsyncContext>,
>;

pub type SplitBufferConstructTransactionAddressRegion =
    SplitBufferConstructTransaction<AddressRegion, allocator<AddressRegion>, __split_buffer<AddressRegion>>;

#[cfg(feature = "v8")]
pub type SplitBufferConstructTransactionJSDispatchHandle =
    SplitBufferConstructTransaction<JSDispatchHandle, allocator<JSDispatchHandle>, __split_buffer<JSDispatchHandle>>;

pub type SplitBufferConstructTransactionI8UniqueArray =
    SplitBufferConstructTransaction<UniqueArray<i8>, allocator<UniqueArray<i8>>, __split_buffer<UniqueArray<i8>>>;

#[cfg(feature = "v8")]
pub type SplitBufferConstructTransactionCoverageBlock =
    SplitBufferConstructTransaction<CoverageBlock, allocator<CoverageBlock>, __split_buffer<CoverageBlock>>;

#[cfg(feature = "v8")]
pub type SplitBufferConstructTransactionSampleInfo = SplitBufferConstructTransaction<
    *mut CpuProfileSampleInfo,
    allocator<*mut CpuProfileSampleInfo>,
    SplitBufferAllocator<*mut CpuProfileSampleInfo>,
>;

#[cfg(feature = "v8")]
pub type SplitBufferConstructTransactionDeoptimizationLiteral = SplitBufferConstructTransaction<
    *mut DeoptimizationLiteral,
    RecyclingZoneAllocator<*mut DeoptimizationLiteral>,
    SplitBufferRecyclingZoneAllocator<*mut DeoptimizationLiteral>,
>;

#[cfg(feature = "tests")]
pub type SplitBufferConstructTransactionJSFunction = SplitBufferConstructTransaction<
    DirectHandleUnchecked<JSFunction>,
    allocator<DirectHandleUnchecked<JSFunction>>,
    __split_buffer<DirectHandleUnchecked<JSFunction>>,
>;

#[cfg(feature = "v8")]
pub type SplitBufferConstructTransactionObjectDirectHandleUnchecked = SplitBufferConstructTransaction<
    DirectHandleUnchecked<Object>,
    allocator<DirectHandleUnchecked<Object>>,
    __split_buffer<DirectHandleUnchecked<Object>>,
>;

#[cfg(feature = "v8")]
pub type SplitBufferConstructTransactionWasmTagObject = SplitBufferConstructTransaction<
    DirectHandleUnchecked<WasmTagObject>,
    allocator<DirectHandleUnchecked<WasmTagObject>>,
    __split_buffer<DirectHandleUnchecked<WasmTagObject>>,
>;

#[cfg(feature = "v8")]
pub type SplitBufferConstructTransactionFunctionLiteral = SplitBufferConstructTransaction<
    *mut FunctionLiteral,
    allocator<*mut FunctionLiteral>,
    __split_buffer<*mut FunctionLiteral>,
>;

#[cfg(feature = "v8")]
pub type SplitBufferConstructTransactionGlobalHandlesNode = SplitBufferConstructTransaction<
    *mut GlobalHandlesNode,
    allocator<*mut GlobalHandlesNode>,
    __split_buffer<*mut GlobalHandlesNode>,
>;

#[cfg(feature = "unittests")]
pub type SplitBufferConstructTransactionFixedArray = SplitBufferConstructTransaction<
    Handle<FixedArray>,
    allocator<Handle<FixedArray>>,
    __split_buffer<Handle<FixedArray>>,
>;

#[cfg(feature = "v8")]
pub type SplitBufferConstructTransactionSourceTextModule = SplitBufferConstructTransaction<
    *mut Handle<
        InState2<SourceTextModule, { ModuleStatus::EvaluatingAsync as i32 }, { ModuleStatus::Evaluated as i32 }>,
    >,
    RecyclingZoneAllocatorPtr,
    SplitBufferSourceTextModule,
>;

#[cfg(feature = "v8")]
pub type SplitBufferConstructTransactionObjectHandle =
    SplitBufferConstructTransaction<Handle<Object>, allocator<Handle<Object>>, __split_buffer<Handle<Object>>>;

#[cfg(feature = "v8")]
pub type SplitBufferConstructTransactionTrustedObject = SplitBufferConstructTransaction<
    *mut Handle<TrustedObject>,
    RecyclingZoneAllocator<*mut Handle<TrustedObject>>,
    SplitBufferRecyclingZoneAllocator<*mut Handle<TrustedObject>>,
>;

#[cfg(feature = "v8")]
pub type SplitBufferConstructTransactionHeapEntry =
    SplitBufferConstructTransaction<*mut HeapEntry, allocator<*mut HeapEntry>, SplitBufferAllocator<*mut HeapEntry>>;

#[cfg(feature = "v8")]
pub type SplitBufferConstructTransactionHeapGraphEdgeSplitBufferPointerLayout = SplitBufferConstructTransaction<
    *mut HeapGraphEdge,
    allocator<*mut HeapGraphEdge>,
    SplitBufferAllocator<*mut HeapGraphEdge>,
>;

#[cfg(feature = "v8")]
pub type SplitBufferConstructTransactionHeapGraphEdgeSplitBufferSizeLayout = SplitBufferConstructTransaction<
    *mut HeapGraphEdge,
    allocator<*mut HeapGraphEdge>,
    __split_buffer<*mut HeapGraphEdge>,
>;

#[cfg(feature = "v8")]
pub type SplitBufferConstructTransactionValueLocalUnchecked = SplitBufferConstructTransaction<
    LocalUnchecked<Value>,
    allocator<LocalUnchecked<Value>>,
    __split_buffer<LocalUnchecked<Value>>,
>;

#[cfg(feature = "v8")]
pub type SplitBufferConstructTransactionPooledVirtualMemory = SplitBufferConstructTransaction<
    PooledVirtualMemory,
    allocator<PooledVirtualMemory>,
    __split_buffer<PooledVirtualMemory>,
>;

#[cfg(feature = "v8")]
pub type SplitBufferConstructTransactionPooledPage =
    SplitBufferConstructTransaction<PooledPage, allocator<PooledPage>, __split_buffer<PooledPage>>;

#[cfg(feature = "unittests")]
pub type SplitBufferConstructTransactionPositionTableEntry = SplitBufferConstructTransaction<
    PositionTableEntry,
    allocator<PositionTableEntry>,
    __split_buffer<PositionTableEntry>,
>;

#[cfg(feature = "v8")]
pub type SplitBufferConstructTransactionCompressedEntry = SplitBufferConstructTransaction<
    *mut CompressedEntry,
    RecyclingZoneAllocator<*mut CompressedEntry>,
    SplitBufferRecyclingZoneAllocator<*mut CompressedEntry>,
>;

#[cfg(feature = "v8")]
pub type SplitBufferConstructTransactionHeapObject =
    SplitBufferConstructTransaction<TaggedHeapObject, allocator<TaggedHeapObject>, __split_buffer<TaggedHeapObject>>;

#[cfg(feature = "v8")]
pub type SplitBufferConstructTransactionTaggedImpl = SplitBufferConstructTransaction<
    TaggedImpl<{ HeapObjectReferenceType::STRONG as i32 }, usize>,
    allocator<TaggedImpl<{ HeapObjectReferenceType::STRONG as i32 }, usize>>,
    __split_buffer<TaggedImpl<{ HeapObjectReferenceType::STRONG as i32 }, usize>>,
>;

#[cfg(feature = "v8")]
pub type SplitBufferConstructTransactionTracedNodeBlock = SplitBufferConstructTransaction<
    *mut TracedNodeBlock,
    allocator<*mut TracedNodeBlock>,
    __split_buffer<*mut TracedNodeBlock>,
>;

#[cfg(feature = "v8")]
pub type SplitBufferConstructTransactionTranslatedFrameIterator = SplitBufferConstructTransaction<
    TranslatedFrameIterator,
    allocator<TranslatedFrameIterator>,
    __split_buffer<TranslatedFrameIterator>,
>;

#[cfg(feature = "v8")]
pub type SplitBufferConstructTransactionTurbofanCompilationJobPtr = SplitBufferConstructTransaction<
    *mut *mut TurbofanCompilationJob,
    allocator<*mut *mut TurbofanCompilationJob>,
    SplitBufferAllocator<*mut *mut TurbofanCompilationJob>,
>;

#[cfg(feature = "v8")]
pub type SplitBufferConstructTransactionBasicBlock = SplitBufferConstructTransaction<
    *mut *mut BasicBlock,
    RecyclingZoneAllocator<*mut *mut BasicBlock>,
    SplitBufferRecyclingZoneAllocator<*mut *mut BasicBlock>,
>;

#[cfg(feature = "v8")]
pub type SplitBufferConstructTransactionLoopStackEntry = SplitBufferConstructTransaction<
    *mut LoopStackEntry,
    RecyclingZoneAllocator<*mut LoopStackEntry>,
    SplitBufferRecyclingZoneAllocator<*mut LoopStackEntry>,
>;

#[cfg(feature = "v8")]
pub type SplitBufferConstructTransactionExceptionHandler = SplitBufferConstructTransaction<
    *mut ExceptionHandler,
    RecyclingZoneAllocator<*mut ExceptionHandler>,
    SplitBufferRecyclingZoneAllocator<*mut ExceptionHandler>,
>;

#[cfg(feature = "v8")]
pub type SplitBufferConstructTransactionIteratorsStates = SplitBufferConstructTransaction<
    *mut IteratorsStates,
    RecyclingZoneAllocator<*mut IteratorsStates>,
    SplitBufferRecyclingZoneAllocator<*mut IteratorsStates>,
>;

#[cfg(feature = "v8")]
pub type SplitBufferConstructTransactionDFSStackEntry = SplitBufferConstructTransaction<
    *mut DFSStackEntry,
    RecyclingZoneAllocator<*mut DFSStackEntry>,
    SplitBufferRecyclingZoneAllocator<*mut DFSStackEntry>,
>;

#[cfg(feature = "v8")]
pub type SplitBufferConstructTransactionDeoptimizationExit = SplitBufferConstructTransaction<
    *mut *mut DeoptimizationExit,
    RecyclingZoneAllocator<*mut *mut DeoptimizationExit>,
    SplitBufferRecyclingZoneAllocator<*mut *mut DeoptimizationExit>,
>;

#[cfg(feature = "v8")]
pub type SplitBufferConstructTransactionNodeState = SplitBufferConstructTransaction<
    *mut EffectGraphReducerNodeState,
    RecyclingZoneAllocator<*mut EffectGraphReducerNodeState>,
    SplitBufferRecyclingZoneAllocator<*mut EffectGraphReducerNodeState>,
>;

#[cfg(feature = "unittests")]
pub type SplitBufferConstructTransactionFrameStateDescriptor = SplitBufferConstructTransaction<
    *mut *mut FrameStateDescriptor,
    allocator<*mut *mut FrameStateDescriptor>,
    SplitBufferAllocator<*mut *mut FrameStateDescriptor>,
>;

#[cfg(feature = "v8")]
pub type SplitBufferConstructTransactionNodeState_2 = SplitBufferConstructTransaction<
    *mut GraphReducerNodeState,
    RecyclingZoneAllocator<*mut GraphReducerNodeState>,
    SplitBufferRecyclingZoneAllocator<*mut GraphReducerNodeState>,
>;

#[cfg(feature = "unittests")]
pub type SplitBufferConstructTransactionInstructionPtr = SplitBufferConstructTransaction<
    *mut *mut Instruction,
    allocator<*mut *mut Instruction>,
    SplitBufferAllocator<*mut *mut Instruction>,
>;

#[cfg(feature = "v8")]
pub type SplitBufferConstructTransactionNodeAllocator =
    SplitBufferConstructTransaction<*mut *mut Node, allocator<*mut *mut Node>, SplitBufferAllocator<*mut *mut Node>>;

#[cfg(feature = "v8")]
pub type SplitBufferConstructTransactionNodeRecyclingZoneAllocator = SplitBufferConstructTransaction<
    *mut *mut Node,
    RecyclingZoneAllocator<*mut *mut Node>,
    SplitBufferRecyclingZoneAllocator<*mut *mut Node>,
>;

#[cfg(feature = "v8")]
pub type SplitBufferConstructTransactionNodeState_3 = SplitBufferConstructTransaction<
    *mut RepresentationSelectorNodeState,
    RecyclingZoneAllocator<*mut RepresentationSelectorNodeState>,
    SplitBufferRecyclingZoneAllocator<*mut RepresentationSelectorNodeState>,
>;

#[cfg(feature = "v8")]
pub type SplitBufferConstructTransactionRpoNumber = SplitBufferConstructTransaction<
    *mut RpoNumber,
    RecyclingZoneAllocator<*mut RpoNumber>,
    SplitBufferRecyclingZoneAllocator<*mut RpoNumber>,
>;

#[cfg(feature = "v8")]
pub type SplitBufferConstructTransactionOpIndexPtr = SplitBufferConstructTransaction<
    *mut OpIndex,
    RecyclingZoneAllocator<*mut OpIndex>,
    SplitBufferRecyclingZoneAllocator<*mut OpIndex>,
>;

#[cfg(feature = "unittests")]
pub type SplitBufferConstructTransactionSnapshotData = SplitBufferConstructTransaction<
    *mut SnapshotTableSnapshotData<bool, TestBodyKeyData>,
    RecyclingZoneAllocator<*mut SnapshotTableSnapshotData<bool, TestBodyKeyData>>,
    SplitBufferRecyclingZoneAllocator<*mut SnapshotTableSnapshotData<bool, TestBodyKeyData>>,
>;

#[cfg(feature = "v8")]
pub type SplitBufferConstructTransactionSnapshotData_2 = SplitBufferConstructTransaction<
    *mut SnapshotTableSnapshotData<bool>,
    RecyclingZoneAllocator<*mut SnapshotTableSnapshotData<bool>>,
    SplitBufferRecyclingZoneAllocator<*mut SnapshotTableSnapshotData<bool>>,
>;

#[cfg(feature = "v8")]
pub type SplitBufferConstructTransactionSnapshotData_3 = SplitBufferConstructTransaction<
    *mut SnapshotTableSnapshotData<*const ValueNode>,
    RecyclingZoneAllocator<*mut SnapshotTableSnapshotData<*const ValueNode>>,
    SplitBufferRecyclingZoneAllocator<*mut SnapshotTableSnapshotData<*const ValueNode>>,
>;

#[cfg(feature = "unittests")]
pub type SplitBufferConstructTransactionSnapshotData_4 = SplitBufferConstructTransaction<
    *mut SnapshotTableSnapshotData<i32, SnapshotTableTestKeyDataTestTestBodyData>,
    RecyclingZoneAllocator<*mut SnapshotTableSnapshotData<i32, SnapshotTableTestKeyDataTestTestBodyData>>,
    SplitBufferRecyclingZoneAllocator<*mut SnapshotTableSnapshotData<i32, SnapshotTableTestKeyDataTestTestBodyData>>,
>;

#[cfg(feature = "unittests")]
pub type SplitBufferConstructTransactionSnapshotData_5 = SplitBufferConstructTransaction<
    *mut SnapshotTableSnapshotData<i32>,
    RecyclingZoneAllocator<*mut SnapshotTableSnapshotData<i32>>,
    SplitBufferRecyclingZoneAllocator<*mut SnapshotTableSnapshotData<i32>>,
>;

#[cfg(feature = "v8")]
pub type SplitBufferConstructTransactionSnapshotData_6 = SplitBufferConstructTransaction<
    *mut SnapshotTableSnapshotData<MapMaskAndOr>,
    RecyclingZoneAllocator<*mut SnapshotTableSnapshotData<MapMaskAndOr>>,
    SplitBufferRecyclingZoneAllocator<*mut SnapshotTableSnapshotData<MapMaskAndOr>>,
>;

#[cfg(feature = "v8")]
pub type SplitBufferConstructTransactionSnapshotData_7 = SplitBufferConstructTransaction<
    *mut SnapshotTableSnapshotData<OpIndex, KeyData>,
    RecyclingZoneAllocator<*mut SnapshotTableSnapshotData<OpIndex, KeyData>>,
    SplitBufferRecyclingZoneAllocator<*mut SnapshotTableSnapshotData<OpIndex, KeyData>>,
>;

#[cfg(feature = "v8")]
pub type SplitBufferConstructTransactionSnapshotData_8 = SplitBufferConstructTransaction<
    *mut SnapshotTableSnapshotData<OpIndex, VariableData>,
    RecyclingZoneAllocator<*mut SnapshotTableSnapshotData<OpIndex, VariableData>>,
    SplitBufferRecyclingZoneAllocator<*mut SnapshotTableSnapshotData<OpIndex, VariableData>>,
>;

#[cfg(feature = "v8")]
pub type SplitBufferConstructTransactionSnapshotData_9 = SplitBufferConstructTransaction<
    *mut SnapshotTableSnapshotData<OpIndex, wasm_load_elimination_reducer::KeyData>,
    RecyclingZoneAllocator<*mut SnapshotTableSnapshotData<OpIndex, wasm_load_elimination_reducer::KeyData>>,
    SplitBufferRecyclingZoneAllocator<*mut SnapshotTableSnapshotData<OpIndex, wasm_load_elimination_reducer::KeyData>>,
>;

#[cfg(feature = "v8")]
pub type SplitBufferConstructTransactionSnapshotData_10 = SplitBufferConstructTransaction<
    *mut SnapshotTableSnapshotData<StoreObservability, MaybeRedundantStoresKeyData>,
    RecyclingZoneAllocator<*mut SnapshotTableSnapshotData<StoreObservability, MaybeRedundantStoresKeyData>>,
    SplitBufferRecyclingZoneAllocator<*mut SnapshotTableSnapshotData<StoreObservability, MaybeRedundantStoresKeyData>>,
>;

#[cfg(feature = "v8")]
pub type SplitBufferConstructTransactionSnapshotData_11 = SplitBufferConstructTransaction<
    *mut SnapshotTableSnapshotData<types::Type>,
    RecyclingZoneAllocator<*mut SnapshotTableSnapshotData<types::Type>>,
    SplitBufferRecyclingZoneAllocator<*mut SnapshotTableSnapshotData<types::Type>>,
>;

#[cfg(feature = "v8")]
pub type SplitBufferConstructTransactionSnapshotData_12 = SplitBufferConstructTransaction<
    *mut SnapshotTableSnapshotData<*mut ValueNode>,
    RecyclingZoneAllocator<*mut SnapshotTableSnapshotData<*mut ValueNode>>,
    SplitBufferRecyclingZoneAllocator<*mut SnapshotTableSnapshotData<*mut ValueNode>>,
>;

#[cfg(feature = "v8")]
pub type SplitBufferConstructTransactionSnapshotData_13 = SplitBufferConstructTransaction<
    *mut SnapshotTableSnapshotData<*mut ValueNode, ObjectField>,
    RecyclingZoneAllocator<*mut SnapshotTableSnapshotData<*mut ValueNode, ObjectField>>,
    SplitBufferRecyclingZoneAllocator<*mut SnapshotTableSnapshotData<*mut ValueNode, ObjectField>>,
>;

#[cfg(feature = "v8")]
pub type SplitBufferConstructTransactionSnapshotData_14 = SplitBufferConstructTransaction<
    *mut SnapshotTableSnapshotData<ValueType>,
    RecyclingZoneAllocator<*mut SnapshotTableSnapshotData<ValueType>>,
    SplitBufferRecyclingZoneAllocator<*mut SnapshotTableSnapshotData<ValueType>>,
>;

#[cfg(feature = "unittests")]
pub type SplitBufferConstructTransactionBoolSnapshotTableEntry = SplitBufferConstructTransaction<
    *mut SnapshotTableEntry<bool, TestBodyKeyData>,
    RecyclingZoneAllocator<*mut SnapshotTableEntry<bool, TestBodyKeyData>>,
    SplitBufferRecyclingZoneAllocator<*mut SnapshotTableEntry<bool, TestBodyKeyData>>,
>;

#[cfg(feature = "v8")]
pub type SplitBufferConstructTransactionBoolSnapshotTableEntry_2 = SplitBufferConstructTransaction<
    *mut SnapshotTableEntryNoKeyData<bool>,
    RecyclingZoneAllocator<*mut SnapshotTableEntryNoKeyData<bool>>,
    SplitBufferRecyclingZoneAllocator<*mut SnapshotTableEntryNoKeyData<bool>>,
>;

#[cfg(feature = "v8")]
pub type SplitBufferConstructTransactionValueNode = SplitBufferConstructTransaction<
    *mut SnapshotTableEntryNoKeyData<*const ValueNode>,
    RecyclingZoneAllocator<*mut SnapshotTableEntryNoKeyData<*const ValueNode>>,
    SplitBufferRecyclingZoneAllocator<*mut SnapshotTableEntryNoKeyData<*const ValueNode>>,
>;

#[cfg(feature = "unittests")]
pub type SplitBufferConstructTransactionI32SnapshotTableEntry = SplitBufferConstructTransaction<
    *mut SnapshotTableEntry<i32, SnapshotTableTestKeyDataTestTestBodyData>,
    RecyclingZoneAllocator<*mut SnapshotTableEntry<i32, SnapshotTableTestKeyDataTestTestBodyData>>,
    SplitBufferRecyclingZoneAllocator<*mut SnapshotTableEntry<i32, SnapshotTableTestKeyDataTestTestBodyData>>,
>;

#[cfg(feature = "unittests")]
pub type SplitBufferConstructTransactionI32SnapshotTableEntry_2 = SplitBufferConstructTransaction<
    *mut SnapshotTableEntryNoKeyData<i32>,
    RecyclingZoneAllocator<*mut SnapshotTableEntryNoKeyData<i32>>,
    SplitBufferRecyclingZoneAllocator<*mut SnapshotTableEntryNoKeyData<i32>>,
>;

#[cfg(feature = "v8")]
pub type SplitBufferConstructTransactionMapMaskAndOr = SplitBufferConstructTransaction<
    *mut SnapshotTableEntryNoKeyData<MapMaskAndOr>,
    RecyclingZoneAllocator<*mut SnapshotTableEntryNoKeyData<MapMaskAndOr>>,
    SplitBufferRecyclingZoneAllocator<*mut SnapshotTableEntryNoKeyData<MapMaskAndOr>>,
>;

#[cfg(feature = "v8")]
pub type SplitBufferConstructTransactionOpIndexSnapshotTableEntry = SplitBufferConstructTransaction<
    *mut SnapshotTableEntry<OpIndex, KeyData>,
    RecyclingZoneAllocator<*mut SnapshotTableEntry<OpIndex, KeyData>>,
    SplitBufferRecyclingZoneAllocator<*mut SnapshotTableEntry<OpIndex, KeyData>>,
>;

#[cfg(feature = "v8")]
pub type SplitBufferConstructTransactionOpIndexSnapshotTableEntry_2 = SplitBufferConstructTransaction<
    *mut SnapshotTableEntry<OpIndex, VariableData>,
    RecyclingZoneAllocator<*mut SnapshotTableEntry<OpIndex, VariableData>>,
    SplitBufferRecyclingZoneAllocator<*mut SnapshotTableEntry<OpIndex, VariableData>>,
>;

#[cfg(feature = "v8")]
pub type SplitBufferConstructTransactionOpIndexSnapshotTableEntry_3 = SplitBufferConstructTransaction<
    *mut SnapshotTableEntry<OpIndex, wasm_load_elimination_reducer::KeyData>,
    RecyclingZoneAllocator<*mut SnapshotTableEntry<OpIndex, wasm_load_elimination_reducer::KeyData>>,
    SplitBufferRecyclingZoneAllocator<*mut SnapshotTableEntry<OpIndex, wasm_load_elimination_reducer::KeyData>>,
>;

#[cfg(feature = "v8")]
pub type SplitBufferConstructTransactionStoreObservability = SplitBufferConstructTransaction<
    *mut SnapshotTableEntry<StoreObservability, MaybeRedundantStoresKeyData>,
    RecyclingZoneAllocator<*mut SnapshotTableEntry<StoreObservability, MaybeRedundantStoresKeyData>>,
    SplitBufferRecyclingZoneAllocator<*mut SnapshotTableEntry<StoreObservability, MaybeRedundantStoresKeyData>>,
>;

#[cfg(feature = "v8")]
pub type SplitBufferConstructTransactionTypeSnapshotTableEntry = SplitBufferConstructTransaction<
    *mut SnapshotTableEntryNoKeyData<types::Type>,
    RecyclingZoneAllocator<*mut SnapshotTableEntryNoKeyData<types::Type>>,
    SplitBufferRecyclingZoneAllocator<*mut SnapshotTableEntryNoKeyData<types::Type>>,
>;

#[cfg(feature = "v8")]
pub type SplitBufferConstructTransactionValueNode_2 = SplitBufferConstructTransaction<
    *mut SnapshotTableEntryNoKeyData<*mut ValueNode>,
    RecyclingZoneAllocator<*mut SnapshotTableEntryNoKeyData<*mut ValueNode>>,
    SplitBufferRecyclingZoneAllocator<*mut SnapshotTableEntryNoKeyData<*mut ValueNode>>,
>;

#[cfg(feature = "v8")]
pub type SplitBufferConstructTransactionValueNode_3 = SplitBufferConstructTransaction<
    *mut SnapshotTableEntry<*mut ValueNode, ObjectField>,
    RecyclingZoneAllocator<*mut SnapshotTableEntry<*mut ValueNode, ObjectField>>,
    SplitBufferRecyclingZoneAllocator<*mut SnapshotTableEntry<*mut ValueNode, ObjectField>>,
>;

#[cfg(feature = "v8")]
pub type SplitBufferConstructTransactionValueTypeSnapshotTableEntry = SplitBufferConstructTransaction<
    *mut SnapshotTableEntryNoKeyData<ValueType>,
    RecyclingZoneAllocator<*mut SnapshotTableEntryNoKeyData<ValueType>>,
    SplitBufferRecyclingZoneAllocator<*mut SnapshotTableEntryNoKeyData<ValueType>>,
>;

#[cfg(feature = "v8")]
pub type SplitBufferConstructTransactionRegisterInfo = SplitBufferConstructTransaction<
    *mut *mut RegisterInfo,
    RecyclingZoneAllocator<*mut *mut RegisterInfo>,
    SplitBufferRecyclingZoneAllocator<*mut *mut RegisterInfo>,
>;

#[cfg(feature = "v8")]
pub type SplitBufferConstructTransactionLoopEffects = SplitBufferConstructTransaction<
    *mut *mut LoopEffects,
    RecyclingZoneAllocator<*mut *mut LoopEffects>,
    SplitBufferRecyclingZoneAllocator<*mut *mut LoopEffects>,
>;

#[cfg(feature = "v8")]
pub type SplitBufferConstructTransactionHandlerTableEntry = SplitBufferConstructTransaction<
    *mut HandlerTableEntry,
    RecyclingZoneAllocator<*mut HandlerTableEntry>,
    SplitBufferRecyclingZoneAllocator<*mut HandlerTableEntry>,
>;

#[cfg(feature = "torque_base")]
pub type SplitBufferConstructTransactionBlock = SplitBufferConstructTransaction<
    *mut *mut cfg::Block,
    allocator<*mut *mut cfg::Block>,
    SplitBufferAllocator<*mut *mut cfg::Block>,
>;

#[cfg(feature = "torque_base")]
pub type SplitBufferConstructTransactionDeclaration =
    SplitBufferConstructTransaction<*mut Declaration, allocator<*mut Declaration>, __split_buffer<*mut Declaration>>;

#[cfg(feature = "torque_base")]
pub type SplitBufferConstructTransactionDefinitionLocation = SplitBufferConstructTransaction<
    DefinitionLocation,
    allocator<DefinitionLocation>,
    __split_buffer<DefinitionLocation>,
>;

#[cfg(feature = "torque_base")]
pub type SplitBufferConstructTransactionField =
    SplitBufferConstructTransaction<Field, allocator<Field>, __split_buffer<Field>>;

#[cfg(feature = "torque_base")]
pub type SplitBufferConstructTransactionIdentifier =
    SplitBufferConstructTransaction<*mut Identifier, allocator<*mut Identifier>, __split_buffer<*mut Identifier>>;

#[cfg(feature = "torque_base")]
pub type SplitBufferConstructTransactionInstructionAllocator = SplitBufferConstructTransaction<
    instructions::Instruction,
    allocator<instructions::Instruction>,
    __split_buffer<instructions::Instruction>,
>;

#[cfg(feature = "torque_base")]
pub type SplitBufferConstructTransactionSourcePosition =
    SplitBufferConstructTransaction<SourcePosition, allocator<SourcePosition>, __split_buffer<SourcePosition>>;

#[cfg(feature = "torque_base")]
pub type SplitBufferConstructTransactionTypeChecker =
    SplitBufferConstructTransaction<TypeChecker, allocator<TypeChecker>, __split_buffer<TypeChecker>>;

#[cfg(feature = "torque_base")]
pub type SplitBufferConstructTransactionVisitResult =
    SplitBufferConstructTransaction<VisitResult, allocator<VisitResult>, __split_buffer<VisitResult>>;

#[cfg(feature = "v8")]
pub type SplitBufferConstructTransactionNameMap =
    SplitBufferConstructTransaction<NameMap, allocator<NameMap>, __split_buffer<NameMap>>;

#[cfg(feature = "v8")]
pub type SplitBufferConstructTransactionCanonicalTypeIndex = SplitBufferConstructTransaction<
    CanonicalTypeIndex,
    allocator<CanonicalTypeIndex>,
    __split_buffer<CanonicalTypeIndex>,
>;

#[cfg(feature = "v8")]
pub type SplitBufferConstructTransactionCachedDebuggingCode = SplitBufferConstructTransaction<
    CachedDebuggingCode,
    allocator<CachedDebuggingCode>,
    __split_buffer<CachedDebuggingCode>,
>;

#[cfg(feature = "v8")]
pub type SplitBufferConstructTransactionEntryValue =
    SplitBufferConstructTransaction<EntryValue, allocator<EntryValue>, __split_buffer<EntryValue>>;

#[cfg(feature = "v8")]
pub type SplitBufferConstructTransactionDeserializationUnitAllocator = SplitBufferConstructTransaction<
    DeserializationUnit,
    allocator<DeserializationUnit>,
    __split_buffer<DeserializationUnit>,
>;

#[cfg(feature = "unittests")]
pub type SplitBufferConstructTransactionFuzzBinopOp =
    SplitBufferConstructTransaction<FuzzBinopOp, allocator<FuzzBinopOp>, __split_buffer<FuzzBinopOp>>;

#[cfg(feature = "v8")]
pub type SplitBufferConstructTransactionRefTypeKind =
    SplitBufferConstructTransaction<RefTypeKind, allocator<RefTypeKind>, __split_buffer<RefTypeKind>>;

#[cfg(feature = "v8")]
pub type SplitBufferConstructTransactionTypeDefinition =
    SplitBufferConstructTransaction<TypeDefinition, allocator<TypeDefinition>, __split_buffer<TypeDefinition>>;

#[cfg(feature = "v8")]
pub type SplitBufferConstructTransactionUnpublishedWasmCode = SplitBufferConstructTransaction<
    UnpublishedWasmCode,
    allocator<UnpublishedWasmCode>,
    __split_buffer<UnpublishedWasmCode>,
>;

#[cfg(feature = "v8")]
pub type SplitBufferConstructTransactionValueTypeAllocator =
    SplitBufferConstructTransaction<ValueType, allocator<ValueType>, __split_buffer<ValueType>>;

#[cfg(feature = "v8")]
pub type SplitBufferConstructTransactionWasmCode =
    SplitBufferConstructTransaction<*mut WasmCode, allocator<*mut WasmCode>, __split_buffer<*mut WasmCode>>;

#[cfg(feature = "v8")]
pub type SplitBufferConstructTransactionWasmCompilationUnit = SplitBufferConstructTransaction<
    WasmCompilationUnit,
    allocator<WasmCompilationUnit>,
    __split_buffer<WasmCompilationUnit>,
>;

#[cfg(feature = "v8")]
pub type SplitBufferConstructTransactionWasmFunction =
    SplitBufferConstructTransaction<WasmFunction, allocator<WasmFunction>, __split_buffer<WasmFunction>>;

#[cfg(feature = "v8")]
pub type SplitBufferConstructTransactionWasmMemory =
    SplitBufferConstructTransaction<WasmMemory, allocator<WasmMemory>, __split_buffer<WasmMemory>>;

#[cfg(feature = "v8")]
pub type SplitBufferConstructTransactionWireBytesRef =
    SplitBufferConstructTransaction<WireBytesRef, allocator<WireBytesRef>, __split_buffer<WireBytesRef>>;

#[cfg(feature = "unittests")]
pub type SplitBufferConstructTransactionFieldType =
    SplitBufferConstructTransaction<FieldType, allocator<FieldType>, __split_buffer<FieldType>>;

#[cfg(feature = "unittests")]
pub type SplitBufferConstructTransactionModule = SplitBufferConstructTransaction<
    type_canonicalization_fuzztest::Module,
    allocator<type_canonicalization_fuzztest::Module>,
    __split_buffer<type_canonicalization_fuzztest::Module>,
>;

#[cfg(feature = "unittests")]
pub type SplitBufferConstructTransactionRecursionGroup =
    SplitBufferConstructTransaction<RecursionGroup, allocator<RecursionGroup>, __split_buffer<RecursionGroup>>;

#[cfg(feature = "unittests")]
pub type SplitBufferConstructTransactionSubType =
    SplitBufferConstructTransaction<SubType, allocator<SubType>, __split_buffer<SubType>>;

#[cfg(feature = "unittests")]
pub type SplitBufferConstructTransactionValType =
    SplitBufferConstructTransaction<ValType, allocator<ValType>, __split_buffer<ValType>>;

#[cfg(feature = "v8")]
pub type SplitBufferConstructTransactionState =
    SplitBufferConstructTransaction<*mut State, allocator<*mut State>, SplitBufferAllocator<*mut State>>;

#[cfg(feature = "v8")]
pub type SplitBufferConstructTransactionDisassemblyChunk =
    SplitBufferConstructTransaction<DisassemblyChunk, allocator<DisassemblyChunk>, __split_buffer<DisassemblyChunk>>;

#[cfg(feature = "v8")]
pub type SplitBufferConstructTransactionCachedScript = SplitBufferConstructTransaction<
    *mut CachedScript,
    allocator<*mut CachedScript>,
    SplitBufferAllocator<*mut CachedScript>,
>;

pub type SplitBufferConstructTransactionVoid =
    SplitBufferConstructTransaction<*mut rt::c_void, allocator<*mut rt::c_void>, __split_buffer<*mut rt::c_void>>;

pub trait SetSentinel<_Tp>: Sized {
    unsafe fn __set_sentinel(this: *mut Self, __new_end: *mut _Tp);
}

pub trait Inc: Sized {
    unsafe fn inc(this: *mut Self) -> *mut Self;
}

pub trait Deref<T>: Sized {
    unsafe fn deref(this: *const Self) -> *mut T;
}

#[cfg(feature = "v8")]
impl<_Tp: Copy> ConstructAtEndWithSize<*const _Tp> for __split_buffer<_Tp>
where
    SplitBufferConstructTransaction<_Tp, allocator<_Tp>, Self>: rt::Destroy,
{
    #[inline(always)]
    unsafe fn __construct_at_end_with_size(this: *mut Self, __first: *const _Tp, __n: usize) {
        __split_buffer::<_Tp>::__construct_at_end_with_size(this, __first, __n)
    }
}

#[cfg(feature = "v8")]
impl<_Tp: Copy> ConstructAtEndWithSize<__wrap_iter<*mut _Tp>> for __split_buffer<_Tp>
where
    SplitBufferConstructTransaction<_Tp, allocator<_Tp>, Self>: rt::Destroy,
{
    #[inline(always)]
    unsafe fn __construct_at_end_with_size(this: *mut Self, __first: __wrap_iter<*mut _Tp>, __n: usize) {
        __split_buffer::<_Tp>::__construct_at_end_with_size_wrap_iter_3(this, __first, __n)
    }
}

#[cfg(feature = "v8")]
impl<_Tp: Copy> ConstructAtEndWithSize<__wrap_iter<*const _Tp>> for __split_buffer<_Tp>
where
    SplitBufferConstructTransaction<_Tp, allocator<_Tp>, Self>: rt::Destroy,
{
    #[inline(always)]
    unsafe fn __construct_at_end_with_size(this: *mut Self, __first: __wrap_iter<*const _Tp>, __n: usize) {
        __split_buffer::<_Tp>::__construct_at_end_with_size_wrap_iter(this, __first, __n)
    }
}

#[cfg(feature = "v8")]
impl<_Tp: Copy> ConstructAtEndWithSize<*mut _Tp> for __split_buffer<_Tp>
where
    SplitBufferConstructTransaction<_Tp, allocator<_Tp>, Self>: rt::Destroy,
{
    #[inline(always)]
    unsafe fn __construct_at_end_with_size(this: *mut Self, __first: *mut _Tp, __n: usize) {
        __split_buffer::<_Tp>::__construct_at_end_with_size_ptr(this, __first, __n)
    }
}

impl<_Allocator: Copy> __split_buffer_2<i32, _Allocator> {
    #[inline]
    pub unsafe fn new(mut __cap: usize, __start: usize, __a: _Allocator) -> Self
    where
        _Allocator: Allocate<i32>,
    {
        let mut this = Self { base: __split_buffer_size_layout_2::<i32, _Allocator>::new(__a) };
        if __cap > 0 {
            let allocation = __allocate_at_least_mut::<_Allocator, i32>(
                __split_buffer_size_layout_2::<i32, _Allocator>::__get_allocator(
                    &raw mut this as *mut __split_buffer_size_layout_2<i32, _Allocator>,
                ),
                __cap,
            );
            __split_buffer_size_layout_2::<i32, _Allocator>::__set_data(
                &raw mut this as *mut __split_buffer_size_layout_2<i32, _Allocator>,
                allocation.ptr,
            );
            __cap = allocation.count;
        }
        let begin = __split_buffer_size_layout_2::<i32, _Allocator>::__front_cap(
            &raw mut this as *mut __split_buffer_size_layout_2<i32, _Allocator>,
        )
        .add(__start);
        __split_buffer_size_layout_2::<i32, _Allocator>::__set_valid_range(
            &raw mut this as *mut __split_buffer_size_layout_2<i32, _Allocator>,
            begin,
            begin,
        );
        __split_buffer_size_layout_2::<i32, _Allocator>::__set_capacity(
            &raw mut this as *mut __split_buffer_size_layout_2<i32, _Allocator>,
            __cap,
        );
        this
    }
}

impl<_Tp: Copy> crate::lib::vector::New<_Tp> for __split_buffer<_Tp> {
    #[inline(always)]
    unsafe fn new(__cap: usize, __start: usize, __a: allocator<_Tp>) -> Self {
        __split_buffer::<_Tp>::new(__cap, __start, __a)
    }
}

rt::forward!(SplitBufferUsize as crate::lib::vector::New<usize>: new(__cap: usize, __start: usize, __a: allocator<usize>) -> Self = Self::new_2);

#[cfg(feature = "v8")]
impl<_Tp: Copy> EmplaceBack<_Tp, *const _Tp> for __split_buffer<_Tp>
where
    SplitBufferConstructTransaction<_Tp, allocator<_Tp>, Self>: rt::Destroy,
    Self: rt::Destroy,
{
    #[inline(always)]
    unsafe fn emplace_back(this: *mut Self, __args: *const _Tp) { __split_buffer::<_Tp>::emplace_back_2(this, __args) }
}

#[cfg(feature = "redline")]
rt::forward!(SplitBufferUsize as EmplaceBack<usize, *const usize>: emplace_back(this: *mut Self, __args: *const usize) = Self::emplace_back);

#[cfg(feature = "libv8.so")]
#[path = "../embed/lib/split_buffer.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
