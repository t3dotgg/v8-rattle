//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__optional/comparison.h, third_party/libc++/src/include/__optional/optional.h

use std::marker::PhantomData;
use crate::imports::{__libcpp_verbose_abort, construct_move_unicode_string, dispose_12};
use crate::include::cppgc::common::{EmbedderStackState, StackStartScope};
use crate::include::cppgc::platform::AllocationSampler;
use crate::include::v8_isolate::IsolatePriority;
use crate::include::v8_microtask_queue::MicrotasksScope;
use crate::include::v8_script::CompatibilityCheckResult;
use crate::include::v8_unwinder::StateTag;
use crate::lib::functional::{__policy_storage, function, function_7};
use crate::lib::memory::{
    __construct_at_with_2_args_5, __construct_at_with_3_args, __construct_at_with_3_args_3, shared_ptr, weak_ptr,
};
use crate::lib::optional::{
    OptionalAllocationCounter, OptionalBasicBlockRef, OptionalBinary, OptionalBitVector,
    OptionalBytecodeOffsetIterator, OptionalCheckedAllocationSampler, OptionalCodegenComponent,
    OptionalCompactionSpace, OptionalCompilationEnv, OptionalCompileLazyTimingScope,
    OptionalCopyAssignBaseCheckedAllocationSampler, OptionalCopyAssignBaseFalse,
    OptionalCopyAssignBaseRwxMemoryWriteScope, OptionalCopyAssignBaseString16, OptionalCopyBaseFalse,
    OptionalCopyBaseJitPageReference, OptionalCopyBaseNativeModule, OptionalCpuFeatureScope,
    OptionalDestructBaseSegmentedTableSegment, OptionalDestructBaseTrue, OptionalDisableTemporaryObjectTracking,
    OptionalDisallowJavascriptExecution, OptionalDisallowSideEffectsInInterruptHandler, OptionalDuration,
    OptionalElementAccessInfo, OptionalEmbedderStackStateScope, OptionalExceptionScope, OptionalF32, OptionalF64Vector,
    OptionalFeedbackNexus, OptionalFnFunction_4, OptionalGeneratorRecursionScope, OptionalGraphComponent,
    OptionalHandlerTable, OptionalHeritageParsingScope, OptionalHoleCheckElisionScope, OptionalIgnoreLocalGCRequests,
    OptionalInstant, OptionalInstructionComponent, OptionalJitPageReference, OptionalLoopInfo,
    OptionalLoopInvariantPropertyFilter, OptionalMaglevGraphLabellerScope, OptionalMarkingWorklistsLocal,
    OptionalMemoryAnalyzer, OptionalMemoryChunkAllocationResult, OptionalMicrotasksScope,
    OptionalMoveAssignBaseBasicBlockRef, OptionalMoveAssignBaseCheckedAllocationSampler, OptionalMoveAssignBaseFalse,
    OptionalMoveAssignBaseFnFunction_4, OptionalMoveAssignBaseMemoryChunkAllocationResult,
    OptionalMoveAssignBaseMutexGuard, OptionalMoveAssignBaseRwxMemoryWriteScope, OptionalMoveAssignBaseString16,
    OptionalMoveBaseAssembler, OptionalMoveBaseAssemblerAssertTypesReducer,
    OptionalMoveBaseAssemblerBlockInstrumentationReducer, OptionalMoveBaseAssemblerDataViewLoweringReducer,
    OptionalMoveBaseAssemblerDeadCodeEliminationReducerStackCheckLoweringReducer,
    OptionalMoveBaseAssemblerGraphVisitor, OptionalMoveBaseAssemblerIfElseCascadeToSwitchReducer,
    OptionalMoveBaseAssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer,
    OptionalMoveBaseAssemblerLateEscapeAnalysisReducerValueNumberingReducer,
    OptionalMoveBaseAssemblerLateLoadEliminationReducerMachineOptimizationReducer,
    OptionalMoveBaseAssemblerLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer,
    OptionalMoveBaseAssemblerLoopOptimizationReducer,
    OptionalMoveBaseAssemblerLoopPeelingReducerMachineOptimizationReducer,
    OptionalMoveBaseAssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer,
    OptionalMoveBaseAssemblerLoopStackCheckElisionReducerLoopUnrollingReducer,
    OptionalMoveBaseAssemblerMachineOptimizationReducerBranchEliminationReducer,
    OptionalMoveBaseAssemblerMachineOptimizationReducerMemoryOptimizationReducer,
    OptionalMoveBaseAssemblerMachineOptimizationReducerValueNumberingReducer,
    OptionalMoveBaseAssemblerMaglevAssertTypesReducer, OptionalMoveBaseAssemblerTypedOptimizationsReducer,
    OptionalMoveBaseAssemblerWasmInJSInliningReducer,
    OptionalMoveBaseAssemblerWasmLoadEliminationReducerWasmGCTypedOptimizationReducer,
    OptionalMoveBaseAssemblerWasmLoweringReducerMachineOptimizationReducer,
    OptionalMoveBaseAssemblerWasmLoweringReducerStringEscapeAnalysisReducer, OptionalMoveBaseAssemblerWasmRevecReducer,
    OptionalMoveBaseAssemblerWasmShuffleReducer, OptionalMoveBaseBlockState, OptionalMoveBaseBlockState_2,
    OptionalMoveBaseFnFunction_21, OptionalMoveBaseI32ZoneMap, OptionalMoveBaseInternalScope,
    OptionalMoveBaseJitPageReference, OptionalMoveBaseMaglevGraphBuilder, OptionalMoveBaseMaybeObjectHandle,
    OptionalMoveBaseNativeModule, OptionalMoveBaseObjectMaybeDirectHandle, OptionalMoveBaseOperationStateLiveness,
    OptionalMoveBasePendingSplice_2, OptionalMoveBaseSubgraphBaseLabel, OptionalMoveBaseTrue,
    OptionalMoveBaseU16FastJsonStringifier, OptionalMoveBaseU16ZoneList, OptionalMoveBaseU8ZoneList,
    OptionalMoveBaseU8ZoneVector, OptionalMoveBaseUsizeOptional, OptionalMoveBaseVMStateGC,
    OptionalMoveBaseValueNodeSmallVector, OptionalMoveBaseWasmWrapperHandle, OptionalMoveBaseWriteBarrierPromise,
    OptionalMutexGuard, OptionalObject, OptionalOptionalTimedHistogramScope, OptionalOwnedRelativeTo,
    OptionalParkedMutexGuard, OptionalParsedDate, OptionalParsedDateTime, OptionalParsedZonedDateTime,
    OptionalPipelineData, OptionalPlainDate, OptionalPlainDateTime, OptionalPlainMonthDay, OptionalPlainTime,
    OptionalPlainYearMonth, OptionalPooledPage, OptionalPooledVirtualMemory, OptionalPreParser,
    OptionalProfilingMigrationObserver, OptionalProvider, OptionalRecursiveMutexGuard, OptionalRegisterComponent,
    OptionalRwxMemoryWriteScope, OptionalSafepointScope, OptionalSegmentedTableSegmentCompactionResult,
    OptionalSharedObjectConditionalSafePublishGuard, OptionalSideEffectCheckScope, OptionalStdoutStream,
    OptionalStorageBaseJitPageReference, OptionalStorageBaseMaglevGraphBuilder, OptionalStorageBaseMaybeObjectHandle,
    OptionalStorageBaseNativeModule, OptionalStorageBaseObjectMaybeDirectHandle,
    OptionalStorageBaseOperationStateLiveness, OptionalStorageBasePendingSplice_2,
    OptionalStorageBaseSegmentedTableSegment, OptionalStorageBaseU8ZoneVector, OptionalStorageBaseUnit,
    OptionalStorageBaseUnitValue, OptionalStorageBaseUsizeOptional, OptionalStorageBaseWord32, OptionalString16,
    OptionalStringBasicString, OptionalSuppressDebug, OptionalSweepingOnMutatorThreadForGlobalHandlesScope,
    OptionalSweptPageState, OptionalTraceFunctionExit, OptionalU32Vector, OptionalUnicodeString, OptionalUnparkedScope,
    OptionalUseMap, OptionalUsizeVector, OptionalVirtualMemory, OptionalWeakProcessingForGlobalHandlesScope,
    OptionalZone, OptionalZonedDateTime, __optional_copy_assign_base, __optional_copy_base, __optional_destruct_base,
    __optional_move_assign_base, __optional_move_base, __optional_storage_base, __throw_bad_optional_access_2,
    optional, optional_2, optional_3,
};
use crate::lib::span::span;
use crate::lib::string::string;
use crate::lib::third_party::icu::source::common::unicode::unistr::UnicodeString;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::OwnedRelativeTo::OwnedRelativeTo;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::PartialDate::PartialDate;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::Unit::{
    Unit, UnitValue,
};
use crate::lib::tuple::{TupleObjectWord32V, tuple_0};
use crate::lib::utility::{IN_PLACE, in_place_t, pair};
use crate::opaque::IsNewGenerationTag;
use crate::src::ast::ast::VariableProxy;
use crate::src::ast::ast_function_literal_id_reindexer::AllowReindexScope;
use crate::src::ast::ast_value_factory::AstValueFactory;
use crate::src::ast::scopes::HeritageParsingScope;
use crate::src::base::platform::mutex::{Mutex, MutexGuard};
use crate::src::base::small_vector::SmallVector;
use crate::src::base::strong_alias::StrongAlias;
use crate::src::base::vector::Vector;
use crate::src::baseline::bytecode_offset_iterator::BytecodeOffsetIterator;
use crate::src::codegen::assembler::{AssemblerBase, AssemblerOptions, CpuFeatureScope};
use crate::src::codegen::bailout_reason::BailoutReason;
use crate::src::codegen::cpu_features::CpuFeature;
use crate::src::codegen::handler_table::HandlerTable;
use crate::src::codegen::optimized_compilation_info::OptimizedCompilationInfo;
use crate::src::common::assert_scope::{
    DisallowGarbageCollection, DisallowJavascriptExecution, DisallowSideEffectsInInterruptHandler,
};
use crate::src::common::code_memory_access::{JitPageReference, RwxMemoryWriteScope};
use crate::src::common::globals::{AllocationSpace, AllocationType, CompactionSpaceKind, Executability, GarbageCollector};
use crate::src::common::message_template::MessageTemplate;
use crate::src::compiler::access_info::ElementAccessInfo;
use crate::src::compiler::backend::instruction_codes::FlagsCondition;
use crate::src::compiler::feedback_source::FeedbackSource;
use crate::src::compiler::js_call_reducer::JSCallReducerAssemblerClosure;
use crate::src::compiler::js_native_context_specialization::{
    JSNativeContextSpecializationBuildElementAccessForTypedArrayOrRabGsabTypedArrayClosure,
    JSNativeContextSpecializationBuildElementAccessForTypedArrayOrRabGsabTypedArrayClosure_2,
    JSNativeContextSpecializationBuildElementAccessForTypedArrayOrRabGsabTypedArrayClosure_3,
    JSNativeContextSpecializationBuildElementAccessForTypedArrayOrRabGsabTypedArrayClosure_4,
};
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
use crate::src::compiler::node::Node;
use crate::src::compiler::operator::Operator;
use crate::src::compiler::pipeline::{PipelineState, TFDataAndPipeline};
use crate::src::compiler::turbofan_types::Type;
use crate::src::compiler::turboshaft::types;
use crate::src::compiler::turboshaft::assembler::{
    AssemblerAssertTypesReducer, AssemblerBlockInstrumentationReducer, AssemblerDataViewLoweringReducerVariableReducer,
    AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer, AssemblerGraphVisitor, AssemblerGraphVisitor_2,
    AssemblerIfElseCascadeToSwitchReducer, AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer,
    AssemblerLateEscapeAnalysisReducerValueNumberingReducer,
    AssemblerLateLoadEliminationReducerMachineOptimizationReducer,
    AssemblerLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer, AssemblerLoopOptimizationReducer,
    AssemblerLoopPeelingReducerMachineOptimizationReducer,
    AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer,
    AssemblerLoopStackCheckElisionReducerLoopUnrollingReducer,
    AssemblerMachineOptimizationReducerBranchEliminationReducer,
    AssemblerMachineOptimizationReducerMemoryOptimizationReducer,
    AssemblerMachineOptimizationReducerValueNumberingReducer, AssemblerMaglevAssertTypesReducer,
    AssemblerTypedOptimizationsReducer, AssemblerWasmInJSInliningReducer,
    AssemblerWasmLoadEliminationReducerWasmGCTypedOptimizationReducer,
    AssemblerWasmLoweringReducerMachineOptimizationReducer, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
    AssemblerWasmRevecReducer, AssemblerWasmShuffleReducer, CatchScopeImpl,
};
use crate::src::compiler::turboshaft::dead_code_elimination_reducer::OperationStateLiveness;
use crate::src::compiler::turboshaft::graph::Graph;
use crate::src::compiler::turboshaft::index::{OpIndex, V, Word32};
use crate::src::compiler::turboshaft::memory_optimization_reducer::{AllocationFolding, MemoryAnalyzer};
use crate::src::compiler::turboshaft::phase::{
    CodegenComponent, GraphComponent, InstructionComponent, PipelineData, RegisterComponent, TurboshaftPipelineKind,
};
use crate::src::compiler::turboshaft::sidetable::FixedOpIndexSidetable;
use crate::src::compiler::turboshaft::types::Float64Type;
use crate::src::compiler::turboshaft::use_map::UseMap;
use crate::src::compiler::turboshaft::zone_with_name::ZoneWithName;
use crate::src::compiler::zone_stats::ZoneStats;
use crate::src::copies::base::small_vector::INLINE_SIZE_8;
use crate::src::copies::lib::memory::{
    __construct_at_allocation_type, __construct_at_i8_array, __construct_at_isolate_ref, __construct_at_mutex_guard,
    __construct_at_old_space, __construct_at_scanner, __construct_at_str, __construct_at_turboshaft_pipeline_kind,
};
use crate::src::debug::debug::{DisableTemporaryObjectTracking, SuppressDebug};
use crate::src::debug::debug_interface::SideEffectCheckScope;
use crate::src::execution::isolate::{ExceptionScope, Isolate, SetCurrentIsolateScope};
use crate::src::execution::vm_state::VMState;
use crate::src::flags::flags::FlagValue;
use crate::src::handles::handles::{DirectHandle, Handle_2};
use crate::src::handles::maybe_handles::{MaybeDirectHandle, MaybeObjectHandle};
use crate::src::heap::allocation_observer::AllocationCounter;
use crate::src::heap::base::basic_slot_set::SlotCallbackResult;
use crate::src::heap::cppgc_internal::heap_base::{CheckedAllocationSampler, HeapBase};
use crate::src::heap::cppgc_internal::heap_config::CollectionType;
use crate::src::heap::cppgc_internal::metric_recorder::GCCycle;
use crate::src::heap::cppgc_internal::stats_collector::{InternalScope, ScopeContext, TraceCategory};
use crate::src::heap::cppgc_internal::sweeper::SweptPageState;
use crate::src::heap::cppgc_js::cpp_heap::{
    SweepingOnMutatorThreadForGlobalHandlesScope, WeakProcessingForGlobalHandlesScope,
};
use crate::src::heap::heap::{EmbedderStackStateOrigin, EmbedderStackStateScope, Heap, IgnoreLocalGCRequests};
use crate::src::heap::linear_allocation_area::LinearAllocationArea;
use crate::src::heap::local_heap::LocalHeap;
use crate::src::heap::main_allocator::{LinearAreaOriginalData, MainAllocator};
use crate::src::heap::mark_compact::ClearFlushedJsFunctionsClosure;
use crate::src::heap::marking::WorklistTarget;
use crate::src::heap::marking_worklist::{MarkingWorklists, MarkingWorklistsLocal};
use crate::src::heap::memory_allocator::MemoryChunkAllocationResult;
use crate::src::heap::memory_pool::{PooledPage, PooledVirtualMemory};
use crate::src::heap::paged_spaces::{CompactionSpace, DestinationHeap, OldSpace};
use crate::src::heap::parked_scope::{ParkedMutexGuard, UnparkedScope};
use crate::src::heap::safepoint::{GlobalSafepointScope, IsolateSafepointScope, SafepointScope};
use crate::src::inspector::string_16::String16;
use crate::src::inspector::string_util::Binary;
use crate::src::interpreter::bytecode_generator::{
    BytecodeGeneratorContextScope, BytecodeGeneratorCurrentScope, HoleCheckElisionScope,
};
use crate::src::interpreter::bytecodes::Bytecode;
use crate::src::json::json_stringifier::FastJsonStringifier;
use crate::src::logging::counters::TimedHistogram;
use crate::src::logging::counters_scopes::{
    OptionalTimedHistogramScope, OptionalTimedHistogramScopeMode, TimedHistogramScope,
};
use crate::src::maglev::maglev_graph_builder::{MaglevGraphBuilder, MaglevSubGraphBuilder};
use crate::src::maglev::maglev_graph_labeller::MaglevGraphLabellerScope;
use crate::src::maglev::maglev_graph_optimizer::MaglevGraphOptimizer;
use crate::src::maglev::maglev_graph_processor::ProcessResult;
use crate::src::maglev::maglev_interpreter_frame_state::LoopEffects;
use crate::src::maglev::maglev_ir::{BasicBlockRef, Float64Constant, ValueNode};
use crate::src::maglev::maglev_known_node_aspects::{KnownNodeAspects, LoopInvariantPropertyFilter};
use crate::src::maglev::maglev_loop_peeler::MaglevLoopPeelerLoopInfo;
use crate::src::maglev::maglev_map_inference::MapInference;
use crate::src::maglev::maglev_phase::MaglevPhase;
use crate::src::maglev::maglev_reducer::{PendingSplice, SubgraphBaseLabel};
use crate::src::objects::bytecode_array::BytecodeArray;
use crate::src::objects::code_kind::CodeKind;
use crate::src::objects::compressed_slots::CompressedObjectSlot;
use crate::src::objects::elements_kind::ElementsKind;
use crate::src::objects::feedback_vector::{FeedbackNexus, FeedbackVector};
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::instruction_stream::WriteBarrierPromise;
use crate::src::objects::objects::{Object, SharedObjectConditionalSafePublishGuard};
use crate::src::objects::string::{SeqOneByteString, SeqTwoByteString};
use crate::src::objects::tagged::{Tagged, TaggedHeapObject};
use crate::src::parsing::parse_info::UnoptimizedCompileFlags;
use crate::src::parsing::parser::Parser;
use crate::src::parsing::parser_base::ParserBaseBlockState;
use crate::src::parsing::pending_compilation_error_handler::PendingCompilationErrorHandler;
use crate::src::parsing::preparser::PreParser;
use crate::src::parsing::scanner::Scanner;
use crate::src::profiler::heap_snapshot_generator::HeapEntryType;
use crate::src::regexp::regexp_bytecodes;
use crate::src::roots::roots::RootIndex;
use crate::src::runtime::runtime::FunctionId;
use crate::src::sandbox::compactible_external_entity_table::CompactionResult;
use crate::src::sandbox::external_pointer_table::ExternalPointerTableEntry;
use crate::src::sandbox::segmented_table::SegmentedTableSegment;
use crate::src::utils::allocation::VirtualMemory;
use crate::src::utils::bit_vector::BitVector;
use crate::src::utils::ostreams::{OFStream, StdoutStream};
use crate::src::utils::utils::FeedbackSlot;
use crate::src::wasm::baseline::liftoff_assembler::LiftoffAssembler;
use crate::src::wasm::baseline::liftoff_compiler::TraceFunctionExit;
use crate::src::wasm::compilation_environment::CompilationEnv;
use crate::src::wasm::function_compiler::WasmCompilationUnit;
use crate::src::wasm::fuzzing::random_module_generation::GeneratorRecursionScope;
use crate::src::wasm::module_compiler::CompileLazyTimingScope;
use crate::src::wasm::value_type::{IndependentHeapType, IndependentValueType, ValueKind, ValueType};
use crate::src::wasm::wasm_code_manager::NativeModule;
use crate::src::wasm::wasm_module::{AddressType, ModuleWireBytes};
use crate::src::wasm::wasm_wrapper_cache::WasmWrapperHandle;
use crate::src::zone::accounting_allocator::AccountingAllocator;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::{ZoneAbslFlatHashMapInstructionSelectorSum, ZoneMapLess, ZoneSet, ZoneVector};
use crate::src::zone::zone_list::ZoneList;
use rt::{Place as _, Ptr, Text as _};

// [optional.relops] Relational operators

#[inline]
pub unsafe fn eq_bool(__x: Ptr<optional_2<bool>>, __y: Ptr<optional_2<bool>>) -> bool {
    if __x.to_bool() != __y.to_bool() {
        return false;
    }
    if !__x.to_bool() {
        return true;
    }
    *(*__x).deref() == *(*__y).deref()
}

#[inline]
pub unsafe fn eq_atomic_memory_order(__x: Ptr<optional_2<u8>>, __y: Ptr<optional_2<u8>>) -> bool {
    if __x.to_bool() != __y.to_bool() {
        return false;
    }
    if !__x.to_bool() {
        return true;
    }
    *(*__x).deref() == *(*__y).deref()
}

#[inline]
pub unsafe fn eq_root_index(__x: Ptr<optional_2<RootIndex>>, __y: Ptr<optional_2<RootIndex>>) -> bool {
    if __x.to_bool() != __y.to_bool() {
        return false;
    }
    if !__x.to_bool() {
        return true;
    }
    *(*__x).deref() == *(*__y).deref()
}

#[inline]
pub unsafe fn eq_type(__x: Ptr<optional_3<Type>>, __y: Ptr<optional_3<Type>>) -> bool {
    if __x.to_bool() != __y.to_bool() {
        return false;
    }
    if !__x.to_bool() {
        return true;
    }
    (*(*__x).deref()).eq(*(*__y).deref())
}

#[inline]
pub unsafe fn ne_bool(__x: Ptr<optional_2<bool>>, __y: Ptr<optional_2<bool>>) -> bool {
    if __x.to_bool() != __y.to_bool() {
        return true;
    }
    if !__x.to_bool() {
        return false;
    }
    *(*__x).deref() != *(*__y).deref()
}

#[inline]
pub unsafe fn ne_u32(__x: Ptr<optional_2<u32>>, __y: Ptr<optional_2<u32>>) -> bool {
    if __x.to_bool() != __y.to_bool() {
        return true;
    }
    if !__x.to_bool() {
        return false;
    }
    *(*__x).deref() != *(*__y).deref()
}

// [optional.comp.with.t] Comparison with T

#[inline]
pub unsafe fn eq_value_i32(__x: Ptr<optional_2<i32>>, __v: Ptr<i32>) -> bool {
    if __x.has_value() {
        return *(*__x).deref() == *__v;
    }
    false
}

#[inline]
pub unsafe fn eq_value_unit(__x: Ptr<optional_3<Unit>>, __v: Ptr<Unit>) -> bool {
    if __x.base.has_value() {
        return (*__x).deref().to_unit_value() == __v.to_unit_value();
    }
    false
}

#[inline]
pub unsafe fn eq_value_unit_value(__x: Ptr<optional_3<Unit>>, __v: Ptr<UnitValue>) -> bool {
    if __x.base.has_value() {
        return (*__x).deref().to_unit_value() == *__v;
    }
    false
}

#[inline]
pub unsafe fn eq_value_isolate_priority(__x: Ptr<optional_2<IsolatePriority>>, __v: Ptr<IsolatePriority>) -> bool {
    if __x.has_value() {
        return *(*__x).deref() == *__v;
    }
    false
}

#[inline]
pub unsafe fn eq_value_code_kind(__x: Ptr<optional_2<CodeKind>>, __v: Ptr<CodeKind>) -> bool {
    if __x.has_value() {
        return *(*__x).deref() == *__v;
    }
    false
}

#[inline]
pub unsafe fn eq_value_garbage_collector(__x: Ptr<optional_2<GarbageCollector>>, __v: Ptr<GarbageCollector>) -> bool {
    if __x.has_value() {
        return *(*__x).deref() == *__v;
    }
    false
}

#[inline]
pub unsafe fn eq_value_root_index(__x: Ptr<optional_2<RootIndex>>, __v: Ptr<RootIndex>) -> bool {
    if __x.has_value() {
        return *(*__x).deref() == *__v;
    }
    false
}

#[inline]
pub unsafe fn eq_i32(__v: Ptr<i32>, __x: Ptr<optional_2<i32>>) -> bool {
    if __x.has_value() {
        return *__v == *(*__x).deref();
    }
    false
}

#[inline]
pub unsafe fn ne_value_bool(__x: Ptr<optional_2<bool>>, __v: Ptr<bool>) -> bool {
    if __x.has_value() {
        return *(*__x).deref() != *__v;
    }
    true
}

#[inline]
pub unsafe fn ne_value_code_kind(__x: Ptr<optional_2<CodeKind>>, __v: Ptr<CodeKind>) -> bool {
    if __x.has_value() {
        return *(*__x).deref() != *__v;
    }
    true
}

#[inline]
pub unsafe fn ne_value_embedder_stack_state_origin(
    __x: Ptr<optional_2<EmbedderStackStateOrigin>>,
    __v: Ptr<EmbedderStackStateOrigin>,
) -> bool {
    if __x.has_value() {
        return *(*__x).deref() != *__v;
    }
    true
}

#[inline]
pub unsafe fn ne_i32(__v: Ptr<i32>, __x: Ptr<optional_2<i32>>) -> bool {
    if __x.has_value() {
        return *__v != *(*__x).deref();
    }
    true
}

#[inline]
pub unsafe fn lt_isize(__x: Ptr<optional_2<isize>>, __v: Ptr<i32>) -> bool {
    if __x.has_value() {
        return *(*__x).deref() < *__v as isize;
    }
    true
}

#[inline]
pub unsafe fn lt_usize(__x: Ptr<optional_2<usize>>, __v: Ptr<usize>) -> bool {
    if __x.has_value() {
        return *(*__x).deref() < *__v;
    }
    true
}

#[inline]
pub unsafe fn le(__x: Ptr<optional_2<isize>>, __v: Ptr<i32>) -> bool {
    if __x.has_value() {
        return *(*__x).deref() <= *__v as isize;
    }
    true
}

#[inline]
pub unsafe fn ge_isize(__x: Ptr<optional_2<isize>>, __v: Ptr<i32>) -> bool {
    if __x.has_value() {
        return *(*__x).deref() >= *__v as isize;
    }
    false
}

#[inline]
pub unsafe fn ge_code_kind(__x: Ptr<optional_2<CodeKind>>, __v: Ptr<CodeKind>) -> bool {
    if __x.has_value() {
        return *(*__x).deref() as u8 >= *__v as u8;
    }
    false
}

impl __optional_destruct_base<StackStartScope> {
    #[inline]
    pub unsafe fn destroy(&self) {
        if self.__engaged {
            self.__val.destroy();
        }
    }

    #[inline]
    pub unsafe fn reset_stack_start_scope(&self) {
        if self.__engaged {
            self.__val.destroy();
            self.m().__engaged = false;
        }
    }
}

impl __optional_destruct_base<SweptPageState> {
    #[inline]
    pub unsafe fn destroy(&self) {
        if self.__engaged {
            self.__val.destroy();
        }
    }

    #[inline]
    pub unsafe fn construct_with_in_place_t(&self, p1: in_place_t, __args: Ptr<SweptPageState>) {
        self.__val.construct_move(__args);
        self.m().__engaged = true;
    }
}

impl __optional_destruct_base<CheckedAllocationSampler> {
    #[inline]
    pub unsafe fn destroy(&self) {
        if self.__engaged {
            self.__val.destroy();
        }
    }

    #[inline]
    pub unsafe fn with_in_place_t_heap_base(
        p1: in_place_t,
        __args: Ptr<HeapBase>,
        __args_2: Ptr<AllocationSampler>,
    ) -> Self {
        Self { __val: CheckedAllocationSampler::new(__args, __args_2), __engaged: true }
    }
}

impl
    __optional_destruct_base<InternalScope<{ TraceCategory::Enabled as u32 }, { ScopeContext::MutatorThread as u32 }>>
{
    #[inline]
    pub unsafe fn destroy(&self) {
        if self.__engaged {
            self.__val.destroy();
        }
    }

    #[inline]
    pub unsafe fn reset_internal_scope(&self) {
        if self.__engaged {
            self.__val.destroy();
            self.m().__engaged = false;
        }
    }
}

impl __optional_destruct_base<UnicodeString> {
    #[inline]
    pub unsafe fn destroy(&self) {
        if self.__engaged {
            dispose_12(self.__val.p().raw());
        }
    }

    #[inline]
    pub unsafe fn construct_with_in_place_t(&self, p1: in_place_t, __args: Ptr<UnicodeString>) {
        construct_move_unicode_string(self.__val.p().raw(), __args.raw());
        self.m().__engaged = true;
    }
}

impl __optional_destruct_base<function_7<*mut TaggedHeapObject, *mut CompressedObjectSlot, *mut TaggedHeapObject>> {
    #[inline]
    pub unsafe fn destroy(&self) {
        if self.__engaged {
            self.__val.destroy();
        }
    }

    #[inline]
    pub unsafe fn construct_with_in_place_t(&self, p1: in_place_t, __args: Ptr<ClearFlushedJsFunctionsClosure>) {
        self.__val.construct(*__args);
        self.m().__engaged = true;
    }
}

impl __optional_destruct_base<pair<JitPageReference, JitPageReference>> {
    #[inline]
    pub unsafe fn destroy(&self) {
        if self.__engaged {
            self.__val.destroy();
        }
    }

    #[inline]
    pub unsafe fn with_in_place_t_jit_page_reference(
        p1: in_place_t,
        __args: Ptr<pair<JitPageReference, JitPageReference>>,
    ) -> Self {
        Self { __val: pair::new_move_pair_move_2(__args), __engaged: true }
    }
}

impl __optional_destruct_base<shared_ptr<WasmWrapperHandle>> {
    #[inline]
    pub unsafe fn destroy(&self) {
        if self.__engaged {
            self.__val.destroy();
        }
    }
}

impl __optional_destruct_base<weak_ptr<NativeModule>> {
    #[inline]
    pub unsafe fn destroy(&self) {
        if self.__engaged {
            self.__val.destroy();
        }
    }

    #[inline]
    pub unsafe fn with_in_place_t_native_module(p1: in_place_t, __args: shared_ptr<NativeModule>) -> Self {
        Self { __val: weak_ptr::from_shared_ptr(__args), __engaged: true }
    }
}

impl __optional_destruct_base<OwnedRelativeTo> {
    #[inline]
    pub unsafe fn destroy(&self) {
        if self.__engaged {
            self.__val.destroy();
        }
    }
}

impl __optional_destruct_base<MicrotasksScope> {
    #[inline]
    pub unsafe fn destroy(&self) {
        if self.__engaged {
            self.__val.destroy();
        }
    }

    #[inline]
    pub unsafe fn reset_microtasks_scope(&self) {
        if self.__engaged {
            self.__val.destroy();
            self.m().__engaged = false;
        }
    }
}

impl __optional_destruct_base<SmallVector<Ptr<ValueNode>, 8>> {
    #[inline]
    pub unsafe fn destroy(&self) {
        if self.__engaged {
            self.__val.destroy();
        }
    }

    #[inline]
    pub unsafe fn construct_with_in_place_t(&self, p1: in_place_t, __args: Ptr<SmallVector<Ptr<ValueNode>, 8>>) {
        self.__val.construct_move_small_vector_move::<{ INLINE_SIZE_8 }>(__args);
        self.m().__engaged = true;
    }
}

impl __optional_destruct_base<SideEffectCheckScope> {
    #[inline]
    pub unsafe fn destroy(&self) {
        if self.__engaged {
            self.__val.destroy();
        }
    }

    #[inline]
    pub unsafe fn reset_side_effect_check_scope(&self) {
        if self.__engaged {
            self.__val.destroy();
            self.m().__engaged = false;
        }
    }
}

impl __optional_destruct_base<SweepingOnMutatorThreadForGlobalHandlesScope> {
    #[inline]
    pub unsafe fn destroy(&self) {
        if self.__engaged {
            self.__val.destroy();
        }
    }

    #[inline]
    pub unsafe fn reset_sweeping_on_mutator_thread_for_global_handles_scope(&self) {
        if self.__engaged {
            self.__val.destroy();
            self.m().__engaged = false;
        }
    }
}

impl __optional_destruct_base<WeakProcessingForGlobalHandlesScope> {
    #[inline]
    pub unsafe fn destroy(&self) {
        if self.__engaged {
            self.__val.destroy();
        }
    }

    #[inline]
    pub unsafe fn reset_weak_processing_for_global_handles_scope(&self) {
        if self.__engaged {
            self.__val.destroy();
            self.m().__engaged = false;
        }
    }
}

impl __optional_destruct_base<AllocationCounter> {
    #[inline]
    pub unsafe fn destroy(&self) {
        if self.__engaged {
            self.__val.destroy();
        }
    }

    #[inline]
    pub unsafe fn reset_allocation_counter(&self) {
        if self.__engaged {
            self.__val.destroy();
            self.m().__engaged = false;
        }
    }
}

impl __optional_destruct_base<AllowReindexScope> {
    #[inline]
    pub unsafe fn destroy(&self) {
        if self.__engaged {
            self.__val.destroy();
        }
    }

    #[inline]
    pub unsafe fn reset_allow_reindex_scope(&self) {
        if self.__engaged {
            self.__val.destroy();
            self.m().__engaged = false;
        }
    }
}

impl __optional_destruct_base<HeritageParsingScope> {
    #[inline]
    pub unsafe fn destroy(&self) {
        if self.__engaged {
            self.__val.destroy();
        }
    }

    #[inline]
    pub unsafe fn reset_heritage_parsing_scope(&self) {
        if self.__engaged {
            self.__val.destroy();
            self.m().__engaged = false;
        }
    }
}

impl __optional_destruct_base<CompactionSpace> {
    #[inline]
    pub unsafe fn destroy(&self) {
        if self.__engaged {
            self.__val.destroy();
        }
    }

    #[inline]
    pub unsafe fn reset_compaction_space(&self) {
        if self.__engaged {
            self.__val.destroy();
            self.m().__engaged = false;
        }
    }
}

impl __optional_destruct_base<DisableTemporaryObjectTracking> {
    #[inline]
    pub unsafe fn destroy(&self) {
        if self.__engaged {
            self.__val.destroy();
        }
    }

    #[inline]
    pub unsafe fn reset_disable_temporary_object_tracking(&self) {
        if self.__engaged {
            self.__val.destroy();
            self.m().__engaged = false;
        }
    }
}

impl __optional_destruct_base<DisallowJavascriptExecution> {
    #[inline]
    pub unsafe fn destroy(&self) {
        if self.__engaged {
            self.__val.destroy();
        }
    }

    #[inline]
    pub unsafe fn reset_disallow_javascript_execution(&self) {
        if self.__engaged {
            self.__val.destroy();
            self.m().__engaged = false;
        }
    }
}

impl __optional_destruct_base<DisallowSideEffectsInInterruptHandler> {
    #[inline]
    pub unsafe fn destroy(&self) {
        if self.__engaged {
            self.__val.destroy();
        }
    }

    #[inline]
    pub unsafe fn reset_disallow_side_effects_in_interrupt_handler(&self) {
        if self.__engaged {
            self.__val.destroy();
            self.m().__engaged = false;
        }
    }
}

impl __optional_destruct_base<EmbedderStackStateScope> {
    #[inline]
    pub unsafe fn destroy(&self) {
        if self.__engaged {
            self.__val.destroy();
        }
    }

    #[inline]
    pub unsafe fn reset_embedder_stack_state_scope(&self) {
        if self.__engaged {
            self.__val.destroy();
            self.m().__engaged = false;
        }
    }
}

impl __optional_destruct_base<FastJsonStringifier<u16>> {
    #[inline]
    pub unsafe fn destroy(&self) {
        if self.__engaged {
            self.__val.destroy();
        }
    }

    #[inline]
    pub unsafe fn reset_u16(&self) {
        if self.__engaged {
            self.__val.destroy();
            self.m().__engaged = false;
        }
    }
}

impl __optional_destruct_base<GlobalSafepointScope> {
    #[inline]
    pub unsafe fn destroy(&self) {
        if self.__engaged {
            self.__val.destroy();
        }
    }

    #[inline]
    pub unsafe fn reset_global_safepoint_scope(&self) {
        if self.__engaged {
            self.__val.destroy();
            self.m().__engaged = false;
        }
    }
}

impl __optional_destruct_base<IgnoreLocalGCRequests> {
    #[inline]
    pub unsafe fn destroy(&self) {
        if self.__engaged {
            self.__val.destroy();
        }
    }

    #[inline]
    pub unsafe fn reset_ignore_local_gc_requests(&self) {
        if self.__engaged {
            self.__val.destroy();
            self.m().__engaged = false;
        }
    }
}

impl __optional_destruct_base<ExceptionScope> {
    #[inline]
    pub unsafe fn destroy(&self) {
        if self.__engaged {
            self.__val.destroy();
        }
    }

    #[inline]
    pub unsafe fn reset_exception_scope(&self) {
        if self.__engaged {
            self.__val.destroy();
            self.m().__engaged = false;
        }
    }
}

impl __optional_destruct_base<IsolateSafepointScope> {
    #[inline]
    pub unsafe fn destroy(&self) {
        if self.__engaged {
            self.__val.destroy();
        }
    }

    #[inline]
    pub unsafe fn construct_with_in_place_t(&self, p1: in_place_t, __args: Ptr<IsolateSafepointScope>) {
        self.__val.construct_move(__args);
        self.m().__engaged = true;
    }

    #[inline]
    pub unsafe fn reset_isolate_safepoint_scope(&self) {
        if self.__engaged {
            self.__val.destroy();
            self.m().__engaged = false;
        }
    }
}

impl __optional_destruct_base<LinearAreaOriginalData> {
    #[inline]
    pub unsafe fn destroy(&self) {
        if self.__engaged {
            self.__val.destroy();
        }
    }

    #[inline]
    pub unsafe fn reset_linear_area_original_data(&self) {
        if self.__engaged {
            self.__val.destroy();
            self.m().__engaged = false;
        }
    }
}

impl __optional_destruct_base<MainAllocator> {
    #[inline]
    pub unsafe fn destroy(&self) {
        if self.__engaged {
            self.__val.destroy();
        }
    }

    #[inline]
    pub unsafe fn reset_main_allocator(&self) {
        if self.__engaged {
            self.__val.destroy();
            self.m().__engaged = false;
        }
    }
}

impl __optional_destruct_base<MarkingWorklistsLocal> {
    #[inline]
    pub unsafe fn destroy(&self) {
        if self.__engaged {
            self.__val.destroy();
        }
    }

    #[inline]
    pub unsafe fn reset_marking_worklists_local(&self) {
        if self.__engaged {
            self.__val.destroy();
            self.m().__engaged = false;
        }
    }
}

impl __optional_destruct_base<MemoryChunkAllocationResult> {
    #[inline]
    pub unsafe fn destroy(&self) {
        if self.__engaged {
            self.__val.destroy();
        }
    }

    #[inline]
    pub unsafe fn construct_with_in_place_t(&self, p1: in_place_t, __args: Ptr<MemoryChunkAllocationResult>) {
        self.__val.construct_move(__args);
        self.m().__engaged = true;
    }

    #[inline]
    pub unsafe fn reset_memory_chunk_allocation_result(&self) {
        if self.__engaged {
            self.__val.destroy();
            self.m().__engaged = false;
        }
    }
}

impl __optional_destruct_base<PooledVirtualMemory> {
    #[inline]
    pub unsafe fn destroy(&self) {
        if self.__engaged {
            self.__val.destroy();
        }
    }

    #[inline]
    pub unsafe fn construct_with_in_place_t(&self, p1: in_place_t, __args: Ptr<PooledVirtualMemory>) {
        self.__val.construct_move(__args);
        self.m().__engaged = true;
    }
}

impl __optional_destruct_base<OFStream> {
    #[inline]
    pub unsafe fn destroy(&self) {
        if self.__engaged {
            self.__val.destroy();
        }
    }

    #[inline]
    pub unsafe fn reset_of_stream(&self) {
        if self.__engaged {
            self.__val.destroy();
            self.m().__engaged = false;
        }
    }
}

impl __optional_destruct_base<OptionalTimedHistogramScope> {
    #[inline]
    pub unsafe fn destroy(&self) {
        if self.__engaged {
            self.__val.destroy();
        }
    }

    #[inline]
    pub unsafe fn reset_optional_timed_histogram_scope(&self) {
        if self.__engaged {
            self.__val.destroy();
            self.m().__engaged = false;
        }
    }
}

impl __optional_destruct_base<ParkedMutexGuard> {
    #[inline]
    pub unsafe fn destroy(&self) {
        if self.__engaged {
            self.__val.destroy();
        }
    }

    #[inline]
    pub unsafe fn reset_parked_mutex_guard(&self) {
        if self.__engaged {
            self.__val.destroy();
            self.m().__engaged = false;
        }
    }
}

impl __optional_destruct_base<PendingCompilationErrorHandler> {
    #[inline]
    pub unsafe fn destroy(&self) {
        if self.__engaged {
            self.__val.destroy();
        }
    }

    #[inline]
    pub unsafe fn reset_pending_compilation_error_handler(&self) {
        if self.__engaged {
            self.__val.destroy();
            self.m().__engaged = false;
        }
    }
}

impl __optional_destruct_base<PooledPage> {
    #[inline]
    pub unsafe fn destroy(&self) {
        if self.__engaged {
            self.__val.destroy();
        }
    }

    #[inline]
    pub unsafe fn construct_with_in_place_t(&self, p1: in_place_t, __args: Ptr<PooledPage>) {
        self.__val.construct_move(__args);
        self.m().__engaged = true;
    }
}

impl __optional_destruct_base<PreParser> {
    #[inline]
    pub unsafe fn destroy(&self) {
        if self.__engaged {
            self.__val.destroy();
        }
    }

    #[inline]
    pub unsafe fn reset_pre_parser(&self) {
        if self.__engaged {
            self.__val.destroy();
            self.m().__engaged = false;
        }
    }
}

impl __optional_destruct_base<RwxMemoryWriteScope> {
    #[inline]
    pub unsafe fn destroy(&self) {
        if self.__engaged {
            self.__val.destroy();
        }
    }

    #[inline]
    pub unsafe fn with_in_place_t_i8(p1: in_place_t, __args: Ptr<[i8; 22]>) -> Self {
        Self { __val: RwxMemoryWriteScope::new(__args.cast()), __engaged: true }
    }

    #[inline]
    pub unsafe fn reset_rwx_memory_write_scope(&self) {
        if self.__engaged {
            self.__val.destroy();
            self.m().__engaged = false;
        }
    }
}

impl __optional_destruct_base<SafepointScope> {
    #[inline]
    pub unsafe fn destroy(&self) {
        if self.__engaged {
            self.__val.destroy();
        }
    }

    #[inline]
    pub unsafe fn reset_safepoint_scope(&self) {
        if self.__engaged {
            self.__val.destroy();
            self.m().__engaged = false;
        }
    }
}

impl __optional_destruct_base<SetCurrentIsolateScope> {
    #[inline]
    pub unsafe fn destroy(&self) {
        if self.__engaged {
            self.__val.destroy();
        }
    }

    #[inline]
    pub unsafe fn reset_set_current_isolate_scope(&self) {
        if self.__engaged {
            self.__val.destroy();
            self.m().__engaged = false;
        }
    }
}

impl __optional_destruct_base<SharedObjectConditionalSafePublishGuard> {
    #[inline]
    pub unsafe fn destroy(&self) {
        if self.__engaged {
            self.__val.destroy();
        }
    }

    #[inline]
    pub unsafe fn reset_shared_object_conditional_safe_publish_guard(&self) {
        if self.__engaged {
            self.__val.destroy();
            self.m().__engaged = false;
        }
    }
}

impl __optional_destruct_base<StdoutStream> {
    #[inline]
    pub unsafe fn destroy(&self) {
        if self.__engaged {
            self.__val.destroy();
        }
    }

    #[inline]
    pub unsafe fn reset_stdout_stream(&self) {
        if self.__engaged {
            self.__val.destroy();
            self.m().__engaged = false;
        }
    }
}

impl __optional_destruct_base<SuppressDebug> {
    #[inline]
    pub unsafe fn destroy(&self) {
        if self.__engaged {
            self.__val.destroy();
        }
    }

    #[inline]
    pub unsafe fn reset_suppress_debug(&self) {
        if self.__engaged {
            self.__val.destroy();
            self.m().__engaged = false;
        }
    }
}

impl __optional_destruct_base<JitPageReference> {
    #[inline]
    pub unsafe fn destroy(&self) {
        if self.__engaged {
            self.__val.destroy();
        }
    }
}

impl __optional_destruct_base<TimedHistogramScope> {
    #[inline]
    pub unsafe fn destroy(&self) {
        if self.__engaged {
            self.__val.destroy();
        }
    }

    #[inline]
    pub unsafe fn reset_timed_histogram_scope(&self) {
        if self.__engaged {
            self.__val.destroy();
            self.m().__engaged = false;
        }
    }
}

impl __optional_destruct_base<UnparkedScope> {
    #[inline]
    pub unsafe fn destroy(&self) {
        if self.__engaged {
            self.__val.destroy();
        }
    }

    #[inline]
    pub unsafe fn reset_unparked_scope(&self) {
        if self.__engaged {
            self.__val.destroy();
            self.m().__engaged = false;
        }
    }
}

impl __optional_destruct_base<VirtualMemory> {
    #[inline]
    pub unsafe fn destroy(&self) {
        if self.__engaged {
            self.__val.destroy();
        }
    }

    #[inline]
    pub unsafe fn construct_with_in_place_t(&self, p1: in_place_t, __args: Ptr<VirtualMemory>) {
        self.__val.construct_move(__args);
        self.m().__engaged = true;
    }
}

impl __optional_destruct_base<Zone> {
    #[inline]
    pub unsafe fn destroy(&self) {
        if self.__engaged {
            self.__val.destroy();
        }
    }

    #[inline]
    pub unsafe fn reset_zone(&self) {
        if self.__engaged {
            self.__val.destroy();
            self.m().__engaged = false;
        }
    }
}

impl __optional_destruct_base<ZoneAbslFlatHashMapInstructionSelectorSum> {
    #[inline]
    pub unsafe fn destroy(&self) {
        if self.__engaged {
            self.__val.destroy_3();
        }
    }

    #[inline]
    pub unsafe fn reset_op_index(&self) {
        if self.__engaged {
            self.__val.destroy_3();
            self.m().__engaged = false;
        }
    }
}

impl __optional_destruct_base<ZoneMapLess<i32, i32>> {
    #[inline]
    pub unsafe fn destroy(&self) {
        if self.__engaged {
            self.__val.destroy();
        }
    }

    #[inline]
    pub unsafe fn reset_i32(&self) {
        if self.__engaged {
            self.__val.destroy();
            self.m().__engaged = false;
        }
    }
}

impl __optional_destruct_base<BytecodeOffsetIterator> {
    #[inline]
    pub unsafe fn destroy(&self) {
        if self.__engaged {
            self.__val.destroy();
        }
    }

    #[inline]
    pub unsafe fn reset_bytecode_offset_iterator(&self) {
        if self.__engaged {
            self.__val.destroy();
            self.m().__engaged = false;
        }
    }
}

impl __optional_destruct_base<TFDataAndPipeline> {
    #[inline]
    pub unsafe fn destroy(&self) {
        if self.__engaged {
            self.__val.destroy();
        }
    }

    #[inline]
    pub unsafe fn reset_tf_data_and_pipeline(&self) {
        if self.__engaged {
            self.__val.destroy();
            self.m().__engaged = false;
        }
    }
}

impl __optional_destruct_base<PipelineState> {
    #[inline]
    pub unsafe fn destroy(&self) {
        if self.__engaged {
            self.__val.destroy();
        }
    }

    #[inline]
    pub unsafe fn reset_pipeline_state(&self) {
        if self.__engaged {
            self.__val.destroy();
            self.m().__engaged = false;
        }
    }
}

impl __optional_destruct_base<MemoryAnalyzer> {
    #[inline]
    pub unsafe fn destroy(&self) {
        if self.__engaged {
            self.__val.destroy();
        }
    }

    #[inline]
    pub unsafe fn reset_memory_analyzer(&self) {
        if self.__engaged {
            self.__val.destroy();
            self.m().__engaged = false;
        }
    }
}

impl __optional_destruct_base<PipelineData> {
    #[inline]
    pub unsafe fn destroy(&self) {
        if self.__engaged {
            self.__val.destroy();
        }
    }

    #[inline]
    pub unsafe fn reset_pipeline_data(&self) {
        if self.__engaged {
            self.__val.destroy();
            self.m().__engaged = false;
        }
    }
}

impl __optional_destruct_base<CodegenComponent> {
    #[inline]
    pub unsafe fn destroy(&self) {
        if self.__engaged {
            self.__val.destroy();
        }
    }

    #[inline]
    pub unsafe fn reset_codegen_component(&self) {
        if self.__engaged {
            self.__val.destroy();
            self.m().__engaged = false;
        }
    }
}

impl __optional_destruct_base<GraphComponent> {
    #[inline]
    pub unsafe fn destroy(&self) {
        if self.__engaged {
            self.__val.destroy();
        }
    }

    #[inline]
    pub unsafe fn reset_graph_component(&self) {
        if self.__engaged {
            self.__val.destroy();
            self.m().__engaged = false;
        }
    }
}

impl __optional_destruct_base<InstructionComponent> {
    #[inline]
    pub unsafe fn destroy(&self) {
        if self.__engaged {
            self.__val.destroy();
        }
    }

    #[inline]
    pub unsafe fn reset_instruction_component(&self) {
        if self.__engaged {
            self.__val.destroy();
            self.m().__engaged = false;
        }
    }
}

impl __optional_destruct_base<RegisterComponent> {
    #[inline]
    pub unsafe fn destroy(&self) {
        if self.__engaged {
            self.__val.destroy();
        }
    }

    #[inline]
    pub unsafe fn reset_register_component(&self) {
        if self.__engaged {
            self.__val.destroy();
            self.m().__engaged = false;
        }
    }
}

impl __optional_destruct_base<BytecodeGeneratorContextScope> {
    #[inline]
    pub unsafe fn destroy(&self) {
        if self.__engaged {
            self.__val.destroy();
        }
    }

    #[inline]
    pub unsafe fn reset_context_scope(&self) {
        if self.__engaged {
            self.__val.destroy();
            self.m().__engaged = false;
        }
    }
}

impl __optional_destruct_base<BytecodeGeneratorCurrentScope> {
    #[inline]
    pub unsafe fn destroy(&self) {
        if self.__engaged {
            self.__val.destroy();
        }
    }

    #[inline]
    pub unsafe fn reset_current_scope(&self) {
        if self.__engaged {
            self.__val.destroy();
            self.m().__engaged = false;
        }
    }
}

impl __optional_destruct_base<HoleCheckElisionScope> {
    #[inline]
    pub unsafe fn destroy(&self) {
        if self.__engaged {
            self.__val.destroy();
        }
    }

    #[inline]
    pub unsafe fn reset_hole_check_elision_scope(&self) {
        if self.__engaged {
            self.__val.destroy();
            self.m().__engaged = false;
        }
    }
}

impl __optional_destruct_base<MaglevGraphLabellerScope> {
    #[inline]
    pub unsafe fn destroy(&self) {
        if self.__engaged {
            self.__val.destroy();
        }
    }

    #[inline]
    pub unsafe fn reset_maglev_graph_labeller_scope(&self) {
        if self.__engaged {
            self.__val.destroy();
            self.m().__engaged = false;
        }
    }
}

impl __optional_destruct_base<MaglevLoopPeelerLoopInfo> {
    #[inline]
    pub unsafe fn destroy(&self) {
        if self.__engaged {
            self.__val.destroy();
        }
    }

    #[inline]
    pub unsafe fn construct_with_in_place_t(&self, p1: in_place_t, __args: Ptr<MaglevLoopPeelerLoopInfo>) {
        self.__val.construct_move(__args);
        self.m().__engaged = true;
    }
}

impl __optional_destruct_base<SubgraphBaseLabel<MaglevSubGraphBuilder, MaglevGraphBuilder>> {
    #[inline]
    pub unsafe fn destroy(&self) {
        if self.__engaged {
            self.__val.destroy();
        }
    }

    #[inline]
    pub unsafe fn reset_subgraph_base_label(&self) {
        if self.__engaged {
            self.__val.destroy();
            self.m().__engaged = false;
        }
    }
}

impl __optional_destruct_base<CompileLazyTimingScope> {
    #[inline]
    pub unsafe fn destroy(&self) {
        if self.__engaged {
            self.__val.destroy();
        }
    }

    #[inline]
    pub unsafe fn reset_compile_lazy_timing_scope(&self) {
        if self.__engaged {
            self.__val.destroy();
            self.m().__engaged = false;
        }
    }
}

impl __optional_destruct_base<TraceFunctionExit> {
    #[inline]
    pub unsafe fn destroy(&self) {
        if self.__engaged {
            self.__val.destroy();
        }
    }

    #[inline]
    pub unsafe fn reset_trace_function_exit(&self) {
        if self.__engaged {
            self.__val.destroy();
            self.m().__engaged = false;
        }
    }
}

impl __optional_destruct_base<CompilationEnv> {
    #[inline]
    pub unsafe fn destroy(&self) {
        if self.__engaged {
            self.__val.destroy();
        }
    }

    #[inline]
    pub unsafe fn reset_compilation_env(&self) {
        if self.__engaged {
            self.__val.destroy();
            self.m().__engaged = false;
        }
    }
}

impl __optional_destruct_base<GeneratorRecursionScope> {
    #[inline]
    pub unsafe fn destroy(&self) {
        if self.__engaged {
            self.__val.destroy();
        }
    }

    #[inline]
    pub unsafe fn reset_generator_recursion_scope(&self) {
        if self.__engaged {
            self.__val.destroy();
            self.m().__engaged = false;
        }
    }
}

impl __optional_destruct_base<String16> {
    #[inline]
    pub unsafe fn destroy(&self) {
        if self.__engaged {
            self.__val.destroy();
        }
    }

    #[inline]
    pub unsafe fn with_in_place_t_string16(p1: in_place_t, __args: Ptr<String16>) -> Self {
        Self { __val: String16::new_move(__args), __engaged: true }
    }
}

impl __optional_destruct_base<Binary> {
    #[inline]
    pub unsafe fn destroy(&self) {
        if self.__engaged {
            self.__val.destroy();
        }
    }
}

impl __optional_destruct_base<ElementAccessInfo> {
    #[inline]
    pub unsafe fn construct_with_in_place_t(&self, p1: in_place_t, __args: Ptr<ElementAccessInfo>) {
        self.__val.construct_move(__args);
        self.m().__engaged = true;
    }
}

impl OptionalDestructBaseTrue<bool> {
    #[inline]
    pub unsafe fn new_bool() -> Self { Self { __val: false, __engaged: false } }

    #[inline]
    pub unsafe fn with_in_place_t_bool_ptr(p1: in_place_t, __args: Ptr<bool>) -> Self {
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

impl OptionalDestructBaseTrue<SlotCallbackResult> {
    #[inline]
    pub unsafe fn new_slot_callback_result() -> Self { Self { __val: SlotCallbackResult::KEEP_SLOT, __engaged: false } }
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

impl OptionalDestructBaseTrue<Ptr<Operator>> {
    #[inline]
    pub unsafe fn with_in_place_t_store_pairk_compressed_pointerk_compressed_no_write_barrier_operator(
        p1: in_place_t,
        __args: Ptr<StorePairkCompressedPointerkCompressedNoWriteBarrierOperator>,
    ) -> Self {
        Self { __val: __args.base.base.base.p(), __engaged: true }
    }

    #[inline]
    pub unsafe fn with_in_place_t_store_pairk_compressed_pointerk_compressed_pointer_no_write_barrier_operator(
        p1: in_place_t,
        __args: Ptr<StorePairkCompressedPointerkCompressedPointerNoWriteBarrierOperator>,
    ) -> Self {
        Self { __val: __args.base.base.base.p(), __engaged: true }
    }

    #[inline]
    pub unsafe fn with_in_place_t_store_pairk_compressed_pointerk_tagged_no_write_barrier_operator(
        p1: in_place_t,
        __args: Ptr<StorePairkCompressedPointerkTaggedNoWriteBarrierOperator>,
    ) -> Self {
        Self { __val: __args.base.base.base.p(), __engaged: true }
    }

    #[inline]
    pub unsafe fn with_in_place_t_store_pairk_compressed_pointerk_tagged_pointer_no_write_barrier_operator(
        p1: in_place_t,
        __args: Ptr<StorePairkCompressedPointerkTaggedPointerNoWriteBarrierOperator>,
    ) -> Self {
        Self { __val: __args.base.base.base.p(), __engaged: true }
    }

    #[inline]
    pub unsafe fn with_in_place_t_store_pairk_compressed_pointerk_tagged_signed_no_write_barrier_operator(
        p1: in_place_t,
        __args: Ptr<StorePairkCompressedPointerkTaggedSignedNoWriteBarrierOperator>,
    ) -> Self {
        Self { __val: __args.base.base.base.p(), __engaged: true }
    }

    #[inline]
    pub unsafe fn with_in_place_t_store_pairk_compressed_pointerk_word32_no_write_barrier_operator(
        p1: in_place_t,
        __args: Ptr<StorePairkCompressedPointerkWord32NoWriteBarrierOperator>,
    ) -> Self {
        Self { __val: __args.base.base.base.p(), __engaged: true }
    }

    #[inline]
    pub unsafe fn with_in_place_t_store_pairk_compressedk_compressed_no_write_barrier_operator(
        p1: in_place_t,
        __args: Ptr<StorePairkCompressedkCompressedNoWriteBarrierOperator>,
    ) -> Self {
        Self { __val: __args.base.base.base.p(), __engaged: true }
    }

    #[inline]
    pub unsafe fn with_in_place_t_store_pairk_compressedk_compressed_pointer_no_write_barrier_operator(
        p1: in_place_t,
        __args: Ptr<StorePairkCompressedkCompressedPointerNoWriteBarrierOperator>,
    ) -> Self {
        Self { __val: __args.base.base.base.p(), __engaged: true }
    }

    #[inline]
    pub unsafe fn with_in_place_t_store_pairk_compressedk_tagged_no_write_barrier_operator(
        p1: in_place_t,
        __args: Ptr<StorePairkCompressedkTaggedNoWriteBarrierOperator>,
    ) -> Self {
        Self { __val: __args.base.base.base.p(), __engaged: true }
    }

    #[inline]
    pub unsafe fn with_in_place_t_store_pairk_compressedk_tagged_pointer_no_write_barrier_operator(
        p1: in_place_t,
        __args: Ptr<StorePairkCompressedkTaggedPointerNoWriteBarrierOperator>,
    ) -> Self {
        Self { __val: __args.base.base.base.p(), __engaged: true }
    }

    #[inline]
    pub unsafe fn with_in_place_t_store_pairk_compressedk_tagged_signed_no_write_barrier_operator(
        p1: in_place_t,
        __args: Ptr<StorePairkCompressedkTaggedSignedNoWriteBarrierOperator>,
    ) -> Self {
        Self { __val: __args.base.base.base.p(), __engaged: true }
    }

    #[inline]
    pub unsafe fn with_in_place_t_store_pairk_compressedk_word32_no_write_barrier_operator(
        p1: in_place_t,
        __args: Ptr<StorePairkCompressedkWord32NoWriteBarrierOperator>,
    ) -> Self {
        Self { __val: __args.base.base.base.p(), __engaged: true }
    }

    #[inline]
    pub unsafe fn with_in_place_t_store_pairk_tagged_pointerk_compressed_no_write_barrier_operator(
        p1: in_place_t,
        __args: Ptr<StorePairkTaggedPointerkCompressedNoWriteBarrierOperator>,
    ) -> Self {
        Self { __val: __args.base.base.base.p(), __engaged: true }
    }

    #[inline]
    pub unsafe fn with_in_place_t_store_pairk_tagged_pointerk_compressed_pointer_no_write_barrier_operator(
        p1: in_place_t,
        __args: Ptr<StorePairkTaggedPointerkCompressedPointerNoWriteBarrierOperator>,
    ) -> Self {
        Self { __val: __args.base.base.base.p(), __engaged: true }
    }

    #[inline]
    pub unsafe fn with_in_place_t_store_pairk_tagged_pointerk_tagged_no_write_barrier_operator(
        p1: in_place_t,
        __args: Ptr<StorePairkTaggedPointerkTaggedNoWriteBarrierOperator>,
    ) -> Self {
        Self { __val: __args.base.base.base.p(), __engaged: true }
    }

    #[inline]
    pub unsafe fn with_in_place_t_store_pairk_tagged_pointerk_tagged_pointer_no_write_barrier_operator(
        p1: in_place_t,
        __args: Ptr<StorePairkTaggedPointerkTaggedPointerNoWriteBarrierOperator>,
    ) -> Self {
        Self { __val: __args.base.base.base.p(), __engaged: true }
    }

    #[inline]
    pub unsafe fn with_in_place_t_store_pairk_tagged_pointerk_tagged_signed_no_write_barrier_operator(
        p1: in_place_t,
        __args: Ptr<StorePairkTaggedPointerkTaggedSignedNoWriteBarrierOperator>,
    ) -> Self {
        Self { __val: __args.base.base.base.p(), __engaged: true }
    }

    #[inline]
    pub unsafe fn with_in_place_t_store_pairk_tagged_pointerk_word32_no_write_barrier_operator(
        p1: in_place_t,
        __args: Ptr<StorePairkTaggedPointerkWord32NoWriteBarrierOperator>,
    ) -> Self {
        Self { __val: __args.base.base.base.p(), __engaged: true }
    }

    #[inline]
    pub unsafe fn with_in_place_t_store_pairk_tagged_signedk_compressed_no_write_barrier_operator(
        p1: in_place_t,
        __args: Ptr<StorePairkTaggedSignedkCompressedNoWriteBarrierOperator>,
    ) -> Self {
        Self { __val: __args.base.base.base.p(), __engaged: true }
    }

    #[inline]
    pub unsafe fn with_in_place_t_store_pairk_tagged_signedk_compressed_pointer_no_write_barrier_operator(
        p1: in_place_t,
        __args: Ptr<StorePairkTaggedSignedkCompressedPointerNoWriteBarrierOperator>,
    ) -> Self {
        Self { __val: __args.base.base.base.p(), __engaged: true }
    }

    #[inline]
    pub unsafe fn with_in_place_t_store_pairk_tagged_signedk_tagged_no_write_barrier_operator(
        p1: in_place_t,
        __args: Ptr<StorePairkTaggedSignedkTaggedNoWriteBarrierOperator>,
    ) -> Self {
        Self { __val: __args.base.base.base.p(), __engaged: true }
    }

    #[inline]
    pub unsafe fn with_in_place_t_store_pairk_tagged_signedk_tagged_pointer_no_write_barrier_operator(
        p1: in_place_t,
        __args: Ptr<StorePairkTaggedSignedkTaggedPointerNoWriteBarrierOperator>,
    ) -> Self {
        Self { __val: __args.base.base.base.p(), __engaged: true }
    }

    #[inline]
    pub unsafe fn with_in_place_t_store_pairk_tagged_signedk_tagged_signed_no_write_barrier_operator(
        p1: in_place_t,
        __args: Ptr<StorePairkTaggedSignedkTaggedSignedNoWriteBarrierOperator>,
    ) -> Self {
        Self { __val: __args.base.base.base.p(), __engaged: true }
    }

    #[inline]
    pub unsafe fn with_in_place_t_store_pairk_tagged_signedk_word32_no_write_barrier_operator(
        p1: in_place_t,
        __args: Ptr<StorePairkTaggedSignedkWord32NoWriteBarrierOperator>,
    ) -> Self {
        Self { __val: __args.base.base.base.p(), __engaged: true }
    }

    #[inline]
    pub unsafe fn with_in_place_t_store_pairk_taggedk_compressed_no_write_barrier_operator(
        p1: in_place_t,
        __args: Ptr<StorePairkTaggedkCompressedNoWriteBarrierOperator>,
    ) -> Self {
        Self { __val: __args.base.base.base.p(), __engaged: true }
    }

    #[inline]
    pub unsafe fn with_in_place_t_store_pairk_taggedk_compressed_pointer_no_write_barrier_operator(
        p1: in_place_t,
        __args: Ptr<StorePairkTaggedkCompressedPointerNoWriteBarrierOperator>,
    ) -> Self {
        Self { __val: __args.base.base.base.p(), __engaged: true }
    }

    #[inline]
    pub unsafe fn with_in_place_t_store_pairk_taggedk_tagged_no_write_barrier_operator(
        p1: in_place_t,
        __args: Ptr<StorePairkTaggedkTaggedNoWriteBarrierOperator>,
    ) -> Self {
        Self { __val: __args.base.base.base.p(), __engaged: true }
    }

    #[inline]
    pub unsafe fn with_in_place_t_store_pairk_taggedk_tagged_pointer_no_write_barrier_operator(
        p1: in_place_t,
        __args: Ptr<StorePairkTaggedkTaggedPointerNoWriteBarrierOperator>,
    ) -> Self {
        Self { __val: __args.base.base.base.p(), __engaged: true }
    }

    #[inline]
    pub unsafe fn with_in_place_t_store_pairk_taggedk_tagged_signed_no_write_barrier_operator(
        p1: in_place_t,
        __args: Ptr<StorePairkTaggedkTaggedSignedNoWriteBarrierOperator>,
    ) -> Self {
        Self { __val: __args.base.base.base.p(), __engaged: true }
    }

    #[inline]
    pub unsafe fn with_in_place_t_store_pairk_taggedk_word32_no_write_barrier_operator(
        p1: in_place_t,
        __args: Ptr<StorePairkTaggedkWord32NoWriteBarrierOperator>,
    ) -> Self {
        Self { __val: __args.base.base.base.p(), __engaged: true }
    }

    #[inline]
    pub unsafe fn with_in_place_t_store_pairk_word32k_compressed_no_write_barrier_operator(
        p1: in_place_t,
        __args: Ptr<StorePairkWord32kCompressedNoWriteBarrierOperator>,
    ) -> Self {
        Self { __val: __args.base.base.base.p(), __engaged: true }
    }

    #[inline]
    pub unsafe fn with_in_place_t_store_pairk_word32k_compressed_pointer_no_write_barrier_operator(
        p1: in_place_t,
        __args: Ptr<StorePairkWord32kCompressedPointerNoWriteBarrierOperator>,
    ) -> Self {
        Self { __val: __args.base.base.base.p(), __engaged: true }
    }

    #[inline]
    pub unsafe fn with_in_place_t_store_pairk_word32k_tagged_no_write_barrier_operator(
        p1: in_place_t,
        __args: Ptr<StorePairkWord32kTaggedNoWriteBarrierOperator>,
    ) -> Self {
        Self { __val: __args.base.base.base.p(), __engaged: true }
    }

    #[inline]
    pub unsafe fn with_in_place_t_store_pairk_word32k_tagged_pointer_no_write_barrier_operator(
        p1: in_place_t,
        __args: Ptr<StorePairkWord32kTaggedPointerNoWriteBarrierOperator>,
    ) -> Self {
        Self { __val: __args.base.base.base.p(), __engaged: true }
    }

    #[inline]
    pub unsafe fn with_in_place_t_store_pairk_word32k_tagged_signed_no_write_barrier_operator(
        p1: in_place_t,
        __args: Ptr<StorePairkWord32kTaggedSignedNoWriteBarrierOperator>,
    ) -> Self {
        Self { __val: __args.base.base.base.p(), __engaged: true }
    }

    #[inline]
    pub unsafe fn with_in_place_t_store_pairk_word32k_word32_no_write_barrier_operator(
        p1: in_place_t,
        __args: Ptr<StorePairkWord32kWord32NoWriteBarrierOperator>,
    ) -> Self {
        Self { __val: __args.base.base.base.p(), __engaged: true }
    }

    #[inline]
    pub unsafe fn with_in_place_t_store_pairk_word64k_word64_no_write_barrier_operator(
        p1: in_place_t,
        __args: Ptr<StorePairkWord64kWord64NoWriteBarrierOperator>,
    ) -> Self {
        Self { __val: __args.base.base.base.p(), __engaged: true }
    }
}

impl OptionalDestructBaseTrue<i32> {
    #[inline]
    pub unsafe fn with_in_place_t_u32(p1: in_place_t, __args: u32) -> Self {
        Self { __val: __args as i32, __engaged: true }
    }
}

impl OptionalDestructBaseTrue<optional_2<usize>> {
    #[inline]
    pub unsafe fn with_in_place_t_usize_ref(p1: in_place_t, __args: usize) -> Self {
        Self { __val: optional_2::from_value_2(__args), __engaged: true }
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

impl OptionalDestructBaseTrue<MaybeDirectHandle<Object>> {
    #[inline]
    pub unsafe fn with_in_place_t_seq_one_byte_string(p1: in_place_t, __args: DirectHandle<SeqOneByteString>) -> Self {
        Self { __val: MaybeDirectHandle::from_direct_handle_seq_one_byte_string(__args), __engaged: true }
    }

    #[inline]
    pub unsafe fn with_in_place_t_seq_two_byte_string(p1: in_place_t, __args: DirectHandle<SeqTwoByteString>) -> Self {
        Self { __val: MaybeDirectHandle::from_direct_handle_seq_two_byte_string(__args), __engaged: true }
    }
}

impl OptionalDestructBaseTrue<DisallowGarbageCollection> {
    #[inline]
    pub unsafe fn with_in_place_t_disallow_garbage_collection(p1: in_place_t) -> Self {
        Self { __val: DisallowGarbageCollection::new(), __engaged: true }
    }
}

impl OptionalDestructBaseTrue<Ptr<VariableProxy>> {
    #[inline]
    pub unsafe fn with_in_place_t_ptrrtcvoid(p1: in_place_t, __args: Ptr<Ptr<rt::c_void>>) -> Self {
        Self { __val: Ptr::null(), __engaged: true }
    }
}

impl OptionalDestructBaseTrue<types::Type> {
    #[inline]
    pub unsafe fn with_in_place_t_float64_type(p1: in_place_t, __args: Ptr<Float64Type>) -> Self {
        Self { __val: __args.base, __engaged: true }
    }
}

impl OptionalDestructBaseTrue<BasicBlockRef> {
    #[inline]
    pub unsafe fn construct_with_in_place_t(&self, p1: in_place_t, __args: Ptr<BasicBlockRef>) {
        self.__val.construct(__args);
        self.m().__engaged = true;
    }
}

impl OptionalDestructBaseTrue<Ptr<ValueNode>> {
    #[inline]
    pub unsafe fn with_in_place_t_float64_constant(p1: in_place_t, __args: Ptr<Float64Constant>) -> Self {
        Self { __val: __args.base.base.base.base.p(), __engaged: true }
    }
}

impl OptionalDestructBaseTrue<ModuleWireBytes> {
    #[inline]
    pub unsafe fn with_in_place_t_u8(p1: in_place_t, __args: span<u8>) -> Self {
        Self { __val: ModuleWireBytes::new(Vector::from_span(__args)), __engaged: true }
    }
}

impl OptionalDestructBaseTrue<ValueType> {
    #[inline]
    pub unsafe fn with_in_place_t_independent_heap_type(p1: in_place_t, __args: IndependentHeapType) -> Self {
        Self { __val: __args.to_value_type(), __engaged: true }
    }

    #[inline]
    pub unsafe fn with_in_place_t_independent_value_type(p1: in_place_t, __args: IndependentValueType) -> Self {
        Self { __val: __args.to_value_type(), __engaged: true }
    }
}

impl __optional_storage_base<bool, OptionalDestructBaseTrue<bool>> {
    #[inline]
    pub unsafe fn with_in_place_t_and__bool_ptr(p1: in_place_t, p2: Ptr<bool>) -> Self {
        Self { base: OptionalDestructBaseTrue::<bool>::with_in_place_t_bool_ptr(p1, p2), _of: PhantomData }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and__i32_move(p1: in_place_t, p2: i32) -> Self {
        Self { base: OptionalDestructBaseTrue::<bool>::with_in_place_t_i32(p1, p2), _of: PhantomData }
    }

    #[inline]
    pub unsafe fn new_bool() -> Self { Self { base: OptionalDestructBaseTrue::<bool>::new_bool(), _of: PhantomData } }
}

impl __optional_storage_base<Ptr<Operator>, OptionalDestructBaseTrue<Ptr<Operator>>> {
    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_compressed_pointerk_compressed_no_write_barrier_operator(
        p1: in_place_t,
        p2: Ptr<StorePairkCompressedPointerkCompressedNoWriteBarrierOperator>,
    ) -> Self {
        Self { base: OptionalDestructBaseTrue::<Ptr<Operator>>::with_in_place_t_store_pairk_compressed_pointerk_compressed_no_write_barrier_operator(p1, p2), _of: PhantomData }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_compressedk_compressed_no_write_barrier_operator(
        p1: in_place_t,
        p2: Ptr<StorePairkCompressedkCompressedNoWriteBarrierOperator>,
    ) -> Self {
        Self { base: OptionalDestructBaseTrue::<Ptr<Operator>>::with_in_place_t_store_pairk_compressedk_compressed_no_write_barrier_operator(p1, p2), _of: PhantomData }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_compressed_pointerk_tagged_no_write_barrier_operator(
        p1: in_place_t,
        p2: Ptr<StorePairkCompressedPointerkTaggedNoWriteBarrierOperator>,
    ) -> Self {
        Self { base: OptionalDestructBaseTrue::<Ptr<Operator>>::with_in_place_t_store_pairk_compressed_pointerk_tagged_no_write_barrier_operator(p1, p2), _of: PhantomData }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_word32k_tagged_pointer_no_write_barrier_operator(
        p1: in_place_t,
        p2: Ptr<StorePairkWord32kTaggedPointerNoWriteBarrierOperator>,
    ) -> Self {
        Self { base: OptionalDestructBaseTrue::<Ptr<Operator>>::with_in_place_t_store_pairk_word32k_tagged_pointer_no_write_barrier_operator(p1, p2), _of: PhantomData }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_taggedk_tagged_no_write_barrier_operator(
        p1: in_place_t,
        p2: Ptr<StorePairkTaggedkTaggedNoWriteBarrierOperator>,
    ) -> Self {
        Self { base: OptionalDestructBaseTrue::<Ptr<Operator>>::with_in_place_t_store_pairk_taggedk_tagged_no_write_barrier_operator(p1, p2), _of: PhantomData }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_compressed_pointerk_compressed_pointer_no_write_barrier_operator(
        p1: in_place_t,
        p2: Ptr<StorePairkCompressedPointerkCompressedPointerNoWriteBarrierOperator>,
    ) -> Self {
        Self { base: OptionalDestructBaseTrue::<Ptr<Operator>>::with_in_place_t_store_pairk_compressed_pointerk_compressed_pointer_no_write_barrier_operator(p1, p2), _of: PhantomData }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_tagged_pointerk_compressed_no_write_barrier_operator(
        p1: in_place_t,
        p2: Ptr<StorePairkTaggedPointerkCompressedNoWriteBarrierOperator>,
    ) -> Self {
        Self { base: OptionalDestructBaseTrue::<Ptr<Operator>>::with_in_place_t_store_pairk_tagged_pointerk_compressed_no_write_barrier_operator(p1, p2), _of: PhantomData }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_compressed_pointerk_tagged_signed_no_write_barrier_operator(
        p1: in_place_t,
        p2: Ptr<StorePairkCompressedPointerkTaggedSignedNoWriteBarrierOperator>,
    ) -> Self {
        Self { base: OptionalDestructBaseTrue::<Ptr<Operator>>::with_in_place_t_store_pairk_compressed_pointerk_tagged_signed_no_write_barrier_operator(p1, p2), _of: PhantomData }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_compressedk_tagged_no_write_barrier_operator(
        p1: in_place_t,
        p2: Ptr<StorePairkCompressedkTaggedNoWriteBarrierOperator>,
    ) -> Self {
        Self { base: OptionalDestructBaseTrue::<Ptr<Operator>>::with_in_place_t_store_pairk_compressedk_tagged_no_write_barrier_operator(p1, p2), _of: PhantomData }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_compressed_pointerk_word32_no_write_barrier_operator(
        p1: in_place_t,
        p2: Ptr<StorePairkCompressedPointerkWord32NoWriteBarrierOperator>,
    ) -> Self {
        Self { base: OptionalDestructBaseTrue::<Ptr<Operator>>::with_in_place_t_store_pairk_compressed_pointerk_word32_no_write_barrier_operator(p1, p2), _of: PhantomData }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_compressedk_compressed_pointer_no_write_barrier_operator(
        p1: in_place_t,
        p2: Ptr<StorePairkCompressedkCompressedPointerNoWriteBarrierOperator>,
    ) -> Self {
        Self { base: OptionalDestructBaseTrue::<Ptr<Operator>>::with_in_place_t_store_pairk_compressedk_compressed_pointer_no_write_barrier_operator(p1, p2), _of: PhantomData }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_tagged_signedk_tagged_pointer_no_write_barrier_operator(
        p1: in_place_t,
        p2: Ptr<StorePairkTaggedSignedkTaggedPointerNoWriteBarrierOperator>,
    ) -> Self {
        Self { base: OptionalDestructBaseTrue::<Ptr<Operator>>::with_in_place_t_store_pairk_tagged_signedk_tagged_pointer_no_write_barrier_operator(p1, p2), _of: PhantomData }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_taggedk_compressed_pointer_no_write_barrier_operator(
        p1: in_place_t,
        p2: Ptr<StorePairkTaggedkCompressedPointerNoWriteBarrierOperator>,
    ) -> Self {
        Self { base: OptionalDestructBaseTrue::<Ptr<Operator>>::with_in_place_t_store_pairk_taggedk_compressed_pointer_no_write_barrier_operator(p1, p2), _of: PhantomData }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_tagged_signedk_tagged_signed_no_write_barrier_operator(
        p1: in_place_t,
        p2: Ptr<StorePairkTaggedSignedkTaggedSignedNoWriteBarrierOperator>,
    ) -> Self {
        Self { base: OptionalDestructBaseTrue::<Ptr<Operator>>::with_in_place_t_store_pairk_tagged_signedk_tagged_signed_no_write_barrier_operator(p1, p2), _of: PhantomData }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_word32k_compressed_pointer_no_write_barrier_operator(
        p1: in_place_t,
        p2: Ptr<StorePairkWord32kCompressedPointerNoWriteBarrierOperator>,
    ) -> Self {
        Self { base: OptionalDestructBaseTrue::<Ptr<Operator>>::with_in_place_t_store_pairk_word32k_compressed_pointer_no_write_barrier_operator(p1, p2), _of: PhantomData }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_tagged_signedk_word32_no_write_barrier_operator(
        p1: in_place_t,
        p2: Ptr<StorePairkTaggedSignedkWord32NoWriteBarrierOperator>,
    ) -> Self {
        Self { base: OptionalDestructBaseTrue::<Ptr<Operator>>::with_in_place_t_store_pairk_tagged_signedk_word32_no_write_barrier_operator(p1, p2), _of: PhantomData }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_taggedk_tagged_signed_no_write_barrier_operator(
        p1: in_place_t,
        p2: Ptr<StorePairkTaggedkTaggedSignedNoWriteBarrierOperator>,
    ) -> Self {
        Self { base: OptionalDestructBaseTrue::<Ptr<Operator>>::with_in_place_t_store_pairk_taggedk_tagged_signed_no_write_barrier_operator(p1, p2), _of: PhantomData }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_word32k_tagged_signed_no_write_barrier_operator(
        p1: in_place_t,
        p2: Ptr<StorePairkWord32kTaggedSignedNoWriteBarrierOperator>,
    ) -> Self {
        Self { base: OptionalDestructBaseTrue::<Ptr<Operator>>::with_in_place_t_store_pairk_word32k_tagged_signed_no_write_barrier_operator(p1, p2), _of: PhantomData }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_taggedk_word32_no_write_barrier_operator(
        p1: in_place_t,
        p2: Ptr<StorePairkTaggedkWord32NoWriteBarrierOperator>,
    ) -> Self {
        Self { base: OptionalDestructBaseTrue::<Ptr<Operator>>::with_in_place_t_store_pairk_taggedk_word32_no_write_barrier_operator(p1, p2), _of: PhantomData }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_tagged_pointerk_compressed_pointer_no_write_barrier_operator(
        p1: in_place_t,
        p2: Ptr<StorePairkTaggedPointerkCompressedPointerNoWriteBarrierOperator>,
    ) -> Self {
        Self { base: OptionalDestructBaseTrue::<Ptr<Operator>>::with_in_place_t_store_pairk_tagged_pointerk_compressed_pointer_no_write_barrier_operator(p1, p2), _of: PhantomData }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_word64k_word64_no_write_barrier_operator(
        p1: in_place_t,
        p2: Ptr<StorePairkWord64kWord64NoWriteBarrierOperator>,
    ) -> Self {
        Self { base: OptionalDestructBaseTrue::<Ptr<Operator>>::with_in_place_t_store_pairk_word64k_word64_no_write_barrier_operator(p1, p2), _of: PhantomData }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_word32k_tagged_no_write_barrier_operator(
        p1: in_place_t,
        p2: Ptr<StorePairkWord32kTaggedNoWriteBarrierOperator>,
    ) -> Self {
        Self { base: OptionalDestructBaseTrue::<Ptr<Operator>>::with_in_place_t_store_pairk_word32k_tagged_no_write_barrier_operator(p1, p2), _of: PhantomData }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_compressedk_tagged_pointer_no_write_barrier_operator(
        p1: in_place_t,
        p2: Ptr<StorePairkCompressedkTaggedPointerNoWriteBarrierOperator>,
    ) -> Self {
        Self { base: OptionalDestructBaseTrue::<Ptr<Operator>>::with_in_place_t_store_pairk_compressedk_tagged_pointer_no_write_barrier_operator(p1, p2), _of: PhantomData }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_tagged_signedk_compressed_pointer_no_write_barrier_operator(
        p1: in_place_t,
        p2: Ptr<StorePairkTaggedSignedkCompressedPointerNoWriteBarrierOperator>,
    ) -> Self {
        Self { base: OptionalDestructBaseTrue::<Ptr<Operator>>::with_in_place_t_store_pairk_tagged_signedk_compressed_pointer_no_write_barrier_operator(p1, p2), _of: PhantomData }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_word32k_word32_no_write_barrier_operator(
        p1: in_place_t,
        p2: Ptr<StorePairkWord32kWord32NoWriteBarrierOperator>,
    ) -> Self {
        Self { base: OptionalDestructBaseTrue::<Ptr<Operator>>::with_in_place_t_store_pairk_word32k_word32_no_write_barrier_operator(p1, p2), _of: PhantomData }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_compressedk_tagged_signed_no_write_barrier_operator(
        p1: in_place_t,
        p2: Ptr<StorePairkCompressedkTaggedSignedNoWriteBarrierOperator>,
    ) -> Self {
        Self { base: OptionalDestructBaseTrue::<Ptr<Operator>>::with_in_place_t_store_pairk_compressedk_tagged_signed_no_write_barrier_operator(p1, p2), _of: PhantomData }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_tagged_pointerk_word32_no_write_barrier_operator(
        p1: in_place_t,
        p2: Ptr<StorePairkTaggedPointerkWord32NoWriteBarrierOperator>,
    ) -> Self {
        Self { base: OptionalDestructBaseTrue::<Ptr<Operator>>::with_in_place_t_store_pairk_tagged_pointerk_word32_no_write_barrier_operator(p1, p2), _of: PhantomData }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_tagged_pointerk_tagged_no_write_barrier_operator(
        p1: in_place_t,
        p2: Ptr<StorePairkTaggedPointerkTaggedNoWriteBarrierOperator>,
    ) -> Self {
        Self { base: OptionalDestructBaseTrue::<Ptr<Operator>>::with_in_place_t_store_pairk_tagged_pointerk_tagged_no_write_barrier_operator(p1, p2), _of: PhantomData }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_compressedk_word32_no_write_barrier_operator(
        p1: in_place_t,
        p2: Ptr<StorePairkCompressedkWord32NoWriteBarrierOperator>,
    ) -> Self {
        Self { base: OptionalDestructBaseTrue::<Ptr<Operator>>::with_in_place_t_store_pairk_compressedk_word32_no_write_barrier_operator(p1, p2), _of: PhantomData }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_tagged_pointerk_tagged_signed_no_write_barrier_operator(
        p1: in_place_t,
        p2: Ptr<StorePairkTaggedPointerkTaggedSignedNoWriteBarrierOperator>,
    ) -> Self {
        Self { base: OptionalDestructBaseTrue::<Ptr<Operator>>::with_in_place_t_store_pairk_tagged_pointerk_tagged_signed_no_write_barrier_operator(p1, p2), _of: PhantomData }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_compressed_pointerk_tagged_pointer_no_write_barrier_operator(
        p1: in_place_t,
        p2: Ptr<StorePairkCompressedPointerkTaggedPointerNoWriteBarrierOperator>,
    ) -> Self {
        Self { base: OptionalDestructBaseTrue::<Ptr<Operator>>::with_in_place_t_store_pairk_compressed_pointerk_tagged_pointer_no_write_barrier_operator(p1, p2), _of: PhantomData }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_tagged_signedk_compressed_no_write_barrier_operator(
        p1: in_place_t,
        p2: Ptr<StorePairkTaggedSignedkCompressedNoWriteBarrierOperator>,
    ) -> Self {
        Self { base: OptionalDestructBaseTrue::<Ptr<Operator>>::with_in_place_t_store_pairk_tagged_signedk_compressed_no_write_barrier_operator(p1, p2), _of: PhantomData }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_word32k_compressed_no_write_barrier_operator(
        p1: in_place_t,
        p2: Ptr<StorePairkWord32kCompressedNoWriteBarrierOperator>,
    ) -> Self {
        Self { base: OptionalDestructBaseTrue::<Ptr<Operator>>::with_in_place_t_store_pairk_word32k_compressed_no_write_barrier_operator(p1, p2), _of: PhantomData }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_tagged_signedk_tagged_no_write_barrier_operator(
        p1: in_place_t,
        p2: Ptr<StorePairkTaggedSignedkTaggedNoWriteBarrierOperator>,
    ) -> Self {
        Self { base: OptionalDestructBaseTrue::<Ptr<Operator>>::with_in_place_t_store_pairk_tagged_signedk_tagged_no_write_barrier_operator(p1, p2), _of: PhantomData }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_taggedk_tagged_pointer_no_write_barrier_operator(
        p1: in_place_t,
        p2: Ptr<StorePairkTaggedkTaggedPointerNoWriteBarrierOperator>,
    ) -> Self {
        Self { base: OptionalDestructBaseTrue::<Ptr<Operator>>::with_in_place_t_store_pairk_taggedk_tagged_pointer_no_write_barrier_operator(p1, p2), _of: PhantomData }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_tagged_pointerk_tagged_pointer_no_write_barrier_operator(
        p1: in_place_t,
        p2: Ptr<StorePairkTaggedPointerkTaggedPointerNoWriteBarrierOperator>,
    ) -> Self {
        Self { base: OptionalDestructBaseTrue::<Ptr<Operator>>::with_in_place_t_store_pairk_tagged_pointerk_tagged_pointer_no_write_barrier_operator(p1, p2), _of: PhantomData }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_taggedk_compressed_no_write_barrier_operator(
        p1: in_place_t,
        p2: Ptr<StorePairkTaggedkCompressedNoWriteBarrierOperator>,
    ) -> Self {
        Self { base: OptionalDestructBaseTrue::<Ptr<Operator>>::with_in_place_t_store_pairk_taggedk_compressed_no_write_barrier_operator(p1, p2), _of: PhantomData }
    }
}

impl __optional_storage_base<EmbedderStackState, OptionalDestructBaseTrue<EmbedderStackState>> {
    #[inline]
    pub unsafe fn new_embedder_stack_state() -> Self {
        Self { base: OptionalDestructBaseTrue::<EmbedderStackState>::new_embedder_stack_state(), _of: PhantomData }
    }
}

impl __optional_storage_base<CheckedAllocationSampler, __optional_destruct_base<CheckedAllocationSampler>> {
    #[inline]
    pub unsafe fn with_in_place_t_and_heap_base(p1: in_place_t, p2: Ptr<HeapBase>, p3: Ptr<AllocationSampler>) -> Self {
        Self {
            base: __optional_destruct_base::<CheckedAllocationSampler>::with_in_place_t_heap_base(p1, p2, p3),
            _of: PhantomData,
        }
    }
}

impl __optional_storage_base<CollectionType, OptionalDestructBaseTrue<CollectionType>> {
    #[inline]
    pub unsafe fn new_collection_type() -> Self {
        Self { base: OptionalDestructBaseTrue::<CollectionType>::new_collection_type(), _of: PhantomData }
    }
}

impl __optional_storage_base<f64, OptionalDestructBaseTrue<f64>> {
    #[inline]
    pub unsafe fn with_in_place_t_and__i32_move(p1: in_place_t, p2: i32) -> Self {
        Self { base: OptionalDestructBaseTrue::<f64>::with_in_place_t_i32(p1, p2), _of: PhantomData }
    }

    #[inline]
    pub unsafe fn new_f64() -> Self { Self { base: OptionalDestructBaseTrue::<f64>::new_f64(), _of: PhantomData } }
}

impl __optional_storage_base<f32, OptionalDestructBaseTrue<f32>> {
    #[inline]
    pub unsafe fn new_f32() -> Self { Self { base: OptionalDestructBaseTrue::<f32>::new_f32(), _of: PhantomData } }
}

impl __optional_storage_base<SlotCallbackResult, OptionalDestructBaseTrue<SlotCallbackResult>> {
    #[inline]
    pub unsafe fn new_slot_callback_result() -> Self {
        Self { base: OptionalDestructBaseTrue::<SlotCallbackResult>::new_slot_callback_result(), _of: PhantomData }
    }
}

impl __optional_storage_base<i32, OptionalDestructBaseTrue<i32>> {
    #[inline]
    pub unsafe fn with_in_place_t_and__u32(p1: in_place_t, p2: u32) -> Self {
        Self { base: OptionalDestructBaseTrue::<i32>::with_in_place_t_u32(p1, p2), _of: PhantomData }
    }
}

impl __optional_storage_base<isize, OptionalDestructBaseTrue<isize>> {
    #[inline]
    pub unsafe fn new_isize() -> Self {
        Self { base: OptionalDestructBaseTrue::<isize>::new_isize(), _of: PhantomData }
    }
}

impl OptionalStorageBaseUsizeOptional {
    #[inline]
    pub unsafe fn with_in_place_t_and__in_place_t_usize(p1: in_place_t, p2: usize) -> Self {
        Self {
            base: OptionalDestructBaseTrue::<optional_2<usize>>::with_in_place_t_usize_ref(p1, p2),
            _of: PhantomData,
        }
    }
}

impl OptionalStorageBaseJitPageReference {
    #[inline]
    pub unsafe fn with_in_place_t_and_jit_page_reference(
        p1: in_place_t,
        p2: Ptr<pair<JitPageReference, JitPageReference>>,
    ) -> Self {
        Self {
            base:
                __optional_destruct_base::<pair<JitPageReference, JitPageReference>>::with_in_place_t_jit_page_reference(
                    p1, p2,
                ),
            _of: PhantomData,
        }
    }
}

impl OptionalStorageBaseNativeModule {
    #[inline]
    pub unsafe fn with_in_place_t_and_in_place_t_native_module(p1: in_place_t, p2: shared_ptr<NativeModule>) -> Self {
        Self {
            base: __optional_destruct_base::<weak_ptr<NativeModule>>::with_in_place_t_native_module(p1, p2),
            _of: PhantomData,
        }
    }
}

impl __optional_storage_base<u32, OptionalDestructBaseTrue<u32>> {
    #[inline]
    pub unsafe fn with_in_place_t_and__i32_move(p1: in_place_t, p2: i32) -> Self {
        Self { base: OptionalDestructBaseTrue::<u32>::with_in_place_t_i32(p1, p2), _of: PhantomData }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and__usize(p1: in_place_t, p2: usize) -> Self {
        Self { base: OptionalDestructBaseTrue::<u32>::with_in_place_t_usize(p1, p2), _of: PhantomData }
    }

    #[inline]
    pub unsafe fn __construct_from_unit(&self, __opt: Ptr<optional_3<Unit>>) {
        if __opt.base.has_value() {
            self.__construct::<Ptr<Unit>, _>(*__opt.base.__get());
        }
    }
}

impl __optional_storage_base<usize, OptionalDestructBaseTrue<usize>> {
    #[inline]
    pub unsafe fn with_in_place_t_and__f64(p1: in_place_t, p2: f64) -> Self {
        Self { base: OptionalDestructBaseTrue::<usize>::with_in_place_t_f64(p1, p2), _of: PhantomData }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and__isize(p1: in_place_t, p2: isize) -> Self {
        Self { base: OptionalDestructBaseTrue::<usize>::with_in_place_t_isize(p1, p2), _of: PhantomData }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and__u32(p1: in_place_t, p2: u32) -> Self {
        Self { base: OptionalDestructBaseTrue::<usize>::with_in_place_t_u32(p1, p2), _of: PhantomData }
    }
}

impl __optional_storage_base<IsolatePriority, OptionalDestructBaseTrue<IsolatePriority>> {
    #[inline]
    pub unsafe fn new_isolate_priority() -> Self {
        Self { base: OptionalDestructBaseTrue::<IsolatePriority>::new_isolate_priority(), _of: PhantomData }
    }
}

impl __optional_storage_base<CompatibilityCheckResult, OptionalDestructBaseTrue<CompatibilityCheckResult>> {
    #[inline]
    pub unsafe fn new_compatibility_check_result() -> Self {
        Self {
            base: OptionalDestructBaseTrue::<CompatibilityCheckResult>::new_compatibility_check_result(),
            _of: PhantomData,
        }
    }
}

impl __optional_storage_base<AllocationSpace, OptionalDestructBaseTrue<AllocationSpace>> {
    #[inline]
    pub unsafe fn new_allocation_space() -> Self {
        Self { base: OptionalDestructBaseTrue::<AllocationSpace>::new_allocation_space(), _of: PhantomData }
    }
}

impl __optional_storage_base<AllocationType, OptionalDestructBaseTrue<AllocationType>> {
    #[inline]
    pub unsafe fn new_allocation_type() -> Self {
        Self { base: OptionalDestructBaseTrue::<AllocationType>::new_allocation_type(), _of: PhantomData }
    }
}

impl __optional_storage_base<BailoutReason, OptionalDestructBaseTrue<BailoutReason>> {
    #[inline]
    pub unsafe fn new_bailout_reason() -> Self {
        Self { base: OptionalDestructBaseTrue::<BailoutReason>::new_bailout_reason(), _of: PhantomData }
    }
}

impl __optional_storage_base<CodeKind, OptionalDestructBaseTrue<CodeKind>> {
    #[inline]
    pub unsafe fn new_code_kind() -> Self {
        Self { base: OptionalDestructBaseTrue::<CodeKind>::new_code_kind(), _of: PhantomData }
    }
}

impl __optional_storage_base<CpuFeature, OptionalDestructBaseTrue<CpuFeature>> {
    #[inline]
    pub unsafe fn new_cpu_feature() -> Self {
        Self { base: OptionalDestructBaseTrue::<CpuFeature>::new_cpu_feature(), _of: PhantomData }
    }
}

impl __optional_storage_base<ElementsKind, OptionalDestructBaseTrue<ElementsKind>> {
    #[inline]
    pub unsafe fn new_elements_kind() -> Self {
        Self { base: OptionalDestructBaseTrue::<ElementsKind>::new_elements_kind(), _of: PhantomData }
    }
}

impl __optional_storage_base<EmbedderStackStateOrigin, OptionalDestructBaseTrue<EmbedderStackStateOrigin>> {
    #[inline]
    pub unsafe fn new_embedder_stack_state_origin() -> Self {
        Self {
            base: OptionalDestructBaseTrue::<EmbedderStackStateOrigin>::new_embedder_stack_state_origin(),
            _of: PhantomData,
        }
    }
}

impl __optional_storage_base<GarbageCollector, OptionalDestructBaseTrue<GarbageCollector>> {
    #[inline]
    pub unsafe fn new_garbage_collector() -> Self {
        Self { base: OptionalDestructBaseTrue::<GarbageCollector>::new_garbage_collector(), _of: PhantomData }
    }
}

impl __optional_storage_base<HeapEntryType, OptionalDestructBaseTrue<HeapEntryType>> {
    #[inline]
    pub unsafe fn new_heap_entry_type() -> Self {
        Self { base: OptionalDestructBaseTrue::<HeapEntryType>::new_heap_entry_type(), _of: PhantomData }
    }
}

impl __optional_storage_base<WorklistTarget, OptionalDestructBaseTrue<WorklistTarget>> {
    #[inline]
    pub unsafe fn new_worklist_target() -> Self {
        Self { base: OptionalDestructBaseTrue::<WorklistTarget>::new_worklist_target(), _of: PhantomData }
    }
}

impl OptionalStorageBaseObjectMaybeDirectHandle {
    #[inline]
    pub unsafe fn with_in_place_t_and_in_place_t_seq_one_byte_string(
        p1: in_place_t,
        p2: DirectHandle<SeqOneByteString>,
    ) -> Self {
        Self {
            base: OptionalDestructBaseTrue::<MaybeDirectHandle<Object>>::with_in_place_t_seq_one_byte_string(p1, p2),
            _of: PhantomData,
        }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_in_place_t_seq_two_byte_string(
        p1: in_place_t,
        p2: DirectHandle<SeqTwoByteString>,
    ) -> Self {
        Self {
            base: OptionalDestructBaseTrue::<MaybeDirectHandle<Object>>::with_in_place_t_seq_two_byte_string(p1, p2),
            _of: PhantomData,
        }
    }
}

impl __optional_storage_base<MessageTemplate, OptionalDestructBaseTrue<MessageTemplate>> {
    #[inline]
    pub unsafe fn new_message_template() -> Self {
        Self { base: OptionalDestructBaseTrue::<MessageTemplate>::new_message_template(), _of: PhantomData }
    }
}

impl __optional_storage_base<DisallowGarbageCollection, OptionalDestructBaseTrue<DisallowGarbageCollection>> {
    #[inline]
    pub unsafe fn with_in_place_t(p1: in_place_t) -> Self {
        Self {
            base: OptionalDestructBaseTrue::<DisallowGarbageCollection>::with_in_place_t_disallow_garbage_collection(
                p1,
            ),
            _of: PhantomData,
        }
    }
}

impl __optional_storage_base<RootIndex, OptionalDestructBaseTrue<RootIndex>> {
    #[inline]
    pub unsafe fn new_root_index() -> Self {
        Self { base: OptionalDestructBaseTrue::<RootIndex>::new_root_index(), _of: PhantomData }
    }
}

impl __optional_storage_base<FunctionId, OptionalDestructBaseTrue<FunctionId>> {
    #[inline]
    pub unsafe fn new_function_id() -> Self {
        Self { base: OptionalDestructBaseTrue::<FunctionId>::new_function_id(), _of: PhantomData }
    }
}

impl __optional_storage_base<RwxMemoryWriteScope, __optional_destruct_base<RwxMemoryWriteScope>> {
    #[inline]
    pub unsafe fn with_in_place_t_and__i8_array(p1: in_place_t, p2: Ptr<[i8; 22]>) -> Self {
        Self { base: __optional_destruct_base::<RwxMemoryWriteScope>::with_in_place_t_i8(p1, p2), _of: PhantomData }
    }
}

impl __optional_storage_base<Ptr<VariableProxy>, OptionalDestructBaseTrue<Ptr<VariableProxy>>> {
    #[inline]
    pub unsafe fn with_in_place_t_and_ptrrtcvoid(p1: in_place_t, p2: Ptr<Ptr<rt::c_void>>) -> Self {
        Self {
            base: OptionalDestructBaseTrue::<Ptr<VariableProxy>>::with_in_place_t_ptrrtcvoid(p1, p2),
            _of: PhantomData,
        }
    }
}

impl __optional_storage_base<FlagsCondition, OptionalDestructBaseTrue<FlagsCondition>> {
    #[inline]
    pub unsafe fn new_flags_condition() -> Self {
        Self { base: OptionalDestructBaseTrue::<FlagsCondition>::new_flags_condition(), _of: PhantomData }
    }
}

impl __optional_storage_base<types::Type, OptionalDestructBaseTrue<types::Type>> {
    #[inline]
    pub unsafe fn with_in_place_t_and_float64_type(p1: in_place_t, p2: Ptr<Float64Type>) -> Self {
        Self { base: OptionalDestructBaseTrue::<types::Type>::with_in_place_t_float64_type(p1, p2), _of: PhantomData }
    }
}

impl __optional_storage_base<Bytecode, OptionalDestructBaseTrue<Bytecode>> {
    #[inline]
    pub unsafe fn new_bytecode() -> Self {
        Self { base: OptionalDestructBaseTrue::<Bytecode>::new_bytecode(), _of: PhantomData }
    }
}

impl __optional_storage_base<MaglevPhase, OptionalDestructBaseTrue<MaglevPhase>> {
    #[inline]
    pub unsafe fn new_maglev_phase() -> Self {
        Self { base: OptionalDestructBaseTrue::<MaglevPhase>::new_maglev_phase(), _of: PhantomData }
    }
}

impl __optional_storage_base<ProcessResult, OptionalDestructBaseTrue<ProcessResult>> {
    #[inline]
    pub unsafe fn new_process_result() -> Self {
        Self { base: OptionalDestructBaseTrue::<ProcessResult>::new_process_result(), _of: PhantomData }
    }
}

impl __optional_storage_base<Ptr<ValueNode>, OptionalDestructBaseTrue<Ptr<ValueNode>>> {
    #[inline]
    pub unsafe fn with_in_place_t_and_float64_constant(p1: in_place_t, p2: Ptr<Float64Constant>) -> Self {
        Self {
            base: OptionalDestructBaseTrue::<Ptr<ValueNode>>::with_in_place_t_float64_constant(p1, p2),
            _of: PhantomData,
        }
    }
}

impl __optional_storage_base<regexp_bytecodes::Bytecode, OptionalDestructBaseTrue<regexp_bytecodes::Bytecode>> {
    #[inline]
    pub unsafe fn new_bytecode() -> Self {
        Self { base: OptionalDestructBaseTrue::<regexp_bytecodes::Bytecode>::new_bytecode(), _of: PhantomData }
    }
}

impl __optional_storage_base<AddressType, OptionalDestructBaseTrue<AddressType>> {
    #[inline]
    pub unsafe fn new_address_type() -> Self {
        Self { base: OptionalDestructBaseTrue::<AddressType>::new_address_type(), _of: PhantomData }
    }
}

impl __optional_storage_base<ModuleWireBytes, OptionalDestructBaseTrue<ModuleWireBytes>> {
    #[inline]
    pub unsafe fn with_in_place_t_and__u8(p1: in_place_t, p2: span<u8>) -> Self {
        Self { base: OptionalDestructBaseTrue::<ModuleWireBytes>::with_in_place_t_u8(p1, p2), _of: PhantomData }
    }
}

impl __optional_storage_base<ValueKind, OptionalDestructBaseTrue<ValueKind>> {
    #[inline]
    pub unsafe fn new_value_kind() -> Self {
        Self { base: OptionalDestructBaseTrue::<ValueKind>::new_value_kind(), _of: PhantomData }
    }
}

impl __optional_storage_base<ValueType, OptionalDestructBaseTrue<ValueType>> {
    #[inline]
    pub unsafe fn with_in_place_t_and_independent_heap_type(p1: in_place_t, p2: IndependentHeapType) -> Self {
        Self {
            base: OptionalDestructBaseTrue::<ValueType>::with_in_place_t_independent_heap_type(p1, p2),
            _of: PhantomData,
        }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_independent_value_type(p1: in_place_t, p2: IndependentValueType) -> Self {
        Self {
            base: OptionalDestructBaseTrue::<ValueType>::with_in_place_t_independent_value_type(p1, p2),
            _of: PhantomData,
        }
    }
}

impl __optional_storage_base<String16, __optional_destruct_base<String16>> {
    #[inline]
    pub unsafe fn with_in_place_t_and_string16(p1: in_place_t, p2: Ptr<String16>) -> Self {
        Self { base: __optional_destruct_base::<String16>::with_in_place_t_string16(p1, p2), _of: PhantomData }
    }
}

impl OptionalStorageBaseSegmentedTableSegment {
    #[inline]
    pub unsafe fn __construct_segmented_table_segment(
        &self,
        __args: SegmentedTableSegment<ExternalPointerTableEntry, 536870912>,
        __args_2: CompactionResult,
    ) {
        __construct_at_with_2_args_5::<
            _,
            Ptr<SegmentedTableSegment<ExternalPointerTableEntry, 536870912>>,
            Ptr<CompactionResult>,
            _,
            _,
        >(self.__val.p(), __args, __args_2);
        self.m().__engaged = true;
    }
}

impl __optional_storage_base<MutexGuard, __optional_destruct_base<MutexGuard>> {
    #[inline]
    pub unsafe fn __construct_mutex(&self, __args: Ptr<Mutex>) {
        __construct_at_mutex_guard(self.__val.p(), __args);
        self.m().__engaged = true;
    }
}

impl __optional_storage_base<FeedbackNexus, OptionalDestructBaseTrue<FeedbackNexus>> {
    #[inline]
    pub unsafe fn __construct_feedback_nexus(
        &self,
        __args: Ptr<Isolate>,
        __args_2: Handle_2<FeedbackVector>,
        __args_3: FeedbackSlot,
    ) {
        __construct_at_with_3_args(self.__val.p(), __args, __args_2, __args_3);
        self.m().__engaged = true;
    }
}

impl __optional_storage_base<MainAllocator, __optional_destruct_base<MainAllocator>> {
    #[inline]
    pub unsafe fn __construct_linear_allocation_area(
        &self,
        __args: Ptr<LocalHeap>,
        __args_2: Ptr<OldSpace>,
        __args_3: StrongAlias<IsNewGenerationTag, bool>,
        __args_4: Ptr<LinearAllocationArea>,
    ) {
        __construct_at_old_space(self.__val.p(), __args, __args_2, __args_3, __args_4);
        self.m().__engaged = true;
    }
}

impl __optional_storage_base<OptionalTimedHistogramScope, __optional_destruct_base<OptionalTimedHistogramScope>> {
    #[inline]
    pub unsafe fn __construct_optional_timed_histogram_scope(
        &self,
        __args: Ptr<TimedHistogram>,
        __args_2: Ptr<Isolate>,
        __args_3: OptionalTimedHistogramScopeMode,
    ) {
        __construct_at_with_3_args_3(self.__val.p(), __args, __args_2, __args_3);
        self.m().__engaged = true;
    }
}

impl __optional_storage_base<PreParser, __optional_destruct_base<PreParser>> {
    #[inline]
    pub unsafe fn __construct_ast_value_factory(
        &self,
        __args: Ptr<Zone>,
        __args_2: Ptr<Scanner>,
        __args_3: usize,
        __args_4: Ptr<AstValueFactory>,
        __args_5: Ptr<PendingCompilationErrorHandler>,
        __args_6: Ptr<Ptr<rt::c_void>>,
        __args_7: Ptr<Ptr<rt::c_void>>,
        __args_8: UnoptimizedCompileFlags,
        __args_9: bool,
    ) {
        __construct_at_scanner(
            self.__val.p(),
            __args,
            __args_2,
            __args_3,
            __args_4,
            __args_5,
            __args_6,
            __args_7,
            __args_8,
            __args_9,
        );
        self.m().__engaged = true;
    }
}

impl
    __optional_storage_base<
        SharedObjectConditionalSafePublishGuard,
        __optional_destruct_base<SharedObjectConditionalSafePublishGuard>,
    >
{
    #[inline]
    pub unsafe fn __construct_heap_object(&self, __args: Ptr<HeapObject>, __args_2: AllocationType) {
        __construct_at_allocation_type(self.__val.p(), __args, __args_2);
        self.m().__engaged = true;
    }
}

impl __optional_storage_base<TimedHistogramScope, __optional_destruct_base<TimedHistogramScope>> {
    #[inline]
    pub unsafe fn __construct_timed_histogram(&self, __args: Ptr<TimedHistogram>, __args_2: Ptr<Isolate>) {
        __construct_at_isolate_ref(self.__val.p(), __args, __args_2);
        self.m().__engaged = true;
    }
}

impl __optional_storage_base<Zone, __optional_destruct_base<Zone>> {
    #[inline]
    pub unsafe fn __construct_accounting_allocator(&self, __args: Ptr<AccountingAllocator>, __args_2: Ptr<[i8; 22]>) {
        __construct_at_i8_array(self.__val.p(), __args, __args_2);
        self.m().__engaged = true;
    }
}

impl OptionalStorageBaseU8ZoneVector {
    #[inline]
    pub unsafe fn __construct_u8(&self, __args: Ptr<u8>, __args_2: Ptr<u8>, __args_3: Ptr<Zone>) {
        __construct_at_str(self.__val.p(), __args, __args_2, __args_3);
        self.m().__engaged = true;
    }
}

impl __optional_storage_base<PipelineData, __optional_destruct_base<PipelineData>> {
    #[inline]
    pub unsafe fn __construct_optimized_compilation_info(
        &self,
        __args: Ptr<ZoneStats>,
        __args_2: TurboshaftPipelineKind,
        __args_3: Ptr<Isolate>,
        __args_4: Ptr<OptimizedCompilationInfo>,
        __args_5: Ptr<AssemblerOptions>,
        __args_6: i32,
    ) {
        __construct_at_turboshaft_pipeline_kind(
            self.__val.p(),
            __args,
            __args_2,
            __args_3,
            __args_4,
            __args_5,
            __args_6,
        );
        self.m().__engaged = true;
    }
}

impl __optional_storage_base<LoopInvariantPropertyFilter, OptionalDestructBaseTrue<LoopInvariantPropertyFilter>> {
    #[inline]
    pub unsafe fn __construct_loop_invariant_property_filter(
        &self,
        __args: Ptr<LoopEffects>,
        __args_2: Ptr<ZoneSet<Ptr<ValueNode>>>,
        __args_3: Ptr<KnownNodeAspects>,
    ) {
        __construct_at_with_3_args_3(self.__val.p(), __args, __args_2, __args_3);
        self.m().__engaged = true;
    }
}

impl OptionalStorageBaseUnitValue {
    #[inline]
    pub unsafe fn __construct_from_unit_optional(&self, __opt: Ptr<optional_3<optional_3<Unit>>>) {
        if __opt.base.base.base.base.base.has_value() {
            self.__construct::<Ptr<optional_3<Unit>>, _>(OptionalStorageBaseUnit::__get(&__opt.base));
        }
    }
}

impl __optional_storage_base<OpIndex, OptionalDestructBaseTrue<OpIndex>> {
    #[inline]
    pub unsafe fn __construct_from_word32(&self, __opt: Ptr<optional_3<V<Word32>>>) {
        if __opt.base.base.base.base.base.has_value() {
            self.__construct::<V<Word32>, _>(*__opt.cast::<OptionalStorageBaseWord32>().__get_move());
        }
    }
}

impl __optional_storage_base<MemoryChunkAllocationResult, __optional_destruct_base<MemoryChunkAllocationResult>> {
    #[inline]
    pub unsafe fn __assign_from(&self, __opt: Ptr<OptionalMoveAssignBaseMemoryChunkAllocationResult>) {
        if self.__engaged == Self::has_value(&*__opt) {
            if self.__engaged {
                self.__val.assign_move(Self::__get_move(&*__opt));
            }
        } else if self.__engaged {
            self.reset_memory_chunk_allocation_result();
        } else {
            self.__construct::<MemoryChunkAllocationResult, _>(Self::__get_move(&*__opt));
        }
    }
}

impl OptionalStorageBasePendingSplice_2 {
    #[inline]
    pub unsafe fn __assign_from(
        &self,
        __opt: Ptr<OptionalMoveAssignBaseFalse<PendingSplice<MaglevGraphOptimizer>, OptionalMoveBasePendingSplice_2>>,
    ) {
        if self.__engaged == Self::has_value(&*__opt) {
            if self.__engaged {
                self.__val.assign_move(Self::__get_move(&*__opt));
            }
        } else if self.__engaged {
            __optional_destruct_base::<PendingSplice<MaglevGraphOptimizer>>::reset(self);
        } else {
            self.__construct::<PendingSplice<MaglevGraphOptimizer>, _>(Self::__get_move(&*__opt));
        }
    }
}

impl __optional_copy_base<bool> {
    #[inline]
    pub unsafe fn new_bool() -> Self {
        Self { base: __optional_storage_base::<bool, OptionalDestructBaseTrue<bool>>::new_bool() }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and__bool_ptr(p1: in_place_t, p2: Ptr<bool>) -> Self {
        Self {
            base: __optional_storage_base::<bool, OptionalDestructBaseTrue<bool>>::with_in_place_t_and__bool_ptr(
                p1, p2,
            ),
        }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and__i32(p1: in_place_t, p2: i32) -> Self {
        Self {
            base: __optional_storage_base::<bool, OptionalDestructBaseTrue<bool>>::with_in_place_t_and__i32_move(
                p1, p2,
            ),
        }
    }
}

impl __optional_copy_base<Ptr<Operator>> {
    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_compressed_pointerk_compressed_no_write_barrier_operator(
        p1: in_place_t,
        p2: Ptr<StorePairkCompressedPointerkCompressedNoWriteBarrierOperator>,
    ) -> Self {
        Self { base: __optional_storage_base::<Ptr<Operator>, OptionalDestructBaseTrue<Ptr<Operator>>>::with_in_place_t_and_store_pairk_compressed_pointerk_compressed_no_write_barrier_operator(p1, p2) }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_compressedk_compressed_no_write_barrier_operator(
        p1: in_place_t,
        p2: Ptr<StorePairkCompressedkCompressedNoWriteBarrierOperator>,
    ) -> Self {
        Self { base: __optional_storage_base::<Ptr<Operator>, OptionalDestructBaseTrue<Ptr<Operator>>>::with_in_place_t_and_store_pairk_compressedk_compressed_no_write_barrier_operator(p1, p2) }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_compressed_pointerk_tagged_no_write_barrier_operator(
        p1: in_place_t,
        p2: Ptr<StorePairkCompressedPointerkTaggedNoWriteBarrierOperator>,
    ) -> Self {
        Self { base: __optional_storage_base::<Ptr<Operator>, OptionalDestructBaseTrue<Ptr<Operator>>>::with_in_place_t_and_store_pairk_compressed_pointerk_tagged_no_write_barrier_operator(p1, p2) }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_word32k_tagged_pointer_no_write_barrier_operator(
        p1: in_place_t,
        p2: Ptr<StorePairkWord32kTaggedPointerNoWriteBarrierOperator>,
    ) -> Self {
        Self { base: __optional_storage_base::<Ptr<Operator>, OptionalDestructBaseTrue<Ptr<Operator>>>::with_in_place_t_and_store_pairk_word32k_tagged_pointer_no_write_barrier_operator(p1, p2) }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_taggedk_tagged_no_write_barrier_operator(
        p1: in_place_t,
        p2: Ptr<StorePairkTaggedkTaggedNoWriteBarrierOperator>,
    ) -> Self {
        Self { base: __optional_storage_base::<Ptr<Operator>, OptionalDestructBaseTrue<Ptr<Operator>>>::with_in_place_t_and_store_pairk_taggedk_tagged_no_write_barrier_operator(p1, p2) }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_compressed_pointerk_compressed_pointer_no_write_barrier_operator(
        p1: in_place_t,
        p2: Ptr<StorePairkCompressedPointerkCompressedPointerNoWriteBarrierOperator>,
    ) -> Self {
        Self { base: __optional_storage_base::<Ptr<Operator>, OptionalDestructBaseTrue<Ptr<Operator>>>::with_in_place_t_and_store_pairk_compressed_pointerk_compressed_pointer_no_write_barrier_operator(p1, p2) }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_tagged_pointerk_compressed_no_write_barrier_operator(
        p1: in_place_t,
        p2: Ptr<StorePairkTaggedPointerkCompressedNoWriteBarrierOperator>,
    ) -> Self {
        Self { base: __optional_storage_base::<Ptr<Operator>, OptionalDestructBaseTrue<Ptr<Operator>>>::with_in_place_t_and_store_pairk_tagged_pointerk_compressed_no_write_barrier_operator(p1, p2) }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_compressed_pointerk_tagged_signed_no_write_barrier_operator(
        p1: in_place_t,
        p2: Ptr<StorePairkCompressedPointerkTaggedSignedNoWriteBarrierOperator>,
    ) -> Self {
        Self { base: __optional_storage_base::<Ptr<Operator>, OptionalDestructBaseTrue<Ptr<Operator>>>::with_in_place_t_and_store_pairk_compressed_pointerk_tagged_signed_no_write_barrier_operator(p1, p2) }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_compressedk_tagged_no_write_barrier_operator(
        p1: in_place_t,
        p2: Ptr<StorePairkCompressedkTaggedNoWriteBarrierOperator>,
    ) -> Self {
        Self { base: __optional_storage_base::<Ptr<Operator>, OptionalDestructBaseTrue<Ptr<Operator>>>::with_in_place_t_and_store_pairk_compressedk_tagged_no_write_barrier_operator(p1, p2) }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_compressed_pointerk_word32_no_write_barrier_operator(
        p1: in_place_t,
        p2: Ptr<StorePairkCompressedPointerkWord32NoWriteBarrierOperator>,
    ) -> Self {
        Self { base: __optional_storage_base::<Ptr<Operator>, OptionalDestructBaseTrue<Ptr<Operator>>>::with_in_place_t_and_store_pairk_compressed_pointerk_word32_no_write_barrier_operator(p1, p2) }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_compressedk_compressed_pointer_no_write_barrier_operator(
        p1: in_place_t,
        p2: Ptr<StorePairkCompressedkCompressedPointerNoWriteBarrierOperator>,
    ) -> Self {
        Self { base: __optional_storage_base::<Ptr<Operator>, OptionalDestructBaseTrue<Ptr<Operator>>>::with_in_place_t_and_store_pairk_compressedk_compressed_pointer_no_write_barrier_operator(p1, p2) }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_tagged_signedk_tagged_pointer_no_write_barrier_operator(
        p1: in_place_t,
        p2: Ptr<StorePairkTaggedSignedkTaggedPointerNoWriteBarrierOperator>,
    ) -> Self {
        Self { base: __optional_storage_base::<Ptr<Operator>, OptionalDestructBaseTrue<Ptr<Operator>>>::with_in_place_t_and_store_pairk_tagged_signedk_tagged_pointer_no_write_barrier_operator(p1, p2) }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_taggedk_compressed_pointer_no_write_barrier_operator(
        p1: in_place_t,
        p2: Ptr<StorePairkTaggedkCompressedPointerNoWriteBarrierOperator>,
    ) -> Self {
        Self { base: __optional_storage_base::<Ptr<Operator>, OptionalDestructBaseTrue<Ptr<Operator>>>::with_in_place_t_and_store_pairk_taggedk_compressed_pointer_no_write_barrier_operator(p1, p2) }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_tagged_signedk_tagged_signed_no_write_barrier_operator(
        p1: in_place_t,
        p2: Ptr<StorePairkTaggedSignedkTaggedSignedNoWriteBarrierOperator>,
    ) -> Self {
        Self { base: __optional_storage_base::<Ptr<Operator>, OptionalDestructBaseTrue<Ptr<Operator>>>::with_in_place_t_and_store_pairk_tagged_signedk_tagged_signed_no_write_barrier_operator(p1, p2) }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_word32k_compressed_pointer_no_write_barrier_operator(
        p1: in_place_t,
        p2: Ptr<StorePairkWord32kCompressedPointerNoWriteBarrierOperator>,
    ) -> Self {
        Self { base: __optional_storage_base::<Ptr<Operator>, OptionalDestructBaseTrue<Ptr<Operator>>>::with_in_place_t_and_store_pairk_word32k_compressed_pointer_no_write_barrier_operator(p1, p2) }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_tagged_signedk_word32_no_write_barrier_operator(
        p1: in_place_t,
        p2: Ptr<StorePairkTaggedSignedkWord32NoWriteBarrierOperator>,
    ) -> Self {
        Self { base: __optional_storage_base::<Ptr<Operator>, OptionalDestructBaseTrue<Ptr<Operator>>>::with_in_place_t_and_store_pairk_tagged_signedk_word32_no_write_barrier_operator(p1, p2) }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_taggedk_tagged_signed_no_write_barrier_operator(
        p1: in_place_t,
        p2: Ptr<StorePairkTaggedkTaggedSignedNoWriteBarrierOperator>,
    ) -> Self {
        Self { base: __optional_storage_base::<Ptr<Operator>, OptionalDestructBaseTrue<Ptr<Operator>>>::with_in_place_t_and_store_pairk_taggedk_tagged_signed_no_write_barrier_operator(p1, p2) }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_word32k_tagged_signed_no_write_barrier_operator(
        p1: in_place_t,
        p2: Ptr<StorePairkWord32kTaggedSignedNoWriteBarrierOperator>,
    ) -> Self {
        Self { base: __optional_storage_base::<Ptr<Operator>, OptionalDestructBaseTrue<Ptr<Operator>>>::with_in_place_t_and_store_pairk_word32k_tagged_signed_no_write_barrier_operator(p1, p2) }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_taggedk_word32_no_write_barrier_operator(
        p1: in_place_t,
        p2: Ptr<StorePairkTaggedkWord32NoWriteBarrierOperator>,
    ) -> Self {
        Self { base: __optional_storage_base::<Ptr<Operator>, OptionalDestructBaseTrue<Ptr<Operator>>>::with_in_place_t_and_store_pairk_taggedk_word32_no_write_barrier_operator(p1, p2) }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_tagged_pointerk_compressed_pointer_no_write_barrier_operator(
        p1: in_place_t,
        p2: Ptr<StorePairkTaggedPointerkCompressedPointerNoWriteBarrierOperator>,
    ) -> Self {
        Self { base: __optional_storage_base::<Ptr<Operator>, OptionalDestructBaseTrue<Ptr<Operator>>>::with_in_place_t_and_store_pairk_tagged_pointerk_compressed_pointer_no_write_barrier_operator(p1, p2) }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_word64k_word64_no_write_barrier_operator(
        p1: in_place_t,
        p2: Ptr<StorePairkWord64kWord64NoWriteBarrierOperator>,
    ) -> Self {
        Self { base: __optional_storage_base::<Ptr<Operator>, OptionalDestructBaseTrue<Ptr<Operator>>>::with_in_place_t_and_store_pairk_word64k_word64_no_write_barrier_operator(p1, p2) }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_word32k_tagged_no_write_barrier_operator(
        p1: in_place_t,
        p2: Ptr<StorePairkWord32kTaggedNoWriteBarrierOperator>,
    ) -> Self {
        Self { base: __optional_storage_base::<Ptr<Operator>, OptionalDestructBaseTrue<Ptr<Operator>>>::with_in_place_t_and_store_pairk_word32k_tagged_no_write_barrier_operator(p1, p2) }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_compressedk_tagged_pointer_no_write_barrier_operator(
        p1: in_place_t,
        p2: Ptr<StorePairkCompressedkTaggedPointerNoWriteBarrierOperator>,
    ) -> Self {
        Self { base: __optional_storage_base::<Ptr<Operator>, OptionalDestructBaseTrue<Ptr<Operator>>>::with_in_place_t_and_store_pairk_compressedk_tagged_pointer_no_write_barrier_operator(p1, p2) }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_tagged_signedk_compressed_pointer_no_write_barrier_operator(
        p1: in_place_t,
        p2: Ptr<StorePairkTaggedSignedkCompressedPointerNoWriteBarrierOperator>,
    ) -> Self {
        Self { base: __optional_storage_base::<Ptr<Operator>, OptionalDestructBaseTrue<Ptr<Operator>>>::with_in_place_t_and_store_pairk_tagged_signedk_compressed_pointer_no_write_barrier_operator(p1, p2) }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_word32k_word32_no_write_barrier_operator(
        p1: in_place_t,
        p2: Ptr<StorePairkWord32kWord32NoWriteBarrierOperator>,
    ) -> Self {
        Self { base: __optional_storage_base::<Ptr<Operator>, OptionalDestructBaseTrue<Ptr<Operator>>>::with_in_place_t_and_store_pairk_word32k_word32_no_write_barrier_operator(p1, p2) }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_compressedk_tagged_signed_no_write_barrier_operator(
        p1: in_place_t,
        p2: Ptr<StorePairkCompressedkTaggedSignedNoWriteBarrierOperator>,
    ) -> Self {
        Self { base: __optional_storage_base::<Ptr<Operator>, OptionalDestructBaseTrue<Ptr<Operator>>>::with_in_place_t_and_store_pairk_compressedk_tagged_signed_no_write_barrier_operator(p1, p2) }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_tagged_pointerk_word32_no_write_barrier_operator(
        p1: in_place_t,
        p2: Ptr<StorePairkTaggedPointerkWord32NoWriteBarrierOperator>,
    ) -> Self {
        Self { base: __optional_storage_base::<Ptr<Operator>, OptionalDestructBaseTrue<Ptr<Operator>>>::with_in_place_t_and_store_pairk_tagged_pointerk_word32_no_write_barrier_operator(p1, p2) }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_tagged_pointerk_tagged_no_write_barrier_operator(
        p1: in_place_t,
        p2: Ptr<StorePairkTaggedPointerkTaggedNoWriteBarrierOperator>,
    ) -> Self {
        Self { base: __optional_storage_base::<Ptr<Operator>, OptionalDestructBaseTrue<Ptr<Operator>>>::with_in_place_t_and_store_pairk_tagged_pointerk_tagged_no_write_barrier_operator(p1, p2) }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_compressedk_word32_no_write_barrier_operator(
        p1: in_place_t,
        p2: Ptr<StorePairkCompressedkWord32NoWriteBarrierOperator>,
    ) -> Self {
        Self { base: __optional_storage_base::<Ptr<Operator>, OptionalDestructBaseTrue<Ptr<Operator>>>::with_in_place_t_and_store_pairk_compressedk_word32_no_write_barrier_operator(p1, p2) }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_tagged_pointerk_tagged_signed_no_write_barrier_operator(
        p1: in_place_t,
        p2: Ptr<StorePairkTaggedPointerkTaggedSignedNoWriteBarrierOperator>,
    ) -> Self {
        Self { base: __optional_storage_base::<Ptr<Operator>, OptionalDestructBaseTrue<Ptr<Operator>>>::with_in_place_t_and_store_pairk_tagged_pointerk_tagged_signed_no_write_barrier_operator(p1, p2) }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_compressed_pointerk_tagged_pointer_no_write_barrier_operator(
        p1: in_place_t,
        p2: Ptr<StorePairkCompressedPointerkTaggedPointerNoWriteBarrierOperator>,
    ) -> Self {
        Self { base: __optional_storage_base::<Ptr<Operator>, OptionalDestructBaseTrue<Ptr<Operator>>>::with_in_place_t_and_store_pairk_compressed_pointerk_tagged_pointer_no_write_barrier_operator(p1, p2) }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_tagged_signedk_compressed_no_write_barrier_operator(
        p1: in_place_t,
        p2: Ptr<StorePairkTaggedSignedkCompressedNoWriteBarrierOperator>,
    ) -> Self {
        Self { base: __optional_storage_base::<Ptr<Operator>, OptionalDestructBaseTrue<Ptr<Operator>>>::with_in_place_t_and_store_pairk_tagged_signedk_compressed_no_write_barrier_operator(p1, p2) }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_word32k_compressed_no_write_barrier_operator(
        p1: in_place_t,
        p2: Ptr<StorePairkWord32kCompressedNoWriteBarrierOperator>,
    ) -> Self {
        Self { base: __optional_storage_base::<Ptr<Operator>, OptionalDestructBaseTrue<Ptr<Operator>>>::with_in_place_t_and_store_pairk_word32k_compressed_no_write_barrier_operator(p1, p2) }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_tagged_signedk_tagged_no_write_barrier_operator(
        p1: in_place_t,
        p2: Ptr<StorePairkTaggedSignedkTaggedNoWriteBarrierOperator>,
    ) -> Self {
        Self { base: __optional_storage_base::<Ptr<Operator>, OptionalDestructBaseTrue<Ptr<Operator>>>::with_in_place_t_and_store_pairk_tagged_signedk_tagged_no_write_barrier_operator(p1, p2) }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_taggedk_tagged_pointer_no_write_barrier_operator(
        p1: in_place_t,
        p2: Ptr<StorePairkTaggedkTaggedPointerNoWriteBarrierOperator>,
    ) -> Self {
        Self { base: __optional_storage_base::<Ptr<Operator>, OptionalDestructBaseTrue<Ptr<Operator>>>::with_in_place_t_and_store_pairk_taggedk_tagged_pointer_no_write_barrier_operator(p1, p2) }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_tagged_pointerk_tagged_pointer_no_write_barrier_operator(
        p1: in_place_t,
        p2: Ptr<StorePairkTaggedPointerkTaggedPointerNoWriteBarrierOperator>,
    ) -> Self {
        Self { base: __optional_storage_base::<Ptr<Operator>, OptionalDestructBaseTrue<Ptr<Operator>>>::with_in_place_t_and_store_pairk_tagged_pointerk_tagged_pointer_no_write_barrier_operator(p1, p2) }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_taggedk_compressed_no_write_barrier_operator(
        p1: in_place_t,
        p2: Ptr<StorePairkTaggedkCompressedNoWriteBarrierOperator>,
    ) -> Self {
        Self { base: __optional_storage_base::<Ptr<Operator>, OptionalDestructBaseTrue<Ptr<Operator>>>::with_in_place_t_and_store_pairk_taggedk_compressed_no_write_barrier_operator(p1, p2) }
    }
}

impl __optional_copy_base<EmbedderStackState> {
    #[inline]
    pub unsafe fn new_embedder_stack_state() -> Self {
        Self { base: __optional_storage_base::<EmbedderStackState, OptionalDestructBaseTrue<EmbedderStackState>>::new_embedder_stack_state() }
    }
}

impl __optional_copy_base<CollectionType> {
    #[inline]
    pub unsafe fn new_collection_type() -> Self {
        Self {
            base:
                __optional_storage_base::<CollectionType, OptionalDestructBaseTrue<CollectionType>>::new_collection_type(
                ),
        }
    }
}

impl __optional_copy_base<f64> {
    #[inline]
    pub unsafe fn new_f64() -> Self {
        Self { base: __optional_storage_base::<f64, OptionalDestructBaseTrue<f64>>::new_f64() }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and__i32(p1: in_place_t, p2: i32) -> Self {
        Self {
            base: __optional_storage_base::<f64, OptionalDestructBaseTrue<f64>>::with_in_place_t_and__i32_move(p1, p2),
        }
    }
}

impl __optional_copy_base<f32> {
    #[inline]
    pub unsafe fn new_f32() -> Self {
        Self { base: __optional_storage_base::<f32, OptionalDestructBaseTrue<f32>>::new_f32() }
    }
}

impl __optional_copy_base<SlotCallbackResult> {
    #[inline]
    pub unsafe fn new_slot_callback_result() -> Self {
        Self { base: __optional_storage_base::<SlotCallbackResult, OptionalDestructBaseTrue<SlotCallbackResult>>::new_slot_callback_result() }
    }
}

impl __optional_copy_base<i32> {
    #[inline]
    pub unsafe fn with_in_place_t_and__u32(p1: in_place_t, p2: u32) -> Self {
        Self { base: __optional_storage_base::<i32, OptionalDestructBaseTrue<i32>>::with_in_place_t_and__u32(p1, p2) }
    }
}

impl __optional_copy_base<isize> {
    #[inline]
    pub unsafe fn new_isize() -> Self {
        Self { base: __optional_storage_base::<isize, OptionalDestructBaseTrue<isize>>::new_isize() }
    }
}

impl __optional_copy_base<optional_2<usize>> {
    #[inline]
    pub unsafe fn with_in_place_t_and__in_place_t_usize(p1: in_place_t, p2: usize) -> Self {
        Self { base: OptionalStorageBaseUsizeOptional::with_in_place_t_and__in_place_t_usize(p1, p2) }
    }
}

impl __optional_copy_base<u32> {
    #[inline]
    pub unsafe fn with_in_place_t_and__i32(p1: in_place_t, p2: i32) -> Self {
        Self {
            base: __optional_storage_base::<u32, OptionalDestructBaseTrue<u32>>::with_in_place_t_and__i32_move(p1, p2),
        }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and__usize(p1: in_place_t, p2: usize) -> Self {
        Self { base: __optional_storage_base::<u32, OptionalDestructBaseTrue<u32>>::with_in_place_t_and__usize(p1, p2) }
    }
}

impl __optional_copy_base<usize> {
    #[inline]
    pub unsafe fn with_in_place_t_and__f64(p1: in_place_t, p2: f64) -> Self {
        Self {
            base: __optional_storage_base::<usize, OptionalDestructBaseTrue<usize>>::with_in_place_t_and__f64(p1, p2),
        }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and__isize(p1: in_place_t, p2: isize) -> Self {
        Self {
            base: __optional_storage_base::<usize, OptionalDestructBaseTrue<usize>>::with_in_place_t_and__isize(p1, p2),
        }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and__u32(p1: in_place_t, p2: u32) -> Self {
        Self {
            base: __optional_storage_base::<usize, OptionalDestructBaseTrue<usize>>::with_in_place_t_and__u32(p1, p2),
        }
    }
}

impl __optional_copy_base<IsolatePriority> {
    #[inline]
    pub unsafe fn new_isolate_priority() -> Self {
        Self { base: __optional_storage_base::<IsolatePriority, OptionalDestructBaseTrue<IsolatePriority>>::new_isolate_priority() }
    }
}

impl __optional_copy_base<CompatibilityCheckResult> {
    #[inline]
    pub unsafe fn new_compatibility_check_result() -> Self {
        Self { base: __optional_storage_base::<CompatibilityCheckResult, OptionalDestructBaseTrue<CompatibilityCheckResult>>::new_compatibility_check_result() }
    }
}

impl __optional_copy_base<AllocationSpace> {
    #[inline]
    pub unsafe fn new_allocation_space() -> Self {
        Self { base: __optional_storage_base::<AllocationSpace, OptionalDestructBaseTrue<AllocationSpace>>::new_allocation_space() }
    }
}

impl __optional_copy_base<AllocationType> {
    #[inline]
    pub unsafe fn new_allocation_type() -> Self {
        Self {
            base:
                __optional_storage_base::<AllocationType, OptionalDestructBaseTrue<AllocationType>>::new_allocation_type(
                ),
        }
    }
}

impl __optional_copy_base<BailoutReason> {
    #[inline]
    pub unsafe fn new_bailout_reason() -> Self {
        Self {
            base: __optional_storage_base::<BailoutReason, OptionalDestructBaseTrue<BailoutReason>>::new_bailout_reason(
            ),
        }
    }
}

impl __optional_copy_base<CodeKind> {
    #[inline]
    pub unsafe fn new_code_kind() -> Self {
        Self { base: __optional_storage_base::<CodeKind, OptionalDestructBaseTrue<CodeKind>>::new_code_kind() }
    }
}

impl __optional_copy_base<CpuFeature> {
    #[inline]
    pub unsafe fn new_cpu_feature() -> Self {
        Self { base: __optional_storage_base::<CpuFeature, OptionalDestructBaseTrue<CpuFeature>>::new_cpu_feature() }
    }
}

impl __optional_copy_base<ElementsKind> {
    #[inline]
    pub unsafe fn new_elements_kind() -> Self {
        Self {
            base: __optional_storage_base::<ElementsKind, OptionalDestructBaseTrue<ElementsKind>>::new_elements_kind(),
        }
    }
}

impl __optional_copy_base<EmbedderStackStateOrigin> {
    #[inline]
    pub unsafe fn new_embedder_stack_state_origin() -> Self {
        Self { base: __optional_storage_base::<EmbedderStackStateOrigin, OptionalDestructBaseTrue<EmbedderStackStateOrigin>>::new_embedder_stack_state_origin() }
    }
}

impl __optional_copy_base<GarbageCollector> {
    #[inline]
    pub unsafe fn new_garbage_collector() -> Self {
        Self { base: __optional_storage_base::<GarbageCollector, OptionalDestructBaseTrue<GarbageCollector>>::new_garbage_collector() }
    }
}

impl __optional_copy_base<HeapEntryType> {
    #[inline]
    pub unsafe fn new_heap_entry_type() -> Self {
        Self {
            base:
                __optional_storage_base::<HeapEntryType, OptionalDestructBaseTrue<HeapEntryType>>::new_heap_entry_type(),
        }
    }
}

impl __optional_copy_base<WorklistTarget> {
    #[inline]
    pub unsafe fn new_worklist_target() -> Self {
        Self {
            base:
                __optional_storage_base::<WorklistTarget, OptionalDestructBaseTrue<WorklistTarget>>::new_worklist_target(
                ),
        }
    }
}

impl __optional_copy_base<MaybeDirectHandle<Object>> {
    #[inline]
    pub unsafe fn with_in_place_t_and_in_place_t_seq_one_byte_string(
        p1: in_place_t,
        p2: DirectHandle<SeqOneByteString>,
    ) -> Self {
        Self {
            base: OptionalStorageBaseObjectMaybeDirectHandle::with_in_place_t_and_in_place_t_seq_one_byte_string(
                p1, p2,
            ),
        }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_in_place_t_seq_two_byte_string(
        p1: in_place_t,
        p2: DirectHandle<SeqTwoByteString>,
    ) -> Self {
        Self {
            base: OptionalStorageBaseObjectMaybeDirectHandle::with_in_place_t_and_in_place_t_seq_two_byte_string(
                p1, p2,
            ),
        }
    }
}

impl __optional_copy_base<MessageTemplate> {
    #[inline]
    pub unsafe fn new_message_template() -> Self {
        Self { base: __optional_storage_base::<MessageTemplate, OptionalDestructBaseTrue<MessageTemplate>>::new_message_template() }
    }
}

impl __optional_copy_base<DisallowGarbageCollection> {
    #[inline]
    pub unsafe fn with_in_place_t(p1: in_place_t) -> Self {
        Self {
            base: __optional_storage_base::<
                DisallowGarbageCollection,
                OptionalDestructBaseTrue<DisallowGarbageCollection>,
            >::with_in_place_t(p1),
        }
    }
}

impl __optional_copy_base<RootIndex> {
    #[inline]
    pub unsafe fn new_root_index() -> Self {
        Self { base: __optional_storage_base::<RootIndex, OptionalDestructBaseTrue<RootIndex>>::new_root_index() }
    }
}

impl __optional_copy_base<FunctionId> {
    #[inline]
    pub unsafe fn new_function_id() -> Self {
        Self { base: __optional_storage_base::<FunctionId, OptionalDestructBaseTrue<FunctionId>>::new_function_id() }
    }
}

impl __optional_copy_base<Ptr<VariableProxy>> {
    #[inline]
    pub unsafe fn with_in_place_t_and_ptrrtcvoid(p1: in_place_t, p2: Ptr<Ptr<rt::c_void>>) -> Self {
        Self { base: __optional_storage_base::<Ptr<VariableProxy>, OptionalDestructBaseTrue<Ptr<VariableProxy>>>::with_in_place_t_and_ptrrtcvoid(p1, p2) }
    }
}

impl __optional_copy_base<FlagsCondition> {
    #[inline]
    pub unsafe fn new_flags_condition() -> Self {
        Self {
            base:
                __optional_storage_base::<FlagsCondition, OptionalDestructBaseTrue<FlagsCondition>>::new_flags_condition(
                ),
        }
    }
}

impl __optional_copy_base<types::Type> {
    #[inline]
    pub unsafe fn with_in_place_t_and_float64_type(p1: in_place_t, p2: Ptr<Float64Type>) -> Self {
        Self { base: __optional_storage_base::<types::Type, OptionalDestructBaseTrue<types::Type>>::with_in_place_t_and_float64_type(p1, p2) }
    }
}

impl __optional_copy_base<Bytecode> {
    #[inline]
    pub unsafe fn new_bytecode() -> Self {
        Self { base: __optional_storage_base::<Bytecode, OptionalDestructBaseTrue<Bytecode>>::new_bytecode() }
    }
}

impl __optional_copy_base<MaglevPhase> {
    #[inline]
    pub unsafe fn new_maglev_phase() -> Self {
        Self { base: __optional_storage_base::<MaglevPhase, OptionalDestructBaseTrue<MaglevPhase>>::new_maglev_phase() }
    }
}

impl __optional_copy_base<ProcessResult> {
    #[inline]
    pub unsafe fn new_process_result() -> Self {
        Self {
            base: __optional_storage_base::<ProcessResult, OptionalDestructBaseTrue<ProcessResult>>::new_process_result(
            ),
        }
    }
}

impl __optional_copy_base<Ptr<ValueNode>> {
    #[inline]
    pub unsafe fn with_in_place_t_and_float64_constant(p1: in_place_t, p2: Ptr<Float64Constant>) -> Self {
        Self { base: __optional_storage_base::<Ptr<ValueNode>, OptionalDestructBaseTrue<Ptr<ValueNode>>>::with_in_place_t_and_float64_constant(p1, p2) }
    }
}

impl __optional_copy_base<regexp_bytecodes::Bytecode> {
    #[inline]
    pub unsafe fn new_bytecode() -> Self {
        Self {
            base: __optional_storage_base::<
                regexp_bytecodes::Bytecode,
                OptionalDestructBaseTrue<regexp_bytecodes::Bytecode>,
            >::new_bytecode(),
        }
    }
}

impl __optional_copy_base<AddressType> {
    #[inline]
    pub unsafe fn new_address_type() -> Self {
        Self { base: __optional_storage_base::<AddressType, OptionalDestructBaseTrue<AddressType>>::new_address_type() }
    }
}

impl __optional_copy_base<ModuleWireBytes> {
    #[inline]
    pub unsafe fn with_in_place_t_and__u8(p1: in_place_t, p2: span<u8>) -> Self {
        Self { base: __optional_storage_base::<ModuleWireBytes, OptionalDestructBaseTrue<ModuleWireBytes>>::with_in_place_t_and__u8(p1, p2) }
    }
}

impl __optional_copy_base<ValueKind> {
    #[inline]
    pub unsafe fn new_value_kind() -> Self {
        Self { base: __optional_storage_base::<ValueKind, OptionalDestructBaseTrue<ValueKind>>::new_value_kind() }
    }
}

impl __optional_copy_base<ValueType> {
    #[inline]
    pub unsafe fn with_in_place_t_and_independent_heap_type(p1: in_place_t, p2: IndependentHeapType) -> Self {
        Self { base: __optional_storage_base::<ValueType, OptionalDestructBaseTrue<ValueType>>::with_in_place_t_and_independent_heap_type(p1, p2) }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_independent_value_type(p1: in_place_t, p2: IndependentValueType) -> Self {
        Self { base: __optional_storage_base::<ValueType, OptionalDestructBaseTrue<ValueType>>::with_in_place_t_and_independent_value_type(p1, p2) }
    }
}

impl OptionalCopyBaseFalse<CheckedAllocationSampler, __optional_destruct_base<CheckedAllocationSampler>> {
    #[inline]
    pub unsafe fn with_in_place_t_heap_base(p1: in_place_t, p2: Ptr<HeapBase>, p3: Ptr<AllocationSampler>) -> Self {
        Self { base: __optional_storage_base::<CheckedAllocationSampler, __optional_destruct_base<CheckedAllocationSampler>>::with_in_place_t_and_heap_base(p1, p2, p3), _of: PhantomData }
    }
}

impl OptionalCopyBaseJitPageReference {
    #[inline]
    pub unsafe fn with_in_place_t_jit_page_reference(
        p1: in_place_t,
        p2: Ptr<pair<JitPageReference, JitPageReference>>,
    ) -> Self {
        Self {
            base: OptionalStorageBaseJitPageReference::with_in_place_t_and_jit_page_reference(p1, p2),
            _of: PhantomData,
        }
    }
}

impl OptionalCopyBaseNativeModule {
    #[inline]
    pub unsafe fn with_in_place_t_native_module(p1: in_place_t, p2: shared_ptr<NativeModule>) -> Self {
        Self {
            base: OptionalStorageBaseNativeModule::with_in_place_t_and_in_place_t_native_module(p1, p2),
            _of: PhantomData,
        }
    }
}

impl OptionalCopyBaseFalse<RwxMemoryWriteScope, __optional_destruct_base<RwxMemoryWriteScope>> {
    #[inline]
    pub unsafe fn with_in_place_t_rwx_memory_write_scope(p1: in_place_t, p2: Ptr<[i8; 22]>) -> Self {
        Self { base: __optional_storage_base::<RwxMemoryWriteScope, __optional_destruct_base<RwxMemoryWriteScope>>::with_in_place_t_and__i8_array(p1, p2), _of: PhantomData }
    }
}

impl OptionalCopyBaseFalse<String16, __optional_destruct_base<String16>> {
    #[inline]
    pub unsafe fn with_in_place_t_string16(p1: in_place_t, p2: Ptr<String16>) -> Self {
        Self {
            base: __optional_storage_base::<String16, __optional_destruct_base<String16>>::with_in_place_t_and_string16(
                p1, p2,
            ),
            _of: PhantomData,
        }
    }
}

impl OptionalMoveBaseTrue<bool, __optional_copy_base<bool>> {
    #[inline]
    pub unsafe fn with_in_place_t_and__bool_ptr(p1: in_place_t, p2: Ptr<bool>) -> Self {
        Self { base: __optional_copy_base::<bool>::with_in_place_t_and__bool_ptr(p1, p2), _of: PhantomData }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and__i32(p1: in_place_t, p2: i32) -> Self {
        Self { base: __optional_copy_base::<bool>::with_in_place_t_and__i32(p1, p2), _of: PhantomData }
    }

    #[inline]
    pub unsafe fn new_bool() -> Self { Self { base: __optional_copy_base::<bool>::new_bool(), _of: PhantomData } }
}

impl OptionalMoveBaseTrue<Ptr<Operator>, __optional_copy_base<Ptr<Operator>>> {
    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_compressed_pointerk_compressed_no_write_barrier_operator(
        p1: in_place_t,
        p2: Ptr<StorePairkCompressedPointerkCompressedNoWriteBarrierOperator>,
    ) -> Self {
        Self { base: __optional_copy_base::<Ptr<Operator>>::with_in_place_t_and_store_pairk_compressed_pointerk_compressed_no_write_barrier_operator(p1, p2), _of: PhantomData }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_compressedk_compressed_no_write_barrier_operator(
        p1: in_place_t,
        p2: Ptr<StorePairkCompressedkCompressedNoWriteBarrierOperator>,
    ) -> Self {
        Self { base: __optional_copy_base::<Ptr<Operator>>::with_in_place_t_and_store_pairk_compressedk_compressed_no_write_barrier_operator(p1, p2), _of: PhantomData }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_compressed_pointerk_tagged_no_write_barrier_operator(
        p1: in_place_t,
        p2: Ptr<StorePairkCompressedPointerkTaggedNoWriteBarrierOperator>,
    ) -> Self {
        Self { base: __optional_copy_base::<Ptr<Operator>>::with_in_place_t_and_store_pairk_compressed_pointerk_tagged_no_write_barrier_operator(p1, p2), _of: PhantomData }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_word32k_tagged_pointer_no_write_barrier_operator(
        p1: in_place_t,
        p2: Ptr<StorePairkWord32kTaggedPointerNoWriteBarrierOperator>,
    ) -> Self {
        Self { base: __optional_copy_base::<Ptr<Operator>>::with_in_place_t_and_store_pairk_word32k_tagged_pointer_no_write_barrier_operator(p1, p2), _of: PhantomData }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_taggedk_tagged_no_write_barrier_operator(
        p1: in_place_t,
        p2: Ptr<StorePairkTaggedkTaggedNoWriteBarrierOperator>,
    ) -> Self {
        Self { base: __optional_copy_base::<Ptr<Operator>>::with_in_place_t_and_store_pairk_taggedk_tagged_no_write_barrier_operator(p1, p2), _of: PhantomData }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_compressed_pointerk_compressed_pointer_no_write_barrier_operator(
        p1: in_place_t,
        p2: Ptr<StorePairkCompressedPointerkCompressedPointerNoWriteBarrierOperator>,
    ) -> Self {
        Self { base: __optional_copy_base::<Ptr<Operator>>::with_in_place_t_and_store_pairk_compressed_pointerk_compressed_pointer_no_write_barrier_operator(p1, p2), _of: PhantomData }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_tagged_pointerk_compressed_no_write_barrier_operator(
        p1: in_place_t,
        p2: Ptr<StorePairkTaggedPointerkCompressedNoWriteBarrierOperator>,
    ) -> Self {
        Self { base: __optional_copy_base::<Ptr<Operator>>::with_in_place_t_and_store_pairk_tagged_pointerk_compressed_no_write_barrier_operator(p1, p2), _of: PhantomData }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_compressed_pointerk_tagged_signed_no_write_barrier_operator(
        p1: in_place_t,
        p2: Ptr<StorePairkCompressedPointerkTaggedSignedNoWriteBarrierOperator>,
    ) -> Self {
        Self { base: __optional_copy_base::<Ptr<Operator>>::with_in_place_t_and_store_pairk_compressed_pointerk_tagged_signed_no_write_barrier_operator(p1, p2), _of: PhantomData }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_compressedk_tagged_no_write_barrier_operator(
        p1: in_place_t,
        p2: Ptr<StorePairkCompressedkTaggedNoWriteBarrierOperator>,
    ) -> Self {
        Self { base: __optional_copy_base::<Ptr<Operator>>::with_in_place_t_and_store_pairk_compressedk_tagged_no_write_barrier_operator(p1, p2), _of: PhantomData }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_compressed_pointerk_word32_no_write_barrier_operator(
        p1: in_place_t,
        p2: Ptr<StorePairkCompressedPointerkWord32NoWriteBarrierOperator>,
    ) -> Self {
        Self { base: __optional_copy_base::<Ptr<Operator>>::with_in_place_t_and_store_pairk_compressed_pointerk_word32_no_write_barrier_operator(p1, p2), _of: PhantomData }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_compressedk_compressed_pointer_no_write_barrier_operator(
        p1: in_place_t,
        p2: Ptr<StorePairkCompressedkCompressedPointerNoWriteBarrierOperator>,
    ) -> Self {
        Self { base: __optional_copy_base::<Ptr<Operator>>::with_in_place_t_and_store_pairk_compressedk_compressed_pointer_no_write_barrier_operator(p1, p2), _of: PhantomData }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_tagged_signedk_tagged_pointer_no_write_barrier_operator(
        p1: in_place_t,
        p2: Ptr<StorePairkTaggedSignedkTaggedPointerNoWriteBarrierOperator>,
    ) -> Self {
        Self { base: __optional_copy_base::<Ptr<Operator>>::with_in_place_t_and_store_pairk_tagged_signedk_tagged_pointer_no_write_barrier_operator(p1, p2), _of: PhantomData }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_taggedk_compressed_pointer_no_write_barrier_operator(
        p1: in_place_t,
        p2: Ptr<StorePairkTaggedkCompressedPointerNoWriteBarrierOperator>,
    ) -> Self {
        Self { base: __optional_copy_base::<Ptr<Operator>>::with_in_place_t_and_store_pairk_taggedk_compressed_pointer_no_write_barrier_operator(p1, p2), _of: PhantomData }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_tagged_signedk_tagged_signed_no_write_barrier_operator(
        p1: in_place_t,
        p2: Ptr<StorePairkTaggedSignedkTaggedSignedNoWriteBarrierOperator>,
    ) -> Self {
        Self { base: __optional_copy_base::<Ptr<Operator>>::with_in_place_t_and_store_pairk_tagged_signedk_tagged_signed_no_write_barrier_operator(p1, p2), _of: PhantomData }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_word32k_compressed_pointer_no_write_barrier_operator(
        p1: in_place_t,
        p2: Ptr<StorePairkWord32kCompressedPointerNoWriteBarrierOperator>,
    ) -> Self {
        Self { base: __optional_copy_base::<Ptr<Operator>>::with_in_place_t_and_store_pairk_word32k_compressed_pointer_no_write_barrier_operator(p1, p2), _of: PhantomData }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_tagged_signedk_word32_no_write_barrier_operator(
        p1: in_place_t,
        p2: Ptr<StorePairkTaggedSignedkWord32NoWriteBarrierOperator>,
    ) -> Self {
        Self { base: __optional_copy_base::<Ptr<Operator>>::with_in_place_t_and_store_pairk_tagged_signedk_word32_no_write_barrier_operator(p1, p2), _of: PhantomData }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_taggedk_tagged_signed_no_write_barrier_operator(
        p1: in_place_t,
        p2: Ptr<StorePairkTaggedkTaggedSignedNoWriteBarrierOperator>,
    ) -> Self {
        Self { base: __optional_copy_base::<Ptr<Operator>>::with_in_place_t_and_store_pairk_taggedk_tagged_signed_no_write_barrier_operator(p1, p2), _of: PhantomData }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_word32k_tagged_signed_no_write_barrier_operator(
        p1: in_place_t,
        p2: Ptr<StorePairkWord32kTaggedSignedNoWriteBarrierOperator>,
    ) -> Self {
        Self { base: __optional_copy_base::<Ptr<Operator>>::with_in_place_t_and_store_pairk_word32k_tagged_signed_no_write_barrier_operator(p1, p2), _of: PhantomData }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_taggedk_word32_no_write_barrier_operator(
        p1: in_place_t,
        p2: Ptr<StorePairkTaggedkWord32NoWriteBarrierOperator>,
    ) -> Self {
        Self { base: __optional_copy_base::<Ptr<Operator>>::with_in_place_t_and_store_pairk_taggedk_word32_no_write_barrier_operator(p1, p2), _of: PhantomData }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_tagged_pointerk_compressed_pointer_no_write_barrier_operator(
        p1: in_place_t,
        p2: Ptr<StorePairkTaggedPointerkCompressedPointerNoWriteBarrierOperator>,
    ) -> Self {
        Self { base: __optional_copy_base::<Ptr<Operator>>::with_in_place_t_and_store_pairk_tagged_pointerk_compressed_pointer_no_write_barrier_operator(p1, p2), _of: PhantomData }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_word64k_word64_no_write_barrier_operator(
        p1: in_place_t,
        p2: Ptr<StorePairkWord64kWord64NoWriteBarrierOperator>,
    ) -> Self {
        Self { base: __optional_copy_base::<Ptr<Operator>>::with_in_place_t_and_store_pairk_word64k_word64_no_write_barrier_operator(p1, p2), _of: PhantomData }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_word32k_tagged_no_write_barrier_operator(
        p1: in_place_t,
        p2: Ptr<StorePairkWord32kTaggedNoWriteBarrierOperator>,
    ) -> Self {
        Self { base: __optional_copy_base::<Ptr<Operator>>::with_in_place_t_and_store_pairk_word32k_tagged_no_write_barrier_operator(p1, p2), _of: PhantomData }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_compressedk_tagged_pointer_no_write_barrier_operator(
        p1: in_place_t,
        p2: Ptr<StorePairkCompressedkTaggedPointerNoWriteBarrierOperator>,
    ) -> Self {
        Self { base: __optional_copy_base::<Ptr<Operator>>::with_in_place_t_and_store_pairk_compressedk_tagged_pointer_no_write_barrier_operator(p1, p2), _of: PhantomData }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_tagged_signedk_compressed_pointer_no_write_barrier_operator(
        p1: in_place_t,
        p2: Ptr<StorePairkTaggedSignedkCompressedPointerNoWriteBarrierOperator>,
    ) -> Self {
        Self { base: __optional_copy_base::<Ptr<Operator>>::with_in_place_t_and_store_pairk_tagged_signedk_compressed_pointer_no_write_barrier_operator(p1, p2), _of: PhantomData }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_word32k_word32_no_write_barrier_operator(
        p1: in_place_t,
        p2: Ptr<StorePairkWord32kWord32NoWriteBarrierOperator>,
    ) -> Self {
        Self { base: __optional_copy_base::<Ptr<Operator>>::with_in_place_t_and_store_pairk_word32k_word32_no_write_barrier_operator(p1, p2), _of: PhantomData }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_compressedk_tagged_signed_no_write_barrier_operator(
        p1: in_place_t,
        p2: Ptr<StorePairkCompressedkTaggedSignedNoWriteBarrierOperator>,
    ) -> Self {
        Self { base: __optional_copy_base::<Ptr<Operator>>::with_in_place_t_and_store_pairk_compressedk_tagged_signed_no_write_barrier_operator(p1, p2), _of: PhantomData }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_tagged_pointerk_word32_no_write_barrier_operator(
        p1: in_place_t,
        p2: Ptr<StorePairkTaggedPointerkWord32NoWriteBarrierOperator>,
    ) -> Self {
        Self { base: __optional_copy_base::<Ptr<Operator>>::with_in_place_t_and_store_pairk_tagged_pointerk_word32_no_write_barrier_operator(p1, p2), _of: PhantomData }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_tagged_pointerk_tagged_no_write_barrier_operator(
        p1: in_place_t,
        p2: Ptr<StorePairkTaggedPointerkTaggedNoWriteBarrierOperator>,
    ) -> Self {
        Self { base: __optional_copy_base::<Ptr<Operator>>::with_in_place_t_and_store_pairk_tagged_pointerk_tagged_no_write_barrier_operator(p1, p2), _of: PhantomData }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_compressedk_word32_no_write_barrier_operator(
        p1: in_place_t,
        p2: Ptr<StorePairkCompressedkWord32NoWriteBarrierOperator>,
    ) -> Self {
        Self { base: __optional_copy_base::<Ptr<Operator>>::with_in_place_t_and_store_pairk_compressedk_word32_no_write_barrier_operator(p1, p2), _of: PhantomData }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_tagged_pointerk_tagged_signed_no_write_barrier_operator(
        p1: in_place_t,
        p2: Ptr<StorePairkTaggedPointerkTaggedSignedNoWriteBarrierOperator>,
    ) -> Self {
        Self { base: __optional_copy_base::<Ptr<Operator>>::with_in_place_t_and_store_pairk_tagged_pointerk_tagged_signed_no_write_barrier_operator(p1, p2), _of: PhantomData }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_compressed_pointerk_tagged_pointer_no_write_barrier_operator(
        p1: in_place_t,
        p2: Ptr<StorePairkCompressedPointerkTaggedPointerNoWriteBarrierOperator>,
    ) -> Self {
        Self { base: __optional_copy_base::<Ptr<Operator>>::with_in_place_t_and_store_pairk_compressed_pointerk_tagged_pointer_no_write_barrier_operator(p1, p2), _of: PhantomData }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_tagged_signedk_compressed_no_write_barrier_operator(
        p1: in_place_t,
        p2: Ptr<StorePairkTaggedSignedkCompressedNoWriteBarrierOperator>,
    ) -> Self {
        Self { base: __optional_copy_base::<Ptr<Operator>>::with_in_place_t_and_store_pairk_tagged_signedk_compressed_no_write_barrier_operator(p1, p2), _of: PhantomData }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_word32k_compressed_no_write_barrier_operator(
        p1: in_place_t,
        p2: Ptr<StorePairkWord32kCompressedNoWriteBarrierOperator>,
    ) -> Self {
        Self { base: __optional_copy_base::<Ptr<Operator>>::with_in_place_t_and_store_pairk_word32k_compressed_no_write_barrier_operator(p1, p2), _of: PhantomData }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_tagged_signedk_tagged_no_write_barrier_operator(
        p1: in_place_t,
        p2: Ptr<StorePairkTaggedSignedkTaggedNoWriteBarrierOperator>,
    ) -> Self {
        Self { base: __optional_copy_base::<Ptr<Operator>>::with_in_place_t_and_store_pairk_tagged_signedk_tagged_no_write_barrier_operator(p1, p2), _of: PhantomData }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_taggedk_tagged_pointer_no_write_barrier_operator(
        p1: in_place_t,
        p2: Ptr<StorePairkTaggedkTaggedPointerNoWriteBarrierOperator>,
    ) -> Self {
        Self { base: __optional_copy_base::<Ptr<Operator>>::with_in_place_t_and_store_pairk_taggedk_tagged_pointer_no_write_barrier_operator(p1, p2), _of: PhantomData }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_tagged_pointerk_tagged_pointer_no_write_barrier_operator(
        p1: in_place_t,
        p2: Ptr<StorePairkTaggedPointerkTaggedPointerNoWriteBarrierOperator>,
    ) -> Self {
        Self { base: __optional_copy_base::<Ptr<Operator>>::with_in_place_t_and_store_pairk_tagged_pointerk_tagged_pointer_no_write_barrier_operator(p1, p2), _of: PhantomData }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_taggedk_compressed_no_write_barrier_operator(
        p1: in_place_t,
        p2: Ptr<StorePairkTaggedkCompressedNoWriteBarrierOperator>,
    ) -> Self {
        Self { base: __optional_copy_base::<Ptr<Operator>>::with_in_place_t_and_store_pairk_taggedk_compressed_no_write_barrier_operator(p1, p2), _of: PhantomData }
    }
}

impl OptionalMoveBaseTrue<EmbedderStackState, __optional_copy_base<EmbedderStackState>> {
    #[inline]
    pub unsafe fn new_embedder_stack_state() -> Self {
        Self { base: __optional_copy_base::<EmbedderStackState>::new_embedder_stack_state(), _of: PhantomData }
    }
}

impl OptionalMoveBaseTrue<CollectionType, __optional_copy_base<CollectionType>> {
    #[inline]
    pub unsafe fn new_collection_type() -> Self {
        Self { base: __optional_copy_base::<CollectionType>::new_collection_type(), _of: PhantomData }
    }
}

impl OptionalMoveBaseTrue<f64, __optional_copy_base<f64>> {
    #[inline]
    pub unsafe fn with_in_place_t_and__i32(p1: in_place_t, p2: i32) -> Self {
        Self { base: __optional_copy_base::<f64>::with_in_place_t_and__i32(p1, p2), _of: PhantomData }
    }

    #[inline]
    pub unsafe fn new_f64() -> Self { Self { base: __optional_copy_base::<f64>::new_f64(), _of: PhantomData } }
}

impl OptionalMoveBaseTrue<f32, __optional_copy_base<f32>> {
    #[inline]
    pub unsafe fn new_f32() -> Self { Self { base: __optional_copy_base::<f32>::new_f32(), _of: PhantomData } }
}

impl OptionalMoveBaseTrue<SlotCallbackResult, __optional_copy_base<SlotCallbackResult>> {
    #[inline]
    pub unsafe fn new_slot_callback_result() -> Self {
        Self { base: __optional_copy_base::<SlotCallbackResult>::new_slot_callback_result(), _of: PhantomData }
    }
}

impl OptionalMoveBaseTrue<i32, __optional_copy_base<i32>> {
    #[inline]
    pub unsafe fn with_in_place_t_and__u32(p1: in_place_t, p2: u32) -> Self {
        Self { base: __optional_copy_base::<i32>::with_in_place_t_and__u32(p1, p2), _of: PhantomData }
    }
}

impl OptionalMoveBaseTrue<isize, __optional_copy_base<isize>> {
    #[inline]
    pub unsafe fn new_isize() -> Self { Self { base: __optional_copy_base::<isize>::new_isize(), _of: PhantomData } }
}

impl OptionalMoveBaseUsizeOptional {
    #[inline]
    pub unsafe fn with_in_place_t_and__in_place_t_usize(p1: in_place_t, p2: usize) -> Self {
        Self {
            base: __optional_copy_base::<optional_2<usize>>::with_in_place_t_and__in_place_t_usize(p1, p2),
            _of: PhantomData,
        }
    }
}

impl OptionalMoveBaseTrue<u32, __optional_copy_base<u32>> {
    #[inline]
    pub unsafe fn with_in_place_t_and__i32(p1: in_place_t, p2: i32) -> Self {
        Self { base: __optional_copy_base::<u32>::with_in_place_t_and__i32(p1, p2), _of: PhantomData }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and__usize(p1: in_place_t, p2: usize) -> Self {
        Self { base: __optional_copy_base::<u32>::with_in_place_t_and__usize(p1, p2), _of: PhantomData }
    }
}

impl OptionalMoveBaseTrue<usize, __optional_copy_base<usize>> {
    #[inline]
    pub unsafe fn with_in_place_t_and__f64(p1: in_place_t, p2: f64) -> Self {
        Self { base: __optional_copy_base::<usize>::with_in_place_t_and__f64(p1, p2), _of: PhantomData }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and__isize(p1: in_place_t, p2: isize) -> Self {
        Self { base: __optional_copy_base::<usize>::with_in_place_t_and__isize(p1, p2), _of: PhantomData }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and__u32(p1: in_place_t, p2: u32) -> Self {
        Self { base: __optional_copy_base::<usize>::with_in_place_t_and__u32(p1, p2), _of: PhantomData }
    }
}

impl OptionalMoveBaseTrue<IsolatePriority, __optional_copy_base<IsolatePriority>> {
    #[inline]
    pub unsafe fn new_isolate_priority() -> Self {
        Self { base: __optional_copy_base::<IsolatePriority>::new_isolate_priority(), _of: PhantomData }
    }
}

impl OptionalMoveBaseTrue<CompatibilityCheckResult, __optional_copy_base<CompatibilityCheckResult>> {
    #[inline]
    pub unsafe fn new_compatibility_check_result() -> Self {
        Self {
            base: __optional_copy_base::<CompatibilityCheckResult>::new_compatibility_check_result(),
            _of: PhantomData,
        }
    }
}

impl OptionalMoveBaseTrue<AllocationSpace, __optional_copy_base<AllocationSpace>> {
    #[inline]
    pub unsafe fn new_allocation_space() -> Self {
        Self { base: __optional_copy_base::<AllocationSpace>::new_allocation_space(), _of: PhantomData }
    }
}

impl OptionalMoveBaseTrue<AllocationType, __optional_copy_base<AllocationType>> {
    #[inline]
    pub unsafe fn new_allocation_type() -> Self {
        Self { base: __optional_copy_base::<AllocationType>::new_allocation_type(), _of: PhantomData }
    }
}

impl OptionalMoveBaseTrue<BailoutReason, __optional_copy_base<BailoutReason>> {
    #[inline]
    pub unsafe fn new_bailout_reason() -> Self {
        Self { base: __optional_copy_base::<BailoutReason>::new_bailout_reason(), _of: PhantomData }
    }
}

impl OptionalMoveBaseTrue<CodeKind, __optional_copy_base<CodeKind>> {
    #[inline]
    pub unsafe fn new_code_kind() -> Self {
        Self { base: __optional_copy_base::<CodeKind>::new_code_kind(), _of: PhantomData }
    }
}

impl OptionalMoveBaseTrue<CpuFeature, __optional_copy_base<CpuFeature>> {
    #[inline]
    pub unsafe fn new_cpu_feature() -> Self {
        Self { base: __optional_copy_base::<CpuFeature>::new_cpu_feature(), _of: PhantomData }
    }
}

impl OptionalMoveBaseTrue<ElementsKind, __optional_copy_base<ElementsKind>> {
    #[inline]
    pub unsafe fn new_elements_kind() -> Self {
        Self { base: __optional_copy_base::<ElementsKind>::new_elements_kind(), _of: PhantomData }
    }
}

impl OptionalMoveBaseTrue<EmbedderStackStateOrigin, __optional_copy_base<EmbedderStackStateOrigin>> {
    #[inline]
    pub unsafe fn new_embedder_stack_state_origin() -> Self {
        Self {
            base: __optional_copy_base::<EmbedderStackStateOrigin>::new_embedder_stack_state_origin(),
            _of: PhantomData,
        }
    }
}

impl OptionalMoveBaseTrue<GarbageCollector, __optional_copy_base<GarbageCollector>> {
    #[inline]
    pub unsafe fn new_garbage_collector() -> Self {
        Self { base: __optional_copy_base::<GarbageCollector>::new_garbage_collector(), _of: PhantomData }
    }
}

impl OptionalMoveBaseTrue<HeapEntryType, __optional_copy_base<HeapEntryType>> {
    #[inline]
    pub unsafe fn new_heap_entry_type() -> Self {
        Self { base: __optional_copy_base::<HeapEntryType>::new_heap_entry_type(), _of: PhantomData }
    }
}

impl OptionalMoveBaseTrue<WorklistTarget, __optional_copy_base<WorklistTarget>> {
    #[inline]
    pub unsafe fn new_worklist_target() -> Self {
        Self { base: __optional_copy_base::<WorklistTarget>::new_worklist_target(), _of: PhantomData }
    }
}

impl OptionalMoveBaseObjectMaybeDirectHandle {
    #[inline]
    pub unsafe fn with_in_place_t_and_in_place_t_seq_one_byte_string(
        p1: in_place_t,
        p2: DirectHandle<SeqOneByteString>,
    ) -> Self {
        Self {
            base: __optional_copy_base::<MaybeDirectHandle<Object>>::with_in_place_t_and_in_place_t_seq_one_byte_string(
                p1, p2,
            ),
            _of: PhantomData,
        }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_in_place_t_seq_two_byte_string(
        p1: in_place_t,
        p2: DirectHandle<SeqTwoByteString>,
    ) -> Self {
        Self {
            base: __optional_copy_base::<MaybeDirectHandle<Object>>::with_in_place_t_and_in_place_t_seq_two_byte_string(
                p1, p2,
            ),
            _of: PhantomData,
        }
    }
}

impl OptionalMoveBaseTrue<MessageTemplate, __optional_copy_base<MessageTemplate>> {
    #[inline]
    pub unsafe fn new_message_template() -> Self {
        Self { base: __optional_copy_base::<MessageTemplate>::new_message_template(), _of: PhantomData }
    }
}

impl OptionalMoveBaseTrue<DisallowGarbageCollection, __optional_copy_base<DisallowGarbageCollection>> {
    #[inline]
    pub unsafe fn with_in_place_t(p1: in_place_t) -> Self {
        Self { base: __optional_copy_base::<DisallowGarbageCollection>::with_in_place_t(p1), _of: PhantomData }
    }
}

impl OptionalMoveBaseTrue<RootIndex, __optional_copy_base<RootIndex>> {
    #[inline]
    pub unsafe fn new_root_index() -> Self {
        Self { base: __optional_copy_base::<RootIndex>::new_root_index(), _of: PhantomData }
    }
}

impl OptionalMoveBaseTrue<FunctionId, __optional_copy_base<FunctionId>> {
    #[inline]
    pub unsafe fn new_function_id() -> Self {
        Self { base: __optional_copy_base::<FunctionId>::new_function_id(), _of: PhantomData }
    }
}

impl OptionalMoveBaseTrue<Ptr<VariableProxy>, __optional_copy_base<Ptr<VariableProxy>>> {
    #[inline]
    pub unsafe fn with_in_place_t_and_ptrrtcvoid(p1: in_place_t, p2: Ptr<Ptr<rt::c_void>>) -> Self {
        Self {
            base: __optional_copy_base::<Ptr<VariableProxy>>::with_in_place_t_and_ptrrtcvoid(p1, p2),
            _of: PhantomData,
        }
    }
}

impl OptionalMoveBaseTrue<FlagsCondition, __optional_copy_base<FlagsCondition>> {
    #[inline]
    pub unsafe fn new_flags_condition() -> Self {
        Self { base: __optional_copy_base::<FlagsCondition>::new_flags_condition(), _of: PhantomData }
    }
}

impl OptionalMoveBaseTrue<types::Type, __optional_copy_base<types::Type>> {
    #[inline]
    pub unsafe fn with_in_place_t_and_float64_type(p1: in_place_t, p2: Ptr<Float64Type>) -> Self {
        Self { base: __optional_copy_base::<types::Type>::with_in_place_t_and_float64_type(p1, p2), _of: PhantomData }
    }
}

impl OptionalMoveBaseTrue<Bytecode, __optional_copy_base<Bytecode>> {
    #[inline]
    pub unsafe fn new_bytecode() -> Self {
        Self { base: __optional_copy_base::<Bytecode>::new_bytecode(), _of: PhantomData }
    }
}

impl OptionalMoveBaseTrue<MaglevPhase, __optional_copy_base<MaglevPhase>> {
    #[inline]
    pub unsafe fn new_maglev_phase() -> Self {
        Self { base: __optional_copy_base::<MaglevPhase>::new_maglev_phase(), _of: PhantomData }
    }
}

impl OptionalMoveBaseTrue<ProcessResult, __optional_copy_base<ProcessResult>> {
    #[inline]
    pub unsafe fn new_process_result() -> Self {
        Self { base: __optional_copy_base::<ProcessResult>::new_process_result(), _of: PhantomData }
    }
}

impl OptionalMoveBaseTrue<Ptr<ValueNode>, __optional_copy_base<Ptr<ValueNode>>> {
    #[inline]
    pub unsafe fn with_in_place_t_and_float64_constant(p1: in_place_t, p2: Ptr<Float64Constant>) -> Self {
        Self {
            base: __optional_copy_base::<Ptr<ValueNode>>::with_in_place_t_and_float64_constant(p1, p2),
            _of: PhantomData,
        }
    }
}

impl OptionalMoveBaseTrue<regexp_bytecodes::Bytecode, __optional_copy_base<regexp_bytecodes::Bytecode>> {
    #[inline]
    pub unsafe fn new_bytecode() -> Self {
        Self { base: __optional_copy_base::<regexp_bytecodes::Bytecode>::new_bytecode(), _of: PhantomData }
    }
}

impl OptionalMoveBaseTrue<AddressType, __optional_copy_base<AddressType>> {
    #[inline]
    pub unsafe fn new_address_type() -> Self {
        Self { base: __optional_copy_base::<AddressType>::new_address_type(), _of: PhantomData }
    }
}

impl OptionalMoveBaseTrue<ModuleWireBytes, __optional_copy_base<ModuleWireBytes>> {
    #[inline]
    pub unsafe fn with_in_place_t_and__u8(p1: in_place_t, p2: span<u8>) -> Self {
        Self { base: __optional_copy_base::<ModuleWireBytes>::with_in_place_t_and__u8(p1, p2), _of: PhantomData }
    }
}

impl OptionalMoveBaseTrue<ValueKind, __optional_copy_base<ValueKind>> {
    #[inline]
    pub unsafe fn new_value_kind() -> Self {
        Self { base: __optional_copy_base::<ValueKind>::new_value_kind(), _of: PhantomData }
    }
}

impl OptionalMoveBaseTrue<ValueType, __optional_copy_base<ValueType>> {
    #[inline]
    pub unsafe fn with_in_place_t_and_independent_heap_type(p1: in_place_t, p2: IndependentHeapType) -> Self {
        Self {
            base: __optional_copy_base::<ValueType>::with_in_place_t_and_independent_heap_type(p1, p2),
            _of: PhantomData,
        }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_independent_value_type(p1: in_place_t, p2: IndependentValueType) -> Self {
        Self {
            base: __optional_copy_base::<ValueType>::with_in_place_t_and_independent_value_type(p1, p2),
            _of: PhantomData,
        }
    }
}

impl __optional_move_base<CheckedAllocationSampler, __optional_destruct_base<CheckedAllocationSampler>> {
    #[inline]
    pub unsafe fn with_in_place_t_heap_base(p1: in_place_t, p2: Ptr<HeapBase>, p3: Ptr<AllocationSampler>) -> Self {
        Self { base: OptionalCopyBaseFalse::<CheckedAllocationSampler, __optional_destruct_base<CheckedAllocationSampler>>::with_in_place_t_heap_base(p1, p2, p3), _of: PhantomData }
    }
}

impl OptionalMoveBaseJitPageReference {
    #[inline]
    pub unsafe fn with_in_place_t_jit_page_reference(
        p1: in_place_t,
        p2: Ptr<pair<JitPageReference, JitPageReference>>,
    ) -> Self {
        Self { base: OptionalCopyBaseJitPageReference::with_in_place_t_jit_page_reference(p1, p2), _of: PhantomData }
    }
}

impl OptionalMoveBaseNativeModule {
    #[inline]
    pub unsafe fn with_in_place_t_native_module(p1: in_place_t, p2: shared_ptr<NativeModule>) -> Self {
        Self { base: OptionalCopyBaseNativeModule::with_in_place_t_native_module(p1, p2), _of: PhantomData }
    }
}

impl __optional_move_base<RwxMemoryWriteScope, __optional_destruct_base<RwxMemoryWriteScope>> {
    #[inline]
    pub unsafe fn with_in_place_t_rwx_memory_write_scope(p1: in_place_t, p2: Ptr<[i8; 22]>) -> Self {
        Self { base: OptionalCopyBaseFalse::<RwxMemoryWriteScope, __optional_destruct_base<RwxMemoryWriteScope>>::with_in_place_t_rwx_memory_write_scope(p1, p2), _of: PhantomData }
    }
}

impl __optional_move_base<String16, __optional_destruct_base<String16>> {
    #[inline]
    pub unsafe fn with_in_place_t_string16(p1: in_place_t, p2: Ptr<String16>) -> Self {
        Self {
            base: OptionalCopyBaseFalse::<String16, __optional_destruct_base<String16>>::with_in_place_t_string16(
                p1, p2,
            ),
            _of: PhantomData,
        }
    }
}

impl __optional_copy_assign_base<bool> {
    #[inline]
    pub unsafe fn new_bool() -> Self {
        Self { base: OptionalMoveBaseTrue::<bool, __optional_copy_base<bool>>::new_bool() }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and__bool_ptr(p1: in_place_t, p2: Ptr<bool>) -> Self {
        Self { base: OptionalMoveBaseTrue::<bool, __optional_copy_base<bool>>::with_in_place_t_and__bool_ptr(p1, p2) }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and__i32(p1: in_place_t, p2: i32) -> Self {
        Self { base: OptionalMoveBaseTrue::<bool, __optional_copy_base<bool>>::with_in_place_t_and__i32(p1, p2) }
    }
}

impl __optional_copy_assign_base<Ptr<Operator>> {
    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_compressed_pointerk_compressed_no_write_barrier_operator(
        p1: in_place_t,
        p2: Ptr<StorePairkCompressedPointerkCompressedNoWriteBarrierOperator>,
    ) -> Self {
        Self { base: OptionalMoveBaseTrue::<Ptr<Operator>, __optional_copy_base<Ptr<Operator>>>::with_in_place_t_and_store_pairk_compressed_pointerk_compressed_no_write_barrier_operator(p1, p2) }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_compressedk_compressed_no_write_barrier_operator(
        p1: in_place_t,
        p2: Ptr<StorePairkCompressedkCompressedNoWriteBarrierOperator>,
    ) -> Self {
        Self { base: OptionalMoveBaseTrue::<Ptr<Operator>, __optional_copy_base<Ptr<Operator>>>::with_in_place_t_and_store_pairk_compressedk_compressed_no_write_barrier_operator(p1, p2) }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_compressed_pointerk_tagged_no_write_barrier_operator(
        p1: in_place_t,
        p2: Ptr<StorePairkCompressedPointerkTaggedNoWriteBarrierOperator>,
    ) -> Self {
        Self { base: OptionalMoveBaseTrue::<Ptr<Operator>, __optional_copy_base<Ptr<Operator>>>::with_in_place_t_and_store_pairk_compressed_pointerk_tagged_no_write_barrier_operator(p1, p2) }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_word32k_tagged_pointer_no_write_barrier_operator(
        p1: in_place_t,
        p2: Ptr<StorePairkWord32kTaggedPointerNoWriteBarrierOperator>,
    ) -> Self {
        Self { base: OptionalMoveBaseTrue::<Ptr<Operator>, __optional_copy_base<Ptr<Operator>>>::with_in_place_t_and_store_pairk_word32k_tagged_pointer_no_write_barrier_operator(p1, p2) }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_taggedk_tagged_no_write_barrier_operator(
        p1: in_place_t,
        p2: Ptr<StorePairkTaggedkTaggedNoWriteBarrierOperator>,
    ) -> Self {
        Self { base: OptionalMoveBaseTrue::<Ptr<Operator>, __optional_copy_base<Ptr<Operator>>>::with_in_place_t_and_store_pairk_taggedk_tagged_no_write_barrier_operator(p1, p2) }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_compressed_pointerk_compressed_pointer_no_write_barrier_operator(
        p1: in_place_t,
        p2: Ptr<StorePairkCompressedPointerkCompressedPointerNoWriteBarrierOperator>,
    ) -> Self {
        Self { base: OptionalMoveBaseTrue::<Ptr<Operator>, __optional_copy_base<Ptr<Operator>>>::with_in_place_t_and_store_pairk_compressed_pointerk_compressed_pointer_no_write_barrier_operator(p1, p2) }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_tagged_pointerk_compressed_no_write_barrier_operator(
        p1: in_place_t,
        p2: Ptr<StorePairkTaggedPointerkCompressedNoWriteBarrierOperator>,
    ) -> Self {
        Self { base: OptionalMoveBaseTrue::<Ptr<Operator>, __optional_copy_base<Ptr<Operator>>>::with_in_place_t_and_store_pairk_tagged_pointerk_compressed_no_write_barrier_operator(p1, p2) }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_compressed_pointerk_tagged_signed_no_write_barrier_operator(
        p1: in_place_t,
        p2: Ptr<StorePairkCompressedPointerkTaggedSignedNoWriteBarrierOperator>,
    ) -> Self {
        Self { base: OptionalMoveBaseTrue::<Ptr<Operator>, __optional_copy_base<Ptr<Operator>>>::with_in_place_t_and_store_pairk_compressed_pointerk_tagged_signed_no_write_barrier_operator(p1, p2) }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_compressedk_tagged_no_write_barrier_operator(
        p1: in_place_t,
        p2: Ptr<StorePairkCompressedkTaggedNoWriteBarrierOperator>,
    ) -> Self {
        Self { base: OptionalMoveBaseTrue::<Ptr<Operator>, __optional_copy_base<Ptr<Operator>>>::with_in_place_t_and_store_pairk_compressedk_tagged_no_write_barrier_operator(p1, p2) }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_compressed_pointerk_word32_no_write_barrier_operator(
        p1: in_place_t,
        p2: Ptr<StorePairkCompressedPointerkWord32NoWriteBarrierOperator>,
    ) -> Self {
        Self { base: OptionalMoveBaseTrue::<Ptr<Operator>, __optional_copy_base<Ptr<Operator>>>::with_in_place_t_and_store_pairk_compressed_pointerk_word32_no_write_barrier_operator(p1, p2) }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_compressedk_compressed_pointer_no_write_barrier_operator(
        p1: in_place_t,
        p2: Ptr<StorePairkCompressedkCompressedPointerNoWriteBarrierOperator>,
    ) -> Self {
        Self { base: OptionalMoveBaseTrue::<Ptr<Operator>, __optional_copy_base<Ptr<Operator>>>::with_in_place_t_and_store_pairk_compressedk_compressed_pointer_no_write_barrier_operator(p1, p2) }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_tagged_signedk_tagged_pointer_no_write_barrier_operator(
        p1: in_place_t,
        p2: Ptr<StorePairkTaggedSignedkTaggedPointerNoWriteBarrierOperator>,
    ) -> Self {
        Self { base: OptionalMoveBaseTrue::<Ptr<Operator>, __optional_copy_base<Ptr<Operator>>>::with_in_place_t_and_store_pairk_tagged_signedk_tagged_pointer_no_write_barrier_operator(p1, p2) }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_taggedk_compressed_pointer_no_write_barrier_operator(
        p1: in_place_t,
        p2: Ptr<StorePairkTaggedkCompressedPointerNoWriteBarrierOperator>,
    ) -> Self {
        Self { base: OptionalMoveBaseTrue::<Ptr<Operator>, __optional_copy_base<Ptr<Operator>>>::with_in_place_t_and_store_pairk_taggedk_compressed_pointer_no_write_barrier_operator(p1, p2) }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_tagged_signedk_tagged_signed_no_write_barrier_operator(
        p1: in_place_t,
        p2: Ptr<StorePairkTaggedSignedkTaggedSignedNoWriteBarrierOperator>,
    ) -> Self {
        Self { base: OptionalMoveBaseTrue::<Ptr<Operator>, __optional_copy_base<Ptr<Operator>>>::with_in_place_t_and_store_pairk_tagged_signedk_tagged_signed_no_write_barrier_operator(p1, p2) }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_word32k_compressed_pointer_no_write_barrier_operator(
        p1: in_place_t,
        p2: Ptr<StorePairkWord32kCompressedPointerNoWriteBarrierOperator>,
    ) -> Self {
        Self { base: OptionalMoveBaseTrue::<Ptr<Operator>, __optional_copy_base<Ptr<Operator>>>::with_in_place_t_and_store_pairk_word32k_compressed_pointer_no_write_barrier_operator(p1, p2) }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_tagged_signedk_word32_no_write_barrier_operator(
        p1: in_place_t,
        p2: Ptr<StorePairkTaggedSignedkWord32NoWriteBarrierOperator>,
    ) -> Self {
        Self { base: OptionalMoveBaseTrue::<Ptr<Operator>, __optional_copy_base<Ptr<Operator>>>::with_in_place_t_and_store_pairk_tagged_signedk_word32_no_write_barrier_operator(p1, p2) }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_taggedk_tagged_signed_no_write_barrier_operator(
        p1: in_place_t,
        p2: Ptr<StorePairkTaggedkTaggedSignedNoWriteBarrierOperator>,
    ) -> Self {
        Self { base: OptionalMoveBaseTrue::<Ptr<Operator>, __optional_copy_base<Ptr<Operator>>>::with_in_place_t_and_store_pairk_taggedk_tagged_signed_no_write_barrier_operator(p1, p2) }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_word32k_tagged_signed_no_write_barrier_operator(
        p1: in_place_t,
        p2: Ptr<StorePairkWord32kTaggedSignedNoWriteBarrierOperator>,
    ) -> Self {
        Self { base: OptionalMoveBaseTrue::<Ptr<Operator>, __optional_copy_base<Ptr<Operator>>>::with_in_place_t_and_store_pairk_word32k_tagged_signed_no_write_barrier_operator(p1, p2) }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_taggedk_word32_no_write_barrier_operator(
        p1: in_place_t,
        p2: Ptr<StorePairkTaggedkWord32NoWriteBarrierOperator>,
    ) -> Self {
        Self { base: OptionalMoveBaseTrue::<Ptr<Operator>, __optional_copy_base<Ptr<Operator>>>::with_in_place_t_and_store_pairk_taggedk_word32_no_write_barrier_operator(p1, p2) }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_tagged_pointerk_compressed_pointer_no_write_barrier_operator(
        p1: in_place_t,
        p2: Ptr<StorePairkTaggedPointerkCompressedPointerNoWriteBarrierOperator>,
    ) -> Self {
        Self { base: OptionalMoveBaseTrue::<Ptr<Operator>, __optional_copy_base<Ptr<Operator>>>::with_in_place_t_and_store_pairk_tagged_pointerk_compressed_pointer_no_write_barrier_operator(p1, p2) }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_word64k_word64_no_write_barrier_operator(
        p1: in_place_t,
        p2: Ptr<StorePairkWord64kWord64NoWriteBarrierOperator>,
    ) -> Self {
        Self { base: OptionalMoveBaseTrue::<Ptr<Operator>, __optional_copy_base<Ptr<Operator>>>::with_in_place_t_and_store_pairk_word64k_word64_no_write_barrier_operator(p1, p2) }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_word32k_tagged_no_write_barrier_operator(
        p1: in_place_t,
        p2: Ptr<StorePairkWord32kTaggedNoWriteBarrierOperator>,
    ) -> Self {
        Self { base: OptionalMoveBaseTrue::<Ptr<Operator>, __optional_copy_base<Ptr<Operator>>>::with_in_place_t_and_store_pairk_word32k_tagged_no_write_barrier_operator(p1, p2) }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_compressedk_tagged_pointer_no_write_barrier_operator(
        p1: in_place_t,
        p2: Ptr<StorePairkCompressedkTaggedPointerNoWriteBarrierOperator>,
    ) -> Self {
        Self { base: OptionalMoveBaseTrue::<Ptr<Operator>, __optional_copy_base<Ptr<Operator>>>::with_in_place_t_and_store_pairk_compressedk_tagged_pointer_no_write_barrier_operator(p1, p2) }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_tagged_signedk_compressed_pointer_no_write_barrier_operator(
        p1: in_place_t,
        p2: Ptr<StorePairkTaggedSignedkCompressedPointerNoWriteBarrierOperator>,
    ) -> Self {
        Self { base: OptionalMoveBaseTrue::<Ptr<Operator>, __optional_copy_base<Ptr<Operator>>>::with_in_place_t_and_store_pairk_tagged_signedk_compressed_pointer_no_write_barrier_operator(p1, p2) }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_word32k_word32_no_write_barrier_operator(
        p1: in_place_t,
        p2: Ptr<StorePairkWord32kWord32NoWriteBarrierOperator>,
    ) -> Self {
        Self { base: OptionalMoveBaseTrue::<Ptr<Operator>, __optional_copy_base<Ptr<Operator>>>::with_in_place_t_and_store_pairk_word32k_word32_no_write_barrier_operator(p1, p2) }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_compressedk_tagged_signed_no_write_barrier_operator(
        p1: in_place_t,
        p2: Ptr<StorePairkCompressedkTaggedSignedNoWriteBarrierOperator>,
    ) -> Self {
        Self { base: OptionalMoveBaseTrue::<Ptr<Operator>, __optional_copy_base<Ptr<Operator>>>::with_in_place_t_and_store_pairk_compressedk_tagged_signed_no_write_barrier_operator(p1, p2) }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_tagged_pointerk_word32_no_write_barrier_operator(
        p1: in_place_t,
        p2: Ptr<StorePairkTaggedPointerkWord32NoWriteBarrierOperator>,
    ) -> Self {
        Self { base: OptionalMoveBaseTrue::<Ptr<Operator>, __optional_copy_base<Ptr<Operator>>>::with_in_place_t_and_store_pairk_tagged_pointerk_word32_no_write_barrier_operator(p1, p2) }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_tagged_pointerk_tagged_no_write_barrier_operator(
        p1: in_place_t,
        p2: Ptr<StorePairkTaggedPointerkTaggedNoWriteBarrierOperator>,
    ) -> Self {
        Self { base: OptionalMoveBaseTrue::<Ptr<Operator>, __optional_copy_base<Ptr<Operator>>>::with_in_place_t_and_store_pairk_tagged_pointerk_tagged_no_write_barrier_operator(p1, p2) }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_compressedk_word32_no_write_barrier_operator(
        p1: in_place_t,
        p2: Ptr<StorePairkCompressedkWord32NoWriteBarrierOperator>,
    ) -> Self {
        Self { base: OptionalMoveBaseTrue::<Ptr<Operator>, __optional_copy_base<Ptr<Operator>>>::with_in_place_t_and_store_pairk_compressedk_word32_no_write_barrier_operator(p1, p2) }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_tagged_pointerk_tagged_signed_no_write_barrier_operator(
        p1: in_place_t,
        p2: Ptr<StorePairkTaggedPointerkTaggedSignedNoWriteBarrierOperator>,
    ) -> Self {
        Self { base: OptionalMoveBaseTrue::<Ptr<Operator>, __optional_copy_base<Ptr<Operator>>>::with_in_place_t_and_store_pairk_tagged_pointerk_tagged_signed_no_write_barrier_operator(p1, p2) }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_compressed_pointerk_tagged_pointer_no_write_barrier_operator(
        p1: in_place_t,
        p2: Ptr<StorePairkCompressedPointerkTaggedPointerNoWriteBarrierOperator>,
    ) -> Self {
        Self { base: OptionalMoveBaseTrue::<Ptr<Operator>, __optional_copy_base<Ptr<Operator>>>::with_in_place_t_and_store_pairk_compressed_pointerk_tagged_pointer_no_write_barrier_operator(p1, p2) }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_tagged_signedk_compressed_no_write_barrier_operator(
        p1: in_place_t,
        p2: Ptr<StorePairkTaggedSignedkCompressedNoWriteBarrierOperator>,
    ) -> Self {
        Self { base: OptionalMoveBaseTrue::<Ptr<Operator>, __optional_copy_base<Ptr<Operator>>>::with_in_place_t_and_store_pairk_tagged_signedk_compressed_no_write_barrier_operator(p1, p2) }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_word32k_compressed_no_write_barrier_operator(
        p1: in_place_t,
        p2: Ptr<StorePairkWord32kCompressedNoWriteBarrierOperator>,
    ) -> Self {
        Self { base: OptionalMoveBaseTrue::<Ptr<Operator>, __optional_copy_base<Ptr<Operator>>>::with_in_place_t_and_store_pairk_word32k_compressed_no_write_barrier_operator(p1, p2) }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_tagged_signedk_tagged_no_write_barrier_operator(
        p1: in_place_t,
        p2: Ptr<StorePairkTaggedSignedkTaggedNoWriteBarrierOperator>,
    ) -> Self {
        Self { base: OptionalMoveBaseTrue::<Ptr<Operator>, __optional_copy_base<Ptr<Operator>>>::with_in_place_t_and_store_pairk_tagged_signedk_tagged_no_write_barrier_operator(p1, p2) }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_taggedk_tagged_pointer_no_write_barrier_operator(
        p1: in_place_t,
        p2: Ptr<StorePairkTaggedkTaggedPointerNoWriteBarrierOperator>,
    ) -> Self {
        Self { base: OptionalMoveBaseTrue::<Ptr<Operator>, __optional_copy_base<Ptr<Operator>>>::with_in_place_t_and_store_pairk_taggedk_tagged_pointer_no_write_barrier_operator(p1, p2) }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_tagged_pointerk_tagged_pointer_no_write_barrier_operator(
        p1: in_place_t,
        p2: Ptr<StorePairkTaggedPointerkTaggedPointerNoWriteBarrierOperator>,
    ) -> Self {
        Self { base: OptionalMoveBaseTrue::<Ptr<Operator>, __optional_copy_base<Ptr<Operator>>>::with_in_place_t_and_store_pairk_tagged_pointerk_tagged_pointer_no_write_barrier_operator(p1, p2) }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_taggedk_compressed_no_write_barrier_operator(
        p1: in_place_t,
        p2: Ptr<StorePairkTaggedkCompressedNoWriteBarrierOperator>,
    ) -> Self {
        Self { base: OptionalMoveBaseTrue::<Ptr<Operator>, __optional_copy_base<Ptr<Operator>>>::with_in_place_t_and_store_pairk_taggedk_compressed_no_write_barrier_operator(p1, p2) }
    }
}

impl __optional_copy_assign_base<EmbedderStackState> {
    #[inline]
    pub unsafe fn new_embedder_stack_state() -> Self {
        Self { base: OptionalMoveBaseTrue::<EmbedderStackState, __optional_copy_base<EmbedderStackState>>::new_embedder_stack_state() }
    }
}

impl __optional_copy_assign_base<CollectionType> {
    #[inline]
    pub unsafe fn new_collection_type() -> Self {
        Self {
            base: OptionalMoveBaseTrue::<CollectionType, __optional_copy_base<CollectionType>>::new_collection_type(),
        }
    }
}

impl __optional_copy_assign_base<f64> {
    #[inline]
    pub unsafe fn new_f64() -> Self { Self { base: OptionalMoveBaseTrue::<f64, __optional_copy_base<f64>>::new_f64() } }

    #[inline]
    pub unsafe fn with_in_place_t_and__i32(p1: in_place_t, p2: i32) -> Self {
        Self { base: OptionalMoveBaseTrue::<f64, __optional_copy_base<f64>>::with_in_place_t_and__i32(p1, p2) }
    }
}

impl __optional_copy_assign_base<f32> {
    #[inline]
    pub unsafe fn new_f32() -> Self { Self { base: OptionalMoveBaseTrue::<f32, __optional_copy_base<f32>>::new_f32() } }
}

impl __optional_copy_assign_base<SlotCallbackResult> {
    #[inline]
    pub unsafe fn new_slot_callback_result() -> Self {
        Self { base: OptionalMoveBaseTrue::<SlotCallbackResult, __optional_copy_base<SlotCallbackResult>>::new_slot_callback_result() }
    }
}

impl __optional_copy_assign_base<i32> {
    #[inline]
    pub unsafe fn with_in_place_t_and__u32(p1: in_place_t, p2: u32) -> Self {
        Self { base: OptionalMoveBaseTrue::<i32, __optional_copy_base<i32>>::with_in_place_t_and__u32(p1, p2) }
    }
}

impl __optional_copy_assign_base<isize> {
    #[inline]
    pub unsafe fn new_isize() -> Self {
        Self { base: OptionalMoveBaseTrue::<isize, __optional_copy_base<isize>>::new_isize() }
    }
}

impl __optional_copy_assign_base<optional_2<usize>> {
    #[inline]
    pub unsafe fn with_in_place_t_and__in_place_t_usize(p1: in_place_t, p2: usize) -> Self {
        Self { base: OptionalMoveBaseUsizeOptional::with_in_place_t_and__in_place_t_usize(p1, p2) }
    }
}

impl __optional_copy_assign_base<u32> {
    #[inline]
    pub unsafe fn with_in_place_t_and__i32(p1: in_place_t, p2: i32) -> Self {
        Self { base: OptionalMoveBaseTrue::<u32, __optional_copy_base<u32>>::with_in_place_t_and__i32(p1, p2) }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and__usize(p1: in_place_t, p2: usize) -> Self {
        Self { base: OptionalMoveBaseTrue::<u32, __optional_copy_base<u32>>::with_in_place_t_and__usize(p1, p2) }
    }
}

impl __optional_copy_assign_base<usize> {
    #[inline]
    pub unsafe fn with_in_place_t_and__f64(p1: in_place_t, p2: f64) -> Self {
        Self { base: OptionalMoveBaseTrue::<usize, __optional_copy_base<usize>>::with_in_place_t_and__f64(p1, p2) }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and__isize(p1: in_place_t, p2: isize) -> Self {
        Self { base: OptionalMoveBaseTrue::<usize, __optional_copy_base<usize>>::with_in_place_t_and__isize(p1, p2) }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and__u32(p1: in_place_t, p2: u32) -> Self {
        Self { base: OptionalMoveBaseTrue::<usize, __optional_copy_base<usize>>::with_in_place_t_and__u32(p1, p2) }
    }
}

impl __optional_copy_assign_base<IsolatePriority> {
    #[inline]
    pub unsafe fn new_isolate_priority() -> Self {
        Self {
            base: OptionalMoveBaseTrue::<IsolatePriority, __optional_copy_base<IsolatePriority>>::new_isolate_priority(
            ),
        }
    }
}

impl __optional_copy_assign_base<CompatibilityCheckResult> {
    #[inline]
    pub unsafe fn new_compatibility_check_result() -> Self {
        Self { base: OptionalMoveBaseTrue::<CompatibilityCheckResult, __optional_copy_base<CompatibilityCheckResult>>::new_compatibility_check_result() }
    }
}

impl __optional_copy_assign_base<AllocationSpace> {
    #[inline]
    pub unsafe fn new_allocation_space() -> Self {
        Self {
            base: OptionalMoveBaseTrue::<AllocationSpace, __optional_copy_base<AllocationSpace>>::new_allocation_space(
            ),
        }
    }
}

impl __optional_copy_assign_base<AllocationType> {
    #[inline]
    pub unsafe fn new_allocation_type() -> Self {
        Self {
            base: OptionalMoveBaseTrue::<AllocationType, __optional_copy_base<AllocationType>>::new_allocation_type(),
        }
    }
}

impl __optional_copy_assign_base<BailoutReason> {
    #[inline]
    pub unsafe fn new_bailout_reason() -> Self {
        Self { base: OptionalMoveBaseTrue::<BailoutReason, __optional_copy_base<BailoutReason>>::new_bailout_reason() }
    }
}

impl __optional_copy_assign_base<CodeKind> {
    #[inline]
    pub unsafe fn new_code_kind() -> Self {
        Self { base: OptionalMoveBaseTrue::<CodeKind, __optional_copy_base<CodeKind>>::new_code_kind() }
    }
}

impl __optional_copy_assign_base<CpuFeature> {
    #[inline]
    pub unsafe fn new_cpu_feature() -> Self {
        Self { base: OptionalMoveBaseTrue::<CpuFeature, __optional_copy_base<CpuFeature>>::new_cpu_feature() }
    }
}

impl __optional_copy_assign_base<ElementsKind> {
    #[inline]
    pub unsafe fn new_elements_kind() -> Self {
        Self { base: OptionalMoveBaseTrue::<ElementsKind, __optional_copy_base<ElementsKind>>::new_elements_kind() }
    }
}

impl __optional_copy_assign_base<EmbedderStackStateOrigin> {
    #[inline]
    pub unsafe fn new_embedder_stack_state_origin() -> Self {
        Self { base: OptionalMoveBaseTrue::<EmbedderStackStateOrigin, __optional_copy_base<EmbedderStackStateOrigin>>::new_embedder_stack_state_origin() }
    }
}

impl __optional_copy_assign_base<GarbageCollector> {
    #[inline]
    pub unsafe fn new_garbage_collector() -> Self {
        Self {
            base:
                OptionalMoveBaseTrue::<GarbageCollector, __optional_copy_base<GarbageCollector>>::new_garbage_collector(
                ),
        }
    }
}

impl __optional_copy_assign_base<HeapEntryType> {
    #[inline]
    pub unsafe fn new_heap_entry_type() -> Self {
        Self { base: OptionalMoveBaseTrue::<HeapEntryType, __optional_copy_base<HeapEntryType>>::new_heap_entry_type() }
    }
}

impl __optional_copy_assign_base<WorklistTarget> {
    #[inline]
    pub unsafe fn new_worklist_target() -> Self {
        Self {
            base: OptionalMoveBaseTrue::<WorklistTarget, __optional_copy_base<WorklistTarget>>::new_worklist_target(),
        }
    }
}

impl __optional_copy_assign_base<MaybeDirectHandle<Object>> {
    #[inline]
    pub unsafe fn with_in_place_t_and_in_place_t_seq_one_byte_string(
        p1: in_place_t,
        p2: DirectHandle<SeqOneByteString>,
    ) -> Self {
        Self {
            base: OptionalMoveBaseObjectMaybeDirectHandle::with_in_place_t_and_in_place_t_seq_one_byte_string(p1, p2),
        }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_in_place_t_seq_two_byte_string(
        p1: in_place_t,
        p2: DirectHandle<SeqTwoByteString>,
    ) -> Self {
        Self {
            base: OptionalMoveBaseObjectMaybeDirectHandle::with_in_place_t_and_in_place_t_seq_two_byte_string(p1, p2),
        }
    }
}

impl __optional_copy_assign_base<MessageTemplate> {
    #[inline]
    pub unsafe fn new_message_template() -> Self {
        Self {
            base: OptionalMoveBaseTrue::<MessageTemplate, __optional_copy_base<MessageTemplate>>::new_message_template(
            ),
        }
    }
}

impl __optional_copy_assign_base<DisallowGarbageCollection> {
    #[inline]
    pub unsafe fn with_in_place_t(p1: in_place_t) -> Self {
        Self { base: OptionalMoveBaseTrue::<DisallowGarbageCollection, __optional_copy_base<DisallowGarbageCollection>>::with_in_place_t(p1) }
    }
}

impl __optional_copy_assign_base<RootIndex> {
    #[inline]
    pub unsafe fn new_root_index() -> Self {
        Self { base: OptionalMoveBaseTrue::<RootIndex, __optional_copy_base<RootIndex>>::new_root_index() }
    }
}

impl __optional_copy_assign_base<FunctionId> {
    #[inline]
    pub unsafe fn new_function_id() -> Self {
        Self { base: OptionalMoveBaseTrue::<FunctionId, __optional_copy_base<FunctionId>>::new_function_id() }
    }
}

impl __optional_copy_assign_base<Ptr<VariableProxy>> {
    #[inline]
    pub unsafe fn with_in_place_t_and_ptrrtcvoid(p1: in_place_t, p2: Ptr<Ptr<rt::c_void>>) -> Self {
        Self { base: OptionalMoveBaseTrue::<Ptr<VariableProxy>, __optional_copy_base<Ptr<VariableProxy>>>::with_in_place_t_and_ptrrtcvoid(p1, p2) }
    }
}

impl __optional_copy_assign_base<FlagsCondition> {
    #[inline]
    pub unsafe fn new_flags_condition() -> Self {
        Self {
            base: OptionalMoveBaseTrue::<FlagsCondition, __optional_copy_base<FlagsCondition>>::new_flags_condition(),
        }
    }
}

impl __optional_copy_assign_base<types::Type> {
    #[inline]
    pub unsafe fn with_in_place_t_and_float64_type(p1: in_place_t, p2: Ptr<Float64Type>) -> Self {
        Self {
            base:
                OptionalMoveBaseTrue::<types::Type, __optional_copy_base<types::Type>>::with_in_place_t_and_float64_type(
                    p1, p2,
                ),
        }
    }
}

impl __optional_copy_assign_base<Bytecode> {
    #[inline]
    pub unsafe fn new_bytecode() -> Self {
        Self { base: OptionalMoveBaseTrue::<Bytecode, __optional_copy_base<Bytecode>>::new_bytecode() }
    }
}

impl __optional_copy_assign_base<MaglevPhase> {
    #[inline]
    pub unsafe fn new_maglev_phase() -> Self {
        Self { base: OptionalMoveBaseTrue::<MaglevPhase, __optional_copy_base<MaglevPhase>>::new_maglev_phase() }
    }
}

impl __optional_copy_assign_base<ProcessResult> {
    #[inline]
    pub unsafe fn new_process_result() -> Self {
        Self { base: OptionalMoveBaseTrue::<ProcessResult, __optional_copy_base<ProcessResult>>::new_process_result() }
    }
}

impl __optional_copy_assign_base<Ptr<ValueNode>> {
    #[inline]
    pub unsafe fn with_in_place_t_and_float64_constant(p1: in_place_t, p2: Ptr<Float64Constant>) -> Self {
        Self { base: OptionalMoveBaseTrue::<Ptr<ValueNode>, __optional_copy_base<Ptr<ValueNode>>>::with_in_place_t_and_float64_constant(p1, p2) }
    }
}

impl __optional_copy_assign_base<regexp_bytecodes::Bytecode> {
    #[inline]
    pub unsafe fn new_bytecode() -> Self {
        Self { base: OptionalMoveBaseTrue::<regexp_bytecodes::Bytecode, __optional_copy_base<regexp_bytecodes::Bytecode>>::new_bytecode() }
    }
}

impl __optional_copy_assign_base<AddressType> {
    #[inline]
    pub unsafe fn new_address_type() -> Self {
        Self { base: OptionalMoveBaseTrue::<AddressType, __optional_copy_base<AddressType>>::new_address_type() }
    }
}

impl __optional_copy_assign_base<ModuleWireBytes> {
    #[inline]
    pub unsafe fn with_in_place_t_and__u8(p1: in_place_t, p2: span<u8>) -> Self {
        Self {
            base:
                OptionalMoveBaseTrue::<ModuleWireBytes, __optional_copy_base<ModuleWireBytes>>::with_in_place_t_and__u8(
                    p1, p2,
                ),
        }
    }
}

impl __optional_copy_assign_base<ValueKind> {
    #[inline]
    pub unsafe fn new_value_kind() -> Self {
        Self { base: OptionalMoveBaseTrue::<ValueKind, __optional_copy_base<ValueKind>>::new_value_kind() }
    }
}

impl __optional_copy_assign_base<ValueType> {
    #[inline]
    pub unsafe fn with_in_place_t_and_independent_heap_type(p1: in_place_t, p2: IndependentHeapType) -> Self {
        Self { base: OptionalMoveBaseTrue::<ValueType, __optional_copy_base<ValueType>>::with_in_place_t_and_independent_heap_type(p1, p2) }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_independent_value_type(p1: in_place_t, p2: IndependentValueType) -> Self {
        Self { base: OptionalMoveBaseTrue::<ValueType, __optional_copy_base<ValueType>>::with_in_place_t_and_independent_value_type(p1, p2) }
    }
}

impl OptionalCopyAssignBaseCheckedAllocationSampler {
    #[inline]
    pub unsafe fn with_in_place_t_heap_base(p1: in_place_t, p2: Ptr<HeapBase>, p3: Ptr<AllocationSampler>) -> Self {
        Self { base: __optional_move_base::<CheckedAllocationSampler, __optional_destruct_base<CheckedAllocationSampler>>::with_in_place_t_heap_base(p1, p2, p3), _of: PhantomData }
    }
}

impl OptionalCopyAssignBaseFalse<pair<JitPageReference, JitPageReference>, OptionalMoveBaseJitPageReference> {
    #[inline]
    pub unsafe fn with_in_place_t_jit_page_reference(
        p1: in_place_t,
        p2: Ptr<pair<JitPageReference, JitPageReference>>,
    ) -> Self {
        Self { base: OptionalMoveBaseJitPageReference::with_in_place_t_jit_page_reference(p1, p2), _of: PhantomData }
    }
}

impl OptionalCopyAssignBaseFalse<weak_ptr<NativeModule>, OptionalMoveBaseNativeModule> {
    #[inline]
    pub unsafe fn with_in_place_t_native_module(p1: in_place_t, p2: shared_ptr<NativeModule>) -> Self {
        Self { base: OptionalMoveBaseNativeModule::with_in_place_t_native_module(p1, p2), _of: PhantomData }
    }
}

impl OptionalCopyAssignBaseRwxMemoryWriteScope {
    #[inline]
    pub unsafe fn with_in_place_t_rwx_memory_write_scope(p1: in_place_t, p2: Ptr<[i8; 22]>) -> Self {
        Self { base: __optional_move_base::<RwxMemoryWriteScope, __optional_destruct_base<RwxMemoryWriteScope>>::with_in_place_t_rwx_memory_write_scope(p1, p2), _of: PhantomData }
    }
}

impl OptionalCopyAssignBaseString16 {
    #[inline]
    pub unsafe fn with_in_place_t_string16(p1: in_place_t, p2: Ptr<String16>) -> Self {
        Self {
            base: __optional_move_base::<String16, __optional_destruct_base<String16>>::with_in_place_t_string16(
                p1, p2,
            ),
            _of: PhantomData,
        }
    }
}

impl __optional_move_assign_base<bool> {
    #[inline]
    pub unsafe fn with_in_place_t_and__bool_ptr(p1: in_place_t, p2: Ptr<bool>) -> Self {
        Self { base: __optional_copy_assign_base::<bool>::with_in_place_t_and__bool_ptr(p1, p2) }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and__i32(p1: in_place_t, p2: i32) -> Self {
        Self { base: __optional_copy_assign_base::<bool>::with_in_place_t_and__i32(p1, p2) }
    }

    #[inline]
    pub unsafe fn new_bool() -> Self { Self { base: __optional_copy_assign_base::<bool>::new_bool() } }
}

impl __optional_move_assign_base<Ptr<Operator>> {
    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_compressed_pointerk_compressed_no_write_barrier_operator(
        p1: in_place_t,
        p2: Ptr<StorePairkCompressedPointerkCompressedNoWriteBarrierOperator>,
    ) -> Self {
        Self { base: __optional_copy_assign_base::<Ptr<Operator>>::with_in_place_t_and_store_pairk_compressed_pointerk_compressed_no_write_barrier_operator(p1, p2) }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_compressedk_compressed_no_write_barrier_operator(
        p1: in_place_t,
        p2: Ptr<StorePairkCompressedkCompressedNoWriteBarrierOperator>,
    ) -> Self {
        Self { base: __optional_copy_assign_base::<Ptr<Operator>>::with_in_place_t_and_store_pairk_compressedk_compressed_no_write_barrier_operator(p1, p2) }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_compressed_pointerk_tagged_no_write_barrier_operator(
        p1: in_place_t,
        p2: Ptr<StorePairkCompressedPointerkTaggedNoWriteBarrierOperator>,
    ) -> Self {
        Self { base: __optional_copy_assign_base::<Ptr<Operator>>::with_in_place_t_and_store_pairk_compressed_pointerk_tagged_no_write_barrier_operator(p1, p2) }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_word32k_tagged_pointer_no_write_barrier_operator(
        p1: in_place_t,
        p2: Ptr<StorePairkWord32kTaggedPointerNoWriteBarrierOperator>,
    ) -> Self {
        Self { base: __optional_copy_assign_base::<Ptr<Operator>>::with_in_place_t_and_store_pairk_word32k_tagged_pointer_no_write_barrier_operator(p1, p2) }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_taggedk_tagged_no_write_barrier_operator(
        p1: in_place_t,
        p2: Ptr<StorePairkTaggedkTaggedNoWriteBarrierOperator>,
    ) -> Self {
        Self { base: __optional_copy_assign_base::<Ptr<Operator>>::with_in_place_t_and_store_pairk_taggedk_tagged_no_write_barrier_operator(p1, p2) }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_compressed_pointerk_compressed_pointer_no_write_barrier_operator(
        p1: in_place_t,
        p2: Ptr<StorePairkCompressedPointerkCompressedPointerNoWriteBarrierOperator>,
    ) -> Self {
        Self { base: __optional_copy_assign_base::<Ptr<Operator>>::with_in_place_t_and_store_pairk_compressed_pointerk_compressed_pointer_no_write_barrier_operator(p1, p2) }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_tagged_pointerk_compressed_no_write_barrier_operator(
        p1: in_place_t,
        p2: Ptr<StorePairkTaggedPointerkCompressedNoWriteBarrierOperator>,
    ) -> Self {
        Self { base: __optional_copy_assign_base::<Ptr<Operator>>::with_in_place_t_and_store_pairk_tagged_pointerk_compressed_no_write_barrier_operator(p1, p2) }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_compressed_pointerk_tagged_signed_no_write_barrier_operator(
        p1: in_place_t,
        p2: Ptr<StorePairkCompressedPointerkTaggedSignedNoWriteBarrierOperator>,
    ) -> Self {
        Self { base: __optional_copy_assign_base::<Ptr<Operator>>::with_in_place_t_and_store_pairk_compressed_pointerk_tagged_signed_no_write_barrier_operator(p1, p2) }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_compressedk_tagged_no_write_barrier_operator(
        p1: in_place_t,
        p2: Ptr<StorePairkCompressedkTaggedNoWriteBarrierOperator>,
    ) -> Self {
        Self { base: __optional_copy_assign_base::<Ptr<Operator>>::with_in_place_t_and_store_pairk_compressedk_tagged_no_write_barrier_operator(p1, p2) }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_compressed_pointerk_word32_no_write_barrier_operator(
        p1: in_place_t,
        p2: Ptr<StorePairkCompressedPointerkWord32NoWriteBarrierOperator>,
    ) -> Self {
        Self { base: __optional_copy_assign_base::<Ptr<Operator>>::with_in_place_t_and_store_pairk_compressed_pointerk_word32_no_write_barrier_operator(p1, p2) }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_compressedk_compressed_pointer_no_write_barrier_operator(
        p1: in_place_t,
        p2: Ptr<StorePairkCompressedkCompressedPointerNoWriteBarrierOperator>,
    ) -> Self {
        Self { base: __optional_copy_assign_base::<Ptr<Operator>>::with_in_place_t_and_store_pairk_compressedk_compressed_pointer_no_write_barrier_operator(p1, p2) }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_tagged_signedk_tagged_pointer_no_write_barrier_operator(
        p1: in_place_t,
        p2: Ptr<StorePairkTaggedSignedkTaggedPointerNoWriteBarrierOperator>,
    ) -> Self {
        Self { base: __optional_copy_assign_base::<Ptr<Operator>>::with_in_place_t_and_store_pairk_tagged_signedk_tagged_pointer_no_write_barrier_operator(p1, p2) }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_taggedk_compressed_pointer_no_write_barrier_operator(
        p1: in_place_t,
        p2: Ptr<StorePairkTaggedkCompressedPointerNoWriteBarrierOperator>,
    ) -> Self {
        Self { base: __optional_copy_assign_base::<Ptr<Operator>>::with_in_place_t_and_store_pairk_taggedk_compressed_pointer_no_write_barrier_operator(p1, p2) }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_tagged_signedk_tagged_signed_no_write_barrier_operator(
        p1: in_place_t,
        p2: Ptr<StorePairkTaggedSignedkTaggedSignedNoWriteBarrierOperator>,
    ) -> Self {
        Self { base: __optional_copy_assign_base::<Ptr<Operator>>::with_in_place_t_and_store_pairk_tagged_signedk_tagged_signed_no_write_barrier_operator(p1, p2) }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_word32k_compressed_pointer_no_write_barrier_operator(
        p1: in_place_t,
        p2: Ptr<StorePairkWord32kCompressedPointerNoWriteBarrierOperator>,
    ) -> Self {
        Self { base: __optional_copy_assign_base::<Ptr<Operator>>::with_in_place_t_and_store_pairk_word32k_compressed_pointer_no_write_barrier_operator(p1, p2) }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_tagged_signedk_word32_no_write_barrier_operator(
        p1: in_place_t,
        p2: Ptr<StorePairkTaggedSignedkWord32NoWriteBarrierOperator>,
    ) -> Self {
        Self { base: __optional_copy_assign_base::<Ptr<Operator>>::with_in_place_t_and_store_pairk_tagged_signedk_word32_no_write_barrier_operator(p1, p2) }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_taggedk_tagged_signed_no_write_barrier_operator(
        p1: in_place_t,
        p2: Ptr<StorePairkTaggedkTaggedSignedNoWriteBarrierOperator>,
    ) -> Self {
        Self { base: __optional_copy_assign_base::<Ptr<Operator>>::with_in_place_t_and_store_pairk_taggedk_tagged_signed_no_write_barrier_operator(p1, p2) }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_word32k_tagged_signed_no_write_barrier_operator(
        p1: in_place_t,
        p2: Ptr<StorePairkWord32kTaggedSignedNoWriteBarrierOperator>,
    ) -> Self {
        Self { base: __optional_copy_assign_base::<Ptr<Operator>>::with_in_place_t_and_store_pairk_word32k_tagged_signed_no_write_barrier_operator(p1, p2) }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_taggedk_word32_no_write_barrier_operator(
        p1: in_place_t,
        p2: Ptr<StorePairkTaggedkWord32NoWriteBarrierOperator>,
    ) -> Self {
        Self { base: __optional_copy_assign_base::<Ptr<Operator>>::with_in_place_t_and_store_pairk_taggedk_word32_no_write_barrier_operator(p1, p2) }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_tagged_pointerk_compressed_pointer_no_write_barrier_operator(
        p1: in_place_t,
        p2: Ptr<StorePairkTaggedPointerkCompressedPointerNoWriteBarrierOperator>,
    ) -> Self {
        Self { base: __optional_copy_assign_base::<Ptr<Operator>>::with_in_place_t_and_store_pairk_tagged_pointerk_compressed_pointer_no_write_barrier_operator(p1, p2) }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_word64k_word64_no_write_barrier_operator(
        p1: in_place_t,
        p2: Ptr<StorePairkWord64kWord64NoWriteBarrierOperator>,
    ) -> Self {
        Self { base: __optional_copy_assign_base::<Ptr<Operator>>::with_in_place_t_and_store_pairk_word64k_word64_no_write_barrier_operator(p1, p2) }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_word32k_tagged_no_write_barrier_operator(
        p1: in_place_t,
        p2: Ptr<StorePairkWord32kTaggedNoWriteBarrierOperator>,
    ) -> Self {
        Self { base: __optional_copy_assign_base::<Ptr<Operator>>::with_in_place_t_and_store_pairk_word32k_tagged_no_write_barrier_operator(p1, p2) }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_compressedk_tagged_pointer_no_write_barrier_operator(
        p1: in_place_t,
        p2: Ptr<StorePairkCompressedkTaggedPointerNoWriteBarrierOperator>,
    ) -> Self {
        Self { base: __optional_copy_assign_base::<Ptr<Operator>>::with_in_place_t_and_store_pairk_compressedk_tagged_pointer_no_write_barrier_operator(p1, p2) }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_tagged_signedk_compressed_pointer_no_write_barrier_operator(
        p1: in_place_t,
        p2: Ptr<StorePairkTaggedSignedkCompressedPointerNoWriteBarrierOperator>,
    ) -> Self {
        Self { base: __optional_copy_assign_base::<Ptr<Operator>>::with_in_place_t_and_store_pairk_tagged_signedk_compressed_pointer_no_write_barrier_operator(p1, p2) }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_word32k_word32_no_write_barrier_operator(
        p1: in_place_t,
        p2: Ptr<StorePairkWord32kWord32NoWriteBarrierOperator>,
    ) -> Self {
        Self { base: __optional_copy_assign_base::<Ptr<Operator>>::with_in_place_t_and_store_pairk_word32k_word32_no_write_barrier_operator(p1, p2) }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_compressedk_tagged_signed_no_write_barrier_operator(
        p1: in_place_t,
        p2: Ptr<StorePairkCompressedkTaggedSignedNoWriteBarrierOperator>,
    ) -> Self {
        Self { base: __optional_copy_assign_base::<Ptr<Operator>>::with_in_place_t_and_store_pairk_compressedk_tagged_signed_no_write_barrier_operator(p1, p2) }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_tagged_pointerk_word32_no_write_barrier_operator(
        p1: in_place_t,
        p2: Ptr<StorePairkTaggedPointerkWord32NoWriteBarrierOperator>,
    ) -> Self {
        Self { base: __optional_copy_assign_base::<Ptr<Operator>>::with_in_place_t_and_store_pairk_tagged_pointerk_word32_no_write_barrier_operator(p1, p2) }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_tagged_pointerk_tagged_no_write_barrier_operator(
        p1: in_place_t,
        p2: Ptr<StorePairkTaggedPointerkTaggedNoWriteBarrierOperator>,
    ) -> Self {
        Self { base: __optional_copy_assign_base::<Ptr<Operator>>::with_in_place_t_and_store_pairk_tagged_pointerk_tagged_no_write_barrier_operator(p1, p2) }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_compressedk_word32_no_write_barrier_operator(
        p1: in_place_t,
        p2: Ptr<StorePairkCompressedkWord32NoWriteBarrierOperator>,
    ) -> Self {
        Self { base: __optional_copy_assign_base::<Ptr<Operator>>::with_in_place_t_and_store_pairk_compressedk_word32_no_write_barrier_operator(p1, p2) }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_tagged_pointerk_tagged_signed_no_write_barrier_operator(
        p1: in_place_t,
        p2: Ptr<StorePairkTaggedPointerkTaggedSignedNoWriteBarrierOperator>,
    ) -> Self {
        Self { base: __optional_copy_assign_base::<Ptr<Operator>>::with_in_place_t_and_store_pairk_tagged_pointerk_tagged_signed_no_write_barrier_operator(p1, p2) }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_compressed_pointerk_tagged_pointer_no_write_barrier_operator(
        p1: in_place_t,
        p2: Ptr<StorePairkCompressedPointerkTaggedPointerNoWriteBarrierOperator>,
    ) -> Self {
        Self { base: __optional_copy_assign_base::<Ptr<Operator>>::with_in_place_t_and_store_pairk_compressed_pointerk_tagged_pointer_no_write_barrier_operator(p1, p2) }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_tagged_signedk_compressed_no_write_barrier_operator(
        p1: in_place_t,
        p2: Ptr<StorePairkTaggedSignedkCompressedNoWriteBarrierOperator>,
    ) -> Self {
        Self { base: __optional_copy_assign_base::<Ptr<Operator>>::with_in_place_t_and_store_pairk_tagged_signedk_compressed_no_write_barrier_operator(p1, p2) }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_word32k_compressed_no_write_barrier_operator(
        p1: in_place_t,
        p2: Ptr<StorePairkWord32kCompressedNoWriteBarrierOperator>,
    ) -> Self {
        Self { base: __optional_copy_assign_base::<Ptr<Operator>>::with_in_place_t_and_store_pairk_word32k_compressed_no_write_barrier_operator(p1, p2) }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_tagged_signedk_tagged_no_write_barrier_operator(
        p1: in_place_t,
        p2: Ptr<StorePairkTaggedSignedkTaggedNoWriteBarrierOperator>,
    ) -> Self {
        Self { base: __optional_copy_assign_base::<Ptr<Operator>>::with_in_place_t_and_store_pairk_tagged_signedk_tagged_no_write_barrier_operator(p1, p2) }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_taggedk_tagged_pointer_no_write_barrier_operator(
        p1: in_place_t,
        p2: Ptr<StorePairkTaggedkTaggedPointerNoWriteBarrierOperator>,
    ) -> Self {
        Self { base: __optional_copy_assign_base::<Ptr<Operator>>::with_in_place_t_and_store_pairk_taggedk_tagged_pointer_no_write_barrier_operator(p1, p2) }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_tagged_pointerk_tagged_pointer_no_write_barrier_operator(
        p1: in_place_t,
        p2: Ptr<StorePairkTaggedPointerkTaggedPointerNoWriteBarrierOperator>,
    ) -> Self {
        Self { base: __optional_copy_assign_base::<Ptr<Operator>>::with_in_place_t_and_store_pairk_tagged_pointerk_tagged_pointer_no_write_barrier_operator(p1, p2) }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_taggedk_compressed_no_write_barrier_operator(
        p1: in_place_t,
        p2: Ptr<StorePairkTaggedkCompressedNoWriteBarrierOperator>,
    ) -> Self {
        Self { base: __optional_copy_assign_base::<Ptr<Operator>>::with_in_place_t_and_store_pairk_taggedk_compressed_no_write_barrier_operator(p1, p2) }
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

impl __optional_move_assign_base<SlotCallbackResult> {
    #[inline]
    pub unsafe fn new_slot_callback_result() -> Self {
        Self { base: __optional_copy_assign_base::<SlotCallbackResult>::new_slot_callback_result() }
    }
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

impl __optional_move_assign_base<optional_2<usize>> {
    #[inline]
    pub unsafe fn with_in_place_t_and__in_place_t_usize(p1: in_place_t, p2: usize) -> Self {
        Self { base: __optional_copy_assign_base::<optional_2<usize>>::with_in_place_t_and__in_place_t_usize(p1, p2) }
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

impl __optional_move_assign_base<MaybeDirectHandle<Object>> {
    #[inline]
    pub unsafe fn with_in_place_t_and_in_place_t_seq_one_byte_string(
        p1: in_place_t,
        p2: DirectHandle<SeqOneByteString>,
    ) -> Self {
        Self { base: __optional_copy_assign_base::<MaybeDirectHandle<Object>>::with_in_place_t_and_in_place_t_seq_one_byte_string(p1, p2) }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_in_place_t_seq_two_byte_string(
        p1: in_place_t,
        p2: DirectHandle<SeqTwoByteString>,
    ) -> Self {
        Self { base: __optional_copy_assign_base::<MaybeDirectHandle<Object>>::with_in_place_t_and_in_place_t_seq_two_byte_string(p1, p2) }
    }
}

impl __optional_move_assign_base<MessageTemplate> {
    #[inline]
    pub unsafe fn new_message_template() -> Self {
        Self { base: __optional_copy_assign_base::<MessageTemplate>::new_message_template() }
    }
}

impl __optional_move_assign_base<DisallowGarbageCollection> {
    #[inline]
    pub unsafe fn with_in_place_t(p1: in_place_t) -> Self {
        Self { base: __optional_copy_assign_base::<DisallowGarbageCollection>::with_in_place_t(p1) }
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

impl __optional_move_assign_base<Ptr<VariableProxy>> {
    #[inline]
    pub unsafe fn with_in_place_t_and_ptrrtcvoid(p1: in_place_t, p2: Ptr<Ptr<rt::c_void>>) -> Self {
        Self { base: __optional_copy_assign_base::<Ptr<VariableProxy>>::with_in_place_t_and_ptrrtcvoid(p1, p2) }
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
    pub unsafe fn with_in_place_t_and_float64_type(p1: in_place_t, p2: Ptr<Float64Type>) -> Self {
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

impl __optional_move_assign_base<Ptr<ValueNode>> {
    #[inline]
    pub unsafe fn with_in_place_t_and_float64_constant(p1: in_place_t, p2: Ptr<Float64Constant>) -> Self {
        Self { base: __optional_copy_assign_base::<Ptr<ValueNode>>::with_in_place_t_and_float64_constant(p1, p2) }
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
    pub unsafe fn with_in_place_t_and__u8(p1: in_place_t, p2: span<u8>) -> Self {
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

impl OptionalMoveAssignBaseCheckedAllocationSampler {
    #[inline]
    pub unsafe fn with_in_place_t_heap_base(p1: in_place_t, p2: Ptr<HeapBase>, p3: Ptr<AllocationSampler>) -> Self {
        Self {
            base: OptionalCopyAssignBaseCheckedAllocationSampler::with_in_place_t_heap_base(p1, p2, p3),
            _of: PhantomData,
        }
    }
}

impl OptionalMoveAssignBaseFalse<pair<JitPageReference, JitPageReference>, OptionalMoveBaseJitPageReference> {
    #[inline]
    pub unsafe fn with_in_place_t_jit_page_reference(
        p1: in_place_t,
        p2: Ptr<pair<JitPageReference, JitPageReference>>,
    ) -> Self {
        Self {
            base: OptionalCopyAssignBaseFalse::<
                pair<JitPageReference, JitPageReference>,
                OptionalMoveBaseJitPageReference,
            >::with_in_place_t_jit_page_reference(p1, p2),
            _of: PhantomData,
        }
    }
}

impl OptionalMoveAssignBaseFalse<weak_ptr<NativeModule>, OptionalMoveBaseNativeModule> {
    #[inline]
    pub unsafe fn with_in_place_t_native_module(p1: in_place_t, p2: shared_ptr<NativeModule>) -> Self {
        Self { base: OptionalCopyAssignBaseFalse::<weak_ptr<NativeModule>, OptionalMoveBaseNativeModule>::with_in_place_t_native_module(p1, p2), _of: PhantomData }
    }
}

impl OptionalMoveAssignBaseRwxMemoryWriteScope {
    #[inline]
    pub unsafe fn with_in_place_t_rwx_memory_write_scope(p1: in_place_t, p2: Ptr<[i8; 22]>) -> Self {
        Self {
            base: OptionalCopyAssignBaseRwxMemoryWriteScope::with_in_place_t_rwx_memory_write_scope(p1, p2),
            _of: PhantomData,
        }
    }
}

impl OptionalMoveAssignBaseString16 {
    #[inline]
    pub unsafe fn with_in_place_t_string16(p1: in_place_t, p2: Ptr<String16>) -> Self {
        Self { base: OptionalCopyAssignBaseString16::with_in_place_t_string16(p1, p2), _of: PhantomData }
    }
}

impl optional_3<GCCycle> {
    #[inline]
    pub unsafe fn construct(&self) { self.p().cast::<__optional_move_assign_base<GCCycle>>().construct(); }

    /// LWG2756
    #[inline]
    pub unsafe fn assign_value_gc_cycle(&self, __v: Ptr<GCCycle>) -> Ptr<Self> {
        if self.p().cast::<__optional_storage_base<GCCycle, OptionalDestructBaseTrue<GCCycle>>>().has_value_2() {
            *self.p().cast::<__optional_storage_base<GCCycle, OptionalDestructBaseTrue<GCCycle>>>().__get_mut().m() =
                *__v;
        } else {
            self.p()
                .cast::<__optional_storage_base<GCCycle, OptionalDestructBaseTrue<GCCycle>>>()
                .__construct_3::<Ptr<GCCycle>, _>(__v);
        }
        self.p()
    }

    #[inline]
    pub unsafe fn value_gc_cycle(&self) -> Ptr<GCCycle> {
        if !self.p().cast::<__optional_storage_base<GCCycle, OptionalDestructBaseTrue<GCCycle>>>().has_value_2() {
            __throw_bad_optional_access_2();
        }
        self.p().cast::<__optional_storage_base<GCCycle, OptionalDestructBaseTrue<GCCycle>>>().__get()
    }
}

impl OptionalCheckedAllocationSampler {
    #[inline]
    pub unsafe fn with_in_place_t(p1: in_place_t, __args: Ptr<HeapBase>, __args_2: Ptr<AllocationSampler>) -> Self {
        Self {
            base: OptionalMoveAssignBaseCheckedAllocationSampler::with_in_place_t_heap_base(IN_PLACE, __args, __args_2),
            _of: PhantomData,
        }
    }
}

impl optional_3<DisallowGarbageCollection> {
    #[inline]
    pub unsafe fn with_in_place_t(p1: in_place_t) -> Self {
        Self { base: __optional_move_assign_base::<DisallowGarbageCollection>::with_in_place_t(IN_PLACE) }
    }
}

impl optional_2<bool> {
    #[inline]
    pub unsafe fn from_value_bool_ptr(__v: Ptr<bool>) -> Self {
        Self { base: __optional_move_assign_base::<bool>::with_in_place_t_and__bool_ptr(IN_PLACE, __v) }
    }

    #[inline]
    pub unsafe fn from_value_i32(__v: i32) -> Self {
        Self { base: __optional_move_assign_base::<bool>::with_in_place_t_and__i32(IN_PLACE, __v) }
    }

    #[inline]
    pub unsafe fn assign_value(&self, __v: FlagValue<bool>) -> Ptr<Self> {
        if self.has_value() {
            *self.__get_mut().m() = __v.to_value();
        } else {
            self.__construct::<Ptr<FlagValue<bool>>, FlagValue<bool>>(__v);
        }
        self.p()
    }

    #[inline]
    pub unsafe fn emplace_0(&self) -> Ptr<bool> {
        self.reset();
        self.__construct_2();
        self.__get_mut()
    }
}

impl optional_2<Ptr<Operator>> {
    #[inline]
    pub unsafe fn from_value_store_pairk_compressed_pointerk_compressed_no_write_barrier_operator(
        __v: Ptr<StorePairkCompressedPointerkCompressedNoWriteBarrierOperator>,
    ) -> Self {
        Self { base: __optional_move_assign_base::<Ptr<Operator>>::with_in_place_t_and_store_pairk_compressed_pointerk_compressed_no_write_barrier_operator(IN_PLACE, __v) }
    }

    #[inline]
    pub unsafe fn from_value_store_pairk_compressed_pointerk_compressed_pointer_no_write_barrier_operator(
        __v: Ptr<StorePairkCompressedPointerkCompressedPointerNoWriteBarrierOperator>,
    ) -> Self {
        Self { base: __optional_move_assign_base::<Ptr<Operator>>::with_in_place_t_and_store_pairk_compressed_pointerk_compressed_pointer_no_write_barrier_operator(IN_PLACE, __v) }
    }

    #[inline]
    pub unsafe fn from_value_store_pairk_compressed_pointerk_tagged_no_write_barrier_operator(
        __v: Ptr<StorePairkCompressedPointerkTaggedNoWriteBarrierOperator>,
    ) -> Self {
        Self { base: __optional_move_assign_base::<Ptr<Operator>>::with_in_place_t_and_store_pairk_compressed_pointerk_tagged_no_write_barrier_operator(IN_PLACE, __v) }
    }

    #[inline]
    pub unsafe fn from_value_store_pairk_compressed_pointerk_tagged_pointer_no_write_barrier_operator(
        __v: Ptr<StorePairkCompressedPointerkTaggedPointerNoWriteBarrierOperator>,
    ) -> Self {
        Self { base: __optional_move_assign_base::<Ptr<Operator>>::with_in_place_t_and_store_pairk_compressed_pointerk_tagged_pointer_no_write_barrier_operator(IN_PLACE, __v) }
    }

    #[inline]
    pub unsafe fn from_value_store_pairk_compressed_pointerk_tagged_signed_no_write_barrier_operator(
        __v: Ptr<StorePairkCompressedPointerkTaggedSignedNoWriteBarrierOperator>,
    ) -> Self {
        Self { base: __optional_move_assign_base::<Ptr<Operator>>::with_in_place_t_and_store_pairk_compressed_pointerk_tagged_signed_no_write_barrier_operator(IN_PLACE, __v) }
    }

    #[inline]
    pub unsafe fn from_value_store_pairk_compressed_pointerk_word32_no_write_barrier_operator(
        __v: Ptr<StorePairkCompressedPointerkWord32NoWriteBarrierOperator>,
    ) -> Self {
        Self { base: __optional_move_assign_base::<Ptr<Operator>>::with_in_place_t_and_store_pairk_compressed_pointerk_word32_no_write_barrier_operator(IN_PLACE, __v) }
    }

    #[inline]
    pub unsafe fn from_value_store_pairk_compressedk_compressed_no_write_barrier_operator(
        __v: Ptr<StorePairkCompressedkCompressedNoWriteBarrierOperator>,
    ) -> Self {
        Self { base: __optional_move_assign_base::<Ptr<Operator>>::with_in_place_t_and_store_pairk_compressedk_compressed_no_write_barrier_operator(IN_PLACE, __v) }
    }

    #[inline]
    pub unsafe fn from_value_store_pairk_compressedk_compressed_pointer_no_write_barrier_operator(
        __v: Ptr<StorePairkCompressedkCompressedPointerNoWriteBarrierOperator>,
    ) -> Self {
        Self { base: __optional_move_assign_base::<Ptr<Operator>>::with_in_place_t_and_store_pairk_compressedk_compressed_pointer_no_write_barrier_operator(IN_PLACE, __v) }
    }

    #[inline]
    pub unsafe fn from_value_store_pairk_compressedk_tagged_no_write_barrier_operator(
        __v: Ptr<StorePairkCompressedkTaggedNoWriteBarrierOperator>,
    ) -> Self {
        Self { base: __optional_move_assign_base::<Ptr<Operator>>::with_in_place_t_and_store_pairk_compressedk_tagged_no_write_barrier_operator(IN_PLACE, __v) }
    }

    #[inline]
    pub unsafe fn from_value_store_pairk_compressedk_tagged_pointer_no_write_barrier_operator(
        __v: Ptr<StorePairkCompressedkTaggedPointerNoWriteBarrierOperator>,
    ) -> Self {
        Self { base: __optional_move_assign_base::<Ptr<Operator>>::with_in_place_t_and_store_pairk_compressedk_tagged_pointer_no_write_barrier_operator(IN_PLACE, __v) }
    }

    #[inline]
    pub unsafe fn from_value_store_pairk_compressedk_tagged_signed_no_write_barrier_operator(
        __v: Ptr<StorePairkCompressedkTaggedSignedNoWriteBarrierOperator>,
    ) -> Self {
        Self { base: __optional_move_assign_base::<Ptr<Operator>>::with_in_place_t_and_store_pairk_compressedk_tagged_signed_no_write_barrier_operator(IN_PLACE, __v) }
    }

    #[inline]
    pub unsafe fn from_value_store_pairk_compressedk_word32_no_write_barrier_operator(
        __v: Ptr<StorePairkCompressedkWord32NoWriteBarrierOperator>,
    ) -> Self {
        Self { base: __optional_move_assign_base::<Ptr<Operator>>::with_in_place_t_and_store_pairk_compressedk_word32_no_write_barrier_operator(IN_PLACE, __v) }
    }

    #[inline]
    pub unsafe fn from_value_store_pairk_tagged_pointerk_compressed_no_write_barrier_operator(
        __v: Ptr<StorePairkTaggedPointerkCompressedNoWriteBarrierOperator>,
    ) -> Self {
        Self { base: __optional_move_assign_base::<Ptr<Operator>>::with_in_place_t_and_store_pairk_tagged_pointerk_compressed_no_write_barrier_operator(IN_PLACE, __v) }
    }

    #[inline]
    pub unsafe fn from_value_store_pairk_tagged_pointerk_compressed_pointer_no_write_barrier_operator(
        __v: Ptr<StorePairkTaggedPointerkCompressedPointerNoWriteBarrierOperator>,
    ) -> Self {
        Self { base: __optional_move_assign_base::<Ptr<Operator>>::with_in_place_t_and_store_pairk_tagged_pointerk_compressed_pointer_no_write_barrier_operator(IN_PLACE, __v) }
    }

    #[inline]
    pub unsafe fn from_value_store_pairk_tagged_pointerk_tagged_no_write_barrier_operator(
        __v: Ptr<StorePairkTaggedPointerkTaggedNoWriteBarrierOperator>,
    ) -> Self {
        Self { base: __optional_move_assign_base::<Ptr<Operator>>::with_in_place_t_and_store_pairk_tagged_pointerk_tagged_no_write_barrier_operator(IN_PLACE, __v) }
    }

    #[inline]
    pub unsafe fn from_value_store_pairk_tagged_pointerk_tagged_pointer_no_write_barrier_operator(
        __v: Ptr<StorePairkTaggedPointerkTaggedPointerNoWriteBarrierOperator>,
    ) -> Self {
        Self { base: __optional_move_assign_base::<Ptr<Operator>>::with_in_place_t_and_store_pairk_tagged_pointerk_tagged_pointer_no_write_barrier_operator(IN_PLACE, __v) }
    }

    #[inline]
    pub unsafe fn from_value_store_pairk_tagged_pointerk_tagged_signed_no_write_barrier_operator(
        __v: Ptr<StorePairkTaggedPointerkTaggedSignedNoWriteBarrierOperator>,
    ) -> Self {
        Self { base: __optional_move_assign_base::<Ptr<Operator>>::with_in_place_t_and_store_pairk_tagged_pointerk_tagged_signed_no_write_barrier_operator(IN_PLACE, __v) }
    }

    #[inline]
    pub unsafe fn from_value_store_pairk_tagged_pointerk_word32_no_write_barrier_operator(
        __v: Ptr<StorePairkTaggedPointerkWord32NoWriteBarrierOperator>,
    ) -> Self {
        Self { base: __optional_move_assign_base::<Ptr<Operator>>::with_in_place_t_and_store_pairk_tagged_pointerk_word32_no_write_barrier_operator(IN_PLACE, __v) }
    }

    #[inline]
    pub unsafe fn from_value_store_pairk_tagged_signedk_compressed_no_write_barrier_operator(
        __v: Ptr<StorePairkTaggedSignedkCompressedNoWriteBarrierOperator>,
    ) -> Self {
        Self { base: __optional_move_assign_base::<Ptr<Operator>>::with_in_place_t_and_store_pairk_tagged_signedk_compressed_no_write_barrier_operator(IN_PLACE, __v) }
    }

    #[inline]
    pub unsafe fn from_value_store_pairk_tagged_signedk_compressed_pointer_no_write_barrier_operator(
        __v: Ptr<StorePairkTaggedSignedkCompressedPointerNoWriteBarrierOperator>,
    ) -> Self {
        Self { base: __optional_move_assign_base::<Ptr<Operator>>::with_in_place_t_and_store_pairk_tagged_signedk_compressed_pointer_no_write_barrier_operator(IN_PLACE, __v) }
    }

    #[inline]
    pub unsafe fn from_value_store_pairk_tagged_signedk_tagged_no_write_barrier_operator(
        __v: Ptr<StorePairkTaggedSignedkTaggedNoWriteBarrierOperator>,
    ) -> Self {
        Self { base: __optional_move_assign_base::<Ptr<Operator>>::with_in_place_t_and_store_pairk_tagged_signedk_tagged_no_write_barrier_operator(IN_PLACE, __v) }
    }

    #[inline]
    pub unsafe fn from_value_store_pairk_tagged_signedk_tagged_pointer_no_write_barrier_operator(
        __v: Ptr<StorePairkTaggedSignedkTaggedPointerNoWriteBarrierOperator>,
    ) -> Self {
        Self { base: __optional_move_assign_base::<Ptr<Operator>>::with_in_place_t_and_store_pairk_tagged_signedk_tagged_pointer_no_write_barrier_operator(IN_PLACE, __v) }
    }

    #[inline]
    pub unsafe fn from_value_store_pairk_tagged_signedk_tagged_signed_no_write_barrier_operator(
        __v: Ptr<StorePairkTaggedSignedkTaggedSignedNoWriteBarrierOperator>,
    ) -> Self {
        Self { base: __optional_move_assign_base::<Ptr<Operator>>::with_in_place_t_and_store_pairk_tagged_signedk_tagged_signed_no_write_barrier_operator(IN_PLACE, __v) }
    }

    #[inline]
    pub unsafe fn from_value_store_pairk_tagged_signedk_word32_no_write_barrier_operator(
        __v: Ptr<StorePairkTaggedSignedkWord32NoWriteBarrierOperator>,
    ) -> Self {
        Self { base: __optional_move_assign_base::<Ptr<Operator>>::with_in_place_t_and_store_pairk_tagged_signedk_word32_no_write_barrier_operator(IN_PLACE, __v) }
    }

    #[inline]
    pub unsafe fn from_value_store_pairk_taggedk_compressed_no_write_barrier_operator(
        __v: Ptr<StorePairkTaggedkCompressedNoWriteBarrierOperator>,
    ) -> Self {
        Self { base: __optional_move_assign_base::<Ptr<Operator>>::with_in_place_t_and_store_pairk_taggedk_compressed_no_write_barrier_operator(IN_PLACE, __v) }
    }

    #[inline]
    pub unsafe fn from_value_store_pairk_taggedk_compressed_pointer_no_write_barrier_operator(
        __v: Ptr<StorePairkTaggedkCompressedPointerNoWriteBarrierOperator>,
    ) -> Self {
        Self { base: __optional_move_assign_base::<Ptr<Operator>>::with_in_place_t_and_store_pairk_taggedk_compressed_pointer_no_write_barrier_operator(IN_PLACE, __v) }
    }

    #[inline]
    pub unsafe fn from_value_store_pairk_taggedk_tagged_no_write_barrier_operator(
        __v: Ptr<StorePairkTaggedkTaggedNoWriteBarrierOperator>,
    ) -> Self {
        Self { base: __optional_move_assign_base::<Ptr<Operator>>::with_in_place_t_and_store_pairk_taggedk_tagged_no_write_barrier_operator(IN_PLACE, __v) }
    }

    #[inline]
    pub unsafe fn from_value_store_pairk_taggedk_tagged_pointer_no_write_barrier_operator(
        __v: Ptr<StorePairkTaggedkTaggedPointerNoWriteBarrierOperator>,
    ) -> Self {
        Self { base: __optional_move_assign_base::<Ptr<Operator>>::with_in_place_t_and_store_pairk_taggedk_tagged_pointer_no_write_barrier_operator(IN_PLACE, __v) }
    }

    #[inline]
    pub unsafe fn from_value_store_pairk_taggedk_tagged_signed_no_write_barrier_operator(
        __v: Ptr<StorePairkTaggedkTaggedSignedNoWriteBarrierOperator>,
    ) -> Self {
        Self { base: __optional_move_assign_base::<Ptr<Operator>>::with_in_place_t_and_store_pairk_taggedk_tagged_signed_no_write_barrier_operator(IN_PLACE, __v) }
    }

    #[inline]
    pub unsafe fn from_value_store_pairk_taggedk_word32_no_write_barrier_operator(
        __v: Ptr<StorePairkTaggedkWord32NoWriteBarrierOperator>,
    ) -> Self {
        Self { base: __optional_move_assign_base::<Ptr<Operator>>::with_in_place_t_and_store_pairk_taggedk_word32_no_write_barrier_operator(IN_PLACE, __v) }
    }

    #[inline]
    pub unsafe fn from_value_store_pairk_word32k_compressed_no_write_barrier_operator(
        __v: Ptr<StorePairkWord32kCompressedNoWriteBarrierOperator>,
    ) -> Self {
        Self { base: __optional_move_assign_base::<Ptr<Operator>>::with_in_place_t_and_store_pairk_word32k_compressed_no_write_barrier_operator(IN_PLACE, __v) }
    }

    #[inline]
    pub unsafe fn from_value_store_pairk_word32k_compressed_pointer_no_write_barrier_operator(
        __v: Ptr<StorePairkWord32kCompressedPointerNoWriteBarrierOperator>,
    ) -> Self {
        Self { base: __optional_move_assign_base::<Ptr<Operator>>::with_in_place_t_and_store_pairk_word32k_compressed_pointer_no_write_barrier_operator(IN_PLACE, __v) }
    }

    #[inline]
    pub unsafe fn from_value_store_pairk_word32k_tagged_no_write_barrier_operator(
        __v: Ptr<StorePairkWord32kTaggedNoWriteBarrierOperator>,
    ) -> Self {
        Self { base: __optional_move_assign_base::<Ptr<Operator>>::with_in_place_t_and_store_pairk_word32k_tagged_no_write_barrier_operator(IN_PLACE, __v) }
    }

    #[inline]
    pub unsafe fn from_value_store_pairk_word32k_tagged_pointer_no_write_barrier_operator(
        __v: Ptr<StorePairkWord32kTaggedPointerNoWriteBarrierOperator>,
    ) -> Self {
        Self { base: __optional_move_assign_base::<Ptr<Operator>>::with_in_place_t_and_store_pairk_word32k_tagged_pointer_no_write_barrier_operator(IN_PLACE, __v) }
    }

    #[inline]
    pub unsafe fn from_value_store_pairk_word32k_tagged_signed_no_write_barrier_operator(
        __v: Ptr<StorePairkWord32kTaggedSignedNoWriteBarrierOperator>,
    ) -> Self {
        Self { base: __optional_move_assign_base::<Ptr<Operator>>::with_in_place_t_and_store_pairk_word32k_tagged_signed_no_write_barrier_operator(IN_PLACE, __v) }
    }

    #[inline]
    pub unsafe fn from_value_store_pairk_word32k_word32_no_write_barrier_operator(
        __v: Ptr<StorePairkWord32kWord32NoWriteBarrierOperator>,
    ) -> Self {
        Self { base: __optional_move_assign_base::<Ptr<Operator>>::with_in_place_t_and_store_pairk_word32k_word32_no_write_barrier_operator(IN_PLACE, __v) }
    }

    #[inline]
    pub unsafe fn from_value_store_pairk_word64k_word64_no_write_barrier_operator(
        __v: Ptr<StorePairkWord64kWord64NoWriteBarrierOperator>,
    ) -> Self {
        Self { base: __optional_move_assign_base::<Ptr<Operator>>::with_in_place_t_and_store_pairk_word64k_word64_no_write_barrier_operator(IN_PLACE, __v) }
    }
}

impl optional_2<f64> {
    #[inline]
    pub unsafe fn from_value_i32(__v: i32) -> Self {
        Self { base: __optional_move_assign_base::<f64>::with_in_place_t_and__i32(IN_PLACE, __v) }
    }

    #[inline]
    pub unsafe fn assign_value(&self, __v: i32) -> Ptr<Self> {
        if self.has_value() {
            *self.__get_mut().m() = __v as f64;
        } else {
            self.__construct::<i32, i32>(__v);
        }
        self.p()
    }

    #[inline]
    pub unsafe fn value_or_f64(&self, __v: Ptr<u32>) -> f64 {
        if self.has_value() { *self.__get() } else { *__v as f64 }
    }

    #[inline]
    pub unsafe fn value_or_move_i32(&self, __v: Ptr<i32>) -> f64 {
        if self.has_value() { *self.__get_mut() } else { *__v as f64 }
    }
}

impl optional_2<i32> {
    #[inline]
    pub unsafe fn from_value_u32(__v: u32) -> Self {
        Self { base: __optional_move_assign_base::<i32>::with_in_place_t_and__u32(IN_PLACE, __v) }
    }
}

impl OptionalFnFunction_4 {
    #[inline]
    pub unsafe fn construct_from_value_clear_flushed_js_functions_closure(
        &self,
        __v: Ptr<ClearFlushedJsFunctionsClosure>,
    ) {
        self.p()
            .cast::<OptionalMoveAssignBaseFnFunction_4>()
            .construct_with_in_place_t::<_, Ptr<ClearFlushedJsFunctionsClosure>>(IN_PLACE, __v);
    }
}

impl optional<function<*const __policy_storage, *mut Node>, OptionalMoveBaseFnFunction_21> {
    #[inline]
    pub unsafe fn construct_from_value_js_call_reducer_assembler_closure(
        &self,
        __v: Ptr<JSCallReducerAssemblerClosure>,
    ) {
        self.p().cast::<OptionalMoveAssignBaseFalse<function<*const __policy_storage, *mut Node>, OptionalMoveBaseFnFunction_21>>().construct_with_in_place_t::<_, JSCallReducerAssemblerClosure>(IN_PLACE, __v);
    }

    #[inline]
    pub unsafe fn construct_from_value_build_element_access_for_typed_array_or_rab_gsab_typed_array_closure(
        &self,
        __v: Ptr<JSNativeContextSpecializationBuildElementAccessForTypedArrayOrRabGsabTypedArrayClosure>,
    ) {
        self.p().cast::<OptionalMoveAssignBaseFalse<function<*const __policy_storage, *mut Node>, OptionalMoveBaseFnFunction_21>>().construct_with_in_place_t::<_, JSNativeContextSpecializationBuildElementAccessForTypedArrayOrRabGsabTypedArrayClosure>(IN_PLACE, __v);
    }

    #[inline]
    pub unsafe fn construct_from_value_build_element_access_for_typed_array_or_rab_gsab_typed_array_closure_2(
        &self,
        __v: Ptr<JSNativeContextSpecializationBuildElementAccessForTypedArrayOrRabGsabTypedArrayClosure_2>,
    ) {
        self.p().cast::<OptionalMoveAssignBaseFalse<function<*const __policy_storage, *mut Node>, OptionalMoveBaseFnFunction_21>>().construct_with_in_place_t::<_, JSNativeContextSpecializationBuildElementAccessForTypedArrayOrRabGsabTypedArrayClosure_2>(IN_PLACE, __v);
    }

    #[inline]
    pub unsafe fn construct_from_value_build_element_access_for_typed_array_or_rab_gsab_typed_array_closure_3(
        &self,
        __v: Ptr<JSNativeContextSpecializationBuildElementAccessForTypedArrayOrRabGsabTypedArrayClosure_3>,
    ) {
        self.p().cast::<OptionalMoveAssignBaseFalse<function<*const __policy_storage, *mut Node>, OptionalMoveBaseFnFunction_21>>().construct_with_in_place_t::<_, JSNativeContextSpecializationBuildElementAccessForTypedArrayOrRabGsabTypedArrayClosure_3>(IN_PLACE, __v);
    }

    #[inline]
    pub unsafe fn construct_from_value_build_element_access_for_typed_array_or_rab_gsab_typed_array_closure_4(
        &self,
        __v: Ptr<JSNativeContextSpecializationBuildElementAccessForTypedArrayOrRabGsabTypedArrayClosure_4>,
    ) {
        self.p().cast::<OptionalMoveAssignBaseFalse<function<*const __policy_storage, *mut Node>, OptionalMoveBaseFnFunction_21>>().construct_with_in_place_t::<_, JSNativeContextSpecializationBuildElementAccessForTypedArrayOrRabGsabTypedArrayClosure_4>(IN_PLACE, __v);
    }
}

impl optional_3<optional_2<usize>> {
    #[inline]
    pub unsafe fn from_value_usize(__v: usize) -> Self {
        Self {
            base: __optional_move_assign_base::<optional_2<usize>>::with_in_place_t_and__in_place_t_usize(
                IN_PLACE, __v,
            ),
        }
    }
}

impl optional<pair<JitPageReference, JitPageReference>, OptionalMoveBaseJitPageReference> {
    #[inline]
    pub unsafe fn from_value_jit_page_reference(__v: Ptr<pair<JitPageReference, JitPageReference>>) -> Self {
        Self {
            base: OptionalMoveAssignBaseFalse::<
                pair<JitPageReference, JitPageReference>,
                OptionalMoveBaseJitPageReference,
            >::with_in_place_t_jit_page_reference(IN_PLACE, __v),
            _of: PhantomData,
        }
    }
}

impl optional<weak_ptr<NativeModule>, OptionalMoveBaseNativeModule> {
    #[inline]
    pub unsafe fn from_value_native_module(__v: shared_ptr<NativeModule>) -> Self {
        Self { base: OptionalMoveAssignBaseFalse::<weak_ptr<NativeModule>, OptionalMoveBaseNativeModule>::with_in_place_t_native_module(IN_PLACE, __v), _of: PhantomData }
    }
}

impl optional_2<u32> {
    #[inline]
    pub unsafe fn from_value_i32(__v: i32) -> Self {
        Self { base: __optional_move_assign_base::<u32>::with_in_place_t_and__i32(IN_PLACE, __v) }
    }

    #[inline]
    pub unsafe fn from_value_usize(__v: usize) -> Self {
        Self { base: __optional_move_assign_base::<u32>::with_in_place_t_and__usize(IN_PLACE, __v) }
    }

    /// LWG2756: conditionally explicit conversion from const optional<_Up>&
    #[inline]
    pub unsafe fn from_unit(__v: Ptr<optional_3<Unit>>) -> Self {
        let this = Self { base: __optional_move_assign_base::<u32>::new_2() };
        this.__construct_from_unit(__v);
        this
    }

    #[inline]
    pub unsafe fn assign_value(&self, __v: i32) -> Ptr<Self> {
        if self.has_value() {
            *self.__get_mut().m() = __v as u32;
        } else {
            self.__construct::<i32, i32>(__v);
        }
        self.p()
    }

    #[inline]
    pub unsafe fn value_or_u32(&self, __v: Ptr<i32>) -> u32 {
        if self.has_value() { *self.__get() } else { *__v as u32 }
    }
}

impl optional_2<usize> {
    #[inline]
    pub unsafe fn from_value_f64(__v: f64) -> Self {
        Self { base: __optional_move_assign_base::<usize>::with_in_place_t_and__f64(IN_PLACE, __v) }
    }

    #[inline]
    pub unsafe fn from_value_isize(__v: isize) -> Self {
        Self { base: __optional_move_assign_base::<usize>::with_in_place_t_and__isize(IN_PLACE, __v) }
    }

    #[inline]
    pub unsafe fn from_value_u32(__v: u32) -> Self {
        Self { base: __optional_move_assign_base::<usize>::with_in_place_t_and__u32(IN_PLACE, __v) }
    }

    #[inline]
    pub unsafe fn assign_value(&self, __v: i32) -> Ptr<Self> {
        if self.has_value() {
            *self.__get_mut().m() = __v as usize;
        } else {
            self.__construct::<i32, i32>(__v);
        }
        self.p()
    }

    #[inline]
    pub unsafe fn value_or_usize(&self, __v: Ptr<i32>) -> usize {
        if self.has_value() { *self.__get() } else { *__v as usize }
    }
}

impl optional_3<MaybeDirectHandle<Object>> {
    #[inline]
    pub unsafe fn from_value_seq_one_byte_string(__v: DirectHandle<SeqOneByteString>) -> Self {
        Self { base: __optional_move_assign_base::<MaybeDirectHandle<Object>>::with_in_place_t_and_in_place_t_seq_one_byte_string(IN_PLACE, __v) }
    }

    #[inline]
    pub unsafe fn from_value_seq_two_byte_string(__v: DirectHandle<SeqTwoByteString>) -> Self {
        Self { base: __optional_move_assign_base::<MaybeDirectHandle<Object>>::with_in_place_t_and_in_place_t_seq_two_byte_string(IN_PLACE, __v) }
    }
}

impl optional_2<Ptr<VariableProxy>> {
    #[inline]
    pub unsafe fn from_value_ptrrtcvoid(__v: Ptr<Ptr<rt::c_void>>) -> Self {
        Self { base: __optional_move_assign_base::<Ptr<VariableProxy>>::with_in_place_t_and_ptrrtcvoid(IN_PLACE, __v) }
    }
}

impl optional_3<types::Type> {
    #[inline]
    pub unsafe fn from_value_float64_type(__v: Ptr<Float64Type>) -> Self {
        Self { base: __optional_move_assign_base::<types::Type>::with_in_place_t_and_float64_type(IN_PLACE, __v) }
    }
}

impl optional_2<Ptr<ValueNode>> {
    #[inline]
    pub unsafe fn from_value_float64_constant(__v: Ptr<Float64Constant>) -> Self {
        Self {
            base: __optional_move_assign_base::<Ptr<ValueNode>>::with_in_place_t_and_float64_constant(IN_PLACE, __v),
        }
    }
}

impl optional_3<ValueType> {
    #[inline]
    pub unsafe fn from_value_independent_heap_type(__v: IndependentHeapType) -> Self {
        Self {
            base: __optional_move_assign_base::<ValueType>::with_in_place_t_and_independent_heap_type(IN_PLACE, __v),
        }
    }

    #[inline]
    pub unsafe fn from_value_independent_value_type(__v: IndependentValueType) -> Self {
        Self {
            base: __optional_move_assign_base::<ValueType>::with_in_place_t_and_independent_value_type(IN_PLACE, __v),
        }
    }
}

impl OptionalString16 {
    #[inline]
    pub unsafe fn from_value_string16(__v: Ptr<String16>) -> Self {
        Self { base: OptionalMoveAssignBaseString16::with_in_place_t_string16(IN_PLACE, __v), _of: PhantomData }
    }

    #[inline]
    pub unsafe fn assign_value_string16(&self, __v: Ptr<String16>) -> Ptr<Self> {
        if __optional_storage_base::<String16, __optional_destruct_base<String16>>::has_value(&self.base) {
            __optional_storage_base::<String16, __optional_destruct_base<String16>>::__get_mut(&self.base)
                .assign_move(__v);
        } else {
            __optional_storage_base::<String16, __optional_destruct_base<String16>>::__construct::<
                String16,
                Ptr<String16>,
            >(&self.base, __v);
        }
        self.p()
    }

    #[inline]
    pub unsafe fn value_or_i8_array(&self, ret: Ptr<String16>, __v: Ptr<[i8; 1]>) {
        if __optional_storage_base::<String16, __optional_destruct_base<String16>>::has_value(&self.base) {
            *ret.m() = String16::new_copy(
                __optional_storage_base::<String16, __optional_destruct_base<String16>>::__get(&self.base),
            );
        } else {
            ret.construct_from_str(__v.cast());
        }
    }

    #[inline]
    pub unsafe fn value_or_str(&self, ret: Ptr<String16>, __v: Ptr<Ptr<i8>>) {
        if __optional_storage_base::<String16, __optional_destruct_base<String16>>::has_value(&self.base) {
            *ret.m() = String16::new_copy(
                __optional_storage_base::<String16, __optional_destruct_base<String16>>::__get(&self.base),
            );
        } else {
            ret.construct_from_str(*__v);
        }
    }

    #[inline]
    pub unsafe fn value_or_string16(&self, ret: Ptr<String16>, __v: Ptr<String16>) {
        *ret.m() = if __optional_storage_base::<String16, __optional_destruct_base<String16>>::has_value(&self.base) {
            String16::new_copy(__optional_storage_base::<String16, __optional_destruct_base<String16>>::__get(
                &self.base,
            ))
        } else {
            String16::new_copy(__v)
        };
    }

    #[inline]
    pub unsafe fn value_or_string16_move(&self, ret: Ptr<String16>, __v: Ptr<String16>) {
        *ret.m() = if __optional_storage_base::<String16, __optional_destruct_base<String16>>::has_value(&self.base) {
            String16::new_copy(__optional_storage_base::<String16, __optional_destruct_base<String16>>::__get(
                &self.base,
            ))
        } else {
            String16::new_move(__v)
        };
    }
}

impl OptionalMutexGuard {
    #[inline]
    pub unsafe fn with_value(__v: Ptr<Mutex>) -> Self {
        Self {
            base: OptionalMoveAssignBaseMutexGuard::with_in_place_t::<_, Ptr<Mutex>>(IN_PLACE, __v),
            _of: PhantomData,
        }
    }

    #[inline]
    pub unsafe fn emplace(&self, __args: Ptr<Mutex>) -> Ptr<MutexGuard> {
        __optional_destruct_base::<MutexGuard>::reset_2(&self.base);
        __optional_storage_base::<MutexGuard, __optional_destruct_base<MutexGuard>>::__construct_mutex(
            &self.base, __args,
        );
        __optional_storage_base::<MutexGuard, __optional_destruct_base<MutexGuard>>::__get_mut(&self.base)
    }
}

impl OptionalRwxMemoryWriteScope {
    #[inline]
    pub unsafe fn with_value(__v: Ptr<[i8; 22]>) -> Self {
        Self {
            base: OptionalMoveAssignBaseRwxMemoryWriteScope::with_in_place_t_rwx_memory_write_scope(IN_PLACE, __v),
            _of: PhantomData,
        }
    }
}

impl OptionalBasicBlockRef {
    #[inline]
    pub unsafe fn construct_with_basic_block_ref(&self, __v: Ptr<BasicBlockRef>) {
        self.p()
            .cast::<OptionalMoveAssignBaseBasicBlockRef>()
            .construct_with_in_place_t::<_, Ptr<Ptr<BasicBlockRef>>>(IN_PLACE, __v);
    }
}

impl optional_3<ModuleWireBytes> {
    #[inline]
    pub unsafe fn with_u8(__v: span<u8>) -> Self {
        Self { base: __optional_move_assign_base::<ModuleWireBytes>::with_in_place_t_and__u8(IN_PLACE, __v) }
    }
}

impl optional_3<optional_2<u32>> {
    #[inline]
    pub unsafe fn from_unit(__v: Ptr<optional_3<optional_3<Unit>>>) -> Self {
        let this = Self { base: __optional_move_assign_base::new() };
        OptionalStorageBaseUnitValue::__construct_from_unit_optional(&this.base, __v);
        this
    }
}

impl optional_3<OpIndex> {
    /// LWG2756: conditionally explicit conversion from optional<_Up>&&
    #[inline]
    pub unsafe fn from_word32(__v: Ptr<optional_3<V<Word32>>>) -> Self {
        let this = Self { base: __optional_move_assign_base::new() };
        this.base.__construct_from_word32(__v);
        this
    }
}

impl optional<pair<MaybeObjectHandle, MaybeObjectHandle>, OptionalMoveBaseMaybeObjectHandle> {
    #[inline]
    pub unsafe fn assign_value(&self, __v: Ptr<pair<MaybeObjectHandle, MaybeObjectHandle>>) -> Ptr<Self> {
        if OptionalStorageBaseMaybeObjectHandle::has_value_2(&self.base) {
            OptionalStorageBaseMaybeObjectHandle::__get_mut(&self.base).assign_move(__v);
        } else {
            OptionalStorageBaseMaybeObjectHandle::__construct::<
                pair<MaybeObjectHandle, MaybeObjectHandle>,
                Ptr<pair<MaybeObjectHandle, MaybeObjectHandle>>,
            >(&self.base, __v);
        }
        self.p()
    }
}

impl OptionalStringBasicString {
    #[inline]
    pub unsafe fn assign_value_string_basic_string_2(&self, __v: Ptr<string>) -> Ptr<Self> {
        if __optional_storage_base::<string, __optional_destruct_base<string>>::has_value(&self.base) {
            __optional_storage_base::<string, __optional_destruct_base<string>>::__get_mut(&self.base).assign_move(__v);
        } else {
            __optional_storage_base::<string, __optional_destruct_base<string>>::__construct::<string, Ptr<string>>(
                &self.base, __v,
            );
        }
        self.p()
    }
}

impl optional_3<tuple_0> {
    #[inline]
    pub unsafe fn assign_value_tuple(&self, __v: Ptr<tuple_0>) -> Ptr<Self> {
        if !self.base.has_value() {
            self.base.__construct::<Ptr<tuple_0>, tuple_0>(*__v);
        }
        self.p()
    }
}

impl OptionalObject {
    #[inline]
    pub unsafe fn assign_value(&self, __v: Ptr<TupleObjectWord32V>) -> Ptr<Self> {
        if self.base.base.base.base.base.has_value() {
            __optional_storage_base::<TupleObjectWord32V, OptionalDestructBaseTrue<TupleObjectWord32V>>::__get_mut(
                &self.base,
            )
            .assign(__v);
        } else {
            __optional_storage_base::<TupleObjectWord32V, OptionalDestructBaseTrue<TupleObjectWord32V>>::__construct::<
                Ptr<TupleObjectWord32V>,
                TupleObjectWord32V,
            >(&self.base, *__v);
        }
        self.p()
    }
}

impl optional_2<u8> {
    #[inline]
    pub unsafe fn assign_value(&self, __v: i8) -> Ptr<Self> {
        if self.has_value() {
            *self.__get_mut().m() = __v as u8;
        } else {
            self.__construct::<i8, i8>(__v);
        }
        self.p()
    }
}

impl OptionalVirtualMemory {
    #[inline]
    pub unsafe fn assign_value(&self, __v: Ptr<VirtualMemory>) -> Ptr<Self> {
        if __optional_storage_base::<VirtualMemory, __optional_destruct_base<VirtualMemory>>::has_value(&self.base) {
            __optional_storage_base::<VirtualMemory, __optional_destruct_base<VirtualMemory>>::__get_mut(&self.base)
                .assign_move(__v);
        } else {
            __optional_storage_base::<VirtualMemory, __optional_destruct_base<VirtualMemory>>::__construct::<
                VirtualMemory,
                Ptr<VirtualMemory>,
            >(&self.base, __v);
        }
        self.p()
    }
}

impl optional_3<FeedbackSource> {
    #[inline]
    pub unsafe fn assign_value_feedback_source(&self, __v: Ptr<FeedbackSource>) -> Ptr<Self> {
        if self.base.has_value_2() {
            self.base.__get_mut().assign(__v);
        } else {
            self.base.__construct::<Ptr<FeedbackSource>, FeedbackSource>(*__v);
        }
        self.p()
    }
}

impl optional<FixedOpIndexSidetable<OperationStateLiveness>, OptionalMoveBaseOperationStateLiveness> {
    #[inline]
    pub unsafe fn assign_value(&self, __v: Ptr<FixedOpIndexSidetable<OperationStateLiveness>>) -> Ptr<Self> {
        if OptionalStorageBaseOperationStateLiveness::has_value(&self.base) {
            OptionalStorageBaseOperationStateLiveness::__get_mut(&self.base).assign_move(__v);
        } else {
            OptionalStorageBaseOperationStateLiveness::__construct::<
                FixedOpIndexSidetable<OperationStateLiveness>,
                Ptr<FixedOpIndexSidetable<OperationStateLiveness>>,
            >(&self.base, __v);
        }
        self.p()
    }
}

impl optional<PendingSplice<MaglevGraphOptimizer>, OptionalMoveBasePendingSplice_2> {
    #[inline]
    pub unsafe fn assign_value(&self, __v: Ptr<PendingSplice<MaglevGraphOptimizer>>) -> Ptr<Self> {
        if OptionalStorageBasePendingSplice_2::has_value(&self.base) {
            OptionalStorageBasePendingSplice_2::__get_mut(&self.base).assign_move(__v);
        } else {
            OptionalStorageBasePendingSplice_2::__construct::<
                PendingSplice<MaglevGraphOptimizer>,
                Ptr<PendingSplice<MaglevGraphOptimizer>>,
            >(&self.base, __v);
        }
        self.p()
    }
}

impl optional_3<WasmCompilationUnit> {
    #[inline]
    pub unsafe fn assign_value_wasm_compilation_unit(&self, __v: Ptr<WasmCompilationUnit>) -> Ptr<Self> {
        if self.base.has_value() {
            self.base.__get_mut().assign(__v);
        } else {
            self.base.__construct::<Ptr<WasmCompilationUnit>, WasmCompilationUnit>(*__v);
        }
        self.p()
    }
}

impl OptionalBinary {
    #[inline]
    pub unsafe fn assign_value(&self, __v: Ptr<Binary>) -> Ptr<Self> {
        if __optional_storage_base::<Binary, __optional_destruct_base<Binary>>::has_value(&self.base) {
            __optional_storage_base::<Binary, __optional_destruct_base<Binary>>::__get_mut(&self.base).assign_move(__v);
        } else {
            __optional_storage_base::<Binary, __optional_destruct_base<Binary>>::__construct::<Binary, Ptr<Binary>>(
                &self.base, __v,
            );
        }
        self.p()
    }
}

impl OptionalSegmentedTableSegmentCompactionResult {
    #[inline]
    pub unsafe fn emplace_segmented_table_segment(
        &self,
        __args: Ptr<SegmentedTableSegment<ExternalPointerTableEntry, 536870912>>,
        __args_2: Ptr<CompactionResult>,
    ) -> Ptr<pair<SegmentedTableSegment<ExternalPointerTableEntry, 536870912>, CompactionResult>> {
        OptionalDestructBaseSegmentedTableSegment::reset(&self.base);
        OptionalStorageBaseSegmentedTableSegment::__construct_segmented_table_segment(&self.base, *__args, *__args_2);
        OptionalStorageBaseSegmentedTableSegment::__get_mut(&self.base)
    }
}

impl OptionalBitVector {
    #[inline]
    pub unsafe fn emplace(&self, __args: Ptr<i32>, __args_2: Ptr<Ptr<Zone>>) -> Ptr<BitVector> {
        OptionalDestructBaseTrue::<BitVector>::reset(&self.base);
        __optional_storage_base::<BitVector, OptionalDestructBaseTrue<BitVector>>::__construct_move::<i32, Ptr<Zone>>(
            &self.base, *__args, *__args_2,
        );
        __optional_storage_base::<BitVector, OptionalDestructBaseTrue<BitVector>>::__get_mut(&self.base)
    }
}

impl OptionalCompactionSpace {
    #[inline]
    pub unsafe fn emplace(
        &self,
        __args: Ptr<Ptr<Heap>>,
        __args_2: Ptr<AllocationSpace>,
        __args_3: Ptr<Executability>,
        __args_4: Ptr<CompactionSpaceKind>,
        __args_5: Ptr<DestinationHeap>,
    ) -> Ptr<CompactionSpace> {
        self.p().cast::<__optional_destruct_base<CompactionSpace>>().reset_compaction_space();
        self.p()
            .cast::<__optional_storage_base<CompactionSpace, __optional_destruct_base<CompactionSpace>>>()
            .__construct_5::<AllocationSpace, Executability, Heap, CompactionSpaceKind, DestinationHeap>(
            *__args, *__args_2, *__args_3, *__args_4, *__args_5,
        );
        self.p()
            .cast::<__optional_storage_base<CompactionSpace, __optional_destruct_base<CompactionSpace>>>()
            .__get_mut()
    }
}

impl OptionalCpuFeatureScope {
    #[inline]
    pub unsafe fn emplace(
        &self,
        __args: Ptr<Ptr<LiftoffAssembler>>,
        __args_2: Ptr<CpuFeature>,
    ) -> Ptr<CpuFeatureScope> {
        __optional_destruct_base::<CpuFeatureScope>::reset(&self.base);
        __optional_storage_base::<CpuFeatureScope, __optional_destruct_base<CpuFeatureScope>>::__construct_8::<
            LiftoffAssembler,
            CpuFeature,
            AssemblerBase,
        >(&self.base, *__args, *__args_2);
        __optional_storage_base::<CpuFeatureScope, __optional_destruct_base<CpuFeatureScope>>::__get_mut(&self.base)
    }
}

impl OptionalFeedbackNexus {
    #[inline]
    pub unsafe fn emplace_isolate(
        &self,
        __args: Ptr<Ptr<Isolate>>,
        __args_2: Ptr<Handle_2<FeedbackVector>>,
        __args_3: Ptr<FeedbackSlot>,
    ) -> Ptr<FeedbackNexus> {
        self.p().cast::<OptionalDestructBaseTrue<FeedbackNexus>>().reset();
        self.p()
            .cast::<__optional_storage_base<FeedbackNexus, OptionalDestructBaseTrue<FeedbackNexus>>>()
            .__construct_feedback_nexus(*__args, *__args_2, *__args_3);
        self.p().cast::<__optional_storage_base<FeedbackNexus, OptionalDestructBaseTrue<FeedbackNexus>>>().__get_mut()
    }

    #[inline]
    pub unsafe fn arrow_mut_feedback_nexus(&self) -> Ptr<FeedbackNexus> {
        rt::check!(self.p().cast::<__optional_storage_base<FeedbackNexus, OptionalDestructBaseTrue<FeedbackNexus>>>().has_value_2(), __libcpp_verbose_abort(c"%s".as_ptr(), c"optional.h:523: libc++ Hardening assertion this->has_value() failed: optional operator-> called on a disengaged value\n".as_ptr() as *mut i8));
        self.p().cast::<__optional_storage_base<FeedbackNexus, OptionalDestructBaseTrue<FeedbackNexus>>>().__get_mut()
    }
}

impl OptionalHandlerTable {
    #[inline]
    pub unsafe fn emplace_bytecode_array(&self, __args: Ptr<Tagged<BytecodeArray>>) -> Ptr<HandlerTable> {
        OptionalDestructBaseTrue::<HandlerTable>::reset(&self.base);
        __optional_storage_base::<HandlerTable, OptionalDestructBaseTrue<HandlerTable>>::__construct::<
            Tagged<BytecodeArray>,
            Tagged<BytecodeArray>,
        >(&self.base, *__args);
        __optional_storage_base::<HandlerTable, OptionalDestructBaseTrue<HandlerTable>>::__get_mut(&self.base)
    }
}

impl optional<WriteBarrierPromise, OptionalMoveBaseWriteBarrierPromise> {
    #[inline]
    pub unsafe fn emplace(&self, __args: Ptr<WriteBarrierPromise>) -> Ptr<WriteBarrierPromise> {
        OptionalDestructBaseTrue::<WriteBarrierPromise>::reset(&self.base);
        __optional_storage_base::<WriteBarrierPromise, OptionalDestructBaseTrue<WriteBarrierPromise>>::__construct::<
            WriteBarrierPromise,
            WriteBarrierPromise,
        >(&self.base, *__args);
        __optional_storage_base::<WriteBarrierPromise, OptionalDestructBaseTrue<WriteBarrierPromise>>::__get_mut(
            &self.base,
        )
    }

    #[inline]
    pub unsafe fn deref_mut(&self) -> Ptr<WriteBarrierPromise> {
        rt::check!(self.base.base.base.base.base.has_value(), __libcpp_verbose_abort(c"%s".as_ptr(), c"optional.h:504: libc++ Hardening assertion this->has_value() failed: optional operator* called on a disengaged value\n".as_ptr() as *mut i8));
        __optional_storage_base::<WriteBarrierPromise, OptionalDestructBaseTrue<WriteBarrierPromise>>::__get_mut(
            &self.base,
        )
    }
}

impl OptionalMarkingWorklistsLocal {
    #[inline]
    pub unsafe fn emplace(&self, __args: Ptr<Ptr<MarkingWorklists>>) -> Ptr<MarkingWorklistsLocal> {
        self.p().cast::<__optional_destruct_base<MarkingWorklistsLocal>>().reset_marking_worklists_local();
        self.p()
            .cast::<__optional_storage_base<MarkingWorklistsLocal, __optional_destruct_base<MarkingWorklistsLocal>>>()
            .__construct_4::<Ptr<MarkingWorklists>, _>(*__args);
        self.p()
            .cast::<__optional_storage_base<MarkingWorklistsLocal, __optional_destruct_base<MarkingWorklistsLocal>>>()
            .__get_mut()
    }
}

impl OptionalPreParser {
    #[inline]
    pub unsafe fn emplace(
        &self,
        __args: Ptr<Ptr<Zone>>,
        __args_2: Ptr<Ptr<Scanner>>,
        __args_3: Ptr<usize>,
        __args_4: Ptr<Ptr<AstValueFactory>>,
        __args_5: Ptr<Ptr<PendingCompilationErrorHandler>>,
        __args_6: Ptr<Ptr<rt::c_void>>,
        __args_7: Ptr<Ptr<rt::c_void>>,
        __args_8: Ptr<UnoptimizedCompileFlags>,
        __args_9: Ptr<bool>,
    ) -> Ptr<PreParser> {
        self.p().cast::<__optional_destruct_base<PreParser>>().reset_pre_parser();
        self.p()
            .cast::<__optional_storage_base<PreParser, __optional_destruct_base<PreParser>>>()
            .__construct_ast_value_factory(
                *__args, *__args_2, *__args_3, *__args_4, *__args_5, __args_6, __args_7, *__args_8, *__args_9,
            );
        self.p().cast::<__optional_storage_base<PreParser, __optional_destruct_base<PreParser>>>().__get_mut()
    }
}

impl OptionalSharedObjectConditionalSafePublishGuard {
    #[inline]
    pub unsafe fn emplace(
        &self,
        __args: Ptr<Ptr<HeapObject>>,
        __args_2: Ptr<AllocationType>,
    ) -> Ptr<SharedObjectConditionalSafePublishGuard> {
        __optional_destruct_base::<SharedObjectConditionalSafePublishGuard>::reset_shared_object_conditional_safe_publish_guard(&self.base);
        __optional_storage_base::<
            SharedObjectConditionalSafePublishGuard,
            __optional_destruct_base<SharedObjectConditionalSafePublishGuard>,
        >::__construct_heap_object(&self.base, *__args, *__args_2);
        __optional_storage_base::<
            SharedObjectConditionalSafePublishGuard,
            __optional_destruct_base<SharedObjectConditionalSafePublishGuard>,
        >::__get_mut(&self.base)
    }
}

impl OptionalStdoutStream {
    #[inline]
    pub unsafe fn emplace(&self) -> Ptr<StdoutStream> {
        self.p().cast::<__optional_destruct_base<StdoutStream>>().reset_stdout_stream();
        self.p()
            .cast::<__optional_storage_base<StdoutStream, __optional_destruct_base<StdoutStream>>>()
            .__construct_2();
        self.p().cast::<__optional_storage_base<StdoutStream, __optional_destruct_base<StdoutStream>>>().__get_mut()
    }
}

impl crate::lib::optional::OptionalTimedHistogramScope {
    #[inline]
    pub unsafe fn emplace(
        &self,
        __args: Ptr<Ptr<TimedHistogram>>,
        __args_2: Ptr<Ptr<Isolate>>,
    ) -> Ptr<TimedHistogramScope> {
        __optional_destruct_base::<TimedHistogramScope>::reset_timed_histogram_scope(&self.base);
        __optional_storage_base::<TimedHistogramScope, __optional_destruct_base<TimedHistogramScope>>::__construct_timed_histogram(&self.base, *__args, *__args_2);
        __optional_storage_base::<TimedHistogramScope, __optional_destruct_base<TimedHistogramScope>>::__get_mut(
            &self.base,
        )
    }
}

impl OptionalZone {
    #[inline]
    pub unsafe fn emplace(&self, __args: Ptr<Ptr<AccountingAllocator>>, __args_2: Ptr<[i8; 22]>) -> Ptr<Zone> {
        self.p().cast::<__optional_destruct_base<Zone>>().reset_zone();
        self.p()
            .cast::<__optional_storage_base<Zone, __optional_destruct_base<Zone>>>()
            .__construct_accounting_allocator(*__args, __args_2);
        self.p().cast::<__optional_storage_base<Zone, __optional_destruct_base<Zone>>>().__get_mut()
    }
}

impl OptionalMemoryAnalyzer {
    #[inline]
    pub unsafe fn emplace(
        &self,
        __args: Ptr<Ptr<PipelineData>>,
        __args_2: Ptr<Ptr<Zone>>,
        __args_3: Ptr<Graph>,
        __args_4: Ptr<AllocationFolding>,
        __args_5: Ptr<bool>,
    ) -> Ptr<MemoryAnalyzer> {
        self.p().cast::<__optional_destruct_base<MemoryAnalyzer>>().reset_memory_analyzer();
        self.p()
            .cast::<__optional_storage_base<MemoryAnalyzer, __optional_destruct_base<MemoryAnalyzer>>>()
            .__construct_5::<Ptr<Zone>, Ptr<Graph>, PipelineData, AllocationFolding, bool>(
            *__args, *__args_2, __args_3, *__args_4, *__args_5,
        );
        self.p().cast::<__optional_storage_base<MemoryAnalyzer, __optional_destruct_base<MemoryAnalyzer>>>().__get_mut()
    }
}

impl OptionalPipelineData {
    #[inline]
    pub unsafe fn emplace(
        &self,
        __args: Ptr<Ptr<ZoneStats>>,
        __args_2: Ptr<TurboshaftPipelineKind>,
        __args_3: Ptr<Ptr<Isolate>>,
        __args_4: Ptr<Ptr<OptimizedCompilationInfo>>,
        __args_5: Ptr<AssemblerOptions>,
        __args_6: Ptr<i32>,
    ) -> Ptr<PipelineData> {
        self.p().cast::<__optional_destruct_base<PipelineData>>().reset_pipeline_data();
        self.p()
            .cast::<__optional_storage_base<PipelineData, __optional_destruct_base<PipelineData>>>()
            .__construct_optimized_compilation_info(*__args, *__args_2, *__args_3, *__args_4, __args_5, *__args_6);
        self.p().cast::<__optional_storage_base<PipelineData, __optional_destruct_base<PipelineData>>>().__get_mut()
    }
}

impl OptionalUseMap {
    #[inline]
    pub unsafe fn emplace(&self, __args: Ptr<Graph>, __args_2: Ptr<Ptr<Zone>>) -> Ptr<UseMap> {
        self.p().cast::<__optional_destruct_base<UseMap>>().reset();
        self.p()
            .cast::<__optional_storage_base<UseMap, __optional_destruct_base<UseMap>>>()
            .__construct_7(__args, *__args_2);
        self.p().cast::<__optional_storage_base<UseMap, __optional_destruct_base<UseMap>>>().__get_mut()
    }
}

impl OptionalGraphComponent {
    #[inline]
    pub unsafe fn emplace(&self, __args: Ptr<ZoneWithName>) -> Ptr<GraphComponent> {
        self.p().cast::<__optional_destruct_base<GraphComponent>>().reset_graph_component();
        self.p()
            .cast::<__optional_storage_base<GraphComponent, __optional_destruct_base<GraphComponent>>>()
            .__construct_4::<ZoneWithName, _>(__args);
        self.p().cast::<__optional_storage_base<GraphComponent, __optional_destruct_base<GraphComponent>>>().__get_mut()
    }
}

impl OptionalLoopInvariantPropertyFilter {
    #[inline]
    pub unsafe fn emplace_loop_effects(
        &self,
        __args: Ptr<Ptr<LoopEffects>>,
        __args_2: Ptr<ZoneSet<Ptr<ValueNode>>>,
        __args_3: Ptr<Ptr<KnownNodeAspects>>,
    ) -> Ptr<LoopInvariantPropertyFilter> {
        OptionalDestructBaseTrue::<LoopInvariantPropertyFilter>::reset(&self.base);
        __optional_storage_base::<LoopInvariantPropertyFilter, OptionalDestructBaseTrue<LoopInvariantPropertyFilter>>::__construct_loop_invariant_property_filter(&self.base, *__args, __args_2, *__args_3);
        __optional_storage_base::<LoopInvariantPropertyFilter, OptionalDestructBaseTrue<LoopInvariantPropertyFilter>>::__get_mut(&self.base)
    }
}

impl optional<MapInference<MaglevGraphBuilder>, OptionalMoveBaseMaglevGraphBuilder> {
    #[inline]
    pub unsafe fn emplace_maglev_graph_builder(
        &self,
        __args: Ptr<Ptr<MaglevGraphBuilder>>,
        __args_2: Ptr<Ptr<ValueNode>>,
    ) -> Ptr<MapInference<MaglevGraphBuilder>> {
        OptionalDestructBaseTrue::<MapInference<MaglevGraphBuilder>>::reset(&self.base);
        OptionalStorageBaseMaglevGraphBuilder::__construct_4::<Ptr<MaglevGraphBuilder>, Ptr<ValueNode>>(
            &self.base, *__args, *__args_2,
        );
        OptionalStorageBaseMaglevGraphBuilder::__get_mut(&self.base)
    }
}

impl OptionalAllocationCounter {
    #[inline]
    pub unsafe fn value_allocation_counter(&self) -> Ptr<AllocationCounter> {
        if !self
            .p()
            .cast::<__optional_storage_base<AllocationCounter, __optional_destruct_base<AllocationCounter>>>()
            .has_value()
        {
            __throw_bad_optional_access_2();
        }
        self.p()
            .cast::<__optional_storage_base<AllocationCounter, __optional_destruct_base<AllocationCounter>>>()
            .__get()
    }
}

impl optional_3<PartialDate> {
    #[inline]
    pub unsafe fn value_mut_partial_date(&self) -> Ptr<PartialDate> {
        if !self.p().cast::<__optional_storage_base<PartialDate, OptionalDestructBaseTrue<PartialDate>>>().has_value_2()
        {
            __throw_bad_optional_access_2();
        }
        self.p().cast::<__optional_storage_base<PartialDate, OptionalDestructBaseTrue<PartialDate>>>().__get_mut()
    }
}

impl OptionalUnicodeString {
    #[inline]
    pub unsafe fn value_move_unicode_string(&self) -> Ptr<UnicodeString> {
        if !self
            .p()
            .cast::<__optional_storage_base<UnicodeString, __optional_destruct_base<UnicodeString>>>()
            .has_value()
        {
            __throw_bad_optional_access_2();
        }
        self.p().cast::<__optional_storage_base<UnicodeString, __optional_destruct_base<UnicodeString>>>().__get_mut()
    }
}

impl optional_2<isize> {
    #[inline]
    pub unsafe fn value_or_isize(&self, __v: Ptr<i32>) -> isize {
        if self.has_value() { *self.__get() } else { *__v as isize }
    }
}

impl rt::Destroy for OptionalSweptPageState {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalSweptPageState) { OptionalSweptPageState::destroy(&*this) }
}

impl rt::Destroy
    for optional<
        InternalScope<{ TraceCategory::Enabled as u32 }, { ScopeContext::MutatorThread as u32 }>,
        OptionalMoveBaseInternalScope,
    >
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut optional<
            InternalScope<{ TraceCategory::Enabled as u32 }, { ScopeContext::MutatorThread as u32 }>,
            OptionalMoveBaseInternalScope,
        >,
    ) {
        optional::<
            InternalScope<{ TraceCategory::Enabled as u32 }, { ScopeContext::MutatorThread as u32 }>,
            OptionalMoveBaseInternalScope,
        >::destroy(&*this)
    }
}

impl rt::Destroy for OptionalUnicodeString {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalUnicodeString) { OptionalUnicodeString::destroy(&*this) }
}

impl rt::Destroy for OptionalFnFunction_4 {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalFnFunction_4) { OptionalFnFunction_4::destroy(&*this) }
}

impl rt::Destroy for optional<function<*const __policy_storage, *mut Node>, OptionalMoveBaseFnFunction_21> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut optional<function<*const __policy_storage, *mut Node>, OptionalMoveBaseFnFunction_21>,
    ) {
        optional::<function<*const __policy_storage, *mut Node>, OptionalMoveBaseFnFunction_21>::destroy(&*this)
    }
}

impl rt::Destroy for optional<shared_ptr<WasmWrapperHandle>, OptionalMoveBaseWasmWrapperHandle> {
    #[inline(always)]
    unsafe fn destroy(this: *mut optional<shared_ptr<WasmWrapperHandle>, OptionalMoveBaseWasmWrapperHandle>) {
        optional::<shared_ptr<WasmWrapperHandle>, OptionalMoveBaseWasmWrapperHandle>::destroy(&*this)
    }
}

impl rt::Destroy for OptionalDuration {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalDuration) { OptionalDuration::destroy(&*this) }
}

impl rt::Destroy for OptionalInstant {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalInstant) { OptionalInstant::destroy(&*this) }
}

impl rt::Destroy for OptionalParsedDate {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalParsedDate) { OptionalParsedDate::destroy(&*this) }
}

impl rt::Destroy for OptionalParsedDateTime {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalParsedDateTime) { OptionalParsedDateTime::destroy(&*this) }
}

impl rt::Destroy for OptionalParsedZonedDateTime {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalParsedZonedDateTime) { OptionalParsedZonedDateTime::destroy(&*this) }
}

impl rt::Destroy for OptionalPlainDate {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalPlainDate) { OptionalPlainDate::destroy(&*this) }
}

impl rt::Destroy for OptionalPlainDateTime {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalPlainDateTime) { OptionalPlainDateTime::destroy(&*this) }
}

impl rt::Destroy for OptionalPlainMonthDay {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalPlainMonthDay) { OptionalPlainMonthDay::destroy(&*this) }
}

impl rt::Destroy for OptionalPlainTime {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalPlainTime) { OptionalPlainTime::destroy(&*this) }
}

impl rt::Destroy for OptionalPlainYearMonth {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalPlainYearMonth) { OptionalPlainYearMonth::destroy(&*this) }
}

impl rt::Destroy for OptionalProvider {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalProvider) { OptionalProvider::destroy(&*this) }
}

impl rt::Destroy for OptionalZonedDateTime {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalZonedDateTime) { OptionalZonedDateTime::destroy(&*this) }
}

impl rt::Destroy for OptionalF64Vector {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalF64Vector) { OptionalF64Vector::destroy(&*this) }
}

impl rt::Destroy for OptionalF32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalF32) { OptionalF32::destroy(&*this) }
}

impl rt::Destroy for OptionalU32Vector {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalU32Vector) { OptionalU32Vector::destroy(&*this) }
}

impl rt::Destroy for OptionalUsizeVector {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalUsizeVector) { OptionalUsizeVector::destroy(&*this) }
}

impl rt::Destroy for optional<weak_ptr<NativeModule>, OptionalMoveBaseNativeModule> {
    #[inline(always)]
    unsafe fn destroy(this: *mut optional<weak_ptr<NativeModule>, OptionalMoveBaseNativeModule>) {
        optional::<weak_ptr<NativeModule>, OptionalMoveBaseNativeModule>::destroy(&*this)
    }
}

impl rt::Destroy for OptionalOwnedRelativeTo {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalOwnedRelativeTo) { OptionalOwnedRelativeTo::destroy(&*this) }
}

impl rt::Destroy for OptionalMicrotasksScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalMicrotasksScope) { OptionalMicrotasksScope::destroy(&*this) }
}

impl rt::Destroy for OptionalMutexGuard {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalMutexGuard) { OptionalMutexGuard::destroy(&*this) }
}

impl rt::Destroy for OptionalRecursiveMutexGuard {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalRecursiveMutexGuard) { OptionalRecursiveMutexGuard::destroy(&*this) }
}

impl rt::Destroy for optional<SmallVector<Ptr<ValueNode>, 8>, OptionalMoveBaseValueNodeSmallVector> {
    #[inline(always)]
    unsafe fn destroy(this: *mut optional<SmallVector<Ptr<ValueNode>, 8>, OptionalMoveBaseValueNodeSmallVector>) {
        optional::<SmallVector<Ptr<ValueNode>, 8>, OptionalMoveBaseValueNodeSmallVector>::destroy(&*this)
    }
}

impl rt::Destroy for OptionalSideEffectCheckScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalSideEffectCheckScope) { OptionalSideEffectCheckScope::destroy(&*this) }
}

impl rt::Destroy for OptionalSweepingOnMutatorThreadForGlobalHandlesScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalSweepingOnMutatorThreadForGlobalHandlesScope) {
        OptionalSweepingOnMutatorThreadForGlobalHandlesScope::destroy(&*this)
    }
}

impl rt::Destroy for OptionalWeakProcessingForGlobalHandlesScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalWeakProcessingForGlobalHandlesScope) {
        OptionalWeakProcessingForGlobalHandlesScope::destroy(&*this)
    }
}

impl rt::Destroy for OptionalHeritageParsingScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalHeritageParsingScope) { OptionalHeritageParsingScope::destroy(&*this) }
}

impl rt::Destroy for OptionalCpuFeatureScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalCpuFeatureScope) { OptionalCpuFeatureScope::destroy_2(&*this) }
}

impl rt::Destroy for OptionalDisableTemporaryObjectTracking {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalDisableTemporaryObjectTracking) {
        OptionalDisableTemporaryObjectTracking::destroy(&*this)
    }
}

impl rt::Destroy for OptionalDisallowJavascriptExecution {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalDisallowJavascriptExecution) {
        OptionalDisallowJavascriptExecution::destroy(&*this)
    }
}

impl rt::Destroy for OptionalDisallowSideEffectsInInterruptHandler {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalDisallowSideEffectsInInterruptHandler) {
        OptionalDisallowSideEffectsInInterruptHandler::destroy(&*this)
    }
}

impl rt::Destroy for OptionalEmbedderStackStateScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalEmbedderStackStateScope) { OptionalEmbedderStackStateScope::destroy(&*this) }
}

impl rt::Destroy for optional<FastJsonStringifier<u16>, OptionalMoveBaseU16FastJsonStringifier> {
    #[inline(always)]
    unsafe fn destroy(this: *mut optional<FastJsonStringifier<u16>, OptionalMoveBaseU16FastJsonStringifier>) {
        optional::<FastJsonStringifier<u16>, OptionalMoveBaseU16FastJsonStringifier>::destroy(&*this)
    }
}

impl rt::Destroy for OptionalIgnoreLocalGCRequests {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalIgnoreLocalGCRequests) { OptionalIgnoreLocalGCRequests::destroy(&*this) }
}

impl rt::Destroy for OptionalExceptionScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalExceptionScope) { OptionalExceptionScope::destroy(&*this) }
}

impl rt::Destroy for OptionalMemoryChunkAllocationResult {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalMemoryChunkAllocationResult) {
        OptionalMemoryChunkAllocationResult::destroy(&*this)
    }
}

impl rt::Destroy for OptionalPooledVirtualMemory {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalPooledVirtualMemory) { OptionalPooledVirtualMemory::destroy(&*this) }
}

impl rt::Destroy for OptionalOptionalTimedHistogramScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalOptionalTimedHistogramScope) {
        OptionalOptionalTimedHistogramScope::destroy(&*this)
    }
}

impl rt::Destroy for OptionalParkedMutexGuard {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalParkedMutexGuard) { OptionalParkedMutexGuard::destroy(&*this) }
}

impl rt::Destroy for optional<ParserBaseBlockState<Parser>, OptionalMoveBaseBlockState> {
    #[inline(always)]
    unsafe fn destroy(this: *mut optional<ParserBaseBlockState<Parser>, OptionalMoveBaseBlockState>) {
        optional::<ParserBaseBlockState<Parser>, OptionalMoveBaseBlockState>::destroy(&*this)
    }
}

impl rt::Destroy for optional<ParserBaseBlockState<PreParser>, OptionalMoveBaseBlockState_2> {
    #[inline(always)]
    unsafe fn destroy(this: *mut optional<ParserBaseBlockState<PreParser>, OptionalMoveBaseBlockState_2>) {
        optional::<ParserBaseBlockState<PreParser>, OptionalMoveBaseBlockState_2>::destroy(&*this)
    }
}

impl rt::Destroy for OptionalPooledPage {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalPooledPage) { OptionalPooledPage::destroy(&*this) }
}

impl rt::Destroy for OptionalProfilingMigrationObserver {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalProfilingMigrationObserver) {
        OptionalProfilingMigrationObserver::destroy_2(&*this)
    }
}

impl rt::Destroy for OptionalRwxMemoryWriteScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalRwxMemoryWriteScope) { OptionalRwxMemoryWriteScope::destroy(&*this) }
}

impl rt::Destroy for OptionalSafepointScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalSafepointScope) { OptionalSafepointScope::destroy(&*this) }
}

impl rt::Destroy for OptionalSharedObjectConditionalSafePublishGuard {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalSharedObjectConditionalSafePublishGuard) {
        OptionalSharedObjectConditionalSafePublishGuard::destroy(&*this)
    }
}

impl rt::Destroy for OptionalSuppressDebug {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalSuppressDebug) { OptionalSuppressDebug::destroy(&*this) }
}

impl rt::Destroy for OptionalJitPageReference {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalJitPageReference) { OptionalJitPageReference::destroy(&*this) }
}

impl rt::Destroy for crate::lib::optional::OptionalTimedHistogramScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut crate::lib::optional::OptionalTimedHistogramScope) {
        crate::lib::optional::OptionalTimedHistogramScope::destroy(&*this)
    }
}

impl rt::Destroy for OptionalUnparkedScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalUnparkedScope) { OptionalUnparkedScope::destroy(&*this) }
}

impl rt::Destroy for optional<VMState<{ StateTag::GC as u16 }>, OptionalMoveBaseVMStateGC> {
    #[inline(always)]
    unsafe fn destroy(this: *mut optional<VMState<{ StateTag::GC as u16 }>, OptionalMoveBaseVMStateGC>) {
        optional::<VMState<{ StateTag::GC as u16 }>, OptionalMoveBaseVMStateGC>::destroy(&*this)
    }
}

impl rt::Destroy for OptionalVirtualMemory {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalVirtualMemory) { OptionalVirtualMemory::destroy(&*this) }
}

rt::leads!(optional<ZoneList<Vector<u8>>, OptionalMoveBaseU8ZoneList> => ZoneList<Vector<u8>>, |this| this.arrow());

rt::leads!(optional<ZoneList<Vector<u16>>, OptionalMoveBaseU16ZoneList> => ZoneList<Vector<u16>>, |this| this.arrow());

impl rt::Destroy for optional<ZoneMapLess<i32, i32>, OptionalMoveBaseI32ZoneMap> {
    #[inline(always)]
    unsafe fn destroy(this: *mut optional<ZoneMapLess<i32, i32>, OptionalMoveBaseI32ZoneMap>) {
        optional::<ZoneMapLess<i32, i32>, OptionalMoveBaseI32ZoneMap>::destroy(&*this)
    }
}

impl rt::Destroy for optional<ZoneVector<u8>, OptionalMoveBaseU8ZoneVector> {
    #[inline(always)]
    unsafe fn destroy(this: *mut optional<ZoneVector<u8>, OptionalMoveBaseU8ZoneVector>) {
        optional::<ZoneVector<u8>, OptionalMoveBaseU8ZoneVector>::destroy_2(&*this)
    }
}

impl rt::Destroy for OptionalBytecodeOffsetIterator {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalBytecodeOffsetIterator) { OptionalBytecodeOffsetIterator::destroy(&*this) }
}

impl rt::Destroy for OptionalElementAccessInfo {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalElementAccessInfo) { OptionalElementAccessInfo::destroy_2(&*this) }
}

impl rt::Destroy
    for optional<CatchScopeImpl<AssemblerAssertTypesReducer>, OptionalMoveBaseAssemblerAssertTypesReducer>
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut optional<CatchScopeImpl<AssemblerAssertTypesReducer>, OptionalMoveBaseAssemblerAssertTypesReducer>,
    ) {
        optional::<CatchScopeImpl<AssemblerAssertTypesReducer>, OptionalMoveBaseAssemblerAssertTypesReducer>::destroy(
            &*this,
        )
    }
}

impl rt::Destroy
    for optional<
        CatchScopeImpl<AssemblerBlockInstrumentationReducer>,
        OptionalMoveBaseAssemblerBlockInstrumentationReducer,
    >
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut optional<
            CatchScopeImpl<AssemblerBlockInstrumentationReducer>,
            OptionalMoveBaseAssemblerBlockInstrumentationReducer,
        >,
    ) {
        optional::<
            CatchScopeImpl<AssemblerBlockInstrumentationReducer>,
            OptionalMoveBaseAssemblerBlockInstrumentationReducer,
        >::destroy(&*this)
    }
}

impl rt::Destroy
    for optional<
        CatchScopeImpl<AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer>,
        OptionalMoveBaseAssemblerDeadCodeEliminationReducerStackCheckLoweringReducer,
    >
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut optional<
            CatchScopeImpl<AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer>,
            OptionalMoveBaseAssemblerDeadCodeEliminationReducerStackCheckLoweringReducer,
        >,
    ) {
        optional::<
            CatchScopeImpl<AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer>,
            OptionalMoveBaseAssemblerDeadCodeEliminationReducerStackCheckLoweringReducer,
        >::destroy(&*this)
    }
}

impl rt::Destroy
    for optional<
        CatchScopeImpl<AssemblerIfElseCascadeToSwitchReducer>,
        OptionalMoveBaseAssemblerIfElseCascadeToSwitchReducer,
    >
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut optional<
            CatchScopeImpl<AssemblerIfElseCascadeToSwitchReducer>,
            OptionalMoveBaseAssemblerIfElseCascadeToSwitchReducer,
        >,
    ) {
        optional::<
            CatchScopeImpl<AssemblerIfElseCascadeToSwitchReducer>,
            OptionalMoveBaseAssemblerIfElseCascadeToSwitchReducer,
        >::destroy(&*this)
    }
}

impl rt::Destroy
    for optional<
        CatchScopeImpl<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer>,
        OptionalMoveBaseAssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer,
    >
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut optional<
            CatchScopeImpl<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer>,
            OptionalMoveBaseAssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer,
        >,
    ) {
        optional::<
            CatchScopeImpl<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer>,
            OptionalMoveBaseAssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer,
        >::destroy(&*this)
    }
}

impl rt::Destroy
    for optional<
        CatchScopeImpl<AssemblerLateEscapeAnalysisReducerValueNumberingReducer>,
        OptionalMoveBaseAssemblerLateEscapeAnalysisReducerValueNumberingReducer,
    >
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut optional<
            CatchScopeImpl<AssemblerLateEscapeAnalysisReducerValueNumberingReducer>,
            OptionalMoveBaseAssemblerLateEscapeAnalysisReducerValueNumberingReducer,
        >,
    ) {
        optional::<
            CatchScopeImpl<AssemblerLateEscapeAnalysisReducerValueNumberingReducer>,
            OptionalMoveBaseAssemblerLateEscapeAnalysisReducerValueNumberingReducer,
        >::destroy(&*this)
    }
}

impl rt::Destroy
    for optional<
        CatchScopeImpl<AssemblerLateLoadEliminationReducerMachineOptimizationReducer>,
        OptionalMoveBaseAssemblerLateLoadEliminationReducerMachineOptimizationReducer,
    >
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut optional<
            CatchScopeImpl<AssemblerLateLoadEliminationReducerMachineOptimizationReducer>,
            OptionalMoveBaseAssemblerLateLoadEliminationReducerMachineOptimizationReducer,
        >,
    ) {
        optional::<
            CatchScopeImpl<AssemblerLateLoadEliminationReducerMachineOptimizationReducer>,
            OptionalMoveBaseAssemblerLateLoadEliminationReducerMachineOptimizationReducer,
        >::destroy(&*this)
    }
}

impl rt::Destroy
    for optional<
        CatchScopeImpl<AssemblerLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer>,
        OptionalMoveBaseAssemblerLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer,
    >
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut optional<
            CatchScopeImpl<AssemblerLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer>,
            OptionalMoveBaseAssemblerLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer,
        >,
    ) {
        optional::<
            CatchScopeImpl<AssemblerLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer>,
            OptionalMoveBaseAssemblerLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer,
        >::destroy(&*this)
    }
}

impl rt::Destroy
    for optional<CatchScopeImpl<AssemblerLoopOptimizationReducer>, OptionalMoveBaseAssemblerLoopOptimizationReducer>
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut optional<
            CatchScopeImpl<AssemblerLoopOptimizationReducer>,
            OptionalMoveBaseAssemblerLoopOptimizationReducer,
        >,
    ) {
        optional::<CatchScopeImpl<AssemblerLoopOptimizationReducer>, OptionalMoveBaseAssemblerLoopOptimizationReducer>::destroy(&*this)
    }
}

impl rt::Destroy
    for optional<
        CatchScopeImpl<AssemblerLoopPeelingReducerMachineOptimizationReducer>,
        OptionalMoveBaseAssemblerLoopPeelingReducerMachineOptimizationReducer,
    >
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut optional<
            CatchScopeImpl<AssemblerLoopPeelingReducerMachineOptimizationReducer>,
            OptionalMoveBaseAssemblerLoopPeelingReducerMachineOptimizationReducer,
        >,
    ) {
        optional::<
            CatchScopeImpl<AssemblerLoopPeelingReducerMachineOptimizationReducer>,
            OptionalMoveBaseAssemblerLoopPeelingReducerMachineOptimizationReducer,
        >::destroy(&*this)
    }
}

impl rt::Destroy
    for optional<
        CatchScopeImpl<AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer>,
        OptionalMoveBaseAssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer,
    >
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut optional<
            CatchScopeImpl<AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer>,
            OptionalMoveBaseAssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer,
        >,
    ) {
        optional::<
            CatchScopeImpl<AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer>,
            OptionalMoveBaseAssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer,
        >::destroy(&*this)
    }
}

impl rt::Destroy
    for optional<
        CatchScopeImpl<AssemblerLoopStackCheckElisionReducerLoopUnrollingReducer>,
        OptionalMoveBaseAssemblerLoopStackCheckElisionReducerLoopUnrollingReducer,
    >
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut optional<
            CatchScopeImpl<AssemblerLoopStackCheckElisionReducerLoopUnrollingReducer>,
            OptionalMoveBaseAssemblerLoopStackCheckElisionReducerLoopUnrollingReducer,
        >,
    ) {
        optional::<
            CatchScopeImpl<AssemblerLoopStackCheckElisionReducerLoopUnrollingReducer>,
            OptionalMoveBaseAssemblerLoopStackCheckElisionReducerLoopUnrollingReducer,
        >::destroy(&*this)
    }
}

impl rt::Destroy
    for optional<
        CatchScopeImpl<AssemblerMachineOptimizationReducerBranchEliminationReducer>,
        OptionalMoveBaseAssemblerMachineOptimizationReducerBranchEliminationReducer,
    >
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut optional<
            CatchScopeImpl<AssemblerMachineOptimizationReducerBranchEliminationReducer>,
            OptionalMoveBaseAssemblerMachineOptimizationReducerBranchEliminationReducer,
        >,
    ) {
        optional::<
            CatchScopeImpl<AssemblerMachineOptimizationReducerBranchEliminationReducer>,
            OptionalMoveBaseAssemblerMachineOptimizationReducerBranchEliminationReducer,
        >::destroy(&*this)
    }
}

impl rt::Destroy
    for optional<
        CatchScopeImpl<AssemblerMachineOptimizationReducerMemoryOptimizationReducer>,
        OptionalMoveBaseAssemblerMachineOptimizationReducerMemoryOptimizationReducer,
    >
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut optional<
            CatchScopeImpl<AssemblerMachineOptimizationReducerMemoryOptimizationReducer>,
            OptionalMoveBaseAssemblerMachineOptimizationReducerMemoryOptimizationReducer,
        >,
    ) {
        optional::<
            CatchScopeImpl<AssemblerMachineOptimizationReducerMemoryOptimizationReducer>,
            OptionalMoveBaseAssemblerMachineOptimizationReducerMemoryOptimizationReducer,
        >::destroy(&*this)
    }
}

impl rt::Destroy
    for optional<
        CatchScopeImpl<AssemblerMachineOptimizationReducerValueNumberingReducer>,
        OptionalMoveBaseAssemblerMachineOptimizationReducerValueNumberingReducer,
    >
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut optional<
            CatchScopeImpl<AssemblerMachineOptimizationReducerValueNumberingReducer>,
            OptionalMoveBaseAssemblerMachineOptimizationReducerValueNumberingReducer,
        >,
    ) {
        optional::<
            CatchScopeImpl<AssemblerMachineOptimizationReducerValueNumberingReducer>,
            OptionalMoveBaseAssemblerMachineOptimizationReducerValueNumberingReducer,
        >::destroy(&*this)
    }
}

impl rt::Destroy
    for optional<CatchScopeImpl<AssemblerMaglevAssertTypesReducer>, OptionalMoveBaseAssemblerMaglevAssertTypesReducer>
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut optional<
            CatchScopeImpl<AssemblerMaglevAssertTypesReducer>,
            OptionalMoveBaseAssemblerMaglevAssertTypesReducer,
        >,
    ) {
        optional::<CatchScopeImpl<AssemblerMaglevAssertTypesReducer>, OptionalMoveBaseAssemblerMaglevAssertTypesReducer>::destroy(&*this)
    }
}

impl rt::Destroy
    for optional<CatchScopeImpl<AssemblerTypedOptimizationsReducer>, OptionalMoveBaseAssemblerTypedOptimizationsReducer>
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut optional<
            CatchScopeImpl<AssemblerTypedOptimizationsReducer>,
            OptionalMoveBaseAssemblerTypedOptimizationsReducer,
        >,
    ) {
        optional::<CatchScopeImpl<AssemblerTypedOptimizationsReducer>, OptionalMoveBaseAssemblerTypedOptimizationsReducer>::destroy(&*this)
    }
}

impl rt::Destroy
    for optional<CatchScopeImpl<AssemblerWasmInJSInliningReducer>, OptionalMoveBaseAssemblerWasmInJSInliningReducer>
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut optional<
            CatchScopeImpl<AssemblerWasmInJSInliningReducer>,
            OptionalMoveBaseAssemblerWasmInJSInliningReducer,
        >,
    ) {
        optional::<CatchScopeImpl<AssemblerWasmInJSInliningReducer>, OptionalMoveBaseAssemblerWasmInJSInliningReducer>::destroy(&*this)
    }
}

impl rt::Destroy
    for optional<
        CatchScopeImpl<AssemblerWasmLoadEliminationReducerWasmGCTypedOptimizationReducer>,
        OptionalMoveBaseAssemblerWasmLoadEliminationReducerWasmGCTypedOptimizationReducer,
    >
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut optional<
            CatchScopeImpl<AssemblerWasmLoadEliminationReducerWasmGCTypedOptimizationReducer>,
            OptionalMoveBaseAssemblerWasmLoadEliminationReducerWasmGCTypedOptimizationReducer,
        >,
    ) {
        optional::<
            CatchScopeImpl<AssemblerWasmLoadEliminationReducerWasmGCTypedOptimizationReducer>,
            OptionalMoveBaseAssemblerWasmLoadEliminationReducerWasmGCTypedOptimizationReducer,
        >::destroy(&*this)
    }
}

impl rt::Destroy
    for optional<
        CatchScopeImpl<AssemblerWasmLoweringReducerMachineOptimizationReducer>,
        OptionalMoveBaseAssemblerWasmLoweringReducerMachineOptimizationReducer,
    >
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut optional<
            CatchScopeImpl<AssemblerWasmLoweringReducerMachineOptimizationReducer>,
            OptionalMoveBaseAssemblerWasmLoweringReducerMachineOptimizationReducer,
        >,
    ) {
        optional::<
            CatchScopeImpl<AssemblerWasmLoweringReducerMachineOptimizationReducer>,
            OptionalMoveBaseAssemblerWasmLoweringReducerMachineOptimizationReducer,
        >::destroy(&*this)
    }
}

impl rt::Destroy
    for optional<
        CatchScopeImpl<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>,
        OptionalMoveBaseAssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
    >
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut optional<
            CatchScopeImpl<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>,
            OptionalMoveBaseAssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
        >,
    ) {
        optional::<
            CatchScopeImpl<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>,
            OptionalMoveBaseAssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
        >::destroy(&*this)
    }
}

impl rt::Destroy for optional<CatchScopeImpl<AssemblerWasmRevecReducer>, OptionalMoveBaseAssemblerWasmRevecReducer> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut optional<CatchScopeImpl<AssemblerWasmRevecReducer>, OptionalMoveBaseAssemblerWasmRevecReducer>,
    ) {
        optional::<CatchScopeImpl<AssemblerWasmRevecReducer>, OptionalMoveBaseAssemblerWasmRevecReducer>::destroy(
            &*this,
        )
    }
}

impl rt::Destroy
    for optional<CatchScopeImpl<AssemblerWasmShuffleReducer>, OptionalMoveBaseAssemblerWasmShuffleReducer>
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut optional<CatchScopeImpl<AssemblerWasmShuffleReducer>, OptionalMoveBaseAssemblerWasmShuffleReducer>,
    ) {
        optional::<CatchScopeImpl<AssemblerWasmShuffleReducer>, OptionalMoveBaseAssemblerWasmShuffleReducer>::destroy(
            &*this,
        )
    }
}

impl rt::Destroy for optional<CatchScopeImpl<AssemblerGraphVisitor>, OptionalMoveBaseAssembler> {
    #[inline(always)]
    unsafe fn destroy(this: *mut optional<CatchScopeImpl<AssemblerGraphVisitor>, OptionalMoveBaseAssembler>) {
        optional::<CatchScopeImpl<AssemblerGraphVisitor>, OptionalMoveBaseAssembler>::destroy(&*this)
    }
}

impl rt::Destroy for optional<CatchScopeImpl<AssemblerGraphVisitor_2>, OptionalMoveBaseAssemblerGraphVisitor> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut optional<CatchScopeImpl<AssemblerGraphVisitor_2>, OptionalMoveBaseAssemblerGraphVisitor>,
    ) {
        optional::<CatchScopeImpl<AssemblerGraphVisitor_2>, OptionalMoveBaseAssemblerGraphVisitor>::destroy(&*this)
    }
}

impl rt::Destroy
    for optional<
        CatchScopeImpl<AssemblerDataViewLoweringReducerVariableReducer>,
        OptionalMoveBaseAssemblerDataViewLoweringReducer,
    >
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut optional<
            CatchScopeImpl<AssemblerDataViewLoweringReducerVariableReducer>,
            OptionalMoveBaseAssemblerDataViewLoweringReducer,
        >,
    ) {
        optional::<
            CatchScopeImpl<AssemblerDataViewLoweringReducerVariableReducer>,
            OptionalMoveBaseAssemblerDataViewLoweringReducer,
        >::destroy(&*this)
    }
}

rt::leads!(OptionalUseMap => UseMap, |this| this.arrow_2());

rt::leads!(OptionalCodegenComponent => CodegenComponent, |this| this.arrow_2());

rt::leads!(OptionalGraphComponent => GraphComponent, |this| this.arrow_2());

rt::leads!(OptionalInstructionComponent => InstructionComponent, |this| this.arrow());

rt::leads!(OptionalRegisterComponent => RegisterComponent, |this| this.arrow());

impl rt::Destroy for OptionalHoleCheckElisionScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalHoleCheckElisionScope) { OptionalHoleCheckElisionScope::destroy(&*this) }
}

impl rt::Destroy for OptionalMaglevGraphLabellerScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalMaglevGraphLabellerScope) { OptionalMaglevGraphLabellerScope::destroy(&*this) }
}

impl rt::Destroy for OptionalLoopInfo {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalLoopInfo) { OptionalLoopInfo::destroy(&*this) }
}

impl rt::Destroy for optional<PendingSplice<MaglevGraphOptimizer>, OptionalMoveBasePendingSplice_2> {
    #[inline(always)]
    unsafe fn destroy(this: *mut optional<PendingSplice<MaglevGraphOptimizer>, OptionalMoveBasePendingSplice_2>) {
        optional::<PendingSplice<MaglevGraphOptimizer>, OptionalMoveBasePendingSplice_2>::destroy_2(&*this)
    }
}

impl rt::Destroy
    for optional<SubgraphBaseLabel<MaglevSubGraphBuilder, MaglevGraphBuilder>, OptionalMoveBaseSubgraphBaseLabel>
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut optional<
            SubgraphBaseLabel<MaglevSubGraphBuilder, MaglevGraphBuilder>,
            OptionalMoveBaseSubgraphBaseLabel,
        >,
    ) {
        optional::<SubgraphBaseLabel<MaglevSubGraphBuilder, MaglevGraphBuilder>, OptionalMoveBaseSubgraphBaseLabel>::destroy(&*this)
    }
}

impl rt::Destroy for OptionalCompileLazyTimingScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalCompileLazyTimingScope) { OptionalCompileLazyTimingScope::destroy(&*this) }
}

impl rt::Destroy for OptionalTraceFunctionExit {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalTraceFunctionExit) { OptionalTraceFunctionExit::destroy(&*this) }
}

impl rt::Destroy for OptionalCompilationEnv {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalCompilationEnv) { OptionalCompilationEnv::destroy(&*this) }
}

impl rt::Destroy for OptionalGeneratorRecursionScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalGeneratorRecursionScope) { OptionalGeneratorRecursionScope::destroy(&*this) }
}

impl rt::Destroy for OptionalString16 {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalString16) { OptionalString16::destroy(&*this) }
}

impl rt::Destroy for OptionalBinary {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalBinary) { OptionalBinary::destroy(&*this) }
}
