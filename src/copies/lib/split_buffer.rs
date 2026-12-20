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
use crate::include::v8_primitive;
use crate::include::cppgc::heap_statistics::{ObjectStatsEntry, PageStatistics, SpaceStatistics};
use crate::include::cppgc::internal::pointer_policies::WeakPersistentPolicy;
use crate::include::cppgc::persistent::BasicPersistent;
use crate::include::libplatform::v8_tracing::TraceBufferChunk;
use crate::include::v8_array_buffer::{ArrayBuffer, BackingStore};
use crate::include::v8_callbacks::line_info_t;
use crate::include::v8_container::Array;
use crate::include::v8_context::Context;
use crate::include::v8_inspector::{V8InspectorSessionInspectable, V8StackFrame, V8StackTraceId};
use crate::include::v8_isolate::Isolate;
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
use crate::lib::iterator::{__wrap_iter, move_iterator};
use crate::lib::memory::{
    AllocatorTraitsPart, UniquePtrArray_2, UniquePtrPersistentNode, __allocate_at_least_mut, allocator,
    allocator_traits, default_delete, shared_ptr, unique_ptr, weak_ptr,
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
    SplitBufferConstructTransactionFunctionLiteral, SplitBufferConstructTransactionGlobalHandlesNode,
    SplitBufferConstructTransactionHandlerTableEntry, SplitBufferConstructTransactionHeapEntry,
    SplitBufferConstructTransactionHeapGraphEdgeSplitBufferPointerLayout,
    SplitBufferConstructTransactionHeapGraphEdgeSplitBufferSizeLayout, SplitBufferConstructTransactionHeapObject,
    SplitBufferConstructTransactionHistogramUpdate, SplitBufferConstructTransactionI32Allocator,
    SplitBufferConstructTransactionI32Pair, SplitBufferConstructTransactionI32PtrAllocator,
    SplitBufferConstructTransactionI32PtrRecyclingZoneAllocator, SplitBufferConstructTransactionI8State,
    SplitBufferConstructTransactionI8UniqueArray, SplitBufferConstructTransactionIdleTask,
    SplitBufferConstructTransactionIteratorsStates, SplitBufferConstructTransactionJSDispatchHandle,
    SplitBufferConstructTransactionLoopEffects, SplitBufferConstructTransactionLoopStackEntry,
    SplitBufferConstructTransactionMapMaskAndOr, SplitBufferConstructTransactionNameMap,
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
    SplitBufferConstructTransactionSnapshotData_14, SplitBufferConstructTransactionSnapshotData_2,
    SplitBufferConstructTransactionSnapshotData_3, SplitBufferConstructTransactionSnapshotData_6,
    SplitBufferConstructTransactionSnapshotData_7, SplitBufferConstructTransactionSnapshotData_8,
    SplitBufferConstructTransactionSnapshotData_9, SplitBufferConstructTransactionSourceTextModule,
    SplitBufferConstructTransactionSsubMatch, SplitBufferConstructTransactionState,
    SplitBufferConstructTransactionStoreObservability, SplitBufferConstructTransactionString,
    SplitBufferConstructTransactionTaggedImpl, SplitBufferConstructTransactionTaskAllocator,
    SplitBufferConstructTransactionTaskPtr, SplitBufferConstructTransactionTraceBufferChunk,
    SplitBufferConstructTransactionTracedNodeBlock, SplitBufferConstructTransactionTranslatedFrameIterator,
    SplitBufferConstructTransactionTrustedObject, SplitBufferConstructTransactionTurbofanCompilationJobPtr,
    SplitBufferConstructTransactionTurbofanCompilationJobUniquePtr, SplitBufferConstructTransactionTypeDefinition,
    SplitBufferConstructTransactionTypeSnapshotTableEntry, SplitBufferConstructTransactionU16Allocator,
    SplitBufferConstructTransactionU32, SplitBufferConstructTransactionU8SpanDomainDispatcher,
    SplitBufferConstructTransactionU8SpanU8, SplitBufferConstructTransactionUnpublishedWasmCode,
    SplitBufferConstructTransactionUsizeAllocator, SplitBufferConstructTransactionUsizePtr,
    SplitBufferConstructTransactionUsizeRecyclingZoneAllocator, SplitBufferConstructTransactionV8ConsoleMessage,
    SplitBufferConstructTransactionV8InspectorSessionInspectable, SplitBufferConstructTransactionValueLocalUnchecked,
    SplitBufferConstructTransactionValueNode, SplitBufferConstructTransactionValueNode_2,
    SplitBufferConstructTransactionValueNode_3, SplitBufferConstructTransactionValueTypeAllocator,
    SplitBufferConstructTransactionValueTypeSnapshotTableEntry, SplitBufferConstructTransactionVariableProxy,
    SplitBufferConstructTransactionVoid, SplitBufferConstructTransactionWasmCode,
    SplitBufferConstructTransactionWasmCompilationUnit, SplitBufferConstructTransactionWasmFunction,
    SplitBufferConstructTransactionWasmMemory, SplitBufferConstructTransactionWasmTagObject,
    SplitBufferConstructTransactionWasmType, SplitBufferConstructTransactionWireBytesRef, SplitBufferFn,
    SplitBufferObject, SplitBufferPointerLayoutPtrRecyclingZoneAllocator, SplitBufferPointerLayoutSourceTextModule,
    SplitBufferSharedFunctionInfo, SplitBufferSizeLayoutContextPair, SplitBufferSizeLayoutI8UniqueArray,
    SplitBufferSizeLayoutObjectDirectHandleUnchecked, SplitBufferSizeLayoutObjectHandle, SplitBufferSizeLayoutPart,
    SplitBufferSizeLayoutTaggedImpl, SplitBufferSizeLayoutTask, SplitBufferSizeLayoutTraceBufferChunk,
    SplitBufferSizeLayoutUsizePairStr, SplitBufferSizeLayoutV8InspectorSessionInspectable,
    SplitBufferSizeLayoutValueLocalUnchecked, SplitBufferSizeLayoutVariableProxy, SplitBufferSizeLayoutWasmTagObject,
    SplitBufferStringHandle, __split_buffer, __split_buffer_2, __split_buffer_pointer_layout,
    __split_buffer_size_layout, __split_buffer_size_layout_2,
};
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::lib::third_party::icu::source::common::unicode::locid::Locale;
use crate::lib::third_party::icu::source::common::unicode::unistr::UnicodeString;
use crate::lib::tuple::{tuple, tuple_2};
use crate::lib::type_traits::false_type;
use crate::lib::unordered_map::UnorderedMapMap;
use crate::lib::utility::{
    PairDefaultForegroundTaskRunnerNestability, PairFn, PairString16, PairTaskRunner, PairU8SpanDomainDispatcher,
    PairU8SpanU8, pair,
};
use crate::lib::variant::VariantStatsCounterUpdate;
use crate::lib::vector::vector;
use crate::src::api::api::FastIterateArrayEntry;
use crate::src::ast::scopes;
use crate::src::ast::ast::{
    ClassLiteralProperty, Expression, FunctionLiteral, Literal, ObjectLiteralProperty, VariableProxy,
};
use crate::src::ast::variables::Variable;
use crate::src::base::address_region::AddressRegion;
use crate::src::base::discriminated_union::DiscriminatedUnionExternalReferenceKind;
use crate::src::base::hashmap_entry::TemplateHashMapEntryMap;
use crate::src::base::small_vector::CallTargetVector;
use crate::src::base::strong_alias::JSDispatchHandle;
use crate::src::base::unique_array::UniqueArray;
use crate::src::base::vector::ConstVector;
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
use crate::src::codegen::safepoint_table::CompressedEntry;
use crate::src::codegen::source_position::SourcePositionInfo;
use crate::src::common::globals::HeapObjectReferenceType;
use crate::src::compiler::backend::code_generator_impl::DeoptimizationExit;
use crate::src::compiler::backend::instruction::{MoveOperands, RpoNumber};
use crate::src::compiler::backend::register_allocator_verifier::PendingAssessment;
use crate::src::compiler::bytecode_analysis::LoopStackEntry;
use crate::src::compiler::bytecode_graph_builder::{ExceptionHandler, IteratorsStates};
use crate::src::compiler::code_assembler::CodeAssemblerExceptionHandlerLabel;
use crate::src::compiler::control_equivalence::DFSStackEntry;
use crate::src::compiler::escape_analysis::EffectGraphReducerNodeState;
use crate::src::compiler::graph_reducer::GraphReducerNodeState;
use crate::src::compiler::node::{Edge, Node};
use crate::src::compiler::raw_machine_assembler::MakeReschedulableLoopHeader;
use crate::src::compiler::schedule::BasicBlock;
use crate::src::compiler::simplified_lowering::RepresentationSelectorNodeState;
use crate::src::compiler::turboshaft::wasm_load_elimination_reducer;
use crate::src::compiler::turboshaft::index::OpIndex;
use crate::src::compiler::turboshaft::late_load_elimination_reducer::{KeyData, MapMaskAndOr};
use crate::src::compiler::turboshaft::operations::VariableData;
use crate::src::compiler::turboshaft::snapshot_table::{
    SnapshotTableEntry, SnapshotTableEntryNoKeyData, SnapshotTableSnapshotData,
};
use crate::src::compiler::turboshaft::store_store_elimination_reducer::{MaybeRedundantStoresKeyData, StoreObservability};
use crate::src::compiler::turboshaft::turbolev_graph_builder::GeneratorSplitEdge;
use crate::src::compiler::turboshaft::types::Type;
use crate::src::compiler::zone_stats::StatsScope;
use crate::src::compiler_dispatcher::lazy_compile_dispatcher::LazyCompileDispatcherJob;
use crate::src::copies::lib::algorithm::move_u8;
use crate::src::copies::lib::memory::{
    __uninitialized_allocator_relocate_context, __uninitialized_allocator_relocate_heap_object,
    __uninitialized_allocator_relocate_i8, __uninitialized_allocator_relocate_locale,
    __uninitialized_allocator_relocate_pattern_data, __uninitialized_allocator_relocate_pattern_item,
    __uninitialized_allocator_relocate_unicode_string,
};
use crate::src::debug::{debug, interface_types};
use crate::src::debug::debug_coverage::{CoverageBlock, CoverageFunction, CoverageScript, SharedFunctionInfoAndCount};
use crate::src::debug::debug_evaluate::ContextChainElement;
use crate::src::debug::debug_interface::{Script, WasmScriptDebugSymbols};
use crate::src::deoptimizer::deoptimizer::ValueToMaterialize;
use crate::src::deoptimizer::translated_state::{ObjectPosition, TranslatedFrameIterator};
use crate::src::diagnostics::objects_printer::StackTraceDebugDetails;
use crate::src::execution::isolate;
use crate::src::execution::local_isolate::LocalIsolate;
use crate::src::execution::microtask_queue::MicrotaskQueue;
use crate::src::flags::flags_impl::Flag;
use crate::src::handles::global_handles::{GlobalHandlesNode, PendingPhantomCallback};
use crate::src::handles::handles::{DirectHandleUnchecked, Handle};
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
use crate::src::interpreter::bytecode_register_optimizer::RegisterInfo;
use crate::src::json::json_parser::JsonContinuation;
use crate::src::libplatform::default_foreground_task_runner::DelayedEntry;
use crate::src::libplatform::default_worker_threads_task_runner::DefaultWorkerThreadsTaskRunnerWorkerThread;
use crate::src::libsampler::sampler::Sampler;
use crate::src::logging::code_events::LogEventListener;
use crate::src::logging::metrics::DelayedEventBase;
use crate::src::maglev::{maglev_basic_block, maglev_ir};
use crate::src::maglev::hamt::IteratorStackEntry;
use crate::src::maglev::maglev_code_gen_state::DeferredCodeInfo;
use crate::src::maglev::maglev_graph_builder::HandlerTableEntry;
use crate::src::maglev::maglev_interpreter_frame_state::LoopEffects;
use crate::src::maglev::maglev_ir::{EagerDeoptInfo, LazyDeoptInfo, NodeBase, ValueNode, VirtualObject};
use crate::src::maglev::maglev_pre_regalloc_codegen_processors::LoopUsedNodes;
use crate::src::maglev::maglev_range::Range;
use crate::src::maglev::maglev_regalloc::SpillSlotInfo;
use crate::src::maglev::turbolev_escape_analysis::ObjectField;
use crate::src::objects::{backing_store, contexts, objects, script};
use crate::src::objects::api_callbacks::{AccessorInfo, InterceptorInfo};
use crate::src::objects::bigint::BigInt;
use crate::src::objects::bytecode_array::BytecodeArray;
use crate::src::objects::code::Code;
use crate::src::objects::contexts::NativeContext;
use crate::src::objects::deoptimization_data::DeoptimizationLiteral;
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
use crate::src::objects::trusted_object::{ExposedTrustedObject, TrustedObject};
use crate::src::objects::union::UnionCppGCManagedBase;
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

impl __split_buffer_pointer_layout<*mut pair<Tagged<String>, i32>> {
    #[inline]
    pub unsafe fn __reset(this: *mut Self) {
        (*this).__front_cap = std::ptr::null_mut::<*mut pair<Tagged<String>, i32>>();
        (*this).__begin = std::ptr::null_mut::<*mut pair<Tagged<String>, i32>>();
        (*this).__end = std::ptr::null_mut::<*mut pair<Tagged<String>, i32>>();
        (*this).__back_cap = std::ptr::null_mut::<*mut pair<Tagged<String>, i32>>();
    }
}

impl __split_buffer_size_layout<__split_buffer<Locale>, Locale> {
    /// Relocates the objects in the range `[__first, __first + __n)` to the front of the buffer, then
    /// swaps `__first`, `__n`, and `__capacity` with `__begin_`, `__size_`, and `__capacity_`,
    /// respectively.
    ///
    /// Precondition: `__front_spare() == __n`.
    /// Exceptions: This function has a strong exception guarantee.
    #[inline]
    pub unsafe fn __relocate_locale(
        this: *mut Self,
        __first: *mut *mut Locale,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin = (*this).__begin.offset((*__n as isize).wrapping_neg());
        let last = (*__first).add(*__n);
        __uninitialized_allocator_relocate_locale(
            &raw mut (*this).__front_cap as *mut allocator<Locale>,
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

impl __split_buffer_size_layout<__split_buffer<UnicodeString>, UnicodeString> {
    #[inline]
    pub unsafe fn __relocate_unicode_string(
        this: *mut Self,
        __first: *mut *mut UnicodeString,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin = (*this).__begin.offset((*__n as isize).wrapping_neg());
        let last = (*__first).add(*__n);
        __uninitialized_allocator_relocate_unicode_string(
            &raw mut (*this).__front_cap as *mut allocator<UnicodeString>,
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

impl SplitBufferSizeLayoutContextPair {
    #[inline]
    pub unsafe fn __relocate_context(
        this: *mut Self,
        __first: *mut *mut pair<Global<Context>, *const i8>,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin = (*this).__begin.offset((*__n as isize).wrapping_neg());
        let last = (*__first).add(*__n);
        __uninitialized_allocator_relocate_context(
            &raw mut (*this).__front_cap as *mut allocator<pair<Global<Context>, *const i8>>,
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

impl __split_buffer_size_layout<__split_buffer<UnorderedMapMap>, UnorderedMapMap> {
    #[inline]
    pub unsafe fn __relocate_heap_object(
        this: *mut Self,
        __first: *mut *mut UnorderedMapMap,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin = (*this).__begin.offset((*__n as isize).wrapping_neg());
        let last = (*__first).add(*__n);
        __uninitialized_allocator_relocate_heap_object(
            &raw mut (*this).__front_cap as *mut allocator<UnorderedMapMap>,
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

impl SplitBufferSizeLayoutI8UniqueArray {
    #[inline]
    pub unsafe fn __relocate_i8(
        this: *mut Self,
        __first: *mut *mut UniqueArray<i8>,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin = (*this).__begin.offset((*__n as isize).wrapping_neg());
        let last = (*__first).add(*__n);
        __uninitialized_allocator_relocate_i8(
            &raw mut (*this).__front_cap as *mut allocator<UniqueArray<i8>>,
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

impl __split_buffer_size_layout<__split_buffer<PatternData>, PatternData> {
    #[inline]
    pub unsafe fn __relocate_pattern_data(
        this: *mut Self,
        __first: *mut *mut PatternData,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin = (*this).__begin.offset((*__n as isize).wrapping_neg());
        let last = (*__first).add(*__n);
        __uninitialized_allocator_relocate_pattern_data(
            &raw mut (*this).__front_cap as *mut allocator<PatternData>,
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

impl __split_buffer_size_layout<__split_buffer<PatternItem>, PatternItem> {
    #[inline]
    pub unsafe fn __relocate_pattern_item(
        this: *mut Self,
        __first: *mut *mut PatternItem,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin = (*this).__begin.offset((*__n as isize).wrapping_neg());
        let last = (*__first).add(*__n);
        __uninitialized_allocator_relocate_pattern_item(
            &raw mut (*this).__front_cap as *mut allocator<PatternItem>,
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

impl rt::Destroy for SplitBufferConstructTransactionFormatterState {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionFormatterState) {
        SplitBufferConstructTransactionFormatterState::destroy::<__split_buffer_pointer_layout<*mut FormatterState>>(
            this,
        )
    }
}

impl rt::Destroy for SplitBufferConstructTransactionU16Allocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionU16Allocator) {
        SplitBufferConstructTransactionU16Allocator::destroy::<__split_buffer_size_layout<__split_buffer<u16>, u16>>(
            this,
        )
    }
}

impl rt::Destroy for SplitBufferConstructTransactionObjectStatsEntry {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionObjectStatsEntry) {
        SplitBufferConstructTransactionObjectStatsEntry::destroy::<
            __split_buffer_size_layout<__split_buffer<ObjectStatsEntry>, ObjectStatsEntry>,
        >(this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionBasePage {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionBasePage) {
        SplitBufferConstructTransactionBasePage::destroy::<
            __split_buffer_size_layout<__split_buffer<*mut BasePage>, *mut BasePage>,
        >(this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionI32PtrAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionI32PtrAllocator) {
        SplitBufferConstructTransactionI32PtrAllocator::destroy::<__split_buffer_pointer_layout<*mut i32>>(this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionI32PtrRecyclingZoneAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionI32PtrRecyclingZoneAllocator) {
        SplitBufferConstructTransactionI32PtrRecyclingZoneAllocator::destroy::<
            SplitBufferPointerLayoutPtrRecyclingZoneAllocator<*mut i32>,
        >(this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionI32Allocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionI32Allocator) {
        SplitBufferConstructTransactionI32Allocator::destroy::<__split_buffer_size_layout<__split_buffer<i32>, i32>>(
            this,
        )
    }
}

impl rt::Destroy for SplitBufferConstructTransactionWasmType {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionWasmType) {
        SplitBufferConstructTransactionWasmType::destroy::<__split_buffer_size_layout<__split_buffer<u8>, u8>>(this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionI8State {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionI8State) {
        SplitBufferConstructTransactionI8State::destroy::<__split_buffer_pointer_layout<*mut __state>>(this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionCsubMatch {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionCsubMatch) {
        SplitBufferConstructTransactionCsubMatch::destroy::<
            __split_buffer_size_layout<__split_buffer<csub_match>, csub_match>,
        >(this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionPendingAssessment {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionPendingAssessment) {
        SplitBufferConstructTransactionPendingAssessment::destroy::<
            SplitBufferPointerLayoutPtrRecyclingZoneAllocator<*mut pair<*const PendingAssessment, i32>>,
        >(this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionI32Pair {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionI32Pair) {
        SplitBufferConstructTransactionI32Pair::destroy::<__split_buffer_pointer_layout<*mut pair<i32, V8StackTraceId>>>(
            this,
        )
    }
}

impl rt::Destroy for SplitBufferConstructTransactionU8SpanU8 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionU8SpanU8) {
        SplitBufferConstructTransactionU8SpanU8::destroy::<
            __split_buffer_size_layout<__split_buffer<PairU8SpanU8>, PairU8SpanU8>,
        >(this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionU8SpanDomainDispatcher {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionU8SpanDomainDispatcher) {
        SplitBufferConstructTransactionU8SpanDomainDispatcher::destroy::<
            __split_buffer_size_layout<__split_buffer<PairU8SpanDomainDispatcher>, PairU8SpanDomainDispatcher>,
        >(this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionUsizeAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionUsizeAllocator) {
        SplitBufferConstructTransactionUsizeAllocator::destroy::<SplitBufferSizeLayoutUsizePairStr>(this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionUsizePtr {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionUsizePtr) {
        SplitBufferConstructTransactionUsizePtr::destroy::<__split_buffer_pointer_layout<*mut pair<usize, usize>>>(this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionString {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionString) {
        SplitBufferConstructTransactionString::destroy::<__split_buffer_pointer_layout<*mut pair<Tagged<String>, i32>>>(
            this,
        )
    }
}

impl rt::Destroy for SplitBufferConstructTransactionVariableProxy {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionVariableProxy) {
        SplitBufferConstructTransactionVariableProxy::destroy::<SplitBufferSizeLayoutVariableProxy>(this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionDefaultForegroundTaskRunnerNestability {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionDefaultForegroundTaskRunnerNestability) {
        SplitBufferConstructTransactionDefaultForegroundTaskRunnerNestability::destroy::<
            __split_buffer_pointer_layout<*mut PairDefaultForegroundTaskRunnerNestability>,
        >(this)
    }
}

#[cfg(not(feature = "libv8.so"))]
impl rt::Destroy for SplitBufferConstructTransactionFn {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionFn) {
        SplitBufferConstructTransactionFn::destroy::<
            __split_buffer_pointer_layout<*mut pair<Option<unsafe fn(*mut Isolate, *mut rt::c_void)>, *mut rt::c_void>>,
        >(this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionSsubMatch {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionSsubMatch) {
        SplitBufferConstructTransactionSsubMatch::destroy::<
            __split_buffer_size_layout<__split_buffer<ssub_match>, ssub_match>,
        >(this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionIdleTask {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionIdleTask) {
        SplitBufferConstructTransactionIdleTask::destroy::<
            __split_buffer_pointer_layout<*mut unique_ptr<IdleTask, default_delete<IdleTask>>>,
        >(this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionTaskPtr {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionTaskPtr) {
        SplitBufferConstructTransactionTaskPtr::destroy::<
            __split_buffer_pointer_layout<*mut unique_ptr<Task, default_delete<Task>>>,
        >(this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionTaskAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionTaskAllocator) {
        SplitBufferConstructTransactionTaskAllocator::destroy::<SplitBufferSizeLayoutTask>(this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionTurbofanCompilationJobUniquePtr {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionTurbofanCompilationJobUniquePtr) {
        SplitBufferConstructTransactionTurbofanCompilationJobUniquePtr::destroy::<
            __split_buffer_pointer_layout<
                *mut unique_ptr<TurbofanCompilationJob, default_delete<TurbofanCompilationJob>>,
            >,
        >(this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionDelayedEventBase {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionDelayedEventBase) {
        SplitBufferConstructTransactionDelayedEventBase::destroy::<
            __split_buffer_pointer_layout<*mut unique_ptr<DelayedEventBase, default_delete<DelayedEventBase>>>,
        >(this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionTraceBufferChunk {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionTraceBufferChunk) {
        SplitBufferConstructTransactionTraceBufferChunk::destroy::<SplitBufferSizeLayoutTraceBufferChunk>(this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionV8ConsoleMessage {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionV8ConsoleMessage) {
        SplitBufferConstructTransactionV8ConsoleMessage::destroy::<
            __split_buffer_pointer_layout<*mut unique_ptr<V8ConsoleMessage, default_delete<V8ConsoleMessage>>>,
        >(this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionV8InspectorSessionInspectable {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionV8InspectorSessionInspectable) {
        SplitBufferConstructTransactionV8InspectorSessionInspectable::destroy::<
            SplitBufferSizeLayoutV8InspectorSessionInspectable,
        >(this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionHistogramUpdate {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionHistogramUpdate) {
        SplitBufferConstructTransactionHistogramUpdate::destroy::<
            __split_buffer_size_layout<__split_buffer<VariantStatsCounterUpdate>, VariantStatsCounterUpdate>,
        >(this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionDeserializationUnitVector {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionDeserializationUnitVector) {
        SplitBufferConstructTransactionDeserializationUnitVector::destroy::<
            __split_buffer_pointer_layout<*mut vector<DeserializationUnit, allocator<DeserializationUnit>>>,
        >(this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionU32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionU32) {
        SplitBufferConstructTransactionU32::destroy::<__split_buffer_size_layout<__split_buffer<u32>, u32>>(this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionUsizeRecyclingZoneAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionUsizeRecyclingZoneAllocator) {
        SplitBufferConstructTransactionUsizeRecyclingZoneAllocator::destroy::<
            SplitBufferPointerLayoutPtrRecyclingZoneAllocator<*mut usize>,
        >(this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionAllocationProfileNodeSplitBufferPointerLayout {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionAllocationProfileNodeSplitBufferPointerLayout) {
        SplitBufferConstructTransactionAllocationProfileNodeSplitBufferPointerLayout::destroy::<
            __split_buffer_pointer_layout<*mut AllocationProfileNode>,
        >(this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionAddressRegion {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionAddressRegion) {
        SplitBufferConstructTransactionAddressRegion::destroy::<
            __split_buffer_size_layout<__split_buffer<AddressRegion>, AddressRegion>,
        >(this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionJSDispatchHandle {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionJSDispatchHandle) {
        SplitBufferConstructTransactionJSDispatchHandle::destroy::<
            __split_buffer_size_layout<__split_buffer<JSDispatchHandle>, JSDispatchHandle>,
        >(this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionI8UniqueArray {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionI8UniqueArray) {
        SplitBufferConstructTransactionI8UniqueArray::destroy::<SplitBufferSizeLayoutI8UniqueArray>(this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionCoverageBlock {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionCoverageBlock) {
        SplitBufferConstructTransactionCoverageBlock::destroy::<
            __split_buffer_size_layout<__split_buffer<CoverageBlock>, CoverageBlock>,
        >(this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionSampleInfo {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionSampleInfo) {
        SplitBufferConstructTransactionSampleInfo::destroy::<__split_buffer_pointer_layout<*mut CpuProfileSampleInfo>>(
            this,
        )
    }
}

impl rt::Destroy for SplitBufferConstructTransactionDeoptimizationLiteral {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionDeoptimizationLiteral) {
        SplitBufferConstructTransactionDeoptimizationLiteral::destroy::<
            SplitBufferPointerLayoutPtrRecyclingZoneAllocator<*mut DeoptimizationLiteral>,
        >(this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionObjectDirectHandleUnchecked {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionObjectDirectHandleUnchecked) {
        SplitBufferConstructTransactionObjectDirectHandleUnchecked::destroy::<
            SplitBufferSizeLayoutObjectDirectHandleUnchecked,
        >(this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionWasmTagObject {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionWasmTagObject) {
        SplitBufferConstructTransactionWasmTagObject::destroy::<SplitBufferSizeLayoutWasmTagObject>(this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionFunctionLiteral {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionFunctionLiteral) {
        SplitBufferConstructTransactionFunctionLiteral::destroy::<
            __split_buffer_size_layout<__split_buffer<*mut FunctionLiteral>, *mut FunctionLiteral>,
        >(this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionGlobalHandlesNode {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionGlobalHandlesNode) {
        SplitBufferConstructTransactionGlobalHandlesNode::destroy::<
            __split_buffer_size_layout<__split_buffer<*mut GlobalHandlesNode>, *mut GlobalHandlesNode>,
        >(this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionSourceTextModule {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionSourceTextModule) {
        SplitBufferConstructTransactionSourceTextModule::destroy::<SplitBufferPointerLayoutSourceTextModule>(this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionObjectHandle {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionObjectHandle) {
        SplitBufferConstructTransactionObjectHandle::destroy::<SplitBufferSizeLayoutObjectHandle>(this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionTrustedObject {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionTrustedObject) {
        SplitBufferConstructTransactionTrustedObject::destroy::<
            SplitBufferPointerLayoutPtrRecyclingZoneAllocator<*mut Handle<TrustedObject>>,
        >(this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionHeapEntry {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionHeapEntry) {
        SplitBufferConstructTransactionHeapEntry::destroy::<__split_buffer_pointer_layout<*mut HeapEntry>>(this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionHeapGraphEdgeSplitBufferPointerLayout {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionHeapGraphEdgeSplitBufferPointerLayout) {
        SplitBufferConstructTransactionHeapGraphEdgeSplitBufferPointerLayout::destroy::<
            __split_buffer_pointer_layout<*mut HeapGraphEdge>,
        >(this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionHeapGraphEdgeSplitBufferSizeLayout {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionHeapGraphEdgeSplitBufferSizeLayout) {
        SplitBufferConstructTransactionHeapGraphEdgeSplitBufferSizeLayout::destroy::<
            __split_buffer_size_layout<__split_buffer<*mut HeapGraphEdge>, *mut HeapGraphEdge>,
        >(this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionValueLocalUnchecked {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionValueLocalUnchecked) {
        SplitBufferConstructTransactionValueLocalUnchecked::destroy::<SplitBufferSizeLayoutValueLocalUnchecked>(this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionPooledVirtualMemory {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionPooledVirtualMemory) {
        SplitBufferConstructTransactionPooledVirtualMemory::destroy::<
            __split_buffer_size_layout<__split_buffer<PooledVirtualMemory>, PooledVirtualMemory>,
        >(this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionPooledPage {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionPooledPage) {
        SplitBufferConstructTransactionPooledPage::destroy::<
            __split_buffer_size_layout<__split_buffer<PooledPage>, PooledPage>,
        >(this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionCompressedEntry {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionCompressedEntry) {
        SplitBufferConstructTransactionCompressedEntry::destroy::<
            SplitBufferPointerLayoutPtrRecyclingZoneAllocator<*mut CompressedEntry>,
        >(this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionHeapObject {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionHeapObject) {
        SplitBufferConstructTransactionHeapObject::destroy::<
            __split_buffer_size_layout<__split_buffer<TaggedHeapObject>, TaggedHeapObject>,
        >(this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionTaggedImpl {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionTaggedImpl) {
        SplitBufferConstructTransactionTaggedImpl::destroy::<SplitBufferSizeLayoutTaggedImpl>(this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionTracedNodeBlock {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionTracedNodeBlock) {
        SplitBufferConstructTransactionTracedNodeBlock::destroy::<
            __split_buffer_size_layout<__split_buffer<*mut TracedNodeBlock>, *mut TracedNodeBlock>,
        >(this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionTranslatedFrameIterator {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionTranslatedFrameIterator) {
        SplitBufferConstructTransactionTranslatedFrameIterator::destroy::<
            __split_buffer_size_layout<__split_buffer<TranslatedFrameIterator>, TranslatedFrameIterator>,
        >(this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionTurbofanCompilationJobPtr {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionTurbofanCompilationJobPtr) {
        SplitBufferConstructTransactionTurbofanCompilationJobPtr::destroy::<
            __split_buffer_pointer_layout<*mut *mut TurbofanCompilationJob>,
        >(this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionBasicBlock {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionBasicBlock) {
        SplitBufferConstructTransactionBasicBlock::destroy::<
            SplitBufferPointerLayoutPtrRecyclingZoneAllocator<*mut *mut BasicBlock>,
        >(this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionLoopStackEntry {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionLoopStackEntry) {
        SplitBufferConstructTransactionLoopStackEntry::destroy::<
            SplitBufferPointerLayoutPtrRecyclingZoneAllocator<*mut LoopStackEntry>,
        >(this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionExceptionHandler {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionExceptionHandler) {
        SplitBufferConstructTransactionExceptionHandler::destroy::<
            SplitBufferPointerLayoutPtrRecyclingZoneAllocator<*mut ExceptionHandler>,
        >(this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionIteratorsStates {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionIteratorsStates) {
        SplitBufferConstructTransactionIteratorsStates::destroy::<
            SplitBufferPointerLayoutPtrRecyclingZoneAllocator<*mut IteratorsStates>,
        >(this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionDFSStackEntry {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionDFSStackEntry) {
        SplitBufferConstructTransactionDFSStackEntry::destroy::<
            SplitBufferPointerLayoutPtrRecyclingZoneAllocator<*mut DFSStackEntry>,
        >(this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionDeoptimizationExit {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionDeoptimizationExit) {
        SplitBufferConstructTransactionDeoptimizationExit::destroy::<
            SplitBufferPointerLayoutPtrRecyclingZoneAllocator<*mut *mut DeoptimizationExit>,
        >(this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionNodeState {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionNodeState) {
        SplitBufferConstructTransactionNodeState::destroy::<
            SplitBufferPointerLayoutPtrRecyclingZoneAllocator<*mut EffectGraphReducerNodeState>,
        >(this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionNodeState_2 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionNodeState_2) {
        SplitBufferConstructTransactionNodeState_2::destroy::<
            SplitBufferPointerLayoutPtrRecyclingZoneAllocator<*mut GraphReducerNodeState>,
        >(this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionNodeAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionNodeAllocator) {
        SplitBufferConstructTransactionNodeAllocator::destroy::<__split_buffer_pointer_layout<*mut *mut Node>>(this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionNodeRecyclingZoneAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionNodeRecyclingZoneAllocator) {
        SplitBufferConstructTransactionNodeRecyclingZoneAllocator::destroy::<
            SplitBufferPointerLayoutPtrRecyclingZoneAllocator<*mut *mut Node>,
        >(this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionNodeState_3 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionNodeState_3) {
        SplitBufferConstructTransactionNodeState_3::destroy::<
            SplitBufferPointerLayoutPtrRecyclingZoneAllocator<*mut RepresentationSelectorNodeState>,
        >(this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionRpoNumber {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionRpoNumber) {
        SplitBufferConstructTransactionRpoNumber::destroy::<
            SplitBufferPointerLayoutPtrRecyclingZoneAllocator<*mut RpoNumber>,
        >(this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionOpIndexPtr {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionOpIndexPtr) {
        SplitBufferConstructTransactionOpIndexPtr::destroy::<
            SplitBufferPointerLayoutPtrRecyclingZoneAllocator<*mut OpIndex>,
        >(this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionSnapshotData_2 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionSnapshotData_2) {
        SplitBufferConstructTransactionSnapshotData_2::destroy::<
            SplitBufferPointerLayoutPtrRecyclingZoneAllocator<*mut SnapshotTableSnapshotData<bool>>,
        >(this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionSnapshotData_3 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionSnapshotData_3) {
        SplitBufferConstructTransactionSnapshotData_3::destroy::<
            SplitBufferPointerLayoutPtrRecyclingZoneAllocator<*mut SnapshotTableSnapshotData<*const ValueNode>>,
        >(this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionSnapshotData_6 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionSnapshotData_6) {
        SplitBufferConstructTransactionSnapshotData_6::destroy::<
            SplitBufferPointerLayoutPtrRecyclingZoneAllocator<*mut SnapshotTableSnapshotData<MapMaskAndOr>>,
        >(this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionSnapshotData_7 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionSnapshotData_7) {
        SplitBufferConstructTransactionSnapshotData_7::destroy::<
            SplitBufferPointerLayoutPtrRecyclingZoneAllocator<*mut SnapshotTableSnapshotData<OpIndex, KeyData>>,
        >(this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionSnapshotData_8 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionSnapshotData_8) {
        SplitBufferConstructTransactionSnapshotData_8::destroy::<
            SplitBufferPointerLayoutPtrRecyclingZoneAllocator<*mut SnapshotTableSnapshotData<OpIndex, VariableData>>,
        >(this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionSnapshotData_9 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionSnapshotData_9) {
        SplitBufferConstructTransactionSnapshotData_9::destroy::<
            SplitBufferPointerLayoutPtrRecyclingZoneAllocator<
                *mut SnapshotTableSnapshotData<OpIndex, wasm_load_elimination_reducer::KeyData>,
            >,
        >(this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionSnapshotData_10 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionSnapshotData_10) {
        SplitBufferConstructTransactionSnapshotData_10::destroy::<
            SplitBufferPointerLayoutPtrRecyclingZoneAllocator<
                *mut SnapshotTableSnapshotData<StoreObservability, MaybeRedundantStoresKeyData>,
            >,
        >(this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionSnapshotData_11 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionSnapshotData_11) {
        SplitBufferConstructTransactionSnapshotData_11::destroy::<
            SplitBufferPointerLayoutPtrRecyclingZoneAllocator<*mut SnapshotTableSnapshotData<Type>>,
        >(this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionSnapshotData_12 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionSnapshotData_12) {
        SplitBufferConstructTransactionSnapshotData_12::destroy::<
            SplitBufferPointerLayoutPtrRecyclingZoneAllocator<*mut SnapshotTableSnapshotData<*mut ValueNode>>,
        >(this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionSnapshotData_13 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionSnapshotData_13) {
        SplitBufferConstructTransactionSnapshotData_13::destroy::<
            SplitBufferPointerLayoutPtrRecyclingZoneAllocator<
                *mut SnapshotTableSnapshotData<*mut ValueNode, ObjectField>,
            >,
        >(this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionSnapshotData_14 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionSnapshotData_14) {
        SplitBufferConstructTransactionSnapshotData_14::destroy::<
            SplitBufferPointerLayoutPtrRecyclingZoneAllocator<*mut SnapshotTableSnapshotData<ValueType>>,
        >(this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionBoolSnapshotTableEntry_2 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionBoolSnapshotTableEntry_2) {
        SplitBufferConstructTransactionBoolSnapshotTableEntry_2::destroy::<
            SplitBufferPointerLayoutPtrRecyclingZoneAllocator<*mut SnapshotTableEntryNoKeyData<bool>>,
        >(this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionValueNode {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionValueNode) {
        SplitBufferConstructTransactionValueNode::destroy::<
            SplitBufferPointerLayoutPtrRecyclingZoneAllocator<*mut SnapshotTableEntryNoKeyData<*const ValueNode>>,
        >(this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionMapMaskAndOr {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionMapMaskAndOr) {
        SplitBufferConstructTransactionMapMaskAndOr::destroy::<
            SplitBufferPointerLayoutPtrRecyclingZoneAllocator<*mut SnapshotTableEntryNoKeyData<MapMaskAndOr>>,
        >(this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionOpIndexSnapshotTableEntry {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionOpIndexSnapshotTableEntry) {
        SplitBufferConstructTransactionOpIndexSnapshotTableEntry::destroy::<
            SplitBufferPointerLayoutPtrRecyclingZoneAllocator<*mut SnapshotTableEntry<OpIndex, KeyData>>,
        >(this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionOpIndexSnapshotTableEntry_2 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionOpIndexSnapshotTableEntry_2) {
        SplitBufferConstructTransactionOpIndexSnapshotTableEntry_2::destroy::<
            SplitBufferPointerLayoutPtrRecyclingZoneAllocator<*mut SnapshotTableEntry<OpIndex, VariableData>>,
        >(this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionOpIndexSnapshotTableEntry_3 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionOpIndexSnapshotTableEntry_3) {
        SplitBufferConstructTransactionOpIndexSnapshotTableEntry_3::destroy::<
            SplitBufferPointerLayoutPtrRecyclingZoneAllocator<
                *mut SnapshotTableEntry<OpIndex, wasm_load_elimination_reducer::KeyData>,
            >,
        >(this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionStoreObservability {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionStoreObservability) {
        SplitBufferConstructTransactionStoreObservability::destroy::<
            SplitBufferPointerLayoutPtrRecyclingZoneAllocator<
                *mut SnapshotTableEntry<StoreObservability, MaybeRedundantStoresKeyData>,
            >,
        >(this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionTypeSnapshotTableEntry {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionTypeSnapshotTableEntry) {
        SplitBufferConstructTransactionTypeSnapshotTableEntry::destroy::<
            SplitBufferPointerLayoutPtrRecyclingZoneAllocator<*mut SnapshotTableEntryNoKeyData<Type>>,
        >(this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionValueNode_2 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionValueNode_2) {
        SplitBufferConstructTransactionValueNode_2::destroy::<
            SplitBufferPointerLayoutPtrRecyclingZoneAllocator<*mut SnapshotTableEntryNoKeyData<*mut ValueNode>>,
        >(this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionValueNode_3 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionValueNode_3) {
        SplitBufferConstructTransactionValueNode_3::destroy::<
            SplitBufferPointerLayoutPtrRecyclingZoneAllocator<*mut SnapshotTableEntry<*mut ValueNode, ObjectField>>,
        >(this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionValueTypeSnapshotTableEntry {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionValueTypeSnapshotTableEntry) {
        SplitBufferConstructTransactionValueTypeSnapshotTableEntry::destroy::<
            SplitBufferPointerLayoutPtrRecyclingZoneAllocator<*mut SnapshotTableEntryNoKeyData<ValueType>>,
        >(this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionRegisterInfo {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionRegisterInfo) {
        SplitBufferConstructTransactionRegisterInfo::destroy::<
            SplitBufferPointerLayoutPtrRecyclingZoneAllocator<*mut *mut RegisterInfo>,
        >(this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionLoopEffects {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionLoopEffects) {
        SplitBufferConstructTransactionLoopEffects::destroy::<
            SplitBufferPointerLayoutPtrRecyclingZoneAllocator<*mut *mut LoopEffects>,
        >(this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionHandlerTableEntry {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionHandlerTableEntry) {
        SplitBufferConstructTransactionHandlerTableEntry::destroy::<
            SplitBufferPointerLayoutPtrRecyclingZoneAllocator<*mut HandlerTableEntry>,
        >(this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionNameMap {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionNameMap) {
        SplitBufferConstructTransactionNameMap::destroy::<__split_buffer_size_layout<__split_buffer<NameMap>, NameMap>>(
            this,
        )
    }
}

impl rt::Destroy for SplitBufferConstructTransactionCanonicalTypeIndex {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionCanonicalTypeIndex) {
        SplitBufferConstructTransactionCanonicalTypeIndex::destroy::<
            __split_buffer_size_layout<__split_buffer<CanonicalTypeIndex>, CanonicalTypeIndex>,
        >(this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionCachedDebuggingCode {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionCachedDebuggingCode) {
        SplitBufferConstructTransactionCachedDebuggingCode::destroy::<
            __split_buffer_size_layout<__split_buffer<CachedDebuggingCode>, CachedDebuggingCode>,
        >(this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionEntryValue {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionEntryValue) {
        SplitBufferConstructTransactionEntryValue::destroy::<
            __split_buffer_size_layout<__split_buffer<EntryValue>, EntryValue>,
        >(this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionDeserializationUnitAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionDeserializationUnitAllocator) {
        SplitBufferConstructTransactionDeserializationUnitAllocator::destroy::<
            __split_buffer_size_layout<__split_buffer<DeserializationUnit>, DeserializationUnit>,
        >(this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionRefTypeKind {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionRefTypeKind) {
        SplitBufferConstructTransactionRefTypeKind::destroy::<
            __split_buffer_size_layout<__split_buffer<RefTypeKind>, RefTypeKind>,
        >(this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionTypeDefinition {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionTypeDefinition) {
        SplitBufferConstructTransactionTypeDefinition::destroy::<
            __split_buffer_size_layout<__split_buffer<TypeDefinition>, TypeDefinition>,
        >(this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionUnpublishedWasmCode {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionUnpublishedWasmCode) {
        SplitBufferConstructTransactionUnpublishedWasmCode::destroy::<
            __split_buffer_size_layout<__split_buffer<UnpublishedWasmCode>, UnpublishedWasmCode>,
        >(this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionValueTypeAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionValueTypeAllocator) {
        SplitBufferConstructTransactionValueTypeAllocator::destroy::<
            __split_buffer_size_layout<__split_buffer<ValueType>, ValueType>,
        >(this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionWasmCode {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionWasmCode) {
        SplitBufferConstructTransactionWasmCode::destroy::<
            __split_buffer_size_layout<__split_buffer<*mut WasmCode>, *mut WasmCode>,
        >(this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionWasmCompilationUnit {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionWasmCompilationUnit) {
        SplitBufferConstructTransactionWasmCompilationUnit::destroy::<
            __split_buffer_size_layout<__split_buffer<WasmCompilationUnit>, WasmCompilationUnit>,
        >(this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionWasmFunction {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionWasmFunction) {
        SplitBufferConstructTransactionWasmFunction::destroy::<
            __split_buffer_size_layout<__split_buffer<WasmFunction>, WasmFunction>,
        >(this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionWasmMemory {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionWasmMemory) {
        SplitBufferConstructTransactionWasmMemory::destroy::<
            __split_buffer_size_layout<__split_buffer<WasmMemory>, WasmMemory>,
        >(this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionWireBytesRef {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionWireBytesRef) {
        SplitBufferConstructTransactionWireBytesRef::destroy::<
            __split_buffer_size_layout<__split_buffer<WireBytesRef>, WireBytesRef>,
        >(this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionState {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionState) {
        SplitBufferConstructTransactionState::destroy::<__split_buffer_pointer_layout<*mut State>>(this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionDisassemblyChunk {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionDisassemblyChunk) {
        SplitBufferConstructTransactionDisassemblyChunk::destroy::<
            __split_buffer_size_layout<__split_buffer<DisassemblyChunk>, DisassemblyChunk>,
        >(this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionCachedScript {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionCachedScript) {
        SplitBufferConstructTransactionCachedScript::destroy::<__split_buffer_pointer_layout<*mut CachedScript>>(this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionVoid {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionVoid) {
        SplitBufferConstructTransactionVoid::destroy::<
            __split_buffer_size_layout<__split_buffer<*mut rt::c_void>, *mut rt::c_void>,
        >(this)
    }
}

impl __split_buffer<Locale> {
    #[inline]
    pub unsafe fn clear_locale(this: *mut Self) {
        Self::__destruct_at_end_locale(
            this,
            __split_buffer_size_layout::<__split_buffer<Locale>, Locale>::begin(
                this as *mut __split_buffer_size_layout<__split_buffer<Locale>, Locale>,
            ),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_locale(this: *mut Self, __new_last: *mut Locale) {
        Self::__destruct_at_end_with_false_type_locale(this, __new_last, rt::zeroed!(false_type));
    }

    #[inline]
    pub unsafe fn __destruct_at_end_with_false_type_locale(this: *mut Self, __new_last: *mut Locale, p2: false_type) {
        let mut end = __split_buffer_size_layout::<__split_buffer<Locale>, Locale>::end(
            this as *mut __split_buffer_size_layout<__split_buffer<Locale>, Locale>,
        );
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits::<allocator<Locale>>::destroy_locale(
                *__split_buffer_size_layout::<__split_buffer<Locale>, Locale>::__get_allocator(
                    this as *mut __split_buffer_size_layout<__split_buffer<Locale>, Locale>,
                ),
                end,
            );
        }
        __split_buffer_size_layout::<__split_buffer<Locale>, Locale>::__set_sentinel(
            this as *mut __split_buffer_size_layout<__split_buffer<Locale>, Locale>,
            end,
        );
    }

    #[inline]
    pub unsafe fn destroy_locale(this: *mut Self) {
        Self::clear_locale(this);
        if !__split_buffer_size_layout::<__split_buffer<Locale>, Locale>::__front_cap(
            this as *mut __split_buffer_size_layout<__split_buffer<Locale>, Locale>,
        )
        .is_null()
        {
            allocator_traits::<allocator<Locale>>::deallocate::<Locale>(
                __split_buffer_size_layout::<__split_buffer<Locale>, Locale>::__get_allocator(
                    this as *mut __split_buffer_size_layout<__split_buffer<Locale>, Locale>,
                ),
                __split_buffer_size_layout::<__split_buffer<Locale>, Locale>::__front_cap(
                    this as *mut __split_buffer_size_layout<__split_buffer<Locale>, Locale>,
                ),
                __split_buffer_size_layout::<__split_buffer<Locale>, Locale>::capacity(
                    this as *const __split_buffer_size_layout<__split_buffer<Locale>, Locale>,
                ),
            );
        }
    }
}

impl __split_buffer<UnicodeString> {
    #[inline]
    pub unsafe fn clear_unicode_string(this: *mut Self) {
        Self::__destruct_at_end_unicode_string(
            this,
            __split_buffer_size_layout::<__split_buffer<UnicodeString>, UnicodeString>::begin(
                this as *mut __split_buffer_size_layout<__split_buffer<UnicodeString>, UnicodeString>,
            ),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_unicode_string(this: *mut Self, __new_last: *mut UnicodeString) {
        Self::__destruct_at_end_with_false_type_unicode_string(this, __new_last, rt::zeroed!(false_type));
    }

    #[inline]
    pub unsafe fn __destruct_at_end_with_false_type_unicode_string(
        this: *mut Self,
        __new_last: *mut UnicodeString,
        p2: false_type,
    ) {
        let mut end = __split_buffer_size_layout::<__split_buffer<UnicodeString>, UnicodeString>::end(
            this as *mut __split_buffer_size_layout<__split_buffer<UnicodeString>, UnicodeString>,
        );
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits::<allocator<UnicodeString>>::destroy_unicode_string(
                *__split_buffer_size_layout::<__split_buffer<UnicodeString>, UnicodeString>::__get_allocator(
                    this as *mut __split_buffer_size_layout<__split_buffer<UnicodeString>, UnicodeString>,
                ),
                end,
            );
        }
        __split_buffer_size_layout::<__split_buffer<UnicodeString>, UnicodeString>::__set_sentinel(
            this as *mut __split_buffer_size_layout<__split_buffer<UnicodeString>, UnicodeString>,
            end,
        );
    }

    #[inline]
    pub unsafe fn destroy_unicode_string(this: *mut Self) {
        Self::clear_unicode_string(this);
        if !__split_buffer_size_layout::<__split_buffer<UnicodeString>, UnicodeString>::__front_cap(
            this as *mut __split_buffer_size_layout<__split_buffer<UnicodeString>, UnicodeString>,
        )
        .is_null()
        {
            allocator_traits::<allocator<UnicodeString>>::deallocate::<UnicodeString>(
                __split_buffer_size_layout::<__split_buffer<UnicodeString>, UnicodeString>::__get_allocator(
                    this as *mut __split_buffer_size_layout<__split_buffer<UnicodeString>, UnicodeString>,
                ),
                __split_buffer_size_layout::<__split_buffer<UnicodeString>, UnicodeString>::__front_cap(
                    this as *mut __split_buffer_size_layout<__split_buffer<UnicodeString>, UnicodeString>,
                ),
                __split_buffer_size_layout::<__split_buffer<UnicodeString>, UnicodeString>::capacity(
                    this as *const __split_buffer_size_layout<__split_buffer<UnicodeString>, UnicodeString>,
                ),
            );
        }
    }
}

impl __split_buffer<UnorderedMapMap> {
    #[inline]
    pub unsafe fn clear_heap_object(this: *mut Self) {
        Self::__destruct_at_end_heap_object(
            this,
            __split_buffer_size_layout::<__split_buffer<UnorderedMapMap>, UnorderedMapMap>::begin(
                this as *mut __split_buffer_size_layout<__split_buffer<UnorderedMapMap>, UnorderedMapMap>,
            ),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_heap_object(this: *mut Self, __new_last: *mut UnorderedMapMap) {
        Self::__destruct_at_end_with_false_type_heap_object(this, __new_last, rt::zeroed!(false_type));
    }

    #[inline]
    pub unsafe fn __destruct_at_end_with_false_type_heap_object(
        this: *mut Self,
        __new_last: *mut UnorderedMapMap,
        p2: false_type,
    ) {
        let mut end = __split_buffer_size_layout::<__split_buffer<UnorderedMapMap>, UnorderedMapMap>::end(
            this as *mut __split_buffer_size_layout<__split_buffer<UnorderedMapMap>, UnorderedMapMap>,
        );
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits::<allocator<UnorderedMapMap>>::destroy_heap_object(
                *__split_buffer_size_layout::<__split_buffer<UnorderedMapMap>, UnorderedMapMap>::__get_allocator(
                    this as *mut __split_buffer_size_layout<__split_buffer<UnorderedMapMap>, UnorderedMapMap>,
                ),
                end,
            );
        }
        __split_buffer_size_layout::<__split_buffer<UnorderedMapMap>, UnorderedMapMap>::__set_sentinel(
            this as *mut __split_buffer_size_layout<__split_buffer<UnorderedMapMap>, UnorderedMapMap>,
            end,
        );
    }

    #[inline]
    pub unsafe fn destroy_heap_object(this: *mut Self) {
        Self::clear_heap_object(this);
        if !__split_buffer_size_layout::<__split_buffer<UnorderedMapMap>, UnorderedMapMap>::__front_cap(
            this as *mut __split_buffer_size_layout<__split_buffer<UnorderedMapMap>, UnorderedMapMap>,
        )
        .is_null()
        {
            allocator_traits::<allocator<UnorderedMapMap>>::deallocate::<UnorderedMapMap>(
                __split_buffer_size_layout::<__split_buffer<UnorderedMapMap>, UnorderedMapMap>::__get_allocator(
                    this as *mut __split_buffer_size_layout<__split_buffer<UnorderedMapMap>, UnorderedMapMap>,
                ),
                __split_buffer_size_layout::<__split_buffer<UnorderedMapMap>, UnorderedMapMap>::__front_cap(
                    this as *mut __split_buffer_size_layout<__split_buffer<UnorderedMapMap>, UnorderedMapMap>,
                ),
                __split_buffer_size_layout::<__split_buffer<UnorderedMapMap>, UnorderedMapMap>::capacity(
                    this as *const __split_buffer_size_layout<__split_buffer<UnorderedMapMap>, UnorderedMapMap>,
                ),
            );
        }
    }
}

impl __split_buffer<vector<Part, allocator<Part>>> {
    #[inline]
    pub unsafe fn clear_part(this: *mut Self) {
        Self::__destruct_at_end_part(this, SplitBufferSizeLayoutPart::begin(this as *mut SplitBufferSizeLayoutPart));
    }

    #[inline]
    pub unsafe fn __destruct_at_end_part(this: *mut Self, __new_last: *mut vector<Part, allocator<Part>>) {
        Self::__destruct_at_end_with_false_type_part(this, __new_last, rt::zeroed!(false_type));
    }

    #[inline]
    pub unsafe fn __destruct_at_end_with_false_type_part(
        this: *mut Self,
        __new_last: *mut vector<Part, allocator<Part>>,
        p2: false_type,
    ) {
        let mut end = SplitBufferSizeLayoutPart::end(this as *mut SplitBufferSizeLayoutPart);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            AllocatorTraitsPart::destroy_vector(
                *SplitBufferSizeLayoutPart::__get_allocator(this as *mut SplitBufferSizeLayoutPart),
                end,
            );
        }
        SplitBufferSizeLayoutPart::__set_sentinel(this as *mut SplitBufferSizeLayoutPart, end);
    }

    #[inline]
    pub unsafe fn destroy_part(this: *mut Self) {
        Self::clear_part(this);
        if !SplitBufferSizeLayoutPart::__front_cap(this as *mut SplitBufferSizeLayoutPart).is_null() {
            AllocatorTraitsPart::deallocate::<vector<Part, allocator<Part>>>(
                SplitBufferSizeLayoutPart::__get_allocator(this as *mut SplitBufferSizeLayoutPart),
                SplitBufferSizeLayoutPart::__front_cap(this as *mut SplitBufferSizeLayoutPart),
                SplitBufferSizeLayoutPart::capacity(this as *const SplitBufferSizeLayoutPart),
            );
        }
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
        __split_buffer::<FastIterateArrayEntry>::destroy(this)
    }
}

impl rt::Destroy for __split_buffer<MakeReschedulableLoopHeader> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<MakeReschedulableLoopHeader>) {
        __split_buffer::<MakeReschedulableLoopHeader>::destroy(this)
    }
}

impl rt::Destroy for SplitBufferAllocator<*mut FormatterState> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferAllocator<*mut FormatterState>) {
        SplitBufferAllocator::<*mut FormatterState>::destroy(this)
    }
}

impl rt::Destroy for __split_buffer<StackTraceDebugDetails> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<StackTraceDebugDetails>) {
        __split_buffer::<StackTraceDebugDetails>::destroy_2::<()>(this)
    }
}

impl rt::Destroy for __split_buffer<*mut i8> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<*mut i8>) { __split_buffer::<*mut i8>::destroy(this) }
}

impl rt::Destroy for __split_buffer<i8> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<i8>) { __split_buffer::<i8>::destroy(this) }
}

impl rt::Destroy for __split_buffer<u16> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<u16>) { __split_buffer::<u16>::destroy(this) }
}

impl rt::Destroy for __split_buffer<*const i8> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<*const i8>) { __split_buffer::<*const i8>::destroy(this) }
}

impl rt::Destroy for __split_buffer<*const HeapObjectHeader> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<*const HeapObjectHeader>) {
        __split_buffer::<*const HeapObjectHeader>::destroy(this)
    }
}

impl rt::Destroy for __split_buffer<*const CpuProfileNode> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<*const CpuProfileNode>) {
        __split_buffer::<*const CpuProfileNode>::destroy(this)
    }
}

impl rt::Destroy for __split_buffer<*const TemplateHashMapEntryMap> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<*const TemplateHashMapEntryMap>) {
        __split_buffer::<*const TemplateHashMapEntryMap>::destroy(this)
    }
}

impl rt::Destroy for __split_buffer<*const ProfileNode> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<*const ProfileNode>) {
        __split_buffer::<*const ProfileNode>::destroy(this)
    }
}

impl rt::Destroy for __split_buffer<*const NodeBase> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<*const NodeBase>) { __split_buffer::<*const NodeBase>::destroy(this) }
}

impl rt::Destroy for __split_buffer<*const VirtualObject> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<*const VirtualObject>) {
        __split_buffer::<*const VirtualObject>::destroy(this)
    }
}

impl rt::Destroy for __split_buffer<ObjectStatsEntry> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<ObjectStatsEntry>) { __split_buffer::<ObjectStatsEntry>::destroy(this) }
}

impl rt::Destroy for __split_buffer<PageStatistics> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<PageStatistics>) {
        __split_buffer::<PageStatistics>::destroy_2::<()>(this)
    }
}

impl rt::Destroy for __split_buffer<SpaceStatistics> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<SpaceStatistics>) {
        __split_buffer::<SpaceStatistics>::destroy_2::<()>(this)
    }
}

impl rt::Destroy for __split_buffer<SweptPageState> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<SweptPageState>) {
        __split_buffer::<SweptPageState>::destroy_2::<()>(this)
    }
}

impl rt::Destroy for __split_buffer<*mut BasePage> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<*mut BasePage>) { __split_buffer::<*mut BasePage>::destroy(this) }
}

impl rt::Destroy for __split_buffer<BasicPersistent<MicrotaskQueue, WeakPersistentPolicy>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<BasicPersistent<MicrotaskQueue, WeakPersistentPolicy>>) {
        __split_buffer::<BasicPersistent<MicrotaskQueue, WeakPersistentPolicy>>::destroy_2::<()>(this)
    }
}

impl rt::Destroy for __split_buffer<FreeListBlock> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<FreeListBlock>) { __split_buffer::<FreeListBlock>::destroy(this) }
}

impl rt::Destroy for __split_buffer<*mut HeapBase> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<*mut HeapBase>) { __split_buffer::<*mut HeapBase>::destroy(this) }
}

impl rt::Destroy for __split_buffer<*mut MoveListener> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<*mut MoveListener>) {
        __split_buffer::<*mut MoveListener>::destroy(this)
    }
}

impl rt::Destroy for __split_buffer<*mut NormalPage> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<*mut NormalPage>) { __split_buffer::<*mut NormalPage>::destroy(this) }
}

impl rt::Destroy for __split_buffer<*mut NormalPageSpace> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<*mut NormalPageSpace>) {
        __split_buffer::<*mut NormalPageSpace>::destroy(this)
    }
}

impl rt::Destroy for __split_buffer<*mut PageMemoryRegion> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<*mut PageMemoryRegion>) {
        __split_buffer::<*mut PageMemoryRegion>::destroy(this)
    }
}

impl rt::Destroy for __split_buffer<PreFinalizer> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<PreFinalizer>) { __split_buffer::<PreFinalizer>::destroy(this) }
}

impl rt::Destroy for __split_buffer<*mut StatsCollectorAllocationObserver> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<*mut StatsCollectorAllocationObserver>) {
        __split_buffer::<*mut StatsCollectorAllocationObserver>::destroy(this)
    }
}

impl rt::Destroy for __split_buffer<*mut SweepingOnMutatorThreadObserver> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<*mut SweepingOnMutatorThreadObserver>) {
        __split_buffer::<*mut SweepingOnMutatorThreadObserver>::destroy(this)
    }
}

impl rt::Destroy for __split_buffer<f64> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<f64>) { __split_buffer::<f64>::destroy(this) }
}

impl rt::Destroy for __split_buffer<f32> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<f32>) { __split_buffer::<f32>::destroy(this) }
}

impl rt::Destroy for __split_buffer<WorklistLocal<TaggedHeapObject, 64>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<WorklistLocal<TaggedHeapObject, 64>>) {
        __split_buffer::<WorklistLocal<TaggedHeapObject, 64>>::destroy_2::<()>(this)
    }
}

impl rt::Destroy for __split_buffer<Locale> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<Locale>) { __split_buffer::<Locale>::destroy_locale(this) }
}

impl rt::Destroy for __split_buffer<UnicodeString> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<UnicodeString>) {
        __split_buffer::<UnicodeString>::destroy_unicode_string(this)
    }
}

impl rt::Destroy for SplitBufferAllocator<*mut i32> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferAllocator<*mut i32>) { SplitBufferAllocator::<*mut i32>::destroy(this) }
}

impl rt::Destroy for __split_buffer<i32> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<i32>) { __split_buffer::<i32>::destroy(this) }
}

impl rt::Destroy for __split_buffer<isize> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<isize>) { __split_buffer::<isize>::destroy(this) }
}

impl rt::Destroy for __split_buffer<u8> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<u8>) { __split_buffer::<u8>::destroy(this) }
}

impl rt::Destroy for SplitBufferAllocator<*mut __state> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferAllocator<*mut __state>) {
        SplitBufferAllocator::<*mut __state>::destroy(this)
    }
}

impl rt::Destroy for __split_buffer<__state> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<__state>) { __split_buffer::<__state>::destroy_2::<()>(this) }
}

impl rt::Destroy for __split_buffer<csub_match> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<csub_match>) { __split_buffer::<csub_match>::destroy(this) }
}

impl rt::Destroy for __split_buffer<pair<i8, i8>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<pair<i8, i8>>) { __split_buffer::<pair<i8, i8>>::destroy(this) }
}

impl rt::Destroy for __split_buffer<pair<*const i8, i32>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<pair<*const i8, i32>>) {
        __split_buffer::<pair<*const i8, i32>>::destroy(this)
    }
}

impl rt::Destroy for __split_buffer<pair<*const rt::c_void, *const rt::c_void>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<pair<*const rt::c_void, *const rt::c_void>>) {
        __split_buffer::<pair<*const rt::c_void, *const rt::c_void>>::destroy(this)
    }
}

impl rt::Destroy for __split_buffer<pair<i32, i32>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<pair<i32, i32>>) { __split_buffer::<pair<i32, i32>>::destroy(this) }
}

impl rt::Destroy for __split_buffer<pair<i32, usize>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<pair<i32, usize>>) { __split_buffer::<pair<i32, usize>>::destroy(this) }
}

impl rt::Destroy for __split_buffer<pair<i32, *mut Label>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<pair<i32, *mut Label>>) {
        __split_buffer::<pair<i32, *mut Label>>::destroy(this)
    }
}

impl rt::Destroy for __split_buffer<pair<i32, *mut ValueNode>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<pair<i32, *mut ValueNode>>) {
        __split_buffer::<pair<i32, *mut ValueNode>>::destroy(this)
    }
}

impl rt::Destroy for __split_buffer<pair<i32, String16>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<pair<i32, String16>>) {
        __split_buffer::<pair<i32, String16>>::destroy_2::<()>(this)
    }
}

impl rt::Destroy for SplitBufferAllocator<*mut pair<i32, V8StackTraceId>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferAllocator<*mut pair<i32, V8StackTraceId>>) {
        SplitBufferAllocator::<*mut pair<i32, V8StackTraceId>>::destroy(this)
    }
}

impl rt::Destroy for __split_buffer<PairTaskRunner> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<PairTaskRunner>) { __split_buffer::<PairTaskRunner>::destroy_5(this) }
}

impl rt::Destroy for __split_buffer<pair<shared_ptr<NativeModule>, bool>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<pair<shared_ptr<NativeModule>, bool>>) {
        __split_buffer::<pair<shared_ptr<NativeModule>, bool>>::destroy_6(this)
    }
}

impl rt::Destroy for __split_buffer<PairU8SpanU8> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<PairU8SpanU8>) { __split_buffer::<PairU8SpanU8>::destroy(this) }
}

impl rt::Destroy for __split_buffer<PairU8SpanDomainDispatcher> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<PairU8SpanDomainDispatcher>) {
        __split_buffer::<PairU8SpanDomainDispatcher>::destroy_2::<()>(this)
    }
}

impl rt::Destroy for __split_buffer<pair<string, f64>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<pair<string, f64>>) {
        __split_buffer::<pair<string, f64>>::destroy_6(this)
    }
}

impl rt::Destroy for __split_buffer<pair<u32, u8>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<pair<u32, u8>>) { __split_buffer::<pair<u32, u8>>::destroy(this) }
}

impl rt::Destroy for __split_buffer<pair<u32, u32>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<pair<u32, u32>>) { __split_buffer::<pair<u32, u32>>::destroy(this) }
}

impl rt::Destroy for __split_buffer<pair<u32, CallTargetVector>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<pair<u32, CallTargetVector>>) {
        __split_buffer::<pair<u32, CallTargetVector>>::destroy_2::<()>(this)
    }
}

impl rt::Destroy for __split_buffer<pair<u32, UnresolvedForwardRef<isolate::Isolate>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<pair<u32, UnresolvedForwardRef<isolate::Isolate>>>) {
        __split_buffer::<pair<u32, UnresolvedForwardRef<isolate::Isolate>>>::destroy(this)
    }
}

impl rt::Destroy for __split_buffer<pair<u32, UnresolvedForwardRef<LocalIsolate>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<pair<u32, UnresolvedForwardRef<LocalIsolate>>>) {
        __split_buffer::<pair<u32, UnresolvedForwardRef<LocalIsolate>>>::destroy(this)
    }
}

impl rt::Destroy for __split_buffer<pair<u32, WellKnownImport>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<pair<u32, WellKnownImport>>) {
        __split_buffer::<pair<u32, WellKnownImport>>::destroy(this)
    }
}

impl rt::Destroy for __split_buffer<PairFn> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<PairFn>) { __split_buffer::<PairFn>::destroy(this) }
}

impl rt::Destroy for __split_buffer<pair<usize, *const i8>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<pair<usize, *const i8>>) {
        __split_buffer::<pair<usize, *const i8>>::destroy(this)
    }
}

impl rt::Destroy for __split_buffer<pair<usize, u32>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<pair<usize, u32>>) { __split_buffer::<pair<usize, u32>>::destroy(this) }
}

impl rt::Destroy for SplitBufferAllocator<*mut pair<usize, usize>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferAllocator<*mut pair<usize, usize>>) {
        SplitBufferAllocator::<*mut pair<usize, usize>>::destroy(this)
    }
}

impl rt::Destroy for __split_buffer<pair<usize, usize>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<pair<usize, usize>>) {
        __split_buffer::<pair<usize, usize>>::destroy(this)
    }
}

impl rt::Destroy for __split_buffer<pair<usize, *mut normal_page::NormalPage>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<pair<usize, *mut normal_page::NormalPage>>) {
        __split_buffer::<pair<usize, *mut normal_page::NormalPage>>::destroy(this)
    }
}

impl rt::Destroy for __split_buffer<pair<Global<Context>, *const i8>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<pair<Global<Context>, *const i8>>) {
        __split_buffer::<pair<Global<Context>, *const i8>>::destroy_6(this)
    }
}

impl rt::Destroy for __split_buffer<pair<JSDispatchHandle, u16>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<pair<JSDispatchHandle, u16>>) {
        __split_buffer::<pair<JSDispatchHandle, u16>>::destroy(this)
    }
}

impl rt::Destroy for __split_buffer<pair<*mut GlobalHandlesNode, PendingPhantomCallback>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<pair<*mut GlobalHandlesNode, PendingPhantomCallback>>) {
        __split_buffer::<pair<*mut GlobalHandlesNode, PendingPhantomCallback>>::destroy(this)
    }
}

impl rt::Destroy for SplitBufferAccessorPair {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferAccessorPair) { SplitBufferAccessorPair::destroy(this) }
}

impl rt::Destroy for SplitBufferObject {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferObject) { SplitBufferObject::destroy(this) }
}

impl rt::Destroy for SplitBufferSharedFunctionInfo {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferSharedFunctionInfo) { SplitBufferSharedFunctionInfo::destroy(this) }
}

impl rt::Destroy for SplitBufferStringHandle {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferStringHandle) { SplitBufferStringHandle::destroy(this) }
}

impl rt::Destroy for __split_buffer<pair<*mut Literal, *mut Accessors<ClassLiteralProperty>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<pair<*mut Literal, *mut Accessors<ClassLiteralProperty>>>) {
        __split_buffer::<pair<*mut Literal, *mut Accessors<ClassLiteralProperty>>>::destroy(this)
    }
}

impl rt::Destroy for __split_buffer<pair<*mut Literal, *mut Accessors<ObjectLiteralProperty>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<pair<*mut Literal, *mut Accessors<ObjectLiteralProperty>>>) {
        __split_buffer::<pair<*mut Literal, *mut Accessors<ObjectLiteralProperty>>>::destroy(this)
    }
}

impl rt::Destroy for __split_buffer<pair<ParallelWorkItem, *mut MutablePage>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<pair<ParallelWorkItem, *mut MutablePage>>) {
        __split_buffer::<pair<ParallelWorkItem, *mut MutablePage>>::destroy(this)
    }
}

impl rt::Destroy for SplitBufferAllocator<*mut pair<Tagged<String>, i32>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferAllocator<*mut pair<Tagged<String>, i32>>) {
        SplitBufferAllocator::<*mut pair<Tagged<String>, i32>>::destroy(this)
    }
}

impl rt::Destroy for __split_buffer<pair<*mut Variable, *mut Variable>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<pair<*mut Variable, *mut Variable>>) {
        __split_buffer::<pair<*mut Variable, *mut Variable>>::destroy(this)
    }
}

impl rt::Destroy for __split_buffer<pair<*mut VariableProxy, i32>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<pair<*mut VariableProxy, i32>>) {
        __split_buffer::<pair<*mut VariableProxy, i32>>::destroy(this)
    }
}

impl rt::Destroy for SplitBufferAllocator<*mut PairDefaultForegroundTaskRunnerNestability> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferAllocator<*mut PairDefaultForegroundTaskRunnerNestability>) {
        SplitBufferAllocator::<*mut PairDefaultForegroundTaskRunnerNestability>::destroy(this)
    }
}

impl rt::Destroy for __split_buffer<PairString16> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<PairString16>) { __split_buffer::<PairString16>::destroy_5(this) }
}

impl rt::Destroy for SplitBufferFn {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferFn) { SplitBufferFn::destroy(this) }
}

#[cfg(not(feature = "libv8.so"))]
impl rt::Destroy
    for SplitBufferAllocator<*mut pair<Option<unsafe fn(*mut Isolate, *mut rt::c_void)>, *mut rt::c_void>>
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut SplitBufferAllocator<*mut pair<Option<unsafe fn(*mut Isolate, *mut rt::c_void)>, *mut rt::c_void>>,
    ) {
        SplitBufferAllocator::<*mut pair<Option<unsafe fn(*mut Isolate, *mut rt::c_void)>, *mut rt::c_void>>::destroy(
            this,
        )
    }
}

#[cfg(not(feature = "libv8.so"))]
impl rt::Destroy for __split_buffer<pair<Option<unsafe fn(*mut Isolate, *mut rt::c_void)>, *mut rt::c_void>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut __split_buffer<pair<Option<unsafe fn(*mut Isolate, *mut rt::c_void)>, *mut rt::c_void>>,
    ) {
        __split_buffer::<pair<Option<unsafe fn(*mut Isolate, *mut rt::c_void)>, *mut rt::c_void>>::destroy(this)
    }
}

impl rt::Destroy for __split_buffer<shared_ptr<BackingStore>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<shared_ptr<BackingStore>>) {
        __split_buffer::<shared_ptr<BackingStore>>::destroy_2::<()>(this)
    }
}

impl rt::Destroy for __split_buffer<shared_ptr<Global<Value>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<shared_ptr<Global<Value>>>) {
        __split_buffer::<shared_ptr<Global<Value>>>::destroy_2::<()>(this)
    }
}

impl rt::Destroy for __split_buffer<shared_ptr<backing_store::BackingStore>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<shared_ptr<backing_store::BackingStore>>) {
        __split_buffer::<shared_ptr<backing_store::BackingStore>>::destroy_2::<()>(this)
    }
}

impl rt::Destroy for __split_buffer<shared_ptr<NativeModule>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<shared_ptr<NativeModule>>) {
        __split_buffer::<shared_ptr<NativeModule>>::destroy_2::<()>(this)
    }
}

impl rt::Destroy for __split_buffer<shared_ptr<SectionBuffer>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<shared_ptr<SectionBuffer>>) {
        __split_buffer::<shared_ptr<SectionBuffer>>::destroy_2::<()>(this)
    }
}

impl rt::Destroy for __split_buffer<shared_ptr<AsyncStackTrace>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<shared_ptr<AsyncStackTrace>>) {
        __split_buffer::<shared_ptr<AsyncStackTrace>>::destroy_2::<()>(this)
    }
}

impl rt::Destroy for __split_buffer<shared_ptr<V8DebuggerScript>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<shared_ptr<V8DebuggerScript>>) {
        __split_buffer::<shared_ptr<V8DebuggerScript>>::destroy_2::<()>(this)
    }
}

impl rt::Destroy for __split_buffer<span<i8, *const i8>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<span<i8, *const i8>>) {
        __split_buffer::<span<i8, *const i8>>::destroy(this)
    }
}

impl rt::Destroy for __split_buffer<ssub_match> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<ssub_match>) { __split_buffer::<ssub_match>::destroy(this) }
}

impl rt::Destroy for __split_buffer<string_view> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<string_view>) { __split_buffer::<string_view>::destroy(this) }
}

impl rt::Destroy for __split_buffer<tuple<u32, u32, u32>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<tuple<u32, u32, u32>>) {
        __split_buffer::<tuple<u32, u32, u32>>::destroy(this)
    }
}

impl rt::Destroy for __split_buffer<tuple_2<*mut Flag, *mut Flag>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<tuple_2<*mut Flag, *mut Flag>>) {
        __split_buffer::<tuple_2<*mut Flag, *mut Flag>>::destroy(this)
    }
}

impl rt::Destroy for __split_buffer<tuple<TaggedHeapObject, SlotType, usize>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<tuple<TaggedHeapObject, SlotType, usize>>) {
        __split_buffer::<tuple<TaggedHeapObject, SlotType, usize>>::destroy(this)
    }
}

impl rt::Destroy for __split_buffer<UniquePtrArray_2<[i8; 0], *mut i8>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<UniquePtrArray_2<[i8; 0], *mut i8>>) {
        __split_buffer::<UniquePtrArray_2<[i8; 0], *mut i8>>::destroy_2::<()>(this)
    }
}

impl rt::Destroy for __split_buffer<unique_ptr<BaseSpace, default_delete<BaseSpace>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<unique_ptr<BaseSpace, default_delete<BaseSpace>>>) {
        __split_buffer::<unique_ptr<BaseSpace, default_delete<BaseSpace>>>::destroy_2::<()>(this)
    }
}

impl rt::Destroy for __split_buffer<UniquePtrPersistentNode> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<UniquePtrPersistentNode>) {
        __split_buffer::<UniquePtrPersistentNode>::destroy_7(this)
    }
}

#[cfg(not(feature = "libv8.so"))]
impl rt::Destroy for __split_buffer<unique_ptr<EmbedderGraphNode, default_delete<EmbedderGraphNode>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<unique_ptr<EmbedderGraphNode, default_delete<EmbedderGraphNode>>>) {
        __split_buffer::<unique_ptr<EmbedderGraphNode, default_delete<EmbedderGraphNode>>>::destroy_2::<()>(this)
    }
}

impl rt::Destroy for SplitBufferAllocator<*mut unique_ptr<IdleTask, default_delete<IdleTask>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferAllocator<*mut unique_ptr<IdleTask, default_delete<IdleTask>>>) {
        SplitBufferAllocator::<*mut unique_ptr<IdleTask, default_delete<IdleTask>>>::destroy(this)
    }
}

impl rt::Destroy for SplitBufferAllocator<*mut unique_ptr<Task, default_delete<Task>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferAllocator<*mut unique_ptr<Task, default_delete<Task>>>) {
        SplitBufferAllocator::<*mut unique_ptr<Task, default_delete<Task>>>::destroy(this)
    }
}

#[cfg(not(feature = "libv8.so"))]
impl rt::Destroy for __split_buffer<unique_ptr<Task, default_delete<Task>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<unique_ptr<Task, default_delete<Task>>>) {
        __split_buffer::<unique_ptr<Task, default_delete<Task>>>::destroy_2::<()>(this)
    }
}

impl rt::Destroy for __split_buffer<unique_ptr<ParallelItem, default_delete<ParallelItem>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<unique_ptr<ParallelItem, default_delete<ParallelItem>>>) {
        __split_buffer::<unique_ptr<ParallelItem, default_delete<ParallelItem>>>::destroy_5(this)
    }
}

impl rt::Destroy for __split_buffer<unique_ptr<TaskState, default_delete<TaskState>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<unique_ptr<TaskState, default_delete<TaskState>>>) {
        __split_buffer::<unique_ptr<TaskState, default_delete<TaskState>>>::destroy_5(this)
    }
}

impl rt::Destroy for __split_buffer<unique_ptr<CpuProfile, default_delete<CpuProfile>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<unique_ptr<CpuProfile, default_delete<CpuProfile>>>) {
        __split_buffer::<unique_ptr<CpuProfile, default_delete<CpuProfile>>>::destroy_5(this)
    }
}

impl rt::Destroy for __split_buffer<unique_ptr<Evacuator, default_delete<Evacuator>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<unique_ptr<Evacuator, default_delete<Evacuator>>>) {
        __split_buffer::<unique_ptr<Evacuator, default_delete<Evacuator>>>::destroy_8(this)
    }
}

impl rt::Destroy for __split_buffer<unique_ptr<HeapSnapshot, default_delete<HeapSnapshot>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<unique_ptr<HeapSnapshot, default_delete<HeapSnapshot>>>) {
        __split_buffer::<unique_ptr<HeapSnapshot, default_delete<HeapSnapshot>>>::destroy_5(this)
    }
}

impl rt::Destroy for __split_buffer<unique_ptr<Scavenger, default_delete<Scavenger>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<unique_ptr<Scavenger, default_delete<Scavenger>>>) {
        __split_buffer::<unique_ptr<Scavenger, default_delete<Scavenger>>>::destroy_5(this)
    }
}

impl rt::Destroy for __split_buffer<unique_ptr<BlockVector, default_delete<BlockVector>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<unique_ptr<BlockVector, default_delete<BlockVector>>>) {
        __split_buffer::<unique_ptr<BlockVector, default_delete<BlockVector>>>::destroy_5(this)
    }
}

impl rt::Destroy
    for SplitBufferAllocator<*mut unique_ptr<TurbofanCompilationJob, default_delete<TurbofanCompilationJob>>>
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut SplitBufferAllocator<
            *mut unique_ptr<TurbofanCompilationJob, default_delete<TurbofanCompilationJob>>,
        >,
    ) {
        SplitBufferAllocator::<*mut unique_ptr<TurbofanCompilationJob, default_delete<TurbofanCompilationJob>>>::destroy(
            this,
        )
    }
}

impl rt::Destroy for __split_buffer<unique_ptr<TurbofanCompilationJob, default_delete<TurbofanCompilationJob>>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut __split_buffer<unique_ptr<TurbofanCompilationJob, default_delete<TurbofanCompilationJob>>>,
    ) {
        __split_buffer::<unique_ptr<TurbofanCompilationJob, default_delete<TurbofanCompilationJob>>>::destroy_2::<()>(
            this,
        )
    }
}

impl rt::Destroy for __split_buffer<unique_ptr<UpdatingItem, default_delete<UpdatingItem>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<unique_ptr<UpdatingItem, default_delete<UpdatingItem>>>) {
        __split_buffer::<unique_ptr<UpdatingItem, default_delete<UpdatingItem>>>::destroy_2::<()>(this)
    }
}

impl rt::Destroy for SplitBufferAllocator<*mut unique_ptr<DelayedEventBase, default_delete<DelayedEventBase>>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut SplitBufferAllocator<*mut unique_ptr<DelayedEventBase, default_delete<DelayedEventBase>>>,
    ) {
        SplitBufferAllocator::<*mut unique_ptr<DelayedEventBase, default_delete<DelayedEventBase>>>::destroy(this)
    }
}

impl rt::Destroy for __split_buffer<unique_ptr<QueueImpl, default_delete<QueueImpl>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<unique_ptr<QueueImpl, default_delete<QueueImpl>>>) {
        __split_buffer::<unique_ptr<QueueImpl, default_delete<QueueImpl>>>::destroy_5(this)
    }
}

impl rt::Destroy for __split_buffer<unique_ptr<AsyncCompileJob, default_delete<AsyncCompileJob>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<unique_ptr<AsyncCompileJob, default_delete<AsyncCompileJob>>>) {
        __split_buffer::<unique_ptr<AsyncCompileJob, default_delete<AsyncCompileJob>>>::destroy_5(this)
    }
}

impl rt::Destroy for __split_buffer<unique_ptr<CompilationEventCallback, default_delete<CompilationEventCallback>>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut __split_buffer<unique_ptr<CompilationEventCallback, default_delete<CompilationEventCallback>>>,
    ) {
        __split_buffer::<unique_ptr<CompilationEventCallback, default_delete<CompilationEventCallback>>>::destroy_2::<()>(
            this,
        )
    }
}

impl rt::Destroy for __split_buffer<unique_ptr<StackMemory, default_delete<StackMemory>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<unique_ptr<StackMemory, default_delete<StackMemory>>>) {
        __split_buffer::<unique_ptr<StackMemory, default_delete<StackMemory>>>::destroy_8(this)
    }
}

impl rt::Destroy for __split_buffer<unique_ptr<WasmCode, default_delete<WasmCode>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<unique_ptr<WasmCode, default_delete<WasmCode>>>) {
        __split_buffer::<unique_ptr<WasmCode, default_delete<WasmCode>>>::destroy_5(this)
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
        >::destroy_2::<()>(this)
    }
}

impl rt::Destroy for __split_buffer<unique_ptr<TraceBufferChunk, default_delete<TraceBufferChunk>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<unique_ptr<TraceBufferChunk, default_delete<TraceBufferChunk>>>) {
        __split_buffer::<unique_ptr<TraceBufferChunk, default_delete<TraceBufferChunk>>>::destroy_5(this)
    }
}

impl rt::Destroy for SplitBufferAllocator<*mut unique_ptr<V8ConsoleMessage, default_delete<V8ConsoleMessage>>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut SplitBufferAllocator<*mut unique_ptr<V8ConsoleMessage, default_delete<V8ConsoleMessage>>>,
    ) {
        SplitBufferAllocator::<*mut unique_ptr<V8ConsoleMessage, default_delete<V8ConsoleMessage>>>::destroy(this)
    }
}

impl rt::Destroy for __split_buffer<unique_ptr<V8DebuggerScript, default_delete<V8DebuggerScript>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<unique_ptr<V8DebuggerScript, default_delete<V8DebuggerScript>>>) {
        __split_buffer::<unique_ptr<V8DebuggerScript, default_delete<V8DebuggerScript>>>::destroy_5(this)
    }
}

#[cfg(not(feature = "libv8.so"))]
impl rt::Destroy
    for __split_buffer<unique_ptr<V8InspectorSessionInspectable, default_delete<V8InspectorSessionInspectable>>>
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut __split_buffer<
            unique_ptr<V8InspectorSessionInspectable, default_delete<V8InspectorSessionInspectable>>,
        >,
    ) {
        __split_buffer::<unique_ptr<V8InspectorSessionInspectable, default_delete<V8InspectorSessionInspectable>>>::destroy_2::<()>(this)
    }
}

#[cfg(not(feature = "libv8.so"))]
impl rt::Destroy for __split_buffer<unique_ptr<SearchMatch, default_delete<SearchMatch>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<unique_ptr<SearchMatch, default_delete<SearchMatch>>>) {
        __split_buffer::<unique_ptr<SearchMatch, default_delete<SearchMatch>>>::destroy_2::<()>(this)
    }
}

impl rt::Destroy for __split_buffer<unique_ptr<BreakLocation, default_delete<BreakLocation>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<unique_ptr<BreakLocation, default_delete<BreakLocation>>>) {
        __split_buffer::<unique_ptr<BreakLocation, default_delete<BreakLocation>>>::destroy_2::<()>(this)
    }
}

impl rt::Destroy for __split_buffer<unique_ptr<CallFrame, default_delete<CallFrame>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<unique_ptr<CallFrame, default_delete<CallFrame>>>) {
        __split_buffer::<unique_ptr<CallFrame, default_delete<CallFrame>>>::destroy_2::<()>(this)
    }
}

impl rt::Destroy for __split_buffer<unique_ptr<DebugSymbols, default_delete<DebugSymbols>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<unique_ptr<DebugSymbols, default_delete<DebugSymbols>>>) {
        __split_buffer::<unique_ptr<DebugSymbols, default_delete<DebugSymbols>>>::destroy_2::<()>(this)
    }
}

impl rt::Destroy for __split_buffer<unique_ptr<Location, default_delete<Location>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<unique_ptr<Location, default_delete<Location>>>) {
        __split_buffer::<unique_ptr<Location, default_delete<Location>>>::destroy_2::<()>(this)
    }
}

impl rt::Destroy for __split_buffer<unique_ptr<LocationRange, default_delete<LocationRange>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<unique_ptr<LocationRange, default_delete<LocationRange>>>) {
        __split_buffer::<unique_ptr<LocationRange, default_delete<LocationRange>>>::destroy_2::<()>(this)
    }
}

impl rt::Destroy for __split_buffer<unique_ptr<ResolvedBreakpoint, default_delete<ResolvedBreakpoint>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<unique_ptr<ResolvedBreakpoint, default_delete<ResolvedBreakpoint>>>) {
        __split_buffer::<unique_ptr<ResolvedBreakpoint, default_delete<ResolvedBreakpoint>>>::destroy_2::<()>(this)
    }
}

impl rt::Destroy for __split_buffer<unique_ptr<Scope, default_delete<Scope>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<unique_ptr<Scope, default_delete<Scope>>>) {
        __split_buffer::<unique_ptr<Scope, default_delete<Scope>>>::destroy_2::<()>(this)
    }
}

impl rt::Destroy for __split_buffer<unique_ptr<ScriptPosition, default_delete<ScriptPosition>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<unique_ptr<ScriptPosition, default_delete<ScriptPosition>>>) {
        __split_buffer::<unique_ptr<ScriptPosition, default_delete<ScriptPosition>>>::destroy_2::<()>(this)
    }
}

impl rt::Destroy for __split_buffer<unique_ptr<Debugger::SearchMatch, default_delete<Debugger::SearchMatch>>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut __split_buffer<unique_ptr<Debugger::SearchMatch, default_delete<Debugger::SearchMatch>>>,
    ) {
        __split_buffer::<unique_ptr<Debugger::SearchMatch, default_delete<Debugger::SearchMatch>>>::destroy_2::<()>(
            this,
        )
    }
}

impl rt::Destroy for __split_buffer<unique_ptr<CollectGarbageCallback, default_delete<CollectGarbageCallback>>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut __split_buffer<unique_ptr<CollectGarbageCallback, default_delete<CollectGarbageCallback>>>,
    ) {
        __split_buffer::<unique_ptr<CollectGarbageCallback, default_delete<CollectGarbageCallback>>>::destroy_2::<()>(
            this,
        )
    }
}

impl rt::Destroy for __split_buffer<unique_ptr<SamplingHeapProfileNode, default_delete<SamplingHeapProfileNode>>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut __split_buffer<unique_ptr<SamplingHeapProfileNode, default_delete<SamplingHeapProfileNode>>>,
    ) {
        __split_buffer::<unique_ptr<SamplingHeapProfileNode, default_delete<SamplingHeapProfileNode>>>::destroy_2::<()>(
            this,
        )
    }
}

impl rt::Destroy for __split_buffer<unique_ptr<SamplingHeapProfileSample, default_delete<SamplingHeapProfileSample>>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut __split_buffer<unique_ptr<SamplingHeapProfileSample, default_delete<SamplingHeapProfileSample>>>,
    ) {
        __split_buffer::<unique_ptr<SamplingHeapProfileSample, default_delete<SamplingHeapProfileSample>>>::destroy_2::<()>(
            this,
        )
    }
}

impl rt::Destroy for __split_buffer<unique_ptr<CoverageRange, default_delete<CoverageRange>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<unique_ptr<CoverageRange, default_delete<CoverageRange>>>) {
        __split_buffer::<unique_ptr<CoverageRange, default_delete<CoverageRange>>>::destroy_2::<()>(this)
    }
}

impl rt::Destroy for __split_buffer<unique_ptr<FunctionCoverage, default_delete<FunctionCoverage>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<unique_ptr<FunctionCoverage, default_delete<FunctionCoverage>>>) {
        __split_buffer::<unique_ptr<FunctionCoverage, default_delete<FunctionCoverage>>>::destroy_2::<()>(this)
    }
}

impl rt::Destroy for __split_buffer<unique_ptr<PositionTickInfo, default_delete<PositionTickInfo>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<unique_ptr<PositionTickInfo, default_delete<PositionTickInfo>>>) {
        __split_buffer::<unique_ptr<PositionTickInfo, default_delete<PositionTickInfo>>>::destroy_2::<()>(this)
    }
}

impl rt::Destroy for __split_buffer<unique_ptr<Profiler::ProfileNode, default_delete<Profiler::ProfileNode>>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut __split_buffer<unique_ptr<Profiler::ProfileNode, default_delete<Profiler::ProfileNode>>>,
    ) {
        __split_buffer::<unique_ptr<Profiler::ProfileNode, default_delete<Profiler::ProfileNode>>>::destroy_2::<()>(
            this,
        )
    }
}

impl rt::Destroy for __split_buffer<unique_ptr<ScriptCoverage, default_delete<ScriptCoverage>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<unique_ptr<ScriptCoverage, default_delete<ScriptCoverage>>>) {
        __split_buffer::<unique_ptr<ScriptCoverage, default_delete<ScriptCoverage>>>::destroy_2::<()>(this)
    }
}

impl rt::Destroy for __split_buffer<unique_ptr<CallArgument, default_delete<CallArgument>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<unique_ptr<CallArgument, default_delete<CallArgument>>>) {
        __split_buffer::<unique_ptr<CallArgument, default_delete<CallArgument>>>::destroy_2::<()>(this)
    }
}

impl rt::Destroy for __split_buffer<unique_ptr<Runtime::CallFrame, default_delete<Runtime::CallFrame>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<unique_ptr<Runtime::CallFrame, default_delete<Runtime::CallFrame>>>) {
        __split_buffer::<unique_ptr<Runtime::CallFrame, default_delete<Runtime::CallFrame>>>::destroy_2::<()>(this)
    }
}

impl rt::Destroy for __split_buffer<unique_ptr<EntryPreview, default_delete<EntryPreview>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<unique_ptr<EntryPreview, default_delete<EntryPreview>>>) {
        __split_buffer::<unique_ptr<EntryPreview, default_delete<EntryPreview>>>::destroy_2::<()>(this)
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
        >(this)
    }
}

impl rt::Destroy for __split_buffer<unique_ptr<PrivatePropertyDescriptor, default_delete<PrivatePropertyDescriptor>>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut __split_buffer<unique_ptr<PrivatePropertyDescriptor, default_delete<PrivatePropertyDescriptor>>>,
    ) {
        __split_buffer::<unique_ptr<PrivatePropertyDescriptor, default_delete<PrivatePropertyDescriptor>>>::destroy_2::<()>(
            this,
        )
    }
}

impl rt::Destroy for __split_buffer<unique_ptr<PropertyDescriptor, default_delete<PropertyDescriptor>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<unique_ptr<PropertyDescriptor, default_delete<PropertyDescriptor>>>) {
        __split_buffer::<unique_ptr<PropertyDescriptor, default_delete<PropertyDescriptor>>>::destroy_2::<()>(this)
    }
}

impl rt::Destroy for __split_buffer<unique_ptr<PropertyPreview, default_delete<PropertyPreview>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<unique_ptr<PropertyPreview, default_delete<PropertyPreview>>>) {
        __split_buffer::<unique_ptr<PropertyPreview, default_delete<PropertyPreview>>>::destroy_2::<()>(this)
    }
}

impl rt::Destroy for __split_buffer<unique_ptr<RemoteObject, default_delete<RemoteObject>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<unique_ptr<RemoteObject, default_delete<RemoteObject>>>) {
        __split_buffer::<unique_ptr<RemoteObject, default_delete<RemoteObject>>>::destroy_2::<()>(this)
    }
}

#[cfg(not(feature = "libv8.so"))]
impl rt::Destroy for __split_buffer<unique_ptr<Domain, default_delete<Domain>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<unique_ptr<Domain, default_delete<Domain>>>) {
        __split_buffer::<unique_ptr<Domain, default_delete<Domain>>>::destroy_2::<()>(this)
    }
}

impl rt::Destroy for __split_buffer<unique_ptr<Schema::Domain, default_delete<Schema::Domain>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<unique_ptr<Schema::Domain, default_delete<Schema::Domain>>>) {
        __split_buffer::<unique_ptr<Schema::Domain, default_delete<Schema::Domain>>>::destroy_2::<()>(this)
    }
}

impl rt::Destroy for __split_buffer<unique_ptr<Protocol::Value, default_delete<Protocol::Value>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<unique_ptr<Protocol::Value, default_delete<Protocol::Value>>>) {
        __split_buffer::<unique_ptr<Protocol::Value, default_delete<Protocol::Value>>>::destroy_2::<()>(this)
    }
}

impl rt::Destroy for __split_buffer<UnorderedMapMap> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<UnorderedMapMap>) {
        __split_buffer::<UnorderedMapMap>::destroy_heap_object(this)
    }
}

impl rt::Destroy for __split_buffer<VariantStatsCounterUpdate> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<VariantStatsCounterUpdate>) {
        __split_buffer::<VariantStatsCounterUpdate>::destroy(this)
    }
}

impl rt::Destroy for __split_buffer<vector<u8, allocator<u8>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<vector<u8, allocator<u8>>>) {
        __split_buffer::<vector<u8, allocator<u8>>>::destroy_2::<()>(this)
    }
}

impl rt::Destroy for __split_buffer<vector<Part, allocator<Part>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<vector<Part, allocator<Part>>>) {
        __split_buffer::<vector<Part, allocator<Part>>>::destroy_part(this)
    }
}

impl rt::Destroy for SplitBufferAllocator<*mut vector<DeserializationUnit, allocator<DeserializationUnit>>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut SplitBufferAllocator<*mut vector<DeserializationUnit, allocator<DeserializationUnit>>>,
    ) {
        SplitBufferAllocator::<*mut vector<DeserializationUnit, allocator<DeserializationUnit>>>::destroy(this)
    }
}

impl rt::Destroy for __split_buffer<vector<ValueType, allocator<ValueType>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<vector<ValueType, allocator<ValueType>>>) {
        __split_buffer::<vector<ValueType, allocator<ValueType>>>::destroy_2::<()>(this)
    }
}

impl rt::Destroy for __split_buffer<weak_ptr<NativeModule>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<weak_ptr<NativeModule>>) {
        __split_buffer::<weak_ptr<NativeModule>>::destroy_2::<()>(this)
    }
}

impl rt::Destroy for __split_buffer<u32> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<u32>) { __split_buffer::<u32>::destroy(this) }
}

impl rt::Destroy for __split_buffer<*mut usize> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<*mut usize>) { __split_buffer::<*mut usize>::destroy(this) }
}

impl rt::Destroy for __split_buffer_2<usize, StrongRootAllocatorUsize> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_2<usize, StrongRootAllocatorUsize>) {
        __split_buffer_2::<usize, StrongRootAllocatorUsize>::destroy(this)
    }
}

impl rt::Destroy for __split_buffer<AllocationProfileAllocation> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<AllocationProfileAllocation>) {
        __split_buffer::<AllocationProfileAllocation>::destroy(this)
    }
}

impl rt::Destroy for SplitBufferAllocator<*mut AllocationProfileNode> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferAllocator<*mut AllocationProfileNode>) {
        SplitBufferAllocator::<*mut AllocationProfileNode>::destroy(this)
    }
}

impl rt::Destroy for __split_buffer<*mut AllocationProfileNode> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<*mut AllocationProfileNode>) {
        __split_buffer::<*mut AllocationProfileNode>::destroy(this)
    }
}

impl rt::Destroy for __split_buffer<AllocationProfileSample> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<AllocationProfileSample>) {
        __split_buffer::<AllocationProfileSample>::destroy(this)
    }
}

impl rt::Destroy for __split_buffer<CompiledWasmModule> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<CompiledWasmModule>) {
        __split_buffer::<CompiledWasmModule>::destroy_2::<()>(this)
    }
}

impl rt::Destroy for __split_buffer<CpuProfileDeoptFrame> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<CpuProfileDeoptFrame>) {
        __split_buffer::<CpuProfileDeoptFrame>::destroy(this)
    }
}

impl rt::Destroy for __split_buffer<CpuProfileDeoptInfo> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<CpuProfileDeoptInfo>) {
        __split_buffer::<CpuProfileDeoptInfo>::destroy_2::<()>(this)
    }
}

impl rt::Destroy for __split_buffer<Global<ArrayBuffer>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<Global<ArrayBuffer>>) {
        __split_buffer::<Global<ArrayBuffer>>::destroy_2::<()>(this)
    }
}

impl rt::Destroy for __split_buffer<Global<Object>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<Global<Object>>) {
        __split_buffer::<Global<Object>>::destroy_2::<()>(this)
    }
}

impl rt::Destroy for __split_buffer<Global<v8_primitive::String>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<Global<v8_primitive::String>>) {
        __split_buffer::<Global<v8_primitive::String>>::destroy_2::<()>(this)
    }
}

impl rt::Destroy for __split_buffer<Global<Script>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<Global<Script>>) {
        __split_buffer::<Global<Script>>::destroy_2::<()>(this)
    }
}

impl rt::Destroy for __split_buffer<HeapStatsUpdate> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<HeapStatsUpdate>) { __split_buffer::<HeapStatsUpdate>::destroy(this) }
}

impl rt::Destroy for __split_buffer<line_info_t> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<line_info_t>) { __split_buffer::<line_info_t>::destroy(this) }
}

impl rt::Destroy for __split_buffer<Local<Value>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<Local<Value>>) { __split_buffer::<Local<Value>>::destroy(this) }
}

impl rt::Destroy for __split_buffer<MemoryRange> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<MemoryRange>) { __split_buffer::<MemoryRange>::destroy(this) }
}

impl rt::Destroy for __split_buffer<FlexibleExternalSourceStreamChunk> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<FlexibleExternalSourceStreamChunk>) {
        __split_buffer::<FlexibleExternalSourceStreamChunk>::destroy(this)
    }
}

impl rt::Destroy for __split_buffer<StartupData> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<StartupData>) { __split_buffer::<StartupData>::destroy(this) }
}

impl rt::Destroy for __split_buffer<AddressRegion> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<AddressRegion>) { __split_buffer::<AddressRegion>::destroy(this) }
}

impl rt::Destroy for __split_buffer<DiscriminatedUnionExternalReferenceKind> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<DiscriminatedUnionExternalReferenceKind>) {
        __split_buffer::<DiscriminatedUnionExternalReferenceKind>::destroy(this)
    }
}

impl rt::Destroy for __split_buffer<JSDispatchHandle> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<JSDispatchHandle>) { __split_buffer::<JSDispatchHandle>::destroy(this) }
}

impl rt::Destroy for __split_buffer<UniqueArray<i8>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<UniqueArray<i8>>) {
        __split_buffer::<UniqueArray<i8>>::destroy_2::<()>(this)
    }
}

impl rt::Destroy for __split_buffer<ConstVector<i8>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<ConstVector<i8>>) { __split_buffer::<ConstVector<i8>>::destroy(this) }
}

impl rt::Destroy for __split_buffer<interface_types::BreakLocation> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<interface_types::BreakLocation>) {
        __split_buffer::<interface_types::BreakLocation>::destroy(this)
    }
}

impl rt::Destroy for __split_buffer<WasmScriptDebugSymbols> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<WasmScriptDebugSymbols>) {
        __split_buffer::<WasmScriptDebugSymbols>::destroy(this)
    }
}

impl rt::Destroy for __split_buffer<*mut ParallelItem> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<*mut ParallelItem>) {
        __split_buffer::<*mut ParallelItem>::destroy(this)
    }
}

impl rt::Destroy for __split_buffer<Part> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<Part>) { __split_buffer::<Part>::destroy_2::<()>(this) }
}

impl rt::Destroy for __split_buffer<PatternData> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<PatternData>) { __split_buffer::<PatternData>::destroy_2::<()>(this) }
}

impl rt::Destroy for __split_buffer<PatternItem> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<PatternItem>) { __split_buffer::<PatternItem>::destroy_2::<()>(this) }
}

impl rt::Destroy for __split_buffer<SharedFunctionInfoAndCount> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<SharedFunctionInfoAndCount>) {
        __split_buffer::<SharedFunctionInfoAndCount>::destroy(this)
    }
}

impl rt::Destroy for __split_buffer<AllocationObserverCounter> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<AllocationObserverCounter>) {
        __split_buffer::<AllocationObserverCounter>::destroy(this)
    }
}

impl rt::Destroy for __split_buffer<*mut AllocationTraceNode> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<*mut AllocationTraceNode>) {
        __split_buffer::<*mut AllocationTraceNode>::destroy(this)
    }
}

impl rt::Destroy for __split_buffer<*mut AllocationTrackerFunctionInfo> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<*mut AllocationTrackerFunctionInfo>) {
        __split_buffer::<*mut AllocationTrackerFunctionInfo>::destroy(this)
    }
}

impl rt::Destroy for __split_buffer<NewCompiledDataForCachedSfi> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<NewCompiledDataForCachedSfi>) {
        __split_buffer::<NewCompiledDataForCachedSfi>::destroy(this)
    }
}

impl rt::Destroy for __split_buffer<debug::BreakLocation> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<debug::BreakLocation>) {
        __split_buffer::<debug::BreakLocation>::destroy(this)
    }
}

impl rt::Destroy for __split_buffer<BuiltinDensitySlot> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<BuiltinDensitySlot>) {
        __split_buffer::<BuiltinDensitySlot>::destroy(this)
    }
}

impl rt::Destroy for __split_buffer<ChunkedStreamChunk<u8>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<ChunkedStreamChunk<u8>>) {
        __split_buffer::<ChunkedStreamChunk<u8>>::destroy_2::<()>(this)
    }
}

impl rt::Destroy for __split_buffer<ChunkedStreamChunk<u16>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<ChunkedStreamChunk<u16>>) {
        __split_buffer::<ChunkedStreamChunk<u16>>::destroy_2::<()>(this)
    }
}

impl rt::Destroy for __split_buffer<*mut Cluster> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<*mut Cluster>) { __split_buffer::<*mut Cluster>::destroy(this) }
}

impl rt::Destroy for __split_buffer<CodeCommentEntry> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<CodeCommentEntry>) {
        __split_buffer::<CodeCommentEntry>::destroy_2::<()>(this)
    }
}

impl rt::Destroy for __split_buffer<*mut CodeEntry> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<*mut CodeEntry>) { __split_buffer::<*mut CodeEntry>::destroy(this) }
}

impl rt::Destroy for __split_buffer<CodeEntryAndPosition> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<CodeEntryAndPosition>) {
        __split_buffer::<CodeEntryAndPosition>::destroy(this)
    }
}

impl rt::Destroy for __split_buffer<ContextWorklistPair> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<ContextWorklistPair>) {
        __split_buffer::<ContextWorklistPair>::destroy_2::<()>(this)
    }
}

impl rt::Destroy for __split_buffer<CoverageBlock> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<CoverageBlock>) { __split_buffer::<CoverageBlock>::destroy(this) }
}

impl rt::Destroy for __split_buffer<CoverageFunction> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<CoverageFunction>) {
        __split_buffer::<CoverageFunction>::destroy_2::<()>(this)
    }
}

impl rt::Destroy for __split_buffer<CoverageScript> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<CoverageScript>) {
        __split_buffer::<CoverageScript>::destroy_2::<()>(this)
    }
}

impl rt::Destroy for SplitBufferAllocator<*mut CpuProfileSampleInfo> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferAllocator<*mut CpuProfileSampleInfo>) {
        SplitBufferAllocator::<*mut CpuProfileSampleInfo>::destroy(this)
    }
}

impl rt::Destroy for __split_buffer<ContextChainElement> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<ContextChainElement>) {
        __split_buffer::<ContextChainElement>::destroy_2::<()>(this)
    }
}

impl rt::Destroy for __split_buffer<DeferredFinalizationJobData> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<DeferredFinalizationJobData>) {
        __split_buffer::<DeferredFinalizationJobData>::destroy_2::<()>(this)
    }
}

impl rt::Destroy for __split_buffer<ValueToMaterialize> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<ValueToMaterialize>) {
        __split_buffer::<ValueToMaterialize>::destroy(this)
    }
}

impl rt::Destroy for __split_buffer<UnresolvedForwardRef<isolate::Isolate>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<UnresolvedForwardRef<isolate::Isolate>>) {
        __split_buffer::<UnresolvedForwardRef<isolate::Isolate>>::destroy(this)
    }
}

impl rt::Destroy for __split_buffer<UnresolvedForwardRef<LocalIsolate>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<UnresolvedForwardRef<LocalIsolate>>) {
        __split_buffer::<UnresolvedForwardRef<LocalIsolate>>::destroy(this)
    }
}

impl rt::Destroy for __split_buffer<DirectHandleUnchecked<AccessorInfo>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<DirectHandleUnchecked<AccessorInfo>>) {
        __split_buffer::<DirectHandleUnchecked<AccessorInfo>>::destroy(this)
    }
}

impl rt::Destroy for __split_buffer<DirectHandleUnchecked<AccessorPair>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<DirectHandleUnchecked<AccessorPair>>) {
        __split_buffer::<DirectHandleUnchecked<AccessorPair>>::destroy(this)
    }
}

impl rt::Destroy for __split_buffer<DirectHandleUnchecked<BigInt>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<DirectHandleUnchecked<BigInt>>) {
        __split_buffer::<DirectHandleUnchecked<BigInt>>::destroy(this)
    }
}

impl rt::Destroy for __split_buffer<DirectHandleUnchecked<ExposedTrustedObject>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<DirectHandleUnchecked<ExposedTrustedObject>>) {
        __split_buffer::<DirectHandleUnchecked<ExposedTrustedObject>>::destroy(this)
    }
}

impl rt::Destroy for __split_buffer<DirectHandleUnchecked<FeedbackCell>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<DirectHandleUnchecked<FeedbackCell>>) {
        __split_buffer::<DirectHandleUnchecked<FeedbackCell>>::destroy(this)
    }
}

impl rt::Destroy for __split_buffer<DirectHandleUnchecked<FeedbackVector>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<DirectHandleUnchecked<FeedbackVector>>) {
        __split_buffer::<DirectHandleUnchecked<FeedbackVector>>::destroy(this)
    }
}

impl rt::Destroy for __split_buffer<DirectHandleUnchecked<FunctionTemplateInfo>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<DirectHandleUnchecked<FunctionTemplateInfo>>) {
        __split_buffer::<DirectHandleUnchecked<FunctionTemplateInfo>>::destroy(this)
    }
}

impl rt::Destroy for __split_buffer<DirectHandleUnchecked<HeapObject>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<DirectHandleUnchecked<HeapObject>>) {
        __split_buffer::<DirectHandleUnchecked<HeapObject>>::destroy(this)
    }
}

impl rt::Destroy for __split_buffer<DirectHandleUnchecked<InstructionStream>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<DirectHandleUnchecked<InstructionStream>>) {
        __split_buffer::<DirectHandleUnchecked<InstructionStream>>::destroy(this)
    }
}

impl rt::Destroy for __split_buffer<DirectHandleUnchecked<InterceptorInfo>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<DirectHandleUnchecked<InterceptorInfo>>) {
        __split_buffer::<DirectHandleUnchecked<InterceptorInfo>>::destroy(this)
    }
}

impl rt::Destroy for __split_buffer<DirectHandleUnchecked<InternalizedString>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<DirectHandleUnchecked<InternalizedString>>) {
        __split_buffer::<DirectHandleUnchecked<InternalizedString>>::destroy(this)
    }
}

impl rt::Destroy for __split_buffer<DirectHandleUnchecked<JSMessageObject>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<DirectHandleUnchecked<JSMessageObject>>) {
        __split_buffer::<DirectHandleUnchecked<JSMessageObject>>::destroy(this)
    }
}

impl rt::Destroy for __split_buffer<DirectHandleUnchecked<JSPromise>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<DirectHandleUnchecked<JSPromise>>) {
        __split_buffer::<DirectHandleUnchecked<JSPromise>>::destroy(this)
    }
}

impl rt::Destroy for __split_buffer<DirectHandleUnchecked<JSReceiver>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<DirectHandleUnchecked<JSReceiver>>) {
        __split_buffer::<DirectHandleUnchecked<JSReceiver>>::destroy(this)
    }
}

impl rt::Destroy for __split_buffer<DirectHandleUnchecked<Map>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<DirectHandleUnchecked<Map>>) {
        __split_buffer::<DirectHandleUnchecked<Map>>::destroy(this)
    }
}

impl rt::Destroy for __split_buffer<DirectHandleUnchecked<objects::Object>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<DirectHandleUnchecked<objects::Object>>) {
        __split_buffer::<DirectHandleUnchecked<objects::Object>>::destroy(this)
    }
}

impl rt::Destroy for __split_buffer<DirectHandleUnchecked<script::Script>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<DirectHandleUnchecked<script::Script>>) {
        __split_buffer::<DirectHandleUnchecked<script::Script>>::destroy(this)
    }
}

impl rt::Destroy for __split_buffer<DirectHandleUnchecked<SourceTextModule>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<DirectHandleUnchecked<SourceTextModule>>) {
        __split_buffer::<DirectHandleUnchecked<SourceTextModule>>::destroy(this)
    }
}

impl rt::Destroy for __split_buffer<DirectHandleUnchecked<String>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<DirectHandleUnchecked<String>>) {
        __split_buffer::<DirectHandleUnchecked<String>>::destroy(this)
    }
}

impl rt::Destroy for __split_buffer<DirectHandleUnchecked<WasmModuleObject>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<DirectHandleUnchecked<WasmModuleObject>>) {
        __split_buffer::<DirectHandleUnchecked<WasmModuleObject>>::destroy(this)
    }
}

impl rt::Destroy for __split_buffer<DirectHandleUnchecked<WasmTagObject>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<DirectHandleUnchecked<WasmTagObject>>) {
        __split_buffer::<DirectHandleUnchecked<WasmTagObject>>::destroy(this)
    }
}

impl rt::Destroy for __split_buffer<ElementsKind> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<ElementsKind>) { __split_buffer::<ElementsKind>::destroy(this) }
}

impl rt::Destroy for __split_buffer<EmbedderGraphImplEdge> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<EmbedderGraphImplEdge>) {
        __split_buffer::<EmbedderGraphImplEdge>::destroy(this)
    }
}

impl rt::Destroy for __split_buffer<EntrySourceLocation> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<EntrySourceLocation>) {
        __split_buffer::<EntrySourceLocation>::destroy(this)
    }
}

impl rt::Destroy for __split_buffer<ExternalPointerSlot> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<ExternalPointerSlot>) {
        __split_buffer::<ExternalPointerSlot>::destroy(this)
    }
}

impl rt::Destroy for __split_buffer<FinalizeUnoptimizedCompilationData> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<FinalizeUnoptimizedCompilationData>) {
        __split_buffer::<FinalizeUnoptimizedCompilationData>::destroy(this)
    }
}

impl rt::Destroy for __split_buffer<*mut Flag> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<*mut Flag>) { __split_buffer::<*mut Flag>::destroy(this) }
}

impl rt::Destroy for __split_buffer<*mut FunctionLiteral> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<*mut FunctionLiteral>) {
        __split_buffer::<*mut FunctionLiteral>::destroy(this)
    }
}

impl rt::Destroy for __split_buffer<GCCallbacksCallbackData> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<GCCallbacksCallbackData>) {
        __split_buffer::<GCCallbacksCallbackData>::destroy(this)
    }
}

impl rt::Destroy for __split_buffer<GCCallbacksInSafepointCallbackData> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<GCCallbacksInSafepointCallbackData>) {
        __split_buffer::<GCCallbacksInSafepointCallbackData>::destroy(this)
    }
}

impl rt::Destroy for __split_buffer<*mut GlobalHandlesNode> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<*mut GlobalHandlesNode>) {
        __split_buffer::<*mut GlobalHandlesNode>::destroy(this)
    }
}

impl rt::Destroy for __split_buffer<PendingPhantomCallback> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<PendingPhantomCallback>) {
        __split_buffer::<PendingPhantomCallback>::destroy(this)
    }
}

impl rt::Destroy for __split_buffer<Handle<BytecodeArray>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<Handle<BytecodeArray>>) {
        __split_buffer::<Handle<BytecodeArray>>::destroy(this)
    }
}

impl rt::Destroy for __split_buffer<Handle<Code>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<Handle<Code>>) { __split_buffer::<Handle<Code>>::destroy(this) }
}

impl rt::Destroy for __split_buffer<Handle<HeapObject>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<Handle<HeapObject>>) {
        __split_buffer::<Handle<HeapObject>>::destroy(this)
    }
}

impl rt::Destroy for __split_buffer<Handle<JSFunction>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<Handle<JSFunction>>) {
        __split_buffer::<Handle<JSFunction>>::destroy(this)
    }
}

impl rt::Destroy for __split_buffer<Handle<JSObject>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<Handle<JSObject>>) { __split_buffer::<Handle<JSObject>>::destroy(this) }
}

impl rt::Destroy for __split_buffer<Handle<JSTypedArray>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<Handle<JSTypedArray>>) {
        __split_buffer::<Handle<JSTypedArray>>::destroy(this)
    }
}

impl rt::Destroy for __split_buffer<Handle<NativeContext>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<Handle<NativeContext>>) {
        __split_buffer::<Handle<NativeContext>>::destroy(this)
    }
}

impl rt::Destroy for __split_buffer<Handle<objects::Object>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<Handle<objects::Object>>) {
        __split_buffer::<Handle<objects::Object>>::destroy(this)
    }
}

impl rt::Destroy for __split_buffer<Handle<PrototypeInfo>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<Handle<PrototypeInfo>>) {
        __split_buffer::<Handle<PrototypeInfo>>::destroy(this)
    }
}

impl rt::Destroy for __split_buffer<Handle<ScopeInfo>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<Handle<ScopeInfo>>) {
        __split_buffer::<Handle<ScopeInfo>>::destroy(this)
    }
}

impl rt::Destroy for __split_buffer<Handle<script::Script>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<Handle<script::Script>>) {
        __split_buffer::<Handle<script::Script>>::destroy(this)
    }
}

impl rt::Destroy for __split_buffer<Handle<SharedFunctionInfo>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<Handle<SharedFunctionInfo>>) {
        __split_buffer::<Handle<SharedFunctionInfo>>::destroy(this)
    }
}

impl rt::Destroy for __split_buffer<Handle<UnionCppGCManagedBase>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<Handle<UnionCppGCManagedBase>>) {
        __split_buffer::<Handle<UnionCppGCManagedBase>>::destroy(this)
    }
}

impl rt::Destroy for SplitBufferAllocator<*mut HeapEntry> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferAllocator<*mut HeapEntry>) {
        SplitBufferAllocator::<*mut HeapEntry>::destroy(this)
    }
}

impl rt::Destroy for SplitBufferAllocator<*mut HeapGraphEdge> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferAllocator<*mut HeapGraphEdge>) {
        SplitBufferAllocator::<*mut HeapGraphEdge>::destroy(this)
    }
}

impl rt::Destroy for __split_buffer<*mut HeapGraphEdge> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<*mut HeapGraphEdge>) {
        __split_buffer::<*mut HeapGraphEdge>::destroy(this)
    }
}

impl rt::Destroy for __split_buffer<*mut HeapObjectAllocationTracker> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<*mut HeapObjectAllocationTracker>) {
        __split_buffer::<*mut HeapObjectAllocationTracker>::destroy(this)
    }
}

impl rt::Destroy for __split_buffer<EntryInfo> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<EntryInfo>) { __split_buffer::<EntryInfo>::destroy(this) }
}

impl rt::Destroy for __split_buffer<TimeInterval> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<TimeInterval>) { __split_buffer::<TimeInterval>::destroy(this) }
}

impl rt::Destroy for __split_buffer<IsCompiledScope> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<IsCompiledScope>) { __split_buffer::<IsCompiledScope>::destroy(this) }
}

impl rt::Destroy for __split_buffer<*mut isolate::Isolate> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<*mut isolate::Isolate>) {
        __split_buffer::<*mut isolate::Isolate>::destroy(this)
    }
}

impl rt::Destroy for __split_buffer<JsonContinuation<u8>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<JsonContinuation<u8>>) {
        __split_buffer::<JsonContinuation<u8>>::destroy_2::<()>(this)
    }
}

impl rt::Destroy for __split_buffer<JsonContinuation<u16>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<JsonContinuation<u16>>) {
        __split_buffer::<JsonContinuation<u16>>::destroy_2::<()>(this)
    }
}

impl rt::Destroy for __split_buffer<JumpInfo> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<JumpInfo>) { __split_buffer::<JumpInfo>::destroy(this) }
}

impl rt::Destroy for __split_buffer<JumpTableInfoEntry> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<JumpTableInfoEntry>) {
        __split_buffer::<JumpTableInfoEntry>::destroy(this)
    }
}

impl rt::Destroy for __split_buffer<*mut LargePage> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<*mut LargePage>) { __split_buffer::<*mut LargePage>::destroy(this) }
}

impl rt::Destroy for __split_buffer<*mut LazyCompileDispatcherJob> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<*mut LazyCompileDispatcherJob>) {
        __split_buffer::<*mut LazyCompileDispatcherJob>::destroy(this)
    }
}

impl rt::Destroy for __split_buffer<LocalUnchecked<Array>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<LocalUnchecked<Array>>) {
        __split_buffer::<LocalUnchecked<Array>>::destroy(this)
    }
}

impl rt::Destroy for __split_buffer<LocalUnchecked<Context>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<LocalUnchecked<Context>>) {
        __split_buffer::<LocalUnchecked<Context>>::destroy(this)
    }
}

impl rt::Destroy for __split_buffer<LocalUnchecked<Message>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<LocalUnchecked<Message>>) {
        __split_buffer::<LocalUnchecked<Message>>::destroy(this)
    }
}

impl rt::Destroy for __split_buffer<LocalUnchecked<Module>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<LocalUnchecked<Module>>) {
        __split_buffer::<LocalUnchecked<Module>>::destroy(this)
    }
}

impl rt::Destroy for __split_buffer<LocalUnchecked<Name>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<LocalUnchecked<Name>>) {
        __split_buffer::<LocalUnchecked<Name>>::destroy(this)
    }
}

impl rt::Destroy for __split_buffer<LocalUnchecked<Value>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<LocalUnchecked<Value>>) {
        __split_buffer::<LocalUnchecked<Value>>::destroy(this)
    }
}

impl rt::Destroy for __split_buffer<*mut LogEventListener> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<*mut LogEventListener>) {
        __split_buffer::<*mut LogEventListener>::destroy(this)
    }
}

impl rt::Destroy for __split_buffer<MachineType> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<MachineType>) { __split_buffer::<MachineType>::destroy(this) }
}

impl rt::Destroy for __split_buffer<PooledVirtualMemory> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<PooledVirtualMemory>) {
        __split_buffer::<PooledVirtualMemory>::destroy_2::<()>(this)
    }
}

impl rt::Destroy for __split_buffer<*mut MigrationObserver> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<*mut MigrationObserver>) {
        __split_buffer::<*mut MigrationObserver>::destroy(this)
    }
}

impl rt::Destroy for __split_buffer<*mut MutablePage> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<*mut MutablePage>) { __split_buffer::<*mut MutablePage>::destroy(this) }
}

impl rt::Destroy for __split_buffer<*mut normal_page::NormalPage> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<*mut normal_page::NormalPage>) {
        __split_buffer::<*mut normal_page::NormalPage>::destroy(this)
    }
}

impl rt::Destroy for __split_buffer<NumberFormatSpan> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<NumberFormatSpan>) { __split_buffer::<NumberFormatSpan>::destroy(this) }
}

impl rt::Destroy for __split_buffer<ObjectStatsObjectData> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<ObjectStatsObjectData>) {
        __split_buffer::<ObjectStatsObjectData>::destroy(this)
    }
}

impl rt::Destroy for __split_buffer<InlinedFunctionHolder> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<InlinedFunctionHolder>) {
        __split_buffer::<InlinedFunctionHolder>::destroy(this)
    }
}

impl rt::Destroy for __split_buffer<DeclarationParsingResultDeclaration<Parser, *mut Expression>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<DeclarationParsingResultDeclaration<Parser, *mut Expression>>) {
        __split_buffer::<DeclarationParsingResultDeclaration<Parser, *mut Expression>>::destroy(this)
    }
}

impl rt::Destroy for __split_buffer<DeclarationParsingResultDeclaration<PreParser>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<DeclarationParsingResultDeclaration<PreParser>>) {
        __split_buffer::<DeclarationParsingResultDeclaration<PreParser>>::destroy(this)
    }
}

impl rt::Destroy for __split_buffer<PerClientSafepointData> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<PerClientSafepointData>) {
        __split_buffer::<PerClientSafepointData>::destroy_2::<()>(this)
    }
}

impl rt::Destroy for __split_buffer<PinnedObjectEntry> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<PinnedObjectEntry>) {
        __split_buffer::<PinnedObjectEntry>::destroy(this)
    }
}

impl rt::Destroy for __split_buffer<PooledPage> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<PooledPage>) { __split_buffer::<PooledPage>::destroy_2::<()>(this) }
}

impl rt::Destroy for __split_buffer<Position> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<Position>) { __split_buffer::<Position>::destroy(this) }
}

impl rt::Destroy for __split_buffer<PrivateMember> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<PrivateMember>) { __split_buffer::<PrivateMember>::destroy(this) }
}

impl rt::Destroy for __split_buffer<*mut ProfileNode> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<*mut ProfileNode>) { __split_buffer::<*mut ProfileNode>::destroy(this) }
}

impl rt::Destroy for __split_buffer<ExternalPointerRegistryEntry> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<ExternalPointerRegistryEntry>) {
        __split_buffer::<ExternalPointerRegistryEntry>::destroy(this)
    }
}

impl rt::Destroy for __split_buffer<TrustedPointerRegistryEntry> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<TrustedPointerRegistryEntry>) {
        __split_buffer::<TrustedPointerRegistryEntry>::destroy(this)
    }
}

impl rt::Destroy for __split_buffer<*mut ReadOnlyPage> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<*mut ReadOnlyPage>) {
        __split_buffer::<*mut ReadOnlyPage>::destroy(this)
    }
}

impl rt::Destroy for __split_buffer<*mut scopes::Scope> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<*mut scopes::Scope>) {
        __split_buffer::<*mut scopes::Scope>::destroy(this)
    }
}

impl rt::Destroy for __split_buffer<SegmentedTableSegment<CppHeapPointerTableEntry, 536870912>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<SegmentedTableSegment<CppHeapPointerTableEntry, 536870912>>) {
        __split_buffer::<SegmentedTableSegment<CppHeapPointerTableEntry, 536870912>>::destroy(this)
    }
}

impl rt::Destroy for __split_buffer<SegmentedTableSegment<ExternalPointerTableEntry, 536870912>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<SegmentedTableSegment<ExternalPointerTableEntry, 536870912>>) {
        __split_buffer::<SegmentedTableSegment<ExternalPointerTableEntry, 536870912>>::destroy(this)
    }
}

impl rt::Destroy for __split_buffer<SegmentedTableSegment<JSDispatchEntry, 536870912>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<SegmentedTableSegment<JSDispatchEntry, 536870912>>) {
        __split_buffer::<SegmentedTableSegment<JSDispatchEntry, 536870912>>::destroy(this)
    }
}

impl rt::Destroy for __split_buffer<SegmentedTableSegment<TrustedPointerTableEntry, 67108864>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<SegmentedTableSegment<TrustedPointerTableEntry, 67108864>>) {
        __split_buffer::<SegmentedTableSegment<TrustedPointerTableEntry, 67108864>>::destroy(this)
    }
}

impl rt::Destroy for __split_buffer<SegmentsIteratorStream> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<SegmentsIteratorStream>) {
        __split_buffer::<SegmentsIteratorStream>::destroy(this)
    }
}

impl rt::Destroy for __split_buffer<SerializeEmbedderFieldsCallback> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<SerializeEmbedderFieldsCallback>) {
        __split_buffer::<SerializeEmbedderFieldsCallback>::destroy(this)
    }
}

impl rt::Destroy for __split_buffer<BackrefLocation> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<BackrefLocation>) { __split_buffer::<BackrefLocation>::destroy(this) }
}

impl rt::Destroy for __split_buffer<SerializableContext> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<SerializableContext>) {
        __split_buffer::<SerializableContext>::destroy(this)
    }
}

impl rt::Destroy for __split_buffer<*mut SnapshotData> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<*mut SnapshotData>) {
        __split_buffer::<*mut SnapshotData>::destroy(this)
    }
}

impl rt::Destroy for __split_buffer<SourcePositionInfo> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<SourcePositionInfo>) {
        __split_buffer::<SourcePositionInfo>::destroy(this)
    }
}

impl rt::Destroy for __split_buffer<SourcePositionTuple> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<SourcePositionTuple>) {
        __split_buffer::<SourcePositionTuple>::destroy(this)
    }
}

impl rt::Destroy for __split_buffer<SourceScopeInfo> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<SourceScopeInfo>) { __split_buffer::<SourceScopeInfo>::destroy(this) }
}

impl rt::Destroy for __split_buffer<SourceScopeUse> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<SourceScopeUse>) { __split_buffer::<SourceScopeUse>::destroy(this) }
}

impl rt::Destroy for __split_buffer<ConcurrentMajorSweeper> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<ConcurrentMajorSweeper>) {
        __split_buffer::<ConcurrentMajorSweeper>::destroy(this)
    }
}

impl rt::Destroy for __split_buffer<ConcurrentMinorSweeper> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<ConcurrentMinorSweeper>) {
        __split_buffer::<ConcurrentMinorSweeper>::destroy(this)
    }
}

impl rt::Destroy for __split_buffer<Tagged<contexts::Context>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<Tagged<contexts::Context>>) {
        __split_buffer::<Tagged<contexts::Context>>::destroy(this)
    }
}

impl rt::Destroy for __split_buffer<TaggedHeapObject> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<TaggedHeapObject>) { __split_buffer::<TaggedHeapObject>::destroy(this) }
}

impl rt::Destroy for __split_buffer<TaggedObject> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<TaggedObject>) { __split_buffer::<TaggedObject>::destroy(this) }
}

impl rt::Destroy for __split_buffer<Tagged<SharedFunctionInfo>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<Tagged<SharedFunctionInfo>>) {
        __split_buffer::<Tagged<SharedFunctionInfo>>::destroy(this)
    }
}

impl rt::Destroy for __split_buffer<Tagged<WeakArrayList>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<Tagged<WeakArrayList>>) {
        __split_buffer::<Tagged<WeakArrayList>>::destroy(this)
    }
}

impl rt::Destroy for __split_buffer<TaggedImpl<{ HeapObjectReferenceType::STRONG as i32 }, usize>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<TaggedImpl<{ HeapObjectReferenceType::STRONG as i32 }, usize>>) {
        __split_buffer::<TaggedImpl<{ HeapObjectReferenceType::STRONG as i32 }, usize>>::destroy(this)
    }
}

impl rt::Destroy for __split_buffer<*mut TracedNodeBlock> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<*mut TracedNodeBlock>) {
        __split_buffer::<*mut TracedNodeBlock>::destroy(this)
    }
}

impl rt::Destroy for __split_buffer<TranslatedFrameIterator> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<TranslatedFrameIterator>) {
        __split_buffer::<TranslatedFrameIterator>::destroy(this)
    }
}

impl rt::Destroy for __split_buffer<ObjectPosition> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<ObjectPosition>) { __split_buffer::<ObjectPosition>::destroy(this) }
}

impl rt::Destroy for __split_buffer<*mut TrustedPointerTableEntry> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<*mut TrustedPointerTableEntry>) {
        __split_buffer::<*mut TrustedPointerTableEntry>::destroy(this)
    }
}

impl rt::Destroy for SplitBufferAllocator<*mut *mut TurbofanCompilationJob> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferAllocator<*mut *mut TurbofanCompilationJob>) {
        SplitBufferAllocator::<*mut *mut TurbofanCompilationJob>::destroy(this)
    }
}

impl rt::Destroy for __split_buffer<TypedSlot> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<TypedSlot>) { __split_buffer::<TypedSlot>::destroy(this) }
}

impl rt::Destroy for __split_buffer<Utf8ExternalStreamingStreamChunk> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<Utf8ExternalStreamingStreamChunk>) {
        __split_buffer::<Utf8ExternalStreamingStreamChunk>::destroy_2::<()>(this)
    }
}

impl rt::Destroy for __split_buffer<*mut Variable> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<*mut Variable>) { __split_buffer::<*mut Variable>::destroy(this) }
}

impl rt::Destroy for __split_buffer<VirtualMemory> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<VirtualMemory>) {
        __split_buffer::<VirtualMemory>::destroy_2::<()>(this)
    }
}

impl rt::Destroy for __split_buffer<MarkingItem> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<MarkingItem>) { __split_buffer::<MarkingItem>::destroy(this) }
}

impl rt::Destroy for __split_buffer<*mut Zone> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<*mut Zone>) { __split_buffer::<*mut Zone>::destroy(this) }
}

impl rt::Destroy for __split_buffer<BaselineCompilerTask> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<BaselineCompilerTask>) {
        __split_buffer::<BaselineCompilerTask>::destroy(this)
    }
}

impl rt::Destroy for __split_buffer<*mut BasicBlock> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<*mut BasicBlock>) { __split_buffer::<*mut BasicBlock>::destroy(this) }
}

impl rt::Destroy for __split_buffer<*mut CodeAssemblerExceptionHandlerLabel> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<*mut CodeAssemblerExceptionHandlerLabel>) {
        __split_buffer::<*mut CodeAssemblerExceptionHandlerLabel>::destroy(this)
    }
}

impl rt::Destroy for __split_buffer<Edge> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<Edge>) { __split_buffer::<Edge>::destroy(this) }
}

impl rt::Destroy for __split_buffer<*mut MoveOperands> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<*mut MoveOperands>) {
        __split_buffer::<*mut MoveOperands>::destroy(this)
    }
}

impl rt::Destroy for SplitBufferAllocator<*mut *mut Node> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferAllocator<*mut *mut Node>) {
        SplitBufferAllocator::<*mut *mut Node>::destroy(this)
    }
}

impl rt::Destroy for __split_buffer<*mut Node> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<*mut Node>) { __split_buffer::<*mut Node>::destroy(this) }
}

impl rt::Destroy for __split_buffer<*mut StatsScope> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<*mut StatsScope>) { __split_buffer::<*mut StatsScope>::destroy(this) }
}

impl rt::Destroy for __split_buffer<GeneratorSplitEdge> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<GeneratorSplitEdge>) {
        __split_buffer::<GeneratorSplitEdge>::destroy(this)
    }
}

impl rt::Destroy for __split_buffer<*mut maglev_basic_block::BasicBlock> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<*mut maglev_basic_block::BasicBlock>) {
        __split_buffer::<*mut maglev_basic_block::BasicBlock>::destroy(this)
    }
}

impl rt::Destroy for __split_buffer<*mut DeferredCodeInfo> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<*mut DeferredCodeInfo>) {
        __split_buffer::<*mut DeferredCodeInfo>::destroy(this)
    }
}

impl rt::Destroy for __split_buffer<*mut EagerDeoptInfo> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<*mut EagerDeoptInfo>) {
        __split_buffer::<*mut EagerDeoptInfo>::destroy(this)
    }
}

impl rt::Destroy for __split_buffer<IteratorStackEntry<*mut ValueNode, Range>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<IteratorStackEntry<*mut ValueNode, Range>>) {
        __split_buffer::<IteratorStackEntry<*mut ValueNode, Range>>::destroy(this)
    }
}

impl rt::Destroy for __split_buffer<*mut LazyDeoptInfo> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<*mut LazyDeoptInfo>) {
        __split_buffer::<*mut LazyDeoptInfo>::destroy(this)
    }
}

impl rt::Destroy for __split_buffer<LoopUsedNodes> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<LoopUsedNodes>) {
        __split_buffer::<LoopUsedNodes>::destroy_2::<()>(this)
    }
}

impl rt::Destroy for __split_buffer<*mut maglev_ir::Node> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<*mut maglev_ir::Node>) {
        __split_buffer::<*mut maglev_ir::Node>::destroy(this)
    }
}

impl rt::Destroy for __split_buffer<*mut NodeBase> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<*mut NodeBase>) { __split_buffer::<*mut NodeBase>::destroy(this) }
}

impl rt::Destroy for __split_buffer<SpillSlotInfo> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<SpillSlotInfo>) { __split_buffer::<SpillSlotInfo>::destroy(this) }
}

impl rt::Destroy for __split_buffer<*mut VirtualObject> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<*mut VirtualObject>) {
        __split_buffer::<*mut VirtualObject>::destroy(this)
    }
}

impl rt::Destroy for __split_buffer<BytecodeArgument> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<BytecodeArgument>) { __split_buffer::<BytecodeArgument>::destroy(this) }
}

impl rt::Destroy for __split_buffer<BytecodeArgumentCheck> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<BytecodeArgumentCheck>) {
        __split_buffer::<BytecodeArgumentCheck>::destroy(this)
    }
}

impl rt::Destroy for __split_buffer<BytecodeArgumentMapping> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<BytecodeArgumentMapping>) {
        __split_buffer::<BytecodeArgumentMapping>::destroy(this)
    }
}

impl rt::Destroy for __split_buffer<BigUnit> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<BigUnit>) { __split_buffer::<BigUnit>::destroy(this) }
}

impl rt::Destroy for __split_buffer<NonblockingPriorityUnit> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<NonblockingPriorityUnit>) {
        __split_buffer::<NonblockingPriorityUnit>::destroy(this)
    }
}

impl rt::Destroy for __split_buffer<DebugSideTableBuilderEntryBuilder> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<DebugSideTableBuilderEntryBuilder>) {
        __split_buffer::<DebugSideTableBuilderEntryBuilder>::destroy_2::<()>(this)
    }
}

impl rt::Destroy for __split_buffer<WeakScriptHandle> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<WeakScriptHandle>) {
        __split_buffer::<WeakScriptHandle>::destroy_2::<()>(this)
    }
}

impl rt::Destroy for __split_buffer<NameMap> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<NameMap>) { __split_buffer::<NameMap>::destroy_2::<()>(this) }
}

impl rt::Destroy for __split_buffer<CanonicalTypeIndex> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<CanonicalTypeIndex>) {
        __split_buffer::<CanonicalTypeIndex>::destroy(this)
    }
}

impl rt::Destroy for __split_buffer<CustomSectionOffset> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<CustomSectionOffset>) {
        __split_buffer::<CustomSectionOffset>::destroy(this)
    }
}

impl rt::Destroy for __split_buffer<CachedDebuggingCode> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<CachedDebuggingCode>) {
        __split_buffer::<CachedDebuggingCode>::destroy_2::<()>(this)
    }
}

impl rt::Destroy for __split_buffer<DebugSideTableEntry> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<DebugSideTableEntry>) {
        __split_buffer::<DebugSideTableEntry>::destroy_2::<()>(this)
    }
}

impl rt::Destroy for __split_buffer<EntryValue> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<EntryValue>) { __split_buffer::<EntryValue>::destroy(this) }
}

impl rt::Destroy for __split_buffer<DeserializationUnit> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<DeserializationUnit>) {
        __split_buffer::<DeserializationUnit>::destroy_2::<()>(this)
    }
}

impl rt::Destroy for __split_buffer<GlobalTraceEntry> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<GlobalTraceEntry>) { __split_buffer::<GlobalTraceEntry>::destroy(this) }
}

impl rt::Destroy for __split_buffer<*mut InliningTree> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<*mut InliningTree>) {
        __split_buffer::<*mut InliningTree>::destroy(this)
    }
}

impl rt::Destroy for __split_buffer<LabelInfo> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<LabelInfo>) { __split_buffer::<LabelInfo>::destroy(this) }
}

impl rt::Destroy for __split_buffer<MemoryTraceEntry> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<MemoryTraceEntry>) { __split_buffer::<MemoryTraceEntry>::destroy(this) }
}

impl rt::Destroy for __split_buffer<ModuleTypeIndex> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<ModuleTypeIndex>) { __split_buffer::<ModuleTypeIndex>::destroy(this) }
}

impl rt::Destroy for __split_buffer<MultiLineStringBuilderLine> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<MultiLineStringBuilderLine>) {
        __split_buffer::<MultiLineStringBuilderLine>::destroy(this)
    }
}

impl rt::Destroy for __split_buffer<CodeSpaceData> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<CodeSpaceData>) { __split_buffer::<CodeSpaceData>::destroy(this) }
}

impl rt::Destroy for __split_buffer<OffsetsProviderRecGroup> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<OffsetsProviderRecGroup>) {
        __split_buffer::<OffsetsProviderRecGroup>::destroy(this)
    }
}

impl rt::Destroy for __split_buffer<RefTypeKind> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<RefTypeKind>) { __split_buffer::<RefTypeKind>::destroy(this) }
}

impl rt::Destroy for __split_buffer<TypeDefinition> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<TypeDefinition>) { __split_buffer::<TypeDefinition>::destroy(this) }
}

impl rt::Destroy for __split_buffer<UnpublishedWasmCode> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<UnpublishedWasmCode>) {
        __split_buffer::<UnpublishedWasmCode>::destroy_2::<()>(this)
    }
}

impl rt::Destroy for __split_buffer<ValueType> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<ValueType>) { __split_buffer::<ValueType>::destroy(this) }
}

impl rt::Destroy for __split_buffer<*mut WasmCode> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<*mut WasmCode>) { __split_buffer::<*mut WasmCode>::destroy(this) }
}

impl rt::Destroy for __split_buffer<WasmCompilationResult> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<WasmCompilationResult>) {
        __split_buffer::<WasmCompilationResult>::destroy_2::<()>(this)
    }
}

impl rt::Destroy for __split_buffer<WasmCompilationUnit> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<WasmCompilationUnit>) {
        __split_buffer::<WasmCompilationUnit>::destroy(this)
    }
}

impl rt::Destroy for __split_buffer<WasmDataSegment> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<WasmDataSegment>) { __split_buffer::<WasmDataSegment>::destroy(this) }
}

impl rt::Destroy for __split_buffer<WasmElemSegment> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<WasmElemSegment>) { __split_buffer::<WasmElemSegment>::destroy(this) }
}

impl rt::Destroy for __split_buffer<WasmExport> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<WasmExport>) { __split_buffer::<WasmExport>::destroy(this) }
}

impl rt::Destroy for __split_buffer<WasmFunction> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<WasmFunction>) { __split_buffer::<WasmFunction>::destroy(this) }
}

impl rt::Destroy for __split_buffer<*mut WasmFunctionBuilder> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<*mut WasmFunctionBuilder>) {
        __split_buffer::<*mut WasmFunctionBuilder>::destroy(this)
    }
}

impl rt::Destroy for __split_buffer<WasmGlobal> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<WasmGlobal>) { __split_buffer::<WasmGlobal>::destroy(this) }
}

impl rt::Destroy for __split_buffer<WasmImport> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<WasmImport>) { __split_buffer::<WasmImport>::destroy(this) }
}

impl rt::Destroy for __split_buffer<WasmInitExpr> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<WasmInitExpr>) { __split_buffer::<WasmInitExpr>::destroy(this) }
}

impl rt::Destroy for __split_buffer<WasmMemory> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<WasmMemory>) { __split_buffer::<WasmMemory>::destroy(this) }
}

impl rt::Destroy for __split_buffer<WasmStringRefLiteral> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<WasmStringRefLiteral>) {
        __split_buffer::<WasmStringRefLiteral>::destroy(this)
    }
}

impl rt::Destroy for __split_buffer<WasmTable> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<WasmTable>) { __split_buffer::<WasmTable>::destroy(this) }
}

impl rt::Destroy for __split_buffer<WasmTag> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<WasmTag>) { __split_buffer::<WasmTag>::destroy(this) }
}

impl rt::Destroy for __split_buffer<WellKnownImport> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<WellKnownImport>) { __split_buffer::<WellKnownImport>::destroy(this) }
}

impl rt::Destroy for __split_buffer<WireBytesRef> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<WireBytesRef>) { __split_buffer::<WireBytesRef>::destroy(this) }
}

impl rt::Destroy for __split_buffer<ExportData> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<ExportData>) { __split_buffer::<ExportData>::destroy_2::<()>(this) }
}

impl rt::Destroy for __split_buffer<GarbageCollectionFullMainThreadIncrementalMark> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<GarbageCollectionFullMainThreadIncrementalMark>) {
        __split_buffer::<GarbageCollectionFullMainThreadIncrementalMark>::destroy(this)
    }
}

impl rt::Destroy for __split_buffer<GarbageCollectionFullMainThreadIncrementalSweep> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<GarbageCollectionFullMainThreadIncrementalSweep>) {
        __split_buffer::<GarbageCollectionFullMainThreadIncrementalSweep>::destroy(this)
    }
}

impl rt::Destroy for __split_buffer<DelayedEntry> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<DelayedEntry>) { __split_buffer::<DelayedEntry>::destroy_2::<()>(this) }
}

impl rt::Destroy for __split_buffer<*mut DefaultWorkerThreadsTaskRunnerWorkerThread> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<*mut DefaultWorkerThreadsTaskRunnerWorkerThread>) {
        __split_buffer::<*mut DefaultWorkerThreadsTaskRunnerWorkerThread>::destroy(this)
    }
}

impl rt::Destroy for __split_buffer<*mut Sampler> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<*mut Sampler>) { __split_buffer::<*mut Sampler>::destroy(this) }
}

impl rt::Destroy for __split_buffer<ErrorSupportSegment> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<ErrorSupportSegment>) {
        __split_buffer::<ErrorSupportSegment>::destroy(this)
    }
}

impl rt::Destroy for __split_buffer<EnvelopeEncoder> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<EnvelopeEncoder>) { __split_buffer::<EnvelopeEncoder>::destroy(this) }
}

impl rt::Destroy for SplitBufferAllocator<*mut State> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferAllocator<*mut State>) { SplitBufferAllocator::<*mut State>::destroy(this) }
}

impl rt::Destroy for __split_buffer<EntryMirror> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<EntryMirror>) { __split_buffer::<EntryMirror>::destroy_2::<()>(this) }
}

impl rt::Destroy for __split_buffer<DisassemblyChunk> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<DisassemblyChunk>) {
        __split_buffer::<DisassemblyChunk>::destroy_2::<()>(this)
    }
}

impl rt::Destroy for __split_buffer<InternalPropertyMirror> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<InternalPropertyMirror>) {
        __split_buffer::<InternalPropertyMirror>::destroy_2::<()>(this)
    }
}

impl rt::Destroy for __split_buffer<PrivatePropertyMirror> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<PrivatePropertyMirror>) {
        __split_buffer::<PrivatePropertyMirror>::destroy_2::<()>(this)
    }
}

impl rt::Destroy for __split_buffer<PropertyMirror> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<PropertyMirror>) {
        __split_buffer::<PropertyMirror>::destroy_2::<()>(this)
    }
}

impl rt::Destroy for __split_buffer<String16> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<String16>) { __split_buffer::<String16>::destroy_2::<()>(this) }
}

impl rt::Destroy for SplitBufferAllocator<*mut CachedScript> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferAllocator<*mut CachedScript>) {
        SplitBufferAllocator::<*mut CachedScript>::destroy(this)
    }
}

impl rt::Destroy for __split_buffer<*mut HeapSnapshotTask> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<*mut HeapSnapshotTask>) {
        __split_buffer::<*mut HeapSnapshotTask>::destroy(this)
    }
}

impl rt::Destroy for __split_buffer<ProfileDescriptor> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<ProfileDescriptor>) {
        __split_buffer::<ProfileDescriptor>::destroy_2::<()>(this)
    }
}

impl rt::Destroy for __split_buffer<V8StackFrame> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<V8StackFrame>) { __split_buffer::<V8StackFrame>::destroy(this) }
}

impl rt::Destroy for __split_buffer<V8StackTraceId> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<V8StackTraceId>) { __split_buffer::<V8StackTraceId>::destroy(this) }
}

impl rt::Destroy for __split_buffer<ContainerState> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<ContainerState>) { __split_buffer::<ContainerState>::destroy(this) }
}

impl rt::Destroy for __split_buffer<*mut DictionaryValue> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<*mut DictionaryValue>) {
        __split_buffer::<*mut DictionaryValue>::destroy(this)
    }
}

#[cfg(not(feature = "libv8.so"))]
impl rt::Destroy for __split_buffer<Option<unsafe fn(*mut Isolate)>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<Option<unsafe fn(*mut Isolate)>>) {
        __split_buffer::<Option<unsafe fn(*mut Isolate)>>::destroy(this)
    }
}

impl rt::Destroy for __split_buffer<*mut rt::c_void> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<*mut rt::c_void>) { __split_buffer::<*mut rt::c_void>::destroy(this) }
}

impl __split_buffer<csub_match> {
    ///  Copy constructs __n objects starting at `end()` from __x
    ///  throws if construction throws
    ///  Precondition:  __n > 0
    ///  Precondition:  size() + __n <= capacity()
    ///  Postcondition:  size() == old size() + __n
    ///  Postcondition:  [i] == __x for all i in [size() - __n, __n)
    #[inline]
    pub unsafe fn __construct_at_end_with_x_csub_match(this: *mut Self, __n: usize, __x: *const csub_match) {
        rt::scoped!(
            SplitBufferConstructTransactionCsubMatch,
            tx = SplitBufferConstructTransactionCsubMatch::new(
                this,
                __split_buffer_size_layout::<__split_buffer<csub_match>, csub_match>::end(
                    this as *mut __split_buffer_size_layout<__split_buffer<csub_match>, csub_match>
                ),
                __n
            )
        );
        while tx.__pos != tx.__end {
            allocator_traits::<allocator<csub_match>>::construct_ref_6::<allocator<csub_match>, csub_match>(
                *__split_buffer_size_layout::<__split_buffer<csub_match>, csub_match>::__get_allocator(
                    this as *mut __split_buffer_size_layout<__split_buffer<csub_match>, csub_match>,
                ),
                tx.__pos,
                __x,
            );
            tx.__pos = tx.__pos.add(1);
        }
    }
}

impl __split_buffer<u16> {
    #[inline]
    pub unsafe fn __construct_at_end_with_size_i8(this: *mut Self, mut __first: *mut i8, __n: usize) {
        rt::scoped!(
            SplitBufferConstructTransactionU16Allocator,
            tx = SplitBufferConstructTransactionU16Allocator::new(
                this,
                __split_buffer_size_layout::<__split_buffer<u16>, u16>::end(
                    this as *mut __split_buffer_size_layout<__split_buffer<u16>, u16>
                ),
                __n
            )
        );
        while tx.__pos != tx.__end {
            allocator_traits::<allocator<u16>>::construct_u16_2(
                *__split_buffer_size_layout::<__split_buffer<u16>, u16>::__get_allocator(
                    this as *mut __split_buffer_size_layout<__split_buffer<u16>, u16>,
                ),
                tx.__pos,
                *__first,
            );
            tx.__pos = tx.__pos.add(1);
            __first = __first.add(1);
        }
    }

    #[inline]
    pub unsafe fn __construct_at_end_with_size_str(this: *mut Self, mut __first: *const i8, __n: usize) {
        rt::scoped!(
            SplitBufferConstructTransactionU16Allocator,
            tx = SplitBufferConstructTransactionU16Allocator::new(
                this,
                __split_buffer_size_layout::<__split_buffer<u16>, u16>::end(
                    this as *mut __split_buffer_size_layout<__split_buffer<u16>, u16>
                ),
                __n
            )
        );
        while tx.__pos != tx.__end {
            allocator_traits::<allocator<u16>>::construct_u16_2(
                *__split_buffer_size_layout::<__split_buffer<u16>, u16>::__get_allocator(
                    this as *mut __split_buffer_size_layout<__split_buffer<u16>, u16>,
                ),
                tx.__pos,
                *__first,
            );
            tx.__pos = tx.__pos.add(1);
            __first = __first.add(1);
        }
    }
}

impl __split_buffer<VariantStatsCounterUpdate> {
    #[inline]
    pub unsafe fn __construct_at_end_with_size_histogram_update(
        this: *mut Self,
        mut __first: __wrap_iter<*mut VariantStatsCounterUpdate>,
        __n: usize,
    ) {
        rt::scoped!(
            SplitBufferConstructTransactionHistogramUpdate,
            tx = SplitBufferConstructTransactionHistogramUpdate::new(
                this,
                __split_buffer_size_layout::<__split_buffer<VariantStatsCounterUpdate>, VariantStatsCounterUpdate>::end(
                    this as *mut __split_buffer_size_layout<
                        __split_buffer<VariantStatsCounterUpdate>,
                        VariantStatsCounterUpdate,
                    >
                ),
                __n
            )
        );
        while tx.__pos != tx.__end {
            allocator_traits::<allocator<VariantStatsCounterUpdate>>::construct_ref_4::<allocator<VariantStatsCounterUpdate>, VariantStatsCounterUpdate>(*__split_buffer_size_layout::<__split_buffer<VariantStatsCounterUpdate>, VariantStatsCounterUpdate>::__get_allocator(this as *mut __split_buffer_size_layout<__split_buffer<VariantStatsCounterUpdate>, VariantStatsCounterUpdate>), tx.__pos, __first.deref());
            tx.__pos = tx.__pos.add(1);
            __wrap_iter::<*mut VariantStatsCounterUpdate>::inc(&raw mut __first);
        }
    }
}

impl __split_buffer<u8> {
    #[inline]
    pub unsafe fn __construct_at_end_with_size_str(this: *mut Self, mut __first: *const i8, __n: usize) {
        rt::scoped!(
            SplitBufferConstructTransactionWasmType,
            tx = SplitBufferConstructTransactionWasmType::new(
                this,
                __split_buffer_size_layout::<__split_buffer<u8>, u8>::end(
                    this as *mut __split_buffer_size_layout<__split_buffer<u8>, u8>
                ),
                __n
            )
        );
        while tx.__pos != tx.__end {
            allocator_traits::<allocator<u8>>::construct_u8(
                *__split_buffer_size_layout::<__split_buffer<u8>, u8>::__get_allocator(
                    this as *mut __split_buffer_size_layout<__split_buffer<u8>, u8>,
                ),
                tx.__pos,
                *__first,
            );
            tx.__pos = tx.__pos.add(1);
            __first = __first.add(1);
        }
    }

    #[inline]
    pub unsafe fn __construct_at_end_with_size_i8_wrap_iter(
        this: *mut Self,
        mut __first: __wrap_iter<*mut i8>,
        __n: usize,
    ) {
        rt::scoped!(
            SplitBufferConstructTransactionWasmType,
            tx = SplitBufferConstructTransactionWasmType::new(
                this,
                __split_buffer_size_layout::<__split_buffer<u8>, u8>::end(
                    this as *mut __split_buffer_size_layout<__split_buffer<u8>, u8>
                ),
                __n
            )
        );
        while tx.__pos != tx.__end {
            allocator_traits::<allocator<u8>>::construct_u8(
                *__split_buffer_size_layout::<__split_buffer<u8>, u8>::__get_allocator(
                    this as *mut __split_buffer_size_layout<__split_buffer<u8>, u8>,
                ),
                tx.__pos,
                *__first.deref(),
            );
            tx.__pos = tx.__pos.add(1);
            __wrap_iter::<*mut i8>::inc(&raw mut __first);
        }
    }

    #[inline]
    pub unsafe fn __construct_at_end_with_size_str_wrap_iter(
        this: *mut Self,
        mut __first: __wrap_iter<*const i8>,
        __n: usize,
    ) {
        rt::scoped!(
            SplitBufferConstructTransactionWasmType,
            tx = SplitBufferConstructTransactionWasmType::new(
                this,
                __split_buffer_size_layout::<__split_buffer<u8>, u8>::end(
                    this as *mut __split_buffer_size_layout<__split_buffer<u8>, u8>
                ),
                __n
            )
        );
        while tx.__pos != tx.__end {
            allocator_traits::<allocator<u8>>::construct_u8(
                *__split_buffer_size_layout::<__split_buffer<u8>, u8>::__get_allocator(
                    this as *mut __split_buffer_size_layout<__split_buffer<u8>, u8>,
                ),
                tx.__pos,
                *__first.deref(),
            );
            tx.__pos = tx.__pos.add(1);
            __wrap_iter::<*const i8>::inc(&raw mut __first);
        }
    }

    #[inline]
    pub unsafe fn __construct_at_end_with_size_u16(this: *mut Self, mut __first: __wrap_iter<*const u16>, __n: usize) {
        rt::scoped!(
            SplitBufferConstructTransactionWasmType,
            tx = SplitBufferConstructTransactionWasmType::new(
                this,
                __split_buffer_size_layout::<__split_buffer<u8>, u8>::end(
                    this as *mut __split_buffer_size_layout<__split_buffer<u8>, u8>
                ),
                __n
            )
        );
        while tx.__pos != tx.__end {
            allocator_traits::<allocator<u8>>::construct_u8_allocator(
                *__split_buffer_size_layout::<__split_buffer<u8>, u8>::__get_allocator(
                    this as *mut __split_buffer_size_layout<__split_buffer<u8>, u8>,
                ),
                tx.__pos,
                *__first.deref(),
            );
            tx.__pos = tx.__pos.add(1);
            __wrap_iter::<*const u16>::inc(&raw mut __first);
        }
    }
}

impl __split_buffer_2<usize, StrongRootAllocatorUsize> {
    #[inline]
    pub unsafe fn construct(this: *mut Self, mut __cap: usize, __start: usize, __a: StrongRootAllocatorUsize) {
        *(this as *mut __split_buffer_size_layout_2<usize, StrongRootAllocatorUsize>) =
            __split_buffer_size_layout_2::<usize, StrongRootAllocatorUsize>::new(__a);
        if __cap > 0 {
            let allocation = __allocate_at_least_mut::<StrongRootAllocatorUsize, usize>(
                __split_buffer_size_layout_2::<usize, StrongRootAllocatorUsize>::__get_allocator(
                    this as *mut __split_buffer_size_layout_2<usize, StrongRootAllocatorUsize>,
                ),
                __cap,
            );
            __split_buffer_size_layout_2::<usize, StrongRootAllocatorUsize>::__set_data(
                this as *mut __split_buffer_size_layout_2<usize, StrongRootAllocatorUsize>,
                allocation.ptr,
            );
            __cap = allocation.count;
        }
        let begin = __split_buffer_size_layout_2::<usize, StrongRootAllocatorUsize>::__front_cap(
            this as *mut __split_buffer_size_layout_2<usize, StrongRootAllocatorUsize>,
        )
        .add(__start);
        __split_buffer_size_layout_2::<usize, StrongRootAllocatorUsize>::__set_valid_range(
            this as *mut __split_buffer_size_layout_2<usize, StrongRootAllocatorUsize>,
            begin,
            begin,
        );
        __split_buffer_size_layout_2::<usize, StrongRootAllocatorUsize>::__set_capacity(
            this as *mut __split_buffer_size_layout_2<usize, StrongRootAllocatorUsize>,
            __cap,
        );
    }
}

impl SplitBufferAllocator<*mut pair<Tagged<String>, i32>> {
    #[inline]
    pub unsafe fn new_move(__c: *mut Self) -> Self {
        let this = Self { base: (*__c).base };
        __split_buffer_pointer_layout::<*mut pair<Tagged<String>, i32>>::__reset(
            __c as *mut __split_buffer_pointer_layout<*mut pair<Tagged<String>, i32>>,
        );
        this
    }
}

impl __split_buffer<PairU8SpanDomainDispatcher> {
    #[inline]
    pub unsafe fn emplace_back_u8_span(this: *mut Self, __args: *mut PairU8SpanDomainDispatcher) {
        let mut end =
            __split_buffer_size_layout::<__split_buffer<PairU8SpanDomainDispatcher>, PairU8SpanDomainDispatcher>::end(
                this as *mut __split_buffer_size_layout<
                    __split_buffer<PairU8SpanDomainDispatcher>,
                    PairU8SpanDomainDispatcher,
                >,
            );
        if __split_buffer_size_layout::<__split_buffer<PairU8SpanDomainDispatcher>, PairU8SpanDomainDispatcher>::__back_spare(this as *const __split_buffer_size_layout<__split_buffer<PairU8SpanDomainDispatcher>, PairU8SpanDomainDispatcher>) == 0 {
            if __split_buffer_size_layout::<__split_buffer<PairU8SpanDomainDispatcher>, PairU8SpanDomainDispatcher>::__front_spare(this as *const __split_buffer_size_layout<__split_buffer<PairU8SpanDomainDispatcher>, PairU8SpanDomainDispatcher>) > 0 {
                let mut d = __split_buffer_size_layout::<__split_buffer<PairU8SpanDomainDispatcher>, PairU8SpanDomainDispatcher>::__front_spare(this as *const __split_buffer_size_layout<__split_buffer<PairU8SpanDomainDispatcher>, PairU8SpanDomainDispatcher>) as isize;
                d = d.wrapping_add(1) / 2;
                end = move_u8(__split_buffer_size_layout::<__split_buffer<PairU8SpanDomainDispatcher>, PairU8SpanDomainDispatcher>::begin(this as *mut __split_buffer_size_layout<__split_buffer<PairU8SpanDomainDispatcher>, PairU8SpanDomainDispatcher>), end, __split_buffer_size_layout::<__split_buffer<PairU8SpanDomainDispatcher>, PairU8SpanDomainDispatcher>::begin(this as *mut __split_buffer_size_layout<__split_buffer<PairU8SpanDomainDispatcher>, PairU8SpanDomainDispatcher>).offset(d.wrapping_neg()));
                __split_buffer_size_layout::<__split_buffer<PairU8SpanDomainDispatcher>, PairU8SpanDomainDispatcher>::__set_valid_range(this as *mut __split_buffer_size_layout<__split_buffer<PairU8SpanDomainDispatcher>, PairU8SpanDomainDispatcher>, __split_buffer_size_layout::<__split_buffer<PairU8SpanDomainDispatcher>, PairU8SpanDomainDispatcher>::begin(this as *mut __split_buffer_size_layout<__split_buffer<PairU8SpanDomainDispatcher>, PairU8SpanDomainDispatcher>).offset(d.wrapping_neg()), end);
            } else {
                let c: usize = 2usize.wrapping_mul(__split_buffer_size_layout::<__split_buffer<PairU8SpanDomainDispatcher>, PairU8SpanDomainDispatcher>::capacity(this as *const __split_buffer_size_layout<__split_buffer<PairU8SpanDomainDispatcher>, PairU8SpanDomainDispatcher>)).max(1);
                rt::scoped!(Self, t = Self::new(c, c / 4, *__split_buffer_size_layout::<__split_buffer<PairU8SpanDomainDispatcher>, PairU8SpanDomainDispatcher>::__get_allocator(this as *mut __split_buffer_size_layout<__split_buffer<PairU8SpanDomainDispatcher>, PairU8SpanDomainDispatcher>)));
                Self::__construct_at_end_ptr_move_iterator(&raw mut t, move_iterator::<*mut PairU8SpanDomainDispatcher>::new(__split_buffer_size_layout::<__split_buffer<PairU8SpanDomainDispatcher>, PairU8SpanDomainDispatcher>::begin(this as *mut __split_buffer_size_layout<__split_buffer<PairU8SpanDomainDispatcher>, PairU8SpanDomainDispatcher>)), move_iterator::<*mut PairU8SpanDomainDispatcher>::new(end));
                __split_buffer_size_layout::<__split_buffer<PairU8SpanDomainDispatcher>, PairU8SpanDomainDispatcher>::__swap_without_allocator(this as *mut __split_buffer_size_layout<__split_buffer<PairU8SpanDomainDispatcher>, PairU8SpanDomainDispatcher>, &raw mut t.base);
            }
        }
        allocator_traits::<allocator<PairU8SpanDomainDispatcher>>::construct::<PairU8SpanDomainDispatcher, *mut PairU8SpanDomainDispatcher, (), false, (), (), false>(*__split_buffer_size_layout::<__split_buffer<PairU8SpanDomainDispatcher>, PairU8SpanDomainDispatcher>::__get_allocator(this as *mut __split_buffer_size_layout<__split_buffer<PairU8SpanDomainDispatcher>, PairU8SpanDomainDispatcher>), end, __args);
        end = end.add(1);
        __split_buffer_size_layout::<__split_buffer<PairU8SpanDomainDispatcher>, PairU8SpanDomainDispatcher>::__set_sentinel(this as *mut __split_buffer_size_layout<__split_buffer<PairU8SpanDomainDispatcher>, PairU8SpanDomainDispatcher>, end);
    }
}

#[cfg(feature = "libv8.so")]
#[path = "../../../embed/src/copies/lib/split_buffer.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
