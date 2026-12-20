//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__optional/comparison.h, third_party/libc++/src/include/__optional/optional.h

use crate::imports::{__libcpp_verbose_abort, construct_move_unicode_string, dispose_12};
use crate::include::cppgc::common::{EmbedderStackState, StackStartScope};
use crate::include::cppgc::platform::AllocationSampler;
use crate::include::v8_isolate::IsolatePriority;
use crate::include::v8_script::CompatibilityCheckResult;
use crate::include::v8_unwinder::StateTag;
use crate::lib::functional::{__policy_storage, function};
use crate::lib::initializer_list::initializer_list;
use crate::lib::memory::{
    __construct_at_3, __construct_at_4, __construct_at_i8, __construct_at_ptr_14, __construct_at_ptr_18,
    __construct_at_ptr_20, __construct_at_ptr_8, __construct_at_u32, __construct_at_u8, shared_ptr, weak_ptr,
};
use crate::lib::optional::{
    OptionalAllocationCounter, OptionalBasicBlockRef, OptionalBinary, OptionalBytecodeOffsetIterator,
    OptionalCheckedAllocationSampler, OptionalCompactionSpace, OptionalCompilationEnv, OptionalCompileLazyTimingScope,
    OptionalCopyAssignBaseCheckedAllocationSampler, OptionalCopyAssignBaseFlatContent,
    OptionalCopyAssignBaseMutexGuard, OptionalCopyAssignBasePipelineState, OptionalCopyAssignBaseRwxMemoryWriteScope,
    OptionalCopyAssignBaseTrue, OptionalCopyAssignBaseUnicodeString, OptionalCopyAssignBaseVariable,
    OptionalCopyBaseFalse, OptionalCopyBaseJitPageReference, OptionalCopyBaseNativeModule, OptionalCopyBaseVariable,
    OptionalCpuFeatureScope, OptionalDestructBaseTrue, OptionalDisableTemporaryObjectTracking,
    OptionalDisallowJavascriptExecution, OptionalDisallowSideEffectsInInterruptHandler, OptionalDuration,
    OptionalElementAccessInfo, OptionalEmbedderStackStateScope, OptionalExceptionScope, OptionalF32, OptionalF64Vector,
    OptionalFeedbackNexus, OptionalFlatContent, OptionalFnFunction_4, OptionalFnPair, OptionalGeneratorRecursionScope,
    OptionalGlobalSafepointScope, OptionalGraphComponent, OptionalHandlerTable, OptionalHeritageParsingScope,
    OptionalHoleCheckElisionScope, OptionalIgnoreLocalGCRequests, OptionalInstant, OptionalIsolateSafepointScope,
    OptionalJitPageReference, OptionalLoopInfo, OptionalLoopInvariantPropertyFilter, OptionalMaglevGraphLabellerScope,
    OptionalMainAllocator, OptionalMarkingWorklistsLocal, OptionalMemoryAnalyzer, OptionalMemoryChunkAllocationResult,
    OptionalMicrotasksScope, OptionalMoveAssignBaseBasicBlockRef, OptionalMoveAssignBaseCheckedAllocationSampler,
    OptionalMoveAssignBaseFlatContent, OptionalMoveAssignBaseMemoryChunkAllocationResult,
    OptionalMoveAssignBaseMutexGuard, OptionalMoveAssignBasePipelineState, OptionalMoveAssignBaseRwxMemoryWriteScope,
    OptionalMoveAssignBaseTrue, OptionalMoveAssignBaseUnicodeString, OptionalMoveAssignBaseVariable,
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
    OptionalMoveBaseJitPageReference, OptionalMoveBaseMaybeObjectHandle, OptionalMoveBaseNativeModule,
    OptionalMoveBasePendingSplice_2, OptionalMoveBaseSubgraphBaseLabel, OptionalMoveBaseTrue,
    OptionalMoveBaseU16FastJsonStringifier, OptionalMoveBaseU8ZoneVector, OptionalMoveBaseUsizeOptional,
    OptionalMoveBaseVMStateGC, OptionalMoveBaseValueNodeSmallVector, OptionalMoveBaseValueNodeTuple,
    OptionalMoveBaseVariable, OptionalMoveBaseWasmWrapperHandle, OptionalMoveBaseWriteBarrierPromise,
    OptionalMutexGuard, OptionalNodeOriginTable, OptionalOFStream, OptionalOptionalTimedHistogramScope,
    OptionalOwnedRelativeTo, OptionalParkedMutexGuard, OptionalParsedDate, OptionalParsedDateTime,
    OptionalParsedZonedDateTime, OptionalPipelineData, OptionalPipelineState, OptionalPlainDate, OptionalPlainDateTime,
    OptionalPlainMonthDay, OptionalPlainTime, OptionalPlainYearMonth, OptionalPooledPage, OptionalPooledVirtualMemory,
    OptionalProfilingMigrationObserver, OptionalProvider, OptionalRecursiveMutexGuard, OptionalRwxMemoryWriteScope,
    OptionalSafepointScope, OptionalSharedObjectConditionalSafePublishGuard, OptionalSideEffectCheckScope,
    OptionalStackStartScope, OptionalStorageBaseI32ZoneMap, OptionalStorageBaseJitPageReference,
    OptionalStorageBaseMaybeObjectHandle, OptionalStorageBaseNativeModule, OptionalStorageBasePendingSplice_2,
    OptionalStorageBaseSubgraphBaseLabel, OptionalStorageBaseU16FastJsonStringifier, OptionalStorageBaseU8ZoneVector,
    OptionalStorageBaseUnit, OptionalStorageBaseUnitValue, OptionalStorageBaseUsizeOptional,
    OptionalStorageBaseValueNodeTuple, OptionalStorageBaseVariable, OptionalStorageBaseWord32, OptionalString16,
    OptionalSuppressDebug, OptionalSweepingOnMutatorThreadForGlobalHandlesScope, OptionalSweptPageState,
    OptionalTFDataAndPipeline, OptionalTraceFunctionExit, OptionalU32Vector, OptionalUnicodeString,
    OptionalUnparkedScope, OptionalUseMap, OptionalUsizeVector, OptionalVariable, OptionalVirtualMemory,
    OptionalWeakProcessingForGlobalHandlesScope, OptionalZone, OptionalZonedDateTime, __optional_copy_assign_base,
    __optional_copy_base, __optional_destruct_base, __optional_move_assign_base, __optional_move_base,
    __optional_storage_base, __throw_bad_optional_access_2, nullopt_t, optional, optional_2,
};
use crate::lib::span::span;
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::lib::third_party::icu::source::common::unicode::unistr::UnicodeString;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::PartialDate::PartialDate;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::Unit::{
    Unit, UnitValue,
};
use crate::lib::tuple::tuple_0;
use crate::lib::utility::{IN_PLACE, in_place_t, pair};
use crate::lib::vector::VectorFn_3;
use crate::lib::x86_64_linux_gnu::bits::types::struct_FILE::IOFILE;
use crate::opaque::IsNewGenerationTag;
use crate::src::ast::ast::VariableProxy;
use crate::src::ast::scopes::Scope;
use crate::src::base::platform::mutex::{Mutex, MutexGuard};
use crate::src::base::platform::platform::StackSlot;
use crate::src::base::small_vector::SmallVector;
use crate::src::base::strong_alias::StrongAlias;
use crate::src::base::utils::random_number_generator::RandomNumberGenerator;
use crate::src::base::vector::ConstVector;
use crate::src::codegen::assembler::{AssemblerOptions, CpuFeatureScope};
use crate::src::codegen::bailout_reason::BailoutReason;
use crate::src::codegen::cpu_features::CpuFeature;
use crate::src::codegen::handler_table::HandlerTable;
use crate::src::codegen::optimized_compilation_info::OptimizedCompilationInfo;
use crate::src::common::assert_scope::DisallowGarbageCollection;
use crate::src::common::code_memory_access::{JitPageReference, RwxMemoryWriteScope};
use crate::src::common::globals::{AllocationSpace, AllocationType, CompactionSpaceKind, Executability, GarbageCollector};
use crate::src::common::message_template::MessageTemplate;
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
use crate::src::compiler::node::Node;
use crate::src::compiler::node_origin_table::NodeOriginTable;
use crate::src::compiler::operator::Operator;
use crate::src::compiler::pipeline::{CodeAssemblerTurboshaftCompilationJob, PipelineState, TFDataAndPipeline};
use crate::src::compiler::turbofan_graph::TFGraph;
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
use crate::src::compiler::turboshaft::graph::Graph;
use crate::src::compiler::turboshaft::index::{OpIndex, V, Word32};
use crate::src::compiler::turboshaft::memory_optimization_reducer::{AllocationFolding, MemoryAnalyzer};
use crate::src::compiler::turboshaft::phase::{GraphComponent, PipelineData, TurboshaftPipelineKind};
use crate::src::compiler::turboshaft::snapshot_table::Variable;
use crate::src::compiler::turboshaft::types::Float64Type;
use crate::src::compiler::turboshaft::use_map::UseMap;
use crate::src::compiler::turboshaft::zone_with_name::ZoneWithName;
use crate::src::compiler::zone_stats::ZoneStats;
use crate::src::copies::lib::memory::{
    __construct_at_bool_flag_value, __construct_at_bool_ptr, __construct_at_f64, __construct_at_fn_pair,
    __construct_at_global_safepoint_scope, __construct_at_graph_component, __construct_at_handler_table,
    __construct_at_i32_zone_map, __construct_at_isolate_safepoint_scope, __construct_at_maglev_graph_labeller_scope,
    __construct_at_marking_worklists_local, __construct_at_mutex_guard, __construct_at_node_origin_table,
    __construct_at_of_stream, __construct_at_old_space, __construct_at_op_index,
    __construct_at_random_number_generator_i32, __construct_at_random_number_generator_isize, __construct_at_scope,
    __construct_at_stack_start_scope, __construct_at_string_view, __construct_at_tf_data_and_pipeline,
    __construct_at_timed_histogram_scope, __construct_at_turboshaft_pipeline_kind, __construct_at_unit_value,
    __construct_at_usize_ptr_i32, __construct_at_usize_ptr_u32, __construct_at_variable,
    __construct_at_weak_processing_for_global_handles_scope,
};
use crate::src::copies::lib::tuple::TupleValueNode;
use crate::src::execution::isolate::Isolate;
use crate::src::execution::vm_state::VMState;
use crate::src::flags::flags::FlagValue;
use crate::src::handles::handles::Handle;
use crate::src::handles::maybe_handles::MaybeObjectHandle;
use crate::src::handles::traced_handles::TracedHandles;
use crate::src::heap::allocation_observer::AllocationCounter;
use crate::src::heap::cppgc_internal::heap_base::{CheckedAllocationSampler, HeapBase};
use crate::src::heap::cppgc_internal::heap_config::CollectionType;
use crate::src::heap::cppgc_internal::metric_recorder::GCCycle;
use crate::src::heap::cppgc_internal::stats_collector::{InternalScope, ScopeContext, TraceCategory};
use crate::src::heap::cppgc_js::cpp_heap::{
    SweepingOnMutatorThreadForGlobalHandlesScope, WeakProcessingForGlobalHandlesScope,
};
use crate::src::heap::heap::{EmbedderStackStateOrigin, Heap};
use crate::src::heap::linear_allocation_area::LinearAllocationArea;
use crate::src::heap::local_heap::LocalHeap;
use crate::src::heap::main_allocator::{InGCTag, LinearAreaOriginalData, MainAllocator};
use crate::src::heap::marking::WorklistTarget;
use crate::src::heap::marking_worklist::{MarkingWorklists, MarkingWorklistsLocal};
use crate::src::heap::memory_allocator::MemoryChunkAllocationResult;
use crate::src::heap::new_spaces::NewSpace;
use crate::src::heap::paged_spaces::{CompactionSpace, DestinationHeap, OldSpace};
use crate::src::heap::safepoint::{GlobalSafepointScope, IsolateSafepointScope};
use crate::src::heap::spaces::SpaceWithLinearArea;
use crate::src::inspector::string_16::String16;
use crate::src::interpreter::bytecode_generator::{BytecodeGenerator, BytecodeGeneratorContextScope};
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
use crate::src::maglev::maglev_known_node_aspects::{IgnoreListCursor, KnownNodeAspects, LoopInvariantPropertyFilter};
use crate::src::maglev::maglev_phase::MaglevPhase;
use crate::src::maglev::maglev_reducer::{
    LabelForTrackingInterpreterFrameState, PendingSplice, SubgraphBaseLabel, SubgraphBaseVariable,
};
use crate::src::objects::bytecode_array::BytecodeArray;
use crate::src::objects::code_kind::CodeKind;
use crate::src::objects::elements_kind::ElementsKind;
use crate::src::objects::feedback_vector::{FeedbackNexus, FeedbackVector};
use crate::src::objects::instruction_stream::WriteBarrierPromise;
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::string::FlatContent;
use crate::src::objects::tagged::Tagged;
use crate::src::parsing::parser::Parser;
use crate::src::parsing::parser_base::ParserBaseBlockState;
use crate::src::parsing::preparser::PreParser;
use crate::src::profiler::heap_snapshot_generator::HeapEntryType;
use crate::src::regexp::regexp_bytecodes;
use crate::src::roots::roots::RootIndex;
use crate::src::runtime::runtime::FunctionId;
use crate::src::sandbox::hardware_support::DisallowSandboxAccess;
use crate::src::utils::allocation::VirtualMemory;
use crate::src::utils::ostreams::OFStream;
use crate::src::utils::utils::FeedbackSlot;
use crate::src::wasm::baseline::liftoff_assembler::{FreezeCacheState, LiftoffAssembler};
use crate::src::wasm::function_compiler::WasmCompilationUnit;
use crate::src::wasm::value_type::{IndependentHeapType, IndependentValueType, ValueKind, ValueType};
use crate::src::wasm::wasm_code_manager::NativeModule;
use crate::src::wasm::wasm_module::{AddressType, ModuleWireBytes};
use crate::src::wasm::wasm_wrapper_cache::WasmWrapperHandle;
use crate::src::zone::accounting_allocator::AccountingAllocator;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::{ZoneMapLess, ZoneSet, ZoneVector};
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

impl __optional_destruct_base<UnicodeString> {
    #[inline]
    pub unsafe fn destroy_unicode_string(this: *mut Self) {
        if (*this).__engaged {
            dispose_12(&raw mut (*this).__val);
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

impl __optional_destruct_base<pair<JitPageReference, JitPageReference>> {
    #[inline]
    pub unsafe fn destroy_jit_page_reference(this: *mut Self) {
        if (*this).__engaged {
            pair::<JitPageReference, JitPageReference>::destroy_3(&raw mut (*this).__val);
        }
    }

    #[inline]
    pub unsafe fn with_in_place_t_jit_page_reference(
        p1: in_place_t,
        __args: *mut pair<JitPageReference, JitPageReference>,
    ) -> Self {
        Self { __val: pair::<JitPageReference, JitPageReference>::new_move_pair_move_2(__args), __engaged: true }
    }
}

impl __optional_destruct_base<CheckedAllocationSampler> {
    #[inline]
    pub unsafe fn with_in_place_t_heap_base(
        p1: in_place_t,
        __args: *mut HeapBase,
        __args_2: *mut AllocationSampler,
    ) -> Self {
        Self { __val: CheckedAllocationSampler::new(__args, __args_2), __engaged: true }
    }
}

impl __optional_destruct_base<weak_ptr<NativeModule>> {
    #[inline]
    pub unsafe fn with_in_place_t_native_module(p1: in_place_t, __args: shared_ptr<NativeModule>) -> Self {
        Self { __val: weak_ptr::<NativeModule>::from_shared_ptr(__args), __engaged: true }
    }
}

impl __optional_destruct_base<MutexGuard> {
    #[inline]
    pub unsafe fn with_in_place_t_mutex_guard(p1: in_place_t, __args: *mut MutexGuard) -> Self {
        Self { __val: MutexGuard::new_move(__args), __engaged: true }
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
        __args_2: Handle<SharedFunctionInfo>,
        __args_3: *mut OptimizedCompilationInfo,
        __args_4: *mut ZoneStats,
    ) {
        PipelineState::construct(&raw mut (*this).__val, __args, __args_2, __args_3, __args_4);
        (*this).__engaged = true;
    }
}

impl OptionalDestructBaseTrue<bool> {
    #[inline]
    pub unsafe fn new_bool() -> Self { Self { __val: false, __engaged: false } }

    #[inline]
    pub unsafe fn with_in_place_t_bool_ptr(p1: in_place_t, __args: *const bool) -> Self {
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

impl OptionalDestructBaseTrue<DisallowGarbageCollection> {
    #[inline]
    pub unsafe fn with_in_place_t_disallow_garbage_collection(p1: in_place_t) -> Self {
        Self { __val: DisallowGarbageCollection::new(), __engaged: true }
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
    pub unsafe fn with_in_place_t_float64_type(p1: in_place_t, __args: *mut Float64Type) -> Self {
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

impl __optional_storage_base<bool, OptionalDestructBaseTrue<bool>> {
    #[inline]
    pub unsafe fn with_in_place_t_and__bool_ptr(p1: in_place_t, p2: *const bool) -> Self {
        Self { base: OptionalDestructBaseTrue::<bool>::with_in_place_t_bool_ptr(p1, p2), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and__i32_move(p1: in_place_t, p2: i32) -> Self {
        Self { base: OptionalDestructBaseTrue::<bool>::with_in_place_t_i32(p1, p2), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn new_bool() -> Self {
        Self { base: OptionalDestructBaseTrue::<bool>::new_bool(), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn __construct_bool(this: *mut Self) {
        __construct_at_bool_ptr(&raw mut (*this).base.__val);
        (*this).base.__engaged = true;
    }

    #[inline]
    pub unsafe fn __construct_bool_2(this: *mut Self, __args: FlagValue<bool>) {
        __construct_at_bool_flag_value(&raw mut (*this).base.__val, __args);
        (*this).base.__engaged = true;
    }
}

impl __optional_storage_base<*const CompilationDependency, OptionalDestructBaseTrue<*const CompilationDependency>> {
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

impl __optional_storage_base<*const Operator, OptionalDestructBaseTrue<*const Operator>> {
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

impl __optional_storage_base<EmbedderStackState, OptionalDestructBaseTrue<EmbedderStackState>> {
    #[inline]
    pub unsafe fn new_embedder_stack_state() -> Self {
        Self {
            base: OptionalDestructBaseTrue::<EmbedderStackState>::new_embedder_stack_state(),
            _of: std::marker::PhantomData,
        }
    }
}

impl __optional_storage_base<CheckedAllocationSampler, __optional_destruct_base<CheckedAllocationSampler>> {
    #[inline]
    pub unsafe fn with_in_place_t_and_heap_base(p1: in_place_t, p2: *mut HeapBase, p3: *mut AllocationSampler) -> Self {
        Self {
            base: __optional_destruct_base::<CheckedAllocationSampler>::with_in_place_t_heap_base(p1, p2, p3),
            _of: std::marker::PhantomData,
        }
    }
}

impl __optional_storage_base<CollectionType, OptionalDestructBaseTrue<CollectionType>> {
    #[inline]
    pub unsafe fn new_collection_type() -> Self {
        Self { base: OptionalDestructBaseTrue::<CollectionType>::new_collection_type(), _of: std::marker::PhantomData }
    }
}

impl __optional_storage_base<f64, OptionalDestructBaseTrue<f64>> {
    #[inline]
    pub unsafe fn with_in_place_t_and__i32_move(p1: in_place_t, p2: i32) -> Self {
        Self { base: OptionalDestructBaseTrue::<f64>::with_in_place_t_i32(p1, p2), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn new_f64() -> Self {
        Self { base: OptionalDestructBaseTrue::<f64>::new_f64(), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn __construct_f64(this: *mut Self, __args: i32) {
        __construct_at_f64(&raw mut (*this).base.__val, __args);
        (*this).base.__engaged = true;
    }
}

impl __optional_storage_base<f32, OptionalDestructBaseTrue<f32>> {
    #[inline]
    pub unsafe fn new_f32() -> Self {
        Self { base: OptionalDestructBaseTrue::<f32>::new_f32(), _of: std::marker::PhantomData }
    }
}

impl __optional_storage_base<UnicodeString, __optional_destruct_base<UnicodeString>> {
    #[inline]
    pub unsafe fn construct_with_in_place_t_in_place_t(this: *mut Self, p1: in_place_t, p2: *mut UnicodeString) {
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

impl __optional_storage_base<i32, OptionalDestructBaseTrue<i32>> {
    #[inline]
    pub unsafe fn with_in_place_t_and__u32(p1: in_place_t, p2: u32) -> Self {
        Self { base: OptionalDestructBaseTrue::<i32>::with_in_place_t_u32(p1, p2), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn __construct_from(this: *mut Self, __opt: *mut optional<i32>) {
        if (*__opt).base.base.base.base.base.has_value() {
            Self::__construct(
                this,
                *__optional_storage_base::<i32, OptionalDestructBaseTrue<i32>>::__get_move(
                    __opt as *mut __optional_storage_base<i32, OptionalDestructBaseTrue<i32>>,
                ),
            );
        }
    }
}

impl __optional_storage_base<isize, OptionalDestructBaseTrue<isize>> {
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

impl OptionalStorageBaseJitPageReference {
    #[inline]
    pub unsafe fn with_in_place_t_and_jit_page_reference(
        p1: in_place_t,
        p2: *mut pair<JitPageReference, JitPageReference>,
    ) -> Self {
        Self {
            base:
                __optional_destruct_base::<pair<JitPageReference, JitPageReference>>::with_in_place_t_jit_page_reference(
                    p1, p2,
                ),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn destroy_jit_page_reference(this: *mut Self) {
        __optional_destruct_base::<pair<JitPageReference, JitPageReference>>::destroy_jit_page_reference(
            this as *mut __optional_destruct_base<pair<JitPageReference, JitPageReference>>,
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

impl __optional_storage_base<u32, OptionalDestructBaseTrue<u32>> {
    #[inline]
    pub unsafe fn with_in_place_t_and__i32_move(p1: in_place_t, p2: i32) -> Self {
        Self { base: OptionalDestructBaseTrue::<u32>::with_in_place_t_i32(p1, p2), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and__usize(p1: in_place_t, p2: usize) -> Self {
        Self { base: OptionalDestructBaseTrue::<u32>::with_in_place_t_usize(p1, p2), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn __construct_unit_value(this: *mut Self, __args: Unit) {
        __construct_at_unit_value(&raw mut (*this).base.__val, __args);
        (*this).base.__engaged = true;
    }

    #[inline]
    pub unsafe fn __construct_u32(this: *mut Self, __args: i32) {
        __construct_at_u32(&raw mut (*this).base.__val, __args);
        (*this).base.__engaged = true;
    }

    #[inline]
    pub unsafe fn __construct_from(this: *mut Self, __opt: *const optional<Unit>) {
        if (*__opt).base.base.base.base.base.has_value() {
            Self::__construct_unit_value(
                this,
                *__optional_storage_base::<Unit, OptionalDestructBaseTrue<Unit>>::__get(
                    &raw const (*__opt).base.base.base.base.base,
                ),
            );
        }
    }
}

impl __optional_storage_base<usize, OptionalDestructBaseTrue<usize>> {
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
    pub unsafe fn __construct_usize_i32(this: *mut Self, __args: i32) {
        __construct_at_usize_ptr_i32(&raw mut (*this).base.__val, __args);
        (*this).base.__engaged = true;
    }

    #[inline]
    pub unsafe fn __construct_usize_u32(this: *mut Self, __args: u32) {
        __construct_at_usize_ptr_u32(&raw mut (*this).base.__val, __args);
        (*this).base.__engaged = true;
    }

    #[inline]
    pub unsafe fn __construct_from(this: *mut Self, __opt: *mut optional<u32>) {
        if (*__opt).base.base.base.base.base.has_value() {
            Self::__construct_usize_u32(
                this,
                *__optional_storage_base::<u32, OptionalDestructBaseTrue<u32>>::__get_move(
                    __opt as *mut __optional_storage_base<u32, OptionalDestructBaseTrue<u32>>,
                ),
            );
        }
    }
}

impl __optional_storage_base<IsolatePriority, OptionalDestructBaseTrue<IsolatePriority>> {
    #[inline]
    pub unsafe fn new_isolate_priority() -> Self {
        Self {
            base: OptionalDestructBaseTrue::<IsolatePriority>::new_isolate_priority(),
            _of: std::marker::PhantomData,
        }
    }
}

impl __optional_storage_base<CompatibilityCheckResult, OptionalDestructBaseTrue<CompatibilityCheckResult>> {
    #[inline]
    pub unsafe fn new_compatibility_check_result() -> Self {
        Self {
            base: OptionalDestructBaseTrue::<CompatibilityCheckResult>::new_compatibility_check_result(),
            _of: std::marker::PhantomData,
        }
    }
}

impl __optional_storage_base<MutexGuard, __optional_destruct_base<MutexGuard>> {
    #[inline]
    pub unsafe fn with_in_place_t_and__in_place_t(p1: in_place_t, p2: *mut MutexGuard) -> Self {
        Self {
            base: __optional_destruct_base::<MutexGuard>::with_in_place_t_mutex_guard(p1, p2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn __construct_mutex_guard(this: *mut Self, __args: *mut Mutex) {
        __construct_at_mutex_guard(&raw mut (*this).base.__val, __args);
        (*this).base.__engaged = true;
    }
}

impl __optional_storage_base<AllocationSpace, OptionalDestructBaseTrue<AllocationSpace>> {
    #[inline]
    pub unsafe fn new_allocation_space() -> Self {
        Self {
            base: OptionalDestructBaseTrue::<AllocationSpace>::new_allocation_space(),
            _of: std::marker::PhantomData,
        }
    }
}

impl __optional_storage_base<AllocationType, OptionalDestructBaseTrue<AllocationType>> {
    #[inline]
    pub unsafe fn new_allocation_type() -> Self {
        Self { base: OptionalDestructBaseTrue::<AllocationType>::new_allocation_type(), _of: std::marker::PhantomData }
    }
}

impl __optional_storage_base<BailoutReason, OptionalDestructBaseTrue<BailoutReason>> {
    #[inline]
    pub unsafe fn new_bailout_reason() -> Self {
        Self { base: OptionalDestructBaseTrue::<BailoutReason>::new_bailout_reason(), _of: std::marker::PhantomData }
    }
}

impl __optional_storage_base<CodeKind, OptionalDestructBaseTrue<CodeKind>> {
    #[inline]
    pub unsafe fn new_code_kind() -> Self {
        Self { base: OptionalDestructBaseTrue::<CodeKind>::new_code_kind(), _of: std::marker::PhantomData }
    }
}

impl __optional_storage_base<CpuFeature, OptionalDestructBaseTrue<CpuFeature>> {
    #[inline]
    pub unsafe fn new_cpu_feature() -> Self {
        Self { base: OptionalDestructBaseTrue::<CpuFeature>::new_cpu_feature(), _of: std::marker::PhantomData }
    }
}

impl __optional_storage_base<ElementsKind, OptionalDestructBaseTrue<ElementsKind>> {
    #[inline]
    pub unsafe fn new_elements_kind() -> Self {
        Self { base: OptionalDestructBaseTrue::<ElementsKind>::new_elements_kind(), _of: std::marker::PhantomData }
    }
}

impl __optional_storage_base<EmbedderStackStateOrigin, OptionalDestructBaseTrue<EmbedderStackStateOrigin>> {
    #[inline]
    pub unsafe fn new_embedder_stack_state_origin() -> Self {
        Self {
            base: OptionalDestructBaseTrue::<EmbedderStackStateOrigin>::new_embedder_stack_state_origin(),
            _of: std::marker::PhantomData,
        }
    }
}

impl __optional_storage_base<GarbageCollector, OptionalDestructBaseTrue<GarbageCollector>> {
    #[inline]
    pub unsafe fn new_garbage_collector() -> Self {
        Self {
            base: OptionalDestructBaseTrue::<GarbageCollector>::new_garbage_collector(),
            _of: std::marker::PhantomData,
        }
    }
}

impl __optional_storage_base<HeapEntryType, OptionalDestructBaseTrue<HeapEntryType>> {
    #[inline]
    pub unsafe fn new_heap_entry_type() -> Self {
        Self { base: OptionalDestructBaseTrue::<HeapEntryType>::new_heap_entry_type(), _of: std::marker::PhantomData }
    }
}

impl __optional_storage_base<WorklistTarget, OptionalDestructBaseTrue<WorklistTarget>> {
    #[inline]
    pub unsafe fn new_worklist_target() -> Self {
        Self { base: OptionalDestructBaseTrue::<WorklistTarget>::new_worklist_target(), _of: std::marker::PhantomData }
    }
}

impl __optional_storage_base<MessageTemplate, OptionalDestructBaseTrue<MessageTemplate>> {
    #[inline]
    pub unsafe fn new_message_template() -> Self {
        Self {
            base: OptionalDestructBaseTrue::<MessageTemplate>::new_message_template(),
            _of: std::marker::PhantomData,
        }
    }
}

impl __optional_storage_base<DisallowGarbageCollection, OptionalDestructBaseTrue<DisallowGarbageCollection>> {
    #[inline]
    pub unsafe fn with_in_place_t(p1: in_place_t) -> Self {
        Self {
            base: OptionalDestructBaseTrue::<DisallowGarbageCollection>::with_in_place_t_disallow_garbage_collection(
                p1,
            ),
            _of: std::marker::PhantomData,
        }
    }
}

impl __optional_storage_base<RootIndex, OptionalDestructBaseTrue<RootIndex>> {
    #[inline]
    pub unsafe fn new_root_index() -> Self {
        Self { base: OptionalDestructBaseTrue::<RootIndex>::new_root_index(), _of: std::marker::PhantomData }
    }
}

impl __optional_storage_base<FunctionId, OptionalDestructBaseTrue<FunctionId>> {
    #[inline]
    pub unsafe fn new_function_id() -> Self {
        Self { base: OptionalDestructBaseTrue::<FunctionId>::new_function_id(), _of: std::marker::PhantomData }
    }
}

impl __optional_storage_base<RwxMemoryWriteScope, __optional_destruct_base<RwxMemoryWriteScope>> {
    #[inline]
    pub unsafe fn with_in_place_t_and__i8_array(p1: in_place_t, p2: *const [i8; 22]) -> Self {
        Self {
            base: __optional_destruct_base::<RwxMemoryWriteScope>::with_in_place_t_i8(p1, p2),
            _of: std::marker::PhantomData,
        }
    }
}

impl __optional_storage_base<FlatContent, __optional_destruct_base<FlatContent>> {
    #[inline]
    pub unsafe fn with_in_place_t_and_flat_content(p1: in_place_t, p2: *mut FlatContent) -> Self {
        Self {
            base: __optional_destruct_base::<FlatContent>::with_in_place_t_flat_content(p1, p2),
            _of: std::marker::PhantomData,
        }
    }
}

impl __optional_storage_base<*mut VariableProxy, OptionalDestructBaseTrue<*mut VariableProxy>> {
    #[inline]
    pub unsafe fn with_in_place_t_and__mutrtcvoid(p1: in_place_t, p2: *mut *mut rt::c_void) -> Self {
        Self {
            base: OptionalDestructBaseTrue::<*mut VariableProxy>::with_in_place_t_mutrtcvoid(p1, p2),
            _of: std::marker::PhantomData,
        }
    }
}

impl __optional_storage_base<FlagsCondition, OptionalDestructBaseTrue<FlagsCondition>> {
    #[inline]
    pub unsafe fn new_flags_condition() -> Self {
        Self { base: OptionalDestructBaseTrue::<FlagsCondition>::new_flags_condition(), _of: std::marker::PhantomData }
    }
}

impl __optional_storage_base<PipelineState, __optional_destruct_base<PipelineState>> {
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

impl __optional_storage_base<types::Type, OptionalDestructBaseTrue<types::Type>> {
    #[inline]
    pub unsafe fn with_in_place_t_and_float64_type(p1: in_place_t, p2: *mut Float64Type) -> Self {
        Self {
            base: OptionalDestructBaseTrue::<types::Type>::with_in_place_t_float64_type(p1, p2),
            _of: std::marker::PhantomData,
        }
    }
}

impl __optional_storage_base<Bytecode, OptionalDestructBaseTrue<Bytecode>> {
    #[inline]
    pub unsafe fn new_bytecode() -> Self {
        Self { base: OptionalDestructBaseTrue::<Bytecode>::new_bytecode(), _of: std::marker::PhantomData }
    }
}

impl __optional_storage_base<MaglevPhase, OptionalDestructBaseTrue<MaglevPhase>> {
    #[inline]
    pub unsafe fn new_maglev_phase() -> Self {
        Self { base: OptionalDestructBaseTrue::<MaglevPhase>::new_maglev_phase(), _of: std::marker::PhantomData }
    }
}

impl __optional_storage_base<ProcessResult, OptionalDestructBaseTrue<ProcessResult>> {
    #[inline]
    pub unsafe fn new_process_result() -> Self {
        Self { base: OptionalDestructBaseTrue::<ProcessResult>::new_process_result(), _of: std::marker::PhantomData }
    }
}

impl __optional_storage_base<*mut ValueNode, OptionalDestructBaseTrue<*mut ValueNode>> {
    #[inline]
    pub unsafe fn with_in_place_t_and_float64_constant(p1: in_place_t, p2: *mut Float64Constant) -> Self {
        Self {
            base: OptionalDestructBaseTrue::<*mut ValueNode>::with_in_place_t_float64_constant(p1, p2),
            _of: std::marker::PhantomData,
        }
    }
}

impl __optional_storage_base<regexp_bytecodes::Bytecode, OptionalDestructBaseTrue<regexp_bytecodes::Bytecode>> {
    #[inline]
    pub unsafe fn new_bytecode() -> Self {
        Self {
            base: OptionalDestructBaseTrue::<regexp_bytecodes::Bytecode>::new_bytecode(),
            _of: std::marker::PhantomData,
        }
    }
}

impl __optional_storage_base<AddressType, OptionalDestructBaseTrue<AddressType>> {
    #[inline]
    pub unsafe fn new_address_type() -> Self {
        Self { base: OptionalDestructBaseTrue::<AddressType>::new_address_type(), _of: std::marker::PhantomData }
    }
}

impl __optional_storage_base<ModuleWireBytes, OptionalDestructBaseTrue<ModuleWireBytes>> {
    #[inline]
    pub unsafe fn with_in_place_t_and__u8_span(p1: in_place_t, p2: span<u8, *const u8>) -> Self {
        Self {
            base: OptionalDestructBaseTrue::<ModuleWireBytes>::with_in_place_t_u8(p1, p2),
            _of: std::marker::PhantomData,
        }
    }
}

impl __optional_storage_base<ValueKind, OptionalDestructBaseTrue<ValueKind>> {
    #[inline]
    pub unsafe fn new_value_kind() -> Self {
        Self { base: OptionalDestructBaseTrue::<ValueKind>::new_value_kind(), _of: std::marker::PhantomData }
    }
}

impl __optional_storage_base<ValueType, OptionalDestructBaseTrue<ValueType>> {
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

impl __optional_storage_base<StackStartScope, __optional_destruct_base<StackStartScope>> {
    #[inline]
    pub unsafe fn __construct_stack_start_scope(this: *mut Self, __args: StackSlot) {
        __construct_at_stack_start_scope(&raw mut (*this).base.__val, __args);
        (*this).base.__engaged = true;
    }
}

impl __optional_storage_base<GCCycle, OptionalDestructBaseTrue<GCCycle>> {
    #[inline]
    pub unsafe fn __construct_gc_cycle(this: *mut Self, __args: *const GCCycle) {
        __construct_at_ptr_14::<GCCycle>(&raw mut (*this).base.__val, __args);
        (*this).base.__engaged = true;
    }
}

impl OptionalStorageBaseUnitValue {
    #[inline]
    pub unsafe fn __construct_unit_value_optional(this: *mut Self, __args: *const optional<Unit>) {
        __construct_at_ptr_8::<optional<u32>, *const optional<Unit>, Unit, (), ()>(&raw mut (*this).base.__val, __args);
        (*this).base.__engaged = true;
    }

    #[inline]
    pub unsafe fn __construct_from(this: *mut Self, __opt: *const optional<optional<Unit>>) {
        if (*__opt).base.base.base.base.base.has_value() {
            Self::__construct_unit_value_optional(
                this,
                OptionalStorageBaseUnit::__get(&raw const (*__opt).base.base.base.base.base),
            );
        }
    }
}

impl __optional_storage_base<string_view, OptionalDestructBaseTrue<string_view>> {
    #[inline]
    pub unsafe fn __construct_string_view_ref(this: *mut Self, __args: *mut string) {
        __construct_at_string_view(&raw mut (*this).base.__val, __args);
        (*this).base.__engaged = true;
    }
}

impl __optional_storage_base<VectorFn_3, __optional_destruct_base<VectorFn_3>> {
    #[inline]
    pub unsafe fn __construct_fn(this: *mut Self, __args: *mut VectorFn_3) {
        __construct_at_fn_pair(&raw mut (*this).base.__val, __args);
        (*this).base.__engaged = true;
    }
}

impl __optional_storage_base<u8, OptionalDestructBaseTrue<u8>> {
    #[inline]
    pub unsafe fn __construct_u8(this: *mut Self, __args: i8) {
        __construct_at_u8(&raw mut (*this).base.__val, __args);
        (*this).base.__engaged = true;
    }
}

impl __optional_storage_base<RandomNumberGenerator, OptionalDestructBaseTrue<RandomNumberGenerator>> {
    #[inline]
    pub unsafe fn __construct_random_number_generator_isize(this: *mut Self, __args: isize) {
        __construct_at_random_number_generator_isize(&raw mut (*this).base.__val, __args);
        (*this).base.__engaged = true;
    }

    #[inline]
    pub unsafe fn __construct_random_number_generator_i32(this: *mut Self, __args: FlagValue<i32>) {
        __construct_at_random_number_generator_i32(&raw mut (*this).base.__val, __args);
        (*this).base.__engaged = true;
    }
}

impl
    __optional_storage_base<
        WeakProcessingForGlobalHandlesScope,
        __optional_destruct_base<WeakProcessingForGlobalHandlesScope>,
    >
{
    #[inline]
    pub unsafe fn __construct_weak_processing_for_global_handles_scope(this: *mut Self, __args: *mut TracedHandles) {
        __construct_at_weak_processing_for_global_handles_scope(&raw mut (*this).base.__val, __args);
        (*this).base.__engaged = true;
    }
}

impl __optional_storage_base<AllocationCounter, __optional_destruct_base<AllocationCounter>> {
    #[inline]
    pub unsafe fn __construct_allocation_counter(this: *mut Self) {
        __construct_at_ptr_18::<AllocationCounter>(&raw mut (*this).base.__val);
        (*this).base.__engaged = true;
    }
}

impl __optional_storage_base<DisallowSandboxAccess, OptionalDestructBaseTrue<DisallowSandboxAccess>> {
    #[inline]
    pub unsafe fn __construct_disallow_sandbox_access(this: *mut Self, __args: *const [i8; 31]) {
        __construct_at_i8::<DisallowSandboxAccess, 31>(&raw mut (*this).base.__val, __args);
        (*this).base.__engaged = true;
    }
}

impl __optional_storage_base<GlobalSafepointScope, __optional_destruct_base<GlobalSafepointScope>> {
    #[inline]
    pub unsafe fn __construct_global_safepoint_scope(this: *mut Self, __args: *mut Isolate) {
        __construct_at_global_safepoint_scope(&raw mut (*this).base.__val, __args);
        (*this).base.__engaged = true;
    }
}

impl __optional_storage_base<HandlerTable, OptionalDestructBaseTrue<HandlerTable>> {
    #[inline]
    pub unsafe fn __construct_handler_table(this: *mut Self, __args: Tagged<BytecodeArray>) {
        __construct_at_handler_table(&raw mut (*this).base.__val, __args);
        (*this).base.__engaged = true;
    }
}

impl __optional_storage_base<IsolateSafepointScope, __optional_destruct_base<IsolateSafepointScope>> {
    #[inline]
    pub unsafe fn __construct_isolate_safepoint_scope(this: *mut Self, __args: *mut Heap) {
        __construct_at_isolate_safepoint_scope(&raw mut (*this).base.__val, __args);
        (*this).base.__engaged = true;
    }
}

impl __optional_storage_base<LinearAreaOriginalData, __optional_destruct_base<LinearAreaOriginalData>> {
    #[inline]
    pub unsafe fn __construct_linear_area_original_data(this: *mut Self) {
        __construct_at_ptr_20::<LinearAreaOriginalData, 0>(&raw mut (*this).base.__val);
        (*this).base.__engaged = true;
    }
}

impl __optional_storage_base<MainAllocator, __optional_destruct_base<MainAllocator>> {
    #[inline]
    pub unsafe fn __construct_old_space(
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
    pub unsafe fn __construct_space_with_linear_area(
        this: *mut Self,
        __args: *mut LocalHeap,
        __args_2: *mut SpaceWithLinearArea,
        __args_3: StrongAlias<IsNewGenerationTag, bool>,
        __args_4: *mut LinearAllocationArea,
    ) {
        __construct_at_4::<
            MainAllocator,
            *mut LocalHeap,
            *mut SpaceWithLinearArea,
            StrongAlias<IsNewGenerationTag, bool>,
            *mut LinearAllocationArea,
            (),
            (),
            0,
        >(&raw mut (*this).base.__val, __args, __args_2, __args_3, __args_4);
        (*this).base.__engaged = true;
    }
}

impl __optional_storage_base<MarkingWorklistsLocal, __optional_destruct_base<MarkingWorklistsLocal>> {
    #[inline]
    pub unsafe fn __construct_marking_worklists_local(this: *mut Self, __args: *mut MarkingWorklists) {
        __construct_at_marking_worklists_local(&raw mut (*this).base.__val, __args);
        (*this).base.__engaged = true;
    }
}

impl __optional_storage_base<OFStream, __optional_destruct_base<OFStream>> {
    #[inline]
    pub unsafe fn __construct_of_stream(this: *mut Self, __args: *mut IOFILE) {
        __construct_at_of_stream(&raw mut (*this).base.__val, __args);
        (*this).base.__engaged = true;
    }
}

impl __optional_storage_base<OptionalTimedHistogramScope, __optional_destruct_base<OptionalTimedHistogramScope>> {
    #[inline]
    pub unsafe fn __construct_isolate(
        this: *mut Self,
        __args: *mut TimedHistogram,
        __args_2: *mut Isolate,
        __args_3: OptionalTimedHistogramScopeMode,
    ) {
        __construct_at_3::<
            OptionalTimedHistogramScope,
            *mut TimedHistogram,
            *mut Isolate,
            OptionalTimedHistogramScopeMode,
            (),
            (),
        >(&raw mut (*this).base.__val, __args, __args_2, __args_3);
        (*this).base.__engaged = true;
    }
}

impl __optional_storage_base<TimedHistogramScope, __optional_destruct_base<TimedHistogramScope>> {
    #[inline]
    pub unsafe fn __construct_timed_histogram_scope(this: *mut Self, __args: *mut TimedHistogram) {
        __construct_at_timed_histogram_scope(&raw mut (*this).base.__val, __args);
        (*this).base.__engaged = true;
    }
}

impl OptionalStorageBaseI32ZoneMap {
    #[inline]
    pub unsafe fn __construct_i32_zone_map(this: *mut Self, __args: *mut Zone) {
        __construct_at_i32_zone_map(&raw mut (*this).base.__val, __args);
        (*this).base.__engaged = true;
    }
}

impl OptionalStorageBaseVariable {
    #[inline]
    pub unsafe fn __construct_variable(this: *mut Self, __args: *mut ZoneVector<pair<Variable, OpIndex>>) {
        __construct_at_variable(&raw mut (*this).base.__val, __args);
        (*this).base.__engaged = true;
    }

    #[inline]
    pub unsafe fn __construct_from_variable(this: *mut Self, __opt: *mut OptionalMoveBaseVariable) {
        if Self::has_value(__opt as *const Self) {
            Self::__construct_move_2(this, Self::__get_move(__opt as *mut Self));
        }
    }
}

impl __optional_storage_base<TFDataAndPipeline, __optional_destruct_base<TFDataAndPipeline>> {
    #[inline]
    pub unsafe fn __construct_tf_data_and_pipeline(
        this: *mut Self,
        __args: *mut CodeAssemblerTurboshaftCompilationJob,
    ) {
        __construct_at_tf_data_and_pipeline(&raw mut (*this).base.__val, __args);
        (*this).base.__engaged = true;
    }
}

impl __optional_storage_base<NodeOriginTable, __optional_destruct_base<NodeOriginTable>> {
    #[inline]
    pub unsafe fn __construct_node_origin_table(this: *mut Self, __args: *mut TFGraph) {
        __construct_at_node_origin_table(&raw mut (*this).base.__val, __args);
        (*this).base.__engaged = true;
    }
}

impl __optional_storage_base<OpIndex, OptionalDestructBaseTrue<OpIndex>> {
    #[inline]
    pub unsafe fn __construct_op_index(this: *mut Self, __args: V<Word32>) {
        __construct_at_op_index(&raw mut (*this).base.__val, __args);
        (*this).base.__engaged = true;
    }

    #[inline]
    pub unsafe fn __construct_from(this: *mut Self, __opt: *mut optional<V<Word32>>) {
        if (*__opt).base.base.base.base.base.has_value() {
            Self::__construct_op_index(
                this,
                *OptionalStorageBaseWord32::__get_move(__opt as *mut OptionalStorageBaseWord32),
            );
        }
    }
}

impl __optional_storage_base<PipelineData, __optional_destruct_base<PipelineData>> {
    #[inline]
    pub unsafe fn __construct_turboshaft_pipeline_kind(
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

impl __optional_storage_base<GraphComponent, __optional_destruct_base<GraphComponent>> {
    #[inline]
    pub unsafe fn __construct_graph_component(this: *mut Self, __args: *mut ZoneWithName) {
        __construct_at_graph_component(&raw mut (*this).base.__val, __args);
        (*this).base.__engaged = true;
    }
}

impl __optional_storage_base<BytecodeGeneratorContextScope, __optional_destruct_base<BytecodeGeneratorContextScope>> {
    #[inline]
    pub unsafe fn __construct_scope(
        this: *mut Self,
        __args: *mut BytecodeGenerator,
        __args_2: *mut Scope,
        __args_3: Register,
    ) {
        __construct_at_scope(&raw mut (*this).base.__val, __args, __args_2, __args_3);
        (*this).base.__engaged = true;
    }
}

impl __optional_storage_base<MaglevGraphLabellerScope, __optional_destruct_base<MaglevGraphLabellerScope>> {
    #[inline]
    pub unsafe fn __construct_maglev_graph_labeller_scope(this: *mut Self, __args: *mut MaglevGraphLabeller) {
        __construct_at_maglev_graph_labeller_scope(&raw mut (*this).base.__val, __args);
        (*this).base.__engaged = true;
    }
}

impl OptionalStorageBasePendingSplice_2 {
    #[inline]
    pub unsafe fn __assign_from_pending_splice(
        this: *mut Self,
        __opt: *mut __optional_move_assign_base<PendingSplice<MaglevGraphOptimizer>, OptionalMoveBasePendingSplice_2>,
    ) {
        if (*this).base.__engaged == Self::has_value(__opt as *const Self) {
            if (*this).base.__engaged {
                PendingSplice::<MaglevGraphOptimizer>::assign_move(
                    &raw mut (*this).base.__val,
                    Self::__get_move(__opt as *mut Self),
                );
            }
        } else if (*this).base.__engaged {
            __optional_destruct_base::<PendingSplice<MaglevGraphOptimizer>>::reset_2(
                this as *mut __optional_destruct_base<PendingSplice<MaglevGraphOptimizer>>,
            );
        } else {
            Self::__construct_move(this, Self::__get_move(__opt as *mut Self));
        }
    }
}

impl __optional_copy_base<bool> {
    #[inline]
    pub unsafe fn new_bool() -> Self {
        Self { base: __optional_storage_base::<bool, OptionalDestructBaseTrue<bool>>::new_bool() }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and__bool_ptr(p1: in_place_t, p2: *const bool) -> Self {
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

impl __optional_copy_base<*const CompilationDependency> {
    #[inline]
    pub unsafe fn with_in_place_t_and_field_constness_dependency(
        p1: in_place_t,
        p2: *mut FieldConstnessDependency,
    ) -> Self {
        Self {
            base: __optional_storage_base::<
                *const CompilationDependency,
                OptionalDestructBaseTrue<*const CompilationDependency>,
            >::with_in_place_t_and_field_constness_dependency(p1, p2),
        }
    }
}

impl __optional_copy_base<*const Operator> {
    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_compressed_pointerk_compressed_no_write_barrier_operator(
        p1: in_place_t,
        p2: *const StorePairkCompressedPointerkCompressedNoWriteBarrierOperator,
    ) -> Self {
        Self { base: __optional_storage_base::<*const Operator, OptionalDestructBaseTrue<*const Operator>>::with_in_place_t_and_store_pairk_compressed_pointerk_compressed_no_write_barrier_operator(p1, p2) }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_compressedk_compressed_no_write_barrier_operator(
        p1: in_place_t,
        p2: *const StorePairkCompressedkCompressedNoWriteBarrierOperator,
    ) -> Self {
        Self { base: __optional_storage_base::<*const Operator, OptionalDestructBaseTrue<*const Operator>>::with_in_place_t_and_store_pairk_compressedk_compressed_no_write_barrier_operator(p1, p2) }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_compressed_pointerk_tagged_no_write_barrier_operator(
        p1: in_place_t,
        p2: *const StorePairkCompressedPointerkTaggedNoWriteBarrierOperator,
    ) -> Self {
        Self { base: __optional_storage_base::<*const Operator, OptionalDestructBaseTrue<*const Operator>>::with_in_place_t_and_store_pairk_compressed_pointerk_tagged_no_write_barrier_operator(p1, p2) }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_word32k_tagged_pointer_no_write_barrier_operator(
        p1: in_place_t,
        p2: *const StorePairkWord32kTaggedPointerNoWriteBarrierOperator,
    ) -> Self {
        Self { base: __optional_storage_base::<*const Operator, OptionalDestructBaseTrue<*const Operator>>::with_in_place_t_and_store_pairk_word32k_tagged_pointer_no_write_barrier_operator(p1, p2) }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_taggedk_tagged_no_write_barrier_operator(
        p1: in_place_t,
        p2: *const StorePairkTaggedkTaggedNoWriteBarrierOperator,
    ) -> Self {
        Self { base: __optional_storage_base::<*const Operator, OptionalDestructBaseTrue<*const Operator>>::with_in_place_t_and_store_pairk_taggedk_tagged_no_write_barrier_operator(p1, p2) }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_compressed_pointerk_compressed_pointer_no_write_barrier_operator(
        p1: in_place_t,
        p2: *const StorePairkCompressedPointerkCompressedPointerNoWriteBarrierOperator,
    ) -> Self {
        Self { base: __optional_storage_base::<*const Operator, OptionalDestructBaseTrue<*const Operator>>::with_in_place_t_and_store_pairk_compressed_pointerk_compressed_pointer_no_write_barrier_operator(p1, p2) }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_tagged_pointerk_compressed_no_write_barrier_operator(
        p1: in_place_t,
        p2: *const StorePairkTaggedPointerkCompressedNoWriteBarrierOperator,
    ) -> Self {
        Self { base: __optional_storage_base::<*const Operator, OptionalDestructBaseTrue<*const Operator>>::with_in_place_t_and_store_pairk_tagged_pointerk_compressed_no_write_barrier_operator(p1, p2) }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_compressed_pointerk_tagged_signed_no_write_barrier_operator(
        p1: in_place_t,
        p2: *const StorePairkCompressedPointerkTaggedSignedNoWriteBarrierOperator,
    ) -> Self {
        Self { base: __optional_storage_base::<*const Operator, OptionalDestructBaseTrue<*const Operator>>::with_in_place_t_and_store_pairk_compressed_pointerk_tagged_signed_no_write_barrier_operator(p1, p2) }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_compressedk_tagged_no_write_barrier_operator(
        p1: in_place_t,
        p2: *const StorePairkCompressedkTaggedNoWriteBarrierOperator,
    ) -> Self {
        Self { base: __optional_storage_base::<*const Operator, OptionalDestructBaseTrue<*const Operator>>::with_in_place_t_and_store_pairk_compressedk_tagged_no_write_barrier_operator(p1, p2) }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_compressed_pointerk_word32_no_write_barrier_operator(
        p1: in_place_t,
        p2: *const StorePairkCompressedPointerkWord32NoWriteBarrierOperator,
    ) -> Self {
        Self { base: __optional_storage_base::<*const Operator, OptionalDestructBaseTrue<*const Operator>>::with_in_place_t_and_store_pairk_compressed_pointerk_word32_no_write_barrier_operator(p1, p2) }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_compressedk_compressed_pointer_no_write_barrier_operator(
        p1: in_place_t,
        p2: *const StorePairkCompressedkCompressedPointerNoWriteBarrierOperator,
    ) -> Self {
        Self { base: __optional_storage_base::<*const Operator, OptionalDestructBaseTrue<*const Operator>>::with_in_place_t_and_store_pairk_compressedk_compressed_pointer_no_write_barrier_operator(p1, p2) }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_tagged_signedk_tagged_pointer_no_write_barrier_operator(
        p1: in_place_t,
        p2: *const StorePairkTaggedSignedkTaggedPointerNoWriteBarrierOperator,
    ) -> Self {
        Self { base: __optional_storage_base::<*const Operator, OptionalDestructBaseTrue<*const Operator>>::with_in_place_t_and_store_pairk_tagged_signedk_tagged_pointer_no_write_barrier_operator(p1, p2) }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_taggedk_compressed_pointer_no_write_barrier_operator(
        p1: in_place_t,
        p2: *const StorePairkTaggedkCompressedPointerNoWriteBarrierOperator,
    ) -> Self {
        Self { base: __optional_storage_base::<*const Operator, OptionalDestructBaseTrue<*const Operator>>::with_in_place_t_and_store_pairk_taggedk_compressed_pointer_no_write_barrier_operator(p1, p2) }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_tagged_signedk_tagged_signed_no_write_barrier_operator(
        p1: in_place_t,
        p2: *const StorePairkTaggedSignedkTaggedSignedNoWriteBarrierOperator,
    ) -> Self {
        Self { base: __optional_storage_base::<*const Operator, OptionalDestructBaseTrue<*const Operator>>::with_in_place_t_and_store_pairk_tagged_signedk_tagged_signed_no_write_barrier_operator(p1, p2) }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_word32k_compressed_pointer_no_write_barrier_operator(
        p1: in_place_t,
        p2: *const StorePairkWord32kCompressedPointerNoWriteBarrierOperator,
    ) -> Self {
        Self { base: __optional_storage_base::<*const Operator, OptionalDestructBaseTrue<*const Operator>>::with_in_place_t_and_store_pairk_word32k_compressed_pointer_no_write_barrier_operator(p1, p2) }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_tagged_signedk_word32_no_write_barrier_operator(
        p1: in_place_t,
        p2: *const StorePairkTaggedSignedkWord32NoWriteBarrierOperator,
    ) -> Self {
        Self { base: __optional_storage_base::<*const Operator, OptionalDestructBaseTrue<*const Operator>>::with_in_place_t_and_store_pairk_tagged_signedk_word32_no_write_barrier_operator(p1, p2) }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_taggedk_tagged_signed_no_write_barrier_operator(
        p1: in_place_t,
        p2: *const StorePairkTaggedkTaggedSignedNoWriteBarrierOperator,
    ) -> Self {
        Self { base: __optional_storage_base::<*const Operator, OptionalDestructBaseTrue<*const Operator>>::with_in_place_t_and_store_pairk_taggedk_tagged_signed_no_write_barrier_operator(p1, p2) }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_word32k_tagged_signed_no_write_barrier_operator(
        p1: in_place_t,
        p2: *const StorePairkWord32kTaggedSignedNoWriteBarrierOperator,
    ) -> Self {
        Self { base: __optional_storage_base::<*const Operator, OptionalDestructBaseTrue<*const Operator>>::with_in_place_t_and_store_pairk_word32k_tagged_signed_no_write_barrier_operator(p1, p2) }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_taggedk_word32_no_write_barrier_operator(
        p1: in_place_t,
        p2: *const StorePairkTaggedkWord32NoWriteBarrierOperator,
    ) -> Self {
        Self { base: __optional_storage_base::<*const Operator, OptionalDestructBaseTrue<*const Operator>>::with_in_place_t_and_store_pairk_taggedk_word32_no_write_barrier_operator(p1, p2) }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_tagged_pointerk_compressed_pointer_no_write_barrier_operator(
        p1: in_place_t,
        p2: *const StorePairkTaggedPointerkCompressedPointerNoWriteBarrierOperator,
    ) -> Self {
        Self { base: __optional_storage_base::<*const Operator, OptionalDestructBaseTrue<*const Operator>>::with_in_place_t_and_store_pairk_tagged_pointerk_compressed_pointer_no_write_barrier_operator(p1, p2) }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_word64k_word64_no_write_barrier_operator(
        p1: in_place_t,
        p2: *const StorePairkWord64kWord64NoWriteBarrierOperator,
    ) -> Self {
        Self { base: __optional_storage_base::<*const Operator, OptionalDestructBaseTrue<*const Operator>>::with_in_place_t_and_store_pairk_word64k_word64_no_write_barrier_operator(p1, p2) }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_word32k_tagged_no_write_barrier_operator(
        p1: in_place_t,
        p2: *const StorePairkWord32kTaggedNoWriteBarrierOperator,
    ) -> Self {
        Self { base: __optional_storage_base::<*const Operator, OptionalDestructBaseTrue<*const Operator>>::with_in_place_t_and_store_pairk_word32k_tagged_no_write_barrier_operator(p1, p2) }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_compressedk_tagged_pointer_no_write_barrier_operator(
        p1: in_place_t,
        p2: *const StorePairkCompressedkTaggedPointerNoWriteBarrierOperator,
    ) -> Self {
        Self { base: __optional_storage_base::<*const Operator, OptionalDestructBaseTrue<*const Operator>>::with_in_place_t_and_store_pairk_compressedk_tagged_pointer_no_write_barrier_operator(p1, p2) }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_tagged_signedk_compressed_pointer_no_write_barrier_operator(
        p1: in_place_t,
        p2: *const StorePairkTaggedSignedkCompressedPointerNoWriteBarrierOperator,
    ) -> Self {
        Self { base: __optional_storage_base::<*const Operator, OptionalDestructBaseTrue<*const Operator>>::with_in_place_t_and_store_pairk_tagged_signedk_compressed_pointer_no_write_barrier_operator(p1, p2) }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_word32k_word32_no_write_barrier_operator(
        p1: in_place_t,
        p2: *const StorePairkWord32kWord32NoWriteBarrierOperator,
    ) -> Self {
        Self { base: __optional_storage_base::<*const Operator, OptionalDestructBaseTrue<*const Operator>>::with_in_place_t_and_store_pairk_word32k_word32_no_write_barrier_operator(p1, p2) }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_compressedk_tagged_signed_no_write_barrier_operator(
        p1: in_place_t,
        p2: *const StorePairkCompressedkTaggedSignedNoWriteBarrierOperator,
    ) -> Self {
        Self { base: __optional_storage_base::<*const Operator, OptionalDestructBaseTrue<*const Operator>>::with_in_place_t_and_store_pairk_compressedk_tagged_signed_no_write_barrier_operator(p1, p2) }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_tagged_pointerk_word32_no_write_barrier_operator(
        p1: in_place_t,
        p2: *const StorePairkTaggedPointerkWord32NoWriteBarrierOperator,
    ) -> Self {
        Self { base: __optional_storage_base::<*const Operator, OptionalDestructBaseTrue<*const Operator>>::with_in_place_t_and_store_pairk_tagged_pointerk_word32_no_write_barrier_operator(p1, p2) }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_tagged_pointerk_tagged_no_write_barrier_operator(
        p1: in_place_t,
        p2: *const StorePairkTaggedPointerkTaggedNoWriteBarrierOperator,
    ) -> Self {
        Self { base: __optional_storage_base::<*const Operator, OptionalDestructBaseTrue<*const Operator>>::with_in_place_t_and_store_pairk_tagged_pointerk_tagged_no_write_barrier_operator(p1, p2) }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_compressedk_word32_no_write_barrier_operator(
        p1: in_place_t,
        p2: *const StorePairkCompressedkWord32NoWriteBarrierOperator,
    ) -> Self {
        Self { base: __optional_storage_base::<*const Operator, OptionalDestructBaseTrue<*const Operator>>::with_in_place_t_and_store_pairk_compressedk_word32_no_write_barrier_operator(p1, p2) }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_tagged_pointerk_tagged_signed_no_write_barrier_operator(
        p1: in_place_t,
        p2: *const StorePairkTaggedPointerkTaggedSignedNoWriteBarrierOperator,
    ) -> Self {
        Self { base: __optional_storage_base::<*const Operator, OptionalDestructBaseTrue<*const Operator>>::with_in_place_t_and_store_pairk_tagged_pointerk_tagged_signed_no_write_barrier_operator(p1, p2) }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_compressed_pointerk_tagged_pointer_no_write_barrier_operator(
        p1: in_place_t,
        p2: *const StorePairkCompressedPointerkTaggedPointerNoWriteBarrierOperator,
    ) -> Self {
        Self { base: __optional_storage_base::<*const Operator, OptionalDestructBaseTrue<*const Operator>>::with_in_place_t_and_store_pairk_compressed_pointerk_tagged_pointer_no_write_barrier_operator(p1, p2) }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_tagged_signedk_compressed_no_write_barrier_operator(
        p1: in_place_t,
        p2: *const StorePairkTaggedSignedkCompressedNoWriteBarrierOperator,
    ) -> Self {
        Self { base: __optional_storage_base::<*const Operator, OptionalDestructBaseTrue<*const Operator>>::with_in_place_t_and_store_pairk_tagged_signedk_compressed_no_write_barrier_operator(p1, p2) }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_word32k_compressed_no_write_barrier_operator(
        p1: in_place_t,
        p2: *const StorePairkWord32kCompressedNoWriteBarrierOperator,
    ) -> Self {
        Self { base: __optional_storage_base::<*const Operator, OptionalDestructBaseTrue<*const Operator>>::with_in_place_t_and_store_pairk_word32k_compressed_no_write_barrier_operator(p1, p2) }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_tagged_signedk_tagged_no_write_barrier_operator(
        p1: in_place_t,
        p2: *const StorePairkTaggedSignedkTaggedNoWriteBarrierOperator,
    ) -> Self {
        Self { base: __optional_storage_base::<*const Operator, OptionalDestructBaseTrue<*const Operator>>::with_in_place_t_and_store_pairk_tagged_signedk_tagged_no_write_barrier_operator(p1, p2) }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_taggedk_tagged_pointer_no_write_barrier_operator(
        p1: in_place_t,
        p2: *const StorePairkTaggedkTaggedPointerNoWriteBarrierOperator,
    ) -> Self {
        Self { base: __optional_storage_base::<*const Operator, OptionalDestructBaseTrue<*const Operator>>::with_in_place_t_and_store_pairk_taggedk_tagged_pointer_no_write_barrier_operator(p1, p2) }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_tagged_pointerk_tagged_pointer_no_write_barrier_operator(
        p1: in_place_t,
        p2: *const StorePairkTaggedPointerkTaggedPointerNoWriteBarrierOperator,
    ) -> Self {
        Self { base: __optional_storage_base::<*const Operator, OptionalDestructBaseTrue<*const Operator>>::with_in_place_t_and_store_pairk_tagged_pointerk_tagged_pointer_no_write_barrier_operator(p1, p2) }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_taggedk_compressed_no_write_barrier_operator(
        p1: in_place_t,
        p2: *const StorePairkTaggedkCompressedNoWriteBarrierOperator,
    ) -> Self {
        Self { base: __optional_storage_base::<*const Operator, OptionalDestructBaseTrue<*const Operator>>::with_in_place_t_and_store_pairk_taggedk_compressed_no_write_barrier_operator(p1, p2) }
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

impl __optional_copy_base<optional<usize>> {
    #[inline]
    pub unsafe fn with_in_place_t_and__in_place_t(p1: in_place_t, p2: usize) -> Self {
        Self { base: OptionalStorageBaseUsizeOptional::with_in_place_t_and__in_place_t(p1, p2) }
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

impl __optional_copy_base<*mut VariableProxy> {
    #[inline]
    pub unsafe fn with_in_place_t_and__mutrtcvoid(p1: in_place_t, p2: *mut *mut rt::c_void) -> Self {
        Self { base: __optional_storage_base::<*mut VariableProxy, OptionalDestructBaseTrue<*mut VariableProxy>>::with_in_place_t_and__mutrtcvoid(p1, p2) }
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
    pub unsafe fn with_in_place_t_and_float64_type(p1: in_place_t, p2: *mut Float64Type) -> Self {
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

impl __optional_copy_base<*mut ValueNode> {
    #[inline]
    pub unsafe fn with_in_place_t_and_float64_constant(p1: in_place_t, p2: *mut Float64Constant) -> Self {
        Self { base: __optional_storage_base::<*mut ValueNode, OptionalDestructBaseTrue<*mut ValueNode>>::with_in_place_t_and_float64_constant(p1, p2) }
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
    pub unsafe fn with_in_place_t_and__u8(p1: in_place_t, p2: span<u8, *const u8>) -> Self {
        Self { base: __optional_storage_base::<ModuleWireBytes, OptionalDestructBaseTrue<ModuleWireBytes>>::with_in_place_t_and__u8_span(p1, p2) }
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
    pub unsafe fn with_in_place_t_heap_base(p1: in_place_t, p2: *mut HeapBase, p3: *mut AllocationSampler) -> Self {
        Self { base: __optional_storage_base::<CheckedAllocationSampler, __optional_destruct_base<CheckedAllocationSampler>>::with_in_place_t_and_heap_base(p1, p2, p3), _of: std::marker::PhantomData }
    }
}

impl OptionalCopyBaseFalse<UnicodeString, __optional_destruct_base<UnicodeString>> {
    #[inline]
    pub unsafe fn construct_with_in_place_t_unicode_string(this: *mut Self, p1: in_place_t, p2: *mut UnicodeString) {
        __optional_storage_base::<UnicodeString, __optional_destruct_base<UnicodeString>>::construct_with_in_place_t_in_place_t(this as *mut __optional_storage_base<UnicodeString, __optional_destruct_base<UnicodeString>>, p1, p2);
    }

    #[inline]
    pub unsafe fn destroy_unicode_string(this: *mut Self) {
        __optional_storage_base::<UnicodeString, __optional_destruct_base<UnicodeString>>::destroy_unicode_string(
            this as *mut __optional_storage_base<UnicodeString, __optional_destruct_base<UnicodeString>>,
        );
    }
}

impl OptionalCopyBaseJitPageReference {
    #[inline]
    pub unsafe fn with_in_place_t_jit_page_reference(
        p1: in_place_t,
        p2: *mut pair<JitPageReference, JitPageReference>,
    ) -> Self {
        Self {
            base: OptionalStorageBaseJitPageReference::with_in_place_t_and_jit_page_reference(p1, p2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn destroy_jit_page_reference(this: *mut Self) {
        OptionalStorageBaseJitPageReference::destroy_jit_page_reference(
            this as *mut OptionalStorageBaseJitPageReference,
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

impl OptionalCopyBaseFalse<MutexGuard, __optional_destruct_base<MutexGuard>> {
    #[inline]
    pub unsafe fn with_in_place_t_mutex_guard(p1: in_place_t, p2: *mut MutexGuard) -> Self {
        Self { base: __optional_storage_base::<MutexGuard, __optional_destruct_base<MutexGuard>>::with_in_place_t_and__in_place_t(p1, p2), _of: std::marker::PhantomData }
    }
}

impl OptionalCopyBaseFalse<RwxMemoryWriteScope, __optional_destruct_base<RwxMemoryWriteScope>> {
    #[inline]
    pub unsafe fn with_in_place_t_rwx_memory_write_scope(p1: in_place_t, p2: *const [i8; 22]) -> Self {
        Self { base: __optional_storage_base::<RwxMemoryWriteScope, __optional_destruct_base<RwxMemoryWriteScope>>::with_in_place_t_and__i8_array(p1, p2), _of: std::marker::PhantomData }
    }
}

impl OptionalCopyBaseFalse<FlatContent, __optional_destruct_base<FlatContent>> {
    #[inline]
    pub unsafe fn with_in_place_t_flat_content(p1: in_place_t, p2: *mut FlatContent) -> Self {
        Self { base: __optional_storage_base::<FlatContent, __optional_destruct_base<FlatContent>>::with_in_place_t_and_flat_content(p1, p2), _of: std::marker::PhantomData }
    }
}

impl OptionalCopyBaseFalse<PipelineState, __optional_destruct_base<PipelineState>> {
    #[inline]
    pub unsafe fn construct_with_in_place_t_isolate(
        this: *mut Self,
        p1: in_place_t,
        p2: *mut Isolate,
        p3: Handle<SharedFunctionInfo>,
        p4: *mut OptimizedCompilationInfo,
        p5: *mut ZoneStats,
    ) {
        __optional_storage_base::<PipelineState, __optional_destruct_base<PipelineState>>::construct_with_in_place_t_isolate(this as *mut __optional_storage_base<PipelineState, __optional_destruct_base<PipelineState>>, p1, p2, p3, p4, p5);
    }
}

impl OptionalMoveBaseTrue<bool, __optional_copy_base<bool>> {
    #[inline]
    pub unsafe fn with_in_place_t_and__bool_ptr(p1: in_place_t, p2: *const bool) -> Self {
        Self {
            base: __optional_copy_base::<bool>::with_in_place_t_and__bool_ptr(p1, p2),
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

impl OptionalMoveBaseTrue<*const CompilationDependency, __optional_copy_base<*const CompilationDependency>> {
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

impl OptionalMoveBaseTrue<*const Operator, __optional_copy_base<*const Operator>> {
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

impl OptionalMoveBaseTrue<EmbedderStackState, __optional_copy_base<EmbedderStackState>> {
    #[inline]
    pub unsafe fn new_embedder_stack_state() -> Self {
        Self {
            base: __optional_copy_base::<EmbedderStackState>::new_embedder_stack_state(),
            _of: std::marker::PhantomData,
        }
    }
}

impl OptionalMoveBaseTrue<CollectionType, __optional_copy_base<CollectionType>> {
    #[inline]
    pub unsafe fn new_collection_type() -> Self {
        Self { base: __optional_copy_base::<CollectionType>::new_collection_type(), _of: std::marker::PhantomData }
    }
}

impl OptionalMoveBaseTrue<f64, __optional_copy_base<f64>> {
    #[inline]
    pub unsafe fn with_in_place_t_and__i32(p1: in_place_t, p2: i32) -> Self {
        Self { base: __optional_copy_base::<f64>::with_in_place_t_and__i32(p1, p2), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn new_f64() -> Self {
        Self { base: __optional_copy_base::<f64>::new_f64(), _of: std::marker::PhantomData }
    }
}

impl OptionalMoveBaseTrue<f32, __optional_copy_base<f32>> {
    #[inline]
    pub unsafe fn new_f32() -> Self {
        Self { base: __optional_copy_base::<f32>::new_f32(), _of: std::marker::PhantomData }
    }
}

impl OptionalMoveBaseTrue<i32, __optional_copy_base<i32>> {
    #[inline]
    pub unsafe fn with_in_place_t_and__u32(p1: in_place_t, p2: u32) -> Self {
        Self { base: __optional_copy_base::<i32>::with_in_place_t_and__u32(p1, p2), _of: std::marker::PhantomData }
    }
}

impl OptionalMoveBaseTrue<isize, __optional_copy_base<isize>> {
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

impl OptionalMoveBaseTrue<u32, __optional_copy_base<u32>> {
    #[inline]
    pub unsafe fn with_in_place_t_and__i32(p1: in_place_t, p2: i32) -> Self {
        Self { base: __optional_copy_base::<u32>::with_in_place_t_and__i32(p1, p2), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and__usize(p1: in_place_t, p2: usize) -> Self {
        Self { base: __optional_copy_base::<u32>::with_in_place_t_and__usize(p1, p2), _of: std::marker::PhantomData }
    }
}

impl OptionalMoveBaseTrue<usize, __optional_copy_base<usize>> {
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

impl OptionalMoveBaseTrue<IsolatePriority, __optional_copy_base<IsolatePriority>> {
    #[inline]
    pub unsafe fn new_isolate_priority() -> Self {
        Self { base: __optional_copy_base::<IsolatePriority>::new_isolate_priority(), _of: std::marker::PhantomData }
    }
}

impl OptionalMoveBaseTrue<CompatibilityCheckResult, __optional_copy_base<CompatibilityCheckResult>> {
    #[inline]
    pub unsafe fn new_compatibility_check_result() -> Self {
        Self {
            base: __optional_copy_base::<CompatibilityCheckResult>::new_compatibility_check_result(),
            _of: std::marker::PhantomData,
        }
    }
}

impl OptionalMoveBaseTrue<AllocationSpace, __optional_copy_base<AllocationSpace>> {
    #[inline]
    pub unsafe fn new_allocation_space() -> Self {
        Self { base: __optional_copy_base::<AllocationSpace>::new_allocation_space(), _of: std::marker::PhantomData }
    }
}

impl OptionalMoveBaseTrue<AllocationType, __optional_copy_base<AllocationType>> {
    #[inline]
    pub unsafe fn new_allocation_type() -> Self {
        Self { base: __optional_copy_base::<AllocationType>::new_allocation_type(), _of: std::marker::PhantomData }
    }
}

impl OptionalMoveBaseTrue<BailoutReason, __optional_copy_base<BailoutReason>> {
    #[inline]
    pub unsafe fn new_bailout_reason() -> Self {
        Self { base: __optional_copy_base::<BailoutReason>::new_bailout_reason(), _of: std::marker::PhantomData }
    }
}

impl OptionalMoveBaseTrue<CodeKind, __optional_copy_base<CodeKind>> {
    #[inline]
    pub unsafe fn new_code_kind() -> Self {
        Self { base: __optional_copy_base::<CodeKind>::new_code_kind(), _of: std::marker::PhantomData }
    }
}

impl OptionalMoveBaseTrue<CpuFeature, __optional_copy_base<CpuFeature>> {
    #[inline]
    pub unsafe fn new_cpu_feature() -> Self {
        Self { base: __optional_copy_base::<CpuFeature>::new_cpu_feature(), _of: std::marker::PhantomData }
    }
}

impl OptionalMoveBaseTrue<ElementsKind, __optional_copy_base<ElementsKind>> {
    #[inline]
    pub unsafe fn new_elements_kind() -> Self {
        Self { base: __optional_copy_base::<ElementsKind>::new_elements_kind(), _of: std::marker::PhantomData }
    }
}

impl OptionalMoveBaseTrue<EmbedderStackStateOrigin, __optional_copy_base<EmbedderStackStateOrigin>> {
    #[inline]
    pub unsafe fn new_embedder_stack_state_origin() -> Self {
        Self {
            base: __optional_copy_base::<EmbedderStackStateOrigin>::new_embedder_stack_state_origin(),
            _of: std::marker::PhantomData,
        }
    }
}

impl OptionalMoveBaseTrue<GarbageCollector, __optional_copy_base<GarbageCollector>> {
    #[inline]
    pub unsafe fn new_garbage_collector() -> Self {
        Self { base: __optional_copy_base::<GarbageCollector>::new_garbage_collector(), _of: std::marker::PhantomData }
    }
}

impl OptionalMoveBaseTrue<HeapEntryType, __optional_copy_base<HeapEntryType>> {
    #[inline]
    pub unsafe fn new_heap_entry_type() -> Self {
        Self { base: __optional_copy_base::<HeapEntryType>::new_heap_entry_type(), _of: std::marker::PhantomData }
    }
}

impl OptionalMoveBaseTrue<WorklistTarget, __optional_copy_base<WorklistTarget>> {
    #[inline]
    pub unsafe fn new_worklist_target() -> Self {
        Self { base: __optional_copy_base::<WorklistTarget>::new_worklist_target(), _of: std::marker::PhantomData }
    }
}

impl OptionalMoveBaseTrue<MessageTemplate, __optional_copy_base<MessageTemplate>> {
    #[inline]
    pub unsafe fn new_message_template() -> Self {
        Self { base: __optional_copy_base::<MessageTemplate>::new_message_template(), _of: std::marker::PhantomData }
    }
}

impl OptionalMoveBaseTrue<DisallowGarbageCollection, __optional_copy_base<DisallowGarbageCollection>> {
    #[inline]
    pub unsafe fn with_in_place_t(p1: in_place_t) -> Self {
        Self {
            base: __optional_copy_base::<DisallowGarbageCollection>::with_in_place_t(p1),
            _of: std::marker::PhantomData,
        }
    }
}

impl OptionalMoveBaseTrue<RootIndex, __optional_copy_base<RootIndex>> {
    #[inline]
    pub unsafe fn new_root_index() -> Self {
        Self { base: __optional_copy_base::<RootIndex>::new_root_index(), _of: std::marker::PhantomData }
    }
}

impl OptionalMoveBaseTrue<FunctionId, __optional_copy_base<FunctionId>> {
    #[inline]
    pub unsafe fn new_function_id() -> Self {
        Self { base: __optional_copy_base::<FunctionId>::new_function_id(), _of: std::marker::PhantomData }
    }
}

impl OptionalMoveBaseTrue<*mut VariableProxy, __optional_copy_base<*mut VariableProxy>> {
    #[inline]
    pub unsafe fn with_in_place_t_and__mutrtcvoid(p1: in_place_t, p2: *mut *mut rt::c_void) -> Self {
        Self {
            base: __optional_copy_base::<*mut VariableProxy>::with_in_place_t_and__mutrtcvoid(p1, p2),
            _of: std::marker::PhantomData,
        }
    }
}

impl OptionalMoveBaseTrue<FlagsCondition, __optional_copy_base<FlagsCondition>> {
    #[inline]
    pub unsafe fn new_flags_condition() -> Self {
        Self { base: __optional_copy_base::<FlagsCondition>::new_flags_condition(), _of: std::marker::PhantomData }
    }
}

impl OptionalMoveBaseTrue<types::Type, __optional_copy_base<types::Type>> {
    #[inline]
    pub unsafe fn with_in_place_t_and_float64_type(p1: in_place_t, p2: *mut Float64Type) -> Self {
        Self {
            base: __optional_copy_base::<types::Type>::with_in_place_t_and_float64_type(p1, p2),
            _of: std::marker::PhantomData,
        }
    }
}

impl OptionalMoveBaseTrue<Bytecode, __optional_copy_base<Bytecode>> {
    #[inline]
    pub unsafe fn new_bytecode() -> Self {
        Self { base: __optional_copy_base::<Bytecode>::new_bytecode(), _of: std::marker::PhantomData }
    }
}

impl OptionalMoveBaseTrue<MaglevPhase, __optional_copy_base<MaglevPhase>> {
    #[inline]
    pub unsafe fn new_maglev_phase() -> Self {
        Self { base: __optional_copy_base::<MaglevPhase>::new_maglev_phase(), _of: std::marker::PhantomData }
    }
}

impl OptionalMoveBaseTrue<ProcessResult, __optional_copy_base<ProcessResult>> {
    #[inline]
    pub unsafe fn new_process_result() -> Self {
        Self { base: __optional_copy_base::<ProcessResult>::new_process_result(), _of: std::marker::PhantomData }
    }
}

impl OptionalMoveBaseTrue<*mut ValueNode, __optional_copy_base<*mut ValueNode>> {
    #[inline]
    pub unsafe fn with_in_place_t_and_float64_constant(p1: in_place_t, p2: *mut Float64Constant) -> Self {
        Self {
            base: __optional_copy_base::<*mut ValueNode>::with_in_place_t_and_float64_constant(p1, p2),
            _of: std::marker::PhantomData,
        }
    }
}

impl OptionalMoveBaseTrue<regexp_bytecodes::Bytecode, __optional_copy_base<regexp_bytecodes::Bytecode>> {
    #[inline]
    pub unsafe fn new_bytecode() -> Self {
        Self { base: __optional_copy_base::<regexp_bytecodes::Bytecode>::new_bytecode(), _of: std::marker::PhantomData }
    }
}

impl OptionalMoveBaseTrue<AddressType, __optional_copy_base<AddressType>> {
    #[inline]
    pub unsafe fn new_address_type() -> Self {
        Self { base: __optional_copy_base::<AddressType>::new_address_type(), _of: std::marker::PhantomData }
    }
}

impl OptionalMoveBaseTrue<ModuleWireBytes, __optional_copy_base<ModuleWireBytes>> {
    #[inline]
    pub unsafe fn with_in_place_t_and__u8(p1: in_place_t, p2: span<u8, *const u8>) -> Self {
        Self {
            base: __optional_copy_base::<ModuleWireBytes>::with_in_place_t_and__u8(p1, p2),
            _of: std::marker::PhantomData,
        }
    }
}

impl OptionalMoveBaseTrue<ValueKind, __optional_copy_base<ValueKind>> {
    #[inline]
    pub unsafe fn new_value_kind() -> Self {
        Self { base: __optional_copy_base::<ValueKind>::new_value_kind(), _of: std::marker::PhantomData }
    }
}

impl OptionalMoveBaseTrue<ValueType, __optional_copy_base<ValueType>> {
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

impl __optional_move_base<CheckedAllocationSampler, __optional_destruct_base<CheckedAllocationSampler>> {
    #[inline]
    pub unsafe fn with_in_place_t_heap_base(p1: in_place_t, p2: *mut HeapBase, p3: *mut AllocationSampler) -> Self {
        Self { base: OptionalCopyBaseFalse::<CheckedAllocationSampler, __optional_destruct_base<CheckedAllocationSampler>>::with_in_place_t_heap_base(p1, p2, p3), _of: std::marker::PhantomData }
    }
}

impl __optional_move_base<UnicodeString, __optional_destruct_base<UnicodeString>> {
    #[inline]
    pub unsafe fn construct_with_in_place_t_unicode_string(this: *mut Self, p1: in_place_t, p2: *mut UnicodeString) {
        OptionalCopyBaseFalse::<UnicodeString, __optional_destruct_base<UnicodeString>>::construct_with_in_place_t_unicode_string(this as *mut OptionalCopyBaseFalse<UnicodeString, __optional_destruct_base<UnicodeString>>, p1, p2);
    }

    #[inline]
    pub unsafe fn destroy_unicode_string(this: *mut Self) {
        OptionalCopyBaseFalse::<UnicodeString, __optional_destruct_base<UnicodeString>>::destroy_unicode_string(
            this as *mut OptionalCopyBaseFalse<UnicodeString, __optional_destruct_base<UnicodeString>>,
        );
    }
}

impl OptionalMoveBaseJitPageReference {
    #[inline]
    pub unsafe fn with_in_place_t_jit_page_reference(
        p1: in_place_t,
        p2: *mut pair<JitPageReference, JitPageReference>,
    ) -> Self {
        Self {
            base: OptionalCopyBaseJitPageReference::with_in_place_t_jit_page_reference(p1, p2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn destroy_jit_page_reference(this: *mut Self) {
        OptionalCopyBaseJitPageReference::destroy_jit_page_reference(this as *mut OptionalCopyBaseJitPageReference);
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

impl __optional_move_base<MutexGuard, __optional_destruct_base<MutexGuard>> {
    #[inline]
    pub unsafe fn with_in_place_t_mutex_guard(p1: in_place_t, p2: *mut MutexGuard) -> Self {
        Self {
            base:
                OptionalCopyBaseFalse::<MutexGuard, __optional_destruct_base<MutexGuard>>::with_in_place_t_mutex_guard(
                    p1, p2,
                ),
            _of: std::marker::PhantomData,
        }
    }
}

impl __optional_move_base<RwxMemoryWriteScope, __optional_destruct_base<RwxMemoryWriteScope>> {
    #[inline]
    pub unsafe fn with_in_place_t_rwx_memory_write_scope(p1: in_place_t, p2: *const [i8; 22]) -> Self {
        Self { base: OptionalCopyBaseFalse::<RwxMemoryWriteScope, __optional_destruct_base<RwxMemoryWriteScope>>::with_in_place_t_rwx_memory_write_scope(p1, p2), _of: std::marker::PhantomData }
    }
}

impl __optional_move_base<FlatContent, __optional_destruct_base<FlatContent>> {
    #[inline]
    pub unsafe fn with_in_place_t_flat_content(p1: in_place_t, p2: *mut FlatContent) -> Self {
        Self { base: OptionalCopyBaseFalse::<FlatContent, __optional_destruct_base<FlatContent>>::with_in_place_t_flat_content(p1, p2), _of: std::marker::PhantomData }
    }
}

impl __optional_move_base<PipelineState, __optional_destruct_base<PipelineState>> {
    #[inline]
    pub unsafe fn construct_with_in_place_t_isolate(
        this: *mut Self,
        p1: in_place_t,
        p2: *mut Isolate,
        p3: Handle<SharedFunctionInfo>,
        p4: *mut OptimizedCompilationInfo,
        p5: *mut ZoneStats,
    ) {
        OptionalCopyBaseFalse::<PipelineState, __optional_destruct_base<PipelineState>>::construct_with_in_place_t_isolate(this as *mut OptionalCopyBaseFalse<PipelineState, __optional_destruct_base<PipelineState>>, p1, p2, p3, p4, p5);
    }
}

impl OptionalMoveBaseVariable {
    #[inline]
    pub unsafe fn construct_move_variable(this: *mut Self, __opt: *mut Self) {
        let made = OptionalCopyBaseVariable::new();
        rt::copy_bytes(
            this as *mut u8,
            &raw const made as *const u8,
            offset_of!(OptionalCopyBaseVariable, base.base.__engaged) + size_of::<bool>(),
        );
        OptionalStorageBaseVariable::__construct_from_variable(&raw mut (*this).base.base, __opt);
    }
}

impl OptionalCopyAssignBaseTrue<bool> {
    #[inline]
    pub unsafe fn new_bool() -> Self {
        Self { base: OptionalMoveBaseTrue::<bool, __optional_copy_base<bool>>::new_bool() }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and__bool_ptr(p1: in_place_t, p2: *const bool) -> Self {
        Self { base: OptionalMoveBaseTrue::<bool, __optional_copy_base<bool>>::with_in_place_t_and__bool_ptr(p1, p2) }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and__i32(p1: in_place_t, p2: i32) -> Self {
        Self { base: OptionalMoveBaseTrue::<bool, __optional_copy_base<bool>>::with_in_place_t_and__i32(p1, p2) }
    }
}

impl OptionalCopyAssignBaseTrue<*const CompilationDependency> {
    #[inline]
    pub unsafe fn with_in_place_t_and_field_constness_dependency(
        p1: in_place_t,
        p2: *mut FieldConstnessDependency,
    ) -> Self {
        Self {
            base: OptionalMoveBaseTrue::<
                *const CompilationDependency,
                __optional_copy_base<*const CompilationDependency>,
            >::with_in_place_t_and_field_constness_dependency(p1, p2),
        }
    }
}

impl OptionalCopyAssignBaseTrue<*const Operator> {
    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_compressed_pointerk_compressed_no_write_barrier_operator(
        p1: in_place_t,
        p2: *const StorePairkCompressedPointerkCompressedNoWriteBarrierOperator,
    ) -> Self {
        Self { base: OptionalMoveBaseTrue::<*const Operator, __optional_copy_base<*const Operator>>::with_in_place_t_and_store_pairk_compressed_pointerk_compressed_no_write_barrier_operator(p1, p2) }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_compressedk_compressed_no_write_barrier_operator(
        p1: in_place_t,
        p2: *const StorePairkCompressedkCompressedNoWriteBarrierOperator,
    ) -> Self {
        Self { base: OptionalMoveBaseTrue::<*const Operator, __optional_copy_base<*const Operator>>::with_in_place_t_and_store_pairk_compressedk_compressed_no_write_barrier_operator(p1, p2) }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_compressed_pointerk_tagged_no_write_barrier_operator(
        p1: in_place_t,
        p2: *const StorePairkCompressedPointerkTaggedNoWriteBarrierOperator,
    ) -> Self {
        Self { base: OptionalMoveBaseTrue::<*const Operator, __optional_copy_base<*const Operator>>::with_in_place_t_and_store_pairk_compressed_pointerk_tagged_no_write_barrier_operator(p1, p2) }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_word32k_tagged_pointer_no_write_barrier_operator(
        p1: in_place_t,
        p2: *const StorePairkWord32kTaggedPointerNoWriteBarrierOperator,
    ) -> Self {
        Self { base: OptionalMoveBaseTrue::<*const Operator, __optional_copy_base<*const Operator>>::with_in_place_t_and_store_pairk_word32k_tagged_pointer_no_write_barrier_operator(p1, p2) }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_taggedk_tagged_no_write_barrier_operator(
        p1: in_place_t,
        p2: *const StorePairkTaggedkTaggedNoWriteBarrierOperator,
    ) -> Self {
        Self { base: OptionalMoveBaseTrue::<*const Operator, __optional_copy_base<*const Operator>>::with_in_place_t_and_store_pairk_taggedk_tagged_no_write_barrier_operator(p1, p2) }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_compressed_pointerk_compressed_pointer_no_write_barrier_operator(
        p1: in_place_t,
        p2: *const StorePairkCompressedPointerkCompressedPointerNoWriteBarrierOperator,
    ) -> Self {
        Self { base: OptionalMoveBaseTrue::<*const Operator, __optional_copy_base<*const Operator>>::with_in_place_t_and_store_pairk_compressed_pointerk_compressed_pointer_no_write_barrier_operator(p1, p2) }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_tagged_pointerk_compressed_no_write_barrier_operator(
        p1: in_place_t,
        p2: *const StorePairkTaggedPointerkCompressedNoWriteBarrierOperator,
    ) -> Self {
        Self { base: OptionalMoveBaseTrue::<*const Operator, __optional_copy_base<*const Operator>>::with_in_place_t_and_store_pairk_tagged_pointerk_compressed_no_write_barrier_operator(p1, p2) }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_compressed_pointerk_tagged_signed_no_write_barrier_operator(
        p1: in_place_t,
        p2: *const StorePairkCompressedPointerkTaggedSignedNoWriteBarrierOperator,
    ) -> Self {
        Self { base: OptionalMoveBaseTrue::<*const Operator, __optional_copy_base<*const Operator>>::with_in_place_t_and_store_pairk_compressed_pointerk_tagged_signed_no_write_barrier_operator(p1, p2) }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_compressedk_tagged_no_write_barrier_operator(
        p1: in_place_t,
        p2: *const StorePairkCompressedkTaggedNoWriteBarrierOperator,
    ) -> Self {
        Self { base: OptionalMoveBaseTrue::<*const Operator, __optional_copy_base<*const Operator>>::with_in_place_t_and_store_pairk_compressedk_tagged_no_write_barrier_operator(p1, p2) }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_compressed_pointerk_word32_no_write_barrier_operator(
        p1: in_place_t,
        p2: *const StorePairkCompressedPointerkWord32NoWriteBarrierOperator,
    ) -> Self {
        Self { base: OptionalMoveBaseTrue::<*const Operator, __optional_copy_base<*const Operator>>::with_in_place_t_and_store_pairk_compressed_pointerk_word32_no_write_barrier_operator(p1, p2) }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_compressedk_compressed_pointer_no_write_barrier_operator(
        p1: in_place_t,
        p2: *const StorePairkCompressedkCompressedPointerNoWriteBarrierOperator,
    ) -> Self {
        Self { base: OptionalMoveBaseTrue::<*const Operator, __optional_copy_base<*const Operator>>::with_in_place_t_and_store_pairk_compressedk_compressed_pointer_no_write_barrier_operator(p1, p2) }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_tagged_signedk_tagged_pointer_no_write_barrier_operator(
        p1: in_place_t,
        p2: *const StorePairkTaggedSignedkTaggedPointerNoWriteBarrierOperator,
    ) -> Self {
        Self { base: OptionalMoveBaseTrue::<*const Operator, __optional_copy_base<*const Operator>>::with_in_place_t_and_store_pairk_tagged_signedk_tagged_pointer_no_write_barrier_operator(p1, p2) }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_taggedk_compressed_pointer_no_write_barrier_operator(
        p1: in_place_t,
        p2: *const StorePairkTaggedkCompressedPointerNoWriteBarrierOperator,
    ) -> Self {
        Self { base: OptionalMoveBaseTrue::<*const Operator, __optional_copy_base<*const Operator>>::with_in_place_t_and_store_pairk_taggedk_compressed_pointer_no_write_barrier_operator(p1, p2) }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_tagged_signedk_tagged_signed_no_write_barrier_operator(
        p1: in_place_t,
        p2: *const StorePairkTaggedSignedkTaggedSignedNoWriteBarrierOperator,
    ) -> Self {
        Self { base: OptionalMoveBaseTrue::<*const Operator, __optional_copy_base<*const Operator>>::with_in_place_t_and_store_pairk_tagged_signedk_tagged_signed_no_write_barrier_operator(p1, p2) }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_word32k_compressed_pointer_no_write_barrier_operator(
        p1: in_place_t,
        p2: *const StorePairkWord32kCompressedPointerNoWriteBarrierOperator,
    ) -> Self {
        Self { base: OptionalMoveBaseTrue::<*const Operator, __optional_copy_base<*const Operator>>::with_in_place_t_and_store_pairk_word32k_compressed_pointer_no_write_barrier_operator(p1, p2) }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_tagged_signedk_word32_no_write_barrier_operator(
        p1: in_place_t,
        p2: *const StorePairkTaggedSignedkWord32NoWriteBarrierOperator,
    ) -> Self {
        Self { base: OptionalMoveBaseTrue::<*const Operator, __optional_copy_base<*const Operator>>::with_in_place_t_and_store_pairk_tagged_signedk_word32_no_write_barrier_operator(p1, p2) }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_taggedk_tagged_signed_no_write_barrier_operator(
        p1: in_place_t,
        p2: *const StorePairkTaggedkTaggedSignedNoWriteBarrierOperator,
    ) -> Self {
        Self { base: OptionalMoveBaseTrue::<*const Operator, __optional_copy_base<*const Operator>>::with_in_place_t_and_store_pairk_taggedk_tagged_signed_no_write_barrier_operator(p1, p2) }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_word32k_tagged_signed_no_write_barrier_operator(
        p1: in_place_t,
        p2: *const StorePairkWord32kTaggedSignedNoWriteBarrierOperator,
    ) -> Self {
        Self { base: OptionalMoveBaseTrue::<*const Operator, __optional_copy_base<*const Operator>>::with_in_place_t_and_store_pairk_word32k_tagged_signed_no_write_barrier_operator(p1, p2) }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_taggedk_word32_no_write_barrier_operator(
        p1: in_place_t,
        p2: *const StorePairkTaggedkWord32NoWriteBarrierOperator,
    ) -> Self {
        Self { base: OptionalMoveBaseTrue::<*const Operator, __optional_copy_base<*const Operator>>::with_in_place_t_and_store_pairk_taggedk_word32_no_write_barrier_operator(p1, p2) }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_tagged_pointerk_compressed_pointer_no_write_barrier_operator(
        p1: in_place_t,
        p2: *const StorePairkTaggedPointerkCompressedPointerNoWriteBarrierOperator,
    ) -> Self {
        Self { base: OptionalMoveBaseTrue::<*const Operator, __optional_copy_base<*const Operator>>::with_in_place_t_and_store_pairk_tagged_pointerk_compressed_pointer_no_write_barrier_operator(p1, p2) }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_word64k_word64_no_write_barrier_operator(
        p1: in_place_t,
        p2: *const StorePairkWord64kWord64NoWriteBarrierOperator,
    ) -> Self {
        Self { base: OptionalMoveBaseTrue::<*const Operator, __optional_copy_base<*const Operator>>::with_in_place_t_and_store_pairk_word64k_word64_no_write_barrier_operator(p1, p2) }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_word32k_tagged_no_write_barrier_operator(
        p1: in_place_t,
        p2: *const StorePairkWord32kTaggedNoWriteBarrierOperator,
    ) -> Self {
        Self { base: OptionalMoveBaseTrue::<*const Operator, __optional_copy_base<*const Operator>>::with_in_place_t_and_store_pairk_word32k_tagged_no_write_barrier_operator(p1, p2) }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_compressedk_tagged_pointer_no_write_barrier_operator(
        p1: in_place_t,
        p2: *const StorePairkCompressedkTaggedPointerNoWriteBarrierOperator,
    ) -> Self {
        Self { base: OptionalMoveBaseTrue::<*const Operator, __optional_copy_base<*const Operator>>::with_in_place_t_and_store_pairk_compressedk_tagged_pointer_no_write_barrier_operator(p1, p2) }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_tagged_signedk_compressed_pointer_no_write_barrier_operator(
        p1: in_place_t,
        p2: *const StorePairkTaggedSignedkCompressedPointerNoWriteBarrierOperator,
    ) -> Self {
        Self { base: OptionalMoveBaseTrue::<*const Operator, __optional_copy_base<*const Operator>>::with_in_place_t_and_store_pairk_tagged_signedk_compressed_pointer_no_write_barrier_operator(p1, p2) }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_word32k_word32_no_write_barrier_operator(
        p1: in_place_t,
        p2: *const StorePairkWord32kWord32NoWriteBarrierOperator,
    ) -> Self {
        Self { base: OptionalMoveBaseTrue::<*const Operator, __optional_copy_base<*const Operator>>::with_in_place_t_and_store_pairk_word32k_word32_no_write_barrier_operator(p1, p2) }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_compressedk_tagged_signed_no_write_barrier_operator(
        p1: in_place_t,
        p2: *const StorePairkCompressedkTaggedSignedNoWriteBarrierOperator,
    ) -> Self {
        Self { base: OptionalMoveBaseTrue::<*const Operator, __optional_copy_base<*const Operator>>::with_in_place_t_and_store_pairk_compressedk_tagged_signed_no_write_barrier_operator(p1, p2) }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_tagged_pointerk_word32_no_write_barrier_operator(
        p1: in_place_t,
        p2: *const StorePairkTaggedPointerkWord32NoWriteBarrierOperator,
    ) -> Self {
        Self { base: OptionalMoveBaseTrue::<*const Operator, __optional_copy_base<*const Operator>>::with_in_place_t_and_store_pairk_tagged_pointerk_word32_no_write_barrier_operator(p1, p2) }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_tagged_pointerk_tagged_no_write_barrier_operator(
        p1: in_place_t,
        p2: *const StorePairkTaggedPointerkTaggedNoWriteBarrierOperator,
    ) -> Self {
        Self { base: OptionalMoveBaseTrue::<*const Operator, __optional_copy_base<*const Operator>>::with_in_place_t_and_store_pairk_tagged_pointerk_tagged_no_write_barrier_operator(p1, p2) }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_compressedk_word32_no_write_barrier_operator(
        p1: in_place_t,
        p2: *const StorePairkCompressedkWord32NoWriteBarrierOperator,
    ) -> Self {
        Self { base: OptionalMoveBaseTrue::<*const Operator, __optional_copy_base<*const Operator>>::with_in_place_t_and_store_pairk_compressedk_word32_no_write_barrier_operator(p1, p2) }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_tagged_pointerk_tagged_signed_no_write_barrier_operator(
        p1: in_place_t,
        p2: *const StorePairkTaggedPointerkTaggedSignedNoWriteBarrierOperator,
    ) -> Self {
        Self { base: OptionalMoveBaseTrue::<*const Operator, __optional_copy_base<*const Operator>>::with_in_place_t_and_store_pairk_tagged_pointerk_tagged_signed_no_write_barrier_operator(p1, p2) }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_compressed_pointerk_tagged_pointer_no_write_barrier_operator(
        p1: in_place_t,
        p2: *const StorePairkCompressedPointerkTaggedPointerNoWriteBarrierOperator,
    ) -> Self {
        Self { base: OptionalMoveBaseTrue::<*const Operator, __optional_copy_base<*const Operator>>::with_in_place_t_and_store_pairk_compressed_pointerk_tagged_pointer_no_write_barrier_operator(p1, p2) }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_tagged_signedk_compressed_no_write_barrier_operator(
        p1: in_place_t,
        p2: *const StorePairkTaggedSignedkCompressedNoWriteBarrierOperator,
    ) -> Self {
        Self { base: OptionalMoveBaseTrue::<*const Operator, __optional_copy_base<*const Operator>>::with_in_place_t_and_store_pairk_tagged_signedk_compressed_no_write_barrier_operator(p1, p2) }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_word32k_compressed_no_write_barrier_operator(
        p1: in_place_t,
        p2: *const StorePairkWord32kCompressedNoWriteBarrierOperator,
    ) -> Self {
        Self { base: OptionalMoveBaseTrue::<*const Operator, __optional_copy_base<*const Operator>>::with_in_place_t_and_store_pairk_word32k_compressed_no_write_barrier_operator(p1, p2) }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_tagged_signedk_tagged_no_write_barrier_operator(
        p1: in_place_t,
        p2: *const StorePairkTaggedSignedkTaggedNoWriteBarrierOperator,
    ) -> Self {
        Self { base: OptionalMoveBaseTrue::<*const Operator, __optional_copy_base<*const Operator>>::with_in_place_t_and_store_pairk_tagged_signedk_tagged_no_write_barrier_operator(p1, p2) }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_taggedk_tagged_pointer_no_write_barrier_operator(
        p1: in_place_t,
        p2: *const StorePairkTaggedkTaggedPointerNoWriteBarrierOperator,
    ) -> Self {
        Self { base: OptionalMoveBaseTrue::<*const Operator, __optional_copy_base<*const Operator>>::with_in_place_t_and_store_pairk_taggedk_tagged_pointer_no_write_barrier_operator(p1, p2) }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_tagged_pointerk_tagged_pointer_no_write_barrier_operator(
        p1: in_place_t,
        p2: *const StorePairkTaggedPointerkTaggedPointerNoWriteBarrierOperator,
    ) -> Self {
        Self { base: OptionalMoveBaseTrue::<*const Operator, __optional_copy_base<*const Operator>>::with_in_place_t_and_store_pairk_tagged_pointerk_tagged_pointer_no_write_barrier_operator(p1, p2) }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_taggedk_compressed_no_write_barrier_operator(
        p1: in_place_t,
        p2: *const StorePairkTaggedkCompressedNoWriteBarrierOperator,
    ) -> Self {
        Self { base: OptionalMoveBaseTrue::<*const Operator, __optional_copy_base<*const Operator>>::with_in_place_t_and_store_pairk_taggedk_compressed_no_write_barrier_operator(p1, p2) }
    }
}

impl OptionalCopyAssignBaseTrue<EmbedderStackState> {
    #[inline]
    pub unsafe fn new_embedder_stack_state() -> Self {
        Self { base: OptionalMoveBaseTrue::<EmbedderStackState, __optional_copy_base<EmbedderStackState>>::new_embedder_stack_state() }
    }
}

impl OptionalCopyAssignBaseTrue<CollectionType> {
    #[inline]
    pub unsafe fn new_collection_type() -> Self {
        Self {
            base: OptionalMoveBaseTrue::<CollectionType, __optional_copy_base<CollectionType>>::new_collection_type(),
        }
    }
}

impl OptionalCopyAssignBaseTrue<f64> {
    #[inline]
    pub unsafe fn new_f64() -> Self { Self { base: OptionalMoveBaseTrue::<f64, __optional_copy_base<f64>>::new_f64() } }

    #[inline]
    pub unsafe fn with_in_place_t_and__i32(p1: in_place_t, p2: i32) -> Self {
        Self { base: OptionalMoveBaseTrue::<f64, __optional_copy_base<f64>>::with_in_place_t_and__i32(p1, p2) }
    }
}

impl OptionalCopyAssignBaseTrue<f32> {
    #[inline]
    pub unsafe fn new_f32() -> Self { Self { base: OptionalMoveBaseTrue::<f32, __optional_copy_base<f32>>::new_f32() } }
}

impl OptionalCopyAssignBaseTrue<i32> {
    #[inline]
    pub unsafe fn with_in_place_t_and__u32(p1: in_place_t, p2: u32) -> Self {
        Self { base: OptionalMoveBaseTrue::<i32, __optional_copy_base<i32>>::with_in_place_t_and__u32(p1, p2) }
    }
}

impl OptionalCopyAssignBaseTrue<isize> {
    #[inline]
    pub unsafe fn new_isize() -> Self {
        Self { base: OptionalMoveBaseTrue::<isize, __optional_copy_base<isize>>::new_isize() }
    }
}

impl OptionalCopyAssignBaseTrue<optional<usize>> {
    #[inline]
    pub unsafe fn with_in_place_t_and__in_place_t(p1: in_place_t, p2: usize) -> Self {
        Self { base: OptionalMoveBaseUsizeOptional::with_in_place_t_and__in_place_t(p1, p2) }
    }
}

impl OptionalCopyAssignBaseTrue<u32> {
    #[inline]
    pub unsafe fn with_in_place_t_and__i32(p1: in_place_t, p2: i32) -> Self {
        Self { base: OptionalMoveBaseTrue::<u32, __optional_copy_base<u32>>::with_in_place_t_and__i32(p1, p2) }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and__usize(p1: in_place_t, p2: usize) -> Self {
        Self { base: OptionalMoveBaseTrue::<u32, __optional_copy_base<u32>>::with_in_place_t_and__usize(p1, p2) }
    }
}

impl OptionalCopyAssignBaseTrue<usize> {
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

impl OptionalCopyAssignBaseTrue<IsolatePriority> {
    #[inline]
    pub unsafe fn new_isolate_priority() -> Self {
        Self {
            base: OptionalMoveBaseTrue::<IsolatePriority, __optional_copy_base<IsolatePriority>>::new_isolate_priority(
            ),
        }
    }
}

impl OptionalCopyAssignBaseTrue<CompatibilityCheckResult> {
    #[inline]
    pub unsafe fn new_compatibility_check_result() -> Self {
        Self { base: OptionalMoveBaseTrue::<CompatibilityCheckResult, __optional_copy_base<CompatibilityCheckResult>>::new_compatibility_check_result() }
    }
}

impl OptionalCopyAssignBaseTrue<AllocationSpace> {
    #[inline]
    pub unsafe fn new_allocation_space() -> Self {
        Self {
            base: OptionalMoveBaseTrue::<AllocationSpace, __optional_copy_base<AllocationSpace>>::new_allocation_space(
            ),
        }
    }
}

impl OptionalCopyAssignBaseTrue<AllocationType> {
    #[inline]
    pub unsafe fn new_allocation_type() -> Self {
        Self {
            base: OptionalMoveBaseTrue::<AllocationType, __optional_copy_base<AllocationType>>::new_allocation_type(),
        }
    }
}

impl OptionalCopyAssignBaseTrue<BailoutReason> {
    #[inline]
    pub unsafe fn new_bailout_reason() -> Self {
        Self { base: OptionalMoveBaseTrue::<BailoutReason, __optional_copy_base<BailoutReason>>::new_bailout_reason() }
    }
}

impl OptionalCopyAssignBaseTrue<CodeKind> {
    #[inline]
    pub unsafe fn new_code_kind() -> Self {
        Self { base: OptionalMoveBaseTrue::<CodeKind, __optional_copy_base<CodeKind>>::new_code_kind() }
    }
}

impl OptionalCopyAssignBaseTrue<CpuFeature> {
    #[inline]
    pub unsafe fn new_cpu_feature() -> Self {
        Self { base: OptionalMoveBaseTrue::<CpuFeature, __optional_copy_base<CpuFeature>>::new_cpu_feature() }
    }
}

impl OptionalCopyAssignBaseTrue<ElementsKind> {
    #[inline]
    pub unsafe fn new_elements_kind() -> Self {
        Self { base: OptionalMoveBaseTrue::<ElementsKind, __optional_copy_base<ElementsKind>>::new_elements_kind() }
    }
}

impl OptionalCopyAssignBaseTrue<EmbedderStackStateOrigin> {
    #[inline]
    pub unsafe fn new_embedder_stack_state_origin() -> Self {
        Self { base: OptionalMoveBaseTrue::<EmbedderStackStateOrigin, __optional_copy_base<EmbedderStackStateOrigin>>::new_embedder_stack_state_origin() }
    }
}

impl OptionalCopyAssignBaseTrue<GarbageCollector> {
    #[inline]
    pub unsafe fn new_garbage_collector() -> Self {
        Self {
            base:
                OptionalMoveBaseTrue::<GarbageCollector, __optional_copy_base<GarbageCollector>>::new_garbage_collector(
                ),
        }
    }
}

impl OptionalCopyAssignBaseTrue<HeapEntryType> {
    #[inline]
    pub unsafe fn new_heap_entry_type() -> Self {
        Self { base: OptionalMoveBaseTrue::<HeapEntryType, __optional_copy_base<HeapEntryType>>::new_heap_entry_type() }
    }
}

impl OptionalCopyAssignBaseTrue<WorklistTarget> {
    #[inline]
    pub unsafe fn new_worklist_target() -> Self {
        Self {
            base: OptionalMoveBaseTrue::<WorklistTarget, __optional_copy_base<WorklistTarget>>::new_worklist_target(),
        }
    }
}

impl OptionalCopyAssignBaseTrue<MessageTemplate> {
    #[inline]
    pub unsafe fn new_message_template() -> Self {
        Self {
            base: OptionalMoveBaseTrue::<MessageTemplate, __optional_copy_base<MessageTemplate>>::new_message_template(
            ),
        }
    }
}

impl OptionalCopyAssignBaseTrue<DisallowGarbageCollection> {
    #[inline]
    pub unsafe fn with_in_place_t(p1: in_place_t) -> Self {
        Self { base: OptionalMoveBaseTrue::<DisallowGarbageCollection, __optional_copy_base<DisallowGarbageCollection>>::with_in_place_t(p1) }
    }
}

impl OptionalCopyAssignBaseTrue<RootIndex> {
    #[inline]
    pub unsafe fn new_root_index() -> Self {
        Self { base: OptionalMoveBaseTrue::<RootIndex, __optional_copy_base<RootIndex>>::new_root_index() }
    }
}

impl OptionalCopyAssignBaseTrue<FunctionId> {
    #[inline]
    pub unsafe fn new_function_id() -> Self {
        Self { base: OptionalMoveBaseTrue::<FunctionId, __optional_copy_base<FunctionId>>::new_function_id() }
    }
}

impl OptionalCopyAssignBaseTrue<*mut VariableProxy> {
    #[inline]
    pub unsafe fn with_in_place_t_and__mutrtcvoid(p1: in_place_t, p2: *mut *mut rt::c_void) -> Self {
        Self { base: OptionalMoveBaseTrue::<*mut VariableProxy, __optional_copy_base<*mut VariableProxy>>::with_in_place_t_and__mutrtcvoid(p1, p2) }
    }
}

impl OptionalCopyAssignBaseTrue<FlagsCondition> {
    #[inline]
    pub unsafe fn new_flags_condition() -> Self {
        Self {
            base: OptionalMoveBaseTrue::<FlagsCondition, __optional_copy_base<FlagsCondition>>::new_flags_condition(),
        }
    }
}

impl OptionalCopyAssignBaseTrue<types::Type> {
    #[inline]
    pub unsafe fn with_in_place_t_and_float64_type(p1: in_place_t, p2: *mut Float64Type) -> Self {
        Self {
            base:
                OptionalMoveBaseTrue::<types::Type, __optional_copy_base<types::Type>>::with_in_place_t_and_float64_type(
                    p1, p2,
                ),
        }
    }
}

impl OptionalCopyAssignBaseTrue<Bytecode> {
    #[inline]
    pub unsafe fn new_bytecode() -> Self {
        Self { base: OptionalMoveBaseTrue::<Bytecode, __optional_copy_base<Bytecode>>::new_bytecode() }
    }
}

impl OptionalCopyAssignBaseTrue<MaglevPhase> {
    #[inline]
    pub unsafe fn new_maglev_phase() -> Self {
        Self { base: OptionalMoveBaseTrue::<MaglevPhase, __optional_copy_base<MaglevPhase>>::new_maglev_phase() }
    }
}

impl OptionalCopyAssignBaseTrue<ProcessResult> {
    #[inline]
    pub unsafe fn new_process_result() -> Self {
        Self { base: OptionalMoveBaseTrue::<ProcessResult, __optional_copy_base<ProcessResult>>::new_process_result() }
    }
}

impl OptionalCopyAssignBaseTrue<*mut ValueNode> {
    #[inline]
    pub unsafe fn with_in_place_t_and_float64_constant(p1: in_place_t, p2: *mut Float64Constant) -> Self {
        Self { base: OptionalMoveBaseTrue::<*mut ValueNode, __optional_copy_base<*mut ValueNode>>::with_in_place_t_and_float64_constant(p1, p2) }
    }
}

impl OptionalCopyAssignBaseTrue<regexp_bytecodes::Bytecode> {
    #[inline]
    pub unsafe fn new_bytecode() -> Self {
        Self { base: OptionalMoveBaseTrue::<regexp_bytecodes::Bytecode, __optional_copy_base<regexp_bytecodes::Bytecode>>::new_bytecode() }
    }
}

impl OptionalCopyAssignBaseTrue<AddressType> {
    #[inline]
    pub unsafe fn new_address_type() -> Self {
        Self { base: OptionalMoveBaseTrue::<AddressType, __optional_copy_base<AddressType>>::new_address_type() }
    }
}

impl OptionalCopyAssignBaseTrue<ModuleWireBytes> {
    #[inline]
    pub unsafe fn with_in_place_t_and__u8(p1: in_place_t, p2: span<u8, *const u8>) -> Self {
        Self {
            base:
                OptionalMoveBaseTrue::<ModuleWireBytes, __optional_copy_base<ModuleWireBytes>>::with_in_place_t_and__u8(
                    p1, p2,
                ),
        }
    }
}

impl OptionalCopyAssignBaseTrue<ValueKind> {
    #[inline]
    pub unsafe fn new_value_kind() -> Self {
        Self { base: OptionalMoveBaseTrue::<ValueKind, __optional_copy_base<ValueKind>>::new_value_kind() }
    }
}

impl OptionalCopyAssignBaseTrue<ValueType> {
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
    pub unsafe fn with_in_place_t_heap_base(p1: in_place_t, p2: *mut HeapBase, p3: *mut AllocationSampler) -> Self {
        Self { base: __optional_move_base::<CheckedAllocationSampler, __optional_destruct_base<CheckedAllocationSampler>>::with_in_place_t_heap_base(p1, p2, p3), _of: std::marker::PhantomData }
    }
}

impl OptionalCopyAssignBaseUnicodeString {
    #[inline]
    pub unsafe fn construct_with_in_place_t_unicode_string(this: *mut Self, p1: in_place_t, p2: *mut UnicodeString) {
        __optional_move_base::<UnicodeString, __optional_destruct_base<UnicodeString>>::construct_with_in_place_t_unicode_string(this as *mut __optional_move_base<UnicodeString, __optional_destruct_base<UnicodeString>>, p1, p2);
    }

    #[inline]
    pub unsafe fn destroy_unicode_string(this: *mut Self) {
        __optional_move_base::<UnicodeString, __optional_destruct_base<UnicodeString>>::destroy_unicode_string(
            this as *mut __optional_move_base<UnicodeString, __optional_destruct_base<UnicodeString>>,
        );
    }
}

impl __optional_copy_assign_base<pair<JitPageReference, JitPageReference>, OptionalMoveBaseJitPageReference> {
    #[inline]
    pub unsafe fn with_in_place_t_jit_page_reference(
        p1: in_place_t,
        p2: *mut pair<JitPageReference, JitPageReference>,
    ) -> Self {
        Self {
            base: OptionalMoveBaseJitPageReference::with_in_place_t_jit_page_reference(p1, p2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn destroy_jit_page_reference(this: *mut Self) {
        OptionalMoveBaseJitPageReference::destroy_jit_page_reference(this as *mut OptionalMoveBaseJitPageReference);
    }
}

impl __optional_copy_assign_base<weak_ptr<NativeModule>, OptionalMoveBaseNativeModule> {
    #[inline]
    pub unsafe fn with_in_place_t_native_module(p1: in_place_t, p2: shared_ptr<NativeModule>) -> Self {
        Self {
            base: OptionalMoveBaseNativeModule::with_in_place_t_native_module(p1, p2),
            _of: std::marker::PhantomData,
        }
    }
}

impl OptionalCopyAssignBaseMutexGuard {
    #[inline]
    pub unsafe fn with_in_place_t_mutex_guard(p1: in_place_t, p2: *mut MutexGuard) -> Self {
        Self {
            base: __optional_move_base::<MutexGuard, __optional_destruct_base<MutexGuard>>::with_in_place_t_mutex_guard(
                p1, p2,
            ),
            _of: std::marker::PhantomData,
        }
    }
}

impl OptionalCopyAssignBaseRwxMemoryWriteScope {
    #[inline]
    pub unsafe fn with_in_place_t_rwx_memory_write_scope(p1: in_place_t, p2: *const [i8; 22]) -> Self {
        Self { base: __optional_move_base::<RwxMemoryWriteScope, __optional_destruct_base<RwxMemoryWriteScope>>::with_in_place_t_rwx_memory_write_scope(p1, p2), _of: std::marker::PhantomData }
    }
}

impl OptionalCopyAssignBaseFlatContent {
    #[inline]
    pub unsafe fn with_in_place_t_flat_content(p1: in_place_t, p2: *mut FlatContent) -> Self {
        Self {
            base:
                __optional_move_base::<FlatContent, __optional_destruct_base<FlatContent>>::with_in_place_t_flat_content(
                    p1, p2,
                ),
            _of: std::marker::PhantomData,
        }
    }
}

impl OptionalCopyAssignBasePipelineState {
    #[inline]
    pub unsafe fn construct_with_in_place_t_isolate(
        this: *mut Self,
        p1: in_place_t,
        p2: *mut Isolate,
        p3: Handle<SharedFunctionInfo>,
        p4: *mut OptimizedCompilationInfo,
        p5: *mut ZoneStats,
    ) {
        __optional_move_base::<PipelineState, __optional_destruct_base<PipelineState>>::construct_with_in_place_t_isolate(this as *mut __optional_move_base<PipelineState, __optional_destruct_base<PipelineState>>, p1, p2, p3, p4, p5);
    }
}

impl OptionalCopyAssignBaseVariable {
    #[inline]
    pub unsafe fn construct_move_variable(this: *mut Self, other: *mut Self) {
        OptionalMoveBaseVariable::construct_move_variable(
            this as *mut OptionalMoveBaseVariable,
            other as *mut OptionalMoveBaseVariable,
        );
    }
}

impl OptionalMoveAssignBaseTrue<bool> {
    #[inline]
    pub unsafe fn with_in_place_t_and__bool_ptr(p1: in_place_t, p2: *const bool) -> Self {
        Self { base: OptionalCopyAssignBaseTrue::<bool>::with_in_place_t_and__bool_ptr(p1, p2) }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and__i32(p1: in_place_t, p2: i32) -> Self {
        Self { base: OptionalCopyAssignBaseTrue::<bool>::with_in_place_t_and__i32(p1, p2) }
    }

    #[inline]
    pub unsafe fn new_bool() -> Self { Self { base: OptionalCopyAssignBaseTrue::<bool>::new_bool() } }
}

impl OptionalMoveAssignBaseTrue<*const CompilationDependency> {
    #[inline]
    pub unsafe fn with_in_place_t_and_field_constness_dependency(
        p1: in_place_t,
        p2: *mut FieldConstnessDependency,
    ) -> Self {
        Self { base: OptionalCopyAssignBaseTrue::<*const CompilationDependency>::with_in_place_t_and_field_constness_dependency(p1, p2) }
    }
}

impl OptionalMoveAssignBaseTrue<*const Operator> {
    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_compressed_pointerk_compressed_no_write_barrier_operator(
        p1: in_place_t,
        p2: *const StorePairkCompressedPointerkCompressedNoWriteBarrierOperator,
    ) -> Self {
        Self { base: OptionalCopyAssignBaseTrue::<*const Operator>::with_in_place_t_and_store_pairk_compressed_pointerk_compressed_no_write_barrier_operator(p1, p2) }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_compressedk_compressed_no_write_barrier_operator(
        p1: in_place_t,
        p2: *const StorePairkCompressedkCompressedNoWriteBarrierOperator,
    ) -> Self {
        Self { base: OptionalCopyAssignBaseTrue::<*const Operator>::with_in_place_t_and_store_pairk_compressedk_compressed_no_write_barrier_operator(p1, p2) }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_compressed_pointerk_tagged_no_write_barrier_operator(
        p1: in_place_t,
        p2: *const StorePairkCompressedPointerkTaggedNoWriteBarrierOperator,
    ) -> Self {
        Self { base: OptionalCopyAssignBaseTrue::<*const Operator>::with_in_place_t_and_store_pairk_compressed_pointerk_tagged_no_write_barrier_operator(p1, p2) }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_word32k_tagged_pointer_no_write_barrier_operator(
        p1: in_place_t,
        p2: *const StorePairkWord32kTaggedPointerNoWriteBarrierOperator,
    ) -> Self {
        Self { base: OptionalCopyAssignBaseTrue::<*const Operator>::with_in_place_t_and_store_pairk_word32k_tagged_pointer_no_write_barrier_operator(p1, p2) }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_taggedk_tagged_no_write_barrier_operator(
        p1: in_place_t,
        p2: *const StorePairkTaggedkTaggedNoWriteBarrierOperator,
    ) -> Self {
        Self { base: OptionalCopyAssignBaseTrue::<*const Operator>::with_in_place_t_and_store_pairk_taggedk_tagged_no_write_barrier_operator(p1, p2) }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_compressed_pointerk_compressed_pointer_no_write_barrier_operator(
        p1: in_place_t,
        p2: *const StorePairkCompressedPointerkCompressedPointerNoWriteBarrierOperator,
    ) -> Self {
        Self { base: OptionalCopyAssignBaseTrue::<*const Operator>::with_in_place_t_and_store_pairk_compressed_pointerk_compressed_pointer_no_write_barrier_operator(p1, p2) }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_tagged_pointerk_compressed_no_write_barrier_operator(
        p1: in_place_t,
        p2: *const StorePairkTaggedPointerkCompressedNoWriteBarrierOperator,
    ) -> Self {
        Self { base: OptionalCopyAssignBaseTrue::<*const Operator>::with_in_place_t_and_store_pairk_tagged_pointerk_compressed_no_write_barrier_operator(p1, p2) }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_compressed_pointerk_tagged_signed_no_write_barrier_operator(
        p1: in_place_t,
        p2: *const StorePairkCompressedPointerkTaggedSignedNoWriteBarrierOperator,
    ) -> Self {
        Self { base: OptionalCopyAssignBaseTrue::<*const Operator>::with_in_place_t_and_store_pairk_compressed_pointerk_tagged_signed_no_write_barrier_operator(p1, p2) }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_compressedk_tagged_no_write_barrier_operator(
        p1: in_place_t,
        p2: *const StorePairkCompressedkTaggedNoWriteBarrierOperator,
    ) -> Self {
        Self { base: OptionalCopyAssignBaseTrue::<*const Operator>::with_in_place_t_and_store_pairk_compressedk_tagged_no_write_barrier_operator(p1, p2) }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_compressed_pointerk_word32_no_write_barrier_operator(
        p1: in_place_t,
        p2: *const StorePairkCompressedPointerkWord32NoWriteBarrierOperator,
    ) -> Self {
        Self { base: OptionalCopyAssignBaseTrue::<*const Operator>::with_in_place_t_and_store_pairk_compressed_pointerk_word32_no_write_barrier_operator(p1, p2) }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_compressedk_compressed_pointer_no_write_barrier_operator(
        p1: in_place_t,
        p2: *const StorePairkCompressedkCompressedPointerNoWriteBarrierOperator,
    ) -> Self {
        Self { base: OptionalCopyAssignBaseTrue::<*const Operator>::with_in_place_t_and_store_pairk_compressedk_compressed_pointer_no_write_barrier_operator(p1, p2) }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_tagged_signedk_tagged_pointer_no_write_barrier_operator(
        p1: in_place_t,
        p2: *const StorePairkTaggedSignedkTaggedPointerNoWriteBarrierOperator,
    ) -> Self {
        Self { base: OptionalCopyAssignBaseTrue::<*const Operator>::with_in_place_t_and_store_pairk_tagged_signedk_tagged_pointer_no_write_barrier_operator(p1, p2) }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_taggedk_compressed_pointer_no_write_barrier_operator(
        p1: in_place_t,
        p2: *const StorePairkTaggedkCompressedPointerNoWriteBarrierOperator,
    ) -> Self {
        Self { base: OptionalCopyAssignBaseTrue::<*const Operator>::with_in_place_t_and_store_pairk_taggedk_compressed_pointer_no_write_barrier_operator(p1, p2) }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_tagged_signedk_tagged_signed_no_write_barrier_operator(
        p1: in_place_t,
        p2: *const StorePairkTaggedSignedkTaggedSignedNoWriteBarrierOperator,
    ) -> Self {
        Self { base: OptionalCopyAssignBaseTrue::<*const Operator>::with_in_place_t_and_store_pairk_tagged_signedk_tagged_signed_no_write_barrier_operator(p1, p2) }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_word32k_compressed_pointer_no_write_barrier_operator(
        p1: in_place_t,
        p2: *const StorePairkWord32kCompressedPointerNoWriteBarrierOperator,
    ) -> Self {
        Self { base: OptionalCopyAssignBaseTrue::<*const Operator>::with_in_place_t_and_store_pairk_word32k_compressed_pointer_no_write_barrier_operator(p1, p2) }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_tagged_signedk_word32_no_write_barrier_operator(
        p1: in_place_t,
        p2: *const StorePairkTaggedSignedkWord32NoWriteBarrierOperator,
    ) -> Self {
        Self { base: OptionalCopyAssignBaseTrue::<*const Operator>::with_in_place_t_and_store_pairk_tagged_signedk_word32_no_write_barrier_operator(p1, p2) }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_taggedk_tagged_signed_no_write_barrier_operator(
        p1: in_place_t,
        p2: *const StorePairkTaggedkTaggedSignedNoWriteBarrierOperator,
    ) -> Self {
        Self { base: OptionalCopyAssignBaseTrue::<*const Operator>::with_in_place_t_and_store_pairk_taggedk_tagged_signed_no_write_barrier_operator(p1, p2) }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_word32k_tagged_signed_no_write_barrier_operator(
        p1: in_place_t,
        p2: *const StorePairkWord32kTaggedSignedNoWriteBarrierOperator,
    ) -> Self {
        Self { base: OptionalCopyAssignBaseTrue::<*const Operator>::with_in_place_t_and_store_pairk_word32k_tagged_signed_no_write_barrier_operator(p1, p2) }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_taggedk_word32_no_write_barrier_operator(
        p1: in_place_t,
        p2: *const StorePairkTaggedkWord32NoWriteBarrierOperator,
    ) -> Self {
        Self { base: OptionalCopyAssignBaseTrue::<*const Operator>::with_in_place_t_and_store_pairk_taggedk_word32_no_write_barrier_operator(p1, p2) }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_tagged_pointerk_compressed_pointer_no_write_barrier_operator(
        p1: in_place_t,
        p2: *const StorePairkTaggedPointerkCompressedPointerNoWriteBarrierOperator,
    ) -> Self {
        Self { base: OptionalCopyAssignBaseTrue::<*const Operator>::with_in_place_t_and_store_pairk_tagged_pointerk_compressed_pointer_no_write_barrier_operator(p1, p2) }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_word64k_word64_no_write_barrier_operator(
        p1: in_place_t,
        p2: *const StorePairkWord64kWord64NoWriteBarrierOperator,
    ) -> Self {
        Self { base: OptionalCopyAssignBaseTrue::<*const Operator>::with_in_place_t_and_store_pairk_word64k_word64_no_write_barrier_operator(p1, p2) }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_word32k_tagged_no_write_barrier_operator(
        p1: in_place_t,
        p2: *const StorePairkWord32kTaggedNoWriteBarrierOperator,
    ) -> Self {
        Self { base: OptionalCopyAssignBaseTrue::<*const Operator>::with_in_place_t_and_store_pairk_word32k_tagged_no_write_barrier_operator(p1, p2) }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_compressedk_tagged_pointer_no_write_barrier_operator(
        p1: in_place_t,
        p2: *const StorePairkCompressedkTaggedPointerNoWriteBarrierOperator,
    ) -> Self {
        Self { base: OptionalCopyAssignBaseTrue::<*const Operator>::with_in_place_t_and_store_pairk_compressedk_tagged_pointer_no_write_barrier_operator(p1, p2) }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_tagged_signedk_compressed_pointer_no_write_barrier_operator(
        p1: in_place_t,
        p2: *const StorePairkTaggedSignedkCompressedPointerNoWriteBarrierOperator,
    ) -> Self {
        Self { base: OptionalCopyAssignBaseTrue::<*const Operator>::with_in_place_t_and_store_pairk_tagged_signedk_compressed_pointer_no_write_barrier_operator(p1, p2) }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_word32k_word32_no_write_barrier_operator(
        p1: in_place_t,
        p2: *const StorePairkWord32kWord32NoWriteBarrierOperator,
    ) -> Self {
        Self { base: OptionalCopyAssignBaseTrue::<*const Operator>::with_in_place_t_and_store_pairk_word32k_word32_no_write_barrier_operator(p1, p2) }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_compressedk_tagged_signed_no_write_barrier_operator(
        p1: in_place_t,
        p2: *const StorePairkCompressedkTaggedSignedNoWriteBarrierOperator,
    ) -> Self {
        Self { base: OptionalCopyAssignBaseTrue::<*const Operator>::with_in_place_t_and_store_pairk_compressedk_tagged_signed_no_write_barrier_operator(p1, p2) }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_tagged_pointerk_word32_no_write_barrier_operator(
        p1: in_place_t,
        p2: *const StorePairkTaggedPointerkWord32NoWriteBarrierOperator,
    ) -> Self {
        Self { base: OptionalCopyAssignBaseTrue::<*const Operator>::with_in_place_t_and_store_pairk_tagged_pointerk_word32_no_write_barrier_operator(p1, p2) }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_tagged_pointerk_tagged_no_write_barrier_operator(
        p1: in_place_t,
        p2: *const StorePairkTaggedPointerkTaggedNoWriteBarrierOperator,
    ) -> Self {
        Self { base: OptionalCopyAssignBaseTrue::<*const Operator>::with_in_place_t_and_store_pairk_tagged_pointerk_tagged_no_write_barrier_operator(p1, p2) }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_compressedk_word32_no_write_barrier_operator(
        p1: in_place_t,
        p2: *const StorePairkCompressedkWord32NoWriteBarrierOperator,
    ) -> Self {
        Self { base: OptionalCopyAssignBaseTrue::<*const Operator>::with_in_place_t_and_store_pairk_compressedk_word32_no_write_barrier_operator(p1, p2) }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_tagged_pointerk_tagged_signed_no_write_barrier_operator(
        p1: in_place_t,
        p2: *const StorePairkTaggedPointerkTaggedSignedNoWriteBarrierOperator,
    ) -> Self {
        Self { base: OptionalCopyAssignBaseTrue::<*const Operator>::with_in_place_t_and_store_pairk_tagged_pointerk_tagged_signed_no_write_barrier_operator(p1, p2) }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_compressed_pointerk_tagged_pointer_no_write_barrier_operator(
        p1: in_place_t,
        p2: *const StorePairkCompressedPointerkTaggedPointerNoWriteBarrierOperator,
    ) -> Self {
        Self { base: OptionalCopyAssignBaseTrue::<*const Operator>::with_in_place_t_and_store_pairk_compressed_pointerk_tagged_pointer_no_write_barrier_operator(p1, p2) }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_tagged_signedk_compressed_no_write_barrier_operator(
        p1: in_place_t,
        p2: *const StorePairkTaggedSignedkCompressedNoWriteBarrierOperator,
    ) -> Self {
        Self { base: OptionalCopyAssignBaseTrue::<*const Operator>::with_in_place_t_and_store_pairk_tagged_signedk_compressed_no_write_barrier_operator(p1, p2) }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_word32k_compressed_no_write_barrier_operator(
        p1: in_place_t,
        p2: *const StorePairkWord32kCompressedNoWriteBarrierOperator,
    ) -> Self {
        Self { base: OptionalCopyAssignBaseTrue::<*const Operator>::with_in_place_t_and_store_pairk_word32k_compressed_no_write_barrier_operator(p1, p2) }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_tagged_signedk_tagged_no_write_barrier_operator(
        p1: in_place_t,
        p2: *const StorePairkTaggedSignedkTaggedNoWriteBarrierOperator,
    ) -> Self {
        Self { base: OptionalCopyAssignBaseTrue::<*const Operator>::with_in_place_t_and_store_pairk_tagged_signedk_tagged_no_write_barrier_operator(p1, p2) }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_taggedk_tagged_pointer_no_write_barrier_operator(
        p1: in_place_t,
        p2: *const StorePairkTaggedkTaggedPointerNoWriteBarrierOperator,
    ) -> Self {
        Self { base: OptionalCopyAssignBaseTrue::<*const Operator>::with_in_place_t_and_store_pairk_taggedk_tagged_pointer_no_write_barrier_operator(p1, p2) }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_tagged_pointerk_tagged_pointer_no_write_barrier_operator(
        p1: in_place_t,
        p2: *const StorePairkTaggedPointerkTaggedPointerNoWriteBarrierOperator,
    ) -> Self {
        Self { base: OptionalCopyAssignBaseTrue::<*const Operator>::with_in_place_t_and_store_pairk_tagged_pointerk_tagged_pointer_no_write_barrier_operator(p1, p2) }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_store_pairk_taggedk_compressed_no_write_barrier_operator(
        p1: in_place_t,
        p2: *const StorePairkTaggedkCompressedNoWriteBarrierOperator,
    ) -> Self {
        Self { base: OptionalCopyAssignBaseTrue::<*const Operator>::with_in_place_t_and_store_pairk_taggedk_compressed_no_write_barrier_operator(p1, p2) }
    }
}

impl OptionalMoveAssignBaseTrue<EmbedderStackState> {
    #[inline]
    pub unsafe fn new_embedder_stack_state() -> Self {
        Self { base: OptionalCopyAssignBaseTrue::<EmbedderStackState>::new_embedder_stack_state() }
    }
}

impl OptionalMoveAssignBaseTrue<CollectionType> {
    #[inline]
    pub unsafe fn new_collection_type() -> Self {
        Self { base: OptionalCopyAssignBaseTrue::<CollectionType>::new_collection_type() }
    }
}

impl OptionalMoveAssignBaseTrue<f64> {
    #[inline]
    pub unsafe fn with_in_place_t_and__i32(p1: in_place_t, p2: i32) -> Self {
        Self { base: OptionalCopyAssignBaseTrue::<f64>::with_in_place_t_and__i32(p1, p2) }
    }

    #[inline]
    pub unsafe fn new_f64() -> Self { Self { base: OptionalCopyAssignBaseTrue::<f64>::new_f64() } }
}

impl OptionalMoveAssignBaseTrue<f32> {
    #[inline]
    pub unsafe fn new_f32() -> Self { Self { base: OptionalCopyAssignBaseTrue::<f32>::new_f32() } }
}

impl OptionalMoveAssignBaseTrue<i32> {
    #[inline]
    pub unsafe fn with_in_place_t_and__u32(p1: in_place_t, p2: u32) -> Self {
        Self { base: OptionalCopyAssignBaseTrue::<i32>::with_in_place_t_and__u32(p1, p2) }
    }
}

impl OptionalMoveAssignBaseTrue<isize> {
    #[inline]
    pub unsafe fn new_isize() -> Self { Self { base: OptionalCopyAssignBaseTrue::<isize>::new_isize() } }
}

impl OptionalMoveAssignBaseTrue<optional<usize>> {
    #[inline]
    pub unsafe fn with_in_place_t_and__in_place_t(p1: in_place_t, p2: usize) -> Self {
        Self { base: OptionalCopyAssignBaseTrue::<optional<usize>>::with_in_place_t_and__in_place_t(p1, p2) }
    }
}

impl OptionalMoveAssignBaseTrue<u32> {
    #[inline]
    pub unsafe fn with_in_place_t_and__i32(p1: in_place_t, p2: i32) -> Self {
        Self { base: OptionalCopyAssignBaseTrue::<u32>::with_in_place_t_and__i32(p1, p2) }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and__usize(p1: in_place_t, p2: usize) -> Self {
        Self { base: OptionalCopyAssignBaseTrue::<u32>::with_in_place_t_and__usize(p1, p2) }
    }
}

impl OptionalMoveAssignBaseTrue<usize> {
    #[inline]
    pub unsafe fn with_in_place_t_and__f64(p1: in_place_t, p2: f64) -> Self {
        Self { base: OptionalCopyAssignBaseTrue::<usize>::with_in_place_t_and__f64(p1, p2) }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and__isize(p1: in_place_t, p2: isize) -> Self {
        Self { base: OptionalCopyAssignBaseTrue::<usize>::with_in_place_t_and__isize(p1, p2) }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and__u32(p1: in_place_t, p2: u32) -> Self {
        Self { base: OptionalCopyAssignBaseTrue::<usize>::with_in_place_t_and__u32(p1, p2) }
    }
}

impl OptionalMoveAssignBaseTrue<IsolatePriority> {
    #[inline]
    pub unsafe fn new_isolate_priority() -> Self {
        Self { base: OptionalCopyAssignBaseTrue::<IsolatePriority>::new_isolate_priority() }
    }
}

impl OptionalMoveAssignBaseTrue<CompatibilityCheckResult> {
    #[inline]
    pub unsafe fn new_compatibility_check_result() -> Self {
        Self { base: OptionalCopyAssignBaseTrue::<CompatibilityCheckResult>::new_compatibility_check_result() }
    }
}

impl OptionalMoveAssignBaseTrue<AllocationSpace> {
    #[inline]
    pub unsafe fn new_allocation_space() -> Self {
        Self { base: OptionalCopyAssignBaseTrue::<AllocationSpace>::new_allocation_space() }
    }
}

impl OptionalMoveAssignBaseTrue<AllocationType> {
    #[inline]
    pub unsafe fn new_allocation_type() -> Self {
        Self { base: OptionalCopyAssignBaseTrue::<AllocationType>::new_allocation_type() }
    }
}

impl OptionalMoveAssignBaseTrue<BailoutReason> {
    #[inline]
    pub unsafe fn new_bailout_reason() -> Self {
        Self { base: OptionalCopyAssignBaseTrue::<BailoutReason>::new_bailout_reason() }
    }
}

impl OptionalMoveAssignBaseTrue<CodeKind> {
    #[inline]
    pub unsafe fn new_code_kind() -> Self { Self { base: OptionalCopyAssignBaseTrue::<CodeKind>::new_code_kind() } }
}

impl OptionalMoveAssignBaseTrue<CpuFeature> {
    #[inline]
    pub unsafe fn new_cpu_feature() -> Self {
        Self { base: OptionalCopyAssignBaseTrue::<CpuFeature>::new_cpu_feature() }
    }
}

impl OptionalMoveAssignBaseTrue<ElementsKind> {
    #[inline]
    pub unsafe fn new_elements_kind() -> Self {
        Self { base: OptionalCopyAssignBaseTrue::<ElementsKind>::new_elements_kind() }
    }
}

impl OptionalMoveAssignBaseTrue<EmbedderStackStateOrigin> {
    #[inline]
    pub unsafe fn new_embedder_stack_state_origin() -> Self {
        Self { base: OptionalCopyAssignBaseTrue::<EmbedderStackStateOrigin>::new_embedder_stack_state_origin() }
    }
}

impl OptionalMoveAssignBaseTrue<GarbageCollector> {
    #[inline]
    pub unsafe fn new_garbage_collector() -> Self {
        Self { base: OptionalCopyAssignBaseTrue::<GarbageCollector>::new_garbage_collector() }
    }
}

impl OptionalMoveAssignBaseTrue<HeapEntryType> {
    #[inline]
    pub unsafe fn new_heap_entry_type() -> Self {
        Self { base: OptionalCopyAssignBaseTrue::<HeapEntryType>::new_heap_entry_type() }
    }
}

impl OptionalMoveAssignBaseTrue<WorklistTarget> {
    #[inline]
    pub unsafe fn new_worklist_target() -> Self {
        Self { base: OptionalCopyAssignBaseTrue::<WorklistTarget>::new_worklist_target() }
    }
}

impl OptionalMoveAssignBaseTrue<MessageTemplate> {
    #[inline]
    pub unsafe fn new_message_template() -> Self {
        Self { base: OptionalCopyAssignBaseTrue::<MessageTemplate>::new_message_template() }
    }
}

impl OptionalMoveAssignBaseTrue<DisallowGarbageCollection> {
    #[inline]
    pub unsafe fn with_in_place_t(p1: in_place_t) -> Self {
        Self { base: OptionalCopyAssignBaseTrue::<DisallowGarbageCollection>::with_in_place_t(p1) }
    }
}

impl OptionalMoveAssignBaseTrue<RootIndex> {
    #[inline]
    pub unsafe fn new_root_index() -> Self { Self { base: OptionalCopyAssignBaseTrue::<RootIndex>::new_root_index() } }
}

impl OptionalMoveAssignBaseTrue<FunctionId> {
    #[inline]
    pub unsafe fn new_function_id() -> Self {
        Self { base: OptionalCopyAssignBaseTrue::<FunctionId>::new_function_id() }
    }
}

impl OptionalMoveAssignBaseTrue<*mut VariableProxy> {
    #[inline]
    pub unsafe fn with_in_place_t_and__mutrtcvoid(p1: in_place_t, p2: *mut *mut rt::c_void) -> Self {
        Self { base: OptionalCopyAssignBaseTrue::<*mut VariableProxy>::with_in_place_t_and__mutrtcvoid(p1, p2) }
    }
}

impl OptionalMoveAssignBaseTrue<FlagsCondition> {
    #[inline]
    pub unsafe fn new_flags_condition() -> Self {
        Self { base: OptionalCopyAssignBaseTrue::<FlagsCondition>::new_flags_condition() }
    }
}

impl OptionalMoveAssignBaseTrue<types::Type> {
    #[inline]
    pub unsafe fn with_in_place_t_and_float64_type(p1: in_place_t, p2: *mut Float64Type) -> Self {
        Self { base: OptionalCopyAssignBaseTrue::<types::Type>::with_in_place_t_and_float64_type(p1, p2) }
    }
}

impl OptionalMoveAssignBaseTrue<Bytecode> {
    #[inline]
    pub unsafe fn new_bytecode() -> Self { Self { base: OptionalCopyAssignBaseTrue::<Bytecode>::new_bytecode() } }
}

impl OptionalMoveAssignBaseTrue<MaglevPhase> {
    #[inline]
    pub unsafe fn new_maglev_phase() -> Self {
        Self { base: OptionalCopyAssignBaseTrue::<MaglevPhase>::new_maglev_phase() }
    }
}

impl OptionalMoveAssignBaseTrue<ProcessResult> {
    #[inline]
    pub unsafe fn new_process_result() -> Self {
        Self { base: OptionalCopyAssignBaseTrue::<ProcessResult>::new_process_result() }
    }
}

impl OptionalMoveAssignBaseTrue<*mut ValueNode> {
    #[inline]
    pub unsafe fn with_in_place_t_and_float64_constant(p1: in_place_t, p2: *mut Float64Constant) -> Self {
        Self { base: OptionalCopyAssignBaseTrue::<*mut ValueNode>::with_in_place_t_and_float64_constant(p1, p2) }
    }
}

impl OptionalMoveAssignBaseTrue<regexp_bytecodes::Bytecode> {
    #[inline]
    pub unsafe fn new_bytecode() -> Self {
        Self { base: OptionalCopyAssignBaseTrue::<regexp_bytecodes::Bytecode>::new_bytecode() }
    }
}

impl OptionalMoveAssignBaseTrue<AddressType> {
    #[inline]
    pub unsafe fn new_address_type() -> Self {
        Self { base: OptionalCopyAssignBaseTrue::<AddressType>::new_address_type() }
    }
}

impl OptionalMoveAssignBaseTrue<ModuleWireBytes> {
    #[inline]
    pub unsafe fn with_in_place_t_and__u8(p1: in_place_t, p2: span<u8, *const u8>) -> Self {
        Self { base: OptionalCopyAssignBaseTrue::<ModuleWireBytes>::with_in_place_t_and__u8(p1, p2) }
    }
}

impl OptionalMoveAssignBaseTrue<ValueKind> {
    #[inline]
    pub unsafe fn new_value_kind() -> Self { Self { base: OptionalCopyAssignBaseTrue::<ValueKind>::new_value_kind() } }
}

impl OptionalMoveAssignBaseTrue<ValueType> {
    #[inline]
    pub unsafe fn with_in_place_t_and_independent_heap_type(p1: in_place_t, p2: IndependentHeapType) -> Self {
        Self { base: OptionalCopyAssignBaseTrue::<ValueType>::with_in_place_t_and_independent_heap_type(p1, p2) }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and_independent_value_type(p1: in_place_t, p2: IndependentValueType) -> Self {
        Self { base: OptionalCopyAssignBaseTrue::<ValueType>::with_in_place_t_and_independent_value_type(p1, p2) }
    }
}

impl OptionalMoveAssignBaseCheckedAllocationSampler {
    #[inline]
    pub unsafe fn with_in_place_t_heap_base(p1: in_place_t, p2: *mut HeapBase, p3: *mut AllocationSampler) -> Self {
        Self {
            base: OptionalCopyAssignBaseCheckedAllocationSampler::with_in_place_t_heap_base(p1, p2, p3),
            _of: std::marker::PhantomData,
        }
    }
}

impl OptionalMoveAssignBaseUnicodeString {
    #[inline]
    pub unsafe fn construct_with_in_place_t_unicode_string(this: *mut Self, p1: in_place_t, p2: *mut UnicodeString) {
        OptionalCopyAssignBaseUnicodeString::construct_with_in_place_t_unicode_string(
            this as *mut OptionalCopyAssignBaseUnicodeString,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn destroy_unicode_string(this: *mut Self) {
        OptionalCopyAssignBaseUnicodeString::destroy_unicode_string(this as *mut OptionalCopyAssignBaseUnicodeString);
    }
}

impl __optional_move_assign_base<pair<JitPageReference, JitPageReference>, OptionalMoveBaseJitPageReference> {
    #[inline]
    pub unsafe fn with_in_place_t_jit_page_reference(
        p1: in_place_t,
        p2: *mut pair<JitPageReference, JitPageReference>,
    ) -> Self {
        Self {
            base: __optional_copy_assign_base::<
                pair<JitPageReference, JitPageReference>,
                OptionalMoveBaseJitPageReference,
            >::with_in_place_t_jit_page_reference(p1, p2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn destroy_jit_page_reference(this: *mut Self) {
        __optional_copy_assign_base::<pair<JitPageReference, JitPageReference>, OptionalMoveBaseJitPageReference>::destroy_jit_page_reference(this as *mut __optional_copy_assign_base<pair<JitPageReference, JitPageReference>, OptionalMoveBaseJitPageReference>);
    }
}

impl __optional_move_assign_base<weak_ptr<NativeModule>, OptionalMoveBaseNativeModule> {
    #[inline]
    pub unsafe fn with_in_place_t_native_module(p1: in_place_t, p2: shared_ptr<NativeModule>) -> Self {
        Self { base: __optional_copy_assign_base::<weak_ptr<NativeModule>, OptionalMoveBaseNativeModule>::with_in_place_t_native_module(p1, p2), _of: std::marker::PhantomData }
    }
}

impl OptionalMoveAssignBaseMutexGuard {
    #[inline]
    pub unsafe fn with_in_place_t_mutex_guard(p1: in_place_t, p2: *mut MutexGuard) -> Self {
        Self {
            base: OptionalCopyAssignBaseMutexGuard::with_in_place_t_mutex_guard(p1, p2),
            _of: std::marker::PhantomData,
        }
    }
}

impl OptionalMoveAssignBaseRwxMemoryWriteScope {
    #[inline]
    pub unsafe fn with_in_place_t_rwx_memory_write_scope(p1: in_place_t, p2: *const [i8; 22]) -> Self {
        Self {
            base: OptionalCopyAssignBaseRwxMemoryWriteScope::with_in_place_t_rwx_memory_write_scope(p1, p2),
            _of: std::marker::PhantomData,
        }
    }
}

impl OptionalMoveAssignBaseFlatContent {
    #[inline]
    pub unsafe fn with_in_place_t_flat_content(p1: in_place_t, p2: *mut FlatContent) -> Self {
        Self {
            base: OptionalCopyAssignBaseFlatContent::with_in_place_t_flat_content(p1, p2),
            _of: std::marker::PhantomData,
        }
    }
}

impl OptionalMoveAssignBasePipelineState {
    #[inline]
    pub unsafe fn construct_with_in_place_t_isolate(
        this: *mut Self,
        p1: in_place_t,
        p2: *mut Isolate,
        p3: Handle<SharedFunctionInfo>,
        p4: *mut OptimizedCompilationInfo,
        p5: *mut ZoneStats,
    ) {
        OptionalCopyAssignBasePipelineState::construct_with_in_place_t_isolate(
            this as *mut OptionalCopyAssignBasePipelineState,
            p1,
            p2,
            p3,
            p4,
            p5,
        );
    }
}

impl OptionalMoveAssignBaseVariable {
    #[inline]
    pub unsafe fn construct_move_variable(this: *mut Self, other: *mut Self) {
        OptionalCopyAssignBaseVariable::construct_move_variable(
            this as *mut OptionalCopyAssignBaseVariable,
            other as *mut OptionalCopyAssignBaseVariable,
        );
    }
}

impl OptionalMoveAssignBaseMemoryChunkAllocationResult {
    #[inline]
    pub unsafe fn assign_move_memory_chunk_allocation_result(this: *mut Self, __opt: *mut Self) -> *mut Self {
        __optional_storage_base::<MemoryChunkAllocationResult, __optional_destruct_base<MemoryChunkAllocationResult>>::__assign_from(this as *mut __optional_storage_base<MemoryChunkAllocationResult, __optional_destruct_base<MemoryChunkAllocationResult>>, __opt);
        this
    }
}

impl __optional_move_assign_base<PendingSplice<MaglevGraphOptimizer>, OptionalMoveBasePendingSplice_2> {
    #[inline]
    pub unsafe fn assign_move_pending_splice(this: *mut Self, __opt: *mut Self) -> *mut Self {
        OptionalStorageBasePendingSplice_2::__assign_from_pending_splice(&raw mut (*this).base.base.base.base, __opt);
        this
    }
}

impl OptionalUnicodeString {
    #[inline]
    pub unsafe fn destroy_unicode_string(this: *mut Self) {
        OptionalMoveAssignBaseUnicodeString::destroy_unicode_string(this as *mut OptionalMoveAssignBaseUnicodeString);
    }

    #[inline]
    pub unsafe fn construct_from_v_unicode_string(this: *mut Self, __v: *mut UnicodeString) {
        OptionalMoveAssignBaseUnicodeString::construct_with_in_place_t_unicode_string(
            this as *mut OptionalMoveAssignBaseUnicodeString,
            IN_PLACE,
            __v,
        );
    }

    #[inline]
    pub unsafe fn value_move_unicode_string(this: *mut Self) -> *mut UnicodeString {
        if !__optional_storage_base::<UnicodeString, __optional_destruct_base<UnicodeString>>::has_value(
            this as *const __optional_storage_base<UnicodeString, __optional_destruct_base<UnicodeString>>,
        ) {
            __throw_bad_optional_access_2();
        }
        __optional_storage_base::<UnicodeString, __optional_destruct_base<UnicodeString>>::__get_mut(
            this as *mut __optional_storage_base<UnicodeString, __optional_destruct_base<UnicodeString>>,
        )
    }
}

impl optional_2<pair<JitPageReference, JitPageReference>, OptionalMoveBaseJitPageReference> {
    #[inline]
    pub unsafe fn destroy_jit_page_reference(this: *mut Self) {
        __optional_move_assign_base::<pair<JitPageReference, JitPageReference>, OptionalMoveBaseJitPageReference>::destroy_jit_page_reference(this as *mut __optional_move_assign_base<pair<JitPageReference, JitPageReference>, OptionalMoveBaseJitPageReference>);
    }

    #[inline]
    pub unsafe fn from_v_jit_page_reference(__v: *mut pair<JitPageReference, JitPageReference>) -> Self {
        Self {
            base: __optional_move_assign_base::<
                pair<JitPageReference, JitPageReference>,
                OptionalMoveBaseJitPageReference,
            >::with_in_place_t_jit_page_reference(IN_PLACE, __v),
            _of: std::marker::PhantomData,
        }
    }
}

impl optional<bool> {
    #[inline]
    pub unsafe fn new_bool() -> Self { Self { base: OptionalMoveAssignBaseTrue::<bool>::new_bool() } }

    #[inline]
    pub unsafe fn from_nullopt_t_bool(p1: nullopt_t) -> Self {
        Self { base: OptionalMoveAssignBaseTrue::<bool>::new_bool() }
    }

    #[inline]
    pub unsafe fn from_v_bool_ptr(__v: *const bool) -> Self {
        Self { base: OptionalMoveAssignBaseTrue::<bool>::with_in_place_t_and__bool_ptr(IN_PLACE, __v) }
    }

    #[inline]
    pub unsafe fn from_v_i32(__v: i32) -> Self {
        Self { base: OptionalMoveAssignBaseTrue::<bool>::with_in_place_t_and__i32(IN_PLACE, __v) }
    }

    /// LWG2756
    #[inline]
    pub unsafe fn assign_v_bool(this: *mut Self, __v: FlagValue<bool>) -> *mut Self {
        if (*this).base.base.base.base.base.has_value() {
            *__optional_storage_base::<bool, OptionalDestructBaseTrue<bool>>::__get_mut(
                &raw mut (*this).base.base.base.base.base,
            ) = __v.to_bool();
        } else {
            __optional_storage_base::<bool, OptionalDestructBaseTrue<bool>>::__construct_bool_2(
                &raw mut (*this).base.base.base.base.base,
                __v,
            );
        }
        this
    }

    #[inline]
    pub unsafe fn emplace_0_bool(this: *mut Self) -> *mut bool {
        OptionalDestructBaseTrue::<bool>::reset(&raw mut (*this).base.base.base.base.base.base);
        __optional_storage_base::<bool, OptionalDestructBaseTrue<bool>>::__construct_bool(
            &raw mut (*this).base.base.base.base.base,
        );
        __optional_storage_base::<bool, OptionalDestructBaseTrue<bool>>::__get_mut(
            &raw mut (*this).base.base.base.base.base,
        )
    }
}

impl optional<EmbedderStackState> {
    #[inline]
    pub unsafe fn new_embedder_stack_state() -> Self {
        Self { base: OptionalMoveAssignBaseTrue::<EmbedderStackState>::new_embedder_stack_state() }
    }
}

impl optional<CollectionType> {
    #[inline]
    pub unsafe fn new_collection_type() -> Self {
        Self { base: OptionalMoveAssignBaseTrue::<CollectionType>::new_collection_type() }
    }
}

impl optional<GCCycle> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        OptionalMoveAssignBaseTrue::<GCCycle>::construct(this as *mut OptionalMoveAssignBaseTrue<GCCycle>);
    }

    #[inline]
    pub unsafe fn assign_v_gc_cycle(this: *mut Self, __v: *const GCCycle) -> *mut Self {
        if __optional_storage_base::<GCCycle, OptionalDestructBaseTrue<GCCycle>>::has_value_2(
            this as *const __optional_storage_base<GCCycle, OptionalDestructBaseTrue<GCCycle>>,
        ) {
            *__optional_storage_base::<GCCycle, OptionalDestructBaseTrue<GCCycle>>::__get_mut(
                this as *mut __optional_storage_base<GCCycle, OptionalDestructBaseTrue<GCCycle>>,
            ) = *__v;
        } else {
            __optional_storage_base::<GCCycle, OptionalDestructBaseTrue<GCCycle>>::__construct_gc_cycle(
                this as *mut __optional_storage_base<GCCycle, OptionalDestructBaseTrue<GCCycle>>,
                __v,
            );
        }
        this
    }

    #[inline]
    pub unsafe fn value_gc_cycle(this: *const Self) -> *const GCCycle {
        if !__optional_storage_base::<GCCycle, OptionalDestructBaseTrue<GCCycle>>::has_value_2(
            this as *const __optional_storage_base<GCCycle, OptionalDestructBaseTrue<GCCycle>>,
        ) {
            __throw_bad_optional_access_2();
        }
        __optional_storage_base::<GCCycle, OptionalDestructBaseTrue<GCCycle>>::__get(
            this as *const __optional_storage_base<GCCycle, OptionalDestructBaseTrue<GCCycle>>,
        )
    }
}

impl optional<f64> {
    #[inline]
    pub unsafe fn new_f64() -> Self { Self { base: OptionalMoveAssignBaseTrue::<f64>::new_f64() } }

    #[inline]
    pub unsafe fn from_nullopt_t_f64(p1: nullopt_t) -> Self {
        Self { base: OptionalMoveAssignBaseTrue::<f64>::new_f64() }
    }

    #[inline]
    pub unsafe fn from_v_i32(__v: i32) -> Self {
        Self { base: OptionalMoveAssignBaseTrue::<f64>::with_in_place_t_and__i32(IN_PLACE, __v) }
    }

    #[inline]
    pub unsafe fn assign_v_f64(this: *mut Self, __v: i32) -> *mut Self {
        if (*this).base.base.base.base.base.has_value() {
            *__optional_storage_base::<f64, OptionalDestructBaseTrue<f64>>::__get_mut(
                &raw mut (*this).base.base.base.base.base,
            ) = __v as f64;
        } else {
            __optional_storage_base::<f64, OptionalDestructBaseTrue<f64>>::__construct_f64(
                &raw mut (*this).base.base.base.base.base,
                __v,
            );
        }
        this
    }

    #[inline]
    pub unsafe fn value_or_f64(this: *const Self, __v: *const u32) -> f64 {
        if (*this).base.base.base.base.base.has_value() {
            *__optional_storage_base::<f64, OptionalDestructBaseTrue<f64>>::__get(
                &raw const (*this).base.base.base.base.base,
            )
        } else {
            *__v as f64
        }
    }

    #[inline]
    pub unsafe fn value_or_move_f64(this: *mut Self, __v: *mut i32) -> f64 {
        if (*this).base.base.base.base.base.has_value() {
            *__optional_storage_base::<f64, OptionalDestructBaseTrue<f64>>::__get_mut(
                &raw mut (*this).base.base.base.base.base,
            )
        } else {
            *__v as f64
        }
    }
}

impl optional<f32> {
    #[inline]
    pub unsafe fn new_f32() -> Self { Self { base: OptionalMoveAssignBaseTrue::<f32>::new_f32() } }

    #[inline]
    pub unsafe fn from_nullopt_t_f32(p1: nullopt_t) -> Self {
        Self { base: OptionalMoveAssignBaseTrue::<f32>::new_f32() }
    }
}

impl optional<isize> {
    #[inline]
    pub unsafe fn new_isize() -> Self { Self { base: OptionalMoveAssignBaseTrue::<isize>::new_isize() } }

    #[inline]
    pub unsafe fn from_nullopt_t_isize(p1: nullopt_t) -> Self {
        Self { base: OptionalMoveAssignBaseTrue::<isize>::new_isize() }
    }

    #[inline]
    pub unsafe fn value_or_isize(this: *const Self, __v: *mut i32) -> isize {
        if (*this).base.base.base.base.base.has_value() {
            *__optional_storage_base::<isize, OptionalDestructBaseTrue<isize>>::__get(
                &raw const (*this).base.base.base.base.base,
            )
        } else {
            *__v as isize
        }
    }
}

impl optional<CompatibilityCheckResult> {
    #[inline]
    pub unsafe fn new_compatibility_check_result() -> Self {
        Self { base: OptionalMoveAssignBaseTrue::<CompatibilityCheckResult>::new_compatibility_check_result() }
    }
}

impl optional<AllocationType> {
    #[inline]
    pub unsafe fn new_allocation_type() -> Self {
        Self { base: OptionalMoveAssignBaseTrue::<AllocationType>::new_allocation_type() }
    }
}

impl optional<BailoutReason> {
    #[inline]
    pub unsafe fn new_bailout_reason() -> Self {
        Self { base: OptionalMoveAssignBaseTrue::<BailoutReason>::new_bailout_reason() }
    }

    #[inline]
    pub unsafe fn from_nullopt_t_bailout_reason(p1: nullopt_t) -> Self {
        Self { base: OptionalMoveAssignBaseTrue::<BailoutReason>::new_bailout_reason() }
    }
}

impl optional<CodeKind> {
    #[inline]
    pub unsafe fn new_code_kind() -> Self { Self { base: OptionalMoveAssignBaseTrue::<CodeKind>::new_code_kind() } }
}

impl optional<ElementsKind> {
    #[inline]
    pub unsafe fn new_elements_kind() -> Self {
        Self { base: OptionalMoveAssignBaseTrue::<ElementsKind>::new_elements_kind() }
    }

    #[inline]
    pub unsafe fn from_nullopt_t_elements_kind(p1: nullopt_t) -> Self {
        Self { base: OptionalMoveAssignBaseTrue::<ElementsKind>::new_elements_kind() }
    }
}

impl optional<EmbedderStackStateOrigin> {
    #[inline]
    pub unsafe fn new_embedder_stack_state_origin() -> Self {
        Self { base: OptionalMoveAssignBaseTrue::<EmbedderStackStateOrigin>::new_embedder_stack_state_origin() }
    }
}

impl optional<GarbageCollector> {
    #[inline]
    pub unsafe fn new_garbage_collector() -> Self {
        Self { base: OptionalMoveAssignBaseTrue::<GarbageCollector>::new_garbage_collector() }
    }
}

impl optional<HeapEntryType> {
    #[inline]
    pub unsafe fn new_heap_entry_type() -> Self {
        Self { base: OptionalMoveAssignBaseTrue::<HeapEntryType>::new_heap_entry_type() }
    }
}

impl optional<WorklistTarget> {
    #[inline]
    pub unsafe fn new_worklist_target() -> Self {
        Self { base: OptionalMoveAssignBaseTrue::<WorklistTarget>::new_worklist_target() }
    }
}

impl optional<MessageTemplate> {
    #[inline]
    pub unsafe fn new_message_template() -> Self {
        Self { base: OptionalMoveAssignBaseTrue::<MessageTemplate>::new_message_template() }
    }

    #[inline]
    pub unsafe fn from_nullopt_t_message_template(p1: nullopt_t) -> Self {
        Self { base: OptionalMoveAssignBaseTrue::<MessageTemplate>::new_message_template() }
    }
}

impl optional<RootIndex> {
    #[inline]
    pub unsafe fn new_root_index() -> Self { Self { base: OptionalMoveAssignBaseTrue::<RootIndex>::new_root_index() } }
}

impl optional<FunctionId> {
    #[inline]
    pub unsafe fn new_function_id() -> Self {
        Self { base: OptionalMoveAssignBaseTrue::<FunctionId>::new_function_id() }
    }
}

impl optional<Bytecode> {
    #[inline]
    pub unsafe fn new_bytecode() -> Self { Self { base: OptionalMoveAssignBaseTrue::<Bytecode>::new_bytecode() } }
}

impl optional<ProcessResult> {
    #[inline]
    pub unsafe fn new_process_result() -> Self {
        Self { base: OptionalMoveAssignBaseTrue::<ProcessResult>::new_process_result() }
    }
}

impl optional<ValueKind> {
    #[inline]
    pub unsafe fn new_value_kind() -> Self { Self { base: OptionalMoveAssignBaseTrue::<ValueKind>::new_value_kind() } }
}

impl OptionalVariable {
    #[inline]
    pub unsafe fn construct_move_variable(this: *mut Self, other: *mut Self) {
        OptionalMoveAssignBaseVariable::construct_move_variable(
            this as *mut OptionalMoveAssignBaseVariable,
            other as *mut OptionalMoveAssignBaseVariable,
        );
    }

    #[inline]
    pub unsafe fn emplace_variable(
        this: *mut Self,
        __args: *mut ZoneVector<pair<Variable, OpIndex>>,
    ) -> *mut ZoneVector<pair<Variable, OpIndex>> {
        __optional_destruct_base::<ZoneVector<pair<Variable, OpIndex>>>::reset_2(
            &raw mut (*this).base.base.base.base.base.base,
        );
        OptionalStorageBaseVariable::__construct_variable(&raw mut (*this).base.base.base.base.base, __args);
        OptionalStorageBaseVariable::__get_mut(&raw mut (*this).base.base.base.base.base)
    }
}

impl optional<u32> {
    #[inline]
    pub unsafe fn from_nullopt_t_u32(p1: nullopt_t) -> Self {
        Self { base: OptionalMoveAssignBaseTrue::<u32>::new_2() }
    }

    #[inline]
    pub unsafe fn from_v_i32(__v: i32) -> Self {
        Self { base: OptionalMoveAssignBaseTrue::<u32>::with_in_place_t_and__i32(IN_PLACE, __v) }
    }

    #[inline]
    pub unsafe fn from_v_usize(__v: usize) -> Self {
        Self { base: OptionalMoveAssignBaseTrue::<u32>::with_in_place_t_and__usize(IN_PLACE, __v) }
    }

    /// LWG2756: conditionally explicit conversion from const optional<_Up>&
    #[inline]
    pub unsafe fn from_optional_copy(__v: *const optional<Unit>) -> Self {
        let mut this = Self { base: OptionalMoveAssignBaseTrue::<u32>::new_2() };
        __optional_storage_base::<u32, OptionalDestructBaseTrue<u32>>::__construct_from(
            &raw mut this.base.base.base.base.base,
            __v,
        );
        this
    }

    #[inline]
    pub unsafe fn assign_v_u32(this: *mut Self, __v: i32) -> *mut Self {
        if (*this).base.base.base.base.base.has_value() {
            *__optional_storage_base::<u32, OptionalDestructBaseTrue<u32>>::__get_mut(
                &raw mut (*this).base.base.base.base.base,
            ) = __v as u32;
        } else {
            __optional_storage_base::<u32, OptionalDestructBaseTrue<u32>>::__construct_u32(
                &raw mut (*this).base.base.base.base.base,
                __v,
            );
        }
        this
    }

    #[inline]
    pub unsafe fn value_or_u32(this: *const Self, __v: *mut i32) -> u32 {
        if (*this).base.base.base.base.base.has_value() {
            *__optional_storage_base::<u32, OptionalDestructBaseTrue<u32>>::__get(
                &raw const (*this).base.base.base.base.base,
            )
        } else {
            *__v as u32
        }
    }
}

impl optional<u16> {
    #[inline]
    pub unsafe fn from_nullopt_t_u16(p1: nullopt_t) -> Self {
        Self { base: OptionalMoveAssignBaseTrue::<u16>::new_2() }
    }
}

impl optional<IsolatePriority> {
    #[inline]
    pub unsafe fn from_nullopt_t_isolate_priority(p1: nullopt_t) -> Self {
        Self { base: OptionalMoveAssignBaseTrue::<IsolatePriority>::new_isolate_priority() }
    }
}

impl optional<AllocationSpace> {
    #[inline]
    pub unsafe fn from_nullopt_t_allocation_space(p1: nullopt_t) -> Self {
        Self { base: OptionalMoveAssignBaseTrue::<AllocationSpace>::new_allocation_space() }
    }
}

impl optional<CpuFeature> {
    #[inline]
    pub unsafe fn from_nullopt_t_cpu_feature(p1: nullopt_t) -> Self {
        Self { base: OptionalMoveAssignBaseTrue::<CpuFeature>::new_cpu_feature() }
    }
}

impl optional<FlagsCondition> {
    #[inline]
    pub unsafe fn from_nullopt_t_flags_condition(p1: nullopt_t) -> Self {
        Self { base: OptionalMoveAssignBaseTrue::<FlagsCondition>::new_flags_condition() }
    }
}

impl optional<MaglevPhase> {
    #[inline]
    pub unsafe fn from_nullopt_t_maglev_phase(p1: nullopt_t) -> Self {
        Self { base: OptionalMoveAssignBaseTrue::<MaglevPhase>::new_maglev_phase() }
    }
}

impl optional<regexp_bytecodes::Bytecode> {
    #[inline]
    pub unsafe fn from_nullopt_t_bytecode(p1: nullopt_t) -> Self {
        Self { base: OptionalMoveAssignBaseTrue::<regexp_bytecodes::Bytecode>::new_bytecode() }
    }
}

impl optional<AddressType> {
    #[inline]
    pub unsafe fn from_nullopt_t_address_type(p1: nullopt_t) -> Self {
        Self { base: OptionalMoveAssignBaseTrue::<AddressType>::new_address_type() }
    }
}

impl OptionalCheckedAllocationSampler {
    #[inline]
    pub unsafe fn with_in_place_t(p1: in_place_t, __args: *mut HeapBase, __args_2: *mut AllocationSampler) -> Self {
        Self {
            base: OptionalMoveAssignBaseCheckedAllocationSampler::with_in_place_t_heap_base(IN_PLACE, __args, __args_2),
            _of: std::marker::PhantomData,
        }
    }
}

impl optional<DisallowGarbageCollection> {
    #[inline]
    pub unsafe fn with_in_place_t(p1: in_place_t) -> Self {
        Self { base: OptionalMoveAssignBaseTrue::<DisallowGarbageCollection>::with_in_place_t(IN_PLACE) }
    }
}

impl OptionalPipelineState {
    #[inline]
    pub unsafe fn construct_with_in_place_t(
        this: *mut Self,
        p1: in_place_t,
        __args: *mut Isolate,
        __args_2: Handle<SharedFunctionInfo>,
        __args_3: *mut OptimizedCompilationInfo,
        __args_4: *mut ZoneStats,
    ) {
        OptionalMoveAssignBasePipelineState::construct_with_in_place_t_isolate(
            this as *mut OptionalMoveAssignBasePipelineState,
            IN_PLACE,
            __args,
            __args_2,
            __args_3,
            __args_4,
        );
    }
}

impl optional<*const CompilationDependency> {
    #[inline]
    pub unsafe fn from_v_field_constness_dependency(__v: *mut FieldConstnessDependency) -> Self {
        Self { base: OptionalMoveAssignBaseTrue::<*const CompilationDependency>::with_in_place_t_and_field_constness_dependency(IN_PLACE, __v) }
    }
}

impl optional<*const Operator> {
    #[inline]
    pub unsafe fn from_v_store_pairk_compressed_pointerk_compressed_no_write_barrier_operator(
        __v: *const StorePairkCompressedPointerkCompressedNoWriteBarrierOperator,
    ) -> Self {
        Self { base: OptionalMoveAssignBaseTrue::<*const Operator>::with_in_place_t_and_store_pairk_compressed_pointerk_compressed_no_write_barrier_operator(IN_PLACE, __v) }
    }

    #[inline]
    pub unsafe fn from_v_store_pairk_compressed_pointerk_compressed_pointer_no_write_barrier_operator(
        __v: *const StorePairkCompressedPointerkCompressedPointerNoWriteBarrierOperator,
    ) -> Self {
        Self { base: OptionalMoveAssignBaseTrue::<*const Operator>::with_in_place_t_and_store_pairk_compressed_pointerk_compressed_pointer_no_write_barrier_operator(IN_PLACE, __v) }
    }

    #[inline]
    pub unsafe fn from_v_store_pairk_compressed_pointerk_tagged_no_write_barrier_operator(
        __v: *const StorePairkCompressedPointerkTaggedNoWriteBarrierOperator,
    ) -> Self {
        Self { base: OptionalMoveAssignBaseTrue::<*const Operator>::with_in_place_t_and_store_pairk_compressed_pointerk_tagged_no_write_barrier_operator(IN_PLACE, __v) }
    }

    #[inline]
    pub unsafe fn from_v_store_pairk_compressed_pointerk_tagged_pointer_no_write_barrier_operator(
        __v: *const StorePairkCompressedPointerkTaggedPointerNoWriteBarrierOperator,
    ) -> Self {
        Self { base: OptionalMoveAssignBaseTrue::<*const Operator>::with_in_place_t_and_store_pairk_compressed_pointerk_tagged_pointer_no_write_barrier_operator(IN_PLACE, __v) }
    }

    #[inline]
    pub unsafe fn from_v_store_pairk_compressed_pointerk_tagged_signed_no_write_barrier_operator(
        __v: *const StorePairkCompressedPointerkTaggedSignedNoWriteBarrierOperator,
    ) -> Self {
        Self { base: OptionalMoveAssignBaseTrue::<*const Operator>::with_in_place_t_and_store_pairk_compressed_pointerk_tagged_signed_no_write_barrier_operator(IN_PLACE, __v) }
    }

    #[inline]
    pub unsafe fn from_v_store_pairk_compressed_pointerk_word32_no_write_barrier_operator(
        __v: *const StorePairkCompressedPointerkWord32NoWriteBarrierOperator,
    ) -> Self {
        Self { base: OptionalMoveAssignBaseTrue::<*const Operator>::with_in_place_t_and_store_pairk_compressed_pointerk_word32_no_write_barrier_operator(IN_PLACE, __v) }
    }

    #[inline]
    pub unsafe fn from_v_store_pairk_compressedk_compressed_no_write_barrier_operator(
        __v: *const StorePairkCompressedkCompressedNoWriteBarrierOperator,
    ) -> Self {
        Self { base: OptionalMoveAssignBaseTrue::<*const Operator>::with_in_place_t_and_store_pairk_compressedk_compressed_no_write_barrier_operator(IN_PLACE, __v) }
    }

    #[inline]
    pub unsafe fn from_v_store_pairk_compressedk_compressed_pointer_no_write_barrier_operator(
        __v: *const StorePairkCompressedkCompressedPointerNoWriteBarrierOperator,
    ) -> Self {
        Self { base: OptionalMoveAssignBaseTrue::<*const Operator>::with_in_place_t_and_store_pairk_compressedk_compressed_pointer_no_write_barrier_operator(IN_PLACE, __v) }
    }

    #[inline]
    pub unsafe fn from_v_store_pairk_compressedk_tagged_no_write_barrier_operator(
        __v: *const StorePairkCompressedkTaggedNoWriteBarrierOperator,
    ) -> Self {
        Self { base: OptionalMoveAssignBaseTrue::<*const Operator>::with_in_place_t_and_store_pairk_compressedk_tagged_no_write_barrier_operator(IN_PLACE, __v) }
    }

    #[inline]
    pub unsafe fn from_v_store_pairk_compressedk_tagged_pointer_no_write_barrier_operator(
        __v: *const StorePairkCompressedkTaggedPointerNoWriteBarrierOperator,
    ) -> Self {
        Self { base: OptionalMoveAssignBaseTrue::<*const Operator>::with_in_place_t_and_store_pairk_compressedk_tagged_pointer_no_write_barrier_operator(IN_PLACE, __v) }
    }

    #[inline]
    pub unsafe fn from_v_store_pairk_compressedk_tagged_signed_no_write_barrier_operator(
        __v: *const StorePairkCompressedkTaggedSignedNoWriteBarrierOperator,
    ) -> Self {
        Self { base: OptionalMoveAssignBaseTrue::<*const Operator>::with_in_place_t_and_store_pairk_compressedk_tagged_signed_no_write_barrier_operator(IN_PLACE, __v) }
    }

    #[inline]
    pub unsafe fn from_v_store_pairk_compressedk_word32_no_write_barrier_operator(
        __v: *const StorePairkCompressedkWord32NoWriteBarrierOperator,
    ) -> Self {
        Self { base: OptionalMoveAssignBaseTrue::<*const Operator>::with_in_place_t_and_store_pairk_compressedk_word32_no_write_barrier_operator(IN_PLACE, __v) }
    }

    #[inline]
    pub unsafe fn from_v_store_pairk_tagged_pointerk_compressed_no_write_barrier_operator(
        __v: *const StorePairkTaggedPointerkCompressedNoWriteBarrierOperator,
    ) -> Self {
        Self { base: OptionalMoveAssignBaseTrue::<*const Operator>::with_in_place_t_and_store_pairk_tagged_pointerk_compressed_no_write_barrier_operator(IN_PLACE, __v) }
    }

    #[inline]
    pub unsafe fn from_v_store_pairk_tagged_pointerk_compressed_pointer_no_write_barrier_operator(
        __v: *const StorePairkTaggedPointerkCompressedPointerNoWriteBarrierOperator,
    ) -> Self {
        Self { base: OptionalMoveAssignBaseTrue::<*const Operator>::with_in_place_t_and_store_pairk_tagged_pointerk_compressed_pointer_no_write_barrier_operator(IN_PLACE, __v) }
    }

    #[inline]
    pub unsafe fn from_v_store_pairk_tagged_pointerk_tagged_no_write_barrier_operator(
        __v: *const StorePairkTaggedPointerkTaggedNoWriteBarrierOperator,
    ) -> Self {
        Self { base: OptionalMoveAssignBaseTrue::<*const Operator>::with_in_place_t_and_store_pairk_tagged_pointerk_tagged_no_write_barrier_operator(IN_PLACE, __v) }
    }

    #[inline]
    pub unsafe fn from_v_store_pairk_tagged_pointerk_tagged_pointer_no_write_barrier_operator(
        __v: *const StorePairkTaggedPointerkTaggedPointerNoWriteBarrierOperator,
    ) -> Self {
        Self { base: OptionalMoveAssignBaseTrue::<*const Operator>::with_in_place_t_and_store_pairk_tagged_pointerk_tagged_pointer_no_write_barrier_operator(IN_PLACE, __v) }
    }

    #[inline]
    pub unsafe fn from_v_store_pairk_tagged_pointerk_tagged_signed_no_write_barrier_operator(
        __v: *const StorePairkTaggedPointerkTaggedSignedNoWriteBarrierOperator,
    ) -> Self {
        Self { base: OptionalMoveAssignBaseTrue::<*const Operator>::with_in_place_t_and_store_pairk_tagged_pointerk_tagged_signed_no_write_barrier_operator(IN_PLACE, __v) }
    }

    #[inline]
    pub unsafe fn from_v_store_pairk_tagged_pointerk_word32_no_write_barrier_operator(
        __v: *const StorePairkTaggedPointerkWord32NoWriteBarrierOperator,
    ) -> Self {
        Self { base: OptionalMoveAssignBaseTrue::<*const Operator>::with_in_place_t_and_store_pairk_tagged_pointerk_word32_no_write_barrier_operator(IN_PLACE, __v) }
    }

    #[inline]
    pub unsafe fn from_v_store_pairk_tagged_signedk_compressed_no_write_barrier_operator(
        __v: *const StorePairkTaggedSignedkCompressedNoWriteBarrierOperator,
    ) -> Self {
        Self { base: OptionalMoveAssignBaseTrue::<*const Operator>::with_in_place_t_and_store_pairk_tagged_signedk_compressed_no_write_barrier_operator(IN_PLACE, __v) }
    }

    #[inline]
    pub unsafe fn from_v_store_pairk_tagged_signedk_compressed_pointer_no_write_barrier_operator(
        __v: *const StorePairkTaggedSignedkCompressedPointerNoWriteBarrierOperator,
    ) -> Self {
        Self { base: OptionalMoveAssignBaseTrue::<*const Operator>::with_in_place_t_and_store_pairk_tagged_signedk_compressed_pointer_no_write_barrier_operator(IN_PLACE, __v) }
    }

    #[inline]
    pub unsafe fn from_v_store_pairk_tagged_signedk_tagged_no_write_barrier_operator(
        __v: *const StorePairkTaggedSignedkTaggedNoWriteBarrierOperator,
    ) -> Self {
        Self { base: OptionalMoveAssignBaseTrue::<*const Operator>::with_in_place_t_and_store_pairk_tagged_signedk_tagged_no_write_barrier_operator(IN_PLACE, __v) }
    }

    #[inline]
    pub unsafe fn from_v_store_pairk_tagged_signedk_tagged_pointer_no_write_barrier_operator(
        __v: *const StorePairkTaggedSignedkTaggedPointerNoWriteBarrierOperator,
    ) -> Self {
        Self { base: OptionalMoveAssignBaseTrue::<*const Operator>::with_in_place_t_and_store_pairk_tagged_signedk_tagged_pointer_no_write_barrier_operator(IN_PLACE, __v) }
    }

    #[inline]
    pub unsafe fn from_v_store_pairk_tagged_signedk_tagged_signed_no_write_barrier_operator(
        __v: *const StorePairkTaggedSignedkTaggedSignedNoWriteBarrierOperator,
    ) -> Self {
        Self { base: OptionalMoveAssignBaseTrue::<*const Operator>::with_in_place_t_and_store_pairk_tagged_signedk_tagged_signed_no_write_barrier_operator(IN_PLACE, __v) }
    }

    #[inline]
    pub unsafe fn from_v_store_pairk_tagged_signedk_word32_no_write_barrier_operator(
        __v: *const StorePairkTaggedSignedkWord32NoWriteBarrierOperator,
    ) -> Self {
        Self { base: OptionalMoveAssignBaseTrue::<*const Operator>::with_in_place_t_and_store_pairk_tagged_signedk_word32_no_write_barrier_operator(IN_PLACE, __v) }
    }

    #[inline]
    pub unsafe fn from_v_store_pairk_taggedk_compressed_no_write_barrier_operator(
        __v: *const StorePairkTaggedkCompressedNoWriteBarrierOperator,
    ) -> Self {
        Self { base: OptionalMoveAssignBaseTrue::<*const Operator>::with_in_place_t_and_store_pairk_taggedk_compressed_no_write_barrier_operator(IN_PLACE, __v) }
    }

    #[inline]
    pub unsafe fn from_v_store_pairk_taggedk_compressed_pointer_no_write_barrier_operator(
        __v: *const StorePairkTaggedkCompressedPointerNoWriteBarrierOperator,
    ) -> Self {
        Self { base: OptionalMoveAssignBaseTrue::<*const Operator>::with_in_place_t_and_store_pairk_taggedk_compressed_pointer_no_write_barrier_operator(IN_PLACE, __v) }
    }

    #[inline]
    pub unsafe fn from_v_store_pairk_taggedk_tagged_no_write_barrier_operator(
        __v: *const StorePairkTaggedkTaggedNoWriteBarrierOperator,
    ) -> Self {
        Self { base: OptionalMoveAssignBaseTrue::<*const Operator>::with_in_place_t_and_store_pairk_taggedk_tagged_no_write_barrier_operator(IN_PLACE, __v) }
    }

    #[inline]
    pub unsafe fn from_v_store_pairk_taggedk_tagged_pointer_no_write_barrier_operator(
        __v: *const StorePairkTaggedkTaggedPointerNoWriteBarrierOperator,
    ) -> Self {
        Self { base: OptionalMoveAssignBaseTrue::<*const Operator>::with_in_place_t_and_store_pairk_taggedk_tagged_pointer_no_write_barrier_operator(IN_PLACE, __v) }
    }

    #[inline]
    pub unsafe fn from_v_store_pairk_taggedk_tagged_signed_no_write_barrier_operator(
        __v: *const StorePairkTaggedkTaggedSignedNoWriteBarrierOperator,
    ) -> Self {
        Self { base: OptionalMoveAssignBaseTrue::<*const Operator>::with_in_place_t_and_store_pairk_taggedk_tagged_signed_no_write_barrier_operator(IN_PLACE, __v) }
    }

    #[inline]
    pub unsafe fn from_v_store_pairk_taggedk_word32_no_write_barrier_operator(
        __v: *const StorePairkTaggedkWord32NoWriteBarrierOperator,
    ) -> Self {
        Self { base: OptionalMoveAssignBaseTrue::<*const Operator>::with_in_place_t_and_store_pairk_taggedk_word32_no_write_barrier_operator(IN_PLACE, __v) }
    }

    #[inline]
    pub unsafe fn from_v_store_pairk_word32k_compressed_no_write_barrier_operator(
        __v: *const StorePairkWord32kCompressedNoWriteBarrierOperator,
    ) -> Self {
        Self { base: OptionalMoveAssignBaseTrue::<*const Operator>::with_in_place_t_and_store_pairk_word32k_compressed_no_write_barrier_operator(IN_PLACE, __v) }
    }

    #[inline]
    pub unsafe fn from_v_store_pairk_word32k_compressed_pointer_no_write_barrier_operator(
        __v: *const StorePairkWord32kCompressedPointerNoWriteBarrierOperator,
    ) -> Self {
        Self { base: OptionalMoveAssignBaseTrue::<*const Operator>::with_in_place_t_and_store_pairk_word32k_compressed_pointer_no_write_barrier_operator(IN_PLACE, __v) }
    }

    #[inline]
    pub unsafe fn from_v_store_pairk_word32k_tagged_no_write_barrier_operator(
        __v: *const StorePairkWord32kTaggedNoWriteBarrierOperator,
    ) -> Self {
        Self { base: OptionalMoveAssignBaseTrue::<*const Operator>::with_in_place_t_and_store_pairk_word32k_tagged_no_write_barrier_operator(IN_PLACE, __v) }
    }

    #[inline]
    pub unsafe fn from_v_store_pairk_word32k_tagged_pointer_no_write_barrier_operator(
        __v: *const StorePairkWord32kTaggedPointerNoWriteBarrierOperator,
    ) -> Self {
        Self { base: OptionalMoveAssignBaseTrue::<*const Operator>::with_in_place_t_and_store_pairk_word32k_tagged_pointer_no_write_barrier_operator(IN_PLACE, __v) }
    }

    #[inline]
    pub unsafe fn from_v_store_pairk_word32k_tagged_signed_no_write_barrier_operator(
        __v: *const StorePairkWord32kTaggedSignedNoWriteBarrierOperator,
    ) -> Self {
        Self { base: OptionalMoveAssignBaseTrue::<*const Operator>::with_in_place_t_and_store_pairk_word32k_tagged_signed_no_write_barrier_operator(IN_PLACE, __v) }
    }

    #[inline]
    pub unsafe fn from_v_store_pairk_word32k_word32_no_write_barrier_operator(
        __v: *const StorePairkWord32kWord32NoWriteBarrierOperator,
    ) -> Self {
        Self { base: OptionalMoveAssignBaseTrue::<*const Operator>::with_in_place_t_and_store_pairk_word32k_word32_no_write_barrier_operator(IN_PLACE, __v) }
    }

    #[inline]
    pub unsafe fn from_v_store_pairk_word64k_word64_no_write_barrier_operator(
        __v: *const StorePairkWord64kWord64NoWriteBarrierOperator,
    ) -> Self {
        Self { base: OptionalMoveAssignBaseTrue::<*const Operator>::with_in_place_t_and_store_pairk_word64k_word64_no_write_barrier_operator(IN_PLACE, __v) }
    }
}

impl optional<i32> {
    #[inline]
    pub unsafe fn from_v_u32(__v: u32) -> Self {
        Self { base: OptionalMoveAssignBaseTrue::<i32>::with_in_place_t_and__u32(IN_PLACE, __v) }
    }

    /// LWG2756: conditionally explicit conversion from optional<_Up>&&
    #[inline]
    pub unsafe fn from_optional(__v: *mut optional<i32>) -> Self {
        let mut this = Self { base: OptionalMoveAssignBaseTrue::<i32>::new_2() };
        __optional_storage_base::<i32, OptionalDestructBaseTrue<i32>>::__construct_from(
            &raw mut this.base.base.base.base.base,
            __v,
        );
        this
    }
}

impl optional<optional<usize>> {
    #[inline]
    pub unsafe fn from_v_usize_ref(__v: usize) -> Self {
        Self { base: OptionalMoveAssignBaseTrue::<optional<usize>>::with_in_place_t_and__in_place_t(IN_PLACE, __v) }
    }
}

impl optional_2<weak_ptr<NativeModule>, OptionalMoveBaseNativeModule> {
    #[inline]
    pub unsafe fn from_v_native_module(__v: shared_ptr<NativeModule>) -> Self {
        Self { base: __optional_move_assign_base::<weak_ptr<NativeModule>, OptionalMoveBaseNativeModule>::with_in_place_t_native_module(IN_PLACE, __v), _of: std::marker::PhantomData }
    }
}

impl optional<usize> {
    #[inline]
    pub unsafe fn from_v_f64(__v: f64) -> Self {
        Self { base: OptionalMoveAssignBaseTrue::<usize>::with_in_place_t_and__f64(IN_PLACE, __v) }
    }

    #[inline]
    pub unsafe fn from_v_isize(__v: isize) -> Self {
        Self { base: OptionalMoveAssignBaseTrue::<usize>::with_in_place_t_and__isize(IN_PLACE, __v) }
    }

    #[inline]
    pub unsafe fn from_v_u32(__v: u32) -> Self {
        Self { base: OptionalMoveAssignBaseTrue::<usize>::with_in_place_t_and__u32(IN_PLACE, __v) }
    }

    #[inline]
    pub unsafe fn from_optional(__v: *mut optional<u32>) -> Self {
        let mut this = Self { base: OptionalMoveAssignBaseTrue::<usize>::new_2() };
        __optional_storage_base::<usize, OptionalDestructBaseTrue<usize>>::__construct_from(
            &raw mut this.base.base.base.base.base,
            __v,
        );
        this
    }

    #[inline]
    pub unsafe fn assign_v_usize(this: *mut Self, __v: i32) -> *mut Self {
        if (*this).base.base.base.base.base.has_value() {
            *__optional_storage_base::<usize, OptionalDestructBaseTrue<usize>>::__get_mut(
                &raw mut (*this).base.base.base.base.base,
            ) = __v as usize;
        } else {
            __optional_storage_base::<usize, OptionalDestructBaseTrue<usize>>::__construct_usize_i32(
                &raw mut (*this).base.base.base.base.base,
                __v,
            );
        }
        this
    }

    #[inline]
    pub unsafe fn value_or_usize_usize(this: *const Self, __v: *const usize) -> usize {
        if (*this).base.base.base.base.base.has_value() {
            *__optional_storage_base::<usize, OptionalDestructBaseTrue<usize>>::__get(
                &raw const (*this).base.base.base.base.base,
            )
        } else {
            *__v
        }
    }

    #[inline]
    pub unsafe fn value_or_usize_i32(this: *const Self, __v: *mut i32) -> usize {
        if (*this).base.base.base.base.base.has_value() {
            *__optional_storage_base::<usize, OptionalDestructBaseTrue<usize>>::__get(
                &raw const (*this).base.base.base.base.base,
            )
        } else {
            *__v as usize
        }
    }
}

impl OptionalMutexGuard {
    #[inline]
    pub unsafe fn from_v_mutex_guard(__v: *mut MutexGuard) -> Self {
        Self {
            base: OptionalMoveAssignBaseMutexGuard::with_in_place_t_mutex_guard(IN_PLACE, __v),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn with_v(__v: *mut Mutex) -> Self {
        Self {
            base: OptionalMoveAssignBaseMutexGuard::with_in_place_t::<*mut Mutex, *mut Mutex>(IN_PLACE, __v),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn emplace_mutex(this: *mut Self, __args: *mut Mutex) -> *mut MutexGuard {
        __optional_destruct_base::<MutexGuard>::reset(&raw mut (*this).base.base.base.base.base.base);
        __optional_storage_base::<MutexGuard, __optional_destruct_base<MutexGuard>>::__construct_mutex_guard(
            &raw mut (*this).base.base.base.base.base,
            __args,
        );
        __optional_storage_base::<MutexGuard, __optional_destruct_base<MutexGuard>>::__get_mut(
            &raw mut (*this).base.base.base.base.base,
        )
    }
}

impl OptionalFlatContent {
    #[inline]
    pub unsafe fn from_v_flat_content(__v: *mut FlatContent) -> Self {
        Self {
            base: OptionalMoveAssignBaseFlatContent::with_in_place_t_flat_content(IN_PLACE, __v),
            _of: std::marker::PhantomData,
        }
    }
}

impl optional<*mut VariableProxy> {
    #[inline]
    pub unsafe fn from_v_mutrtcvoid(__v: *mut *mut rt::c_void) -> Self {
        Self { base: OptionalMoveAssignBaseTrue::<*mut VariableProxy>::with_in_place_t_and__mutrtcvoid(IN_PLACE, __v) }
    }
}

impl optional<types::Type> {
    #[inline]
    pub unsafe fn from_v_float64_type(__v: *mut Float64Type) -> Self {
        Self { base: OptionalMoveAssignBaseTrue::<types::Type>::with_in_place_t_and_float64_type(IN_PLACE, __v) }
    }
}

impl optional<*mut ValueNode> {
    #[inline]
    pub unsafe fn from_v_float64_constant(__v: *mut Float64Constant) -> Self {
        Self { base: OptionalMoveAssignBaseTrue::<*mut ValueNode>::with_in_place_t_and_float64_constant(IN_PLACE, __v) }
    }
}

impl optional<ValueType> {
    #[inline]
    pub unsafe fn from_v_independent_heap_type(__v: IndependentHeapType) -> Self {
        Self { base: OptionalMoveAssignBaseTrue::<ValueType>::with_in_place_t_and_independent_heap_type(IN_PLACE, __v) }
    }

    #[inline]
    pub unsafe fn from_v_independent_value_type(__v: IndependentValueType) -> Self {
        Self {
            base: OptionalMoveAssignBaseTrue::<ValueType>::with_in_place_t_and_independent_value_type(IN_PLACE, __v),
        }
    }
}

impl OptionalRwxMemoryWriteScope {
    #[inline]
    pub unsafe fn with_v(__v: *const [i8; 22]) -> Self {
        Self {
            base: OptionalMoveAssignBaseRwxMemoryWriteScope::with_in_place_t_rwx_memory_write_scope(IN_PLACE, __v),
            _of: std::marker::PhantomData,
        }
    }
}

impl OptionalBasicBlockRef {
    #[inline]
    pub unsafe fn construct_with_v(this: *mut Self, __v: *mut BasicBlockRef) {
        OptionalMoveAssignBaseBasicBlockRef::construct_with_in_place_t::<*mut *mut BasicBlockRef>(
            this as *mut OptionalMoveAssignBaseBasicBlockRef,
            IN_PLACE,
            __v,
        );
    }
}

impl optional<ModuleWireBytes> {
    #[inline]
    pub unsafe fn with_v(__v: span<u8, *const u8>) -> Self {
        Self { base: OptionalMoveAssignBaseTrue::<ModuleWireBytes>::with_in_place_t_and__u8(IN_PLACE, __v) }
    }
}

impl optional<optional<u32>> {
    #[inline]
    pub unsafe fn from_optional_copy(__v: *const optional<optional<Unit>>) -> Self {
        let mut this = Self { base: OptionalMoveAssignBaseTrue::<optional<u32>>::new() };
        OptionalStorageBaseUnitValue::__construct_from(&raw mut this.base.base.base.base.base, __v);
        this
    }
}

impl optional<OpIndex> {
    #[inline]
    pub unsafe fn from_optional(__v: *mut optional<V<Word32>>) -> Self {
        let mut this = Self { base: OptionalMoveAssignBaseTrue::<OpIndex>::new() };
        __optional_storage_base::<OpIndex, OptionalDestructBaseTrue<OpIndex>>::__construct_from(
            &raw mut this.base.base.base.base.base,
            __v,
        );
        this
    }
}

impl OptionalMemoryChunkAllocationResult {
    #[inline]
    pub unsafe fn assign_move_memory_chunk_allocation_result(this: *mut Self, other: *mut Self) -> *mut Self {
        OptionalMoveAssignBaseMemoryChunkAllocationResult::assign_move_memory_chunk_allocation_result(
            this as *mut OptionalMoveAssignBaseMemoryChunkAllocationResult,
            other as *mut OptionalMoveAssignBaseMemoryChunkAllocationResult,
        );
        this
    }
}

impl optional_2<PendingSplice<MaglevGraphOptimizer>, OptionalMoveBasePendingSplice_2> {
    #[inline]
    pub unsafe fn assign_move_pending_splice(this: *mut Self, other: *mut Self) -> *mut Self {
        __optional_move_assign_base::<PendingSplice<MaglevGraphOptimizer>, OptionalMoveBasePendingSplice_2>::assign_move_pending_splice(this as *mut __optional_move_assign_base<PendingSplice<MaglevGraphOptimizer>, OptionalMoveBasePendingSplice_2>, other as *mut __optional_move_assign_base<PendingSplice<MaglevGraphOptimizer>, OptionalMoveBasePendingSplice_2>);
        this
    }
}

impl optional_2<pair<MaybeObjectHandle, MaybeObjectHandle>, OptionalMoveBaseMaybeObjectHandle> {
    #[inline]
    pub unsafe fn assign_v_maybe_object_handle(
        this: *mut Self,
        __v: *mut pair<MaybeObjectHandle, MaybeObjectHandle>,
    ) -> *mut Self {
        if OptionalStorageBaseMaybeObjectHandle::has_value_2(&raw const (*this).base.base.base.base.base) {
            pair::<MaybeObjectHandle, MaybeObjectHandle>::assign_move(
                OptionalStorageBaseMaybeObjectHandle::__get_mut(&raw mut (*this).base.base.base.base.base),
                __v,
            );
        } else {
            OptionalStorageBaseMaybeObjectHandle::__construct_4(&raw mut (*this).base.base.base.base.base, __v);
        }
        this
    }
}

impl optional<string_view> {
    #[inline]
    pub unsafe fn assign_v_string_view_ref(this: *mut Self, __v: *mut string) -> *mut Self {
        if __optional_storage_base::<string_view, OptionalDestructBaseTrue<string_view>>::has_value_2(
            &raw const (*this).base.base.base.base.base,
        ) {
            *__optional_storage_base::<string_view, OptionalDestructBaseTrue<string_view>>::__get_mut(
                &raw mut (*this).base.base.base.base.base,
            ) = string::to_string_view(__v);
        } else {
            __optional_storage_base::<string_view, OptionalDestructBaseTrue<string_view>>::__construct_string_view_ref(
                &raw mut (*this).base.base.base.base.base,
                __v,
            );
        }
        this
    }
}

impl optional<tuple_0> {
    #[inline]
    pub unsafe fn assign_v_tuple(this: *mut Self, __v: *mut tuple_0) -> *mut Self {
        if !(*this).base.base.base.base.base.has_value() {
            __optional_storage_base::<tuple_0, OptionalDestructBaseTrue<tuple_0>>::__construct(
                &raw mut (*this).base.base.base.base.base,
                *__v,
            );
        }
        this
    }
}

impl optional<u8> {
    #[inline]
    pub unsafe fn assign_v_u8(this: *mut Self, __v: i8) -> *mut Self {
        if (*this).base.base.base.base.base.has_value() {
            *__optional_storage_base::<u8, OptionalDestructBaseTrue<u8>>::__get_mut(
                &raw mut (*this).base.base.base.base.base,
            ) = __v as u8;
        } else {
            __optional_storage_base::<u8, OptionalDestructBaseTrue<u8>>::__construct_u8(
                &raw mut (*this).base.base.base.base.base,
                __v,
            );
        }
        this
    }
}

impl OptionalVirtualMemory {
    #[inline]
    pub unsafe fn assign_v_virtual_memory(this: *mut Self, __v: *mut VirtualMemory) -> *mut Self {
        if __optional_storage_base::<VirtualMemory, __optional_destruct_base<VirtualMemory>>::has_value(
            &raw const (*this).base.base.base.base.base,
        ) {
            VirtualMemory::assign_move(
                __optional_storage_base::<VirtualMemory, __optional_destruct_base<VirtualMemory>>::__get_mut(
                    &raw mut (*this).base.base.base.base.base,
                ),
                __v,
            );
        } else {
            __optional_storage_base::<VirtualMemory, __optional_destruct_base<VirtualMemory>>::__construct_move_2(
                &raw mut (*this).base.base.base.base.base,
                __v,
            );
        }
        this
    }
}

impl optional<FeedbackSource> {
    #[inline]
    pub unsafe fn assign_v_feedback_source(this: *mut Self, __v: *const FeedbackSource) -> *mut Self {
        if __optional_storage_base::<FeedbackSource, OptionalDestructBaseTrue<FeedbackSource>>::has_value_2(
            &raw const (*this).base.base.base.base.base,
        ) {
            FeedbackSource::assign(
                __optional_storage_base::<FeedbackSource, OptionalDestructBaseTrue<FeedbackSource>>::__get_mut(
                    &raw mut (*this).base.base.base.base.base,
                ),
                __v,
            );
        } else {
            __optional_storage_base::<FeedbackSource, OptionalDestructBaseTrue<FeedbackSource>>::__construct(
                &raw mut (*this).base.base.base.base.base,
                *__v,
            );
        }
        this
    }
}

impl optional<WasmCompilationUnit> {
    #[inline]
    pub unsafe fn assign_v_wasm_compilation_unit(this: *mut Self, __v: *mut WasmCompilationUnit) -> *mut Self {
        if (*this).base.base.base.base.base.has_value() {
            WasmCompilationUnit::assign(__optional_storage_base::<WasmCompilationUnit, OptionalDestructBaseTrue<WasmCompilationUnit>>::__get_mut(&raw mut (*this).base.base.base.base.base), __v);
        } else {
            __optional_storage_base::<WasmCompilationUnit, OptionalDestructBaseTrue<WasmCompilationUnit>>::__construct(
                &raw mut (*this).base.base.base.base.base,
                *__v,
            );
        }
        this
    }
}

impl OptionalStackStartScope {
    #[inline]
    pub unsafe fn emplace_stack_slot(this: *mut Self, __args: *mut StackSlot) -> *mut StackStartScope {
        __optional_destruct_base::<StackStartScope>::reset(&raw mut (*this).base.base.base.base.base.base);
        __optional_storage_base::<StackStartScope, __optional_destruct_base<StackStartScope>>::__construct_stack_start_scope(&raw mut (*this).base.base.base.base.base, *__args);
        __optional_storage_base::<StackStartScope, __optional_destruct_base<StackStartScope>>::__get_mut(
            &raw mut (*this).base.base.base.base.base,
        )
    }
}

impl OptionalFnPair {
    #[inline]
    pub unsafe fn emplace_fn(this: *mut Self, __args: *mut VectorFn_3) -> *mut VectorFn_3 {
        __optional_destruct_base::<VectorFn_3>::reset(&raw mut (*this).base.base.base.base.base.base);
        __optional_storage_base::<VectorFn_3, __optional_destruct_base<VectorFn_3>>::__construct_fn(
            &raw mut (*this).base.base.base.base.base,
            __args,
        );
        __optional_storage_base::<VectorFn_3, __optional_destruct_base<VectorFn_3>>::__get_mut(
            &raw mut (*this).base.base.base.base.base,
        )
    }
}

impl optional<RandomNumberGenerator> {
    #[inline]
    pub unsafe fn emplace_isize(this: *mut Self, __args: *mut isize) -> *mut RandomNumberGenerator {
        OptionalDestructBaseTrue::<RandomNumberGenerator>::reset(&raw mut (*this).base.base.base.base.base.base);
        __optional_storage_base::<RandomNumberGenerator, OptionalDestructBaseTrue<RandomNumberGenerator>>::__construct_random_number_generator_isize(&raw mut (*this).base.base.base.base.base, *__args);
        __optional_storage_base::<RandomNumberGenerator, OptionalDestructBaseTrue<RandomNumberGenerator>>::__get_mut(
            &raw mut (*this).base.base.base.base.base,
        )
    }

    #[inline]
    pub unsafe fn emplace_i32(this: *mut Self, __args: *mut FlagValue<i32>) -> *mut RandomNumberGenerator {
        OptionalDestructBaseTrue::<RandomNumberGenerator>::reset(&raw mut (*this).base.base.base.base.base.base);
        __optional_storage_base::<RandomNumberGenerator, OptionalDestructBaseTrue<RandomNumberGenerator>>::__construct_random_number_generator_i32(&raw mut (*this).base.base.base.base.base, *__args);
        __optional_storage_base::<RandomNumberGenerator, OptionalDestructBaseTrue<RandomNumberGenerator>>::__get_mut(
            &raw mut (*this).base.base.base.base.base,
        )
    }
}

impl OptionalSweepingOnMutatorThreadForGlobalHandlesScope {
    #[inline]
    pub unsafe fn emplace_isolate_ref(
        this: *mut Self,
        __args: *mut Isolate,
    ) -> *mut SweepingOnMutatorThreadForGlobalHandlesScope {
        __optional_destruct_base::<SweepingOnMutatorThreadForGlobalHandlesScope>::reset(
            &raw mut (*this).base.base.base.base.base.base,
        );
        __optional_storage_base::<
            SweepingOnMutatorThreadForGlobalHandlesScope,
            __optional_destruct_base<SweepingOnMutatorThreadForGlobalHandlesScope>,
        >::__construct_8::<Isolate>(&raw mut (*this).base.base.base.base.base, __args);
        __optional_storage_base::<
            SweepingOnMutatorThreadForGlobalHandlesScope,
            __optional_destruct_base<SweepingOnMutatorThreadForGlobalHandlesScope>,
        >::__get_mut(&raw mut (*this).base.base.base.base.base)
    }
}

impl OptionalWeakProcessingForGlobalHandlesScope {
    #[inline]
    pub unsafe fn emplace_traced_handles(
        this: *mut Self,
        __args: *mut TracedHandles,
    ) -> *mut WeakProcessingForGlobalHandlesScope {
        __optional_destruct_base::<WeakProcessingForGlobalHandlesScope>::reset(
            &raw mut (*this).base.base.base.base.base.base,
        );
        __optional_storage_base::<
            WeakProcessingForGlobalHandlesScope,
            __optional_destruct_base<WeakProcessingForGlobalHandlesScope>,
        >::__construct_weak_processing_for_global_handles_scope(
            &raw mut (*this).base.base.base.base.base, __args
        );
        __optional_storage_base::<
            WeakProcessingForGlobalHandlesScope,
            __optional_destruct_base<WeakProcessingForGlobalHandlesScope>,
        >::__get_mut(&raw mut (*this).base.base.base.base.base)
    }
}

impl OptionalCompactionSpace {
    #[inline]
    pub unsafe fn emplace_heap(
        this: *mut Self,
        __args: *mut *mut Heap,
        __args_2: *mut AllocationSpace,
        __args_3: *mut Executability,
        __args_4: *mut CompactionSpaceKind,
        __args_5: *const DestinationHeap,
    ) -> *mut CompactionSpace {
        __optional_destruct_base::<CompactionSpace>::reset(this as *mut __optional_destruct_base<CompactionSpace>);
        __optional_storage_base::<CompactionSpace, __optional_destruct_base<CompactionSpace>>::__construct_5::<
            Heap,
            AllocationSpace,
            Executability,
            CompactionSpaceKind,
            DestinationHeap,
        >(
            this as *mut __optional_storage_base<CompactionSpace, __optional_destruct_base<CompactionSpace>>,
            *__args,
            *__args_2,
            *__args_3,
            *__args_4,
            *__args_5,
        );
        __optional_storage_base::<CompactionSpace, __optional_destruct_base<CompactionSpace>>::__get_mut(
            this as *mut __optional_storage_base<CompactionSpace, __optional_destruct_base<CompactionSpace>>,
        )
    }
}

impl OptionalCpuFeatureScope {
    #[inline]
    pub unsafe fn emplace_liftoff_assembler(
        this: *mut Self,
        __args: *mut *mut LiftoffAssembler,
        __args_2: *mut CpuFeature,
    ) -> *mut CpuFeatureScope {
        __optional_destruct_base::<CpuFeatureScope>::reset_2(&raw mut (*this).base.base.base.base.base.base);
        __optional_storage_base::<CpuFeatureScope, __optional_destruct_base<CpuFeatureScope>>::__construct_4::<
            *mut LiftoffAssembler,
            CpuFeature,
            *mut *mut LiftoffAssembler,
            *mut CpuFeature,
        >(&raw mut (*this).base.base.base.base.base, *__args, *__args_2);
        __optional_storage_base::<CpuFeatureScope, __optional_destruct_base<CpuFeatureScope>>::__get_mut(
            &raw mut (*this).base.base.base.base.base,
        )
    }
}

impl optional<DisallowSandboxAccess> {
    #[inline]
    pub unsafe fn emplace_i8(this: *mut Self, __args: *const [i8; 31]) -> *mut DisallowSandboxAccess {
        OptionalDestructBaseTrue::<DisallowSandboxAccess>::reset(&raw mut (*this).base.base.base.base.base.base);
        __optional_storage_base::<DisallowSandboxAccess, OptionalDestructBaseTrue<DisallowSandboxAccess>>::__construct_disallow_sandbox_access(&raw mut (*this).base.base.base.base.base, __args);
        __optional_storage_base::<DisallowSandboxAccess, OptionalDestructBaseTrue<DisallowSandboxAccess>>::__get_mut(
            &raw mut (*this).base.base.base.base.base,
        )
    }
}

impl optional_2<FastJsonStringifier<u16>, OptionalMoveBaseU16FastJsonStringifier> {
    #[inline]
    pub unsafe fn emplace_isolate_ptr_ref(this: *mut Self, __args: *mut *mut Isolate) -> *mut FastJsonStringifier<u16> {
        __optional_destruct_base::<FastJsonStringifier<u16>>::reset(
            this as *mut __optional_destruct_base<FastJsonStringifier<u16>>,
        );
        OptionalStorageBaseU16FastJsonStringifier::__construct_8::<Isolate>(
            this as *mut OptionalStorageBaseU16FastJsonStringifier,
            *__args,
        );
        OptionalStorageBaseU16FastJsonStringifier::__get_mut(this as *mut OptionalStorageBaseU16FastJsonStringifier)
    }
}

impl OptionalFeedbackNexus {
    #[inline]
    pub unsafe fn emplace_isolate_ptr_ref(
        this: *mut Self,
        __args: *mut *mut Isolate,
        __args_2: *mut Handle<FeedbackVector>,
        __args_3: *mut FeedbackSlot,
    ) -> *mut FeedbackNexus {
        OptionalDestructBaseTrue::<FeedbackNexus>::reset(this as *mut OptionalDestructBaseTrue<FeedbackNexus>);
        __optional_storage_base::<FeedbackNexus, OptionalDestructBaseTrue<FeedbackNexus>>::__construct_ref::<
            *mut Isolate,
            Handle<FeedbackVector>,
            FeedbackSlot,
            FeedbackSlot,
        >(
            this as *mut __optional_storage_base<FeedbackNexus, OptionalDestructBaseTrue<FeedbackNexus>>,
            *__args,
            *__args_2,
            *__args_3,
        );
        __optional_storage_base::<FeedbackNexus, OptionalDestructBaseTrue<FeedbackNexus>>::__get_mut(
            this as *mut __optional_storage_base<FeedbackNexus, OptionalDestructBaseTrue<FeedbackNexus>>,
        )
    }

    #[inline]
    pub unsafe fn arrow_mut_feedback_nexus(this: *mut Self) -> *mut FeedbackNexus {
        rt::check!(__optional_storage_base::<FeedbackNexus, OptionalDestructBaseTrue<FeedbackNexus>>::has_value_2(this as *const __optional_storage_base<FeedbackNexus, OptionalDestructBaseTrue<FeedbackNexus>>), __libcpp_verbose_abort(c"%s".as_ptr(), c"optional.h:523: libc++ Hardening assertion this->has_value() failed: optional operator-> called on a disengaged value\n".as_ptr()));
        __optional_storage_base::<FeedbackNexus, OptionalDestructBaseTrue<FeedbackNexus>>::__get_mut(
            this as *mut __optional_storage_base<FeedbackNexus, OptionalDestructBaseTrue<FeedbackNexus>>,
        )
    }
}

impl OptionalGlobalSafepointScope {
    #[inline]
    pub unsafe fn emplace_isolate_ptr_ref(this: *mut Self, __args: *mut *mut Isolate) -> *mut GlobalSafepointScope {
        __optional_destruct_base::<GlobalSafepointScope>::reset(&raw mut (*this).base.base.base.base.base.base);
        __optional_storage_base::<GlobalSafepointScope, __optional_destruct_base<GlobalSafepointScope>>::__construct_global_safepoint_scope(&raw mut (*this).base.base.base.base.base, *__args);
        __optional_storage_base::<GlobalSafepointScope, __optional_destruct_base<GlobalSafepointScope>>::__get_mut(
            &raw mut (*this).base.base.base.base.base,
        )
    }
}

impl OptionalHandlerTable {
    #[inline]
    pub unsafe fn emplace_bytecode_array(this: *mut Self, __args: *mut Tagged<BytecodeArray>) -> *mut HandlerTable {
        OptionalDestructBaseTrue::<HandlerTable>::reset(&raw mut (*this).base.base.base.base.base.base);
        __optional_storage_base::<HandlerTable, OptionalDestructBaseTrue<HandlerTable>>::__construct_handler_table(
            &raw mut (*this).base.base.base.base.base,
            *__args,
        );
        __optional_storage_base::<HandlerTable, OptionalDestructBaseTrue<HandlerTable>>::__get_mut(
            &raw mut (*this).base.base.base.base.base,
        )
    }
}

impl optional_2<WriteBarrierPromise, OptionalMoveBaseWriteBarrierPromise> {
    #[inline]
    pub unsafe fn emplace(this: *mut Self, __args: *mut WriteBarrierPromise) -> *mut WriteBarrierPromise {
        OptionalDestructBaseTrue::<WriteBarrierPromise>::reset(&raw mut (*this).base.base.base.base.base.base);
        __optional_storage_base::<WriteBarrierPromise, OptionalDestructBaseTrue<WriteBarrierPromise>>::__construct(
            &raw mut (*this).base.base.base.base.base,
            *__args,
        );
        __optional_storage_base::<WriteBarrierPromise, OptionalDestructBaseTrue<WriteBarrierPromise>>::__get_mut(
            &raw mut (*this).base.base.base.base.base,
        )
    }

    #[inline]
    pub unsafe fn deref_mut(this: *mut Self) -> *mut WriteBarrierPromise {
        rt::check!((*this).base.base.base.base.base.has_value(), __libcpp_verbose_abort(c"%s".as_ptr(), c"optional.h:504: libc++ Hardening assertion this->has_value() failed: optional operator* called on a disengaged value\n".as_ptr()));
        __optional_storage_base::<WriteBarrierPromise, OptionalDestructBaseTrue<WriteBarrierPromise>>::__get_mut(
            &raw mut (*this).base.base.base.base.base,
        )
    }
}

impl OptionalIsolateSafepointScope {
    #[inline]
    pub unsafe fn emplace_heap(this: *mut Self, __args: *mut *mut Heap) -> *mut IsolateSafepointScope {
        __optional_destruct_base::<IsolateSafepointScope>::reset(&raw mut (*this).base.base.base.base.base.base);
        __optional_storage_base::<IsolateSafepointScope, __optional_destruct_base<IsolateSafepointScope>>::__construct_isolate_safepoint_scope(&raw mut (*this).base.base.base.base.base, *__args);
        __optional_storage_base::<IsolateSafepointScope, __optional_destruct_base<IsolateSafepointScope>>::__get_mut(
            &raw mut (*this).base.base.base.base.base,
        )
    }
}

impl OptionalMainAllocator {
    #[inline]
    pub unsafe fn emplace_heap_ref(
        this: *mut Self,
        __args: *mut *mut Heap,
        __args_2: *const *mut NewSpace,
        __args_3: *const InGCTag,
    ) -> *mut MainAllocator {
        __optional_destruct_base::<MainAllocator>::reset(this as *mut __optional_destruct_base<MainAllocator>);
        __optional_storage_base::<MainAllocator, __optional_destruct_base<MainAllocator>>::__construct_3::<
            *mut Heap,
            *mut NewSpace,
            InGCTag,
            *mut *mut Heap,
            *const *mut NewSpace,
            *const InGCTag,
            SpaceWithLinearArea,
        >(
            this as *mut __optional_storage_base<MainAllocator, __optional_destruct_base<MainAllocator>>,
            *__args,
            *__args_2,
            *__args_3,
        );
        __optional_storage_base::<MainAllocator, __optional_destruct_base<MainAllocator>>::__get_mut(
            this as *mut __optional_storage_base<MainAllocator, __optional_destruct_base<MainAllocator>>,
        )
    }
}

impl OptionalMarkingWorklistsLocal {
    #[inline]
    pub unsafe fn emplace_marking_worklists(
        this: *mut Self,
        __args: *mut *mut MarkingWorklists,
    ) -> *mut MarkingWorklistsLocal {
        __optional_destruct_base::<MarkingWorklistsLocal>::reset(
            this as *mut __optional_destruct_base<MarkingWorklistsLocal>,
        );
        __optional_storage_base::<MarkingWorklistsLocal, __optional_destruct_base<MarkingWorklistsLocal>>::__construct_marking_worklists_local(this as *mut __optional_storage_base<MarkingWorklistsLocal, __optional_destruct_base<MarkingWorklistsLocal>>, *__args);
        __optional_storage_base::<MarkingWorklistsLocal, __optional_destruct_base<MarkingWorklistsLocal>>::__get_mut(
            this as *mut __optional_storage_base<
                MarkingWorklistsLocal,
                __optional_destruct_base<MarkingWorklistsLocal>,
            >,
        )
    }
}

impl OptionalOFStream {
    #[inline]
    pub unsafe fn emplace_io_file(this: *mut Self, __args: *mut *mut IOFILE) -> *mut OFStream {
        __optional_destruct_base::<OFStream>::reset(this as *mut __optional_destruct_base<OFStream>);
        __optional_storage_base::<OFStream, __optional_destruct_base<OFStream>>::__construct_of_stream(
            this as *mut __optional_storage_base<OFStream, __optional_destruct_base<OFStream>>,
            *__args,
        );
        __optional_storage_base::<OFStream, __optional_destruct_base<OFStream>>::__get_mut(
            this as *mut __optional_storage_base<OFStream, __optional_destruct_base<OFStream>>,
        )
    }
}

impl crate::lib::optional::OptionalTimedHistogramScope {
    #[inline]
    pub unsafe fn emplace_timed_histogram(
        this: *mut Self,
        __args: *mut *mut TimedHistogram,
    ) -> *mut TimedHistogramScope {
        __optional_destruct_base::<TimedHistogramScope>::reset(&raw mut (*this).base.base.base.base.base.base);
        __optional_storage_base::<TimedHistogramScope, __optional_destruct_base<TimedHistogramScope>>::__construct_timed_histogram_scope(&raw mut (*this).base.base.base.base.base, *__args);
        __optional_storage_base::<TimedHistogramScope, __optional_destruct_base<TimedHistogramScope>>::__get_mut(
            &raw mut (*this).base.base.base.base.base,
        )
    }
}

impl OptionalZone {
    #[inline]
    pub unsafe fn emplace_accounting_allocator(
        this: *mut Self,
        __args: *mut *mut AccountingAllocator,
        __args_2: *const [i8; 22],
    ) -> *mut Zone {
        __optional_destruct_base::<Zone>::reset(this as *mut __optional_destruct_base<Zone>);
        __optional_storage_base::<Zone, __optional_destruct_base<Zone>>::__construct_4::<
            *mut AccountingAllocator,
            *const [i8; 22],
            *mut *mut AccountingAllocator,
            *const [i8; 22],
        >(this as *mut __optional_storage_base<Zone, __optional_destruct_base<Zone>>, *__args, __args_2);
        __optional_storage_base::<Zone, __optional_destruct_base<Zone>>::__get_mut(
            this as *mut __optional_storage_base<Zone, __optional_destruct_base<Zone>>,
        )
    }
}

impl optional_2<ZoneMapLess<i32, i32>, OptionalMoveBaseI32ZoneMap> {
    #[inline]
    pub unsafe fn emplace_zone(this: *mut Self, __args: *mut *mut Zone) -> *mut ZoneMapLess<i32, i32> {
        __optional_destruct_base::<ZoneMapLess<i32, i32>>::reset(&raw mut (*this).base.base.base.base.base.base);
        OptionalStorageBaseI32ZoneMap::__construct_i32_zone_map(&raw mut (*this).base.base.base.base.base, *__args);
        OptionalStorageBaseI32ZoneMap::__get_mut(&raw mut (*this).base.base.base.base.base)
    }
}

impl optional_2<ZoneVector<u8>, OptionalMoveBaseU8ZoneVector> {
    #[inline]
    pub unsafe fn emplace_str(
        this: *mut Self,
        __args: *const *const u8,
        __args_2: *mut *const u8,
        __args_3: *mut *mut Zone,
    ) -> *mut ZoneVector<u8> {
        __optional_destruct_base::<ZoneVector<u8>>::reset_2(&raw mut (*this).base.base.base.base.base.base);
        OptionalStorageBaseU8ZoneVector::__construct_3::<
            *const u8,
            *const u8,
            *mut Zone,
            *const *const u8,
            *const u8,
            *mut *mut Zone,
            (),
        >(&raw mut (*this).base.base.base.base.base, *__args, *__args_2, *__args_3);
        OptionalStorageBaseU8ZoneVector::__get_mut(&raw mut (*this).base.base.base.base.base)
    }
}

impl OptionalTFDataAndPipeline {
    #[inline]
    pub unsafe fn emplace_code_assembler_turboshaft_compilation_job(
        this: *mut Self,
        __args: *mut *mut CodeAssemblerTurboshaftCompilationJob,
    ) -> *mut TFDataAndPipeline {
        __optional_destruct_base::<TFDataAndPipeline>::reset(this as *mut __optional_destruct_base<TFDataAndPipeline>);
        __optional_storage_base::<TFDataAndPipeline, __optional_destruct_base<TFDataAndPipeline>>::__construct_tf_data_and_pipeline(this as *mut __optional_storage_base<TFDataAndPipeline, __optional_destruct_base<TFDataAndPipeline>>, *__args);
        __optional_storage_base::<TFDataAndPipeline, __optional_destruct_base<TFDataAndPipeline>>::__get_mut(
            this as *mut __optional_storage_base<TFDataAndPipeline, __optional_destruct_base<TFDataAndPipeline>>,
        )
    }
}

impl OptionalNodeOriginTable {
    #[inline]
    pub unsafe fn emplace_tf_graph(this: *mut Self, __args: *mut *mut TFGraph) -> *mut NodeOriginTable {
        __optional_destruct_base::<NodeOriginTable>::reset_2(this as *mut __optional_destruct_base<NodeOriginTable>);
        __optional_storage_base::<NodeOriginTable, __optional_destruct_base<NodeOriginTable>>::__construct_node_origin_table(this as *mut __optional_storage_base<NodeOriginTable, __optional_destruct_base<NodeOriginTable>>, *__args);
        __optional_storage_base::<NodeOriginTable, __optional_destruct_base<NodeOriginTable>>::__get_mut(
            this as *mut __optional_storage_base<NodeOriginTable, __optional_destruct_base<NodeOriginTable>>,
        )
    }
}

impl OptionalMemoryAnalyzer {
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
        __optional_storage_base::<MemoryAnalyzer, __optional_destruct_base<MemoryAnalyzer>>::__construct_5::<
            PipelineData,
            *mut Zone,
            *const Graph,
            AllocationFolding,
            bool,
        >(
            this as *mut __optional_storage_base<MemoryAnalyzer, __optional_destruct_base<MemoryAnalyzer>>,
            *__args,
            *__args_2,
            __args_3,
            *__args_4,
            *__args_5,
        );
        __optional_storage_base::<MemoryAnalyzer, __optional_destruct_base<MemoryAnalyzer>>::__get_mut(
            this as *mut __optional_storage_base<MemoryAnalyzer, __optional_destruct_base<MemoryAnalyzer>>,
        )
    }
}

impl OptionalPipelineData {
    #[inline]
    pub unsafe fn emplace_zone_stats(
        this: *mut Self,
        __args: *mut *mut ZoneStats,
        __args_2: *mut TurboshaftPipelineKind,
        __args_3: *mut *mut Isolate,
        __args_4: *mut *mut OptimizedCompilationInfo,
        __args_5: *mut AssemblerOptions,
        __args_6: *mut i32,
    ) -> *mut PipelineData {
        __optional_destruct_base::<PipelineData>::reset(this as *mut __optional_destruct_base<PipelineData>);
        __optional_storage_base::<PipelineData, __optional_destruct_base<PipelineData>>::__construct_turboshaft_pipeline_kind(this as *mut __optional_storage_base<PipelineData, __optional_destruct_base<PipelineData>>, *__args, *__args_2, *__args_3, *__args_4, __args_5, *__args_6);
        __optional_storage_base::<PipelineData, __optional_destruct_base<PipelineData>>::__get_mut(
            this as *mut __optional_storage_base<PipelineData, __optional_destruct_base<PipelineData>>,
        )
    }
}

impl OptionalUseMap {
    #[inline]
    pub unsafe fn emplace_graph(this: *mut Self, __args: *mut Graph, __args_2: *mut *mut Zone) -> *mut UseMap {
        __optional_destruct_base::<UseMap>::reset_2(this as *mut __optional_destruct_base<UseMap>);
        __optional_storage_base::<UseMap, __optional_destruct_base<UseMap>>::__construct_4::<
            *mut Graph,
            *mut Zone,
            *mut Graph,
            *mut *mut Zone,
        >(this as *mut __optional_storage_base<UseMap, __optional_destruct_base<UseMap>>, __args, *__args_2);
        __optional_storage_base::<UseMap, __optional_destruct_base<UseMap>>::__get_mut(
            this as *mut __optional_storage_base<UseMap, __optional_destruct_base<UseMap>>,
        )
    }
}

impl OptionalGraphComponent {
    #[inline]
    pub unsafe fn emplace_zone_with_name(this: *mut Self, __args: *mut ZoneWithName) -> *mut GraphComponent {
        __optional_destruct_base::<GraphComponent>::reset(this as *mut __optional_destruct_base<GraphComponent>);
        __optional_storage_base::<GraphComponent, __optional_destruct_base<GraphComponent>>::__construct_graph_component(this as *mut __optional_storage_base<GraphComponent, __optional_destruct_base<GraphComponent>>, __args);
        __optional_storage_base::<GraphComponent, __optional_destruct_base<GraphComponent>>::__get_mut(
            this as *mut __optional_storage_base<GraphComponent, __optional_destruct_base<GraphComponent>>,
        )
    }
}

impl optional_2<IgnoreListCursor<TupleValueNode>, OptionalMoveBaseValueNodeTuple> {
    #[inline]
    pub unsafe fn emplace_value_node(
        this: *mut Self,
        __args: *const ZoneSet<TupleValueNode>,
    ) -> *mut IgnoreListCursor<TupleValueNode> {
        OptionalDestructBaseTrue::<IgnoreListCursor<TupleValueNode>>::reset(
            &raw mut (*this).base.base.base.base.base.base,
        );
        OptionalStorageBaseValueNodeTuple::__construct_6::<*const ZoneSet<TupleValueNode>>(
            &raw mut (*this).base.base.base.base.base,
            __args,
        );
        OptionalStorageBaseValueNodeTuple::__get_mut(&raw mut (*this).base.base.base.base.base)
    }
}

impl OptionalLoopInvariantPropertyFilter {
    #[inline]
    pub unsafe fn emplace_loop_effects(
        this: *mut Self,
        __args: *mut *const LoopEffects,
        __args_2: *mut ZoneSet<*mut ValueNode>,
        __args_3: *mut *mut KnownNodeAspects,
    ) -> *mut LoopInvariantPropertyFilter {
        OptionalDestructBaseTrue::<LoopInvariantPropertyFilter>::reset(&raw mut (*this).base.base.base.base.base.base);
        __optional_storage_base::<LoopInvariantPropertyFilter, OptionalDestructBaseTrue<LoopInvariantPropertyFilter>>::__construct_ref::<*const LoopEffects, *mut ZoneSet<*mut ValueNode>, *mut KnownNodeAspects, KnownNodeAspects>(&raw mut (*this).base.base.base.base.base, *__args, __args_2, *__args_3);
        __optional_storage_base::<LoopInvariantPropertyFilter, OptionalDestructBaseTrue<LoopInvariantPropertyFilter>>::__get_mut(&raw mut (*this).base.base.base.base.base)
    }
}

impl OptionalMaglevGraphLabellerScope {
    #[inline]
    pub unsafe fn emplace_maglev_graph_labeller(
        this: *mut Self,
        __args: *mut *mut MaglevGraphLabeller,
    ) -> *mut MaglevGraphLabellerScope {
        __optional_destruct_base::<MaglevGraphLabellerScope>::reset(&raw mut (*this).base.base.base.base.base.base);
        __optional_storage_base::<MaglevGraphLabellerScope, __optional_destruct_base<MaglevGraphLabellerScope>>::__construct_maglev_graph_labeller_scope(&raw mut (*this).base.base.base.base.base, *__args);
        __optional_storage_base::<MaglevGraphLabellerScope, __optional_destruct_base<MaglevGraphLabellerScope>>::__get_mut(&raw mut (*this).base.base.base.base.base)
    }
}

impl optional_2<SubgraphBaseLabel<MaglevSubGraphBuilder, MaglevGraphBuilder>, OptionalMoveBaseSubgraphBaseLabel> {
    #[inline]
    pub unsafe fn emplace_maglev_sub_graph_builder(
        this: *mut Self,
        __args: *mut *mut MaglevSubGraphBuilder,
        __args_2: *const i32,
        __args_3: *mut initializer_list<*mut SubgraphBaseVariable<MaglevSubGraphBuilder, MaglevGraphBuilder>>,
    ) -> *mut SubgraphBaseLabel<MaglevSubGraphBuilder, MaglevGraphBuilder> {
        __optional_destruct_base::<SubgraphBaseLabel<MaglevSubGraphBuilder, MaglevGraphBuilder>>::reset(
            &raw mut (*this).base.base.base.base.base.base,
        );
        OptionalStorageBaseSubgraphBaseLabel::__construct_3::<
            *mut MaglevSubGraphBuilder,
            i32,
            initializer_list<*mut SubgraphBaseVariable<MaglevSubGraphBuilder, MaglevGraphBuilder>>,
            *mut MaglevSubGraphBuilder,
            *const i32,
            initializer_list<*mut SubgraphBaseVariable<MaglevSubGraphBuilder, MaglevGraphBuilder>>,
            (),
        >(&raw mut (*this).base.base.base.base.base, *__args, *__args_2, *__args_3);
        OptionalStorageBaseSubgraphBaseLabel::__get_mut(&raw mut (*this).base.base.base.base.base)
    }

    #[inline]
    pub unsafe fn emplace_label_for_tracking_interpreter_frame_state(
        this: *mut Self,
        __args: *mut LabelForTrackingInterpreterFrameState,
    ) -> *mut SubgraphBaseLabel<MaglevSubGraphBuilder, MaglevGraphBuilder> {
        __optional_destruct_base::<SubgraphBaseLabel<MaglevSubGraphBuilder, MaglevGraphBuilder>>::reset(
            &raw mut (*this).base.base.base.base.base.base,
        );
        OptionalStorageBaseSubgraphBaseLabel::__construct_9::<LabelForTrackingInterpreterFrameState>(
            &raw mut (*this).base.base.base.base.base,
            __args,
        );
        OptionalStorageBaseSubgraphBaseLabel::__get_mut(&raw mut (*this).base.base.base.base.base)
    }
}

impl optional<FreezeCacheState> {
    #[inline]
    pub unsafe fn emplace_liftoff_assembler(this: *mut Self, __args: *mut LiftoffAssembler) -> *mut FreezeCacheState {
        OptionalDestructBaseTrue::<FreezeCacheState>::reset(&raw mut (*this).base.base.base.base.base.base);
        __optional_storage_base::<FreezeCacheState, OptionalDestructBaseTrue<FreezeCacheState>>::__construct_6::<
            *mut LiftoffAssembler,
        >(&raw mut (*this).base.base.base.base.base, __args);
        __optional_storage_base::<FreezeCacheState, OptionalDestructBaseTrue<FreezeCacheState>>::__get_mut(
            &raw mut (*this).base.base.base.base.base,
        )
    }
}

impl OptionalAllocationCounter {
    #[inline]
    pub unsafe fn value_allocation_counter(this: *const Self) -> *const AllocationCounter {
        if !__optional_storage_base::<AllocationCounter, __optional_destruct_base<AllocationCounter>>::has_value(
            this as *const __optional_storage_base<AllocationCounter, __optional_destruct_base<AllocationCounter>>,
        ) {
            __throw_bad_optional_access_2();
        }
        __optional_storage_base::<AllocationCounter, __optional_destruct_base<AllocationCounter>>::__get(
            this as *const __optional_storage_base<AllocationCounter, __optional_destruct_base<AllocationCounter>>,
        )
    }
}

impl optional<PartialDate> {
    #[inline]
    pub unsafe fn value_mut_partial_date(this: *mut Self) -> *mut PartialDate {
        if !__optional_storage_base::<PartialDate, OptionalDestructBaseTrue<PartialDate>>::has_value_2(
            this as *const __optional_storage_base<PartialDate, OptionalDestructBaseTrue<PartialDate>>,
        ) {
            __throw_bad_optional_access_2();
        }
        __optional_storage_base::<PartialDate, OptionalDestructBaseTrue<PartialDate>>::__get_mut(
            this as *mut __optional_storage_base<PartialDate, OptionalDestructBaseTrue<PartialDate>>,
        )
    }
}

impl OptionalString16 {
    #[inline]
    pub unsafe fn value_or_i8(ret: *mut String16, this: *const Self, __v: *const [i8; 1]) {
        if __optional_storage_base::<String16, __optional_destruct_base<String16>>::has_value(
            &raw const (*this).base.base.base.base.base,
        ) {
            *ret = String16::new_copy(__optional_storage_base::<String16, __optional_destruct_base<String16>>::__get(
                &raw const (*this).base.base.base.base.base,
            ));
        } else {
            String16::construct_from_str(ret, __v as *const i8);
        }
    }

    #[inline]
    pub unsafe fn value_or_str(ret: *mut String16, this: *const Self, __v: *mut *const i8) {
        if __optional_storage_base::<String16, __optional_destruct_base<String16>>::has_value(
            &raw const (*this).base.base.base.base.base,
        ) {
            *ret = String16::new_copy(__optional_storage_base::<String16, __optional_destruct_base<String16>>::__get(
                &raw const (*this).base.base.base.base.base,
            ));
        } else {
            String16::construct_from_str(ret, *__v);
        }
    }
}

impl rt::Destroy for OptionalSweptPageState {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalSweptPageState) { OptionalSweptPageState::destroy(this) }
}

impl rt::Destroy
    for optional_2<
        InternalScope<{ TraceCategory::Enabled as u32 }, { ScopeContext::MutatorThread as u32 }>,
        OptionalMoveBaseInternalScope,
    >
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut optional_2<
            InternalScope<{ TraceCategory::Enabled as u32 }, { ScopeContext::MutatorThread as u32 }>,
            OptionalMoveBaseInternalScope,
        >,
    ) {
        optional_2::<
            InternalScope<{ TraceCategory::Enabled as u32 }, { ScopeContext::MutatorThread as u32 }>,
            OptionalMoveBaseInternalScope,
        >::destroy(this)
    }
}

impl rt::Destroy for OptionalUnicodeString {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalUnicodeString) { OptionalUnicodeString::destroy_unicode_string(this) }
}

impl rt::Destroy for OptionalFnFunction_4 {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalFnFunction_4) { OptionalFnFunction_4::destroy(this) }
}

impl rt::Destroy for optional_2<function<*const __policy_storage, *mut Node>, OptionalMoveBaseFnFunction_21> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut optional_2<function<*const __policy_storage, *mut Node>, OptionalMoveBaseFnFunction_21>,
    ) {
        optional_2::<function<*const __policy_storage, *mut Node>, OptionalMoveBaseFnFunction_21>::destroy(this)
    }
}

impl rt::Destroy for optional_2<shared_ptr<WasmWrapperHandle>, OptionalMoveBaseWasmWrapperHandle> {
    #[inline(always)]
    unsafe fn destroy(this: *mut optional_2<shared_ptr<WasmWrapperHandle>, OptionalMoveBaseWasmWrapperHandle>) {
        optional_2::<shared_ptr<WasmWrapperHandle>, OptionalMoveBaseWasmWrapperHandle>::destroy(this)
    }
}

impl rt::Destroy for OptionalDuration {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalDuration) { OptionalDuration::destroy_3(this) }
}

impl rt::Destroy for OptionalInstant {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalInstant) { OptionalInstant::destroy_3(this) }
}

impl rt::Destroy for OptionalParsedDate {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalParsedDate) { OptionalParsedDate::destroy_3(this) }
}

impl rt::Destroy for OptionalParsedDateTime {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalParsedDateTime) { OptionalParsedDateTime::destroy_3(this) }
}

impl rt::Destroy for OptionalParsedZonedDateTime {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalParsedZonedDateTime) { OptionalParsedZonedDateTime::destroy_3(this) }
}

impl rt::Destroy for OptionalPlainDate {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalPlainDate) { OptionalPlainDate::destroy_3(this) }
}

impl rt::Destroy for OptionalPlainDateTime {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalPlainDateTime) { OptionalPlainDateTime::destroy_3(this) }
}

impl rt::Destroy for OptionalPlainMonthDay {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalPlainMonthDay) { OptionalPlainMonthDay::destroy_3(this) }
}

impl rt::Destroy for OptionalPlainTime {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalPlainTime) { OptionalPlainTime::destroy_3(this) }
}

impl rt::Destroy for OptionalPlainYearMonth {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalPlainYearMonth) { OptionalPlainYearMonth::destroy_3(this) }
}

impl rt::Destroy for OptionalProvider {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalProvider) { OptionalProvider::destroy_3(this) }
}

impl rt::Destroy for OptionalZonedDateTime {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalZonedDateTime) { OptionalZonedDateTime::destroy_3(this) }
}

impl rt::Destroy for OptionalF64Vector {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalF64Vector) { OptionalF64Vector::destroy(this) }
}

impl rt::Destroy for OptionalF32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalF32) { OptionalF32::destroy(this) }
}

impl rt::Destroy for OptionalU32Vector {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalU32Vector) { OptionalU32Vector::destroy(this) }
}

impl rt::Destroy for OptionalUsizeVector {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalUsizeVector) { OptionalUsizeVector::destroy(this) }
}

impl rt::Destroy for optional_2<weak_ptr<NativeModule>, OptionalMoveBaseNativeModule> {
    #[inline(always)]
    unsafe fn destroy(this: *mut optional_2<weak_ptr<NativeModule>, OptionalMoveBaseNativeModule>) {
        optional_2::<weak_ptr<NativeModule>, OptionalMoveBaseNativeModule>::destroy(this)
    }
}

impl rt::Destroy for OptionalOwnedRelativeTo {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalOwnedRelativeTo) { OptionalOwnedRelativeTo::destroy(this) }
}

impl rt::Destroy for OptionalMicrotasksScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalMicrotasksScope) { OptionalMicrotasksScope::destroy(this) }
}

impl rt::Destroy for OptionalMutexGuard {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalMutexGuard) { OptionalMutexGuard::destroy(this) }
}

impl rt::Destroy for OptionalRecursiveMutexGuard {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalRecursiveMutexGuard) { OptionalRecursiveMutexGuard::destroy(this) }
}

impl rt::Destroy for optional_2<SmallVector<*mut ValueNode, 8>, OptionalMoveBaseValueNodeSmallVector> {
    #[inline(always)]
    unsafe fn destroy(this: *mut optional_2<SmallVector<*mut ValueNode, 8>, OptionalMoveBaseValueNodeSmallVector>) {
        optional_2::<SmallVector<*mut ValueNode, 8>, OptionalMoveBaseValueNodeSmallVector>::destroy(this)
    }
}

impl rt::Destroy for OptionalSideEffectCheckScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalSideEffectCheckScope) { OptionalSideEffectCheckScope::destroy(this) }
}

impl rt::Destroy for OptionalSweepingOnMutatorThreadForGlobalHandlesScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalSweepingOnMutatorThreadForGlobalHandlesScope) {
        OptionalSweepingOnMutatorThreadForGlobalHandlesScope::destroy(this)
    }
}

impl rt::Destroy for OptionalWeakProcessingForGlobalHandlesScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalWeakProcessingForGlobalHandlesScope) {
        OptionalWeakProcessingForGlobalHandlesScope::destroy(this)
    }
}

impl rt::Destroy for OptionalHeritageParsingScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalHeritageParsingScope) { OptionalHeritageParsingScope::destroy(this) }
}

impl rt::Destroy for OptionalCpuFeatureScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalCpuFeatureScope) { OptionalCpuFeatureScope::destroy_2(this) }
}

impl rt::Destroy for OptionalDisableTemporaryObjectTracking {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalDisableTemporaryObjectTracking) {
        OptionalDisableTemporaryObjectTracking::destroy(this)
    }
}

impl rt::Destroy for OptionalDisallowJavascriptExecution {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalDisallowJavascriptExecution) {
        OptionalDisallowJavascriptExecution::destroy(this)
    }
}

impl rt::Destroy for OptionalDisallowSideEffectsInInterruptHandler {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalDisallowSideEffectsInInterruptHandler) {
        OptionalDisallowSideEffectsInInterruptHandler::destroy(this)
    }
}

impl rt::Destroy for OptionalEmbedderStackStateScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalEmbedderStackStateScope) { OptionalEmbedderStackStateScope::destroy(this) }
}

impl rt::Destroy for optional_2<FastJsonStringifier<u16>, OptionalMoveBaseU16FastJsonStringifier> {
    #[inline(always)]
    unsafe fn destroy(this: *mut optional_2<FastJsonStringifier<u16>, OptionalMoveBaseU16FastJsonStringifier>) {
        optional_2::<FastJsonStringifier<u16>, OptionalMoveBaseU16FastJsonStringifier>::destroy(this)
    }
}

impl rt::Destroy for OptionalIgnoreLocalGCRequests {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalIgnoreLocalGCRequests) { OptionalIgnoreLocalGCRequests::destroy(this) }
}

impl rt::Destroy for OptionalExceptionScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalExceptionScope) { OptionalExceptionScope::destroy(this) }
}

impl rt::Destroy for OptionalMemoryChunkAllocationResult {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalMemoryChunkAllocationResult) {
        OptionalMemoryChunkAllocationResult::destroy(this)
    }
}

impl rt::Destroy for OptionalPooledVirtualMemory {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalPooledVirtualMemory) { OptionalPooledVirtualMemory::destroy(this) }
}

impl rt::Destroy for OptionalOptionalTimedHistogramScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalOptionalTimedHistogramScope) {
        OptionalOptionalTimedHistogramScope::destroy(this)
    }
}

impl rt::Destroy for OptionalParkedMutexGuard {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalParkedMutexGuard) { OptionalParkedMutexGuard::destroy(this) }
}

impl rt::Destroy for optional_2<ParserBaseBlockState<Parser>, OptionalMoveBaseBlockState> {
    #[inline(always)]
    unsafe fn destroy(this: *mut optional_2<ParserBaseBlockState<Parser>, OptionalMoveBaseBlockState>) {
        optional_2::<ParserBaseBlockState<Parser>, OptionalMoveBaseBlockState>::destroy(this)
    }
}

impl rt::Destroy for optional_2<ParserBaseBlockState<PreParser>, OptionalMoveBaseBlockState_2> {
    #[inline(always)]
    unsafe fn destroy(this: *mut optional_2<ParserBaseBlockState<PreParser>, OptionalMoveBaseBlockState_2>) {
        optional_2::<ParserBaseBlockState<PreParser>, OptionalMoveBaseBlockState_2>::destroy(this)
    }
}

impl rt::Destroy for OptionalPooledPage {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalPooledPage) { OptionalPooledPage::destroy(this) }
}

impl rt::Destroy for OptionalProfilingMigrationObserver {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalProfilingMigrationObserver) {
        OptionalProfilingMigrationObserver::destroy_2(this)
    }
}

impl rt::Destroy for OptionalRwxMemoryWriteScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalRwxMemoryWriteScope) { OptionalRwxMemoryWriteScope::destroy(this) }
}

impl rt::Destroy for OptionalSafepointScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalSafepointScope) { OptionalSafepointScope::destroy(this) }
}

impl rt::Destroy for OptionalSharedObjectConditionalSafePublishGuard {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalSharedObjectConditionalSafePublishGuard) {
        OptionalSharedObjectConditionalSafePublishGuard::destroy(this)
    }
}

impl rt::Destroy for OptionalFlatContent {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalFlatContent) { OptionalFlatContent::destroy_2(this) }
}

impl rt::Destroy for OptionalSuppressDebug {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalSuppressDebug) { OptionalSuppressDebug::destroy(this) }
}

impl rt::Destroy for OptionalJitPageReference {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalJitPageReference) { OptionalJitPageReference::destroy(this) }
}

impl rt::Destroy for crate::lib::optional::OptionalTimedHistogramScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut crate::lib::optional::OptionalTimedHistogramScope) {
        crate::lib::optional::OptionalTimedHistogramScope::destroy(this)
    }
}

impl rt::Destroy for OptionalUnparkedScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalUnparkedScope) { OptionalUnparkedScope::destroy(this) }
}

impl rt::Destroy for optional_2<VMState<{ StateTag::GC as u16 }>, OptionalMoveBaseVMStateGC> {
    #[inline(always)]
    unsafe fn destroy(this: *mut optional_2<VMState<{ StateTag::GC as u16 }>, OptionalMoveBaseVMStateGC>) {
        optional_2::<VMState<{ StateTag::GC as u16 }>, OptionalMoveBaseVMStateGC>::destroy(this)
    }
}

impl rt::Destroy for OptionalVirtualMemory {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalVirtualMemory) { OptionalVirtualMemory::destroy(this) }
}

impl rt::Destroy for optional_2<ZoneMapLess<i32, i32>, OptionalMoveBaseI32ZoneMap> {
    #[inline(always)]
    unsafe fn destroy(this: *mut optional_2<ZoneMapLess<i32, i32>, OptionalMoveBaseI32ZoneMap>) {
        optional_2::<ZoneMapLess<i32, i32>, OptionalMoveBaseI32ZoneMap>::destroy(this)
    }
}

impl rt::Destroy for optional_2<ZoneVector<u8>, OptionalMoveBaseU8ZoneVector> {
    #[inline(always)]
    unsafe fn destroy(this: *mut optional_2<ZoneVector<u8>, OptionalMoveBaseU8ZoneVector>) {
        optional_2::<ZoneVector<u8>, OptionalMoveBaseU8ZoneVector>::destroy_2(this)
    }
}

impl rt::Destroy for OptionalBytecodeOffsetIterator {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalBytecodeOffsetIterator) { OptionalBytecodeOffsetIterator::destroy(this) }
}

impl rt::Destroy for OptionalElementAccessInfo {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalElementAccessInfo) { OptionalElementAccessInfo::destroy_2(this) }
}

impl rt::Destroy
    for optional_2<CatchScopeImpl<AssemblerAssertTypesReducer>, OptionalMoveBaseAssemblerAssertTypesReducer>
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut optional_2<CatchScopeImpl<AssemblerAssertTypesReducer>, OptionalMoveBaseAssemblerAssertTypesReducer>,
    ) {
        optional_2::<CatchScopeImpl<AssemblerAssertTypesReducer>, OptionalMoveBaseAssemblerAssertTypesReducer>::destroy(
            this,
        )
    }
}

impl rt::Destroy
    for optional_2<
        CatchScopeImpl<AssemblerBlockInstrumentationReducer>,
        OptionalMoveBaseAssemblerBlockInstrumentationReducer,
    >
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut optional_2<
            CatchScopeImpl<AssemblerBlockInstrumentationReducer>,
            OptionalMoveBaseAssemblerBlockInstrumentationReducer,
        >,
    ) {
        optional_2::<
            CatchScopeImpl<AssemblerBlockInstrumentationReducer>,
            OptionalMoveBaseAssemblerBlockInstrumentationReducer,
        >::destroy(this)
    }
}

impl rt::Destroy
    for optional_2<
        CatchScopeImpl<AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer>,
        OptionalMoveBaseAssemblerDeadCodeEliminationReducerStackCheckLoweringReducer,
    >
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut optional_2<
            CatchScopeImpl<AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer>,
            OptionalMoveBaseAssemblerDeadCodeEliminationReducerStackCheckLoweringReducer,
        >,
    ) {
        optional_2::<
            CatchScopeImpl<AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer>,
            OptionalMoveBaseAssemblerDeadCodeEliminationReducerStackCheckLoweringReducer,
        >::destroy(this)
    }
}

impl rt::Destroy
    for optional_2<
        CatchScopeImpl<AssemblerIfElseCascadeToSwitchReducer>,
        OptionalMoveBaseAssemblerIfElseCascadeToSwitchReducer,
    >
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut optional_2<
            CatchScopeImpl<AssemblerIfElseCascadeToSwitchReducer>,
            OptionalMoveBaseAssemblerIfElseCascadeToSwitchReducer,
        >,
    ) {
        optional_2::<
            CatchScopeImpl<AssemblerIfElseCascadeToSwitchReducer>,
            OptionalMoveBaseAssemblerIfElseCascadeToSwitchReducer,
        >::destroy(this)
    }
}

impl rt::Destroy
    for optional_2<
        CatchScopeImpl<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer>,
        OptionalMoveBaseAssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer,
    >
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut optional_2<
            CatchScopeImpl<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer>,
            OptionalMoveBaseAssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer,
        >,
    ) {
        optional_2::<
            CatchScopeImpl<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer>,
            OptionalMoveBaseAssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer,
        >::destroy(this)
    }
}

impl rt::Destroy
    for optional_2<
        CatchScopeImpl<AssemblerLateEscapeAnalysisReducerValueNumberingReducer>,
        OptionalMoveBaseAssemblerLateEscapeAnalysisReducerValueNumberingReducer,
    >
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut optional_2<
            CatchScopeImpl<AssemblerLateEscapeAnalysisReducerValueNumberingReducer>,
            OptionalMoveBaseAssemblerLateEscapeAnalysisReducerValueNumberingReducer,
        >,
    ) {
        optional_2::<
            CatchScopeImpl<AssemblerLateEscapeAnalysisReducerValueNumberingReducer>,
            OptionalMoveBaseAssemblerLateEscapeAnalysisReducerValueNumberingReducer,
        >::destroy(this)
    }
}

impl rt::Destroy
    for optional_2<
        CatchScopeImpl<AssemblerLateLoadEliminationReducerMachineOptimizationReducer>,
        OptionalMoveBaseAssemblerLateLoadEliminationReducerMachineOptimizationReducer,
    >
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut optional_2<
            CatchScopeImpl<AssemblerLateLoadEliminationReducerMachineOptimizationReducer>,
            OptionalMoveBaseAssemblerLateLoadEliminationReducerMachineOptimizationReducer,
        >,
    ) {
        optional_2::<
            CatchScopeImpl<AssemblerLateLoadEliminationReducerMachineOptimizationReducer>,
            OptionalMoveBaseAssemblerLateLoadEliminationReducerMachineOptimizationReducer,
        >::destroy(this)
    }
}

impl rt::Destroy
    for optional_2<
        CatchScopeImpl<AssemblerLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer>,
        OptionalMoveBaseAssemblerLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer,
    >
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut optional_2<
            CatchScopeImpl<AssemblerLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer>,
            OptionalMoveBaseAssemblerLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer,
        >,
    ) {
        optional_2::<
            CatchScopeImpl<AssemblerLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer>,
            OptionalMoveBaseAssemblerLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer,
        >::destroy(this)
    }
}

impl rt::Destroy
    for optional_2<CatchScopeImpl<AssemblerLoopOptimizationReducer>, OptionalMoveBaseAssemblerLoopOptimizationReducer>
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut optional_2<
            CatchScopeImpl<AssemblerLoopOptimizationReducer>,
            OptionalMoveBaseAssemblerLoopOptimizationReducer,
        >,
    ) {
        optional_2::<CatchScopeImpl<AssemblerLoopOptimizationReducer>, OptionalMoveBaseAssemblerLoopOptimizationReducer>::destroy(this)
    }
}

impl rt::Destroy
    for optional_2<
        CatchScopeImpl<AssemblerLoopPeelingReducerMachineOptimizationReducer>,
        OptionalMoveBaseAssemblerLoopPeelingReducerMachineOptimizationReducer,
    >
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut optional_2<
            CatchScopeImpl<AssemblerLoopPeelingReducerMachineOptimizationReducer>,
            OptionalMoveBaseAssemblerLoopPeelingReducerMachineOptimizationReducer,
        >,
    ) {
        optional_2::<
            CatchScopeImpl<AssemblerLoopPeelingReducerMachineOptimizationReducer>,
            OptionalMoveBaseAssemblerLoopPeelingReducerMachineOptimizationReducer,
        >::destroy(this)
    }
}

impl rt::Destroy
    for optional_2<
        CatchScopeImpl<AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer>,
        OptionalMoveBaseAssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer,
    >
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut optional_2<
            CatchScopeImpl<AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer>,
            OptionalMoveBaseAssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer,
        >,
    ) {
        optional_2::<
            CatchScopeImpl<AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer>,
            OptionalMoveBaseAssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer,
        >::destroy(this)
    }
}

impl rt::Destroy
    for optional_2<
        CatchScopeImpl<AssemblerLoopStackCheckElisionReducerLoopUnrollingReducer>,
        OptionalMoveBaseAssemblerLoopStackCheckElisionReducerLoopUnrollingReducer,
    >
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut optional_2<
            CatchScopeImpl<AssemblerLoopStackCheckElisionReducerLoopUnrollingReducer>,
            OptionalMoveBaseAssemblerLoopStackCheckElisionReducerLoopUnrollingReducer,
        >,
    ) {
        optional_2::<
            CatchScopeImpl<AssemblerLoopStackCheckElisionReducerLoopUnrollingReducer>,
            OptionalMoveBaseAssemblerLoopStackCheckElisionReducerLoopUnrollingReducer,
        >::destroy(this)
    }
}

impl rt::Destroy
    for optional_2<
        CatchScopeImpl<AssemblerMachineOptimizationReducerBranchEliminationReducer>,
        OptionalMoveBaseAssemblerMachineOptimizationReducerBranchEliminationReducer,
    >
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut optional_2<
            CatchScopeImpl<AssemblerMachineOptimizationReducerBranchEliminationReducer>,
            OptionalMoveBaseAssemblerMachineOptimizationReducerBranchEliminationReducer,
        >,
    ) {
        optional_2::<
            CatchScopeImpl<AssemblerMachineOptimizationReducerBranchEliminationReducer>,
            OptionalMoveBaseAssemblerMachineOptimizationReducerBranchEliminationReducer,
        >::destroy(this)
    }
}

impl rt::Destroy
    for optional_2<
        CatchScopeImpl<AssemblerMachineOptimizationReducerMemoryOptimizationReducer>,
        OptionalMoveBaseAssemblerMachineOptimizationReducerMemoryOptimizationReducer,
    >
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut optional_2<
            CatchScopeImpl<AssemblerMachineOptimizationReducerMemoryOptimizationReducer>,
            OptionalMoveBaseAssemblerMachineOptimizationReducerMemoryOptimizationReducer,
        >,
    ) {
        optional_2::<
            CatchScopeImpl<AssemblerMachineOptimizationReducerMemoryOptimizationReducer>,
            OptionalMoveBaseAssemblerMachineOptimizationReducerMemoryOptimizationReducer,
        >::destroy(this)
    }
}

impl rt::Destroy
    for optional_2<
        CatchScopeImpl<AssemblerMachineOptimizationReducerValueNumberingReducer>,
        OptionalMoveBaseAssemblerMachineOptimizationReducerValueNumberingReducer,
    >
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut optional_2<
            CatchScopeImpl<AssemblerMachineOptimizationReducerValueNumberingReducer>,
            OptionalMoveBaseAssemblerMachineOptimizationReducerValueNumberingReducer,
        >,
    ) {
        optional_2::<
            CatchScopeImpl<AssemblerMachineOptimizationReducerValueNumberingReducer>,
            OptionalMoveBaseAssemblerMachineOptimizationReducerValueNumberingReducer,
        >::destroy(this)
    }
}

impl rt::Destroy
    for optional_2<CatchScopeImpl<AssemblerMaglevAssertTypesReducer>, OptionalMoveBaseAssemblerMaglevAssertTypesReducer>
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut optional_2<
            CatchScopeImpl<AssemblerMaglevAssertTypesReducer>,
            OptionalMoveBaseAssemblerMaglevAssertTypesReducer,
        >,
    ) {
        optional_2::<CatchScopeImpl<AssemblerMaglevAssertTypesReducer>, OptionalMoveBaseAssemblerMaglevAssertTypesReducer>::destroy(this)
    }
}

impl rt::Destroy
    for optional_2<
        CatchScopeImpl<AssemblerTypedOptimizationsReducer>,
        OptionalMoveBaseAssemblerTypedOptimizationsReducer,
    >
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut optional_2<
            CatchScopeImpl<AssemblerTypedOptimizationsReducer>,
            OptionalMoveBaseAssemblerTypedOptimizationsReducer,
        >,
    ) {
        optional_2::<
            CatchScopeImpl<AssemblerTypedOptimizationsReducer>,
            OptionalMoveBaseAssemblerTypedOptimizationsReducer,
        >::destroy(this)
    }
}

impl rt::Destroy
    for optional_2<CatchScopeImpl<AssemblerWasmInJSInliningReducer>, OptionalMoveBaseAssemblerWasmInJSInliningReducer>
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut optional_2<
            CatchScopeImpl<AssemblerWasmInJSInliningReducer>,
            OptionalMoveBaseAssemblerWasmInJSInliningReducer,
        >,
    ) {
        optional_2::<CatchScopeImpl<AssemblerWasmInJSInliningReducer>, OptionalMoveBaseAssemblerWasmInJSInliningReducer>::destroy(this)
    }
}

impl rt::Destroy
    for optional_2<
        CatchScopeImpl<AssemblerWasmLoadEliminationReducerWasmGCTypedOptimizationReducer>,
        OptionalMoveBaseAssemblerWasmLoadEliminationReducerWasmGCTypedOptimizationReducer,
    >
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut optional_2<
            CatchScopeImpl<AssemblerWasmLoadEliminationReducerWasmGCTypedOptimizationReducer>,
            OptionalMoveBaseAssemblerWasmLoadEliminationReducerWasmGCTypedOptimizationReducer,
        >,
    ) {
        optional_2::<
            CatchScopeImpl<AssemblerWasmLoadEliminationReducerWasmGCTypedOptimizationReducer>,
            OptionalMoveBaseAssemblerWasmLoadEliminationReducerWasmGCTypedOptimizationReducer,
        >::destroy(this)
    }
}

impl rt::Destroy
    for optional_2<
        CatchScopeImpl<AssemblerWasmLoweringReducerMachineOptimizationReducer>,
        OptionalMoveBaseAssemblerWasmLoweringReducerMachineOptimizationReducer,
    >
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut optional_2<
            CatchScopeImpl<AssemblerWasmLoweringReducerMachineOptimizationReducer>,
            OptionalMoveBaseAssemblerWasmLoweringReducerMachineOptimizationReducer,
        >,
    ) {
        optional_2::<
            CatchScopeImpl<AssemblerWasmLoweringReducerMachineOptimizationReducer>,
            OptionalMoveBaseAssemblerWasmLoweringReducerMachineOptimizationReducer,
        >::destroy(this)
    }
}

impl rt::Destroy
    for optional_2<
        CatchScopeImpl<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>,
        OptionalMoveBaseAssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
    >
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut optional_2<
            CatchScopeImpl<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>,
            OptionalMoveBaseAssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
        >,
    ) {
        optional_2::<
            CatchScopeImpl<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>,
            OptionalMoveBaseAssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
        >::destroy(this)
    }
}

impl rt::Destroy for optional_2<CatchScopeImpl<AssemblerWasmRevecReducer>, OptionalMoveBaseAssemblerWasmRevecReducer> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut optional_2<CatchScopeImpl<AssemblerWasmRevecReducer>, OptionalMoveBaseAssemblerWasmRevecReducer>,
    ) {
        optional_2::<CatchScopeImpl<AssemblerWasmRevecReducer>, OptionalMoveBaseAssemblerWasmRevecReducer>::destroy(
            this,
        )
    }
}

impl rt::Destroy
    for optional_2<CatchScopeImpl<AssemblerWasmShuffleReducer>, OptionalMoveBaseAssemblerWasmShuffleReducer>
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut optional_2<CatchScopeImpl<AssemblerWasmShuffleReducer>, OptionalMoveBaseAssemblerWasmShuffleReducer>,
    ) {
        optional_2::<CatchScopeImpl<AssemblerWasmShuffleReducer>, OptionalMoveBaseAssemblerWasmShuffleReducer>::destroy(
            this,
        )
    }
}

impl rt::Destroy for optional_2<CatchScopeImpl<AssemblerGraphVisitor>, OptionalMoveBaseAssembler> {
    #[inline(always)]
    unsafe fn destroy(this: *mut optional_2<CatchScopeImpl<AssemblerGraphVisitor>, OptionalMoveBaseAssembler>) {
        optional_2::<CatchScopeImpl<AssemblerGraphVisitor>, OptionalMoveBaseAssembler>::destroy(this)
    }
}

impl rt::Destroy for optional_2<CatchScopeImpl<AssemblerGraphVisitor_2>, OptionalMoveBaseAssemblerGraphVisitor> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut optional_2<CatchScopeImpl<AssemblerGraphVisitor_2>, OptionalMoveBaseAssemblerGraphVisitor>,
    ) {
        optional_2::<CatchScopeImpl<AssemblerGraphVisitor_2>, OptionalMoveBaseAssemblerGraphVisitor>::destroy(this)
    }
}

impl rt::Destroy
    for optional_2<
        CatchScopeImpl<AssemblerDataViewLoweringReducerVariableReducer>,
        OptionalMoveBaseAssemblerDataViewLoweringReducer,
    >
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut optional_2<
            CatchScopeImpl<AssemblerDataViewLoweringReducerVariableReducer>,
            OptionalMoveBaseAssemblerDataViewLoweringReducer,
        >,
    ) {
        optional_2::<
            CatchScopeImpl<AssemblerDataViewLoweringReducerVariableReducer>,
            OptionalMoveBaseAssemblerDataViewLoweringReducer,
        >::destroy(this)
    }
}

impl rt::Destroy for OptionalHoleCheckElisionScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalHoleCheckElisionScope) { OptionalHoleCheckElisionScope::destroy(this) }
}

impl rt::Destroy for OptionalMaglevGraphLabellerScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalMaglevGraphLabellerScope) { OptionalMaglevGraphLabellerScope::destroy(this) }
}

impl rt::Destroy for OptionalLoopInfo {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalLoopInfo) { OptionalLoopInfo::destroy(this) }
}

impl rt::Destroy for optional_2<PendingSplice<MaglevGraphOptimizer>, OptionalMoveBasePendingSplice_2> {
    #[inline(always)]
    unsafe fn destroy(this: *mut optional_2<PendingSplice<MaglevGraphOptimizer>, OptionalMoveBasePendingSplice_2>) {
        optional_2::<PendingSplice<MaglevGraphOptimizer>, OptionalMoveBasePendingSplice_2>::destroy_2(this)
    }
}

impl rt::Destroy
    for optional_2<SubgraphBaseLabel<MaglevSubGraphBuilder, MaglevGraphBuilder>, OptionalMoveBaseSubgraphBaseLabel>
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut optional_2<
            SubgraphBaseLabel<MaglevSubGraphBuilder, MaglevGraphBuilder>,
            OptionalMoveBaseSubgraphBaseLabel,
        >,
    ) {
        optional_2::<SubgraphBaseLabel<MaglevSubGraphBuilder, MaglevGraphBuilder>, OptionalMoveBaseSubgraphBaseLabel>::destroy(this)
    }
}

impl rt::Destroy for OptionalCompileLazyTimingScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalCompileLazyTimingScope) { OptionalCompileLazyTimingScope::destroy(this) }
}

impl rt::Destroy for OptionalTraceFunctionExit {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalTraceFunctionExit) { OptionalTraceFunctionExit::destroy(this) }
}

impl rt::Destroy for OptionalCompilationEnv {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalCompilationEnv) { OptionalCompilationEnv::destroy(this) }
}

impl rt::Destroy for OptionalGeneratorRecursionScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalGeneratorRecursionScope) { OptionalGeneratorRecursionScope::destroy(this) }
}

impl rt::Destroy for OptionalString16 {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalString16) { OptionalString16::destroy(this) }
}

impl rt::Destroy for OptionalBinary {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalBinary) { OptionalBinary::destroy(this) }
}
