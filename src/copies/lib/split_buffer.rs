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

use crate::gen_::include::inspector::Debugger::SearchMatch;
use crate::gen_::include::inspector::Schema::Domain;
use crate::gen_::src::inspector::protocol::{Debugger, Profiler, Protocol, Runtime, Schema};
use crate::gen_::src::inspector::protocol::Debugger::{
    BreakLocation, CallFrame, DebugSymbols, Location, LocationRange, ResolvedBreakpoint, Scope, ScriptPosition,
};
use crate::gen_::src::inspector::protocol::HeapProfiler::{
    CollectGarbageCallback, SamplingHeapProfileNode, SamplingHeapProfileSample,
};
use crate::gen_::src::inspector::protocol::Profiler::{CoverageRange, FunctionCoverage, PositionTickInfo, ScriptCoverage};
use crate::gen_::src::inspector::protocol::Protocol::{ContainerState, DictionaryValue};
use crate::gen_::src::inspector::protocol::Runtime::{
    CallArgument, EntryPreview, InternalPropertyDescriptor, PrivatePropertyDescriptor, PropertyDescriptor,
    PropertyPreview, RemoteObject,
};
use crate::include::{v8_isolate, v8_primitive};
use crate::include::cppgc::heap_statistics::{ObjectStatsEntry, PageStatistics, SpaceStatistics};
use crate::include::cppgc::internal::pointer_policies::WeakPersistentPolicy;
use crate::include::cppgc::persistent::BasicPersistent;
use crate::include::libplatform::v8_tracing::TraceBufferChunk;
use crate::include::v8_array_buffer::{ArrayBuffer, BackingStore};
use crate::include::v8_callbacks::line_info_t;
use crate::include::v8_container::Array;
use crate::include::v8_context::Context;
use crate::include::v8_inspector::{V8InspectorSessionInspectable, V8StackFrame, V8StackTraceId};
use crate::include::v8_isolate::UseCounterFeature;
use crate::include::v8_local_handle::{Local, LocalUnchecked};
use crate::include::v8_message::Message;
use crate::include::v8_metrics::{
    GarbageCollectionFullMainThreadIncrementalMark, GarbageCollectionFullMainThreadIncrementalSweep,
};
use crate::include::v8_object::Object;
use crate::include::v8_persistent_handle::Global;
use crate::include::v8_platform::{IdleTask, Task};
use crate::include::v8_primitive::Name;
use crate::include::v8_profiler::{
    AllocationProfileAllocation, AllocationProfileNode, AllocationProfileSample, CpuProfileDeoptFrame,
    CpuProfileDeoptInfo, CpuProfileNode, EmbedderGraphNode, HeapStatsUpdate,
};
use crate::include::v8_script::{FlexibleExternalSourceStreamChunk, Module};
use crate::include::v8_snapshot::StartupData;
use crate::include::v8_unwinder::MemoryRange;
use crate::include::v8_value::Value;
use crate::include::v8_wasm::CompiledWasmModule;
use crate::lib::memory::{
    UniquePtrPersistentNode, allocator, allocator_traits, default_delete, shared_ptr, unique_ptr, weak_ptr,
};
use crate::lib::regex::{__state, csub_match, ssub_match};
use crate::lib::span::span;
use crate::lib::split_buffer::{
    SplitBufferAccessorPair, SplitBufferAllocator, SplitBufferConstructTransactionAddressRegion,
    SplitBufferConstructTransactionAllocationProfileNodeSplitBufferPointerLayout,
    SplitBufferConstructTransactionBasePage, SplitBufferConstructTransactionBasicBlock,
    SplitBufferConstructTransactionBoolSnapshotTableEntry_2, SplitBufferConstructTransactionCachedDebuggingCode,
    SplitBufferConstructTransactionCachedScript, SplitBufferConstructTransactionCanonicalTypeIndex,
    SplitBufferConstructTransactionCompressedEntry, SplitBufferConstructTransactionCoverageBlock,
    SplitBufferConstructTransactionCsubMatch, SplitBufferConstructTransactionDFSStackEntry,
    SplitBufferConstructTransactionDefaultForegroundTaskRunnerNestability,
    SplitBufferConstructTransactionDelayedEventBase, SplitBufferConstructTransactionDeoptimizationExit,
    SplitBufferConstructTransactionDeoptimizationLiteral, SplitBufferConstructTransactionDeserializationUnitAllocator,
    SplitBufferConstructTransactionDeserializationUnitVector, SplitBufferConstructTransactionDisassemblyChunk,
    SplitBufferConstructTransactionEntryValue, SplitBufferConstructTransactionExceptionHandler,
    SplitBufferConstructTransactionFn, SplitBufferConstructTransactionFormatterState,
    SplitBufferConstructTransactionFreeVariablesReference, SplitBufferConstructTransactionFunctionLiteral,
    SplitBufferConstructTransactionGlobalHandlesNode, SplitBufferConstructTransactionHandlerTableEntry,
    SplitBufferConstructTransactionHeapEntry, SplitBufferConstructTransactionHeapGraphEdgeSplitBufferPointerLayout,
    SplitBufferConstructTransactionHeapGraphEdgeSplitBufferSizeLayout, SplitBufferConstructTransactionHeapObject,
    SplitBufferConstructTransactionHistogramUpdate, SplitBufferConstructTransactionI32Allocator,
    SplitBufferConstructTransactionI32Pair, SplitBufferConstructTransactionI32PtrAllocator,
    SplitBufferConstructTransactionI32PtrRecyclingZoneAllocator, SplitBufferConstructTransactionI8State,
    SplitBufferConstructTransactionI8UniqueArray, SplitBufferConstructTransactionIdleTask,
    SplitBufferConstructTransactionIteratorsStates, SplitBufferConstructTransactionJSDispatchHandle,
    SplitBufferConstructTransactionJsType, SplitBufferConstructTransactionLoopEffects,
    SplitBufferConstructTransactionLoopStackEntry, SplitBufferConstructTransactionMapMaskAndOr,
    SplitBufferConstructTransactionMutablePage, SplitBufferConstructTransactionNameMap,
    SplitBufferConstructTransactionNodeAllocator, SplitBufferConstructTransactionNodeRecyclingZoneAllocator,
    SplitBufferConstructTransactionNodeState, SplitBufferConstructTransactionNodeState_2,
    SplitBufferConstructTransactionNodeState_3, SplitBufferConstructTransactionObjectDirectHandleUnchecked,
    SplitBufferConstructTransactionObjectHandle, SplitBufferConstructTransactionObjectStatsEntry,
    SplitBufferConstructTransactionOpIndexPtr, SplitBufferConstructTransactionOpIndexSnapshotTableEntry,
    SplitBufferConstructTransactionOpIndexSnapshotTableEntry_2,
    SplitBufferConstructTransactionOpIndexSnapshotTableEntry_3, SplitBufferConstructTransactionPendingAssessment,
    SplitBufferConstructTransactionPooledPage, SplitBufferConstructTransactionPooledVirtualMemory,
    SplitBufferConstructTransactionRefTypeKind, SplitBufferConstructTransactionRegisterInfo,
    SplitBufferConstructTransactionRpoNumber, SplitBufferConstructTransactionSampleInfo,
    SplitBufferConstructTransactionSnapshotData_10, SplitBufferConstructTransactionSnapshotData_11,
    SplitBufferConstructTransactionSnapshotData_12, SplitBufferConstructTransactionSnapshotData_13,
    SplitBufferConstructTransactionSnapshotData_2, SplitBufferConstructTransactionSnapshotData_3,
    SplitBufferConstructTransactionSnapshotData_6, SplitBufferConstructTransactionSnapshotData_7,
    SplitBufferConstructTransactionSnapshotData_8, SplitBufferConstructTransactionSnapshotData_9,
    SplitBufferConstructTransactionSourceTextModule, SplitBufferConstructTransactionSsubMatch,
    SplitBufferConstructTransactionState, SplitBufferConstructTransactionStoreObservability,
    SplitBufferConstructTransactionString, SplitBufferConstructTransactionTaggedImpl,
    SplitBufferConstructTransactionTaskAllocator, SplitBufferConstructTransactionTaskPtr,
    SplitBufferConstructTransactionTraceBufferChunk, SplitBufferConstructTransactionTracedNodeBlock,
    SplitBufferConstructTransactionTranslatedFrameIterator, SplitBufferConstructTransactionTrustedObject,
    SplitBufferConstructTransactionTurbofanCompilationJobPtr,
    SplitBufferConstructTransactionTurbofanCompilationJobUniquePtr, SplitBufferConstructTransactionTypeDefinition,
    SplitBufferConstructTransactionTypeSnapshotTableEntry, SplitBufferConstructTransactionU16Allocator,
    SplitBufferConstructTransactionU32, SplitBufferConstructTransactionU8SpanDomainDispatcher,
    SplitBufferConstructTransactionU8SpanU8, SplitBufferConstructTransactionUnpublishedWasmCode,
    SplitBufferConstructTransactionUsizeAllocator, SplitBufferConstructTransactionUsizePtr,
    SplitBufferConstructTransactionUsizeRecyclingZoneAllocator, SplitBufferConstructTransactionV8ConsoleMessage,
    SplitBufferConstructTransactionV8InspectorSessionInspectable, SplitBufferConstructTransactionValueLocalUnchecked,
    SplitBufferConstructTransactionValueNode, SplitBufferConstructTransactionValueNode_2,
    SplitBufferConstructTransactionValueTypeAllocator, SplitBufferConstructTransactionValueTypeSnapshotTableEntry,
    SplitBufferConstructTransactionVariableProxy, SplitBufferConstructTransactionVoid,
    SplitBufferConstructTransactionWasmCode, SplitBufferConstructTransactionWasmCompilationUnit,
    SplitBufferConstructTransactionWasmFunction, SplitBufferConstructTransactionWasmMemory,
    SplitBufferConstructTransactionWasmTagObject, SplitBufferConstructTransactionWireBytesRef, SplitBufferI8Array,
    SplitBufferObject, SplitBufferSharedFunctionInfo, SplitBufferStringHandle, SplitBufferU8Span, __split_buffer,
    __split_buffer_2, __split_buffer_pointer_layout, __split_buffer_size_layout_2,
};
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::lib::third_party::icu::source::common::unicode::locid::Locale;
use crate::lib::third_party::icu::source::common::unicode::unistr::UnicodeString;
use crate::lib::tuple::{tuple, tuple_2};
use crate::lib::unordered_map::UnorderedMapMap;
use crate::lib::utility::{
    PairDefaultForegroundTaskRunnerNestability, PairFn, PairString16, PairTaskRunner, PairU8SpanDomainDispatcher, pair,
};
use crate::lib::variant::VariantStatsCounterUpdate;
use crate::lib::vector::vector;
use crate::src::api::api::FastIterateArrayEntry;
use crate::src::ast::scopes;
use crate::src::ast::ast::{
    ClassLiteralProperty, Expression, FunctionLiteral, Literal, ObjectLiteralProperty, VariableProxy,
};
use crate::src::ast::scopes::FreeVariablesReference;
use crate::src::ast::variables::Variable;
use crate::src::base::address_region::AddressRegion;
use crate::src::base::discriminated_union::DiscriminatedUnionExternalReferenceKind;
use crate::src::base::hashmap_entry::TemplateHashMapEntryMap;
use crate::src::base::small_vector::CallTargetVector;
use crate::src::base::strong_alias::JSDispatchHandle;
use crate::src::base::unique_array::UniqueArray;
use crate::src::base::vector::Vector;
use crate::src::baseline::baseline_batch_compiler::BaselineCompilerTask;
use crate::src::builtins::builtins_console::FormatterState;
use crate::src::codegen::assembler::JumpInfo;
use crate::src::codegen::background_merge_task::NewCompiledDataForCachedSfi;
use crate::src::codegen::code_comments::CodeCommentEntry;
use crate::src::codegen::compiler::{
    DeferredFinalizationJobData, FinalizeUnoptimizedCompilationData, TurbofanCompilationJob,
};
use crate::src::codegen::jump_table_info::JumpTableInfoEntry;
use crate::src::codegen::label::Label;
use crate::src::codegen::machine_type::MachineType;
use crate::src::codegen::optimized_compilation_info::InlinedFunctionHolder;
use crate::src::codegen::source_position::SourcePositionInfo;
use crate::src::common::globals::HeapObjectReferenceType;
use crate::src::compiler::backend::instruction::MoveOperands;
use crate::src::compiler::code_assembler::CodeAssemblerExceptionHandlerLabel;
use crate::src::compiler::node::{Edge, Node};
use crate::src::compiler::raw_machine_assembler::MakeReschedulableLoopHeader;
use crate::src::compiler::schedule::BasicBlock;
use crate::src::compiler::turboshaft::turbolev_graph_builder::GeneratorSplitEdge;
use crate::src::compiler::zone_stats::StatsScope;
use crate::src::compiler_dispatcher::lazy_compile_dispatcher::LazyCompileDispatcherJob;
use crate::src::copies::lib::memory::__allocate_at_least;
use crate::src::debug::{debug, interface_types};
use crate::src::debug::debug_coverage::{CoverageBlock, CoverageFunction, CoverageScript, SharedFunctionInfoAndCount};
use crate::src::debug::debug_evaluate::ContextChainElement;
use crate::src::debug::debug_interface::{Script, WasmScriptDebugSymbols};
use crate::src::deoptimizer::deoptimizer::ValueToMaterialize;
use crate::src::deoptimizer::translated_state::{ObjectPosition, TranslatedFrameIterator};
use crate::src::diagnostics::objects_printer::StackTraceDebugDetails;
use crate::src::execution::isolate::Isolate;
use crate::src::execution::local_isolate::LocalIsolate;
use crate::src::execution::microtask_queue::MicrotaskQueue;
use crate::src::flags::flags_impl::Flag;
use crate::src::handles::global_handles::{GlobalHandlesNode, PendingPhantomCallback};
use crate::src::handles::handles::{DirectHandleUnchecked, Handle, Handle_2};
use crate::src::handles::traced_handles::TracedNodeBlock;
use crate::src::heap::normal_page;
use crate::src::heap::allocation_observer::AllocationObserverCounter;
use crate::src::heap::base::worklist::WorklistLocal;
use crate::src::heap::concurrent_marking::TaskState;
use crate::src::heap::cppgc_internal::free_list::FreeListBlock;
use crate::src::heap::cppgc_internal::heap_base::{HeapBase, MoveListener};
use crate::src::heap::cppgc_internal::heap_object_header::HeapObjectHeader;
use crate::src::heap::cppgc_internal::heap_page::{BasePage, NormalPage};
use crate::src::heap::cppgc_internal::heap_space::{BaseSpace, NormalPageSpace};
use crate::src::heap::cppgc_internal::page_memory::PageMemoryRegion;
use crate::src::heap::cppgc_internal::prefinalizer_handler::PreFinalizer;
use crate::src::heap::cppgc_internal::stats_collector::StatsCollectorAllocationObserver;
use crate::src::heap::cppgc_internal::sweeper::{SweepingOnMutatorThreadObserver, SweptPageState};
use crate::src::heap::gc_callbacks::{GCCallbacksCallbackData, GCCallbacksInSafepointCallbackData};
use crate::src::heap::heap::{HeapObjectAllocationTracker, StrongRootAllocatorUsize};
use crate::src::heap::large_page::LargePage;
use crate::src::heap::mark_compact::{Evacuator, MigrationObserver, ParallelItem, UpdatingItem};
use crate::src::heap::marking_worklist::ContextWorklistPair;
use crate::src::heap::memory_pool::{PooledPage, PooledVirtualMemory};
use crate::src::heap::minor_mark_sweep::MarkingItem;
use crate::src::heap::mutable_page::MutablePage;
use crate::src::heap::object_stats::ObjectStatsObjectData;
use crate::src::heap::parallel_work_item::ParallelWorkItem;
use crate::src::heap::read_only_spaces::{ExternalPointerRegistryEntry, ReadOnlyPage, TrustedPointerRegistryEntry};
use crate::src::heap::safepoint::PerClientSafepointData;
use crate::src::heap::scavenger::{PinnedObjectEntry, Scavenger};
use crate::src::heap::slot_set::{SlotType, TypedSlot};
use crate::src::heap::sweeper::{ConcurrentMajorSweeper, ConcurrentMinorSweeper};
use crate::src::inspector::string_16::String16;
use crate::src::inspector::v8_console_message::V8ConsoleMessage;
use crate::src::inspector::v8_debugger_agent_impl::{CachedScript, DisassemblyChunk};
use crate::src::inspector::v8_debugger_script::V8DebuggerScript;
use crate::src::inspector::v8_heap_profiler_agent_impl::HeapSnapshotTask;
use crate::src::inspector::v8_profiler_agent_impl::ProfileDescriptor;
use crate::src::inspector::v8_stack_trace_impl::AsyncStackTrace;
use crate::src::inspector::value_mirror::{EntryMirror, InternalPropertyMirror, PrivatePropertyMirror, PropertyMirror};
use crate::src::interpreter::bytecode_generator::Accessors;
use crate::src::json::json_parser::JsonContinuation;
use crate::src::libplatform::default_foreground_task_runner::DelayedEntry;
use crate::src::libplatform::default_worker_threads_task_runner::DefaultWorkerThreadsTaskRunnerWorkerThread;
use crate::src::libsampler::sampler::Sampler;
use crate::src::logging::code_events::LogEventListener;
use crate::src::logging::metrics::DelayedEventBase;
use crate::src::maglev::{maglev_basic_block, maglev_ir};
use crate::src::maglev::hamt::IteratorStackEntry;
use crate::src::maglev::maglev_code_gen_state::DeferredCodeInfo;
use crate::src::maglev::maglev_ir::{ArgumentsElements, EagerDeoptInfo, LazyDeoptInfo, NodeBase, ValueNode, VirtualObject};
use crate::src::maglev::maglev_range::Range;
use crate::src::maglev::maglev_regalloc::SpillSlotInfo;
use crate::src::objects::{backing_store, contexts, objects, script};
use crate::src::objects::api_callbacks::{AccessorInfo, InterceptorInfo};
use crate::src::objects::bigint::BigInt;
use crate::src::objects::bytecode_array::BytecodeArray;
use crate::src::objects::code::Code;
use crate::src::objects::contexts::NativeContext;
use crate::src::objects::elements_kind::ElementsKind;
use crate::src::objects::feedback_cell::FeedbackCell;
use crate::src::objects::feedback_vector::FeedbackVector;
use crate::src::objects::fixed_array::WeakArrayList;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::instruction_stream::InstructionStream;
use crate::src::objects::intl_objects::NumberFormatSpan;
use crate::src::objects::js_array_buffer::JSTypedArray;
use crate::src::objects::js_date_time_format::{PatternData, PatternItem};
use crate::src::objects::js_duration_format::Part;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::{JSMessageObject, JSObject, JSReceiver};
use crate::src::objects::js_promise::JSPromise;
use crate::src::objects::map::Map;
use crate::src::objects::prototype_info::PrototypeInfo;
use crate::src::objects::scope_info::ScopeInfo;
use crate::src::objects::shared_function_info::{IsCompiledScope, SharedFunctionInfo};
use crate::src::objects::slots::ExternalPointerSlot;
use crate::src::objects::source_text_module::SourceTextModule;
use crate::src::objects::string::{InternalizedString, String};
use crate::src::objects::string_forwarding_table::BlockVector;
use crate::src::objects::struct_::AccessorPair;
use crate::src::objects::tagged::{Tagged, TaggedHeapObject, TaggedObject};
use crate::src::objects::tagged_impl::TaggedImpl;
use crate::src::objects::templates::FunctionTemplateInfo;
use crate::src::objects::trusted_object::ExposedTrustedObject;
use crate::src::objects::union::UnionCppGCManagedBase;
use crate::src::parsing::parallel_preparser::FunctionScoutFunction;
use crate::src::parsing::parser::Parser;
use crate::src::parsing::parser_base::DeclarationParsingResultDeclaration;
use crate::src::parsing::preparser::PreParser;
use crate::src::parsing::scanner_character_streams::{ChunkedStreamChunk, Utf8ExternalStreamingStreamChunk};
use crate::src::profiler::allocation_tracker::{AllocationTraceNode, AllocationTrackerFunctionInfo};
use crate::src::profiler::heap_snapshot_generator::{
    EmbedderGraphImplEdge, EntryInfo, EntrySourceLocation, HeapEntry, HeapGraphEdge, HeapSnapshot, SourceScopeInfo,
    SourceScopeUse, TimeInterval,
};
use crate::src::profiler::profile_generator::{
    CodeEntry, CodeEntryAndPosition, CpuProfile, CpuProfileSampleInfo, Position, ProfileNode, SourcePositionTuple,
};
use crate::src::regexp::regexp_bytecode_peephole::{BytecodeArgument, BytecodeArgumentCheck, BytecodeArgumentMapping};
use crate::src::runtime::runtime_object::PrivateMember;
use crate::src::sandbox::cppheap_pointer_table::CppHeapPointerTableEntry;
use crate::src::sandbox::external_pointer_table::{ExternalPointerTableEntry, SegmentsIteratorStream};
use crate::src::sandbox::js_dispatch_table::JSDispatchEntry;
use crate::src::sandbox::segmented_table::SegmentedTableSegment;
use crate::src::sandbox::trusted_pointer_table::TrustedPointerTableEntry;
use crate::src::snapshot::deserializer::UnresolvedForwardRef;
use crate::src::snapshot::serializer::BackrefLocation;
use crate::src::snapshot::serializer_deserializer::SerializeEmbedderFieldsCallback;
use crate::src::snapshot::snapshot::SerializableContext;
use crate::src::snapshot::snapshot_data::SnapshotData;
use crate::src::snapshot::sort_builtins::{BuiltinDensitySlot, Cluster};
use crate::src::utils::allocation::VirtualMemory;
use crate::src::wasm::baseline::liftoff_compiler::DebugSideTableBuilderEntryBuilder;
use crate::src::wasm::compilation_environment::CompilationEventCallback;
use crate::src::wasm::function_compiler::{WasmCompilationResult, WasmCompilationUnit};
use crate::src::wasm::fuzzing::random_module_generation::ExportData;
use crate::src::wasm::inlining_tree::InliningTree;
use crate::src::wasm::module_compiler::{AsyncCompileJob, BigUnit, NonblockingPriorityUnit, QueueImpl};
use crate::src::wasm::module_decoder::CustomSectionOffset;
use crate::src::wasm::stacks::StackMemory;
use crate::src::wasm::streaming_decoder::SectionBuffer;
use crate::src::wasm::string_builder_multiline::{LabelInfo, MultiLineStringBuilderLine};
use crate::src::wasm::value_type::{CanonicalTypeIndex, ModuleTypeIndex, RefTypeKind, ValueType};
use crate::src::wasm::wasm_code_manager::{CodeSpaceData, NativeModule, UnpublishedWasmCode, WasmCode};
use crate::src::wasm::wasm_debug::{CachedDebuggingCode, DebugSideTableEntry, EntryValue};
use crate::src::wasm::wasm_disassembler_impl::OffsetsProviderRecGroup;
use crate::src::wasm::wasm_engine::WeakScriptHandle;
use crate::src::wasm::wasm_init_expr::WasmInitExpr;
use crate::src::wasm::wasm_module::{
    NameMap, TypeDefinition, WasmDataSegment, WasmElemSegment, WasmExport, WasmFunction, WasmGlobal, WasmImport,
    WasmMemory, WasmStringRefLiteral, WasmTable, WasmTag, WireBytesRef,
};
use crate::src::wasm::wasm_module_builder::WasmFunctionBuilder;
use crate::src::wasm::wasm_objects::{WasmModuleObject, WasmTagObject};
use crate::src::wasm::wasm_serialization::DeserializationUnit;
use crate::src::wasm::wasm_tracing::{GlobalTraceEntry, MemoryTraceEntry};
use crate::src::wasm::well_known_imports::WellKnownImport;
use crate::src::zone::zone::Zone;
use crate::third_party::inspector_protocol::crdtp::cbor::EnvelopeEncoder;
use crate::third_party::inspector_protocol::crdtp::error_support::ErrorSupportSegment;
use crate::third_party::inspector_protocol::crdtp::json::State;
use rt::{Place as _, Ptr, Text as _};
#[cfg(not(feature = "libv8.so"))]
use crate::lib::split_buffer::SplitBufferFn;

impl __split_buffer_pointer_layout<Ptr<pair<Tagged<String>, i32>>> {
    #[inline]
    pub unsafe fn __reset(&self) {
        self.m().__front_cap = Ptr::null();
        self.m().__begin = Ptr::null();
        self.m().__end = Ptr::null();
        self.m().__back_cap = Ptr::null();
    }
}

impl rt::Destroy for SplitBufferConstructTransactionFormatterState {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionFormatterState) {
        SplitBufferConstructTransactionFormatterState::destroy_2(&*this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionU16Allocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionU16Allocator) {
        SplitBufferConstructTransactionU16Allocator::destroy(&*this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionObjectStatsEntry {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionObjectStatsEntry) {
        SplitBufferConstructTransactionObjectStatsEntry::destroy(&*this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionBasePage {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionBasePage) {
        SplitBufferConstructTransactionBasePage::destroy(&*this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionI32PtrAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionI32PtrAllocator) {
        SplitBufferConstructTransactionI32PtrAllocator::destroy_2(&*this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionI32PtrRecyclingZoneAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionI32PtrRecyclingZoneAllocator) {
        SplitBufferConstructTransactionI32PtrRecyclingZoneAllocator::destroy(&*this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionI32Allocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionI32Allocator) {
        SplitBufferConstructTransactionI32Allocator::destroy(&*this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionJsType {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionJsType) {
        SplitBufferConstructTransactionJsType::destroy(&*this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionI8State {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionI8State) {
        SplitBufferConstructTransactionI8State::destroy_2(&*this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionCsubMatch {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionCsubMatch) {
        SplitBufferConstructTransactionCsubMatch::destroy(&*this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionPendingAssessment {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionPendingAssessment) {
        SplitBufferConstructTransactionPendingAssessment::destroy(&*this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionI32Pair {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionI32Pair) {
        SplitBufferConstructTransactionI32Pair::destroy_2(&*this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionU8SpanU8 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionU8SpanU8) {
        SplitBufferConstructTransactionU8SpanU8::destroy(&*this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionU8SpanDomainDispatcher {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionU8SpanDomainDispatcher) {
        SplitBufferConstructTransactionU8SpanDomainDispatcher::destroy(&*this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionUsizeAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionUsizeAllocator) {
        SplitBufferConstructTransactionUsizeAllocator::destroy(&*this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionUsizePtr {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionUsizePtr) {
        SplitBufferConstructTransactionUsizePtr::destroy_2(&*this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionString {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionString) {
        SplitBufferConstructTransactionString::destroy_2(&*this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionVariableProxy {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionVariableProxy) {
        SplitBufferConstructTransactionVariableProxy::destroy(&*this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionDefaultForegroundTaskRunnerNestability {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionDefaultForegroundTaskRunnerNestability) {
        SplitBufferConstructTransactionDefaultForegroundTaskRunnerNestability::destroy_2(&*this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionFn {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionFn) {
        SplitBufferConstructTransactionFn::destroy_2(&*this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionSsubMatch {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionSsubMatch) {
        SplitBufferConstructTransactionSsubMatch::destroy(&*this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionIdleTask {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionIdleTask) {
        SplitBufferConstructTransactionIdleTask::destroy_2(&*this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionTaskPtr {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionTaskPtr) {
        SplitBufferConstructTransactionTaskPtr::destroy_2(&*this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionTaskAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionTaskAllocator) {
        SplitBufferConstructTransactionTaskAllocator::destroy(&*this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionTurbofanCompilationJobUniquePtr {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionTurbofanCompilationJobUniquePtr) {
        SplitBufferConstructTransactionTurbofanCompilationJobUniquePtr::destroy_2(&*this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionDelayedEventBase {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionDelayedEventBase) {
        SplitBufferConstructTransactionDelayedEventBase::destroy_2(&*this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionTraceBufferChunk {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionTraceBufferChunk) {
        SplitBufferConstructTransactionTraceBufferChunk::destroy(&*this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionV8ConsoleMessage {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionV8ConsoleMessage) {
        SplitBufferConstructTransactionV8ConsoleMessage::destroy_2(&*this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionV8InspectorSessionInspectable {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionV8InspectorSessionInspectable) {
        SplitBufferConstructTransactionV8InspectorSessionInspectable::destroy(&*this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionHistogramUpdate {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionHistogramUpdate) {
        SplitBufferConstructTransactionHistogramUpdate::destroy(&*this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionDeserializationUnitVector {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionDeserializationUnitVector) {
        SplitBufferConstructTransactionDeserializationUnitVector::destroy_2(&*this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionU32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionU32) {
        SplitBufferConstructTransactionU32::destroy(&*this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionUsizeRecyclingZoneAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionUsizeRecyclingZoneAllocator) {
        SplitBufferConstructTransactionUsizeRecyclingZoneAllocator::destroy(&*this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionAllocationProfileNodeSplitBufferPointerLayout {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionAllocationProfileNodeSplitBufferPointerLayout) {
        SplitBufferConstructTransactionAllocationProfileNodeSplitBufferPointerLayout::destroy_2(&*this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionAddressRegion {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionAddressRegion) {
        SplitBufferConstructTransactionAddressRegion::destroy(&*this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionJSDispatchHandle {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionJSDispatchHandle) {
        SplitBufferConstructTransactionJSDispatchHandle::destroy(&*this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionI8UniqueArray {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionI8UniqueArray) {
        SplitBufferConstructTransactionI8UniqueArray::destroy(&*this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionCoverageBlock {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionCoverageBlock) {
        SplitBufferConstructTransactionCoverageBlock::destroy(&*this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionSampleInfo {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionSampleInfo) {
        SplitBufferConstructTransactionSampleInfo::destroy_2(&*this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionDeoptimizationLiteral {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionDeoptimizationLiteral) {
        SplitBufferConstructTransactionDeoptimizationLiteral::destroy(&*this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionObjectDirectHandleUnchecked {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionObjectDirectHandleUnchecked) {
        SplitBufferConstructTransactionObjectDirectHandleUnchecked::destroy(&*this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionWasmTagObject {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionWasmTagObject) {
        SplitBufferConstructTransactionWasmTagObject::destroy(&*this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionFreeVariablesReference {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionFreeVariablesReference) {
        SplitBufferConstructTransactionFreeVariablesReference::destroy(&*this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionFunctionLiteral {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionFunctionLiteral) {
        SplitBufferConstructTransactionFunctionLiteral::destroy(&*this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionGlobalHandlesNode {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionGlobalHandlesNode) {
        SplitBufferConstructTransactionGlobalHandlesNode::destroy(&*this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionSourceTextModule {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionSourceTextModule) {
        SplitBufferConstructTransactionSourceTextModule::destroy(&*this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionObjectHandle {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionObjectHandle) {
        SplitBufferConstructTransactionObjectHandle::destroy(&*this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionTrustedObject {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionTrustedObject) {
        SplitBufferConstructTransactionTrustedObject::destroy(&*this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionHeapEntry {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionHeapEntry) {
        SplitBufferConstructTransactionHeapEntry::destroy_2(&*this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionHeapGraphEdgeSplitBufferPointerLayout {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionHeapGraphEdgeSplitBufferPointerLayout) {
        SplitBufferConstructTransactionHeapGraphEdgeSplitBufferPointerLayout::destroy_2(&*this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionHeapGraphEdgeSplitBufferSizeLayout {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionHeapGraphEdgeSplitBufferSizeLayout) {
        SplitBufferConstructTransactionHeapGraphEdgeSplitBufferSizeLayout::destroy(&*this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionValueLocalUnchecked {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionValueLocalUnchecked) {
        SplitBufferConstructTransactionValueLocalUnchecked::destroy(&*this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionPooledVirtualMemory {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionPooledVirtualMemory) {
        SplitBufferConstructTransactionPooledVirtualMemory::destroy(&*this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionMutablePage {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionMutablePage) {
        SplitBufferConstructTransactionMutablePage::destroy(&*this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionPooledPage {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionPooledPage) {
        SplitBufferConstructTransactionPooledPage::destroy(&*this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionCompressedEntry {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionCompressedEntry) {
        SplitBufferConstructTransactionCompressedEntry::destroy(&*this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionHeapObject {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionHeapObject) {
        SplitBufferConstructTransactionHeapObject::destroy(&*this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionTaggedImpl {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionTaggedImpl) {
        SplitBufferConstructTransactionTaggedImpl::destroy(&*this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionTracedNodeBlock {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionTracedNodeBlock) {
        SplitBufferConstructTransactionTracedNodeBlock::destroy(&*this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionTranslatedFrameIterator {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionTranslatedFrameIterator) {
        SplitBufferConstructTransactionTranslatedFrameIterator::destroy(&*this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionTurbofanCompilationJobPtr {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionTurbofanCompilationJobPtr) {
        SplitBufferConstructTransactionTurbofanCompilationJobPtr::destroy_2(&*this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionBasicBlock {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionBasicBlock) {
        SplitBufferConstructTransactionBasicBlock::destroy(&*this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionLoopStackEntry {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionLoopStackEntry) {
        SplitBufferConstructTransactionLoopStackEntry::destroy(&*this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionExceptionHandler {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionExceptionHandler) {
        SplitBufferConstructTransactionExceptionHandler::destroy(&*this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionIteratorsStates {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionIteratorsStates) {
        SplitBufferConstructTransactionIteratorsStates::destroy(&*this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionDFSStackEntry {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionDFSStackEntry) {
        SplitBufferConstructTransactionDFSStackEntry::destroy(&*this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionDeoptimizationExit {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionDeoptimizationExit) {
        SplitBufferConstructTransactionDeoptimizationExit::destroy(&*this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionNodeState {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionNodeState) {
        SplitBufferConstructTransactionNodeState::destroy(&*this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionNodeState_2 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionNodeState_2) {
        SplitBufferConstructTransactionNodeState_2::destroy(&*this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionNodeAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionNodeAllocator) {
        SplitBufferConstructTransactionNodeAllocator::destroy_2(&*this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionNodeRecyclingZoneAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionNodeRecyclingZoneAllocator) {
        SplitBufferConstructTransactionNodeRecyclingZoneAllocator::destroy(&*this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionNodeState_3 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionNodeState_3) {
        SplitBufferConstructTransactionNodeState_3::destroy(&*this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionRpoNumber {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionRpoNumber) {
        SplitBufferConstructTransactionRpoNumber::destroy(&*this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionOpIndexPtr {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionOpIndexPtr) {
        SplitBufferConstructTransactionOpIndexPtr::destroy(&*this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionSnapshotData_2 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionSnapshotData_2) {
        SplitBufferConstructTransactionSnapshotData_2::destroy(&*this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionSnapshotData_3 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionSnapshotData_3) {
        SplitBufferConstructTransactionSnapshotData_3::destroy(&*this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionSnapshotData_6 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionSnapshotData_6) {
        SplitBufferConstructTransactionSnapshotData_6::destroy(&*this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionSnapshotData_7 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionSnapshotData_7) {
        SplitBufferConstructTransactionSnapshotData_7::destroy(&*this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionSnapshotData_8 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionSnapshotData_8) {
        SplitBufferConstructTransactionSnapshotData_8::destroy(&*this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionSnapshotData_9 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionSnapshotData_9) {
        SplitBufferConstructTransactionSnapshotData_9::destroy(&*this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionSnapshotData_10 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionSnapshotData_10) {
        SplitBufferConstructTransactionSnapshotData_10::destroy(&*this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionSnapshotData_11 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionSnapshotData_11) {
        SplitBufferConstructTransactionSnapshotData_11::destroy(&*this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionSnapshotData_12 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionSnapshotData_12) {
        SplitBufferConstructTransactionSnapshotData_12::destroy(&*this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionSnapshotData_13 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionSnapshotData_13) {
        SplitBufferConstructTransactionSnapshotData_13::destroy(&*this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionBoolSnapshotTableEntry_2 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionBoolSnapshotTableEntry_2) {
        SplitBufferConstructTransactionBoolSnapshotTableEntry_2::destroy(&*this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionValueNode {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionValueNode) {
        SplitBufferConstructTransactionValueNode::destroy(&*this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionMapMaskAndOr {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionMapMaskAndOr) {
        SplitBufferConstructTransactionMapMaskAndOr::destroy(&*this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionOpIndexSnapshotTableEntry {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionOpIndexSnapshotTableEntry) {
        SplitBufferConstructTransactionOpIndexSnapshotTableEntry::destroy(&*this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionOpIndexSnapshotTableEntry_2 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionOpIndexSnapshotTableEntry_2) {
        SplitBufferConstructTransactionOpIndexSnapshotTableEntry_2::destroy(&*this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionOpIndexSnapshotTableEntry_3 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionOpIndexSnapshotTableEntry_3) {
        SplitBufferConstructTransactionOpIndexSnapshotTableEntry_3::destroy(&*this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionStoreObservability {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionStoreObservability) {
        SplitBufferConstructTransactionStoreObservability::destroy(&*this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionTypeSnapshotTableEntry {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionTypeSnapshotTableEntry) {
        SplitBufferConstructTransactionTypeSnapshotTableEntry::destroy(&*this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionValueNode_2 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionValueNode_2) {
        SplitBufferConstructTransactionValueNode_2::destroy(&*this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionValueTypeSnapshotTableEntry {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionValueTypeSnapshotTableEntry) {
        SplitBufferConstructTransactionValueTypeSnapshotTableEntry::destroy(&*this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionRegisterInfo {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionRegisterInfo) {
        SplitBufferConstructTransactionRegisterInfo::destroy(&*this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionLoopEffects {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionLoopEffects) {
        SplitBufferConstructTransactionLoopEffects::destroy(&*this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionHandlerTableEntry {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionHandlerTableEntry) {
        SplitBufferConstructTransactionHandlerTableEntry::destroy(&*this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionNameMap {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionNameMap) {
        SplitBufferConstructTransactionNameMap::destroy(&*this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionCanonicalTypeIndex {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionCanonicalTypeIndex) {
        SplitBufferConstructTransactionCanonicalTypeIndex::destroy(&*this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionCachedDebuggingCode {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionCachedDebuggingCode) {
        SplitBufferConstructTransactionCachedDebuggingCode::destroy(&*this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionEntryValue {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionEntryValue) {
        SplitBufferConstructTransactionEntryValue::destroy(&*this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionDeserializationUnitAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionDeserializationUnitAllocator) {
        SplitBufferConstructTransactionDeserializationUnitAllocator::destroy(&*this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionRefTypeKind {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionRefTypeKind) {
        SplitBufferConstructTransactionRefTypeKind::destroy(&*this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionTypeDefinition {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionTypeDefinition) {
        SplitBufferConstructTransactionTypeDefinition::destroy(&*this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionUnpublishedWasmCode {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionUnpublishedWasmCode) {
        SplitBufferConstructTransactionUnpublishedWasmCode::destroy(&*this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionValueTypeAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionValueTypeAllocator) {
        SplitBufferConstructTransactionValueTypeAllocator::destroy(&*this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionWasmCode {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionWasmCode) {
        SplitBufferConstructTransactionWasmCode::destroy(&*this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionWasmCompilationUnit {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionWasmCompilationUnit) {
        SplitBufferConstructTransactionWasmCompilationUnit::destroy(&*this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionWasmFunction {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionWasmFunction) {
        SplitBufferConstructTransactionWasmFunction::destroy(&*this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionWasmMemory {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionWasmMemory) {
        SplitBufferConstructTransactionWasmMemory::destroy(&*this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionWireBytesRef {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionWireBytesRef) {
        SplitBufferConstructTransactionWireBytesRef::destroy(&*this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionState {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionState) {
        SplitBufferConstructTransactionState::destroy_2(&*this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionDisassemblyChunk {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionDisassemblyChunk) {
        SplitBufferConstructTransactionDisassemblyChunk::destroy(&*this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionCachedScript {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionCachedScript) {
        SplitBufferConstructTransactionCachedScript::destroy_2(&*this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionVoid {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionVoid) {
        SplitBufferConstructTransactionVoid::destroy(&*this)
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
impl rt::Destroy for __split_buffer<FastIterateArrayEntry> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<FastIterateArrayEntry>) {
        __split_buffer::<FastIterateArrayEntry>::destroy(&*this)
    }
}

impl rt::Destroy for __split_buffer<MakeReschedulableLoopHeader> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<MakeReschedulableLoopHeader>) {
        __split_buffer::<MakeReschedulableLoopHeader>::destroy(&*this)
    }
}

impl rt::Destroy for SplitBufferAllocator<Ptr<FormatterState>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferAllocator<Ptr<FormatterState>>) {
        SplitBufferAllocator::<Ptr<FormatterState>>::destroy(&*this)
    }
}

impl rt::Destroy for __split_buffer<StackTraceDebugDetails> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<StackTraceDebugDetails>) {
        __split_buffer::<StackTraceDebugDetails>::destroy_2::<()>(&*this)
    }
}

impl rt::Destroy for __split_buffer<Ptr<i8>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<Ptr<i8>>) { __split_buffer::<Ptr<i8>>::destroy(&*this) }
}

impl rt::Destroy for __split_buffer<i8> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<i8>) { __split_buffer::<i8>::destroy(&*this) }
}

impl rt::Destroy for __split_buffer<u16> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<u16>) { __split_buffer::<u16>::destroy(&*this) }
}

impl rt::Destroy for __split_buffer<Ptr<HeapObjectHeader>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<Ptr<HeapObjectHeader>>) {
        __split_buffer::<Ptr<HeapObjectHeader>>::destroy(&*this)
    }
}

impl rt::Destroy for __split_buffer<Ptr<CpuProfileNode>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<Ptr<CpuProfileNode>>) {
        __split_buffer::<Ptr<CpuProfileNode>>::destroy(&*this)
    }
}

impl rt::Destroy for __split_buffer<Ptr<TemplateHashMapEntryMap>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<Ptr<TemplateHashMapEntryMap>>) {
        __split_buffer::<Ptr<TemplateHashMapEntryMap>>::destroy(&*this)
    }
}

impl rt::Destroy for __split_buffer<Ptr<HeapGraphEdge>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<Ptr<HeapGraphEdge>>) {
        __split_buffer::<Ptr<HeapGraphEdge>>::destroy(&*this)
    }
}

impl rt::Destroy for __split_buffer<Ptr<ProfileNode>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<Ptr<ProfileNode>>) {
        __split_buffer::<Ptr<ProfileNode>>::destroy(&*this)
    }
}

impl rt::Destroy for __split_buffer<Ptr<NodeBase>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<Ptr<NodeBase>>) { __split_buffer::<Ptr<NodeBase>>::destroy(&*this) }
}

impl rt::Destroy for __split_buffer<Ptr<VirtualObject>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<Ptr<VirtualObject>>) {
        __split_buffer::<Ptr<VirtualObject>>::destroy(&*this)
    }
}

impl rt::Destroy for __split_buffer<Ptr<rt::c_void>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<Ptr<rt::c_void>>) { __split_buffer::<Ptr<rt::c_void>>::destroy(&*this) }
}

impl rt::Destroy for __split_buffer<ObjectStatsEntry> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<ObjectStatsEntry>) {
        __split_buffer::<ObjectStatsEntry>::destroy(&*this)
    }
}

impl rt::Destroy for __split_buffer<PageStatistics> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<PageStatistics>) {
        __split_buffer::<PageStatistics>::destroy_2::<()>(&*this)
    }
}

impl rt::Destroy for __split_buffer<SpaceStatistics> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<SpaceStatistics>) {
        __split_buffer::<SpaceStatistics>::destroy_2::<()>(&*this)
    }
}

impl rt::Destroy for __split_buffer<SweptPageState> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<SweptPageState>) {
        __split_buffer::<SweptPageState>::destroy_2::<()>(&*this)
    }
}

impl rt::Destroy for __split_buffer<Ptr<BasePage>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<Ptr<BasePage>>) { __split_buffer::<Ptr<BasePage>>::destroy(&*this) }
}

impl rt::Destroy for __split_buffer<BasicPersistent<MicrotaskQueue, WeakPersistentPolicy>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<BasicPersistent<MicrotaskQueue, WeakPersistentPolicy>>) {
        __split_buffer::<BasicPersistent<MicrotaskQueue, WeakPersistentPolicy>>::destroy_2::<()>(&*this)
    }
}

impl rt::Destroy for __split_buffer<FreeListBlock> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<FreeListBlock>) { __split_buffer::<FreeListBlock>::destroy(&*this) }
}

impl rt::Destroy for __split_buffer<Ptr<HeapBase>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<Ptr<HeapBase>>) { __split_buffer::<Ptr<HeapBase>>::destroy(&*this) }
}

impl rt::Destroy for __split_buffer<Ptr<MoveListener>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<Ptr<MoveListener>>) {
        __split_buffer::<Ptr<MoveListener>>::destroy(&*this)
    }
}

impl rt::Destroy for __split_buffer<Ptr<NormalPage>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<Ptr<NormalPage>>) { __split_buffer::<Ptr<NormalPage>>::destroy(&*this) }
}

impl rt::Destroy for __split_buffer<Ptr<NormalPageSpace>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<Ptr<NormalPageSpace>>) {
        __split_buffer::<Ptr<NormalPageSpace>>::destroy(&*this)
    }
}

impl rt::Destroy for __split_buffer<Ptr<PageMemoryRegion>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<Ptr<PageMemoryRegion>>) {
        __split_buffer::<Ptr<PageMemoryRegion>>::destroy(&*this)
    }
}

impl rt::Destroy for __split_buffer<PreFinalizer> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<PreFinalizer>) { __split_buffer::<PreFinalizer>::destroy(&*this) }
}

impl rt::Destroy for __split_buffer<Ptr<StatsCollectorAllocationObserver>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<Ptr<StatsCollectorAllocationObserver>>) {
        __split_buffer::<Ptr<StatsCollectorAllocationObserver>>::destroy(&*this)
    }
}

impl rt::Destroy for __split_buffer<Ptr<SweepingOnMutatorThreadObserver>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<Ptr<SweepingOnMutatorThreadObserver>>) {
        __split_buffer::<Ptr<SweepingOnMutatorThreadObserver>>::destroy(&*this)
    }
}

impl rt::Destroy for __split_buffer<f64> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<f64>) { __split_buffer::<f64>::destroy(&*this) }
}

impl rt::Destroy for __split_buffer<f32> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<f32>) { __split_buffer::<f32>::destroy(&*this) }
}

impl rt::Destroy for __split_buffer<WorklistLocal<TaggedHeapObject, 64>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<WorklistLocal<TaggedHeapObject, 64>>) {
        __split_buffer::<WorklistLocal<TaggedHeapObject, 64>>::destroy_2::<()>(&*this)
    }
}

impl rt::Destroy for __split_buffer<Locale> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<Locale>) { __split_buffer::<Locale>::destroy_2::<()>(&*this) }
}

impl rt::Destroy for __split_buffer<UnicodeString> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<UnicodeString>) {
        __split_buffer::<UnicodeString>::destroy_2::<()>(&*this)
    }
}

impl rt::Destroy for SplitBufferAllocator<Ptr<i32>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferAllocator<Ptr<i32>>) { SplitBufferAllocator::<Ptr<i32>>::destroy(&*this) }
}

impl rt::Destroy for __split_buffer<i32> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<i32>) { __split_buffer::<i32>::destroy(&*this) }
}

impl rt::Destroy for __split_buffer<isize> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<isize>) { __split_buffer::<isize>::destroy(&*this) }
}

impl rt::Destroy for __split_buffer<u8> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<u8>) { __split_buffer::<u8>::destroy(&*this) }
}

impl rt::Destroy for SplitBufferAllocator<Ptr<__state>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferAllocator<Ptr<__state>>) {
        SplitBufferAllocator::<Ptr<__state>>::destroy(&*this)
    }
}

impl rt::Destroy for __split_buffer<__state> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<__state>) { __split_buffer::<__state>::destroy_2::<()>(&*this) }
}

impl rt::Destroy for __split_buffer<csub_match> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<csub_match>) { __split_buffer::<csub_match>::destroy(&*this) }
}

impl rt::Destroy for __split_buffer<pair<i8, i8>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<pair<i8, i8>>) { __split_buffer::<pair<i8, i8>>::destroy(&*this) }
}

impl rt::Destroy for __split_buffer<pair<Ptr<i8>, i32>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<pair<Ptr<i8>, i32>>) {
        __split_buffer::<pair<Ptr<i8>, i32>>::destroy(&*this)
    }
}

impl rt::Destroy for __split_buffer<pair<Ptr<rt::c_void>, Ptr<rt::c_void>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<pair<Ptr<rt::c_void>, Ptr<rt::c_void>>>) {
        __split_buffer::<pair<Ptr<rt::c_void>, Ptr<rt::c_void>>>::destroy(&*this)
    }
}

impl rt::Destroy for __split_buffer<pair<i32, i32>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<pair<i32, i32>>) { __split_buffer::<pair<i32, i32>>::destroy(&*this) }
}

impl rt::Destroy for __split_buffer<pair<i32, usize>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<pair<i32, usize>>) {
        __split_buffer::<pair<i32, usize>>::destroy(&*this)
    }
}

impl rt::Destroy for __split_buffer<pair<i32, Ptr<Label>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<pair<i32, Ptr<Label>>>) {
        __split_buffer::<pair<i32, Ptr<Label>>>::destroy(&*this)
    }
}

impl rt::Destroy for __split_buffer<pair<i32, Ptr<ValueNode>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<pair<i32, Ptr<ValueNode>>>) {
        __split_buffer::<pair<i32, Ptr<ValueNode>>>::destroy(&*this)
    }
}

impl rt::Destroy for __split_buffer<pair<i32, String16>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<pair<i32, String16>>) {
        __split_buffer::<pair<i32, String16>>::destroy_2::<()>(&*this)
    }
}

impl rt::Destroy for SplitBufferAllocator<Ptr<pair<i32, V8StackTraceId>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferAllocator<Ptr<pair<i32, V8StackTraceId>>>) {
        SplitBufferAllocator::<Ptr<pair<i32, V8StackTraceId>>>::destroy(&*this)
    }
}

impl rt::Destroy for __split_buffer<PairTaskRunner> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<PairTaskRunner>) {
        __split_buffer::<PairTaskRunner>::destroy_2::<()>(&*this)
    }
}

impl rt::Destroy for __split_buffer<pair<shared_ptr<NativeModule>, bool>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<pair<shared_ptr<NativeModule>, bool>>) {
        __split_buffer::<pair<shared_ptr<NativeModule>, bool>>::destroy_2::<()>(&*this)
    }
}

impl rt::Destroy for SplitBufferU8Span {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferU8Span) { SplitBufferU8Span::destroy(&*this) }
}

impl rt::Destroy for __split_buffer<PairU8SpanDomainDispatcher> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<PairU8SpanDomainDispatcher>) {
        __split_buffer::<PairU8SpanDomainDispatcher>::destroy_2::<()>(&*this)
    }
}

impl rt::Destroy for __split_buffer<pair<string, f64>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<pair<string, f64>>) {
        __split_buffer::<pair<string, f64>>::destroy_2::<()>(&*this)
    }
}

impl rt::Destroy for __split_buffer<pair<u32, u8>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<pair<u32, u8>>) { __split_buffer::<pair<u32, u8>>::destroy(&*this) }
}

impl rt::Destroy for __split_buffer<pair<u32, u32>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<pair<u32, u32>>) { __split_buffer::<pair<u32, u32>>::destroy(&*this) }
}

impl rt::Destroy for __split_buffer<pair<u32, CallTargetVector>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<pair<u32, CallTargetVector>>) {
        __split_buffer::<pair<u32, CallTargetVector>>::destroy_2::<()>(&*this)
    }
}

impl rt::Destroy for __split_buffer<pair<u32, UnresolvedForwardRef<Isolate>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<pair<u32, UnresolvedForwardRef<Isolate>>>) {
        __split_buffer::<pair<u32, UnresolvedForwardRef<Isolate>>>::destroy(&*this)
    }
}

impl rt::Destroy for __split_buffer<pair<u32, UnresolvedForwardRef<LocalIsolate>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<pair<u32, UnresolvedForwardRef<LocalIsolate>>>) {
        __split_buffer::<pair<u32, UnresolvedForwardRef<LocalIsolate>>>::destroy(&*this)
    }
}

impl rt::Destroy for __split_buffer<pair<u32, WellKnownImport>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<pair<u32, WellKnownImport>>) {
        __split_buffer::<pair<u32, WellKnownImport>>::destroy(&*this)
    }
}

#[cfg(not(feature = "libv8.so"))]
impl rt::Destroy for __split_buffer<PairFn> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<PairFn>) { __split_buffer::<PairFn>::destroy(&*this) }
}

impl rt::Destroy for __split_buffer<pair<usize, Ptr<i8>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<pair<usize, Ptr<i8>>>) {
        __split_buffer::<pair<usize, Ptr<i8>>>::destroy(&*this)
    }
}

impl rt::Destroy for __split_buffer<pair<usize, u32>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<pair<usize, u32>>) {
        __split_buffer::<pair<usize, u32>>::destroy(&*this)
    }
}

impl rt::Destroy for SplitBufferAllocator<Ptr<pair<usize, usize>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferAllocator<Ptr<pair<usize, usize>>>) {
        SplitBufferAllocator::<Ptr<pair<usize, usize>>>::destroy(&*this)
    }
}

impl rt::Destroy for __split_buffer<pair<usize, usize>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<pair<usize, usize>>) {
        __split_buffer::<pair<usize, usize>>::destroy(&*this)
    }
}

impl rt::Destroy for __split_buffer<pair<usize, Ptr<normal_page::NormalPage>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<pair<usize, Ptr<normal_page::NormalPage>>>) {
        __split_buffer::<pair<usize, Ptr<normal_page::NormalPage>>>::destroy(&*this)
    }
}

impl rt::Destroy for __split_buffer<pair<Global<Context>, Ptr<i8>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<pair<Global<Context>, Ptr<i8>>>) {
        __split_buffer::<pair<Global<Context>, Ptr<i8>>>::destroy_2::<()>(&*this)
    }
}

impl rt::Destroy for __split_buffer<pair<JSDispatchHandle, u16>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<pair<JSDispatchHandle, u16>>) {
        __split_buffer::<pair<JSDispatchHandle, u16>>::destroy(&*this)
    }
}

impl rt::Destroy for __split_buffer<pair<Ptr<GlobalHandlesNode>, PendingPhantomCallback>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<pair<Ptr<GlobalHandlesNode>, PendingPhantomCallback>>) {
        __split_buffer::<pair<Ptr<GlobalHandlesNode>, PendingPhantomCallback>>::destroy(&*this)
    }
}

impl rt::Destroy for SplitBufferAccessorPair {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferAccessorPair) { SplitBufferAccessorPair::destroy(&*this) }
}

impl rt::Destroy for SplitBufferObject {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferObject) { SplitBufferObject::destroy(&*this) }
}

impl rt::Destroy for SplitBufferSharedFunctionInfo {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferSharedFunctionInfo) { SplitBufferSharedFunctionInfo::destroy(&*this) }
}

impl rt::Destroy for SplitBufferStringHandle {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferStringHandle) { SplitBufferStringHandle::destroy(&*this) }
}

impl rt::Destroy for __split_buffer<pair<Ptr<Literal>, Ptr<Accessors<ClassLiteralProperty>>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<pair<Ptr<Literal>, Ptr<Accessors<ClassLiteralProperty>>>>) {
        __split_buffer::<pair<Ptr<Literal>, Ptr<Accessors<ClassLiteralProperty>>>>::destroy(&*this)
    }
}

impl rt::Destroy for __split_buffer<pair<Ptr<Literal>, Ptr<Accessors<ObjectLiteralProperty>>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<pair<Ptr<Literal>, Ptr<Accessors<ObjectLiteralProperty>>>>) {
        __split_buffer::<pair<Ptr<Literal>, Ptr<Accessors<ObjectLiteralProperty>>>>::destroy(&*this)
    }
}

impl rt::Destroy for __split_buffer<pair<ParallelWorkItem, Ptr<MutablePage>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<pair<ParallelWorkItem, Ptr<MutablePage>>>) {
        __split_buffer::<pair<ParallelWorkItem, Ptr<MutablePage>>>::destroy(&*this)
    }
}

impl rt::Destroy for SplitBufferAllocator<Ptr<pair<Tagged<String>, i32>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferAllocator<Ptr<pair<Tagged<String>, i32>>>) {
        SplitBufferAllocator::<Ptr<pair<Tagged<String>, i32>>>::destroy(&*this)
    }
}

impl rt::Destroy for __split_buffer<pair<Ptr<Variable>, Ptr<Variable>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<pair<Ptr<Variable>, Ptr<Variable>>>) {
        __split_buffer::<pair<Ptr<Variable>, Ptr<Variable>>>::destroy(&*this)
    }
}

impl rt::Destroy for __split_buffer<pair<Ptr<VariableProxy>, i32>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<pair<Ptr<VariableProxy>, i32>>) {
        __split_buffer::<pair<Ptr<VariableProxy>, i32>>::destroy(&*this)
    }
}

impl rt::Destroy for SplitBufferAllocator<Ptr<PairDefaultForegroundTaskRunnerNestability>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferAllocator<Ptr<PairDefaultForegroundTaskRunnerNestability>>) {
        SplitBufferAllocator::<Ptr<PairDefaultForegroundTaskRunnerNestability>>::destroy(&*this)
    }
}

impl rt::Destroy for __split_buffer<PairString16> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<PairString16>) {
        __split_buffer::<PairString16>::destroy_2::<()>(&*this)
    }
}

#[cfg(not(feature = "libv8.so"))]
impl rt::Destroy for SplitBufferFn {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferFn) { SplitBufferFn::destroy(&*this) }
}

#[cfg(not(feature = "libv8.so"))]
impl rt::Destroy
    for SplitBufferAllocator<Ptr<pair<Option<unsafe fn(*mut v8_isolate::Isolate, *mut rt::c_void)>, Ptr<rt::c_void>>>>
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut SplitBufferAllocator<
            Ptr<pair<Option<unsafe fn(*mut v8_isolate::Isolate, *mut rt::c_void)>, Ptr<rt::c_void>>>,
        >,
    ) {
        SplitBufferAllocator::<Ptr<pair<Option<unsafe fn(*mut v8_isolate::Isolate, *mut rt::c_void)>, Ptr<rt::c_void>>>>::destroy(&*this)
    }
}

#[cfg(not(feature = "libv8.so"))]
impl rt::Destroy
    for __split_buffer<pair<Option<unsafe fn(*mut v8_isolate::Isolate, *mut rt::c_void)>, Ptr<rt::c_void>>>
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut __split_buffer<pair<Option<unsafe fn(*mut v8_isolate::Isolate, *mut rt::c_void)>, Ptr<rt::c_void>>>,
    ) {
        __split_buffer::<pair<Option<unsafe fn(*mut v8_isolate::Isolate, *mut rt::c_void)>, Ptr<rt::c_void>>>::destroy(
            &*this,
        )
    }
}

impl rt::Destroy for __split_buffer<shared_ptr<BackingStore>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<shared_ptr<BackingStore>>) {
        __split_buffer::<shared_ptr<BackingStore>>::destroy_2::<()>(&*this)
    }
}

impl rt::Destroy for __split_buffer<shared_ptr<Global<Value>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<shared_ptr<Global<Value>>>) {
        __split_buffer::<shared_ptr<Global<Value>>>::destroy_2::<()>(&*this)
    }
}

impl rt::Destroy for __split_buffer<shared_ptr<backing_store::BackingStore>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<shared_ptr<backing_store::BackingStore>>) {
        __split_buffer::<shared_ptr<backing_store::BackingStore>>::destroy_2::<()>(&*this)
    }
}

impl rt::Destroy for __split_buffer<shared_ptr<NativeModule>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<shared_ptr<NativeModule>>) {
        __split_buffer::<shared_ptr<NativeModule>>::destroy_2::<()>(&*this)
    }
}

impl rt::Destroy for __split_buffer<shared_ptr<SectionBuffer>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<shared_ptr<SectionBuffer>>) {
        __split_buffer::<shared_ptr<SectionBuffer>>::destroy_2::<()>(&*this)
    }
}

impl rt::Destroy for __split_buffer<shared_ptr<AsyncStackTrace>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<shared_ptr<AsyncStackTrace>>) {
        __split_buffer::<shared_ptr<AsyncStackTrace>>::destroy_2::<()>(&*this)
    }
}

impl rt::Destroy for __split_buffer<shared_ptr<V8DebuggerScript>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<shared_ptr<V8DebuggerScript>>) {
        __split_buffer::<shared_ptr<V8DebuggerScript>>::destroy_2::<()>(&*this)
    }
}

impl rt::Destroy for __split_buffer<span<i8>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<span<i8>>) { __split_buffer::<span<i8>>::destroy(&*this) }
}

impl rt::Destroy for __split_buffer<ssub_match> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<ssub_match>) { __split_buffer::<ssub_match>::destroy(&*this) }
}

impl rt::Destroy for __split_buffer<string_view> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<string_view>) { __split_buffer::<string_view>::destroy(&*this) }
}

impl rt::Destroy for __split_buffer<tuple<u32, u32, u32>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<tuple<u32, u32, u32>>) {
        __split_buffer::<tuple<u32, u32, u32>>::destroy(&*this)
    }
}

impl rt::Destroy for __split_buffer<tuple_2<Ptr<Flag>, Ptr<Flag>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<tuple_2<Ptr<Flag>, Ptr<Flag>>>) {
        __split_buffer::<tuple_2<Ptr<Flag>, Ptr<Flag>>>::destroy(&*this)
    }
}

impl rt::Destroy for __split_buffer<tuple<TaggedHeapObject, SlotType, usize>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<tuple<TaggedHeapObject, SlotType, usize>>) {
        __split_buffer::<tuple<TaggedHeapObject, SlotType, usize>>::destroy(&*this)
    }
}

impl rt::Destroy for SplitBufferI8Array {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferI8Array) { SplitBufferI8Array::destroy_2::<()>(&*this) }
}

impl rt::Destroy for __split_buffer<unique_ptr<BaseSpace, default_delete<BaseSpace>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<unique_ptr<BaseSpace, default_delete<BaseSpace>>>) {
        __split_buffer::<unique_ptr<BaseSpace, default_delete<BaseSpace>>>::destroy_2::<()>(&*this)
    }
}

impl rt::Destroy for __split_buffer<UniquePtrPersistentNode> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<UniquePtrPersistentNode>) {
        __split_buffer::<UniquePtrPersistentNode>::destroy_5(&*this)
    }
}

impl rt::Destroy for __split_buffer<unique_ptr<EmbedderGraphNode, default_delete<EmbedderGraphNode>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<unique_ptr<EmbedderGraphNode, default_delete<EmbedderGraphNode>>>) {
        __split_buffer::<unique_ptr<EmbedderGraphNode, default_delete<EmbedderGraphNode>>>::destroy_2::<()>(&*this)
    }
}

impl rt::Destroy for SplitBufferAllocator<Ptr<unique_ptr<IdleTask, default_delete<IdleTask>>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferAllocator<Ptr<unique_ptr<IdleTask, default_delete<IdleTask>>>>) {
        SplitBufferAllocator::<Ptr<unique_ptr<IdleTask, default_delete<IdleTask>>>>::destroy(&*this)
    }
}

impl rt::Destroy for SplitBufferAllocator<Ptr<unique_ptr<Task, default_delete<Task>>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferAllocator<Ptr<unique_ptr<Task, default_delete<Task>>>>) {
        SplitBufferAllocator::<Ptr<unique_ptr<Task, default_delete<Task>>>>::destroy(&*this)
    }
}

impl rt::Destroy for __split_buffer<unique_ptr<Task, default_delete<Task>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<unique_ptr<Task, default_delete<Task>>>) {
        __split_buffer::<unique_ptr<Task, default_delete<Task>>>::destroy_2::<()>(&*this)
    }
}

impl rt::Destroy for __split_buffer<unique_ptr<ParallelItem, default_delete<ParallelItem>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<unique_ptr<ParallelItem, default_delete<ParallelItem>>>) {
        __split_buffer::<unique_ptr<ParallelItem, default_delete<ParallelItem>>>::destroy_2::<()>(&*this)
    }
}

impl rt::Destroy for __split_buffer<unique_ptr<TaskState, default_delete<TaskState>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<unique_ptr<TaskState, default_delete<TaskState>>>) {
        __split_buffer::<unique_ptr<TaskState, default_delete<TaskState>>>::destroy_2::<()>(&*this)
    }
}

impl rt::Destroy for __split_buffer<unique_ptr<CpuProfile, default_delete<CpuProfile>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<unique_ptr<CpuProfile, default_delete<CpuProfile>>>) {
        __split_buffer::<unique_ptr<CpuProfile, default_delete<CpuProfile>>>::destroy_2::<()>(&*this)
    }
}

impl rt::Destroy for __split_buffer<unique_ptr<Evacuator, default_delete<Evacuator>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<unique_ptr<Evacuator, default_delete<Evacuator>>>) {
        __split_buffer::<unique_ptr<Evacuator, default_delete<Evacuator>>>::destroy_2::<()>(&*this)
    }
}

impl rt::Destroy for __split_buffer<unique_ptr<HeapSnapshot, default_delete<HeapSnapshot>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<unique_ptr<HeapSnapshot, default_delete<HeapSnapshot>>>) {
        __split_buffer::<unique_ptr<HeapSnapshot, default_delete<HeapSnapshot>>>::destroy_2::<()>(&*this)
    }
}

impl rt::Destroy for __split_buffer<unique_ptr<Scavenger, default_delete<Scavenger>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<unique_ptr<Scavenger, default_delete<Scavenger>>>) {
        __split_buffer::<unique_ptr<Scavenger, default_delete<Scavenger>>>::destroy_2::<()>(&*this)
    }
}

impl rt::Destroy for __split_buffer<unique_ptr<BlockVector, default_delete<BlockVector>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<unique_ptr<BlockVector, default_delete<BlockVector>>>) {
        __split_buffer::<unique_ptr<BlockVector, default_delete<BlockVector>>>::destroy_2::<()>(&*this)
    }
}

impl rt::Destroy
    for SplitBufferAllocator<Ptr<unique_ptr<TurbofanCompilationJob, default_delete<TurbofanCompilationJob>>>>
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut SplitBufferAllocator<
            Ptr<unique_ptr<TurbofanCompilationJob, default_delete<TurbofanCompilationJob>>>,
        >,
    ) {
        SplitBufferAllocator::<Ptr<unique_ptr<TurbofanCompilationJob, default_delete<TurbofanCompilationJob>>>>::destroy(
            &*this,
        )
    }
}

impl rt::Destroy for __split_buffer<unique_ptr<TurbofanCompilationJob, default_delete<TurbofanCompilationJob>>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut __split_buffer<unique_ptr<TurbofanCompilationJob, default_delete<TurbofanCompilationJob>>>,
    ) {
        __split_buffer::<unique_ptr<TurbofanCompilationJob, default_delete<TurbofanCompilationJob>>>::destroy_2::<()>(
            &*this,
        )
    }
}

impl rt::Destroy for __split_buffer<unique_ptr<UpdatingItem, default_delete<UpdatingItem>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<unique_ptr<UpdatingItem, default_delete<UpdatingItem>>>) {
        __split_buffer::<unique_ptr<UpdatingItem, default_delete<UpdatingItem>>>::destroy_2::<()>(&*this)
    }
}

impl rt::Destroy for __split_buffer<unique_ptr<Zone, default_delete<Zone>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<unique_ptr<Zone, default_delete<Zone>>>) {
        __split_buffer::<unique_ptr<Zone, default_delete<Zone>>>::destroy_2::<()>(&*this)
    }
}

impl rt::Destroy for SplitBufferAllocator<Ptr<unique_ptr<DelayedEventBase, default_delete<DelayedEventBase>>>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut SplitBufferAllocator<Ptr<unique_ptr<DelayedEventBase, default_delete<DelayedEventBase>>>>,
    ) {
        SplitBufferAllocator::<Ptr<unique_ptr<DelayedEventBase, default_delete<DelayedEventBase>>>>::destroy(&*this)
    }
}

impl rt::Destroy for __split_buffer<unique_ptr<QueueImpl, default_delete<QueueImpl>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<unique_ptr<QueueImpl, default_delete<QueueImpl>>>) {
        __split_buffer::<unique_ptr<QueueImpl, default_delete<QueueImpl>>>::destroy_2::<()>(&*this)
    }
}

impl rt::Destroy for __split_buffer<unique_ptr<AsyncCompileJob, default_delete<AsyncCompileJob>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<unique_ptr<AsyncCompileJob, default_delete<AsyncCompileJob>>>) {
        __split_buffer::<unique_ptr<AsyncCompileJob, default_delete<AsyncCompileJob>>>::destroy_2::<()>(&*this)
    }
}

impl rt::Destroy for __split_buffer<unique_ptr<CompilationEventCallback, default_delete<CompilationEventCallback>>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut __split_buffer<unique_ptr<CompilationEventCallback, default_delete<CompilationEventCallback>>>,
    ) {
        __split_buffer::<unique_ptr<CompilationEventCallback, default_delete<CompilationEventCallback>>>::destroy_2::<()>(
            &*this,
        )
    }
}

impl rt::Destroy for __split_buffer<unique_ptr<StackMemory, default_delete<StackMemory>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<unique_ptr<StackMemory, default_delete<StackMemory>>>) {
        __split_buffer::<unique_ptr<StackMemory, default_delete<StackMemory>>>::destroy_2::<()>(&*this)
    }
}

impl rt::Destroy for __split_buffer<unique_ptr<WasmCode, default_delete<WasmCode>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<unique_ptr<WasmCode, default_delete<WasmCode>>>) {
        __split_buffer::<unique_ptr<WasmCode, default_delete<WasmCode>>>::destroy_2::<()>(&*this)
    }
}

impl rt::Destroy
    for __split_buffer<
        unique_ptr<
            DefaultWorkerThreadsTaskRunnerWorkerThread,
            default_delete<DefaultWorkerThreadsTaskRunnerWorkerThread>,
        >,
    >
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut __split_buffer<
            unique_ptr<
                DefaultWorkerThreadsTaskRunnerWorkerThread,
                default_delete<DefaultWorkerThreadsTaskRunnerWorkerThread>,
            >,
        >,
    ) {
        __split_buffer::<
            unique_ptr<
                DefaultWorkerThreadsTaskRunnerWorkerThread,
                default_delete<DefaultWorkerThreadsTaskRunnerWorkerThread>,
            >,
        >::destroy_2::<()>(&*this)
    }
}

impl rt::Destroy for __split_buffer<unique_ptr<TraceBufferChunk, default_delete<TraceBufferChunk>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<unique_ptr<TraceBufferChunk, default_delete<TraceBufferChunk>>>) {
        __split_buffer::<unique_ptr<TraceBufferChunk, default_delete<TraceBufferChunk>>>::destroy_2::<()>(&*this)
    }
}

impl rt::Destroy for SplitBufferAllocator<Ptr<unique_ptr<V8ConsoleMessage, default_delete<V8ConsoleMessage>>>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut SplitBufferAllocator<Ptr<unique_ptr<V8ConsoleMessage, default_delete<V8ConsoleMessage>>>>,
    ) {
        SplitBufferAllocator::<Ptr<unique_ptr<V8ConsoleMessage, default_delete<V8ConsoleMessage>>>>::destroy(&*this)
    }
}

impl rt::Destroy for __split_buffer<unique_ptr<V8DebuggerScript, default_delete<V8DebuggerScript>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<unique_ptr<V8DebuggerScript, default_delete<V8DebuggerScript>>>) {
        __split_buffer::<unique_ptr<V8DebuggerScript, default_delete<V8DebuggerScript>>>::destroy_2::<()>(&*this)
    }
}

impl rt::Destroy
    for __split_buffer<unique_ptr<V8InspectorSessionInspectable, default_delete<V8InspectorSessionInspectable>>>
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut __split_buffer<
            unique_ptr<V8InspectorSessionInspectable, default_delete<V8InspectorSessionInspectable>>,
        >,
    ) {
        __split_buffer::<unique_ptr<V8InspectorSessionInspectable, default_delete<V8InspectorSessionInspectable>>>::destroy_2::<()>(&*this)
    }
}

impl rt::Destroy for __split_buffer<unique_ptr<SearchMatch, default_delete<SearchMatch>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<unique_ptr<SearchMatch, default_delete<SearchMatch>>>) {
        __split_buffer::<unique_ptr<SearchMatch, default_delete<SearchMatch>>>::destroy_2::<()>(&*this)
    }
}

impl rt::Destroy for __split_buffer<unique_ptr<BreakLocation, default_delete<BreakLocation>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<unique_ptr<BreakLocation, default_delete<BreakLocation>>>) {
        __split_buffer::<unique_ptr<BreakLocation, default_delete<BreakLocation>>>::destroy_2::<()>(&*this)
    }
}

impl rt::Destroy for __split_buffer<unique_ptr<CallFrame, default_delete<CallFrame>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<unique_ptr<CallFrame, default_delete<CallFrame>>>) {
        __split_buffer::<unique_ptr<CallFrame, default_delete<CallFrame>>>::destroy_2::<()>(&*this)
    }
}

impl rt::Destroy for __split_buffer<unique_ptr<DebugSymbols, default_delete<DebugSymbols>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<unique_ptr<DebugSymbols, default_delete<DebugSymbols>>>) {
        __split_buffer::<unique_ptr<DebugSymbols, default_delete<DebugSymbols>>>::destroy_2::<()>(&*this)
    }
}

impl rt::Destroy for __split_buffer<unique_ptr<Location, default_delete<Location>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<unique_ptr<Location, default_delete<Location>>>) {
        __split_buffer::<unique_ptr<Location, default_delete<Location>>>::destroy_2::<()>(&*this)
    }
}

impl rt::Destroy for __split_buffer<unique_ptr<LocationRange, default_delete<LocationRange>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<unique_ptr<LocationRange, default_delete<LocationRange>>>) {
        __split_buffer::<unique_ptr<LocationRange, default_delete<LocationRange>>>::destroy_2::<()>(&*this)
    }
}

impl rt::Destroy for __split_buffer<unique_ptr<ResolvedBreakpoint, default_delete<ResolvedBreakpoint>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<unique_ptr<ResolvedBreakpoint, default_delete<ResolvedBreakpoint>>>) {
        __split_buffer::<unique_ptr<ResolvedBreakpoint, default_delete<ResolvedBreakpoint>>>::destroy_2::<()>(&*this)
    }
}

impl rt::Destroy for __split_buffer<unique_ptr<Scope, default_delete<Scope>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<unique_ptr<Scope, default_delete<Scope>>>) {
        __split_buffer::<unique_ptr<Scope, default_delete<Scope>>>::destroy_2::<()>(&*this)
    }
}

impl rt::Destroy for __split_buffer<unique_ptr<ScriptPosition, default_delete<ScriptPosition>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<unique_ptr<ScriptPosition, default_delete<ScriptPosition>>>) {
        __split_buffer::<unique_ptr<ScriptPosition, default_delete<ScriptPosition>>>::destroy_2::<()>(&*this)
    }
}

impl rt::Destroy for __split_buffer<unique_ptr<Debugger::SearchMatch, default_delete<Debugger::SearchMatch>>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut __split_buffer<unique_ptr<Debugger::SearchMatch, default_delete<Debugger::SearchMatch>>>,
    ) {
        __split_buffer::<unique_ptr<Debugger::SearchMatch, default_delete<Debugger::SearchMatch>>>::destroy_2::<()>(
            &*this,
        )
    }
}

impl rt::Destroy for __split_buffer<unique_ptr<CollectGarbageCallback, default_delete<CollectGarbageCallback>>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut __split_buffer<unique_ptr<CollectGarbageCallback, default_delete<CollectGarbageCallback>>>,
    ) {
        __split_buffer::<unique_ptr<CollectGarbageCallback, default_delete<CollectGarbageCallback>>>::destroy_2::<()>(
            &*this,
        )
    }
}

impl rt::Destroy for __split_buffer<unique_ptr<SamplingHeapProfileNode, default_delete<SamplingHeapProfileNode>>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut __split_buffer<unique_ptr<SamplingHeapProfileNode, default_delete<SamplingHeapProfileNode>>>,
    ) {
        __split_buffer::<unique_ptr<SamplingHeapProfileNode, default_delete<SamplingHeapProfileNode>>>::destroy_2::<()>(
            &*this,
        )
    }
}

impl rt::Destroy for __split_buffer<unique_ptr<SamplingHeapProfileSample, default_delete<SamplingHeapProfileSample>>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut __split_buffer<unique_ptr<SamplingHeapProfileSample, default_delete<SamplingHeapProfileSample>>>,
    ) {
        __split_buffer::<unique_ptr<SamplingHeapProfileSample, default_delete<SamplingHeapProfileSample>>>::destroy_2::<()>(
            &*this,
        )
    }
}

impl rt::Destroy for __split_buffer<unique_ptr<CoverageRange, default_delete<CoverageRange>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<unique_ptr<CoverageRange, default_delete<CoverageRange>>>) {
        __split_buffer::<unique_ptr<CoverageRange, default_delete<CoverageRange>>>::destroy_2::<()>(&*this)
    }
}

impl rt::Destroy for __split_buffer<unique_ptr<FunctionCoverage, default_delete<FunctionCoverage>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<unique_ptr<FunctionCoverage, default_delete<FunctionCoverage>>>) {
        __split_buffer::<unique_ptr<FunctionCoverage, default_delete<FunctionCoverage>>>::destroy_2::<()>(&*this)
    }
}

impl rt::Destroy for __split_buffer<unique_ptr<PositionTickInfo, default_delete<PositionTickInfo>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<unique_ptr<PositionTickInfo, default_delete<PositionTickInfo>>>) {
        __split_buffer::<unique_ptr<PositionTickInfo, default_delete<PositionTickInfo>>>::destroy_2::<()>(&*this)
    }
}

impl rt::Destroy for __split_buffer<unique_ptr<Profiler::ProfileNode, default_delete<Profiler::ProfileNode>>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut __split_buffer<unique_ptr<Profiler::ProfileNode, default_delete<Profiler::ProfileNode>>>,
    ) {
        __split_buffer::<unique_ptr<Profiler::ProfileNode, default_delete<Profiler::ProfileNode>>>::destroy_2::<()>(
            &*this,
        )
    }
}

impl rt::Destroy for __split_buffer<unique_ptr<ScriptCoverage, default_delete<ScriptCoverage>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<unique_ptr<ScriptCoverage, default_delete<ScriptCoverage>>>) {
        __split_buffer::<unique_ptr<ScriptCoverage, default_delete<ScriptCoverage>>>::destroy_2::<()>(&*this)
    }
}

impl rt::Destroy for __split_buffer<unique_ptr<CallArgument, default_delete<CallArgument>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<unique_ptr<CallArgument, default_delete<CallArgument>>>) {
        __split_buffer::<unique_ptr<CallArgument, default_delete<CallArgument>>>::destroy_2::<()>(&*this)
    }
}

impl rt::Destroy for __split_buffer<unique_ptr<Runtime::CallFrame, default_delete<Runtime::CallFrame>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<unique_ptr<Runtime::CallFrame, default_delete<Runtime::CallFrame>>>) {
        __split_buffer::<unique_ptr<Runtime::CallFrame, default_delete<Runtime::CallFrame>>>::destroy_2::<()>(&*this)
    }
}

impl rt::Destroy for __split_buffer<unique_ptr<EntryPreview, default_delete<EntryPreview>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<unique_ptr<EntryPreview, default_delete<EntryPreview>>>) {
        __split_buffer::<unique_ptr<EntryPreview, default_delete<EntryPreview>>>::destroy_2::<()>(&*this)
    }
}

impl rt::Destroy
    for __split_buffer<unique_ptr<InternalPropertyDescriptor, default_delete<InternalPropertyDescriptor>>>
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut __split_buffer<unique_ptr<InternalPropertyDescriptor, default_delete<InternalPropertyDescriptor>>>,
    ) {
        __split_buffer::<unique_ptr<InternalPropertyDescriptor, default_delete<InternalPropertyDescriptor>>>::destroy_2::<
            (),
        >(&*this)
    }
}

impl rt::Destroy for __split_buffer<unique_ptr<PrivatePropertyDescriptor, default_delete<PrivatePropertyDescriptor>>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut __split_buffer<unique_ptr<PrivatePropertyDescriptor, default_delete<PrivatePropertyDescriptor>>>,
    ) {
        __split_buffer::<unique_ptr<PrivatePropertyDescriptor, default_delete<PrivatePropertyDescriptor>>>::destroy_2::<()>(
            &*this,
        )
    }
}

impl rt::Destroy for __split_buffer<unique_ptr<PropertyDescriptor, default_delete<PropertyDescriptor>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<unique_ptr<PropertyDescriptor, default_delete<PropertyDescriptor>>>) {
        __split_buffer::<unique_ptr<PropertyDescriptor, default_delete<PropertyDescriptor>>>::destroy_2::<()>(&*this)
    }
}

impl rt::Destroy for __split_buffer<unique_ptr<PropertyPreview, default_delete<PropertyPreview>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<unique_ptr<PropertyPreview, default_delete<PropertyPreview>>>) {
        __split_buffer::<unique_ptr<PropertyPreview, default_delete<PropertyPreview>>>::destroy_2::<()>(&*this)
    }
}

impl rt::Destroy for __split_buffer<unique_ptr<RemoteObject, default_delete<RemoteObject>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<unique_ptr<RemoteObject, default_delete<RemoteObject>>>) {
        __split_buffer::<unique_ptr<RemoteObject, default_delete<RemoteObject>>>::destroy_2::<()>(&*this)
    }
}

impl rt::Destroy for __split_buffer<unique_ptr<Domain, default_delete<Domain>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<unique_ptr<Domain, default_delete<Domain>>>) {
        __split_buffer::<unique_ptr<Domain, default_delete<Domain>>>::destroy_2::<()>(&*this)
    }
}

impl rt::Destroy for __split_buffer<unique_ptr<Schema::Domain, default_delete<Schema::Domain>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<unique_ptr<Schema::Domain, default_delete<Schema::Domain>>>) {
        __split_buffer::<unique_ptr<Schema::Domain, default_delete<Schema::Domain>>>::destroy_2::<()>(&*this)
    }
}

impl rt::Destroy for __split_buffer<unique_ptr<Protocol::Value, default_delete<Protocol::Value>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<unique_ptr<Protocol::Value, default_delete<Protocol::Value>>>) {
        __split_buffer::<unique_ptr<Protocol::Value, default_delete<Protocol::Value>>>::destroy_2::<()>(&*this)
    }
}

impl rt::Destroy for __split_buffer<UnorderedMapMap> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<UnorderedMapMap>) {
        __split_buffer::<UnorderedMapMap>::destroy_2::<()>(&*this)
    }
}

impl rt::Destroy for __split_buffer<VariantStatsCounterUpdate> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<VariantStatsCounterUpdate>) {
        __split_buffer::<VariantStatsCounterUpdate>::destroy(&*this)
    }
}

impl rt::Destroy for __split_buffer<vector<u8, allocator<u8>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<vector<u8, allocator<u8>>>) {
        __split_buffer::<vector<u8, allocator<u8>>>::destroy_2::<()>(&*this)
    }
}

impl rt::Destroy for __split_buffer<vector<Part, allocator<Part>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<vector<Part, allocator<Part>>>) {
        __split_buffer::<vector<Part, allocator<Part>>>::destroy_2::<()>(&*this)
    }
}

impl rt::Destroy for SplitBufferAllocator<Ptr<vector<DeserializationUnit, allocator<DeserializationUnit>>>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut SplitBufferAllocator<Ptr<vector<DeserializationUnit, allocator<DeserializationUnit>>>>,
    ) {
        SplitBufferAllocator::<Ptr<vector<DeserializationUnit, allocator<DeserializationUnit>>>>::destroy(&*this)
    }
}

impl rt::Destroy for __split_buffer<vector<ValueType, allocator<ValueType>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<vector<ValueType, allocator<ValueType>>>) {
        __split_buffer::<vector<ValueType, allocator<ValueType>>>::destroy_2::<()>(&*this)
    }
}

impl rt::Destroy for __split_buffer<weak_ptr<NativeModule>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<weak_ptr<NativeModule>>) {
        __split_buffer::<weak_ptr<NativeModule>>::destroy_2::<()>(&*this)
    }
}

impl rt::Destroy for __split_buffer<u32> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<u32>) { __split_buffer::<u32>::destroy(&*this) }
}

impl rt::Destroy for __split_buffer<Ptr<usize>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<Ptr<usize>>) { __split_buffer::<Ptr<usize>>::destroy(&*this) }
}

impl rt::Destroy for __split_buffer_2<usize, StrongRootAllocatorUsize> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_2<usize, StrongRootAllocatorUsize>) {
        __split_buffer_2::<usize, StrongRootAllocatorUsize>::destroy(&*this)
    }
}

impl rt::Destroy for __split_buffer<AllocationProfileAllocation> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<AllocationProfileAllocation>) {
        __split_buffer::<AllocationProfileAllocation>::destroy(&*this)
    }
}

impl rt::Destroy for SplitBufferAllocator<Ptr<AllocationProfileNode>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferAllocator<Ptr<AllocationProfileNode>>) {
        SplitBufferAllocator::<Ptr<AllocationProfileNode>>::destroy(&*this)
    }
}

impl rt::Destroy for __split_buffer<Ptr<AllocationProfileNode>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<Ptr<AllocationProfileNode>>) {
        __split_buffer::<Ptr<AllocationProfileNode>>::destroy(&*this)
    }
}

impl rt::Destroy for __split_buffer<AllocationProfileSample> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<AllocationProfileSample>) {
        __split_buffer::<AllocationProfileSample>::destroy(&*this)
    }
}

impl rt::Destroy for __split_buffer<CompiledWasmModule> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<CompiledWasmModule>) {
        __split_buffer::<CompiledWasmModule>::destroy_2::<()>(&*this)
    }
}

impl rt::Destroy for __split_buffer<CpuProfileDeoptFrame> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<CpuProfileDeoptFrame>) {
        __split_buffer::<CpuProfileDeoptFrame>::destroy(&*this)
    }
}

impl rt::Destroy for __split_buffer<CpuProfileDeoptInfo> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<CpuProfileDeoptInfo>) {
        __split_buffer::<CpuProfileDeoptInfo>::destroy_2::<()>(&*this)
    }
}

impl rt::Destroy for __split_buffer<Global<ArrayBuffer>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<Global<ArrayBuffer>>) {
        __split_buffer::<Global<ArrayBuffer>>::destroy_2::<()>(&*this)
    }
}

impl rt::Destroy for __split_buffer<Global<Object>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<Global<Object>>) {
        __split_buffer::<Global<Object>>::destroy_2::<()>(&*this)
    }
}

impl rt::Destroy for __split_buffer<Global<v8_primitive::String>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<Global<v8_primitive::String>>) {
        __split_buffer::<Global<v8_primitive::String>>::destroy_2::<()>(&*this)
    }
}

impl rt::Destroy for __split_buffer<Global<Script>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<Global<Script>>) {
        __split_buffer::<Global<Script>>::destroy_2::<()>(&*this)
    }
}

impl rt::Destroy for __split_buffer<HeapStatsUpdate> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<HeapStatsUpdate>) { __split_buffer::<HeapStatsUpdate>::destroy(&*this) }
}

impl rt::Destroy for __split_buffer<UseCounterFeature> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<UseCounterFeature>) {
        __split_buffer::<UseCounterFeature>::destroy(&*this)
    }
}

impl rt::Destroy for __split_buffer<line_info_t> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<line_info_t>) { __split_buffer::<line_info_t>::destroy(&*this) }
}

impl rt::Destroy for __split_buffer<Local<Value>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<Local<Value>>) { __split_buffer::<Local<Value>>::destroy(&*this) }
}

impl rt::Destroy for __split_buffer<MemoryRange> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<MemoryRange>) { __split_buffer::<MemoryRange>::destroy(&*this) }
}

impl rt::Destroy for __split_buffer<FlexibleExternalSourceStreamChunk> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<FlexibleExternalSourceStreamChunk>) {
        __split_buffer::<FlexibleExternalSourceStreamChunk>::destroy(&*this)
    }
}

impl rt::Destroy for __split_buffer<StartupData> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<StartupData>) { __split_buffer::<StartupData>::destroy(&*this) }
}

impl rt::Destroy for __split_buffer<AddressRegion> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<AddressRegion>) { __split_buffer::<AddressRegion>::destroy(&*this) }
}

impl rt::Destroy for __split_buffer<DiscriminatedUnionExternalReferenceKind> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<DiscriminatedUnionExternalReferenceKind>) {
        __split_buffer::<DiscriminatedUnionExternalReferenceKind>::destroy(&*this)
    }
}

impl rt::Destroy for __split_buffer<JSDispatchHandle> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<JSDispatchHandle>) {
        __split_buffer::<JSDispatchHandle>::destroy(&*this)
    }
}

impl rt::Destroy for __split_buffer<UniqueArray<i8>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<UniqueArray<i8>>) {
        __split_buffer::<UniqueArray<i8>>::destroy_2::<()>(&*this)
    }
}

impl rt::Destroy for __split_buffer<Vector<i8>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<Vector<i8>>) { __split_buffer::<Vector<i8>>::destroy(&*this) }
}

impl rt::Destroy for __split_buffer<interface_types::BreakLocation> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<interface_types::BreakLocation>) {
        __split_buffer::<interface_types::BreakLocation>::destroy(&*this)
    }
}

impl rt::Destroy for __split_buffer<WasmScriptDebugSymbols> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<WasmScriptDebugSymbols>) {
        __split_buffer::<WasmScriptDebugSymbols>::destroy(&*this)
    }
}

impl rt::Destroy for __split_buffer<Ptr<ParallelItem>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<Ptr<ParallelItem>>) {
        __split_buffer::<Ptr<ParallelItem>>::destroy(&*this)
    }
}

impl rt::Destroy for __split_buffer<Part> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<Part>) { __split_buffer::<Part>::destroy_2::<()>(&*this) }
}

impl rt::Destroy for __split_buffer<PatternData> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<PatternData>) { __split_buffer::<PatternData>::destroy_2::<()>(&*this) }
}

impl rt::Destroy for __split_buffer<PatternItem> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<PatternItem>) { __split_buffer::<PatternItem>::destroy_2::<()>(&*this) }
}

impl rt::Destroy for __split_buffer<SharedFunctionInfoAndCount> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<SharedFunctionInfoAndCount>) {
        __split_buffer::<SharedFunctionInfoAndCount>::destroy(&*this)
    }
}

impl rt::Destroy for __split_buffer<AllocationObserverCounter> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<AllocationObserverCounter>) {
        __split_buffer::<AllocationObserverCounter>::destroy(&*this)
    }
}

impl rt::Destroy for __split_buffer<Ptr<AllocationTraceNode>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<Ptr<AllocationTraceNode>>) {
        __split_buffer::<Ptr<AllocationTraceNode>>::destroy(&*this)
    }
}

impl rt::Destroy for __split_buffer<Ptr<AllocationTrackerFunctionInfo>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<Ptr<AllocationTrackerFunctionInfo>>) {
        __split_buffer::<Ptr<AllocationTrackerFunctionInfo>>::destroy(&*this)
    }
}

impl rt::Destroy for __split_buffer<NewCompiledDataForCachedSfi> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<NewCompiledDataForCachedSfi>) {
        __split_buffer::<NewCompiledDataForCachedSfi>::destroy(&*this)
    }
}

impl rt::Destroy for __split_buffer<debug::BreakLocation> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<debug::BreakLocation>) {
        __split_buffer::<debug::BreakLocation>::destroy(&*this)
    }
}

impl rt::Destroy for __split_buffer<BuiltinDensitySlot> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<BuiltinDensitySlot>) {
        __split_buffer::<BuiltinDensitySlot>::destroy(&*this)
    }
}

impl rt::Destroy for __split_buffer<ChunkedStreamChunk<u8>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<ChunkedStreamChunk<u8>>) {
        __split_buffer::<ChunkedStreamChunk<u8>>::destroy_2::<()>(&*this)
    }
}

impl rt::Destroy for __split_buffer<ChunkedStreamChunk<u16>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<ChunkedStreamChunk<u16>>) {
        __split_buffer::<ChunkedStreamChunk<u16>>::destroy_2::<()>(&*this)
    }
}

impl rt::Destroy for __split_buffer<Ptr<Cluster>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<Ptr<Cluster>>) { __split_buffer::<Ptr<Cluster>>::destroy(&*this) }
}

impl rt::Destroy for __split_buffer<CodeCommentEntry> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<CodeCommentEntry>) {
        __split_buffer::<CodeCommentEntry>::destroy_2::<()>(&*this)
    }
}

impl rt::Destroy for __split_buffer<Ptr<CodeEntry>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<Ptr<CodeEntry>>) { __split_buffer::<Ptr<CodeEntry>>::destroy(&*this) }
}

impl rt::Destroy for __split_buffer<CodeEntryAndPosition> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<CodeEntryAndPosition>) {
        __split_buffer::<CodeEntryAndPosition>::destroy(&*this)
    }
}

impl rt::Destroy for __split_buffer<ContextWorklistPair> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<ContextWorklistPair>) {
        __split_buffer::<ContextWorklistPair>::destroy_2::<()>(&*this)
    }
}

impl rt::Destroy for __split_buffer<CoverageBlock> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<CoverageBlock>) { __split_buffer::<CoverageBlock>::destroy(&*this) }
}

impl rt::Destroy for __split_buffer<CoverageFunction> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<CoverageFunction>) {
        __split_buffer::<CoverageFunction>::destroy_2::<()>(&*this)
    }
}

impl rt::Destroy for __split_buffer<CoverageScript> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<CoverageScript>) {
        __split_buffer::<CoverageScript>::destroy_2::<()>(&*this)
    }
}

impl rt::Destroy for SplitBufferAllocator<Ptr<CpuProfileSampleInfo>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferAllocator<Ptr<CpuProfileSampleInfo>>) {
        SplitBufferAllocator::<Ptr<CpuProfileSampleInfo>>::destroy(&*this)
    }
}

impl rt::Destroy for __split_buffer<ContextChainElement> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<ContextChainElement>) {
        __split_buffer::<ContextChainElement>::destroy_2::<()>(&*this)
    }
}

impl rt::Destroy for __split_buffer<DeferredFinalizationJobData> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<DeferredFinalizationJobData>) {
        __split_buffer::<DeferredFinalizationJobData>::destroy_2::<()>(&*this)
    }
}

impl rt::Destroy for __split_buffer<ValueToMaterialize> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<ValueToMaterialize>) {
        __split_buffer::<ValueToMaterialize>::destroy(&*this)
    }
}

impl rt::Destroy for __split_buffer<UnresolvedForwardRef<Isolate>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<UnresolvedForwardRef<Isolate>>) {
        __split_buffer::<UnresolvedForwardRef<Isolate>>::destroy(&*this)
    }
}

impl rt::Destroy for __split_buffer<UnresolvedForwardRef<LocalIsolate>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<UnresolvedForwardRef<LocalIsolate>>) {
        __split_buffer::<UnresolvedForwardRef<LocalIsolate>>::destroy(&*this)
    }
}

impl rt::Destroy for __split_buffer<DirectHandleUnchecked<AccessorInfo>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<DirectHandleUnchecked<AccessorInfo>>) {
        __split_buffer::<DirectHandleUnchecked<AccessorInfo>>::destroy(&*this)
    }
}

impl rt::Destroy for __split_buffer<DirectHandleUnchecked<AccessorPair>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<DirectHandleUnchecked<AccessorPair>>) {
        __split_buffer::<DirectHandleUnchecked<AccessorPair>>::destroy(&*this)
    }
}

impl rt::Destroy for __split_buffer<DirectHandleUnchecked<BigInt>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<DirectHandleUnchecked<BigInt>>) {
        __split_buffer::<DirectHandleUnchecked<BigInt>>::destroy(&*this)
    }
}

impl rt::Destroy for __split_buffer<DirectHandleUnchecked<ExposedTrustedObject>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<DirectHandleUnchecked<ExposedTrustedObject>>) {
        __split_buffer::<DirectHandleUnchecked<ExposedTrustedObject>>::destroy(&*this)
    }
}

impl rt::Destroy for __split_buffer<DirectHandleUnchecked<FeedbackCell>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<DirectHandleUnchecked<FeedbackCell>>) {
        __split_buffer::<DirectHandleUnchecked<FeedbackCell>>::destroy(&*this)
    }
}

impl rt::Destroy for __split_buffer<DirectHandleUnchecked<FeedbackVector>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<DirectHandleUnchecked<FeedbackVector>>) {
        __split_buffer::<DirectHandleUnchecked<FeedbackVector>>::destroy(&*this)
    }
}

impl rt::Destroy for __split_buffer<DirectHandleUnchecked<FunctionTemplateInfo>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<DirectHandleUnchecked<FunctionTemplateInfo>>) {
        __split_buffer::<DirectHandleUnchecked<FunctionTemplateInfo>>::destroy(&*this)
    }
}

impl rt::Destroy for __split_buffer<DirectHandleUnchecked<HeapObject>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<DirectHandleUnchecked<HeapObject>>) {
        __split_buffer::<DirectHandleUnchecked<HeapObject>>::destroy(&*this)
    }
}

impl rt::Destroy for __split_buffer<DirectHandleUnchecked<InstructionStream>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<DirectHandleUnchecked<InstructionStream>>) {
        __split_buffer::<DirectHandleUnchecked<InstructionStream>>::destroy(&*this)
    }
}

impl rt::Destroy for __split_buffer<DirectHandleUnchecked<InterceptorInfo>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<DirectHandleUnchecked<InterceptorInfo>>) {
        __split_buffer::<DirectHandleUnchecked<InterceptorInfo>>::destroy(&*this)
    }
}

impl rt::Destroy for __split_buffer<DirectHandleUnchecked<InternalizedString>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<DirectHandleUnchecked<InternalizedString>>) {
        __split_buffer::<DirectHandleUnchecked<InternalizedString>>::destroy(&*this)
    }
}

impl rt::Destroy for __split_buffer<DirectHandleUnchecked<JSMessageObject>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<DirectHandleUnchecked<JSMessageObject>>) {
        __split_buffer::<DirectHandleUnchecked<JSMessageObject>>::destroy(&*this)
    }
}

impl rt::Destroy for __split_buffer<DirectHandleUnchecked<JSPromise>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<DirectHandleUnchecked<JSPromise>>) {
        __split_buffer::<DirectHandleUnchecked<JSPromise>>::destroy(&*this)
    }
}

impl rt::Destroy for __split_buffer<DirectHandleUnchecked<JSReceiver>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<DirectHandleUnchecked<JSReceiver>>) {
        __split_buffer::<DirectHandleUnchecked<JSReceiver>>::destroy(&*this)
    }
}

impl rt::Destroy for __split_buffer<DirectHandleUnchecked<Map>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<DirectHandleUnchecked<Map>>) {
        __split_buffer::<DirectHandleUnchecked<Map>>::destroy(&*this)
    }
}

impl rt::Destroy for __split_buffer<DirectHandleUnchecked<objects::Object, Handle<objects::Object>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<DirectHandleUnchecked<objects::Object, Handle<objects::Object>>>) {
        __split_buffer::<DirectHandleUnchecked<objects::Object, Handle<objects::Object>>>::destroy(&*this)
    }
}

impl rt::Destroy for __split_buffer<DirectHandleUnchecked<script::Script>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<DirectHandleUnchecked<script::Script>>) {
        __split_buffer::<DirectHandleUnchecked<script::Script>>::destroy(&*this)
    }
}

impl rt::Destroy for __split_buffer<DirectHandleUnchecked<SourceTextModule>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<DirectHandleUnchecked<SourceTextModule>>) {
        __split_buffer::<DirectHandleUnchecked<SourceTextModule>>::destroy(&*this)
    }
}

impl rt::Destroy for __split_buffer<DirectHandleUnchecked<String>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<DirectHandleUnchecked<String>>) {
        __split_buffer::<DirectHandleUnchecked<String>>::destroy(&*this)
    }
}

impl rt::Destroy for __split_buffer<DirectHandleUnchecked<WasmModuleObject>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<DirectHandleUnchecked<WasmModuleObject>>) {
        __split_buffer::<DirectHandleUnchecked<WasmModuleObject>>::destroy(&*this)
    }
}

impl rt::Destroy for __split_buffer<DirectHandleUnchecked<WasmTagObject>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<DirectHandleUnchecked<WasmTagObject>>) {
        __split_buffer::<DirectHandleUnchecked<WasmTagObject>>::destroy(&*this)
    }
}

impl rt::Destroy for __split_buffer<ElementsKind> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<ElementsKind>) { __split_buffer::<ElementsKind>::destroy(&*this) }
}

impl rt::Destroy for __split_buffer<EmbedderGraphImplEdge> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<EmbedderGraphImplEdge>) {
        __split_buffer::<EmbedderGraphImplEdge>::destroy(&*this)
    }
}

impl rt::Destroy for __split_buffer<EntrySourceLocation> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<EntrySourceLocation>) {
        __split_buffer::<EntrySourceLocation>::destroy(&*this)
    }
}

impl rt::Destroy for __split_buffer<ExternalPointerSlot> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<ExternalPointerSlot>) {
        __split_buffer::<ExternalPointerSlot>::destroy(&*this)
    }
}

impl rt::Destroy for __split_buffer<FinalizeUnoptimizedCompilationData> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<FinalizeUnoptimizedCompilationData>) {
        __split_buffer::<FinalizeUnoptimizedCompilationData>::destroy(&*this)
    }
}

impl rt::Destroy for __split_buffer<Ptr<Flag>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<Ptr<Flag>>) { __split_buffer::<Ptr<Flag>>::destroy(&*this) }
}

impl rt::Destroy for __split_buffer<FreeVariablesReference> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<FreeVariablesReference>) {
        __split_buffer::<FreeVariablesReference>::destroy(&*this)
    }
}

impl rt::Destroy for __split_buffer<Ptr<FunctionLiteral>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<Ptr<FunctionLiteral>>) {
        __split_buffer::<Ptr<FunctionLiteral>>::destroy(&*this)
    }
}

impl rt::Destroy for __split_buffer<FunctionScoutFunction> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<FunctionScoutFunction>) {
        __split_buffer::<FunctionScoutFunction>::destroy(&*this)
    }
}

impl rt::Destroy for __split_buffer<GCCallbacksCallbackData> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<GCCallbacksCallbackData>) {
        __split_buffer::<GCCallbacksCallbackData>::destroy(&*this)
    }
}

impl rt::Destroy for __split_buffer<GCCallbacksInSafepointCallbackData> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<GCCallbacksInSafepointCallbackData>) {
        __split_buffer::<GCCallbacksInSafepointCallbackData>::destroy(&*this)
    }
}

impl rt::Destroy for __split_buffer<Ptr<GlobalHandlesNode>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<Ptr<GlobalHandlesNode>>) {
        __split_buffer::<Ptr<GlobalHandlesNode>>::destroy(&*this)
    }
}

impl rt::Destroy for __split_buffer<PendingPhantomCallback> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<PendingPhantomCallback>) {
        __split_buffer::<PendingPhantomCallback>::destroy(&*this)
    }
}

impl rt::Destroy for __split_buffer<Handle_2<BytecodeArray>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<Handle_2<BytecodeArray>>) {
        __split_buffer::<Handle_2<BytecodeArray>>::destroy(&*this)
    }
}

impl rt::Destroy for __split_buffer<Handle_2<Code>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<Handle_2<Code>>) { __split_buffer::<Handle_2<Code>>::destroy(&*this) }
}

impl rt::Destroy for __split_buffer<Handle_2<HeapObject>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<Handle_2<HeapObject>>) {
        __split_buffer::<Handle_2<HeapObject>>::destroy(&*this)
    }
}

impl rt::Destroy for __split_buffer<Handle_2<JSFunction>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<Handle_2<JSFunction>>) {
        __split_buffer::<Handle_2<JSFunction>>::destroy(&*this)
    }
}

impl rt::Destroy for __split_buffer<Handle_2<JSObject>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<Handle_2<JSObject>>) {
        __split_buffer::<Handle_2<JSObject>>::destroy(&*this)
    }
}

impl rt::Destroy for __split_buffer<Handle_2<JSTypedArray>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<Handle_2<JSTypedArray>>) {
        __split_buffer::<Handle_2<JSTypedArray>>::destroy(&*this)
    }
}

impl rt::Destroy for __split_buffer<Handle_2<NativeContext>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<Handle_2<NativeContext>>) {
        __split_buffer::<Handle_2<NativeContext>>::destroy(&*this)
    }
}

impl rt::Destroy for __split_buffer<Handle<objects::Object>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<Handle<objects::Object>>) {
        __split_buffer::<Handle<objects::Object>>::destroy(&*this)
    }
}

impl rt::Destroy for __split_buffer<Handle_2<PrototypeInfo>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<Handle_2<PrototypeInfo>>) {
        __split_buffer::<Handle_2<PrototypeInfo>>::destroy(&*this)
    }
}

impl rt::Destroy for __split_buffer<Handle_2<ScopeInfo>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<Handle_2<ScopeInfo>>) {
        __split_buffer::<Handle_2<ScopeInfo>>::destroy(&*this)
    }
}

impl rt::Destroy for __split_buffer<Handle_2<script::Script>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<Handle_2<script::Script>>) {
        __split_buffer::<Handle_2<script::Script>>::destroy(&*this)
    }
}

impl rt::Destroy for __split_buffer<Handle_2<SharedFunctionInfo>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<Handle_2<SharedFunctionInfo>>) {
        __split_buffer::<Handle_2<SharedFunctionInfo>>::destroy(&*this)
    }
}

impl rt::Destroy for __split_buffer<Handle<UnionCppGCManagedBase>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<Handle<UnionCppGCManagedBase>>) {
        __split_buffer::<Handle<UnionCppGCManagedBase>>::destroy(&*this)
    }
}

impl rt::Destroy for SplitBufferAllocator<Ptr<HeapEntry>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferAllocator<Ptr<HeapEntry>>) {
        SplitBufferAllocator::<Ptr<HeapEntry>>::destroy(&*this)
    }
}

impl rt::Destroy for SplitBufferAllocator<Ptr<HeapGraphEdge>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferAllocator<Ptr<HeapGraphEdge>>) {
        SplitBufferAllocator::<Ptr<HeapGraphEdge>>::destroy(&*this)
    }
}

impl rt::Destroy for __split_buffer<Ptr<HeapObjectAllocationTracker>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<Ptr<HeapObjectAllocationTracker>>) {
        __split_buffer::<Ptr<HeapObjectAllocationTracker>>::destroy(&*this)
    }
}

impl rt::Destroy for __split_buffer<EntryInfo> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<EntryInfo>) { __split_buffer::<EntryInfo>::destroy(&*this) }
}

impl rt::Destroy for __split_buffer<TimeInterval> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<TimeInterval>) { __split_buffer::<TimeInterval>::destroy(&*this) }
}

impl rt::Destroy for __split_buffer<IsCompiledScope> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<IsCompiledScope>) { __split_buffer::<IsCompiledScope>::destroy(&*this) }
}

impl rt::Destroy for __split_buffer<Ptr<Isolate>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<Ptr<Isolate>>) { __split_buffer::<Ptr<Isolate>>::destroy(&*this) }
}

impl rt::Destroy for __split_buffer<JsonContinuation<u8>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<JsonContinuation<u8>>) {
        __split_buffer::<JsonContinuation<u8>>::destroy_2::<()>(&*this)
    }
}

impl rt::Destroy for __split_buffer<JsonContinuation<u16>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<JsonContinuation<u16>>) {
        __split_buffer::<JsonContinuation<u16>>::destroy_2::<()>(&*this)
    }
}

impl rt::Destroy for __split_buffer<JumpInfo> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<JumpInfo>) { __split_buffer::<JumpInfo>::destroy(&*this) }
}

impl rt::Destroy for __split_buffer<JumpTableInfoEntry> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<JumpTableInfoEntry>) {
        __split_buffer::<JumpTableInfoEntry>::destroy(&*this)
    }
}

impl rt::Destroy for __split_buffer<Ptr<LargePage>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<Ptr<LargePage>>) { __split_buffer::<Ptr<LargePage>>::destroy(&*this) }
}

impl rt::Destroy for __split_buffer<Ptr<LazyCompileDispatcherJob>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<Ptr<LazyCompileDispatcherJob>>) {
        __split_buffer::<Ptr<LazyCompileDispatcherJob>>::destroy(&*this)
    }
}

impl rt::Destroy for __split_buffer<LocalUnchecked<Array>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<LocalUnchecked<Array>>) {
        __split_buffer::<LocalUnchecked<Array>>::destroy(&*this)
    }
}

impl rt::Destroy for __split_buffer<LocalUnchecked<Context>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<LocalUnchecked<Context>>) {
        __split_buffer::<LocalUnchecked<Context>>::destroy(&*this)
    }
}

impl rt::Destroy for __split_buffer<LocalUnchecked<Message>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<LocalUnchecked<Message>>) {
        __split_buffer::<LocalUnchecked<Message>>::destroy(&*this)
    }
}

impl rt::Destroy for __split_buffer<LocalUnchecked<Module>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<LocalUnchecked<Module>>) {
        __split_buffer::<LocalUnchecked<Module>>::destroy(&*this)
    }
}

impl rt::Destroy for __split_buffer<LocalUnchecked<Name>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<LocalUnchecked<Name>>) {
        __split_buffer::<LocalUnchecked<Name>>::destroy(&*this)
    }
}

impl rt::Destroy for __split_buffer<LocalUnchecked<Value>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<LocalUnchecked<Value>>) {
        __split_buffer::<LocalUnchecked<Value>>::destroy(&*this)
    }
}

impl rt::Destroy for __split_buffer<Ptr<LogEventListener>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<Ptr<LogEventListener>>) {
        __split_buffer::<Ptr<LogEventListener>>::destroy(&*this)
    }
}

impl rt::Destroy for __split_buffer<MachineType> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<MachineType>) { __split_buffer::<MachineType>::destroy(&*this) }
}

impl rt::Destroy for __split_buffer<PooledVirtualMemory> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<PooledVirtualMemory>) {
        __split_buffer::<PooledVirtualMemory>::destroy_2::<()>(&*this)
    }
}

impl rt::Destroy for __split_buffer<Ptr<MigrationObserver>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<Ptr<MigrationObserver>>) {
        __split_buffer::<Ptr<MigrationObserver>>::destroy(&*this)
    }
}

impl rt::Destroy for __split_buffer<Ptr<MutablePage>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<Ptr<MutablePage>>) {
        __split_buffer::<Ptr<MutablePage>>::destroy(&*this)
    }
}

impl rt::Destroy for __split_buffer<Ptr<normal_page::NormalPage>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<Ptr<normal_page::NormalPage>>) {
        __split_buffer::<Ptr<normal_page::NormalPage>>::destroy(&*this)
    }
}

impl rt::Destroy for __split_buffer<NumberFormatSpan> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<NumberFormatSpan>) {
        __split_buffer::<NumberFormatSpan>::destroy(&*this)
    }
}

impl rt::Destroy for __split_buffer<ObjectStatsObjectData> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<ObjectStatsObjectData>) {
        __split_buffer::<ObjectStatsObjectData>::destroy(&*this)
    }
}

impl rt::Destroy for __split_buffer<InlinedFunctionHolder> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<InlinedFunctionHolder>) {
        __split_buffer::<InlinedFunctionHolder>::destroy(&*this)
    }
}

impl rt::Destroy for __split_buffer<DeclarationParsingResultDeclaration<Parser, Ptr<Expression>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<DeclarationParsingResultDeclaration<Parser, Ptr<Expression>>>) {
        __split_buffer::<DeclarationParsingResultDeclaration<Parser, Ptr<Expression>>>::destroy(&*this)
    }
}

impl rt::Destroy for __split_buffer<DeclarationParsingResultDeclaration<PreParser>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<DeclarationParsingResultDeclaration<PreParser>>) {
        __split_buffer::<DeclarationParsingResultDeclaration<PreParser>>::destroy(&*this)
    }
}

impl rt::Destroy for __split_buffer<PerClientSafepointData> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<PerClientSafepointData>) {
        __split_buffer::<PerClientSafepointData>::destroy_2::<()>(&*this)
    }
}

impl rt::Destroy for __split_buffer<PinnedObjectEntry> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<PinnedObjectEntry>) {
        __split_buffer::<PinnedObjectEntry>::destroy(&*this)
    }
}

impl rt::Destroy for __split_buffer<PooledPage> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<PooledPage>) { __split_buffer::<PooledPage>::destroy_2::<()>(&*this) }
}

impl rt::Destroy for __split_buffer<Position> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<Position>) { __split_buffer::<Position>::destroy(&*this) }
}

impl rt::Destroy for __split_buffer<PrivateMember> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<PrivateMember>) { __split_buffer::<PrivateMember>::destroy(&*this) }
}

impl rt::Destroy for __split_buffer<ExternalPointerRegistryEntry> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<ExternalPointerRegistryEntry>) {
        __split_buffer::<ExternalPointerRegistryEntry>::destroy(&*this)
    }
}

impl rt::Destroy for __split_buffer<TrustedPointerRegistryEntry> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<TrustedPointerRegistryEntry>) {
        __split_buffer::<TrustedPointerRegistryEntry>::destroy(&*this)
    }
}

impl rt::Destroy for __split_buffer<Ptr<ReadOnlyPage>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<Ptr<ReadOnlyPage>>) {
        __split_buffer::<Ptr<ReadOnlyPage>>::destroy(&*this)
    }
}

impl rt::Destroy for __split_buffer<Ptr<scopes::Scope>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<Ptr<scopes::Scope>>) {
        __split_buffer::<Ptr<scopes::Scope>>::destroy(&*this)
    }
}

impl rt::Destroy for __split_buffer<SegmentedTableSegment<CppHeapPointerTableEntry, 536870912>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<SegmentedTableSegment<CppHeapPointerTableEntry, 536870912>>) {
        __split_buffer::<SegmentedTableSegment<CppHeapPointerTableEntry, 536870912>>::destroy(&*this)
    }
}

impl rt::Destroy for __split_buffer<SegmentedTableSegment<ExternalPointerTableEntry, 536870912>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<SegmentedTableSegment<ExternalPointerTableEntry, 536870912>>) {
        __split_buffer::<SegmentedTableSegment<ExternalPointerTableEntry, 536870912>>::destroy(&*this)
    }
}

impl rt::Destroy for __split_buffer<SegmentedTableSegment<JSDispatchEntry, 536870912>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<SegmentedTableSegment<JSDispatchEntry, 536870912>>) {
        __split_buffer::<SegmentedTableSegment<JSDispatchEntry, 536870912>>::destroy(&*this)
    }
}

impl rt::Destroy for __split_buffer<SegmentedTableSegment<TrustedPointerTableEntry, 67108864>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<SegmentedTableSegment<TrustedPointerTableEntry, 67108864>>) {
        __split_buffer::<SegmentedTableSegment<TrustedPointerTableEntry, 67108864>>::destroy(&*this)
    }
}

impl rt::Destroy for __split_buffer<SegmentsIteratorStream> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<SegmentsIteratorStream>) {
        __split_buffer::<SegmentsIteratorStream>::destroy(&*this)
    }
}

impl rt::Destroy for __split_buffer<SerializeEmbedderFieldsCallback> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<SerializeEmbedderFieldsCallback>) {
        __split_buffer::<SerializeEmbedderFieldsCallback>::destroy(&*this)
    }
}

impl rt::Destroy for __split_buffer<BackrefLocation> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<BackrefLocation>) { __split_buffer::<BackrefLocation>::destroy(&*this) }
}

impl rt::Destroy for __split_buffer<SerializableContext> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<SerializableContext>) {
        __split_buffer::<SerializableContext>::destroy(&*this)
    }
}

impl rt::Destroy for __split_buffer<Ptr<SnapshotData>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<Ptr<SnapshotData>>) {
        __split_buffer::<Ptr<SnapshotData>>::destroy(&*this)
    }
}

impl rt::Destroy for __split_buffer<SourcePositionInfo> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<SourcePositionInfo>) {
        __split_buffer::<SourcePositionInfo>::destroy(&*this)
    }
}

impl rt::Destroy for __split_buffer<SourcePositionTuple> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<SourcePositionTuple>) {
        __split_buffer::<SourcePositionTuple>::destroy(&*this)
    }
}

impl rt::Destroy for __split_buffer<SourceScopeInfo> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<SourceScopeInfo>) { __split_buffer::<SourceScopeInfo>::destroy(&*this) }
}

impl rt::Destroy for __split_buffer<SourceScopeUse> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<SourceScopeUse>) { __split_buffer::<SourceScopeUse>::destroy(&*this) }
}

impl rt::Destroy for __split_buffer<ConcurrentMajorSweeper> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<ConcurrentMajorSweeper>) {
        __split_buffer::<ConcurrentMajorSweeper>::destroy(&*this)
    }
}

impl rt::Destroy for __split_buffer<ConcurrentMinorSweeper> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<ConcurrentMinorSweeper>) {
        __split_buffer::<ConcurrentMinorSweeper>::destroy(&*this)
    }
}

impl rt::Destroy for __split_buffer<Tagged<contexts::Context>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<Tagged<contexts::Context>>) {
        __split_buffer::<Tagged<contexts::Context>>::destroy(&*this)
    }
}

impl rt::Destroy for __split_buffer<TaggedHeapObject> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<TaggedHeapObject>) {
        __split_buffer::<TaggedHeapObject>::destroy(&*this)
    }
}

impl rt::Destroy for __split_buffer<TaggedObject> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<TaggedObject>) { __split_buffer::<TaggedObject>::destroy(&*this) }
}

impl rt::Destroy for __split_buffer<Tagged<SharedFunctionInfo>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<Tagged<SharedFunctionInfo>>) {
        __split_buffer::<Tagged<SharedFunctionInfo>>::destroy(&*this)
    }
}

impl rt::Destroy for __split_buffer<Tagged<WeakArrayList>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<Tagged<WeakArrayList>>) {
        __split_buffer::<Tagged<WeakArrayList>>::destroy(&*this)
    }
}

impl rt::Destroy for __split_buffer<TaggedImpl<{ HeapObjectReferenceType::STRONG as i32 }, usize>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<TaggedImpl<{ HeapObjectReferenceType::STRONG as i32 }, usize>>) {
        __split_buffer::<TaggedImpl<{ HeapObjectReferenceType::STRONG as i32 }, usize>>::destroy(&*this)
    }
}

impl rt::Destroy for __split_buffer<Ptr<TracedNodeBlock>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<Ptr<TracedNodeBlock>>) {
        __split_buffer::<Ptr<TracedNodeBlock>>::destroy(&*this)
    }
}

impl rt::Destroy for __split_buffer<TranslatedFrameIterator> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<TranslatedFrameIterator>) {
        __split_buffer::<TranslatedFrameIterator>::destroy(&*this)
    }
}

impl rt::Destroy for __split_buffer<ObjectPosition> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<ObjectPosition>) { __split_buffer::<ObjectPosition>::destroy(&*this) }
}

impl rt::Destroy for __split_buffer<Ptr<TrustedPointerTableEntry>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<Ptr<TrustedPointerTableEntry>>) {
        __split_buffer::<Ptr<TrustedPointerTableEntry>>::destroy(&*this)
    }
}

impl rt::Destroy for SplitBufferAllocator<Ptr<Ptr<TurbofanCompilationJob>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferAllocator<Ptr<Ptr<TurbofanCompilationJob>>>) {
        SplitBufferAllocator::<Ptr<Ptr<TurbofanCompilationJob>>>::destroy(&*this)
    }
}

impl rt::Destroy for __split_buffer<Ptr<TurbofanCompilationJob>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<Ptr<TurbofanCompilationJob>>) {
        __split_buffer::<Ptr<TurbofanCompilationJob>>::destroy(&*this)
    }
}

impl rt::Destroy for __split_buffer<TypedSlot> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<TypedSlot>) { __split_buffer::<TypedSlot>::destroy(&*this) }
}

impl rt::Destroy for __split_buffer<Utf8ExternalStreamingStreamChunk> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<Utf8ExternalStreamingStreamChunk>) {
        __split_buffer::<Utf8ExternalStreamingStreamChunk>::destroy_2::<()>(&*this)
    }
}

impl rt::Destroy for __split_buffer<Ptr<Variable>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<Ptr<Variable>>) { __split_buffer::<Ptr<Variable>>::destroy(&*this) }
}

impl rt::Destroy for __split_buffer<VirtualMemory> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<VirtualMemory>) {
        __split_buffer::<VirtualMemory>::destroy_2::<()>(&*this)
    }
}

impl rt::Destroy for __split_buffer<MarkingItem> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<MarkingItem>) { __split_buffer::<MarkingItem>::destroy(&*this) }
}

impl rt::Destroy for __split_buffer<Ptr<Zone>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<Ptr<Zone>>) { __split_buffer::<Ptr<Zone>>::destroy(&*this) }
}

impl rt::Destroy for __split_buffer<BaselineCompilerTask> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<BaselineCompilerTask>) {
        __split_buffer::<BaselineCompilerTask>::destroy(&*this)
    }
}

impl rt::Destroy for __split_buffer<Ptr<BasicBlock>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<Ptr<BasicBlock>>) { __split_buffer::<Ptr<BasicBlock>>::destroy(&*this) }
}

impl rt::Destroy for __split_buffer<Ptr<CodeAssemblerExceptionHandlerLabel>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<Ptr<CodeAssemblerExceptionHandlerLabel>>) {
        __split_buffer::<Ptr<CodeAssemblerExceptionHandlerLabel>>::destroy(&*this)
    }
}

impl rt::Destroy for __split_buffer<Edge> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<Edge>) { __split_buffer::<Edge>::destroy(&*this) }
}

impl rt::Destroy for __split_buffer<Ptr<MoveOperands>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<Ptr<MoveOperands>>) {
        __split_buffer::<Ptr<MoveOperands>>::destroy(&*this)
    }
}

impl rt::Destroy for SplitBufferAllocator<Ptr<Ptr<Node>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferAllocator<Ptr<Ptr<Node>>>) {
        SplitBufferAllocator::<Ptr<Ptr<Node>>>::destroy(&*this)
    }
}

impl rt::Destroy for __split_buffer<Ptr<Node>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<Ptr<Node>>) { __split_buffer::<Ptr<Node>>::destroy(&*this) }
}

impl rt::Destroy for __split_buffer<Ptr<StatsScope>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<Ptr<StatsScope>>) { __split_buffer::<Ptr<StatsScope>>::destroy(&*this) }
}

impl rt::Destroy for __split_buffer<GeneratorSplitEdge> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<GeneratorSplitEdge>) {
        __split_buffer::<GeneratorSplitEdge>::destroy(&*this)
    }
}

impl rt::Destroy for __split_buffer<Ptr<ArgumentsElements>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<Ptr<ArgumentsElements>>) {
        __split_buffer::<Ptr<ArgumentsElements>>::destroy(&*this)
    }
}

impl rt::Destroy for __split_buffer<Ptr<maglev_basic_block::BasicBlock>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<Ptr<maglev_basic_block::BasicBlock>>) {
        __split_buffer::<Ptr<maglev_basic_block::BasicBlock>>::destroy(&*this)
    }
}

impl rt::Destroy for __split_buffer<Ptr<DeferredCodeInfo>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<Ptr<DeferredCodeInfo>>) {
        __split_buffer::<Ptr<DeferredCodeInfo>>::destroy(&*this)
    }
}

impl rt::Destroy for __split_buffer<Ptr<EagerDeoptInfo>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<Ptr<EagerDeoptInfo>>) {
        __split_buffer::<Ptr<EagerDeoptInfo>>::destroy(&*this)
    }
}

impl rt::Destroy for __split_buffer<IteratorStackEntry<Ptr<ValueNode>, Range>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<IteratorStackEntry<Ptr<ValueNode>, Range>>) {
        __split_buffer::<IteratorStackEntry<Ptr<ValueNode>, Range>>::destroy(&*this)
    }
}

impl rt::Destroy for __split_buffer<Ptr<LazyDeoptInfo>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<Ptr<LazyDeoptInfo>>) {
        __split_buffer::<Ptr<LazyDeoptInfo>>::destroy(&*this)
    }
}

impl rt::Destroy for __split_buffer<Ptr<maglev_ir::Node>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<Ptr<maglev_ir::Node>>) {
        __split_buffer::<Ptr<maglev_ir::Node>>::destroy(&*this)
    }
}

impl rt::Destroy for __split_buffer<SpillSlotInfo> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<SpillSlotInfo>) { __split_buffer::<SpillSlotInfo>::destroy(&*this) }
}

impl rt::Destroy for __split_buffer<BytecodeArgument> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<BytecodeArgument>) {
        __split_buffer::<BytecodeArgument>::destroy(&*this)
    }
}

impl rt::Destroy for __split_buffer<BytecodeArgumentCheck> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<BytecodeArgumentCheck>) {
        __split_buffer::<BytecodeArgumentCheck>::destroy(&*this)
    }
}

impl rt::Destroy for __split_buffer<BytecodeArgumentMapping> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<BytecodeArgumentMapping>) {
        __split_buffer::<BytecodeArgumentMapping>::destroy(&*this)
    }
}

impl rt::Destroy for __split_buffer<BigUnit> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<BigUnit>) { __split_buffer::<BigUnit>::destroy(&*this) }
}

impl rt::Destroy for __split_buffer<NonblockingPriorityUnit> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<NonblockingPriorityUnit>) {
        __split_buffer::<NonblockingPriorityUnit>::destroy(&*this)
    }
}

impl rt::Destroy for __split_buffer<DebugSideTableBuilderEntryBuilder> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<DebugSideTableBuilderEntryBuilder>) {
        __split_buffer::<DebugSideTableBuilderEntryBuilder>::destroy_2::<()>(&*this)
    }
}

impl rt::Destroy for __split_buffer<WeakScriptHandle> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<WeakScriptHandle>) {
        __split_buffer::<WeakScriptHandle>::destroy_2::<()>(&*this)
    }
}

impl rt::Destroy for __split_buffer<NameMap> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<NameMap>) { __split_buffer::<NameMap>::destroy_2::<()>(&*this) }
}

impl rt::Destroy for __split_buffer<CanonicalTypeIndex> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<CanonicalTypeIndex>) {
        __split_buffer::<CanonicalTypeIndex>::destroy(&*this)
    }
}

impl rt::Destroy for __split_buffer<CustomSectionOffset> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<CustomSectionOffset>) {
        __split_buffer::<CustomSectionOffset>::destroy(&*this)
    }
}

impl rt::Destroy for __split_buffer<CachedDebuggingCode> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<CachedDebuggingCode>) {
        __split_buffer::<CachedDebuggingCode>::destroy_2::<()>(&*this)
    }
}

impl rt::Destroy for __split_buffer<DebugSideTableEntry> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<DebugSideTableEntry>) {
        __split_buffer::<DebugSideTableEntry>::destroy_2::<()>(&*this)
    }
}

impl rt::Destroy for __split_buffer<EntryValue> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<EntryValue>) { __split_buffer::<EntryValue>::destroy(&*this) }
}

impl rt::Destroy for __split_buffer<DeserializationUnit> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<DeserializationUnit>) {
        __split_buffer::<DeserializationUnit>::destroy_2::<()>(&*this)
    }
}

impl rt::Destroy for __split_buffer<GlobalTraceEntry> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<GlobalTraceEntry>) {
        __split_buffer::<GlobalTraceEntry>::destroy(&*this)
    }
}

impl rt::Destroy for __split_buffer<Ptr<InliningTree>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<Ptr<InliningTree>>) {
        __split_buffer::<Ptr<InliningTree>>::destroy(&*this)
    }
}

impl rt::Destroy for __split_buffer<LabelInfo> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<LabelInfo>) { __split_buffer::<LabelInfo>::destroy(&*this) }
}

impl rt::Destroy for __split_buffer<MemoryTraceEntry> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<MemoryTraceEntry>) {
        __split_buffer::<MemoryTraceEntry>::destroy(&*this)
    }
}

impl rt::Destroy for __split_buffer<ModuleTypeIndex> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<ModuleTypeIndex>) { __split_buffer::<ModuleTypeIndex>::destroy(&*this) }
}

impl rt::Destroy for __split_buffer<MultiLineStringBuilderLine> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<MultiLineStringBuilderLine>) {
        __split_buffer::<MultiLineStringBuilderLine>::destroy(&*this)
    }
}

impl rt::Destroy for __split_buffer<CodeSpaceData> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<CodeSpaceData>) { __split_buffer::<CodeSpaceData>::destroy(&*this) }
}

impl rt::Destroy for __split_buffer<OffsetsProviderRecGroup> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<OffsetsProviderRecGroup>) {
        __split_buffer::<OffsetsProviderRecGroup>::destroy(&*this)
    }
}

impl rt::Destroy for __split_buffer<RefTypeKind> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<RefTypeKind>) { __split_buffer::<RefTypeKind>::destroy(&*this) }
}

impl rt::Destroy for __split_buffer<TypeDefinition> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<TypeDefinition>) { __split_buffer::<TypeDefinition>::destroy(&*this) }
}

impl rt::Destroy for __split_buffer<UnpublishedWasmCode> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<UnpublishedWasmCode>) {
        __split_buffer::<UnpublishedWasmCode>::destroy_2::<()>(&*this)
    }
}

impl rt::Destroy for __split_buffer<ValueType> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<ValueType>) { __split_buffer::<ValueType>::destroy(&*this) }
}

impl rt::Destroy for __split_buffer<Ptr<WasmCode>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<Ptr<WasmCode>>) { __split_buffer::<Ptr<WasmCode>>::destroy(&*this) }
}

impl rt::Destroy for __split_buffer<WasmCompilationResult> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<WasmCompilationResult>) {
        __split_buffer::<WasmCompilationResult>::destroy_2::<()>(&*this)
    }
}

impl rt::Destroy for __split_buffer<WasmCompilationUnit> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<WasmCompilationUnit>) {
        __split_buffer::<WasmCompilationUnit>::destroy(&*this)
    }
}

impl rt::Destroy for __split_buffer<WasmDataSegment> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<WasmDataSegment>) { __split_buffer::<WasmDataSegment>::destroy(&*this) }
}

impl rt::Destroy for __split_buffer<WasmElemSegment> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<WasmElemSegment>) { __split_buffer::<WasmElemSegment>::destroy(&*this) }
}

impl rt::Destroy for __split_buffer<WasmExport> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<WasmExport>) { __split_buffer::<WasmExport>::destroy(&*this) }
}

impl rt::Destroy for __split_buffer<WasmFunction> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<WasmFunction>) { __split_buffer::<WasmFunction>::destroy(&*this) }
}

impl rt::Destroy for __split_buffer<Ptr<WasmFunctionBuilder>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<Ptr<WasmFunctionBuilder>>) {
        __split_buffer::<Ptr<WasmFunctionBuilder>>::destroy(&*this)
    }
}

impl rt::Destroy for __split_buffer<WasmGlobal> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<WasmGlobal>) { __split_buffer::<WasmGlobal>::destroy(&*this) }
}

impl rt::Destroy for __split_buffer<WasmImport> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<WasmImport>) { __split_buffer::<WasmImport>::destroy(&*this) }
}

impl rt::Destroy for __split_buffer<WasmInitExpr> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<WasmInitExpr>) { __split_buffer::<WasmInitExpr>::destroy(&*this) }
}

impl rt::Destroy for __split_buffer<WasmMemory> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<WasmMemory>) { __split_buffer::<WasmMemory>::destroy(&*this) }
}

impl rt::Destroy for __split_buffer<WasmStringRefLiteral> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<WasmStringRefLiteral>) {
        __split_buffer::<WasmStringRefLiteral>::destroy(&*this)
    }
}

impl rt::Destroy for __split_buffer<WasmTable> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<WasmTable>) { __split_buffer::<WasmTable>::destroy(&*this) }
}

impl rt::Destroy for __split_buffer<WasmTag> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<WasmTag>) { __split_buffer::<WasmTag>::destroy(&*this) }
}

impl rt::Destroy for __split_buffer<WellKnownImport> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<WellKnownImport>) { __split_buffer::<WellKnownImport>::destroy(&*this) }
}

impl rt::Destroy for __split_buffer<WireBytesRef> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<WireBytesRef>) { __split_buffer::<WireBytesRef>::destroy(&*this) }
}

impl rt::Destroy for __split_buffer<ExportData> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<ExportData>) { __split_buffer::<ExportData>::destroy_2::<()>(&*this) }
}

impl rt::Destroy for __split_buffer<GarbageCollectionFullMainThreadIncrementalMark> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<GarbageCollectionFullMainThreadIncrementalMark>) {
        __split_buffer::<GarbageCollectionFullMainThreadIncrementalMark>::destroy(&*this)
    }
}

impl rt::Destroy for __split_buffer<GarbageCollectionFullMainThreadIncrementalSweep> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<GarbageCollectionFullMainThreadIncrementalSweep>) {
        __split_buffer::<GarbageCollectionFullMainThreadIncrementalSweep>::destroy(&*this)
    }
}

impl rt::Destroy for __split_buffer<DelayedEntry> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<DelayedEntry>) {
        __split_buffer::<DelayedEntry>::destroy_2::<()>(&*this)
    }
}

impl rt::Destroy for __split_buffer<Ptr<DefaultWorkerThreadsTaskRunnerWorkerThread>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<Ptr<DefaultWorkerThreadsTaskRunnerWorkerThread>>) {
        __split_buffer::<Ptr<DefaultWorkerThreadsTaskRunnerWorkerThread>>::destroy(&*this)
    }
}

impl rt::Destroy for __split_buffer<Ptr<Sampler>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<Ptr<Sampler>>) { __split_buffer::<Ptr<Sampler>>::destroy(&*this) }
}

impl rt::Destroy for __split_buffer<ErrorSupportSegment> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<ErrorSupportSegment>) {
        __split_buffer::<ErrorSupportSegment>::destroy(&*this)
    }
}

impl rt::Destroy for __split_buffer<EnvelopeEncoder> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<EnvelopeEncoder>) { __split_buffer::<EnvelopeEncoder>::destroy(&*this) }
}

impl rt::Destroy for SplitBufferAllocator<Ptr<State>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferAllocator<Ptr<State>>) {
        SplitBufferAllocator::<Ptr<State>>::destroy(&*this)
    }
}

impl rt::Destroy for __split_buffer<EntryMirror> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<EntryMirror>) { __split_buffer::<EntryMirror>::destroy_2::<()>(&*this) }
}

impl rt::Destroy for __split_buffer<DisassemblyChunk> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<DisassemblyChunk>) {
        __split_buffer::<DisassemblyChunk>::destroy_2::<()>(&*this)
    }
}

impl rt::Destroy for __split_buffer<InternalPropertyMirror> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<InternalPropertyMirror>) {
        __split_buffer::<InternalPropertyMirror>::destroy_2::<()>(&*this)
    }
}

impl rt::Destroy for __split_buffer<PrivatePropertyMirror> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<PrivatePropertyMirror>) {
        __split_buffer::<PrivatePropertyMirror>::destroy_2::<()>(&*this)
    }
}

impl rt::Destroy for __split_buffer<PropertyMirror> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<PropertyMirror>) {
        __split_buffer::<PropertyMirror>::destroy_2::<()>(&*this)
    }
}

impl rt::Destroy for __split_buffer<String16> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<String16>) { __split_buffer::<String16>::destroy_2::<()>(&*this) }
}

impl rt::Destroy for SplitBufferAllocator<Ptr<CachedScript>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferAllocator<Ptr<CachedScript>>) {
        SplitBufferAllocator::<Ptr<CachedScript>>::destroy(&*this)
    }
}

impl rt::Destroy for __split_buffer<Ptr<HeapSnapshotTask>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<Ptr<HeapSnapshotTask>>) {
        __split_buffer::<Ptr<HeapSnapshotTask>>::destroy(&*this)
    }
}

impl rt::Destroy for __split_buffer<ProfileDescriptor> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<ProfileDescriptor>) {
        __split_buffer::<ProfileDescriptor>::destroy_2::<()>(&*this)
    }
}

impl rt::Destroy for __split_buffer<V8StackFrame> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<V8StackFrame>) { __split_buffer::<V8StackFrame>::destroy(&*this) }
}

impl rt::Destroy for __split_buffer<V8StackTraceId> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<V8StackTraceId>) { __split_buffer::<V8StackTraceId>::destroy(&*this) }
}

impl rt::Destroy for __split_buffer<ContainerState> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<ContainerState>) { __split_buffer::<ContainerState>::destroy(&*this) }
}

impl rt::Destroy for __split_buffer<Ptr<DictionaryValue>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<Ptr<DictionaryValue>>) {
        __split_buffer::<Ptr<DictionaryValue>>::destroy(&*this)
    }
}

#[cfg(not(feature = "libv8.so"))]
impl rt::Destroy for __split_buffer<Option<unsafe fn(*mut v8_isolate::Isolate)>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<Option<unsafe fn(*mut v8_isolate::Isolate)>>) {
        __split_buffer::<Option<unsafe fn(*mut v8_isolate::Isolate)>>::destroy(&*this)
    }
}

impl __split_buffer<csub_match> {
    ///  Copy constructs __n objects starting at `end()` from __x
    ///  throws if construction throws
    ///  Precondition:  __n > 0
    ///  Precondition:  size() + __n <= capacity()
    ///  Postcondition:  size() == old size() + __n
    ///  Postcondition:  [i] == __x for all i in [size() - __n, __n)
    #[inline]
    pub unsafe fn __construct_at_end_with_value_csub_match(&self, __n: usize, __x: Ptr<csub_match>) {
        rt::scoped!(
            SplitBufferConstructTransactionCsubMatch,
            tx = SplitBufferConstructTransactionCsubMatch::new(self.p(), self.end(), __n)
        );
        while tx.__pos != tx.__end {
            allocator_traits::<allocator<csub_match>>::construct_with_arg::<_, Ptr<csub_match>, _, _, 0, 0, false>(
                *self.__get_allocator(),
                tx.__pos,
                __x,
            );
            tx.__pos = tx.__pos.add(1);
        }
    }
}

impl __split_buffer_2<usize, StrongRootAllocatorUsize> {
    #[inline]
    pub unsafe fn construct(&self, mut __cap: usize, __start: usize, __a: StrongRootAllocatorUsize) {
        *self.p().cast::<__split_buffer_size_layout_2<usize, StrongRootAllocatorUsize>>().m() =
            __split_buffer_size_layout_2::new(__a);
        if __cap > 0 {
            let allocation = __allocate_at_least(self.__get_allocator(), __cap);
            self.__set_data(allocation.ptr);
            __cap = allocation.count;
        }
        let begin = self.__front_cap().add(__start);
        self.__set_valid_range(begin, begin);
        self.__set_capacity(__cap);
    }
}

impl SplitBufferAllocator<Ptr<pair<Tagged<String>, i32>>> {
    #[inline]
    pub unsafe fn new_move(__c: Ptr<Self>) -> Self {
        let this = Self { base: __c.base };
        __c.__reset();
        this
    }
}

#[cfg(feature = "libv8.so")]
#[path = "../../../embed/src/copies/lib/split_buffer.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
