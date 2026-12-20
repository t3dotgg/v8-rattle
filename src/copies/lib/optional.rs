//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__optional/comparison.h, third_party/libc++/src/include/__optional/make_optional.h, third_party/libc++/src/include/__optional/optional.h

use crate::imports::{__libcpp_verbose_abort, construct_move_unicode_string, destroy_13};
use crate::include::cppgc::common::{EmbedderStackState, StackStartScope};
use crate::include::cppgc::platform::AllocationSampler;
use crate::include::v8_isolate::IsolatePriority;
use crate::include::v8_microtask_queue::MicrotasksScope;
use crate::include::v8_script::CompatibilityCheckResult;
use crate::lib::functional::function_106;
use crate::lib::initializer_list::InitializerListSubgraphBaseVariable;
use crate::lib::memory::{
    UniquePtrDuration, UniquePtrInstant, UniquePtrParsedDate, UniquePtrParsedDateTime, UniquePtrParsedZonedDateTime,
    UniquePtrPlainDate, UniquePtrPlainDateTime, UniquePtrPlainMonthDay, UniquePtrPlainTime, UniquePtrPlainYearMonth,
    UniquePtrProvider, UniquePtrZonedDateTime, __construct_at_2, __construct_at_6, __construct_at_i8,
    __construct_at_ptr_10, __construct_at_ptr_16, __construct_at_ptr_19, __construct_at_ptr_ptr_4, __construct_at_u32,
    __construct_at_u8, __construct_at_vector_ref, shared_ptr, weak_ptr,
};
use crate::lib::optional::{
    OptionalAssembler, OptionalAssemblerAssertTypesReducer, OptionalAssemblerBlockInstrumentationReducer,
    OptionalAssemblerDataViewLoweringReducer, OptionalAssemblerDeadCodeEliminationReducerStackCheckLoweringReducer,
    OptionalAssemblerGraphVisitor, OptionalAssemblerIfElseCascadeToSwitchReducer,
    OptionalAssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer,
    OptionalAssemblerLateEscapeAnalysisReducerValueNumberingReducer,
    OptionalAssemblerLateLoadEliminationReducerMachineOptimizationReducer,
    OptionalAssemblerLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer,
    OptionalAssemblerLoopOptimizationReducer, OptionalAssemblerLoopPeelingReducerMachineOptimizationReducer,
    OptionalAssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer,
    OptionalAssemblerLoopStackCheckElisionReducerLoopUnrollingReducer,
    OptionalAssemblerMachineOptimizationReducerBranchEliminationReducer,
    OptionalAssemblerMachineOptimizationReducerMemoryOptimizationReducer,
    OptionalAssemblerMachineOptimizationReducerValueNumberingReducer, OptionalAssemblerMaglevAssertTypesReducer,
    OptionalAssemblerTypedOptimizationsReducer, OptionalAssemblerWasmInJSInliningReducer,
    OptionalAssemblerWasmLoadEliminationReducerWasmGCTypedOptimizationReducer,
    OptionalAssemblerWasmLoweringReducerMachineOptimizationReducer,
    OptionalAssemblerWasmLoweringReducerStringEscapeAnalysisReducer, OptionalAssemblerWasmRevecReducer,
    OptionalAssemblerWasmShuffleReducer, OptionalBlockState, OptionalBlockState_2, OptionalCopyAssignBaseFalse,
    OptionalCopyAssignBaseJitPageReference, OptionalCopyAssignBaseNativeModule,
    OptionalCopyAssignBaseStringBasicString, OptionalCopyBaseCheckedAllocationSampler, OptionalCopyBaseFlatContent,
    OptionalCopyBaseJitPageReferencePair, OptionalCopyBaseNativeModule, OptionalCopyBasePipelineState,
    OptionalCopyBaseRwxMemoryWriteScope, OptionalCopyBaseStringBasicString, OptionalCopyBaseUnicodeString,
    OptionalCopyBaseVariable, OptionalDestructBaseI32ZoneMap, OptionalDestructBaseJitPageReference,
    OptionalDestructBaseSubgraphBaseLabel, OptionalDestructBaseTrue, OptionalFn_20, OptionalI32ZoneMap,
    OptionalInternalScope, OptionalJitPageReference, OptionalMaybeObjectHandle, OptionalMoveAssignBaseFalse,
    OptionalMoveAssignBaseJitPageReference, OptionalMoveAssignBaseMutexGuard, OptionalMoveAssignBaseNativeModule,
    OptionalMoveAssignBasePendingSplice_2, OptionalMoveAssignBaseStringBasicString, OptionalMoveAssignBaseValueNode,
    OptionalMoveBaseAddressType, OptionalMoveBaseAllocationCounter, OptionalMoveBaseAllocationSpace,
    OptionalMoveBaseAllocationType, OptionalMoveBaseBailoutReason, OptionalMoveBaseBasicBlockRef,
    OptionalMoveBaseBinary, OptionalMoveBaseBool, OptionalMoveBaseBytecode, OptionalMoveBaseBytecodeOffsetIterator,
    OptionalMoveBaseBytecode_2, OptionalMoveBaseCheckedAllocationSampler, OptionalMoveBaseCodeKind,
    OptionalMoveBaseCollectionType, OptionalMoveBaseCompactionSpace, OptionalMoveBaseCompatibilityCheckResult,
    OptionalMoveBaseCompilationDependency, OptionalMoveBaseCompilationEnv, OptionalMoveBaseCompileLazyTimingScope,
    OptionalMoveBaseCpuFeature, OptionalMoveBaseCpuFeatureScope, OptionalMoveBaseDisableTemporaryObjectTracking,
    OptionalMoveBaseDisallowGarbageCollection, OptionalMoveBaseDisallowJavascriptExecution,
    OptionalMoveBaseDisallowSideEffectsInInterruptHandler, OptionalMoveBaseDurationUniquePtr,
    OptionalMoveBaseElementAccessInfo, OptionalMoveBaseElementOfImplCorpusType, OptionalMoveBaseElementsKind,
    OptionalMoveBaseEmbedderStackState, OptionalMoveBaseEmbedderStackStateOrigin,
    OptionalMoveBaseEmbedderStackStateScope, OptionalMoveBaseExceptionScope, OptionalMoveBaseF32,
    OptionalMoveBaseF32Vector, OptionalMoveBaseF64, OptionalMoveBaseF64Vector, OptionalMoveBaseFeedbackNexus,
    OptionalMoveBaseFlagsCondition, OptionalMoveBaseFlatContent, OptionalMoveBaseFnFunction_20,
    OptionalMoveBaseFnPairVector, OptionalMoveBaseFunctionId, OptionalMoveBaseGarbageCollector,
    OptionalMoveBaseGeneratorRecursionScope, OptionalMoveBaseGlobalSafepointScope, OptionalMoveBaseGraphComponent,
    OptionalMoveBaseHandlerTable, OptionalMoveBaseHeapEntryType, OptionalMoveBaseHeritageParsingScope,
    OptionalMoveBaseHoleCheckElisionScope, OptionalMoveBaseIgnoreLocalGCRequests, OptionalMoveBaseInstant,
    OptionalMoveBaseIsize, OptionalMoveBaseIsolatePriority, OptionalMoveBaseIsolateSafepointScope,
    OptionalMoveBaseJitPageReference, OptionalMoveBaseJitPageReferencePair, OptionalMoveBaseLinearAreaOriginalData,
    OptionalMoveBaseLoopInfo, OptionalMoveBaseLoopInvariantPropertyFilter, OptionalMoveBaseMaglevGraphLabellerScope,
    OptionalMoveBaseMaglevPhase, OptionalMoveBaseMainAllocator, OptionalMoveBaseMarkingWorklistsLocal,
    OptionalMoveBaseMemoryAnalyzer, OptionalMoveBaseMemoryChunkAllocationResult, OptionalMoveBaseMessageTemplate,
    OptionalMoveBaseMicrotasksScope, OptionalMoveBaseModuleWireBytes, OptionalMoveBaseNativeModule,
    OptionalMoveBaseNodeOriginTable, OptionalMoveBaseOFStream, OptionalMoveBaseOperator,
    OptionalMoveBaseOptionalTimedHistogramScope, OptionalMoveBaseOwnedRelativeTo, OptionalMoveBaseParkedMutexGuard,
    OptionalMoveBaseParsedDate, OptionalMoveBaseParsedDateTime, OptionalMoveBaseParsedZonedDateTime,
    OptionalMoveBasePipelineData, OptionalMoveBasePipelineState, OptionalMoveBasePlainDate,
    OptionalMoveBasePlainDateTime, OptionalMoveBasePlainMonthDay, OptionalMoveBasePlainTime,
    OptionalMoveBasePlainYearMonth, OptionalMoveBasePooledPage, OptionalMoveBasePooledVirtualMemory,
    OptionalMoveBaseProcessResult, OptionalMoveBaseProfilingMigrationObserver, OptionalMoveBaseProvider,
    OptionalMoveBaseRootIndex, OptionalMoveBaseRwxMemoryWriteScope, OptionalMoveBaseSafepointScope,
    OptionalMoveBaseSharedObjectConditionalSafePublishGuard, OptionalMoveBaseSideEffectCheckScope,
    OptionalMoveBaseStackStartScope, OptionalMoveBaseStdoutStream, OptionalMoveBaseString16,
    OptionalMoveBaseStringBasicString, OptionalMoveBaseSuppressDebug,
    OptionalMoveBaseSweepingOnMutatorThreadForGlobalHandlesScope, OptionalMoveBaseSweptPageState,
    OptionalMoveBaseTFDataAndPipeline, OptionalMoveBaseTimedHistogramScope, OptionalMoveBaseTraceFunctionExit,
    OptionalMoveBaseType_3, OptionalMoveBaseU32Vector, OptionalMoveBaseUCollationResult, OptionalMoveBaseUnicodeString,
    OptionalMoveBaseUnitValue, OptionalMoveBaseUnparkedScope, OptionalMoveBaseUseMap, OptionalMoveBaseUsizeOptional,
    OptionalMoveBaseUsizeVector_2, OptionalMoveBaseValueKind, OptionalMoveBaseValueNodePtr,
    OptionalMoveBaseValueNodePtrTupleIgnoreListCursor, OptionalMoveBaseValueType,
    OptionalMoveBaseVariablePairZoneVector, OptionalMoveBaseVariableProxy, OptionalMoveBaseVirtualMemory,
    OptionalMoveBaseWeakProcessingForGlobalHandlesScope, OptionalMoveBaseWorklistTarget, OptionalMoveBaseZone,
    OptionalMoveBaseZonedDateTime, OptionalMutexGuard, OptionalNativeModule, OptionalPendingSplice_2,
    OptionalRecursiveMutexGuard, OptionalStorageBaseAddressType, OptionalStorageBaseAllocationCounter,
    OptionalStorageBaseAllocationSpace, OptionalStorageBaseAllocationType, OptionalStorageBaseBailoutReason,
    OptionalStorageBaseBitVector, OptionalStorageBaseBool, OptionalStorageBaseBoolZoneList,
    OptionalStorageBaseBytecode, OptionalStorageBaseBytecodeOffsetIterator, OptionalStorageBaseBytecode_2,
    OptionalStorageBaseCheckedAllocationSampler, OptionalStorageBaseCodeKind, OptionalStorageBaseCollectionType,
    OptionalStorageBaseCompactionSpace, OptionalStorageBaseCompatibilityCheckResult,
    OptionalStorageBaseCompilationDependency, OptionalStorageBaseContextScope_2, OptionalStorageBaseCpuFeature,
    OptionalStorageBaseCpuFeatureScope, OptionalStorageBaseDisallowGarbageCollection,
    OptionalStorageBaseDisallowSandboxAccess, OptionalStorageBaseElementOfImplCorpusType,
    OptionalStorageBaseElementsKind, OptionalStorageBaseEmbedderStackState,
    OptionalStorageBaseEmbedderStackStateOrigin, OptionalStorageBaseF32, OptionalStorageBaseF64,
    OptionalStorageBaseFeedbackNexus, OptionalStorageBaseFeedbackSource, OptionalStorageBaseFlagsCondition,
    OptionalStorageBaseFlatContent, OptionalStorageBaseFnPairVector, OptionalStorageBaseFreezeCacheState,
    OptionalStorageBaseFunctionId, OptionalStorageBaseGCCycle, OptionalStorageBaseGarbageCollector,
    OptionalStorageBaseGlobalSafepointScope, OptionalStorageBaseGraphComponent, OptionalStorageBaseHandlerTable,
    OptionalStorageBaseHeapEntryType, OptionalStorageBaseI32ZoneMap, OptionalStorageBaseIsize,
    OptionalStorageBaseIsolatePriority, OptionalStorageBaseIsolateSafepointScope,
    OptionalStorageBaseJitPageReferencePair, OptionalStorageBaseLinearAreaOriginalData,
    OptionalStorageBaseLoopInvariantPropertyFilter, OptionalStorageBaseMaglevGraphLabellerScope,
    OptionalStorageBaseMaglevPhase, OptionalStorageBaseMainAllocator, OptionalStorageBaseMarkingWorklistsLocal,
    OptionalStorageBaseMaybeObjectHandle, OptionalStorageBaseMemoryAnalyzer,
    OptionalStorageBaseMemoryChunkAllocationResult, OptionalStorageBaseMessageTemplate,
    OptionalStorageBaseModuleWireBytes, OptionalStorageBaseMutexGuard, OptionalStorageBaseNativeModule,
    OptionalStorageBaseNodeOriginTable, OptionalStorageBaseOFStream, OptionalStorageBaseOpIndex,
    OptionalStorageBaseOperator, OptionalStorageBaseOptionalTimedHistogramScope, OptionalStorageBaseParkedMutexGuard,
    OptionalStorageBasePartialDate, OptionalStorageBasePendingSplice_2, OptionalStorageBasePipelineData,
    OptionalStorageBasePipelineState, OptionalStorageBaseProcessResult, OptionalStorageBaseRandomNumberGenerator,
    OptionalStorageBaseRootIndex, OptionalStorageBaseRwxMemoryWriteScope, OptionalStorageBaseSafepointScope,
    OptionalStorageBaseSegmentedTableSegmentCompactionResult,
    OptionalStorageBaseSharedObjectConditionalSafePublishGuard, OptionalStorageBaseStackStartScope,
    OptionalStorageBaseStdoutStream, OptionalStorageBaseString16, OptionalStorageBaseStringBasicString,
    OptionalStorageBaseStringView, OptionalStorageBaseSubgraphBaseLabel,
    OptionalStorageBaseSweepingOnMutatorThreadForGlobalHandlesScope, OptionalStorageBaseTFDataAndPipeline,
    OptionalStorageBaseTimedHistogramScope, OptionalStorageBaseTraceFunctionExit, OptionalStorageBaseTuple,
    OptionalStorageBaseType_3, OptionalStorageBaseU16FastJsonStringifier, OptionalStorageBaseU8,
    OptionalStorageBaseU8ZoneVector, OptionalStorageBaseUCollationResult, OptionalStorageBaseUnicodeString,
    OptionalStorageBaseUnit, OptionalStorageBaseUnitOptional, OptionalStorageBaseUnitValue,
    OptionalStorageBaseUnitValueOptional, OptionalStorageBaseUseMap, OptionalStorageBaseUsizeOptional,
    OptionalStorageBaseValueKind, OptionalStorageBaseValueNodePtr,
    OptionalStorageBaseValueNodePtrTupleIgnoreListCursor, OptionalStorageBaseValueType,
    OptionalStorageBaseVariablePairZoneVector, OptionalStorageBaseVariableProxy, OptionalStorageBaseVirtualMemory,
    OptionalStorageBaseWasmCompilationUnit, OptionalStorageBaseWeakProcessingForGlobalHandlesScope,
    OptionalStorageBaseWord32V, OptionalStorageBaseWorklistTarget, OptionalStorageBaseWriteBarrierPromise,
    OptionalStorageBaseZone, OptionalStringBasicString, OptionalStringView, OptionalSubgraphBaseLabel,
    OptionalU16FastJsonStringifier, OptionalU8ZoneVector, OptionalVMStateGC, OptionalValueNode,
    OptionalWasmWrapperHandle, OptionalWord32, OptionalWriteBarrierPromise, __optional_copy_assign_base,
    __optional_copy_base, __optional_destruct_base, __optional_move_assign_base, __throw_bad_optional_access_2,
    nullopt_t, optional, optional_2,
};
use crate::lib::span::span;
use crate::lib::string::basic_string;
use crate::lib::third_party::icu::source::common::unicode::unistr::UnicodeString;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::OwnedRelativeTo::OwnedRelativeTo;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::PartialDate::PartialDate;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::Unit::{
    Unit, UnitValue,
};
use crate::lib::tuple::tuple_5;
use crate::lib::utility::{IN_PLACE, PairFn_5, PairSegmentedTableSegmentCompactionResult, in_place_t, pair};
use crate::lib::vector::{
    VectorElementOfImplCorpusTypeAllocator, VectorF32Allocator, VectorF64Allocator, VectorFnPairAllocator_4,
    VectorU32Allocator,
};
use crate::lib::x86_64_linux_gnu::bits::types::struct_FILE::IOFILE;
use crate::opaque::IsNewGenerationTag;
use crate::src::ast::ast::VariableProxy;
use crate::src::ast::scopes::{HeritageParsingScope, Scope};
use crate::src::base::platform::mutex::{LockGuard, Mutex};
use crate::src::base::platform::platform::StackSlot;
use crate::src::base::small_vector::SmallVector;
use crate::src::base::strong_alias::StrongAlias;
use crate::src::base::utils::random_number_generator::RandomNumberGenerator;
use crate::src::base::vector::ConstVector;
use crate::src::baseline::bytecode_offset_iterator::BytecodeOffsetIterator;
use crate::src::codegen::assembler::{AssemblerBase, AssemblerOptions, CpuFeatureScope};
use crate::src::codegen::bailout_reason::BailoutReason;
use crate::src::codegen::cpu_features::CpuFeature;
use crate::src::codegen::handler_table::HandlerTable;
use crate::src::codegen::optimized_compilation_info::OptimizedCompilationInfo;
use crate::src::common::assert_scope::{
    DisallowJavascriptExecution, DisallowSideEffectsInInterruptHandler, PerThreadAssertScopeEmpty,
};
use crate::src::common::code_memory_access::{JitPageReference, RwxMemoryWriteScope};
use crate::src::common::globals::{AllocationSpace, AllocationType, CompactionSpaceKind, Executability, GarbageCollector};
use crate::src::common::message_template::MessageTemplate;
use crate::src::compiler::access_info::ElementAccessInfo;
use crate::src::compiler::backend::instruction_codes::FlagsCondition;
use crate::src::compiler::compilation_dependencies::{CompilationDependency, FieldConstnessDependency};
use crate::src::compiler::feedback_source::FeedbackSource;
use crate::src::compiler::machine_operator::{
    StorePairkCompressedPointerkCompressedNoWriteBarrierOperator,
    StorePairkCompressedPointerkCompressedPointerNoWriteBarrierOperator,
    StorePairkCompressedPointerkTaggedNoWriteBarrierOperator,
    StorePairkCompressedPointerkTaggedPointerNoWriteBarrierOperator,
    StorePairkCompressedPointerkTaggedSignedNoWriteBarrierOperator,
    StorePairkCompressedPointerkWord32NoWriteBarrierOperator, StorePairkCompressedkCompressedNoWriteBarrierOperator,
    StorePairkCompressedkCompressedPointerNoWriteBarrierOperator, StorePairkCompressedkTaggedNoWriteBarrierOperator,
    StorePairkCompressedkTaggedPointerNoWriteBarrierOperator, StorePairkCompressedkTaggedSignedNoWriteBarrierOperator,
    StorePairkCompressedkWord32NoWriteBarrierOperator, StorePairkTaggedPointerkCompressedNoWriteBarrierOperator,
    StorePairkTaggedPointerkCompressedPointerNoWriteBarrierOperator,
    StorePairkTaggedPointerkTaggedNoWriteBarrierOperator, StorePairkTaggedPointerkTaggedPointerNoWriteBarrierOperator,
    StorePairkTaggedPointerkTaggedSignedNoWriteBarrierOperator, StorePairkTaggedPointerkWord32NoWriteBarrierOperator,
    StorePairkTaggedSignedkCompressedNoWriteBarrierOperator,
    StorePairkTaggedSignedkCompressedPointerNoWriteBarrierOperator,
    StorePairkTaggedSignedkTaggedNoWriteBarrierOperator, StorePairkTaggedSignedkTaggedPointerNoWriteBarrierOperator,
    StorePairkTaggedSignedkTaggedSignedNoWriteBarrierOperator, StorePairkTaggedSignedkWord32NoWriteBarrierOperator,
    StorePairkTaggedkCompressedNoWriteBarrierOperator, StorePairkTaggedkCompressedPointerNoWriteBarrierOperator,
    StorePairkTaggedkTaggedNoWriteBarrierOperator, StorePairkTaggedkTaggedPointerNoWriteBarrierOperator,
    StorePairkTaggedkTaggedSignedNoWriteBarrierOperator, StorePairkTaggedkWord32NoWriteBarrierOperator,
    StorePairkWord32kCompressedNoWriteBarrierOperator, StorePairkWord32kCompressedPointerNoWriteBarrierOperator,
    StorePairkWord32kTaggedNoWriteBarrierOperator, StorePairkWord32kTaggedPointerNoWriteBarrierOperator,
    StorePairkWord32kTaggedSignedNoWriteBarrierOperator, StorePairkWord32kWord32NoWriteBarrierOperator,
    StorePairkWord64kWord64NoWriteBarrierOperator,
};
use crate::src::compiler::node_origin_table::NodeOriginTable;
use crate::src::compiler::operator::Operator;
use crate::src::compiler::pipeline::{CodeAssemblerTurboshaftCompilationJob, PipelineState, TFDataAndPipeline};
use crate::src::compiler::turbofan_graph::TFGraph;
use crate::src::compiler::turbofan_types::Type;
use crate::src::compiler::turboshaft::types;
use crate::src::compiler::turboshaft::graph::Graph;
use crate::src::compiler::turboshaft::index::{OpIndex, V, WordWithBits};
use crate::src::compiler::turboshaft::memory_optimization_reducer::{AllocationFolding, MemoryAnalyzer};
use crate::src::compiler::turboshaft::phase::{GraphComponent, PipelineData, TurboshaftPipelineKind};
use crate::src::compiler::turboshaft::types::FloatType;
use crate::src::compiler::turboshaft::use_map::UseMap;
use crate::src::compiler::turboshaft::zone_with_name::ZoneWithName;
use crate::src::compiler::zone_stats::ZoneStats;
use crate::src::copies::base::small_vector::INLINE_SIZE_8;
use crate::src::copies::lib::memory::{
    __construct_at_allocation_type, __construct_at_bool_bool_flag_value_ref, __construct_at_bool_bool_ptr,
    __construct_at_bytecode_array, __construct_at_f64, __construct_at_global_safepoint_for_shared_space_isolate_tag,
    __construct_at_global_safepoint_scope, __construct_at_graph_component, __construct_at_handler_table,
    __construct_at_i32_zone_map_ptr, __construct_at_i8_array, __construct_at_isolate_ptr_ref_timed_histogram_scope,
    __construct_at_isolate_safepoint_scope, __construct_at_maglev_graph_labeller_scope,
    __construct_at_marking_worklists_local, __construct_at_mutex, __construct_at_mutex_guard,
    __construct_at_no_validation_tag, __construct_at_node_origin_table, __construct_at_of_stream,
    __construct_at_old_space, __construct_at_op_index, __construct_at_random_number_generator_i32,
    __construct_at_random_number_generator_isize, __construct_at_scope, __construct_at_stack_start_scope,
    __construct_at_string_view, __construct_at_subgraph_base_label, __construct_at_tf_data_and_pipeline,
    __construct_at_timed_histogram_scope, __construct_at_turboshaft_pipeline_kind,
    __construct_at_unit_value_optional_ptr, __construct_at_unit_value_ptr, __construct_at_usize_ptr_i32,
    __construct_at_usize_ptr_u32, __construct_at_variable, __construct_at_weak_processing_for_global_handles_scope,
    __construct_at_zone_bit_vector, __construct_at_zone_bool, __construct_at_zone_use_map,
};
use crate::src::debug::debug::{DisableTemporaryObjectTracking, SuppressDebug};
use crate::src::debug::debug_interface::SideEffectCheckScope;
use crate::src::execution::isolate::{ExceptionScope, Isolate};
use crate::src::execution::local_isolate::LocalIsolate;
use crate::src::flags::flags::FlagValue;
use crate::src::handles::handles::Handle;
use crate::src::handles::maybe_handles::MaybeObjectHandle;
use crate::src::handles::traced_handles::TracedHandles;
use crate::src::heap::allocation_observer::AllocationCounter;
use crate::src::heap::cppgc_internal::heap_base::{CheckedAllocationSampler, HeapBase};
use crate::src::heap::cppgc_internal::heap_config::CollectionType;
use crate::src::heap::cppgc_internal::metric_recorder::GCCycle;
use crate::src::heap::cppgc_internal::sweeper::SweptPageState;
use crate::src::heap::cppgc_js::cpp_heap::{
    SweepingOnMutatorThreadForGlobalHandlesScope, WeakProcessingForGlobalHandlesScope,
};
use crate::src::heap::heap::{EmbedderStackStateOrigin, EmbedderStackStateScope, Heap, IgnoreLocalGCRequests};
use crate::src::heap::linear_allocation_area::LinearAllocationArea;
use crate::src::heap::local_heap::LocalHeap;
use crate::src::heap::main_allocator::{InGCTag, LinearAreaOriginalData, MainAllocator};
use crate::src::heap::mark_compact::ProfilingMigrationObserver;
use crate::src::heap::marking::WorklistTarget;
use crate::src::heap::marking_worklist::{MarkingWorklists, MarkingWorklistsLocal};
use crate::src::heap::memory_allocator::MemoryChunkAllocationResult;
use crate::src::heap::memory_pool::{PooledPage, PooledVirtualMemory};
use crate::src::heap::new_spaces::NewSpace;
use crate::src::heap::paged_spaces::{CompactionSpace, DestinationHeap, OldSpace};
use crate::src::heap::parked_scope::{ParkedMutexGuard, UnparkedScope};
use crate::src::heap::safepoint::{
    GlobalSafepointForSharedSpaceIsolateTag, GlobalSafepointScope, IsolateSafepointScope, SafepointScope,
};
use crate::src::heap::spaces::SpaceWithLinearArea;
use crate::src::inspector::string_16::String16;
use crate::src::inspector::string_util::Binary;
use crate::src::interpreter::bytecode_generator::{BytecodeGenerator, HoleCheckElisionScope};
use crate::src::interpreter::bytecode_register::Register;
use crate::src::interpreter::bytecodes::Bytecode;
use crate::src::json::json_stringifier::FastJsonStringifier;
use crate::src::logging::counters::TimedHistogram;
use crate::src::logging::counters_scopes::{
    OptionalTimedHistogramScope, OptionalTimedHistogramScopeMode, TimedHistogramScope,
};
use crate::src::maglev::maglev_graph_builder::{MaglevGraphBuilder, MaglevSubGraphBuilder};
use crate::src::maglev::maglev_graph_labeller::{MaglevGraphLabeller, MaglevGraphLabellerScope};
use crate::src::maglev::maglev_graph_optimizer::MaglevGraphOptimizer;
use crate::src::maglev::maglev_graph_processor::ProcessResult;
use crate::src::maglev::maglev_interpreter_frame_state::LoopEffects;
use crate::src::maglev::maglev_ir::{BasicBlockRef, Float64Constant, ValueNode};
use crate::src::maglev::maglev_known_node_aspects::{
    IgnoreListCursorValueNode, KnownNodeAspects, LoopInvariantPropertyFilter,
};
use crate::src::maglev::maglev_loop_peeler::MaglevLoopPeelerLoopInfo;
use crate::src::maglev::maglev_phase::MaglevPhase;
use crate::src::maglev::maglev_reducer::{LabelForTrackingInterpreterFrameState, PendingSplice, SubgraphBaseLabel};
use crate::src::objects::bytecode_array::BytecodeArray;
use crate::src::objects::code_kind::CodeKind;
use crate::src::objects::elements_kind::ElementsKind;
use crate::src::objects::feedback_vector::{FeedbackNexus, FeedbackVector};
use crate::src::objects::fixed_primitive_array::TrustedByteArray;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::instruction_stream::WriteBarrierPromise;
use crate::src::objects::objects::SharedObjectConditionalSafePublishGuard;
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::string::FlatContent;
use crate::src::objects::tagged::Tagged;
use crate::src::profiler::heap_snapshot_generator::HeapEntryType;
use crate::src::regexp::regexp_bytecodes;
use crate::src::roots::roots::RootIndex;
use crate::src::runtime::runtime::FunctionId;
use crate::src::sandbox::compactible_external_entity_table::CompactionResult;
use crate::src::sandbox::external_pointer_table::ExternalPointerTableEntry;
use crate::src::sandbox::hardware_support::DisallowSandboxAccess;
use crate::src::sandbox::segmented_table::SegmentedTableSegment;
use crate::src::utils::allocation::VirtualMemory;
use crate::src::utils::ostreams::{OFStream, StdoutStream};
use crate::src::utils::utils::FeedbackSlot;
use crate::src::wasm::baseline::liftoff_assembler::{FreezeCacheState, LiftoffAssembler};
use crate::src::wasm::baseline::liftoff_compiler::{LiftoffCompiler, TraceFunctionExit};
use crate::src::wasm::compilation_environment::CompilationEnv;
use crate::src::wasm::function_body_decoder_impl::WasmFullDecoderLiftoffCompiler;
use crate::src::wasm::function_compiler::WasmCompilationUnit;
use crate::src::wasm::fuzzing::random_module_generation::GeneratorRecursionScope;
use crate::src::wasm::module_compiler::CompileLazyTimingScope;
use crate::src::wasm::value_type::{IndependentHeapType, IndependentValueType, ValueKind, ValueType};
use crate::src::wasm::wasm_code_manager::NativeModule;
use crate::src::wasm::wasm_module::{AddressType, ModuleWireBytes};
use crate::src::zone::accounting_allocator::AccountingAllocator;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::{ZoneMapLess, ZoneSet, ZoneSetValueNode, ZoneVector, ZoneVectorVariable};
use rt::offset_of;

// [optional.relops] Relational operators

#[inline]
pub unsafe fn eq_bool(__x: *const optional<bool>, __y: *const optional<bool>) -> bool {
    if (*__x).to_bool() != (*__y).to_bool() {
        return false;
    }
    if !(*__x).to_bool() {
        return true;
    }
    *optional::<bool>::deref(__x) == *optional::<bool>::deref(__y)
}

#[inline]
pub unsafe fn eq_atomic_memory_order(__x: *const optional<u8>, __y: *const optional<u8>) -> bool {
    if (*__x).to_bool() != (*__y).to_bool() {
        return false;
    }
    if !(*__x).to_bool() {
        return true;
    }
    *optional::<u8>::deref(__x) == *optional::<u8>::deref(__y)
}

#[inline]
pub unsafe fn eq_type(__x: *const optional<Type>, __y: *const optional<Type>) -> bool {
    if (*__x).to_bool() != (*__y).to_bool() {
        return false;
    }
    if !(*__x).to_bool() {
        return true;
    }
    (*optional::<Type>::deref(__x)).eq(*optional::<Type>::deref(__y))
}

#[inline]
pub unsafe fn ne_bool(__x: *const optional<bool>, __y: *const optional<bool>) -> bool {
    if (*__x).to_bool() != (*__y).to_bool() {
        return true;
    }
    if !(*__x).to_bool() {
        return false;
    }
    *optional::<bool>::deref(__x) != *optional::<bool>::deref(__y)
}

#[inline]
pub unsafe fn ne_u32(__x: *const optional<u32>, __y: *const optional<u32>) -> bool {
    if (*__x).to_bool() != (*__y).to_bool() {
        return true;
    }
    if !(*__x).to_bool() {
        return false;
    }
    *optional::<u32>::deref(__x) != *optional::<u32>::deref(__y)
}

// [optional.comp.with.t] Comparison with T

#[inline]
pub unsafe fn eq_v_i32(__x: *const optional<i32>, __v: *const i32) -> bool {
    if (*__x).base.base.base.base.base.has_value() {
        return *optional::<i32>::deref(__x) == *__v;
    }
    false
}

#[inline]
pub unsafe fn eq_v_unit(__x: *const optional<Unit>, __v: *const Unit) -> bool {
    if (*__x).base.base.base.base.base.has_value() {
        return (*optional::<Unit>::deref(__x)).to_unit_value() == (*__v).to_unit_value();
    }
    false
}

#[inline]
pub unsafe fn eq_v_unit_value(__x: *const optional<Unit>, __v: *const UnitValue) -> bool {
    if (*__x).base.base.base.base.base.has_value() {
        return (*optional::<Unit>::deref(__x)).to_unit_value() == *__v;
    }
    false
}

#[inline]
pub unsafe fn eq_v_isolate_priority(__x: *const optional<IsolatePriority>, __v: *const IsolatePriority) -> bool {
    if (*__x).base.base.base.base.base.has_value() {
        return *optional::<IsolatePriority>::deref(__x) == *__v;
    }
    false
}

#[inline]
pub unsafe fn eq_v_code_kind(__x: *const optional<CodeKind>, __v: *const CodeKind) -> bool {
    if (*__x).base.base.base.base.base.has_value() {
        return *optional::<CodeKind>::deref(__x) == *__v;
    }
    false
}

#[inline]
pub unsafe fn eq_v_garbage_collector(__x: *const optional<GarbageCollector>, __v: *const GarbageCollector) -> bool {
    if (*__x).base.base.base.base.base.has_value() {
        return *optional::<GarbageCollector>::deref(__x) == *__v;
    }
    false
}

#[inline]
pub unsafe fn eq_i32(__v: *const i32, __x: *const optional<i32>) -> bool {
    if (*__x).base.base.base.base.base.has_value() {
        return *__v == *optional::<i32>::deref(__x);
    }
    false
}

#[inline]
pub unsafe fn ne_v_bool(__x: *const optional<bool>, __v: *const bool) -> bool {
    if (*__x).base.base.base.base.base.has_value() {
        return *optional::<bool>::deref(__x) != *__v;
    }
    true
}

#[inline]
pub unsafe fn ne_v_code_kind(__x: *const optional<CodeKind>, __v: *const CodeKind) -> bool {
    if (*__x).base.base.base.base.base.has_value() {
        return *optional::<CodeKind>::deref(__x) != *__v;
    }
    true
}

#[inline]
pub unsafe fn ne_v_embedder_stack_state_origin(
    __x: *const optional<EmbedderStackStateOrigin>,
    __v: *const EmbedderStackStateOrigin,
) -> bool {
    if (*__x).base.base.base.base.base.has_value() {
        return *optional::<EmbedderStackStateOrigin>::deref(__x) != *__v;
    }
    true
}

#[inline]
pub unsafe fn ne_i32(__v: *const i32, __x: *const optional<i32>) -> bool {
    if (*__x).base.base.base.base.base.has_value() {
        return *__v != *optional::<i32>::deref(__x);
    }
    true
}

#[inline]
pub unsafe fn lt_isize(__x: *const optional<isize>, __v: *const i32) -> bool {
    if (*__x).base.base.base.base.base.has_value() {
        return *optional::<isize>::deref(__x) < *__v as isize;
    }
    true
}

#[inline]
pub unsafe fn lt_usize(__x: *const optional<usize>, __v: *const usize) -> bool {
    if (*__x).base.base.base.base.base.has_value() {
        return *optional::<usize>::deref(__x) < *__v;
    }
    true
}

#[inline]
pub unsafe fn le(__x: *const optional<isize>, __v: *const i32) -> bool {
    if (*__x).base.base.base.base.base.has_value() {
        return *optional::<isize>::deref(__x) <= *__v as isize;
    }
    true
}

#[inline]
pub unsafe fn ge_isize(__x: *const optional<isize>, __v: *const i32) -> bool {
    if (*__x).base.base.base.base.base.has_value() {
        return *optional::<isize>::deref(__x) >= *__v as isize;
    }
    false
}

#[inline]
pub unsafe fn ge_code_kind(__x: *const optional<CodeKind>, __v: *const CodeKind) -> bool {
    if (*__x).base.base.base.base.base.has_value() {
        return *optional::<CodeKind>::deref(__x) as u8 >= *__v as u8;
    }
    false
}

#[inline]
pub unsafe fn make_optional(ret: *mut OptionalStringBasicString, __v: *mut basic_string<i8>) {
    OptionalStringBasicString::construct_from_v(ret, __v);
}

impl __optional_destruct_base<UnicodeString> {
    #[inline]
    pub unsafe fn destroy_unicode_string(this: *mut Self) {
        if (*this).__engaged {
            destroy_13(&raw mut (*this).__val);
        }
    }

    #[inline]
    pub unsafe fn construct_with_in_place_t_unicode_string(
        this: *mut Self,
        p1: in_place_t,
        __args: *mut UnicodeString,
    ) {
        construct_move_unicode_string(&raw mut (*this).__val, __args);
        (*this).__engaged = true;
    }
}

impl OptionalDestructBaseJitPageReference {
    #[inline]
    pub unsafe fn destroy_jit_page_reference(this: *mut Self) {
        if (*this).__engaged {
            pair::<JitPageReference, JitPageReference>::destroy_6(&raw mut (*this).__val);
        }
    }
}

impl __optional_destruct_base<CheckedAllocationSampler> {
    #[inline]
    pub unsafe fn with_in_place_t_heap_base(
        p1: in_place_t,
        __args: *mut HeapBase,
        __args_3: *mut AllocationSampler,
    ) -> Self {
        Self { __val: CheckedAllocationSampler::new(__args, __args_3), __engaged: true }
    }
}

impl __optional_destruct_base<weak_ptr<NativeModule>> {
    #[inline]
    pub unsafe fn with_in_place_t_native_module(p1: in_place_t, __args: shared_ptr<NativeModule>) -> Self {
        Self { __val: weak_ptr::<NativeModule>::from_shared_ptr(__args), __engaged: true }
    }
}

impl __optional_destruct_base<RwxMemoryWriteScope> {
    #[inline]
    pub unsafe fn with_in_place_t_i8(p1: in_place_t, __args: *const [i8; 22]) -> Self {
        Self { __val: RwxMemoryWriteScope::new(__args as *const i8), __engaged: true }
    }
}

impl __optional_destruct_base<FlatContent> {
    #[inline]
    pub unsafe fn with_in_place_t_flat_content(p1: in_place_t, __args: *mut FlatContent) -> Self {
        Self { __val: *__args, __engaged: true }
    }
}

impl __optional_destruct_base<PipelineState> {
    #[inline]
    pub unsafe fn construct_with_in_place_t_isolate(
        this: *mut Self,
        p1: in_place_t,
        __args: *mut Isolate,
        __args_3: Handle<SharedFunctionInfo>,
        __args_4: *mut OptimizedCompilationInfo,
        __args_5: *mut ZoneStats,
    ) {
        PipelineState::construct(&raw mut (*this).__val, __args, __args_3, __args_4, __args_5);
        (*this).__engaged = true;
    }
}

impl OptionalDestructBaseTrue<bool> {
    #[inline]
    pub unsafe fn new_bool() -> Self { Self { __val: false, __engaged: false } }

    #[inline]
    pub unsafe fn with_in_place_t_bool_ptr_ref(p1: in_place_t, __args: *const bool) -> Self {
        Self { __val: !__args.is_null(), __engaged: true }
    }

    #[inline]
    pub unsafe fn with_in_place_t_i32(p1: in_place_t, __args: i32) -> Self {
        Self { __val: __args != 0, __engaged: true }
    }
}

impl OptionalDestructBaseTrue<EmbedderStackState> {
    #[inline]
    pub unsafe fn new_embedder_stack_state() -> Self {
        Self { __val: EmbedderStackState::MayContainHeapPointers, __engaged: false }
    }
}

impl OptionalDestructBaseTrue<CollectionType> {
    #[inline]
    pub unsafe fn new_collection_type() -> Self { Self { __val: CollectionType::Minor, __engaged: false } }
}

impl OptionalDestructBaseTrue<f64> {
    #[inline]
    pub unsafe fn new_f64() -> Self { Self { __val: 0.0, __engaged: false } }

    #[inline]
    pub unsafe fn with_in_place_t_i32(p1: in_place_t, __args: i32) -> Self {
        Self { __val: __args as f64, __engaged: true }
    }
}

impl OptionalDestructBaseTrue<f32> {
    #[inline]
    pub unsafe fn new_f32() -> Self { Self { __val: 0.0, __engaged: false } }
}

impl OptionalDestructBaseTrue<isize> {
    #[inline]
    pub unsafe fn new_isize() -> Self { Self { __val: 0, __engaged: false } }
}

impl OptionalDestructBaseTrue<IsolatePriority> {
    #[inline]
    pub unsafe fn new_isolate_priority() -> Self { Self { __val: IsolatePriority::BestEffort, __engaged: false } }
}

impl OptionalDestructBaseTrue<CompatibilityCheckResult> {
    #[inline]
    pub unsafe fn new_compatibility_check_result() -> Self {
        Self { __val: CompatibilityCheckResult::Success, __engaged: false }
    }
}

impl OptionalDestructBaseTrue<AllocationSpace> {
    #[inline]
    pub unsafe fn new_allocation_space() -> Self { Self { __val: AllocationSpace::RO_SPACE, __engaged: false } }
}

impl OptionalDestructBaseTrue<AllocationType> {
    #[inline]
    pub unsafe fn new_allocation_type() -> Self { Self { __val: AllocationType::Young, __engaged: false } }
}

impl OptionalDestructBaseTrue<BailoutReason> {
    #[inline]
    pub unsafe fn new_bailout_reason() -> Self { Self { __val: BailoutReason::NoReason, __engaged: false } }
}

impl OptionalDestructBaseTrue<CodeKind> {
    #[inline]
    pub unsafe fn new_code_kind() -> Self { Self { __val: CodeKind::BYTECODE_HANDLER, __engaged: false } }
}

impl OptionalDestructBaseTrue<CpuFeature> {
    #[inline]
    pub unsafe fn new_cpu_feature() -> Self { Self { __val: CpuFeature::SSE4_2, __engaged: false } }
}

impl OptionalDestructBaseTrue<ElementsKind> {
    #[inline]
    pub unsafe fn new_elements_kind() -> Self { Self { __val: ElementsKind::PACKED_SMI_ELEMENTS, __engaged: false } }
}

impl OptionalDestructBaseTrue<EmbedderStackStateOrigin> {
    #[inline]
    pub unsafe fn new_embedder_stack_state_origin() -> Self {
        Self { __val: EmbedderStackStateOrigin::ImplicitThroughTask, __engaged: false }
    }
}

impl OptionalDestructBaseTrue<GarbageCollector> {
    #[inline]
    pub unsafe fn new_garbage_collector() -> Self { Self { __val: GarbageCollector::SCAVENGER, __engaged: false } }
}

impl OptionalDestructBaseTrue<HeapEntryType> {
    #[inline]
    pub unsafe fn new_heap_entry_type() -> Self { Self { __val: HeapEntryType::Hidden, __engaged: false } }
}

impl OptionalDestructBaseTrue<WorklistTarget> {
    #[inline]
    pub unsafe fn new_worklist_target() -> Self { Self { __val: WorklistTarget::Regular, __engaged: false } }
}

impl OptionalDestructBaseTrue<MessageTemplate> {
    #[inline]
    pub unsafe fn new_message_template() -> Self { Self { __val: MessageTemplate::None, __engaged: false } }
}

impl OptionalDestructBaseTrue<RootIndex> {
    #[inline]
    pub unsafe fn new_root_index() -> Self { Self { __val: RootIndex::UndefinedValue, __engaged: false } }
}

impl OptionalDestructBaseTrue<FunctionId> {
    #[inline]
    pub unsafe fn new_function_id() -> Self { Self { __val: FunctionId::DebugBreakOnBytecode, __engaged: false } }
}

impl OptionalDestructBaseTrue<FlagsCondition> {
    #[inline]
    pub unsafe fn new_flags_condition() -> Self { Self { __val: FlagsCondition::Equal, __engaged: false } }
}

impl OptionalDestructBaseTrue<Bytecode> {
    #[inline]
    pub unsafe fn new_bytecode() -> Self { Self { __val: Bytecode::Wide, __engaged: false } }
}

impl OptionalDestructBaseTrue<MaglevPhase> {
    #[inline]
    pub unsafe fn new_maglev_phase() -> Self { Self { __val: MaglevPhase::None, __engaged: false } }
}

impl OptionalDestructBaseTrue<ProcessResult> {
    #[inline]
    pub unsafe fn new_process_result() -> Self { Self { __val: ProcessResult::Continue, __engaged: false } }
}

impl OptionalDestructBaseTrue<regexp_bytecodes::Bytecode> {
    #[inline]
    pub unsafe fn new_bytecode() -> Self { Self { __val: regexp_bytecodes::Bytecode::Break, __engaged: false } }
}

impl OptionalDestructBaseTrue<AddressType> {
    #[inline]
    pub unsafe fn new_address_type() -> Self { Self { __val: AddressType::I32, __engaged: false } }
}

impl OptionalDestructBaseTrue<ValueKind> {
    #[inline]
    pub unsafe fn new_value_kind() -> Self { Self { __val: ValueKind::Void, __engaged: false } }
}

impl OptionalDestructBaseTrue<*const CompilationDependency> {
    #[inline]
    pub unsafe fn with_in_place_t_field_constness_dependency(
        p1: in_place_t,
        __args: *mut FieldConstnessDependency,
    ) -> Self {
        Self { __val: __args as *const CompilationDependency, __engaged: true }
    }
}

impl OptionalDestructBaseTrue<*const Operator> {
    #[inline]
    pub unsafe fn with_in_place_t_store_pairk_compressed_pointerk_compressed_no_write_barrier_operator(
        p1: in_place_t,
        __args: *const StorePairkCompressedPointerkCompressedNoWriteBarrierOperator,
    ) -> Self {
        Self { __val: &raw const (*__args).base.base.base, __engaged: true }
    }

    #[inline]
    pub unsafe fn with_in_place_t_store_pairk_compressed_pointerk_compressed_pointer_no_write_barrier_operator(
        p1: in_place_t,
        __args: *const StorePairkCompressedPointerkCompressedPointerNoWriteBarrierOperator,
    ) -> Self {
        Self { __val: &raw const (*__args).base.base.base, __engaged: true }
    }

    #[inline]
    pub unsafe fn with_in_place_t_store_pairk_compressed_pointerk_tagged_no_write_barrier_operator(
        p1: in_place_t,
        __args: *const StorePairkCompressedPointerkTaggedNoWriteBarrierOperator,
    ) -> Self {
        Self { __val: &raw const (*__args).base.base.base, __engaged: true }
    }

    #[inline]
    pub unsafe fn with_in_place_t_store_pairk_compressed_pointerk_tagged_pointer_no_write_barrier_operator(
        p1: in_place_t,
        __args: *const StorePairkCompressedPointerkTaggedPointerNoWriteBarrierOperator,
    ) -> Self {
        Self { __val: &raw const (*__args).base.base.base, __engaged: true }
    }

    #[inline]
    pub unsafe fn with_in_place_t_store_pairk_compressed_pointerk_tagged_signed_no_write_barrier_operator(
        p1: in_place_t,
        __args: *const StorePairkCompressedPointerkTaggedSignedNoWriteBarrierOperator,
    ) -> Self {
        Self { __val: &raw const (*__args).base.base.base, __engaged: true }
    }

    #[inline]
    pub unsafe fn with_in_place_t_store_pairk_compressed_pointerk_word32_no_write_barrier_operator(
        p1: in_place_t,
        __args: *const StorePairkCompressedPointerkWord32NoWriteBarrierOperator,
    ) -> Self {
        Self { __val: &raw const (*__args).base.base.base, __engaged: true }
    }

    #[inline]
    pub unsafe fn with_in_place_t_store_pairk_compressedk_compressed_no_write_barrier_operator(
        p1: in_place_t,
        __args: *const StorePairkCompressedkCompressedNoWriteBarrierOperator,
    ) -> Self {
        Self { __val: &raw const (*__args).base.base.base, __engaged: true }
    }

    #[inline]
    pub unsafe fn with_in_place_t_store_pairk_compressedk_compressed_pointer_no_write_barrier_operator(
        p1: in_place_t,
        __args: *const StorePairkCompressedkCompressedPointerNoWriteBarrierOperator,
    ) -> Self {
        Self { __val: &raw const (*__args).base.base.base, __engaged: true }
    }

    #[inline]
    pub unsafe fn with_in_place_t_store_pairk_compressedk_tagged_no_write_barrier_operator(
        p1: in_place_t,
        __args: *const StorePairkCompressedkTaggedNoWriteBarrierOperator,
    ) -> Self {
        Self { __val: &raw const (*__args).base.base.base, __engaged: true }
    }

    #[inline]
    pub unsafe fn with_in_place_t_store_pairk_compressedk_tagged_pointer_no_write_barrier_operator(
        p1: in_place_t,
        __args: *const StorePairkCompressedkTaggedPointerNoWriteBarrierOperator,
    ) -> Self {
        Self { __val: &raw const (*__args).base.base.base, __engaged: true }
    }

    #[inline]
    pub unsafe fn with_in_place_t_store_pairk_compressedk_tagged_signed_no_write_barrier_operator(
        p1: in_place_t,
        __args: *const StorePairkCompressedkTaggedSignedNoWriteBarrierOperator,
    ) -> Self {
        Self { __val: &raw const (*__args).base.base.base, __engaged: true }
    }

    #[inline]
    pub unsafe fn with_in_place_t_store_pairk_compressedk_word32_no_write_barrier_operator(
        p1: in_place_t,
        __args: *const StorePairkCompressedkWord32NoWriteBarrierOperator,
    ) -> Self {
        Self { __val: &raw const (*__args).base.base.base, __engaged: true }
    }

    #[inline]
    pub unsafe fn with_in_place_t_store_pairk_tagged_pointerk_compressed_no_write_barrier_operator(
        p1: in_place_t,
        __args: *const StorePairkTaggedPointerkCompressedNoWriteBarrierOperator,
    ) -> Self {
        Self { __val: &raw const (*__args).base.base.base, __engaged: true }
    }

    #[inline]
    pub unsafe fn with_in_place_t_store_pairk_tagged_pointerk_compressed_pointer_no_write_barrier_operator(
        p1: in_place_t,
        __args: *const StorePairkTaggedPointerkCompressedPointerNoWriteBarrierOperator,
    ) -> Self {
        Self { __val: &raw const (*__args).base.base.base, __engaged: true }
    }

    #[inline]
    pub unsafe fn with_in_place_t_store_pairk_tagged_pointerk_tagged_no_write_barrier_operator(
        p1: in_place_t,
        __args: *const StorePairkTaggedPointerkTaggedNoWriteBarrierOperator,
    ) -> Self {
        Self { __val: &raw const (*__args).base.base.base, __engaged: true }
    }

    #[inline]
    pub unsafe fn with_in_place_t_store_pairk_tagged_pointerk_tagged_pointer_no_write_barrier_operator(
        p1: in_place_t,
        __args: *const StorePairkTaggedPointerkTaggedPointerNoWriteBarrierOperator,
    ) -> Self {
        Self { __val: &raw const (*__args).base.base.base, __engaged: true }
    }

    #[inline]
    pub unsafe fn with_in_place_t_store_pairk_tagged_pointerk_tagged_signed_no_write_barrier_operator(
        p1: in_place_t,
        __args: *const StorePairkTaggedPointerkTaggedSignedNoWriteBarrierOperator,
    ) -> Self {
        Self { __val: &raw const (*__args).base.base.base, __engaged: true }
    }

    #[inline]
    pub unsafe fn with_in_place_t_store_pairk_tagged_pointerk_word32_no_write_barrier_operator(
        p1: in_place_t,
        __args: *const StorePairkTaggedPointerkWord32NoWriteBarrierOperator,
    ) -> Self {
        Self { __val: &raw const (*__args).base.base.base, __engaged: true }
    }

    #[inline]
    pub unsafe fn with_in_place_t_store_pairk_tagged_signedk_compressed_no_write_barrier_operator(
        p1: in_place_t,
        __args: *const StorePairkTaggedSignedkCompressedNoWriteBarrierOperator,
    ) -> Self {
        Self { __val: &raw const (*__args).base.base.base, __engaged: true }
    }

    #[inline]
    pub unsafe fn with_in_place_t_store_pairk_tagged_signedk_compressed_pointer_no_write_barrier_operator(
        p1: in_place_t,
        __args: *const StorePairkTaggedSignedkCompressedPointerNoWriteBarrierOperator,
    ) -> Self {
        Self { __val: &raw const (*__args).base.base.base, __engaged: true }
    }

    #[inline]
    pub unsafe fn with_in_place_t_store_pairk_tagged_signedk_tagged_no_write_barrier_operator(
        p1: in_place_t,
        __args: *const StorePairkTaggedSignedkTaggedNoWriteBarrierOperator,
    ) -> Self {
        Self { __val: &raw const (*__args).base.base.base, __engaged: true }
    }

    #[inline]
    pub unsafe fn with_in_place_t_store_pairk_tagged_signedk_tagged_pointer_no_write_barrier_operator(
        p1: in_place_t,
        __args: *const StorePairkTaggedSignedkTaggedPointerNoWriteBarrierOperator,
    ) -> Self {
        Self { __val: &raw const (*__args).base.base.base, __engaged: true }
    }

    #[inline]
    pub unsafe fn with_in_place_t_store_pairk_tagged_signedk_tagged_signed_no_write_barrier_operator(
        p1: in_place_t,
        __args: *const StorePairkTaggedSignedkTaggedSignedNoWriteBarrierOperator,
    ) -> Self {
        Self { __val: &raw const (*__args).base.base.base, __engaged: true }
    }

    #[inline]
    pub unsafe fn with_in_place_t_store_pairk_tagged_signedk_word32_no_write_barrier_operator(
        p1: in_place_t,
        __args: *const StorePairkTaggedSignedkWord32NoWriteBarrierOperator,
    ) -> Self {
        Self { __val: &raw const (*__args).base.base.base, __engaged: true }
    }

    #[inline]
    pub unsafe fn with_in_place_t_store_pairk_taggedk_compressed_no_write_barrier_operator(
        p1: in_place_t,
        __args: *const StorePairkTaggedkCompressedNoWriteBarrierOperator,
    ) -> Self {
        Self { __val: &raw const (*__args).base.base.base, __engaged: true }
    }

    #[inline]
    pub unsafe fn with_in_place_t_store_pairk_taggedk_compressed_pointer_no_write_barrier_operator(
        p1: in_place_t,
        __args: *const StorePairkTaggedkCompressedPointerNoWriteBarrierOperator,
    ) -> Self {
        Self { __val: &raw const (*__args).base.base.base, __engaged: true }
    }

    #[inline]
    pub unsafe fn with_in_place_t_store_pairk_taggedk_tagged_no_write_barrier_operator(
        p1: in_place_t,
        __args: *const StorePairkTaggedkTaggedNoWriteBarrierOperator,
    ) -> Self {
        Self { __val: &raw const (*__args).base.base.base, __engaged: true }
    }

    #[inline]
    pub unsafe fn with_in_place_t_store_pairk_taggedk_tagged_pointer_no_write_barrier_operator(
        p1: in_place_t,
        __args: *const StorePairkTaggedkTaggedPointerNoWriteBarrierOperator,
    ) -> Self {
        Self { __val: &raw const (*__args).base.base.base, __engaged: true }
    }

    #[inline]
    pub unsafe fn with_in_place_t_store_pairk_taggedk_tagged_signed_no_write_barrier_operator(
        p1: in_place_t,
        __args: *const StorePairkTaggedkTaggedSignedNoWriteBarrierOperator,
    ) -> Self {
        Self { __val: &raw const (*__args).base.base.base, __engaged: true }
    }

    #[inline]
    pub unsafe fn with_in_place_t_store_pairk_taggedk_word32_no_write_barrier_operator(
        p1: in_place_t,
        __args: *const StorePairkTaggedkWord32NoWriteBarrierOperator,
    ) -> Self {
        Self { __val: &raw const (*__args).base.base.base, __engaged: true }
    }

    #[inline]
    pub unsafe fn with_in_place_t_store_pairk_word32k_compressed_no_write_barrier_operator(
        p1: in_place_t,
        __args: *const StorePairkWord32kCompressedNoWriteBarrierOperator,
    ) -> Self {
        Self { __val: &raw const (*__args).base.base.base, __engaged: true }
    }

    #[inline]
    pub unsafe fn with_in_place_t_store_pairk_word32k_compressed_pointer_no_write_barrier_operator(
        p1: in_place_t,
        __args: *const StorePairkWord32kCompressedPointerNoWriteBarrierOperator,
    ) -> Self {
        Self { __val: &raw const (*__args).base.base.base, __engaged: true }
    }

    #[inline]
    pub unsafe fn with_in_place_t_store_pairk_word32k_tagged_no_write_barrier_operator(
        p1: in_place_t,
        __args: *const StorePairkWord32kTaggedNoWriteBarrierOperator,
    ) -> Self {
        Self { __val: &raw const (*__args).base.base.base, __engaged: true }
    }

    #[inline]
    pub unsafe fn with_in_place_t_store_pairk_word32k_tagged_pointer_no_write_barrier_operator(
        p1: in_place_t,
        __args: *const StorePairkWord32kTaggedPointerNoWriteBarrierOperator,
    ) -> Self {
        Self { __val: &raw const (*__args).base.base.base, __engaged: true }
    }

    #[inline]
    pub unsafe fn with_in_place_t_store_pairk_word32k_tagged_signed_no_write_barrier_operator(
        p1: in_place_t,
        __args: *const StorePairkWord32kTaggedSignedNoWriteBarrierOperator,
    ) -> Self {
        Self { __val: &raw const (*__args).base.base.base, __engaged: true }
    }

    #[inline]
    pub unsafe fn with_in_place_t_store_pairk_word32k_word32_no_write_barrier_operator(
        p1: in_place_t,
        __args: *const StorePairkWord32kWord32NoWriteBarrierOperator,
    ) -> Self {
        Self { __val: &raw const (*__args).base.base.base, __engaged: true }
    }

    #[inline]
    pub unsafe fn with_in_place_t_store_pairk_word64k_word64_no_write_barrier_operator(
        p1: in_place_t,
        __args: *const StorePairkWord64kWord64NoWriteBarrierOperator,
    ) -> Self {
        Self { __val: &raw const (*__args).base.base.base, __engaged: true }
    }
}

impl OptionalDestructBaseTrue<i32> {
    #[inline]
    pub unsafe fn with_in_place_t_u32(p1: in_place_t, __args: u32) -> Self {
        Self { __val: __args as i32, __engaged: true }
    }
}

impl OptionalDestructBaseTrue<optional<usize>> {
    #[inline]
    pub unsafe fn with_in_place_t_usize_ref(p1: in_place_t, __args: usize) -> Self {
        Self { __val: optional::<usize>::from_v_ref(__args), __engaged: true }
    }
}

impl OptionalDestructBaseTrue<u32> {
    #[inline]
    pub unsafe fn with_in_place_t_i32(p1: in_place_t, __args: i32) -> Self {
        Self { __val: __args as u32, __engaged: true }
    }

    #[inline]
    pub unsafe fn with_in_place_t_usize(p1: in_place_t, __args: usize) -> Self {
        Self { __val: __args as u32, __engaged: true }
    }
}

impl OptionalDestructBaseTrue<usize> {
    #[inline]
    pub unsafe fn with_in_place_t_f64(p1: in_place_t, __args: f64) -> Self {
        Self { __val: rt::f64_to_usize(__args), __engaged: true }
    }

    #[inline]
    pub unsafe fn with_in_place_t_isize(p1: in_place_t, __args: isize) -> Self {
        Self { __val: __args as usize, __engaged: true }
    }

    #[inline]
    pub unsafe fn with_in_place_t_u32(p1: in_place_t, __args: u32) -> Self {
        Self { __val: __args as usize, __engaged: true }
    }
}

impl OptionalDestructBaseTrue<PerThreadAssertScopeEmpty<false>> {
    #[inline]
    pub unsafe fn with_in_place_t_disallow_garbage_collection(p1: in_place_t) -> Self {
        Self { __val: PerThreadAssertScopeEmpty::<false>::new(), __engaged: true }
    }
}

impl OptionalDestructBaseTrue<*mut VariableProxy> {
    #[inline]
    pub unsafe fn with_in_place_t_mutrtcvoid(p1: in_place_t, __args: *mut *mut rt::c_void) -> Self {
        Self { __val: std::ptr::null_mut::<VariableProxy>(), __engaged: true }
    }
}

impl OptionalDestructBaseTrue<types::Type> {
    #[inline]
    pub unsafe fn with_in_place_t_float64_type(p1: in_place_t, __args: *mut FloatType<64>) -> Self {
        Self { __val: (*__args).base, __engaged: true }
    }
}

impl OptionalDestructBaseTrue<BasicBlockRef> {
    #[inline]
    pub unsafe fn construct_with_in_place_t(this: *mut Self, p1: in_place_t, __args: *mut BasicBlockRef) {
        BasicBlockRef::construct(&raw mut (*this).__val, __args);
        (*this).__engaged = true;
    }
}

impl OptionalDestructBaseTrue<*mut ValueNode> {
    #[inline]
    pub unsafe fn with_in_place_t_float64_constant(p1: in_place_t, __args: *mut Float64Constant) -> Self {
        Self { __val: &raw mut (*__args).base.base.base.base, __engaged: true }
    }
}

impl OptionalDestructBaseTrue<ModuleWireBytes> {
    #[inline]
    pub unsafe fn with_in_place_t_u8(p1: in_place_t, __args: span<u8, *const u8>) -> Self {
        Self { __val: ModuleWireBytes::new(ConstVector::<u8>::from_span(__args)), __engaged: true }
    }
}

impl OptionalDestructBaseTrue<ValueType> {
    #[inline]
    pub unsafe fn with_in_place_t_independent_heap_type(p1: in_place_t, __args: IndependentHeapType) -> Self {
        Self { __val: __args.base.to_value_type(), __engaged: true }
    }

    #[inline]
    pub unsafe fn with_in_place_t_independent_value_type(p1: in_place_t, __args: IndependentValueType) -> Self {
        Self { __val: __args.to_value_type(), __engaged: true }
    }
}

impl OptionalStorageBaseBool {
    #[inline]
    pub unsafe fn with_in_place_t_and__bool_ptr_ref(p1: in_place_t, p2: *const bool) -> Self {
        Self {
            base: OptionalDestructBaseTrue::<bool>::with_in_place_t_bool_ptr_ref(p1, p2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and__i32(p1: in_place_t, p2: i32) -> Self {
        Self { base: OptionalDestructBaseTrue::<bool>::with_in_place_t_i32(p1, p2), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn new_bool() -> Self {
        Self { base: OptionalDestructBaseTrue::<bool>::new_bool(), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn __construct_bool(this: *mut Self) {
        __construct_at_bool_bool_ptr(&raw mut (*this).base.__val);
        (*this).base.__engaged = true;
    }

    #[inline]
    pub unsafe fn __construct_bool_flag_value_ref(this: *mut Self, __args: FlagValue<bool>) {
        __construct_at_bool_bool_flag_value_ref(&raw mut (*this).base.__val, __args);
        (*this).base.__engaged = true;
    }
}

impl OptionalStorageBaseCompilationDependency {
    #[inline]
    pub unsafe fn with_in_place_t_and_field_constness_dependency(
        p1: in_place_t,
        p2: *mut FieldConstnessDependency,
    ) -> Self {
        Self {
            base: OptionalDestructBaseTrue::<*const CompilationDependency>::with_in_place_t_field_constness_dependency(
                p1, p2,
            ),
            _of: std::marker::PhantomData,
        }
    }
}

impl OptionalStorageBaseOperator {
    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_compressed_pointerk_compressed_no_write_barrier_operator(
        p1: in_place_t,
        p2: *const StorePairkCompressedPointerkCompressedNoWriteBarrierOperator,
    ) -> Self {
        Self { base: OptionalDestructBaseTrue::<*const Operator>::with_in_place_t_store_pairk_compressed_pointerk_compressed_no_write_barrier_operator(p1, p2), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_compressedk_compressed_no_write_barrier_operator(
        p1: in_place_t,
        p2: *const StorePairkCompressedkCompressedNoWriteBarrierOperator,
    ) -> Self {
        Self { base: OptionalDestructBaseTrue::<*const Operator>::with_in_place_t_store_pairk_compressedk_compressed_no_write_barrier_operator(p1, p2), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_compressed_pointerk_tagged_no_write_barrier_operator(
        p1: in_place_t,
        p2: *const StorePairkCompressedPointerkTaggedNoWriteBarrierOperator,
    ) -> Self {
        Self { base: OptionalDestructBaseTrue::<*const Operator>::with_in_place_t_store_pairk_compressed_pointerk_tagged_no_write_barrier_operator(p1, p2), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_word32k_tagged_pointer_no_write_barrier_operator(
        p1: in_place_t,
        p2: *const StorePairkWord32kTaggedPointerNoWriteBarrierOperator,
    ) -> Self {
        Self { base: OptionalDestructBaseTrue::<*const Operator>::with_in_place_t_store_pairk_word32k_tagged_pointer_no_write_barrier_operator(p1, p2), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_taggedk_tagged_no_write_barrier_operator(
        p1: in_place_t,
        p2: *const StorePairkTaggedkTaggedNoWriteBarrierOperator,
    ) -> Self {
        Self { base: OptionalDestructBaseTrue::<*const Operator>::with_in_place_t_store_pairk_taggedk_tagged_no_write_barrier_operator(p1, p2), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_compressed_pointerk_compressed_pointer_no_write_barrier_operator(
        p1: in_place_t,
        p2: *const StorePairkCompressedPointerkCompressedPointerNoWriteBarrierOperator,
    ) -> Self {
        Self { base: OptionalDestructBaseTrue::<*const Operator>::with_in_place_t_store_pairk_compressed_pointerk_compressed_pointer_no_write_barrier_operator(p1, p2), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_tagged_pointerk_compressed_no_write_barrier_operator(
        p1: in_place_t,
        p2: *const StorePairkTaggedPointerkCompressedNoWriteBarrierOperator,
    ) -> Self {
        Self { base: OptionalDestructBaseTrue::<*const Operator>::with_in_place_t_store_pairk_tagged_pointerk_compressed_no_write_barrier_operator(p1, p2), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_compressed_pointerk_tagged_signed_no_write_barrier_operator(
        p1: in_place_t,
        p2: *const StorePairkCompressedPointerkTaggedSignedNoWriteBarrierOperator,
    ) -> Self {
        Self { base: OptionalDestructBaseTrue::<*const Operator>::with_in_place_t_store_pairk_compressed_pointerk_tagged_signed_no_write_barrier_operator(p1, p2), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_compressedk_tagged_no_write_barrier_operator(
        p1: in_place_t,
        p2: *const StorePairkCompressedkTaggedNoWriteBarrierOperator,
    ) -> Self {
        Self { base: OptionalDestructBaseTrue::<*const Operator>::with_in_place_t_store_pairk_compressedk_tagged_no_write_barrier_operator(p1, p2), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_compressed_pointerk_word32_no_write_barrier_operator(
        p1: in_place_t,
        p2: *const StorePairkCompressedPointerkWord32NoWriteBarrierOperator,
    ) -> Self {
        Self { base: OptionalDestructBaseTrue::<*const Operator>::with_in_place_t_store_pairk_compressed_pointerk_word32_no_write_barrier_operator(p1, p2), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_compressedk_compressed_pointer_no_write_barrier_operator(
        p1: in_place_t,
        p2: *const StorePairkCompressedkCompressedPointerNoWriteBarrierOperator,
    ) -> Self {
        Self { base: OptionalDestructBaseTrue::<*const Operator>::with_in_place_t_store_pairk_compressedk_compressed_pointer_no_write_barrier_operator(p1, p2), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_tagged_signedk_tagged_pointer_no_write_barrier_operator(
        p1: in_place_t,
        p2: *const StorePairkTaggedSignedkTaggedPointerNoWriteBarrierOperator,
    ) -> Self {
        Self { base: OptionalDestructBaseTrue::<*const Operator>::with_in_place_t_store_pairk_tagged_signedk_tagged_pointer_no_write_barrier_operator(p1, p2), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_taggedk_compressed_pointer_no_write_barrier_operator(
        p1: in_place_t,
        p2: *const StorePairkTaggedkCompressedPointerNoWriteBarrierOperator,
    ) -> Self {
        Self { base: OptionalDestructBaseTrue::<*const Operator>::with_in_place_t_store_pairk_taggedk_compressed_pointer_no_write_barrier_operator(p1, p2), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_tagged_signedk_tagged_signed_no_write_barrier_operator(
        p1: in_place_t,
        p2: *const StorePairkTaggedSignedkTaggedSignedNoWriteBarrierOperator,
    ) -> Self {
        Self { base: OptionalDestructBaseTrue::<*const Operator>::with_in_place_t_store_pairk_tagged_signedk_tagged_signed_no_write_barrier_operator(p1, p2), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_word32k_compressed_pointer_no_write_barrier_operator(
        p1: in_place_t,
        p2: *const StorePairkWord32kCompressedPointerNoWriteBarrierOperator,
    ) -> Self {
        Self { base: OptionalDestructBaseTrue::<*const Operator>::with_in_place_t_store_pairk_word32k_compressed_pointer_no_write_barrier_operator(p1, p2), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_tagged_signedk_word32_no_write_barrier_operator(
        p1: in_place_t,
        p2: *const StorePairkTaggedSignedkWord32NoWriteBarrierOperator,
    ) -> Self {
        Self { base: OptionalDestructBaseTrue::<*const Operator>::with_in_place_t_store_pairk_tagged_signedk_word32_no_write_barrier_operator(p1, p2), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_taggedk_tagged_signed_no_write_barrier_operator(
        p1: in_place_t,
        p2: *const StorePairkTaggedkTaggedSignedNoWriteBarrierOperator,
    ) -> Self {
        Self { base: OptionalDestructBaseTrue::<*const Operator>::with_in_place_t_store_pairk_taggedk_tagged_signed_no_write_barrier_operator(p1, p2), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_word32k_tagged_signed_no_write_barrier_operator(
        p1: in_place_t,
        p2: *const StorePairkWord32kTaggedSignedNoWriteBarrierOperator,
    ) -> Self {
        Self { base: OptionalDestructBaseTrue::<*const Operator>::with_in_place_t_store_pairk_word32k_tagged_signed_no_write_barrier_operator(p1, p2), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_taggedk_word32_no_write_barrier_operator(
        p1: in_place_t,
        p2: *const StorePairkTaggedkWord32NoWriteBarrierOperator,
    ) -> Self {
        Self { base: OptionalDestructBaseTrue::<*const Operator>::with_in_place_t_store_pairk_taggedk_word32_no_write_barrier_operator(p1, p2), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_tagged_pointerk_compressed_pointer_no_write_barrier_operator(
        p1: in_place_t,
        p2: *const StorePairkTaggedPointerkCompressedPointerNoWriteBarrierOperator,
    ) -> Self {
        Self { base: OptionalDestructBaseTrue::<*const Operator>::with_in_place_t_store_pairk_tagged_pointerk_compressed_pointer_no_write_barrier_operator(p1, p2), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_word64k_word64_no_write_barrier_operator(
        p1: in_place_t,
        p2: *const StorePairkWord64kWord64NoWriteBarrierOperator,
    ) -> Self {
        Self { base: OptionalDestructBaseTrue::<*const Operator>::with_in_place_t_store_pairk_word64k_word64_no_write_barrier_operator(p1, p2), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_word32k_tagged_no_write_barrier_operator(
        p1: in_place_t,
        p2: *const StorePairkWord32kTaggedNoWriteBarrierOperator,
    ) -> Self {
        Self { base: OptionalDestructBaseTrue::<*const Operator>::with_in_place_t_store_pairk_word32k_tagged_no_write_barrier_operator(p1, p2), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_compressedk_tagged_pointer_no_write_barrier_operator(
        p1: in_place_t,
        p2: *const StorePairkCompressedkTaggedPointerNoWriteBarrierOperator,
    ) -> Self {
        Self { base: OptionalDestructBaseTrue::<*const Operator>::with_in_place_t_store_pairk_compressedk_tagged_pointer_no_write_barrier_operator(p1, p2), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_tagged_signedk_compressed_pointer_no_write_barrier_operator(
        p1: in_place_t,
        p2: *const StorePairkTaggedSignedkCompressedPointerNoWriteBarrierOperator,
    ) -> Self {
        Self { base: OptionalDestructBaseTrue::<*const Operator>::with_in_place_t_store_pairk_tagged_signedk_compressed_pointer_no_write_barrier_operator(p1, p2), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_word32k_word32_no_write_barrier_operator(
        p1: in_place_t,
        p2: *const StorePairkWord32kWord32NoWriteBarrierOperator,
    ) -> Self {
        Self { base: OptionalDestructBaseTrue::<*const Operator>::with_in_place_t_store_pairk_word32k_word32_no_write_barrier_operator(p1, p2), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_compressedk_tagged_signed_no_write_barrier_operator(
        p1: in_place_t,
        p2: *const StorePairkCompressedkTaggedSignedNoWriteBarrierOperator,
    ) -> Self {
        Self { base: OptionalDestructBaseTrue::<*const Operator>::with_in_place_t_store_pairk_compressedk_tagged_signed_no_write_barrier_operator(p1, p2), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_tagged_pointerk_word32_no_write_barrier_operator(
        p1: in_place_t,
        p2: *const StorePairkTaggedPointerkWord32NoWriteBarrierOperator,
    ) -> Self {
        Self { base: OptionalDestructBaseTrue::<*const Operator>::with_in_place_t_store_pairk_tagged_pointerk_word32_no_write_barrier_operator(p1, p2), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_tagged_pointerk_tagged_no_write_barrier_operator(
        p1: in_place_t,
        p2: *const StorePairkTaggedPointerkTaggedNoWriteBarrierOperator,
    ) -> Self {
        Self { base: OptionalDestructBaseTrue::<*const Operator>::with_in_place_t_store_pairk_tagged_pointerk_tagged_no_write_barrier_operator(p1, p2), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_compressedk_word32_no_write_barrier_operator(
        p1: in_place_t,
        p2: *const StorePairkCompressedkWord32NoWriteBarrierOperator,
    ) -> Self {
        Self { base: OptionalDestructBaseTrue::<*const Operator>::with_in_place_t_store_pairk_compressedk_word32_no_write_barrier_operator(p1, p2), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_tagged_pointerk_tagged_signed_no_write_barrier_operator(
        p1: in_place_t,
        p2: *const StorePairkTaggedPointerkTaggedSignedNoWriteBarrierOperator,
    ) -> Self {
        Self { base: OptionalDestructBaseTrue::<*const Operator>::with_in_place_t_store_pairk_tagged_pointerk_tagged_signed_no_write_barrier_operator(p1, p2), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_compressed_pointerk_tagged_pointer_no_write_barrier_operator(
        p1: in_place_t,
        p2: *const StorePairkCompressedPointerkTaggedPointerNoWriteBarrierOperator,
    ) -> Self {
        Self { base: OptionalDestructBaseTrue::<*const Operator>::with_in_place_t_store_pairk_compressed_pointerk_tagged_pointer_no_write_barrier_operator(p1, p2), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_tagged_signedk_compressed_no_write_barrier_operator(
        p1: in_place_t,
        p2: *const StorePairkTaggedSignedkCompressedNoWriteBarrierOperator,
    ) -> Self {
        Self { base: OptionalDestructBaseTrue::<*const Operator>::with_in_place_t_store_pairk_tagged_signedk_compressed_no_write_barrier_operator(p1, p2), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_word32k_compressed_no_write_barrier_operator(
        p1: in_place_t,
        p2: *const StorePairkWord32kCompressedNoWriteBarrierOperator,
    ) -> Self {
        Self { base: OptionalDestructBaseTrue::<*const Operator>::with_in_place_t_store_pairk_word32k_compressed_no_write_barrier_operator(p1, p2), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_tagged_signedk_tagged_no_write_barrier_operator(
        p1: in_place_t,
        p2: *const StorePairkTaggedSignedkTaggedNoWriteBarrierOperator,
    ) -> Self {
        Self { base: OptionalDestructBaseTrue::<*const Operator>::with_in_place_t_store_pairk_tagged_signedk_tagged_no_write_barrier_operator(p1, p2), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_taggedk_tagged_pointer_no_write_barrier_operator(
        p1: in_place_t,
        p2: *const StorePairkTaggedkTaggedPointerNoWriteBarrierOperator,
    ) -> Self {
        Self { base: OptionalDestructBaseTrue::<*const Operator>::with_in_place_t_store_pairk_taggedk_tagged_pointer_no_write_barrier_operator(p1, p2), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_tagged_pointerk_tagged_pointer_no_write_barrier_operator(
        p1: in_place_t,
        p2: *const StorePairkTaggedPointerkTaggedPointerNoWriteBarrierOperator,
    ) -> Self {
        Self { base: OptionalDestructBaseTrue::<*const Operator>::with_in_place_t_store_pairk_tagged_pointerk_tagged_pointer_no_write_barrier_operator(p1, p2), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_taggedk_compressed_no_write_barrier_operator(
        p1: in_place_t,
        p2: *const StorePairkTaggedkCompressedNoWriteBarrierOperator,
    ) -> Self {
        Self { base: OptionalDestructBaseTrue::<*const Operator>::with_in_place_t_store_pairk_taggedk_compressed_no_write_barrier_operator(p1, p2), _of: std::marker::PhantomData }
    }
}

impl OptionalStorageBaseEmbedderStackState {
    #[inline]
    pub unsafe fn new_embedder_stack_state() -> Self {
        Self {
            base: OptionalDestructBaseTrue::<EmbedderStackState>::new_embedder_stack_state(),
            _of: std::marker::PhantomData,
        }
    }
}

impl OptionalStorageBaseCheckedAllocationSampler {
    #[inline]
    pub unsafe fn with_in_place_t_and_heap_base(p1: in_place_t, p2: *mut HeapBase, p3: *mut AllocationSampler) -> Self {
        Self {
            base: __optional_destruct_base::<CheckedAllocationSampler>::with_in_place_t_heap_base(p1, p2, p3),
            _of: std::marker::PhantomData,
        }
    }
}

impl OptionalStorageBaseCollectionType {
    #[inline]
    pub unsafe fn new_collection_type() -> Self {
        Self { base: OptionalDestructBaseTrue::<CollectionType>::new_collection_type(), _of: std::marker::PhantomData }
    }
}

impl OptionalStorageBaseF64 {
    #[inline]
    pub unsafe fn with_in_place_t_and__i32(p1: in_place_t, p2: i32) -> Self {
        Self { base: OptionalDestructBaseTrue::<f64>::with_in_place_t_i32(p1, p2), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn new_f64() -> Self {
        Self { base: OptionalDestructBaseTrue::<f64>::new_f64(), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn __construct_i32(this: *mut Self, __args: i32) {
        __construct_at_f64(&raw mut (*this).base.__val, __args);
        (*this).base.__engaged = true;
    }
}

impl OptionalStorageBaseF32 {
    #[inline]
    pub unsafe fn new_f32() -> Self {
        Self { base: OptionalDestructBaseTrue::<f32>::new_f32(), _of: std::marker::PhantomData }
    }
}

impl OptionalStorageBaseUnicodeString {
    #[inline]
    pub unsafe fn construct_with_in_place_t_2(this: *mut Self, p1: in_place_t, p2: *mut UnicodeString) {
        __optional_destruct_base::<UnicodeString>::construct_with_in_place_t_unicode_string(
            this as *mut __optional_destruct_base<UnicodeString>,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn destroy_unicode_string(this: *mut Self) {
        __optional_destruct_base::<UnicodeString>::destroy_unicode_string(
            this as *mut __optional_destruct_base<UnicodeString>,
        );
    }
}

impl OptionalStorageBaseUCollationResult {
    #[inline]
    pub unsafe fn with_in_place_t_and__u32(p1: in_place_t, p2: u32) -> Self {
        Self { base: OptionalDestructBaseTrue::<i32>::with_in_place_t_u32(p1, p2), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn __construct_from_u_collation_result(this: *mut Self, __opt: *mut optional<i32>) {
        if (*__opt).base.base.base.base.base.has_value() {
            Self::__construct(
                this,
                *OptionalStorageBaseUCollationResult::__get_4(__opt as *mut OptionalStorageBaseUCollationResult),
            );
        }
    }
}

impl OptionalStorageBaseIsize {
    #[inline]
    pub unsafe fn new_isize() -> Self {
        Self { base: OptionalDestructBaseTrue::<isize>::new_isize(), _of: std::marker::PhantomData }
    }
}

impl OptionalStorageBaseUsizeOptional {
    #[inline]
    pub unsafe fn with_in_place_t_and__in_place_t(p1: in_place_t, p2: usize) -> Self {
        Self {
            base: OptionalDestructBaseTrue::<optional<usize>>::with_in_place_t_usize_ref(p1, p2),
            _of: std::marker::PhantomData,
        }
    }
}

impl OptionalStorageBaseJitPageReferencePair {
    #[inline]
    pub unsafe fn destroy_jit_page_reference(this: *mut Self) {
        OptionalDestructBaseJitPageReference::destroy_jit_page_reference(
            this as *mut OptionalDestructBaseJitPageReference,
        );
    }
}

impl OptionalStorageBaseNativeModule {
    #[inline]
    pub unsafe fn with_in_place_t_and__in_place_t(p1: in_place_t, p2: shared_ptr<NativeModule>) -> Self {
        Self {
            base: __optional_destruct_base::<weak_ptr<NativeModule>>::with_in_place_t_native_module(p1, p2),
            _of: std::marker::PhantomData,
        }
    }
}

impl OptionalStorageBaseUnitValue {
    #[inline]
    pub unsafe fn with_in_place_t_and__i32(p1: in_place_t, p2: i32) -> Self {
        Self { base: OptionalDestructBaseTrue::<u32>::with_in_place_t_i32(p1, p2), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and__usize(p1: in_place_t, p2: usize) -> Self {
        Self { base: OptionalDestructBaseTrue::<u32>::with_in_place_t_usize(p1, p2), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn __construct_unit(this: *mut Self, __args: Unit) {
        __construct_at_unit_value_ptr(&raw mut (*this).base.__val, __args);
        (*this).base.__engaged = true;
    }

    #[inline]
    pub unsafe fn __construct_i32(this: *mut Self, __args: i32) {
        __construct_at_u32(&raw mut (*this).base.__val, __args);
        (*this).base.__engaged = true;
    }

    #[inline]
    pub unsafe fn __construct_from_unit_optional(this: *mut Self, __opt: *const optional<Unit>) {
        if (*__opt).base.base.base.base.base.has_value() {
            Self::__construct_unit(
                this,
                *OptionalStorageBaseUnit::__get_const(&raw const (*__opt).base.base.base.base.base),
            );
        }
    }
}

impl OptionalStorageBaseElementOfImplCorpusType {
    #[inline]
    pub unsafe fn with_in_place_t_and__f64(p1: in_place_t, p2: f64) -> Self {
        Self { base: OptionalDestructBaseTrue::<usize>::with_in_place_t_f64(p1, p2), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and__isize(p1: in_place_t, p2: isize) -> Self {
        Self { base: OptionalDestructBaseTrue::<usize>::with_in_place_t_isize(p1, p2), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and__u32(p1: in_place_t, p2: u32) -> Self {
        Self { base: OptionalDestructBaseTrue::<usize>::with_in_place_t_u32(p1, p2), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn __construct_i32(this: *mut Self, __args: i32) {
        __construct_at_usize_ptr_i32(&raw mut (*this).base.__val, __args);
        (*this).base.__engaged = true;
    }

    #[inline]
    pub unsafe fn __construct_u32(this: *mut Self, __args: u32) {
        __construct_at_usize_ptr_u32(&raw mut (*this).base.__val, __args);
        (*this).base.__engaged = true;
    }

    #[inline]
    pub unsafe fn __construct_from_u32(this: *mut Self, __opt: *mut optional<u32>) {
        if (*__opt).base.base.base.base.base.has_value() {
            Self::__construct_u32(
                this,
                *OptionalStorageBaseUnitValue::__get_4(__opt as *mut OptionalStorageBaseUnitValue),
            );
        }
    }
}

impl OptionalStorageBaseIsolatePriority {
    #[inline]
    pub unsafe fn new_isolate_priority() -> Self {
        Self {
            base: OptionalDestructBaseTrue::<IsolatePriority>::new_isolate_priority(),
            _of: std::marker::PhantomData,
        }
    }
}

impl OptionalStorageBaseCompatibilityCheckResult {
    #[inline]
    pub unsafe fn new_compatibility_check_result() -> Self {
        Self {
            base: OptionalDestructBaseTrue::<CompatibilityCheckResult>::new_compatibility_check_result(),
            _of: std::marker::PhantomData,
        }
    }
}

impl OptionalStorageBaseAllocationSpace {
    #[inline]
    pub unsafe fn new_allocation_space() -> Self {
        Self {
            base: OptionalDestructBaseTrue::<AllocationSpace>::new_allocation_space(),
            _of: std::marker::PhantomData,
        }
    }
}

impl OptionalStorageBaseAllocationType {
    #[inline]
    pub unsafe fn new_allocation_type() -> Self {
        Self { base: OptionalDestructBaseTrue::<AllocationType>::new_allocation_type(), _of: std::marker::PhantomData }
    }
}

impl OptionalStorageBaseBailoutReason {
    #[inline]
    pub unsafe fn new_bailout_reason() -> Self {
        Self { base: OptionalDestructBaseTrue::<BailoutReason>::new_bailout_reason(), _of: std::marker::PhantomData }
    }
}

impl OptionalStorageBaseCodeKind {
    #[inline]
    pub unsafe fn new_code_kind() -> Self {
        Self { base: OptionalDestructBaseTrue::<CodeKind>::new_code_kind(), _of: std::marker::PhantomData }
    }
}

impl OptionalStorageBaseCpuFeature {
    #[inline]
    pub unsafe fn new_cpu_feature() -> Self {
        Self { base: OptionalDestructBaseTrue::<CpuFeature>::new_cpu_feature(), _of: std::marker::PhantomData }
    }
}

impl OptionalStorageBaseElementsKind {
    #[inline]
    pub unsafe fn new_elements_kind() -> Self {
        Self { base: OptionalDestructBaseTrue::<ElementsKind>::new_elements_kind(), _of: std::marker::PhantomData }
    }
}

impl OptionalStorageBaseEmbedderStackStateOrigin {
    #[inline]
    pub unsafe fn new_embedder_stack_state_origin() -> Self {
        Self {
            base: OptionalDestructBaseTrue::<EmbedderStackStateOrigin>::new_embedder_stack_state_origin(),
            _of: std::marker::PhantomData,
        }
    }
}

impl OptionalStorageBaseGarbageCollector {
    #[inline]
    pub unsafe fn new_garbage_collector() -> Self {
        Self {
            base: OptionalDestructBaseTrue::<GarbageCollector>::new_garbage_collector(),
            _of: std::marker::PhantomData,
        }
    }
}

impl OptionalStorageBaseHeapEntryType {
    #[inline]
    pub unsafe fn new_heap_entry_type() -> Self {
        Self { base: OptionalDestructBaseTrue::<HeapEntryType>::new_heap_entry_type(), _of: std::marker::PhantomData }
    }
}

impl OptionalStorageBaseWorklistTarget {
    #[inline]
    pub unsafe fn new_worklist_target() -> Self {
        Self { base: OptionalDestructBaseTrue::<WorklistTarget>::new_worklist_target(), _of: std::marker::PhantomData }
    }
}

impl OptionalStorageBaseMessageTemplate {
    #[inline]
    pub unsafe fn new_message_template() -> Self {
        Self {
            base: OptionalDestructBaseTrue::<MessageTemplate>::new_message_template(),
            _of: std::marker::PhantomData,
        }
    }
}

impl OptionalStorageBaseDisallowGarbageCollection {
    #[inline]
    pub unsafe fn with_in_place_t(p1: in_place_t) -> Self {
        Self { base: OptionalDestructBaseTrue::<PerThreadAssertScopeEmpty<false>>::with_in_place_t_disallow_garbage_collection(p1), _of: std::marker::PhantomData }
    }
}

impl OptionalStorageBaseRootIndex {
    #[inline]
    pub unsafe fn new_root_index() -> Self {
        Self { base: OptionalDestructBaseTrue::<RootIndex>::new_root_index(), _of: std::marker::PhantomData }
    }
}

impl OptionalStorageBaseFunctionId {
    #[inline]
    pub unsafe fn new_function_id() -> Self {
        Self { base: OptionalDestructBaseTrue::<FunctionId>::new_function_id(), _of: std::marker::PhantomData }
    }
}

impl OptionalStorageBaseRwxMemoryWriteScope {
    #[inline]
    pub unsafe fn with_in_place_t_and__i8_array(p1: in_place_t, p2: *const [i8; 22]) -> Self {
        Self {
            base: __optional_destruct_base::<RwxMemoryWriteScope>::with_in_place_t_i8(p1, p2),
            _of: std::marker::PhantomData,
        }
    }
}

impl OptionalStorageBaseFlatContent {
    #[inline]
    pub unsafe fn with_in_place_t_and_flat_content(p1: in_place_t, p2: *mut FlatContent) -> Self {
        Self {
            base: __optional_destruct_base::<FlatContent>::with_in_place_t_flat_content(p1, p2),
            _of: std::marker::PhantomData,
        }
    }
}

impl OptionalStorageBaseVariableProxy {
    #[inline]
    pub unsafe fn with_in_place_t_and__mutrtcvoid(p1: in_place_t, p2: *mut *mut rt::c_void) -> Self {
        Self {
            base: OptionalDestructBaseTrue::<*mut VariableProxy>::with_in_place_t_mutrtcvoid(p1, p2),
            _of: std::marker::PhantomData,
        }
    }
}

impl OptionalStorageBaseFlagsCondition {
    #[inline]
    pub unsafe fn new_flags_condition() -> Self {
        Self { base: OptionalDestructBaseTrue::<FlagsCondition>::new_flags_condition(), _of: std::marker::PhantomData }
    }
}

impl OptionalStorageBasePipelineState {
    #[inline]
    pub unsafe fn construct_with_in_place_t_isolate(
        this: *mut Self,
        p1: in_place_t,
        p2: *mut Isolate,
        p3: Handle<SharedFunctionInfo>,
        p4: *mut OptimizedCompilationInfo,
        p5: *mut ZoneStats,
    ) {
        __optional_destruct_base::<PipelineState>::construct_with_in_place_t_isolate(
            this as *mut __optional_destruct_base<PipelineState>,
            p1,
            p2,
            p3,
            p4,
            p5,
        );
    }
}

impl OptionalStorageBaseType_3 {
    #[inline]
    pub unsafe fn with_in_place_t_and_float64_type(p1: in_place_t, p2: *mut FloatType<64>) -> Self {
        Self {
            base: OptionalDestructBaseTrue::<types::Type>::with_in_place_t_float64_type(p1, p2),
            _of: std::marker::PhantomData,
        }
    }
}

impl OptionalStorageBaseBytecode {
    #[inline]
    pub unsafe fn new_bytecode() -> Self {
        Self { base: OptionalDestructBaseTrue::<Bytecode>::new_bytecode(), _of: std::marker::PhantomData }
    }
}

impl OptionalStorageBaseMaglevPhase {
    #[inline]
    pub unsafe fn new_maglev_phase() -> Self {
        Self { base: OptionalDestructBaseTrue::<MaglevPhase>::new_maglev_phase(), _of: std::marker::PhantomData }
    }
}

impl OptionalStorageBaseProcessResult {
    #[inline]
    pub unsafe fn new_process_result() -> Self {
        Self { base: OptionalDestructBaseTrue::<ProcessResult>::new_process_result(), _of: std::marker::PhantomData }
    }
}

impl OptionalStorageBaseValueNodePtr {
    #[inline]
    pub unsafe fn with_in_place_t_and_float64_constant(p1: in_place_t, p2: *mut Float64Constant) -> Self {
        Self {
            base: OptionalDestructBaseTrue::<*mut ValueNode>::with_in_place_t_float64_constant(p1, p2),
            _of: std::marker::PhantomData,
        }
    }
}

impl OptionalStorageBaseBytecode_2 {
    #[inline]
    pub unsafe fn new_bytecode() -> Self {
        Self {
            base: OptionalDestructBaseTrue::<regexp_bytecodes::Bytecode>::new_bytecode(),
            _of: std::marker::PhantomData,
        }
    }
}

impl OptionalStorageBaseAddressType {
    #[inline]
    pub unsafe fn new_address_type() -> Self {
        Self { base: OptionalDestructBaseTrue::<AddressType>::new_address_type(), _of: std::marker::PhantomData }
    }
}

impl OptionalStorageBaseModuleWireBytes {
    #[inline]
    pub unsafe fn with_in_place_t_and__u8(p1: in_place_t, p2: span<u8, *const u8>) -> Self {
        Self {
            base: OptionalDestructBaseTrue::<ModuleWireBytes>::with_in_place_t_u8(p1, p2),
            _of: std::marker::PhantomData,
        }
    }
}

impl OptionalStorageBaseValueKind {
    #[inline]
    pub unsafe fn new_value_kind() -> Self {
        Self { base: OptionalDestructBaseTrue::<ValueKind>::new_value_kind(), _of: std::marker::PhantomData }
    }
}

impl OptionalStorageBaseValueType {
    #[inline]
    pub unsafe fn with_in_place_t_and_independent_heap_type(p1: in_place_t, p2: IndependentHeapType) -> Self {
        Self {
            base: OptionalDestructBaseTrue::<ValueType>::with_in_place_t_independent_heap_type(p1, p2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_independent_value_type(p1: in_place_t, p2: IndependentValueType) -> Self {
        Self {
            base: OptionalDestructBaseTrue::<ValueType>::with_in_place_t_independent_value_type(p1, p2),
            _of: std::marker::PhantomData,
        }
    }
}

impl OptionalStorageBaseStackStartScope {
    #[inline]
    pub unsafe fn __construct_stack_slot(this: *mut Self, __args: StackSlot) {
        __construct_at_stack_start_scope(&raw mut (*this).base.__val, __args);
        (*this).base.__engaged = true;
    }
}

impl OptionalStorageBaseGCCycle {
    #[inline]
    pub unsafe fn __construct_gc_cycle(this: *mut Self, __args: *const GCCycle) {
        __construct_at_ptr_10::<GCCycle>(&raw mut (*this).base.__val, __args);
        (*this).base.__engaged = true;
    }
}

impl OptionalStorageBaseUnitValueOptional {
    #[inline]
    pub unsafe fn __construct_unit_optional(this: *mut Self, __args: *const optional<Unit>) {
        __construct_at_unit_value_optional_ptr(&raw mut (*this).base.__val, __args);
        (*this).base.__engaged = true;
    }

    #[inline]
    pub unsafe fn __construct_from_unit_optional_optional(this: *mut Self, __opt: *const optional<optional<Unit>>) {
        if (*__opt).base.base.base.base.base.has_value() {
            Self::__construct_unit_optional(
                this,
                OptionalStorageBaseUnitOptional::__get_const(&raw const (*__opt).base.base.base.base.base),
            );
        }
    }
}

impl OptionalStorageBaseSegmentedTableSegmentCompactionResult {
    #[inline]
    pub unsafe fn __construct_segmented_table_segment(
        this: *mut Self,
        __args: SegmentedTableSegment<ExternalPointerTableEntry, 536870912>,
        __args_2: CompactionResult,
    ) {
        __construct_at_ptr_ptr_4::<
            PairSegmentedTableSegmentCompactionResult,
            SegmentedTableSegment<ExternalPointerTableEntry, 536870912>,
            CompactionResult,
            *mut SegmentedTableSegment<ExternalPointerTableEntry, 536870912>,
            *mut CompactionResult,
        >(&raw mut (*this).base.__val, __args, __args_2);
        (*this).base.__engaged = true;
    }
}

impl OptionalStorageBaseStringView {
    #[inline]
    pub unsafe fn __construct_string_ref(this: *mut Self, __args: *mut basic_string<i8>) {
        __construct_at_string_view(&raw mut (*this).base.__val, __args);
        (*this).base.__engaged = true;
    }
}

impl OptionalStorageBaseFnPairVector {
    #[inline]
    pub unsafe fn __construct_fn(this: *mut Self, __args: *mut VectorFnPairAllocator_4) {
        __construct_at_vector_ref::<PairFn_5>(&raw mut (*this).base.__val, __args);
        (*this).base.__engaged = true;
    }
}

impl OptionalStorageBaseU8 {
    #[inline]
    pub unsafe fn __construct_i8(this: *mut Self, __args: i8) {
        __construct_at_u8(&raw mut (*this).base.__val, __args);
        (*this).base.__engaged = true;
    }
}

impl OptionalStorageBaseMutexGuard {
    #[inline]
    pub unsafe fn __construct_mutex(this: *mut Self, __args: *mut Mutex) {
        __construct_at_mutex_guard(&raw mut (*this).base.__val, __args);
        (*this).base.__engaged = true;
    }
}

impl OptionalStorageBaseRandomNumberGenerator {
    #[inline]
    pub unsafe fn __construct_isize(this: *mut Self, __args: isize) {
        __construct_at_random_number_generator_isize(&raw mut (*this).base.__val, __args);
        (*this).base.__engaged = true;
    }

    #[inline]
    pub unsafe fn __construct_i32_flag_value_ref(this: *mut Self, __args: FlagValue<i32>) {
        __construct_at_random_number_generator_i32(&raw mut (*this).base.__val, __args);
        (*this).base.__engaged = true;
    }
}

impl OptionalStorageBaseWeakProcessingForGlobalHandlesScope {
    #[inline]
    pub unsafe fn __construct_traced_handles(this: *mut Self, __args: *mut TracedHandles) {
        __construct_at_weak_processing_for_global_handles_scope(&raw mut (*this).base.__val, __args);
        (*this).base.__engaged = true;
    }
}

impl OptionalStorageBaseAllocationCounter {
    #[inline]
    pub unsafe fn __construct_allocation_counter(this: *mut Self) {
        __construct_at_ptr_16::<AllocationCounter>(&raw mut (*this).base.__val);
        (*this).base.__engaged = true;
    }
}

impl OptionalStorageBaseBitVector {
    #[inline]
    pub unsafe fn __construct_i32(this: *mut Self, __args: i32, __args_2: *mut Zone) {
        __construct_at_zone_bit_vector(&raw mut (*this).base.__val, __args, __args_2);
        (*this).base.__engaged = true;
    }
}

impl OptionalStorageBaseDisallowSandboxAccess {
    #[inline]
    pub unsafe fn __construct_i8_array(this: *mut Self, __args: *const [i8; 31]) {
        __construct_at_i8::<DisallowSandboxAccess, 31>(&raw mut (*this).base.__val, __args);
        (*this).base.__engaged = true;
    }
}

impl OptionalStorageBaseGlobalSafepointScope {
    #[inline]
    pub unsafe fn __construct_isolate_ptr_ref(this: *mut Self, __args: *mut Isolate) {
        __construct_at_global_safepoint_scope(&raw mut (*this).base.__val, __args);
        (*this).base.__engaged = true;
    }
}

impl OptionalStorageBaseHandlerTable {
    #[inline]
    pub unsafe fn __construct_bytecode_array(this: *mut Self, __args: Tagged<BytecodeArray>) {
        __construct_at_handler_table(&raw mut (*this).base.__val, __args);
        (*this).base.__engaged = true;
    }
}

impl OptionalStorageBaseIsolateSafepointScope {
    #[inline]
    pub unsafe fn __construct_heap(this: *mut Self, __args: *mut Heap) {
        __construct_at_isolate_safepoint_scope(&raw mut (*this).base.__val, __args);
        (*this).base.__engaged = true;
    }
}

impl OptionalStorageBaseLinearAreaOriginalData {
    #[inline]
    pub unsafe fn __construct_linear_area_original_data(this: *mut Self) {
        __construct_at_ptr_19::<LinearAreaOriginalData>(&raw mut (*this).base.__val);
        (*this).base.__engaged = true;
    }
}

impl OptionalStorageBaseMainAllocator {
    #[inline]
    pub unsafe fn __construct_local_heap_old_space(
        this: *mut Self,
        __args: *mut LocalHeap,
        __args_2: *mut OldSpace,
        __args_3: StrongAlias<IsNewGenerationTag, bool>,
        __args_4: *mut LinearAllocationArea,
    ) {
        __construct_at_old_space(&raw mut (*this).base.__val, __args, __args_2, __args_3, __args_4);
        (*this).base.__engaged = true;
    }

    #[inline]
    pub unsafe fn __construct_local_heap_space_with_linear_area(
        this: *mut Self,
        __args: *mut LocalHeap,
        __args_2: *mut SpaceWithLinearArea,
        __args_3: StrongAlias<IsNewGenerationTag, bool>,
        __args_4: *mut LinearAllocationArea,
    ) {
        __construct_at_6::<
            MainAllocator,
            *mut LocalHeap,
            *mut SpaceWithLinearArea,
            StrongAlias<IsNewGenerationTag, bool>,
            *mut LinearAllocationArea,
            (),
            0,
        >(&raw mut (*this).base.__val, __args, __args_2, __args_3, __args_4);
        (*this).base.__engaged = true;
    }
}

impl OptionalStorageBaseMarkingWorklistsLocal {
    #[inline]
    pub unsafe fn __construct_marking_worklists(this: *mut Self, __args: *mut MarkingWorklists) {
        __construct_at_marking_worklists_local(&raw mut (*this).base.__val, __args);
        (*this).base.__engaged = true;
    }
}

impl OptionalStorageBaseOFStream {
    #[inline]
    pub unsafe fn __construct_io_file(this: *mut Self, __args: *mut IOFILE) {
        __construct_at_of_stream(&raw mut (*this).base.__val, __args);
        (*this).base.__engaged = true;
    }
}

impl OptionalStorageBaseOptionalTimedHistogramScope {
    #[inline]
    pub unsafe fn __construct_timed_histogram_optional_timed_histogram_scope_mode(
        this: *mut Self,
        __args: *mut TimedHistogram,
        __args_2: *mut Isolate,
        __args_3: OptionalTimedHistogramScopeMode,
    ) {
        __construct_at_2::<
            OptionalTimedHistogramScope,
            *mut TimedHistogram,
            *mut Isolate,
            OptionalTimedHistogramScopeMode,
        >(&raw mut (*this).base.__val, __args, __args_2, __args_3);
        (*this).base.__engaged = true;
    }
}

impl OptionalStorageBaseParkedMutexGuard {
    #[inline]
    pub unsafe fn __construct_local_isolate(this: *mut Self, __args: *mut LocalIsolate, __args_2: *mut Mutex) {
        __construct_at_mutex(&raw mut (*this).base.__val, __args, __args_2);
        (*this).base.__engaged = true;
    }
}

impl OptionalStorageBaseSafepointScope {
    #[inline]
    pub unsafe fn __construct_isolate_ptr(
        this: *mut Self,
        __args: *mut Isolate,
        __args_2: GlobalSafepointForSharedSpaceIsolateTag,
    ) {
        __construct_at_global_safepoint_for_shared_space_isolate_tag(&raw mut (*this).base.__val, __args, __args_2);
        (*this).base.__engaged = true;
    }
}

impl OptionalStorageBaseSharedObjectConditionalSafePublishGuard {
    #[inline]
    pub unsafe fn __construct_heap_object(this: *mut Self, __args: *mut HeapObject, __args_2: AllocationType) {
        __construct_at_allocation_type(&raw mut (*this).base.__val, __args, __args_2);
        (*this).base.__engaged = true;
    }
}

impl OptionalStorageBaseTimedHistogramScope {
    #[inline]
    pub unsafe fn __construct_timed_histogram_timed_histogram_scope(
        this: *mut Self,
        __args: *mut TimedHistogram,
        __args_2: *mut Isolate,
    ) {
        __construct_at_isolate_ptr_ref_timed_histogram_scope(&raw mut (*this).base.__val, __args, __args_2);
        (*this).base.__engaged = true;
    }

    #[inline]
    pub unsafe fn __construct_timed_histogram(this: *mut Self, __args: *mut TimedHistogram) {
        __construct_at_timed_histogram_scope(&raw mut (*this).base.__val, __args);
        (*this).base.__engaged = true;
    }
}

impl OptionalStorageBaseZone {
    #[inline]
    pub unsafe fn __construct_accounting_allocator(
        this: *mut Self,
        __args: *mut AccountingAllocator,
        __args_2: *const [i8; 22],
    ) {
        __construct_at_i8_array(&raw mut (*this).base.__val, __args, __args_2);
        (*this).base.__engaged = true;
    }
}

impl OptionalStorageBaseBoolZoneList {
    #[inline]
    pub unsafe fn __construct_i32(this: *mut Self, __args: i32, __args_2: *mut Zone) {
        __construct_at_zone_bool(&raw mut (*this).base.__val, __args, __args_2);
        (*this).base.__engaged = true;
    }
}

impl OptionalStorageBaseI32ZoneMap {
    #[inline]
    pub unsafe fn __construct_zone(this: *mut Self, __args: *mut Zone) {
        __construct_at_i32_zone_map_ptr(&raw mut (*this).base.__val, __args);
        (*this).base.__engaged = true;
    }
}

impl OptionalStorageBaseVariablePairZoneVector {
    #[inline]
    pub unsafe fn __construct_variable(this: *mut Self, __args: *mut ZoneVectorVariable) {
        __construct_at_variable(&raw mut (*this).base.__val, __args);
        (*this).base.__engaged = true;
    }

    #[inline]
    pub unsafe fn __construct_from_variable(this: *mut Self, __opt: *mut OptionalMoveBaseVariablePairZoneVector) {
        if Self::has_value_2(__opt as *const Self) {
            Self::__construct_move_2(this, Self::__get_3(__opt as *mut Self));
        }
    }
}

impl OptionalStorageBaseBytecodeOffsetIterator {
    #[inline]
    pub unsafe fn __construct_trusted_byte_array(
        this: *mut Self,
        __args: Handle<TrustedByteArray>,
        __args_2: Handle<BytecodeArray>,
    ) {
        __construct_at_bytecode_array(&raw mut (*this).base.__val, __args, __args_2);
        (*this).base.__engaged = true;
    }
}

impl OptionalStorageBaseTFDataAndPipeline {
    #[inline]
    pub unsafe fn __construct_code_assembler_turboshaft_compilation_job(
        this: *mut Self,
        __args: *mut CodeAssemblerTurboshaftCompilationJob,
    ) {
        __construct_at_tf_data_and_pipeline(&raw mut (*this).base.__val, __args);
        (*this).base.__engaged = true;
    }
}

impl OptionalStorageBaseNodeOriginTable {
    #[inline]
    pub unsafe fn __construct_tf_graph(this: *mut Self, __args: *mut TFGraph) {
        __construct_at_node_origin_table(&raw mut (*this).base.__val, __args);
        (*this).base.__engaged = true;
    }
}

impl OptionalStorageBaseOpIndex {
    #[inline]
    pub unsafe fn __construct_word32(this: *mut Self, __args: V<WordWithBits<32>>) {
        __construct_at_op_index(&raw mut (*this).base.__val, __args);
        (*this).base.__engaged = true;
    }

    #[inline]
    pub unsafe fn __construct_from_word32(this: *mut Self, __opt: *mut OptionalWord32) {
        if (*__opt).base.base.base.base.base.has_value() {
            Self::__construct_word32(
                this,
                *OptionalStorageBaseWord32V::__get_4(__opt as *mut OptionalStorageBaseWord32V),
            );
        }
    }
}

impl OptionalStorageBasePipelineData {
    #[inline]
    pub unsafe fn __construct_zone_stats(
        this: *mut Self,
        __args: *mut ZoneStats,
        __args_2: TurboshaftPipelineKind,
        __args_3: *mut Isolate,
        __args_4: *mut OptimizedCompilationInfo,
        __args_5: *mut AssemblerOptions,
        __args_6: i32,
    ) {
        __construct_at_turboshaft_pipeline_kind(
            &raw mut (*this).base.__val,
            __args,
            __args_2,
            __args_3,
            __args_4,
            __args_5,
            __args_6,
        );
        (*this).base.__engaged = true;
    }
}

impl OptionalStorageBaseUseMap {
    #[inline]
    pub unsafe fn __construct_graph(this: *mut Self, __args: *mut Graph, __args_2: *mut Zone) {
        __construct_at_zone_use_map(&raw mut (*this).base.__val, __args, __args_2);
        (*this).base.__engaged = true;
    }
}

impl OptionalStorageBaseGraphComponent {
    #[inline]
    pub unsafe fn __construct_zone_with_name(this: *mut Self, __args: *mut ZoneWithName) {
        __construct_at_graph_component(&raw mut (*this).base.__val, __args);
        (*this).base.__engaged = true;
    }
}

impl OptionalStorageBaseContextScope_2 {
    #[inline]
    pub unsafe fn __construct_bytecode_generator(
        this: *mut Self,
        __args: *mut BytecodeGenerator,
        __args_2: *mut Scope,
        __args_3: Register,
    ) {
        __construct_at_scope(&raw mut (*this).base.__val, __args, __args_2, __args_3);
        (*this).base.__engaged = true;
    }
}

impl OptionalStorageBaseMaglevGraphLabellerScope {
    #[inline]
    pub unsafe fn __construct_maglev_graph_labeller(this: *mut Self, __args: *mut MaglevGraphLabeller) {
        __construct_at_maglev_graph_labeller_scope(&raw mut (*this).base.__val, __args);
        (*this).base.__engaged = true;
    }
}

impl OptionalStorageBaseSubgraphBaseLabel {
    #[inline]
    pub unsafe fn __construct_label_for_tracking_interpreter_frame_state(
        this: *mut Self,
        __args: *mut LabelForTrackingInterpreterFrameState,
    ) {
        __construct_at_subgraph_base_label(&raw mut (*this).base.__val, __args);
        (*this).base.__engaged = true;
    }
}

impl OptionalStorageBaseTraceFunctionExit {
    #[inline]
    pub unsafe fn __construct_liftoff_compiler(
        this: *mut Self,
        __args: *mut LiftoffCompiler,
        __args_2: *mut WasmFullDecoderLiftoffCompiler,
    ) {
        __construct_at_no_validation_tag(&raw mut (*this).base.__val, __args, __args_2);
        (*this).base.__engaged = true;
    }
}

impl OptionalStorageBaseStringBasicString {
    #[inline]
    pub unsafe fn __construct_from_string___optional_move_base(
        this: *mut Self,
        __opt: *mut OptionalMoveBaseStringBasicString,
    ) {
        if Self::has_value_2(__opt as *const Self) {
            Self::__construct_string::<*mut basic_string<i8>>(this, Self::__get_3(__opt as *mut Self));
        }
    }
}

impl OptionalStorageBasePendingSplice_2 {
    #[inline]
    pub unsafe fn __assign_from_pending_splice(this: *mut Self, __opt: *mut OptionalMoveAssignBasePendingSplice_2) {
        if (*this).base.__engaged == Self::has_value_2(__opt as *const Self) {
            if (*this).base.__engaged {
                PendingSplice::<MaglevGraphOptimizer>::assign_move(
                    &raw mut (*this).base.__val,
                    Self::__get_3(__opt as *mut Self),
                );
            }
        } else if (*this).base.__engaged {
            __optional_destruct_base::<PendingSplice<MaglevGraphOptimizer>>::reset_3(
                this as *mut __optional_destruct_base<PendingSplice<MaglevGraphOptimizer>>,
            );
        } else {
            Self::__construct_9::<*mut PendingSplice<MaglevGraphOptimizer>>(this, Self::__get_3(__opt as *mut Self));
        }
    }
}

impl __optional_copy_base<bool> {
    #[inline]
    pub unsafe fn new_bool() -> Self { Self { base: OptionalStorageBaseBool::new_bool() } }

    #[inline]
    pub unsafe fn with_in_place_t_and__bool_ptr_ref(p1: in_place_t, p2: *const bool) -> Self {
        Self { base: OptionalStorageBaseBool::with_in_place_t_and__bool_ptr_ref(p1, p2) }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and__i32(p1: in_place_t, p2: i32) -> Self {
        Self { base: OptionalStorageBaseBool::with_in_place_t_and__i32(p1, p2) }
    }
}

impl __optional_copy_base<*const CompilationDependency> {
    #[inline]
    pub unsafe fn with_in_place_t_and_field_constness_dependency(
        p1: in_place_t,
        p2: *mut FieldConstnessDependency,
    ) -> Self {
        Self { base: OptionalStorageBaseCompilationDependency::with_in_place_t_and_field_constness_dependency(p1, p2) }
    }
}

impl __optional_copy_base<*const Operator> {
    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_compressed_pointerk_compressed_no_write_barrier_operator(
        p1: in_place_t,
        p2: *const StorePairkCompressedPointerkCompressedNoWriteBarrierOperator,
    ) -> Self {
        Self { base: OptionalStorageBaseOperator::with_in_place_t_and_store_pairk_compressed_pointerk_compressed_no_write_barrier_operator(p1, p2) }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_compressedk_compressed_no_write_barrier_operator(
        p1: in_place_t,
        p2: *const StorePairkCompressedkCompressedNoWriteBarrierOperator,
    ) -> Self {
        Self { base: OptionalStorageBaseOperator::with_in_place_t_and_store_pairk_compressedk_compressed_no_write_barrier_operator(p1, p2) }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_compressed_pointerk_tagged_no_write_barrier_operator(
        p1: in_place_t,
        p2: *const StorePairkCompressedPointerkTaggedNoWriteBarrierOperator,
    ) -> Self {
        Self { base: OptionalStorageBaseOperator::with_in_place_t_and_store_pairk_compressed_pointerk_tagged_no_write_barrier_operator(p1, p2) }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_word32k_tagged_pointer_no_write_barrier_operator(
        p1: in_place_t,
        p2: *const StorePairkWord32kTaggedPointerNoWriteBarrierOperator,
    ) -> Self {
        Self { base: OptionalStorageBaseOperator::with_in_place_t_and_store_pairk_word32k_tagged_pointer_no_write_barrier_operator(p1, p2) }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_taggedk_tagged_no_write_barrier_operator(
        p1: in_place_t,
        p2: *const StorePairkTaggedkTaggedNoWriteBarrierOperator,
    ) -> Self {
        Self {
            base: OptionalStorageBaseOperator::with_in_place_t_and_store_pairk_taggedk_tagged_no_write_barrier_operator(
                p1, p2,
            ),
        }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_compressed_pointerk_compressed_pointer_no_write_barrier_operator(
        p1: in_place_t,
        p2: *const StorePairkCompressedPointerkCompressedPointerNoWriteBarrierOperator,
    ) -> Self {
        Self { base: OptionalStorageBaseOperator::with_in_place_t_and_store_pairk_compressed_pointerk_compressed_pointer_no_write_barrier_operator(p1, p2) }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_tagged_pointerk_compressed_no_write_barrier_operator(
        p1: in_place_t,
        p2: *const StorePairkTaggedPointerkCompressedNoWriteBarrierOperator,
    ) -> Self {
        Self { base: OptionalStorageBaseOperator::with_in_place_t_and_store_pairk_tagged_pointerk_compressed_no_write_barrier_operator(p1, p2) }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_compressed_pointerk_tagged_signed_no_write_barrier_operator(
        p1: in_place_t,
        p2: *const StorePairkCompressedPointerkTaggedSignedNoWriteBarrierOperator,
    ) -> Self {
        Self { base: OptionalStorageBaseOperator::with_in_place_t_and_store_pairk_compressed_pointerk_tagged_signed_no_write_barrier_operator(p1, p2) }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_compressedk_tagged_no_write_barrier_operator(
        p1: in_place_t,
        p2: *const StorePairkCompressedkTaggedNoWriteBarrierOperator,
    ) -> Self {
        Self { base: OptionalStorageBaseOperator::with_in_place_t_and_store_pairk_compressedk_tagged_no_write_barrier_operator(p1, p2) }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_compressed_pointerk_word32_no_write_barrier_operator(
        p1: in_place_t,
        p2: *const StorePairkCompressedPointerkWord32NoWriteBarrierOperator,
    ) -> Self {
        Self { base: OptionalStorageBaseOperator::with_in_place_t_and_store_pairk_compressed_pointerk_word32_no_write_barrier_operator(p1, p2) }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_compressedk_compressed_pointer_no_write_barrier_operator(
        p1: in_place_t,
        p2: *const StorePairkCompressedkCompressedPointerNoWriteBarrierOperator,
    ) -> Self {
        Self { base: OptionalStorageBaseOperator::with_in_place_t_and_store_pairk_compressedk_compressed_pointer_no_write_barrier_operator(p1, p2) }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_tagged_signedk_tagged_pointer_no_write_barrier_operator(
        p1: in_place_t,
        p2: *const StorePairkTaggedSignedkTaggedPointerNoWriteBarrierOperator,
    ) -> Self {
        Self { base: OptionalStorageBaseOperator::with_in_place_t_and_store_pairk_tagged_signedk_tagged_pointer_no_write_barrier_operator(p1, p2) }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_taggedk_compressed_pointer_no_write_barrier_operator(
        p1: in_place_t,
        p2: *const StorePairkTaggedkCompressedPointerNoWriteBarrierOperator,
    ) -> Self {
        Self { base: OptionalStorageBaseOperator::with_in_place_t_and_store_pairk_taggedk_compressed_pointer_no_write_barrier_operator(p1, p2) }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_tagged_signedk_tagged_signed_no_write_barrier_operator(
        p1: in_place_t,
        p2: *const StorePairkTaggedSignedkTaggedSignedNoWriteBarrierOperator,
    ) -> Self {
        Self { base: OptionalStorageBaseOperator::with_in_place_t_and_store_pairk_tagged_signedk_tagged_signed_no_write_barrier_operator(p1, p2) }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_word32k_compressed_pointer_no_write_barrier_operator(
        p1: in_place_t,
        p2: *const StorePairkWord32kCompressedPointerNoWriteBarrierOperator,
    ) -> Self {
        Self { base: OptionalStorageBaseOperator::with_in_place_t_and_store_pairk_word32k_compressed_pointer_no_write_barrier_operator(p1, p2) }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_tagged_signedk_word32_no_write_barrier_operator(
        p1: in_place_t,
        p2: *const StorePairkTaggedSignedkWord32NoWriteBarrierOperator,
    ) -> Self {
        Self { base: OptionalStorageBaseOperator::with_in_place_t_and_store_pairk_tagged_signedk_word32_no_write_barrier_operator(p1, p2) }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_taggedk_tagged_signed_no_write_barrier_operator(
        p1: in_place_t,
        p2: *const StorePairkTaggedkTaggedSignedNoWriteBarrierOperator,
    ) -> Self {
        Self { base: OptionalStorageBaseOperator::with_in_place_t_and_store_pairk_taggedk_tagged_signed_no_write_barrier_operator(p1, p2) }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_word32k_tagged_signed_no_write_barrier_operator(
        p1: in_place_t,
        p2: *const StorePairkWord32kTaggedSignedNoWriteBarrierOperator,
    ) -> Self {
        Self { base: OptionalStorageBaseOperator::with_in_place_t_and_store_pairk_word32k_tagged_signed_no_write_barrier_operator(p1, p2) }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_taggedk_word32_no_write_barrier_operator(
        p1: in_place_t,
        p2: *const StorePairkTaggedkWord32NoWriteBarrierOperator,
    ) -> Self {
        Self {
            base: OptionalStorageBaseOperator::with_in_place_t_and_store_pairk_taggedk_word32_no_write_barrier_operator(
                p1, p2,
            ),
        }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_tagged_pointerk_compressed_pointer_no_write_barrier_operator(
        p1: in_place_t,
        p2: *const StorePairkTaggedPointerkCompressedPointerNoWriteBarrierOperator,
    ) -> Self {
        Self { base: OptionalStorageBaseOperator::with_in_place_t_and_store_pairk_tagged_pointerk_compressed_pointer_no_write_barrier_operator(p1, p2) }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_word64k_word64_no_write_barrier_operator(
        p1: in_place_t,
        p2: *const StorePairkWord64kWord64NoWriteBarrierOperator,
    ) -> Self {
        Self {
            base: OptionalStorageBaseOperator::with_in_place_t_and_store_pairk_word64k_word64_no_write_barrier_operator(
                p1, p2,
            ),
        }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_word32k_tagged_no_write_barrier_operator(
        p1: in_place_t,
        p2: *const StorePairkWord32kTaggedNoWriteBarrierOperator,
    ) -> Self {
        Self {
            base: OptionalStorageBaseOperator::with_in_place_t_and_store_pairk_word32k_tagged_no_write_barrier_operator(
                p1, p2,
            ),
        }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_compressedk_tagged_pointer_no_write_barrier_operator(
        p1: in_place_t,
        p2: *const StorePairkCompressedkTaggedPointerNoWriteBarrierOperator,
    ) -> Self {
        Self { base: OptionalStorageBaseOperator::with_in_place_t_and_store_pairk_compressedk_tagged_pointer_no_write_barrier_operator(p1, p2) }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_tagged_signedk_compressed_pointer_no_write_barrier_operator(
        p1: in_place_t,
        p2: *const StorePairkTaggedSignedkCompressedPointerNoWriteBarrierOperator,
    ) -> Self {
        Self { base: OptionalStorageBaseOperator::with_in_place_t_and_store_pairk_tagged_signedk_compressed_pointer_no_write_barrier_operator(p1, p2) }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_word32k_word32_no_write_barrier_operator(
        p1: in_place_t,
        p2: *const StorePairkWord32kWord32NoWriteBarrierOperator,
    ) -> Self {
        Self {
            base: OptionalStorageBaseOperator::with_in_place_t_and_store_pairk_word32k_word32_no_write_barrier_operator(
                p1, p2,
            ),
        }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_compressedk_tagged_signed_no_write_barrier_operator(
        p1: in_place_t,
        p2: *const StorePairkCompressedkTaggedSignedNoWriteBarrierOperator,
    ) -> Self {
        Self { base: OptionalStorageBaseOperator::with_in_place_t_and_store_pairk_compressedk_tagged_signed_no_write_barrier_operator(p1, p2) }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_tagged_pointerk_word32_no_write_barrier_operator(
        p1: in_place_t,
        p2: *const StorePairkTaggedPointerkWord32NoWriteBarrierOperator,
    ) -> Self {
        Self { base: OptionalStorageBaseOperator::with_in_place_t_and_store_pairk_tagged_pointerk_word32_no_write_barrier_operator(p1, p2) }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_tagged_pointerk_tagged_no_write_barrier_operator(
        p1: in_place_t,
        p2: *const StorePairkTaggedPointerkTaggedNoWriteBarrierOperator,
    ) -> Self {
        Self { base: OptionalStorageBaseOperator::with_in_place_t_and_store_pairk_tagged_pointerk_tagged_no_write_barrier_operator(p1, p2) }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_compressedk_word32_no_write_barrier_operator(
        p1: in_place_t,
        p2: *const StorePairkCompressedkWord32NoWriteBarrierOperator,
    ) -> Self {
        Self { base: OptionalStorageBaseOperator::with_in_place_t_and_store_pairk_compressedk_word32_no_write_barrier_operator(p1, p2) }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_tagged_pointerk_tagged_signed_no_write_barrier_operator(
        p1: in_place_t,
        p2: *const StorePairkTaggedPointerkTaggedSignedNoWriteBarrierOperator,
    ) -> Self {
        Self { base: OptionalStorageBaseOperator::with_in_place_t_and_store_pairk_tagged_pointerk_tagged_signed_no_write_barrier_operator(p1, p2) }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_compressed_pointerk_tagged_pointer_no_write_barrier_operator(
        p1: in_place_t,
        p2: *const StorePairkCompressedPointerkTaggedPointerNoWriteBarrierOperator,
    ) -> Self {
        Self { base: OptionalStorageBaseOperator::with_in_place_t_and_store_pairk_compressed_pointerk_tagged_pointer_no_write_barrier_operator(p1, p2) }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_tagged_signedk_compressed_no_write_barrier_operator(
        p1: in_place_t,
        p2: *const StorePairkTaggedSignedkCompressedNoWriteBarrierOperator,
    ) -> Self {
        Self { base: OptionalStorageBaseOperator::with_in_place_t_and_store_pairk_tagged_signedk_compressed_no_write_barrier_operator(p1, p2) }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_word32k_compressed_no_write_barrier_operator(
        p1: in_place_t,
        p2: *const StorePairkWord32kCompressedNoWriteBarrierOperator,
    ) -> Self {
        Self { base: OptionalStorageBaseOperator::with_in_place_t_and_store_pairk_word32k_compressed_no_write_barrier_operator(p1, p2) }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_tagged_signedk_tagged_no_write_barrier_operator(
        p1: in_place_t,
        p2: *const StorePairkTaggedSignedkTaggedNoWriteBarrierOperator,
    ) -> Self {
        Self { base: OptionalStorageBaseOperator::with_in_place_t_and_store_pairk_tagged_signedk_tagged_no_write_barrier_operator(p1, p2) }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_taggedk_tagged_pointer_no_write_barrier_operator(
        p1: in_place_t,
        p2: *const StorePairkTaggedkTaggedPointerNoWriteBarrierOperator,
    ) -> Self {
        Self { base: OptionalStorageBaseOperator::with_in_place_t_and_store_pairk_taggedk_tagged_pointer_no_write_barrier_operator(p1, p2) }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_tagged_pointerk_tagged_pointer_no_write_barrier_operator(
        p1: in_place_t,
        p2: *const StorePairkTaggedPointerkTaggedPointerNoWriteBarrierOperator,
    ) -> Self {
        Self { base: OptionalStorageBaseOperator::with_in_place_t_and_store_pairk_tagged_pointerk_tagged_pointer_no_write_barrier_operator(p1, p2) }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_taggedk_compressed_no_write_barrier_operator(
        p1: in_place_t,
        p2: *const StorePairkTaggedkCompressedNoWriteBarrierOperator,
    ) -> Self {
        Self { base: OptionalStorageBaseOperator::with_in_place_t_and_store_pairk_taggedk_compressed_no_write_barrier_operator(p1, p2) }
    }
}

impl __optional_copy_base<EmbedderStackState> {
    #[inline]
    pub unsafe fn new_embedder_stack_state() -> Self {
        Self { base: OptionalStorageBaseEmbedderStackState::new_embedder_stack_state() }
    }
}

impl __optional_copy_base<CollectionType> {
    #[inline]
    pub unsafe fn new_collection_type() -> Self {
        Self { base: OptionalStorageBaseCollectionType::new_collection_type() }
    }
}

impl __optional_copy_base<f64> {
    #[inline]
    pub unsafe fn new_f64() -> Self { Self { base: OptionalStorageBaseF64::new_f64() } }

    #[inline]
    pub unsafe fn with_in_place_t_and__i32(p1: in_place_t, p2: i32) -> Self {
        Self { base: OptionalStorageBaseF64::with_in_place_t_and__i32(p1, p2) }
    }
}

impl __optional_copy_base<f32> {
    #[inline]
    pub unsafe fn new_f32() -> Self { Self { base: OptionalStorageBaseF32::new_f32() } }
}

impl __optional_copy_base<i32> {
    #[inline]
    pub unsafe fn with_in_place_t_and__u32(p1: in_place_t, p2: u32) -> Self {
        Self { base: OptionalStorageBaseUCollationResult::with_in_place_t_and__u32(p1, p2) }
    }
}

impl __optional_copy_base<isize> {
    #[inline]
    pub unsafe fn new_isize() -> Self { Self { base: OptionalStorageBaseIsize::new_isize() } }
}

impl __optional_copy_base<optional<usize>> {
    #[inline]
    pub unsafe fn with_in_place_t_and__in_place_t(p1: in_place_t, p2: usize) -> Self {
        Self { base: OptionalStorageBaseUsizeOptional::with_in_place_t_and__in_place_t(p1, p2) }
    }
}

impl __optional_copy_base<u32> {
    #[inline]
    pub unsafe fn with_in_place_t_and__i32(p1: in_place_t, p2: i32) -> Self {
        Self { base: OptionalStorageBaseUnitValue::with_in_place_t_and__i32(p1, p2) }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and__usize(p1: in_place_t, p2: usize) -> Self {
        Self { base: OptionalStorageBaseUnitValue::with_in_place_t_and__usize(p1, p2) }
    }
}

impl __optional_copy_base<usize> {
    #[inline]
    pub unsafe fn with_in_place_t_and__f64(p1: in_place_t, p2: f64) -> Self {
        Self { base: OptionalStorageBaseElementOfImplCorpusType::with_in_place_t_and__f64(p1, p2) }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and__isize(p1: in_place_t, p2: isize) -> Self {
        Self { base: OptionalStorageBaseElementOfImplCorpusType::with_in_place_t_and__isize(p1, p2) }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and__u32(p1: in_place_t, p2: u32) -> Self {
        Self { base: OptionalStorageBaseElementOfImplCorpusType::with_in_place_t_and__u32(p1, p2) }
    }
}

impl __optional_copy_base<IsolatePriority> {
    #[inline]
    pub unsafe fn new_isolate_priority() -> Self {
        Self { base: OptionalStorageBaseIsolatePriority::new_isolate_priority() }
    }
}

impl __optional_copy_base<CompatibilityCheckResult> {
    #[inline]
    pub unsafe fn new_compatibility_check_result() -> Self {
        Self { base: OptionalStorageBaseCompatibilityCheckResult::new_compatibility_check_result() }
    }
}

impl __optional_copy_base<AllocationSpace> {
    #[inline]
    pub unsafe fn new_allocation_space() -> Self {
        Self { base: OptionalStorageBaseAllocationSpace::new_allocation_space() }
    }
}

impl __optional_copy_base<AllocationType> {
    #[inline]
    pub unsafe fn new_allocation_type() -> Self {
        Self { base: OptionalStorageBaseAllocationType::new_allocation_type() }
    }
}

impl __optional_copy_base<BailoutReason> {
    #[inline]
    pub unsafe fn new_bailout_reason() -> Self { Self { base: OptionalStorageBaseBailoutReason::new_bailout_reason() } }
}

impl __optional_copy_base<CodeKind> {
    #[inline]
    pub unsafe fn new_code_kind() -> Self { Self { base: OptionalStorageBaseCodeKind::new_code_kind() } }
}

impl __optional_copy_base<CpuFeature> {
    #[inline]
    pub unsafe fn new_cpu_feature() -> Self { Self { base: OptionalStorageBaseCpuFeature::new_cpu_feature() } }
}

impl __optional_copy_base<ElementsKind> {
    #[inline]
    pub unsafe fn new_elements_kind() -> Self { Self { base: OptionalStorageBaseElementsKind::new_elements_kind() } }
}

impl __optional_copy_base<EmbedderStackStateOrigin> {
    #[inline]
    pub unsafe fn new_embedder_stack_state_origin() -> Self {
        Self { base: OptionalStorageBaseEmbedderStackStateOrigin::new_embedder_stack_state_origin() }
    }
}

impl __optional_copy_base<GarbageCollector> {
    #[inline]
    pub unsafe fn new_garbage_collector() -> Self {
        Self { base: OptionalStorageBaseGarbageCollector::new_garbage_collector() }
    }
}

impl __optional_copy_base<HeapEntryType> {
    #[inline]
    pub unsafe fn new_heap_entry_type() -> Self {
        Self { base: OptionalStorageBaseHeapEntryType::new_heap_entry_type() }
    }
}

impl __optional_copy_base<WorklistTarget> {
    #[inline]
    pub unsafe fn new_worklist_target() -> Self {
        Self { base: OptionalStorageBaseWorklistTarget::new_worklist_target() }
    }
}

impl __optional_copy_base<MessageTemplate> {
    #[inline]
    pub unsafe fn new_message_template() -> Self {
        Self { base: OptionalStorageBaseMessageTemplate::new_message_template() }
    }
}

impl __optional_copy_base<PerThreadAssertScopeEmpty<false>> {
    #[inline]
    pub unsafe fn with_in_place_t(p1: in_place_t) -> Self {
        Self { base: OptionalStorageBaseDisallowGarbageCollection::with_in_place_t(p1) }
    }
}

impl __optional_copy_base<RootIndex> {
    #[inline]
    pub unsafe fn new_root_index() -> Self { Self { base: OptionalStorageBaseRootIndex::new_root_index() } }
}

impl __optional_copy_base<FunctionId> {
    #[inline]
    pub unsafe fn new_function_id() -> Self { Self { base: OptionalStorageBaseFunctionId::new_function_id() } }
}

impl __optional_copy_base<*mut VariableProxy> {
    #[inline]
    pub unsafe fn with_in_place_t_and__mutrtcvoid(p1: in_place_t, p2: *mut *mut rt::c_void) -> Self {
        Self { base: OptionalStorageBaseVariableProxy::with_in_place_t_and__mutrtcvoid(p1, p2) }
    }
}

impl __optional_copy_base<FlagsCondition> {
    #[inline]
    pub unsafe fn new_flags_condition() -> Self {
        Self { base: OptionalStorageBaseFlagsCondition::new_flags_condition() }
    }
}

impl __optional_copy_base<types::Type> {
    #[inline]
    pub unsafe fn with_in_place_t_and_float64_type(p1: in_place_t, p2: *mut FloatType<64>) -> Self {
        Self { base: OptionalStorageBaseType_3::with_in_place_t_and_float64_type(p1, p2) }
    }
}

impl __optional_copy_base<Bytecode> {
    #[inline]
    pub unsafe fn new_bytecode() -> Self { Self { base: OptionalStorageBaseBytecode::new_bytecode() } }
}

impl __optional_copy_base<MaglevPhase> {
    #[inline]
    pub unsafe fn new_maglev_phase() -> Self { Self { base: OptionalStorageBaseMaglevPhase::new_maglev_phase() } }
}

impl __optional_copy_base<ProcessResult> {
    #[inline]
    pub unsafe fn new_process_result() -> Self { Self { base: OptionalStorageBaseProcessResult::new_process_result() } }
}

impl __optional_copy_base<*mut ValueNode> {
    #[inline]
    pub unsafe fn with_in_place_t_and_float64_constant(p1: in_place_t, p2: *mut Float64Constant) -> Self {
        Self { base: OptionalStorageBaseValueNodePtr::with_in_place_t_and_float64_constant(p1, p2) }
    }
}

impl __optional_copy_base<regexp_bytecodes::Bytecode> {
    #[inline]
    pub unsafe fn new_bytecode() -> Self { Self { base: OptionalStorageBaseBytecode_2::new_bytecode() } }
}

impl __optional_copy_base<AddressType> {
    #[inline]
    pub unsafe fn new_address_type() -> Self { Self { base: OptionalStorageBaseAddressType::new_address_type() } }
}

impl __optional_copy_base<ModuleWireBytes> {
    #[inline]
    pub unsafe fn with_in_place_t_and__u8(p1: in_place_t, p2: span<u8, *const u8>) -> Self {
        Self { base: OptionalStorageBaseModuleWireBytes::with_in_place_t_and__u8(p1, p2) }
    }
}

impl __optional_copy_base<ValueKind> {
    #[inline]
    pub unsafe fn new_value_kind() -> Self { Self { base: OptionalStorageBaseValueKind::new_value_kind() } }
}

impl __optional_copy_base<ValueType> {
    #[inline]
    pub unsafe fn with_in_place_t_and_independent_heap_type(p1: in_place_t, p2: IndependentHeapType) -> Self {
        Self { base: OptionalStorageBaseValueType::with_in_place_t_and_independent_heap_type(p1, p2) }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_independent_value_type(p1: in_place_t, p2: IndependentValueType) -> Self {
        Self { base: OptionalStorageBaseValueType::with_in_place_t_and_independent_value_type(p1, p2) }
    }
}

impl OptionalCopyBaseCheckedAllocationSampler {
    #[inline]
    pub unsafe fn with_in_place_t_heap_base(p1: in_place_t, p2: *mut HeapBase, p3: *mut AllocationSampler) -> Self {
        Self {
            base: OptionalStorageBaseCheckedAllocationSampler::with_in_place_t_and_heap_base(p1, p2, p3),
            _of: std::marker::PhantomData,
        }
    }
}

impl OptionalCopyBaseUnicodeString {
    #[inline]
    pub unsafe fn construct_with_in_place_t_false(this: *mut Self, p1: in_place_t, p2: *mut UnicodeString) {
        OptionalStorageBaseUnicodeString::construct_with_in_place_t_2(
            this as *mut OptionalStorageBaseUnicodeString,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn destroy_unicode_string(this: *mut Self) {
        OptionalStorageBaseUnicodeString::destroy_unicode_string(this as *mut OptionalStorageBaseUnicodeString);
    }
}

impl OptionalCopyBaseJitPageReferencePair {
    #[inline]
    pub unsafe fn destroy_jit_page_reference(this: *mut Self) {
        OptionalStorageBaseJitPageReferencePair::destroy_jit_page_reference(
            this as *mut OptionalStorageBaseJitPageReferencePair,
        );
    }
}

impl OptionalCopyBaseNativeModule {
    #[inline]
    pub unsafe fn with_in_place_t_native_module(p1: in_place_t, p2: shared_ptr<NativeModule>) -> Self {
        Self {
            base: OptionalStorageBaseNativeModule::with_in_place_t_and__in_place_t(p1, p2),
            _of: std::marker::PhantomData,
        }
    }
}

impl OptionalCopyBaseRwxMemoryWriteScope {
    #[inline]
    pub unsafe fn with_in_place_t_rwx_memory_write_scope(p1: in_place_t, p2: *const [i8; 22]) -> Self {
        Self {
            base: OptionalStorageBaseRwxMemoryWriteScope::with_in_place_t_and__i8_array(p1, p2),
            _of: std::marker::PhantomData,
        }
    }
}

impl OptionalCopyBaseFlatContent {
    #[inline]
    pub unsafe fn with_in_place_t_flat_content(p1: in_place_t, p2: *mut FlatContent) -> Self {
        Self {
            base: OptionalStorageBaseFlatContent::with_in_place_t_and_flat_content(p1, p2),
            _of: std::marker::PhantomData,
        }
    }
}

impl OptionalCopyBasePipelineState {
    #[inline]
    pub unsafe fn construct_with_in_place_t_isolate(
        this: *mut Self,
        p1: in_place_t,
        p2: *mut Isolate,
        p3: Handle<SharedFunctionInfo>,
        p4: *mut OptimizedCompilationInfo,
        p5: *mut ZoneStats,
    ) {
        OptionalStorageBasePipelineState::construct_with_in_place_t_isolate(
            this as *mut OptionalStorageBasePipelineState,
            p1,
            p2,
            p3,
            p4,
            p5,
        );
    }
}

impl OptionalMoveBaseBool {
    #[inline]
    pub unsafe fn with_in_place_t_and__bool_ptr_ref(p1: in_place_t, p2: *const bool) -> Self {
        Self {
            base: __optional_copy_base::<bool>::with_in_place_t_and__bool_ptr_ref(p1, p2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and__i32(p1: in_place_t, p2: i32) -> Self {
        Self { base: __optional_copy_base::<bool>::with_in_place_t_and__i32(p1, p2), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn new_bool() -> Self {
        Self { base: __optional_copy_base::<bool>::new_bool(), _of: std::marker::PhantomData }
    }
}

impl OptionalMoveBaseCompilationDependency {
    #[inline]
    pub unsafe fn with_in_place_t_and_field_constness_dependency(
        p1: in_place_t,
        p2: *mut FieldConstnessDependency,
    ) -> Self {
        Self {
            base: __optional_copy_base::<*const CompilationDependency>::with_in_place_t_and_field_constness_dependency(
                p1, p2,
            ),
            _of: std::marker::PhantomData,
        }
    }
}

impl OptionalMoveBaseOperator {
    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_compressed_pointerk_compressed_no_write_barrier_operator(
        p1: in_place_t,
        p2: *const StorePairkCompressedPointerkCompressedNoWriteBarrierOperator,
    ) -> Self {
        Self { base: __optional_copy_base::<*const Operator>::with_in_place_t_and_store_pairk_compressed_pointerk_compressed_no_write_barrier_operator(p1, p2), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_compressedk_compressed_no_write_barrier_operator(
        p1: in_place_t,
        p2: *const StorePairkCompressedkCompressedNoWriteBarrierOperator,
    ) -> Self {
        Self { base: __optional_copy_base::<*const Operator>::with_in_place_t_and_store_pairk_compressedk_compressed_no_write_barrier_operator(p1, p2), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_compressed_pointerk_tagged_no_write_barrier_operator(
        p1: in_place_t,
        p2: *const StorePairkCompressedPointerkTaggedNoWriteBarrierOperator,
    ) -> Self {
        Self { base: __optional_copy_base::<*const Operator>::with_in_place_t_and_store_pairk_compressed_pointerk_tagged_no_write_barrier_operator(p1, p2), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_word32k_tagged_pointer_no_write_barrier_operator(
        p1: in_place_t,
        p2: *const StorePairkWord32kTaggedPointerNoWriteBarrierOperator,
    ) -> Self {
        Self { base: __optional_copy_base::<*const Operator>::with_in_place_t_and_store_pairk_word32k_tagged_pointer_no_write_barrier_operator(p1, p2), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_taggedk_tagged_no_write_barrier_operator(
        p1: in_place_t,
        p2: *const StorePairkTaggedkTaggedNoWriteBarrierOperator,
    ) -> Self {
        Self { base: __optional_copy_base::<*const Operator>::with_in_place_t_and_store_pairk_taggedk_tagged_no_write_barrier_operator(p1, p2), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_compressed_pointerk_compressed_pointer_no_write_barrier_operator(
        p1: in_place_t,
        p2: *const StorePairkCompressedPointerkCompressedPointerNoWriteBarrierOperator,
    ) -> Self {
        Self { base: __optional_copy_base::<*const Operator>::with_in_place_t_and_store_pairk_compressed_pointerk_compressed_pointer_no_write_barrier_operator(p1, p2), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_tagged_pointerk_compressed_no_write_barrier_operator(
        p1: in_place_t,
        p2: *const StorePairkTaggedPointerkCompressedNoWriteBarrierOperator,
    ) -> Self {
        Self { base: __optional_copy_base::<*const Operator>::with_in_place_t_and_store_pairk_tagged_pointerk_compressed_no_write_barrier_operator(p1, p2), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_compressed_pointerk_tagged_signed_no_write_barrier_operator(
        p1: in_place_t,
        p2: *const StorePairkCompressedPointerkTaggedSignedNoWriteBarrierOperator,
    ) -> Self {
        Self { base: __optional_copy_base::<*const Operator>::with_in_place_t_and_store_pairk_compressed_pointerk_tagged_signed_no_write_barrier_operator(p1, p2), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_compressedk_tagged_no_write_barrier_operator(
        p1: in_place_t,
        p2: *const StorePairkCompressedkTaggedNoWriteBarrierOperator,
    ) -> Self {
        Self { base: __optional_copy_base::<*const Operator>::with_in_place_t_and_store_pairk_compressedk_tagged_no_write_barrier_operator(p1, p2), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_compressed_pointerk_word32_no_write_barrier_operator(
        p1: in_place_t,
        p2: *const StorePairkCompressedPointerkWord32NoWriteBarrierOperator,
    ) -> Self {
        Self { base: __optional_copy_base::<*const Operator>::with_in_place_t_and_store_pairk_compressed_pointerk_word32_no_write_barrier_operator(p1, p2), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_compressedk_compressed_pointer_no_write_barrier_operator(
        p1: in_place_t,
        p2: *const StorePairkCompressedkCompressedPointerNoWriteBarrierOperator,
    ) -> Self {
        Self { base: __optional_copy_base::<*const Operator>::with_in_place_t_and_store_pairk_compressedk_compressed_pointer_no_write_barrier_operator(p1, p2), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_tagged_signedk_tagged_pointer_no_write_barrier_operator(
        p1: in_place_t,
        p2: *const StorePairkTaggedSignedkTaggedPointerNoWriteBarrierOperator,
    ) -> Self {
        Self { base: __optional_copy_base::<*const Operator>::with_in_place_t_and_store_pairk_tagged_signedk_tagged_pointer_no_write_barrier_operator(p1, p2), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_taggedk_compressed_pointer_no_write_barrier_operator(
        p1: in_place_t,
        p2: *const StorePairkTaggedkCompressedPointerNoWriteBarrierOperator,
    ) -> Self {
        Self { base: __optional_copy_base::<*const Operator>::with_in_place_t_and_store_pairk_taggedk_compressed_pointer_no_write_barrier_operator(p1, p2), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_tagged_signedk_tagged_signed_no_write_barrier_operator(
        p1: in_place_t,
        p2: *const StorePairkTaggedSignedkTaggedSignedNoWriteBarrierOperator,
    ) -> Self {
        Self { base: __optional_copy_base::<*const Operator>::with_in_place_t_and_store_pairk_tagged_signedk_tagged_signed_no_write_barrier_operator(p1, p2), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_word32k_compressed_pointer_no_write_barrier_operator(
        p1: in_place_t,
        p2: *const StorePairkWord32kCompressedPointerNoWriteBarrierOperator,
    ) -> Self {
        Self { base: __optional_copy_base::<*const Operator>::with_in_place_t_and_store_pairk_word32k_compressed_pointer_no_write_barrier_operator(p1, p2), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_tagged_signedk_word32_no_write_barrier_operator(
        p1: in_place_t,
        p2: *const StorePairkTaggedSignedkWord32NoWriteBarrierOperator,
    ) -> Self {
        Self { base: __optional_copy_base::<*const Operator>::with_in_place_t_and_store_pairk_tagged_signedk_word32_no_write_barrier_operator(p1, p2), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_taggedk_tagged_signed_no_write_barrier_operator(
        p1: in_place_t,
        p2: *const StorePairkTaggedkTaggedSignedNoWriteBarrierOperator,
    ) -> Self {
        Self { base: __optional_copy_base::<*const Operator>::with_in_place_t_and_store_pairk_taggedk_tagged_signed_no_write_barrier_operator(p1, p2), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_word32k_tagged_signed_no_write_barrier_operator(
        p1: in_place_t,
        p2: *const StorePairkWord32kTaggedSignedNoWriteBarrierOperator,
    ) -> Self {
        Self { base: __optional_copy_base::<*const Operator>::with_in_place_t_and_store_pairk_word32k_tagged_signed_no_write_barrier_operator(p1, p2), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_taggedk_word32_no_write_barrier_operator(
        p1: in_place_t,
        p2: *const StorePairkTaggedkWord32NoWriteBarrierOperator,
    ) -> Self {
        Self { base: __optional_copy_base::<*const Operator>::with_in_place_t_and_store_pairk_taggedk_word32_no_write_barrier_operator(p1, p2), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_tagged_pointerk_compressed_pointer_no_write_barrier_operator(
        p1: in_place_t,
        p2: *const StorePairkTaggedPointerkCompressedPointerNoWriteBarrierOperator,
    ) -> Self {
        Self { base: __optional_copy_base::<*const Operator>::with_in_place_t_and_store_pairk_tagged_pointerk_compressed_pointer_no_write_barrier_operator(p1, p2), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_word64k_word64_no_write_barrier_operator(
        p1: in_place_t,
        p2: *const StorePairkWord64kWord64NoWriteBarrierOperator,
    ) -> Self {
        Self { base: __optional_copy_base::<*const Operator>::with_in_place_t_and_store_pairk_word64k_word64_no_write_barrier_operator(p1, p2), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_word32k_tagged_no_write_barrier_operator(
        p1: in_place_t,
        p2: *const StorePairkWord32kTaggedNoWriteBarrierOperator,
    ) -> Self {
        Self { base: __optional_copy_base::<*const Operator>::with_in_place_t_and_store_pairk_word32k_tagged_no_write_barrier_operator(p1, p2), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_compressedk_tagged_pointer_no_write_barrier_operator(
        p1: in_place_t,
        p2: *const StorePairkCompressedkTaggedPointerNoWriteBarrierOperator,
    ) -> Self {
        Self { base: __optional_copy_base::<*const Operator>::with_in_place_t_and_store_pairk_compressedk_tagged_pointer_no_write_barrier_operator(p1, p2), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_tagged_signedk_compressed_pointer_no_write_barrier_operator(
        p1: in_place_t,
        p2: *const StorePairkTaggedSignedkCompressedPointerNoWriteBarrierOperator,
    ) -> Self {
        Self { base: __optional_copy_base::<*const Operator>::with_in_place_t_and_store_pairk_tagged_signedk_compressed_pointer_no_write_barrier_operator(p1, p2), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_word32k_word32_no_write_barrier_operator(
        p1: in_place_t,
        p2: *const StorePairkWord32kWord32NoWriteBarrierOperator,
    ) -> Self {
        Self { base: __optional_copy_base::<*const Operator>::with_in_place_t_and_store_pairk_word32k_word32_no_write_barrier_operator(p1, p2), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_compressedk_tagged_signed_no_write_barrier_operator(
        p1: in_place_t,
        p2: *const StorePairkCompressedkTaggedSignedNoWriteBarrierOperator,
    ) -> Self {
        Self { base: __optional_copy_base::<*const Operator>::with_in_place_t_and_store_pairk_compressedk_tagged_signed_no_write_barrier_operator(p1, p2), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_tagged_pointerk_word32_no_write_barrier_operator(
        p1: in_place_t,
        p2: *const StorePairkTaggedPointerkWord32NoWriteBarrierOperator,
    ) -> Self {
        Self { base: __optional_copy_base::<*const Operator>::with_in_place_t_and_store_pairk_tagged_pointerk_word32_no_write_barrier_operator(p1, p2), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_tagged_pointerk_tagged_no_write_barrier_operator(
        p1: in_place_t,
        p2: *const StorePairkTaggedPointerkTaggedNoWriteBarrierOperator,
    ) -> Self {
        Self { base: __optional_copy_base::<*const Operator>::with_in_place_t_and_store_pairk_tagged_pointerk_tagged_no_write_barrier_operator(p1, p2), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_compressedk_word32_no_write_barrier_operator(
        p1: in_place_t,
        p2: *const StorePairkCompressedkWord32NoWriteBarrierOperator,
    ) -> Self {
        Self { base: __optional_copy_base::<*const Operator>::with_in_place_t_and_store_pairk_compressedk_word32_no_write_barrier_operator(p1, p2), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_tagged_pointerk_tagged_signed_no_write_barrier_operator(
        p1: in_place_t,
        p2: *const StorePairkTaggedPointerkTaggedSignedNoWriteBarrierOperator,
    ) -> Self {
        Self { base: __optional_copy_base::<*const Operator>::with_in_place_t_and_store_pairk_tagged_pointerk_tagged_signed_no_write_barrier_operator(p1, p2), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_compressed_pointerk_tagged_pointer_no_write_barrier_operator(
        p1: in_place_t,
        p2: *const StorePairkCompressedPointerkTaggedPointerNoWriteBarrierOperator,
    ) -> Self {
        Self { base: __optional_copy_base::<*const Operator>::with_in_place_t_and_store_pairk_compressed_pointerk_tagged_pointer_no_write_barrier_operator(p1, p2), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_tagged_signedk_compressed_no_write_barrier_operator(
        p1: in_place_t,
        p2: *const StorePairkTaggedSignedkCompressedNoWriteBarrierOperator,
    ) -> Self {
        Self { base: __optional_copy_base::<*const Operator>::with_in_place_t_and_store_pairk_tagged_signedk_compressed_no_write_barrier_operator(p1, p2), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_word32k_compressed_no_write_barrier_operator(
        p1: in_place_t,
        p2: *const StorePairkWord32kCompressedNoWriteBarrierOperator,
    ) -> Self {
        Self { base: __optional_copy_base::<*const Operator>::with_in_place_t_and_store_pairk_word32k_compressed_no_write_barrier_operator(p1, p2), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_tagged_signedk_tagged_no_write_barrier_operator(
        p1: in_place_t,
        p2: *const StorePairkTaggedSignedkTaggedNoWriteBarrierOperator,
    ) -> Self {
        Self { base: __optional_copy_base::<*const Operator>::with_in_place_t_and_store_pairk_tagged_signedk_tagged_no_write_barrier_operator(p1, p2), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_taggedk_tagged_pointer_no_write_barrier_operator(
        p1: in_place_t,
        p2: *const StorePairkTaggedkTaggedPointerNoWriteBarrierOperator,
    ) -> Self {
        Self { base: __optional_copy_base::<*const Operator>::with_in_place_t_and_store_pairk_taggedk_tagged_pointer_no_write_barrier_operator(p1, p2), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_tagged_pointerk_tagged_pointer_no_write_barrier_operator(
        p1: in_place_t,
        p2: *const StorePairkTaggedPointerkTaggedPointerNoWriteBarrierOperator,
    ) -> Self {
        Self { base: __optional_copy_base::<*const Operator>::with_in_place_t_and_store_pairk_tagged_pointerk_tagged_pointer_no_write_barrier_operator(p1, p2), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_taggedk_compressed_no_write_barrier_operator(
        p1: in_place_t,
        p2: *const StorePairkTaggedkCompressedNoWriteBarrierOperator,
    ) -> Self {
        Self { base: __optional_copy_base::<*const Operator>::with_in_place_t_and_store_pairk_taggedk_compressed_no_write_barrier_operator(p1, p2), _of: std::marker::PhantomData }
    }
}

impl OptionalMoveBaseEmbedderStackState {
    #[inline]
    pub unsafe fn new_embedder_stack_state() -> Self {
        Self {
            base: __optional_copy_base::<EmbedderStackState>::new_embedder_stack_state(),
            _of: std::marker::PhantomData,
        }
    }
}

impl OptionalMoveBaseCollectionType {
    #[inline]
    pub unsafe fn new_collection_type() -> Self {
        Self { base: __optional_copy_base::<CollectionType>::new_collection_type(), _of: std::marker::PhantomData }
    }
}

impl OptionalMoveBaseF64 {
    #[inline]
    pub unsafe fn with_in_place_t_and__i32(p1: in_place_t, p2: i32) -> Self {
        Self { base: __optional_copy_base::<f64>::with_in_place_t_and__i32(p1, p2), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn new_f64() -> Self {
        Self { base: __optional_copy_base::<f64>::new_f64(), _of: std::marker::PhantomData }
    }
}

impl OptionalMoveBaseF32 {
    #[inline]
    pub unsafe fn new_f32() -> Self {
        Self { base: __optional_copy_base::<f32>::new_f32(), _of: std::marker::PhantomData }
    }
}

impl OptionalMoveBaseUCollationResult {
    #[inline]
    pub unsafe fn with_in_place_t_and__u32(p1: in_place_t, p2: u32) -> Self {
        Self { base: __optional_copy_base::<i32>::with_in_place_t_and__u32(p1, p2), _of: std::marker::PhantomData }
    }
}

impl OptionalMoveBaseIsize {
    #[inline]
    pub unsafe fn new_isize() -> Self {
        Self { base: __optional_copy_base::<isize>::new_isize(), _of: std::marker::PhantomData }
    }
}

impl OptionalMoveBaseUsizeOptional {
    #[inline]
    pub unsafe fn with_in_place_t_and__in_place_t(p1: in_place_t, p2: usize) -> Self {
        Self {
            base: __optional_copy_base::<optional<usize>>::with_in_place_t_and__in_place_t(p1, p2),
            _of: std::marker::PhantomData,
        }
    }
}

impl OptionalMoveBaseUnitValue {
    #[inline]
    pub unsafe fn with_in_place_t_and__i32(p1: in_place_t, p2: i32) -> Self {
        Self { base: __optional_copy_base::<u32>::with_in_place_t_and__i32(p1, p2), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and__usize(p1: in_place_t, p2: usize) -> Self {
        Self { base: __optional_copy_base::<u32>::with_in_place_t_and__usize(p1, p2), _of: std::marker::PhantomData }
    }
}

impl OptionalMoveBaseElementOfImplCorpusType {
    #[inline]
    pub unsafe fn with_in_place_t_and__f64(p1: in_place_t, p2: f64) -> Self {
        Self { base: __optional_copy_base::<usize>::with_in_place_t_and__f64(p1, p2), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and__isize(p1: in_place_t, p2: isize) -> Self {
        Self { base: __optional_copy_base::<usize>::with_in_place_t_and__isize(p1, p2), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and__u32(p1: in_place_t, p2: u32) -> Self {
        Self { base: __optional_copy_base::<usize>::with_in_place_t_and__u32(p1, p2), _of: std::marker::PhantomData }
    }
}

impl OptionalMoveBaseIsolatePriority {
    #[inline]
    pub unsafe fn new_isolate_priority() -> Self {
        Self { base: __optional_copy_base::<IsolatePriority>::new_isolate_priority(), _of: std::marker::PhantomData }
    }
}

impl OptionalMoveBaseCompatibilityCheckResult {
    #[inline]
    pub unsafe fn new_compatibility_check_result() -> Self {
        Self {
            base: __optional_copy_base::<CompatibilityCheckResult>::new_compatibility_check_result(),
            _of: std::marker::PhantomData,
        }
    }
}

impl OptionalMoveBaseAllocationSpace {
    #[inline]
    pub unsafe fn new_allocation_space() -> Self {
        Self { base: __optional_copy_base::<AllocationSpace>::new_allocation_space(), _of: std::marker::PhantomData }
    }
}

impl OptionalMoveBaseAllocationType {
    #[inline]
    pub unsafe fn new_allocation_type() -> Self {
        Self { base: __optional_copy_base::<AllocationType>::new_allocation_type(), _of: std::marker::PhantomData }
    }
}

impl OptionalMoveBaseBailoutReason {
    #[inline]
    pub unsafe fn new_bailout_reason() -> Self {
        Self { base: __optional_copy_base::<BailoutReason>::new_bailout_reason(), _of: std::marker::PhantomData }
    }
}

impl OptionalMoveBaseCodeKind {
    #[inline]
    pub unsafe fn new_code_kind() -> Self {
        Self { base: __optional_copy_base::<CodeKind>::new_code_kind(), _of: std::marker::PhantomData }
    }
}

impl OptionalMoveBaseCpuFeature {
    #[inline]
    pub unsafe fn new_cpu_feature() -> Self {
        Self { base: __optional_copy_base::<CpuFeature>::new_cpu_feature(), _of: std::marker::PhantomData }
    }
}

impl OptionalMoveBaseElementsKind {
    #[inline]
    pub unsafe fn new_elements_kind() -> Self {
        Self { base: __optional_copy_base::<ElementsKind>::new_elements_kind(), _of: std::marker::PhantomData }
    }
}

impl OptionalMoveBaseEmbedderStackStateOrigin {
    #[inline]
    pub unsafe fn new_embedder_stack_state_origin() -> Self {
        Self {
            base: __optional_copy_base::<EmbedderStackStateOrigin>::new_embedder_stack_state_origin(),
            _of: std::marker::PhantomData,
        }
    }
}

impl OptionalMoveBaseGarbageCollector {
    #[inline]
    pub unsafe fn new_garbage_collector() -> Self {
        Self { base: __optional_copy_base::<GarbageCollector>::new_garbage_collector(), _of: std::marker::PhantomData }
    }
}

impl OptionalMoveBaseHeapEntryType {
    #[inline]
    pub unsafe fn new_heap_entry_type() -> Self {
        Self { base: __optional_copy_base::<HeapEntryType>::new_heap_entry_type(), _of: std::marker::PhantomData }
    }
}

impl OptionalMoveBaseWorklistTarget {
    #[inline]
    pub unsafe fn new_worklist_target() -> Self {
        Self { base: __optional_copy_base::<WorklistTarget>::new_worklist_target(), _of: std::marker::PhantomData }
    }
}

impl OptionalMoveBaseMessageTemplate {
    #[inline]
    pub unsafe fn new_message_template() -> Self {
        Self { base: __optional_copy_base::<MessageTemplate>::new_message_template(), _of: std::marker::PhantomData }
    }
}

impl OptionalMoveBaseDisallowGarbageCollection {
    #[inline]
    pub unsafe fn with_in_place_t(p1: in_place_t) -> Self {
        Self {
            base: __optional_copy_base::<PerThreadAssertScopeEmpty<false>>::with_in_place_t(p1),
            _of: std::marker::PhantomData,
        }
    }
}

impl OptionalMoveBaseRootIndex {
    #[inline]
    pub unsafe fn new_root_index() -> Self {
        Self { base: __optional_copy_base::<RootIndex>::new_root_index(), _of: std::marker::PhantomData }
    }
}

impl OptionalMoveBaseFunctionId {
    #[inline]
    pub unsafe fn new_function_id() -> Self {
        Self { base: __optional_copy_base::<FunctionId>::new_function_id(), _of: std::marker::PhantomData }
    }
}

impl OptionalMoveBaseVariableProxy {
    #[inline]
    pub unsafe fn with_in_place_t_and__mutrtcvoid(p1: in_place_t, p2: *mut *mut rt::c_void) -> Self {
        Self {
            base: __optional_copy_base::<*mut VariableProxy>::with_in_place_t_and__mutrtcvoid(p1, p2),
            _of: std::marker::PhantomData,
        }
    }
}

impl OptionalMoveBaseFlagsCondition {
    #[inline]
    pub unsafe fn new_flags_condition() -> Self {
        Self { base: __optional_copy_base::<FlagsCondition>::new_flags_condition(), _of: std::marker::PhantomData }
    }
}

impl OptionalMoveBaseType_3 {
    #[inline]
    pub unsafe fn with_in_place_t_and_float64_type(p1: in_place_t, p2: *mut FloatType<64>) -> Self {
        Self {
            base: __optional_copy_base::<types::Type>::with_in_place_t_and_float64_type(p1, p2),
            _of: std::marker::PhantomData,
        }
    }
}

impl OptionalMoveBaseBytecode {
    #[inline]
    pub unsafe fn new_bytecode() -> Self {
        Self { base: __optional_copy_base::<Bytecode>::new_bytecode(), _of: std::marker::PhantomData }
    }
}

impl OptionalMoveBaseMaglevPhase {
    #[inline]
    pub unsafe fn new_maglev_phase() -> Self {
        Self { base: __optional_copy_base::<MaglevPhase>::new_maglev_phase(), _of: std::marker::PhantomData }
    }
}

impl OptionalMoveBaseProcessResult {
    #[inline]
    pub unsafe fn new_process_result() -> Self {
        Self { base: __optional_copy_base::<ProcessResult>::new_process_result(), _of: std::marker::PhantomData }
    }
}

impl OptionalMoveBaseValueNodePtr {
    #[inline]
    pub unsafe fn with_in_place_t_and_float64_constant(p1: in_place_t, p2: *mut Float64Constant) -> Self {
        Self {
            base: __optional_copy_base::<*mut ValueNode>::with_in_place_t_and_float64_constant(p1, p2),
            _of: std::marker::PhantomData,
        }
    }
}

impl OptionalMoveBaseBytecode_2 {
    #[inline]
    pub unsafe fn new_bytecode() -> Self {
        Self { base: __optional_copy_base::<regexp_bytecodes::Bytecode>::new_bytecode(), _of: std::marker::PhantomData }
    }
}

impl OptionalMoveBaseAddressType {
    #[inline]
    pub unsafe fn new_address_type() -> Self {
        Self { base: __optional_copy_base::<AddressType>::new_address_type(), _of: std::marker::PhantomData }
    }
}

impl OptionalMoveBaseModuleWireBytes {
    #[inline]
    pub unsafe fn with_in_place_t_and__u8(p1: in_place_t, p2: span<u8, *const u8>) -> Self {
        Self {
            base: __optional_copy_base::<ModuleWireBytes>::with_in_place_t_and__u8(p1, p2),
            _of: std::marker::PhantomData,
        }
    }
}

impl OptionalMoveBaseValueKind {
    #[inline]
    pub unsafe fn new_value_kind() -> Self {
        Self { base: __optional_copy_base::<ValueKind>::new_value_kind(), _of: std::marker::PhantomData }
    }
}

impl OptionalMoveBaseValueType {
    #[inline]
    pub unsafe fn with_in_place_t_and_independent_heap_type(p1: in_place_t, p2: IndependentHeapType) -> Self {
        Self {
            base: __optional_copy_base::<ValueType>::with_in_place_t_and_independent_heap_type(p1, p2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_independent_value_type(p1: in_place_t, p2: IndependentValueType) -> Self {
        Self {
            base: __optional_copy_base::<ValueType>::with_in_place_t_and_independent_value_type(p1, p2),
            _of: std::marker::PhantomData,
        }
    }
}

impl OptionalMoveBaseCheckedAllocationSampler {
    #[inline]
    pub unsafe fn with_in_place_t_heap_base(p1: in_place_t, p2: *mut HeapBase, p3: *mut AllocationSampler) -> Self {
        Self {
            base: OptionalCopyBaseCheckedAllocationSampler::with_in_place_t_heap_base(p1, p2, p3),
            _of: std::marker::PhantomData,
        }
    }
}

impl OptionalMoveBaseUnicodeString {
    #[inline]
    pub unsafe fn construct_with_in_place_t_false(this: *mut Self, p1: in_place_t, p2: *mut UnicodeString) {
        OptionalCopyBaseUnicodeString::construct_with_in_place_t_false(
            this as *mut OptionalCopyBaseUnicodeString,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn destroy_unicode_string(this: *mut Self) {
        OptionalCopyBaseUnicodeString::destroy_unicode_string(this as *mut OptionalCopyBaseUnicodeString);
    }
}

impl OptionalMoveBaseJitPageReferencePair {
    #[inline]
    pub unsafe fn destroy_jit_page_reference(this: *mut Self) {
        OptionalCopyBaseJitPageReferencePair::destroy_jit_page_reference(
            this as *mut OptionalCopyBaseJitPageReferencePair,
        );
    }
}

impl OptionalMoveBaseNativeModule {
    #[inline]
    pub unsafe fn with_in_place_t_native_module(p1: in_place_t, p2: shared_ptr<NativeModule>) -> Self {
        Self {
            base: OptionalCopyBaseNativeModule::with_in_place_t_native_module(p1, p2),
            _of: std::marker::PhantomData,
        }
    }
}

impl OptionalMoveBaseRwxMemoryWriteScope {
    #[inline]
    pub unsafe fn with_in_place_t_rwx_memory_write_scope(p1: in_place_t, p2: *const [i8; 22]) -> Self {
        Self {
            base: OptionalCopyBaseRwxMemoryWriteScope::with_in_place_t_rwx_memory_write_scope(p1, p2),
            _of: std::marker::PhantomData,
        }
    }
}

impl OptionalMoveBaseFlatContent {
    #[inline]
    pub unsafe fn with_in_place_t_flat_content(p1: in_place_t, p2: *mut FlatContent) -> Self {
        Self { base: OptionalCopyBaseFlatContent::with_in_place_t_flat_content(p1, p2), _of: std::marker::PhantomData }
    }
}

impl OptionalMoveBasePipelineState {
    #[inline]
    pub unsafe fn construct_with_in_place_t_isolate(
        this: *mut Self,
        p1: in_place_t,
        p2: *mut Isolate,
        p3: Handle<SharedFunctionInfo>,
        p4: *mut OptimizedCompilationInfo,
        p5: *mut ZoneStats,
    ) {
        OptionalCopyBasePipelineState::construct_with_in_place_t_isolate(
            this as *mut OptionalCopyBasePipelineState,
            p1,
            p2,
            p3,
            p4,
            p5,
        );
    }
}

impl OptionalMoveBaseStringBasicString {
    #[inline]
    pub unsafe fn construct_move_string(this: *mut Self, __opt: *mut Self) {
        let made = OptionalCopyBaseStringBasicString::new();
        rt::copy_bytes(
            this as *mut u8,
            &raw const made as *const u8,
            offset_of!(OptionalCopyBaseStringBasicString, base.base.__engaged) + size_of::<bool>(),
        );
        OptionalStorageBaseStringBasicString::__construct_from_string___optional_move_base(
            &raw mut (*this).base.base,
            __opt,
        );
    }
}

impl OptionalMoveBaseVariablePairZoneVector {
    #[inline]
    pub unsafe fn construct_move_variable(this: *mut Self, __opt: *mut Self) {
        let made = OptionalCopyBaseVariable::new();
        rt::copy_bytes(
            this as *mut u8,
            &raw const made as *const u8,
            offset_of!(OptionalCopyBaseVariable, base.base.__engaged) + size_of::<bool>(),
        );
        OptionalStorageBaseVariablePairZoneVector::__construct_from_variable(&raw mut (*this).base.base, __opt);
    }
}

impl __optional_copy_assign_base<bool> {
    #[inline]
    pub unsafe fn new_bool() -> Self { Self { base: OptionalMoveBaseBool::new_bool() } }

    #[inline]
    pub unsafe fn with_in_place_t_and__bool_ptr_ref(p1: in_place_t, p2: *const bool) -> Self {
        Self { base: OptionalMoveBaseBool::with_in_place_t_and__bool_ptr_ref(p1, p2) }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and__i32(p1: in_place_t, p2: i32) -> Self {
        Self { base: OptionalMoveBaseBool::with_in_place_t_and__i32(p1, p2) }
    }
}

impl __optional_copy_assign_base<*const CompilationDependency> {
    #[inline]
    pub unsafe fn with_in_place_t_and_field_constness_dependency(
        p1: in_place_t,
        p2: *mut FieldConstnessDependency,
    ) -> Self {
        Self { base: OptionalMoveBaseCompilationDependency::with_in_place_t_and_field_constness_dependency(p1, p2) }
    }
}

impl __optional_copy_assign_base<*const Operator> {
    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_compressed_pointerk_compressed_no_write_barrier_operator(
        p1: in_place_t,
        p2: *const StorePairkCompressedPointerkCompressedNoWriteBarrierOperator,
    ) -> Self {
        Self { base: OptionalMoveBaseOperator::with_in_place_t_and_store_pairk_compressed_pointerk_compressed_no_write_barrier_operator(p1, p2) }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_compressedk_compressed_no_write_barrier_operator(
        p1: in_place_t,
        p2: *const StorePairkCompressedkCompressedNoWriteBarrierOperator,
    ) -> Self {
        Self { base: OptionalMoveBaseOperator::with_in_place_t_and_store_pairk_compressedk_compressed_no_write_barrier_operator(p1, p2) }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_compressed_pointerk_tagged_no_write_barrier_operator(
        p1: in_place_t,
        p2: *const StorePairkCompressedPointerkTaggedNoWriteBarrierOperator,
    ) -> Self {
        Self { base: OptionalMoveBaseOperator::with_in_place_t_and_store_pairk_compressed_pointerk_tagged_no_write_barrier_operator(p1, p2) }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_word32k_tagged_pointer_no_write_barrier_operator(
        p1: in_place_t,
        p2: *const StorePairkWord32kTaggedPointerNoWriteBarrierOperator,
    ) -> Self {
        Self { base: OptionalMoveBaseOperator::with_in_place_t_and_store_pairk_word32k_tagged_pointer_no_write_barrier_operator(p1, p2) }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_taggedk_tagged_no_write_barrier_operator(
        p1: in_place_t,
        p2: *const StorePairkTaggedkTaggedNoWriteBarrierOperator,
    ) -> Self {
        Self {
            base: OptionalMoveBaseOperator::with_in_place_t_and_store_pairk_taggedk_tagged_no_write_barrier_operator(
                p1, p2,
            ),
        }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_compressed_pointerk_compressed_pointer_no_write_barrier_operator(
        p1: in_place_t,
        p2: *const StorePairkCompressedPointerkCompressedPointerNoWriteBarrierOperator,
    ) -> Self {
        Self { base: OptionalMoveBaseOperator::with_in_place_t_and_store_pairk_compressed_pointerk_compressed_pointer_no_write_barrier_operator(p1, p2) }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_tagged_pointerk_compressed_no_write_barrier_operator(
        p1: in_place_t,
        p2: *const StorePairkTaggedPointerkCompressedNoWriteBarrierOperator,
    ) -> Self {
        Self { base: OptionalMoveBaseOperator::with_in_place_t_and_store_pairk_tagged_pointerk_compressed_no_write_barrier_operator(p1, p2) }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_compressed_pointerk_tagged_signed_no_write_barrier_operator(
        p1: in_place_t,
        p2: *const StorePairkCompressedPointerkTaggedSignedNoWriteBarrierOperator,
    ) -> Self {
        Self { base: OptionalMoveBaseOperator::with_in_place_t_and_store_pairk_compressed_pointerk_tagged_signed_no_write_barrier_operator(p1, p2) }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_compressedk_tagged_no_write_barrier_operator(
        p1: in_place_t,
        p2: *const StorePairkCompressedkTaggedNoWriteBarrierOperator,
    ) -> Self {
        Self {
            base:
                OptionalMoveBaseOperator::with_in_place_t_and_store_pairk_compressedk_tagged_no_write_barrier_operator(
                    p1, p2,
                ),
        }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_compressed_pointerk_word32_no_write_barrier_operator(
        p1: in_place_t,
        p2: *const StorePairkCompressedPointerkWord32NoWriteBarrierOperator,
    ) -> Self {
        Self { base: OptionalMoveBaseOperator::with_in_place_t_and_store_pairk_compressed_pointerk_word32_no_write_barrier_operator(p1, p2) }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_compressedk_compressed_pointer_no_write_barrier_operator(
        p1: in_place_t,
        p2: *const StorePairkCompressedkCompressedPointerNoWriteBarrierOperator,
    ) -> Self {
        Self { base: OptionalMoveBaseOperator::with_in_place_t_and_store_pairk_compressedk_compressed_pointer_no_write_barrier_operator(p1, p2) }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_tagged_signedk_tagged_pointer_no_write_barrier_operator(
        p1: in_place_t,
        p2: *const StorePairkTaggedSignedkTaggedPointerNoWriteBarrierOperator,
    ) -> Self {
        Self { base: OptionalMoveBaseOperator::with_in_place_t_and_store_pairk_tagged_signedk_tagged_pointer_no_write_barrier_operator(p1, p2) }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_taggedk_compressed_pointer_no_write_barrier_operator(
        p1: in_place_t,
        p2: *const StorePairkTaggedkCompressedPointerNoWriteBarrierOperator,
    ) -> Self {
        Self { base: OptionalMoveBaseOperator::with_in_place_t_and_store_pairk_taggedk_compressed_pointer_no_write_barrier_operator(p1, p2) }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_tagged_signedk_tagged_signed_no_write_barrier_operator(
        p1: in_place_t,
        p2: *const StorePairkTaggedSignedkTaggedSignedNoWriteBarrierOperator,
    ) -> Self {
        Self { base: OptionalMoveBaseOperator::with_in_place_t_and_store_pairk_tagged_signedk_tagged_signed_no_write_barrier_operator(p1, p2) }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_word32k_compressed_pointer_no_write_barrier_operator(
        p1: in_place_t,
        p2: *const StorePairkWord32kCompressedPointerNoWriteBarrierOperator,
    ) -> Self {
        Self { base: OptionalMoveBaseOperator::with_in_place_t_and_store_pairk_word32k_compressed_pointer_no_write_barrier_operator(p1, p2) }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_tagged_signedk_word32_no_write_barrier_operator(
        p1: in_place_t,
        p2: *const StorePairkTaggedSignedkWord32NoWriteBarrierOperator,
    ) -> Self {
        Self { base: OptionalMoveBaseOperator::with_in_place_t_and_store_pairk_tagged_signedk_word32_no_write_barrier_operator(p1, p2) }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_taggedk_tagged_signed_no_write_barrier_operator(
        p1: in_place_t,
        p2: *const StorePairkTaggedkTaggedSignedNoWriteBarrierOperator,
    ) -> Self {
        Self { base: OptionalMoveBaseOperator::with_in_place_t_and_store_pairk_taggedk_tagged_signed_no_write_barrier_operator(p1, p2) }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_word32k_tagged_signed_no_write_barrier_operator(
        p1: in_place_t,
        p2: *const StorePairkWord32kTaggedSignedNoWriteBarrierOperator,
    ) -> Self {
        Self { base: OptionalMoveBaseOperator::with_in_place_t_and_store_pairk_word32k_tagged_signed_no_write_barrier_operator(p1, p2) }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_taggedk_word32_no_write_barrier_operator(
        p1: in_place_t,
        p2: *const StorePairkTaggedkWord32NoWriteBarrierOperator,
    ) -> Self {
        Self {
            base: OptionalMoveBaseOperator::with_in_place_t_and_store_pairk_taggedk_word32_no_write_barrier_operator(
                p1, p2,
            ),
        }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_tagged_pointerk_compressed_pointer_no_write_barrier_operator(
        p1: in_place_t,
        p2: *const StorePairkTaggedPointerkCompressedPointerNoWriteBarrierOperator,
    ) -> Self {
        Self { base: OptionalMoveBaseOperator::with_in_place_t_and_store_pairk_tagged_pointerk_compressed_pointer_no_write_barrier_operator(p1, p2) }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_word64k_word64_no_write_barrier_operator(
        p1: in_place_t,
        p2: *const StorePairkWord64kWord64NoWriteBarrierOperator,
    ) -> Self {
        Self {
            base: OptionalMoveBaseOperator::with_in_place_t_and_store_pairk_word64k_word64_no_write_barrier_operator(
                p1, p2,
            ),
        }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_word32k_tagged_no_write_barrier_operator(
        p1: in_place_t,
        p2: *const StorePairkWord32kTaggedNoWriteBarrierOperator,
    ) -> Self {
        Self {
            base: OptionalMoveBaseOperator::with_in_place_t_and_store_pairk_word32k_tagged_no_write_barrier_operator(
                p1, p2,
            ),
        }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_compressedk_tagged_pointer_no_write_barrier_operator(
        p1: in_place_t,
        p2: *const StorePairkCompressedkTaggedPointerNoWriteBarrierOperator,
    ) -> Self {
        Self { base: OptionalMoveBaseOperator::with_in_place_t_and_store_pairk_compressedk_tagged_pointer_no_write_barrier_operator(p1, p2) }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_tagged_signedk_compressed_pointer_no_write_barrier_operator(
        p1: in_place_t,
        p2: *const StorePairkTaggedSignedkCompressedPointerNoWriteBarrierOperator,
    ) -> Self {
        Self { base: OptionalMoveBaseOperator::with_in_place_t_and_store_pairk_tagged_signedk_compressed_pointer_no_write_barrier_operator(p1, p2) }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_word32k_word32_no_write_barrier_operator(
        p1: in_place_t,
        p2: *const StorePairkWord32kWord32NoWriteBarrierOperator,
    ) -> Self {
        Self {
            base: OptionalMoveBaseOperator::with_in_place_t_and_store_pairk_word32k_word32_no_write_barrier_operator(
                p1, p2,
            ),
        }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_compressedk_tagged_signed_no_write_barrier_operator(
        p1: in_place_t,
        p2: *const StorePairkCompressedkTaggedSignedNoWriteBarrierOperator,
    ) -> Self {
        Self { base: OptionalMoveBaseOperator::with_in_place_t_and_store_pairk_compressedk_tagged_signed_no_write_barrier_operator(p1, p2) }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_tagged_pointerk_word32_no_write_barrier_operator(
        p1: in_place_t,
        p2: *const StorePairkTaggedPointerkWord32NoWriteBarrierOperator,
    ) -> Self {
        Self { base: OptionalMoveBaseOperator::with_in_place_t_and_store_pairk_tagged_pointerk_word32_no_write_barrier_operator(p1, p2) }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_tagged_pointerk_tagged_no_write_barrier_operator(
        p1: in_place_t,
        p2: *const StorePairkTaggedPointerkTaggedNoWriteBarrierOperator,
    ) -> Self {
        Self { base: OptionalMoveBaseOperator::with_in_place_t_and_store_pairk_tagged_pointerk_tagged_no_write_barrier_operator(p1, p2) }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_compressedk_word32_no_write_barrier_operator(
        p1: in_place_t,
        p2: *const StorePairkCompressedkWord32NoWriteBarrierOperator,
    ) -> Self {
        Self {
            base:
                OptionalMoveBaseOperator::with_in_place_t_and_store_pairk_compressedk_word32_no_write_barrier_operator(
                    p1, p2,
                ),
        }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_tagged_pointerk_tagged_signed_no_write_barrier_operator(
        p1: in_place_t,
        p2: *const StorePairkTaggedPointerkTaggedSignedNoWriteBarrierOperator,
    ) -> Self {
        Self { base: OptionalMoveBaseOperator::with_in_place_t_and_store_pairk_tagged_pointerk_tagged_signed_no_write_barrier_operator(p1, p2) }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_compressed_pointerk_tagged_pointer_no_write_barrier_operator(
        p1: in_place_t,
        p2: *const StorePairkCompressedPointerkTaggedPointerNoWriteBarrierOperator,
    ) -> Self {
        Self { base: OptionalMoveBaseOperator::with_in_place_t_and_store_pairk_compressed_pointerk_tagged_pointer_no_write_barrier_operator(p1, p2) }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_tagged_signedk_compressed_no_write_barrier_operator(
        p1: in_place_t,
        p2: *const StorePairkTaggedSignedkCompressedNoWriteBarrierOperator,
    ) -> Self {
        Self { base: OptionalMoveBaseOperator::with_in_place_t_and_store_pairk_tagged_signedk_compressed_no_write_barrier_operator(p1, p2) }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_word32k_compressed_no_write_barrier_operator(
        p1: in_place_t,
        p2: *const StorePairkWord32kCompressedNoWriteBarrierOperator,
    ) -> Self {
        Self {
            base:
                OptionalMoveBaseOperator::with_in_place_t_and_store_pairk_word32k_compressed_no_write_barrier_operator(
                    p1, p2,
                ),
        }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_tagged_signedk_tagged_no_write_barrier_operator(
        p1: in_place_t,
        p2: *const StorePairkTaggedSignedkTaggedNoWriteBarrierOperator,
    ) -> Self {
        Self { base: OptionalMoveBaseOperator::with_in_place_t_and_store_pairk_tagged_signedk_tagged_no_write_barrier_operator(p1, p2) }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_taggedk_tagged_pointer_no_write_barrier_operator(
        p1: in_place_t,
        p2: *const StorePairkTaggedkTaggedPointerNoWriteBarrierOperator,
    ) -> Self {
        Self { base: OptionalMoveBaseOperator::with_in_place_t_and_store_pairk_taggedk_tagged_pointer_no_write_barrier_operator(p1, p2) }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_tagged_pointerk_tagged_pointer_no_write_barrier_operator(
        p1: in_place_t,
        p2: *const StorePairkTaggedPointerkTaggedPointerNoWriteBarrierOperator,
    ) -> Self {
        Self { base: OptionalMoveBaseOperator::with_in_place_t_and_store_pairk_tagged_pointerk_tagged_pointer_no_write_barrier_operator(p1, p2) }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_taggedk_compressed_no_write_barrier_operator(
        p1: in_place_t,
        p2: *const StorePairkTaggedkCompressedNoWriteBarrierOperator,
    ) -> Self {
        Self {
            base:
                OptionalMoveBaseOperator::with_in_place_t_and_store_pairk_taggedk_compressed_no_write_barrier_operator(
                    p1, p2,
                ),
        }
    }
}

impl __optional_copy_assign_base<EmbedderStackState> {
    #[inline]
    pub unsafe fn new_embedder_stack_state() -> Self {
        Self { base: OptionalMoveBaseEmbedderStackState::new_embedder_stack_state() }
    }
}

impl __optional_copy_assign_base<CollectionType> {
    #[inline]
    pub unsafe fn new_collection_type() -> Self { Self { base: OptionalMoveBaseCollectionType::new_collection_type() } }
}

impl __optional_copy_assign_base<f64> {
    #[inline]
    pub unsafe fn new_f64() -> Self { Self { base: OptionalMoveBaseF64::new_f64() } }

    #[inline]
    pub unsafe fn with_in_place_t_and__i32(p1: in_place_t, p2: i32) -> Self {
        Self { base: OptionalMoveBaseF64::with_in_place_t_and__i32(p1, p2) }
    }
}

impl __optional_copy_assign_base<f32> {
    #[inline]
    pub unsafe fn new_f32() -> Self { Self { base: OptionalMoveBaseF32::new_f32() } }
}

impl __optional_copy_assign_base<i32> {
    #[inline]
    pub unsafe fn with_in_place_t_and__u32(p1: in_place_t, p2: u32) -> Self {
        Self { base: OptionalMoveBaseUCollationResult::with_in_place_t_and__u32(p1, p2) }
    }
}

impl __optional_copy_assign_base<isize> {
    #[inline]
    pub unsafe fn new_isize() -> Self { Self { base: OptionalMoveBaseIsize::new_isize() } }
}

impl __optional_copy_assign_base<optional<usize>> {
    #[inline]
    pub unsafe fn with_in_place_t_and__in_place_t(p1: in_place_t, p2: usize) -> Self {
        Self { base: OptionalMoveBaseUsizeOptional::with_in_place_t_and__in_place_t(p1, p2) }
    }
}

impl __optional_copy_assign_base<u32> {
    #[inline]
    pub unsafe fn with_in_place_t_and__i32(p1: in_place_t, p2: i32) -> Self {
        Self { base: OptionalMoveBaseUnitValue::with_in_place_t_and__i32(p1, p2) }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and__usize(p1: in_place_t, p2: usize) -> Self {
        Self { base: OptionalMoveBaseUnitValue::with_in_place_t_and__usize(p1, p2) }
    }
}

impl __optional_copy_assign_base<usize> {
    #[inline]
    pub unsafe fn with_in_place_t_and__f64(p1: in_place_t, p2: f64) -> Self {
        Self { base: OptionalMoveBaseElementOfImplCorpusType::with_in_place_t_and__f64(p1, p2) }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and__isize(p1: in_place_t, p2: isize) -> Self {
        Self { base: OptionalMoveBaseElementOfImplCorpusType::with_in_place_t_and__isize(p1, p2) }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and__u32(p1: in_place_t, p2: u32) -> Self {
        Self { base: OptionalMoveBaseElementOfImplCorpusType::with_in_place_t_and__u32(p1, p2) }
    }
}

impl __optional_copy_assign_base<IsolatePriority> {
    #[inline]
    pub unsafe fn new_isolate_priority() -> Self {
        Self { base: OptionalMoveBaseIsolatePriority::new_isolate_priority() }
    }
}

impl __optional_copy_assign_base<CompatibilityCheckResult> {
    #[inline]
    pub unsafe fn new_compatibility_check_result() -> Self {
        Self { base: OptionalMoveBaseCompatibilityCheckResult::new_compatibility_check_result() }
    }
}

impl __optional_copy_assign_base<AllocationSpace> {
    #[inline]
    pub unsafe fn new_allocation_space() -> Self {
        Self { base: OptionalMoveBaseAllocationSpace::new_allocation_space() }
    }
}

impl __optional_copy_assign_base<AllocationType> {
    #[inline]
    pub unsafe fn new_allocation_type() -> Self { Self { base: OptionalMoveBaseAllocationType::new_allocation_type() } }
}

impl __optional_copy_assign_base<BailoutReason> {
    #[inline]
    pub unsafe fn new_bailout_reason() -> Self { Self { base: OptionalMoveBaseBailoutReason::new_bailout_reason() } }
}

impl __optional_copy_assign_base<CodeKind> {
    #[inline]
    pub unsafe fn new_code_kind() -> Self { Self { base: OptionalMoveBaseCodeKind::new_code_kind() } }
}

impl __optional_copy_assign_base<CpuFeature> {
    #[inline]
    pub unsafe fn new_cpu_feature() -> Self { Self { base: OptionalMoveBaseCpuFeature::new_cpu_feature() } }
}

impl __optional_copy_assign_base<ElementsKind> {
    #[inline]
    pub unsafe fn new_elements_kind() -> Self { Self { base: OptionalMoveBaseElementsKind::new_elements_kind() } }
}

impl __optional_copy_assign_base<EmbedderStackStateOrigin> {
    #[inline]
    pub unsafe fn new_embedder_stack_state_origin() -> Self {
        Self { base: OptionalMoveBaseEmbedderStackStateOrigin::new_embedder_stack_state_origin() }
    }
}

impl __optional_copy_assign_base<GarbageCollector> {
    #[inline]
    pub unsafe fn new_garbage_collector() -> Self {
        Self { base: OptionalMoveBaseGarbageCollector::new_garbage_collector() }
    }
}

impl __optional_copy_assign_base<HeapEntryType> {
    #[inline]
    pub unsafe fn new_heap_entry_type() -> Self { Self { base: OptionalMoveBaseHeapEntryType::new_heap_entry_type() } }
}

impl __optional_copy_assign_base<WorklistTarget> {
    #[inline]
    pub unsafe fn new_worklist_target() -> Self { Self { base: OptionalMoveBaseWorklistTarget::new_worklist_target() } }
}

impl __optional_copy_assign_base<MessageTemplate> {
    #[inline]
    pub unsafe fn new_message_template() -> Self {
        Self { base: OptionalMoveBaseMessageTemplate::new_message_template() }
    }
}

impl __optional_copy_assign_base<PerThreadAssertScopeEmpty<false>> {
    #[inline]
    pub unsafe fn with_in_place_t(p1: in_place_t) -> Self {
        Self { base: OptionalMoveBaseDisallowGarbageCollection::with_in_place_t(p1) }
    }
}

impl __optional_copy_assign_base<RootIndex> {
    #[inline]
    pub unsafe fn new_root_index() -> Self { Self { base: OptionalMoveBaseRootIndex::new_root_index() } }
}

impl __optional_copy_assign_base<FunctionId> {
    #[inline]
    pub unsafe fn new_function_id() -> Self { Self { base: OptionalMoveBaseFunctionId::new_function_id() } }
}

impl __optional_copy_assign_base<*mut VariableProxy> {
    #[inline]
    pub unsafe fn with_in_place_t_and__mutrtcvoid(p1: in_place_t, p2: *mut *mut rt::c_void) -> Self {
        Self { base: OptionalMoveBaseVariableProxy::with_in_place_t_and__mutrtcvoid(p1, p2) }
    }
}

impl __optional_copy_assign_base<FlagsCondition> {
    #[inline]
    pub unsafe fn new_flags_condition() -> Self { Self { base: OptionalMoveBaseFlagsCondition::new_flags_condition() } }
}

impl __optional_copy_assign_base<types::Type> {
    #[inline]
    pub unsafe fn with_in_place_t_and_float64_type(p1: in_place_t, p2: *mut FloatType<64>) -> Self {
        Self { base: OptionalMoveBaseType_3::with_in_place_t_and_float64_type(p1, p2) }
    }
}

impl __optional_copy_assign_base<Bytecode> {
    #[inline]
    pub unsafe fn new_bytecode() -> Self { Self { base: OptionalMoveBaseBytecode::new_bytecode() } }
}

impl __optional_copy_assign_base<MaglevPhase> {
    #[inline]
    pub unsafe fn new_maglev_phase() -> Self { Self { base: OptionalMoveBaseMaglevPhase::new_maglev_phase() } }
}

impl __optional_copy_assign_base<ProcessResult> {
    #[inline]
    pub unsafe fn new_process_result() -> Self { Self { base: OptionalMoveBaseProcessResult::new_process_result() } }
}

impl __optional_copy_assign_base<*mut ValueNode> {
    #[inline]
    pub unsafe fn with_in_place_t_and_float64_constant(p1: in_place_t, p2: *mut Float64Constant) -> Self {
        Self { base: OptionalMoveBaseValueNodePtr::with_in_place_t_and_float64_constant(p1, p2) }
    }
}

impl __optional_copy_assign_base<regexp_bytecodes::Bytecode> {
    #[inline]
    pub unsafe fn new_bytecode() -> Self { Self { base: OptionalMoveBaseBytecode_2::new_bytecode() } }
}

impl __optional_copy_assign_base<AddressType> {
    #[inline]
    pub unsafe fn new_address_type() -> Self { Self { base: OptionalMoveBaseAddressType::new_address_type() } }
}

impl __optional_copy_assign_base<ModuleWireBytes> {
    #[inline]
    pub unsafe fn with_in_place_t_and__u8(p1: in_place_t, p2: span<u8, *const u8>) -> Self {
        Self { base: OptionalMoveBaseModuleWireBytes::with_in_place_t_and__u8(p1, p2) }
    }
}

impl __optional_copy_assign_base<ValueKind> {
    #[inline]
    pub unsafe fn new_value_kind() -> Self { Self { base: OptionalMoveBaseValueKind::new_value_kind() } }
}

impl __optional_copy_assign_base<ValueType> {
    #[inline]
    pub unsafe fn with_in_place_t_and_independent_heap_type(p1: in_place_t, p2: IndependentHeapType) -> Self {
        Self { base: OptionalMoveBaseValueType::with_in_place_t_and_independent_heap_type(p1, p2) }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_independent_value_type(p1: in_place_t, p2: IndependentValueType) -> Self {
        Self { base: OptionalMoveBaseValueType::with_in_place_t_and_independent_value_type(p1, p2) }
    }
}

impl OptionalCopyAssignBaseFalse<CheckedAllocationSampler, OptionalMoveBaseCheckedAllocationSampler> {
    #[inline]
    pub unsafe fn with_in_place_t_heap_base(p1: in_place_t, p2: *mut HeapBase, p3: *mut AllocationSampler) -> Self {
        Self {
            base: OptionalMoveBaseCheckedAllocationSampler::with_in_place_t_heap_base(p1, p2, p3),
            _of: std::marker::PhantomData,
        }
    }
}

impl OptionalCopyAssignBaseFalse<UnicodeString, OptionalMoveBaseUnicodeString> {
    #[inline]
    pub unsafe fn construct_with_in_place_t_unicode_string(this: *mut Self, p1: in_place_t, p2: *mut UnicodeString) {
        OptionalMoveBaseUnicodeString::construct_with_in_place_t_false(
            this as *mut OptionalMoveBaseUnicodeString,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn destroy_unicode_string(this: *mut Self) {
        OptionalMoveBaseUnicodeString::destroy_unicode_string(this as *mut OptionalMoveBaseUnicodeString);
    }
}

impl OptionalCopyAssignBaseJitPageReference {
    #[inline]
    pub unsafe fn destroy_jit_page_reference(this: *mut Self) {
        OptionalMoveBaseJitPageReferencePair::destroy_jit_page_reference(
            this as *mut OptionalMoveBaseJitPageReferencePair,
        );
    }
}

impl OptionalCopyAssignBaseNativeModule {
    #[inline]
    pub unsafe fn with_in_place_t_native_module(p1: in_place_t, p2: shared_ptr<NativeModule>) -> Self {
        Self {
            base: OptionalMoveBaseNativeModule::with_in_place_t_native_module(p1, p2),
            _of: std::marker::PhantomData,
        }
    }
}

impl OptionalCopyAssignBaseFalse<RwxMemoryWriteScope, OptionalMoveBaseRwxMemoryWriteScope> {
    #[inline]
    pub unsafe fn with_in_place_t_rwx_memory_write_scope(p1: in_place_t, p2: *const [i8; 22]) -> Self {
        Self {
            base: OptionalMoveBaseRwxMemoryWriteScope::with_in_place_t_rwx_memory_write_scope(p1, p2),
            _of: std::marker::PhantomData,
        }
    }
}

impl OptionalCopyAssignBaseFalse<FlatContent, OptionalMoveBaseFlatContent> {
    #[inline]
    pub unsafe fn with_in_place_t_flat_content(p1: in_place_t, p2: *mut FlatContent) -> Self {
        Self { base: OptionalMoveBaseFlatContent::with_in_place_t_flat_content(p1, p2), _of: std::marker::PhantomData }
    }
}

impl OptionalCopyAssignBaseFalse<PipelineState, OptionalMoveBasePipelineState> {
    #[inline]
    pub unsafe fn construct_with_in_place_t_isolate(
        this: *mut Self,
        p1: in_place_t,
        p2: *mut Isolate,
        p3: Handle<SharedFunctionInfo>,
        p4: *mut OptimizedCompilationInfo,
        p5: *mut ZoneStats,
    ) {
        OptionalMoveBasePipelineState::construct_with_in_place_t_isolate(
            this as *mut OptionalMoveBasePipelineState,
            p1,
            p2,
            p3,
            p4,
            p5,
        );
    }
}

impl OptionalCopyAssignBaseStringBasicString {
    #[inline]
    pub unsafe fn construct_move_string(this: *mut Self, p1: *mut Self) {
        OptionalMoveBaseStringBasicString::construct_move_string(
            this as *mut OptionalMoveBaseStringBasicString,
            p1 as *mut OptionalMoveBaseStringBasicString,
        );
    }
}

impl OptionalCopyAssignBaseFalse<ZoneVectorVariable, OptionalMoveBaseVariablePairZoneVector> {
    #[inline]
    pub unsafe fn construct_move_variable(this: *mut Self, p1: *mut Self) {
        OptionalMoveBaseVariablePairZoneVector::construct_move_variable(
            this as *mut OptionalMoveBaseVariablePairZoneVector,
            p1 as *mut OptionalMoveBaseVariablePairZoneVector,
        );
    }
}

impl __optional_move_assign_base<bool> {
    #[inline]
    pub unsafe fn with_in_place_t_and__bool_ptr_ref(p1: in_place_t, p2: *const bool) -> Self {
        Self { base: __optional_copy_assign_base::<bool>::with_in_place_t_and__bool_ptr_ref(p1, p2) }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and__i32(p1: in_place_t, p2: i32) -> Self {
        Self { base: __optional_copy_assign_base::<bool>::with_in_place_t_and__i32(p1, p2) }
    }

    #[inline]
    pub unsafe fn new_bool() -> Self { Self { base: __optional_copy_assign_base::<bool>::new_bool() } }
}

impl __optional_move_assign_base<*const CompilationDependency> {
    #[inline]
    pub unsafe fn with_in_place_t_and_field_constness_dependency(
        p1: in_place_t,
        p2: *mut FieldConstnessDependency,
    ) -> Self {
        Self { base: __optional_copy_assign_base::<*const CompilationDependency>::with_in_place_t_and_field_constness_dependency(p1, p2) }
    }
}

impl __optional_move_assign_base<*const Operator> {
    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_compressed_pointerk_compressed_no_write_barrier_operator(
        p1: in_place_t,
        p2: *const StorePairkCompressedPointerkCompressedNoWriteBarrierOperator,
    ) -> Self {
        Self { base: __optional_copy_assign_base::<*const Operator>::with_in_place_t_and_store_pairk_compressed_pointerk_compressed_no_write_barrier_operator(p1, p2) }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_compressedk_compressed_no_write_barrier_operator(
        p1: in_place_t,
        p2: *const StorePairkCompressedkCompressedNoWriteBarrierOperator,
    ) -> Self {
        Self { base: __optional_copy_assign_base::<*const Operator>::with_in_place_t_and_store_pairk_compressedk_compressed_no_write_barrier_operator(p1, p2) }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_compressed_pointerk_tagged_no_write_barrier_operator(
        p1: in_place_t,
        p2: *const StorePairkCompressedPointerkTaggedNoWriteBarrierOperator,
    ) -> Self {
        Self { base: __optional_copy_assign_base::<*const Operator>::with_in_place_t_and_store_pairk_compressed_pointerk_tagged_no_write_barrier_operator(p1, p2) }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_word32k_tagged_pointer_no_write_barrier_operator(
        p1: in_place_t,
        p2: *const StorePairkWord32kTaggedPointerNoWriteBarrierOperator,
    ) -> Self {
        Self { base: __optional_copy_assign_base::<*const Operator>::with_in_place_t_and_store_pairk_word32k_tagged_pointer_no_write_barrier_operator(p1, p2) }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_taggedk_tagged_no_write_barrier_operator(
        p1: in_place_t,
        p2: *const StorePairkTaggedkTaggedNoWriteBarrierOperator,
    ) -> Self {
        Self { base: __optional_copy_assign_base::<*const Operator>::with_in_place_t_and_store_pairk_taggedk_tagged_no_write_barrier_operator(p1, p2) }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_compressed_pointerk_compressed_pointer_no_write_barrier_operator(
        p1: in_place_t,
        p2: *const StorePairkCompressedPointerkCompressedPointerNoWriteBarrierOperator,
    ) -> Self {
        Self { base: __optional_copy_assign_base::<*const Operator>::with_in_place_t_and_store_pairk_compressed_pointerk_compressed_pointer_no_write_barrier_operator(p1, p2) }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_tagged_pointerk_compressed_no_write_barrier_operator(
        p1: in_place_t,
        p2: *const StorePairkTaggedPointerkCompressedNoWriteBarrierOperator,
    ) -> Self {
        Self { base: __optional_copy_assign_base::<*const Operator>::with_in_place_t_and_store_pairk_tagged_pointerk_compressed_no_write_barrier_operator(p1, p2) }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_compressed_pointerk_tagged_signed_no_write_barrier_operator(
        p1: in_place_t,
        p2: *const StorePairkCompressedPointerkTaggedSignedNoWriteBarrierOperator,
    ) -> Self {
        Self { base: __optional_copy_assign_base::<*const Operator>::with_in_place_t_and_store_pairk_compressed_pointerk_tagged_signed_no_write_barrier_operator(p1, p2) }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_compressedk_tagged_no_write_barrier_operator(
        p1: in_place_t,
        p2: *const StorePairkCompressedkTaggedNoWriteBarrierOperator,
    ) -> Self {
        Self { base: __optional_copy_assign_base::<*const Operator>::with_in_place_t_and_store_pairk_compressedk_tagged_no_write_barrier_operator(p1, p2) }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_compressed_pointerk_word32_no_write_barrier_operator(
        p1: in_place_t,
        p2: *const StorePairkCompressedPointerkWord32NoWriteBarrierOperator,
    ) -> Self {
        Self { base: __optional_copy_assign_base::<*const Operator>::with_in_place_t_and_store_pairk_compressed_pointerk_word32_no_write_barrier_operator(p1, p2) }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_compressedk_compressed_pointer_no_write_barrier_operator(
        p1: in_place_t,
        p2: *const StorePairkCompressedkCompressedPointerNoWriteBarrierOperator,
    ) -> Self {
        Self { base: __optional_copy_assign_base::<*const Operator>::with_in_place_t_and_store_pairk_compressedk_compressed_pointer_no_write_barrier_operator(p1, p2) }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_tagged_signedk_tagged_pointer_no_write_barrier_operator(
        p1: in_place_t,
        p2: *const StorePairkTaggedSignedkTaggedPointerNoWriteBarrierOperator,
    ) -> Self {
        Self { base: __optional_copy_assign_base::<*const Operator>::with_in_place_t_and_store_pairk_tagged_signedk_tagged_pointer_no_write_barrier_operator(p1, p2) }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_taggedk_compressed_pointer_no_write_barrier_operator(
        p1: in_place_t,
        p2: *const StorePairkTaggedkCompressedPointerNoWriteBarrierOperator,
    ) -> Self {
        Self { base: __optional_copy_assign_base::<*const Operator>::with_in_place_t_and_store_pairk_taggedk_compressed_pointer_no_write_barrier_operator(p1, p2) }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_tagged_signedk_tagged_signed_no_write_barrier_operator(
        p1: in_place_t,
        p2: *const StorePairkTaggedSignedkTaggedSignedNoWriteBarrierOperator,
    ) -> Self {
        Self { base: __optional_copy_assign_base::<*const Operator>::with_in_place_t_and_store_pairk_tagged_signedk_tagged_signed_no_write_barrier_operator(p1, p2) }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_word32k_compressed_pointer_no_write_barrier_operator(
        p1: in_place_t,
        p2: *const StorePairkWord32kCompressedPointerNoWriteBarrierOperator,
    ) -> Self {
        Self { base: __optional_copy_assign_base::<*const Operator>::with_in_place_t_and_store_pairk_word32k_compressed_pointer_no_write_barrier_operator(p1, p2) }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_tagged_signedk_word32_no_write_barrier_operator(
        p1: in_place_t,
        p2: *const StorePairkTaggedSignedkWord32NoWriteBarrierOperator,
    ) -> Self {
        Self { base: __optional_copy_assign_base::<*const Operator>::with_in_place_t_and_store_pairk_tagged_signedk_word32_no_write_barrier_operator(p1, p2) }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_taggedk_tagged_signed_no_write_barrier_operator(
        p1: in_place_t,
        p2: *const StorePairkTaggedkTaggedSignedNoWriteBarrierOperator,
    ) -> Self {
        Self { base: __optional_copy_assign_base::<*const Operator>::with_in_place_t_and_store_pairk_taggedk_tagged_signed_no_write_barrier_operator(p1, p2) }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_word32k_tagged_signed_no_write_barrier_operator(
        p1: in_place_t,
        p2: *const StorePairkWord32kTaggedSignedNoWriteBarrierOperator,
    ) -> Self {
        Self { base: __optional_copy_assign_base::<*const Operator>::with_in_place_t_and_store_pairk_word32k_tagged_signed_no_write_barrier_operator(p1, p2) }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_taggedk_word32_no_write_barrier_operator(
        p1: in_place_t,
        p2: *const StorePairkTaggedkWord32NoWriteBarrierOperator,
    ) -> Self {
        Self { base: __optional_copy_assign_base::<*const Operator>::with_in_place_t_and_store_pairk_taggedk_word32_no_write_barrier_operator(p1, p2) }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_tagged_pointerk_compressed_pointer_no_write_barrier_operator(
        p1: in_place_t,
        p2: *const StorePairkTaggedPointerkCompressedPointerNoWriteBarrierOperator,
    ) -> Self {
        Self { base: __optional_copy_assign_base::<*const Operator>::with_in_place_t_and_store_pairk_tagged_pointerk_compressed_pointer_no_write_barrier_operator(p1, p2) }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_word64k_word64_no_write_barrier_operator(
        p1: in_place_t,
        p2: *const StorePairkWord64kWord64NoWriteBarrierOperator,
    ) -> Self {
        Self { base: __optional_copy_assign_base::<*const Operator>::with_in_place_t_and_store_pairk_word64k_word64_no_write_barrier_operator(p1, p2) }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_word32k_tagged_no_write_barrier_operator(
        p1: in_place_t,
        p2: *const StorePairkWord32kTaggedNoWriteBarrierOperator,
    ) -> Self {
        Self { base: __optional_copy_assign_base::<*const Operator>::with_in_place_t_and_store_pairk_word32k_tagged_no_write_barrier_operator(p1, p2) }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_compressedk_tagged_pointer_no_write_barrier_operator(
        p1: in_place_t,
        p2: *const StorePairkCompressedkTaggedPointerNoWriteBarrierOperator,
    ) -> Self {
        Self { base: __optional_copy_assign_base::<*const Operator>::with_in_place_t_and_store_pairk_compressedk_tagged_pointer_no_write_barrier_operator(p1, p2) }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_tagged_signedk_compressed_pointer_no_write_barrier_operator(
        p1: in_place_t,
        p2: *const StorePairkTaggedSignedkCompressedPointerNoWriteBarrierOperator,
    ) -> Self {
        Self { base: __optional_copy_assign_base::<*const Operator>::with_in_place_t_and_store_pairk_tagged_signedk_compressed_pointer_no_write_barrier_operator(p1, p2) }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_word32k_word32_no_write_barrier_operator(
        p1: in_place_t,
        p2: *const StorePairkWord32kWord32NoWriteBarrierOperator,
    ) -> Self {
        Self { base: __optional_copy_assign_base::<*const Operator>::with_in_place_t_and_store_pairk_word32k_word32_no_write_barrier_operator(p1, p2) }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_compressedk_tagged_signed_no_write_barrier_operator(
        p1: in_place_t,
        p2: *const StorePairkCompressedkTaggedSignedNoWriteBarrierOperator,
    ) -> Self {
        Self { base: __optional_copy_assign_base::<*const Operator>::with_in_place_t_and_store_pairk_compressedk_tagged_signed_no_write_barrier_operator(p1, p2) }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_tagged_pointerk_word32_no_write_barrier_operator(
        p1: in_place_t,
        p2: *const StorePairkTaggedPointerkWord32NoWriteBarrierOperator,
    ) -> Self {
        Self { base: __optional_copy_assign_base::<*const Operator>::with_in_place_t_and_store_pairk_tagged_pointerk_word32_no_write_barrier_operator(p1, p2) }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_tagged_pointerk_tagged_no_write_barrier_operator(
        p1: in_place_t,
        p2: *const StorePairkTaggedPointerkTaggedNoWriteBarrierOperator,
    ) -> Self {
        Self { base: __optional_copy_assign_base::<*const Operator>::with_in_place_t_and_store_pairk_tagged_pointerk_tagged_no_write_barrier_operator(p1, p2) }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_compressedk_word32_no_write_barrier_operator(
        p1: in_place_t,
        p2: *const StorePairkCompressedkWord32NoWriteBarrierOperator,
    ) -> Self {
        Self { base: __optional_copy_assign_base::<*const Operator>::with_in_place_t_and_store_pairk_compressedk_word32_no_write_barrier_operator(p1, p2) }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_tagged_pointerk_tagged_signed_no_write_barrier_operator(
        p1: in_place_t,
        p2: *const StorePairkTaggedPointerkTaggedSignedNoWriteBarrierOperator,
    ) -> Self {
        Self { base: __optional_copy_assign_base::<*const Operator>::with_in_place_t_and_store_pairk_tagged_pointerk_tagged_signed_no_write_barrier_operator(p1, p2) }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_compressed_pointerk_tagged_pointer_no_write_barrier_operator(
        p1: in_place_t,
        p2: *const StorePairkCompressedPointerkTaggedPointerNoWriteBarrierOperator,
    ) -> Self {
        Self { base: __optional_copy_assign_base::<*const Operator>::with_in_place_t_and_store_pairk_compressed_pointerk_tagged_pointer_no_write_barrier_operator(p1, p2) }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_tagged_signedk_compressed_no_write_barrier_operator(
        p1: in_place_t,
        p2: *const StorePairkTaggedSignedkCompressedNoWriteBarrierOperator,
    ) -> Self {
        Self { base: __optional_copy_assign_base::<*const Operator>::with_in_place_t_and_store_pairk_tagged_signedk_compressed_no_write_barrier_operator(p1, p2) }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_word32k_compressed_no_write_barrier_operator(
        p1: in_place_t,
        p2: *const StorePairkWord32kCompressedNoWriteBarrierOperator,
    ) -> Self {
        Self { base: __optional_copy_assign_base::<*const Operator>::with_in_place_t_and_store_pairk_word32k_compressed_no_write_barrier_operator(p1, p2) }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_tagged_signedk_tagged_no_write_barrier_operator(
        p1: in_place_t,
        p2: *const StorePairkTaggedSignedkTaggedNoWriteBarrierOperator,
    ) -> Self {
        Self { base: __optional_copy_assign_base::<*const Operator>::with_in_place_t_and_store_pairk_tagged_signedk_tagged_no_write_barrier_operator(p1, p2) }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_taggedk_tagged_pointer_no_write_barrier_operator(
        p1: in_place_t,
        p2: *const StorePairkTaggedkTaggedPointerNoWriteBarrierOperator,
    ) -> Self {
        Self { base: __optional_copy_assign_base::<*const Operator>::with_in_place_t_and_store_pairk_taggedk_tagged_pointer_no_write_barrier_operator(p1, p2) }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_tagged_pointerk_tagged_pointer_no_write_barrier_operator(
        p1: in_place_t,
        p2: *const StorePairkTaggedPointerkTaggedPointerNoWriteBarrierOperator,
    ) -> Self {
        Self { base: __optional_copy_assign_base::<*const Operator>::with_in_place_t_and_store_pairk_tagged_pointerk_tagged_pointer_no_write_barrier_operator(p1, p2) }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_taggedk_compressed_no_write_barrier_operator(
        p1: in_place_t,
        p2: *const StorePairkTaggedkCompressedNoWriteBarrierOperator,
    ) -> Self {
        Self { base: __optional_copy_assign_base::<*const Operator>::with_in_place_t_and_store_pairk_taggedk_compressed_no_write_barrier_operator(p1, p2) }
    }
}

impl __optional_move_assign_base<EmbedderStackState> {
    #[inline]
    pub unsafe fn new_embedder_stack_state() -> Self {
        Self { base: __optional_copy_assign_base::<EmbedderStackState>::new_embedder_stack_state() }
    }
}

impl __optional_move_assign_base<CollectionType> {
    #[inline]
    pub unsafe fn new_collection_type() -> Self {
        Self { base: __optional_copy_assign_base::<CollectionType>::new_collection_type() }
    }
}

impl __optional_move_assign_base<f64> {
    #[inline]
    pub unsafe fn with_in_place_t_and__i32(p1: in_place_t, p2: i32) -> Self {
        Self { base: __optional_copy_assign_base::<f64>::with_in_place_t_and__i32(p1, p2) }
    }

    #[inline]
    pub unsafe fn new_f64() -> Self { Self { base: __optional_copy_assign_base::<f64>::new_f64() } }
}

impl __optional_move_assign_base<f32> {
    #[inline]
    pub unsafe fn new_f32() -> Self { Self { base: __optional_copy_assign_base::<f32>::new_f32() } }
}

impl __optional_move_assign_base<i32> {
    #[inline]
    pub unsafe fn with_in_place_t_and__u32(p1: in_place_t, p2: u32) -> Self {
        Self { base: __optional_copy_assign_base::<i32>::with_in_place_t_and__u32(p1, p2) }
    }
}

impl __optional_move_assign_base<isize> {
    #[inline]
    pub unsafe fn new_isize() -> Self { Self { base: __optional_copy_assign_base::<isize>::new_isize() } }
}

impl __optional_move_assign_base<optional<usize>> {
    #[inline]
    pub unsafe fn with_in_place_t_and__in_place_t(p1: in_place_t, p2: usize) -> Self {
        Self { base: __optional_copy_assign_base::<optional<usize>>::with_in_place_t_and__in_place_t(p1, p2) }
    }
}

impl __optional_move_assign_base<u32> {
    #[inline]
    pub unsafe fn with_in_place_t_and__i32(p1: in_place_t, p2: i32) -> Self {
        Self { base: __optional_copy_assign_base::<u32>::with_in_place_t_and__i32(p1, p2) }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and__usize(p1: in_place_t, p2: usize) -> Self {
        Self { base: __optional_copy_assign_base::<u32>::with_in_place_t_and__usize(p1, p2) }
    }
}

impl __optional_move_assign_base<usize> {
    #[inline]
    pub unsafe fn with_in_place_t_and__f64(p1: in_place_t, p2: f64) -> Self {
        Self { base: __optional_copy_assign_base::<usize>::with_in_place_t_and__f64(p1, p2) }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and__isize(p1: in_place_t, p2: isize) -> Self {
        Self { base: __optional_copy_assign_base::<usize>::with_in_place_t_and__isize(p1, p2) }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and__u32(p1: in_place_t, p2: u32) -> Self {
        Self { base: __optional_copy_assign_base::<usize>::with_in_place_t_and__u32(p1, p2) }
    }
}

impl __optional_move_assign_base<IsolatePriority> {
    #[inline]
    pub unsafe fn new_isolate_priority() -> Self {
        Self { base: __optional_copy_assign_base::<IsolatePriority>::new_isolate_priority() }
    }
}

impl __optional_move_assign_base<CompatibilityCheckResult> {
    #[inline]
    pub unsafe fn new_compatibility_check_result() -> Self {
        Self { base: __optional_copy_assign_base::<CompatibilityCheckResult>::new_compatibility_check_result() }
    }
}

impl __optional_move_assign_base<AllocationSpace> {
    #[inline]
    pub unsafe fn new_allocation_space() -> Self {
        Self { base: __optional_copy_assign_base::<AllocationSpace>::new_allocation_space() }
    }
}

impl __optional_move_assign_base<AllocationType> {
    #[inline]
    pub unsafe fn new_allocation_type() -> Self {
        Self { base: __optional_copy_assign_base::<AllocationType>::new_allocation_type() }
    }
}

impl __optional_move_assign_base<BailoutReason> {
    #[inline]
    pub unsafe fn new_bailout_reason() -> Self {
        Self { base: __optional_copy_assign_base::<BailoutReason>::new_bailout_reason() }
    }
}

impl __optional_move_assign_base<CodeKind> {
    #[inline]
    pub unsafe fn new_code_kind() -> Self { Self { base: __optional_copy_assign_base::<CodeKind>::new_code_kind() } }
}

impl __optional_move_assign_base<CpuFeature> {
    #[inline]
    pub unsafe fn new_cpu_feature() -> Self {
        Self { base: __optional_copy_assign_base::<CpuFeature>::new_cpu_feature() }
    }
}

impl __optional_move_assign_base<ElementsKind> {
    #[inline]
    pub unsafe fn new_elements_kind() -> Self {
        Self { base: __optional_copy_assign_base::<ElementsKind>::new_elements_kind() }
    }
}

impl __optional_move_assign_base<EmbedderStackStateOrigin> {
    #[inline]
    pub unsafe fn new_embedder_stack_state_origin() -> Self {
        Self { base: __optional_copy_assign_base::<EmbedderStackStateOrigin>::new_embedder_stack_state_origin() }
    }
}

impl __optional_move_assign_base<GarbageCollector> {
    #[inline]
    pub unsafe fn new_garbage_collector() -> Self {
        Self { base: __optional_copy_assign_base::<GarbageCollector>::new_garbage_collector() }
    }
}

impl __optional_move_assign_base<HeapEntryType> {
    #[inline]
    pub unsafe fn new_heap_entry_type() -> Self {
        Self { base: __optional_copy_assign_base::<HeapEntryType>::new_heap_entry_type() }
    }
}

impl __optional_move_assign_base<WorklistTarget> {
    #[inline]
    pub unsafe fn new_worklist_target() -> Self {
        Self { base: __optional_copy_assign_base::<WorklistTarget>::new_worklist_target() }
    }
}

impl __optional_move_assign_base<MessageTemplate> {
    #[inline]
    pub unsafe fn new_message_template() -> Self {
        Self { base: __optional_copy_assign_base::<MessageTemplate>::new_message_template() }
    }
}

impl __optional_move_assign_base<PerThreadAssertScopeEmpty<false>> {
    #[inline]
    pub unsafe fn with_in_place_t(p1: in_place_t) -> Self {
        Self { base: __optional_copy_assign_base::<PerThreadAssertScopeEmpty<false>>::with_in_place_t(p1) }
    }
}

impl __optional_move_assign_base<RootIndex> {
    #[inline]
    pub unsafe fn new_root_index() -> Self { Self { base: __optional_copy_assign_base::<RootIndex>::new_root_index() } }
}

impl __optional_move_assign_base<FunctionId> {
    #[inline]
    pub unsafe fn new_function_id() -> Self {
        Self { base: __optional_copy_assign_base::<FunctionId>::new_function_id() }
    }
}

impl __optional_move_assign_base<*mut VariableProxy> {
    #[inline]
    pub unsafe fn with_in_place_t_and__mutrtcvoid(p1: in_place_t, p2: *mut *mut rt::c_void) -> Self {
        Self { base: __optional_copy_assign_base::<*mut VariableProxy>::with_in_place_t_and__mutrtcvoid(p1, p2) }
    }
}

impl __optional_move_assign_base<FlagsCondition> {
    #[inline]
    pub unsafe fn new_flags_condition() -> Self {
        Self { base: __optional_copy_assign_base::<FlagsCondition>::new_flags_condition() }
    }
}

impl __optional_move_assign_base<types::Type> {
    #[inline]
    pub unsafe fn with_in_place_t_and_float64_type(p1: in_place_t, p2: *mut FloatType<64>) -> Self {
        Self { base: __optional_copy_assign_base::<types::Type>::with_in_place_t_and_float64_type(p1, p2) }
    }
}

impl __optional_move_assign_base<Bytecode> {
    #[inline]
    pub unsafe fn new_bytecode() -> Self { Self { base: __optional_copy_assign_base::<Bytecode>::new_bytecode() } }
}

impl __optional_move_assign_base<MaglevPhase> {
    #[inline]
    pub unsafe fn new_maglev_phase() -> Self {
        Self { base: __optional_copy_assign_base::<MaglevPhase>::new_maglev_phase() }
    }
}

impl __optional_move_assign_base<ProcessResult> {
    #[inline]
    pub unsafe fn new_process_result() -> Self {
        Self { base: __optional_copy_assign_base::<ProcessResult>::new_process_result() }
    }
}

impl __optional_move_assign_base<*mut ValueNode> {
    #[inline]
    pub unsafe fn with_in_place_t_and_float64_constant(p1: in_place_t, p2: *mut Float64Constant) -> Self {
        Self { base: __optional_copy_assign_base::<*mut ValueNode>::with_in_place_t_and_float64_constant(p1, p2) }
    }
}

impl __optional_move_assign_base<regexp_bytecodes::Bytecode> {
    #[inline]
    pub unsafe fn new_bytecode() -> Self {
        Self { base: __optional_copy_assign_base::<regexp_bytecodes::Bytecode>::new_bytecode() }
    }
}

impl __optional_move_assign_base<AddressType> {
    #[inline]
    pub unsafe fn new_address_type() -> Self {
        Self { base: __optional_copy_assign_base::<AddressType>::new_address_type() }
    }
}

impl __optional_move_assign_base<ModuleWireBytes> {
    #[inline]
    pub unsafe fn with_in_place_t_and__u8(p1: in_place_t, p2: span<u8, *const u8>) -> Self {
        Self { base: __optional_copy_assign_base::<ModuleWireBytes>::with_in_place_t_and__u8(p1, p2) }
    }
}

impl __optional_move_assign_base<ValueKind> {
    #[inline]
    pub unsafe fn new_value_kind() -> Self { Self { base: __optional_copy_assign_base::<ValueKind>::new_value_kind() } }
}

impl __optional_move_assign_base<ValueType> {
    #[inline]
    pub unsafe fn with_in_place_t_and_independent_heap_type(p1: in_place_t, p2: IndependentHeapType) -> Self {
        Self { base: __optional_copy_assign_base::<ValueType>::with_in_place_t_and_independent_heap_type(p1, p2) }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_independent_value_type(p1: in_place_t, p2: IndependentValueType) -> Self {
        Self { base: __optional_copy_assign_base::<ValueType>::with_in_place_t_and_independent_value_type(p1, p2) }
    }
}

impl OptionalMoveAssignBaseFalse<CheckedAllocationSampler, OptionalMoveBaseCheckedAllocationSampler> {
    #[inline]
    pub unsafe fn with_in_place_t_heap_base(p1: in_place_t, p2: *mut HeapBase, p3: *mut AllocationSampler) -> Self {
        Self { base: OptionalCopyAssignBaseFalse::<CheckedAllocationSampler, OptionalMoveBaseCheckedAllocationSampler>::with_in_place_t_heap_base(p1, p2, p3), _of: std::marker::PhantomData }
    }
}

impl OptionalMoveAssignBaseFalse<UnicodeString, OptionalMoveBaseUnicodeString> {
    #[inline]
    pub unsafe fn construct_with_in_place_t_unicode_string(this: *mut Self, p1: in_place_t, p2: *mut UnicodeString) {
        OptionalCopyAssignBaseFalse::<UnicodeString, OptionalMoveBaseUnicodeString>::construct_with_in_place_t_unicode_string(this as *mut OptionalCopyAssignBaseFalse<UnicodeString, OptionalMoveBaseUnicodeString>, p1, p2);
    }

    #[inline]
    pub unsafe fn destroy_unicode_string(this: *mut Self) {
        OptionalCopyAssignBaseFalse::<UnicodeString, OptionalMoveBaseUnicodeString>::destroy_unicode_string(
            this as *mut OptionalCopyAssignBaseFalse<UnicodeString, OptionalMoveBaseUnicodeString>,
        );
    }
}

impl OptionalMoveAssignBaseJitPageReference {
    #[inline]
    pub unsafe fn destroy_jit_page_reference(this: *mut Self) {
        OptionalCopyAssignBaseJitPageReference::destroy_jit_page_reference(
            this as *mut OptionalCopyAssignBaseJitPageReference,
        );
    }
}

impl OptionalMoveAssignBaseNativeModule {
    #[inline]
    pub unsafe fn with_in_place_t_native_module(p1: in_place_t, p2: shared_ptr<NativeModule>) -> Self {
        Self {
            base: OptionalCopyAssignBaseNativeModule::with_in_place_t_native_module(p1, p2),
            _of: std::marker::PhantomData,
        }
    }
}

impl OptionalMoveAssignBaseFalse<RwxMemoryWriteScope, OptionalMoveBaseRwxMemoryWriteScope> {
    #[inline]
    pub unsafe fn with_in_place_t_rwx_memory_write_scope(p1: in_place_t, p2: *const [i8; 22]) -> Self {
        Self { base: OptionalCopyAssignBaseFalse::<RwxMemoryWriteScope, OptionalMoveBaseRwxMemoryWriteScope>::with_in_place_t_rwx_memory_write_scope(p1, p2), _of: std::marker::PhantomData }
    }
}

impl OptionalMoveAssignBaseFalse<FlatContent, OptionalMoveBaseFlatContent> {
    #[inline]
    pub unsafe fn with_in_place_t_flat_content(p1: in_place_t, p2: *mut FlatContent) -> Self {
        Self {
            base: OptionalCopyAssignBaseFalse::<FlatContent, OptionalMoveBaseFlatContent>::with_in_place_t_flat_content(
                p1, p2,
            ),
            _of: std::marker::PhantomData,
        }
    }
}

impl OptionalMoveAssignBaseFalse<PipelineState, OptionalMoveBasePipelineState> {
    #[inline]
    pub unsafe fn construct_with_in_place_t_isolate(
        this: *mut Self,
        p1: in_place_t,
        p2: *mut Isolate,
        p3: Handle<SharedFunctionInfo>,
        p4: *mut OptimizedCompilationInfo,
        p5: *mut ZoneStats,
    ) {
        OptionalCopyAssignBaseFalse::<PipelineState, OptionalMoveBasePipelineState>::construct_with_in_place_t_isolate(
            this as *mut OptionalCopyAssignBaseFalse<PipelineState, OptionalMoveBasePipelineState>,
            p1,
            p2,
            p3,
            p4,
            p5,
        );
    }
}

impl OptionalMoveAssignBaseStringBasicString {
    #[inline]
    pub unsafe fn construct_move_string(this: *mut Self, p1: *mut Self) {
        OptionalCopyAssignBaseStringBasicString::construct_move_string(
            this as *mut OptionalCopyAssignBaseStringBasicString,
            p1 as *mut OptionalCopyAssignBaseStringBasicString,
        );
    }
}

impl OptionalMoveAssignBaseFalse<ZoneVectorVariable, OptionalMoveBaseVariablePairZoneVector> {
    #[inline]
    pub unsafe fn construct_move_variable(this: *mut Self, p1: *mut Self) {
        OptionalCopyAssignBaseFalse::<ZoneVectorVariable, OptionalMoveBaseVariablePairZoneVector>::construct_move_variable(this as *mut OptionalCopyAssignBaseFalse<ZoneVectorVariable, OptionalMoveBaseVariablePairZoneVector>, p1 as *mut OptionalCopyAssignBaseFalse<ZoneVectorVariable, OptionalMoveBaseVariablePairZoneVector>);
    }
}

impl OptionalMoveAssignBaseFalse<MemoryChunkAllocationResult, OptionalMoveBaseMemoryChunkAllocationResult> {
    #[inline]
    pub unsafe fn assign_move_memory_chunk_allocation_result(this: *mut Self, __opt: *mut Self) -> *mut Self {
        OptionalStorageBaseMemoryChunkAllocationResult::__assign_from(
            this as *mut OptionalStorageBaseMemoryChunkAllocationResult,
            __opt,
        );
        this
    }
}

impl OptionalMoveAssignBasePendingSplice_2 {
    #[inline]
    pub unsafe fn assign_move_pending_splice(this: *mut Self, __opt: *mut Self) -> *mut Self {
        OptionalStorageBasePendingSplice_2::__assign_from_pending_splice(&raw mut (*this).base.base.base.base, __opt);
        this
    }
}

impl optional_2<UnicodeString, OptionalMoveBaseUnicodeString> {
    #[inline]
    pub unsafe fn destroy_unicode_string(this: *mut Self) {
        OptionalMoveAssignBaseFalse::<UnicodeString, OptionalMoveBaseUnicodeString>::destroy_unicode_string(
            this as *mut OptionalMoveAssignBaseFalse<UnicodeString, OptionalMoveBaseUnicodeString>,
        );
    }

    #[inline]
    pub unsafe fn construct_from_v_unicode_string(this: *mut Self, __v: *mut UnicodeString) {
        OptionalMoveAssignBaseFalse::<UnicodeString, OptionalMoveBaseUnicodeString>::construct_with_in_place_t_unicode_string(this as *mut OptionalMoveAssignBaseFalse<UnicodeString, OptionalMoveBaseUnicodeString>, IN_PLACE, __v);
    }

    #[inline]
    pub unsafe fn value_mut_unicode_string(this: *mut Self) -> *mut UnicodeString {
        if !OptionalStorageBaseUnicodeString::has_value_2(this as *const OptionalStorageBaseUnicodeString) {
            __throw_bad_optional_access_2();
        }
        OptionalStorageBaseUnicodeString::__get(this as *mut OptionalStorageBaseUnicodeString)
    }
}

impl OptionalJitPageReference {
    #[inline]
    pub unsafe fn destroy_jit_page_reference(this: *mut Self) {
        OptionalMoveAssignBaseJitPageReference::destroy_jit_page_reference(
            this as *mut OptionalMoveAssignBaseJitPageReference,
        );
    }
}

impl optional<bool> {
    #[inline]
    pub unsafe fn new_bool() -> Self { Self { base: __optional_move_assign_base::<bool>::new_bool() } }

    #[inline]
    pub unsafe fn from_nullopt_t_bool(p1: nullopt_t) -> Self {
        Self { base: __optional_move_assign_base::<bool>::new_bool() }
    }

    #[inline]
    pub unsafe fn from_v_bool_ptr_ref(__v: *const bool) -> Self {
        Self { base: __optional_move_assign_base::<bool>::with_in_place_t_and__bool_ptr_ref(IN_PLACE, __v) }
    }

    #[inline]
    pub unsafe fn from_v_i32(__v: i32) -> Self {
        Self { base: __optional_move_assign_base::<bool>::with_in_place_t_and__i32(IN_PLACE, __v) }
    }

    /// LWG2756
    #[inline]
    pub unsafe fn assign_v_bool(this: *mut Self, __v: FlagValue<bool>) -> *mut Self {
        if (*this).base.base.base.base.base.has_value() {
            *OptionalStorageBaseBool::__get_2(&raw mut (*this).base.base.base.base.base) = __v.to_bool();
        } else {
            OptionalStorageBaseBool::__construct_bool_flag_value_ref(&raw mut (*this).base.base.base.base.base, __v);
        }
        this
    }

    #[inline]
    pub unsafe fn emplace_0_bool(this: *mut Self) -> *mut bool {
        OptionalDestructBaseTrue::<bool>::reset(&raw mut (*this).base.base.base.base.base.base);
        OptionalStorageBaseBool::__construct_bool(&raw mut (*this).base.base.base.base.base);
        OptionalStorageBaseBool::__get_2(&raw mut (*this).base.base.base.base.base)
    }
}

impl optional<EmbedderStackState> {
    #[inline]
    pub unsafe fn new_embedder_stack_state() -> Self {
        Self { base: __optional_move_assign_base::<EmbedderStackState>::new_embedder_stack_state() }
    }
}

impl optional<CollectionType> {
    #[inline]
    pub unsafe fn new_collection_type() -> Self {
        Self { base: __optional_move_assign_base::<CollectionType>::new_collection_type() }
    }
}

impl optional<GCCycle> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        __optional_move_assign_base::<GCCycle>::construct(this as *mut __optional_move_assign_base<GCCycle>);
    }

    #[inline]
    pub unsafe fn assign_v_gc_cycle(this: *mut Self, __v: *const GCCycle) -> *mut Self {
        if OptionalStorageBaseGCCycle::has_value_3(this as *const OptionalStorageBaseGCCycle) {
            *OptionalStorageBaseGCCycle::__get_2(this as *mut OptionalStorageBaseGCCycle) = *__v;
        } else {
            OptionalStorageBaseGCCycle::__construct_gc_cycle(this as *mut OptionalStorageBaseGCCycle, __v);
        }
        this
    }

    #[inline]
    pub unsafe fn value_gc_cycle(this: *const Self) -> *const GCCycle {
        if !OptionalStorageBaseGCCycle::has_value_3(this as *const OptionalStorageBaseGCCycle) {
            __throw_bad_optional_access_2();
        }
        OptionalStorageBaseGCCycle::__get_const(this as *const OptionalStorageBaseGCCycle)
    }
}

impl optional<f64> {
    #[inline]
    pub unsafe fn new_f64() -> Self { Self { base: __optional_move_assign_base::<f64>::new_f64() } }

    #[inline]
    pub unsafe fn from_nullopt_t_f64(p1: nullopt_t) -> Self {
        Self { base: __optional_move_assign_base::<f64>::new_f64() }
    }

    #[inline]
    pub unsafe fn from_v_i32(__v: i32) -> Self {
        Self { base: __optional_move_assign_base::<f64>::with_in_place_t_and__i32(IN_PLACE, __v) }
    }

    #[inline]
    pub unsafe fn assign_v_f64(this: *mut Self, __v: i32) -> *mut Self {
        if (*this).base.base.base.base.base.has_value() {
            *OptionalStorageBaseF64::__get_2(&raw mut (*this).base.base.base.base.base) = __v as f64;
        } else {
            OptionalStorageBaseF64::__construct_i32(&raw mut (*this).base.base.base.base.base, __v);
        }
        this
    }

    #[inline]
    pub unsafe fn value_or_f64(this: *const Self, __v: *const u32) -> f64 {
        if (*this).base.base.base.base.base.has_value() {
            *OptionalStorageBaseF64::__get_const(&raw const (*this).base.base.base.base.base)
        } else {
            *__v as f64
        }
    }

    #[inline]
    pub unsafe fn value_or_mut_f64(this: *mut Self, __v: *mut i32) -> f64 {
        if (*this).base.base.base.base.base.has_value() {
            *OptionalStorageBaseF64::__get_2(&raw mut (*this).base.base.base.base.base)
        } else {
            *__v as f64
        }
    }
}

impl optional<f32> {
    #[inline]
    pub unsafe fn new_f32() -> Self { Self { base: __optional_move_assign_base::<f32>::new_f32() } }

    #[inline]
    pub unsafe fn from_nullopt_t_f32(p1: nullopt_t) -> Self {
        Self { base: __optional_move_assign_base::<f32>::new_f32() }
    }
}

impl optional<isize> {
    #[inline]
    pub unsafe fn new_isize() -> Self { Self { base: __optional_move_assign_base::<isize>::new_isize() } }

    #[inline]
    pub unsafe fn from_nullopt_t_isize(p1: nullopt_t) -> Self {
        Self { base: __optional_move_assign_base::<isize>::new_isize() }
    }

    #[inline]
    pub unsafe fn value_or_isize(this: *const Self, __v: *mut i32) -> isize {
        if (*this).base.base.base.base.base.has_value() {
            *OptionalStorageBaseIsize::__get_const(&raw const (*this).base.base.base.base.base)
        } else {
            *__v as isize
        }
    }
}

impl optional<CompatibilityCheckResult> {
    #[inline]
    pub unsafe fn new_compatibility_check_result() -> Self {
        Self { base: __optional_move_assign_base::<CompatibilityCheckResult>::new_compatibility_check_result() }
    }
}

impl optional<AllocationType> {
    #[inline]
    pub unsafe fn new_allocation_type() -> Self {
        Self { base: __optional_move_assign_base::<AllocationType>::new_allocation_type() }
    }
}

impl optional<BailoutReason> {
    #[inline]
    pub unsafe fn new_bailout_reason() -> Self {
        Self { base: __optional_move_assign_base::<BailoutReason>::new_bailout_reason() }
    }

    #[inline]
    pub unsafe fn from_nullopt_t_bailout_reason(p1: nullopt_t) -> Self {
        Self { base: __optional_move_assign_base::<BailoutReason>::new_bailout_reason() }
    }
}

impl optional<CodeKind> {
    #[inline]
    pub unsafe fn new_code_kind() -> Self { Self { base: __optional_move_assign_base::<CodeKind>::new_code_kind() } }
}

impl optional<ElementsKind> {
    #[inline]
    pub unsafe fn new_elements_kind() -> Self {
        Self { base: __optional_move_assign_base::<ElementsKind>::new_elements_kind() }
    }

    #[inline]
    pub unsafe fn from_nullopt_t_elements_kind(p1: nullopt_t) -> Self {
        Self { base: __optional_move_assign_base::<ElementsKind>::new_elements_kind() }
    }
}

impl optional<EmbedderStackStateOrigin> {
    #[inline]
    pub unsafe fn new_embedder_stack_state_origin() -> Self {
        Self { base: __optional_move_assign_base::<EmbedderStackStateOrigin>::new_embedder_stack_state_origin() }
    }
}

impl optional<GarbageCollector> {
    #[inline]
    pub unsafe fn new_garbage_collector() -> Self {
        Self { base: __optional_move_assign_base::<GarbageCollector>::new_garbage_collector() }
    }
}

impl optional<HeapEntryType> {
    #[inline]
    pub unsafe fn new_heap_entry_type() -> Self {
        Self { base: __optional_move_assign_base::<HeapEntryType>::new_heap_entry_type() }
    }
}

impl optional<WorklistTarget> {
    #[inline]
    pub unsafe fn new_worklist_target() -> Self {
        Self { base: __optional_move_assign_base::<WorklistTarget>::new_worklist_target() }
    }
}

impl optional<MessageTemplate> {
    #[inline]
    pub unsafe fn new_message_template() -> Self {
        Self { base: __optional_move_assign_base::<MessageTemplate>::new_message_template() }
    }

    #[inline]
    pub unsafe fn from_nullopt_t_message_template(p1: nullopt_t) -> Self {
        Self { base: __optional_move_assign_base::<MessageTemplate>::new_message_template() }
    }
}

impl optional<RootIndex> {
    #[inline]
    pub unsafe fn new_root_index() -> Self { Self { base: __optional_move_assign_base::<RootIndex>::new_root_index() } }
}

impl optional<FunctionId> {
    #[inline]
    pub unsafe fn new_function_id() -> Self {
        Self { base: __optional_move_assign_base::<FunctionId>::new_function_id() }
    }
}

impl optional<Bytecode> {
    #[inline]
    pub unsafe fn new_bytecode() -> Self { Self { base: __optional_move_assign_base::<Bytecode>::new_bytecode() } }
}

impl optional<ProcessResult> {
    #[inline]
    pub unsafe fn new_process_result() -> Self {
        Self { base: __optional_move_assign_base::<ProcessResult>::new_process_result() }
    }
}

impl optional<ValueKind> {
    #[inline]
    pub unsafe fn new_value_kind() -> Self { Self { base: __optional_move_assign_base::<ValueKind>::new_value_kind() } }
}

impl OptionalStringBasicString {
    #[inline]
    pub unsafe fn construct_move_string(this: *mut Self, p1: *mut Self) {
        OptionalMoveAssignBaseStringBasicString::construct_move_string(
            this as *mut OptionalMoveAssignBaseStringBasicString,
            p1 as *mut OptionalMoveAssignBaseStringBasicString,
        );
    }
}

impl optional_2<ZoneVectorVariable, OptionalMoveBaseVariablePairZoneVector> {
    #[inline]
    pub unsafe fn construct_move_variable(this: *mut Self, p1: *mut Self) {
        OptionalMoveAssignBaseFalse::<ZoneVectorVariable, OptionalMoveBaseVariablePairZoneVector>::construct_move_variable(this as *mut OptionalMoveAssignBaseFalse<ZoneVectorVariable, OptionalMoveBaseVariablePairZoneVector>, p1 as *mut OptionalMoveAssignBaseFalse<ZoneVectorVariable, OptionalMoveBaseVariablePairZoneVector>);
    }

    #[inline]
    pub unsafe fn emplace_variable(this: *mut Self, __args: *mut ZoneVectorVariable) -> *mut ZoneVectorVariable {
        __optional_destruct_base::<ZoneVectorVariable>::reset_3(&raw mut (*this).base.base.base.base.base.base);
        OptionalStorageBaseVariablePairZoneVector::__construct_variable(
            &raw mut (*this).base.base.base.base.base,
            __args,
        );
        OptionalStorageBaseVariablePairZoneVector::__get(&raw mut (*this).base.base.base.base.base)
    }
}

impl optional<u32> {
    #[inline]
    pub unsafe fn from_nullopt_t_u32(p1: nullopt_t) -> Self {
        Self { base: __optional_move_assign_base::<u32>::new_2() }
    }

    #[inline]
    pub unsafe fn from_v_i32(__v: i32) -> Self {
        Self { base: __optional_move_assign_base::<u32>::with_in_place_t_and__i32(IN_PLACE, __v) }
    }

    #[inline]
    pub unsafe fn from_v_usize(__v: usize) -> Self {
        Self { base: __optional_move_assign_base::<u32>::with_in_place_t_and__usize(IN_PLACE, __v) }
    }

    /// LWG2756: conditionally explicit conversion from const optional<_Up>&
    #[inline]
    pub unsafe fn construct_from_optional(this: *mut Self, __v: *const optional<Unit>) {
        let made = __optional_move_assign_base::<u32>::new_2();
        rt::copy_bytes(
            this as *mut u8,
            &raw const made as *const u8,
            offset_of!(__optional_move_assign_base<u32>, base.base.base.base.base.__engaged) + size_of::<bool>(),
        );
        OptionalStorageBaseUnitValue::__construct_from_unit_optional(&raw mut (*this).base.base.base.base.base, __v);
    }

    #[inline]
    pub unsafe fn assign_v_u32(this: *mut Self, __v: i32) -> *mut Self {
        if (*this).base.base.base.base.base.has_value() {
            *OptionalStorageBaseUnitValue::__get_2(&raw mut (*this).base.base.base.base.base) = __v as u32;
        } else {
            OptionalStorageBaseUnitValue::__construct_i32(&raw mut (*this).base.base.base.base.base, __v);
        }
        this
    }

    #[inline]
    pub unsafe fn value_or_u32(this: *const Self, __v: *mut i32) -> u32 {
        if (*this).base.base.base.base.base.has_value() {
            *OptionalStorageBaseUnitValue::__get_const(&raw const (*this).base.base.base.base.base)
        } else {
            *__v as u32
        }
    }
}

impl optional<u16> {
    #[inline]
    pub unsafe fn from_nullopt_t_u16(p1: nullopt_t) -> Self {
        Self { base: __optional_move_assign_base::<u16>::new_2() }
    }
}

impl optional<IsolatePriority> {
    #[inline]
    pub unsafe fn from_nullopt_t_isolate_priority(p1: nullopt_t) -> Self {
        Self { base: __optional_move_assign_base::<IsolatePriority>::new_isolate_priority() }
    }
}

impl optional<AllocationSpace> {
    #[inline]
    pub unsafe fn from_nullopt_t_allocation_space(p1: nullopt_t) -> Self {
        Self { base: __optional_move_assign_base::<AllocationSpace>::new_allocation_space() }
    }
}

impl optional<CpuFeature> {
    #[inline]
    pub unsafe fn from_nullopt_t_cpu_feature(p1: nullopt_t) -> Self {
        Self { base: __optional_move_assign_base::<CpuFeature>::new_cpu_feature() }
    }
}

impl optional<FlagsCondition> {
    #[inline]
    pub unsafe fn from_nullopt_t_flags_condition(p1: nullopt_t) -> Self {
        Self { base: __optional_move_assign_base::<FlagsCondition>::new_flags_condition() }
    }
}

impl optional<MaglevPhase> {
    #[inline]
    pub unsafe fn from_nullopt_t_maglev_phase(p1: nullopt_t) -> Self {
        Self { base: __optional_move_assign_base::<MaglevPhase>::new_maglev_phase() }
    }
}

impl optional<regexp_bytecodes::Bytecode> {
    #[inline]
    pub unsafe fn from_nullopt_t_bytecode(p1: nullopt_t) -> Self {
        Self { base: __optional_move_assign_base::<regexp_bytecodes::Bytecode>::new_bytecode() }
    }
}

impl optional<AddressType> {
    #[inline]
    pub unsafe fn from_nullopt_t_address_type(p1: nullopt_t) -> Self {
        Self { base: __optional_move_assign_base::<AddressType>::new_address_type() }
    }
}

impl optional_2<CheckedAllocationSampler, OptionalMoveBaseCheckedAllocationSampler> {
    #[inline]
    pub unsafe fn with_in_place_t(p1: in_place_t, __args: *mut HeapBase, __args_3: *mut AllocationSampler) -> Self {
        Self { base: OptionalMoveAssignBaseFalse::<CheckedAllocationSampler, OptionalMoveBaseCheckedAllocationSampler>::with_in_place_t_heap_base(IN_PLACE, __args, __args_3), _of: std::marker::PhantomData }
    }
}

impl optional<PerThreadAssertScopeEmpty<false>> {
    #[inline]
    pub unsafe fn with_in_place_t(p1: in_place_t) -> Self {
        Self { base: __optional_move_assign_base::<PerThreadAssertScopeEmpty<false>>::with_in_place_t(IN_PLACE) }
    }
}

impl optional_2<PipelineState, OptionalMoveBasePipelineState> {
    #[inline]
    pub unsafe fn construct_with_in_place_t(
        this: *mut Self,
        p1: in_place_t,
        __args: *mut Isolate,
        __args_3: Handle<SharedFunctionInfo>,
        __args_4: *mut OptimizedCompilationInfo,
        __args_5: *mut ZoneStats,
    ) {
        OptionalMoveAssignBaseFalse::<PipelineState, OptionalMoveBasePipelineState>::construct_with_in_place_t_isolate(
            this as *mut OptionalMoveAssignBaseFalse<PipelineState, OptionalMoveBasePipelineState>,
            IN_PLACE,
            __args,
            __args_3,
            __args_4,
            __args_5,
        );
    }
}

impl optional<*const CompilationDependency> {
    #[inline]
    pub unsafe fn from_v_field_constness_dependency(__v: *mut FieldConstnessDependency) -> Self {
        Self { base: __optional_move_assign_base::<*const CompilationDependency>::with_in_place_t_and_field_constness_dependency(IN_PLACE, __v) }
    }
}

impl optional<*const Operator> {
    #[inline]
    pub unsafe fn from_v_store_pairk_compressed_pointerk_compressed_no_write_barrier_operator(
        __v: *const StorePairkCompressedPointerkCompressedNoWriteBarrierOperator,
    ) -> Self {
        Self { base: __optional_move_assign_base::<*const Operator>::with_in_place_t_and_store_pairk_compressed_pointerk_compressed_no_write_barrier_operator(IN_PLACE, __v) }
    }

    #[inline]
    pub unsafe fn from_v_store_pairk_compressed_pointerk_compressed_pointer_no_write_barrier_operator(
        __v: *const StorePairkCompressedPointerkCompressedPointerNoWriteBarrierOperator,
    ) -> Self {
        Self { base: __optional_move_assign_base::<*const Operator>::with_in_place_t_and_store_pairk_compressed_pointerk_compressed_pointer_no_write_barrier_operator(IN_PLACE, __v) }
    }

    #[inline]
    pub unsafe fn from_v_store_pairk_compressed_pointerk_tagged_no_write_barrier_operator(
        __v: *const StorePairkCompressedPointerkTaggedNoWriteBarrierOperator,
    ) -> Self {
        Self { base: __optional_move_assign_base::<*const Operator>::with_in_place_t_and_store_pairk_compressed_pointerk_tagged_no_write_barrier_operator(IN_PLACE, __v) }
    }

    #[inline]
    pub unsafe fn from_v_store_pairk_compressed_pointerk_tagged_pointer_no_write_barrier_operator(
        __v: *const StorePairkCompressedPointerkTaggedPointerNoWriteBarrierOperator,
    ) -> Self {
        Self { base: __optional_move_assign_base::<*const Operator>::with_in_place_t_and_store_pairk_compressed_pointerk_tagged_pointer_no_write_barrier_operator(IN_PLACE, __v) }
    }

    #[inline]
    pub unsafe fn from_v_store_pairk_compressed_pointerk_tagged_signed_no_write_barrier_operator(
        __v: *const StorePairkCompressedPointerkTaggedSignedNoWriteBarrierOperator,
    ) -> Self {
        Self { base: __optional_move_assign_base::<*const Operator>::with_in_place_t_and_store_pairk_compressed_pointerk_tagged_signed_no_write_barrier_operator(IN_PLACE, __v) }
    }

    #[inline]
    pub unsafe fn from_v_store_pairk_compressed_pointerk_word32_no_write_barrier_operator(
        __v: *const StorePairkCompressedPointerkWord32NoWriteBarrierOperator,
    ) -> Self {
        Self { base: __optional_move_assign_base::<*const Operator>::with_in_place_t_and_store_pairk_compressed_pointerk_word32_no_write_barrier_operator(IN_PLACE, __v) }
    }

    #[inline]
    pub unsafe fn from_v_store_pairk_compressedk_compressed_no_write_barrier_operator(
        __v: *const StorePairkCompressedkCompressedNoWriteBarrierOperator,
    ) -> Self {
        Self { base: __optional_move_assign_base::<*const Operator>::with_in_place_t_and_store_pairk_compressedk_compressed_no_write_barrier_operator(IN_PLACE, __v) }
    }

    #[inline]
    pub unsafe fn from_v_store_pairk_compressedk_compressed_pointer_no_write_barrier_operator(
        __v: *const StorePairkCompressedkCompressedPointerNoWriteBarrierOperator,
    ) -> Self {
        Self { base: __optional_move_assign_base::<*const Operator>::with_in_place_t_and_store_pairk_compressedk_compressed_pointer_no_write_barrier_operator(IN_PLACE, __v) }
    }

    #[inline]
    pub unsafe fn from_v_store_pairk_compressedk_tagged_no_write_barrier_operator(
        __v: *const StorePairkCompressedkTaggedNoWriteBarrierOperator,
    ) -> Self {
        Self { base: __optional_move_assign_base::<*const Operator>::with_in_place_t_and_store_pairk_compressedk_tagged_no_write_barrier_operator(IN_PLACE, __v) }
    }

    #[inline]
    pub unsafe fn from_v_store_pairk_compressedk_tagged_pointer_no_write_barrier_operator(
        __v: *const StorePairkCompressedkTaggedPointerNoWriteBarrierOperator,
    ) -> Self {
        Self { base: __optional_move_assign_base::<*const Operator>::with_in_place_t_and_store_pairk_compressedk_tagged_pointer_no_write_barrier_operator(IN_PLACE, __v) }
    }

    #[inline]
    pub unsafe fn from_v_store_pairk_compressedk_tagged_signed_no_write_barrier_operator(
        __v: *const StorePairkCompressedkTaggedSignedNoWriteBarrierOperator,
    ) -> Self {
        Self { base: __optional_move_assign_base::<*const Operator>::with_in_place_t_and_store_pairk_compressedk_tagged_signed_no_write_barrier_operator(IN_PLACE, __v) }
    }

    #[inline]
    pub unsafe fn from_v_store_pairk_compressedk_word32_no_write_barrier_operator(
        __v: *const StorePairkCompressedkWord32NoWriteBarrierOperator,
    ) -> Self {
        Self { base: __optional_move_assign_base::<*const Operator>::with_in_place_t_and_store_pairk_compressedk_word32_no_write_barrier_operator(IN_PLACE, __v) }
    }

    #[inline]
    pub unsafe fn from_v_store_pairk_tagged_pointerk_compressed_no_write_barrier_operator(
        __v: *const StorePairkTaggedPointerkCompressedNoWriteBarrierOperator,
    ) -> Self {
        Self { base: __optional_move_assign_base::<*const Operator>::with_in_place_t_and_store_pairk_tagged_pointerk_compressed_no_write_barrier_operator(IN_PLACE, __v) }
    }

    #[inline]
    pub unsafe fn from_v_store_pairk_tagged_pointerk_compressed_pointer_no_write_barrier_operator(
        __v: *const StorePairkTaggedPointerkCompressedPointerNoWriteBarrierOperator,
    ) -> Self {
        Self { base: __optional_move_assign_base::<*const Operator>::with_in_place_t_and_store_pairk_tagged_pointerk_compressed_pointer_no_write_barrier_operator(IN_PLACE, __v) }
    }

    #[inline]
    pub unsafe fn from_v_store_pairk_tagged_pointerk_tagged_no_write_barrier_operator(
        __v: *const StorePairkTaggedPointerkTaggedNoWriteBarrierOperator,
    ) -> Self {
        Self { base: __optional_move_assign_base::<*const Operator>::with_in_place_t_and_store_pairk_tagged_pointerk_tagged_no_write_barrier_operator(IN_PLACE, __v) }
    }

    #[inline]
    pub unsafe fn from_v_store_pairk_tagged_pointerk_tagged_pointer_no_write_barrier_operator(
        __v: *const StorePairkTaggedPointerkTaggedPointerNoWriteBarrierOperator,
    ) -> Self {
        Self { base: __optional_move_assign_base::<*const Operator>::with_in_place_t_and_store_pairk_tagged_pointerk_tagged_pointer_no_write_barrier_operator(IN_PLACE, __v) }
    }

    #[inline]
    pub unsafe fn from_v_store_pairk_tagged_pointerk_tagged_signed_no_write_barrier_operator(
        __v: *const StorePairkTaggedPointerkTaggedSignedNoWriteBarrierOperator,
    ) -> Self {
        Self { base: __optional_move_assign_base::<*const Operator>::with_in_place_t_and_store_pairk_tagged_pointerk_tagged_signed_no_write_barrier_operator(IN_PLACE, __v) }
    }

    #[inline]
    pub unsafe fn from_v_store_pairk_tagged_pointerk_word32_no_write_barrier_operator(
        __v: *const StorePairkTaggedPointerkWord32NoWriteBarrierOperator,
    ) -> Self {
        Self { base: __optional_move_assign_base::<*const Operator>::with_in_place_t_and_store_pairk_tagged_pointerk_word32_no_write_barrier_operator(IN_PLACE, __v) }
    }

    #[inline]
    pub unsafe fn from_v_store_pairk_tagged_signedk_compressed_no_write_barrier_operator(
        __v: *const StorePairkTaggedSignedkCompressedNoWriteBarrierOperator,
    ) -> Self {
        Self { base: __optional_move_assign_base::<*const Operator>::with_in_place_t_and_store_pairk_tagged_signedk_compressed_no_write_barrier_operator(IN_PLACE, __v) }
    }

    #[inline]
    pub unsafe fn from_v_store_pairk_tagged_signedk_compressed_pointer_no_write_barrier_operator(
        __v: *const StorePairkTaggedSignedkCompressedPointerNoWriteBarrierOperator,
    ) -> Self {
        Self { base: __optional_move_assign_base::<*const Operator>::with_in_place_t_and_store_pairk_tagged_signedk_compressed_pointer_no_write_barrier_operator(IN_PLACE, __v) }
    }

    #[inline]
    pub unsafe fn from_v_store_pairk_tagged_signedk_tagged_no_write_barrier_operator(
        __v: *const StorePairkTaggedSignedkTaggedNoWriteBarrierOperator,
    ) -> Self {
        Self { base: __optional_move_assign_base::<*const Operator>::with_in_place_t_and_store_pairk_tagged_signedk_tagged_no_write_barrier_operator(IN_PLACE, __v) }
    }

    #[inline]
    pub unsafe fn from_v_store_pairk_tagged_signedk_tagged_pointer_no_write_barrier_operator(
        __v: *const StorePairkTaggedSignedkTaggedPointerNoWriteBarrierOperator,
    ) -> Self {
        Self { base: __optional_move_assign_base::<*const Operator>::with_in_place_t_and_store_pairk_tagged_signedk_tagged_pointer_no_write_barrier_operator(IN_PLACE, __v) }
    }

    #[inline]
    pub unsafe fn from_v_store_pairk_tagged_signedk_tagged_signed_no_write_barrier_operator(
        __v: *const StorePairkTaggedSignedkTaggedSignedNoWriteBarrierOperator,
    ) -> Self {
        Self { base: __optional_move_assign_base::<*const Operator>::with_in_place_t_and_store_pairk_tagged_signedk_tagged_signed_no_write_barrier_operator(IN_PLACE, __v) }
    }

    #[inline]
    pub unsafe fn from_v_store_pairk_tagged_signedk_word32_no_write_barrier_operator(
        __v: *const StorePairkTaggedSignedkWord32NoWriteBarrierOperator,
    ) -> Self {
        Self { base: __optional_move_assign_base::<*const Operator>::with_in_place_t_and_store_pairk_tagged_signedk_word32_no_write_barrier_operator(IN_PLACE, __v) }
    }

    #[inline]
    pub unsafe fn from_v_store_pairk_taggedk_compressed_no_write_barrier_operator(
        __v: *const StorePairkTaggedkCompressedNoWriteBarrierOperator,
    ) -> Self {
        Self { base: __optional_move_assign_base::<*const Operator>::with_in_place_t_and_store_pairk_taggedk_compressed_no_write_barrier_operator(IN_PLACE, __v) }
    }

    #[inline]
    pub unsafe fn from_v_store_pairk_taggedk_compressed_pointer_no_write_barrier_operator(
        __v: *const StorePairkTaggedkCompressedPointerNoWriteBarrierOperator,
    ) -> Self {
        Self { base: __optional_move_assign_base::<*const Operator>::with_in_place_t_and_store_pairk_taggedk_compressed_pointer_no_write_barrier_operator(IN_PLACE, __v) }
    }

    #[inline]
    pub unsafe fn from_v_store_pairk_taggedk_tagged_no_write_barrier_operator(
        __v: *const StorePairkTaggedkTaggedNoWriteBarrierOperator,
    ) -> Self {
        Self { base: __optional_move_assign_base::<*const Operator>::with_in_place_t_and_store_pairk_taggedk_tagged_no_write_barrier_operator(IN_PLACE, __v) }
    }

    #[inline]
    pub unsafe fn from_v_store_pairk_taggedk_tagged_pointer_no_write_barrier_operator(
        __v: *const StorePairkTaggedkTaggedPointerNoWriteBarrierOperator,
    ) -> Self {
        Self { base: __optional_move_assign_base::<*const Operator>::with_in_place_t_and_store_pairk_taggedk_tagged_pointer_no_write_barrier_operator(IN_PLACE, __v) }
    }

    #[inline]
    pub unsafe fn from_v_store_pairk_taggedk_tagged_signed_no_write_barrier_operator(
        __v: *const StorePairkTaggedkTaggedSignedNoWriteBarrierOperator,
    ) -> Self {
        Self { base: __optional_move_assign_base::<*const Operator>::with_in_place_t_and_store_pairk_taggedk_tagged_signed_no_write_barrier_operator(IN_PLACE, __v) }
    }

    #[inline]
    pub unsafe fn from_v_store_pairk_taggedk_word32_no_write_barrier_operator(
        __v: *const StorePairkTaggedkWord32NoWriteBarrierOperator,
    ) -> Self {
        Self { base: __optional_move_assign_base::<*const Operator>::with_in_place_t_and_store_pairk_taggedk_word32_no_write_barrier_operator(IN_PLACE, __v) }
    }

    #[inline]
    pub unsafe fn from_v_store_pairk_word32k_compressed_no_write_barrier_operator(
        __v: *const StorePairkWord32kCompressedNoWriteBarrierOperator,
    ) -> Self {
        Self { base: __optional_move_assign_base::<*const Operator>::with_in_place_t_and_store_pairk_word32k_compressed_no_write_barrier_operator(IN_PLACE, __v) }
    }

    #[inline]
    pub unsafe fn from_v_store_pairk_word32k_compressed_pointer_no_write_barrier_operator(
        __v: *const StorePairkWord32kCompressedPointerNoWriteBarrierOperator,
    ) -> Self {
        Self { base: __optional_move_assign_base::<*const Operator>::with_in_place_t_and_store_pairk_word32k_compressed_pointer_no_write_barrier_operator(IN_PLACE, __v) }
    }

    #[inline]
    pub unsafe fn from_v_store_pairk_word32k_tagged_no_write_barrier_operator(
        __v: *const StorePairkWord32kTaggedNoWriteBarrierOperator,
    ) -> Self {
        Self { base: __optional_move_assign_base::<*const Operator>::with_in_place_t_and_store_pairk_word32k_tagged_no_write_barrier_operator(IN_PLACE, __v) }
    }

    #[inline]
    pub unsafe fn from_v_store_pairk_word32k_tagged_pointer_no_write_barrier_operator(
        __v: *const StorePairkWord32kTaggedPointerNoWriteBarrierOperator,
    ) -> Self {
        Self { base: __optional_move_assign_base::<*const Operator>::with_in_place_t_and_store_pairk_word32k_tagged_pointer_no_write_barrier_operator(IN_PLACE, __v) }
    }

    #[inline]
    pub unsafe fn from_v_store_pairk_word32k_tagged_signed_no_write_barrier_operator(
        __v: *const StorePairkWord32kTaggedSignedNoWriteBarrierOperator,
    ) -> Self {
        Self { base: __optional_move_assign_base::<*const Operator>::with_in_place_t_and_store_pairk_word32k_tagged_signed_no_write_barrier_operator(IN_PLACE, __v) }
    }

    #[inline]
    pub unsafe fn from_v_store_pairk_word32k_word32_no_write_barrier_operator(
        __v: *const StorePairkWord32kWord32NoWriteBarrierOperator,
    ) -> Self {
        Self { base: __optional_move_assign_base::<*const Operator>::with_in_place_t_and_store_pairk_word32k_word32_no_write_barrier_operator(IN_PLACE, __v) }
    }

    #[inline]
    pub unsafe fn from_v_store_pairk_word64k_word64_no_write_barrier_operator(
        __v: *const StorePairkWord64kWord64NoWriteBarrierOperator,
    ) -> Self {
        Self { base: __optional_move_assign_base::<*const Operator>::with_in_place_t_and_store_pairk_word64k_word64_no_write_barrier_operator(IN_PLACE, __v) }
    }
}

impl optional<i32> {
    #[inline]
    pub unsafe fn from_v_u32(__v: u32) -> Self {
        Self { base: __optional_move_assign_base::<i32>::with_in_place_t_and__u32(IN_PLACE, __v) }
    }

    /// LWG2756: conditionally explicit conversion from optional<_Up>&&
    #[inline]
    pub unsafe fn construct_from_optional_move(this: *mut Self, __v: *mut optional<i32>) {
        let made = __optional_move_assign_base::<i32>::new_2();
        rt::copy_bytes(
            this as *mut u8,
            &raw const made as *const u8,
            offset_of!(__optional_move_assign_base<i32>, base.base.base.base.base.__engaged) + size_of::<bool>(),
        );
        OptionalStorageBaseUCollationResult::__construct_from_u_collation_result(
            &raw mut (*this).base.base.base.base.base,
            __v,
        );
    }
}

impl optional<optional<usize>> {
    #[inline]
    pub unsafe fn from_v_usize_ref(__v: usize) -> Self {
        Self { base: __optional_move_assign_base::<optional<usize>>::with_in_place_t_and__in_place_t(IN_PLACE, __v) }
    }
}

impl OptionalNativeModule {
    #[inline]
    pub unsafe fn from_v_native_module(__v: shared_ptr<NativeModule>) -> Self {
        Self {
            base: OptionalMoveAssignBaseNativeModule::with_in_place_t_native_module(IN_PLACE, __v),
            _of: std::marker::PhantomData,
        }
    }
}

impl optional<usize> {
    #[inline]
    pub unsafe fn from_v_f64(__v: f64) -> Self {
        Self { base: __optional_move_assign_base::<usize>::with_in_place_t_and__f64(IN_PLACE, __v) }
    }

    #[inline]
    pub unsafe fn from_v_isize(__v: isize) -> Self {
        Self { base: __optional_move_assign_base::<usize>::with_in_place_t_and__isize(IN_PLACE, __v) }
    }

    #[inline]
    pub unsafe fn from_v_u32(__v: u32) -> Self {
        Self { base: __optional_move_assign_base::<usize>::with_in_place_t_and__u32(IN_PLACE, __v) }
    }

    #[inline]
    pub unsafe fn construct_from_optional_move(this: *mut Self, __v: *mut optional<u32>) {
        let made = __optional_move_assign_base::<usize>::new_2();
        rt::copy_bytes(
            this as *mut u8,
            &raw const made as *const u8,
            offset_of!(__optional_move_assign_base<usize>, base.base.base.base.base.__engaged) + size_of::<bool>(),
        );
        OptionalStorageBaseElementOfImplCorpusType::__construct_from_u32(
            &raw mut (*this).base.base.base.base.base,
            __v,
        );
    }

    #[inline]
    pub unsafe fn assign_v_usize(this: *mut Self, __v: i32) -> *mut Self {
        if (*this).base.base.base.base.base.has_value() {
            *OptionalStorageBaseElementOfImplCorpusType::__get_2(&raw mut (*this).base.base.base.base.base) =
                __v as usize;
        } else {
            OptionalStorageBaseElementOfImplCorpusType::__construct_i32(&raw mut (*this).base.base.base.base.base, __v);
        }
        this
    }

    #[inline]
    pub unsafe fn value_or_usize_usize(this: *const Self, __v: *const usize) -> usize {
        if (*this).base.base.base.base.base.has_value() {
            *OptionalStorageBaseElementOfImplCorpusType::__get_const(&raw const (*this).base.base.base.base.base)
        } else {
            *__v
        }
    }

    #[inline]
    pub unsafe fn value_or_usize_i32(this: *const Self, __v: *mut i32) -> usize {
        if (*this).base.base.base.base.base.has_value() {
            *OptionalStorageBaseElementOfImplCorpusType::__get_const(&raw const (*this).base.base.base.base.base)
        } else {
            *__v as usize
        }
    }
}

impl OptionalValueNode {
    #[inline]
    pub unsafe fn construct_from_v_value_node(this: *mut Self, __v: *mut SmallVector<*mut ValueNode, 8>) {
        OptionalMoveAssignBaseValueNode::construct_with_in_place_t::<
            *mut SmallVector<*mut ValueNode, 8>,
            SmallVector<*mut ValueNode, 8>,
            { INLINE_SIZE_8 },
        >(this as *mut OptionalMoveAssignBaseValueNode, IN_PLACE, __v);
    }
}

impl optional_2<FlatContent, OptionalMoveBaseFlatContent> {
    #[inline]
    pub unsafe fn from_v_flat_content(__v: *mut FlatContent) -> Self {
        Self {
            base: OptionalMoveAssignBaseFalse::<FlatContent, OptionalMoveBaseFlatContent>::with_in_place_t_flat_content(
                IN_PLACE, __v,
            ),
            _of: std::marker::PhantomData,
        }
    }
}

impl optional<*mut VariableProxy> {
    #[inline]
    pub unsafe fn from_v_mutrtcvoid(__v: *mut *mut rt::c_void) -> Self {
        Self { base: __optional_move_assign_base::<*mut VariableProxy>::with_in_place_t_and__mutrtcvoid(IN_PLACE, __v) }
    }
}

impl optional<types::Type> {
    #[inline]
    pub unsafe fn from_v_float64_type(__v: *mut FloatType<64>) -> Self {
        Self { base: __optional_move_assign_base::<types::Type>::with_in_place_t_and_float64_type(IN_PLACE, __v) }
    }
}

impl optional<*mut ValueNode> {
    #[inline]
    pub unsafe fn from_v_float64_constant(__v: *mut Float64Constant) -> Self {
        Self {
            base: __optional_move_assign_base::<*mut ValueNode>::with_in_place_t_and_float64_constant(IN_PLACE, __v),
        }
    }
}

impl optional<ValueType> {
    #[inline]
    pub unsafe fn from_v_independent_heap_type(__v: IndependentHeapType) -> Self {
        Self {
            base: __optional_move_assign_base::<ValueType>::with_in_place_t_and_independent_heap_type(IN_PLACE, __v),
        }
    }

    #[inline]
    pub unsafe fn from_v_independent_value_type(__v: IndependentValueType) -> Self {
        Self {
            base: __optional_move_assign_base::<ValueType>::with_in_place_t_and_independent_value_type(IN_PLACE, __v),
        }
    }
}

impl OptionalMutexGuard {
    #[inline]
    pub unsafe fn with_v(__v: *mut Mutex) -> Self {
        Self {
            base: OptionalMoveAssignBaseMutexGuard::with_in_place_t::<*mut Mutex, *mut Mutex>(IN_PLACE, __v),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn emplace_mutex(this: *mut Self, __args: *mut Mutex) -> *mut LockGuard<Mutex> {
        __optional_destruct_base::<LockGuard<Mutex>>::reset(&raw mut (*this).base.base.base.base.base.base);
        OptionalStorageBaseMutexGuard::__construct_mutex(&raw mut (*this).base.base.base.base.base, __args);
        OptionalStorageBaseMutexGuard::__get(&raw mut (*this).base.base.base.base.base)
    }
}

impl optional_2<RwxMemoryWriteScope, OptionalMoveBaseRwxMemoryWriteScope> {
    #[inline]
    pub unsafe fn with_v(__v: *const [i8; 22]) -> Self {
        Self { base: OptionalMoveAssignBaseFalse::<RwxMemoryWriteScope, OptionalMoveBaseRwxMemoryWriteScope>::with_in_place_t_rwx_memory_write_scope(IN_PLACE, __v), _of: std::marker::PhantomData }
    }
}

impl optional_2<BasicBlockRef, OptionalMoveBaseBasicBlockRef> {
    #[inline]
    pub unsafe fn construct_with_v(this: *mut Self, __v: *mut BasicBlockRef) {
        OptionalMoveAssignBaseFalse::<BasicBlockRef, OptionalMoveBaseBasicBlockRef>::construct_with_in_place_t::<
            *mut BasicBlockRef,
            *mut *mut BasicBlockRef,
            0,
        >(this as *mut OptionalMoveAssignBaseFalse<BasicBlockRef, OptionalMoveBaseBasicBlockRef>, IN_PLACE, __v);
    }
}

impl optional<ModuleWireBytes> {
    #[inline]
    pub unsafe fn with_v(__v: span<u8, *const u8>) -> Self {
        Self { base: __optional_move_assign_base::<ModuleWireBytes>::with_in_place_t_and__u8(IN_PLACE, __v) }
    }
}

impl optional<optional<u32>> {
    #[inline]
    pub unsafe fn construct_from_optional(this: *mut Self, __v: *const optional<optional<Unit>>) {
        let made = __optional_move_assign_base::<optional<u32>>::new();
        rt::copy_bytes(
            this as *mut u8,
            &raw const made as *const u8,
            offset_of!(__optional_move_assign_base<optional<u32>>, base.base.base.base.base.__engaged)
                + size_of::<bool>(),
        );
        OptionalStorageBaseUnitValueOptional::__construct_from_unit_optional_optional(
            &raw mut (*this).base.base.base.base.base,
            __v,
        );
    }
}

impl optional<OpIndex> {
    #[inline]
    pub unsafe fn construct_from_optional_move(this: *mut Self, __v: *mut OptionalWord32) {
        let made = __optional_move_assign_base::<OpIndex>::new();
        rt::copy_bytes(
            this as *mut u8,
            &raw const made as *const u8,
            offset_of!(__optional_move_assign_base<OpIndex>, base.base.base.base.base.__engaged) + size_of::<bool>(),
        );
        OptionalStorageBaseOpIndex::__construct_from_word32(&raw mut (*this).base.base.base.base.base, __v);
    }
}

impl optional_2<MemoryChunkAllocationResult, OptionalMoveBaseMemoryChunkAllocationResult> {
    #[inline]
    pub unsafe fn assign_move_memory_chunk_allocation_result(this: *mut Self, p1: *mut Self) -> *mut Self {
        OptionalMoveAssignBaseFalse::<MemoryChunkAllocationResult, OptionalMoveBaseMemoryChunkAllocationResult>::assign_move_memory_chunk_allocation_result(this as *mut OptionalMoveAssignBaseFalse<MemoryChunkAllocationResult, OptionalMoveBaseMemoryChunkAllocationResult>, p1 as *mut OptionalMoveAssignBaseFalse<MemoryChunkAllocationResult, OptionalMoveBaseMemoryChunkAllocationResult>);
        this
    }
}

impl OptionalPendingSplice_2 {
    #[inline]
    pub unsafe fn assign_move_pending_splice(this: *mut Self, p1: *mut Self) -> *mut Self {
        OptionalMoveAssignBasePendingSplice_2::assign_move_pending_splice(
            this as *mut OptionalMoveAssignBasePendingSplice_2,
            p1 as *mut OptionalMoveAssignBasePendingSplice_2,
        );
        this
    }
}

impl OptionalMaybeObjectHandle {
    #[inline]
    pub unsafe fn assign_v_maybe_object_handle(
        this: *mut Self,
        __v: *mut pair<MaybeObjectHandle, MaybeObjectHandle>,
    ) -> *mut Self {
        if OptionalStorageBaseMaybeObjectHandle::has_value_3(&raw const (*this).base.base.base.base.base) {
            pair::<MaybeObjectHandle, MaybeObjectHandle>::assign_move(
                OptionalStorageBaseMaybeObjectHandle::__get_2(&raw mut (*this).base.base.base.base.base),
                __v,
            );
        } else {
            OptionalStorageBaseMaybeObjectHandle::__construct_12(&raw mut (*this).base.base.base.base.base, __v);
        }
        this
    }
}

impl OptionalStringView {
    #[inline]
    pub unsafe fn assign_v_string_view_string_ref(this: *mut Self, __v: *mut basic_string<i8>) -> *mut Self {
        if OptionalStorageBaseStringView::has_value_3(&raw const (*this).base.base.base.base.base) {
            *OptionalStorageBaseStringView::__get_2(&raw mut (*this).base.base.base.base.base) =
                <basic_string<i8>>::to_string_view(__v);
        } else {
            OptionalStorageBaseStringView::__construct_string_ref(&raw mut (*this).base.base.base.base.base, __v);
        }
        this
    }
}

impl optional<tuple_5> {
    #[inline]
    pub unsafe fn assign_v_tuple(this: *mut Self, __v: *mut tuple_5) -> *mut Self {
        if !(*this).base.base.base.base.base.has_value() {
            OptionalStorageBaseTuple::__construct(&raw mut (*this).base.base.base.base.base, *__v);
        }
        this
    }
}

impl optional<u8> {
    #[inline]
    pub unsafe fn assign_v_u8(this: *mut Self, __v: i8) -> *mut Self {
        if (*this).base.base.base.base.base.has_value() {
            *OptionalStorageBaseU8::__get_2(&raw mut (*this).base.base.base.base.base) = __v as u8;
        } else {
            OptionalStorageBaseU8::__construct_i8(&raw mut (*this).base.base.base.base.base, __v);
        }
        this
    }
}

impl optional_2<VirtualMemory, OptionalMoveBaseVirtualMemory> {
    #[inline]
    pub unsafe fn assign_v_virtual_memory(this: *mut Self, __v: *mut VirtualMemory) -> *mut Self {
        if OptionalStorageBaseVirtualMemory::has_value_2(&raw const (*this).base.base.base.base.base) {
            VirtualMemory::assign_move(
                OptionalStorageBaseVirtualMemory::__get(&raw mut (*this).base.base.base.base.base),
                __v,
            );
        } else {
            OptionalStorageBaseVirtualMemory::__construct_move_2(&raw mut (*this).base.base.base.base.base, __v);
        }
        this
    }
}

impl optional<FeedbackSource> {
    #[inline]
    pub unsafe fn assign_v_feedback_source(this: *mut Self, __v: *const FeedbackSource) -> *mut Self {
        if OptionalStorageBaseFeedbackSource::has_value_3(&raw const (*this).base.base.base.base.base) {
            FeedbackSource::assign(
                OptionalStorageBaseFeedbackSource::__get_2(&raw mut (*this).base.base.base.base.base),
                __v,
            );
        } else {
            OptionalStorageBaseFeedbackSource::__construct(&raw mut (*this).base.base.base.base.base, *__v);
        }
        this
    }
}

impl optional<WasmCompilationUnit> {
    #[inline]
    pub unsafe fn assign_v_wasm_compilation_unit(this: *mut Self, __v: *mut WasmCompilationUnit) -> *mut Self {
        if (*this).base.base.base.base.base.has_value() {
            WasmCompilationUnit::assign(
                OptionalStorageBaseWasmCompilationUnit::__get_2(&raw mut (*this).base.base.base.base.base),
                __v,
            );
        } else {
            OptionalStorageBaseWasmCompilationUnit::__construct(&raw mut (*this).base.base.base.base.base, *__v);
        }
        this
    }
}

impl optional_2<StackStartScope, OptionalMoveBaseStackStartScope> {
    #[inline]
    pub unsafe fn emplace_stack_slot(this: *mut Self, __args: *mut StackSlot) -> *mut StackStartScope {
        __optional_destruct_base::<StackStartScope>::reset(&raw mut (*this).base.base.base.base.base.base);
        OptionalStorageBaseStackStartScope::__construct_stack_slot(&raw mut (*this).base.base.base.base.base, *__args);
        OptionalStorageBaseStackStartScope::__get(&raw mut (*this).base.base.base.base.base)
    }
}

impl optional_2<VectorFnPairAllocator_4, OptionalMoveBaseFnPairVector> {
    #[inline]
    pub unsafe fn emplace_fn(this: *mut Self, __args: *mut VectorFnPairAllocator_4) -> *mut VectorFnPairAllocator_4 {
        __optional_destruct_base::<VectorFnPairAllocator_4>::reset(&raw mut (*this).base.base.base.base.base.base);
        OptionalStorageBaseFnPairVector::__construct_fn(&raw mut (*this).base.base.base.base.base, __args);
        OptionalStorageBaseFnPairVector::__get(&raw mut (*this).base.base.base.base.base)
    }
}

impl optional<RandomNumberGenerator> {
    #[inline]
    pub unsafe fn emplace_isize(this: *mut Self, __args: *mut isize) -> *mut RandomNumberGenerator {
        OptionalDestructBaseTrue::<RandomNumberGenerator>::reset(&raw mut (*this).base.base.base.base.base.base);
        OptionalStorageBaseRandomNumberGenerator::__construct_isize(&raw mut (*this).base.base.base.base.base, *__args);
        OptionalStorageBaseRandomNumberGenerator::__get_2(&raw mut (*this).base.base.base.base.base)
    }

    #[inline]
    pub unsafe fn emplace_i32(this: *mut Self, __args: *mut FlagValue<i32>) -> *mut RandomNumberGenerator {
        OptionalDestructBaseTrue::<RandomNumberGenerator>::reset(&raw mut (*this).base.base.base.base.base.base);
        OptionalStorageBaseRandomNumberGenerator::__construct_i32_flag_value_ref(
            &raw mut (*this).base.base.base.base.base,
            *__args,
        );
        OptionalStorageBaseRandomNumberGenerator::__get_2(&raw mut (*this).base.base.base.base.base)
    }
}

impl
    optional_2<
        SweepingOnMutatorThreadForGlobalHandlesScope,
        OptionalMoveBaseSweepingOnMutatorThreadForGlobalHandlesScope,
    >
{
    #[inline]
    pub unsafe fn emplace_isolate_ref(
        this: *mut Self,
        __args: *mut Isolate,
    ) -> *mut SweepingOnMutatorThreadForGlobalHandlesScope {
        __optional_destruct_base::<SweepingOnMutatorThreadForGlobalHandlesScope>::reset(
            &raw mut (*this).base.base.base.base.base.base,
        );
        OptionalStorageBaseSweepingOnMutatorThreadForGlobalHandlesScope::__construct_14::<Isolate>(
            &raw mut (*this).base.base.base.base.base,
            __args,
        );
        OptionalStorageBaseSweepingOnMutatorThreadForGlobalHandlesScope::__get(
            &raw mut (*this).base.base.base.base.base,
        )
    }
}

impl optional_2<WeakProcessingForGlobalHandlesScope, OptionalMoveBaseWeakProcessingForGlobalHandlesScope> {
    #[inline]
    pub unsafe fn emplace_traced_handles(
        this: *mut Self,
        __args: *mut TracedHandles,
    ) -> *mut WeakProcessingForGlobalHandlesScope {
        __optional_destruct_base::<WeakProcessingForGlobalHandlesScope>::reset(
            &raw mut (*this).base.base.base.base.base.base,
        );
        OptionalStorageBaseWeakProcessingForGlobalHandlesScope::__construct_traced_handles(
            &raw mut (*this).base.base.base.base.base,
            __args,
        );
        OptionalStorageBaseWeakProcessingForGlobalHandlesScope::__get(&raw mut (*this).base.base.base.base.base)
    }
}

impl optional_2<AllocationCounter, OptionalMoveBaseAllocationCounter> {
    #[inline]
    pub unsafe fn emplace_0_allocation_counter(this: *mut Self) -> *mut AllocationCounter {
        __optional_destruct_base::<AllocationCounter>::reset(this as *mut __optional_destruct_base<AllocationCounter>);
        OptionalStorageBaseAllocationCounter::__construct_allocation_counter(
            this as *mut OptionalStorageBaseAllocationCounter,
        );
        OptionalStorageBaseAllocationCounter::__get(this as *mut OptionalStorageBaseAllocationCounter)
    }

    #[inline]
    pub unsafe fn value_allocation_counter(this: *const Self) -> *const AllocationCounter {
        if !OptionalStorageBaseAllocationCounter::has_value_2(this as *const OptionalStorageBaseAllocationCounter) {
            __throw_bad_optional_access_2();
        }
        OptionalStorageBaseAllocationCounter::__get_const_2(this as *const OptionalStorageBaseAllocationCounter)
    }
}

impl optional_2<CompactionSpace, OptionalMoveBaseCompactionSpace> {
    #[inline]
    pub unsafe fn emplace_heap_ptr(
        this: *mut Self,
        __args: *mut *mut Heap,
        __args_2: *mut AllocationSpace,
        __args_3: *mut Executability,
        __args_4: *mut CompactionSpaceKind,
        __args_5: *const DestinationHeap,
    ) -> *mut CompactionSpace {
        __optional_destruct_base::<CompactionSpace>::reset(this as *mut __optional_destruct_base<CompactionSpace>);
        OptionalStorageBaseCompactionSpace::__construct_ptr::<
            Heap,
            AllocationSpace,
            Executability,
            CompactionSpaceKind,
            DestinationHeap,
        >(this as *mut OptionalStorageBaseCompactionSpace, *__args, *__args_2, *__args_3, *__args_4, *__args_5);
        OptionalStorageBaseCompactionSpace::__get(this as *mut OptionalStorageBaseCompactionSpace)
    }
}

impl optional_2<CpuFeatureScope, OptionalMoveBaseCpuFeatureScope> {
    #[inline]
    pub unsafe fn emplace_liftoff_assembler(
        this: *mut Self,
        __args: *mut *mut LiftoffAssembler,
        __args_2: *mut CpuFeature,
    ) -> *mut CpuFeatureScope {
        __optional_destruct_base::<CpuFeatureScope>::reset_3(&raw mut (*this).base.base.base.base.base.base);
        OptionalStorageBaseCpuFeatureScope::__construct_6::<LiftoffAssembler, CpuFeature, AssemblerBase>(
            &raw mut (*this).base.base.base.base.base,
            *__args,
            *__args_2,
        );
        OptionalStorageBaseCpuFeatureScope::__get(&raw mut (*this).base.base.base.base.base)
    }
}

impl optional<DisallowSandboxAccess> {
    #[inline]
    pub unsafe fn emplace_i8(this: *mut Self, __args: *const [i8; 31]) -> *mut DisallowSandboxAccess {
        OptionalDestructBaseTrue::<DisallowSandboxAccess>::reset(&raw mut (*this).base.base.base.base.base.base);
        OptionalStorageBaseDisallowSandboxAccess::__construct_i8_array(
            &raw mut (*this).base.base.base.base.base,
            __args,
        );
        OptionalStorageBaseDisallowSandboxAccess::__get_2(&raw mut (*this).base.base.base.base.base)
    }
}

impl OptionalU16FastJsonStringifier {
    #[inline]
    pub unsafe fn emplace_isolate_ptr_ref(this: *mut Self, __args: *mut *mut Isolate) -> *mut FastJsonStringifier<u16> {
        __optional_destruct_base::<FastJsonStringifier<u16>>::reset(
            this as *mut __optional_destruct_base<FastJsonStringifier<u16>>,
        );
        OptionalStorageBaseU16FastJsonStringifier::__construct_14::<Isolate>(
            this as *mut OptionalStorageBaseU16FastJsonStringifier,
            *__args,
        );
        OptionalStorageBaseU16FastJsonStringifier::__get(this as *mut OptionalStorageBaseU16FastJsonStringifier)
    }
}

impl optional_2<FeedbackNexus, OptionalMoveBaseFeedbackNexus> {
    #[inline]
    pub unsafe fn emplace_isolate_ptr_ref(
        this: *mut Self,
        __args: *mut *mut Isolate,
        __args_2: *mut Handle<FeedbackVector>,
        __args_3: *mut FeedbackSlot,
    ) -> *mut FeedbackNexus {
        OptionalDestructBaseTrue::<FeedbackNexus>::reset(this as *mut OptionalDestructBaseTrue<FeedbackNexus>);
        OptionalStorageBaseFeedbackNexus::__construct_ptr_ref::<
            *mut Isolate,
            Handle<FeedbackVector>,
            FeedbackSlot,
            FeedbackSlot,
        >(this as *mut OptionalStorageBaseFeedbackNexus, *__args, *__args_2, *__args_3);
        OptionalStorageBaseFeedbackNexus::__get_2(this as *mut OptionalStorageBaseFeedbackNexus)
    }

    #[inline]
    pub unsafe fn arrow_mut_feedback_nexus(this: *mut Self) -> *mut FeedbackNexus {
        rt::check!(OptionalStorageBaseFeedbackNexus::has_value_3(this as *const OptionalStorageBaseFeedbackNexus), __libcpp_verbose_abort(c"%s".as_ptr(), c"optional.h:523: libc++ Hardening assertion this->has_value() failed: optional operator-> called on a disengaged value\n".as_ptr()));
        OptionalStorageBaseFeedbackNexus::__get_2(this as *mut OptionalStorageBaseFeedbackNexus)
    }
}

impl optional_2<GlobalSafepointScope, OptionalMoveBaseGlobalSafepointScope> {
    #[inline]
    pub unsafe fn emplace_isolate_ptr_ref(this: *mut Self, __args: *mut *mut Isolate) -> *mut GlobalSafepointScope {
        __optional_destruct_base::<GlobalSafepointScope>::reset(&raw mut (*this).base.base.base.base.base.base);
        OptionalStorageBaseGlobalSafepointScope::__construct_isolate_ptr_ref(
            &raw mut (*this).base.base.base.base.base,
            *__args,
        );
        OptionalStorageBaseGlobalSafepointScope::__get(&raw mut (*this).base.base.base.base.base)
    }
}

impl optional_2<HandlerTable, OptionalMoveBaseHandlerTable> {
    #[inline]
    pub unsafe fn emplace_bytecode_array(this: *mut Self, __args: *mut Tagged<BytecodeArray>) -> *mut HandlerTable {
        OptionalDestructBaseTrue::<HandlerTable>::reset(&raw mut (*this).base.base.base.base.base.base);
        OptionalStorageBaseHandlerTable::__construct_bytecode_array(&raw mut (*this).base.base.base.base.base, *__args);
        OptionalStorageBaseHandlerTable::__get_2(&raw mut (*this).base.base.base.base.base)
    }
}

impl OptionalWriteBarrierPromise {
    #[inline]
    pub unsafe fn emplace_write_barrier_promise(
        this: *mut Self,
        __args: *mut WriteBarrierPromise,
    ) -> *mut WriteBarrierPromise {
        OptionalDestructBaseTrue::<WriteBarrierPromise>::reset(&raw mut (*this).base.base.base.base.base.base);
        OptionalStorageBaseWriteBarrierPromise::__construct(&raw mut (*this).base.base.base.base.base, *__args);
        OptionalStorageBaseWriteBarrierPromise::__get_2(&raw mut (*this).base.base.base.base.base)
    }

    #[inline]
    pub unsafe fn deref_mut_write_barrier_promise(this: *mut Self) -> *mut WriteBarrierPromise {
        rt::check!((*this).base.base.base.base.base.has_value(), __libcpp_verbose_abort(c"%s".as_ptr(), c"optional.h:504: libc++ Hardening assertion this->has_value() failed: optional operator* called on a disengaged value\n".as_ptr()));
        OptionalStorageBaseWriteBarrierPromise::__get_2(&raw mut (*this).base.base.base.base.base)
    }
}

impl optional_2<IsolateSafepointScope, OptionalMoveBaseIsolateSafepointScope> {
    #[inline]
    pub unsafe fn emplace_heap_ptr(this: *mut Self, __args: *mut *mut Heap) -> *mut IsolateSafepointScope {
        __optional_destruct_base::<IsolateSafepointScope>::reset(&raw mut (*this).base.base.base.base.base.base);
        OptionalStorageBaseIsolateSafepointScope::__construct_heap(&raw mut (*this).base.base.base.base.base, *__args);
        OptionalStorageBaseIsolateSafepointScope::__get(&raw mut (*this).base.base.base.base.base)
    }
}

impl optional_2<LinearAreaOriginalData, OptionalMoveBaseLinearAreaOriginalData> {
    #[inline]
    pub unsafe fn emplace_0_linear_area_original_data(this: *mut Self) -> *mut LinearAreaOriginalData {
        __optional_destruct_base::<LinearAreaOriginalData>::reset(&raw mut (*this).base.base.base.base.base.base);
        OptionalStorageBaseLinearAreaOriginalData::__construct_linear_area_original_data(
            &raw mut (*this).base.base.base.base.base,
        );
        OptionalStorageBaseLinearAreaOriginalData::__get(&raw mut (*this).base.base.base.base.base)
    }
}

impl optional_2<MainAllocator, OptionalMoveBaseMainAllocator> {
    #[inline]
    pub unsafe fn emplace_heap_ptr_ref(
        this: *mut Self,
        __args: *mut *mut Heap,
        __args_2: *const *mut NewSpace,
        __args_3: *const InGCTag,
    ) -> *mut MainAllocator {
        __optional_destruct_base::<MainAllocator>::reset(this as *mut __optional_destruct_base<MainAllocator>);
        OptionalStorageBaseMainAllocator::__construct_4::<
            *mut Heap,
            *mut NewSpace,
            InGCTag,
            *mut *mut Heap,
            *const *mut NewSpace,
            *const InGCTag,
            SpaceWithLinearArea,
        >(this as *mut OptionalStorageBaseMainAllocator, *__args, *__args_2, *__args_3);
        OptionalStorageBaseMainAllocator::__get(this as *mut OptionalStorageBaseMainAllocator)
    }
}

impl optional_2<MarkingWorklistsLocal, OptionalMoveBaseMarkingWorklistsLocal> {
    #[inline]
    pub unsafe fn emplace_marking_worklists(
        this: *mut Self,
        __args: *mut *mut MarkingWorklists,
    ) -> *mut MarkingWorklistsLocal {
        __optional_destruct_base::<MarkingWorklistsLocal>::reset(
            this as *mut __optional_destruct_base<MarkingWorklistsLocal>,
        );
        OptionalStorageBaseMarkingWorklistsLocal::__construct_marking_worklists(
            this as *mut OptionalStorageBaseMarkingWorklistsLocal,
            *__args,
        );
        OptionalStorageBaseMarkingWorklistsLocal::__get(this as *mut OptionalStorageBaseMarkingWorklistsLocal)
    }
}

impl optional_2<OFStream, OptionalMoveBaseOFStream> {
    #[inline]
    pub unsafe fn emplace_io_file(this: *mut Self, __args: *mut *mut IOFILE) -> *mut OFStream {
        __optional_destruct_base::<OFStream>::reset(this as *mut __optional_destruct_base<OFStream>);
        OptionalStorageBaseOFStream::__construct_io_file(this as *mut OptionalStorageBaseOFStream, *__args);
        OptionalStorageBaseOFStream::__get(this as *mut OptionalStorageBaseOFStream)
    }
}

impl optional_2<StdoutStream, OptionalMoveBaseStdoutStream> {
    #[inline]
    pub unsafe fn emplace_0_stdout_stream(this: *mut Self) -> *mut StdoutStream {
        __optional_destruct_base::<StdoutStream>::reset(this as *mut __optional_destruct_base<StdoutStream>);
        OptionalStorageBaseStdoutStream::__construct_3(this as *mut OptionalStorageBaseStdoutStream);
        OptionalStorageBaseStdoutStream::__get(this as *mut OptionalStorageBaseStdoutStream)
    }
}

impl optional_2<TimedHistogramScope, OptionalMoveBaseTimedHistogramScope> {
    #[inline]
    pub unsafe fn emplace_timed_histogram(
        this: *mut Self,
        __args: *mut *mut TimedHistogram,
    ) -> *mut TimedHistogramScope {
        __optional_destruct_base::<TimedHistogramScope>::reset(&raw mut (*this).base.base.base.base.base.base);
        OptionalStorageBaseTimedHistogramScope::__construct_timed_histogram(
            &raw mut (*this).base.base.base.base.base,
            *__args,
        );
        OptionalStorageBaseTimedHistogramScope::__get(&raw mut (*this).base.base.base.base.base)
    }
}

impl optional_2<Zone, OptionalMoveBaseZone> {
    #[inline]
    pub unsafe fn emplace_accounting_allocator(
        this: *mut Self,
        __args: *mut *mut AccountingAllocator,
        __args_2: *const [i8; 22],
    ) -> *mut Zone {
        __optional_destruct_base::<Zone>::reset(this as *mut __optional_destruct_base<Zone>);
        OptionalStorageBaseZone::__construct_accounting_allocator(
            this as *mut OptionalStorageBaseZone,
            *__args,
            __args_2,
        );
        OptionalStorageBaseZone::__get(this as *mut OptionalStorageBaseZone)
    }
}

impl OptionalI32ZoneMap {
    #[inline]
    pub unsafe fn emplace_zone(this: *mut Self, __args: *mut *mut Zone) -> *mut ZoneMapLess<i32, i32> {
        OptionalDestructBaseI32ZoneMap::reset(&raw mut (*this).base.base.base.base.base.base);
        OptionalStorageBaseI32ZoneMap::__construct_zone(&raw mut (*this).base.base.base.base.base, *__args);
        OptionalStorageBaseI32ZoneMap::__get(&raw mut (*this).base.base.base.base.base)
    }
}

impl OptionalU8ZoneVector {
    #[inline]
    pub unsafe fn emplace_str(
        this: *mut Self,
        __args: *const *const u8,
        __args_2: *mut *const u8,
        __args_3: *mut *mut Zone,
    ) -> *mut ZoneVector<u8> {
        __optional_destruct_base::<ZoneVector<u8>>::reset_3(&raw mut (*this).base.base.base.base.base.base);
        OptionalStorageBaseU8ZoneVector::__construct_4::<
            *const u8,
            *const u8,
            *mut Zone,
            *const *const u8,
            *const u8,
            *mut *mut Zone,
            (),
        >(&raw mut (*this).base.base.base.base.base, *__args, *__args_2, *__args_3);
        OptionalStorageBaseU8ZoneVector::__get(&raw mut (*this).base.base.base.base.base)
    }
}

impl optional_2<TFDataAndPipeline, OptionalMoveBaseTFDataAndPipeline> {
    #[inline]
    pub unsafe fn emplace_code_assembler_turboshaft_compilation_job(
        this: *mut Self,
        __args: *mut *mut CodeAssemblerTurboshaftCompilationJob,
    ) -> *mut TFDataAndPipeline {
        __optional_destruct_base::<TFDataAndPipeline>::reset(this as *mut __optional_destruct_base<TFDataAndPipeline>);
        OptionalStorageBaseTFDataAndPipeline::__construct_code_assembler_turboshaft_compilation_job(
            this as *mut OptionalStorageBaseTFDataAndPipeline,
            *__args,
        );
        OptionalStorageBaseTFDataAndPipeline::__get(this as *mut OptionalStorageBaseTFDataAndPipeline)
    }
}

impl optional_2<NodeOriginTable, OptionalMoveBaseNodeOriginTable> {
    #[inline]
    pub unsafe fn emplace_tf_graph(this: *mut Self, __args: *mut *mut TFGraph) -> *mut NodeOriginTable {
        __optional_destruct_base::<NodeOriginTable>::reset_3(this as *mut __optional_destruct_base<NodeOriginTable>);
        OptionalStorageBaseNodeOriginTable::__construct_tf_graph(
            this as *mut OptionalStorageBaseNodeOriginTable,
            *__args,
        );
        OptionalStorageBaseNodeOriginTable::__get(this as *mut OptionalStorageBaseNodeOriginTable)
    }
}

impl optional_2<MemoryAnalyzer, OptionalMoveBaseMemoryAnalyzer> {
    #[inline]
    pub unsafe fn emplace_pipeline_data(
        this: *mut Self,
        __args: *mut *mut PipelineData,
        __args_2: *mut *mut Zone,
        __args_3: *const Graph,
        __args_4: *mut AllocationFolding,
        __args_5: *mut bool,
    ) -> *mut MemoryAnalyzer {
        __optional_destruct_base::<MemoryAnalyzer>::reset(this as *mut __optional_destruct_base<MemoryAnalyzer>);
        OptionalStorageBaseMemoryAnalyzer::__construct_ptr::<
            PipelineData,
            *mut Zone,
            *const Graph,
            AllocationFolding,
            bool,
        >(this as *mut OptionalStorageBaseMemoryAnalyzer, *__args, *__args_2, __args_3, *__args_4, *__args_5);
        OptionalStorageBaseMemoryAnalyzer::__get(this as *mut OptionalStorageBaseMemoryAnalyzer)
    }
}

impl optional_2<PipelineData, OptionalMoveBasePipelineData> {
    #[inline]
    pub unsafe fn emplace_zone_stats_ptr(
        this: *mut Self,
        __args: *mut *mut ZoneStats,
        __args_2: *mut TurboshaftPipelineKind,
        __args_3: *mut *mut Isolate,
        __args_4: *mut *mut OptimizedCompilationInfo,
        __args_5: *mut AssemblerOptions,
        __args_6: *mut i32,
    ) -> *mut PipelineData {
        __optional_destruct_base::<PipelineData>::reset(this as *mut __optional_destruct_base<PipelineData>);
        OptionalStorageBasePipelineData::__construct_zone_stats(
            this as *mut OptionalStorageBasePipelineData,
            *__args,
            *__args_2,
            *__args_3,
            *__args_4,
            __args_5,
            *__args_6,
        );
        OptionalStorageBasePipelineData::__get(this as *mut OptionalStorageBasePipelineData)
    }
}

impl optional_2<UseMap, OptionalMoveBaseUseMap> {
    #[inline]
    pub unsafe fn emplace_graph(this: *mut Self, __args: *mut Graph, __args_2: *mut *mut Zone) -> *mut UseMap {
        __optional_destruct_base::<UseMap>::reset_3(this as *mut __optional_destruct_base<UseMap>);
        OptionalStorageBaseUseMap::__construct_graph(this as *mut OptionalStorageBaseUseMap, __args, *__args_2);
        OptionalStorageBaseUseMap::__get(this as *mut OptionalStorageBaseUseMap)
    }
}

impl optional_2<GraphComponent, OptionalMoveBaseGraphComponent> {
    #[inline]
    pub unsafe fn emplace_zone_with_name(this: *mut Self, __args: *mut ZoneWithName) -> *mut GraphComponent {
        __optional_destruct_base::<GraphComponent>::reset(this as *mut __optional_destruct_base<GraphComponent>);
        OptionalStorageBaseGraphComponent::__construct_zone_with_name(
            this as *mut OptionalStorageBaseGraphComponent,
            __args,
        );
        OptionalStorageBaseGraphComponent::__get(this as *mut OptionalStorageBaseGraphComponent)
    }
}

impl optional_2<IgnoreListCursorValueNode, OptionalMoveBaseValueNodePtrTupleIgnoreListCursor> {
    #[inline]
    pub unsafe fn emplace_value_node(
        this: *mut Self,
        __args: *const ZoneSetValueNode,
    ) -> *mut IgnoreListCursorValueNode {
        OptionalDestructBaseTrue::<IgnoreListCursorValueNode>::reset(&raw mut (*this).base.base.base.base.base.base);
        OptionalStorageBaseValueNodePtrTupleIgnoreListCursor::__construct_15::<*const ZoneSetValueNode>(
            &raw mut (*this).base.base.base.base.base,
            __args,
        );
        OptionalStorageBaseValueNodePtrTupleIgnoreListCursor::__get_2(&raw mut (*this).base.base.base.base.base)
    }
}

impl optional_2<LoopInvariantPropertyFilter, OptionalMoveBaseLoopInvariantPropertyFilter> {
    #[inline]
    pub unsafe fn emplace_loop_effects(
        this: *mut Self,
        __args: *mut *const LoopEffects,
        __args_2: *mut ZoneSet<*mut ValueNode>,
        __args_3: *mut *mut KnownNodeAspects,
    ) -> *mut LoopInvariantPropertyFilter {
        OptionalDestructBaseTrue::<LoopInvariantPropertyFilter>::reset(&raw mut (*this).base.base.base.base.base.base);
        OptionalStorageBaseLoopInvariantPropertyFilter::__construct_ptr_ref::<
            *const LoopEffects,
            *mut ZoneSet<*mut ValueNode>,
            *mut KnownNodeAspects,
            KnownNodeAspects,
        >(&raw mut (*this).base.base.base.base.base, *__args, __args_2, *__args_3);
        OptionalStorageBaseLoopInvariantPropertyFilter::__get_2(&raw mut (*this).base.base.base.base.base)
    }
}

impl optional_2<MaglevGraphLabellerScope, OptionalMoveBaseMaglevGraphLabellerScope> {
    #[inline]
    pub unsafe fn emplace_maglev_graph_labeller(
        this: *mut Self,
        __args: *mut *mut MaglevGraphLabeller,
    ) -> *mut MaglevGraphLabellerScope {
        __optional_destruct_base::<MaglevGraphLabellerScope>::reset(&raw mut (*this).base.base.base.base.base.base);
        OptionalStorageBaseMaglevGraphLabellerScope::__construct_maglev_graph_labeller(
            &raw mut (*this).base.base.base.base.base,
            *__args,
        );
        OptionalStorageBaseMaglevGraphLabellerScope::__get(&raw mut (*this).base.base.base.base.base)
    }
}

impl OptionalSubgraphBaseLabel {
    #[inline]
    pub unsafe fn emplace_maglev_sub_graph_builder(
        this: *mut Self,
        __args: *mut *mut MaglevSubGraphBuilder,
        __args_2: *const i32,
        __args_3: *mut InitializerListSubgraphBaseVariable,
    ) -> *mut SubgraphBaseLabel<MaglevSubGraphBuilder, MaglevGraphBuilder> {
        OptionalDestructBaseSubgraphBaseLabel::reset(&raw mut (*this).base.base.base.base.base.base);
        OptionalStorageBaseSubgraphBaseLabel::__construct_4::<
            *mut MaglevSubGraphBuilder,
            i32,
            InitializerListSubgraphBaseVariable,
            *mut MaglevSubGraphBuilder,
            *const i32,
            InitializerListSubgraphBaseVariable,
            (),
        >(&raw mut (*this).base.base.base.base.base, *__args, *__args_2, *__args_3);
        OptionalStorageBaseSubgraphBaseLabel::__get(&raw mut (*this).base.base.base.base.base)
    }

    #[inline]
    pub unsafe fn emplace_label_for_tracking_interpreter_frame_state(
        this: *mut Self,
        __args: *mut LabelForTrackingInterpreterFrameState,
    ) -> *mut SubgraphBaseLabel<MaglevSubGraphBuilder, MaglevGraphBuilder> {
        OptionalDestructBaseSubgraphBaseLabel::reset(&raw mut (*this).base.base.base.base.base.base);
        OptionalStorageBaseSubgraphBaseLabel::__construct_label_for_tracking_interpreter_frame_state(
            &raw mut (*this).base.base.base.base.base,
            __args,
        );
        OptionalStorageBaseSubgraphBaseLabel::__get(&raw mut (*this).base.base.base.base.base)
    }
}

impl optional<FreezeCacheState> {
    #[inline]
    pub unsafe fn emplace_liftoff_assembler(this: *mut Self, __args: *mut LiftoffAssembler) -> *mut FreezeCacheState {
        OptionalDestructBaseTrue::<FreezeCacheState>::reset(&raw mut (*this).base.base.base.base.base.base);
        OptionalStorageBaseFreezeCacheState::__construct_15::<*mut LiftoffAssembler>(
            &raw mut (*this).base.base.base.base.base,
            __args,
        );
        OptionalStorageBaseFreezeCacheState::__get_2(&raw mut (*this).base.base.base.base.base)
    }
}

impl optional<PartialDate> {
    #[inline]
    pub unsafe fn value_mut_partial_date(this: *mut Self) -> *mut PartialDate {
        if !OptionalStorageBasePartialDate::has_value_3(this as *const OptionalStorageBasePartialDate) {
            __throw_bad_optional_access_2();
        }
        OptionalStorageBasePartialDate::__get_2(this as *mut OptionalStorageBasePartialDate)
    }
}

impl optional_2<String16, OptionalMoveBaseString16> {
    #[inline]
    pub unsafe fn value_or_i8_array(ret: *mut String16, this: *const Self, __v: *const [i8; 1]) {
        if OptionalStorageBaseString16::has_value_2(&raw const (*this).base.base.base.base.base) {
            String16::construct_copy(
                ret,
                OptionalStorageBaseString16::__get_const_2(&raw const (*this).base.base.base.base.base),
            );
        } else {
            String16::construct_from_str(ret, __v as *const i8);
        }
    }

    #[inline]
    pub unsafe fn value_or_str(ret: *mut String16, this: *const Self, __v: *mut *const i8) {
        if OptionalStorageBaseString16::has_value_2(&raw const (*this).base.base.base.base.base) {
            String16::construct_copy(
                ret,
                OptionalStorageBaseString16::__get_const_2(&raw const (*this).base.base.base.base.base),
            );
        } else {
            String16::construct_from_str(ret, *__v);
        }
    }
}

impl rt::Destroy for optional_2<SweptPageState, OptionalMoveBaseSweptPageState> {
    #[inline(always)]
    unsafe fn destroy(this: *mut optional_2<SweptPageState, OptionalMoveBaseSweptPageState>) {
        optional_2::<SweptPageState, OptionalMoveBaseSweptPageState>::destroy(this)
    }
}

impl rt::Destroy for OptionalInternalScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalInternalScope) { OptionalInternalScope::destroy(this) }
}

impl rt::Destroy for optional_2<UnicodeString, OptionalMoveBaseUnicodeString> {
    #[inline(always)]
    unsafe fn destroy(this: *mut optional_2<UnicodeString, OptionalMoveBaseUnicodeString>) {
        optional_2::<UnicodeString, OptionalMoveBaseUnicodeString>::destroy_unicode_string(this)
    }
}

impl rt::Destroy for optional_2<function_106, OptionalMoveBaseFnFunction_20> {
    #[inline(always)]
    unsafe fn destroy(this: *mut optional_2<function_106, OptionalMoveBaseFnFunction_20>) {
        optional_2::<function_106, OptionalMoveBaseFnFunction_20>::destroy(this)
    }
}

impl rt::Destroy for OptionalFn_20 {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalFn_20) { OptionalFn_20::destroy(this) }
}

impl rt::Destroy for OptionalWasmWrapperHandle {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalWasmWrapperHandle) { OptionalWasmWrapperHandle::destroy(this) }
}

impl rt::Destroy for optional_2<UniquePtrDuration, OptionalMoveBaseDurationUniquePtr> {
    #[inline(always)]
    unsafe fn destroy(this: *mut optional_2<UniquePtrDuration, OptionalMoveBaseDurationUniquePtr>) {
        optional_2::<UniquePtrDuration, OptionalMoveBaseDurationUniquePtr>::destroy_6(this)
    }
}

impl rt::Destroy for optional_2<UniquePtrInstant, OptionalMoveBaseInstant> {
    #[inline(always)]
    unsafe fn destroy(this: *mut optional_2<UniquePtrInstant, OptionalMoveBaseInstant>) {
        optional_2::<UniquePtrInstant, OptionalMoveBaseInstant>::destroy_6(this)
    }
}

impl rt::Destroy for optional_2<UniquePtrParsedDate, OptionalMoveBaseParsedDate> {
    #[inline(always)]
    unsafe fn destroy(this: *mut optional_2<UniquePtrParsedDate, OptionalMoveBaseParsedDate>) {
        optional_2::<UniquePtrParsedDate, OptionalMoveBaseParsedDate>::destroy_6(this)
    }
}

impl rt::Destroy for optional_2<UniquePtrParsedDateTime, OptionalMoveBaseParsedDateTime> {
    #[inline(always)]
    unsafe fn destroy(this: *mut optional_2<UniquePtrParsedDateTime, OptionalMoveBaseParsedDateTime>) {
        optional_2::<UniquePtrParsedDateTime, OptionalMoveBaseParsedDateTime>::destroy_6(this)
    }
}

impl rt::Destroy for optional_2<UniquePtrParsedZonedDateTime, OptionalMoveBaseParsedZonedDateTime> {
    #[inline(always)]
    unsafe fn destroy(this: *mut optional_2<UniquePtrParsedZonedDateTime, OptionalMoveBaseParsedZonedDateTime>) {
        optional_2::<UniquePtrParsedZonedDateTime, OptionalMoveBaseParsedZonedDateTime>::destroy_6(this)
    }
}

impl rt::Destroy for optional_2<UniquePtrPlainDate, OptionalMoveBasePlainDate> {
    #[inline(always)]
    unsafe fn destroy(this: *mut optional_2<UniquePtrPlainDate, OptionalMoveBasePlainDate>) {
        optional_2::<UniquePtrPlainDate, OptionalMoveBasePlainDate>::destroy_6(this)
    }
}

impl rt::Destroy for optional_2<UniquePtrPlainDateTime, OptionalMoveBasePlainDateTime> {
    #[inline(always)]
    unsafe fn destroy(this: *mut optional_2<UniquePtrPlainDateTime, OptionalMoveBasePlainDateTime>) {
        optional_2::<UniquePtrPlainDateTime, OptionalMoveBasePlainDateTime>::destroy_6(this)
    }
}

impl rt::Destroy for optional_2<UniquePtrPlainMonthDay, OptionalMoveBasePlainMonthDay> {
    #[inline(always)]
    unsafe fn destroy(this: *mut optional_2<UniquePtrPlainMonthDay, OptionalMoveBasePlainMonthDay>) {
        optional_2::<UniquePtrPlainMonthDay, OptionalMoveBasePlainMonthDay>::destroy_6(this)
    }
}

impl rt::Destroy for optional_2<UniquePtrPlainTime, OptionalMoveBasePlainTime> {
    #[inline(always)]
    unsafe fn destroy(this: *mut optional_2<UniquePtrPlainTime, OptionalMoveBasePlainTime>) {
        optional_2::<UniquePtrPlainTime, OptionalMoveBasePlainTime>::destroy_6(this)
    }
}

impl rt::Destroy for optional_2<UniquePtrPlainYearMonth, OptionalMoveBasePlainYearMonth> {
    #[inline(always)]
    unsafe fn destroy(this: *mut optional_2<UniquePtrPlainYearMonth, OptionalMoveBasePlainYearMonth>) {
        optional_2::<UniquePtrPlainYearMonth, OptionalMoveBasePlainYearMonth>::destroy_6(this)
    }
}

impl rt::Destroy for optional_2<UniquePtrProvider, OptionalMoveBaseProvider> {
    #[inline(always)]
    unsafe fn destroy(this: *mut optional_2<UniquePtrProvider, OptionalMoveBaseProvider>) {
        optional_2::<UniquePtrProvider, OptionalMoveBaseProvider>::destroy_6(this)
    }
}

impl rt::Destroy for optional_2<UniquePtrZonedDateTime, OptionalMoveBaseZonedDateTime> {
    #[inline(always)]
    unsafe fn destroy(this: *mut optional_2<UniquePtrZonedDateTime, OptionalMoveBaseZonedDateTime>) {
        optional_2::<UniquePtrZonedDateTime, OptionalMoveBaseZonedDateTime>::destroy_6(this)
    }
}

impl rt::Destroy for optional_2<VectorF64Allocator, OptionalMoveBaseF64Vector> {
    #[inline(always)]
    unsafe fn destroy(this: *mut optional_2<VectorF64Allocator, OptionalMoveBaseF64Vector>) {
        optional_2::<VectorF64Allocator, OptionalMoveBaseF64Vector>::destroy(this)
    }
}

impl rt::Destroy for optional_2<VectorF32Allocator, OptionalMoveBaseF32Vector> {
    #[inline(always)]
    unsafe fn destroy(this: *mut optional_2<VectorF32Allocator, OptionalMoveBaseF32Vector>) {
        optional_2::<VectorF32Allocator, OptionalMoveBaseF32Vector>::destroy(this)
    }
}

impl rt::Destroy for optional_2<VectorU32Allocator, OptionalMoveBaseU32Vector> {
    #[inline(always)]
    unsafe fn destroy(this: *mut optional_2<VectorU32Allocator, OptionalMoveBaseU32Vector>) {
        optional_2::<VectorU32Allocator, OptionalMoveBaseU32Vector>::destroy(this)
    }
}

impl rt::Destroy for optional_2<VectorElementOfImplCorpusTypeAllocator, OptionalMoveBaseUsizeVector_2> {
    #[inline(always)]
    unsafe fn destroy(this: *mut optional_2<VectorElementOfImplCorpusTypeAllocator, OptionalMoveBaseUsizeVector_2>) {
        optional_2::<VectorElementOfImplCorpusTypeAllocator, OptionalMoveBaseUsizeVector_2>::destroy(this)
    }
}

impl rt::Destroy for OptionalNativeModule {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalNativeModule) { OptionalNativeModule::destroy(this) }
}

impl rt::Destroy for optional_2<OwnedRelativeTo, OptionalMoveBaseOwnedRelativeTo> {
    #[inline(always)]
    unsafe fn destroy(this: *mut optional_2<OwnedRelativeTo, OptionalMoveBaseOwnedRelativeTo>) {
        optional_2::<OwnedRelativeTo, OptionalMoveBaseOwnedRelativeTo>::destroy(this)
    }
}

impl rt::Destroy for optional_2<MicrotasksScope, OptionalMoveBaseMicrotasksScope> {
    #[inline(always)]
    unsafe fn destroy(this: *mut optional_2<MicrotasksScope, OptionalMoveBaseMicrotasksScope>) {
        optional_2::<MicrotasksScope, OptionalMoveBaseMicrotasksScope>::destroy(this)
    }
}

impl rt::Destroy for OptionalMutexGuard {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalMutexGuard) { OptionalMutexGuard::destroy(this) }
}

impl rt::Destroy for OptionalRecursiveMutexGuard {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalRecursiveMutexGuard) { OptionalRecursiveMutexGuard::destroy(this) }
}

impl rt::Destroy for OptionalValueNode {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalValueNode) { OptionalValueNode::destroy(this) }
}

impl rt::Destroy for optional_2<SideEffectCheckScope, OptionalMoveBaseSideEffectCheckScope> {
    #[inline(always)]
    unsafe fn destroy(this: *mut optional_2<SideEffectCheckScope, OptionalMoveBaseSideEffectCheckScope>) {
        optional_2::<SideEffectCheckScope, OptionalMoveBaseSideEffectCheckScope>::destroy(this)
    }
}

impl rt::Destroy
    for optional_2<
        SweepingOnMutatorThreadForGlobalHandlesScope,
        OptionalMoveBaseSweepingOnMutatorThreadForGlobalHandlesScope,
    >
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut optional_2<
            SweepingOnMutatorThreadForGlobalHandlesScope,
            OptionalMoveBaseSweepingOnMutatorThreadForGlobalHandlesScope,
        >,
    ) {
        optional_2::<
            SweepingOnMutatorThreadForGlobalHandlesScope,
            OptionalMoveBaseSweepingOnMutatorThreadForGlobalHandlesScope,
        >::destroy(this)
    }
}

impl rt::Destroy
    for optional_2<WeakProcessingForGlobalHandlesScope, OptionalMoveBaseWeakProcessingForGlobalHandlesScope>
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut optional_2<WeakProcessingForGlobalHandlesScope, OptionalMoveBaseWeakProcessingForGlobalHandlesScope>,
    ) {
        optional_2::<WeakProcessingForGlobalHandlesScope, OptionalMoveBaseWeakProcessingForGlobalHandlesScope>::destroy(
            this,
        )
    }
}

impl rt::Destroy for optional_2<HeritageParsingScope, OptionalMoveBaseHeritageParsingScope> {
    #[inline(always)]
    unsafe fn destroy(this: *mut optional_2<HeritageParsingScope, OptionalMoveBaseHeritageParsingScope>) {
        optional_2::<HeritageParsingScope, OptionalMoveBaseHeritageParsingScope>::destroy(this)
    }
}

impl rt::Destroy for optional_2<CpuFeatureScope, OptionalMoveBaseCpuFeatureScope> {
    #[inline(always)]
    unsafe fn destroy(this: *mut optional_2<CpuFeatureScope, OptionalMoveBaseCpuFeatureScope>) {
        optional_2::<CpuFeatureScope, OptionalMoveBaseCpuFeatureScope>::destroy_8(this)
    }
}

impl rt::Destroy for optional_2<DisableTemporaryObjectTracking, OptionalMoveBaseDisableTemporaryObjectTracking> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut optional_2<DisableTemporaryObjectTracking, OptionalMoveBaseDisableTemporaryObjectTracking>,
    ) {
        optional_2::<DisableTemporaryObjectTracking, OptionalMoveBaseDisableTemporaryObjectTracking>::destroy(this)
    }
}

impl rt::Destroy for optional_2<DisallowJavascriptExecution, OptionalMoveBaseDisallowJavascriptExecution> {
    #[inline(always)]
    unsafe fn destroy(this: *mut optional_2<DisallowJavascriptExecution, OptionalMoveBaseDisallowJavascriptExecution>) {
        optional_2::<DisallowJavascriptExecution, OptionalMoveBaseDisallowJavascriptExecution>::destroy(this)
    }
}

impl rt::Destroy
    for optional_2<DisallowSideEffectsInInterruptHandler, OptionalMoveBaseDisallowSideEffectsInInterruptHandler>
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut optional_2<
            DisallowSideEffectsInInterruptHandler,
            OptionalMoveBaseDisallowSideEffectsInInterruptHandler,
        >,
    ) {
        optional_2::<DisallowSideEffectsInInterruptHandler, OptionalMoveBaseDisallowSideEffectsInInterruptHandler>::destroy(this)
    }
}

impl rt::Destroy for optional_2<EmbedderStackStateScope, OptionalMoveBaseEmbedderStackStateScope> {
    #[inline(always)]
    unsafe fn destroy(this: *mut optional_2<EmbedderStackStateScope, OptionalMoveBaseEmbedderStackStateScope>) {
        optional_2::<EmbedderStackStateScope, OptionalMoveBaseEmbedderStackStateScope>::destroy(this)
    }
}

impl rt::Destroy for OptionalU16FastJsonStringifier {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalU16FastJsonStringifier) { OptionalU16FastJsonStringifier::destroy(this) }
}

impl rt::Destroy for optional_2<IgnoreLocalGCRequests, OptionalMoveBaseIgnoreLocalGCRequests> {
    #[inline(always)]
    unsafe fn destroy(this: *mut optional_2<IgnoreLocalGCRequests, OptionalMoveBaseIgnoreLocalGCRequests>) {
        optional_2::<IgnoreLocalGCRequests, OptionalMoveBaseIgnoreLocalGCRequests>::destroy(this)
    }
}

impl rt::Destroy for optional_2<ExceptionScope, OptionalMoveBaseExceptionScope> {
    #[inline(always)]
    unsafe fn destroy(this: *mut optional_2<ExceptionScope, OptionalMoveBaseExceptionScope>) {
        optional_2::<ExceptionScope, OptionalMoveBaseExceptionScope>::destroy(this)
    }
}

impl rt::Destroy for optional_2<MemoryChunkAllocationResult, OptionalMoveBaseMemoryChunkAllocationResult> {
    #[inline(always)]
    unsafe fn destroy(this: *mut optional_2<MemoryChunkAllocationResult, OptionalMoveBaseMemoryChunkAllocationResult>) {
        optional_2::<MemoryChunkAllocationResult, OptionalMoveBaseMemoryChunkAllocationResult>::destroy(this)
    }
}

impl rt::Destroy for optional_2<PooledVirtualMemory, OptionalMoveBasePooledVirtualMemory> {
    #[inline(always)]
    unsafe fn destroy(this: *mut optional_2<PooledVirtualMemory, OptionalMoveBasePooledVirtualMemory>) {
        optional_2::<PooledVirtualMemory, OptionalMoveBasePooledVirtualMemory>::destroy(this)
    }
}

impl rt::Destroy for optional_2<OptionalTimedHistogramScope, OptionalMoveBaseOptionalTimedHistogramScope> {
    #[inline(always)]
    unsafe fn destroy(this: *mut optional_2<OptionalTimedHistogramScope, OptionalMoveBaseOptionalTimedHistogramScope>) {
        optional_2::<OptionalTimedHistogramScope, OptionalMoveBaseOptionalTimedHistogramScope>::destroy(this)
    }
}

impl rt::Destroy for optional_2<ParkedMutexGuard, OptionalMoveBaseParkedMutexGuard> {
    #[inline(always)]
    unsafe fn destroy(this: *mut optional_2<ParkedMutexGuard, OptionalMoveBaseParkedMutexGuard>) {
        optional_2::<ParkedMutexGuard, OptionalMoveBaseParkedMutexGuard>::destroy(this)
    }
}

impl rt::Destroy for OptionalBlockState {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalBlockState) { OptionalBlockState::destroy(this) }
}

impl rt::Destroy for OptionalBlockState_2 {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalBlockState_2) { OptionalBlockState_2::destroy(this) }
}

impl rt::Destroy for optional_2<PooledPage, OptionalMoveBasePooledPage> {
    #[inline(always)]
    unsafe fn destroy(this: *mut optional_2<PooledPage, OptionalMoveBasePooledPage>) {
        optional_2::<PooledPage, OptionalMoveBasePooledPage>::destroy(this)
    }
}

impl rt::Destroy for optional_2<ProfilingMigrationObserver, OptionalMoveBaseProfilingMigrationObserver> {
    #[inline(always)]
    unsafe fn destroy(this: *mut optional_2<ProfilingMigrationObserver, OptionalMoveBaseProfilingMigrationObserver>) {
        optional_2::<ProfilingMigrationObserver, OptionalMoveBaseProfilingMigrationObserver>::destroy_8(this)
    }
}

impl rt::Destroy for optional_2<RwxMemoryWriteScope, OptionalMoveBaseRwxMemoryWriteScope> {
    #[inline(always)]
    unsafe fn destroy(this: *mut optional_2<RwxMemoryWriteScope, OptionalMoveBaseRwxMemoryWriteScope>) {
        optional_2::<RwxMemoryWriteScope, OptionalMoveBaseRwxMemoryWriteScope>::destroy(this)
    }
}

impl rt::Destroy for optional_2<SafepointScope, OptionalMoveBaseSafepointScope> {
    #[inline(always)]
    unsafe fn destroy(this: *mut optional_2<SafepointScope, OptionalMoveBaseSafepointScope>) {
        optional_2::<SafepointScope, OptionalMoveBaseSafepointScope>::destroy(this)
    }
}

impl rt::Destroy
    for optional_2<SharedObjectConditionalSafePublishGuard, OptionalMoveBaseSharedObjectConditionalSafePublishGuard>
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut optional_2<
            SharedObjectConditionalSafePublishGuard,
            OptionalMoveBaseSharedObjectConditionalSafePublishGuard,
        >,
    ) {
        optional_2::<SharedObjectConditionalSafePublishGuard, OptionalMoveBaseSharedObjectConditionalSafePublishGuard>::destroy(this)
    }
}

impl rt::Destroy for optional_2<FlatContent, OptionalMoveBaseFlatContent> {
    #[inline(always)]
    unsafe fn destroy(this: *mut optional_2<FlatContent, OptionalMoveBaseFlatContent>) {
        optional_2::<FlatContent, OptionalMoveBaseFlatContent>::destroy_8(this)
    }
}

impl rt::Destroy for optional_2<SuppressDebug, OptionalMoveBaseSuppressDebug> {
    #[inline(always)]
    unsafe fn destroy(this: *mut optional_2<SuppressDebug, OptionalMoveBaseSuppressDebug>) {
        optional_2::<SuppressDebug, OptionalMoveBaseSuppressDebug>::destroy(this)
    }
}

impl rt::Destroy for optional_2<JitPageReference, OptionalMoveBaseJitPageReference> {
    #[inline(always)]
    unsafe fn destroy(this: *mut optional_2<JitPageReference, OptionalMoveBaseJitPageReference>) {
        optional_2::<JitPageReference, OptionalMoveBaseJitPageReference>::destroy(this)
    }
}

impl rt::Destroy for optional_2<TimedHistogramScope, OptionalMoveBaseTimedHistogramScope> {
    #[inline(always)]
    unsafe fn destroy(this: *mut optional_2<TimedHistogramScope, OptionalMoveBaseTimedHistogramScope>) {
        optional_2::<TimedHistogramScope, OptionalMoveBaseTimedHistogramScope>::destroy(this)
    }
}

impl rt::Destroy for optional_2<UnparkedScope, OptionalMoveBaseUnparkedScope> {
    #[inline(always)]
    unsafe fn destroy(this: *mut optional_2<UnparkedScope, OptionalMoveBaseUnparkedScope>) {
        optional_2::<UnparkedScope, OptionalMoveBaseUnparkedScope>::destroy(this)
    }
}

impl rt::Destroy for OptionalVMStateGC {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalVMStateGC) { OptionalVMStateGC::destroy(this) }
}

impl rt::Destroy for optional_2<VirtualMemory, OptionalMoveBaseVirtualMemory> {
    #[inline(always)]
    unsafe fn destroy(this: *mut optional_2<VirtualMemory, OptionalMoveBaseVirtualMemory>) {
        optional_2::<VirtualMemory, OptionalMoveBaseVirtualMemory>::destroy(this)
    }
}

impl rt::Destroy for OptionalI32ZoneMap {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalI32ZoneMap) { OptionalI32ZoneMap::destroy(this) }
}

impl rt::Destroy for OptionalU8ZoneVector {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalU8ZoneVector) { OptionalU8ZoneVector::destroy_8(this) }
}

impl rt::Destroy for optional_2<BytecodeOffsetIterator, OptionalMoveBaseBytecodeOffsetIterator> {
    #[inline(always)]
    unsafe fn destroy(this: *mut optional_2<BytecodeOffsetIterator, OptionalMoveBaseBytecodeOffsetIterator>) {
        optional_2::<BytecodeOffsetIterator, OptionalMoveBaseBytecodeOffsetIterator>::destroy(this)
    }
}

impl rt::Destroy for optional_2<ElementAccessInfo, OptionalMoveBaseElementAccessInfo> {
    #[inline(always)]
    unsafe fn destroy(this: *mut optional_2<ElementAccessInfo, OptionalMoveBaseElementAccessInfo>) {
        optional_2::<ElementAccessInfo, OptionalMoveBaseElementAccessInfo>::destroy_8(this)
    }
}

impl rt::Destroy for OptionalAssemblerAssertTypesReducer {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalAssemblerAssertTypesReducer) {
        OptionalAssemblerAssertTypesReducer::destroy(this)
    }
}

impl rt::Destroy for OptionalAssemblerBlockInstrumentationReducer {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalAssemblerBlockInstrumentationReducer) {
        OptionalAssemblerBlockInstrumentationReducer::destroy(this)
    }
}

impl rt::Destroy for OptionalAssemblerDeadCodeEliminationReducerStackCheckLoweringReducer {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalAssemblerDeadCodeEliminationReducerStackCheckLoweringReducer) {
        OptionalAssemblerDeadCodeEliminationReducerStackCheckLoweringReducer::destroy(this)
    }
}

impl rt::Destroy for OptionalAssemblerIfElseCascadeToSwitchReducer {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalAssemblerIfElseCascadeToSwitchReducer) {
        OptionalAssemblerIfElseCascadeToSwitchReducer::destroy(this)
    }
}

impl rt::Destroy for OptionalAssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalAssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer) {
        OptionalAssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer::destroy(this)
    }
}

impl rt::Destroy for OptionalAssemblerLateEscapeAnalysisReducerValueNumberingReducer {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalAssemblerLateEscapeAnalysisReducerValueNumberingReducer) {
        OptionalAssemblerLateEscapeAnalysisReducerValueNumberingReducer::destroy(this)
    }
}

impl rt::Destroy for OptionalAssemblerLateLoadEliminationReducerMachineOptimizationReducer {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalAssemblerLateLoadEliminationReducerMachineOptimizationReducer) {
        OptionalAssemblerLateLoadEliminationReducerMachineOptimizationReducer::destroy(this)
    }
}

impl rt::Destroy for OptionalAssemblerLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut OptionalAssemblerLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer,
    ) {
        OptionalAssemblerLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer::destroy(this)
    }
}

impl rt::Destroy for OptionalAssemblerLoopOptimizationReducer {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalAssemblerLoopOptimizationReducer) {
        OptionalAssemblerLoopOptimizationReducer::destroy(this)
    }
}

impl rt::Destroy for OptionalAssemblerLoopPeelingReducerMachineOptimizationReducer {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalAssemblerLoopPeelingReducerMachineOptimizationReducer) {
        OptionalAssemblerLoopPeelingReducerMachineOptimizationReducer::destroy(this)
    }
}

impl rt::Destroy for OptionalAssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalAssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer) {
        OptionalAssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer::destroy(this)
    }
}

impl rt::Destroy for OptionalAssemblerLoopStackCheckElisionReducerLoopUnrollingReducer {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalAssemblerLoopStackCheckElisionReducerLoopUnrollingReducer) {
        OptionalAssemblerLoopStackCheckElisionReducerLoopUnrollingReducer::destroy(this)
    }
}

impl rt::Destroy for OptionalAssemblerMachineOptimizationReducerBranchEliminationReducer {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalAssemblerMachineOptimizationReducerBranchEliminationReducer) {
        OptionalAssemblerMachineOptimizationReducerBranchEliminationReducer::destroy(this)
    }
}

impl rt::Destroy for OptionalAssemblerMachineOptimizationReducerMemoryOptimizationReducer {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalAssemblerMachineOptimizationReducerMemoryOptimizationReducer) {
        OptionalAssemblerMachineOptimizationReducerMemoryOptimizationReducer::destroy(this)
    }
}

impl rt::Destroy for OptionalAssemblerMachineOptimizationReducerValueNumberingReducer {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalAssemblerMachineOptimizationReducerValueNumberingReducer) {
        OptionalAssemblerMachineOptimizationReducerValueNumberingReducer::destroy(this)
    }
}

impl rt::Destroy for OptionalAssemblerMaglevAssertTypesReducer {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalAssemblerMaglevAssertTypesReducer) {
        OptionalAssemblerMaglevAssertTypesReducer::destroy(this)
    }
}

impl rt::Destroy for OptionalAssemblerTypedOptimizationsReducer {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalAssemblerTypedOptimizationsReducer) {
        OptionalAssemblerTypedOptimizationsReducer::destroy(this)
    }
}

impl rt::Destroy for OptionalAssemblerWasmInJSInliningReducer {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalAssemblerWasmInJSInliningReducer) {
        OptionalAssemblerWasmInJSInliningReducer::destroy(this)
    }
}

impl rt::Destroy for OptionalAssemblerWasmLoadEliminationReducerWasmGCTypedOptimizationReducer {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalAssemblerWasmLoadEliminationReducerWasmGCTypedOptimizationReducer) {
        OptionalAssemblerWasmLoadEliminationReducerWasmGCTypedOptimizationReducer::destroy(this)
    }
}

impl rt::Destroy for OptionalAssemblerWasmLoweringReducerMachineOptimizationReducer {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalAssemblerWasmLoweringReducerMachineOptimizationReducer) {
        OptionalAssemblerWasmLoweringReducerMachineOptimizationReducer::destroy(this)
    }
}

impl rt::Destroy for OptionalAssemblerWasmLoweringReducerStringEscapeAnalysisReducer {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalAssemblerWasmLoweringReducerStringEscapeAnalysisReducer) {
        OptionalAssemblerWasmLoweringReducerStringEscapeAnalysisReducer::destroy(this)
    }
}

impl rt::Destroy for OptionalAssemblerWasmRevecReducer {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalAssemblerWasmRevecReducer) { OptionalAssemblerWasmRevecReducer::destroy(this) }
}

impl rt::Destroy for OptionalAssemblerWasmShuffleReducer {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalAssemblerWasmShuffleReducer) {
        OptionalAssemblerWasmShuffleReducer::destroy(this)
    }
}

impl rt::Destroy for OptionalAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalAssembler) { OptionalAssembler::destroy(this) }
}

impl rt::Destroy for OptionalAssemblerGraphVisitor {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalAssemblerGraphVisitor) { OptionalAssemblerGraphVisitor::destroy(this) }
}

impl rt::Destroy for OptionalAssemblerDataViewLoweringReducer {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalAssemblerDataViewLoweringReducer) {
        OptionalAssemblerDataViewLoweringReducer::destroy(this)
    }
}

impl rt::Destroy for optional_2<HoleCheckElisionScope, OptionalMoveBaseHoleCheckElisionScope> {
    #[inline(always)]
    unsafe fn destroy(this: *mut optional_2<HoleCheckElisionScope, OptionalMoveBaseHoleCheckElisionScope>) {
        optional_2::<HoleCheckElisionScope, OptionalMoveBaseHoleCheckElisionScope>::destroy(this)
    }
}

impl rt::Destroy for optional_2<MaglevGraphLabellerScope, OptionalMoveBaseMaglevGraphLabellerScope> {
    #[inline(always)]
    unsafe fn destroy(this: *mut optional_2<MaglevGraphLabellerScope, OptionalMoveBaseMaglevGraphLabellerScope>) {
        optional_2::<MaglevGraphLabellerScope, OptionalMoveBaseMaglevGraphLabellerScope>::destroy(this)
    }
}

impl rt::Destroy for optional_2<MaglevLoopPeelerLoopInfo, OptionalMoveBaseLoopInfo> {
    #[inline(always)]
    unsafe fn destroy(this: *mut optional_2<MaglevLoopPeelerLoopInfo, OptionalMoveBaseLoopInfo>) {
        optional_2::<MaglevLoopPeelerLoopInfo, OptionalMoveBaseLoopInfo>::destroy(this)
    }
}

impl rt::Destroy for OptionalPendingSplice_2 {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalPendingSplice_2) { OptionalPendingSplice_2::destroy_8(this) }
}

impl rt::Destroy for OptionalSubgraphBaseLabel {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalSubgraphBaseLabel) { OptionalSubgraphBaseLabel::destroy(this) }
}

impl rt::Destroy for optional_2<CompileLazyTimingScope, OptionalMoveBaseCompileLazyTimingScope> {
    #[inline(always)]
    unsafe fn destroy(this: *mut optional_2<CompileLazyTimingScope, OptionalMoveBaseCompileLazyTimingScope>) {
        optional_2::<CompileLazyTimingScope, OptionalMoveBaseCompileLazyTimingScope>::destroy(this)
    }
}

impl rt::Destroy for optional_2<TraceFunctionExit, OptionalMoveBaseTraceFunctionExit> {
    #[inline(always)]
    unsafe fn destroy(this: *mut optional_2<TraceFunctionExit, OptionalMoveBaseTraceFunctionExit>) {
        optional_2::<TraceFunctionExit, OptionalMoveBaseTraceFunctionExit>::destroy(this)
    }
}

impl rt::Destroy for optional_2<CompilationEnv, OptionalMoveBaseCompilationEnv> {
    #[inline(always)]
    unsafe fn destroy(this: *mut optional_2<CompilationEnv, OptionalMoveBaseCompilationEnv>) {
        optional_2::<CompilationEnv, OptionalMoveBaseCompilationEnv>::destroy(this)
    }
}

impl rt::Destroy for optional_2<GeneratorRecursionScope, OptionalMoveBaseGeneratorRecursionScope> {
    #[inline(always)]
    unsafe fn destroy(this: *mut optional_2<GeneratorRecursionScope, OptionalMoveBaseGeneratorRecursionScope>) {
        optional_2::<GeneratorRecursionScope, OptionalMoveBaseGeneratorRecursionScope>::destroy(this)
    }
}

impl rt::Destroy for optional_2<String16, OptionalMoveBaseString16> {
    #[inline(always)]
    unsafe fn destroy(this: *mut optional_2<String16, OptionalMoveBaseString16>) {
        optional_2::<String16, OptionalMoveBaseString16>::destroy(this)
    }
}

impl rt::Destroy for optional_2<Binary, OptionalMoveBaseBinary> {
    #[inline(always)]
    unsafe fn destroy(this: *mut optional_2<Binary, OptionalMoveBaseBinary>) {
        optional_2::<Binary, OptionalMoveBaseBinary>::destroy(this)
    }
}
