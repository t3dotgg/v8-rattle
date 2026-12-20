//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__memory/align.h, third_party/libc++/src/include/__memory/allocate_at_least.h, third_party/libc++/src/include/__memory/allocation_guard.h, third_party/libc++/src/include/__memory/allocator.h, third_party/libc++/src/include/__memory/allocator_destructor.h, third_party/libc++/src/include/__memory/allocator_traits.h, third_party/libc++/src/include/__memory/array_cookie.h, third_party/libc++/src/include/__memory/assume_aligned.h, third_party/libc++/src/include/__memory/construct_at.h, third_party/libc++/src/include/__memory/destroy.h, third_party/libc++/src/include/__memory/destruct_n.h, third_party/libc++/src/include/__memory/is_sufficiently_aligned.h, third_party/libc++/src/include/__memory/pointer_traits.h, third_party/libc++/src/include/__memory/shared_count.h, third_party/libc++/src/include/__memory/shared_ptr.h, third_party/libc++/src/include/__memory/temp_value.h, third_party/libc++/src/include/__memory/uninitialized_algorithms.h, third_party/libc++/src/include/__memory/unique_ptr.h, third_party/libc++/src/include/__memory/unique_temporary_buffer.h, third_party/libc++/src/include/__memory/valid_range.h
// What libv8.so has in another form than lib/memory.rs, or alone.

use super::*;
use crate::include::v8_platform::{
    ConvertableToTraceFormat, ConvertableToTraceFormatVtable, IdleTaskVtable, JobHandle, JobHandleVtable,
    JobTaskVtable, PageAllocator, PageAllocatorSharedMemoryVtable, PageAllocatorVtable, ScopedBlockingCall,
    ScopedBlockingCallVtable, ScopedBoostablePriority, ScopedBoostablePriorityVtable, TaskVtable, TracingController,
    VirtualAddressSpaceVtable,
};
use crate::lib::absl::types::source_location::SourceLocation;
use crate::lib::algorithm::{__rewrap_iter_2, __unwrap_iter_fn, __unwrap_range_fn, copy_fn};
use crate::lib::functional::function_30;
use crate::lib::iterator::WrapIterFnPtr;
use crate::lib::new::{__libcpp_allocate_fn, __libcpp_deallocate_fn};
use crate::lib::third_party::icu::source::common::unicode::unistr::UnicodeString;
use crate::lib::tuple::{TupleFlagPtr, tuple_1_5};
use crate::lib::utility::{PairFn_3, pair_2};
use crate::src::base::page_allocator;
use crate::src::base::bounded_page_allocator::{BoundedPageAllocator, BoundedPageAllocatorVtable};
use crate::src::base::emulated_virtual_address_subspace::{
    EmulatedVirtualAddressSubspace, EmulatedVirtualAddressSubspaceVtable,
};
use crate::src::base::page_allocator::{SharedMemoryMappingVtable, SharedMemoryVtable};
use crate::src::base::platform::platform::MemoryMappedFile;
use crate::src::base::thread_id::ThreadId;
use crate::src::base::virtual_address_space_page_allocator::VirtualAddressSpacePageAllocatorVtable;
use crate::src::heap::spaces::ObjectIterator;
use crate::test_::unittests::parser::scanner_streams_unittest::ChunkSourceChunk;
use crate::third_party::abseil_cpp::absl::container::internal::container_memory::AlignedType;
use crate::third_party::abseil_cpp::absl::status::internal::status_internal::Payload;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::TestProperty;
#[cfg(feature = "v8")]
use crate::gen_::include::inspector::Debugger::SearchMatchVtable;
#[cfg(feature = "v8")]
use crate::gen_::include::inspector::Schema::DomainVtable;
#[cfg(feature = "v8")]
use crate::gen_::src::inspector::protocol::Console::{ConsoleMessage, DomainDispatcherImpl};
#[cfg(feature = "v8")]
use crate::gen_::src::inspector::protocol::Debugger::WasmDisassemblyChunk;
#[cfg(feature = "v8")]
use crate::gen_::src::inspector::protocol::HeapProfiler::{
    CollectGarbageCallbackImpl, SamplingHeapProfile, TakeHeapSnapshotCallback, TakeHeapSnapshotCallbackImpl,
};
#[cfg(feature = "v8")]
use crate::gen_::src::inspector::protocol::Profiler::Profile;
#[cfg(feature = "v8")]
use crate::gen_::src::inspector::protocol::Protocol::{
    BinaryValue, ContainerState, DictionaryValue, FundamentalValue, ListValue, StringValue,
};
#[cfg(feature = "v8")]
use crate::gen_::src::inspector::protocol::Runtime::{
    AwaitPromiseCallbackImpl, CallFunctionOnCallbackImpl, CustomPreview, DeepSerializedValue, EvaluateCallbackImpl,
    ExceptionDetails, ExecutionContextDescription, ObjectPreview, RunScriptCallbackImpl, SerializationOptions,
    StackTrace, StackTraceId, TerminateExecutionCallback, TerminateExecutionCallbackImpl,
};
#[cfg(feature = "v8")]
use crate::include::v8_source_location;
#[cfg(feature = "v8")]
use crate::include::cppgc::persistent;
#[cfg(feature = "v8")]
use crate::include::cppgc::cross_thread_persistent::GetPersistentRegion;
#[cfg(feature = "v8")]
use crate::include::cppgc::custom_space::CustomSpaceBaseVtable;
#[cfg(feature = "v8")]
use crate::include::cppgc::heap::HeapVtable;
#[cfg(feature = "v8")]
use crate::include::cppgc::visitor::{Visitor, VisitorVtable};
#[cfg(feature = "v8")]
use crate::include::libplatform::v8_tracing;
#[cfg(feature = "v8")]
use crate::include::libplatform::v8_tracing::{TraceBuffer, TraceBufferVtable, TraceWriter, TraceWriterVtable};
#[cfg(feature = "v8")]
use crate::include::v8_array_buffer::{ArrayBufferAllocator, ArrayBufferAllocatorVtable};
#[cfg(feature = "v8")]
use crate::include::v8_callbacks::{GCCallbackFlags, GCType, line_info_t};
#[cfg(feature = "v8")]
use crate::include::v8_cppgc::{CppHeap, CppHeapVtable, CustomSpaceStatisticsReceiver, CustomSpaceStatisticsReceiverVtable};
#[cfg(feature = "v8")]
use crate::include::v8_extension::{Extension, ExtensionVtable};
#[cfg(feature = "v8")]
use crate::include::v8_inspector::{
    StringBufferVtable, V8Inspector, V8InspectorSession, V8InspectorSessionInspectableVtable, V8InspectorSessionVtable,
    V8InspectorVtable, V8StackFrame, V8StackTrace, V8StackTraceVtable,
};
#[cfg(feature = "v8")]
use crate::include::v8_platform::{PlatformVtable, TracingControllerVtable};
#[cfg(feature = "v8")]
use crate::include::v8_profiler::{
    AllocationProfile, AllocationProfileAllocation, AllocationProfileSample, AllocationProfileVtable,
    CpuProfileDeoptFrame, CpuProfileDeoptInfo, DiscardedSamplesDelegate, DiscardedSamplesDelegateVtable,
    EmbedderGraphNodeVtable, HeapStatsUpdate,
};
#[cfg(feature = "v8")]
use crate::include::v8_script::{
    ExternalSourceStream, ExternalSourceStreamBase, ExternalSourceStreamBaseVtable, ExternalSourceStreamVtable,
    FlexibleExternalSourceStream, FlexibleExternalSourceStreamVtable,
};
#[cfg(feature = "v8")]
use crate::include::v8_snapshot::StartupData;
#[cfg(feature = "v8")]
use crate::include::v8_statistics::{MeasureMemoryDelegate, MeasureMemoryDelegateVtable};
#[cfg(feature = "v8")]
use crate::include::v8_unwinder::MemoryRange;
#[cfg(feature = "v8")]
use crate::include::v8_wasm::CompiledWasmModule;
#[cfg(feature = "v8")]
use crate::lib::absl::strings::internal::str_format::arg::FormatArgImpl;
#[cfg(feature = "v8")]
use crate::lib::regex::{__loop, __node, sub_match};
#[cfg(feature = "v8")]
use crate::lib::unordered_map::UnorderedMapMap;
#[cfg(feature = "v8")]
use crate::src::api::api::FastIterateArrayEntry;
#[cfg(feature = "v8")]
use crate::src::baseline::baseline_batch_compiler::{BaselineCompilerTask, JobDispatcher, JobDispatcherVtable};
#[cfg(feature = "v8")]
use crate::src::bigint::bigint;
#[cfg(feature = "v8")]
use crate::src::builtins::builtins_trace::{JsonTraceValue, JsonTraceValueVtable};
#[cfg(feature = "v8")]
use crate::src::codegen::assembler::{AssemblerBuffer, DefaultAssemblerBuffer, ExternalAssemblerBufferImpl, JumpInfo};
#[cfg(feature = "v8")]
use crate::src::codegen::background_merge_task::NewCompiledDataForCachedSfi;
#[cfg(feature = "v8")]
use crate::src::codegen::code_comments::CodeCommentEntry;
#[cfg(feature = "v8")]
use crate::src::codegen::compiler::{OptimizedCompilationJob, SourceStream, SourceStreamVtable};
#[cfg(feature = "v8")]
use crate::src::codegen::optimized_compilation_info::InlinedFunctionHolder;
#[cfg(feature = "v8")]
use crate::src::codegen::register_configuration::RegisterConfiguration;
#[cfg(feature = "v8")]
use crate::src::codegen::source_position::SourcePositionInfo;
#[cfg(feature = "v8")]
use crate::src::compiler::backend::code_generator::CodeGenerator;
#[cfg(feature = "v8")]
use crate::src::compiler::backend::instruction_selector_impl::CaseInfo;
#[cfg(feature = "v8")]
use crate::src::compiler::node::Edge;
#[cfg(feature = "v8")]
use crate::src::compiler::pipeline::{
    PipelineCompilationJob, TurboshaftAssemblerBuiltinCompilationJob, WasmTurboshaftWrapperCompilationJob,
};
#[cfg(feature = "v8")]
use crate::src::compiler::raw_machine_assembler::MakeReschedulableLoopHeader;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::snapshot_table;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::deopt_data::FrameStateDataInstr;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::operations::SwitchOpCase;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::representations::{MemoryRepresentation, RegisterRepresentation};
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::turbolev_graph_builder::GeneratorSplitEdge;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::wasm_shuffle_reducer::{
    DeinterleaveLoadCandidate, DotCandidate, NarrowShuffleCandidate,
};
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::wasm_turboshaft_compiler::TurboshaftCompilationJob;
#[cfg(feature = "v8")]
use crate::src::compiler::wasm_inlining_into_js::WasmIntoJSInlinerImplValue;
#[cfg(feature = "v8")]
use crate::src::compiler_dispatcher::lazy_compile_dispatcher::{
    LazyCompileDispatcherJobTask, LazyCompileDispatcherJobTaskVtable,
};
#[cfg(feature = "v8")]
use crate::src::compiler_dispatcher::optimizing_compile_dispatcher::{
    OptimizingCompileTaskExecutorCompileTask, OptimizingCompileTaskExecutorCompileTaskVtable,
};
#[cfg(feature = "v8")]
use crate::src::copies::third_party::abseil_cpp::absl::container::internal::container_memory::AlignedType4;
#[cfg(feature = "v8")]
use crate::src::debug::debug;
#[cfg(feature = "v8")]
use crate::src::debug::debug::TemporaryObjectsTracker;
#[cfg(feature = "v8")]
use crate::src::debug::debug_coverage::{CoverageFunction, CoverageScript};
#[cfg(feature = "v8")]
use crate::src::debug::debug_evaluate::ContextChainElement;
#[cfg(feature = "v8")]
use crate::src::debug::debug_interface::{PropertyIterator, ScopeIterator, StackTraceIterator, WasmScriptDebugSymbols};
#[cfg(feature = "v8")]
use crate::src::debug::debug_property_iterator::DebugPropertyIterator;
#[cfg(feature = "v8")]
use crate::src::debug::debug_scope_iterator::DebugScopeIterator;
#[cfg(feature = "v8")]
use crate::src::debug::debug_wasm_objects::DebugWasmScopeIterator;
#[cfg(feature = "v8")]
use crate::src::debug::interface_types::{BreakLocation, Location};
#[cfg(feature = "v8")]
use crate::src::deoptimizer::deoptimizer::ValueToMaterialize;
#[cfg(feature = "v8")]
use crate::src::deoptimizer::translated_state::{ObjectPosition, TranslatedFrame, TranslatedFrameIterator, TranslatedValue};
#[cfg(feature = "v8")]
use crate::src::diagnostics::objects_printer::StackTraceDebugDetails;
#[cfg(feature = "v8")]
use crate::src::diagnostics::perf_jit::PerfJitLogger;
#[cfg(feature = "v8")]
use crate::src::execution::frames::FrameSummary;
#[cfg(feature = "v8")]
use crate::src::execution::futex_emulation::{AsyncWaiterTimeoutTask, ResolveAsyncWaiterPromisesTask};
#[cfg(feature = "v8")]
use crate::src::extensions::cputracemark_extension::{CpuTraceMarkExtension, CpuTraceMarkExtensionVtable};
#[cfg(feature = "v8")]
use crate::src::extensions::externalize_string_extension::{ExternalizeStringExtension, ExternalizeStringExtensionVtable};
#[cfg(feature = "v8")]
use crate::src::extensions::gc_extension::{AsyncGC, GCExtension, GCExtensionVtable};
#[cfg(feature = "v8")]
use crate::src::extensions::statistics_extension::{StatisticsExtension, StatisticsExtensionVtable};
#[cfg(feature = "v8")]
use crate::src::extensions::trigger_failure_extension::{TriggerFailureExtension, TriggerFailureExtensionVtable};
#[cfg(feature = "v8")]
use crate::src::handles::global_handles::PendingPhantomCallback;
#[cfg(feature = "v8")]
use crate::src::handles::traced_handles::ParallelWeakHandlesProcessorJobVtable;
#[cfg(feature = "v8")]
use crate::src::heap::memory_measurement;
#[cfg(feature = "v8")]
use crate::src::heap::allocation_observer::AllocationObserverCounter;
#[cfg(feature = "v8")]
use crate::src::heap::array_buffer_sweeper::{SweepingJob, SweepingJobVtable};
#[cfg(feature = "v8")]
use crate::src::heap::code_range::CodeRange;
#[cfg(feature = "v8")]
use crate::src::heap::collection_barrier::BackgroundCollectionInterruptTask;
#[cfg(feature = "v8")]
use crate::src::heap::concurrent_marking::{JobTaskMajor, JobTaskMajorVtable, JobTaskMinor, JobTaskMinorVtable};
#[cfg(feature = "v8")]
use crate::src::heap::cppgc_internal::concurrent_marker::{ConcurrentMarkingTask, ConcurrentMarkingTaskVtable};
#[cfg(feature = "v8")]
use crate::src::heap::cppgc_internal::free_list::FreeListBlock;
#[cfg(feature = "v8")]
use crate::src::heap::cppgc_internal::gc_invoker::{GCInvokerImplGCTask, GCInvokerImplGCTaskVtable};
#[cfg(feature = "v8")]
use crate::src::heap::cppgc_internal::heap_space::{LargePageSpace, NormalPageSpace};
#[cfg(feature = "v8")]
use crate::src::heap::cppgc_internal::marker::{
    IncrementalMarkingTask, IncrementalMarkingTaskVtable, Marker, MarkerBase, WeakCallbackJobTask,
    WeakCallbackJobTaskVtable,
};
#[cfg(feature = "v8")]
use crate::src::heap::cppgc_internal::marking_state::MarkingStateBase;
#[cfg(feature = "v8")]
use crate::src::heap::cppgc_internal::marking_verifier::{VerificationVisitor, VerificationVisitorVtable};
#[cfg(feature = "v8")]
use crate::src::heap::cppgc_internal::marking_visitor::{ConcurrentMarkingVisitor, ConcurrentMarkingVisitorVtable};
#[cfg(feature = "v8")]
use crate::src::heap::cppgc_internal::metric_recorder::MetricRecorder;
#[cfg(feature = "v8")]
use crate::src::heap::cppgc_internal::prefinalizer_handler::PreFinalizer;
#[cfg(feature = "v8")]
use crate::src::heap::cppgc_internal::sweeper::{
    ConcurrentSweepTask, ConcurrentSweepTaskVtable, FreeHandlerBase, IncrementalSweepTask, IncrementalSweepTaskVtable,
    SweepingOnMutatorThreadObserver, SweptPageState,
};
#[cfg(feature = "v8")]
use crate::src::heap::cppgc_js::cpp_heap;
#[cfg(feature = "v8")]
use crate::src::heap::cppgc_js::cpp_heap::{
    CollectCustomSpaceStatisticsAtLastGCTask, CollectCustomSpaceStatisticsAtLastGCTaskVtable, MetricRecorderAdapter,
    MinorGCHeapGrowing, MoveListenerImpl, SweepingOnMutatorThreadForGlobalHandlesObserver, UnifiedHeapMarker,
};
#[cfg(feature = "v8")]
use crate::src::heap::cppgc_js::unified_heap_marking_verifier::{
    UnifiedHeapVerificationVisitor, UnifiedHeapVerificationVisitorVtable,
};
#[cfg(feature = "v8")]
use crate::src::heap::cppgc_js::unified_heap_marking_visitor::{
    ConcurrentUnifiedHeapMarkingVisitor, ConcurrentUnifiedHeapMarkingVisitorVtable,
};
#[cfg(feature = "v8")]
use crate::src::heap::finalization_registry_cleanup_task::FinalizationRegistryCleanupTask;
#[cfg(feature = "v8")]
use crate::src::heap::gc_callbacks::{
    GCCallbacksCallbackData, GCCallbacksInSafepointCallbackData, GCCallbacksInSafepointGCType,
};
#[cfg(feature = "v8")]
use crate::src::heap::heap::{
    ActivateMemoryReducerTask, AllocationTrackerForDebugging, HeapObjectsFilter, MemoryPressureInterruptTask,
    StressConcurrentAllocationTask, TaskOnContextDispose, UnreachableObjectsFilter,
};
#[cfg(feature = "v8")]
use crate::src::heap::incremental_marking_job::IncrementalMarkingJobTask;
#[cfg(feature = "v8")]
use crate::src::heap::large_spaces::{
    CodeLargeObjectSpace, NewLargeObjectSpace, OldLargeObjectSpace, SharedLargeObjectSpace,
    SharedTrustedLargeObjectSpace, TrustedLargeObjectSpace,
};
#[cfg(feature = "v8")]
use crate::src::heap::main_allocator::{AllocatorPolicy, PagedSpaceAllocatorPolicy};
#[cfg(feature = "v8")]
use crate::src::heap::mark_compact::{
    MainMarkingVisitor, PageEvacuationJob, PageEvacuationJobVtable, ParallelClearingJob, ParallelClearingJobVtable,
    PointersUpdatingJob, PointersUpdatingJobVtable, RememberedSetUpdatingItem,
};
#[cfg(feature = "v8")]
use crate::src::heap::marking_worklist::ContextWorklistPair;
#[cfg(feature = "v8")]
use crate::src::heap::memory_balancer::HeartbeatTask;
#[cfg(feature = "v8")]
use crate::src::heap::memory_pool::{PooledPage, PooledVirtualMemory, ReleasePooledChunksTask};
#[cfg(feature = "v8")]
use crate::src::heap::memory_reducer::{
    LimitBasedMemoryReducer, LimitBasedMemoryReducerTimerTask, MemoryReducer, MemoryReducerBase, MemoryReducerTimerTask,
};
#[cfg(feature = "v8")]
use crate::src::heap::minor_gc_job::MinorGCJobTask;
#[cfg(feature = "v8")]
use crate::src::heap::minor_mark_sweep::MarkingItem;
#[cfg(feature = "v8")]
use crate::src::heap::new_spaces::{PagedNewSpace, SemiSpaceNewSpace};
#[cfg(feature = "v8")]
use crate::src::heap::object_stats::ObjectStatsObjectData;
#[cfg(feature = "v8")]
use crate::src::heap::paged_spaces::{CodeSpace, OldSpace, SharedSpace, SharedTrustedSpace, StickySpace, TrustedSpace};
#[cfg(feature = "v8")]
use crate::src::heap::read_only_spaces::{ExternalPointerRegistryEntry, SharedReadOnlySpace, TrustedPointerRegistryEntry};
#[cfg(feature = "v8")]
use crate::src::heap::safepoint::{GlobalSafepointInterruptTask, PerClientSafepointData};
#[cfg(feature = "v8")]
use crate::src::heap::scavenger::{
    PinnedObjectEntry, QuarantinedPageSweeperJobTask, QuarantinedPageSweeperJobTaskVtable, ScavengerJobTask,
    ScavengerJobTaskVtable,
};
#[cfg(feature = "v8")]
use crate::src::heap::slot_set::{TypedSlot, TypedSlots};
#[cfg(feature = "v8")]
use crate::src::heap::spaces::Space;
#[cfg(feature = "v8")]
use crate::src::heap::sweeper::{
    ConcurrentMajorSweeper, ConcurrentMinorSweeper, MajorSweeperJob, MajorSweeperJobVtable, MinorSweeperJob,
    MinorSweeperJobVtable,
};
#[cfg(feature = "v8")]
use crate::src::heap::traced_handles_marking_visitor::ConservativeTracedHandlesMarkingVisitor;
#[cfg(feature = "v8")]
use crate::src::inspector::inspected_context::ContextCollectedCallbacks;
#[cfg(feature = "v8")]
use crate::src::inspector::string_util::{
    EmptyStringBuffer, EmptyStringBufferVtable, StringBuffer16, StringBuffer16Vtable, StringBuffer8,
    StringBuffer8Vtable,
};
#[cfg(feature = "v8")]
use crate::src::inspector::v8_console_agent_impl::V8ConsoleAgentImpl;
#[cfg(feature = "v8")]
use crate::src::inspector::v8_debugger::V8Debugger;
#[cfg(feature = "v8")]
use crate::src::inspector::v8_debugger_agent_impl::V8DebuggerAgentImpl;
#[cfg(feature = "v8")]
use crate::src::inspector::v8_heap_profiler_agent_impl::{
    HeapSnapshotProgress, HeapSnapshotProgressVtable, HeapSnapshotTask, HeapSnapshotTaskVtable, InspectableHeapObject,
    InspectableHeapObjectVtable, V8HeapProfilerAgentImpl, V8HeapProfilerAgentImplGCTask,
    V8HeapProfilerAgentImplGCTaskVtable,
};
#[cfg(feature = "v8")]
use crate::src::inspector::v8_inspector_impl::{EvaluateScopeTerminateTask, EvaluateScopeTerminateTaskVtable};
#[cfg(feature = "v8")]
use crate::src::inspector::v8_inspector_session_impl::V8InspectorSessionImplVtable;
#[cfg(feature = "v8")]
use crate::src::inspector::v8_profiler_agent_impl::{ProfileDescriptor, V8ProfilerAgentImpl};
#[cfg(feature = "v8")]
use crate::src::inspector::v8_runtime_agent_impl::V8RuntimeAgentImpl;
#[cfg(feature = "v8")]
use crate::src::inspector::v8_schema_agent_impl::V8SchemaAgentImpl;
#[cfg(feature = "v8")]
use crate::src::inspector::v8_stack_trace_impl::V8StackTraceImplVtable;
#[cfg(feature = "v8")]
use crate::src::inspector::value_mirror::{
    BigIntMirror, EntryMirror, FunctionMirror, InternalPropertyMirror, LocationMirror, NumberMirror,
    PrimitiveValueMirror, PrivatePropertyMirror, PropertyMirror, SymbolMirror, ValueMirror,
};
#[cfg(feature = "v8")]
use crate::src::interpreter::interpreter::InterpreterCompilationJob;
#[cfg(feature = "v8")]
use crate::src::json::json_parser::JsonProperty;
#[cfg(feature = "v8")]
use crate::src::json::json_stringifier::ContinuationRecord;
#[cfg(feature = "v8")]
use crate::src::libplatform::default_foreground_task_runner::{DefaultForegroundTaskRunnerVtable, DelayedEntry};
#[cfg(feature = "v8")]
use crate::src::libplatform::default_job::{
    DefaultJobHandle, DefaultJobHandleVtable, DefaultJobWorker, DefaultJobWorkerVtable,
};
#[cfg(feature = "v8")]
use crate::src::libplatform::default_worker_threads_task_runner::DefaultWorkerThreadsTaskRunnerVtable;
#[cfg(feature = "v8")]
use crate::src::libsampler::sampler::Sampler;
#[cfg(feature = "v8")]
use crate::src::logging::log::{JitLogger, LowLevelLogger, PerfBasicLogger, Profiler, SamplingThread, Ticker};
#[cfg(feature = "v8")]
use crate::src::logging::metrics::{RecorderTask, RecorderTaskVtable};
#[cfg(feature = "v8")]
use crate::src::maglev::hamt::IteratorStackEntry;
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_code_generator::ExceptionHandlerTrampolineBuilderMove;
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_concurrent_dispatcher::{
    MaglevCompilationJob, MaglevConcurrentDispatcherJobTask, MaglevConcurrentDispatcherJobTaskVtable,
};
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_phi_representation_selector::UntaggingKind;
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_pre_regalloc_codegen_processors::LoopUsedNodes;
#[cfg(feature = "v8")]
use crate::src::objects::intl_objects::NumberFormatSpan;
#[cfg(feature = "v8")]
use crate::src::objects::js_date_time_format::{PatternData, PatternItem, PatternMap};
#[cfg(feature = "v8")]
use crate::src::objects::js_plural_rules_internal::ICU4CPluralRulesBackend;
#[cfg(feature = "v8")]
use crate::src::objects::property_descriptor::PropertyDescriptor;
#[cfg(feature = "v8")]
use crate::src::objects::shared_function_info::IsCompiledScope;
#[cfg(feature = "v8")]
use crate::src::objects::slots::ExternalPointerSlot;
#[cfg(feature = "v8")]
use crate::src::objects::swiss_name_dictionary::RehashEntry;
#[cfg(feature = "v8")]
use crate::src::parsing::func_name_inferrer::FuncNameInferrerName;
#[cfg(feature = "v8")]
use crate::src::parsing::parser_base::DeclarationParsingResultDeclaration;
#[cfg(feature = "v8")]
use crate::src::parsing::preparse_data::ConsumedPreparseData;
#[cfg(feature = "v8")]
use crate::src::parsing::preparse_data_impl::{OnHeapConsumedPreparseData, ZoneConsumedPreparseData};
#[cfg(feature = "v8")]
use crate::src::parsing::scanner::Utf16CharacterStream;
#[cfg(feature = "v8")]
use crate::src::profiler::cpu_profiler::{ProfilerCodeObserver, ProfilerEventsProcessor};
#[cfg(feature = "v8")]
use crate::src::profiler::heap_profiler::{HeapProfiler, HeapProfilerNativeMoveListener};
#[cfg(feature = "v8")]
use crate::src::profiler::heap_snapshot_generator::{
    EmbedderGraphImplEdge, HeapEntriesAllocator, SourceScopeInfo, SourceScopeUse, TimeInterval,
};
#[cfg(feature = "v8")]
use crate::src::profiler::profile_generator::{
    CpuProfileMaxSamplesCallbackTask, CpuProfileMaxSamplesCallbackTaskVtable, Position, SourcePositionTuple,
};
#[cfg(feature = "v8")]
use crate::src::profiler::profiler_listener::ProfilerListener;
#[cfg(feature = "v8")]
use crate::src::profiler::tracing_cpu_profiler::{
    RunInterruptsTask, RunInterruptsTaskVtable, TracingCpuProfilerImpl, TracingCpuProfilerImplVtable,
};
#[cfg(feature = "v8")]
use crate::src::regexp::regexp_bytecode_peephole::{BytecodeArgument, BytecodeArgumentCheck, BytecodeArgumentMapping};
#[cfg(feature = "v8")]
use crate::src::regexp::regexp_macro_assembler::RegExpMacroAssembler;
#[cfg(feature = "v8")]
use crate::src::runtime::runtime_object::PrivateMember;
#[cfg(feature = "v8")]
use crate::src::runtime::runtime_regexp::ReplacementPart;
#[cfg(feature = "v8")]
use crate::src::sandbox::external_pointer_table::SegmentsIteratorStream;
#[cfg(feature = "v8")]
use crate::src::snapshot::serializer::{BackrefLocation, CodeAddressMap};
#[cfg(feature = "v8")]
use crate::src::snapshot::sort_builtins::BuiltinDensitySlot;
#[cfg(feature = "v8")]
use crate::src::tasks::cancelable_task::{CancelableIdleTask, CancelableTask};
#[cfg(feature = "v8")]
use crate::src::tasks::task_utils::{CancelableFuncTask, CancelableIdleFuncTask};
#[cfg(feature = "v8")]
use crate::src::tracing::traced_value::{TracedValue, TracedValueVtable};
#[cfg(feature = "v8")]
use crate::src::utils::allocation::VirtualMemory;
#[cfg(feature = "v8")]
use crate::src::utils::identity_map::CanonicalHandlesMap;
#[cfg(feature = "v8")]
use crate::src::wasm::{turboshaft_graph_interface, wasm_debug};
#[cfg(feature = "v8")]
use crate::src::wasm::baseline::liftoff_assembler::LiftoffStackSlotsSlot;
#[cfg(feature = "v8")]
use crate::src::wasm::baseline::liftoff_register::LiftoffRegister;
#[cfg(feature = "v8")]
use crate::src::wasm::baseline::liftoff_varstate::LiftoffVarState;
#[cfg(feature = "v8")]
use crate::src::wasm::constant_expression_interface::ConstantExpressionInterfaceValue;
#[cfg(feature = "v8")]
use crate::src::wasm::function_body_decoder_impl::DecodedLocalEntry;
#[cfg(feature = "v8")]
use crate::src::wasm::function_compiler::WasmCompilationResult;
#[cfg(feature = "v8")]
use crate::src::wasm::fuzzing::random_module_generation::ExportData;
#[cfg(feature = "v8")]
use crate::src::wasm::module_compiler::{
    AsyncCompileJobCompileTask, AsyncStreamingProcessor, BackgroundCompileJob, BackgroundCompileJobVtable,
    CompilationStateCallback, CompileStep, TriggerCodeCachingAfterTimeoutTask,
    TriggerCodeCachingAfterTimeoutTaskVtable, ValidateFunctionsStreamingJob, ValidateFunctionsStreamingJobVtable,
};
#[cfg(feature = "v8")]
use crate::src::wasm::module_decoder::{CustomSectionOffset, ValidateFunctionsTask, ValidateFunctionsTaskVtable};
#[cfg(feature = "v8")]
use crate::src::wasm::module_decoder_impl::ModuleDecoderImpl;
#[cfg(feature = "v8")]
use crate::src::wasm::module_instantiate::{WriteOutPGOTask, WriteOutPGOTaskVtable};
#[cfg(feature = "v8")]
use crate::src::wasm::streaming_decoder::{
    CallMoreFunctionsCanBeSerializedCallback, DecodeFunctionBody, DecodeFunctionLength, DecodeNumberOfFunctions,
    DecodeSectionID, DecodeSectionLength, DecodeSectionPayload, DecodingState, StreamingProcessor,
};
#[cfg(feature = "v8")]
use crate::src::wasm::string_builder_multiline::{LabelInfo, MultiLineStringBuilderLine};
#[cfg(feature = "v8")]
use crate::src::wasm::wasm_code_manager::CodeSpaceData;
#[cfg(feature = "v8")]
use crate::src::wasm::wasm_debug::CachedDebuggingCode;
#[cfg(feature = "v8")]
use crate::src::wasm::wasm_disassembler_impl::{OffsetsProvider, OffsetsProviderRecGroup};
#[cfg(feature = "v8")]
use crate::src::wasm::wasm_engine::{
    ClearWeakScriptHandleTask, InstantiationResultResolver, LogOutstandingCodesForIsolateScriptData,
};
#[cfg(feature = "v8")]
use crate::src::wasm::wasm_init_expr::WasmInitExpr;
#[cfg(feature = "v8")]
use crate::src::wasm::wasm_js::InstantiateBytesResultResolver;
#[cfg(feature = "v8")]
use crate::src::wasm::wasm_module::{CallTarget, WasmExport, WasmGlobal, WasmImport, WasmStringRefLiteral};
#[cfg(feature = "v8")]
use crate::src::wasm::wasm_serialization::{DeserializeCodeTask, DeserializeCodeTaskVtable};
#[cfg(feature = "v8")]
use crate::src::wasm::wasm_tracing::{GlobalTraceEntry, MemoryTraceEntry};
#[cfg(feature = "v8")]
use crate::third_party::inspector_protocol::crdtp::dispatch::{DomainDispatcher, Notification, ProtocolError, Response};
#[cfg(feature = "v8")]
use crate::third_party::inspector_protocol::crdtp::parser_handler::ParserHandler;
#[cfg(feature = "v8")]
use crate::third_party::inspector_protocol::crdtp::protocol_core::{
    DeferredMessage, IncomingDeferredMessage, OutgoingDeferredMessage,
};
#[cfg(feature = "v8")]
use crate::third_party::inspector_protocol::crdtp::serializable::{PreSerialized, Serializable};

pub type AllocationResultFn = __allocation_result<
    *mut PairFn_3<Option<unsafe extern "C" fn(*mut Isolate, *mut EmbedderGraph, *mut rt::c_void)>, *mut rt::c_void>,
>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AllocationResultFnPtr {
    pub ptr: *mut Option<unsafe extern "C" fn(*mut Isolate)>,
    pub count: usize,
}

impl AllocationResultFnPtr {
    #[inline]
    pub unsafe fn new(__ptr: *mut Option<unsafe extern "C" fn(*mut Isolate)>, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl<T: Copy> NewWithPtr<T> for __allocation_result<*mut T> {
    #[inline(always)]
    unsafe fn new(__ptr: *mut T, __count: usize) -> Self { __allocation_result::<*mut T>::new(__ptr, __count) }
}

rt::forward!(AllocationResultFnPtr as NewWithPtr<Option<unsafe extern "C" fn(*mut Isolate)>>: new(__ptr: *mut Option<unsafe extern "C" fn(*mut Isolate)>, __count: usize) -> Self = Self::new);

pub trait NewWithPtr<T>: Sized {
    unsafe fn new(__ptr: *mut T, __count: usize) -> Self;
}

#[inline]
pub unsafe fn __allocate_at_least_mut<_Alloc: Copy, T: Copy, U: Copy>(__alloc: *mut _Alloc, __n: usize) -> T
where
    T: NewWithPtr<U>,
    _Alloc: Allocate<U>,
{
    <T as NewWithPtr<U>>::new(<_Alloc as Allocate<U>>::allocate(__alloc, __n), __n)
}

impl<T: Copy> __allocation_guard<allocator<T>, T> {
    #[inline]
    pub unsafe fn construct_allocator(this: *mut Self, __alloc: allocator<T>, __n: usize)
    where
        allocator<T>: Allocate<T>,
    {
        (*this).__n = __n;
        (*this).__ptr = allocator_traits::<allocator<T>>::allocate::<T>(&raw mut (*this).__alloc, (*this).__n);
    }
}

pub type AllocatorFnPair = allocator<
    PairFn_3<Option<unsafe extern "C" fn(*mut Isolate, *mut EmbedderGraph, *mut rt::c_void)>, *mut rt::c_void>,
>;

pub type AllocatorFnOnceAction_2 =
    allocator<OnceAction<function_2<__policy_func<unsafe fn(*const __policy_storage) -> usize>>>>;

impl allocator<Option<unsafe extern "C" fn(*mut Isolate)>> {
    #[inline]
    pub unsafe fn allocate_fn(this: *mut Self, __n: usize) -> *mut Option<unsafe extern "C" fn(*mut Isolate)> {
        if __n > allocator_traits::<allocator<Option<unsafe extern "C" fn(*mut Isolate)>>>::max_size_fn(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_fn(__n, align_of::<Option<unsafe extern "C" fn(*mut Isolate)>>())
    }

    #[inline]
    pub unsafe fn deallocate_fn(this: *mut Self, __p: *mut Option<unsafe extern "C" fn(*mut Isolate)>, __n: usize) {
        __libcpp_deallocate_fn(__p, __n, align_of::<Option<unsafe extern "C" fn(*mut Isolate)>>());
    }
}

rt::forward!(allocator<ChunkSourceChunk> as Allocate<ChunkSourceChunk>: allocate(this: *mut Self, __n: usize) -> *mut ChunkSourceChunk = Self::allocate);

impl<T: Copy> Allocate<DecodedLocalEntry<T>> for allocator<DecodedLocalEntry<T>> {
    #[inline(always)]
    unsafe fn allocate(this: *mut Self, __n: usize) -> *mut DecodedLocalEntry<T> {
        allocator::<DecodedLocalEntry<T>>::allocate(this, __n)
    }
}

rt::forward!(allocator<FastIterateArrayEntry> as Allocate<FastIterateArrayEntry>: allocate(this: *mut Self, __n: usize) -> *mut FastIterateArrayEntry = Self::allocate);

impl<T: Copy> Allocate<RehashEntry<T>> for allocator<RehashEntry<T>> {
    #[inline(always)]
    unsafe fn allocate(this: *mut Self, __n: usize) -> *mut RehashEntry<T> {
        allocator::<RehashEntry<T>>::allocate(this, __n)
    }
}

rt::forward!(allocator<MakeReschedulableLoopHeader> as Allocate<MakeReschedulableLoopHeader>: allocate(this: *mut Self, __n: usize) -> *mut MakeReschedulableLoopHeader = Self::allocate);

rt::forward!(allocator<LogOutstandingCodesForIsolateScriptData> as Allocate<LogOutstandingCodesForIsolateScriptData>: allocate(this: *mut Self, __n: usize) -> *mut LogOutstandingCodesForIsolateScriptData = Self::allocate);

impl<T: Copy> Allocate<*mut T> for allocator<*mut T> {
    #[inline(always)]
    unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut T { allocator::<*mut T>::allocate(this, __n) }
}

rt::forward!(allocator<FormatterState> as Allocate<FormatterState>: allocate(this: *mut Self, __n: usize) -> *mut FormatterState = Self::allocate);

rt::forward!(allocator<StackTraceDebugDetails> as Allocate<StackTraceDebugDetails>: allocate(this: *mut Self, __n: usize) -> *mut StackTraceDebugDetails = Self::allocate);

rt::forward!(allocator<SourceLocation> as Allocate<SourceLocation>: allocate(this: *mut Self, __n: usize) -> *mut SourceLocation = Self::allocate);

impl<const N: usize, T: Copy> Allocate<AlignedType<N, T>> for allocator<AlignedType<N, T>> {
    #[inline(always)]
    unsafe fn allocate(this: *mut Self, __n: usize) -> *mut AlignedType<N, T> {
        allocator::<AlignedType<N, T>>::allocate(this, __n)
    }
}

rt::forward!(allocator<AlignedType4> as Allocate<AlignedType4>: allocate(this: *mut Self, __n: usize) -> *mut AlignedType4 = Self::allocate);

rt::forward!(allocator<Payload> as Allocate<Payload>: allocate(this: *mut Self, __n: usize) -> *mut Payload = Self::allocate);

rt::forward!(allocator<FormatArgImpl> as Allocate<FormatArgImpl>: allocate(this: *mut Self, __n: usize) -> *mut FormatArgImpl = Self::allocate);

rt::forward!(allocator<bool> as Allocate<bool>: allocate(this: *mut Self, __n: usize) -> *mut bool = Self::allocate);

impl Allocate<u16> for allocator<u16> {
    #[inline(always)]
    unsafe fn allocate(this: *mut Self, __n: usize) -> *mut u16 { allocator::<u16>::allocate(this, __n) }
}

impl Allocate<i8> for allocator<i8> {
    #[inline(always)]
    unsafe fn allocate(this: *mut Self, __n: usize) -> *mut i8 { allocator::<i8>::allocate(this, __n) }
}

impl<T: Copy> Allocate<*const T> for allocator<*const T> {
    #[inline(always)]
    unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *const T { allocator::<*const T>::allocate(this, __n) }
}

rt::forward!(allocator<ObjectStatsEntry> as Allocate<ObjectStatsEntry>: allocate(this: *mut Self, __n: usize) -> *mut ObjectStatsEntry = Self::allocate);

rt::forward!(allocator<PageStatistics> as Allocate<PageStatistics>: allocate(this: *mut Self, __n: usize) -> *mut PageStatistics = Self::allocate);

rt::forward!(allocator<SpaceStatistics> as Allocate<SpaceStatistics>: allocate(this: *mut Self, __n: usize) -> *mut SpaceStatistics = Self::allocate);

rt::forward!(allocator<SweptPageState> as Allocate<SweptPageState>: allocate(this: *mut Self, __n: usize) -> *mut SweptPageState = Self::allocate);

rt::forward!(allocator<SweepingState> as Allocate<SweepingState>: allocate(this: *mut Self, __n: usize) -> *mut SweepingState = Self::allocate);

impl<T: Copy, U: Copy> Allocate<BasicPersistent<T, U>> for allocator<BasicPersistent<T, U>> {
    #[inline(always)]
    unsafe fn allocate(this: *mut Self, __n: usize) -> *mut BasicPersistent<T, U> {
        allocator::<BasicPersistent<T, U>>::allocate(this, __n)
    }
}

rt::forward!(allocator<FreeListBlock> as Allocate<FreeListBlock>: allocate(this: *mut Self, __n: usize) -> *mut FreeListBlock = Self::allocate);

rt::forward!(allocator<PreFinalizer> as Allocate<PreFinalizer>: allocate(this: *mut Self, __n: usize) -> *mut PreFinalizer = Self::allocate);

rt::forward!(allocator<f64> as Allocate<f64>: allocate(this: *mut Self, __n: usize) -> *mut f64 = Self::allocate);

rt::forward!(allocator<f32> as Allocate<f32>: allocate(this: *mut Self, __n: usize) -> *mut f32 = Self::allocate);

impl Allocate<usize> for allocator<usize> {
    #[inline(always)]
    unsafe fn allocate(this: *mut Self, __n: usize) -> *mut usize { allocator::<usize>::allocate(this, __n) }
}

rt::forward!(allocator<WorklistLocal<TaggedHeapObject, 64>> as Allocate<WorklistLocal<TaggedHeapObject, 64>>: allocate(this: *mut Self, __n: usize) -> *mut WorklistLocal<TaggedHeapObject, 64> = Self::allocate);

rt::forward!(allocator<Locale> as Allocate<Locale>: allocate(this: *mut Self, __n: usize) -> *mut Locale = Self::allocate);

rt::forward!(allocator<MeasureUnit> as Allocate<MeasureUnit>: allocate(this: *mut Self, __n: usize) -> *mut MeasureUnit = Self::allocate);

rt::forward!(allocator<UnicodeString> as Allocate<UnicodeString>: allocate(this: *mut Self, __n: usize) -> *mut UnicodeString = Self::allocate);

impl Allocate<i32> for allocator<i32> {
    #[inline(always)]
    unsafe fn allocate(this: *mut Self, __n: usize) -> *mut i32 { allocator::<i32>::allocate(this, __n) }
}

rt::forward!(allocator<isize> as Allocate<isize>: allocate(this: *mut Self, __n: usize) -> *mut isize = Self::allocate);

impl Allocate<u8> for allocator<u8> {
    #[inline(always)]
    unsafe fn allocate(this: *mut Self, __n: usize) -> *mut u8 { allocator::<u8>::allocate(this, __n) }
}

rt::forward!(allocator<i16> as Allocate<i16>: allocate(this: *mut Self, __n: usize) -> *mut i16 = Self::allocate);

impl<T: Copy> Allocate<__forward_list_node<T>> for allocator<__forward_list_node<T>> {
    #[inline(always)]
    unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __forward_list_node<T> {
        allocator::<__forward_list_node<T>>::allocate(this, __n)
    }
}

impl<T: Copy, U: Copy> Allocate<__hash_node<T, U>> for allocator<__hash_node<T, U>> {
    #[inline(always)]
    unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __hash_node<T, U> {
        allocator::<__hash_node<T, U>>::allocate(this, __n)
    }
}

impl<T: Copy> Allocate<__list_node<T>> for allocator<__list_node<T>> {
    #[inline(always)]
    unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __list_node<T> {
        allocator::<__list_node<T>>::allocate(this, __n)
    }
}

impl<T: Copy>
    Allocate<
        __map_const_iterator<
            __tree_const_iterator<
                __value_type<crate::lib::string::string, T>,
                *mut __tree_node<__value_type<crate::lib::string::string, T>, pair<crate::lib::string::string, T>>,
            >,
        >,
    >
    for allocator<
        __map_const_iterator<
            __tree_const_iterator<
                __value_type<crate::lib::string::string, T>,
                *mut __tree_node<__value_type<crate::lib::string::string, T>, pair<crate::lib::string::string, T>>,
            >,
        >,
    >
{
    #[inline(always)]
    unsafe fn allocate(
        this: *mut Self,
        __n: usize,
    ) -> *mut __map_const_iterator<
        __tree_const_iterator<
            __value_type<crate::lib::string::string, T>,
            *mut __tree_node<__value_type<crate::lib::string::string, T>, pair<crate::lib::string::string, T>>,
        >,
    > {
        allocator::<
            __map_const_iterator<
                __tree_const_iterator<
                    __value_type<crate::lib::string::string, T>,
                    *mut __tree_node<__value_type<crate::lib::string::string, T>, pair<crate::lib::string::string, T>>,
                >,
            >,
        >::allocate(this, __n)
    }
}

impl<T: Copy> Allocate<__shared_ptr_emplace<T>> for allocator<__shared_ptr_emplace<T>> {
    #[inline(always)]
    unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __shared_ptr_emplace<T> {
        allocator::<__shared_ptr_emplace<T>>::allocate(this, __n)
    }
}

rt::forward!(allocator<__state> as Allocate<__state>: allocate(this: *mut Self, __n: usize) -> *mut __state = Self::allocate);

impl<T: Copy, U: Copy> Allocate<__tree_node_2<T, U>> for allocator<__tree_node_2<T, U>> {
    #[inline(always)]
    unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __tree_node_2<T, U> {
        allocator::<__tree_node_2<T, U>>::allocate(this, __n)
    }
}

impl<T: Copy, U: Copy> Allocate<__tree_node<T, U>> for allocator<__tree_node<T, U>> {
    #[inline(always)]
    unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __tree_node<T, U> {
        allocator::<__tree_node<T, U>>::allocate(this, __n)
    }
}

impl<T: Copy, const N: usize> Allocate<array<T, N>> for allocator<array<T, N>> {
    #[inline(always)]
    unsafe fn allocate(this: *mut Self, __n: usize) -> *mut array<T, N> {
        allocator::<array<T, N>>::allocate(this, __n)
    }
}

impl<T: Copy> Allocate<sub_match<T>> for allocator<sub_match<T>> {
    #[inline(always)]
    unsafe fn allocate(this: *mut Self, __n: usize) -> *mut sub_match<T> {
        allocator::<sub_match<T>>::allocate(this, __n)
    }
}

impl<T: Copy> Allocate<list<T, allocator<T>>> for allocator<list<T, allocator<T>>> {
    #[inline(always)]
    unsafe fn allocate(this: *mut Self, __n: usize) -> *mut list<T, allocator<T>> {
        allocator::<list<T, allocator<T>>>::allocate(this, __n)
    }
}

rt::forward!(allocator<MapI32I32Allocator> as Allocate<MapI32I32Allocator>: allocate(this: *mut Self, __n: usize) -> *mut MapI32I32Allocator = Self::allocate);

rt::forward!(allocator<optional<i32>> as Allocate<optional<i32>>: allocate(this: *mut Self, __n: usize) -> *mut optional<i32> = Self::allocate);

impl<T: Copy, U: Copy> Allocate<pair<T, U>> for allocator<pair<T, U>> {
    #[inline(always)]
    unsafe fn allocate(this: *mut Self, __n: usize) -> *mut pair<T, U> { allocator::<pair<T, U>>::allocate(this, __n) }
}

impl<T: Copy, U: Copy> Allocate<PairFn_3<Option<T>, U>> for allocator<PairFn_3<Option<T>, U>> {
    #[inline(always)]
    unsafe fn allocate(this: *mut Self, __n: usize) -> *mut PairFn_3<Option<T>, U> {
        allocator::<PairFn_3<Option<T>, U>>::allocate(this, __n)
    }
}

impl<T: Copy, U: Copy> Allocate<shared_ptr<T, U>> for allocator<shared_ptr<T, U>> {
    #[inline(always)]
    unsafe fn allocate(this: *mut Self, __n: usize) -> *mut shared_ptr<T, U> {
        allocator::<shared_ptr<T, U>>::allocate(this, __n)
    }
}

rt::forward!(allocator<span<i8, *const i8>> as Allocate<span<i8, *const i8>>: allocate(this: *mut Self, __n: usize) -> *mut span<i8, *const i8> = Self::allocate);

rt::forward!(allocator<crate::lib::string::string> as Allocate<crate::lib::string::string>: allocate(this: *mut Self, __n: usize) -> *mut crate::lib::string::string = Self::allocate);

rt::forward!(allocator<string_view> as Allocate<string_view>: allocate(this: *mut Self, __n: usize) -> *mut string_view = Self::allocate);

rt::forward!(allocator<thread> as Allocate<thread>: allocate(this: *mut Self, __n: usize) -> *mut thread = Self::allocate);

impl<T: Copy, U: Copy, V: Copy> Allocate<tuple<T, U, V>> for allocator<tuple<T, U, V>> {
    #[inline(always)]
    unsafe fn allocate(this: *mut Self, __n: usize) -> *mut tuple<T, U, V> {
        allocator::<tuple<T, U, V>>::allocate(this, __n)
    }
}

impl<T: Copy, U: Copy, V: Copy, W: Copy> Allocate<tuple_4<T, U, V, W>> for allocator<tuple_4<T, U, V, W>> {
    #[inline(always)]
    unsafe fn allocate(this: *mut Self, __n: usize) -> *mut tuple_4<T, U, V, W> {
        allocator::<tuple_4<T, U, V, W>>::allocate(this, __n)
    }
}

rt::forward!(allocator<tuple_13<ElementOfImplCorpusType, u8, bool>> as Allocate<tuple_13<ElementOfImplCorpusType, u8, bool>>: allocate(this: *mut Self, __n: usize) -> *mut tuple_13<ElementOfImplCorpusType, u8, bool> = Self::allocate);

rt::forward!(allocator<tuple_1_4> as Allocate<tuple_1_4>: allocate(this: *mut Self, __n: usize) -> *mut tuple_1_4 = Self::allocate);

rt::forward!(allocator<tuple_1_3> as Allocate<tuple_1_3>: allocate(this: *mut Self, __n: usize) -> *mut tuple_1_3 = Self::allocate);

rt::forward!(allocator<TupleArray<array<i32, 4>>> as Allocate<TupleArray<array<i32, 4>>>: allocate(this: *mut Self, __n: usize) -> *mut TupleArray<array<i32, 4>> = Self::allocate);

impl<T: Copy> Allocate<TupleList<list<T, allocator<T>>>> for allocator<TupleList<list<T, allocator<T>>>> {
    #[inline(always)]
    unsafe fn allocate(this: *mut Self, __n: usize) -> *mut TupleList<list<T, allocator<T>>> {
        allocator::<TupleList<list<T, allocator<T>>>>::allocate(this, __n)
    }
}

impl<T: Copy> Allocate<TupleListList<list<T, allocator<T>>>> for allocator<TupleListList<list<T, allocator<T>>>> {
    #[inline(always)]
    unsafe fn allocate(this: *mut Self, __n: usize) -> *mut TupleListList<list<T, allocator<T>>> {
        allocator::<TupleListList<list<T, allocator<T>>>>::allocate(this, __n)
    }
}

impl<T: Copy> Allocate<TupleTuple<T>> for allocator<TupleTuple<T>> {
    #[inline(always)]
    unsafe fn allocate(this: *mut Self, __n: usize) -> *mut TupleTuple<T> {
        allocator::<TupleTuple<T>>::allocate(this, __n)
    }
}

rt::forward!(allocator<tuple_1_5> as Allocate<tuple_1_5>: allocate(this: *mut Self, __n: usize) -> *mut tuple_1_5 = Self::allocate);

rt::forward!(allocator<TupleFlagPtr> as Allocate<TupleFlagPtr>: allocate(this: *mut Self, __n: usize) -> *mut TupleFlagPtr = Self::allocate);

impl<T: Copy> Allocate<unique_ptr<T, default_delete<T>>> for allocator<unique_ptr<T, default_delete<T>>> {
    #[inline(always)]
    unsafe fn allocate(this: *mut Self, __n: usize) -> *mut unique_ptr<T, default_delete<T>> {
        allocator::<unique_ptr<T, default_delete<T>>>::allocate(this, __n)
    }
}

impl<T: Copy> Allocate<UniquePtrArray_2<[T; 0], *mut T>> for allocator<UniquePtrArray_2<[T; 0], *mut T>> {
    #[inline(always)]
    unsafe fn allocate(this: *mut Self, __n: usize) -> *mut UniquePtrArray_2<[T; 0], *mut T> {
        allocator::<UniquePtrArray_2<[T; 0], *mut T>>::allocate(this, __n)
    }
}

rt::forward!(allocator<UnorderedMapMap> as Allocate<UnorderedMapMap>: allocate(this: *mut Self, __n: usize) -> *mut UnorderedMapMap = Self::allocate);

impl<T: Copy, U: Copy> Allocate<variant_2<T, U>> for allocator<variant_2<T, U>> {
    #[inline(always)]
    unsafe fn allocate(this: *mut Self, __n: usize) -> *mut variant_2<T, U> {
        allocator::<variant_2<T, U>>::allocate(this, __n)
    }
}

impl<T: Copy> Allocate<vector<T, allocator<T>>> for allocator<vector<T, allocator<T>>> {
    #[inline(always)]
    unsafe fn allocate(this: *mut Self, __n: usize) -> *mut vector<T, allocator<T>> {
        allocator::<vector<T, allocator<T>>>::allocate(this, __n)
    }
}

rt::forward!(allocator<weak_ptr<NativeModule>> as Allocate<weak_ptr<NativeModule>>: allocate(this: *mut Self, __n: usize) -> *mut weak_ptr<NativeModule> = Self::allocate);

rt::forward!(allocator<TestProperty> as Allocate<TestProperty>: allocate(this: *mut Self, __n: usize) -> *mut TestProperty = Self::allocate);

impl Allocate<u32> for allocator<u32> {
    #[inline(always)]
    unsafe fn allocate(this: *mut Self, __n: usize) -> *mut u32 { allocator::<u32>::allocate(this, __n) }
}

rt::forward!(allocator<AllocationProfileAllocation> as Allocate<AllocationProfileAllocation>: allocate(this: *mut Self, __n: usize) -> *mut AllocationProfileAllocation = Self::allocate);

rt::forward!(allocator<AllocationProfileNode> as Allocate<AllocationProfileNode>: allocate(this: *mut Self, __n: usize) -> *mut AllocationProfileNode = Self::allocate);

rt::forward!(allocator<AllocationProfileSample> as Allocate<AllocationProfileSample>: allocate(this: *mut Self, __n: usize) -> *mut AllocationProfileSample = Self::allocate);

rt::forward!(allocator<CompiledWasmModule> as Allocate<CompiledWasmModule>: allocate(this: *mut Self, __n: usize) -> *mut CompiledWasmModule = Self::allocate);

rt::forward!(allocator<CpuProfileDeoptFrame> as Allocate<CpuProfileDeoptFrame>: allocate(this: *mut Self, __n: usize) -> *mut CpuProfileDeoptFrame = Self::allocate);

rt::forward!(allocator<CpuProfileDeoptInfo> as Allocate<CpuProfileDeoptInfo>: allocate(this: *mut Self, __n: usize) -> *mut CpuProfileDeoptInfo = Self::allocate);

rt::forward!(allocator<LineTick> as Allocate<LineTick>: allocate(this: *mut Self, __n: usize) -> *mut LineTick = Self::allocate);

impl<T: Copy> Allocate<Global<T>> for allocator<Global<T>> {
    #[inline(always)]
    unsafe fn allocate(this: *mut Self, __n: usize) -> *mut Global<T> { allocator::<Global<T>>::allocate(this, __n) }
}

rt::forward!(allocator<HeapStatsUpdate> as Allocate<HeapStatsUpdate>: allocate(this: *mut Self, __n: usize) -> *mut HeapStatsUpdate = Self::allocate);

rt::forward!(allocator<UseCounterFeature> as Allocate<UseCounterFeature>: allocate(this: *mut Self, __n: usize) -> *mut UseCounterFeature = Self::allocate);

rt::forward!(allocator<line_info_t> as Allocate<line_info_t>: allocate(this: *mut Self, __n: usize) -> *mut line_info_t = Self::allocate);

impl<T: Copy> Allocate<Local<T>> for allocator<Local<T>> {
    #[inline(always)]
    unsafe fn allocate(this: *mut Self, __n: usize) -> *mut Local<T> { allocator::<Local<T>>::allocate(this, __n) }
}

rt::forward!(allocator<MemoryRange> as Allocate<MemoryRange>: allocate(this: *mut Self, __n: usize) -> *mut MemoryRange = Self::allocate);

rt::forward!(allocator<FlexibleExternalSourceStreamChunk> as Allocate<FlexibleExternalSourceStreamChunk>: allocate(this: *mut Self, __n: usize) -> *mut FlexibleExternalSourceStreamChunk = Self::allocate);

rt::forward!(allocator<StartupData> as Allocate<StartupData>: allocate(this: *mut Self, __n: usize) -> *mut StartupData = Self::allocate);

rt::forward!(allocator<AddressRegion> as Allocate<AddressRegion>: allocate(this: *mut Self, __n: usize) -> *mut AddressRegion = Self::allocate);

rt::forward!(allocator<DiscriminatedUnionExternalReferenceKind> as Allocate<DiscriminatedUnionExternalReferenceKind>: allocate(this: *mut Self, __n: usize) -> *mut DiscriminatedUnionExternalReferenceKind = Self::allocate);

rt::forward!(allocator<MemoryRegion> as Allocate<MemoryRegion>: allocate(this: *mut Self, __n: usize) -> *mut MemoryRegion = Self::allocate);

rt::forward!(allocator<SharedLibraryAddress> as Allocate<SharedLibraryAddress>: allocate(this: *mut Self, __n: usize) -> *mut SharedLibraryAddress = Self::allocate);

rt::forward!(allocator<SmallVector<OpIndex, 2>> as Allocate<SmallVector<OpIndex, 2>>: allocate(this: *mut Self, __n: usize) -> *mut SmallVector<OpIndex, 2> = Self::allocate);

impl<T: Copy, U: Copy> Allocate<StrongAlias<T, U>> for allocator<StrongAlias<T, U>> {
    #[inline(always)]
    unsafe fn allocate(this: *mut Self, __n: usize) -> *mut StrongAlias<T, U> {
        allocator::<StrongAlias<T, U>>::allocate(this, __n)
    }
}

rt::forward!(allocator<ThreadId> as Allocate<ThreadId>: allocate(this: *mut Self, __n: usize) -> *mut ThreadId = Self::allocate);

rt::forward!(allocator<UniqueArray<i8>> as Allocate<UniqueArray<i8>>: allocate(this: *mut Self, __n: usize) -> *mut UniqueArray<i8> = Self::allocate);

impl<T: Copy> Allocate<ConstVector<T>> for allocator<ConstVector<T>> {
    #[inline(always)]
    unsafe fn allocate(this: *mut Self, __n: usize) -> *mut ConstVector<T> {
        allocator::<ConstVector<T>>::allocate(this, __n)
    }
}

rt::forward!(allocator<BreakLocation> as Allocate<BreakLocation>: allocate(this: *mut Self, __n: usize) -> *mut BreakLocation = Self::allocate);

rt::forward!(allocator<WasmScriptDebugSymbols> as Allocate<WasmScriptDebugSymbols>: allocate(this: *mut Self, __n: usize) -> *mut WasmScriptDebugSymbols = Self::allocate);

rt::forward!(allocator<Part> as Allocate<Part>: allocate(this: *mut Self, __n: usize) -> *mut Part = Self::allocate);

rt::forward!(allocator<PatternData> as Allocate<PatternData>: allocate(this: *mut Self, __n: usize) -> *mut PatternData = Self::allocate);

rt::forward!(allocator<PatternItem> as Allocate<PatternItem>: allocate(this: *mut Self, __n: usize) -> *mut PatternItem = Self::allocate);

rt::forward!(allocator<PatternMap> as Allocate<PatternMap>: allocate(this: *mut Self, __n: usize) -> *mut PatternMap = Self::allocate);

rt::forward!(allocator<SharedFunctionInfoAndCount> as Allocate<SharedFunctionInfoAndCount>: allocate(this: *mut Self, __n: usize) -> *mut SharedFunctionInfoAndCount = Self::allocate);

rt::forward!(allocator<AllocationObserverCounter> as Allocate<AllocationObserverCounter>: allocate(this: *mut Self, __n: usize) -> *mut AllocationObserverCounter = Self::allocate);

rt::forward!(allocator<NewCompiledDataForCachedSfi> as Allocate<NewCompiledDataForCachedSfi>: allocate(this: *mut Self, __n: usize) -> *mut NewCompiledDataForCachedSfi = Self::allocate);

rt::forward!(allocator<debug::BreakLocation> as Allocate<debug::BreakLocation>: allocate(this: *mut Self, __n: usize) -> *mut debug::BreakLocation = Self::allocate);

rt::forward!(allocator<BuiltinDensitySlot> as Allocate<BuiltinDensitySlot>: allocate(this: *mut Self, __n: usize) -> *mut BuiltinDensitySlot = Self::allocate);

impl<T: Copy> Allocate<ChunkedStreamChunk<T>> for allocator<ChunkedStreamChunk<T>> {
    #[inline(always)]
    unsafe fn allocate(this: *mut Self, __n: usize) -> *mut ChunkedStreamChunk<T> {
        allocator::<ChunkedStreamChunk<T>>::allocate(this, __n)
    }
}

rt::forward!(allocator<CodeCommentEntry> as Allocate<CodeCommentEntry>: allocate(this: *mut Self, __n: usize) -> *mut CodeCommentEntry = Self::allocate);

rt::forward!(allocator<CodeEntryAndPosition> as Allocate<CodeEntryAndPosition>: allocate(this: *mut Self, __n: usize) -> *mut CodeEntryAndPosition = Self::allocate);

rt::forward!(allocator<ReplacementPart> as Allocate<ReplacementPart>: allocate(this: *mut Self, __n: usize) -> *mut ReplacementPart = Self::allocate);

rt::forward!(allocator<ContextWorklistPair> as Allocate<ContextWorklistPair>: allocate(this: *mut Self, __n: usize) -> *mut ContextWorklistPair = Self::allocate);

rt::forward!(allocator<ContinuationRecord> as Allocate<ContinuationRecord>: allocate(this: *mut Self, __n: usize) -> *mut ContinuationRecord = Self::allocate);

rt::forward!(allocator<CoverageBlock> as Allocate<CoverageBlock>: allocate(this: *mut Self, __n: usize) -> *mut CoverageBlock = Self::allocate);

rt::forward!(allocator<CoverageFunction> as Allocate<CoverageFunction>: allocate(this: *mut Self, __n: usize) -> *mut CoverageFunction = Self::allocate);

rt::forward!(allocator<CoverageScript> as Allocate<CoverageScript>: allocate(this: *mut Self, __n: usize) -> *mut CoverageScript = Self::allocate);

rt::forward!(allocator<CpuProfileSampleInfo> as Allocate<CpuProfileSampleInfo>: allocate(this: *mut Self, __n: usize) -> *mut CpuProfileSampleInfo = Self::allocate);

rt::forward!(allocator<ContextChainElement> as Allocate<ContextChainElement>: allocate(this: *mut Self, __n: usize) -> *mut ContextChainElement = Self::allocate);

rt::forward!(allocator<DeferredFinalizationJobData> as Allocate<DeferredFinalizationJobData>: allocate(this: *mut Self, __n: usize) -> *mut DeferredFinalizationJobData = Self::allocate);

rt::forward!(allocator<DeoptimizationLiteral> as Allocate<DeoptimizationLiteral>: allocate(this: *mut Self, __n: usize) -> *mut DeoptimizationLiteral = Self::allocate);

rt::forward!(allocator<ValueToMaterialize> as Allocate<ValueToMaterialize>: allocate(this: *mut Self, __n: usize) -> *mut ValueToMaterialize = Self::allocate);

impl<T: Copy> Allocate<UnresolvedForwardRef<T>> for allocator<UnresolvedForwardRef<T>> {
    #[inline(always)]
    unsafe fn allocate(this: *mut Self, __n: usize) -> *mut UnresolvedForwardRef<T> {
        allocator::<UnresolvedForwardRef<T>>::allocate(this, __n)
    }
}

impl<T: Copy> Allocate<DirectHandleUnchecked<T>> for allocator<DirectHandleUnchecked<T>> {
    #[inline(always)]
    unsafe fn allocate(this: *mut Self, __n: usize) -> *mut DirectHandleUnchecked<T> {
        allocator::<DirectHandleUnchecked<T>>::allocate(this, __n)
    }
}

rt::forward!(allocator<ElementsKind> as Allocate<ElementsKind>: allocate(this: *mut Self, __n: usize) -> *mut ElementsKind = Self::allocate);

rt::forward!(allocator<BuiltinLookupEntry> as Allocate<BuiltinLookupEntry>: allocate(this: *mut Self, __n: usize) -> *mut BuiltinLookupEntry = Self::allocate);

rt::forward!(allocator<LayoutDescription> as Allocate<LayoutDescription>: allocate(this: *mut Self, __n: usize) -> *mut LayoutDescription = Self::allocate);

rt::forward!(allocator<EmbedderGraphImplEdge> as Allocate<EmbedderGraphImplEdge>: allocate(this: *mut Self, __n: usize) -> *mut EmbedderGraphImplEdge = Self::allocate);

rt::forward!(allocator<EntrySourceLocation> as Allocate<EntrySourceLocation>: allocate(this: *mut Self, __n: usize) -> *mut EntrySourceLocation = Self::allocate);

rt::forward!(allocator<ExternalPointerSlot> as Allocate<ExternalPointerSlot>: allocate(this: *mut Self, __n: usize) -> *mut ExternalPointerSlot = Self::allocate);

rt::forward!(allocator<FinalizeUnoptimizedCompilationData> as Allocate<FinalizeUnoptimizedCompilationData>: allocate(this: *mut Self, __n: usize) -> *mut FinalizeUnoptimizedCompilationData = Self::allocate);

rt::forward!(allocator<flags_impl::Flag> as Allocate<flags_impl::Flag>: allocate(this: *mut Self, __n: usize) -> *mut flags_impl::Flag = Self::allocate);

rt::forward!(allocator<FrameSummary> as Allocate<FrameSummary>: allocate(this: *mut Self, __n: usize) -> *mut FrameSummary = Self::allocate);

rt::forward!(allocator<FuncNameInferrerName> as Allocate<FuncNameInferrerName>: allocate(this: *mut Self, __n: usize) -> *mut FuncNameInferrerName = Self::allocate);

rt::forward!(allocator<GCCallbacksCallbackData> as Allocate<GCCallbacksCallbackData>: allocate(this: *mut Self, __n: usize) -> *mut GCCallbacksCallbackData = Self::allocate);

rt::forward!(allocator<GCCallbacksInSafepointCallbackData> as Allocate<GCCallbacksInSafepointCallbackData>: allocate(this: *mut Self, __n: usize) -> *mut GCCallbacksInSafepointCallbackData = Self::allocate);

rt::forward!(allocator<PendingPhantomCallback> as Allocate<PendingPhantomCallback>: allocate(this: *mut Self, __n: usize) -> *mut PendingPhantomCallback = Self::allocate);

impl<T: Copy> Allocate<Handle<T>> for allocator<Handle<T>> {
    #[inline(always)]
    unsafe fn allocate(this: *mut Self, __n: usize) -> *mut Handle<T> { allocator::<Handle<T>>::allocate(this, __n) }
}

rt::forward!(allocator<HeapEntry> as Allocate<HeapEntry>: allocate(this: *mut Self, __n: usize) -> *mut HeapEntry = Self::allocate);

rt::forward!(allocator<HeapGraphEdge> as Allocate<HeapGraphEdge>: allocate(this: *mut Self, __n: usize) -> *mut HeapGraphEdge = Self::allocate);

rt::forward!(allocator<HeapObjectReferenceType> as Allocate<HeapObjectReferenceType>: allocate(this: *mut Self, __n: usize) -> *mut HeapObjectReferenceType = Self::allocate);

rt::forward!(allocator<EntryInfo> as Allocate<EntryInfo>: allocate(this: *mut Self, __n: usize) -> *mut EntryInfo = Self::allocate);

rt::forward!(allocator<TimeInterval> as Allocate<TimeInterval>: allocate(this: *mut Self, __n: usize) -> *mut TimeInterval = Self::allocate);

rt::forward!(allocator<ICInfo> as Allocate<ICInfo>: allocate(this: *mut Self, __n: usize) -> *mut ICInfo = Self::allocate);

rt::forward!(allocator<IsCompiledScope> as Allocate<IsCompiledScope>: allocate(this: *mut Self, __n: usize) -> *mut IsCompiledScope = Self::allocate);

impl<T: Copy> Allocate<JsonContinuation<T>> for allocator<JsonContinuation<T>> {
    #[inline(always)]
    unsafe fn allocate(this: *mut Self, __n: usize) -> *mut JsonContinuation<T> {
        allocator::<JsonContinuation<T>>::allocate(this, __n)
    }
}

rt::forward!(allocator<JsonProperty> as Allocate<JsonProperty>: allocate(this: *mut Self, __n: usize) -> *mut JsonProperty = Self::allocate);

rt::forward!(allocator<JumpInfo> as Allocate<JumpInfo>: allocate(this: *mut Self, __n: usize) -> *mut JumpInfo = Self::allocate);

rt::forward!(allocator<JumpTableInfoEntry> as Allocate<JumpTableInfoEntry>: allocate(this: *mut Self, __n: usize) -> *mut JumpTableInfoEntry = Self::allocate);

impl<T: Copy> Allocate<LocalUnchecked<T>> for allocator<LocalUnchecked<T>> {
    #[inline(always)]
    unsafe fn allocate(this: *mut Self, __n: usize) -> *mut LocalUnchecked<T> {
        allocator::<LocalUnchecked<T>>::allocate(this, __n)
    }
}

rt::forward!(allocator<MachineRepresentation> as Allocate<MachineRepresentation>: allocate(this: *mut Self, __n: usize) -> *mut MachineRepresentation = Self::allocate);

rt::forward!(allocator<MachineType> as Allocate<MachineType>: allocate(this: *mut Self, __n: usize) -> *mut MachineType = Self::allocate);

rt::forward!(allocator<PooledVirtualMemory> as Allocate<PooledVirtualMemory>: allocate(this: *mut Self, __n: usize) -> *mut PooledVirtualMemory = Self::allocate);

rt::forward!(allocator<NumberFormatSpan> as Allocate<NumberFormatSpan>: allocate(this: *mut Self, __n: usize) -> *mut NumberFormatSpan = Self::allocate);

rt::forward!(allocator<ObjectStatsObjectData> as Allocate<ObjectStatsObjectData>: allocate(this: *mut Self, __n: usize) -> *mut ObjectStatsObjectData = Self::allocate);

rt::forward!(allocator<InlinedFunctionHolder> as Allocate<InlinedFunctionHolder>: allocate(this: *mut Self, __n: usize) -> *mut InlinedFunctionHolder = Self::allocate);

impl<T: Copy, U: Copy> Allocate<DeclarationParsingResultDeclaration<T, U>>
    for allocator<DeclarationParsingResultDeclaration<T, U>>
{
    #[inline(always)]
    unsafe fn allocate(this: *mut Self, __n: usize) -> *mut DeclarationParsingResultDeclaration<T, U> {
        allocator::<DeclarationParsingResultDeclaration<T, U>>::allocate(this, __n)
    }
}

rt::forward!(allocator<PerClientSafepointData> as Allocate<PerClientSafepointData>: allocate(this: *mut Self, __n: usize) -> *mut PerClientSafepointData = Self::allocate);

rt::forward!(allocator<PinnedObjectEntry> as Allocate<PinnedObjectEntry>: allocate(this: *mut Self, __n: usize) -> *mut PinnedObjectEntry = Self::allocate);

rt::forward!(allocator<PooledPage> as Allocate<PooledPage>: allocate(this: *mut Self, __n: usize) -> *mut PooledPage = Self::allocate);

rt::forward!(allocator<Position> as Allocate<Position>: allocate(this: *mut Self, __n: usize) -> *mut Position = Self::allocate);

rt::forward!(allocator<PrivateMember> as Allocate<PrivateMember>: allocate(this: *mut Self, __n: usize) -> *mut PrivateMember = Self::allocate);

rt::forward!(allocator<PropertyDescriptor> as Allocate<PropertyDescriptor>: allocate(this: *mut Self, __n: usize) -> *mut PropertyDescriptor = Self::allocate);

rt::forward!(allocator<ExternalPointerRegistryEntry> as Allocate<ExternalPointerRegistryEntry>: allocate(this: *mut Self, __n: usize) -> *mut ExternalPointerRegistryEntry = Self::allocate);

rt::forward!(allocator<TrustedPointerRegistryEntry> as Allocate<TrustedPointerRegistryEntry>: allocate(this: *mut Self, __n: usize) -> *mut TrustedPointerRegistryEntry = Self::allocate);

impl<T: Copy, const N: usize> Allocate<SegmentedTableSegment<T, N>> for allocator<SegmentedTableSegment<T, N>> {
    #[inline(always)]
    unsafe fn allocate(this: *mut Self, __n: usize) -> *mut SegmentedTableSegment<T, N> {
        allocator::<SegmentedTableSegment<T, N>>::allocate(this, __n)
    }
}

rt::forward!(allocator<SegmentsIteratorStream> as Allocate<SegmentsIteratorStream>: allocate(this: *mut Self, __n: usize) -> *mut SegmentsIteratorStream = Self::allocate);

rt::forward!(allocator<SerializeEmbedderFieldsCallback> as Allocate<SerializeEmbedderFieldsCallback>: allocate(this: *mut Self, __n: usize) -> *mut SerializeEmbedderFieldsCallback = Self::allocate);

rt::forward!(allocator<BackrefLocation> as Allocate<BackrefLocation>: allocate(this: *mut Self, __n: usize) -> *mut BackrefLocation = Self::allocate);

rt::forward!(allocator<SerializableContext> as Allocate<SerializableContext>: allocate(this: *mut Self, __n: usize) -> *mut SerializableContext = Self::allocate);

rt::forward!(allocator<SourcePositionInfo> as Allocate<SourcePositionInfo>: allocate(this: *mut Self, __n: usize) -> *mut SourcePositionInfo = Self::allocate);

rt::forward!(allocator<SourcePositionTuple> as Allocate<SourcePositionTuple>: allocate(this: *mut Self, __n: usize) -> *mut SourcePositionTuple = Self::allocate);

rt::forward!(allocator<SourceScopeInfo> as Allocate<SourceScopeInfo>: allocate(this: *mut Self, __n: usize) -> *mut SourceScopeInfo = Self::allocate);

rt::forward!(allocator<SourceScopeUse> as Allocate<SourceScopeUse>: allocate(this: *mut Self, __n: usize) -> *mut SourceScopeUse = Self::allocate);

rt::forward!(allocator<ConcurrentMajorSweeper> as Allocate<ConcurrentMajorSweeper>: allocate(this: *mut Self, __n: usize) -> *mut ConcurrentMajorSweeper = Self::allocate);

rt::forward!(allocator<ConcurrentMinorSweeper> as Allocate<ConcurrentMinorSweeper>: allocate(this: *mut Self, __n: usize) -> *mut ConcurrentMinorSweeper = Self::allocate);

impl<T: Copy> Allocate<Tagged<T>> for allocator<Tagged<T>> {
    #[inline(always)]
    unsafe fn allocate(this: *mut Self, __n: usize) -> *mut Tagged<T> { allocator::<Tagged<T>>::allocate(this, __n) }
}

rt::forward!(allocator<TaggedHeapObject> as Allocate<TaggedHeapObject>: allocate(this: *mut Self, __n: usize) -> *mut TaggedHeapObject = Self::allocate);

rt::forward!(allocator<TaggedObject> as Allocate<TaggedObject>: allocate(this: *mut Self, __n: usize) -> *mut TaggedObject = Self::allocate);

rt::forward!(allocator<TaggedImpl<{ HeapObjectReferenceType::STRONG as i32 }, usize>> as Allocate<TaggedImpl<{ HeapObjectReferenceType::STRONG as i32 }, usize>>: allocate(this: *mut Self, __n: usize) -> *mut TaggedImpl<{ HeapObjectReferenceType::STRONG as i32 }, usize> = Self::allocate);

rt::forward!(allocator<TranslatedFrameIterator> as Allocate<TranslatedFrameIterator>: allocate(this: *mut Self, __n: usize) -> *mut TranslatedFrameIterator = Self::allocate);

rt::forward!(allocator<TranslatedFrame> as Allocate<TranslatedFrame>: allocate(this: *mut Self, __n: usize) -> *mut TranslatedFrame = Self::allocate);

rt::forward!(allocator<ObjectPosition> as Allocate<ObjectPosition>: allocate(this: *mut Self, __n: usize) -> *mut ObjectPosition = Self::allocate);

rt::forward!(allocator<TranslatedValue> as Allocate<TranslatedValue>: allocate(this: *mut Self, __n: usize) -> *mut TranslatedValue = Self::allocate);

rt::forward!(allocator<TypedSlot> as Allocate<TypedSlot>: allocate(this: *mut Self, __n: usize) -> *mut TypedSlot = Self::allocate);

rt::forward!(allocator<Utf8ExternalStreamingStreamChunk> as Allocate<Utf8ExternalStreamingStreamChunk>: allocate(this: *mut Self, __n: usize) -> *mut Utf8ExternalStreamingStreamChunk = Self::allocate);

rt::forward!(allocator<VirtualMemory> as Allocate<VirtualMemory>: allocate(this: *mut Self, __n: usize) -> *mut VirtualMemory = Self::allocate);

rt::forward!(allocator<WasmCodePointer> as Allocate<WasmCodePointer>: allocate(this: *mut Self, __n: usize) -> *mut WasmCodePointer = Self::allocate);

rt::forward!(allocator<MarkingItem> as Allocate<MarkingItem>: allocate(this: *mut Self, __n: usize) -> *mut MarkingItem = Self::allocate);

rt::forward!(allocator<BaselineCompilerTask> as Allocate<BaselineCompilerTask>: allocate(this: *mut Self, __n: usize) -> *mut BaselineCompilerTask = Self::allocate);

rt::forward!(allocator<WasmIntoJSInlinerImplValue> as Allocate<WasmIntoJSInlinerImplValue>: allocate(this: *mut Self, __n: usize) -> *mut WasmIntoJSInlinerImplValue = Self::allocate);

rt::forward!(allocator<CaseInfo> as Allocate<CaseInfo>: allocate(this: *mut Self, __n: usize) -> *mut CaseInfo = Self::allocate);

rt::forward!(allocator<Edge> as Allocate<Edge>: allocate(this: *mut Self, __n: usize) -> *mut Edge = Self::allocate);

rt::forward!(allocator<InstructionOperand> as Allocate<InstructionOperand>: allocate(this: *mut Self, __n: usize) -> *mut InstructionOperand = Self::allocate);

rt::forward!(allocator<MapRef> as Allocate<MapRef>: allocate(this: *mut Self, __n: usize) -> *mut MapRef = Self::allocate);

rt::forward!(allocator<Type> as Allocate<Type>: allocate(this: *mut Self, __n: usize) -> *mut Type = Self::allocate);

rt::forward!(allocator<FrameStateDataInstr> as Allocate<FrameStateDataInstr>: allocate(this: *mut Self, __n: usize) -> *mut FrameStateDataInstr = Self::allocate);

rt::forward!(allocator<GeneratorSplitEdge> as Allocate<GeneratorSplitEdge>: allocate(this: *mut Self, __n: usize) -> *mut GeneratorSplitEdge = Self::allocate);

rt::forward!(allocator<MemoryRepresentation> as Allocate<MemoryRepresentation>: allocate(this: *mut Self, __n: usize) -> *mut MemoryRepresentation = Self::allocate);

rt::forward!(allocator<OpIndex> as Allocate<OpIndex>: allocate(this: *mut Self, __n: usize) -> *mut OpIndex = Self::allocate);

rt::forward!(allocator<RegisterRepresentation> as Allocate<RegisterRepresentation>: allocate(this: *mut Self, __n: usize) -> *mut RegisterRepresentation = Self::allocate);

impl<T: Copy, U: Copy> Allocate<SnapshotTableSnapshot<T, U>> for allocator<SnapshotTableSnapshot<T, U>> {
    #[inline(always)]
    unsafe fn allocate(this: *mut Self, __n: usize) -> *mut SnapshotTableSnapshot<T, U> {
        allocator::<SnapshotTableSnapshot<T, U>>::allocate(this, __n)
    }
}

rt::forward!(allocator<SwitchOpCase> as Allocate<SwitchOpCase>: allocate(this: *mut Self, __n: usize) -> *mut SwitchOpCase = Self::allocate);

rt::forward!(allocator<types::Type> as Allocate<types::Type>: allocate(this: *mut Self, __n: usize) -> *mut types::Type = Self::allocate);

impl<T: Copy> Allocate<V<T>> for allocator<V<T>> {
    #[inline(always)]
    unsafe fn allocate(this: *mut Self, __n: usize) -> *mut V<T> { allocator::<V<T>>::allocate(this, __n) }
}

rt::forward!(allocator<DeinterleaveLoadCandidate> as Allocate<DeinterleaveLoadCandidate>: allocate(this: *mut Self, __n: usize) -> *mut DeinterleaveLoadCandidate = Self::allocate);

rt::forward!(allocator<DotCandidate> as Allocate<DotCandidate>: allocate(this: *mut Self, __n: usize) -> *mut DotCandidate = Self::allocate);

rt::forward!(allocator<NarrowShuffleCandidate> as Allocate<NarrowShuffleCandidate>: allocate(this: *mut Self, __n: usize) -> *mut NarrowShuffleCandidate = Self::allocate);

rt::forward!(allocator<ExceptionHandlerTrampolineBuilderMove> as Allocate<ExceptionHandlerTrampolineBuilderMove>: allocate(this: *mut Self, __n: usize) -> *mut ExceptionHandlerTrampolineBuilderMove = Self::allocate);

impl<T: Copy, U: Copy> Allocate<IteratorStackEntry<T, U>> for allocator<IteratorStackEntry<T, U>> {
    #[inline(always)]
    unsafe fn allocate(this: *mut Self, __n: usize) -> *mut IteratorStackEntry<T, U> {
        allocator::<IteratorStackEntry<T, U>>::allocate(this, __n)
    }
}

rt::forward!(allocator<LoopUsedNodes> as Allocate<LoopUsedNodes>: allocate(this: *mut Self, __n: usize) -> *mut LoopUsedNodes = Self::allocate);

rt::forward!(allocator<UntaggingKind> as Allocate<UntaggingKind>: allocate(this: *mut Self, __n: usize) -> *mut UntaggingKind = Self::allocate);

rt::forward!(allocator<SpillSlotInfo> as Allocate<SpillSlotInfo>: allocate(this: *mut Self, __n: usize) -> *mut SpillSlotInfo = Self::allocate);

rt::forward!(allocator<BytecodeArgument> as Allocate<BytecodeArgument>: allocate(this: *mut Self, __n: usize) -> *mut BytecodeArgument = Self::allocate);

rt::forward!(allocator<BytecodeArgumentCheck> as Allocate<BytecodeArgumentCheck>: allocate(this: *mut Self, __n: usize) -> *mut BytecodeArgumentCheck = Self::allocate);

rt::forward!(allocator<BytecodeArgumentMapping> as Allocate<BytecodeArgumentMapping>: allocate(this: *mut Self, __n: usize) -> *mut BytecodeArgumentMapping = Self::allocate);

rt::forward!(allocator<CharacterRange> as Allocate<CharacterRange>: allocate(this: *mut Self, __n: usize) -> *mut CharacterRange = Self::allocate);

rt::forward!(allocator<BigUnit> as Allocate<BigUnit>: allocate(this: *mut Self, __n: usize) -> *mut BigUnit = Self::allocate);

rt::forward!(allocator<NonblockingPriorityUnit> as Allocate<NonblockingPriorityUnit>: allocate(this: *mut Self, __n: usize) -> *mut NonblockingPriorityUnit = Self::allocate);

rt::forward!(allocator<DebugSideTableBuilderEntryBuilder> as Allocate<DebugSideTableBuilderEntryBuilder>: allocate(this: *mut Self, __n: usize) -> *mut DebugSideTableBuilderEntryBuilder = Self::allocate);

rt::forward!(allocator<turboshaft_graph_interface::Value> as Allocate<turboshaft_graph_interface::Value>: allocate(this: *mut Self, __n: usize) -> *mut turboshaft_graph_interface::Value = Self::allocate);

rt::forward!(allocator<WeakScriptHandle> as Allocate<WeakScriptHandle>: allocate(this: *mut Self, __n: usize) -> *mut WeakScriptHandle = Self::allocate);

rt::forward!(allocator<NameMap> as Allocate<NameMap>: allocate(this: *mut Self, __n: usize) -> *mut NameMap = Self::allocate);

rt::forward!(allocator<CallTarget> as Allocate<CallTarget>: allocate(this: *mut Self, __n: usize) -> *mut CallTarget = Self::allocate);

rt::forward!(allocator<CanonicalTypeIndex> as Allocate<CanonicalTypeIndex>: allocate(this: *mut Self, __n: usize) -> *mut CanonicalTypeIndex = Self::allocate);

rt::forward!(allocator<ConstantExpressionInterfaceValue> as Allocate<ConstantExpressionInterfaceValue>: allocate(this: *mut Self, __n: usize) -> *mut ConstantExpressionInterfaceValue = Self::allocate);

rt::forward!(allocator<CustomSectionOffset> as Allocate<CustomSectionOffset>: allocate(this: *mut Self, __n: usize) -> *mut CustomSectionOffset = Self::allocate);

rt::forward!(allocator<CachedDebuggingCode> as Allocate<CachedDebuggingCode>: allocate(this: *mut Self, __n: usize) -> *mut CachedDebuggingCode = Self::allocate);

rt::forward!(allocator<EntryValue> as Allocate<EntryValue>: allocate(this: *mut Self, __n: usize) -> *mut EntryValue = Self::allocate);

rt::forward!(allocator<wasm_debug::DebugSideTableEntry> as Allocate<wasm_debug::DebugSideTableEntry>: allocate(this: *mut Self, __n: usize) -> *mut wasm_debug::DebugSideTableEntry = Self::allocate);

rt::forward!(allocator<DeserializationUnit> as Allocate<DeserializationUnit>: allocate(this: *mut Self, __n: usize) -> *mut DeserializationUnit = Self::allocate);

rt::forward!(allocator<GlobalTraceEntry> as Allocate<GlobalTraceEntry>: allocate(this: *mut Self, __n: usize) -> *mut GlobalTraceEntry = Self::allocate);

rt::forward!(allocator<LabelInfo> as Allocate<LabelInfo>: allocate(this: *mut Self, __n: usize) -> *mut LabelInfo = Self::allocate);

rt::forward!(allocator<LiftoffRegister> as Allocate<LiftoffRegister>: allocate(this: *mut Self, __n: usize) -> *mut LiftoffRegister = Self::allocate);

rt::forward!(allocator<LiftoffStackSlotsSlot> as Allocate<LiftoffStackSlotsSlot>: allocate(this: *mut Self, __n: usize) -> *mut LiftoffStackSlotsSlot = Self::allocate);

rt::forward!(allocator<LiftoffVarState> as Allocate<LiftoffVarState>: allocate(this: *mut Self, __n: usize) -> *mut LiftoffVarState = Self::allocate);

rt::forward!(allocator<MemoryTraceEntry> as Allocate<MemoryTraceEntry>: allocate(this: *mut Self, __n: usize) -> *mut MemoryTraceEntry = Self::allocate);

rt::forward!(allocator<ModuleTypeIndex> as Allocate<ModuleTypeIndex>: allocate(this: *mut Self, __n: usize) -> *mut ModuleTypeIndex = Self::allocate);

rt::forward!(allocator<MultiLineStringBuilderLine> as Allocate<MultiLineStringBuilderLine>: allocate(this: *mut Self, __n: usize) -> *mut MultiLineStringBuilderLine = Self::allocate);

rt::forward!(allocator<CodeSpaceData> as Allocate<CodeSpaceData>: allocate(this: *mut Self, __n: usize) -> *mut CodeSpaceData = Self::allocate);

rt::forward!(allocator<OffsetsProviderRecGroup> as Allocate<OffsetsProviderRecGroup>: allocate(this: *mut Self, __n: usize) -> *mut OffsetsProviderRecGroup = Self::allocate);

rt::forward!(allocator<RefTypeKind> as Allocate<RefTypeKind>: allocate(this: *mut Self, __n: usize) -> *mut RefTypeKind = Self::allocate);

rt::forward!(allocator<TypeDefinition> as Allocate<TypeDefinition>: allocate(this: *mut Self, __n: usize) -> *mut TypeDefinition = Self::allocate);

rt::forward!(allocator<UnpublishedWasmCode> as Allocate<UnpublishedWasmCode>: allocate(this: *mut Self, __n: usize) -> *mut UnpublishedWasmCode = Self::allocate);

rt::forward!(allocator<ValueType> as Allocate<ValueType>: allocate(this: *mut Self, __n: usize) -> *mut ValueType = Self::allocate);

rt::forward!(allocator<WasmCompilationResult> as Allocate<WasmCompilationResult>: allocate(this: *mut Self, __n: usize) -> *mut WasmCompilationResult = Self::allocate);

rt::forward!(allocator<WasmCompilationUnit> as Allocate<WasmCompilationUnit>: allocate(this: *mut Self, __n: usize) -> *mut WasmCompilationUnit = Self::allocate);

rt::forward!(allocator<WasmDataSegment> as Allocate<WasmDataSegment>: allocate(this: *mut Self, __n: usize) -> *mut WasmDataSegment = Self::allocate);

rt::forward!(allocator<WasmElemSegment> as Allocate<WasmElemSegment>: allocate(this: *mut Self, __n: usize) -> *mut WasmElemSegment = Self::allocate);

rt::forward!(allocator<WasmExport> as Allocate<WasmExport>: allocate(this: *mut Self, __n: usize) -> *mut WasmExport = Self::allocate);

rt::forward!(allocator<WasmFunction> as Allocate<WasmFunction>: allocate(this: *mut Self, __n: usize) -> *mut WasmFunction = Self::allocate);

rt::forward!(allocator<WasmGlobal> as Allocate<WasmGlobal>: allocate(this: *mut Self, __n: usize) -> *mut WasmGlobal = Self::allocate);

rt::forward!(allocator<WasmImport> as Allocate<WasmImport>: allocate(this: *mut Self, __n: usize) -> *mut WasmImport = Self::allocate);

rt::forward!(allocator<WasmInitExpr> as Allocate<WasmInitExpr>: allocate(this: *mut Self, __n: usize) -> *mut WasmInitExpr = Self::allocate);

rt::forward!(allocator<WasmMemory> as Allocate<WasmMemory>: allocate(this: *mut Self, __n: usize) -> *mut WasmMemory = Self::allocate);

rt::forward!(allocator<WasmStringRefLiteral> as Allocate<WasmStringRefLiteral>: allocate(this: *mut Self, __n: usize) -> *mut WasmStringRefLiteral = Self::allocate);

rt::forward!(allocator<WasmTable> as Allocate<WasmTable>: allocate(this: *mut Self, __n: usize) -> *mut WasmTable = Self::allocate);

rt::forward!(allocator<WasmTag> as Allocate<WasmTag>: allocate(this: *mut Self, __n: usize) -> *mut WasmTag = Self::allocate);

rt::forward!(allocator<WellKnownImport> as Allocate<WellKnownImport>: allocate(this: *mut Self, __n: usize) -> *mut WellKnownImport = Self::allocate);

rt::forward!(allocator<WireBytesRef> as Allocate<WireBytesRef>: allocate(this: *mut Self, __n: usize) -> *mut WireBytesRef = Self::allocate);

rt::forward!(allocator<ExportData> as Allocate<ExportData>: allocate(this: *mut Self, __n: usize) -> *mut ExportData = Self::allocate);

rt::forward!(allocator<GarbageCollectionFullMainThreadIncrementalMark> as Allocate<GarbageCollectionFullMainThreadIncrementalMark>: allocate(this: *mut Self, __n: usize) -> *mut GarbageCollectionFullMainThreadIncrementalMark = Self::allocate);

rt::forward!(allocator<GarbageCollectionFullMainThreadIncrementalSweep> as Allocate<GarbageCollectionFullMainThreadIncrementalSweep>: allocate(this: *mut Self, __n: usize) -> *mut GarbageCollectionFullMainThreadIncrementalSweep = Self::allocate);

rt::forward!(allocator<DelayedEntry> as Allocate<DelayedEntry>: allocate(this: *mut Self, __n: usize) -> *mut DelayedEntry = Self::allocate);

rt::forward!(allocator<ErrorSupportSegment> as Allocate<ErrorSupportSegment>: allocate(this: *mut Self, __n: usize) -> *mut ErrorSupportSegment = Self::allocate);

rt::forward!(allocator<EnvelopeEncoder> as Allocate<EnvelopeEncoder>: allocate(this: *mut Self, __n: usize) -> *mut EnvelopeEncoder = Self::allocate);

rt::forward!(allocator<State> as Allocate<State>: allocate(this: *mut Self, __n: usize) -> *mut State = Self::allocate);

rt::forward!(allocator<EntryMirror> as Allocate<EntryMirror>: allocate(this: *mut Self, __n: usize) -> *mut EntryMirror = Self::allocate);

rt::forward!(allocator<DisassemblyChunk> as Allocate<DisassemblyChunk>: allocate(this: *mut Self, __n: usize) -> *mut DisassemblyChunk = Self::allocate);

rt::forward!(allocator<InternalPropertyMirror> as Allocate<InternalPropertyMirror>: allocate(this: *mut Self, __n: usize) -> *mut InternalPropertyMirror = Self::allocate);

rt::forward!(allocator<PrivatePropertyMirror> as Allocate<PrivatePropertyMirror>: allocate(this: *mut Self, __n: usize) -> *mut PrivatePropertyMirror = Self::allocate);

rt::forward!(allocator<PropertyMirror> as Allocate<PropertyMirror>: allocate(this: *mut Self, __n: usize) -> *mut PropertyMirror = Self::allocate);

rt::forward!(allocator<String16> as Allocate<String16>: allocate(this: *mut Self, __n: usize) -> *mut String16 = Self::allocate);

rt::forward!(allocator<CachedScript> as Allocate<CachedScript>: allocate(this: *mut Self, __n: usize) -> *mut CachedScript = Self::allocate);

rt::forward!(allocator<ProfileDescriptor> as Allocate<ProfileDescriptor>: allocate(this: *mut Self, __n: usize) -> *mut ProfileDescriptor = Self::allocate);

rt::forward!(allocator<V8StackFrame> as Allocate<V8StackFrame>: allocate(this: *mut Self, __n: usize) -> *mut V8StackFrame = Self::allocate);

rt::forward!(allocator<V8StackTraceId> as Allocate<V8StackTraceId>: allocate(this: *mut Self, __n: usize) -> *mut V8StackTraceId = Self::allocate);

rt::forward!(allocator<ContainerState> as Allocate<ContainerState>: allocate(this: *mut Self, __n: usize) -> *mut ContainerState = Self::allocate);

rt::forward!(allocator<Option<unsafe extern "C" fn(*mut Isolate)>> as Allocate<Option<unsafe extern "C" fn(*mut Isolate)>>: allocate(this: *mut Self, __n: usize) -> *mut Option<unsafe extern "C" fn(*mut Isolate)> = Self::allocate_fn);

pub type AllocatorDestructorFn = __allocator_destructor<
    allocator<PairFn_3<Option<unsafe extern "C" fn(*mut Isolate, *mut rt::c_void)>, *mut rt::c_void>>,
>;

pub type AllocatorTraitsStringPair =
    allocator_traits<allocator<pair<crate::lib::string::string, pair_2<Option<unsafe extern "C" fn()>>>>>;

pub type AllocatorTraitsFnPtr = allocator_traits<
    allocator<*mut PairFn_3<Option<unsafe extern "C" fn(*mut Isolate, *mut rt::c_void)>, *mut rt::c_void>>,
>;

pub type AllocatorTraitsFnPair_2 =
    allocator_traits<allocator<PairFn_3<Option<unsafe extern "C" fn(*mut Isolate, *mut rt::c_void)>, *mut rt::c_void>>>;

pub type AllocatorTraitsBreakLocation =
    allocator_traits<allocator<unique_ptr<Debugger::BreakLocation, default_delete<Debugger::BreakLocation>>>>;

pub type AllocatorTraitsLocation =
    allocator_traits<allocator<unique_ptr<Debugger::Location, default_delete<Debugger::Location>>>>;

pub type AllocatorTraitsScope =
    allocator_traits<allocator<unique_ptr<Debugger::Scope, default_delete<Debugger::Scope>>>>;

pub type AllocatorTraitsPropertyDescriptor =
    allocator_traits<allocator<unique_ptr<Runtime::PropertyDescriptor, default_delete<Runtime::PropertyDescriptor>>>>;

impl<_Alloc: Copy> allocator_traits<_Alloc> {
    #[inline]
    pub unsafe fn construct_with_arg_ref<_Tp: Copy, T: Copy>(p1: T, __p: *mut _Tp, __args: _Tp) {
        __construct_at_with_arg(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_with_3_args_ref<_Tp: Copy, T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy>(
        p1: T,
        __p: *mut _Tp,
        __args: U,
        __args_2: V,
        __args_3: W,
    ) where
        _Tp: NewWith3Values<U, V, W, X, Y>,
    {
        __construct_at_with_3_args_2::<_, _, V, _, X, Y>(__p, __args, __args_2, __args_3);
    }

    #[inline]
    pub unsafe fn construct_with_4_args<_Tp: Copy, T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>(
        p1: T,
        __p: *mut _Tp,
        __args: U,
        __args_2: V,
        __args_3: W,
        __args_4: X,
    ) where
        _Tp: NewWithIsolateAndState<U, V, W, X>,
    {
        __construct_at_with_4_args_3(__p, __args, __args_2, __args_3, __args_4);
    }
}

impl<T: Copy> allocator_traits<allocator<T>> {
    #[inline]
    pub unsafe fn destroy<_Tp: Copy, U: Copy, const N: u32>(p1: allocator<T>, __p: *mut _Tp)
    where
        *mut _Tp: DestroyAt<U, N>,
    {
        <*mut _Tp as DestroyAt<U, N>>::__destroy_at(__p);
    }

    #[inline]
    pub unsafe fn destroy_pair_4<U: Copy, V: Copy>(p1: allocator<T>, __p: *mut pair<U, vector<V, allocator<V>>>)
    where
        *mut V: DestroyAt<(), 0>,
    {
        __destroy_at_pair_4(__p);
    }
}

impl allocator_traits<allocator<Option<unsafe extern "C" fn(*mut Isolate)>>> {
    #[inline]
    pub unsafe fn deallocate_fn(
        __a: *mut allocator<Option<unsafe extern "C" fn(*mut Isolate)>>,
        __p: *mut Option<unsafe extern "C" fn(*mut Isolate)>,
        __n: usize,
    ) {
        allocator::<Option<unsafe extern "C" fn(*mut Isolate)>>::deallocate_fn(__a, __p, __n);
    }

    #[inline]
    pub unsafe fn construct_fn_allocator(
        p1: allocator<Option<unsafe extern "C" fn(*mut Isolate)>>,
        __p: *mut Option<unsafe extern "C" fn(*mut Isolate)>,
        __args: Option<unsafe extern "C" fn(*mut Isolate)>,
    ) {
        __construct_at_fn(__p, __args);
    }

    #[inline]
    pub unsafe fn max_size_fn(p1: allocator<Option<unsafe extern "C" fn(*mut Isolate)>>) -> usize {
        usize::MAX / size_of::<Option<unsafe extern "C" fn(*mut Isolate)>>()
    }
}

impl<T: Copy> allocator_traits<allocator<vector<T, allocator<T>>>> {
    #[inline]
    pub unsafe fn construct_vector(
        p1: allocator<vector<T, allocator<T>>>,
        __p: *mut vector<T, allocator<T>>,
        __args: *const vector<T, allocator<T>>,
    ) where
        VectorConstructTransaction<T, allocator<T>, vector<T, allocator<T>>>: rt::Destroy,
        allocator<T>: Allocate<T>,
    {
        __construct_at_vector_2(__p, __args);
    }

    #[inline]
    pub unsafe fn destroy_vector(p1: allocator<vector<T, allocator<T>>>, __p: *mut vector<T, allocator<T>>)
    where
        *mut T: DestroyAt<(), 0>,
    {
        __destroy_at_vector(__p);
    }
}

impl allocator_traits<allocator<GCCallbacksCallbackData>> {
    #[inline]
    pub unsafe fn construct_0_callback_data(
        p1: allocator<GCCallbacksCallbackData>,
        __p: *mut GCCallbacksCallbackData,
        __args: Option<unsafe extern "C" fn(*mut Isolate, GCType, GCCallbackFlags, *mut rt::c_void)>,
        __args_2: *mut Isolate,
        __args_3: GCType,
        __args_4: *mut rt::c_void,
    ) {
        __construct_at_fn_ref_isolate(__p, __args, __args_2, __args_3, __args_4);
    }
}

impl allocator_traits<allocator<GCCallbacksInSafepointCallbackData>> {
    #[inline]
    pub unsafe fn construct_callback_data(
        p1: allocator<GCCallbacksInSafepointCallbackData>,
        __p: *mut GCCallbacksInSafepointCallbackData,
        __args: Option<unsafe extern "C" fn(*mut rt::c_void)>,
        __args_2: *mut rt::c_void,
        __args_3: GCCallbacksInSafepointGCType,
    ) {
        __construct_at_fn_ref_void(__p, __args, __args_2, __args_3);
    }
}

impl allocator_traits<allocator<ManagedData>> {
    #[inline]
    pub unsafe fn construct_managed_data(
        p1: allocator<ManagedData>,
        __p: *mut ManagedData,
        __args: *mut rt::c_void,
        __args_2: Option<unsafe extern "C" fn(*mut rt::c_void)>,
    ) {
        __construct_at_void(__p, __args, __args_2);
    }
}

rt::forward!(allocator_traits<allocator<PropertyDescriptor>> as memory::Construct<allocator<PropertyDescriptor>, PropertyDescriptor>: construct(p1: allocator<PropertyDescriptor>, __p: *mut PropertyDescriptor) = Self::construct);

pub trait DestroyAt<T, const N: u32>: Sized {
    unsafe fn __destroy_at(__loc: Self);
}

#[inline]
pub unsafe fn construct_at_fn(
    __location: *mut Option<unsafe extern "C" fn(*mut Isolate)>,
    value: Option<unsafe extern "C" fn(*mut Isolate)>,
) -> *mut Option<unsafe extern "C" fn(*mut Isolate)> {
    rt::new_at(__location, value)
}

rt::forward!(*mut HashNodeVariable as ConstructAtSimd128ReplaceLaneOp<usize, *mut ZoneAllocator<HashNodeVariable>, piecewise_construct_t, tuple_1_2<*mut i32>, tuple_0, ()>: construct_at(__location: Self, __hash: usize, __na: *mut ZoneAllocator<HashNodeVariable>, __args: piecewise_construct_t, __args_2: tuple_1_2<*mut i32>, __args_3: tuple_0) -> Self = construct_at_hash_value_type_tuple::<i32, snapshot_table::Variable, *mut ZoneAllocator<HashNodeVariable>, tuple_1_2<*mut i32>, tuple_0, ZoneAllocator<HashNodeVariable>, tuple_0, *mut i32>);

pub trait NewWithLoc: Sized {
    unsafe fn new(loc: v8_source_location::SourceLocation) -> Self;
}

#[inline]
pub unsafe fn __construct_at_with_arg<_Tp: Copy>(__location: *mut _Tp, __args: _Tp) -> *mut _Tp {
    construct_at(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_piecewise_construct_t_tuple_tuple<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy>(
    __location: *mut pair<T, U>,
    __args: piecewise_construct_t,
    __args_2: tuple_1_2<*mut T>,
    __args_3: tuple_2<*mut V, *mut W, X, Y>,
) -> *mut pair<T, U>
where
    pair<T, U>: NewPiecewiseConstructTString<T, V, W, X, Y, *mut T, *mut V, *mut W>,
{
    construct_at(__location, pair::<T, U>::with_pc_2::<V, W, X, Y>(__args, __args_2, __args_3))
}

#[inline]
pub unsafe fn __construct_at_vector_2<T: Copy>(
    __location: *mut vector<T, allocator<T>>,
    __args: *const vector<T, allocator<T>>,
) -> *mut vector<T, allocator<T>>
where
    VectorConstructTransaction<T, allocator<T>, vector<T, allocator<T>>>: rt::Destroy,
    allocator<T>: Allocate<T>,
{
    construct_at(__location, vector::<T, allocator<T>>::new_copy(__args))
}

#[inline]
pub unsafe fn __construct_at_vector<_Args1: Copy, T: Copy>(
    __location: *mut vector<T, allocator<T>>,
    __args: _Args1,
    __args_2: _Args1,
) -> *mut vector<T, allocator<T>>
where
    VectorConstructTransaction<T, allocator<T>, vector<T, allocator<T>>>: rt::Destroy,
    _Args1: Distance + UnwrapRange<*const T>,
    allocator<T>: Allocate<T>,
{
    construct_at(__location, vector::<T, allocator<T>>::with_first_first::<_Args1, *const T>(__args, __args_2))
}

#[inline]
pub unsafe fn __construct_at_fn_ref_isolate(
    __location: *mut GCCallbacksCallbackData,
    __args: Option<unsafe extern "C" fn(*mut Isolate, GCType, GCCallbackFlags, *mut rt::c_void)>,
    __args_2: *mut Isolate,
    __args_3: GCType,
    __args_4: *mut rt::c_void,
) -> *mut GCCallbacksCallbackData {
    construct_at(__location, GCCallbacksCallbackData::new(__args, __args_2, __args_3, __args_4))
}

#[inline]
pub unsafe fn __construct_at_fn_ref_void(
    __location: *mut GCCallbacksInSafepointCallbackData,
    __args: Option<unsafe extern "C" fn(*mut rt::c_void)>,
    __args_2: *mut rt::c_void,
    __args_3: GCCallbacksInSafepointGCType,
) -> *mut GCCallbacksInSafepointCallbackData {
    construct_at(__location, GCCallbacksInSafepointCallbackData::new(__args, __args_2, __args_3))
}

#[inline]
pub unsafe fn __construct_at_fn(
    __location: *mut Option<unsafe extern "C" fn(*mut Isolate)>,
    __args: Option<unsafe extern "C" fn(*mut Isolate)>,
) -> *mut Option<unsafe extern "C" fn(*mut Isolate)> {
    construct_at_fn(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_void(
    __location: *mut ManagedData,
    __args: *mut rt::c_void,
    __args_2: Option<unsafe extern "C" fn(*mut rt::c_void)>,
) -> *mut ManagedData {
    construct_at(__location, ManagedData::new(__args, __args_2))
}

rt::forward!(*mut TupleFlagPtr as ConstructAt<*mut flags_impl::Flag, *mut flags_impl::Flag, *mut flags_impl::Flag, *mut flags_impl::Flag>: __construct_at(__location: Self, __args: *mut flags_impl::Flag, __args_2: *mut flags_impl::Flag) -> Self = __construct_at_with_2_args_2::<TupleFlagPtr, *mut flags_impl::Flag, *mut flags_impl::Flag, *mut flags_impl::Flag, *mut flags_impl::Flag>);

rt::forward!(*mut PairString16ConstLocation as ConstructAt<*const String16, *mut unique_ptr<Debugger::Location, default_delete<Debugger::Location>>, *const String16, unique_ptr<Debugger::Location, default_delete<Debugger::Location>>>: __construct_at(__location: Self, __args: *const String16, __args_2: *mut unique_ptr<Debugger::Location, default_delete<Debugger::Location>>) -> Self = __construct_at_pair_2::<unique_ptr<Debugger::Location, default_delete<Debugger::Location>>, String16, *const String16>);

impl<T: Copy, V: Copy, W: Copy, X: Copy, Y: Copy, U: Copy>
    ConstructAtI32Pair<
        piecewise_construct_t,
        tuple_1_2<*mut T>,
        tuple_2<*mut V, *mut W, X, Y>,
        *const piecewise_construct_t,
        tuple_1_2<*mut T>,
        tuple_2<*mut V, *mut W, X, Y>,
        (),
        0,
    > for *mut pair<T, U>
where
    pair<T, U>: NewPiecewiseConstructTString<T, V, W, X, Y, *mut T, *mut V, *mut W>,
{
    #[inline(always)]
    unsafe fn __construct_at(
        __location: Self,
        __args: piecewise_construct_t,
        __args_2: tuple_1_2<*mut T>,
        __args_3: tuple_2<*mut V, *mut W, X, Y>,
    ) -> Self {
        __construct_at_piecewise_construct_t_tuple_tuple::<T, U, V, W, X, Y>(__location, __args, __args_2, __args_3)
    }
}

impl<_Args1: Copy, T: Copy, T_2: Copy> ConstructAt<_Args1, _Args1, T, _Args1> for *mut vector<T_2, allocator<T_2>>
where
    VectorConstructTransaction<T_2, allocator<T_2>, vector<T_2, allocator<T_2>>>: rt::Destroy,
    _Args1: Distance + UnwrapRange<*const T_2>,
    allocator<T_2>: Allocate<T_2>,
{
    #[inline(always)]
    unsafe fn __construct_at(__location: Self, __args: _Args1, __args_2: _Args1) -> Self {
        __construct_at_vector::<_Args1, T_2>(__location, __args, __args_2)
    }
}

rt::forward!(*mut BreakLocation as ConstructAtI32Pair<i32, i32, BreakLocationType, i32, i32, BreakLocationType, (), 0>: __construct_at(__location: Self, __args: i32, __args_2: i32, __args_3: BreakLocationType) -> Self = __construct_at_i32_break_location);

rt::forward!(*mut BreakLocation as ConstructAtI32Pair<i32, u32, BreakLocationType, i32, *mut u32, BreakLocationType, (), 0>: __construct_at(__location: Self, __args: i32, __args_2: u32, __args_3: BreakLocationType) -> Self = __construct_at_u32_ref);

#[inline]
pub unsafe fn __destroy_at_pair_4<T: Copy, U: Copy>(__loc: *mut pair<T, vector<U, allocator<U>>>)
where
    *mut U: DestroyAt<(), 0>,
{
    pair::<T, vector<U, allocator<U>>>::destroy_6(__loc);
}

#[inline]
pub unsafe fn __destroy_at_vector<T: Copy>(__loc: *mut vector<T, allocator<T>>)
where
    *mut T: DestroyAt<(), 0>,
{
    vector::<T, allocator<T>>::destroy_2(__loc);
}

#[inline]
pub unsafe fn __destroy_at_default_foreground_task_runner(__loc: *mut DefaultForegroundTaskRunner) {
    ((**(__loc as *const *const DefaultForegroundTaskRunnerVtable)).destroy)(__loc);
}

#[inline]
pub unsafe fn __destroy_at_default_worker_threads_task_runner(__loc: *mut DefaultWorkerThreadsTaskRunner) {
    ((**(__loc as *const *const DefaultWorkerThreadsTaskRunnerVtable)).destroy)(__loc);
}

rt::forward!(*mut LogOutstandingCodesForIsolateScriptData as DestroyAt<(), 0>: __destroy_at(__loc: Self) = __destroy_at::<LogOutstandingCodesForIsolateScriptData, (), (), 0>);

rt::forward!(*mut StackTraceDebugDetails as DestroyAt<(), 0>: __destroy_at(__loc: Self) = __destroy_at::<StackTraceDebugDetails, (), (), 0>);

rt::forward!(*mut Payload as DestroyAt<(), 0>: __destroy_at(__loc: Self) = __destroy_at::<Payload, (), (), 0>);

rt::forward!(*mut PageStatistics as DestroyAt<(), 0>: __destroy_at(__loc: Self) = __destroy_at::<PageStatistics, (), (), 0>);

rt::forward!(*mut SpaceStatistics as DestroyAt<(), 0>: __destroy_at(__loc: Self) = __destroy_at::<SpaceStatistics, (), (), 0>);

rt::forward!(*mut SweptPageState as DestroyAt<(), 0>: __destroy_at(__loc: Self) = __destroy_at::<SweptPageState, (), (), 0>);

rt::forward!(*mut SweepingState as DestroyAt<(), 0>: __destroy_at(__loc: Self) = __destroy_at::<SweepingState, (), (), 0>);

impl<T: Copy, U: Copy> DestroyAt<(), 0> for *mut BasicPersistent<T, U>
where
    U: persistent::GetPersistentRegion,
{
    #[inline(always)]
    unsafe fn __destroy_at(__loc: Self) { __destroy_at::<BasicPersistent<T, U>, (), (), 0>(__loc) }
}

rt::forward!(*mut WorklistLocal<TaggedHeapObject, 64> as DestroyAt<(), 0>: __destroy_at(__loc: Self) = __destroy_at::<WorklistLocal<TaggedHeapObject, 64>, (), (), 0>);

impl<T: Copy, U: Copy> DestroyAt<(), 0> for *mut __hash_node<T, U> {
    #[inline(always)]
    unsafe fn __destroy_at(__loc: Self) { __destroy_at::<__hash_node<T, U>, (), (), 0>(__loc) }
}

impl<T: Copy> DestroyAt<(), 0> for *mut __list_node<T> {
    #[inline(always)]
    unsafe fn __destroy_at(__loc: Self) { __destroy_at::<__list_node<T>, (), (), 0>(__loc) }
}

rt::forward!(*mut __state as DestroyAt<(), 0>: __destroy_at(__loc: Self) = __destroy_at::<__state, (), (), 0>);

impl<T: Copy> DestroyAt<(), 0> for *mut list<T, allocator<T>>
where
    __list_imp<T, allocator<T>>: DeleteNode<T>,
{
    #[inline(always)]
    unsafe fn __destroy_at(__loc: Self) { __destroy_at::<list<T, allocator<T>>, (), (), 0>(__loc) }
}

rt::forward!(*mut MapI32I32Allocator as DestroyAt<(), 0>: __destroy_at(__loc: Self) = __destroy_at::<MapI32I32Allocator, TreeNodeI32I32ValueType, TreeNodeI32I32ValueType, 0>);

impl<T: Copy, U: Copy, V: Copy, const N: u32> DestroyAt<V, N> for *mut pair<T, U>
where
    U: Dtor<V, (), (), 0, 0, N>,
{
    #[inline(always)]
    unsafe fn __destroy_at(__loc: Self) { __destroy_at::<pair<T, U>, (), V, N>(__loc) }
}

rt::forward!(*mut SetI32Allocator as DestroyAt<(), 0>: __destroy_at(__loc: Self) = __destroy_at::<SetI32Allocator, (), (), 0>);

impl<T: Copy, U: Copy> DestroyAt<(), 0> for *mut shared_ptr<T, U> {
    #[inline(always)]
    unsafe fn __destroy_at(__loc: Self) { __destroy_at::<shared_ptr<T, U>, (), (), 0>(__loc) }
}

impl DestroyAt<(), 0> for *mut crate::lib::string::string {
    #[inline(always)]
    unsafe fn __destroy_at(__loc: Self) { __destroy_at::<crate::lib::string::string, (), (), 0>(__loc) }
}

impl<T: Copy> DestroyAt<(), 0> for *mut TupleList<list<T, allocator<T>>>
where
    __list_imp<T, allocator<T>>: DeleteNode<T>,
{
    #[inline(always)]
    unsafe fn __destroy_at(__loc: Self) { __destroy_at::<TupleList<list<T, allocator<T>>>, (), (), 0>(__loc) }
}

impl<T: Copy> DestroyAt<(), 0> for *mut TupleListList<list<T, allocator<T>>> {
    #[inline(always)]
    unsafe fn __destroy_at(__loc: Self) { __destroy_at::<TupleListList<list<T, allocator<T>>>, (), (), 0>(__loc) }
}

impl<T: Copy> DestroyAt<(), 0> for *mut unique_ptr<T, default_delete<T>>
where
    default_delete<T>: Call_2<*mut T, (), (), ()>,
{
    #[inline(always)]
    unsafe fn __destroy_at(__loc: Self) { __destroy_at::<unique_ptr<T, default_delete<T>>, (), (), 0>(__loc) }
}

impl<T: Copy> DestroyAt<(), 0> for *mut UniquePtrArray_2<[T; 0], *mut T> {
    #[inline(always)]
    unsafe fn __destroy_at(__loc: Self) { __destroy_at::<UniquePtrArray_2<[T; 0], *mut T>, (), (), 0>(__loc) }
}

impl<T: Copy> DestroyAt<(), 0> for *mut vector<T, allocator<T>> {
    #[inline(always)]
    unsafe fn __destroy_at(__loc: Self) { __destroy_at::<vector<T, allocator<T>>, (), (), 0>(__loc) }
}

rt::forward!(*mut weak_ptr<NativeModule> as DestroyAt<(), 0>: __destroy_at(__loc: Self) = __destroy_at::<weak_ptr<NativeModule>, (), (), 0>);

impl<T: Copy> DestroyAt<(), 0> for *mut OnceAction<T>
where
    T: Dtor<(), (), (), 0, 0, 0>,
{
    #[inline(always)]
    unsafe fn __destroy_at(__loc: Self) { __destroy_at::<OnceAction<T>, (), (), 0>(__loc) }
}

impl<T: Copy> DestroyAt<(), 0> for *mut OnceActionIgnoreIncomingArguments<OnceImpl<T, T>> {
    #[inline(always)]
    unsafe fn __destroy_at(__loc: Self) {
        __destroy_at::<OnceActionIgnoreIncomingArguments<OnceImpl<T, T>>, (), (), 0>(__loc)
    }
}

rt::forward!(*mut TestProperty as DestroyAt<(), 0>: __destroy_at(__loc: Self) = __destroy_at::<TestProperty, (), (), 0>);

rt::forward!(*mut OnceImpl<i32, usize> as DestroyAt<(), 0>: __destroy_at(__loc: Self) = __destroy_at::<OnceImpl<i32, usize>, (), (), 0>);

rt::forward!(*mut AllocationProfileNode as DestroyAt<(), 0>: __destroy_at(__loc: Self) = __destroy_at::<AllocationProfileNode, (), (), 0>);

rt::forward!(*mut CompiledWasmModule as DestroyAt<(), 0>: __destroy_at(__loc: Self) = __destroy_at::<CompiledWasmModule, (), (), 0>);

rt::forward!(*mut CpuProfileDeoptInfo as DestroyAt<(), 0>: __destroy_at(__loc: Self) = __destroy_at::<CpuProfileDeoptInfo, (), (), 0>);

impl<T: Copy> DestroyAt<(), 0> for *mut Global<T> {
    #[inline(always)]
    unsafe fn __destroy_at(__loc: Self) { __destroy_at::<Global<T>, (), (), 0>(__loc) }
}

rt::forward!(*mut ImplResolver as DestroyAt<(), 0>: __destroy_at(__loc: Self) = __destroy_at::<ImplResolver, (), (), 0>);

rt::forward!(*mut WasmStreaming as DestroyAt<(), 0>: __destroy_at(__loc: Self) = __destroy_at::<WasmStreaming, (), (), 0>);

rt::forward!(*mut SharedLibraryAddress as DestroyAt<(), 0>: __destroy_at(__loc: Self) = __destroy_at::<SharedLibraryAddress, (), (), 0>);

rt::forward!(*mut SmallVector<OpIndex, 2> as DestroyAt<(), 0>: __destroy_at(__loc: Self) = __destroy_at::<SmallVector<OpIndex, 2>, (), (), 0>);

impl<T: Copy, U: Copy> DestroyAt<(), 0> for *mut UniqueArray<T, U>
where
    UniquePtrArray_2<[T; 0], U>: Reset,
{
    #[inline(always)]
    unsafe fn __destroy_at(__loc: Self) { __destroy_at::<UniqueArray<T, U>, (), (), 0>(__loc) }
}

rt::forward!(*mut AsyncCompilationResolver as DestroyAt<(), 0>: __destroy_at(__loc: Self) = __destroy_at::<AsyncCompilationResolver, (), (), 0>);

rt::forward!(*mut AsyncInstantiateCompileResultResolver as DestroyAt<(), 0>: __destroy_at(__loc: Self) = __destroy_at::<AsyncInstantiateCompileResultResolver, (), (), 0>);

rt::forward!(*mut CodeCacheForTesting as DestroyAt<(), 0>: __destroy_at(__loc: Self) = __destroy_at::<CodeCacheForTesting, (), (), 0>);

rt::forward!(*mut DefaultInSandboxAllocator as DestroyAt<(), 0>: __destroy_at(__loc: Self) = __destroy_at::<DefaultInSandboxAllocator, (), (), 0>);

rt::forward!(*mut Part as DestroyAt<(), 0>: __destroy_at(__loc: Self) = __destroy_at::<Part, (), (), 0>);

rt::forward!(*mut PatternData as DestroyAt<(), 0>: __destroy_at(__loc: Self) = __destroy_at::<PatternData, (), (), 0>);

rt::forward!(*mut PatternItem as DestroyAt<(), 0>: __destroy_at(__loc: Self) = __destroy_at::<PatternItem, (), (), 0>);

rt::forward!(*mut PatternMap as DestroyAt<(), 0>: __destroy_at(__loc: Self) = __destroy_at::<PatternMap, (), (), 0>);

impl<T: Copy> DestroyAt<(), 0> for *mut ChunkedStreamChunk<T> {
    #[inline(always)]
    unsafe fn __destroy_at(__loc: Self) { __destroy_at::<ChunkedStreamChunk<T>, (), (), 0>(__loc) }
}

rt::forward!(*mut CodeCommentEntry as DestroyAt<(), 0>: __destroy_at(__loc: Self) = __destroy_at::<CodeCommentEntry, (), (), 0>);

rt::forward!(*mut ContextWorklistPair as DestroyAt<(), 0>: __destroy_at(__loc: Self) = __destroy_at::<ContextWorklistPair, (), (), 0>);

rt::forward!(*mut Counters as DestroyAt<(), 0>: __destroy_at(__loc: Self) = __destroy_at::<Counters, (), (), 0>);

rt::forward!(*mut CoverageFunction as DestroyAt<(), 0>: __destroy_at(__loc: Self) = __destroy_at::<CoverageFunction, (), (), 0>);

rt::forward!(*mut CoverageScript as DestroyAt<(), 0>: __destroy_at(__loc: Self) = __destroy_at::<CoverageScript, (), (), 0>);

rt::forward!(*mut ContextChainElement as DestroyAt<(), 0>: __destroy_at(__loc: Self) = __destroy_at::<ContextChainElement, (), (), 0>);

rt::forward!(*mut DeferredFinalizationJobData as DestroyAt<(), 0>: __destroy_at(__loc: Self) = __destroy_at::<DeferredFinalizationJobData, (), (), 0>);

rt::forward!(*mut FrameSummary as DestroyAt<(), 0>: __destroy_at(__loc: Self) = __destroy_at::<FrameSummary, (), (), 0>);

rt::forward!(*mut IcuBreakIteratorWithText as DestroyAt<(), 0>: __destroy_at(__loc: Self) = __destroy_at::<IcuBreakIteratorWithText, (), (), 0>);

impl<T: Copy> DestroyAt<(), 0> for *mut JsonContinuation<T> {
    #[inline(always)]
    unsafe fn __destroy_at(__loc: Self) { __destroy_at::<JsonContinuation<T>, (), (), 0>(__loc) }
}

rt::forward!(*mut MemoryMeasurementRequest as DestroyAt<(), 0>: __destroy_at(__loc: Self) = __destroy_at::<MemoryMeasurementRequest, (), (), 0>);

rt::forward!(*mut PooledVirtualMemory as DestroyAt<(), 0>: __destroy_at(__loc: Self) = __destroy_at::<PooledVirtualMemory, (), (), 0>);

rt::forward!(*mut OperationsBarrier as DestroyAt<(), 0>: __destroy_at(__loc: Self) = __destroy_at::<OperationsBarrier, (), (), 0>);

rt::forward!(*mut PerClientSafepointData as DestroyAt<(), 0>: __destroy_at(__loc: Self) = __destroy_at::<PerClientSafepointData, (), (), 0>);

rt::forward!(*mut PooledPage as DestroyAt<(), 0>: __destroy_at(__loc: Self) = __destroy_at::<PooledPage, (), (), 0>);

rt::forward!(*mut TranslatedFrame as DestroyAt<(), 0>: __destroy_at(__loc: Self) = __destroy_at::<TranslatedFrame, (), (), 0>);

rt::forward!(*mut Utf8ExternalStreamingStreamChunk as DestroyAt<(), 0>: __destroy_at(__loc: Self) = __destroy_at::<Utf8ExternalStreamingStreamChunk, (), (), 0>);

rt::forward!(*mut VirtualMemory as DestroyAt<(), 0>: __destroy_at(__loc: Self) = __destroy_at::<VirtualMemory, (), (), 0>);

rt::forward!(*mut WasmDispatchTableData as DestroyAt<(), 0>: __destroy_at(__loc: Self) = __destroy_at::<WasmDispatchTableData, (), (), 0>);

rt::forward!(*mut LoopUsedNodes as DestroyAt<(), 0>: __destroy_at(__loc: Self) = __destroy_at::<LoopUsedNodes, (), (), 0>);

rt::forward!(*mut Recorder as DestroyAt<(), 0>: __destroy_at(__loc: Self) = __destroy_at::<Recorder, (), (), 0>);

rt::forward!(*mut DebugSideTableBuilderEntryBuilder as DestroyAt<(), 0>: __destroy_at(__loc: Self) = __destroy_at::<DebugSideTableBuilderEntryBuilder, (), (), 0>);

rt::forward!(*mut NativeModuleWireBytesStorage as DestroyAt<(), 0>: __destroy_at(__loc: Self) = __destroy_at::<NativeModuleWireBytesStorage, (), (), 0>);

rt::forward!(*mut WeakScriptHandle as DestroyAt<(), 0>: __destroy_at(__loc: Self) = __destroy_at::<WeakScriptHandle, (), (), 0>);

rt::forward!(*mut NameMap as DestroyAt<(), 0>: __destroy_at(__loc: Self) = __destroy_at::<NameMap, (), (), 0>);

rt::forward!(*mut CachedDebuggingCode as DestroyAt<(), 0>: __destroy_at(__loc: Self) = __destroy_at::<CachedDebuggingCode, (), (), 0>);

rt::forward!(*mut wasm_debug::DebugSideTableEntry as DestroyAt<(), 0>: __destroy_at(__loc: Self) = __destroy_at::<wasm_debug::DebugSideTableEntry, (), (), 0>);

rt::forward!(*mut DeserializationUnit as DestroyAt<(), 0>: __destroy_at(__loc: Self) = __destroy_at::<DeserializationUnit, (), (), 0>);

rt::forward!(*mut SectionBuffer as DestroyAt<(), 0>: __destroy_at(__loc: Self) = __destroy_at::<SectionBuffer, (), (), 0>);

rt::forward!(*mut UnpublishedWasmCode as DestroyAt<(), 0>: __destroy_at(__loc: Self) = __destroy_at::<UnpublishedWasmCode, (), (), 0>);

rt::forward!(*mut WasmCompilationResult as DestroyAt<(), 0>: __destroy_at(__loc: Self) = __destroy_at::<WasmCompilationResult, (), (), 0>);

rt::forward!(*mut WasmModule as DestroyAt<(), 0>: __destroy_at(__loc: Self) = __destroy_at::<WasmModule, (), (), 0>);

rt::forward!(*mut WasmModuleCoverageData as DestroyAt<(), 0>: __destroy_at(__loc: Self) = __destroy_at::<WasmModuleCoverageData, (), (), 0>);

rt::forward!(*mut WasmWrapperHandle as DestroyAt<(), 0>: __destroy_at(__loc: Self) = __destroy_at::<WasmWrapperHandle, (), (), 0>);

rt::forward!(*mut ExportData as DestroyAt<(), 0>: __destroy_at(__loc: Self) = __destroy_at::<ExportData, (), (), 0>);

rt::forward!(*mut DelayedEntry as DestroyAt<(), 0>: __destroy_at(__loc: Self) = __destroy_at::<DelayedEntry, (), (), 0>);

rt::forward!(*mut DefaultJobState as DestroyAt<(), 0>: __destroy_at(__loc: Self) = __destroy_at::<DefaultJobState, (), (), 0>);

rt::forward!(*mut EntryMirror as DestroyAt<(), 0>: __destroy_at(__loc: Self) = __destroy_at::<EntryMirror, (), (), 0>);

rt::forward!(*mut DisassemblyChunk as DestroyAt<(), 0>: __destroy_at(__loc: Self) = __destroy_at::<DisassemblyChunk, (), (), 0>);

rt::forward!(*mut InjectedScript as DestroyAt<(), 0>: __destroy_at(__loc: Self) = __destroy_at::<InjectedScript, (), (), 0>);

rt::forward!(*mut InternalPropertyMirror as DestroyAt<(), 0>: __destroy_at(__loc: Self) = __destroy_at::<InternalPropertyMirror, (), (), 0>);

rt::forward!(*mut PrivatePropertyMirror as DestroyAt<(), 0>: __destroy_at(__loc: Self) = __destroy_at::<PrivatePropertyMirror, (), (), 0>);

rt::forward!(*mut PropertyMirror as DestroyAt<(), 0>: __destroy_at(__loc: Self) = __destroy_at::<PropertyMirror, (), (), 0>);

rt::forward!(*mut StackFrame as DestroyAt<(), 0>: __destroy_at(__loc: Self) = __destroy_at::<StackFrame, (), (), 0>);

rt::forward!(*mut String16 as DestroyAt<(), 0>: __destroy_at(__loc: Self) = __destroy_at::<String16, (), (), 0>);

rt::forward!(*mut CachedScript as DestroyAt<(), 0>: __destroy_at(__loc: Self) = __destroy_at::<CachedScript, (), (), 0>);

rt::forward!(*mut V8DebuggerBarrier as DestroyAt<(), 0>: __destroy_at(__loc: Self) = __destroy_at::<V8DebuggerBarrier, (), (), 0>);

rt::forward!(*mut AsyncCallbacks as DestroyAt<(), 0>: __destroy_at(__loc: Self) = __destroy_at::<AsyncCallbacks, (), (), 0>);

rt::forward!(*mut ProfileDescriptor as DestroyAt<(), 0>: __destroy_at(__loc: Self) = __destroy_at::<ProfileDescriptor, (), (), 0>);

rt::forward!(*mut FuncData as DestroyAt<(), 0>: __destroy_at(__loc: Self) = __destroy_at::<FuncData, (), (), 0>);

rt::forward!(*mut ManagedData as DestroyAt<(), 0>: __destroy_at(__loc: Self) = __destroy_at::<ManagedData, (), (), 0>);

rt::forward!(*mut DefaultForegroundTaskRunner as DestroyAt<(), 0>: __destroy_at(__loc: Self) = __destroy_at_default_foreground_task_runner);

rt::forward!(*mut DefaultWorkerThreadsTaskRunner as DestroyAt<(), 0>: __destroy_at(__loc: Self) = __destroy_at_default_worker_threads_task_runner);

/// Destroy all elements in [__first, __last) from left to right using allocator destruction.
#[inline]
pub unsafe fn __allocator_destroy<T: Copy>(__alloc: *mut allocator<T>, mut __first: *mut T, __last: *mut T)
where
    *mut T: DestroyAt<(), 0>,
{
    while __first != __last {
        allocator_traits::<allocator<T>>::destroy::<_, (), 0>(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_2<T: Copy>(__alloc: allocator<T>, mut __first: *mut T, __last: *mut T)
where
    *mut T: DestroyAt<(), 0>,
{
    while __first != __last {
        allocator_traits::<allocator<T>>::destroy::<_, (), 0>(__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_ptr<T: Copy>(
    __alloc: *mut allocator<T>,
    mut __first: reverse_iterator<*mut T>,
    __last: reverse_iterator<*mut T>,
) where
    *mut T: DestroyAt<(), 0>,
{
    while ne_2(__first, __last) {
        allocator_traits::<allocator<T>>::destroy::<T, (), 0>(*__alloc, __first.deref());
        reverse_iterator::<*mut T>::inc_2(&raw mut __first);
    }
}

#[inline]
pub unsafe fn __to_address_fn(
    __p: WrapIterFnPtr<*mut Option<unsafe extern "C" fn(*mut Isolate)>>,
) -> *mut Option<unsafe extern "C" fn(*mut Isolate)> {
    __p.arrow()
}

impl<_Tp: Copy, _Dp: Copy, T: Copy> __shared_ptr_pointer<_Tp, _Dp, allocator<T>> {
    #[inline]
    pub unsafe fn __on_zero_shared(this: *mut Self)
    where
        default_delete<T>: Call_2<_Tp, (), (), ()>,
    {
        <default_delete<T> as Call_2<_Tp, (), (), ()>>::call(
            default_delete::<T> { _empty: 0, _of: PhantomData },
            (*this).__ptr,
        );
    }
}

pub trait Call_2<T, U, V, W>: Sized {
    unsafe fn call(this: Self, __ptr: T);
}

impl<_Tp: Copy> __shared_ptr_emplace<_Tp> {
    #[inline]
    pub unsafe fn __on_zero_shared(this: *mut Self)
    where
        *mut _Tp: DestroyAt<(), 0>,
    {
        allocator_traits::<allocator<_Tp>>::destroy::<_Tp, (), 0>(
            allocator::<_Tp> { _empty: 0, _of: PhantomData },
            Self::__get_elem(this),
        );
    }
}

pub type SharedPtrEmplaceFn_2 =
    __shared_ptr_emplace<OnceAction<function_2<__policy_func<unsafe fn(*const __policy_storage) -> usize>>>>;

impl<T: Copy> __shared_ptr_emplace<vector<T, allocator<T>>> {
    #[inline]
    pub unsafe fn __on_zero_shared_3(this: *mut Self)
    where
        *mut T: DestroyAt<(), 0>,
    {
        allocator_traits::<allocator<vector<T, allocator<T>>>>::destroy_vector(
            allocator::<vector<T, allocator<T>>> { _empty: 0, _of: PhantomData },
            Self::__get_elem(this),
        );
    }
}

pub type SharedPtrEmplaceVtable_2_2 =
    SharedPtrEmplaceVtable<OnceAction<function_2<__policy_func<unsafe fn(*const __policy_storage) -> usize>>>>;

pub type SharedPtrFn_2 = shared_ptr<OnceAction<function_2<__policy_func<unsafe fn(*const __policy_storage) -> usize>>>>;

pub unsafe fn __allocate_shared_impl_managed_data(
    __alloc: allocator<ManagedData>,
    __args: *mut rt::c_void,
    __args_2: Option<unsafe extern "C" fn(*mut rt::c_void)>,
) -> shared_ptr<ManagedData> {
    rt::object!(guard = AllocationGuardManagedData::construct_allocator_2(__alloc, 1));
    __shared_ptr_emplace::<ManagedData>::construct(AllocationGuardManagedData::__get(guard), __alloc, __args, __args_2);
    let control_block = AllocationGuardManagedData::__release_ptr(guard);
    shared_ptr::__create_with_control_block(__shared_ptr_emplace::__get_elem(control_block), control_block)
}

pub unsafe fn allocate_shared_managed_data(
    __a: allocator<ManagedData>,
    __args: *mut rt::c_void,
    __args_2: Option<unsafe extern "C" fn(*mut rt::c_void)>,
) -> shared_ptr<ManagedData> {
    __allocate_shared_impl_managed_data(__a, __args, __args_2)
}

pub unsafe fn make_shared_managed_data(
    __args: *mut rt::c_void,
    __args_2: Option<unsafe extern "C" fn(*mut rt::c_void)>,
) -> shared_ptr<ManagedData> {
    allocate_shared_managed_data(rt::zeroed!(allocator<ManagedData>), __args, __args_2)
}

impl<_Tp: Copy> __temp_value<_Tp> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self)
    where
        *mut _Tp: DestroyAt<(), 0>,
    {
        allocator_traits::<allocator<_Tp>>::destroy::<_Tp, (), 0>(*(*this).__a, Self::__addr(this));
    }
}

pub type UninitializedMoveClosureValueNode =
    UninitializedMoveClosure<pair<*mut ValueNode, maglev_ir::Field>, *mut pair<*mut ValueNode, maglev_ir::Field>>;

pub type UninitializedMoveClosureValueNodePtr = UninitializedMoveClosurePtr<
    *mut pair<*mut ValueNode, maglev_ir::Field>,
    *mut pair<*mut ValueNode, maglev_ir::Field>,
>;

pub type AllocatorDestroyRangeReverseFn = AllocatorDestroyRangeReverse<
    allocator<PairFn_3<Option<unsafe extern "C" fn(*mut Isolate, *mut rt::c_void)>, *mut rt::c_void>>,
    *mut PairFn_3<Option<unsafe extern "C" fn(*mut Isolate, *mut rt::c_void)>, *mut rt::c_void>,
>;

impl<T: Copy> AllocatorDestroyRangeReverse<allocator<T>, *mut T> {
    #[inline]
    pub unsafe fn call(this: *const Self)
    where
        *mut T: DestroyAt<(), 0>,
    {
        __allocator_destroy_ptr(
            (*this).__alloc,
            reverse_iterator::new(*(*this).__last),
            reverse_iterator::new(*(*this).__first),
        );
    }
}

impl<T: Copy> utility::Call for AllocatorDestroyRangeReverse<allocator<T>, *mut T>
where
    *mut T: DestroyAt<(), 0>,
{
    #[inline(always)]
    unsafe fn call(this: *const Self) { AllocatorDestroyRangeReverse::<allocator<T>, *mut T>::call(this) }
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_vector<T: Copy>(
    __alloc: *mut allocator<vector<T, allocator<T>>>,
    mut __first1: *const vector<T, allocator<T>>,
    __last1: *const vector<T, allocator<T>>,
    mut __first2: *mut vector<T, allocator<T>>,
) -> *mut vector<T, allocator<T>>
where
    VectorConstructTransaction<T, allocator<T>, vector<T, allocator<T>>>: rt::Destroy,
    allocator<T>: Allocate<T>,
{
    let mut destruct_first = __first2;
    let mut guard = rt::room::<
        __exception_guard_noexceptions<
            AllocatorDestroyRangeReverse<allocator<vector<T, allocator<T>>>, *mut vector<T, allocator<T>>>,
        >,
    >();
    __make_exception_guard(
        &raw mut guard,
        AllocatorDestroyRangeReverse::new(__alloc, &raw mut destruct_first, &raw mut __first2),
    );
    while __first1 != __last1 {
        allocator_traits::<allocator<vector<T, allocator<T>>>>::construct_vector(*__alloc, __first2, __first1);
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    __exception_guard_noexceptions::__complete(&raw mut guard);
    __first2
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_0_fn(
    p1: allocator<Option<unsafe extern "C" fn(*mut Isolate)>>,
    __first1: *const Option<unsafe extern "C" fn(*mut Isolate)>,
    __last1: *const Option<unsafe extern "C" fn(*mut Isolate)>,
    __first2: *mut Option<unsafe extern "C" fn(*mut Isolate)>,
) -> *mut Option<unsafe extern "C" fn(*mut Isolate)> {
    copy_fn(__first1, __last1, __first2)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_vector<T: Copy>(
    __alloc: *mut allocator<vector<T, allocator<T>>>,
    __first1: *const vector<T, allocator<T>>,
    __last1: *const vector<T, allocator<T>>,
    __first2: *mut vector<T, allocator<T>>,
) -> *mut vector<T, allocator<T>>
where
    VectorConstructTransaction<T, allocator<T>, vector<T, allocator<T>>>: rt::Destroy,
    allocator<T>: Allocate<T>,
{
    let unwrapped_range = __unwrap_range(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_vector(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter(__first2),
    );
    __rewrap_iter::<*mut vector<T, allocator<T>>, _, __unwrap_iter_impl<*mut vector<T, allocator<T>>>>(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_fn(
    __alloc: allocator<Option<unsafe extern "C" fn(*mut Isolate)>>,
    __first1: *const Option<unsafe extern "C" fn(*mut Isolate)>,
    __last1: *const Option<unsafe extern "C" fn(*mut Isolate)>,
    __first2: *mut Option<unsafe extern "C" fn(*mut Isolate)>,
) -> *mut Option<unsafe extern "C" fn(*mut Isolate)> {
    let unwrapped_range = __unwrap_range_fn(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_0_fn(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_fn(__first2),
    );
    __rewrap_iter_2::<*mut Option<unsafe extern "C" fn(*mut Isolate)>>(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_allocator_2<T: Copy>(
    __alloc: *mut allocator<T>,
    __first: *mut T,
    __last: *mut T,
    mut __result: *mut T,
) where
    *mut T: DestroyAt<(), 0>,
    T: memory_pool::Ctor<*mut T, 0, (), (), (), (), (), (), (), (), (), ()>,
{
    {
        let mut destruct_first = __result;
        let mut guard =
            rt::room::<__exception_guard_noexceptions<AllocatorDestroyRangeReverse<allocator<T>, *mut T>>>();
        __make_exception_guard(
            &raw mut guard,
            AllocatorDestroyRangeReverse::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits::<allocator<T>>::construct_with_arg_ref_3::<_, _, _, 0>(*__alloc, __result, iter);
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions::__complete(&raw mut guard);
        __allocator_destroy(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_allocator<T: Copy>(
    __alloc: *mut allocator<T>,
    __first: *mut T,
    __last: *mut T,
    mut __result: *mut T,
) where
    *mut T: DestroyAt<(), 0>,
    T: NewWithZone<*mut T, (), false, (), (), false>,
{
    {
        let mut destruct_first = __result;
        let mut guard =
            rt::room::<__exception_guard_noexceptions<AllocatorDestroyRangeReverse<allocator<T>, *mut T>>>();
        __make_exception_guard(
            &raw mut guard,
            AllocatorDestroyRangeReverse::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits::construct_with_arg::<_, _, (), false, (), (), false>(*__alloc, __result, iter);
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions::__complete(&raw mut guard);
        __allocator_destroy(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_allocator_6<T: Copy>(
    __alloc: *mut allocator<T>,
    __first: *mut T,
    __last: *mut T,
    mut __result: *mut T,
) where
    T: memory_pool::Ctor<*mut T, 0, (), (), (), (), (), (), (), (), (), ()>,
    *mut T: DestroyAt<(), 0>,
{
    {
        let mut destruct_first = __result;
        let mut guard =
            rt::room::<__exception_guard_noexceptions<AllocatorDestroyRangeReverse<allocator<T>, *mut T>>>();
        __make_exception_guard(
            &raw mut guard,
            AllocatorDestroyRangeReverse::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits::construct_with_arg_allocator_4(*__alloc, __result, iter);
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions::__complete(&raw mut guard);
        __allocator_destroy(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_allocator_5<T: Copy>(
    __alloc: *mut allocator<T>,
    __first: *mut T,
    __last: *mut T,
    mut __result: *mut T,
) where
    T: memory_pool::Ctor<*mut T, 0, (), (), (), (), (), (), (), (), (), ()>,
    *mut T: DestroyAt<(), 0>,
{
    {
        let mut destruct_first = __result;
        let mut guard =
            rt::room::<__exception_guard_noexceptions<AllocatorDestroyRangeReverse<allocator<T>, *mut T>>>();
        __make_exception_guard(
            &raw mut guard,
            AllocatorDestroyRangeReverse::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits::<allocator<T>>::construct_move_allocator(*__alloc, __result, iter);
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions::__complete(&raw mut guard);
        __allocator_destroy(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_list_2<T: Copy>(
    __alloc: *mut allocator<list<T, allocator<T>>>,
    __first: *mut list<T, allocator<T>>,
    __last: *mut list<T, allocator<T>>,
    mut __result: *mut list<T, allocator<T>>,
) where
    __list_imp<T, allocator<T>>: DeleteNode<T>,
{
    {
        let mut destruct_first = __result;
        let mut guard = rt::room::<
            __exception_guard_noexceptions<
                AllocatorDestroyRangeReverse<allocator<list<T, allocator<T>>>, *mut list<T, allocator<T>>>,
            >,
        >();
        __make_exception_guard(
            &raw mut guard,
            AllocatorDestroyRangeReverse::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits::<allocator<list<T, allocator<T>>>>::construct_with_arg_list::<*mut list<T, allocator<T>>>(
                *__alloc, __result, iter,
            );
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions::__complete(&raw mut guard);
        __allocator_destroy(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_allocator_9<T: Copy, const N: usize>(
    __alloc: *mut allocator<T>,
    __first: *mut T,
    __last: *mut T,
    mut __result: *mut T,
) where
    T: memory_pool::Ctor<*mut T, N, (), (), (), (), (), (), (), (), (), ()>,
    *mut T: DestroyAt<(), 0>,
{
    {
        let mut destruct_first = __result;
        let mut guard =
            rt::room::<__exception_guard_noexceptions<AllocatorDestroyRangeReverse<allocator<T>, *mut T>>>();
        __make_exception_guard(
            &raw mut guard,
            AllocatorDestroyRangeReverse::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits::<allocator<T>>::construct_with_arg_ref_3::<_, _, _, N>(*__alloc, __result, iter);
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions::__complete(&raw mut guard);
        __allocator_destroy_2(*__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_fn(
    __alloc: *mut allocator<Option<unsafe extern "C" fn(*mut Isolate)>>,
    __first: *mut Option<unsafe extern "C" fn(*mut Isolate)>,
    __last: *mut Option<unsafe extern "C" fn(*mut Isolate)>,
    __result: *mut Option<unsafe extern "C" fn(*mut Isolate)>,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __result as *mut rt::c_void,
        __first as *const rt::c_void,
        size_of::<Option<unsafe extern "C" fn(*mut Isolate)>>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_2<_Tp> {
    pub _empty: u8,
    pub _of: PhantomData<_Tp>,
}

impl default_delete<CustomSpaceBase> {
    #[inline]
    pub unsafe fn call_custom_space_base(self, __ptr: *mut CustomSpaceBase) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const CustomSpaceBaseVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<heap::Heap> {
    #[inline]
    pub unsafe fn call_heap(self, __ptr: *mut heap::Heap) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const HeapVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<Visitor> {
    #[inline]
    pub unsafe fn call_visitor(self, __ptr: *mut Visitor) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const VisitorVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<ConcurrentMarkingTask> {
    #[inline]
    pub unsafe fn call_concurrent_marking_task(self, __ptr: *mut ConcurrentMarkingTask) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const ConcurrentMarkingTaskVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<ConcurrentSweepTask> {
    #[inline]
    pub unsafe fn call_concurrent_sweep_task(self, __ptr: *mut ConcurrentSweepTask) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const ConcurrentSweepTaskVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<VerificationVisitor> {
    #[inline]
    pub unsafe fn call_verification_visitor(self, __ptr: *mut VerificationVisitor) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const VerificationVisitorVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<ConcurrentMarkingVisitor> {
    #[inline]
    pub unsafe fn call_concurrent_marking_visitor(self, __ptr: *mut ConcurrentMarkingVisitor) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const ConcurrentMarkingVisitorVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<GCInvokerImplGCTask> {
    #[inline]
    pub unsafe fn call_gc_task(self, __ptr: *mut GCInvokerImplGCTask) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const GCInvokerImplGCTaskVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<IncrementalMarkingTask> {
    #[inline]
    pub unsafe fn call_incremental_marking_task(self, __ptr: *mut IncrementalMarkingTask) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const IncrementalMarkingTaskVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<IncrementalSweepTask> {
    #[inline]
    pub unsafe fn call_incremental_sweep_task(self, __ptr: *mut IncrementalSweepTask) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const IncrementalSweepTaskVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<WeakCallbackJobTask> {
    #[inline]
    pub unsafe fn call_weak_callback_job_task(self, __ptr: *mut WeakCallbackJobTask) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const WeakCallbackJobTaskVtable)).delete)(__ptr);
        }
    }
}

impl<T: Copy> default_delete<vector<T, allocator<T>>> {
    #[inline]
    pub unsafe fn call_vector(self, __ptr: *mut vector<T, allocator<T>>)
    where
        *mut T: DestroyAt<(), 0>,
    {
        if !__ptr.is_null() {
            vector::<T, allocator<T>>::destroy_2(__ptr);
            rt::operator_delete(__ptr as *mut rt::c_void);
        }
    }
}

impl default_delete<AllocationProfile> {
    #[inline]
    pub unsafe fn call_allocation_profile(self, __ptr: *mut AllocationProfile) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const AllocationProfileVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<ArrayBufferAllocator> {
    #[inline]
    pub unsafe fn call_array_buffer_allocator(self, __ptr: *mut ArrayBufferAllocator) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const ArrayBufferAllocatorVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<ConvertableToTraceFormat> {
    #[inline]
    pub unsafe fn call_convertable_to_trace_format(self, __ptr: *mut ConvertableToTraceFormat) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const ConvertableToTraceFormatVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<CppHeap> {
    #[inline]
    pub unsafe fn call_cpp_heap(self, __ptr: *mut CppHeap) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const CppHeapVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<CustomSpaceStatisticsReceiver> {
    #[inline]
    pub unsafe fn call_custom_space_statistics_receiver(self, __ptr: *mut CustomSpaceStatisticsReceiver) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const CustomSpaceStatisticsReceiverVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<DiscardedSamplesDelegate> {
    #[inline]
    pub unsafe fn call_discarded_samples_delegate(self, __ptr: *mut DiscardedSamplesDelegate) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const DiscardedSamplesDelegateVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<EmbedderGraphNode> {
    #[inline]
    pub unsafe fn call_embedder_graph_node(self, __ptr: *mut EmbedderGraphNode) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const EmbedderGraphNodeVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<Extension> {
    #[inline]
    pub unsafe fn call_extension(self, __ptr: *mut Extension) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const ExtensionVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<IdleTask> {
    #[inline]
    pub unsafe fn call_idle_task(self, __ptr: *mut IdleTask) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const IdleTaskVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<JobHandle> {
    #[inline]
    pub unsafe fn call_job_handle(self, __ptr: *mut JobHandle) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const JobHandleVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<JobTask> {
    #[inline]
    pub unsafe fn call_job_task(self, __ptr: *mut JobTask) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const JobTaskVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<MeasureMemoryDelegate> {
    #[inline]
    pub unsafe fn call_measure_memory_delegate(self, __ptr: *mut MeasureMemoryDelegate) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const MeasureMemoryDelegateVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<PageAllocatorSharedMemory> {
    #[inline]
    pub unsafe fn call_shared_memory(self, __ptr: *mut PageAllocatorSharedMemory) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const PageAllocatorSharedMemoryVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<PageAllocator> {
    #[inline]
    pub unsafe fn call_page_allocator(self, __ptr: *mut PageAllocator) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const PageAllocatorVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<Platform> {
    #[inline]
    pub unsafe fn call_platform(self, __ptr: *mut Platform) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const PlatformVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<ScopedBlockingCall> {
    #[inline]
    pub unsafe fn call_scoped_blocking_call(self, __ptr: *mut ScopedBlockingCall) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const ScopedBlockingCallVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<ScopedBoostablePriority> {
    #[inline]
    pub unsafe fn call_scoped_boostable_priority(self, __ptr: *mut ScopedBoostablePriority) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const ScopedBoostablePriorityVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<ExternalSourceStream> {
    #[inline]
    pub unsafe fn call_external_source_stream(self, __ptr: *mut ExternalSourceStream) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const ExternalSourceStreamVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<ExternalSourceStreamBase> {
    #[inline]
    pub unsafe fn call_external_source_stream_base(self, __ptr: *mut ExternalSourceStreamBase) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const ExternalSourceStreamBaseVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<FlexibleExternalSourceStream> {
    #[inline]
    pub unsafe fn call_flexible_external_source_stream(self, __ptr: *mut FlexibleExternalSourceStream) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const FlexibleExternalSourceStreamVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<Task> {
    #[inline]
    pub unsafe fn call_task(self, __ptr: *mut Task) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TaskVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<TracingController> {
    #[inline]
    pub unsafe fn call_tracing_controller(self, __ptr: *mut TracingController) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TracingControllerVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<VirtualAddressSpace> {
    #[inline]
    pub unsafe fn call_virtual_address_space(self, __ptr: *mut VirtualAddressSpace) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const VirtualAddressSpaceVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<BoundedPageAllocator> {
    #[inline]
    pub unsafe fn call_bounded_page_allocator(self, __ptr: *mut BoundedPageAllocator) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const BoundedPageAllocatorVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<EmulatedVirtualAddressSubspace> {
    #[inline]
    pub unsafe fn call_emulated_virtual_address_subspace(self, __ptr: *mut EmulatedVirtualAddressSubspace) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const EmulatedVirtualAddressSubspaceVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<page_allocator::PageAllocator> {
    #[inline]
    pub unsafe fn call_page_allocator(self, __ptr: *mut page_allocator::PageAllocator) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const page_allocator::PageAllocatorVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<SharedMemory> {
    #[inline]
    pub unsafe fn call_shared_memory(self, __ptr: *mut SharedMemory) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const SharedMemoryVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<SharedMemoryMapping> {
    #[inline]
    pub unsafe fn call_shared_memory_mapping(self, __ptr: *mut SharedMemoryMapping) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const SharedMemoryMappingVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<VirtualAddressSpacePageAllocator> {
    #[inline]
    pub unsafe fn call_virtual_address_space_page_allocator(self, __ptr: *mut VirtualAddressSpacePageAllocator) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const VirtualAddressSpacePageAllocatorVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<CollectCustomSpaceStatisticsAtLastGCTask> {
    #[inline]
    pub unsafe fn call_collect_custom_space_statistics_at_last_gc_task(
        self,
        __ptr: *mut CollectCustomSpaceStatisticsAtLastGCTask,
    ) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const CollectCustomSpaceStatisticsAtLastGCTaskVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<JsonTraceValue> {
    #[inline]
    pub unsafe fn call_json_trace_value(self, __ptr: *mut JsonTraceValue) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const JsonTraceValueVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<ParallelClearingJob> {
    #[inline]
    pub unsafe fn call_parallel_clearing_job(self, __ptr: *mut ParallelClearingJob) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const ParallelClearingJobVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<ParallelWeakHandlesProcessorJob<ClearWeaknessProcessor>> {
    #[inline]
    pub unsafe fn call_parallel_weak_handles_processor_job(
        self,
        __ptr: *mut ParallelWeakHandlesProcessorJob<ClearWeaknessProcessor>,
    ) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const ParallelWeakHandlesProcessorJobVtable<ClearWeaknessProcessor>)).delete)(__ptr);
        }
    }
}

impl default_delete<ParallelWeakHandlesProcessorJob<ComputeWeaknessProcessor>> {
    #[inline]
    pub unsafe fn call_parallel_weak_handles_processor_job(
        self,
        __ptr: *mut ParallelWeakHandlesProcessorJob<ComputeWeaknessProcessor>,
    ) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const ParallelWeakHandlesProcessorJobVtable<ComputeWeaknessProcessor>)).delete)(
                __ptr,
            );
        }
    }
}

impl default_delete<RunInterruptsTask> {
    #[inline]
    pub unsafe fn call_run_interrupts_task(self, __ptr: *mut RunInterruptsTask) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const RunInterruptsTaskVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<SourceStream> {
    #[inline]
    pub unsafe fn call_source_stream(self, __ptr: *mut SourceStream) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const SourceStreamVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<UnifiedHeapVerificationVisitor> {
    #[inline]
    pub unsafe fn call_unified_heap_verification_visitor(self, __ptr: *mut UnifiedHeapVerificationVisitor) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const UnifiedHeapVerificationVisitorVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<SweepingJob> {
    #[inline]
    pub unsafe fn call_sweeping_job(self, __ptr: *mut SweepingJob) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const SweepingJobVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<JobTaskMajor> {
    #[inline]
    pub unsafe fn call_job_task_major(self, __ptr: *mut JobTaskMajor) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const JobTaskMajorVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<JobTaskMinor> {
    #[inline]
    pub unsafe fn call_job_task_minor(self, __ptr: *mut JobTaskMinor) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const JobTaskMinorVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<ConcurrentUnifiedHeapMarkingVisitor> {
    #[inline]
    pub unsafe fn call_concurrent_unified_heap_marking_visitor(self, __ptr: *mut ConcurrentUnifiedHeapMarkingVisitor) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const ConcurrentUnifiedHeapMarkingVisitorVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<CpuProfileMaxSamplesCallbackTask> {
    #[inline]
    pub unsafe fn call_cpu_profile_max_samples_callback_task(self, __ptr: *mut CpuProfileMaxSamplesCallbackTask) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const CpuProfileMaxSamplesCallbackTaskVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<CpuTraceMarkExtension> {
    #[inline]
    pub unsafe fn call_cpu_trace_mark_extension(self, __ptr: *mut CpuTraceMarkExtension) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const CpuTraceMarkExtensionVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<ExternalizeStringExtension> {
    #[inline]
    pub unsafe fn call_externalize_string_extension(self, __ptr: *mut ExternalizeStringExtension) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const ExternalizeStringExtensionVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<GCExtension> {
    #[inline]
    pub unsafe fn call_gc_extension(self, __ptr: *mut GCExtension) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const GCExtensionVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<LazyCompileDispatcherJobTask> {
    #[inline]
    pub unsafe fn call_job_task(self, __ptr: *mut LazyCompileDispatcherJobTask) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const LazyCompileDispatcherJobTaskVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<memory_measurement::MeasureMemoryDelegate> {
    #[inline]
    pub unsafe fn call_measure_memory_delegate(self, __ptr: *mut memory_measurement::MeasureMemoryDelegate) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const memory_measurement::MeasureMemoryDelegateVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<OptimizingCompileTaskExecutorCompileTask> {
    #[inline]
    pub unsafe fn call_compile_task(self, __ptr: *mut OptimizingCompileTaskExecutorCompileTask) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const OptimizingCompileTaskExecutorCompileTaskVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<PageEvacuationJob> {
    #[inline]
    pub unsafe fn call_page_evacuation_job(self, __ptr: *mut PageEvacuationJob) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const PageEvacuationJobVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<PointersUpdatingJob> {
    #[inline]
    pub unsafe fn call_pointers_updating_job(self, __ptr: *mut PointersUpdatingJob) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const PointersUpdatingJobVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<QuarantinedPageSweeperJobTask> {
    #[inline]
    pub unsafe fn call_job_task(self, __ptr: *mut QuarantinedPageSweeperJobTask) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const QuarantinedPageSweeperJobTaskVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<ScavengerJobTask> {
    #[inline]
    pub unsafe fn call_scavenger_job_task(self, __ptr: *mut ScavengerJobTask) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const ScavengerJobTaskVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<StatisticsExtension> {
    #[inline]
    pub unsafe fn call_statistics_extension(self, __ptr: *mut StatisticsExtension) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const StatisticsExtensionVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<MajorSweeperJob> {
    #[inline]
    pub unsafe fn call_major_sweeper_job(self, __ptr: *mut MajorSweeperJob) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const MajorSweeperJobVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<MinorSweeperJob> {
    #[inline]
    pub unsafe fn call_minor_sweeper_job(self, __ptr: *mut MinorSweeperJob) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const MinorSweeperJobVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<TracingCpuProfilerImpl> {
    #[inline]
    pub unsafe fn call_tracing_cpu_profiler_impl(self, __ptr: *mut TracingCpuProfilerImpl) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TracingCpuProfilerImplVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<TriggerFailureExtension> {
    #[inline]
    pub unsafe fn call_trigger_failure_extension(self, __ptr: *mut TriggerFailureExtension) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TriggerFailureExtensionVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<JobDispatcher> {
    #[inline]
    pub unsafe fn call_job_dispatcher(self, __ptr: *mut JobDispatcher) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const JobDispatcherVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<MaglevConcurrentDispatcherJobTask> {
    #[inline]
    pub unsafe fn call_job_task(self, __ptr: *mut MaglevConcurrentDispatcherJobTask) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const MaglevConcurrentDispatcherJobTaskVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<RecorderTask> {
    #[inline]
    pub unsafe fn call_recorder_task(self, __ptr: *mut RecorderTask) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const RecorderTaskVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<BackgroundCompileJob> {
    #[inline]
    pub unsafe fn call_background_compile_job(self, __ptr: *mut BackgroundCompileJob) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const BackgroundCompileJobVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<TriggerCodeCachingAfterTimeoutTask> {
    #[inline]
    pub unsafe fn call_trigger_code_caching_after_timeout_task(self, __ptr: *mut TriggerCodeCachingAfterTimeoutTask) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TriggerCodeCachingAfterTimeoutTaskVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<ValidateFunctionsTask> {
    #[inline]
    pub unsafe fn call_validate_functions_task(self, __ptr: *mut ValidateFunctionsTask) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const ValidateFunctionsTaskVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<WriteOutPGOTask> {
    #[inline]
    pub unsafe fn call_write_out_pgo_task(self, __ptr: *mut WriteOutPGOTask) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const WriteOutPGOTaskVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<DeserializeCodeTask> {
    #[inline]
    pub unsafe fn call_deserialize_code_task(self, __ptr: *mut DeserializeCodeTask) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const DeserializeCodeTaskVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<ValidateFunctionsStreamingJob> {
    #[inline]
    pub unsafe fn call_validate_functions_streaming_job(self, __ptr: *mut ValidateFunctionsStreamingJob) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const ValidateFunctionsStreamingJobVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<DefaultJobHandle> {
    #[inline]
    pub unsafe fn call_default_job_handle(self, __ptr: *mut DefaultJobHandle) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const DefaultJobHandleVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<DefaultJobWorker> {
    #[inline]
    pub unsafe fn call_default_job_worker(self, __ptr: *mut DefaultJobWorker) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const DefaultJobWorkerVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<TraceBuffer> {
    #[inline]
    pub unsafe fn call_trace_buffer(self, __ptr: *mut TraceBuffer) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TraceBufferVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<TraceWriter> {
    #[inline]
    pub unsafe fn call_trace_writer(self, __ptr: *mut TraceWriter) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TraceWriterVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<v8_tracing::TracingController> {
    #[inline]
    pub unsafe fn call_tracing_controller(self, __ptr: *mut v8_tracing::TracingController) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const v8_tracing::TracingControllerVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<TracedValue> {
    #[inline]
    pub unsafe fn call_traced_value(self, __ptr: *mut TracedValue) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TracedValueVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<EmptyStringBuffer> {
    #[inline]
    pub unsafe fn call_empty_string_buffer(self, __ptr: *mut EmptyStringBuffer) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const EmptyStringBufferVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<HeapSnapshotProgress> {
    #[inline]
    pub unsafe fn call_heap_snapshot_progress(self, __ptr: *mut HeapSnapshotProgress) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const HeapSnapshotProgressVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<InspectableHeapObject> {
    #[inline]
    pub unsafe fn call_inspectable_heap_object(self, __ptr: *mut InspectableHeapObject) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const InspectableHeapObjectVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<StringBuffer16> {
    #[inline]
    pub unsafe fn call_string_buffer16(self, __ptr: *mut StringBuffer16) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const StringBuffer16Vtable)).delete)(__ptr);
        }
    }
}

impl default_delete<StringBuffer8> {
    #[inline]
    pub unsafe fn call_string_buffer8(self, __ptr: *mut StringBuffer8) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const StringBuffer8Vtable)).delete)(__ptr);
        }
    }
}

impl default_delete<StringBuffer> {
    #[inline]
    pub unsafe fn call_string_buffer(self, __ptr: *mut StringBuffer) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const StringBufferVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<V8HeapProfilerAgentImplGCTask> {
    #[inline]
    pub unsafe fn call_gc_task(self, __ptr: *mut V8HeapProfilerAgentImplGCTask) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const V8HeapProfilerAgentImplGCTaskVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<HeapSnapshotTask> {
    #[inline]
    pub unsafe fn call_heap_snapshot_task(self, __ptr: *mut HeapSnapshotTask) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const HeapSnapshotTaskVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<V8Inspector> {
    #[inline]
    pub unsafe fn call_v8_inspector(self, __ptr: *mut V8Inspector) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const V8InspectorVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<EvaluateScopeTerminateTask> {
    #[inline]
    pub unsafe fn call_terminate_task(self, __ptr: *mut EvaluateScopeTerminateTask) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const EvaluateScopeTerminateTaskVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<V8InspectorSessionInspectable> {
    #[inline]
    pub unsafe fn call_v8_inspector_session_inspectable(self, __ptr: *mut V8InspectorSessionInspectable) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const V8InspectorSessionInspectableVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<V8InspectorSession> {
    #[inline]
    pub unsafe fn call_v8_inspector_session(self, __ptr: *mut V8InspectorSession) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const V8InspectorSessionVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<V8InspectorSessionImpl> {
    #[inline]
    pub unsafe fn call_v8_inspector_session_impl(self, __ptr: *mut V8InspectorSessionImpl) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const V8InspectorSessionImplVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<V8StackTrace> {
    #[inline]
    pub unsafe fn call_v8_stack_trace(self, __ptr: *mut V8StackTrace) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const V8StackTraceVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<V8StackTraceImpl> {
    #[inline]
    pub unsafe fn call_v8_stack_trace_impl(self, __ptr: *mut V8StackTraceImpl) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const V8StackTraceImplVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<SearchMatch> {
    #[inline]
    pub unsafe fn call_search_match(self, __ptr: *mut SearchMatch) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const SearchMatchVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<Domain> {
    #[inline]
    pub unsafe fn call_domain(self, __ptr: *mut Domain) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const DomainVtable)).delete)(__ptr);
        }
    }
}

rt::forward!(default_delete<FreeHandlerBase> as Call_2<*mut FreeHandlerBase, (), (), ()>: call(this: Self, __ptr: *mut FreeHandlerBase) = Self::call::<(), (), ()>);

rt::forward!(default_delete<BaseSpace> as Call_2<*mut BaseSpace, (), (), ()>: call(this: Self, __ptr: *mut BaseSpace) = Self::call::<(), (), ()>);

rt::forward!(default_delete<crate::src::heap::cppgc_internal::heap::Heap> as Call_2<*mut crate::src::heap::cppgc_internal::heap::Heap, (), (), ()>: call(this: Self, __ptr: *mut crate::src::heap::cppgc_internal::heap::Heap) = Self::call::<(), (), ()>);

rt::forward!(default_delete<LargePageSpace> as Call_2<*mut LargePageSpace, (), (), ()>: call(this: Self, __ptr: *mut LargePageSpace) = Self::call::<(), (), ()>);

rt::forward!(default_delete<Marker> as Call_2<*mut Marker, (), (), ()>: call(this: Self, __ptr: *mut Marker) = Self::call::<(), (), ()>);

rt::forward!(default_delete<MarkerBase> as Call_2<*mut MarkerBase, (), (), ()>: call(this: Self, __ptr: *mut MarkerBase) = Self::call::<(), (), ()>);

rt::forward!(default_delete<MarkingStateBase> as Call_2<*mut MarkingStateBase, (), (), ()>: call(this: Self, __ptr: *mut MarkingStateBase) = Self::call::<(), (), ()>);

rt::forward!(default_delete<MetricRecorder> as Call_2<*mut MetricRecorder, (), (), ()>: call(this: Self, __ptr: *mut MetricRecorder) = Self::call::<(), (), ()>);

rt::forward!(default_delete<NormalPageSpace> as Call_2<*mut NormalPageSpace, (), (), ()>: call(this: Self, __ptr: *mut NormalPageSpace) = Self::call::<(), (), ()>);

rt::forward!(default_delete<SweepingOnMutatorThreadObserver> as Call_2<*mut SweepingOnMutatorThreadObserver, (), (), ()>: call(this: Self, __ptr: *mut SweepingOnMutatorThreadObserver) = Self::call::<(), (), ()>);

rt::forward!(default_delete<__empty_state> as Call_2<*mut __empty_state, (), (), ()>: call(this: Self, __ptr: *mut __empty_state) = Self::call::<(), (), ()>);

rt::forward!(default_delete<__loop> as Call_2<*mut __loop, (), (), ()>: call(this: Self, __ptr: *mut __loop) = Self::call::<(), (), ()>);

rt::forward!(default_delete<__node> as Call_2<*mut __node, (), (), ()>: call(this: Self, __ptr: *mut __node) = Self::call::<(), (), ()>);

rt::forward!(default_delete<MemoryMappedFile> as Call_2<*mut MemoryMappedFile, (), (), ()>: call(this: Self, __ptr: *mut MemoryMappedFile) = Self::call::<(), (), ()>);

rt::forward!(default_delete<bigint::Platform> as Call_2<*mut bigint::Platform, (), (), ()>: call(this: Self, __ptr: *mut bigint::Platform) = Self::call::<(), (), ()>);

rt::forward!(default_delete<PropertyIterator> as Call_2<*mut PropertyIterator, (), (), ()>: call(this: Self, __ptr: *mut PropertyIterator) = Self::call::<(), (), ()>);

rt::forward!(default_delete<ScopeIterator> as Call_2<*mut ScopeIterator, (), (), ()>: call(this: Self, __ptr: *mut ScopeIterator) = Self::call::<(), (), ()>);

rt::forward!(default_delete<StackTraceIterator> as Call_2<*mut StackTraceIterator, (), (), ()>: call(this: Self, __ptr: *mut StackTraceIterator) = Self::call::<(), (), ()>);

rt::forward!(default_delete<AsyncCompilationResolver> as Call_2<*mut AsyncCompilationResolver, (), (), ()>: call(this: Self, __ptr: *mut AsyncCompilationResolver) = Self::call::<(), (), ()>);

rt::forward!(default_delete<AsyncGC> as Call_2<*mut AsyncGC, (), (), ()>: call(this: Self, __ptr: *mut AsyncGC) = Self::call::<(), (), ()>);

rt::forward!(default_delete<BackgroundCollectionInterruptTask> as Call_2<*mut BackgroundCollectionInterruptTask, (), (), ()>: call(this: Self, __ptr: *mut BackgroundCollectionInterruptTask) = Self::call::<(), (), ()>);

rt::forward!(default_delete<CancelableFuncTask> as Call_2<*mut CancelableFuncTask, (), (), ()>: call(this: Self, __ptr: *mut CancelableFuncTask) = Self::call::<(), (), ()>);

rt::forward!(default_delete<CancelableIdleFuncTask> as Call_2<*mut CancelableIdleFuncTask, (), (), ()>: call(this: Self, __ptr: *mut CancelableIdleFuncTask) = Self::call::<(), (), ()>);

rt::forward!(default_delete<DebugWasmScopeIterator> as Call_2<*mut DebugWasmScopeIterator, (), (), ()>: call(this: Self, __ptr: *mut DebugWasmScopeIterator) = Self::call::<(), (), ()>);

rt::forward!(default_delete<DefaultAssemblerBuffer> as Call_2<*mut DefaultAssemblerBuffer, (), (), ()>: call(this: Self, __ptr: *mut DefaultAssemblerBuffer) = Self::call::<(), (), ()>);

rt::forward!(default_delete<ExternalAssemblerBufferImpl> as Call_2<*mut ExternalAssemblerBufferImpl, (), (), ()>: call(this: Self, __ptr: *mut ExternalAssemblerBufferImpl) = Self::call::<(), (), ()>);

rt::forward!(default_delete<ICU4CPluralRulesBackend> as Call_2<*mut ICU4CPluralRulesBackend, (), (), ()>: call(this: Self, __ptr: *mut ICU4CPluralRulesBackend) = Self::call::<(), (), ()>);

rt::forward!(default_delete<InstantiateBytesResultResolver> as Call_2<*mut InstantiateBytesResultResolver, (), (), ()>: call(this: Self, __ptr: *mut InstantiateBytesResultResolver) = Self::call::<(), (), ()>);

rt::forward!(default_delete<MoveListenerImpl> as Call_2<*mut MoveListenerImpl, (), (), ()>: call(this: Self, __ptr: *mut MoveListenerImpl) = Self::call::<(), (), ()>);

rt::forward!(default_delete<RememberedSetUpdatingItem> as Call_2<*mut RememberedSetUpdatingItem, (), (), ()>: call(this: Self, __ptr: *mut RememberedSetUpdatingItem) = Self::call::<(), (), ()>);

rt::forward!(default_delete<SweepingOnMutatorThreadForGlobalHandlesObserver> as Call_2<*mut SweepingOnMutatorThreadForGlobalHandlesObserver, (), (), ()>: call(this: Self, __ptr: *mut SweepingOnMutatorThreadForGlobalHandlesObserver) = Self::call::<(), (), ()>);

rt::forward!(default_delete<ActivateMemoryReducerTask> as Call_2<*mut ActivateMemoryReducerTask, (), (), ()>: call(this: Self, __ptr: *mut ActivateMemoryReducerTask) = Self::call::<(), (), ()>);

rt::forward!(default_delete<AllocationObserver> as Call_2<*mut AllocationObserver, (), (), ()>: call(this: Self, __ptr: *mut AllocationObserver) = Self::call::<(), (), ()>);

rt::forward!(default_delete<AllocatorPolicy> as Call_2<*mut AllocatorPolicy, (), (), ()>: call(this: Self, __ptr: *mut AllocatorPolicy) = Self::call::<(), (), ()>);

rt::forward!(default_delete<AssemblerBuffer> as Call_2<*mut AssemblerBuffer, (), (), ()>: call(this: Self, __ptr: *mut AssemblerBuffer) = Self::call::<(), (), ()>);

rt::forward!(default_delete<AsyncWaiterTimeoutTask> as Call_2<*mut AsyncWaiterTimeoutTask, (), (), ()>: call(this: Self, __ptr: *mut AsyncWaiterTimeoutTask) = Self::call::<(), (), ()>);

rt::forward!(default_delete<CancelableIdleTask> as Call_2<*mut CancelableIdleTask, (), (), ()>: call(this: Self, __ptr: *mut CancelableIdleTask) = Self::call::<(), (), ()>);

rt::forward!(default_delete<CancelableTask> as Call_2<*mut CancelableTask, (), (), ()>: call(this: Self, __ptr: *mut CancelableTask) = Self::call::<(), (), ()>);

rt::forward!(default_delete<CodeAddressMap> as Call_2<*mut CodeAddressMap, (), (), ()>: call(this: Self, __ptr: *mut CodeAddressMap) = Self::call::<(), (), ()>);

rt::forward!(default_delete<CodeLargeObjectSpace> as Call_2<*mut CodeLargeObjectSpace, (), (), ()>: call(this: Self, __ptr: *mut CodeLargeObjectSpace) = Self::call::<(), (), ()>);

rt::forward!(default_delete<CodeRange> as Call_2<*mut CodeRange, (), (), ()>: call(this: Self, __ptr: *mut CodeRange) = Self::call::<(), (), ()>);

rt::forward!(default_delete<CodeSpace> as Call_2<*mut CodeSpace, (), (), ()>: call(this: Self, __ptr: *mut CodeSpace) = Self::call::<(), (), ()>);

rt::forward!(default_delete<ConservativeTracedHandlesMarkingVisitor> as Call_2<*mut ConservativeTracedHandlesMarkingVisitor, (), (), ()>: call(this: Self, __ptr: *mut ConservativeTracedHandlesMarkingVisitor) = Self::call::<(), (), ()>);

rt::forward!(default_delete<ConsumedPreparseData> as Call_2<*mut ConsumedPreparseData, (), (), ()>: call(this: Self, __ptr: *mut ConsumedPreparseData) = Self::call::<(), (), ()>);

rt::forward!(default_delete<MetricRecorderAdapter> as Call_2<*mut MetricRecorderAdapter, (), (), ()>: call(this: Self, __ptr: *mut MetricRecorderAdapter) = Self::call::<(), (), ()>);

rt::forward!(default_delete<cpp_heap::CppHeap> as Call_2<*mut cpp_heap::CppHeap, (), (), ()>: call(this: Self, __ptr: *mut cpp_heap::CppHeap) = Self::call::<(), (), ()>);

rt::forward!(default_delete<TemporaryObjectsTracker> as Call_2<*mut TemporaryObjectsTracker, (), (), ()>: call(this: Self, __ptr: *mut TemporaryObjectsTracker) = Self::call::<(), (), ()>);

rt::forward!(default_delete<DebugPropertyIterator> as Call_2<*mut DebugPropertyIterator, (), (), ()>: call(this: Self, __ptr: *mut DebugPropertyIterator) = Self::call::<(), (), ()>);

rt::forward!(default_delete<DebugScopeIterator> as Call_2<*mut DebugScopeIterator, (), (), ()>: call(this: Self, __ptr: *mut DebugScopeIterator) = Self::call::<(), (), ()>);

rt::forward!(default_delete<DisplayNamesInternal> as Call_2<*mut DisplayNamesInternal, (), (), ()>: call(this: Self, __ptr: *mut DisplayNamesInternal) = Self::call::<(), (), ()>);

rt::forward!(default_delete<FinalizationRegistryCleanupTask> as Call_2<*mut FinalizationRegistryCleanupTask, (), (), ()>: call(this: Self, __ptr: *mut FinalizationRegistryCleanupTask) = Self::call::<(), (), ()>);

rt::forward!(default_delete<GlobalSafepointInterruptTask> as Call_2<*mut GlobalSafepointInterruptTask, (), (), ()>: call(this: Self, __ptr: *mut GlobalSafepointInterruptTask) = Self::call::<(), (), ()>);

rt::forward!(default_delete<AllocationTrackerForDebugging> as Call_2<*mut AllocationTrackerForDebugging, (), (), ()>: call(this: Self, __ptr: *mut AllocationTrackerForDebugging) = Self::call::<(), (), ()>);

rt::forward!(default_delete<HeapEntriesAllocator> as Call_2<*mut HeapEntriesAllocator, (), (), ()>: call(this: Self, __ptr: *mut HeapEntriesAllocator) = Self::call::<(), (), ()>);

rt::forward!(default_delete<HeapObjectsFilter> as Call_2<*mut HeapObjectsFilter, (), (), ()>: call(this: Self, __ptr: *mut HeapObjectsFilter) = Self::call::<(), (), ()>);

rt::forward!(default_delete<HeapProfiler> as Call_2<*mut HeapProfiler, (), (), ()>: call(this: Self, __ptr: *mut HeapProfiler) = Self::call::<(), (), ()>);

rt::forward!(default_delete<HeapProfilerNativeMoveListener> as Call_2<*mut HeapProfilerNativeMoveListener, (), (), ()>: call(this: Self, __ptr: *mut HeapProfilerNativeMoveListener) = Self::call::<(), (), ()>);

rt::forward!(default_delete<HeartbeatTask> as Call_2<*mut HeartbeatTask, (), (), ()>: call(this: Self, __ptr: *mut HeartbeatTask) = Self::call::<(), (), ()>);

rt::forward!(default_delete<CanonicalHandlesMap> as Call_2<*mut CanonicalHandlesMap, (), (), ()>: call(this: Self, __ptr: *mut CanonicalHandlesMap) = Self::call::<(), (), ()>);

rt::forward!(default_delete<IncrementalMarkingJobTask> as Call_2<*mut IncrementalMarkingJobTask, (), (), ()>: call(this: Self, __ptr: *mut IncrementalMarkingJobTask) = Self::call::<(), (), ()>);

rt::forward!(default_delete<JitLogger> as Call_2<*mut JitLogger, (), (), ()>: call(this: Self, __ptr: *mut JitLogger) = Self::call::<(), (), ()>);

rt::forward!(default_delete<LimitBasedMemoryReducerTimerTask> as Call_2<*mut LimitBasedMemoryReducerTimerTask, (), (), ()>: call(this: Self, __ptr: *mut LimitBasedMemoryReducerTimerTask) = Self::call::<(), (), ()>);

rt::forward!(default_delete<LimitBasedMemoryReducer> as Call_2<*mut LimitBasedMemoryReducer, (), (), ()>: call(this: Self, __ptr: *mut LimitBasedMemoryReducer) = Self::call::<(), (), ()>);

rt::forward!(default_delete<LowLevelLogger> as Call_2<*mut LowLevelLogger, (), (), ()>: call(this: Self, __ptr: *mut LowLevelLogger) = Self::call::<(), (), ()>);

rt::forward!(default_delete<MainMarkingVisitor> as Call_2<*mut MainMarkingVisitor, (), (), ()>: call(this: Self, __ptr: *mut MainMarkingVisitor) = Self::call::<(), (), ()>);

rt::forward!(default_delete<ReleasePooledChunksTask> as Call_2<*mut ReleasePooledChunksTask, (), (), ()>: call(this: Self, __ptr: *mut ReleasePooledChunksTask) = Self::call::<(), (), ()>);

rt::forward!(default_delete<MemoryPressureInterruptTask> as Call_2<*mut MemoryPressureInterruptTask, (), (), ()>: call(this: Self, __ptr: *mut MemoryPressureInterruptTask) = Self::call::<(), (), ()>);

rt::forward!(default_delete<MemoryReducerTimerTask> as Call_2<*mut MemoryReducerTimerTask, (), (), ()>: call(this: Self, __ptr: *mut MemoryReducerTimerTask) = Self::call::<(), (), ()>);

rt::forward!(default_delete<MemoryReducer> as Call_2<*mut MemoryReducer, (), (), ()>: call(this: Self, __ptr: *mut MemoryReducer) = Self::call::<(), (), ()>);

rt::forward!(default_delete<MemoryReducerBase> as Call_2<*mut MemoryReducerBase, (), (), ()>: call(this: Self, __ptr: *mut MemoryReducerBase) = Self::call::<(), (), ()>);

rt::forward!(default_delete<MinorGCHeapGrowing> as Call_2<*mut MinorGCHeapGrowing, (), (), ()>: call(this: Self, __ptr: *mut MinorGCHeapGrowing) = Self::call::<(), (), ()>);

rt::forward!(default_delete<MinorGCJobTask> as Call_2<*mut MinorGCJobTask, (), (), ()>: call(this: Self, __ptr: *mut MinorGCJobTask) = Self::call::<(), (), ()>);

rt::forward!(default_delete<NewLargeObjectSpace> as Call_2<*mut NewLargeObjectSpace, (), (), ()>: call(this: Self, __ptr: *mut NewLargeObjectSpace) = Self::call::<(), (), ()>);

rt::forward!(default_delete<ObjectIterator> as Call_2<*mut ObjectIterator, (), (), ()>: call(this: Self, __ptr: *mut ObjectIterator) = Self::call::<(), (), ()>);

rt::forward!(default_delete<OldLargeObjectSpace> as Call_2<*mut OldLargeObjectSpace, (), (), ()>: call(this: Self, __ptr: *mut OldLargeObjectSpace) = Self::call::<(), (), ()>);

rt::forward!(default_delete<OldSpace> as Call_2<*mut OldSpace, (), (), ()>: call(this: Self, __ptr: *mut OldSpace) = Self::call::<(), (), ()>);

rt::forward!(default_delete<OnHeapConsumedPreparseData> as Call_2<*mut OnHeapConsumedPreparseData, (), (), ()>: call(this: Self, __ptr: *mut OnHeapConsumedPreparseData) = Self::call::<(), (), ()>);

rt::forward!(default_delete<OptimizedCompilationJob> as Call_2<*mut OptimizedCompilationJob, (), (), ()>: call(this: Self, __ptr: *mut OptimizedCompilationJob) = Self::call::<(), (), ()>);

rt::forward!(default_delete<PagedNewSpace> as Call_2<*mut PagedNewSpace, (), (), ()>: call(this: Self, __ptr: *mut PagedNewSpace) = Self::call::<(), (), ()>);

rt::forward!(default_delete<PagedSpaceAllocatorPolicy> as Call_2<*mut PagedSpaceAllocatorPolicy, (), (), ()>: call(this: Self, __ptr: *mut PagedSpaceAllocatorPolicy) = Self::call::<(), (), ()>);

rt::forward!(default_delete<PerfBasicLogger> as Call_2<*mut PerfBasicLogger, (), (), ()>: call(this: Self, __ptr: *mut PerfBasicLogger) = Self::call::<(), (), ()>);

rt::forward!(default_delete<PerfJitLogger> as Call_2<*mut PerfJitLogger, (), (), ()>: call(this: Self, __ptr: *mut PerfJitLogger) = Self::call::<(), (), ()>);

rt::forward!(default_delete<PluralRulesInternal> as Call_2<*mut PluralRulesInternal, (), (), ()>: call(this: Self, __ptr: *mut PluralRulesInternal) = Self::call::<(), (), ()>);

rt::forward!(default_delete<Profiler> as Call_2<*mut Profiler, (), (), ()>: call(this: Self, __ptr: *mut Profiler) = Self::call::<(), (), ()>);

rt::forward!(default_delete<ProfilerCodeObserver> as Call_2<*mut ProfilerCodeObserver, (), (), ()>: call(this: Self, __ptr: *mut ProfilerCodeObserver) = Self::call::<(), (), ()>);

rt::forward!(default_delete<ProfilerEventsProcessor> as Call_2<*mut ProfilerEventsProcessor, (), (), ()>: call(this: Self, __ptr: *mut ProfilerEventsProcessor) = Self::call::<(), (), ()>);

rt::forward!(default_delete<ProfilerListener> as Call_2<*mut ProfilerListener, (), (), ()>: call(this: Self, __ptr: *mut ProfilerListener) = Self::call::<(), (), ()>);

rt::forward!(default_delete<ResolveAsyncWaiterPromisesTask> as Call_2<*mut ResolveAsyncWaiterPromisesTask, (), (), ()>: call(this: Self, __ptr: *mut ResolveAsyncWaiterPromisesTask) = Self::call::<(), (), ()>);

rt::forward!(default_delete<SamplingThread> as Call_2<*mut SamplingThread, (), (), ()>: call(this: Self, __ptr: *mut SamplingThread) = Self::call::<(), (), ()>);

rt::forward!(default_delete<SemiSpaceNewSpace> as Call_2<*mut SemiSpaceNewSpace, (), (), ()>: call(this: Self, __ptr: *mut SemiSpaceNewSpace) = Self::call::<(), (), ()>);

rt::forward!(default_delete<SharedLargeObjectSpace> as Call_2<*mut SharedLargeObjectSpace, (), (), ()>: call(this: Self, __ptr: *mut SharedLargeObjectSpace) = Self::call::<(), (), ()>);

rt::forward!(default_delete<SharedReadOnlySpace> as Call_2<*mut SharedReadOnlySpace, (), (), ()>: call(this: Self, __ptr: *mut SharedReadOnlySpace) = Self::call::<(), (), ()>);

rt::forward!(default_delete<SharedSpace> as Call_2<*mut SharedSpace, (), (), ()>: call(this: Self, __ptr: *mut SharedSpace) = Self::call::<(), (), ()>);

rt::forward!(default_delete<SharedTrustedLargeObjectSpace> as Call_2<*mut SharedTrustedLargeObjectSpace, (), (), ()>: call(this: Self, __ptr: *mut SharedTrustedLargeObjectSpace) = Self::call::<(), (), ()>);

rt::forward!(default_delete<SharedTrustedSpace> as Call_2<*mut SharedTrustedSpace, (), (), ()>: call(this: Self, __ptr: *mut SharedTrustedSpace) = Self::call::<(), (), ()>);

rt::forward!(default_delete<Space> as Call_2<*mut Space, (), (), ()>: call(this: Self, __ptr: *mut Space) = Self::call::<(), (), ()>);

rt::forward!(default_delete<StickySpace> as Call_2<*mut StickySpace, (), (), ()>: call(this: Self, __ptr: *mut StickySpace) = Self::call::<(), (), ()>);

rt::forward!(default_delete<StressConcurrentAllocationTask> as Call_2<*mut StressConcurrentAllocationTask, (), (), ()>: call(this: Self, __ptr: *mut StressConcurrentAllocationTask) = Self::call::<(), (), ()>);

rt::forward!(default_delete<TaskOnContextDispose> as Call_2<*mut TaskOnContextDispose, (), (), ()>: call(this: Self, __ptr: *mut TaskOnContextDispose) = Self::call::<(), (), ()>);

rt::forward!(default_delete<Ticker> as Call_2<*mut Ticker, (), (), ()>: call(this: Self, __ptr: *mut Ticker) = Self::call::<(), (), ()>);

rt::forward!(default_delete<TrustedLargeObjectSpace> as Call_2<*mut TrustedLargeObjectSpace, (), (), ()>: call(this: Self, __ptr: *mut TrustedLargeObjectSpace) = Self::call::<(), (), ()>);

rt::forward!(default_delete<TrustedSpace> as Call_2<*mut TrustedSpace, (), (), ()>: call(this: Self, __ptr: *mut TrustedSpace) = Self::call::<(), (), ()>);

rt::forward!(default_delete<TurbofanCompilationJob> as Call_2<*mut TurbofanCompilationJob, (), (), ()>: call(this: Self, __ptr: *mut TurbofanCompilationJob) = Self::call::<(), (), ()>);

rt::forward!(default_delete<TypedSlots> as Call_2<*mut TypedSlots, (), (), ()>: call(this: Self, __ptr: *mut TypedSlots) = Self::call::<(), (), ()>);

rt::forward!(default_delete<UnifiedHeapMarker> as Call_2<*mut UnifiedHeapMarker, (), (), ()>: call(this: Self, __ptr: *mut UnifiedHeapMarker) = Self::call::<(), (), ()>);

rt::forward!(default_delete<UnoptimizedCompilationJob> as Call_2<*mut UnoptimizedCompilationJob, (), (), ()>: call(this: Self, __ptr: *mut UnoptimizedCompilationJob) = Self::call::<(), (), ()>);

rt::forward!(default_delete<UnreachableObjectsFilter> as Call_2<*mut UnreachableObjectsFilter, (), (), ()>: call(this: Self, __ptr: *mut UnreachableObjectsFilter) = Self::call::<(), (), ()>);

rt::forward!(default_delete<UpdatingItem> as Call_2<*mut UpdatingItem, (), (), ()>: call(this: Self, __ptr: *mut UpdatingItem) = Self::call::<(), (), ()>);

rt::forward!(default_delete<Utf16CharacterStream> as Call_2<*mut Utf16CharacterStream, (), (), ()>: call(this: Self, __ptr: *mut Utf16CharacterStream) = Self::call::<(), (), ()>);

rt::forward!(default_delete<YoungGenerationMarkingVisitor<{ YoungGenerationMarkingVisitationMode::Parallel as i32 }>> as Call_2<*mut YoungGenerationMarkingVisitor<{ YoungGenerationMarkingVisitationMode::Parallel as i32 }>, (), (), ()>: call(this: Self, __ptr: *mut YoungGenerationMarkingVisitor<{ YoungGenerationMarkingVisitationMode::Parallel as i32 }>) = Self::call::<(), (), ()>);

rt::forward!(default_delete<ZoneConsumedPreparseData> as Call_2<*mut ZoneConsumedPreparseData, (), (), ()>: call(this: Self, __ptr: *mut ZoneConsumedPreparseData) = Self::call::<(), (), ()>);

rt::forward!(default_delete<CodeAssemblerTurboshaftCompilationJob> as Call_2<*mut CodeAssemblerTurboshaftCompilationJob, (), (), ()>: call(this: Self, __ptr: *mut CodeAssemblerTurboshaftCompilationJob) = Self::call::<(), (), ()>);

rt::forward!(default_delete<CodeGenerator> as Call_2<*mut CodeGenerator, (), (), ()>: call(this: Self, __ptr: *mut CodeGenerator) = Self::call::<(), (), ()>);

rt::forward!(default_delete<PipelineCompilationJob> as Call_2<*mut PipelineCompilationJob, (), (), ()>: call(this: Self, __ptr: *mut PipelineCompilationJob) = Self::call::<(), (), ()>);

rt::forward!(default_delete<TurboshaftAssemblerBuiltinCompilationJob> as Call_2<*mut TurboshaftAssemblerBuiltinCompilationJob, (), (), ()>: call(this: Self, __ptr: *mut TurboshaftAssemblerBuiltinCompilationJob) = Self::call::<(), (), ()>);

rt::forward!(default_delete<WasmTurboshaftWrapperCompilationJob> as Call_2<*mut WasmTurboshaftWrapperCompilationJob, (), (), ()>: call(this: Self, __ptr: *mut WasmTurboshaftWrapperCompilationJob) = Self::call::<(), (), ()>);

rt::forward!(default_delete<TurboshaftCompilationJob> as Call_2<*mut TurboshaftCompilationJob, (), (), ()>: call(this: Self, __ptr: *mut TurboshaftCompilationJob) = Self::call::<(), (), ()>);

rt::forward!(default_delete<InterpreterCompilationJob> as Call_2<*mut InterpreterCompilationJob, (), (), ()>: call(this: Self, __ptr: *mut InterpreterCompilationJob) = Self::call::<(), (), ()>);

rt::forward!(default_delete<MaglevCompilationJob> as Call_2<*mut MaglevCompilationJob, (), (), ()>: call(this: Self, __ptr: *mut MaglevCompilationJob) = Self::call::<(), (), ()>);

impl<T: Copy> Call_2<*mut DelayedEvent<T>, (), (), ()> for default_delete<DelayedEvent<T>> {
    #[inline(always)]
    unsafe fn call(this: Self, __ptr: *mut DelayedEvent<T>) {
        default_delete::<DelayedEvent<T>>::call::<(), (), ()>(this, __ptr)
    }
}

rt::forward!(default_delete<DelayedEventBase> as Call_2<*mut DelayedEventBase, (), (), ()>: call(this: Self, __ptr: *mut DelayedEventBase) = Self::call::<(), (), ()>);

rt::forward!(default_delete<RegExpMacroAssembler> as Call_2<*mut RegExpMacroAssembler, (), (), ()>: call(this: Self, __ptr: *mut RegExpMacroAssembler) = Self::call::<(), (), ()>);

rt::forward!(default_delete<CallMoreFunctionsCanBeSerializedCallback> as Call_2<*mut CallMoreFunctionsCanBeSerializedCallback, (), (), ()>: call(this: Self, __ptr: *mut CallMoreFunctionsCanBeSerializedCallback) = Self::call::<(), (), ()>);

rt::forward!(default_delete<ClearWeakScriptHandleTask> as Call_2<*mut ClearWeakScriptHandleTask, (), (), ()>: call(this: Self, __ptr: *mut ClearWeakScriptHandleTask) = Self::call::<(), (), ()>);

rt::forward!(default_delete<WasmGCForegroundTask> as Call_2<*mut WasmGCForegroundTask, (), (), ()>: call(this: Self, __ptr: *mut WasmGCForegroundTask) = Self::call::<(), (), ()>);

rt::forward!(default_delete<CompilationStateCallback> as Call_2<*mut CompilationStateCallback, (), (), ()>: call(this: Self, __ptr: *mut CompilationStateCallback) = Self::call::<(), (), ()>);

rt::forward!(default_delete<CompileStep> as Call_2<*mut CompileStep, (), (), ()>: call(this: Self, __ptr: *mut CompileStep) = Self::call::<(), (), ()>);

rt::forward!(default_delete<AsyncCompileJobCompileTask> as Call_2<*mut AsyncCompileJobCompileTask, (), (), ()>: call(this: Self, __ptr: *mut AsyncCompileJobCompileTask) = Self::call::<(), (), ()>);

rt::forward!(default_delete<AsyncStreamingProcessor> as Call_2<*mut AsyncStreamingProcessor, (), (), ()>: call(this: Self, __ptr: *mut AsyncStreamingProcessor) = Self::call::<(), (), ()>);

rt::forward!(default_delete<CompilationEventCallback> as Call_2<*mut CompilationEventCallback, (), (), ()>: call(this: Self, __ptr: *mut CompilationEventCallback) = Self::call::<(), (), ()>);

rt::forward!(default_delete<InstantiationResultResolver> as Call_2<*mut InstantiationResultResolver, (), (), ()>: call(this: Self, __ptr: *mut InstantiationResultResolver) = Self::call::<(), (), ()>);

rt::forward!(default_delete<ModuleDecoderImpl> as Call_2<*mut ModuleDecoderImpl, (), (), ()>: call(this: Self, __ptr: *mut ModuleDecoderImpl) = Self::call::<(), (), ()>);

rt::forward!(default_delete<OffsetsProvider> as Call_2<*mut OffsetsProvider, (), (), ()>: call(this: Self, __ptr: *mut OffsetsProvider) = Self::call::<(), (), ()>);

rt::forward!(default_delete<DecodeFunctionBody> as Call_2<*mut DecodeFunctionBody, (), (), ()>: call(this: Self, __ptr: *mut DecodeFunctionBody) = Self::call::<(), (), ()>);

rt::forward!(default_delete<DecodeFunctionLength> as Call_2<*mut DecodeFunctionLength, (), (), ()>: call(this: Self, __ptr: *mut DecodeFunctionLength) = Self::call::<(), (), ()>);

rt::forward!(default_delete<DecodeNumberOfFunctions> as Call_2<*mut DecodeNumberOfFunctions, (), (), ()>: call(this: Self, __ptr: *mut DecodeNumberOfFunctions) = Self::call::<(), (), ()>);

rt::forward!(default_delete<DecodeSectionID> as Call_2<*mut DecodeSectionID, (), (), ()>: call(this: Self, __ptr: *mut DecodeSectionID) = Self::call::<(), (), ()>);

rt::forward!(default_delete<DecodeSectionLength> as Call_2<*mut DecodeSectionLength, (), (), ()>: call(this: Self, __ptr: *mut DecodeSectionLength) = Self::call::<(), (), ()>);

rt::forward!(default_delete<DecodeSectionPayload> as Call_2<*mut DecodeSectionPayload, (), (), ()>: call(this: Self, __ptr: *mut DecodeSectionPayload) = Self::call::<(), (), ()>);

rt::forward!(default_delete<DecodingState> as Call_2<*mut DecodingState, (), (), ()>: call(this: Self, __ptr: *mut DecodingState) = Self::call::<(), (), ()>);

rt::forward!(default_delete<StreamingDecoder> as Call_2<*mut StreamingDecoder, (), (), ()>: call(this: Self, __ptr: *mut StreamingDecoder) = Self::call::<(), (), ()>);

rt::forward!(default_delete<StreamingProcessor> as Call_2<*mut StreamingProcessor, (), (), ()>: call(this: Self, __ptr: *mut StreamingProcessor) = Self::call::<(), (), ()>);

rt::forward!(default_delete<LogCodesTask> as Call_2<*mut LogCodesTask, (), (), ()>: call(this: Self, __ptr: *mut LogCodesTask) = Self::call::<(), (), ()>);

rt::forward!(default_delete<default_platform::DefaultPlatform> as Call_2<*mut default_platform::DefaultPlatform, (), (), ()>: call(this: Self, __ptr: *mut default_platform::DefaultPlatform) = Self::call::<(), (), ()>);

rt::forward!(default_delete<DefaultWorkerThreadsTaskRunnerWorkerThread> as Call_2<*mut DefaultWorkerThreadsTaskRunnerWorkerThread, (), (), ()>: call(this: Self, __ptr: *mut DefaultWorkerThreadsTaskRunnerWorkerThread) = Self::call::<(), (), ()>);

rt::forward!(default_delete<Sampler> as Call_2<*mut Sampler, (), (), ()>: call(this: Self, __ptr: *mut Sampler) = Self::call::<(), (), ()>);

rt::forward!(default_delete<Notification> as Call_2<*mut Notification, (), (), ()>: call(this: Self, __ptr: *mut Notification) = Self::call::<(), (), ()>);

rt::forward!(default_delete<PreSerialized> as Call_2<*mut PreSerialized, (), (), ()>: call(this: Self, __ptr: *mut PreSerialized) = Self::call::<(), (), ()>);

rt::forward!(default_delete<ProtocolError> as Call_2<*mut ProtocolError, (), (), ()>: call(this: Self, __ptr: *mut ProtocolError) = Self::call::<(), (), ()>);

rt::forward!(default_delete<Response> as Call_2<*mut Response, (), (), ()>: call(this: Self, __ptr: *mut Response) = Self::call::<(), (), ()>);

rt::forward!(default_delete<DeferredMessage> as Call_2<*mut DeferredMessage, (), (), ()>: call(this: Self, __ptr: *mut DeferredMessage) = Self::call::<(), (), ()>);

rt::forward!(default_delete<DomainDispatcher> as Call_2<*mut DomainDispatcher, (), (), ()>: call(this: Self, __ptr: *mut DomainDispatcher) = Self::call::<(), (), ()>);

rt::forward!(default_delete<IncomingDeferredMessage> as Call_2<*mut IncomingDeferredMessage, (), (), ()>: call(this: Self, __ptr: *mut IncomingDeferredMessage) = Self::call::<(), (), ()>);

rt::forward!(default_delete<OutgoingDeferredMessage> as Call_2<*mut OutgoingDeferredMessage, (), (), ()>: call(this: Self, __ptr: *mut OutgoingDeferredMessage) = Self::call::<(), (), ()>);

rt::forward!(default_delete<ParserHandler> as Call_2<*mut ParserHandler, (), (), ()>: call(this: Self, __ptr: *mut ParserHandler) = Self::call::<(), (), ()>);

rt::forward!(default_delete<Serializable> as Call_2<*mut Serializable, (), (), ()>: call(this: Self, __ptr: *mut Serializable) = Self::call::<(), (), ()>);

rt::forward!(default_delete<BigIntMirror> as Call_2<*mut BigIntMirror, (), (), ()>: call(this: Self, __ptr: *mut BigIntMirror) = Self::call::<(), (), ()>);

impl<T: Copy> Call_2<*mut EvaluateCallbackWrapper<T>, (), (), ()> for default_delete<EvaluateCallbackWrapper<T>> {
    #[inline(always)]
    unsafe fn call(this: Self, __ptr: *mut EvaluateCallbackWrapper<T>) {
        default_delete::<EvaluateCallbackWrapper<T>>::call::<(), (), ()>(this, __ptr)
    }
}

rt::forward!(default_delete<FunctionMirror> as Call_2<*mut FunctionMirror, (), (), ()>: call(this: Self, __ptr: *mut FunctionMirror) = Self::call::<(), (), ()>);

rt::forward!(default_delete<LocationMirror> as Call_2<*mut LocationMirror, (), (), ()>: call(this: Self, __ptr: *mut LocationMirror) = Self::call::<(), (), ()>);

rt::forward!(default_delete<NumberMirror> as Call_2<*mut NumberMirror, (), (), ()>: call(this: Self, __ptr: *mut NumberMirror) = Self::call::<(), (), ()>);

rt::forward!(default_delete<ObjectMirror> as Call_2<*mut ObjectMirror, (), (), ()>: call(this: Self, __ptr: *mut ObjectMirror) = Self::call::<(), (), ()>);

rt::forward!(default_delete<PrimitiveValueMirror> as Call_2<*mut PrimitiveValueMirror, (), (), ()>: call(this: Self, __ptr: *mut PrimitiveValueMirror) = Self::call::<(), (), ()>);

rt::forward!(default_delete<SymbolMirror> as Call_2<*mut SymbolMirror, (), (), ()>: call(this: Self, __ptr: *mut SymbolMirror) = Self::call::<(), (), ()>);

rt::forward!(default_delete<ContextCollectedCallbacks> as Call_2<*mut ContextCollectedCallbacks, (), (), ()>: call(this: Self, __ptr: *mut ContextCollectedCallbacks) = Self::call::<(), (), ()>);

rt::forward!(default_delete<V8ConsoleAgentImpl> as Call_2<*mut V8ConsoleAgentImpl, (), (), ()>: call(this: Self, __ptr: *mut V8ConsoleAgentImpl) = Self::call::<(), (), ()>);

rt::forward!(default_delete<V8Debugger> as Call_2<*mut V8Debugger, (), (), ()>: call(this: Self, __ptr: *mut V8Debugger) = Self::call::<(), (), ()>);

rt::forward!(default_delete<V8DebuggerAgentImpl> as Call_2<*mut V8DebuggerAgentImpl, (), (), ()>: call(this: Self, __ptr: *mut V8DebuggerAgentImpl) = Self::call::<(), (), ()>);

rt::forward!(default_delete<V8HeapProfilerAgentImpl> as Call_2<*mut V8HeapProfilerAgentImpl, (), (), ()>: call(this: Self, __ptr: *mut V8HeapProfilerAgentImpl) = Self::call::<(), (), ()>);

rt::forward!(default_delete<V8ProfilerAgentImpl> as Call_2<*mut V8ProfilerAgentImpl, (), (), ()>: call(this: Self, __ptr: *mut V8ProfilerAgentImpl) = Self::call::<(), (), ()>);

rt::forward!(default_delete<V8RuntimeAgentImpl> as Call_2<*mut V8RuntimeAgentImpl, (), (), ()>: call(this: Self, __ptr: *mut V8RuntimeAgentImpl) = Self::call::<(), (), ()>);

rt::forward!(default_delete<V8SchemaAgentImpl> as Call_2<*mut V8SchemaAgentImpl, (), (), ()>: call(this: Self, __ptr: *mut V8SchemaAgentImpl) = Self::call::<(), (), ()>);

rt::forward!(default_delete<ValueMirror> as Call_2<*mut ValueMirror, (), (), ()>: call(this: Self, __ptr: *mut ValueMirror) = Self::call::<(), (), ()>);

rt::forward!(default_delete<BinaryValue> as Call_2<*mut BinaryValue, (), (), ()>: call(this: Self, __ptr: *mut BinaryValue) = Self::call::<(), (), ()>);

rt::forward!(default_delete<ConsoleMessage> as Call_2<*mut ConsoleMessage, (), (), ()>: call(this: Self, __ptr: *mut ConsoleMessage) = Self::call::<(), (), ()>);

rt::forward!(default_delete<DomainDispatcherImpl> as Call_2<*mut DomainDispatcherImpl, (), (), ()>: call(this: Self, __ptr: *mut DomainDispatcherImpl) = Self::call::<(), (), ()>);

rt::forward!(default_delete<Debugger::BreakLocation> as Call_2<*mut Debugger::BreakLocation, (), (), ()>: call(this: Self, __ptr: *mut Debugger::BreakLocation) = Self::call::<(), (), ()>);

rt::forward!(default_delete<CallFrame> as Call_2<*mut CallFrame, (), (), ()>: call(this: Self, __ptr: *mut CallFrame) = Self::call::<(), (), ()>);

rt::forward!(default_delete<DebugSymbols> as Call_2<*mut DebugSymbols, (), (), ()>: call(this: Self, __ptr: *mut DebugSymbols) = Self::call::<(), (), ()>);

rt::forward!(default_delete<Debugger::DomainDispatcherImpl> as Call_2<*mut Debugger::DomainDispatcherImpl, (), (), ()>: call(this: Self, __ptr: *mut Debugger::DomainDispatcherImpl) = Self::call::<(), (), ()>);

rt::forward!(default_delete<Debugger::Location> as Call_2<*mut Debugger::Location, (), (), ()>: call(this: Self, __ptr: *mut Debugger::Location) = Self::call::<(), (), ()>);

rt::forward!(default_delete<LocationRange> as Call_2<*mut LocationRange, (), (), ()>: call(this: Self, __ptr: *mut LocationRange) = Self::call::<(), (), ()>);

rt::forward!(default_delete<ResolvedBreakpoint> as Call_2<*mut ResolvedBreakpoint, (), (), ()>: call(this: Self, __ptr: *mut ResolvedBreakpoint) = Self::call::<(), (), ()>);

rt::forward!(default_delete<Debugger::Scope> as Call_2<*mut Debugger::Scope, (), (), ()>: call(this: Self, __ptr: *mut Debugger::Scope) = Self::call::<(), (), ()>);

rt::forward!(default_delete<ScriptPosition> as Call_2<*mut ScriptPosition, (), (), ()>: call(this: Self, __ptr: *mut ScriptPosition) = Self::call::<(), (), ()>);

rt::forward!(default_delete<Debugger::SearchMatch> as Call_2<*mut Debugger::SearchMatch, (), (), ()>: call(this: Self, __ptr: *mut Debugger::SearchMatch) = Self::call::<(), (), ()>);

rt::forward!(default_delete<WasmDisassemblyChunk> as Call_2<*mut WasmDisassemblyChunk, (), (), ()>: call(this: Self, __ptr: *mut WasmDisassemblyChunk) = Self::call::<(), (), ()>);

rt::forward!(default_delete<DictionaryValue> as Call_2<*mut DictionaryValue, (), (), ()>: call(this: Self, __ptr: *mut DictionaryValue) = Self::call::<(), (), ()>);

rt::forward!(default_delete<FundamentalValue> as Call_2<*mut FundamentalValue, (), (), ()>: call(this: Self, __ptr: *mut FundamentalValue) = Self::call::<(), (), ()>);

rt::forward!(default_delete<CollectGarbageCallback> as Call_2<*mut CollectGarbageCallback, (), (), ()>: call(this: Self, __ptr: *mut CollectGarbageCallback) = Self::call::<(), (), ()>);

rt::forward!(default_delete<TakeHeapSnapshotCallback> as Call_2<*mut TakeHeapSnapshotCallback, (), (), ()>: call(this: Self, __ptr: *mut TakeHeapSnapshotCallback) = Self::call::<(), (), ()>);

rt::forward!(default_delete<CollectGarbageCallbackImpl> as Call_2<*mut CollectGarbageCallbackImpl, (), (), ()>: call(this: Self, __ptr: *mut CollectGarbageCallbackImpl) = Self::call::<(), (), ()>);

rt::forward!(default_delete<crate::gen_::src::inspector::protocol::HeapProfiler::DomainDispatcherImpl> as Call_2<*mut crate::gen_::src::inspector::protocol::HeapProfiler::DomainDispatcherImpl, (), (), ()>: call(this: Self, __ptr: *mut crate::gen_::src::inspector::protocol::HeapProfiler::DomainDispatcherImpl) = Self::call::<(), (), ()>);

rt::forward!(default_delete<SamplingHeapProfile> as Call_2<*mut SamplingHeapProfile, (), (), ()>: call(this: Self, __ptr: *mut SamplingHeapProfile) = Self::call::<(), (), ()>);

rt::forward!(default_delete<SamplingHeapProfileNode> as Call_2<*mut SamplingHeapProfileNode, (), (), ()>: call(this: Self, __ptr: *mut SamplingHeapProfileNode) = Self::call::<(), (), ()>);

rt::forward!(default_delete<SamplingHeapProfileSample> as Call_2<*mut SamplingHeapProfileSample, (), (), ()>: call(this: Self, __ptr: *mut SamplingHeapProfileSample) = Self::call::<(), (), ()>);

rt::forward!(default_delete<TakeHeapSnapshotCallbackImpl> as Call_2<*mut TakeHeapSnapshotCallbackImpl, (), (), ()>: call(this: Self, __ptr: *mut TakeHeapSnapshotCallbackImpl) = Self::call::<(), (), ()>);

rt::forward!(default_delete<ListValue> as Call_2<*mut ListValue, (), (), ()>: call(this: Self, __ptr: *mut ListValue) = Self::call::<(), (), ()>);

rt::forward!(default_delete<Protocol::Object> as Call_2<*mut Protocol::Object, (), (), ()>: call(this: Self, __ptr: *mut Protocol::Object) = Self::call::<(), (), ()>);

rt::forward!(default_delete<CoverageRange> as Call_2<*mut CoverageRange, (), (), ()>: call(this: Self, __ptr: *mut CoverageRange) = Self::call::<(), (), ()>);

rt::forward!(default_delete<crate::gen_::src::inspector::protocol::Profiler::DomainDispatcherImpl> as Call_2<*mut crate::gen_::src::inspector::protocol::Profiler::DomainDispatcherImpl, (), (), ()>: call(this: Self, __ptr: *mut crate::gen_::src::inspector::protocol::Profiler::DomainDispatcherImpl) = Self::call::<(), (), ()>);

rt::forward!(default_delete<FunctionCoverage> as Call_2<*mut FunctionCoverage, (), (), ()>: call(this: Self, __ptr: *mut FunctionCoverage) = Self::call::<(), (), ()>);

rt::forward!(default_delete<PositionTickInfo> as Call_2<*mut PositionTickInfo, (), (), ()>: call(this: Self, __ptr: *mut PositionTickInfo) = Self::call::<(), (), ()>);

rt::forward!(default_delete<Profile> as Call_2<*mut Profile, (), (), ()>: call(this: Self, __ptr: *mut Profile) = Self::call::<(), (), ()>);

rt::forward!(default_delete<ProfileNode> as Call_2<*mut ProfileNode, (), (), ()>: call(this: Self, __ptr: *mut ProfileNode) = Self::call::<(), (), ()>);

rt::forward!(default_delete<ScriptCoverage> as Call_2<*mut ScriptCoverage, (), (), ()>: call(this: Self, __ptr: *mut ScriptCoverage) = Self::call::<(), (), ()>);

rt::forward!(default_delete<AwaitPromiseCallbackImpl> as Call_2<*mut AwaitPromiseCallbackImpl, (), (), ()>: call(this: Self, __ptr: *mut AwaitPromiseCallbackImpl) = Self::call::<(), (), ()>);

rt::forward!(default_delete<AwaitPromiseCallback> as Call_2<*mut AwaitPromiseCallback, (), (), ()>: call(this: Self, __ptr: *mut AwaitPromiseCallback) = Self::call::<(), (), ()>);

rt::forward!(default_delete<CallFunctionOnCallback> as Call_2<*mut CallFunctionOnCallback, (), (), ()>: call(this: Self, __ptr: *mut CallFunctionOnCallback) = Self::call::<(), (), ()>);

rt::forward!(default_delete<BackendEvaluateCallback> as Call_2<*mut BackendEvaluateCallback, (), (), ()>: call(this: Self, __ptr: *mut BackendEvaluateCallback) = Self::call::<(), (), ()>);

rt::forward!(default_delete<RunScriptCallback> as Call_2<*mut RunScriptCallback, (), (), ()>: call(this: Self, __ptr: *mut RunScriptCallback) = Self::call::<(), (), ()>);

rt::forward!(default_delete<TerminateExecutionCallback> as Call_2<*mut TerminateExecutionCallback, (), (), ()>: call(this: Self, __ptr: *mut TerminateExecutionCallback) = Self::call::<(), (), ()>);

rt::forward!(default_delete<CallArgument> as Call_2<*mut CallArgument, (), (), ()>: call(this: Self, __ptr: *mut CallArgument) = Self::call::<(), (), ()>);

rt::forward!(default_delete<Runtime::CallFrame> as Call_2<*mut Runtime::CallFrame, (), (), ()>: call(this: Self, __ptr: *mut Runtime::CallFrame) = Self::call::<(), (), ()>);

rt::forward!(default_delete<CallFunctionOnCallbackImpl> as Call_2<*mut CallFunctionOnCallbackImpl, (), (), ()>: call(this: Self, __ptr: *mut CallFunctionOnCallbackImpl) = Self::call::<(), (), ()>);

rt::forward!(default_delete<CustomPreview> as Call_2<*mut CustomPreview, (), (), ()>: call(this: Self, __ptr: *mut CustomPreview) = Self::call::<(), (), ()>);

rt::forward!(default_delete<DeepSerializedValue> as Call_2<*mut DeepSerializedValue, (), (), ()>: call(this: Self, __ptr: *mut DeepSerializedValue) = Self::call::<(), (), ()>);

rt::forward!(default_delete<Runtime::DomainDispatcherImpl> as Call_2<*mut Runtime::DomainDispatcherImpl, (), (), ()>: call(this: Self, __ptr: *mut Runtime::DomainDispatcherImpl) = Self::call::<(), (), ()>);

rt::forward!(default_delete<EntryPreview> as Call_2<*mut EntryPreview, (), (), ()>: call(this: Self, __ptr: *mut EntryPreview) = Self::call::<(), (), ()>);

rt::forward!(default_delete<EvaluateCallbackImpl> as Call_2<*mut EvaluateCallbackImpl, (), (), ()>: call(this: Self, __ptr: *mut EvaluateCallbackImpl) = Self::call::<(), (), ()>);

rt::forward!(default_delete<ExceptionDetails> as Call_2<*mut ExceptionDetails, (), (), ()>: call(this: Self, __ptr: *mut ExceptionDetails) = Self::call::<(), (), ()>);

rt::forward!(default_delete<ExecutionContextDescription> as Call_2<*mut ExecutionContextDescription, (), (), ()>: call(this: Self, __ptr: *mut ExecutionContextDescription) = Self::call::<(), (), ()>);

rt::forward!(default_delete<InternalPropertyDescriptor> as Call_2<*mut InternalPropertyDescriptor, (), (), ()>: call(this: Self, __ptr: *mut InternalPropertyDescriptor) = Self::call::<(), (), ()>);

rt::forward!(default_delete<ObjectPreview> as Call_2<*mut ObjectPreview, (), (), ()>: call(this: Self, __ptr: *mut ObjectPreview) = Self::call::<(), (), ()>);

rt::forward!(default_delete<PrivatePropertyDescriptor> as Call_2<*mut PrivatePropertyDescriptor, (), (), ()>: call(this: Self, __ptr: *mut PrivatePropertyDescriptor) = Self::call::<(), (), ()>);

rt::forward!(default_delete<Runtime::PropertyDescriptor> as Call_2<*mut Runtime::PropertyDescriptor, (), (), ()>: call(this: Self, __ptr: *mut Runtime::PropertyDescriptor) = Self::call::<(), (), ()>);

rt::forward!(default_delete<PropertyPreview> as Call_2<*mut PropertyPreview, (), (), ()>: call(this: Self, __ptr: *mut PropertyPreview) = Self::call::<(), (), ()>);

rt::forward!(default_delete<RemoteObject> as Call_2<*mut RemoteObject, (), (), ()>: call(this: Self, __ptr: *mut RemoteObject) = Self::call::<(), (), ()>);

rt::forward!(default_delete<RunScriptCallbackImpl> as Call_2<*mut RunScriptCallbackImpl, (), (), ()>: call(this: Self, __ptr: *mut RunScriptCallbackImpl) = Self::call::<(), (), ()>);

rt::forward!(default_delete<SerializationOptions> as Call_2<*mut SerializationOptions, (), (), ()>: call(this: Self, __ptr: *mut SerializationOptions) = Self::call::<(), (), ()>);

rt::forward!(default_delete<StackTrace> as Call_2<*mut StackTrace, (), (), ()>: call(this: Self, __ptr: *mut StackTrace) = Self::call::<(), (), ()>);

rt::forward!(default_delete<StackTraceId> as Call_2<*mut StackTraceId, (), (), ()>: call(this: Self, __ptr: *mut StackTraceId) = Self::call::<(), (), ()>);

rt::forward!(default_delete<TerminateExecutionCallbackImpl> as Call_2<*mut TerminateExecutionCallbackImpl, (), (), ()>: call(this: Self, __ptr: *mut TerminateExecutionCallbackImpl) = Self::call::<(), (), ()>);

rt::forward!(default_delete<Schema::Domain> as Call_2<*mut Schema::Domain, (), (), ()>: call(this: Self, __ptr: *mut Schema::Domain) = Self::call::<(), (), ()>);

rt::forward!(default_delete<Schema::DomainDispatcherImpl> as Call_2<*mut Schema::DomainDispatcherImpl, (), (), ()>: call(this: Self, __ptr: *mut Schema::DomainDispatcherImpl) = Self::call::<(), (), ()>);

rt::forward!(default_delete<StringValue> as Call_2<*mut StringValue, (), (), ()>: call(this: Self, __ptr: *mut StringValue) = Self::call::<(), (), ()>);

rt::forward!(default_delete<Protocol::Value> as Call_2<*mut Protocol::Value, (), (), ()>: call(this: Self, __ptr: *mut Protocol::Value) = Self::call::<(), (), ()>);

rt::forward!(default_delete<RegisterConfiguration> as Call_2<*const RegisterConfiguration, (), (), ()>: call(this: Self, __ptr: *const RegisterConfiguration) = Self::call_ptr_3);

rt::forward!(default_delete<CustomSpaceBase> as Call_2<*mut CustomSpaceBase, (), (), ()>: call(this: Self, __ptr: *mut CustomSpaceBase) = Self::call_custom_space_base);

rt::forward!(default_delete<heap::Heap> as Call_2<*mut heap::Heap, (), (), ()>: call(this: Self, __ptr: *mut heap::Heap) = Self::call_heap);

rt::forward!(default_delete<Visitor> as Call_2<*mut Visitor, (), (), ()>: call(this: Self, __ptr: *mut Visitor) = Self::call_visitor);

rt::forward!(default_delete<ConcurrentMarkingTask> as Call_2<*mut ConcurrentMarkingTask, (), (), ()>: call(this: Self, __ptr: *mut ConcurrentMarkingTask) = Self::call_concurrent_marking_task);

rt::forward!(default_delete<ConcurrentSweepTask> as Call_2<*mut ConcurrentSweepTask, (), (), ()>: call(this: Self, __ptr: *mut ConcurrentSweepTask) = Self::call_concurrent_sweep_task);

rt::forward!(default_delete<VerificationVisitor> as Call_2<*mut VerificationVisitor, (), (), ()>: call(this: Self, __ptr: *mut VerificationVisitor) = Self::call_verification_visitor);

rt::forward!(default_delete<ConcurrentMarkingVisitor> as Call_2<*mut ConcurrentMarkingVisitor, (), (), ()>: call(this: Self, __ptr: *mut ConcurrentMarkingVisitor) = Self::call_concurrent_marking_visitor);

rt::forward!(default_delete<GCInvokerImplGCTask> as Call_2<*mut GCInvokerImplGCTask, (), (), ()>: call(this: Self, __ptr: *mut GCInvokerImplGCTask) = Self::call_gc_task);

rt::forward!(default_delete<IncrementalMarkingTask> as Call_2<*mut IncrementalMarkingTask, (), (), ()>: call(this: Self, __ptr: *mut IncrementalMarkingTask) = Self::call_incremental_marking_task);

rt::forward!(default_delete<IncrementalSweepTask> as Call_2<*mut IncrementalSweepTask, (), (), ()>: call(this: Self, __ptr: *mut IncrementalSweepTask) = Self::call_incremental_sweep_task);

rt::forward!(default_delete<WeakCallbackJobTask> as Call_2<*mut WeakCallbackJobTask, (), (), ()>: call(this: Self, __ptr: *mut WeakCallbackJobTask) = Self::call_weak_callback_job_task);

rt::forward!(default_delete<AllocationProfile> as Call_2<*mut AllocationProfile, (), (), ()>: call(this: Self, __ptr: *mut AllocationProfile) = Self::call_allocation_profile);

rt::forward!(default_delete<ArrayBufferAllocator> as Call_2<*mut ArrayBufferAllocator, (), (), ()>: call(this: Self, __ptr: *mut ArrayBufferAllocator) = Self::call_array_buffer_allocator);

rt::forward!(default_delete<ConvertableToTraceFormat> as Call_2<*mut ConvertableToTraceFormat, (), (), ()>: call(this: Self, __ptr: *mut ConvertableToTraceFormat) = Self::call_convertable_to_trace_format);

rt::forward!(default_delete<CppHeap> as Call_2<*mut CppHeap, (), (), ()>: call(this: Self, __ptr: *mut CppHeap) = Self::call_cpp_heap);

rt::forward!(default_delete<CustomSpaceStatisticsReceiver> as Call_2<*mut CustomSpaceStatisticsReceiver, (), (), ()>: call(this: Self, __ptr: *mut CustomSpaceStatisticsReceiver) = Self::call_custom_space_statistics_receiver);

rt::forward!(default_delete<DiscardedSamplesDelegate> as Call_2<*mut DiscardedSamplesDelegate, (), (), ()>: call(this: Self, __ptr: *mut DiscardedSamplesDelegate) = Self::call_discarded_samples_delegate);

rt::forward!(default_delete<EmbedderGraphNode> as Call_2<*mut EmbedderGraphNode, (), (), ()>: call(this: Self, __ptr: *mut EmbedderGraphNode) = Self::call_embedder_graph_node);

rt::forward!(default_delete<Extension> as Call_2<*mut Extension, (), (), ()>: call(this: Self, __ptr: *mut Extension) = Self::call_extension);

rt::forward!(default_delete<IdleTask> as Call_2<*mut IdleTask, (), (), ()>: call(this: Self, __ptr: *mut IdleTask) = Self::call_idle_task);

rt::forward!(default_delete<JobHandle> as Call_2<*mut JobHandle, (), (), ()>: call(this: Self, __ptr: *mut JobHandle) = Self::call_job_handle);

rt::forward!(default_delete<JobTask> as Call_2<*mut JobTask, (), (), ()>: call(this: Self, __ptr: *mut JobTask) = Self::call_job_task);

rt::forward!(default_delete<MeasureMemoryDelegate> as Call_2<*mut MeasureMemoryDelegate, (), (), ()>: call(this: Self, __ptr: *mut MeasureMemoryDelegate) = Self::call_measure_memory_delegate);

rt::forward!(default_delete<PageAllocatorSharedMemory> as Call_2<*mut PageAllocatorSharedMemory, (), (), ()>: call(this: Self, __ptr: *mut PageAllocatorSharedMemory) = Self::call_shared_memory);

rt::forward!(default_delete<PageAllocator> as Call_2<*mut PageAllocator, (), (), ()>: call(this: Self, __ptr: *mut PageAllocator) = Self::call_page_allocator);

rt::forward!(default_delete<Platform> as Call_2<*mut Platform, (), (), ()>: call(this: Self, __ptr: *mut Platform) = Self::call_platform);

rt::forward!(default_delete<ScopedBlockingCall> as Call_2<*mut ScopedBlockingCall, (), (), ()>: call(this: Self, __ptr: *mut ScopedBlockingCall) = Self::call_scoped_blocking_call);

rt::forward!(default_delete<ScopedBoostablePriority> as Call_2<*mut ScopedBoostablePriority, (), (), ()>: call(this: Self, __ptr: *mut ScopedBoostablePriority) = Self::call_scoped_boostable_priority);

rt::forward!(default_delete<ExternalSourceStream> as Call_2<*mut ExternalSourceStream, (), (), ()>: call(this: Self, __ptr: *mut ExternalSourceStream) = Self::call_external_source_stream);

rt::forward!(default_delete<ExternalSourceStreamBase> as Call_2<*mut ExternalSourceStreamBase, (), (), ()>: call(this: Self, __ptr: *mut ExternalSourceStreamBase) = Self::call_external_source_stream_base);

rt::forward!(default_delete<FlexibleExternalSourceStream> as Call_2<*mut FlexibleExternalSourceStream, (), (), ()>: call(this: Self, __ptr: *mut FlexibleExternalSourceStream) = Self::call_flexible_external_source_stream);

rt::forward!(default_delete<Task> as Call_2<*mut Task, (), (), ()>: call(this: Self, __ptr: *mut Task) = Self::call_task);

rt::forward!(default_delete<TracingController> as Call_2<*mut TracingController, (), (), ()>: call(this: Self, __ptr: *mut TracingController) = Self::call_tracing_controller);

rt::forward!(default_delete<VirtualAddressSpace> as Call_2<*mut VirtualAddressSpace, (), (), ()>: call(this: Self, __ptr: *mut VirtualAddressSpace) = Self::call_virtual_address_space);

rt::forward!(default_delete<BoundedPageAllocator> as Call_2<*mut BoundedPageAllocator, (), (), ()>: call(this: Self, __ptr: *mut BoundedPageAllocator) = Self::call_bounded_page_allocator);

rt::forward!(default_delete<EmulatedVirtualAddressSubspace> as Call_2<*mut EmulatedVirtualAddressSubspace, (), (), ()>: call(this: Self, __ptr: *mut EmulatedVirtualAddressSubspace) = Self::call_emulated_virtual_address_subspace);

rt::forward!(default_delete<page_allocator::PageAllocator> as Call_2<*mut page_allocator::PageAllocator, (), (), ()>: call(this: Self, __ptr: *mut page_allocator::PageAllocator) = Self::call_page_allocator);

rt::forward!(default_delete<SharedMemory> as Call_2<*mut SharedMemory, (), (), ()>: call(this: Self, __ptr: *mut SharedMemory) = Self::call_shared_memory);

rt::forward!(default_delete<SharedMemoryMapping> as Call_2<*mut SharedMemoryMapping, (), (), ()>: call(this: Self, __ptr: *mut SharedMemoryMapping) = Self::call_shared_memory_mapping);

rt::forward!(default_delete<VirtualAddressSpacePageAllocator> as Call_2<*mut VirtualAddressSpacePageAllocator, (), (), ()>: call(this: Self, __ptr: *mut VirtualAddressSpacePageAllocator) = Self::call_virtual_address_space_page_allocator);

rt::forward!(default_delete<CollectCustomSpaceStatisticsAtLastGCTask> as Call_2<*mut CollectCustomSpaceStatisticsAtLastGCTask, (), (), ()>: call(this: Self, __ptr: *mut CollectCustomSpaceStatisticsAtLastGCTask) = Self::call_collect_custom_space_statistics_at_last_gc_task);

rt::forward!(default_delete<JsonTraceValue> as Call_2<*mut JsonTraceValue, (), (), ()>: call(this: Self, __ptr: *mut JsonTraceValue) = Self::call_json_trace_value);

rt::forward!(default_delete<ParallelClearingJob> as Call_2<*mut ParallelClearingJob, (), (), ()>: call(this: Self, __ptr: *mut ParallelClearingJob) = Self::call_parallel_clearing_job);

rt::forward!(default_delete<ParallelWeakHandlesProcessorJob<ClearWeaknessProcessor>> as Call_2<*mut ParallelWeakHandlesProcessorJob<ClearWeaknessProcessor>, (), (), ()>: call(this: Self, __ptr: *mut ParallelWeakHandlesProcessorJob<ClearWeaknessProcessor>) = Self::call_parallel_weak_handles_processor_job);

rt::forward!(default_delete<ParallelWeakHandlesProcessorJob<ComputeWeaknessProcessor>> as Call_2<*mut ParallelWeakHandlesProcessorJob<ComputeWeaknessProcessor>, (), (), ()>: call(this: Self, __ptr: *mut ParallelWeakHandlesProcessorJob<ComputeWeaknessProcessor>) = Self::call_parallel_weak_handles_processor_job);

rt::forward!(default_delete<RunInterruptsTask> as Call_2<*mut RunInterruptsTask, (), (), ()>: call(this: Self, __ptr: *mut RunInterruptsTask) = Self::call_run_interrupts_task);

rt::forward!(default_delete<SourceStream> as Call_2<*mut SourceStream, (), (), ()>: call(this: Self, __ptr: *mut SourceStream) = Self::call_source_stream);

rt::forward!(default_delete<UnifiedHeapVerificationVisitor> as Call_2<*mut UnifiedHeapVerificationVisitor, (), (), ()>: call(this: Self, __ptr: *mut UnifiedHeapVerificationVisitor) = Self::call_unified_heap_verification_visitor);

rt::forward!(default_delete<SweepingJob> as Call_2<*mut SweepingJob, (), (), ()>: call(this: Self, __ptr: *mut SweepingJob) = Self::call_sweeping_job);

rt::forward!(default_delete<JobTaskMajor> as Call_2<*mut JobTaskMajor, (), (), ()>: call(this: Self, __ptr: *mut JobTaskMajor) = Self::call_job_task_major);

rt::forward!(default_delete<JobTaskMinor> as Call_2<*mut JobTaskMinor, (), (), ()>: call(this: Self, __ptr: *mut JobTaskMinor) = Self::call_job_task_minor);

rt::forward!(default_delete<ConcurrentUnifiedHeapMarkingVisitor> as Call_2<*mut ConcurrentUnifiedHeapMarkingVisitor, (), (), ()>: call(this: Self, __ptr: *mut ConcurrentUnifiedHeapMarkingVisitor) = Self::call_concurrent_unified_heap_marking_visitor);

rt::forward!(default_delete<CpuProfileMaxSamplesCallbackTask> as Call_2<*mut CpuProfileMaxSamplesCallbackTask, (), (), ()>: call(this: Self, __ptr: *mut CpuProfileMaxSamplesCallbackTask) = Self::call_cpu_profile_max_samples_callback_task);

rt::forward!(default_delete<CpuTraceMarkExtension> as Call_2<*mut CpuTraceMarkExtension, (), (), ()>: call(this: Self, __ptr: *mut CpuTraceMarkExtension) = Self::call_cpu_trace_mark_extension);

rt::forward!(default_delete<ExternalizeStringExtension> as Call_2<*mut ExternalizeStringExtension, (), (), ()>: call(this: Self, __ptr: *mut ExternalizeStringExtension) = Self::call_externalize_string_extension);

rt::forward!(default_delete<GCExtension> as Call_2<*mut GCExtension, (), (), ()>: call(this: Self, __ptr: *mut GCExtension) = Self::call_gc_extension);

rt::forward!(default_delete<LazyCompileDispatcherJobTask> as Call_2<*mut LazyCompileDispatcherJobTask, (), (), ()>: call(this: Self, __ptr: *mut LazyCompileDispatcherJobTask) = Self::call_job_task);

rt::forward!(default_delete<memory_measurement::MeasureMemoryDelegate> as Call_2<*mut memory_measurement::MeasureMemoryDelegate, (), (), ()>: call(this: Self, __ptr: *mut memory_measurement::MeasureMemoryDelegate) = Self::call_measure_memory_delegate);

rt::forward!(default_delete<OptimizingCompileTaskExecutorCompileTask> as Call_2<*mut OptimizingCompileTaskExecutorCompileTask, (), (), ()>: call(this: Self, __ptr: *mut OptimizingCompileTaskExecutorCompileTask) = Self::call_compile_task);

rt::forward!(default_delete<PageEvacuationJob> as Call_2<*mut PageEvacuationJob, (), (), ()>: call(this: Self, __ptr: *mut PageEvacuationJob) = Self::call_page_evacuation_job);

rt::forward!(default_delete<PointersUpdatingJob> as Call_2<*mut PointersUpdatingJob, (), (), ()>: call(this: Self, __ptr: *mut PointersUpdatingJob) = Self::call_pointers_updating_job);

rt::forward!(default_delete<QuarantinedPageSweeperJobTask> as Call_2<*mut QuarantinedPageSweeperJobTask, (), (), ()>: call(this: Self, __ptr: *mut QuarantinedPageSweeperJobTask) = Self::call_job_task);

rt::forward!(default_delete<ScavengerJobTask> as Call_2<*mut ScavengerJobTask, (), (), ()>: call(this: Self, __ptr: *mut ScavengerJobTask) = Self::call_scavenger_job_task);

rt::forward!(default_delete<StatisticsExtension> as Call_2<*mut StatisticsExtension, (), (), ()>: call(this: Self, __ptr: *mut StatisticsExtension) = Self::call_statistics_extension);

rt::forward!(default_delete<MajorSweeperJob> as Call_2<*mut MajorSweeperJob, (), (), ()>: call(this: Self, __ptr: *mut MajorSweeperJob) = Self::call_major_sweeper_job);

rt::forward!(default_delete<MinorSweeperJob> as Call_2<*mut MinorSweeperJob, (), (), ()>: call(this: Self, __ptr: *mut MinorSweeperJob) = Self::call_minor_sweeper_job);

rt::forward!(default_delete<TracingCpuProfilerImpl> as Call_2<*mut TracingCpuProfilerImpl, (), (), ()>: call(this: Self, __ptr: *mut TracingCpuProfilerImpl) = Self::call_tracing_cpu_profiler_impl);

rt::forward!(default_delete<TriggerFailureExtension> as Call_2<*mut TriggerFailureExtension, (), (), ()>: call(this: Self, __ptr: *mut TriggerFailureExtension) = Self::call_trigger_failure_extension);

rt::forward!(default_delete<JobDispatcher> as Call_2<*mut JobDispatcher, (), (), ()>: call(this: Self, __ptr: *mut JobDispatcher) = Self::call_job_dispatcher);

rt::forward!(default_delete<MaglevConcurrentDispatcherJobTask> as Call_2<*mut MaglevConcurrentDispatcherJobTask, (), (), ()>: call(this: Self, __ptr: *mut MaglevConcurrentDispatcherJobTask) = Self::call_job_task);

rt::forward!(default_delete<RecorderTask> as Call_2<*mut RecorderTask, (), (), ()>: call(this: Self, __ptr: *mut RecorderTask) = Self::call_recorder_task);

rt::forward!(default_delete<BackgroundCompileJob> as Call_2<*mut BackgroundCompileJob, (), (), ()>: call(this: Self, __ptr: *mut BackgroundCompileJob) = Self::call_background_compile_job);

rt::forward!(default_delete<TriggerCodeCachingAfterTimeoutTask> as Call_2<*mut TriggerCodeCachingAfterTimeoutTask, (), (), ()>: call(this: Self, __ptr: *mut TriggerCodeCachingAfterTimeoutTask) = Self::call_trigger_code_caching_after_timeout_task);

rt::forward!(default_delete<ValidateFunctionsTask> as Call_2<*mut ValidateFunctionsTask, (), (), ()>: call(this: Self, __ptr: *mut ValidateFunctionsTask) = Self::call_validate_functions_task);

rt::forward!(default_delete<WriteOutPGOTask> as Call_2<*mut WriteOutPGOTask, (), (), ()>: call(this: Self, __ptr: *mut WriteOutPGOTask) = Self::call_write_out_pgo_task);

rt::forward!(default_delete<DeserializeCodeTask> as Call_2<*mut DeserializeCodeTask, (), (), ()>: call(this: Self, __ptr: *mut DeserializeCodeTask) = Self::call_deserialize_code_task);

rt::forward!(default_delete<ValidateFunctionsStreamingJob> as Call_2<*mut ValidateFunctionsStreamingJob, (), (), ()>: call(this: Self, __ptr: *mut ValidateFunctionsStreamingJob) = Self::call_validate_functions_streaming_job);

rt::forward!(default_delete<DefaultJobHandle> as Call_2<*mut DefaultJobHandle, (), (), ()>: call(this: Self, __ptr: *mut DefaultJobHandle) = Self::call_default_job_handle);

rt::forward!(default_delete<DefaultJobWorker> as Call_2<*mut DefaultJobWorker, (), (), ()>: call(this: Self, __ptr: *mut DefaultJobWorker) = Self::call_default_job_worker);

rt::forward!(default_delete<TraceBuffer> as Call_2<*mut TraceBuffer, (), (), ()>: call(this: Self, __ptr: *mut TraceBuffer) = Self::call_trace_buffer);

rt::forward!(default_delete<TraceWriter> as Call_2<*mut TraceWriter, (), (), ()>: call(this: Self, __ptr: *mut TraceWriter) = Self::call_trace_writer);

rt::forward!(default_delete<v8_tracing::TracingController> as Call_2<*mut v8_tracing::TracingController, (), (), ()>: call(this: Self, __ptr: *mut v8_tracing::TracingController) = Self::call_tracing_controller);

rt::forward!(default_delete<TracedValue> as Call_2<*mut TracedValue, (), (), ()>: call(this: Self, __ptr: *mut TracedValue) = Self::call_traced_value);

rt::forward!(default_delete<EmptyStringBuffer> as Call_2<*mut EmptyStringBuffer, (), (), ()>: call(this: Self, __ptr: *mut EmptyStringBuffer) = Self::call_empty_string_buffer);

rt::forward!(default_delete<HeapSnapshotProgress> as Call_2<*mut HeapSnapshotProgress, (), (), ()>: call(this: Self, __ptr: *mut HeapSnapshotProgress) = Self::call_heap_snapshot_progress);

rt::forward!(default_delete<InspectableHeapObject> as Call_2<*mut InspectableHeapObject, (), (), ()>: call(this: Self, __ptr: *mut InspectableHeapObject) = Self::call_inspectable_heap_object);

rt::forward!(default_delete<StringBuffer16> as Call_2<*mut StringBuffer16, (), (), ()>: call(this: Self, __ptr: *mut StringBuffer16) = Self::call_string_buffer16);

rt::forward!(default_delete<StringBuffer8> as Call_2<*mut StringBuffer8, (), (), ()>: call(this: Self, __ptr: *mut StringBuffer8) = Self::call_string_buffer8);

rt::forward!(default_delete<StringBuffer> as Call_2<*mut StringBuffer, (), (), ()>: call(this: Self, __ptr: *mut StringBuffer) = Self::call_string_buffer);

rt::forward!(default_delete<V8HeapProfilerAgentImplGCTask> as Call_2<*mut V8HeapProfilerAgentImplGCTask, (), (), ()>: call(this: Self, __ptr: *mut V8HeapProfilerAgentImplGCTask) = Self::call_gc_task);

rt::forward!(default_delete<HeapSnapshotTask> as Call_2<*mut HeapSnapshotTask, (), (), ()>: call(this: Self, __ptr: *mut HeapSnapshotTask) = Self::call_heap_snapshot_task);

rt::forward!(default_delete<V8Inspector> as Call_2<*mut V8Inspector, (), (), ()>: call(this: Self, __ptr: *mut V8Inspector) = Self::call_v8_inspector);

rt::forward!(default_delete<EvaluateScopeTerminateTask> as Call_2<*mut EvaluateScopeTerminateTask, (), (), ()>: call(this: Self, __ptr: *mut EvaluateScopeTerminateTask) = Self::call_terminate_task);

rt::forward!(default_delete<V8InspectorSessionInspectable> as Call_2<*mut V8InspectorSessionInspectable, (), (), ()>: call(this: Self, __ptr: *mut V8InspectorSessionInspectable) = Self::call_v8_inspector_session_inspectable);

rt::forward!(default_delete<V8InspectorSession> as Call_2<*mut V8InspectorSession, (), (), ()>: call(this: Self, __ptr: *mut V8InspectorSession) = Self::call_v8_inspector_session);

rt::forward!(default_delete<V8InspectorSessionImpl> as Call_2<*mut V8InspectorSessionImpl, (), (), ()>: call(this: Self, __ptr: *mut V8InspectorSessionImpl) = Self::call_v8_inspector_session_impl);

rt::forward!(default_delete<V8StackTrace> as Call_2<*mut V8StackTrace, (), (), ()>: call(this: Self, __ptr: *mut V8StackTrace) = Self::call_v8_stack_trace);

rt::forward!(default_delete<V8StackTraceImpl> as Call_2<*mut V8StackTraceImpl, (), (), ()>: call(this: Self, __ptr: *mut V8StackTraceImpl) = Self::call_v8_stack_trace_impl);

rt::forward!(default_delete<SearchMatch> as Call_2<*mut SearchMatch, (), (), ()>: call(this: Self, __ptr: *mut SearchMatch) = Self::call_search_match);

rt::forward!(default_delete<Domain> as Call_2<*mut Domain, (), (), ()>: call(this: Self, __ptr: *mut Domain) = Self::call_domain);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UniquePtrDefaultDelete_2<_Tp> {
    pub __ptr: *mut _Tp,
}

pub type UniquePtrFnPair = unique_ptr_2<
    *mut PairFn_3<Option<unsafe extern "C" fn(*mut Isolate, *mut rt::c_void)>, *mut rt::c_void>,
    AllocatorDestructorFn,
    PairFn_3<Option<unsafe extern "C" fn(*mut Isolate, *mut rt::c_void)>, *mut rt::c_void>,
>;

impl<_Tp: Copy> UniquePtrDefaultDelete_2<_Tp> {
    #[inline]
    pub unsafe fn new(__p: *mut _Tp) -> Self { Self { __ptr: __p } }
}

impl<_Tp: Copy> unique_ptr<_Tp, default_delete<_Tp>> {
    #[inline]
    pub unsafe fn reset_ptr<T: Copy, U: Copy, V: Copy>(this: *mut Self, __p: *mut _Tp)
    where
        default_delete<_Tp>: Call_2<*mut _Tp, T, U, V>,
    {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            <default_delete<_Tp> as Call_2<*mut _Tp, T, U, V>>::call(
                default_delete::<_Tp> { _empty: 0, _of: PhantomData },
                tmp,
            );
        }
    }
}

impl<T: Copy> unique_ptr<vector<T, allocator<T>>, default_delete<vector<T, allocator<T>>>> {
    #[inline]
    pub unsafe fn assign_move_vector(this: *mut Self, __u: *mut Self) -> *mut Self
    where
        *mut T: DestroyAt<(), 0>,
    {
        Self::reset_vector(this, Self::release(__u)); // NOLINT(misc-uniqueptr-reset-release)
        this
    }

    #[inline]
    pub unsafe fn destroy_4(this: *mut Self)
    where
        *mut T: DestroyAt<(), 0>,
    {
        Self::reset_vector(this, ptr::null_mut());
    }

    #[inline]
    pub unsafe fn reset_vector(this: *mut Self, __p: *mut vector<T, allocator<T>>)
    where
        *mut T: DestroyAt<(), 0>,
    {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<vector<T, allocator<T>>> { _empty: 0, _of: PhantomData }.call_vector(tmp);
        }
    }
}

impl<T: Copy, U: Copy> unique_ptr_2<__hash_node<T, U>, __hash_node_destructor<allocator<__hash_node<T, U>>>> {
    #[inline]
    pub unsafe fn destroy_3(this: *mut Self)
    where
        *mut U: DestroyAt<(), 0>,
    {
        Self::reset_hash_node(this, ptr::null_mut());
    }

    #[inline]
    pub unsafe fn reset_hash_node(this: *mut Self, __p: *mut __hash_node<T, U>)
    where
        *mut U: DestroyAt<(), 0>,
    {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            __hash_node_destructor::<allocator<__hash_node<T, U>>>::call_hash_node(&raw mut (*this).__deleter, tmp);
        }
    }
}

impl<T: Copy> unique_ptr_2<__hash_node<T, T>, __hash_node_destructor<allocator<__hash_node<T, T>>>> {
    #[inline]
    pub unsafe fn destroy_9(this: *mut Self)
    where
        *mut T: DestroyAt<(), 0>,
    {
        Self::reset_hash_node_3(this, ptr::null_mut());
    }

    #[inline]
    pub unsafe fn reset_hash_node_3(this: *mut Self, __p: *mut __hash_node<T, T>)
    where
        *mut T: DestroyAt<(), 0>,
    {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            __hash_node_destructor::<allocator<__hash_node<T, T>>>::call_hash_node_3(&raw mut (*this).__deleter, tmp);
        }
    }
}

impl<T: Copy, U: Copy> unique_ptr_2<__tree_node<T, U>, __tree_node_destructor<allocator<__tree_node<T, U>>>> {
    #[inline]
    pub unsafe fn destroy_6(this: *mut Self)
    where
        *mut U: DestroyAt<(), 0>,
    {
        Self::reset_tree_node_2(this, ptr::null_mut());
    }

    #[inline]
    pub unsafe fn reset_tree_node_2(this: *mut Self, __p: *mut __tree_node<T, U>)
    where
        *mut U: DestroyAt<(), 0>,
    {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            __tree_node_destructor::<allocator<__tree_node<T, U>>>::call_tree_node_3(&raw mut (*this).__deleter, tmp);
        }
    }
}

impl<T: Copy, U: Copy>
    unique_ptr_2<
        __tree_node<__value_type<T, vector<U, allocator<U>>>, pair<T, vector<U, allocator<U>>>>,
        __tree_node_destructor<
            allocator<__tree_node<__value_type<T, vector<U, allocator<U>>>, pair<T, vector<U, allocator<U>>>>>,
        >,
    >
{
    #[inline]
    pub unsafe fn destroy_9(this: *mut Self)
    where
        *mut U: DestroyAt<(), 0>,
    {
        Self::reset_value_type_3(this, ptr::null_mut());
    }

    #[inline]
    pub unsafe fn reset_value_type_3(
        this: *mut Self,
        __p: *mut __tree_node<__value_type<T, vector<U, allocator<U>>>, pair<T, vector<U, allocator<U>>>>,
    ) where
        *mut U: DestroyAt<(), 0>,
    {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            __tree_node_destructor::<
                allocator<__tree_node<__value_type<T, vector<U, allocator<U>>>, pair<T, vector<U, allocator<U>>>>>,
            >::call_value_type_3(&raw mut (*this).__deleter, tmp);
        }
    }
}

impl<_Tp: Copy, T: Copy, U: Copy, V: Copy> ResetWithEmbedderGraphBuilderGroup<_Tp, T, U, V>
    for unique_ptr<_Tp, default_delete<_Tp>>
where
    default_delete<_Tp>: Call_2<*mut _Tp, T, U, V>,
{
    #[inline(always)]
    unsafe fn reset(this: *mut Self, __p: *mut _Tp) {
        unique_ptr::<_Tp, default_delete<_Tp>>::reset_ptr::<T, U, V>(this, __p)
    }
}

pub trait ConstructWithHeap_2<T>: Sized {
    unsafe fn construct(this: *mut Self, heap: *mut T);
}

#[inline]
pub unsafe fn make_unique_5<_Tp: Copy, T: Copy>(heap: *mut T) -> unique_ptr<_Tp, default_delete<_Tp>>
where
    _Tp: ConstructWithHeap_2<T>,
{
    let p = rt::operator_new(size_of::<_Tp>()) as *mut _Tp;
    <_Tp as ConstructWithHeap_2<T>>::construct(p, heap);
    unique_ptr::with_ptr(p)
}

#[inline]
pub unsafe fn make_unique_with_args_assembler_options<T: Copy>(
    __args: *mut isolate::Isolate,
    __args_2: Builtin,
    __args_3: *mut function<__policy_func<unsafe fn(*const __policy_storage, *mut CodeAssemblerState)>>,
    __args_4: *mut function_30,
    __args_5: *const AssemblerOptions,
    __args_6: *mut T,
    __args_7: *mut CodeKind,
    __args_8: *mut *const i8,
    __args_9: *mut *const ProfileDataFromFile,
    __args_10: *mut i32,
) -> unique_ptr<CodeAssemblerTurboshaftCompilationJob, default_delete<CodeAssemblerTurboshaftCompilationJob>>
where
    __policy_func<unsafe fn(*const __policy_storage, *mut Zone) -> *mut CallDescriptor>:
        ConstructAvailableNumberingSystemsClosure<T>,
{
    rt::temp!(t, function<__policy_func<unsafe fn(*const __policy_storage, *mut CodeAssemblerState)>>);
    rt::temp!(t_3, function_30);
    rt::temp!(t_2, function_3<*mut Zone, *mut CallDescriptor>);
    let p = rt::operator_new(size_of::<CodeAssemblerTurboshaftCompilationJob>())
        as *mut CodeAssemblerTurboshaftCompilationJob;
    CodeAssemblerTurboshaftCompilationJob::construct(
        p,
        __args,
        __args_2,
        {
            *t.p() = function::new_copy(__args_3);
            t.live()
        },
        {
            *t_3.p() = function_30::new_copy(__args_4);
            t_3.live()
        },
        __args_5,
        {
            function_3::<*mut Zone, *mut CallDescriptor>::construct_2::<T>(t_2.p(), *__args_6);
            t_2.live()
        },
        *__args_7,
        *__args_8,
        *__args_9,
        *__args_10,
    );
    unique_ptr::with_ptr(p)
}

#[inline]
pub unsafe fn __assume_valid_range_fn(
    __first: *mut *mut Option<unsafe extern "C" fn(*mut Isolate)>,
    __last: *mut *mut Option<unsafe extern "C" fn(*mut Isolate)>,
) {
    std::convert::identity(*__first);
    std::convert::identity(*__last);
}
